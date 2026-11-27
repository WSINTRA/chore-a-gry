//! Stray dogs: little packs of one to three mongrels that live in the terraces and the estates
//! (Staithe Bank, Kiln Garth, Langrigg Rows, the estates' roads and their back alleys), trotting
//! the pavements and the back lanes, sniffing at bins and lamp posts, stopping to scratch or sit,
//! lying out flat in a sunny spot. They cross a road only when nothing is coming, bark at Ladjo
//! when he comes close (and keep a few metres off him), scatter when he runs at them and come back
//! when he has gone, and run alongside a horse and trap going by, barking, until they tire of it.
//! Traffic brakes for them; nothing ever hits them and they never touch anybody.
//!
//! They take nothing from the rest of the simulation: their own ids (`ID_BASE` up) and their own
//! dice (`Strays::rng`), so the traffic and the people are the same with them as without. They
//! come on and are let go only where the camera cannot see (`Sim::in_sight`), or at once when the
//! picture changes (a jump), and a story scene's set and road kept clear are cleared of them
//! (`story/director/sight.rs`, `Sim::strays_clear`). Posed by `render/strays.rs`.
use crate::math::{hash, wrap_angle, Rng};
use crate::roads::layout::Pattern;
use crate::roads::{self, add, left, mul, Class, Surface, P};
use crate::sim::{Driver, Fx, Sim};
use std::collections::VecDeque;
use std::sync::OnceLock;

/// The first id a stray dog gets: far above anything `Sim::id` hands out, below the sheep's.
pub(crate) const ID_BASE: u32 = 0x4000_0000;
/// How near the player a haunt's pack comes on, and how far off it is let go, metres.
const COME_ON: f32 = 200.0;
const LET_GO: f32 = 250.0;
/// How far apart two packs' haunts are, metres.
const HAUNT_GAP: f32 = 190.0;
/// How far a pack wanders from its haunt, metres.
const ROAM: f32 = 90.0;
/// A trot, a brisk trot across a road, flat out.
const TROT: f32 = 2.1;
const CROSS: f32 = 6.0;
const RUN: f32 = 7.6;
/// He is barked at nearer than this, and backed off from nearer than `KEEP`.
const BARK_R: f32 = 7.0;
const KEEP: f32 = 4.6;

/// The coats (`tex::STRAY_COATS`): a brindle lurcher-ish mongrel, a black-and-tan terrier cross,
/// a scruffy grey.
pub const COAT_BRINDLE: u8 = 0;
pub const COAT_TERRIER: u8 = 1;
pub const COAT_GREY: u8 = 2;

/// A stretch of back street a pack lives on.
#[derive(Clone, Copy, Debug)]
pub struct Haunt {
    pub(crate) e: u32,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) dogs: u8,
    pub(crate) seed: u32,
}

/// The roads a stray walks: terraced streets, estate roads and the back alleys.
fn roams(c: Class) -> bool {
    matches!(c, Class::Terrace | Class::Alley | Class::Estate)
}

/// Every haunt in the town, fixed by the map: a terraced street, an estate road or a back alley
/// in a district of terraces or an estate (never the town centre, the front or the docks, never
/// out in the fields), one every `HAUNT_GAP` metres or so.
pub fn haunts() -> &'static [Haunt] {
    static H: OnceLock<Vec<Haunt>> = OnceLock::new();
    H.get_or_init(|| {
        let n = roads::net();
        let lay = &n.layout;
        let mut cands = vec![];
        for (i, ed) in n.edges.iter().enumerate() {
            if !roams(ed.class) || ed.len - ed.ta - ed.tb < 24.0 {
                continue;
            }
            let (p, _) = ed.at(ed.len * 0.5);
            let Some(d) = lay.district_at(p) else { continue };
            if !matches!(lay.districts[d].pattern, Pattern::Terraces | Pattern::Estate | Pattern::Avenues) {
                continue;
            }
            if let Some(a) = lay.area_at(p) {
                if !matches!(lay.areas[a].kind.as_str(), "green" | "park" | "rec") {
                    continue;
                }
            }
            cands.push((hash(n.ekey(i as u32), 77, 9431), i as u32, p));
        }
        cands.sort_by_key(|c| c.0);
        let mut out: Vec<Haunt> = vec![];
        for (h, e, p) in cands {
            if out.iter().any(|o| (o.x - p[0]).hypot(o.z - p[1]) < HAUNT_GAP) {
                continue;
            }
            let dogs = [1u8, 2, 2, 3, 2, 1, 3, 2][(h >> 8) as usize % 8];
            out.push(Haunt { e, x: p[0], z: p[1], dogs, seed: h });
        }
        out
    })
}

/// What a dog is at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Trotting on (the leader along its way, the others after it).
    Trot,
    /// Nose down at a bin, a lamp post, the kerb.
    Sniff,
    /// Sat scratching an ear with a hind foot.
    Scratch,
    Sit,
    /// Flat out on its side in the sun.
    Lie,
    /// Sat at the kerb waiting for the road to be clear.
    Wait,
    /// Barking at him, a few metres off.
    Bark,
    /// Away from him flat out.
    Scatter,
    /// Sat off out of his way, watching, after scattering.
    Hide,
    /// Running alongside a horse and trap, barking.
    Chase,
    /// Trotting back to where it was (after a scatter or a chase).
    Back,
}

impl Act {
    pub fn key(self) -> &'static str {
        ["trot", "sniff", "scratch", "sit", "lie", "wait", "bark", "scatter", "hide", "chase", "back"][self as usize]
    }
}

/// Where a pack's leader is on its way: an edge, the side of it (1 left, -1 right of `a` to `b`,
/// 0 the middle of an alley), going towards `b` or not, metres along.
#[derive(Clone, Copy, Default, Debug)]
struct Way {
    e: u32,
    side: i8,
    fwd: bool,
    s: f32,
}

pub struct Stray {
    pub(crate) id: u32,
    pub(crate) coat: u8,
    pub(crate) scale: f32,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) h: f32,
    pub(crate) speed: f32,
    /// Stride count (as the coursing dog's, `animals::Runner`).
    pub(crate) stride: f32,
    pub(crate) act: Act,
    /// Seconds left at what it is at.
    t: f32,
    tx: f32,
    tz: f32,
    /// Where it comes back to after a scatter or a chase.
    home: (f32, f32),
    way: Way,
    /// Crossing a road now.
    crossing: bool,
    /// Seconds since it last barked (the pose's jerk of the head), and till it barks again.
    pub(crate) since_bark: f32,
    bark_cd: f32,
    /// What it is looking at, if anything.
    pub(crate) look: Option<(f32, f32)>,
    /// Seconds it has been on a carriageway, or in a building, without a break.
    pub(crate) off_t: f32,
    /// Times a vehicle's outline has been over it (`strays_hit`, which stays 0).
    pub(crate) hit: u32,
    /// How far behind the leader it keeps.
    gap: f32,
    /// The trap it is after.
    chase: u32,
    /// Where it was when last looked at, and for how long it has got nowhere since.
    was: (f32, f32),
    stuck_t: f32,
    /// Seconds since the pack last crossed a road, and whether all of it is off the road now:
    /// the leader goes over again only when it has been a while (no back and forth).
    crossed_t: f32,
    settled: bool,
    /// Seconds sat at the kerb waiting.
    waited: f32,
}

pub struct Pack {
    pub(crate) haunt: u16,
    pub(crate) dogs: Vec<Stray>,
    /// Where the leader has been (newest last), for the others to follow.
    trail: VecDeque<(f32, f32)>,
    chase_cd: f32,
    pub(crate) chases: u32,
    pub(crate) scatters: u32,
}

/// The town's stray dogs (`Sim::strays`).
pub struct Strays {
    pub(crate) packs: Vec<Pack>,
    pub(crate) rng: Rng,
    next: u32,
    manage_t: f32,
    /// Where he was last step, and how fast he has been going (smoothed), for a run at them.
    last: Option<(f32, f32)>,
    pv: (f32, f32),
    /// Haunts emptied by a story scene, and till when they stay empty.
    away: Vec<(u16, f32)>,
    time: f32,
    /// Dogs the camera saw last step, the newest id then, and where the camera was: dogs that
    /// come or go in view (`stray_pops`, which stays 0).
    seen: Vec<u32>,
    max: u32,
    cam: ([f32; 3], [f32; 3]),
    pub(crate) pops: u32,
    pub(crate) barks: u32,
    /// None about at all (a test's comparison run).
    pub(crate) off: bool,
    /// The picture changed since the dogs were last looked at (a jump, a story's cut that took
    /// dogs away at once): nothing that came or went then popped.
    new_picture: bool,
}

impl Default for Strays {
    fn default() -> Self {
        Strays { packs: vec![], rng: Rng(0x5d06_0001), next: ID_BASE, manage_t: 0.0, last: None, pv: (0.0, 0.0), away: vec![], time: 0.0, seen: vec![], max: 0, cam: ([0.0; 3], [0.0; 3]), pops: 0, barks: 0, off: false, new_picture: false }
    }
}

impl Strays {
    pub fn dogs(&self) -> impl Iterator<Item = &Stray> {
        self.packs.iter().flat_map(|p| p.dogs.iter())
    }
}

/// A point a stray walks on: the back half of the pavement (clear of cars half up on the flags),
/// beyond an estate road's grass verge, or the middle of a back alley.
/// Where the pavement runs round a turning head or into a junction's mouth, the point is moved
/// off the carriageway: further out from the road, or (an alley's middle) back along it.
fn walk_point(e: u32, s: f32, side: i8) -> P {
    let n = roads::net();
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let off = if side == 0 {
        0.0
    } else if c.pavement() > 0.0 {
        c.half() + c.verge() + c.pavement() * 0.7
    } else {
        c.half() + c.verge() * 0.5 + 0.6
    };
    let at = |s: f32, extra: f32| {
        let (p, d) = ed.at(s.clamp(0.0, ed.len));
        add(p, mul(left(d), side as f32 * (off + extra)))
    };
    let first = at(s, 0.0);
    if !on_carriageway(first[0], first[1]) {
        return first;
    }
    let inward = if s < ed.len * 0.5 { 1.0 } else { -1.0 };
    for k in 1..=6 {
        let p = if side == 0 { at(s + inward * k as f32 * 1.5, 0.0) } else { at(s, k as f32 * 0.9) };
        if !on_carriageway(p[0], p[1]) {
            return p;
        }
    }
    first
}

/// Is this on a road's carriageway where traffic runs (a junction's included)?
pub(crate) fn on_carriageway(x: f32, z: f32) -> bool {
    let n = roads::net();
    match n.surface(x, z) {
        (Surface::Carriageway | Surface::Median, Some(h)) => n.edges[h.edge as usize].class.traffic(),
        (Surface::Carriageway | Surface::Median, None) => true,
        _ => false,
    }
}

/// Does the straight way from one point to another cross a carriageway?
fn crosses(a: (f32, f32), b: (f32, f32)) -> bool {
    let d = (b.0 - a.0).hypot(b.1 - a.1);
    let k = (d / 1.2).ceil().max(1.0) as usize;
    (1..=k).any(|i| {
        let t = i as f32 / k as f32;
        on_carriageway(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    })
}

/// How much carriageway the straight way from one point to another goes over, metres.
fn road_across(a: (f32, f32), b: (f32, f32)) -> f32 {
    let d = (b.0 - a.0).hypot(b.1 - a.1);
    let k = (d / 0.8).ceil().max(1.0) as usize;
    (1..=k).filter(|i| {
        let t = *i as f32 / k as f32;
        on_carriageway(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }).count() as f32 * d / k as f32
}

/// The roam edge nearest a point, as a way on it (side from where the point is).
fn way_at(x: f32, z: f32) -> Option<Way> {
    let n = roads::net();
    let h = n.nearest_where(x, z, 30.0, |_, ed| roams(ed.class))?;
    let ed = &n.edges[h.edge as usize];
    let side = if ed.class == Class::Alley { 0 } else if h.off >= 0.0 { 1 } else { -1 };
    Some(Way { e: h.edge, side, fwd: true, s: h.s.clamp(ed.ta + 1.0, (ed.len - ed.tb - 1.0).max(ed.ta + 1.0)) })
}

/// What one dog of a pack goes by this step (`Sim::pack_step`): which it is (0 the leader), its
/// place on the leader's trail, and how the leader is.
struct DogCx {
    k: usize,
    follow: Option<(f32, f32)>,
    lead_pos: (f32, f32),
    lead_still: bool,
    lead_lies: bool,
    /// (the leader only) one behind has fallen back
    lagging: bool,
    home: (f32, f32),
    dt: f32,
}

/// The place on the leader's trail dog `k` keeps to: `gap` back along it, and never a place in
/// the road (on to the kerb the leader has reached).
fn trail_spot(pack: &Pack, k: usize, lead_pos: (f32, f32)) -> (f32, f32) {
    let gap = pack.dogs[k].gap;
    let mut acc = 0.0;
    let mut prev = lead_pos;
    let n = pack.trail.len();
    let mut at = 0;
    for (j, p) in pack.trail.iter().enumerate().rev() {
        acc += (p.0 - prev.0).hypot(p.1 - prev.1);
        prev = *p;
        at = j;
        if acc >= gap {
            break;
        }
    }
    let mut q = pack.trail.get(at).copied();
    while let Some(p) = q {
        if !on_carriageway(p.0, p.1) {
            break;
        }
        at += 1;
        q = if at < n { pack.trail.get(at).copied() } else { None };
    }
    q.unwrap_or(lead_pos)
}

/// A pack's dogs keep a little room between them.
fn pack_room(pack: &mut Pack, dt: f32) {
    let n_dogs = pack.dogs.len();
    for a in 0..n_dogs {
        for b in (a + 1)..n_dogs {
            let (dx, dz) = (pack.dogs[a].x - pack.dogs[b].x, pack.dogs[a].z - pack.dogs[b].z);
            let d = dx.hypot(dz);
            let room = 0.45 * (pack.dogs[a].scale + pack.dogs[b].scale);
            if d < room && d > 1e-3 {
                let push = (room - d) * 0.5 * (dt * 4.0).min(1.0);
                pack.dogs[a].x += dx / d * push;
                pack.dogs[a].z += dz / d * push;
                pack.dogs[b].x -= dx / d * push;
                pack.dogs[b].z -= dz / d * push;
            }
        }
    }
}

impl Sim {
    fn in_keep(&self, x: f32, z: f32, m: f32) -> bool {
        self.keep_clear.iter().any(|&(kx, kz, r)| (x - kx).hypot(z - kz) < r + m) || self.closed.iter().any(|&(cx, cz, r, only)| !only && (x - cx).hypot(z - cz) < r + m)
    }

    /// Is the road between two points clear for a dog to cross: nothing moving within ten metres
    /// of it, nothing coming within thirty-five, and nothing stood in the way itself?
    fn road_clear(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let m = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
        self.no_car_between(a, b) && !self.cars.iter().any(|c| {
            // (one stood still, waiting for them or at a junction, is no danger: they go round it)
            if c.asleep || c.speed() < 0.5 {
                return false;
            }
            let (dx, dz) = (m.0 - c.x, m.1 - c.z);
            let d = dx.hypot(dz);
            d < 10.0 || (d < 35.0 && dx * c.vx + dz * c.vz > 0.0)
        })
    }

    /// Is a vehicle standing or going over this point (with a little room round it)?
    fn car_at(&self, x: f32, z: f32) -> bool {
        self.cars.iter().any(|c| {
            if (c.x - x).abs() > 7.0 || (c.z - z).abs() > 7.0 {
                return false;
            }
            let sp = c.kind.spec();
            let (r, f) = c.to_local(x, z);
            r.abs() < sp.w * 0.5 + 0.3 && f.abs() < sp.len * 0.5 + 0.3
        })
    }

    /// Is the straight way from one point to another clear of the vehicles standing about?
    fn no_car_between(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let d = (b.0 - a.0).hypot(b.1 - a.1);
        let k = (d / 0.7).ceil().max(1.0) as usize;
        !(1..=k).any(|i| {
            let t = i as f32 / k as f32;
            self.car_at(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        })
    }

    /// In the sun: daylight, and nothing between the spot and the sun.
    fn sunny(&self, x: f32, z: f32) -> bool {
        let s = crate::sun::sun_at(self.hour);
        if s[1] < 0.25 {
            return false;
        }
        let o = nalgebra::Vector3::new(x, crate::world::ground_y(x, z) + 0.3, z);
        self.world.ray_boxes(o, nalgebra::Vector3::new(s[0], s[1], s[2]), 60.0).is_none()
    }

    /// Something worth a sniff near a point: a bin, a postbox, a bench, scrap left out, a lamp
    /// post or a bollard; where to stand nosing it.
    fn sniff_spot(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        use crate::world::PropKind::*;
        let mut best: Option<(f32, f32, f32)> = None;
        let mut try_at = |ox: f32, oz: f32| {
            let d = (ox - x).hypot(oz - z);
            if d < 7.0 && d > 0.3 && best.map_or(true, |b| d < b.2) {
                best = Some((ox, oz, d));
            }
        };
        for p in self.props.iter().filter(|p| matches!(p.kind, Bin | Postbox | Bench | Fridge | Washer | Cooker | Trolley)) {
            try_at(p.x, p.z);
        }
        if let Some(c) = self.world.cells.get(&crate::grid::cell_of(x, z)) {
            for t in c.colliders.iter().filter(|t| t.max_x - t.min_x < 0.6 && t.max_z - t.min_z < 0.6) {
                try_at((t.min_x + t.max_x) * 0.5, (t.min_z + t.max_z) * 0.5);
            }
        }
        let (ox, oz, d) = best?;
        let (sx, sz) = (ox + (x - ox) / d * 0.55, oz + (z - oz) / d * 0.55);
        (!on_carriageway(sx, sz) && !crosses((x, z), (sx, sz)) && !self.world.blocked(sx, sz, 0.2)).then_some((sx, sz))
    }

    /// The leader's next stretch: on along its side of the road, at the end on to another of
    /// the back streets that meet there (the near corner as a rule), now and then across to the
    /// other side; never further than `ROAM` from its haunt, nor into a story scene's ground.
    fn next_leg(&self, d: &mut Stray, home: (f32, f32), rng: &mut Rng) {
        let n = roads::net();
        let mut w = d.way;
        let ed = &n.edges[w.e as usize];
        let (lo, hi) = (ed.ta + 1.0, (ed.len - ed.tb - 1.0).max(ed.ta + 1.0));
        let at_end = if w.fwd { w.s >= hi - 0.5 } else { w.s <= lo + 0.5 };
        let far = |p: P| (p[0] - home.0).hypot(p[1] - home.1) > ROAM;
        if at_end {
            let node = &n.nodes[(if w.fwd { ed.b } else { ed.a }) as usize];
            let mut outs: Vec<(u32, bool)> = node.out.iter().copied().filter(|o| o.0 != w.e && roams(n.edges[o.0 as usize].class) && n.edges[o.0 as usize].len - n.edges[o.0 as usize].ta - n.edges[o.0 as usize].tb > 6.0).collect();
            // (not off the patch, nor into a scene)
            outs.retain(|o| {
                let e2 = &n.edges[o.0 as usize];
                let (p, _) = e2.at(e2.len * 0.5);
                !far(p) && !self.in_keep(p[0], p[1], 6.0)
            });
            if outs.is_empty() {
                w.fwd = !w.fwd;
            } else {
                let (e2, at_b) = outs[rng.idx(outs.len())];
                let nd = &n.edges[e2 as usize];
                let s2 = if at_b { nd.len - nd.tb - 1.0 } else { nd.ta + 1.0 };
                // the side nearest where it stands (round the corner), now and then the other
                let side = if nd.class == Class::Alley {
                    0
                } else {
                    let near = [1i8, -1].into_iter().min_by(|a, b| {
                        let pa = walk_point(e2, s2, *a);
                        let pb = walk_point(e2, s2, *b);
                        (pa[0] - d.x).hypot(pa[1] - d.z).total_cmp(&(pb[0] - d.x).hypot(pb[1] - d.z))
                    });
                    let near = near.unwrap_or(1);
                    let over = walk_point(e2, s2, -near);
                    if d.settled && d.crossed_t > 25.0 && rng.chance(0.15) && road_across((d.x, d.z), (over[0], over[1])) < 9.5 && self.no_car_between((d.x, d.z), (over[0], over[1])) { -near } else { near }
                };
                let p = walk_point(e2, s2, side);
                // (never a long way over a junction: back the way it came instead)
                if road_across((d.x, d.z), (p[0], p[1])) > 9.5 || !self.no_car_between((d.x, d.z), (p[0], p[1])) {
                    w.fwd = !w.fwd;
                } else {
                    d.way = Way { e: e2, side, fwd: !at_b, s: s2 };
                    (d.tx, d.tz) = (p[0], p[1]);
                    return;
                }
            }
        } else if ed.class != Class::Alley && d.settled && d.crossed_t > 25.0 && rng.chance(0.1) && {
            let o = walk_point(w.e, w.s, -w.side);
            self.no_car_between((d.x, d.z), (o[0], o[1])) && road_across((d.x, d.z), (o[0], o[1])) < 9.5
        } {
            // over to the other side
            w.side = -w.side;
            let p = walk_point(w.e, w.s, w.side);
            d.way = w;
            d.tx = p[0];
            d.tz = p[1];
            return;
        }
        let step = rng.range(6.0, 11.0);
        let ed = &n.edges[w.e as usize];
        let (lo, hi) = (ed.ta + 1.0, (ed.len - ed.tb - 1.0).max(ed.ta + 1.0));
        w.s = if w.fwd { (w.s + step).min(hi) } else { (w.s - step).max(lo) };
        let p = walk_point(w.e, w.s, w.side);
        // (not off the patch, nor into a scene, nor a long way along the road itself where the
        // pavement gives out round a turning head: back the way it came)
        if far(p) || self.in_keep(p[0], p[1], 4.0) || road_across((d.x, d.z), (p[0], p[1])) > 9.0 {
            w.fwd = !w.fwd;
            w.s = if w.fwd { (d.way.s + step).min(hi) } else { (d.way.s - step).max(lo) };
        }
        let p = walk_point(w.e, w.s, w.side);
        d.way = w;
        d.tx = p[0];
        d.tz = p[1];
    }

    /// Where a dog runs to when he runs at it: along its own side of the street, away from him.
    fn scatter_to(&self, d: &Stray, rng: &mut Rng) -> (f32, f32) {
        let n = roads::net();
        let (px, pz) = (self.player.x, self.player.z);
        let Some(w) = way_at(d.x, d.z) else {
            let (dx, dz) = (d.x - px, d.z - pz);
            let l = dx.hypot(dz).max(0.1);
            return (d.x + dx / l * 6.0, d.z + dz / l * 6.0);
        };
        let ed = &n.edges[w.e as usize];
        let (_, dir) = ed.at(w.s);
        let along = (d.x - px) * dir[0] + (d.z - pz) * dir[1];
        let sign = if along.abs() < 0.5 { rng.sign() } else { along.signum() };
        let (lo, hi) = (ed.ta + 1.0, (ed.len - ed.tb - 1.0).max(ed.ta + 1.0));
        let s = (w.s + sign * rng.range(20.0, 30.0)).clamp(lo, hi);
        let p = walk_point(w.e, s, w.side);
        (p[0], p[1])
    }

    /// A step away from him that keeps to the pavement or the alley: straight away if that is
    /// public ground, else along the street whichever way is further from him.
    fn back_off(&self, d: &Stray) -> (f32, f32) {
        let (px, pz) = (self.player.x, self.player.z);
        let (dx, dz) = (d.x - px, d.z - pz);
        let l = dx.hypot(dz).max(0.1);
        let ok = |x: f32, z: f32| !on_carriageway(x, z) && !self.world.blocked(x, z, 0.25);
        let (ax, az) = (d.x + dx / l * 1.5, d.z + dz / l * 1.5);
        if ok(ax, az) {
            return (ax, az);
        }
        if let Some(w) = way_at(d.x, d.z) {
            let ed = &roads::net().edges[w.e as usize];
            let (_, dir) = ed.at(w.s);
            let sign = if dx * dir[0] + dz * dir[1] >= 0.0 { 1.0 } else { -1.0 };
            return (d.x + dir[0] * sign * 1.5, d.z + dir[1] * sign * 1.5);
        }
        (d.x, d.z)
    }

    /// Where a dog runs alongside a trap: on its own side of the street, abreast of the horse.
    fn beside_trap(&self, d: &Stray, k: usize) -> Option<(f32, f32, f32)> {
        let c = self.cars.iter().find(|c| c.id == d.chase && c.is_trap())?;
        let n = roads::net();
        let w = way_at(d.x, d.z)?;
        let ed = &n.edges[w.e as usize];
        let h = n.nearest_where(c.x, c.z, 12.0, |e, _| e == w.e)?;
        let (_, dir) = ed.at(h.s);
        let ahead = if c.vx * dir[0] + c.vz * dir[1] >= 0.0 { 1.0 } else { -1.0 };
        let (lo, hi) = (ed.ta + 1.0, (ed.len - ed.tb - 1.0).max(ed.ta + 1.0));
        let s = (h.s + ahead * (1.2 - 1.4 * k as f32)).clamp(lo, hi);
        let p = walk_point(w.e, s, w.side);
        Some((p[0], p[1], c.speed()))
    }

    /// Moves a dog towards (`tx`, `tz`) at up to `top`: turns, eases its speed, goes round what
    /// stands in its way and never into a wall.
    fn dog_go(&self, d: &mut Stray, tx: f32, tz: f32, top: f32, dt: f32) {
        let (dx, dz) = (tx - d.x, tz - d.z);
        let dist = dx.hypot(dz);
        // (in the road it does not dawdle: flat out to the far kerb)
        let road = on_carriageway(d.x, d.z);
        let mut want = if dist < 0.3 { 0.0 } else if road { top } else { top.min(0.5 + dist * 2.2) };
        if dist > 0.3 {
            let mut a = dx.atan2(dz);
            // a feeler a stride ahead: round a wall or a post rather than into it
            let free = |a: f32| {
                let (x, z) = (d.x + a.sin() * 0.8, d.z + a.cos() * 0.8);
                !self.world.blocked(x, z, 0.22) && !self.car_at(x, z)
            };
            if !free(a) && dist > 0.9 {
                if let Some(b) = (1..=6).flat_map(|k| [k as f32 * 0.45, -(k as f32) * 0.45]).map(|o| a + o).find(|b| free(*b)) {
                    a = b;
                }
            }
            let err = wrap_angle(a - d.h);
            d.h += err.clamp(-7.0 * dt, 7.0 * dt);
            if err.abs() > 1.3 {
                want = want.min(0.6);
            }
        }
        d.speed += (want - d.speed).clamp(-14.0 * dt, if road || top >= CROSS { 16.0 } else { 9.0 } * dt);
        d.speed = d.speed.max(0.0);
        d.x += d.h.sin() * d.speed * dt;
        d.z += d.h.cos() * d.speed * dt;
        self.world.collide_circle(&mut d.x, &mut d.z, 0.26 * d.scale.max(0.6));
        let stride = (1.1 + (crate::animals::DOG_STRIDE - 1.1) * ((d.speed - 4.0) / 8.0).clamp(0.0, 1.0)) * d.scale;
        d.stride += d.speed * dt / stride;
    }

    /// Stands still facing a point.
    fn dog_face(d: &mut Stray, x: f32, z: f32, dt: f32) {
        d.speed = (d.speed - 10.0 * dt).max(0.0);
        d.x += d.h.sin() * d.speed * dt;
        d.z += d.h.cos() * d.speed * dt;
        let err = wrap_angle((x - d.x).atan2(z - d.z) - d.h);
        d.h += err.clamp(-5.0 * dt, 5.0 * dt);
    }

    /// One of a pack's dogs takes a breather of its own: a sniff, a scratch, a sit.
    fn idle(d: &mut Stray, rng: &mut Rng, lie: bool) {
        let r = rng.f();
        (d.act, d.t) = if lie {
            (Act::Lie, rng.range(12.0, 30.0))
        } else if r < 0.45 {
            (Act::Sniff, rng.range(1.5, 4.0))
        } else if r < 0.65 {
            (Act::Scratch, rng.range(1.8, 3.2))
        } else {
            (Act::Sit, rng.range(3.0, 8.0))
        };
    }

    fn pack_step(&self, pack: &mut Pack, rng: &mut Rng, pv: (f32, f32), barks: &mut Vec<(f32, f32, u8)>, dt: f32) {
        let (px, pz) = (self.player.x, self.player.z);
        let lx = pack.dogs[0].x;
        let lz = pack.dogs[0].z;
        if (lx - px).hypot(lz - pz) > COME_ON + 10.0 {
            for d in pack.dogs.iter_mut() {
                d.speed = 0.0;
            }
            return;
        }
        let on_foot = self.player.car.is_none() && !self.player.dead && self.player.rag.is_none();
        // (a story scene on: nobody barks at him or chases anything in front of its camera)
        let story = !self.keep_clear.is_empty() || self.story.stand_down;
        let home = {
            let h = &haunts()[pack.haunt as usize];
            (h.x, h.z)
        };
        pack.chase_cd -= dt;
        if on_foot {
            self.pack_run_at(pack, rng, pv);
        }
        self.pack_after_trap(pack, rng, story);
        if on_foot && !story {
            self.pack_bark_at(pack, rng);
        }
        // ---- each dog
        let n_dogs = pack.dogs.len();
        for k in 0..n_dogs {
            let lead_pos = (pack.dogs[0].x, pack.dogs[0].z);
            let cx = DogCx {
                k,
                follow: if k == 0 { None } else { Some(trail_spot(pack, k, lead_pos)) },
                lead_pos,
                lead_still: pack.dogs[0].speed < 0.3 && pack.dogs[0].act != Act::Trot,
                lead_lies: pack.dogs[0].act == Act::Lie,
                lagging: k == 0 && pack.dogs.iter().skip(1).any(|f| (f.x - lead_pos.0).hypot(f.z - lead_pos.1) > 11.0 && !matches!(f.act, Act::Scatter | Act::Hide | Act::Bark)),
                home,
                dt,
            };
            if k == 0 {
                let settled = pack.dogs.iter().all(|f| !f.crossing && !on_carriageway(f.x, f.z));
                let l = &mut pack.dogs[0];
                l.settled = settled;
                l.crossed_t += dt;
                if l.crossing {
                    l.crossed_t = 0.0;
                }
            }
            let d = &mut pack.dogs[k];
            self.dog_unstick(d, k, dt);
            d.since_bark += dt;
            d.look = None;
            d.t -= dt;
            match d.act {
                Act::Bark => self.dog_bark(d, &cx, rng, barks),
                Act::Scatter => self.dog_scatter(d, rng, dt),
                Act::Hide => self.dog_hide(d, dt),
                Act::Chase => self.dog_chase(d, k, rng, barks, dt),
                Act::Back => self.dog_back(d, &cx, rng),
                // ---- the leader: on its way, with its breathers
                Act::Trot if k == 0 => self.leader_trot(d, &cx, rng),
                Act::Wait if k == 0 => self.leader_wait(d, &cx, rng),
                Act::Sniff if k == 0 => self.leader_sniff(d, &cx, rng),
                _ if k == 0 => self.leader_rest(d, &cx, rng),
                // ---- the others: after the leader, loosely, with breathers of their own
                Act::Trot | Act::Wait => self.follower_trot(d, &cx, rng),
                _ => self.follower_rest(d, &cx, rng),
            }
        }
        // ---- the leader's trail
        let l = &pack.dogs[0];
        if pack.trail.back().map_or(true, |p| (p.0 - l.x).hypot(p.1 - l.z) > 0.7) {
            pack.trail.push_back((l.x, l.z));
            if pack.trail.len() > 40 {
                pack.trail.pop_front();
            }
        }
        // ---- never under a wheel, nor in anybody's way
        for d in pack.dogs.iter_mut() {
            self.dog_clear(d, dt);
            let off = on_carriageway(d.x, d.z) || self.world.inside_solid(d.x, d.z, 0.05);
            d.off_t = if off { d.off_t + dt } else { 0.0 };
        }
        pack_room(pack, dt);
    }

    /// He runs at them on foot: they scatter.
    fn pack_run_at(&self, pack: &mut Pack, rng: &mut Rng, pv: (f32, f32)) {
        let (px, pz) = (self.player.x, self.player.z);
        let psp = pv.0.hypot(pv.1);
        // (a sprint: his walk is a brisk 4.2 m/s, `moves::WALK`)
        let sprint = psp > 6.0;
        if !sprint {
            return;
        }
        let at = pack.dogs.iter().any(|d| {
            let (dx, dz) = (d.x - px, d.z - pz);
            let l = dx.hypot(dz);
            l < 10.0 && l > 0.01 && (dx * pv.0 + dz * pv.1) / (l * psp) > 0.6 && !matches!(d.act, Act::Scatter | Act::Hide)
        });
        if at {
            pack.scatters += 1;
            for d in pack.dogs.iter_mut() {
                if matches!(d.act, Act::Scatter | Act::Hide) {
                    continue;
                }
                d.home = (d.x, d.z);
                let (tx, tz) = self.scatter_to(d, rng);
                (d.tx, d.tz) = (tx, tz);
                d.act = Act::Scatter;
                d.t = 6.0;
                d.crossing = false;
            }
        }
    }

    /// A horse and trap going by on their street: after it.
    fn pack_after_trap(&self, pack: &mut Pack, rng: &mut Rng, story: bool) {
        let busy = pack.dogs.iter().any(|d| matches!(d.act, Act::Scatter | Act::Hide | Act::Bark | Act::Chase) || d.crossing);
        let free = !story && !busy && pack.chase_cd <= 0.0;
        if !free {
            return;
        }
        let lead = &pack.dogs[0];
        let lw = way_at(lead.x, lead.z);
        let n = roads::net();
        let trap = self.cars.iter().find(|c| {
            c.is_trap()
                && c.driver != Driver::None
                && !c.held
                && c.speed() > 1.5
                && (c.x - lead.x).hypot(c.z - lead.z) < 15.0
                && !self.in_keep(c.x, c.z, 4.0)
                && lw.is_some_and(|w| n.nearest_where(c.x, c.z, 8.0, |_, ed| ed.class.traffic()).is_some_and(|h| h.edge == w.e))
        });
        if let Some(c) = trap {
            pack.chases += 1;
            pack.chase_cd = rng.range(40.0, 80.0);
            let t = rng.range(4.5, 7.0);
            for d in pack.dogs.iter_mut() {
                d.home = (d.x, d.z);
                d.chase = c.id;
                d.act = Act::Chase;
                d.t = t;
                d.crossing = false;
            }
        }
    }

    /// He comes close on foot: barked at.
    fn pack_bark_at(&self, pack: &mut Pack, rng: &mut Rng) {
        let (px, pz) = (self.player.x, self.player.z);
        for d in pack.dogs.iter_mut() {
            let dp = (d.x - px).hypot(d.z - pz);
            if dp < BARK_R && !matches!(d.act, Act::Scatter | Act::Hide | Act::Chase) && !d.crossing {
                if d.act != Act::Bark {
                    d.bark_cd = rng.range(0.1, 0.5);
                }
                d.act = Act::Bark;
                d.t = 1.6;
            }
        }
    }

    /// Going nowhere for three seconds against a wall or a post: the leader takes another way
    /// from where it stands, and one behind makes straight for the leader. Stood in the road,
    /// whatever it was at: off it to the nearest pavement now.
    fn dog_unstick(&self, d: &mut Stray, k: usize, dt: f32) {
        let trying = matches!(d.act, Act::Trot | Act::Back | Act::Scatter) && (d.tx - d.x).hypot(d.tz - d.z) > 1.0;
        if (d.x - d.was.0).hypot(d.z - d.was.1) > 0.6 || !trying {
            d.was = (d.x, d.z);
            d.stuck_t = 0.0;
        } else {
            d.stuck_t += dt;
        }
        if d.off_t > 0.7 && on_carriageway(d.x, d.z) && !matches!(d.act, Act::Trot | Act::Back | Act::Scatter | Act::Chase) {
            d.act = Act::Trot;
            if k == 0 {
                if let Some(w) = way_at(d.x, d.z) {
                    d.way = Way { fwd: d.way.fwd, ..w };
                    let p = walk_point(w.e, w.s, w.side);
                    (d.tx, d.tz) = (p[0], p[1]);
                }
            }
            d.crossing = true;
        }
        if d.stuck_t > if on_carriageway(d.x, d.z) { 0.6 } else { 3.0 } {
            d.stuck_t = 0.0;
            if k == 0 {
                d.act = Act::Trot;
                d.crossing = false;
                if let Some(w) = way_at(d.x, d.z) {
                    // (the nearest way off the road clear of the cars, either side, a little
                    // along)
                    let mut best: Option<(f32, Way, P)> = None;
                    for side in [w.side, -w.side] {
                        for ds in [0.0f32, -3.0, 3.0, -6.0, 6.0] {
                            let ww = Way { s: w.s + ds, side, fwd: !d.way.fwd, e: w.e };
                            let p = walk_point(ww.e, ww.s, ww.side);
                            let l = (p[0] - d.x).hypot(p[1] - d.z);
                            if self.no_car_between((d.x, d.z), (p[0], p[1])) && best.as_ref().map_or(true, |b| l < b.0) {
                                best = Some((l, ww, p));
                            }
                        }
                    }
                    let (ww, p) = best.map_or((Way { fwd: !d.way.fwd, ..w }, walk_point(w.e, w.s, w.side)), |b| (b.1, b.2));
                    d.way = ww;
                    (d.tx, d.tz) = (p[0], p[1]);
                }
            }
        }
    }

    /// `Act::Bark`: at him, backing off if he is too close, then back to where it was.
    fn dog_bark(&self, d: &mut Stray, cx: &DogCx, rng: &mut Rng, barks: &mut Vec<(f32, f32, u8)>) {
        let (px, pz) = (self.player.x, self.player.z);
        let dt = cx.dt;
        d.look = Some((px, pz));
        let dp = (d.x - px).hypot(d.z - pz);
        if dp < KEEP {
            let (tx, tz) = self.back_off(d);
            self.dog_go(d, tx, tz, 2.6, dt);
        } else {
            Self::dog_face(d, px, pz, dt);
        }
        d.bark_cd -= dt;
        if d.bark_cd <= 0.0 {
            d.bark_cd = rng.range(0.45, 1.3);
            d.since_bark = 0.0;
            barks.push((d.x, d.z, d.coat));
        }
        if d.t <= 0.0 {
            d.act = Act::Back;
            d.home = if cx.k == 0 { let p = walk_point(d.way.e, d.way.s, d.way.side); (p[0], p[1]) } else { cx.lead_pos };
        }
    }

    /// `Act::Scatter`: flat out to where it is going, then hides.
    fn dog_scatter(&self, d: &mut Stray, rng: &mut Rng, dt: f32) {
        let (tx, tz) = (d.tx, d.tz);
        self.dog_go(d, tx, tz, RUN, dt);
        if (tx - d.x).hypot(tz - d.z) < 0.8 || d.t <= 0.0 {
            d.act = Act::Hide;
            d.t = rng.range(7.0, 13.0);
        }
    }

    /// `Act::Hide`: watching him till it is time to go back.
    fn dog_hide(&self, d: &mut Stray, dt: f32) {
        let (px, pz) = (self.player.x, self.player.z);
        d.look = Some((px, pz));
        Self::dog_face(d, px, pz, dt);
        if d.t <= 0.0 {
            d.act = Act::Back;
        }
    }

    /// `Act::Chase`: alongside the trap, barking, till it gets away or they have run far enough.
    fn dog_chase(&self, d: &mut Stray, k: usize, rng: &mut Rng, barks: &mut Vec<(f32, f32, u8)>, dt: f32) {
        match self.beside_trap(d, k) {
            Some((tx, tz, sp)) if (tx - d.x).hypot(tz - d.z) < 16.0 && (d.x - d.home.0).hypot(d.z - d.home.1) < 50.0 && d.t > 0.0 => {
                d.look = self.cars.iter().find(|c| c.id == d.chase).map(|c| (c.x, c.z));
                self.dog_go(d, tx, tz, (sp + 2.5).min(8.5), dt);
                d.bark_cd -= dt;
                if d.bark_cd <= 0.0 {
                    d.bark_cd = rng.range(0.35, 0.8);
                    d.since_bark = 0.0;
                    barks.push((d.x, d.z, d.coat));
                }
            }
            // it has got away from them, or they have run far enough: give it up
            _ => {
                d.act = Act::Back;
                d.chase = 0;
            }
        }
    }

    /// `Act::Back`: to where it was (the leader) or to its place behind the leader, then on.
    fn dog_back(&self, d: &mut Stray, cx: &DogCx, rng: &mut Rng) {
        let dt = cx.dt;
        let (tx, tz) = if cx.k == 0 { d.home } else { cx.follow.unwrap_or(cx.lead_pos) };
        let blocked = crosses((d.x, d.z), (tx, tz)) && !on_carriageway(d.x, d.z) && !self.road_clear((d.x, d.z), (tx, tz));
        if blocked {
            Self::dog_face(d, tx, tz, dt);
        } else {
            let top = if on_carriageway(d.x, d.z) || crosses((d.x, d.z), (tx, tz)) { CROSS } else { TROT + 0.6 };
            self.dog_go(d, tx, tz, top, dt);
        }
        if (tx - d.x).hypot(tz - d.z) < 1.0 {
            d.act = Act::Trot;
            if cx.k == 0 {
                if let Some(w) = way_at(d.x, d.z) {
                    d.way = Way { fwd: d.way.fwd, ..w };
                }
                self.next_leg(d, cx.home, rng);
            }
        }
    }

    /// The leader's `Act::Trot`: along its way, over a road when it is clear, and at the end of
    /// a leg a breather or the next leg.
    fn leader_trot(&self, d: &mut Stray, cx: &DogCx, rng: &mut Rng) {
        let (dt, lagging, home) = (cx.dt, cx.lagging, cx.home);
        let (tx, tz) = (d.tx, d.tz);
        if !d.crossing && crosses((d.x, d.z), (tx, tz)) {
            // (already in the road: on over, never stood waiting in it)
            if on_carriageway(d.x, d.z) || self.road_clear((d.x, d.z), (tx, tz)) && !lagging {
                d.crossing = true;
            } else {
                d.act = Act::Wait;
                d.t = 0.5;
                d.waited = 0.0;
            }
        }
        if d.act == Act::Trot {
            self.dog_go(d, tx, tz, if d.crossing { CROSS } else { TROT }, dt);
            if (tx - d.x).hypot(tz - d.z) < 0.6 {
                d.crossing = false;
                let r = rng.f();
                if lagging {
                    (d.act, d.t) = (Act::Sniff, rng.range(1.5, 3.0));
                } else if r < 0.16 {
                    match self.sniff_spot(d.x, d.z) {
                        Some((sx, sz)) => {
                            (d.tx, d.tz) = (sx, sz);
                            (d.act, d.t) = (Act::Sniff, rng.range(2.5, 5.0));
                        }
                        None => self.next_leg(d, home, rng),
                    }
                } else if r < 0.22 {
                    (d.act, d.t) = (Act::Scratch, rng.range(1.8, 3.2));
                } else if r < 0.28 {
                    (d.act, d.t) = (Act::Sit, rng.range(4.0, 9.0));
                } else if r < 0.34 && self.sunny(d.x, d.z) {
                    (d.act, d.t) = (Act::Lie, rng.range(15.0, 35.0));
                } else {
                    self.next_leg(d, home, rng);
                }
            }
        }
    }

    /// The leader's `Act::Wait`: at the kerb till the road is clear (or for good, then on along
    /// its own side).
    fn leader_wait(&self, d: &mut Stray, cx: &DogCx, rng: &mut Rng) {
        let dt = cx.dt;
        let (tx, tz) = (d.tx, d.tz);
        Self::dog_face(d, tx, tz, dt);
        d.waited += dt;
        if d.waited > 10.0 {
            // (a car stood in the way for good: it goes on along its own side)
            d.waited = 0.0;
            d.act = Act::Trot;
            if let Some(w) = way_at(d.x, d.z) {
                d.way = Way { fwd: !d.way.fwd, ..w };
            }
            self.next_leg(d, cx.home, rng);
        } else if d.t <= 0.0 {
            if self.road_clear((d.x, d.z), (tx, tz)) && !cx.lagging {
                d.act = Act::Trot;
                d.crossing = true;
            } else {
                d.t = 0.4;
            }
        }
    }

    /// The leader's `Act::Sniff`: to the spot, nose down, then on.
    fn leader_sniff(&self, d: &mut Stray, cx: &DogCx, rng: &mut Rng) {
        let dt = cx.dt;
        let (tx, tz) = (d.tx, d.tz);
        if (tx - d.x).hypot(tz - d.z) > 0.4 {
            self.dog_go(d, tx, tz, 1.4, dt);
        } else {
            Self::dog_face(d, tx + d.h.sin(), tz + d.h.cos(), dt);
        }
        if d.t <= 0.0 && !cx.lagging {
            d.act = Act::Trot;
            if let Some(w) = way_at(d.x, d.z) {
                d.way = Way { fwd: d.way.fwd, ..w };
            }
            self.next_leg(d, cx.home, rng);
        }
    }

    /// The leader sat, scratching or lying: till its time is up, then on.
    fn leader_rest(&self, d: &mut Stray, cx: &DogCx, rng: &mut Rng) {
        let (hx, hz) = (d.x + d.h.sin(), d.z + d.h.cos());
        Self::dog_face(d, hx, hz, cx.dt);
        if d.t <= 0.0 {
            d.act = Act::Trot;
            self.next_leg(d, cx.home, rng);
        }
    }

    /// One behind trotting or waiting: after the leader, over a road only when it is clear, and a
    /// breather of its own when it has caught up with a leader stood still.
    fn follower_trot(&self, d: &mut Stray, cx: &DogCx, rng: &mut Rng) {
        let dt = cx.dt;
        let (tx, tz) = cx.follow.unwrap_or(cx.lead_pos);
        (d.tx, d.tz) = (tx, tz);
        let dist = (tx - d.x).hypot(tz - d.z);
        let cross = crosses((d.x, d.z), (tx, tz));
        let on_road = on_carriageway(d.x, d.z);
        if cross && !on_road && !d.crossing && !self.road_clear((d.x, d.z), (tx, tz)) {
            d.act = Act::Wait;
            Self::dog_face(d, tx, tz, dt);
        } else {
            d.act = Act::Trot;
            d.crossing = cross || on_road;
            let top = if d.crossing { CROSS } else if dist > 6.0 { 4.4 } else { TROT + 0.4 };
            self.dog_go(d, tx, tz, top, dt);
            if dist < 0.9 && cx.lead_still {
                d.crossing = false;
                Self::idle(d, rng, cx.lead_lies && self.sunny(d.x, d.z));
            }
        }
    }

    /// One behind sniffing, scratching, sat or lying where it is till the leader moves on.
    fn follower_rest(&self, d: &mut Stray, cx: &DogCx, rng: &mut Rng) {
        let (tx, tz) = cx.follow.unwrap_or(cx.lead_pos);
        (d.tx, d.tz) = (tx, tz);
        let dist = (tx - d.x).hypot(tz - d.z);
        let (hx, hz) = (d.x + d.h.sin(), d.z + d.h.cos());
        Self::dog_face(d, hx, hz, cx.dt);
        if dist > 2.5 || (d.t <= 0.0 && !cx.lead_still) {
            d.act = Act::Trot;
        } else if d.t <= 0.0 {
            Self::idle(d, rng, cx.lead_lies && self.sunny(d.x, d.z));
        }
    }

    /// Out of the way of every vehicle (it hops aside from one coming at it, and is never under
    /// one: `hit` counts the times it was), of the people and of him.
    fn dog_clear(&self, d: &mut Stray, dt: f32) {
        for c in &self.cars {
            let sp = c.kind.spec();
            let (r, f) = c.to_local(d.x, d.z);
            let (hl, hw) = (sp.len * 0.5 + 0.35, sp.w * 0.5 + 0.35);
            let fwd = c.fwd();
            // coming at it: off to the side it is on
            if fwd.abs() > 0.5 && r.abs() < hw + 0.3 {
                let ahead = f * fwd.signum();
                if ahead > hl - 0.5 && ahead < hl + fwd.abs() * 0.9 {
                    let side = if r >= 0.0 { 1.0 } else { -1.0 };
                    let (x, z) = c.local(r + side * 5.0 * dt, f);
                    (d.x, d.z) = (x, z);
                }
            }
            let (r, f) = c.to_local(d.x, d.z);
            if r.abs() < hw && f.abs() < hl {
                if r.abs() < sp.w * 0.5 && f.abs() < sp.len * 0.5 {
                    d.hit += 1;
                }
                // out by the nearest side
                let (x, z) = if hw - r.abs() < hl - f.abs() { c.local(r.signum() * hw + if r == 0.0 { hw } else { 0.0 }, f) } else { c.local(r, f.signum() * hl) };
                (d.x, d.z) = (x, z);
            }
        }
        let mut push = |ox: f32, oz: f32, rr: f32| {
            let (dx, dz) = (d.x - ox, d.z - oz);
            let l = dx.hypot(dz);
            if l < rr && l > 1e-3 {
                d.x = ox + dx / l * rr;
                d.z = oz + dz / l * rr;
            }
        };
        for h in self.humans.iter().filter(|h| !h.dead && h.rag.is_none()) {
            push(h.x, h.z, 0.6);
        }
        if self.player.car.is_none() {
            push(self.player.x, self.player.z, 0.65);
        }
        self.world.collide_circle(&mut d.x, &mut d.z, 0.26 * d.scale.max(0.6));
    }

    /// The pack of a haunt put down on its street, if there is room out of sight (or the
    /// picture has just changed, `fresh`).
    fn pack_at(&self, st: &mut Strays, k: usize, fresh: bool) -> Option<Pack> {
        (0..3).find_map(|_| self.pack_try(st, k, fresh))
    }

    fn pack_try(&self, st: &mut Strays, k: usize, fresh: bool) -> Option<Pack> {
        let h = haunts()[k];
        let n = roads::net();
        let ed = &n.edges[h.e as usize];
        let (lo, hi) = (ed.ta + 4.0, ed.len - ed.tb - 4.0);
        if hi <= lo {
            return None;
        }
        let rng = &mut st.rng;
        let s0 = rng.range(lo, hi);
        let side: i8 = if ed.class == Class::Alley { 0 } else if rng.chance(0.5) { 1 } else { -1 };
        let fwd = rng.chance(0.5);
        let (px, pz) = (self.player.x, self.player.z);
        let mut dogs = vec![];
        let mut trail = VecDeque::new();
        for i in 0..h.dogs as usize {
            let back = if i == 0 { 0.0 } else { 1.0 + 1.9 * i as f32 };
            let s = (s0 + if fwd { -back } else { back }).clamp(ed.ta + 1.0, ed.len - ed.tb - 1.0);
            let p = walk_point(h.e, s, side);
            let (mut x, mut z) = (p[0], p[1]);
            self.world.collide_circle(&mut x, &mut z, 0.3);
            if !self.world.cells.contains_key(&crate::grid::cell_of(x, z))
                || (x - px).hypot(z - pz) < if fresh { 6.0 } else { 25.0 }
                || (!fresh && self.in_sight(x, z, 1.5))
                || self.in_keep(x, z, 6.0)
                || on_carriageway(x, z)
                || self.world.inside_solid(x, z, 0.05)
            {
                return None;
            }
            let coat = ((h.seed >> (12 + 3 * i)) % 3) as u8;
            let scale = match coat {
                COAT_BRINDLE => 0.94,
                COAT_TERRIER => 0.66,
                _ => 0.84,
            } + ((h.seed >> (20 + 2 * i)) % 5) as f32 * 0.012;
            let heading = {
                let (_, d) = ed.at(s);
                if fwd { d[0].atan2(d[1]) } else { (-d[0]).atan2(-d[1]) }
            };
            st.next += 1;
            let r = &mut st.rng;
            dogs.push(Stray {
                id: st.next,
                coat,
                scale,
                x,
                z,
                h: heading,
                speed: 0.0,
                stride: r.f(),
                act: Act::Trot,
                t: 0.0,
                tx: x,
                tz: z,
                home: (x, z),
                way: Way { e: h.e, side, fwd, s },
                crossing: false,
                since_bark: 9.0,
                bark_cd: 0.0,
                look: None,
                off_t: 0.0,
                hit: 0,
                gap: 1.6 + 2.0 * i as f32 + r.range(-0.4, 0.6),
                chase: 0,
                was: (x, z),
                stuck_t: 0.0,
                crossed_t: 99.0,
                settled: true,
                waited: 0.0,
            });
        }
        for d in dogs.iter().rev() {
            trail.push_back((d.x, d.z));
        }
        Some(Pack { haunt: k as u16, dogs, trail, chase_cd: 0.0, chases: 0, scatters: 0 })
    }

    /// Packs come on round him and are let go behind him, out of sight.
    fn strays_manage(&self, st: &mut Strays, fresh: bool) {
        let (px, pz) = (self.player.x, self.player.z);
        let unseen = |x: f32, z: f32| fresh || !self.in_sight(x, z, 1.5);
        let loaded = |x: f32, z: f32| self.world.cells.contains_key(&crate::grid::cell_of(x, z));
        let time = st.time;
        let mut away = vec![];
        st.packs.retain(|p| {
            let gone = p.dogs.iter().all(|d| ((d.x - px).hypot(d.z - pz) > LET_GO || !loaded(d.x, d.z)) && unseen(d.x, d.z));
            // (a story scene's ground: they go as soon as nobody sees, and stay away a while)
            let story = p.dogs.iter().any(|d| self.in_keep(d.x, d.z, 2.0)) && p.dogs.iter().all(|d| unseen(d.x, d.z));
            if story {
                away.push((p.haunt, time + 45.0));
            }
            !(gone || story)
        });
        st.away.retain(|a| a.1 > time);
        st.away.extend(away);
        for (k, h) in haunts().iter().enumerate() {
            if (h.x - px).hypot(h.z - pz) > COME_ON || st.packs.iter().any(|p| p.haunt as usize == k) || st.away.iter().any(|a| a.0 as usize == k) {
                continue;
            }
            if let Some(p) = self.pack_at(st, k, fresh) {
                st.packs.push(p);
            }
        }
    }

    /// The stray dogs' step (after the people and the traffic, from `update_animals`).
    pub(crate) fn update_strays(&mut self, dt: f32) {
        if self.strays.off {
            return;
        }
        let mut st = std::mem::take(&mut self.strays);
        st.time += dt;
        let (px, pz) = (self.player.x, self.player.z);
        let fresh = st.last.map_or(true, |(lx, lz)| (px - lx).hypot(pz - lz) > 30.0);
        // (a step faster than anybody runs is a jump, a `tp`: not a run at them)
        let step = st.last.map_or((0.0, 0.0), |(lx, lz)| ((px - lx) / dt, (pz - lz) / dt));
        if !fresh && step.0.hypot(step.1) < 14.0 {
            let k = (dt * 8.0).min(1.0);
            st.pv.0 += (step.0 - st.pv.0) * k;
            st.pv.1 += (step.1 - st.pv.1) * k;
        } else {
            st.pv = (0.0, 0.0);
        }
        st.last = Some((px, pz));
        st.manage_t -= dt;
        if st.manage_t <= 0.0 || fresh {
            st.manage_t = 0.5;
            st.new_picture |= fresh;
            self.strays_manage(&mut st, fresh);
        }
        let mut barks = vec![];
        let pv = st.pv;
        {
            let Strays { packs, rng, .. } = &mut st;
            for p in packs.iter_mut() {
                self.pack_step(p, rng, pv, &mut barks, dt);
            }
        }
        // a bark where the dog is: louder near, and from its side of him (`Fx::SoundAt`)
        let (cp, ct) = (self.cam.pos, self.cam.target);
        let (fx_, fz_) = (ct.x - cp.x, ct.z - cp.z);
        let fl = fx_.hypot(fz_).max(1e-3);
        for (x, z, coat) in barks {
            let d = (x - px).hypot(z - pz);
            let vol = (1.0 - d / 90.0).max(0.0).powi(2);
            if vol > 0.03 {
                // the camera's right is (-fz, fx)
                let (dx, dz) = (x - cp.x, z - cp.z);
                let dl = dx.hypot(dz).max(1e-3);
                let pan = ((dx * -fz_ + dz * fx_) / (dl * fl)).clamp(-1.0, 1.0) * -1.0;
                st.barks += 1;
                self.fx.push(Fx::SoundAt { name: if coat == COAT_TERRIER { "yap" } else { "bark" }, vol, pan });
            }
        }
        self.strays = st;
        self.watch_strays();
    }

    /// Counts dogs that come or go while the camera can see where they are (`stray_pops`):
    /// as `watch_traps` does for the traps.
    fn watch_strays(&mut self) {
        let (pos, target, _) = self.view.unwrap_or((self.cam.pos, self.cam.target, self.cam.fov));
        let (p0, t0) = self.strays.cam;
        let v = |a: [f32; 3]| nalgebra::Vector3::new(a[0], a[1], a[2]);
        let (p0, t0) = (v(p0), v(t0));
        let cut = (pos - p0).norm() > 6.0 || ((target - pos).normalize() - (t0 - p0).normalize()).norm() > 0.35 || std::mem::take(&mut self.strays.new_picture);
        self.strays.cam = ([pos.x, pos.y, pos.z], [target.x, target.y, target.z]);
        let ids: Vec<(u32, bool)> = self.strays.dogs().map(|d| (d.id, self.in_sight(d.x, d.z, 1.0))).collect();
        let mut pops = 0;
        for id in std::mem::take(&mut self.strays.seen) {
            if !cut && !ids.iter().any(|d| d.0 == id) {
                pops += 1;
            }
        }
        let max = self.strays.max;
        for &(id, s) in &ids {
            if s {
                if id > max && max > 0 && !cut {
                    pops += 1;
                }
                self.strays.seen.push(id);
            }
        }
        self.strays.pops += pops;
        self.strays.max = ids.iter().map(|d| d.0).max().unwrap_or(0).max(max);
    }

    /// STORY HOOK: a scene's set and the road it keeps clear lose their strays (out of sight,
    /// or `all` at once: the picture has changed), and their haunts stay empty a while.
    pub(crate) fn strays_clear(&mut self, pts: &[(f32, f32)], r: f32, all: bool) {
        let mut st = std::mem::take(&mut self.strays);
        let time = st.time;
        let mut away = vec![];
        let mut new_picture = false;
        st.packs.retain(|p| {
            let hit = p.dogs.iter().any(|d| self.in_closed(d.x, d.z) || pts.iter().any(|q| (d.x - q.0).hypot(d.z - q.1) < r));
            let go = hit && (all || p.dogs.iter().all(|d| !self.in_sight(d.x, d.z, 1.0)));
            if go && all {
                new_picture = true;
            }
            if go {
                away.push((p.haunt, time + 45.0));
            }
            !go
        });
        st.away.extend(away);
        st.new_picture |= new_picture;
        self.strays = st;
    }

    /// Whether a vehicle at this point ahead must wait for a dog (`car_ai`'s look ahead).
    pub(crate) fn stray_in(&self, check: impl Fn(f32, f32) -> bool) -> bool {
        self.strays.dogs().any(|d| check(d.x, d.z))
    }

    /// Harness (`strays ...`, harness/docs/animals.md).
    pub(crate) fn strays_command(&mut self, args: &[&str]) {
        let (px, pz) = (self.player.x, self.player.z);
        let nearest = |s: &Sim| -> Option<usize> { (0..s.strays.packs.len()).min_by(|a, b| { let d = |i: &usize| (s.strays.packs[*i].dogs[0].x - px).hypot(s.strays.packs[*i].dogs[0].z - pz); d(a).total_cmp(&d(b)) }) };
        match args.first().copied().unwrap_or("") {
            // the nearest pack's leader crosses to the other side of its street now (when the
            // road is clear)
            "cross" => {
                if let Some(i) = nearest(self) {
                    let d = &mut self.strays.packs[i].dogs[0];
                    // (straight over from where it stands)
                    if let Some(w) = way_at(d.x, d.z) {
                        d.way = Way { fwd: d.way.fwd, ..w };
                    }
                    if d.way.side != 0 {
                        d.way.side = -d.way.side;
                        let p = walk_point(d.way.e, d.way.s, d.way.side);
                        (d.tx, d.tz) = (p[0], p[1]);
                        d.act = Act::Trot;
                        d.crossing = false;
                    }
                }
            }
            // the nearest pack sits, lies, sniffs, scratches where it is, or trots on
            "sit" | "lie" | "sniff" | "scratch" | "trot" => {
                let act = match args[0] {
                    "sit" => Act::Sit,
                    "lie" => Act::Lie,
                    "sniff" => Act::Sniff,
                    "scratch" => Act::Scratch,
                    _ => Act::Trot,
                };
                if let Some(i) = nearest(self) {
                    for d in self.strays.packs[i].dogs.iter_mut() {
                        d.act = act;
                        d.t = 12.0;
                        (d.tx, d.tz) = (d.x, d.z);
                    }
                    if act == Act::Trot {
                        let home = { let h = &haunts()[self.strays.packs[i].haunt as usize]; (h.x, h.z) };
                        let mut rng = Rng(0x7e57_0001);
                        let mut lead = self.strays.packs[i].dogs.remove(0);
                        self.next_leg(&mut lead, home, &mut rng);
                        self.strays.packs[i].dogs.insert(0, lead);
                    }
                }
            }
            // him stood on their pavement `dist` m (9) along from the nearest pack's leader,
            // facing it, so that he walks up to them with W
            "meet" => {
                let Some(i) = nearest(self) else { return };
                let d = &self.strays.packs[i].dogs[0];
                let Some(w) = way_at(d.x, d.z) else { return };
                let n = roads::net();
                let ed = &n.edges[w.e as usize];
                let dist = args.get(1).and_then(|v| v.parse::<f32>().ok()).unwrap_or(9.0);
                let (lo, hi) = (ed.ta + 1.0, ed.len - ed.tb - 1.0);
                let s = if w.s + dist <= hi { w.s + dist } else { (w.s - dist).max(lo) };
                // (along the street from it, exactly `dist` off, out of any wall)
                let q = walk_point(w.e, s, w.side);
                let (dx, dz) = (d.x, d.z);
                let l = (q[0] - dx).hypot(q[1] - dz).max(0.1);
                let (mut x, mut z) = (dx + (q[0] - dx) / l * dist, dz + (q[1] - dz) / l * dist);
                self.world.collide_circle(&mut x, &mut z, 0.4);
                let p = [x, z];
                let h = (dx - p[0]).atan2(dz - p[1]);
                self.stand(p[0], p[1], h);
                // (the follow camera behind him, as `goto` leaves it, so that W walks him at them)
                self.cam.yaw = h;
            }
            // a vehicle (`car`: a hatchback, `trap`: a horse and trap) sent along the nearest
            // pack's street towards them from 40 m off, on the near side of the road
            "car" | "trap" => {
                let Some(i) = nearest(self) else { return };
                let d = &self.strays.packs[i].dogs[0];
                let Some(w) = way_at(d.x, d.z) else { return };
                let n = roads::net();
                // (the traffic road they are beside: their own, or the street an alley meets)
                let Some(h) = n.nearest_where(d.x, d.z, 14.0, |_, ed| ed.class.traffic()) else { return };
                let _ = w;
                let ed = &n.edges[h.edge as usize];
                let dist = args.get(1).and_then(|v| v.parse::<f32>().ok()).unwrap_or(40.0);
                // towards them along the lane on their side
                let fwd = h.off >= 0.0;
                let s = if fwd { h.s - dist } else { h.s + dist }.clamp(ed.ta + 2.0, ed.len - ed.tb - 2.0);
                let (p, hd) = n.lane(h.edge, s, fwd);
                let trap = args[0] == "trap";
                let kind = if trap { crate::sim::CarKind::Trap } else { crate::sim::CarKind::Hatch };
                let id = self.spawn_car(kind, p[0], p[1], hd, if trap { 1 } else { crate::sim::CAR_COLORS[5] });
                let (from, to) = if fwd { (ed.a, ed.b) } else { (ed.b, ed.a) };
                let next = n.nodes[to as usize].out.iter().map(|o| n.edges[o.0 as usize].other(to)).find(|k| *k != from).unwrap_or(from);
                if let Some(c) = self.car_mut(id) {
                    c.driver = Driver::Ai;
                    c.hb = false;
                    c.pristine = false;
                    let v0 = if trap { 4.5 } else { 8.0 };
                    c.vx = hd.sin() * v0;
                    c.vz = hd.cos() * v0;
                    c.ai = Some(crate::sim::Ai { fi: from as i32, ti: to as i32, ni: next as i32, ..Default::default() });
                }
            }
            _ => {}
        }
    }

    /// Harness: where to stand to look at the nearest stray dogs' haunt (`goto strays`): on its
    /// street, eighteen metres along from its middle, looking along it.
    pub fn stray_stand(&self) -> Option<(f32, f32, f32)> {
        let (px, pz) = (self.player.x, self.player.z);
        let h = haunts().iter().min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)))?;
        let n = roads::net();
        let ed = &n.edges[h.e as usize];
        let s = (ed.len * 0.5 + 18.0).min(ed.len - ed.tb - 1.0);
        let side = if ed.class == Class::Alley { 0 } else { 1 };
        let p = walk_point(h.e, s, side);
        Some((p[0], p[1], (h.x - p[0]).atan2(h.z - p[1])))
    }

    /// Snapshot fields (`Strays` feature).
    pub(crate) fn strays_snapshot(&self) -> String {
        let (px, pz) = (self.player.x, self.player.z);
        let st = &self.strays;
        let near = st.dogs().map(|d| (d.x - px).hypot(d.z - pz)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m });
        let nearest = st.dogs().min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)));
        format!(
            ",\"strays\":{},\"stray_dist\":{:.1},\"strays_off\":{},\"strays_hit\":{},\"stray_pops\":{},\"stray_act\":\"{}\",\"strays_barking\":{},\"strays_chasing\":{},\"strays_moving\":{},\"stray_barks\":{},\"stray_scatters\":{},\"stray_chases\":{}",
            st.dogs().count(),
            near,
            st.dogs().filter(|d| d.off_t > 2.0).count(),
            st.dogs().map(|d| d.hit).sum::<u32>(),
            st.pops,
            nearest.map_or("", |d| d.act.key()),
            st.dogs().filter(|d| d.act == Act::Bark).count(),
            st.dogs().filter(|d| d.act == Act::Chase).count(),
            st.dogs().filter(|d| d.speed > 0.3).count(),
            st.barks,
            st.packs.iter().map(|p| p.scatters).sum::<u32>(),
            st.packs.iter().map(|p| p.chases).sum::<u32>(),
        )
    }
}

/// The snapshot fields the `Strays` feature adds.
pub(crate) const SNAPSHOT_KEYS: &[&str] = &["strays", "stray_dist", "strays_off", "strays_hit", "stray_pops", "stray_act", "strays_barking", "strays_chasing", "strays_moving", "stray_barks", "stray_scatters", "stray_chases"];

/// The shell's handle on the stray dogs (`feature::Feature`).
pub(crate) struct StrayDogs;

impl crate::feature::Feature for StrayDogs {
    fn name(&self) -> &'static str {
        "strays"
    }
    fn commands(&self) -> &'static [&'static str] {
        &["strays"]
    }
    fn command(&mut self, cx: &mut crate::feature::Cx, _line: &str, args: &[&str]) {
        cx.sim.strays_command(args);
    }
    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }
    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        sim.strays_snapshot()
    }
}

#[cfg(test)]
mod tests;
