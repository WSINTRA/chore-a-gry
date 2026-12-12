//! CARRY: what the townsfolk push, pull and put down takes room on the ground. The mum's pram
//! ahead of her, the pensioner's tartan trolley behind, the carrier bags at the sides of the woman
//! with her shopping (`render/folk.rs` draws them), and the busker's case open on the pavement in
//! front of him. Each is a capsule on the ground (`Capsule`) that goes where its owner goes, and it
//! is solid as the body is: to the player, to other people, to vehicles, to the street furniture
//! and to walls (`Sim::separate_humans`, `Sim::gear_vs_things`, `Sim::move_human`). Somebody with a
//! pram gives way as a pram-pusher would: slows behind whoever is in the pram's way, stops, and
//! after a moment steers round them on the pavement (never out into the road) or, left with no
//! way round for long, turns back (`Sim::give_way`). The player walking or running into her stops
//! her and rocks the pram on its springs (`Give::rock`), and nothing worse.
use super::*;

/// The radius of a body when people are kept apart (two of them 0.68 m between middles).
pub(crate) const BODY_R: f32 = 0.34;
/// The player's, against people and what they carry.
const PLAYER_R: f32 = 0.36;
/// How far ahead of what she pushes somebody looks for people in the way, metres.
const LOOK: f32 = 1.3;
/// How long somebody stands behind someone in the way before steering round, seconds; and how
/// long, with no way round, before they turn back.
const WAIT: f32 = 0.7;
const TURN_BACK: f32 = 6.0;
/// The player walking into somebody with a pram faster than this stops her and rocks the pram.
const BUMP_V: f32 = 1.1;

/// A capsule on the ground: every point within `r` of the segment from `a` to `b`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Capsule {
    pub(crate) a: (f32, f32),
    pub(crate) b: (f32, f32),
    pub(crate) r: f32,
}

fn sub(p: (f32, f32), q: (f32, f32)) -> (f32, f32) {
    (p.0 - q.0, p.1 - q.1)
}

fn cross(p: (f32, f32), q: (f32, f32)) -> f32 {
    p.0 * q.1 - p.1 * q.0
}

impl Capsule {
    pub(crate) fn disc(x: f32, z: f32, r: f32) -> Self {
        Capsule { a: (x, z), b: (x, z), r }
    }

    pub(crate) fn mid(&self) -> (f32, f32) {
        ((self.a.0 + self.b.0) * 0.5, (self.a.1 + self.b.1) * 0.5)
    }

    /// Moved by `d`.
    pub(crate) fn shift(&mut self, d: (f32, f32)) {
        self.a = (self.a.0 + d.0, self.a.1 + d.1);
        self.b = (self.b.0 + d.0, self.b.1 + d.1);
    }

    /// The point of the segment nearest `p`.
    fn near(&self, p: (f32, f32)) -> (f32, f32) {
        let ab = sub(self.b, self.a);
        let l2 = ab.0 * ab.0 + ab.1 * ab.1;
        let t = if l2 < 1e-8 { 0.0 } else { (((p.0 - self.a.0) * ab.0 + (p.1 - self.a.1) * ab.1) / l2).clamp(0.0, 1.0) };
        (self.a.0 + ab.0 * t, self.a.1 + ab.1 * t)
    }

    /// The nearest points of the two segments (on the ground, two segments that do not cross are
    /// nearest at an end of one of them), or `None` when they cross.
    fn nearest_pair(&self, o: &Capsule) -> Option<((f32, f32), (f32, f32))> {
        let (d1, d2) = (sub(self.b, self.a), sub(o.b, o.a));
        let (s1, s2, s3, s4) = (cross(d1, sub(o.a, self.a)), cross(d1, sub(o.b, self.a)), cross(d2, sub(self.a, o.a)), cross(d2, sub(self.b, o.a)));
        if s1 * s2 < 0.0 && s3 * s4 < 0.0 {
            return None;
        }
        let cands = [(self.a, o.near(self.a)), (self.b, o.near(self.b)), (self.near(o.a), o.a), (self.near(o.b), o.b)];
        cands.into_iter().min_by(|x, y| {
            let dx = (x.1.0 - x.0.0).hypot(x.1.1 - x.0.1);
            let dy = (y.1.0 - y.0.0).hypot(y.1.1 - y.0.1);
            dx.total_cmp(&dy)
        })
    }

    /// How far apart the two are, edge to edge (less than 0 when they overlap).
    pub fn gap(&self, o: &Capsule) -> f32 {
        match self.nearest_pair(o) {
            Some((p, q)) => (q.0 - p.0).hypot(q.1 - p.1) - self.r - o.r,
            None => -(self.r + o.r),
        }
    }

    /// When they overlap: the way from this one to the other (a unit vector) and how deep.
    pub(crate) fn overlap(&self, o: &Capsule) -> Option<((f32, f32), f32)> {
        let (p, q) = self.nearest_pair(o).unwrap_or((self.mid(), o.mid()));
        let (dx, dz) = sub(q, p);
        let d = dx.hypot(dz);
        let depth = self.r + o.r - d;
        if depth <= 0.0 {
            return None;
        }
        if d > 1e-4 {
            return Some(((dx / d, dz / d), depth));
        }
        // (on top of each other: apart across the segment's line, or along x)
        let ab = sub(self.b, self.a);
        let l = ab.0.hypot(ab.1);
        Some((if l > 1e-4 { (-ab.1 / l, ab.0 / l) } else { (1.0, 0.0) }, depth))
    }

    /// Three discs of radius `r` that stand for it against things only discs are kept off (walls,
    /// vehicles, street furniture): its ends and its middle.
    pub(crate) fn discs(&self) -> [(f32, f32); 3] {
        [self.a, self.mid(), self.b]
    }
}

/// What somebody carries that takes room on the ground, in their own space (x to their left, z
/// ahead, from the feet; as `render/folk.rs` places it): a capsule from `a` to `b`, `r` round it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Gear {
    pub(crate) a: (f32, f32),
    pub(crate) b: (f32, f32),
    pub(crate) r: f32,
}

/// The pram: its bar 0.42 m ahead of her feet, its front wheels 1.4 m ahead, 0.56 m across the
/// wheels (`render::folk::PRAM_AT`, assets/props.py `folk`).
pub(crate) const PRAM: Gear = Gear { a: (0.0, 0.71), b: (0.0, 1.12), r: 0.29 };
/// The tartan trolley: its grip at her right hand, its wheels 0.8 m behind her, 0.42 m across.
pub(crate) const TROLLEY: Gear = Gear { a: (-0.23, -0.36), b: (-0.23, -0.70), r: 0.21 };
/// A carrier bag of shopping in each hand: 0.42 m out each side of her middle.
pub(crate) const BAGS: Gear = Gear { a: (-0.13, 0.02), b: (0.13, 0.02), r: 0.29 };
/// The mobility scooter an old lad rides: its middle where he is, 1.54 m long and 0.6 across
/// (assets/scooter.py; drawn about him by `render/folk.rs`).
pub(crate) const SCOOTER: Gear = Gear { a: (0.0, -0.46), b: (0.0, 0.46), r: 0.31 };

/// What somebody of this look carries that takes room (none for most).
pub(crate) fn gear(look: Look) -> Option<Gear> {
    match look.folk() {
        Some(FolkId::Mum) => Some(PRAM),
        Some(FolkId::Pensioner) => Some(TROLLEY),
        Some(FolkId::Headscarf) => Some(BAGS),
        Some(FolkId::Scooter) => Some(SCOOTER),
        _ => None,
    }
}

/// A point of somebody's own space (x to their left, z ahead) in the world.
fn world_of(x: f32, z: f32, heading: f32, p: (f32, f32)) -> (f32, f32) {
    let (s, c) = heading.sin_cos();
    (x + p.0 * c + p.1 * s, z - p.0 * s + p.1 * c)
}

/// Where what somebody of this look carries is, stood at (x, z) facing `heading`.
pub fn gear_at(look: Look, x: f32, z: f32, heading: f32) -> Option<Capsule> {
    gear(look).map(|g| Capsule { a: world_of(x, z, heading, g.a), b: world_of(x, z, heading, g.b), r: g.r })
}

/// Where what somebody carries is now: none while they are down, or sat or leant at their place
/// (the bags in her lap, the pram parked by the bench: nothing in anybody's way).
pub(crate) fn carried(h: &Human) -> Option<Capsule> {
    if h.dead || h.rag.is_some() || h.pose != 0 {
        return None;
    }
    gear_at(h.look, h.x, h.z, h.heading)
}

/// How far ahead of somebody's feet their front is: the front of the pram, or their own.
fn front(look: Look) -> f32 {
    gear(look).map_or(BODY_R, |g| (g.a.1.max(g.b.1) + g.r).max(BODY_R))
}

/// Half the width of what goes first: the pram's, or their own.
fn half_width(look: Look) -> f32 {
    gear(look).map_or(BODY_R, |g| (g.a.0.abs().max(g.b.0.abs()) + g.r).max(BODY_R))
}

/// The room somebody keeps between what they push or ride and whoever they give way to,
/// stopping short of them and going by them, metres: none for a pram or a trolley, which go by
/// as near as they can; `SCOOTER_CLEAR` for an old lad's scooter, whose tiller and his knees
/// stand out past its room on the ground, and which went by Ladjo with 2 cm between them.
fn clear(look: Look) -> f32 {
    if look.folk() == Some(FolkId::Scooter) { SCOOTER_CLEAR } else { 0.0 }
}

/// The room an old lad on his scooter keeps from people he gives way to, metres (`clear`).
const SCOOTER_CLEAR: f32 = 0.3;

/// The busker's case, open on the pavement in front of him (`crowd::busk_case`, drawn by
/// `render/folk.rs`): 1.2 m long across his front, its lid leant back towards him.
pub fn case_at(spot: &crate::sim::crowd::Spot) -> Capsule {
    let (x, z, face) = crate::sim::crowd::busk_case(spot);
    Capsule { a: world_of(x, z, face, (0.33, -0.08)), b: world_of(x, z, face, (-0.33, -0.08)), r: 0.28 }
}

/// What somebody with a pram is doing about people in her way, and the pram's rocking after the
/// player has walked into her (`Human::give`).
#[derive(Clone, Copy, Debug, Default)]
pub struct Give {
    /// Seconds stood behind somebody in the way.
    pub(crate) wait: f32,
    /// Seconds left stood still after being walked into.
    pub(crate) halt: f32,
    /// Which way she steers round (1 her left, -1 her right, 0 not yet chosen).
    pub(crate) side: f32,
    /// How hard the pram (or the trolley) rocks, 0..1, dying away, and the seconds since it began.
    pub(crate) rock: f32,
    pub(crate) rock_t: f32,
}

impl Give {
    /// The pram's roll on its springs now, radians (for the renderer).
    pub fn roll(&self) -> f32 {
        0.07 * self.rock * (self.rock_t * 13.0).sin()
    }
}

/// CARRY's systems in the step (`Systems::steps`): prams and trolleys against vehicles and the
/// street furniture, and set apart again after the furniture has moved people (everybody is set
/// apart, `separate_humans`, by the simulation's own `sim::STEPS`).
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Contact, |s, _, _| s.gear_vs_things()), (Phase::Settle, |s, _, _| s.separate_gear())];

impl Sim {
    /// The busker's case for each busker at his place: (his id, where it lies).
    pub(crate) fn cases(&self) -> Vec<(u32, Capsule)> {
        self.humans.iter().filter_map(|h| self.crowd.stay(h.id).filter(|s| s.spot.act == crate::sim::crowd::Act::Busk).map(|s| (h.id, case_at(&s.spot)))).collect()
    }

    /// Whoever and whatever is in the way of somebody going along (ux, uz): the player on foot and
    /// the people about, as discs.
    fn in_the_way(&self, h: &Human) -> Vec<(f32, f32)> {
        let reach = front(h.look) + LOOK + 2.0;
        let mut v = vec![];
        let p = &self.player;
        if p.car.is_none() && p.rag.is_none() && !p.dead && (p.x - h.x).abs() < reach && (p.z - h.z).abs() < reach {
            v.push((p.x, p.z));
        }
        for o in &self.humans {
            // (the one being moved is out of the list while they are: a default stands in for them)
            if o.id == h.id || o.hp <= 0.0 || o.dead || o.rag.is_some() || (o.x - h.x).abs() > reach || (o.z - h.z).abs() > reach {
                continue;
            }
            v.push((o.x, o.z));
        }
        v
    }

    /// How much room there is ahead of what somebody pushes, going along (ux, uz), before
    /// somebody in `who` (at most `LOOK`), and where across the way the nearest of them is;
    /// the room they keep (`clear`) taken off it, and kept beside them going by.
    fn room(h: &Human, who: &[(f32, f32)], ux: f32, uz: f32) -> (f32, f32) {
        let (front, half) = (front(h.look) + clear(h.look), half_width(h.look) + PLAYER_R + 0.06 + clear(h.look));
        let mut best = (LOOK, 0.0);
        for &(ox, oz) in who {
            let (dx, dz) = (ox - h.x, oz - h.z);
            let (f, s) = (dx * ux + dz * uz, dx * uz - dz * ux);
            // (somebody already beside the pram as she goes by, clear of its sides, is no longer
            // in front of it)
            let beside = f <= front - 0.25 && s.abs() >= half - 0.12;
            if f <= 0.05 || s.abs() >= half || beside {
                continue;
            }
            let gap = (f - front - PLAYER_R).max(0.0);
            if gap < best.0 {
                best = (gap, s);
            }
        }
        best
    }

    /// Is the way along (ux, uz) open to somebody and what they push, for a step or so: no wall
    /// in it, and (unless they are already crossing) not out into the road.
    fn way_open(&self, h: &Human, ux: f32, uz: f32) -> bool {
        let heading = ux.atan2(uz);
        let step = 0.6;
        let (bx, bz) = (h.x + ux * step, h.z + uz * step);
        if self.world.blocked(bx, bz, 0.36) {
            return false;
        }
        let on_road = crate::roads::on_carriageway(h.x, h.z);
        if let Some(c) = gear_at(h.look, bx, bz, heading) {
            if c.discs().iter().any(|d| self.world.blocked(d.0, d.1, c.r * 0.9) || (!on_road && crate::roads::on_carriageway(d.0, d.1))) {
                return false;
            }
        }
        on_road || !crate::roads::on_carriageway(bx + ux * front(h.look), bz + uz * front(h.look))
    }

    /// CARRY HOOK: somebody with a pram (or a trolley, or her shopping) on her way along (ux,
    /// uz): the way she goes and how much of her pace she keeps (0..1). She slows behind
    /// whoever is in the pram's way and stops short of them; after a moment she steers round them
    /// if the pavement lets her (`steer`; the people at places only wait), and with no way round
    /// for long she turns back the way she came. Walked into by the player, she stands a moment.
    /// Everybody else goes on as they were.
    pub(crate) fn give_way(&mut self, h: &mut Human, ux: f32, uz: f32, dt: f32, steer: bool) -> (f32, f32, f32) {
        if gear(h.look).is_none() {
            return (ux, uz, 1.0);
        }
        if h.give.halt > 0.0 {
            h.stuck_t = 0.0;
            return (ux, uz, 0.0);
        }
        let who = self.in_the_way(h);
        let (gap, across) = Self::room(h, &who, ux, uz);
        let k = (gap / LOOK).clamp(0.0, 1.0);
        if k >= 0.4 {
            h.give.wait = 0.0;
            h.give.side = 0.0;
            return (ux, uz, k.max(0.55));
        }
        if !steer {
            return (ux, uz, k);
        }
        // stood behind them: the stuck-walker check is not for this
        h.give.wait += dt;
        h.stuck_t = 0.0;
        h.lx = h.x;
        h.lz = h.z;
        if h.give.wait < WAIT {
            return (ux, uz, k);
        }
        // round them: her own way first (away from the side they are on), the other if that is shut
        if h.give.side == 0.0 {
            h.give.side = if across > 0.0 { -1.0 } else { 1.0 };
        }
        for side in [h.give.side, -h.give.side] {
            for a in [0.45f32, 0.8, 1.15] {
                let (s, c) = (a * side).sin_cos();
                // (a turn to her left, as `side` 1 is)
                let (vx, vz) = (ux * c + uz * s, -ux * s + uz * c);
                if Self::room(h, &who, vx, vz).0 >= LOOK * 0.75 && self.way_open(h, vx, vz) {
                    // (on her way round: the time to give up counts from when it shuts)
                    h.give.side = side;
                    h.give.wait = WAIT;
                    return (vx, vz, 0.6);
                }
            }
        }
        if h.give.wait > TURN_BACK {
            // no way round: back the way she came
            h.give.wait = 0.0;
            h.give.side = 0.0;
            if let Some((e, side, tb, s)) = h.node {
                h.node = Some((e, side, 1 - tb.clamp(0, 1), s));
                Self::next_target(&mut self.rngs.key(h.id, self.time, 0x91e7), h);
            } else {
                h.tx = h.x - ux * 15.0;
                h.tz = h.z - uz * 15.0;
            }
        }
        (ux, uz, 0.0)
    }

    /// CARRY HOOK (`Sim::move_human`): what somebody carries is kept out of walls, sheds and
    /// houses, and them with it.
    pub(crate) fn gear_vs_world(world: &World, h: &mut Human) {
        let Some(c) = carried(h) else { return };
        let (mut sx, mut sz) = (0.0, 0.0);
        for d in c.discs() {
            let (mut x, mut z) = (d.0 + sx, d.1 + sz);
            if world.collide_circle(&mut x, &mut z, c.r).is_some() {
                sx += x - (d.0 + sx);
                sz += z - (d.1 + sz);
            }
        }
        if sx != 0.0 || sz != 0.0 {
            h.x += sx;
            h.z += sz;
            world.collide_circle(&mut h.x, &mut h.z, 0.35);
        }
    }

    /// CARRY HOOK: somebody moved other than by their own steps (out of a vehicle, set apart
    /// from somebody, off a pram that met a lamp post) is put out of walls, sheds and houses,
    /// and what they carry with them: pinched between a parked van and a house front, the push
    /// out of the van put the pram she had just turned back into the house.
    pub(crate) fn out_of_walls(world: &World, h: &mut Human) {
        world.collide_circle(&mut h.x, &mut h.z, 0.35);
        Self::gear_vs_world(world, h);
    }

    /// CARRY HOOK: what people carry against vehicles (the pram never goes into a car: she is
    /// moved back with it) and against the street furniture standing about.
    pub(super) fn gear_vs_things(&mut self) {
        for hi in 0..self.humans.len() {
            let h = &self.humans[hi];
            let Some(mut c) = carried(h) else { continue };
            let (hx, hz) = (h.x, h.z);
            let mut shift = (0.0f32, 0.0f32);
            for car in &self.cars {
                if (car.x - hx).abs() > 7.0 || (car.z - hz).abs() > 7.0 {
                    continue;
                }
                let (sh, ch) = car.h.sin_cos();
                for s in [1.0f32, 0.0, -1.0] {
                    let q = Capsule::disc(car.x + sh * car.off * s, car.z + ch * car.off * s, car.rad);
                    if let Some((n, depth)) = q.overlap(&c) {
                        let d = (n.0 * depth, n.1 * depth);
                        c.shift(d);
                        shift = (shift.0 + d.0, shift.1 + d.1);
                    }
                }
            }
            for pr in &self.props {
                if pr.state != 0 || (pr.x - hx).abs() > 3.0 || (pr.z - hz).abs() > 3.0 {
                    continue;
                }
                let q = Capsule::disc(pr.x, pr.z, pr.kind.size().0);
                if let Some((n, depth)) = q.overlap(&c) {
                    let d = (n.0 * depth, n.1 * depth);
                    c.shift(d);
                    shift = (shift.0 + d.0, shift.1 + d.1);
                }
            }
            if shift != (0.0, 0.0) {
                let h = &mut self.humans[hi];
                h.x += shift.0;
                h.z += shift.1;
                Self::out_of_walls(&self.world, h);
            }
        }
    }

    /// People never overlap each other, nor what anybody carries, nor the busker's case, nor are
    /// shouldered into a wall doing it (a passer-by pushed aside by another into a telephone
    /// cabinet on the pavement stood in it); and the player walking into somebody with a pram
    /// stops her and rocks it.
    pub(super) fn separate_humans(&mut self, dt: f32) {
        // the pram's rocking dies away; she stands a moment after being walked into
        for h in self.humans.iter_mut().filter(|h| h.give.rock > 0.0 || h.give.halt > 0.0) {
            let g = &mut h.give;
            g.rock *= (-1.6 * dt).exp();
            g.rock_t += dt;
            if g.rock < 0.01 {
                g.rock = 0.0;
            }
            g.halt = (g.halt - dt).max(0.0);
        }
        let bumped = self.separate(true);
        // (a push for a pram moves its owner further than one for a body does, and can put her
        // into somebody already set apart: once more for what is carried)
        self.separate(false);
        for (i, v) in bumped {
            if v > BUMP_V {
                let g = &mut self.humans[i].give;
                // (a fresh bump rocks it; leaning on it after only keeps her stood)
                if g.halt <= 0.0 {
                    g.rock_t = 0.0;
                    g.rock = g.rock.max((v / 4.0).min(1.0));
                }
                g.halt = g.halt.max(1.4);
                g.wait = 0.0;
            }
        }
    }

    /// CARRY HOOK: after the street furniture has moved people off it, what they carry is set
    /// apart from everybody again.
    pub(super) fn separate_gear(&mut self) {
        self.separate(false);
    }

    /// One pass of setting people apart: bodies from bodies (`bodies`: the first pass) and what
    /// anybody carries from anybody, the player and the busker's case. Returns who the player
    /// walked into, and how fast.
    fn separate(&mut self, bodies: bool) -> Vec<(usize, f32)> {
        let n = self.humans.len();
        let player_solid = self.player.car.is_none() && self.player.rag.is_none() && !self.player.dead;
        // where each stood before (anyone moved here is kept out of walls at the end)
        let before: Vec<(f32, f32)> = self.humans.iter().map(|h| (h.x, h.z)).collect();
        // what each carries, as it stands now (moved along with its owner below)
        let mut gear: Vec<Option<Capsule>> = self.humans.iter().map(carried).collect();
        let cases = self.cases();
        let pv = (self.player.moves.vx, self.player.moves.vz);
        let mut bumped: Vec<(usize, f32)> = vec![];
        let shove = |s: &mut Sim, gear: &mut [Option<Capsule>], i: usize, d: (f32, f32)| {
            s.humans[i].x += d.0;
            s.humans[i].z += d.1;
            if let Some(c) = gear[i].as_mut() {
                c.shift(d);
            }
        };
        for a in 0..n {
            if self.humans[a].rag.is_some() {
                continue;
            }
            for b in (a + 1)..n {
                if self.humans[b].rag.is_some() {
                    continue;
                }
                let (dx, dz) = (self.humans[b].x - self.humans[a].x, self.humans[b].z - self.humans[a].z);
                let far = if gear[a].is_some() || gear[b].is_some() { 3.2 } else { 0.7 };
                if dx.abs() > far || dz.abs() > far {
                    continue;
                }
                let d = dx.hypot(dz);
                if bodies && d < 0.68 && d > 1e-4 {
                    let push = (0.68 - d) * 0.5;
                    let (nx, nz) = (dx / d, dz / d);
                    shove(self, &mut gear, a, (-nx * push, -nz * push));
                    shove(self, &mut gear, b, (nx * push, nz * push));
                }
                // what either carries, against the other and what they carry
                if gear[a].is_none() && gear[b].is_none() {
                    continue;
                }
                let body = |s: &Sim, i: usize| Capsule::disc(s.humans[i].x, s.humans[i].z, BODY_R);
                // her pram against him, him against hers, the two against each other (each as
                // they are after the last push)
                for kind in 0..3 {
                    let pa = if kind == 1 { Some(body(self, a)) } else { gear[a] };
                    let pb = if kind == 0 { Some(body(self, b)) } else { gear[b] };
                    let (Some(pa), Some(pb)) = (pa, pb) else { continue };
                    if let Some((nrm, depth)) = pa.overlap(&pb) {
                        let push = depth * 0.5;
                        shove(self, &mut gear, a, (-nrm.0 * push, -nrm.1 * push));
                        shove(self, &mut gear, b, (nrm.0 * push, nrm.1 * push));
                    }
                }
            }
            if player_solid {
                let (dx, dz) = (self.player.x - self.humans[a].x, self.player.z - self.humans[a].z);
                let d = dx.hypot(dz);
                if bodies && d < 0.72 && d > 1e-4 {
                    let push = (0.72 - d) * 0.5;
                    let (nx, nz) = (dx / d, dz / d);
                    shove(self, &mut gear, a, (-nx * push, -nz * push));
                    self.player.x += nx * push;
                    self.player.z += nz * push;
                    // running into her: she stops, the pram rocks
                    if gear[a].is_some() {
                        bumped.push((a, pv.0 * -nx + pv.1 * -nz));
                    }
                }
                // what she carries is as solid as a bench to him: he is stopped by it, not she
                if let Some(c) = gear[a] {
                    let me = Capsule::disc(self.player.x, self.player.z, PLAYER_R);
                    if let Some((nrm, depth)) = c.overlap(&me) {
                        self.player.x += nrm.0 * depth;
                        self.player.z += nrm.1 * depth;
                        bumped.push((a, pv.0 * -nrm.0 + pv.1 * -nrm.1));
                    }
                }
            }
        }
        // the busker's case on the ground: solid to everybody but him
        for (owner, case) in &cases {
            for i in 0..n {
                let h = &self.humans[i];
                if h.id == *owner || h.rag.is_some() || (h.x - case.mid().0).abs() > 3.0 || (h.z - case.mid().1).abs() > 3.0 {
                    continue;
                }
                let me = Capsule::disc(h.x, h.z, BODY_R);
                for part in [Some(me), gear[i]] {
                    if let Some(Some((nrm, depth))) = part.map(|p| case.overlap(&p)) {
                        shove(self, &mut gear, i, (nrm.0 * depth, nrm.1 * depth));
                    }
                }
            }
            if player_solid {
                let me = Capsule::disc(self.player.x, self.player.z, PLAYER_R);
                if let Some((nrm, depth)) = case.overlap(&me) {
                    self.player.x += nrm.0 * depth;
                    self.player.z += nrm.1 * depth;
                }
            }
        }
        // nobody set apart here is left shouldered into a wall, a cabinet or a house, nor what
        // they carry
        for (h, b) in self.humans.iter_mut().zip(&before) {
            if (h.x, h.z) != *b {
                Self::out_of_walls(&self.world, h);
            }
        }
        bumped
    }

    /// The deepest anything somebody carries (the pram, the trolley, the shopping, the busker's
    /// case) overlaps anybody else, or the player, or what another carries, among the people
    /// within `r` of (x, z): 0 when nothing does.
    pub fn gear_overlap(&self, x: f32, z: f32, r: f32) -> f32 {
        let near = |h: &Human| !h.dead && h.rag.is_none() && (h.x - x).hypot(h.z - z) < r;
        let mut things: Vec<(u32, Capsule)> = self.humans.iter().filter(|h| near(h)).filter_map(|h| carried(h).map(|c| (h.id, c))).collect();
        things.extend(self.cases().into_iter().filter(|(_, c)| (c.mid().0 - x).hypot(c.mid().1 - z) < r));
        let mut bodies: Vec<(u32, Capsule)> = self.humans.iter().filter(|h| near(h)).map(|h| (h.id, Capsule::disc(h.x, h.z, BODY_R))).collect();
        let p = &self.player;
        if p.car.is_none() && p.rag.is_none() && !p.dead {
            bodies.push((u32::MAX, Capsule::disc(p.x, p.z, PLAYER_R)));
        }
        let mut worst = 0.0f32;
        for (i, (owner, c)) in things.iter().enumerate() {
            for (id, b) in bodies.iter().chain(things[i + 1..].iter()) {
                if id != owner {
                    worst = worst.max(-c.gap(b));
                }
            }
        }
        worst
    }

    /// The gap between the player and the nearest thing somebody carries within 10 m (99 when
    /// there is none).
    pub fn gear_gap(&self) -> f32 {
        let p = &self.player;
        let me = Capsule::disc(p.x, p.z, PLAYER_R);
        let near = |c: &Capsule| (c.mid().0 - p.x).hypot(c.mid().1 - p.z) < 10.0;
        self.humans.iter().filter_map(carried).chain(self.cases().into_iter().map(|c| c.1)).filter(near).map(|c| c.gap(&me)).fold(99.0, f32::min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How far what anybody carries may be found into somebody else after a step: the pushes
    /// apart are one pass a step, so a crush of three can leave a few centimetres for a frame.
    const TOL: f32 = 0.05;
    const DT: f32 = 1.0 / 30.0;

    /// A sim with nobody else about, the player at a point facing `heading`, the cells round it
    /// built.
    fn alone(x: f32, z: f32, heading: f32) -> Sim {
        let mut s = Sim::new(7);
        s.player.x = x;
        s.player.z = z;
        s.player.y = ground_y(x, z);
        s.player.heading = heading;
        s.cam.yaw = heading;
        s.world.ensure(x, z, 10_000);
        s.absorb_fresh_cells();
        s.cars.clear();
        s.humans.clear();
        s.props.clear();
        s
    }

    /// An open, nearly flat spot near the start: nothing solid within 14 m.
    fn open_spot() -> (f32, f32) {
        let s = alone(-72.7, 16.0, 0.0);
        for r in 0..900 {
            let (x, z) = (-130.0 + (r % 30) as f32 * 4.0, -50.0 + (r / 30) as f32 * 4.0);
            let flat = (0..8).all(|k| {
                let a = k as f32 * PI / 4.0;
                (ground_y(x + a.sin() * 12.0, z + a.cos() * 12.0) - ground_y(x, z)).abs() < 0.4
            });
            if flat && !s.world.blocked(x, z, 14.0) && !crate::roads::on_carriageway(x, z) {
                return (x, z);
            }
        }
        panic!("no open spot");
    }

    /// One of the townsfolk put down at `from`, walking to `to`.
    fn put(s: &mut Sim, k: FolkId, from: (f32, f32), to: (f32, f32)) -> u32 {
        let i = s.spawn_human(HKind::Ped, from.0, from.1);
        let h = &mut s.humans[i];
        h.look = Look::Folk(k, 3);
        h.heading = (to.0 - from.0).atan2(to.1 - from.1);
        h.y = ground_y(from.0, from.1);
        h.node = None;
        (h.tx, h.tz) = to;
        h.id
    }

    /// A step with only these people about and no traffic.
    fn step(s: &mut Sim, inp: &Input, ids: &[u32]) {
        s.cars.clear();
        s.step(inp, DT);
        s.humans.retain(|h| ids.contains(&h.id));
    }

    fn who(s: &Sim, id: u32) -> &Human {
        s.humans.iter().find(|h| h.id == id).expect("still about")
    }

    #[test]
    fn capsules_meet_and_part() {
        let a = Capsule { a: (0.0, 0.0), b: (0.0, 2.0), r: 0.3 };
        assert!((a.gap(&Capsule::disc(1.0, 1.0, 0.2)) - 0.5).abs() < 1e-5);
        assert!((a.gap(&Capsule::disc(0.0, 2.6, 0.2)) - 0.1).abs() < 1e-5);
        let (n, depth) = a.overlap(&Capsule::disc(0.4, 1.0, 0.2)).unwrap();
        assert!((n.0 - 1.0).abs() < 1e-5 && (depth - 0.1).abs() < 1e-5);
        // crossed: overlapping by both radii
        let b = Capsule { a: (-1.0, 1.0), b: (1.0, 1.0), r: 0.1 };
        assert!(a.gap(&b) < -0.39 && a.overlap(&b).is_some());
        // side by side, apart
        assert!((a.gap(&Capsule { a: (1.0, -1.0), b: (1.0, 3.0), r: 0.2 }) - 0.5).abs() < 1e-5);
        // the pram ahead of the mum, the trolley behind the pensioner at her right hand (her
        // right is -x facing +z)
        let p = gear_at(Look::Folk(FolkId::Mum, 0), 10.0, 0.0, 0.0).unwrap();
        assert!(p.a.1 > 0.6 && p.b.1 + p.r > 1.35 && p.a.0 == 10.0);
        let p = gear_at(Look::Folk(FolkId::Mum, 0), 0.0, 0.0, PI / 2.0).unwrap();
        assert!(p.b.0 > 1.0 && p.b.1.abs() < 1e-5);
        let t = gear_at(Look::Folk(FolkId::Pensioner, 0), 0.0, 0.0, 0.0).unwrap();
        assert!(t.a.0 < -0.2 && t.b.1 - t.r < -0.85);
        assert!(gear_at(Look::Folk(FolkId::Goth, 0), 0.0, 0.0, 0.0).is_none() && gear_at(Look::Town(1234), 0.0, 0.0, 0.0).is_none());
    }

    /// Stood in her way on open ground, she slows, stops short of him, steers round him and goes
    /// on to where she was going; the pram never touches him.
    #[test]
    fn a_pram_pusher_stops_for_him_and_steers_round() {
        let (x, z) = open_spot();
        for (k, off) in [(FolkId::Mum, 0.0), (FolkId::Mum, 0.3), (FolkId::Pensioner, 0.0)] {
            let mut s = alone(x, z, 0.0);
            let to = (x - off, z - 7.0);
            let id = put(&mut s, k, (x + off, z + 7.0), to);
            let (mut there, mut stopped, mut worst) = (false, false, 0.0f32);
            for _ in 0..(40.0 / DT) as usize {
                if !there {
                    s.humans[0].tx = to.0;
                    s.humans[0].tz = to.1;
                }
                step(&mut s, &Input::default(), &[id]);
                let h = who(&s, id);
                worst = worst.max(s.gear_overlap(x, z, 20.0));
                stopped |= h.speed < 0.4 && (h.z - z) > 0.0;
                there |= (h.x - to.0).hypot(h.z - to.1) < 1.5;
                assert!(h.rag.is_none() && h.panic <= 0.0, "she was knocked over or frightened");
            }
            eprintln!("folk {k:?} off {off}: worst overlap {worst:.3} stopped {stopped}");
            assert!(worst < TOL, "folk {k:?}: what she carries went {worst:.3} m into somebody");
            assert!(there, "folk {k:?} never got round him");
            assert!(stopped || k != FolkId::Mum, "she never slowed for him");
        }
    }

    /// He cannot walk through the pram from the front or the side; walking or running into her
    /// stops her and rocks the pram, and she is never knocked down, hurt or frightened.
    #[test]
    fn he_cannot_walk_through_a_pram_and_bumping_her_only_stops_her() {
        let (x, z) = open_spot();
        // from the front, walking and running; from the side, at the pram's middle
        for (name, her_from, her_to, his_heading, sprint) in [
            ("front", (x, z + 7.0), (x, z - 9.0), 0.0, false),
            ("front, running", (x, z + 7.0), (x, z - 9.0), 0.0, true),
            ("side", (x - 1.4, z + 2.0), (x + 9.0, z + 2.0), 0.0, false),
            ("side, running", (x - 1.4, z + 2.0), (x + 9.0, z + 2.0), 0.0, true),
        ] {
            let mut s = alone(x, z, his_heading);
            let id = put(&mut s, FolkId::Mum, her_from, her_to);
            let hp = who(&s, id).hp;
            // (the measure finds him in the pram, put there)
            let c = gear_at(who(&s, id).look, her_from.0, her_from.1, who(&s, id).heading).unwrap();
            let was = (s.player.x, s.player.z);
            (s.player.x, s.player.z) = c.mid();
            assert!(s.gear_overlap(x, z, 30.0) > 0.5 && s.gear_gap() < -0.5);
            (s.player.x, s.player.z) = was;
            let go = Input { fwd: 1.0, sprint, ..Default::default() };
            let (mut worst, mut rocked) = (0.0f32, false);
            for _ in 0..(5.0 / DT) as usize {
                s.humans[0].tx = her_to.0;
                s.humans[0].tz = her_to.1;
                step(&mut s, &go, &[id]);
                worst = worst.max(s.gear_overlap(x, z, 30.0));
                let h = who(&s, id);
                rocked |= h.give.rock > 0.0;
                assert!(h.rag.is_none() && h.hp == hp && h.panic <= 0.0 && !h.dead, "{name}: she was knocked over, hurt or frightened");
                assert!(h.give.roll().abs() < 0.08, "{name}: the pram rocked too hard");
            }
            eprintln!("{name}: worst overlap {worst:.3}, rocked {rocked}");
            assert!(worst < TOL, "{name}: the pram and he overlapped by {worst:.3} m");
            assert!(rocked, "{name}: walking into her did not stop her");
        }
    }

    /// Pinched between a parked van and a house front on the High Street (a gap of 0.86 m), a
    /// mum walking along the wall turns back: the pram swung round is never pushed into the
    /// house, whether her steps, the van or the people about move her (the van pushed her
    /// straight back into the wall her turn had just been taken out of).
    #[test]
    fn turning_a_pram_between_a_van_and_a_wall_never_puts_it_in_the_wall() {
        let (x, z) = (-742.4, -612.1);
        for (k, back) in [(FolkId::Mum, 1.0), (FolkId::Mum, -1.0), (FolkId::Pensioner, 1.0)] {
            let mut s = alone(x, z + 4.0, 0.0);
            s.spawn_car(CarKind::Van, -743.52, -610.44, 1.71, 0xe8e6de);
            let to = (x + 40.0 * back, z);
            let id = put(&mut s, k, (x, z), (x - 40.0 * back, z));
            assert!(gear_at(who(&s, id).look, x, z, who(&s, id).heading).unwrap().discs().iter().all(|d| !s.world.inside_solid(d.0, d.1, 0.05)), "put down in the wall");
            s.humans[0].tx = to.0;
            s.humans[0].tz = to.1;
            for f in 0..(6.0 / DT) as usize {
                s.step(&Input::default(), DT);
                s.humans.retain(|h| h.id == id);
                let h = who(&s, id);
                let c = gear_at(h.look, h.x, h.z, h.heading).unwrap();
                assert!(!s.world.inside_solid(h.x, h.z, 0.05), "folk {k:?} back {back}: in the wall at {:.2}, {:.2}, frame {f}", h.x, h.z);
                assert!(c.discs().iter().all(|d| !s.world.inside_solid(d.0, d.1, 0.05)), "folk {k:?} back {back}: what she carries in the wall at {:.2}, {:.2} heading {:.2}, frame {f}", h.x, h.z, h.heading);
            }
        }
    }

    /// A narrow terraced pavement with him stood on it: she waits behind him and gets by him if
    /// there is room, or turns back, but never takes the pram out into the road, into a wall or
    /// through him.
    #[test]
    fn on_a_narrow_pavement_she_never_takes_the_pram_into_the_road() {
        use crate::roads::{self, spots::Spot, Class};
        let n = roads::net();
        // a long stretch of terraced street (2.4 m of pavement at the kerb)
        let (e, ed) = n.edges.iter().enumerate().filter(|(_, ed)| ed.class == Class::Terrace && ed.len - ed.ta - ed.tb > 50.0).min_by(|a, b| (a.1.pts[0][0] + 847.0).hypot(a.1.pts[0][1] + 528.0).total_cmp(&(b.1.pts[0][0] + 847.0).hypot(b.1.pts[0][1] + 528.0))).expect("a terraced street");
        let mid = (ed.ta + ed.len - ed.tb) * 0.5;
        let at = |ds: f32, side: f32| {
            let sp = Spot { e: e as u32, s: mid + ds, side: 1.0 };
            let p = n.pave(sp);
            let d = n.lane_dir(sp);
            // across the pavement: towards the kerb is towards the road's middle
            let (kx, kz) = (-d[1], d[0]);
            let c = n.edges[e].at(mid + ds).0;
            let inward = if (c[0] - p[0]) * kx + (c[1] - p[1]) * kz > 0.0 { 1.0 } else { -1.0 };
            (p[0] + kx * inward * side, p[1] + kz * inward * side)
        };
        // him in the middle of the pavement, then nearer the kerb, then nearer the houses
        for side in [0.0, 0.5, -0.5] {
            let (px, pz) = at(0.0, side);
            let mut s = alone(px, pz, 0.0);
            for k in [FolkId::Mum, FolkId::Pensioner] {
                s.humans.clear();
                let to = at(-10.0, 0.0);
                let id = put(&mut s, k, at(9.0, 0.0), to);
                let (mut worst, mut road, mut got_by) = (0.0f32, 0, false);
                for _ in 0..(30.0 / DT) as usize {
                    s.player.x = px;
                    s.player.z = pz;
                    step(&mut s, &Input::default(), &[id]);
                    let h = who(&s, id);
                    worst = worst.max(s.gear_overlap(px, pz, 20.0));
                    let c = gear_at(h.look, h.x, h.z, h.heading).unwrap();
                    // (once by him she is on her own way, which crosses at the junctions)
                    if !got_by && (crate::roads::on_carriageway(h.x, h.z) || c.discs().iter().any(|d| crate::roads::on_carriageway(d.0, d.1))) {
                        road += 1;
                    }
                    assert!(!s.world.inside_solid(h.x, h.z, 0.0), "folk {k:?} walked into a wall");
                    got_by |= (h.x - to.0).hypot(h.z - to.1) < 2.0;
                }
                eprintln!("side {side} folk {k:?}: worst {worst:.3} road frames {road} got by {got_by}");
                assert!(worst < TOL, "side {side} folk {k:?}: overlap {worst:.3}");
                assert_eq!(road, 0, "side {side} folk {k:?}: out in the road for {road} frames");
            }
        }
    }

    /// The market place at its busiest, with every other passer-by a mum with a pram and every
    /// fifth a pensioner with her trolley, the busker's case on the ground, for three minutes:
    /// what they carry never goes into anybody (nor into the player, stood among them), nor into
    /// a wall, and the pram-pushers get where they are going about as the others do.
    #[test]
    fn a_crowd_with_prams_never_overlaps_and_still_gets_about() {
        for seed in [41, 46] {
            crowd_soak(seed);
        }
    }

    fn crowd_soak(seed: u32) {
        let m = crate::roads::net().layout.place("Market Place").unwrap();
        let mut s = Sim::new(seed);
        s.hour = 14.0;
        s.player.x = m.x + 4.0;
        s.player.z = m.z + 4.0;
        let inp = Input::default();
        let mut seen = std::collections::HashSet::new();
        // (for each walker: where they were 20 s ago, and whether they carry anything)
        let mut trail: std::collections::HashMap<u32, Vec<(f32, f32)>> = Default::default();
        let (mut worst, mut prams, mut cases) = (0.0f32, 0usize, 0usize);
        let (mut road_pram, mut road_other, mut on_pram, mut on_other) = (0usize, 0usize, 0usize, 0usize);
        // each walker's way: where they set off from and where to
        let mut legs: std::collections::HashMap<u32, ((f32, f32), (f32, f32))> = Default::default();
        for f in 0..(180.0 / DT) as usize {
            // the passers-by new since the last step (not the people at places, who are chosen
            // with room for what they carry: `Sim::crowd_manage`) given a pram or a trolley
            let walkers: Vec<u32> = s.humans.iter().filter(|h| s.crowd.stay(h.id).is_none()).map(|h| h.id).collect();
            for h in s.humans.iter_mut() {
                if seen.insert(h.id) && walkers.contains(&h.id) && h.kind == HKind::Ped && h.look.folk().is_none() && !h.actor {
                    if h.id % 2 == 0 {
                        h.look = Look::Folk(FolkId::Mum, (h.look.to_u32() >> 8) as u8);
                    } else if h.id % 5 == 1 {
                        h.look = Look::Folk(FolkId::Pensioner, (h.look.to_u32() >> 8) as u8);
                    }
                }
            }
            s.step(&inp, DT);
            worst = worst.max(s.gear_overlap(s.player.x, s.player.z, 70.0));
            prams = prams.max(s.humans.iter().filter(|h| h.look.folk() == Some(FolkId::Mum)).count());
            cases = cases.max(s.cases().len());
            for h in &s.humans {
                if h.dead || h.rag.is_some() || h.actor || h.kind != HKind::Ped {
                    continue;
                }
                if let Some(c) = gear_at(h.look, h.x, h.z, h.heading) {
                    assert!(
                        c.discs().iter().all(|d| !s.world.inside_solid(d.0, d.1, 0.05)),
                        "a pram or a trolley in a wall at {:.1}, {:.1} (folk {:?}, heading {:.2}, speed {:.2}, pose {}, at a place {:?}, frame {f})",
                        h.x, h.z, h.look.folk(), h.heading, h.speed, h.pose,
                        s.crowd.stay(h.id).map(|st| st.spot.act)
                    );
                }
                let walker = s.crowd.stay(h.id).is_none();
                if walker && f % 30 == 0 {
                    trail.entry(h.id).or_default().push((h.x, h.z));
                }
                if walker {
                    // off the kerb when the way to where they are going does not cross a road
                    // (from where they were when they set off for it)
                    let o = *legs.entry(h.id).and_modify(|l: &mut ((f32, f32), (f32, f32))| {
                        if l.1 != (h.tx, h.tz) {
                            *l = ((h.x, h.z), (h.tx, h.tz));
                        }
                    }).or_insert(((h.x, h.z), (h.tx, h.tz)));
                    let crossing = (0..=40).any(|k| {
                        let t = k as f32 / 40.0;
                        crate::roads::on_carriageway(o.0.0 + (o.1.0 - o.0.0) * t, o.0.1 + (o.1.1 - o.0.1) * t)
                    });
                    let road = !crossing && crate::roads::on_carriageway(h.x, h.z);
                    if gear(h.look).is_some_and(|g| g.b.1 > 0.5) {
                        on_pram += 1;
                        road_pram += road as usize;
                    } else {
                        on_other += 1;
                        road_other += road as usize;
                    }
                }
            }
        }
        // how far each walker got in 20 s, the pram-pushers' against the others'
        let ids: Vec<u32> = trail.keys().copied().collect();
        let got = |pram: bool| -> (usize, usize) {
            let (mut moving, mut all) = (0, 0);
            for id in &ids {
                let is_pram = s.humans.iter().find(|h| h.id == *id).map_or(*id % 2 == 0, |h| h.look.folk() == Some(FolkId::Mum));
                if is_pram != pram {
                    continue;
                }
                let t = &trail[id];
                for w in t.windows(21) {
                    all += 1;
                    moving += ((w[20].0 - w[0].0).hypot(w[20].1 - w[0].1) > 6.0) as usize;
                }
            }
            (moving, all)
        };
        let (pm, pa) = got(true);
        let (om, oa) = got(false);
        let (pr, or) = (road_pram as f32 / on_pram.max(1) as f32, road_other as f32 / on_other.max(1) as f32);
        eprintln!("seed {seed}: prams up to {prams}, cases {cases}, worst overlap {worst:.3}; on the move over 20 s: prams {pm}/{pa}, others {om}/{oa}; off the kerb, not crossing: prams {pr:.4}, others {or:.4}");
        assert!(prams >= 6, "only {prams} prams about");
        assert!(cases >= 1, "no busker's case");
        assert!(worst < TOL, "a pram, a trolley or the case went {worst:.3} m into somebody");
        assert!(pa > 20 && oa > 20, "too few walkers to judge: {pa} {oa}");
        let (pf, of) = (pm as f32 / pa as f32, om as f32 / oa as f32);
        assert!(pf > 0.8 && pf > of - 0.12, "the pram-pushers got stuck: {pm}/{pa} on the move, the others {om}/{oa}");
        assert!(pr < 0.01 && pr < or + 0.004, "the pram-pushers step off the kerb more than the others: {pr:.4} of the time against {or:.4}");
    }

    /// An old lad on his scooter coming straight along his line at Ladjo stood on foot in it, at
    /// the riders' 4, 6 and 8 mph, on open ground and on the High Street's pavement (where
    /// `scooter.hw` stages it), and a little to one side of it: he stops short of him or goes
    /// round, his scooter never in him and never nearer him than half its room
    /// (`SCOOTER_CLEAR`). Ladjo is held where he stands, so that the scooter shoving him aside
    /// (`separate`) cannot hide it going through him.
    #[test]
    fn a_rider_stops_for_him_or_goes_round_and_never_through_him() {
        let open = open_spot();
        for (place, (x, z), heading) in [("open ground", open, 0.0f32), ("the High Street", (-744.9, -560.0), 1.572)] {
            let (sh, ch) = heading.sin_cos();
            for mph in [4.0f32, 6.0, 8.0] {
                for off in [0.0f32, 0.3] {
                    let mut s = alone(x, z, heading);
                    // (along his heading, `off` to his right, coming at him from 16 m)
                    let at = |ahead: f32, right: f32| (x + sh * ahead - ch * right, z + ch * ahead + sh * right);
                    let (from, to) = (at(16.0, off), at(-12.0, off));
                    let id = put(&mut s, FolkId::Scooter, from, to);
                    let pace = ((mph - crate::look::SCOOTER_MPH.0) / (crate::look::SCOOTER_MPH.1 - crate::look::SCOOTER_MPH.0) * 31.0).round() as u8;
                    s.humans[0].look = Look::Folk(FolkId::Scooter, crate::look::scooter_rider(3, pace));
                    let (mut worst, mut slowest, mut by, mut fastest, mut nearest) = (0.0f32, f32::MAX, false, 0.0f32, f32::MAX);
                    for _ in 0..(20.0 / DT) as usize {
                        (s.player.x, s.player.z) = (x, z);
                        if !by {
                            (s.humans[0].tx, s.humans[0].tz) = to;
                        }
                        step(&mut s, &Input::default(), &[id]);
                        (s.player.x, s.player.z) = (x, z);
                        let h = who(&s, id);
                        assert!(h.rag.is_none() && h.panic <= 0.0 && scooter::rides(h.look), "{place} {mph} mph off {off}: he came off it or was frightened");
                        worst = worst.max(s.gear_overlap(x, z, 20.0));
                        nearest = nearest.min(s.gear_gap());
                        // (how far along his way he is short of Ladjo, less than 0)
                        let along = (h.x - x) * -sh + (h.z - z) * -ch;
                        if along < -1.5 {
                            slowest = slowest.min(h.speed);
                        }
                        fastest = fastest.max(h.speed);
                        by |= (h.x - to.0).hypot(h.z - to.1) < 2.0;
                    }
                    eprintln!("{place} {mph} mph off {off}: worst overlap {worst:.3}, nearest {nearest:.3}, slowest before him {slowest:.2} m/s, fastest {fastest:.2}, got by {by}");
                    assert!(fastest > mph * 0.44704 * 0.95, "{place} {mph} mph off {off}: never got up to his pace ({fastest:.2} m/s)");
                    assert!(worst < TOL, "{place} {mph} mph off {off}: his scooter went {worst:.3} m into Ladjo");
                    assert!(nearest > SCOOTER_CLEAR * 0.5, "{place} {mph} mph off {off}: his scooter went by {nearest:.3} m off Ladjo");
                    assert!(slowest < 0.45 || by, "{place} {mph} mph off {off}: neither stopped short of him nor went round");
                }
            }
        }
    }
}
