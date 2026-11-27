//! Where the soft clocks stand and how they lie (`clocks.rs` is what they do): the clearing,
//! the dead oak and its limbs, the stump and the fallen limb, the deer track to the lane
//! (`layout`), and how a dial lies draped over what holds it (`Dial::at`). The tile builds them
//! from this (`town/clocks.rs`), the wood keeps clear of them (`keeps_clear`), and
//! `render/clocks.rs` poses their hands.
use crate::math::{hash, smooth01, v3, V3};
use crate::roads::{self, P};
use std::f32::consts::{FRAC_PI_2, TAU};

/// The kind of place in network.txt.
pub(crate) const KIND: &str = "clocks";
/// No tree of the wood stands nearer the snag than this (the clearing).
pub(crate) const CLEAR: f32 = 9.5;
/// Nor nearer the deer track's line than this.
const TRACK_CLEAR: f32 = 1.3;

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
