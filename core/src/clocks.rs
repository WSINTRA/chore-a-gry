//! The soft clocks: a secret, not on the map. In a clearing deep in the pines on Skelby Moor,
//! south of Raven Gill Lane (`place clocks "The Soft Hour"`, core/map/network.txt), an old oak
//! long dead stands bare among the plantation, and pocket watches the size of dinner plates hang
//! over its branches gone soft as wet cloth: three over its limbs, one slumped over the edge of a
//! stump at its foot (with ants on it), one over a fallen limb on the ground. Their hands turn,
//! some of them backwards, on a tick that limps; the ticking is heard within `HEAR` metres, and
//! the rest of the world goes quiet as he comes in (`hush`). A deer track leaves the lane for it.
//! The first time he comes up to the tree: "TIME'S GONE SOFT" (`Sim::finds`, saved).
//!
//! This file is what the clocks are and how they move: where everything stands (`layout`), how
//! a dial lies draped over what holds it (`Dial::at`), the limping tick and the time on each dial
//! (`ticks`, `Dial::hands`), and the feature (`Clocks`: the ticking, the hush, the toast, the
//! `clocks` command). The tile builds them (`town/clocks.rs`); the hands and the ants are posed
//! by `render/clocks.rs`.
use crate::feature::{Cx, Feature};
use crate::math::{hash, smooth01, v3, V3};
use crate::roads::{self, P};
use crate::sim::{Fx, Sim};
use crate::story::Director;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The kind of place in network.txt.
pub(crate) const KIND: &str = "clocks";
/// No tree of the wood stands nearer the snag than this (the clearing).
pub(crate) const CLEAR: f32 = 9.5;
/// Nor nearer the deer track's line than this.
const TRACK_CLEAR: f32 = 1.3;
/// The ticking is heard within this many metres of the snag.
pub(crate) const HEAR: f32 = 8.0;
/// Within this the world's other sounds fall away.
const HUSH: f32 = 30.0;
/// The first time he comes this near the snag, the toast.
const FIND: f32 = 7.0;
/// `Sim::finds`: the clocks found.
pub(crate) const FOUND_CLOCKS: u32 = 1;

/// What holds a dial up, and how it falls over it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Support {
    /// A limb (or a fallen one on the ground): its axis through `o` along `t` (unit), the
    /// dial's middle on top of it; `fl` how far the axis is above the floor the hanging sides
    /// come down to (none under a limb of the tree: infinite).
    Limb { o: V3, t: V3, r: f32, fl: f32 },
    /// The flat top of a stump at `c` (its middle), radius `rs`, its edge rounded over `rc`;
    /// the dial's middle `rho` from the stump's middle at `phi` (radians from +x towards +z),
    /// and the stump `h` high.
    Stump { c: V3, rs: f32, rc: f32, phi: f32, rho: f32, h: f32 },
}

/// One of the soft clocks.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Dial {
    /// Radius of the watch, metres.
    pub(crate) r: f32,
    /// How far the face is turned about its middle on what holds it (radians).
    pub(crate) turn: f32,
    /// How far (in radii) the face's middle lies over to one side of the support's crest.
    pub(crate) off: f32,
    pub(crate) support: Support,
    /// The time it showed when the ticking started, seconds after twelve.
    pub(crate) t0: f32,
    /// Clock seconds a tick: negative runs backwards.
    pub(crate) rate: f32,
    /// Seed of its creases.
    pub(crate) seed: u32,
}

impl Dial {
    /// The face at (a, b) of the unit disc (b towards XII, a towards III), `lift` metres off it
    /// outwards: where, and the outward normal.
    pub(crate) fn at(&self, a: f32, b: f32, lift: f32) -> (V3, V3) {
        let e = 0.004;
        let p = self.place(a, b);
        let (pa, pb) = (self.place(a + e, b) - self.place(a - e, b), self.place(a, b + e) - self.place(a, b - e));
        let n = pa.cross(&pb).try_normalize(1e-9).unwrap_or(V3::y());
        (p + n * lift, n)
    }

    /// The face's point at (a, b), creased.
    fn place(&self, a: f32, b: f32) -> V3 {
        let (s, c) = self.turn.sin_cos();
        // along what holds it, and across it (towards the side `side` names)
        let (t, q) = (self.r * (a * c - b * s), self.r * (a * s + b * c + self.off));
        let (base, n0, hang) = self.drape(t, q);
        // the creases: a slow ripple all over, deeper folds where it hangs
        let k = self.seed as f32 * 0.37;
        let w = 0.012 * self.r * ((3.1 * a + 2.3 * b + k).sin() + 0.6 * (5.3 * a - 4.1 * b + 2.0 * k).sin())
            + 0.15 * self.r * smooth01(hang / (0.6 * self.r)) * (t / self.r * 3.4 + k).sin();
        let mut p = base + n0 * w;
        // what has run out over the ground lies on it, where the ground rises too
        if matches!(self.support, Support::Limb { fl, .. } if fl.is_finite()) {
            p.y = p.y.max(crate::world::ground_y(p.x, p.z) + 0.015);
        }
        p
    }

    /// The draped point for `t` along the support and `q` across it: where, the outward normal
    /// before creasing, and how far down the side it hangs.
    fn drape(&self, t: f32, q: f32) -> (V3, V3, f32) {
        let up = V3::y();
        match self.support {
            Support::Limb { o, t: along, r, fl } => {
                let u = (up - along * along.dot(&up)).normalize();
                let side = u.cross(&along);
                let (x, y, nx, ny, hang) = profile(q, r, fl, false, self.r);
                // where it hangs it narrows and draws out, as if running
                let t = t * narrowing(hang, self.r);
                (o + along * t + side * x + u * y, side * nx + u * ny, hang)
            }
            Support::Stump { c, rs, rc, phi, rho, h } => {
                // across is out from the stump's middle, along is round it
                let (x, y, nx, ny, hang) = profile(rho + q - (rs - rc), rc, h - rc, true, self.r);
                let psi = phi + t * narrowing(hang, self.r) / rho.max(0.2);
                let d = v3(psi.cos(), 0.0, psi.sin());
                let base = c + d * (rs - rc) - up * rc;
                (base + d * x + up * y, d * nx + up * ny, hang)
            }
        }
    }

    /// The angles of the hour, minute and second hands after `n` ticks (radians clockwise from
    /// XII).
    pub(crate) fn hands(&self, n: u64) -> (f32, f32, f32) {
        let s = (self.t0 as f64 + self.rate as f64 * n as f64).rem_euclid(43_200.0);
        let turn = |x: f64, per: f64| ((x / per).fract() * TAU as f64) as f32;
        (turn(s, 43_200.0), turn(s, 3_600.0), turn(s, 60.0))
    }
}

/// How much narrower a dial is `hang` metres down the side it hangs over: it runs to a drip.
fn narrowing(hang: f32, size: f32) -> f32 {
    1.0 - 0.32 * smooth01(hang / (1.1 * size))
}

/// A cross-section of what a dial hangs over: arc length `q` across it from the crest (negative
/// to the other side) to (out, up) from the middle of the rounding of radius `r`, the outward
/// normal (out, up), and how far down the side it hangs. Over the round of the crest, then
/// straight down (drawn out the lower it gets, as if melting), turning out over the floor `fl`
/// under the middle when it gets there. `flat_back`: the other side of the crest is a flat top
/// (a stump's), not another drop.
fn profile(q: f32, r: f32, fl: f32, flat_back: bool, size: f32) -> (f32, f32, f32, f32, f32) {
    if flat_back && q < 0.0 {
        return (q, r, 0.0, 1.0, 0.0);
    }
    let sg = if q < 0.0 { -1.0 } else { 1.0 };
    let arc = r * FRAC_PI_2;
    let a = q.abs();
    if a <= arc {
        let f = a / r;
        return (sg * r * f.sin(), r * f.cos(), sg * f.sin(), f.cos(), 0.0);
    }
    let h = a - arc;
    // drawn out: a metre of cloth hangs further the lower it is
    let hs = h * (1.0 + 0.9 * h / size);
    // the turn out over the floor
    let rf = 0.05;
    let fall = (fl - rf).max(0.0);
    if hs <= fall {
        // (it bellies out from what holds it and comes back under at the bottom)
        let belly = 0.14 * size * (std::f32::consts::PI * (hs / (1.9 * size)).min(1.0)).sin();
        return (sg * (r + belly), -hs, sg, 0.0, h);
    }
    let g = hs - fall;
    if g <= rf * FRAC_PI_2 {
        let f = g / rf;
        return (sg * (r + rf - rf * f.cos()), -fall - rf * f.sin(), sg * f.cos(), f.sin(), h);
    }
    (sg * (r + rf + g - rf * FRAC_PI_2), -fall - rf, 0.0, 1.0, h)
}

/// A limb of the snag in its own frame (x to the right of somebody coming up the deer track, y
/// up, z back towards him): its points and their radii.
pub(crate) struct Limb {
    pub(crate) pts: &'static [(f32, f32, f32, f32)],
    /// Ends broken off short (a jagged pale end), not tapering away.
    pub(crate) broken: bool,
}

/// The dead oak: its trunk, then its limbs, each from inside the trunk.
pub(crate) const LIMBS: [Limb; 6] = [
    Limb { pts: &[(0.0, -0.3, 0.0, 0.66), (0.0, 0.0, 0.0, 0.64), (0.05, 0.6, 0.02, 0.52), (0.08, 1.4, 0.0, 0.47), (0.1, 2.4, -0.05, 0.43), (0.08, 3.2, -0.1, 0.39), (0.02, 3.9, -0.16, 0.33), (-0.04, 4.45, -0.2, 0.29)], broken: true },
    Limb { pts: &[(0.0, 3.0, 0.0, 0.24), (-0.95, 3.5, 0.15, 0.17), (-1.6, 3.62, 0.38, 0.13), (-2.3, 3.7, 0.42, 0.11), (-2.95, 3.62, 0.55, 0.09), (-3.6, 3.36, 0.5, 0.06), (-4.05, 3.05, 0.58, 0.03)], broken: false },
    Limb { pts: &[(0.0, 3.5, -0.1, 0.22), (0.8, 4.25, -0.2, 0.16), (1.5, 4.5, -0.05, 0.12), (2.3, 4.62, -0.2, 0.1), (2.9, 4.55, -0.05, 0.08), (3.5, 4.36, 0.05, 0.055), (3.95, 4.1, 0.0, 0.03)], broken: false },
    Limb { pts: &[(0.0, 2.1, 0.12, 0.2), (0.7, 2.32, 0.72, 0.14), (1.2, 2.38, 1.3, 0.11), (1.8, 2.3, 1.75, 0.085), (2.3, 2.1, 2.2, 0.06), (2.6, 1.9, 2.42, 0.03)], broken: false },
    Limb { pts: &[(0.0, 3.8, -0.2, 0.25), (0.3, 5.0, -0.6, 0.2), (0.5, 6.2, -0.9, 0.16), (0.56, 6.95, -1.02, 0.13)], broken: true },
    Limb { pts: &[(0.0, 3.3, -0.2, 0.19), (-0.6, 4.1, -1.0, 0.14), (-1.1, 4.9, -1.7, 0.1), (-1.32, 5.45, -2.1, 0.045)], broken: false },
];

/// The limbs the watches hang over, and where along each (as `limb_at`'s `u`).
pub(crate) const DRAPED: [(usize, f32); 3] = [(1, 3.1), (2, 3.2), (3, 2.15)];

/// A point of a limb's smooth curve (Catmull-Rom through its points) at `u` from 0 (its first
/// point) to `pts.len() - 1`: where, and its radius.
pub(crate) fn limb_at(pts: &[(f32, f32, f32, f32)], u: f32) -> (V3, f32) {
    let n = pts.len();
    let i = (u.floor() as usize).min(n - 2);
    let f = u - i as f32;
    let get = |k: isize| {
        let k = k.clamp(0, n as isize - 1) as usize;
        let p = pts[k];
        (v3(p.0, p.1, p.2), p.3)
    };
    let (p0, p1, p2, p3) = (get(i as isize - 1), get(i as isize), get(i as isize + 1), get(i as isize + 2));
    let cr = |a: f32, b: f32, c: f32, d: f32| 0.5 * (2.0 * b + (c - a) * f + (2.0 * a - 5.0 * b + 4.0 * c - d) * f * f + (3.0 * b - a - 3.0 * c + d) * f * f * f);
    let p = v3(cr(p0.0.x, p1.0.x, p2.0.x, p3.0.x), cr(p0.0.y, p1.0.y, p2.0.y, p3.0.y), cr(p0.0.z, p1.0.z, p2.0.z, p3.0.z));
    (p, p1.1 + (p2.1 - p1.1) * f)
}

/// Where everything in the clearing stands, in the world.
pub(crate) struct Layout {
    /// The snag's foot (the place's point) and the ground there.
    pub(crate) c: P,
    pub(crate) y: f32,
    /// Which way the deer track leaves the clearing (towards the lane), unit.
    pub(crate) face: P,
    pub(crate) dials: Vec<Dial>,
    /// The stump: the middle of its top, its radius and height.
    pub(crate) stump: (V3, f32, f32),
    /// The fallen limb on the ground: its ends and radius.
    pub(crate) log: (V3, V3, f32),
    /// The deer track from the lane's verge to the clearing.
    pub(crate) track: Vec<P>,
}

impl Layout {
    /// A point of the snag's own frame in the world (x right of somebody coming up the track,
    /// y up from the ground at the foot, z back towards him).
    pub(crate) fn world(&self, p: V3) -> V3 {
        let (fx, fz) = (self.face[0], self.face[1]);
        v3(self.c[0] + p.x * fz + p.z * fx, self.y + p.y, self.c[1] - p.x * fx + p.z * fz)
    }
    /// A direction of the snag's frame in the world.
    pub(crate) fn dir(&self, d: V3) -> V3 {
        self.world(d) - self.world(V3::zeros())
    }
}

/// The clearing, if the map has one.
pub(crate) fn layout() -> Option<&'static Layout> {
    static L: std::sync::OnceLock<Option<Layout>> = std::sync::OnceLock::new();
    L.get_or_init(|| make(roads::net())).as_ref()
}

fn make(n: &roads::Net) -> Option<Layout> {
    let k = n.layout.places.iter().position(|p| p.kind == KIND)?;
    let pl = &n.layout.places[k];
    let key = n.place_key(k);
    let c = [pl.x, pl.z];
    // the deer track leaves for the nearest road, which the place faces
    let hit = n.nearest(c[0], c[1], 400.0)?;
    let ed = &n.edges[hit.edge as usize];
    let (q, d) = ed.at(hit.s);
    let side = if hit.off >= 0.0 { 1.0 } else { -1.0 };
    let verge = roads::add(q, roads::mul(roads::left(d), side * (ed.class.corridor() + 0.6)));
    let face = roads::unit(roads::sub(verge, c));
    let y = crate::world::ground_y(c[0], c[1]);
    let mut l = Layout { c, y, face, dials: vec![], stump: (V3::zeros(), 0.0, 0.0), log: (V3::zeros(), V3::zeros(), 0.0), track: vec![] };
    // the track: from the verge, wandering, to the edge of the clearing
    let to = roads::add(c, roads::mul(face, 3.5));
    let len = roads::dist(verge, to);
    let across = [-face[1], face[0]];
    let ph = (hash(key, 1, 977) % 1000) as f32 / 1000.0 * TAU;
    let steps = (len / 1.5).ceil() as usize;
    l.track = (0..=steps)
        .map(|i| {
            let u = i as f32 / steps as f32;
            let env = (u * std::f32::consts::PI).sin();
            let off = env * (3.2 * (u * TAU * 1.3 + ph).sin() + 1.1 * (u * TAU * 4.2 + 2.0 * ph).sin());
            roads::add(roads::add(verge, roads::mul(roads::sub(to, verge), u)), roads::mul(across, off))
        })
        .collect();
    // the dials over the limbs
    let on_limb = |l: &Layout, li: usize, u: f32| {
        let pts = LIMBS[li].pts;
        let (p, rad) = limb_at(pts, u);
        let (pa, _) = limb_at(pts, (u - 0.05).max(0.0));
        let (pb, _) = limb_at(pts, (u + 0.05).min(pts.len() as f32 - 1.0));
        // (the cloth lies on the bark)
        Support::Limb { o: l.world(p), t: l.dir(pb - pa).normalize(), r: rad + 0.012, fl: f32::INFINITY }
    };
    // (radius, turn, how far over to the side, the time it showed, rate) of each, in `DRAPED`'s
    // order: one runs backwards, one keeps time, the low one at eye height runs back four times
    // as fast
    let limbs = [(0.44, 0.35, 0.4, 10.0 * 3600.0 + 9.0 * 60.0 + 30.0, -1.0), (0.4, -0.45, 0.3, 2.0 * 3600.0 + 47.0 * 60.0 + 10.0, 1.0), (0.38, 0.25, 0.45, 6.0 * 3600.0 + 58.0 * 60.0, -4.0)];
    for (i, ((li, u), (r, turn, off, t0, rate))) in DRAPED.into_iter().zip(limbs).enumerate() {
        let support = on_limb(&l, li, u);
        let (turn, off) = towards(&l, &support, turn, off);
        l.dials.push(Dial { r, turn, off, support, t0, rate, seed: hash(key, i as i32, 978) % 97 });
    }
    // the stump, front left, near the track's end; its watch slumped over the edge towards him
    let sc = l.world(v3(-2.7, 0.0, 2.3));
    let rs = 0.44;
    let sh = 0.55;
    let top = (0..8).map(|k| (k as f32 * TAU / 8.0).sin_cos()).map(|(s, c)| crate::world::ground_y(sc.x + c * rs, sc.z + s * rs)).fold(f32::MIN, f32::max) + sh;
    l.stump = (v3(sc.x, top, sc.z), rs, sh);
    let him = l.dir(v3(0.3, 0.0, 1.0)).normalize();
    let phi = him.z.atan2(him.x);
    // (the cloth on the cut top and clear of the bark down the side)
    let support = Support::Stump { c: v3(sc.x, top + 0.008, sc.z), rs: rs + 0.015, rc: 0.06, phi, rho: rs - 0.12, h: sh };
    l.dials.push(Dial { r: 0.34, turn: std::f32::consts::PI + 0.3, off: 0.0, support, t0: 4.0 * 3600.0 + 20.0 * 60.0, rate: 1.0, seed: hash(key, 3, 978) % 97 });
    // the fallen limb on the ground, front right, a watch over it run out onto the ground
    let (a, b) = (l.world(v3(1.2, 0.0, 2.6)), l.world(v3(3.6, 0.0, 1.4)));
    let lr = 0.13;
    let lift = |p: V3| v3(p.x, crate::world::ground_y(p.x, p.z) + lr * 0.75, p.z);
    let (a, b) = (lift(a), lift(b));
    l.log = (a, b, lr);
    let m = (a + b) * 0.5 + (b - a) * 0.08;
    let support = Support::Limb { o: m, t: (b - a).normalize(), r: lr + 0.012, fl: lr * 0.75 };
    let (turn, off) = towards(&l, &support, -0.5, 0.45);
    l.dials.push(Dial { r: 0.36, turn, off, support, t0: 11.0 * 3600.0 + 59.0 * 60.0 + 20.0, rate: 0.2, seed: hash(key, 4, 978) % 97 });
    Some(l)
}

/// The turn and the offset to the side that hang a watch over a limb towards somebody coming up
/// the track, the right way up for him (the XII up by the limb), from a small turn either way and
/// how far over (in radii) it hangs.
fn towards(l: &Layout, s: &Support, turn: f32, off: f32) -> (f32, f32) {
    let Support::Limb { t, .. } = *s else { return (turn, off) };
    let u = (V3::y() - t * t.y).normalize();
    let side = u.cross(&t);
    if side.x * l.face[0] + side.z * l.face[1] >= 0.0 {
        (std::f32::consts::PI + turn, off.abs())
    } else {
        (turn, -off.abs())
    }
}

/// Whether a tree of the wood would stand where it should not: in the clearing, or on the deer
/// track.
pub(crate) fn keeps_clear(p: P) -> bool {
    let Some(l) = layout() else { return false };
    if roads::dist(p, l.c) < CLEAR {
        return true;
    }
    l.track.windows(2).any(|w| roads::seg_dist(p, w[0], w[1]).0 < TRACK_CLEAR)
}

/// The limping tick: the seconds between one tick and the next, round and round (a clock that
/// has gone soft keeps poor time).
const LIMP: [f32; 7] = [1.0, 1.0, 0.93, 1.13, 1.0, 0.96, 1.27];

/// How many ticks there have been by `t` seconds of the game's running time.
pub(crate) fn ticks(t: f32) -> u64 {
    let cycle: f32 = LIMP.iter().sum();
    let t = t.max(0.0);
    let n = (t / cycle).floor();
    let mut r = t - n * cycle;
    let mut k = 0u64;
    for d in LIMP {
        if r < d {
            break;
        }
        r -= d;
        k += 1;
    }
    n as u64 * LIMP.len() as u64 + k
}

/// How loud the ticking is at `d` metres from the snag, 0..1.
pub(crate) fn loudness(d: f32) -> f32 {
    (1.0 - d / HEAR).clamp(0.0, 1.0).powf(1.5)
}

/// How far the world's other sounds have gone down at `d` metres, 0..1.
pub(crate) fn hush(d: f32) -> f32 {
    smooth01(1.0 - d / HUSH)
}

/// How far the player is from the snag.
fn dist_to(s: &Sim) -> Option<f32> {
    let l = layout()?;
    Some((s.player.x - l.c[0]).hypot(s.player.z - l.c[1]))
}

/// The feature: the ticking and the hush (the page's `clocks` panel), the toast the first time,
/// the `clocks` command.
pub(crate) struct Clocks;

impl Feature for Clocks {
    fn name(&self) -> &'static str {
        "clocks"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["clocks"]
    }

    /// `clocks [dist] [side]`: stand `dist` metres (6) from the snag down the deer track, `side`
    /// metres (0) to the right, facing it. `clocks dial <0-4> [dist]`: a camera `dist` metres
    /// (1.6) out in front of that watch looking at it (`photo off` to stop), the player stood
    /// behind it.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let n = |i: usize, d: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
        let Some(l) = layout() else { return };
        if args.first() == Some(&"dial") {
            let Some(d) = l.dials.get(n(1, 0.0) as usize) else { return };
            // from down the track, at the middle of what of it faces that way
            let out = v3(l.face[0], 0.0, l.face[1]);
            let (mid, _) = d.at(0.0, 0.0, 0.0);
            let near: Vec<V3> = (0..81)
                .map(|k| ((k % 9) as f32 / 4.0 - 1.0, (k / 9) as f32 / 4.0 - 1.0))
                .filter(|(a, b)| a * a + b * b <= 1.0)
                .map(|(a, b)| d.at(a, b, 0.0).0)
                .filter(|p| (p - mid).dot(&out) > -0.02)
                .collect();
            let c = near.iter().fold(V3::zeros(), |a, p| a + p) / near.len().max(1) as f32;
            let cam = c + out * n(2, 1.6) + v3(0.0, 0.25, 0.0);
            let back = cam + out * 1.5;
            cx.sim.stand(back.x, back.z, (c.x - back.x).atan2(c.z - back.z));
            let gy = |p: V3| crate::world::ground_y(p.x, p.z);
            cx.camera = Some(([cam.x, cam.y - gy(cam), cam.z], [c.x, c.y - gy(c), c.z]));
            return;
        }
        {
            let (d, side) = (n(0, 6.0), n(1, 0.0));
            let (x, z) = (l.c[0] + l.face[0] * d + l.face[1] * side, l.c[1] + l.face[1] * d - l.face[0] * side);
            cx.sim.stand(x, z, (l.c[0] - x).atan2(l.c[1] - z));
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["clocks_d", "clocks_vol", "clocks_tick", "clocks_found"]
    }

    fn snapshot(&self, sim: &Sim, _story: &Director) -> String {
        let d = dist_to(sim).unwrap_or(-1.0);
        let v = if d >= 0.0 { loudness(d) } else { 0.0 };
        format!(",\"clocks_d\":{d:.1},\"clocks_vol\":{v:.3},\"clocks_tick\":{},\"clocks_found\":{}", ticks(sim.time), sim.finds & FOUND_CLOCKS != 0)
    }

    fn after_story(&mut self, cx: &mut Cx) {
        let s = &mut *cx.sim;
        if s.finds & FOUND_CLOCKS == 0 && dist_to(s).is_some_and(|d| d < FIND) {
            s.finds |= FOUND_CLOCKS;
            s.fx.push(Fx::Sound { name: "discover", vol: 0.6 });
            s.fx.push(Fx::Toast("TIME'S GONE SOFT".into()));
            // (saved with the rest of his progress)
            s.jobs.dirty = true;
        }
    }

    fn frame(&mut self, cx: &mut Cx) {
        let Some(l) = layout() else { return };
        let s = &*cx.sim;
        let d = (s.player.x - l.c[0]).hypot(s.player.z - l.c[1]);
        if d > HUSH + 10.0 {
            return;
        }
        let pan = crate::busker::cam_pan(s, l.c[0], l.c[1]);
        crate::js::panel("clocks", &format!("{{\"vol\":{:.3},\"pan\":{pan:.2},\"tick\":{},\"hush\":{:.3}}}", loudness(d), ticks(s.time), hush(d)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The clearing is on the map, deep in the wood and well off every road, its trees kept out
    /// of it and off the deer track, and the track runs from the lane's verge to it.
    #[test]
    fn the_clearing_is_deep_in_the_wood_and_clear() {
        let l = layout().expect("the clocks are on the map");
        let n = roads::net();
        let road = n.nearest(l.c[0], l.c[1], 400.0).map_or(400.0, |h| h.d);
        assert!(road > 60.0, "the clearing is {road:.0} m from a road");
        assert!(keeps_clear(l.c) && keeps_clear(l.track[l.track.len() / 2]));
        // (behind the snag, away from the track, the wood stands again)
        assert!(!keeps_clear(roads::add(l.c, roads::mul(l.face, -(CLEAR + 0.5)))));
        let start = l.track[0];
        let h = n.nearest(start[0], start[1], 30.0).expect("the track starts by the lane");
        assert!(h.d > n.edges[h.edge as usize].class.corridor() && h.d < n.edges[h.edge as usize].class.corridor() + 2.0, "{:.1} m", h.d);
        assert!(roads::dist(*l.track.last().unwrap(), l.c) < CLEAR);
        // the snag, the stump and the fallen limb stand in one tile, so the clearing changes no other
        let (ci, cj) = crate::grid::cell_of(l.c[0], l.c[1]);
        for p in [l.c, [l.stump.0.x, l.stump.0.z], [l.log.0.x, l.log.0.z], [l.log.1.x, l.log.1.z]] {
            assert_eq!(crate::grid::cell_of(p[0], p[1]), (ci, cj));
        }
        // it is not on the page's map
        assert!(!crate::town::map_json().contains("The Soft Hour"));
    }

    /// Every dial hangs whole, not torn: neighbouring points of the face stay close; it hangs
    /// down off what holds it; none goes under the ground.
    #[test]
    fn the_dials_hang_soft_and_whole() {
        let l = layout().unwrap();
        assert_eq!(l.dials.len(), 5);
        for (i, d) in l.dials.iter().enumerate() {
            let (top, _) = d.at(0.0, 0.0, 0.0);
            let mut low = f32::MAX;
            for j in 0..=20 {
                for k in 0..=20 {
                    let (a, b) = (j as f32 / 10.0 - 1.0, k as f32 / 10.0 - 1.0);
                    if a * a + b * b > 1.0 {
                        continue;
                    }
                    let (p, n) = d.at(a, b, 0.0);
                    let (q, _) = d.at(a + 0.1, b, 0.0);
                    assert!((q - p).norm() < d.r * 0.35, "dial {i} torn at {a},{b}");
                    assert!(n.norm() > 0.99);
                    assert!(p.y > crate::world::ground_y(p.x, p.z) - 0.02, "dial {i} under the ground at {a},{b}");
                    low = low.min(p.y);
                }
            }
            assert!(top.y - low > d.r * 0.5, "dial {i} does not hang: {:.2}", top.y - low);
        }
    }

    /// The tick limps (no two spans in a row all the same), keeps on, and the hands go the way
    /// their rate says.
    #[test]
    fn the_tick_limps_and_the_hands_turn() {
        assert_eq!(ticks(0.0), 0);
        assert_eq!(ticks(0.99), 0);
        assert_eq!(ticks(1.0), 1);
        let cycle: f32 = LIMP.iter().sum();
        assert_eq!(ticks(cycle * 3.0 + 0.01), 21);
        assert!(LIMP.iter().any(|d| (d - 1.0).abs() > 0.05));
        let l = layout().unwrap();
        let back = l.dials.iter().find(|d| d.rate < 0.0).unwrap();
        let (_, m0, s0) = back.hands(100);
        let (_, m1, s1) = back.hands(101);
        assert!(crate::math::wrap_angle(s1 - s0) < 0.0 && crate::math::wrap_angle(m1 - m0) <= 0.0, "it runs backwards");
        assert!(loudness(0.5) > 0.8 && loudness(HEAR) == 0.0 && loudness(20.0) == 0.0);
        assert!(hush(0.0) > 0.99 && hush(HUSH) == 0.0);
    }

    /// The first time he comes up to the tree he is told, once; it is saved.
    #[test]
    fn found_once_and_saved() {
        let l = layout().unwrap();
        let mut s = Sim::new(5);
        let mut f = Clocks;
        let mut story = Director::new("");
        let mut hour = 12.0;
        s.stand(l.c[0] + l.face[0] * 20.0, l.c[1] + l.face[1] * 20.0, 0.0);
        let mut run = |s: &mut Sim, f: &mut Clocks| {
            let mut cx = Cx { sim: s, story: &mut story, hour: &mut hour, camera: None };
            f.after_story(&mut cx);
        };
        run(&mut s, &mut f);
        assert_eq!(s.finds, 0);
        s.stand(l.c[0] + l.face[0] * 4.0, l.c[1] + l.face[1] * 4.0, 0.0);
        s.fx.clear();
        run(&mut s, &mut f);
        assert_eq!(s.finds, FOUND_CLOCKS);
        assert!(s.fx.iter().any(|x| matches!(x, Fx::Toast(t) if t == "TIME'S GONE SOFT")));
        s.fx.clear();
        run(&mut s, &mut f);
        assert!(!s.fx.iter().any(|x| matches!(x, Fx::Toast(_))), "only the once");
        let mut t = Sim::new(5);
        t.extra_load(&s.extra_save());
        assert_eq!(t.finds, FOUND_CLOCKS);
        // (a game that never found them saves as it did)
        assert!(!Sim::new(5).extra_save().contains("fd="));
    }
}
