//! People at places: the traders and browsers at the market, the queue at the bus station and
//! the bus stops, drinkers outside the pubs, a kick-about on the rec, walkers on the front,
//! allotment holders, the crowd at the football ground, dealers at the fair field, anglers on
//! the pier, kids round the estates.
//!
//! Each block of the map has a fixed list of `Spot`s worked out from the plan (`spots`), each
//! with something to do there (`Act`) and the parts of the day it is filled. The simulation
//! fills the spots of the blocks near the player with ordinary pedestrians that carry a `Stay`
//! (`Sim::crowd_manage`); a pedestrian with a `Stay` does its act instead of wandering the
//! pavements (`Sim::stay_update`), steps out of the way of a moving vehicle, and runs from
//! gunfire like anyone else and then goes back.
use crate::plan::{plan, Kind};
use crate::sim::{HKind, Human, Sim};
use crate::world::*;
use std::f32::consts::PI;

/// What somebody at a place does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Stands, shifting about a little.
    Stand,
    /// Stands a while, then wanders to somewhere else within reach and stands again.
    Browse,
    /// One of a line: stands facing the head of it.
    Queue,
    /// Sat on a bench or a wall.
    Sit,
    /// Stood with their back to a wall.
    Lean,
    /// Walks to and fro along a line through the spot (the way they face), `r` each way.
    Walk,
    /// Runs about within reach: a kick-about.
    Kick,
}

/// Parts of the day, as bits of `Spot::when`.
pub const MORNING: u8 = 1;
pub const DAY: u8 = 2;
pub const EVENING: u8 = 4;
pub const NIGHT: u8 = 8;
const LIGHT: u8 = MORNING | DAY | EVENING;

/// The part of the day an hour falls in.
pub fn band(hour: f32) -> u8 {
    match hour {
        h if (5.0..11.0).contains(&h) => MORNING,
        h if (11.0..17.0).contains(&h) => DAY,
        h if (17.0..22.0).contains(&h) => EVENING,
        _ => NIGHT,
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub x: f32,
    pub z: f32,
    /// Heading they face (0 = +z).
    pub face: f32,
    pub act: Act,
    /// How far they may be from the spot: the reach of a browse, a walk or a kick-about, and
    /// the leash they come back on.
    pub r: f32,
    pub when: u8,
}

/// What a pedestrian at a place carries.
#[derive(Clone, Copy, Debug)]
pub struct Stay {
    pub cell: (i32, i32),
    pub idx: u16,
    pub spot: Spot,
    /// Where they are heading at the moment (browse, walk, kick).
    pub to: (f32, f32),
    /// Time until they next do something.
    pub t: f32,
    /// Stepping out of a vehicle's way: seconds left, and which way.
    pub dodge: f32,
    pub dodge_dir: (f32, f32),
}

/// A point of a landmark's own frame (front at local -z) in the world: `rot` as `plan::Landmark`.
fn at(cx: f32, cz: f32, rot: u8, x: f32, z: f32) -> (f32, f32) {
    match rot {
        0 => (cx + x, cz + z),
        1 => (cx - x, cz - z),
        2 => (cx + z, cz - x),
        _ => (cx - z, cz + x),
    }
}
/// Heading of somebody looking out of a landmark's front.
fn out(rot: u8) -> f32 {
    [PI, 0.0, -PI / 2.0, PI / 2.0][rot as usize]
}

/// Is the market stall in row `r`, place `k` put up? (`town::places::market` builds the same ones.)
pub fn market_stall(ci: i32, cj: i32, r: usize, k: usize) -> bool {
    !((-25.0 + k as f32 * 10.0).abs() < 6.0 && r == 1) && hash(ci, cj, 700 + (r * 6 + k) as u32) % 100 < 88
}

/// Who is to be found at a place of a given kind, and when: the place is its middle (`cx`,
/// `cz`), the way its front faces (`rot`, as `plan::Landmark`) and a key that fixes its random
/// choices. Nothing here knows about the street grid, so it holds for a place put anywhere.
pub fn place_spots(kind: Kind, cx: f32, cz: f32, rot: u8, key: (i32, i32)) -> Vec<Spot> {
    let mut v: Vec<Spot> = vec![];
    let (ci, cj) = key;
    let o = out(rot);
    let mut put = |x: f32, z: f32, face: f32, act: Act, r: f32, when: u8| v.push(Spot { x, z, face, act, r, when });
    // in the place's own frame
    let mut loc = |x: f32, z: f32, face: f32, act: Act, r: f32, when: u8| {
        let (wx, wz) = at(cx, cz, rot, x, z);
        put(wx, wz, face, act, r, when)
    };
    let h = |s: u32| hash(ci, cj, 800 + s);
    match Some(kind) {
        Some(Kind::Market) => {
            for r in 0..3 {
                for k in 0..6 {
                    if !market_stall(ci, cj, r, k) {
                        continue;
                    }
                    let (x, z) = (-25.0 + k as f32 * 10.0, -22.0 + r as f32 * 13.0);
                    let n = (r * 6 + k) as u32;
                    // the trader behind the stall, and somebody looking it over
                    if h(n) % 4 != 0 {
                        loc(x + 0.3, z + 1.25, o, Act::Stand, 1.0, MORNING | DAY);
                    }
                    if h(40 + n) % 5 < 3 {
                        loc(x - 0.6, z - 1.9, o + PI, Act::Browse, 5.0, MORNING | DAY);
                    }
                    if h(80 + n) % 5 == 0 {
                        loc(x + 0.9, z - 2.0, o + PI, Act::Stand, 1.2, DAY);
                    }
                }
            }
            for x in [-6.0f32, 6.0] {
                loc(x, -4.6, o, Act::Sit, 0.8, LIGHT);
            }
            loc(0.0, -9.5, o + PI, Act::Stand, 1.5, EVENING | NIGHT);
        }
        Some(Kind::BusStation) => {
            // queues at three of the stands, towards the front where the buses pull in
            for (q, x) in [-16.0f32, 0.0, 16.0].into_iter().enumerate() {
                let n = 2 + h(q as u32) % 3;
                for k in 0..n {
                    loc(x + 1.2 + k as f32 * 0.85, 2.9, o, Act::Queue, 0.8, if k < 2 { LIGHT | NIGHT } else { MORNING | EVENING });
                }
            }
            loc(-22.0, 6.0, o, Act::Lean, 0.8, LIGHT);
            loc(8.0, 5.0, o + 1.2, Act::Stand, 1.5, MORNING | DAY);
            loc(22.0, 4.5, o, Act::Walk, 5.0, DAY | EVENING);
        }
        Some(Kind::Pub) => {
            // the benches of the beer garden, and the door
            for (k, (x, z)) in [(-26.0f32, -13.0f32), (-20.0, -12.0), (-23.0, -7.0)].into_iter().enumerate() {
                loc(x - 0.2, z + 0.1, o + if x < -22.0 { 0.3 } else { PI / 2.0 } - PI / 2.0, Act::Sit, 0.8, DAY | EVENING);
                if k != 1 {
                    loc(x + 1.5, z + 1.1, o + 2.4, Act::Stand, 1.2, EVENING);
                }
            }
            for (k, x) in [-25.0f32, -23.6, -18.5].into_iter().enumerate() {
                loc(x, -29.2, o, Act::Lean, 0.7, if k == 0 { DAY | EVENING | NIGHT } else { EVENING | NIGHT });
            }
            loc(-20.8, -29.8, o + PI - 0.5, Act::Stand, 1.0, EVENING);
        }
        Some(Kind::Football) => {
            // match day is the afternoon: a queue through the turnstiles and a crowd inside
            for k in 0..10u32 {
                loc(-2.4 + (k % 4) as f32 * 1.6, -29.4 + (k / 4) as f32 * 1.3, o + PI, Act::Queue, 0.9, DAY);
            }
            for k in 0..8u32 {
                loc(-17.0 + k as f32 * 5.0 + (h(k) % 20) as f32 / 10.0, -15.6, o + PI, Act::Stand, 1.0, DAY);
            }
            // lads having a kick-about on the pitch when there is no match
            for k in 0..4u32 {
                loc(-6.0 + k as f32 * 4.0, 3.0, o, Act::Kick, 11.0, EVENING);
            }
            loc(1.0, -29.0, o, Act::Lean, 0.7, MORNING);
        }
        Some(Kind::Allotments) => {
            for (k, (x, z)) in [(-15.0f32, -12.0f32), (12.0, -8.0), (-10.0, 12.0), (16.0, 15.0), (2.0, 2.0)].into_iter().enumerate() {
                loc(x, z, o + k as f32 * 1.3, if k % 2 == 0 { Act::Browse } else { Act::Stand }, 4.0, if k < 3 { LIGHT } else { MORNING | EVENING });
            }
        }
        Some(Kind::Shops) => {
            for (k, x) in [-18.0f32, -4.5, 9.0, 19.0].into_iter().enumerate() {
                loc(x, -15.6, o, if k % 2 == 0 { Act::Lean } else { Act::Stand }, 1.0, if k < 2 { LIGHT } else { EVENING | NIGHT });
            }
            loc(-8.0, -19.0, o + PI / 2.0, Act::Walk, 12.0, LIGHT);
        }
        Some(Kind::School) => {
            for k in 0..5u32 {
                loc(-10.0 + k as f32 * 5.0, 12.0, o, Act::Kick, 9.0, DAY);
            }
            loc(4.0, -28.5, o, Act::Stand, 1.5, MORNING);
            loc(5.2, -28.9, o + 2.0, Act::Stand, 1.5, MORNING);
        }
        Some(Kind::Field) => {
            for k in 0..6u32 {
                loc(-12.0 + k as f32 * 5.0, 0.0, o, Act::Kick, 13.0, DAY | EVENING);
            }
        }
        Some(Kind::Cemetery) => {
            loc(-12.0, -6.0, o + PI, Act::Stand, 0.8, MORNING | DAY);
        }
        Some(Kind::Church) => {
            loc(4.0, -27.0, o, Act::Stand, 1.5, DAY);
            loc(5.2, -26.6, o + 2.2, Act::Stand, 1.5, DAY);
        }
        Some(Kind::Scrapyard) => {
            loc(-3.0, -26.0, o, Act::Stand, 1.5, MORNING | DAY);
            loc(8.0, -10.0, o + 1.0, Act::Browse, 6.0, MORNING | DAY);
        }
        Some(Kind::Fair) => {
            // dealers looking the cobs over, the tack stalls and the tea tent
            for k in 0..5u32 {
                let (hx, hz) = (cx - 16.0 + k as f32 * 8.0, cz - 2.0 + (k % 2) as f32 * 1.5);
                if k != 3 {
                    put(hx + 1.9, hz + 1.6, (-1.9f32).atan2(-1.6), Act::Stand, 1.2, LIGHT);
                }
                if k % 2 == 0 {
                    put(hx - 1.6, hz + 2.2, (1.6f32).atan2(-2.2), Act::Stand, 1.2, MORNING | DAY);
                    put(hx + 2.9, hz + 0.3, (-2.9f32).atan2(-0.3), Act::Browse, 4.0, DAY);
                }
            }
            for (k, (x, z)) in [(-20.0f32, 12.0f32), (-13.0, 14.0), (-6.0, 12.5)].into_iter().enumerate() {
                put(cx + x, cz + z + 1.3, PI, Act::Stand, 0.9, LIGHT);
                if k != 1 {
                    put(cx + x + 0.4, cz + z - 1.5, 0.0, Act::Browse, 4.0, MORNING | DAY);
                }
            }
            for k in 0..3 {
                put(cx + 10.0 + k as f32 * 2.2, cz + 13.3, 0.0, Act::Queue, 0.8, LIGHT);
            }
            put(cx + 12.0, cz + 5.0, PI / 2.0, Act::Walk, 14.0, LIGHT);
            put(cx - 2.0, cz - 14.0, -PI / 2.0, Act::Walk, 16.0, MORNING | DAY);
        }
        Some(Kind::Harbour) => {
            put(cx - 14.0, cz - 12.0, 0.6, Act::Stand, 1.2, MORNING | EVENING);
            put(cx - 12.6, cz - 11.2, -2.2, Act::Stand, 1.2, MORNING);
            put(cx + 10.0, cz - 11.0, PI, Act::Browse, 5.0, MORNING | DAY);
            put(cx + 22.0, cz - 13.0, 0.0, Act::Lean, 0.8, LIGHT);
            put(cx - 8.0, cz + 11.0, PI, Act::Stand, 1.0, MORNING | DAY);
        }
        Some(Kind::Station) => {
            put(cx + 15.0, cz + 1.9, PI / 2.0, Act::Stand, 1.0, MORNING | EVENING);
            put(cx + 15.2, cz + 4.0, PI / 2.0, Act::Lean, 0.8, LIGHT);
            put(cx + 17.0, cz - 4.0, -PI / 2.0, Act::Stand, 1.5, MORNING);
        }
        Some(Kind::Pier) => {
            // anglers at the rail of the pier head, and somebody taking the air
            for (k, x) in [268.0f32, 274.0, 283.0, 291.0].into_iter().enumerate() {
                let s = if k % 2 == 0 { -1.0 } else { 1.0 };
                put(x, cz + s * 8.2, if s < 0.0 { PI } else { 0.0 }, Act::Stand, 0.7, if k < 2 { LIGHT } else { MORNING | EVENING });
            }
            put(228.0, cz + 1.0, PI / 2.0, Act::Walk, 26.0, DAY | EVENING);
            put(184.0, cz - 14.0, 0.0, Act::Walk, 18.0, LIGHT);
        }
        _ => {}
    }
    v
}

/// The spots of a block of the street grid: its landmark's (`place_spots`), or for an ordinary
/// block the kids, walkers and bench-sitters its kind has, and the queue at its bus stop. The
/// same every time. (This and `Sim::crowd_manage` are the only parts that go by block.)
pub fn spots(ci: i32, cj: i32) -> Vec<Spot> {
    if crate::roads::on() {
        // on the road graph: the people of the named places whose site is in this tile
        let (x0, z0) = (road_x(ci), road_z(cj));
        let mut v = vec![];
        for p in crate::roads::net().layout.places.iter().filter(|p| p.half > 0.0 && p.x >= x0 && p.x < x0 + CELL && p.z >= z0 && p.z < z0 + CELL) {
            if let Some(kind) = crate::plan::kind_of(&p.kind) {
                let rot = if p.face[1] < -0.5 { 0 } else if p.face[1] > 0.5 { 1 } else if p.face[0] < 0.0 { 2 } else { 3 };
                v.extend(place_spots(kind, p.x, p.z, rot, (ci, cj)));
            }
        }
        return v;
    }
    if ci > MAX_I || !crate::plan::inside(ci, cj) {
        return vec![];
    }
    let (cx, cz) = block_center(ci, cj);
    let lm = plan().landmark(ci, cj);
    let mut v = lm.map_or(vec![], |l| place_spots(l.kind, cx, cz, l.rot, (ci, cj)));
    let mut put = |x: f32, z: f32, face: f32, act: Act, r: f32, when: u8| v.push(Spot { x, z, face, act, r, when });
    let h = |s: u32| hash(ci, cj, 800 + s);
    if lm.is_none() || lm.is_some_and(|l| !l.kind.takes_block()) {
        match (cell_kind(ci, cj), district(ci, cj)) {
            (CellKind::Park, _) => {
                // a kick-about between the goals, somebody on a bench, a walker
                let home = (ci, cj) == (2, 2);
                if !home {
                    for k in 0..4u32 {
                        put(cx + 12.0 + k as f32 * 3.0, cz + 16.0, 0.0, Act::Kick, 8.0, if k < 3 { DAY | EVENING } else { EVENING });
                    }
                }
                put(cx - 2.6, cz + 9.6, PI / 2.0, Act::Sit, 0.8, DAY | EVENING);
                put(cx + 9.4, cz - 2.2, 0.0, Act::Sit, 0.8, if home { EVENING } else { MORNING | DAY });
                if !home {
                    put(cx, cz - 14.0, 0.0, Act::Walk, 12.0, MORNING | EVENING);
                }
            }
            (CellKind::Beach, _) => {
                // walkers along the promenade, more of them near the pier
                if h(1) % 2 == 0 {
                    put(181.0 + (h(2) % 8) as f32, cz + (h(3) % 40) as f32 - 20.0, 0.0, Act::Walk, 30.0, LIGHT);
                }
                if h(4) % 3 == 0 {
                    put(192.4, cz + 28.0, PI / 2.0, Act::Sit, 0.8, DAY | EVENING);
                }
            }
            (CellKind::Built, District::Suburb | District::Downtown) => {
                // kids playing out on some corners, and one doing circuits of the pavement
                if h(5) % 4 == 0 {
                    for k in 0..2 + h(6) % 2 {
                        put(cx - 24.0 + k as f32 * 2.5, cz - 30.6, 0.0, Act::Kick, 5.0, DAY | EVENING);
                    }
                }
                if h(7) % 5 == 0 {
                    put(cx + 30.6, cz, 0.0, Act::Walk, 26.0, MORNING | DAY | EVENING);
                }
            }
            (CellKind::Built, District::OldTown) => {
                if h(8) % 4 == 0 {
                    put(cx - 20.0 + (h(9) % 30) as f32, cz - 30.3, PI, Act::Lean, 0.7, DAY | EVENING);
                    put(cx - 18.8 + (h(9) % 30) as f32, cz - 30.9, 0.4, Act::Stand, 1.0, EVENING);
                }
            }
            (CellKind::Lot, _) => {
                put(cx - 8.0, cz + 9.0, PI / 2.0, Act::Walk, 14.0, MORNING | DAY);
                put(cx + 4.0, cz + 4.6, PI, Act::Stand, 1.2, DAY);
            }
            _ => {}
        }
    }
    // the queue at a bus stop on this block's side of a main road
    if district(ci, cj) != District::Country && ci <= 4 {
        let (rx, rz) = node_pos(ci, cj);
        for ew in [false, true] {
            let class = if ew { road_ew(ci, cj) } else { road_ns(ci, cj) };
            if class == Road::Main && crate::town::bus_stop(ci, cj, ew) {
                let hw = class.half();
                for k in 0..1 + hash(ci, cj, 820 + ew as u32) % 3 {
                    let a = 24.6 + k as f32 * 0.9;
                    let when = if k == 0 { LIGHT | NIGHT } else { MORNING | EVENING };
                    if ew {
                        put(rx + a, rz + hw + 0.9, PI, Act::Queue, 0.8, when);
                    } else {
                        put(rx + hw + 0.9, rz + a, -PI / 2.0, Act::Queue, 0.8, when);
                    }
                }
            }
        }
    }
    v
}

/// How many people at places there may be at once, and how near a block must be to be filled.
pub const CROWD_MAX: usize = 84;
const FILL_R: i32 = 2;

impl Sim {
    /// Fills the spots of the blocks round the player and empties those left behind. Blocks two
    /// away get every other spot, so the cost falls with distance.
    pub(crate) fn crowd_manage(&mut self, dt: f32) {
        self.crowd_t -= dt;
        if self.crowd_t > 0.0 {
            return;
        }
        self.crowd_t = 0.6;
        let (pc, now) = (cell_of(self.player.x, self.player.z), band(self.hour));
        // blocks left behind
        let far: Vec<(i32, i32)> = self.crowd.keys().filter(|k| (k.0 - pc.0).abs().max((k.1 - pc.1).abs()) > FILL_R + 1 || !self.world.cells.contains_key(k)).copied().collect();
        for k in far {
            self.crowd.remove(&k);
            for h in self.humans.iter_mut() {
                if h.stay.is_some_and(|s| s.cell == k) {
                    h.remove = true;
                }
            }
        }
        let mut count = self.humans.iter().filter(|h| h.stay.is_some() && !h.dead).count();
        for r in 0..=FILL_R {
            for di in -r..=r {
                for dj in -r..=r {
                    if di.abs().max(dj.abs()) != r {
                        continue;
                    }
                    let k = (pc.0 + di, pc.1 + dj);
                    if !self.world.cells.contains_key(&k) {
                        continue;
                    }
                    // a block is filled when it comes into range, and again when the part of
                    // the day changes (whoever is shot or run down is not replaced meanwhile)
                    let prev = self.crowd.get(&k).copied();
                    let near = r < FILL_R || prev.is_some_and(|p| p.1);
                    if prev == Some((now, near)) {
                        continue;
                    }
                    self.crowd.insert(k, (now, near));
                    let list = spots(k.0, k.1);
                    // those whose time is over go back to being passers-by
                    for h in self.humans.iter_mut() {
                        if let Some(s) = h.stay {
                            if s.cell == k && s.spot.when & now == 0 {
                                h.stay = None;
                                h.pose = 0;
                                h.node = None;
                            }
                        }
                    }
                    for (idx, s) in list.iter().enumerate() {
                        if s.when & now == 0 || (!near && idx % 2 == 1) || count >= CROWD_MAX {
                            continue;
                        }
                        // filled already when the block came into range or the day last turned
                        if prev.is_some_and(|(b, n)| s.when & b != 0 && (n || idx % 2 == 0)) {
                            continue;
                        }
                        let i = self.spawn_human(HKind::Ped, s.x, s.z);
                        let t = self.rng.range(1.0, 8.0);
                        let h = &mut self.humans[i];
                        h.heading = s.face;
                        h.y = ground_y(s.x, s.z);
                        h.stay = Some(Stay { cell: k, idx: idx as u16, spot: *s, to: (s.x, s.z), t, dodge: 0.0, dodge_dir: (0.0, 0.0) });
                        count += 1;
                    }
                }
            }
        }
    }

    /// One step of somebody at a place. Returns the velocity they want.
    pub(crate) fn stay_update(&mut self, h: &mut Human, dt: f32) {
        let Some(mut st) = h.stay else { return };
        let s = st.spot;
        st.t -= dt;
        h.pose = 0;
        // a vehicle bearing down: step smartly out of its line
        if st.dodge <= 0.0 {
            for c in &self.cars {
                let (rx, rz) = (h.x - c.x, h.z - c.z);
                let v = c.vx.hypot(c.vz);
                if v < 1.5 || rx.abs() > 14.0 || rz.abs() > 14.0 {
                    continue;
                }
                let (ux, uz) = (c.vx / v, c.vz / v);
                let (ahead, side) = (rx * ux + rz * uz, rx * uz - rz * ux);
                if ahead > 0.0 && ahead < 3.0 + v * 1.1 && side.abs() < 1.9 {
                    let sgn = if side >= 0.0 { 1.0 } else { -1.0 };
                    st.dodge = 1.1;
                    st.dodge_dir = (uz * sgn, -ux * sgn);
                    break;
                }
            }
        }
        let (mut vx, mut vz) = (0.0f32, 0.0f32);
        let walk_to = |h: &Human, to: (f32, f32), speed: f32| {
            let (dx, dz) = (to.0 - h.x, to.1 - h.z);
            let d = dx.hypot(dz);
            if d < 0.35 { (0.0, 0.0, d) } else { (dx / d * speed, dz / d * speed, d) }
        };
        let home_d = (h.x - s.x).hypot(h.z - s.z);
        let idle = |h: &mut Human, face: f32, dt: f32| h.heading = crate::sim::lerp_angle(h.heading, face, (4.0 * dt).min(1.0));
        if st.dodge > 0.0 {
            st.dodge -= dt;
            (vx, vz) = (st.dodge_dir.0 * 3.4, st.dodge_dir.1 * 3.4);
        } else {
            match s.act {
                Act::Stand | Act::Queue | Act::Sit | Act::Lean => {
                    if home_d > 0.5 {
                        let w = walk_to(h, (s.x, s.z), 1.7);
                        (vx, vz) = (w.0, w.1);
                    } else {
                        // now and then somebody stood about looks round
                        let turn = if s.act == Act::Stand { ((self.time * 0.23 + h.id as f32).sin() * 0.5).round() * 0.5 } else { 0.0 };
                        idle(h, s.face + turn, dt);
                        h.pose = match s.act {
                            Act::Sit => 1,
                            Act::Lean => 2,
                            _ => 0,
                        };
                    }
                }
                Act::Browse => {
                    let w = walk_to(h, st.to, 1.2);
                    if w.2 < 0.35 {
                        idle(h, s.face + ((h.id % 7) as f32 - 3.0) * 0.15, dt);
                        if st.t <= 0.0 {
                            st.t = self.rng.range(5.0, 14.0);
                            let a = self.rng.range(0.0, 2.0 * PI);
                            let d = self.rng.range(0.3, 1.0) * s.r;
                            st.to = (s.x + a.sin() * d, s.z + a.cos() * d);
                        }
                    } else {
                        (vx, vz) = (w.0, w.1);
                        // not getting there (a stall in the way): think again
                        if st.t < -6.0 {
                            st.to = (s.x, s.z);
                            st.t = 3.0;
                        }
                    }
                }
                Act::Walk => {
                    let w = walk_to(h, st.to, 1.35 + (h.id % 4) as f32 * 0.1);
                    if w.2 < 0.35 || st.t < -40.0 {
                        // the other end of the line
                        let (ux, uz) = (s.face.sin(), s.face.cos());
                        let side = if ((st.to.0 - s.x) * ux + (st.to.1 - s.z) * uz) > 0.0 { -1.0 } else { 1.0 };
                        st.to = (s.x + ux * s.r * side, s.z + uz * s.r * side);
                        st.t = 0.0;
                    } else {
                        (vx, vz) = (w.0, w.1);
                    }
                }
                Act::Kick => {
                    let w = walk_to(h, st.to, 3.6);
                    if w.2 < 0.35 || st.t <= 0.0 {
                        st.t = self.rng.range(0.8, 2.6);
                        let a = self.rng.range(0.0, 2.0 * PI);
                        let d = self.rng.range(0.2, 1.0) * s.r;
                        // they all go after the same ball: a point that moves round the pitch
                        let (bx, bz) = ((self.time * 0.31 + s.x).sin() * s.r * 0.6, (self.time * 0.23 + s.z).cos() * s.r * 0.35);
                        st.to = if self.rng.chance(0.6) { (s.x + bx + a.sin() * 1.5, s.z + bz + a.cos() * 1.5) } else { (s.x + a.sin() * d, s.z + a.cos() * d * 0.6) };
                    } else {
                        (vx, vz) = (w.0, w.1);
                    }
                }
            }
        }
        // never beyond the leash for long: straight back if something has carried them off
        if home_d > s.r + 14.0 && st.dodge <= 0.0 {
            let w = walk_to(h, (s.x, s.z), 1.8);
            (vx, vz) = (w.0, w.1);
            st.to = (s.x, s.z);
        }
        Sim::move_human(&self.world, h, vx, vz, dt);
        h.stay = Some(st);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;

    #[test]
    fn every_spot_is_in_its_block_and_on_open_ground() {
        let mut n = 0;
        for l in &plan().landmarks {
            let (cx, cz) = block_center(l.ci, l.cj);
            let (cell, _) = crate::town::gen_cell(l.ci, l.cj);
            for s in spots(l.ci, l.cj) {
                n += 1;
                // (the pier runs out over the sands of its block and beyond)
                let reach = if l.kind == Kind::Pier { 110.0 } else { 40.0 };
                assert!((s.x - cx).abs() <= reach && (s.z - cz).abs() <= 40.0, "{}: a spot at {:.0}, {:.0} is outside the block", l.name, s.x, s.z);
                // nobody is asked to stand inside a building
                let inside = cell.colliders.iter().any(|c| c.los && c.h > ground_y(s.x, s.z) + 2.5 && s.x > c.min_x + 0.3 && s.x < c.max_x - 0.3 && s.z > c.min_z + 0.3 && s.z < c.max_z - 0.3);
                assert!(!inside, "{}: the spot at {:.1}, {:.1} ({:?}) is inside something", l.name, s.x, s.z, s.act);
            }
        }
        assert!(n > 80, "{n} spots at the landmarks");
    }

    fn people_at(s: &Sim, cell: (i32, i32)) -> Vec<&Human> {
        s.humans.iter().filter(|h| h.stay.is_some_and(|q| q.cell == cell)).collect()
    }

    #[test]
    fn people_at_places_stay_at_their_place() {
        // the market in the morning: traders and browsers, who are still there, and still
        // within reach of their spots, two minutes later
        let m = plan().find(Kind::Market).unwrap();
        let (cx, cz) = block_center(m.ci, m.cj);
        let mut s = Sim::new(41);
        s.player.x = cx - 38.0;
        s.player.z = cz - 38.0;
        let inp = Input::default();
        for _ in 0..30 {
            s.step(&inp, 1.0 / 30.0);
        }
        let n0 = people_at(&s, (m.ci, m.cj)).len();
        assert!(n0 >= 10, "{n0} people at the market");
        assert!(s.humans.iter().filter(|h| h.stay.is_some()).count() <= CROWD_MAX);
        for _ in 0..(120 * 30) {
            s.step(&inp, 1.0 / 30.0);
        }
        let there = people_at(&s, (m.ci, m.cj));
        assert_eq!(there.len(), n0, "the same people are at the market");
        for h in there {
            let q = h.stay.unwrap().spot;
            let d = (h.x - q.x).hypot(h.z - q.z);
            assert!(d <= q.r + 2.5, "somebody ({:?}) has strayed {:.1} m from their spot", q.act, d);
            assert!((h.x - cx).abs() < 41.0 && (h.z - cz).abs() < 41.0, "somebody has left the market place");
        }
        // gunfire: they run like anyone else, and are back when it is over
        s.player.x = cx;
        s.player.z = cz - 6.0;
        let fire = Input { fire: true, ..Default::default() };
        for _ in 0..20 {
            s.step(&fire, 1.0 / 30.0);
        }
        assert!(people_at(&s, (m.ci, m.cj)).iter().filter(|h| h.panic > 0.0).count() >= n0 / 2, "the market runs from gunfire");
        s.heat.level = 0;
        s.heat.points = 0.0;
        for _ in 0..(60 * 30) {
            s.heat.level = 0;
            s.heat.points = 0.0;
            s.step(&inp, 1.0 / 30.0);
        }
        let back = people_at(&s, (m.ci, m.cj)).iter().filter(|h| !h.dead && (h.x - h.stay.unwrap().spot.x).hypot(h.z - h.stay.unwrap().spot.z) <= h.stay.unwrap().spot.r + 2.5).count();
        assert!(back * 10 >= n0 * 7, "{back} of {n0} are back at their spots");
    }

    #[test]
    fn the_part_of_the_day_changes_who_is_about() {
        let p = plan().landmarks.iter().find(|l| l.kind == Kind::Pub).unwrap();
        let (cx, cz) = block_center(p.ci, p.cj);
        let mut s = Sim::new(43);
        s.player.x = cx + 20.0;
        s.player.z = cz - 38.0;
        let inp = Input::default();
        let mut count = |s: &mut Sim, hour: f32| {
            s.hour = hour;
            for _ in 0..60 {
                s.step(&inp, 1.0 / 30.0);
            }
            people_at(s, (p.ci, p.cj)).len()
        };
        let (morning, evening) = (count(&mut s, 7.0), count(&mut s, 19.0));
        assert!(evening >= morning + 4, "the pub has {morning} outside in the morning and {evening} in the evening");
        assert!(count(&mut s, 7.5) <= morning + 1, "they go home");
    }

    #[test]
    fn somebody_stood_in_the_road_steps_out_of_the_way() {
        let mut s = Sim::new(44);
        let inp = Input::default();
        s.step(&inp, 1.0 / 30.0);
        s.humans.clear();
        s.cars.clear();
        // somebody stood in the middle of Garth Road with a car coming at them
        let (x, z) = (-80.0, 60.0);
        let i = s.spawn_human(HKind::Ped, x, z);
        let spot = Spot { x, z, face: 0.0, act: Act::Stand, r: 1.0, when: 255 };
        s.humans[i].stay = Some(Stay { cell: cell_of(x, z), idx: 999, spot, to: (x, z), t: 1.0, dodge: 0.0, dodge_dir: (0.0, 0.0) });
        let id = s.spawn_car(crate::sim::CarKind::Sedan, x, z - 22.0, 0.0, 0);
        let k = s.car_index(id).unwrap();
        s.cars[k].vz = 9.0;
        s.cars[k].hb = false;
        let mut least = f32::MAX;
        for _ in 0..90 {
            let k = s.car_index(id).unwrap();
            s.cars[k].vz = 9.0;
            s.cars[k].vx = 0.0;
            s.step(&inp, 1.0 / 30.0);
            let (h, c) = (&s.humans[0], &s.cars[s.car_index(id).unwrap()]);
            if (c.z - h.z).abs() < 2.4 {
                least = least.min((c.x - h.x).abs());
            }
        }
        assert!(!s.humans[0].dead && s.humans[0].rag.is_none(), "they were run down");
        assert!(least > 1.3, "the car passed {least:.2} m from them");
    }
}
