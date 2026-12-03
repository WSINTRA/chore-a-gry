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
use crate::footing::{self, Asker, Hint};
use chore_map::plan::Kind;
use crate::sim::{FolkId, HKind, Human, Look, Sim};
use crate::world::*;
use std::f32::consts::PI;
use crate::grid::{CELL, cell_of, road_x, road_z};
use crate::math::hash;
use crate::matchday;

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
    /// Plays the guitar for coins, the case open in front (the busker in the market place, by day
    /// until dusk: `busking`).
    Busk,
    /// Stands with a pint in a beer garden, facing the way the spot does (the screen, where there
    /// is one: then a cheer or a groan when a goal goes in, `matchday::gesture_for`).
    Drink,
    /// Sat at a picnic bench with a pint (on the spot, which is the seat: `town::TABLES`).
    DrinkSat,
}

/// Is it the busker's time to play: from eight in the morning until dusk (the sun under four
/// degrees, about eight in the evening in August)? He packs up then and goes.
pub fn busking(hour: f32) -> bool {
    hour >= 8.0 && (hour < 13.0 || crate::sun::sun_at(hour)[1] > 0.07)
}

/// Where the busker's case lies open: a metre in front of where he stands (`Spot`), its length
/// across his front, the lid's hinge on his side (x, z, and the heading the case is turned to).
pub fn busk_case(s: &Spot) -> (f32, f32, f32) {
    (s.x + s.face.sin() * 0.95, s.z + s.face.cos() * 0.95, s.face)
}

/// Parts of the day, as bits of `Spot::when`.
pub(crate) const MORNING: u8 = 1;
pub(crate) const DAY: u8 = 2;
pub(crate) const EVENING: u8 = 4;
pub(crate) const NIGHT: u8 = 8;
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

/// What somebody at a spot is dressed for, over whatever they would wear anyway.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Kit {
    #[default]
    Plain,
    /// Going to the match at Beck Lane: a red-and-white scarf (`render::folk`), now and then the
    /// club's striped shirt (or the away side's black and white).
    Fan,
    /// A steward at the ground: the hi-vis jacket.
    Steward,
}

#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub(crate) x: f32,
    pub(crate) z: f32,
    /// Heading they face (0 = +z).
    pub(crate) face: f32,
    pub(crate) act: Act,
    /// How far they may be from the spot: the reach of a browse, a walk or a kick-about, and
    /// the leash they come back on.
    pub(crate) r: f32,
    pub(crate) when: u8,
    pub(crate) kit: Kit,
}

/// The people at places: which blocks are filled, and who stays where.
#[derive(Default)]
pub struct Crowd {
    /// Blocks whose people at places are there: the part of the day they were filled for, and
    /// whether in full.
    pub(crate) cells: std::collections::HashMap<(i32, i32), (u8, bool)>,
    pub(crate) t: f32,
    /// Who is at a place, by human id: asked by person (`stay`), never walked.
    stays: std::collections::BTreeMap<u32, Stay>,
    /// Spots (block, index) the turn of the day filled while the camera could see them: put
    /// down once it cannot (`crowd_manage`).
    pub(crate) waiting: Vec<((i32, i32), usize)>,
    /// A goal on the pubs' outdoor screens, for the home side, at this time of the game: the
    /// drinkers cheer or groan at it. Asked by the beer garden's feature (`garden.rs`, which
    /// keeps it and hands it in here before every step).
    pub(crate) goal: Option<f32>,
}

impl Crowd {
    /// Where person `id` stays, if they are one of the people at a place.
    pub(crate) fn stay(&self, id: u32) -> Option<Stay> {
        self.stays.get(&id).copied()
    }

    pub(crate) fn set_stay(&mut self, id: u32, st: Option<Stay>) {
        match st {
            Some(st) => {
                self.stays.insert(id, st);
            }
            None => {
                self.stays.remove(&id);
            }
        }
    }

    /// Takes person `id`'s stay away, giving back what it was.
    /// What the pubs' screens show at `time`: the match, with the goal asked for of it, if one
    /// was (`goal`).
    pub(crate) fn showing(&self, time: f32) -> matchday::Telly {
        matchday::telly(time, self.goal)
    }

    pub(crate) fn take_stay(&mut self, id: u32) -> Option<Stay> {
        self.stays.remove(&id)
    }
}

/// What a pedestrian at a place carries.
#[derive(Clone, Copy, Debug)]
pub struct Stay {
    pub(crate) cell: (i32, i32),
    pub idx: u16,
    pub(crate) spot: Spot,
    /// Where they are heading at the moment (browse, walk, kick).
    pub(crate) to: (f32, f32),
    /// Time until they next do something.
    pub(crate) t: f32,
    /// Stepping out of a vehicle's way: seconds left, and which way.
    pub(crate) dodge: f32,
    pub(crate) dodge_dir: (f32, f32),
}

/// A point of a landmark's own frame (front at local -z, x along it) in the world, for a
/// landmark whose front looks along the unit vector `f` (as `roads::spots::local`).
fn at(cx: f32, cz: f32, f: [f32; 2], x: f32, z: f32) -> (f32, f32) {
    (cx - f[1] * x - f[0] * z, cz + f[0] * x - f[1] * z)
}
/// Heading of somebody looking out of a landmark's front.
fn out(f: [f32; 2]) -> f32 {
    f[0].atan2(f[1])
}

/// Is the market stall in row `r`, place `k` put up? (`town::places::market`, which builds them.)
pub use crate::town::market_stall;

/// Who is to be found at a place of a given kind, and when: the place is its middle (`cx`,
/// `cz`), the way its front looks (`face`, a unit vector on the map) and a key that fixes its
/// random choices. Nothing here knows about the roads, so it holds for a place put anywhere.
pub(crate) fn place_spots(kind: Kind, cx: f32, cz: f32, face: [f32; 2], key: (i32, i32), screen: bool) -> Vec<Spot> {
    if kind == Kind::Football {
        return ground_spots(cx, cz, face, key);
    }
    let mut v: Vec<Spot> = vec![];
    let (ci, cj) = key;
    let rot = face;
    let o = out(rot);
    let mut put = |x: f32, z: f32, face: f32, act: Act, r: f32, when: u8| v.push(Spot { x, z, face, act, r, when, kit: Kit::Plain });
    // in the place's own frame
    let mut loc = |x: f32, z: f32, face: f32, act: Act, r: f32, when: u8| {
        let (wx, wz) = at(cx, cz, rot, x, z);
        put(wx, wz, face, act, r, when)
    };
    let h = |s: u32| hash(ci, cj, 800 + s);
    match Some(kind) {
        Some(Kind::Market) => market_spots(&mut loc, &h, o, key),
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
        Some(Kind::Pub) => pub_spots(&mut loc, (cx, cz), rot, screen),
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
        Some(Kind::Fair) => fair_spots(&mut put, cx, cz),
        Some(Kind::Harbour) => {
            put(cx - 14.0, cz - 12.0, 0.6, Act::Stand, 1.2, MORNING | EVENING);
            put(cx - 12.6, cz - 11.2, -2.2, Act::Stand, 1.2, MORNING);
            put(cx + 10.0, cz - 11.0, PI, Act::Browse, 5.0, MORNING | DAY);
            put(cx + 22.0, cz - 13.0, 0.0, Act::Lean, 0.8, LIGHT);
            put(cx - 8.0, cz + 11.0, PI, Act::Stand, 1.0, MORNING | DAY);
        }
        Some(Kind::Station) => {
            // on the forecourt by the booking hall's door (`town::station_spots`)
            let acts = [(Act::Stand, 1.0, MORNING | EVENING), (Act::Lean, 0.8, LIGHT), (Act::Stand, 1.5, MORNING)];
            for ((x, z, f), (act, r, when)) in crate::town::station_spots(cx, cz).into_iter().zip(acts) {
                put(x, z, f, act, r, when);
            }
        }
        Some(Kind::Pier) => pier_spots(&mut put, cz),
        _ => {}
    }
    v
}

/// Puts one spot of a place (`place_spots`): where, facing which way, doing what, within what
/// radius, and at which times of day.
type Put<'a> = &'a mut dyn FnMut(f32, f32, f32, Act, f32, u8);

/// The market's people (`place_spots`, in the place's own frame): the traders behind the stalls
/// that are put up and those looking them over (`h` the place's hash), the benches, the busker.
fn market_spots(loc: Put, h: &dyn Fn(u32) -> u32, o: f32, key: (i32, i32)) {
    let (ci, cj) = key;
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
    // the busker, in the open middle of the square, playing to the benches
    loc(-1.5, -10.2, o + PI, Act::Busk, 0.6, LIGHT);
    loc(0.0, -9.5, o + PI, Act::Stand, 1.5, EVENING | NIGHT);
}

/// A pub's people (`place_spots`, in the place's own frame; the place is at `c`, its front
/// looking along `rot`): the drinkers in its beer garden, watching the match if it has a
/// `screen`.
fn pub_spots(loc: Put, (cx, cz): (f32, f32), rot: [f32; 2], screen: bool) {
    let o = out(rot);
    // the drinkers in the beer garden (`garden.rs`, `town/pubs.rs`), afternoons and
    // evenings, none in the morning: on the benches of the picnic tables, and where the
    // pub has its screen, a crowd watching the match, all of them facing it
    use crate::town::{BENCH_OFF, SCREEN, TABLES};
    for (k, (x, z)) in TABLES.into_iter().enumerate() {
        for (j, dx) in [-0.45f32, 0.45].into_iter().enumerate() {
            // (the bench on the house side faces the far fence and the screen; without a
            // screen somebody sits across the table too)
            let when = if j == 0 || k == 2 { DAY | EVENING } else { EVENING };
            loc(x + dx, z - BENCH_OFF, o + PI, Act::DrinkSat, 0.5, when);
            if !screen && j == 1 && k != 2 {
                loc(x - dx, z + BENCH_OFF, o, Act::DrinkSat, 0.5, EVENING);
            }
        }
    }
    if screen {
        // stood about round the tables, looking at the screen
        for (k, (x, z)) in [(-28.4f32, -8.6f32), (-28.0, -6.8), (-15.2, -8.0), (-15.6, -6.2), (-24.6, -16.6), (-19.2, -16.7), (-26.9, -7.6)].into_iter().enumerate() {
            let (wx, wz) = at(cx, cz, rot, x, z);
            let (sx, sz) = at(cx, cz, rot, SCREEN.0, SCREEN.1);
            loc(x, z, (sx - wx).atan2(sz - wz), Act::Drink, 0.6, if k < 4 { DAY | EVENING } else { EVENING });
        }
    } else {
        loc(-28.6, -8.0, o + PI - 0.6, Act::Drink, 0.6, EVENING);
    }
    for (k, x) in [-25.0f32, -23.6, -18.5].into_iter().enumerate() {
        loc(x, -29.2, o, Act::Lean, 0.7, if k == 0 { DAY | EVENING | NIGHT } else { EVENING | NIGHT });
    }
    loc(-20.8, -29.8, o + PI - 0.5, Act::Stand, 1.0, EVENING);
}

/// Who drinks in a beer garden: one of the ordinary townspeople (`look::TOWN`: the ten models,
/// not the townsfolk with their prams and trolleys), a woman at one table spot in five and
/// otherwise a man, by where they sit, at their own height.
fn drinker_look(look: Look, x: f32, z: f32) -> Look {
    const MEN: [u32; 8] = [0, 1, 2, 3, 4, 7, 8, 9];
    let h = hash((x * 4.0).round() as i32, (z * 4.0).round() as i32, 957);
    let model = if h % 5 == 0 { 5 + (h >> 8) % 2 } else { MEN[((h >> 8) % 8) as usize] };
    Look::Town(look.to_u32() & 0xffff).wearing(model)
}

/// The horse fair's people (`place_spots`, on the map).
fn fair_spots(put: Put, cx: f32, cz: f32) {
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

/// The pier's people (`place_spots`, on the map).
fn pier_spots(put: Put, cz: f32) {
    // (`town::places::pier` builds the pier to its own numbers: the rods propped at the
    // head's rails, the seats down the neck)
    use crate::town::PIER_HEAD;
    // anglers at the rail of the pier head, by their rods, facing out to sea
    let rods = [(28.0f32, -1.0f32, LIGHT), (29.5, 1.0, LIGHT), (31.5, -1.0, MORNING | EVENING), (33.5, 1.0, LIGHT | EVENING), (35.0, -1.0, MORNING | DAY)];
    for (x, s, when) in rods {
        put(PIER_HEAD + x - 0.6, cz + s * 9.6, if s < 0.0 { PI } else { 0.0 }, Act::Stand, 0.5, when);
    }
    // folk taking the air down the neck and on the landing, two sat on the seats
    put(262.0, cz + 1.0, PI / 2.0, Act::Walk, 14.0, DAY | EVENING);
    put(268.0, cz - 1.5, PI / 2.0, Act::Walk, 10.0, LIGHT);
    put(236.0, cz + 1.0, PI / 2.0, Act::Walk, 7.0, DAY);
    put(264.5, cz + 3.85, PI, Act::Sit, 0.6, DAY | EVENING);
    put(274.5, cz - 3.85, 0.0, Act::Sit, 0.6, LIGHT);
    put(184.0, cz - 14.0, 0.0, Act::Walk, 18.0, LIGHT);
}

/// Beck Lane Ground (`town::stadium`): match day is the afternoon, or an evening under the
/// floodlights. Queues at the turnstiles along the main stand's front (gates 1 to 10 west of the
/// entrance, 11 to 16 east) and at the away end's, fans about the programme huts, all in the
/// club's scarves; the stewards in their hi-vis at the gates and the doors; of a morning the
/// steward on the door. The fans walking up Beckfoot Road are `spots`'. (Nobody on the pitch: it
/// is inside the stands.)
fn ground_spots(cx: f32, cz: f32, face: [f32; 2], key: (i32, i32)) -> Vec<Spot> {
    let (ci, cj) = key;
    let o = out(face);
    let h = |s: u32| hash(ci, cj, 800 + s);
    let half = crate::town::STADIUM_HALF;
    let mut v2: Vec<Spot> = vec![];
    let mut put = |x: f32, z: f32, hd: f32, act: Act, r: f32, when: u8, kit: Kit| {
        let (wx, wz) = at(cx, cz, face, x, z);
        v2.push(Spot { x: wx, z: wz, face: hd, act, r, when, kit })
    };
    let zq = -half + 4.0;
    for g in 0..16u32 {
        let x = if g < 10 { -38.5 + (g as f32 + 0.5) * 1.4 } else { 29.5 + (g as f32 - 9.5) * 1.4 };
        for k in 0..1 + h(g) % 4 {
            put(x + (h(20 + g * 4 + k) % 10) as f32 * 0.03, zq - 0.8 - k as f32 * 0.85, o + PI, Act::Queue, 0.7, if k < 2 { DAY | EVENING } else { DAY }, Kit::Fan);
        }
    }
    for k in 0..6u32 {
        let x = -46.5 + (k % 2) as f32 * 93.0 + (h(60 + k) % 30) as f32 / 10.0 - 1.5;
        put(x, -half + 4.6 + (k / 2) as f32 * 0.9, o + PI + (k as f32 - 2.5) * 0.4, Act::Browse, 4.0, DAY, Kit::Fan);
    }
    // fans walking along the forecourt to their gates
    for k in 0..8u32 {
        let x = -44.0 + k as f32 * 11.5 + (h(70 + k) % 40) as f32 / 10.0;
        // (in front of the entrance block and the turnstiles, along the edge of the forecourt)
        put(x, -half + 0.8 + (k % 2) as f32 * 0.4, o + if k % 2 == 0 { PI / 2.0 } else { -PI / 2.0 }, Act::Walk, 9.0, if k < 5 { DAY | EVENING } else { DAY }, Kit::Fan);
    }
    // (the away end's turnstiles, on the east end's outer face)
    for k in 0..5u32 {
        put(half - 0.2 - (k % 2) as f32 * 0.9, -1.0 - 5.6 + (k as f32 + 0.5) * 2.2, o + PI / 2.0, Act::Queue, 0.7, DAY, Kit::Fan);
    }
    for (x, z, when) in [(-40.0f32, -half + 1.4, DAY | EVENING), (-24.0, -half + 1.4, DAY), (-6.0, -half + 1.0, DAY | EVENING), (6.0, -half + 1.0, DAY), (28.0, -half + 1.4, DAY | EVENING), (39.0, -half + 1.4, DAY)] {
        put(x, z, o, Act::Stand, 1.2, when, Kit::Steward);
    }
    put(half - 0.4, 6.0, o - PI / 2.0, Act::Stand, 1.0, DAY | EVENING, Kit::Steward);
    put(-5.4, -half + 1.2, o, Act::Lean, 0.7, MORNING, Kit::Steward);
    v2
}

/// The spots of an 80 m tile: the people of the named places that stand in it
/// (`place_spots`), the queue at its bus stops, kids playing out on the estate pavements,
/// somebody stood at a terrace door, bench-sitters and walkers on the greens and in the parks.
/// The same every time. (This and `Sim::crowd_manage` are the only parts that go by tile.)
pub fn spots(ci: i32, cj: i32) -> Vec<Spot> {
    use crate::roads::layout::PlotKind;
    let n = crate::roads::net();
    let (x0, z0) = (road_x(ci), road_z(cj));
    let inside = |x: f32, z: f32| x >= x0 && x < x0 + CELL && z >= z0 && z < z0 + CELL;
    let mut v = vec![];
    for p in n.layout.places.iter().filter(|p| inside(p.x, p.z)) {
        if let Some(kind) = chore_map::plan::kind_of(&p.kind) {
            v.extend(place_spots(kind, p.x, p.z, p.face, (ci, cj), crate::town::has_screen(&p.name)));
        }
    }
    // the fans walking to the match along the road in front of the football ground, on both
    // pavements, to and fro up to 70 m either way of its front, in the club's scarves
    for p in n.layout.places.iter().filter(|p| p.kind == "football" && inside(p.x, p.z)) {
        let front = [p.x + p.face[0] * p.half, p.z + p.face[1] * p.half];
        let Some(hit) = n.nearest(front[0], front[1], 40.0) else { continue };
        let ed = &n.edges[hit.edge as usize];
        let c = ed.class;
        let key = hash(n.ekey(hit.edge), 3, 840);
        for k in 0..20i32 {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let ds = (k / 2 - 5) as f32 * 13.0 + (hash(key as i32, k, 841) % 9) as f32;
            let sp = n.slide(crate::roads::spots::Spot { e: hit.edge, s: hit.s, side }, ds);
            let q = n.out(sp, c.half() + c.verge() + c.pavement() * 0.5);
            let d = ed.at(sp.s).1;
            // (walking towards the ground's front, whichever way that is along the road)
            let to = (front[0] - q[0]) * d[0] + (front[1] - q[1]) * d[1];
            let face = if to >= 0.0 { d[0].atan2(d[1]) } else { (-d[0]).atan2(-d[1]) };
            v.push(Spot { x: q[0], z: q[1], face, act: Act::Walk, r: 16.0, when: if k < 10 { DAY | EVENING } else { DAY }, kit: Kit::Fan });
        }
    }
    let mut put = |x: f32, z: f32, face: f32, act: Act, r: f32, when: u8| v.push(Spot { x, z, face, act, r, when, kit: Kit::Plain });
    // the queue at a bus stop: along the pavement behind the flag, facing the way the bus comes
    for b in crate::sim::bus::stops() {
        let q = n.out(b.spot, 0.0);
        if !inside(q[0], q[1]) {
            continue;
        }
        let c = n.edges[b.spot.e as usize].class;
        let d = n.lane_dir(b.spot);
        let k0 = hash(n.ekey(b.spot.e), 1, 820);
        for k in 0..1 + k0 % 3 {
            let sp = crate::roads::spots::Spot { s: b.spot.s + b.spot.side * (5.0 + k as f32 * 0.9), ..b.spot };
            let p = n.out(sp, c.half() + c.verge() + 0.9);
            let when = if k == 0 { LIGHT | NIGHT } else { MORNING | EVENING };
            put(p[0], p[1], (-d[0]).atan2(-d[1]), Act::Queue, 0.8, when);
        }
    }
    // kids playing out on some estate pavements, somebody at a terrace door of an evening
    for i in n.plots_in(x0, z0, x0 + CELL, z0 + CELL) {
        let p = &n.plots[i as usize];
        let h = hash(n.plot_key(i), 5, 830);
        let (tx, tz) = (-p.nz, p.nx);
        let out = (-p.nx).atan2(-p.nz);
        match p.kind {
            PlotKind::Semi | PlotKind::Row | PlotKind::Flats if h % 23 == 0 => {
                for k in 0..2 + (h >> 8) % 2 {
                    let a = k as f32 * 2.5 - 2.5;
                    put(p.x - p.nx * 1.4 + tx * a, p.z - p.nz * 1.4 + tz * a, out, Act::Kick, 5.0, DAY | EVENING);
                }
            }
            PlotKind::Semi if h % 31 == 1 => put(p.x - p.nx * 1.2, p.z - p.nz * 1.2, (tx).atan2(tz), Act::Walk, 24.0, MORNING | DAY | EVENING),
            PlotKind::Terrace if h % 19 == 0 => {
                put(p.x - p.nx * 0.5, p.z - p.nz * 0.5, out, Act::Lean, 0.7, DAY | EVENING);
                put(p.x - p.nx * 1.4 + tx * 1.1, p.z - p.nz * 1.4 + tz * 1.1, out + PI + 0.4, Act::Stand, 1.0, EVENING);
            }
            _ => {}
        }
    }
    // the greens and parks: somebody on a bench, a walker, a kick-about on the bigger ones
    for (ai, a) in n.layout.areas.iter().enumerate() {
        if !matches!(a.kind.as_str(), "park" | "green") || a.bb.2 < x0 || a.bb.0 > x0 + CELL || a.bb.3 < z0 || a.bb.1 > z0 + CELL {
            continue;
        }
        let home = n.layout.places.iter().any(|p| p.kind == "camp" && crate::roads::poly_contains(&a.poly, [p.x, p.z]));
        let c = [x0 + CELL * 0.5, z0 + CELL * 0.5];
        if !crate::roads::poly_contains(&a.poly, c) || crate::roads::poly_dist(&a.poly, c) < 8.0 {
            continue;
        }
        let h = hash(ci, cj, 840 + ai as u32);
        if !home && h % 2 == 0 && crate::roads::poly_dist(&a.poly, c) > 16.0 {
            for k in 0..4u32 {
                put(c[0] - 4.5 + k as f32 * 3.0, c[1] + 6.0, 0.0, Act::Kick, 8.0, if k < 3 { DAY | EVENING } else { EVENING });
            }
        }
        put(c[0] - 6.0, c[1] - 5.0, PI / 2.0, Act::Stand, 1.5, if home { EVENING } else { DAY | EVENING });
        if !home {
            put(c[0] + 4.0, c[1] - 9.0, 0.0, Act::Walk, 10.0, MORNING | EVENING);
        }
    }
    v
}

/// How far from a bench a `Act::Sit` spot may be and still be sat on it (metres).
const BENCH_REACH: f32 = 1.6;
/// How near its seat somebody walking to sit on a bench sits down onto it (metres: people on
/// their feet are kept 1 m off a standing bench, `Sim` props).
const SIT_DOWN: f32 = 1.4;

/// How many people at places there may be at once, and how near a block must be to be filled.
pub(crate) const CROWD_MAX: usize = 84;
const FILL_R: i32 = 2;

/// The ten passers-by's models (`look::TOWN`, `Look::town_model`) a fan may be in their own
/// clothes: not the two football shirts (2 the away side's, 3 the club's), not the workman's
/// hi-vis (7: that is the stewards').
const FAN_OWN: [u32; 7] = [0, 1, 4, 5, 6, 8, 9];

impl Sim {
    /// The look of a fan going to the match at (`x`, `z`), `me` just put there: by where they
    /// are, not by the game's random numbers, so a spot keeps its fan. About one in four in the
    /// club's striped shirt and one in ten in the away side's; the rest in their own clothes, each
    /// at a height of their own. Nobody is dressed as a fan within a few metres of them already is
    /// (it was one in three in the same shirt and shorts, and a queue of them side by side: V43).
    fn fan_look(&self, me: usize, x: f32, z: f32) -> Look {
        let key = hash((x * 4.0).round() as i32, (z * 4.0).round() as i32, 8411);
        let near: Vec<u32> = self.humans.iter().enumerate().filter(|(k, o)| *k != me && o.scarf && (o.x - x).hypot(o.z - z) < 4.5).filter_map(|(_, o)| o.look.town_model()).collect();
        // (height and the rest of the look from the key; never one of the townsfolk or the cast)
        let base = Look::Town((key >> 4) & !crate::look::CAST_BIT);
        let first = match key % 100 {
            0..=24 => crate::look::CLUB_SHIRT,
            25..=34 => crate::look::AWAY_SHIRT,
            r => FAN_OWN[(r as usize + (key >> 12) as usize) % FAN_OWN.len()],
        };
        // the first choice, or the next of the own-clothes models nobody near is in
        let start = FAN_OWN.iter().position(|m| *m == first).unwrap_or((key >> 20) as usize % FAN_OWN.len());
        let pick = std::iter::once(first).chain((1..=FAN_OWN.len()).map(|k| FAN_OWN[(start + k) % FAN_OWN.len()])).find(|m| !near.contains(m)).unwrap_or(first);
        base.wearing(pick)
    }

    /// Fills the spots of the blocks round the player and empties those left behind. Blocks two
    /// away get every other spot, so the cost falls with distance.
    pub(crate) fn crowd_manage(&mut self, dt: f32) {
        self.crowd.t -= dt;
        if self.crowd.t > 0.0 {
            return;
        }
        self.crowd.t = 0.6;
        let (pc, now) = (cell_of(self.player.x, self.player.z), band(self.hour));
        // blocks left behind
        let far: Vec<(i32, i32)> = self.crowd.cells.keys().filter(|k| (k.0 - pc.0).abs().max((k.1 - pc.1).abs()) > FILL_R + 1 || !self.world.cells.contains_key(k)).copied().collect();
        for k in far {
            self.crowd.cells.remove(&k);
            for h in self.humans.iter_mut() {
                if self.crowd.stay(h.id).is_some_and(|s| s.cell == k) {
                    h.remove = true;
                }
            }
        }
        let mut count = self.humans.iter().filter(|h| self.crowd.stay(h.id).is_some() && !h.dead).count();
        // a new picture: whoever is waiting may be put down where the camera can see
        let fresh = self.new_picture();
        // those waiting for the camera to be off their spot (the day turned while he was
        // looking): put down once it is, if their block is still filled for this part of the day
        // and nobody is there
        let mut lists: std::collections::HashMap<(i32, i32), Vec<Spot>> = Default::default();
        for (k, idx) in std::mem::take(&mut self.crowd.waiting) {
            if self.crowd.cells.get(&k).map(|c| c.0) != Some(now) || count >= CROWD_MAX {
                continue;
            }
            let Some(s) = lists.entry(k).or_insert_with(|| spots(k.0, k.1)).get(idx).copied() else { continue };
            if s.when & now == 0 || self.in_closed(s.x, s.z) || self.humans.iter().any(|h| self.crowd.stay(h.id).is_some_and(|st| st.cell == k && st.idx as usize == idx)) {
                continue;
            }
            if !fresh && self.seen_near(s.x, s.z) {
                self.crowd.waiting.push((k, idx));
                continue;
            }
            self.crowd_put(k, idx, &s);
            count += 1;
        }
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
                    let prev = self.crowd.cells.get(&k).copied();
                    let near = r < FILL_R || prev.is_some_and(|p| p.1);
                    if prev == Some((now, near)) {
                        continue;
                    }
                    self.crowd.cells.insert(k, (now, near));
                    let list = spots(k.0, k.1);
                    // those whose time is over go back to being passers-by
                    for h in self.humans.iter_mut() {
                        if let Some(s) = self.crowd.stay(h.id) {
                            if s.cell == k && s.spot.when & now == 0 {
                                self.crowd.set_stay(h.id, None);
                                h.pose = 0;
                                h.node = None;
                                if crate::gesture::holds_pint(h.gesture) {
                                    h.gesture = 0;
                                }
                            }
                        }
                    }
                    for (idx, s) in list.iter().enumerate() {
                        // (STORY HOOK: nobody is put to stand about where a story scene keeps
                        // the place its own: a `clear`, or a cut scene's set)
                        if s.when & now == 0 || (!near && idx % 2 == 1) || count >= CROWD_MAX || self.in_closed(s.x, s.z) || (s.act == Act::Busk && !busking(self.hour)) {
                            continue;
                        }
                        // filled already when the block came into range or the day last turned
                        if prev.is_some_and(|(b, n)| s.when & b != 0 && (n || idx % 2 == 0)) {
                            continue;
                        }
                        // the day turned: somebody new on a spot the camera can see within 100 m
                        // waits until it is off it (`pops`), unless this is a new picture. (A
                        // block coming into range, 160 m off and more, or filled in full at 80 m
                        // and more, is filled at once.)
                        if prev.is_some_and(|p| p.0 != now) && !fresh && self.seen_near(s.x, s.z) {
                            self.crowd.waiting.push((k, idx));
                            continue;
                        }
                        self.crowd_put(k, idx, s);
                        count += 1;
                    }
                }
            }
        }
    }

    /// Somebody put down on spot `idx` of block `k` (`crowd_manage`).
    fn crowd_put(&mut self, k: (i32, i32), idx: usize, s: &Spot) {
        let i = self.spawn_human(HKind::Ped, s.x, s.z);
        let fan = (s.kit == Kit::Fan).then(|| self.fan_look(i, s.x, s.z));
        let t = self.rngs.crowd.range(1.0, 8.0);
        let h = &mut self.humans[i];
        // the busker is himself; anybody else is somebody of this part of the
        // town (nobody with a pram or a trolley sits on a bench, stands in a
        // queue, where there is no room for it, or plays football)
        let raw = h.look;
        h.look = match s.act {
            // (at the height he was given)
            Act::Busk => Look::Folk(FolkId::Busker, (h.look.to_u32() >> 8) as u8),
            Act::Kick => h.look,
            // the drinkers: ordinary townspeople, mostly men
            Act::Drink | Act::DrinkSat => drinker_look(h.look, s.x, s.z),
            _ => {
                let l = crate::sim::folk_look(h.look, s.x, s.z);
                let carts = matches!(l.folk(), Some(FolkId::Mum | FolkId::Pensioner));
                let room = crate::sim::gear_at(l, s.x, s.z, s.face).map_or(true, |c| c.discs().iter().all(|d| !self.world.blocked(d.0, d.1, c.r)));
                if carts && (matches!(s.act, Act::Sit | Act::Queue) || !room) { h.look } else { l }
            }
        };
        // going to the match: the scarf, and who they are by where they are
        // (`fan_look`); the stewards in hi-vis
        match s.kit {
            Kit::Fan => {
                h.look = fan.unwrap_or(raw);
                h.scarf = true;
            }
            Kit::Steward => h.look = raw.wearing(crate::look::WORKMAN),
            Kit::Plain => {}
        }
        h.heading = s.face;
        h.y = footing::at(s.x, s.z, Asker::Walker, Hint::NONE).y;
        self.crowd.set_stay(h.id, Some(Stay { cell: k, idx: idx as u16, spot: *s, to: (s.x, s.z), t, dodge: 0.0, dodge_dir: (0.0, 0.0) }));
    }

    /// Where somebody sat at a spot near (`x`, `z`) sits on the bench there: on its seat (its
    /// middle a little back towards the backrest, along it as far as the spot is, so that two
    /// can share it), facing out of it. None when no standing bench is within `BENCH_REACH`.
    /// (`assets/props.py` `bench`: the seat faces the model's front, +z under the prop's yaw.)
    pub(crate) fn bench_seat(&self, x: f32, z: f32) -> Option<(f32, f32, f32)> {
        let b = self
            .props
            .iter()
            .filter(|p| p.kind == PropKind::Bench && p.state == 0)
            .map(|p| ((p.x - x).hypot(p.z - z), p))
            .filter(|(d, _)| *d < BENCH_REACH)
            .min_by(|a, b| a.0.total_cmp(&b.0))?
            .1;
        // the bench's front (where a sitter faces) and its length
        let (fx, fz) = (b.yaw.sin(), b.yaw.cos());
        let (ax, az) = (fz, -fx);
        let along = ((x - b.x) * ax + (z - b.z) * az).clamp(-0.45, 0.45);
        Some((b.x + ax * along - fx * 0.06, b.z + az * along - fz * 0.06, b.yaw))
    }

    /// One step of somebody at a place. Returns the velocity they want.
    pub(crate) fn stay_update(&mut self, h: &mut Human, dt: f32) {
        let Some(mut st) = self.crowd.stay(h.id) else { return };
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
        let idle = |h: &mut Human, face: f32, dt: f32| h.heading = crate::math::lerp_angle(h.heading, face, (4.0 * dt).min(1.0));
        let pace = h.look.pace();
        // the busker at dusk: he packs up and goes, a passer-by from now on
        if s.act == Act::Busk && !busking(self.hour) {
            h.gesture = 0;
            h.node = None;
            self.crowd.set_stay(h.id, None);
            return;
        }
        if st.dodge > 0.0 {
            st.dodge -= dt;
            (vx, vz) = (st.dodge_dir.0 * 3.4, st.dodge_dir.1 * 3.4);
        } else {
            match s.act {
                Act::Busk => {
                    if home_d > 0.35 {
                        h.gesture = 0;
                        let w = walk_to(h, (s.x, s.z), 1.5);
                        (vx, vz) = (w.0, w.1);
                    } else {
                        idle(h, s.face, dt);
                        h.gesture = crate::gesture::STRUM;
                    }
                }
                Act::Drink | Act::DrinkSat => {
                    if home_d > 0.4 {
                        h.gesture = 0;
                        let w = walk_to(h, (s.x, s.z), 1.5);
                        (vx, vz) = (w.0, w.1);
                    } else {
                        if s.act == Act::DrinkSat {
                            // on the bench's seat, square to the table
                            h.x = s.x;
                            h.z = s.z;
                            h.heading = s.face;
                            h.pose = 1;
                        } else {
                            idle(h, s.face, dt);
                        }
                        // the match on the screen they are watching, if it is on
                        let watching = matchday::on(self.hour) && matchday::screens().iter().any(|sc| (sc.x - s.x).hypot(sc.z - s.z) < matchday::RANGE);
                        h.gesture = if watching { matchday::gesture_for(&self.crowd.showing(self.time), h.id) } else { crate::gesture::PINT };
                    }
                }
                Act::Stand | Act::Queue | Act::Sit | Act::Lean => {
                    // sat: on the seat of the bench there, facing out of it (the spot is only
                    // near it, and people walking are kept off a standing bench's footprint, so
                    // whoever is nearly there sits down onto it)
                    let seat = if s.act == Act::Sit { self.bench_seat(s.x, s.z) } else { None };
                    let at_seat = seat.is_some_and(|(bx, bz, _)| (h.x - bx).hypot(h.z - bz) < SIT_DOWN);
                    if home_d > 0.5 && !at_seat {
                        let w = walk_to(h, (s.x, s.z), 1.7);
                        (vx, vz) = (w.0, w.1);
                    } else {
                        // now and then somebody stood about looks round
                        let turn = if s.act == Act::Stand { ((self.time * 0.23 + h.id as f32).sin() * 0.5).round() * 0.5 } else { 0.0 };
                        if let Some((bx, bz, bh)) = seat {
                            h.x = bx;
                            h.z = bz;
                            h.heading = bh;
                            (st.spot.x, st.spot.z, st.spot.face) = (bx, bz, bh);
                        } else {
                            idle(h, s.face + turn, dt);
                        }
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
                            st.t = self.rngs.crowd.range(5.0, 14.0);
                            let a = self.rngs.crowd.range(0.0, 2.0 * PI);
                            let d = self.rngs.crowd.range(0.3, 1.0) * s.r;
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
                    let w = walk_to(h, st.to, (1.35 + (h.id % 4) as f32 * 0.1) * pace);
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
                        st.t = self.rngs.crowd.range(0.8, 2.6);
                        let a = self.rngs.crowd.range(0.0, 2.0 * PI);
                        let d = self.rngs.crowd.range(0.2, 1.0) * s.r;
                        // they all go after the same ball: a point that moves round the pitch
                        let (bx, bz) = ((self.time * 0.31 + s.x).sin() * s.r * 0.6, (self.time * 0.23 + s.z).cos() * s.r * 0.35);
                        st.to = if self.rngs.crowd.chance(0.6) { (s.x + bx + a.sin() * 1.5, s.z + bz + a.cos() * 1.5) } else { (s.x + a.sin() * d, s.z + a.cos() * d * 0.6) };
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
        // CARRY HOOK (sim/carry.rs): with a pram, wait for whoever is in its way
        let v = vx.hypot(vz);
        if st.dodge <= 0.0 && v > 0.01 {
            let (_, _, k) = self.give_way(h, vx / v, vz / v, dt, false);
            (vx, vz) = (vx * k, vz * k);
        }
        Sim::move_human(&self.world, h, vx, vz, dt);
        self.crowd.set_stay(h.id, Some(st));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;

    #[test]
    fn every_spot_is_near_its_tile_and_on_open_ground() {
        let mut n = 0;
        for l in &crate::roads::net().layout.places {
            let (ci, cj) = cell_of(l.x, l.z);
            let mut w = World::default();
            for dj in -1..=1 {
                for di in -1..=1 {
                    w.cells.insert((ci + di, cj + dj), crate::town::gen_cell(ci + di, cj + dj).0);
                }
            }
            for s in spots(ci, cj) {
                n += 1;
                // (the pier runs out over the sands and beyond)
                let reach = if l.kind == "pier" { 110.0 } else { 50.0 };
                assert!((s.x - l.x).abs() <= reach + 40.0 && (s.z - l.z).abs() <= 90.0, "{}: a spot at {:.0}, {:.0} is far from its tile", l.name, s.x, s.z);
                // nobody is asked to stand inside a building
                let (mut x, mut z) = (s.x, s.z);
                w.collide_circle(&mut x, &mut z, 0.25);
                assert!((x - s.x).hypot(z - s.z) < 0.6, "{}: the spot at {:.1}, {:.1} ({:?}) is inside something", l.name, s.x, s.z, s.act);
            }
        }
        assert!(n > 80, "{n} spots at the places");
    }

    struct M {
        ci: i32,
        cj: i32,
    }

    fn people_at(s: &Sim, cell: (i32, i32)) -> Vec<&Human> {
        s.humans.iter().filter(|h| s.crowd.stay(h.id).is_some_and(|q| q.cell == cell)).collect()
    }

    #[test]
    fn people_at_places_stay_at_their_place() {
        // the market in the morning: traders and browsers, who are still there, and still
        // within reach of their spots, two minutes later
        let m = crate::roads::net().layout.place("Market Place").unwrap();
        let (cx, cz) = (m.x, m.z);
        let m = cell_of(cx, cz);
        let m = M { ci: m.0, cj: m.1 };
        let mut s = Sim::new(41);
        s.player.x = cx - 38.0;
        s.player.z = cz - 38.0;
        let inp = Input::default();
        for _ in 0..30 {
            s.step(&inp, 1.0 / 30.0);
        }
        let n0 = people_at(&s, (m.ci, m.cj)).len();
        assert!(n0 >= 10, "{n0} people at the market");
        assert!(s.humans.iter().filter(|h| s.crowd.stay(h.id).is_some()).count() <= CROWD_MAX);
        for _ in 0..(120 * 30) {
            s.step(&inp, 1.0 / 30.0);
        }
        let there = people_at(&s, (m.ci, m.cj));
        assert_eq!(there.len(), n0, "the same people are at the market");
        for h in there {
            let q = s.crowd.stay(h.id).unwrap().spot;
            let d = (h.x - q.x).hypot(h.z - q.z);
            assert!(d <= q.r + 2.5, "somebody ({:?}) has strayed {:.1} m from their spot", q.act, d);
            assert!((h.x - cx).abs() < 41.0 && (h.z - cz).abs() < 41.0, "somebody has left the market place");
        }
        // gunfire: they run like anyone else, and are back when it is over
        s.player.x = cx;
        s.player.z = cz - 6.0;
        // (BOXING HOOK: a gun, drawn with its number key, not his fists)
        s.systems.fight.gun(&mut s);
        let fire = Input { fire: true, weapon: Some(s.player.weapon), ..Default::default() };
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
        let back = people_at(&s, (m.ci, m.cj)).iter().filter(|h| !h.dead && (h.x - s.crowd.stay(h.id).unwrap().spot.x).hypot(h.z - s.crowd.stay(h.id).unwrap().spot.z) <= s.crowd.stay(h.id).unwrap().spot.r + 2.5).count();
        assert!(back * 10 >= n0 * 7, "{back} of {n0} are back at their spots");
    }

    #[test]
    fn whoever_sits_at_a_place_sits_on_the_bench_and_faces_out_of_it() {
        // the market's two benches and the pub's beer garden, by day
        let mut sat = 0;
        for (name, seed) in [("Market Place", 45), ("The Wagon and Horses", 46)] {
            let Some(m) = crate::roads::net().layout.place(name) else { continue };
            let (cx, cz) = (m.x, m.z);
            let mut s = Sim::new(seed);
            s.hour = 13.0;
            s.player.x = cx + 30.0;
            s.player.z = cz - 30.0;
            let inp = Input::default();
            for _ in 0..(8 * 30) {
                s.step(&inp, 1.0 / 30.0);
            }
            for h in s.humans.iter().filter(|h| s.crowd.stay(h.id).is_some_and(|q| q.spot.act == Act::Sit) && h.pose == 1) {
                let b = s.props.iter().filter(|p| p.kind == PropKind::Bench).min_by(|a, b| (a.x - h.x).hypot(a.z - h.z).total_cmp(&(b.x - h.x).hypot(b.z - h.z))).expect("a bench");
                let (fx, fz) = (b.yaw.sin(), b.yaw.cos());
                let (dx, dz) = (h.x - b.x, h.z - b.z);
                // on the seat: within its length, and not in front of it
                assert!((dx * fx + dz * fz).abs() < 0.15, "{name}: sat {:.2} m in front of the bench", dx * fx + dz * fz);
                assert!((dx * fz - dz * fx).abs() < 0.5, "{name}: sat off the end of the bench");
                assert!(crate::math::wrap_angle(h.heading - b.yaw).abs() < 0.2, "{name}: sat facing away from the bench's front");
                sat += 1;
            }
        }
        assert!(sat >= 2, "{sat} sat on benches");
    }

    #[test]
    fn the_part_of_the_day_changes_who_is_about() {
        let p = crate::roads::net().layout.places.iter().find(|l| l.kind == "pub").unwrap();
        let (cx, cz) = (p.x, p.z);
        let p = cell_of(cx, cz);
        let p = M { ci: p.0, cj: p.1 };
        let mut s = Sim::new(43);
        s.player.x = cx + 20.0;
        s.player.z = cz - 38.0;
        let inp = Input::default();
        // (the day turns while he looks at the pub: those it brings wait until the camera is
        // off their spots, so he looks away for a few seconds and back; nobody comes or goes
        // near the camera in view meanwhile)
        let mut count = |s: &mut Sim, hour: f32| {
            s.hour = hour;
            let p0 = s.pops.people;
            for k in 0..240 {
                if (60..150).contains(&k) {
                    s.cam.yaw += std::f32::consts::PI / 90.0;
                } else if k >= 150 {
                    s.cam.yaw -= std::f32::consts::PI / 90.0;
                }
                s.step(&inp, 1.0 / 30.0);
            }
            if hour != 7.0 {
                assert_eq!(s.pops.people, p0, "somebody came on in view at {hour}: {}", s.pops.last);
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
        let spot = Spot { x, z, face: 0.0, act: Act::Stand, r: 1.0, when: 255, kit: Kit::Plain };
        let id = s.humans[i].id;
        s.crowd.set_stay(id, Some(Stay { cell: cell_of(x, z), idx: 999, spot, to: (x, z), t: 1.0, dodge: 0.0, dodge_dir: (0.0, 0.0) }));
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
