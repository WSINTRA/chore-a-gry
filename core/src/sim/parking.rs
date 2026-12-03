//! Cars left at the kerb: the terraced streets lined nose to tail, fewer on the estates (they have
//! drives), some in the town centre, a few on the main roads, and now and then a burnt-out shell.
//!
//! Where they stand is worked out from the road graph by cell (`kerb_spots`), not by the tile
//! builder, so that the tiles' geometry and contents stay what they were. The simulation keeps
//! each loaded cell's spots (`Parking`) and makes a spot a real car only within `SPAWN_R` of the
//! player, taking it away again past `DROP_R` while nobody has touched it: far streets never hold
//! hundreds of cars. A kerb car is asleep (`Car::asleep`): no AI, no physics, no pairs in
//! `collide_cars`, and the renderer poses it once. Anything that moves it, hurts it, sets it alight
//! or gets in wakes it, and from then on it is an ordinary car (its spot is spent until the cell
//! is loaded again). A wreck is a cold one: burnt out (soot and rust), no glass, on its rims or, one
//! in three, its wheels gone and up on bricks, no fire or smoke,
//! and it is never cleared away while it stands.
//!
//! Rules (`kerb_spots`):
//! - which roads: `Class::parking_at` gives the line a car stands on (on a terrace two wheels up on
//!   the flags, on an estate up on the verge, kerb to kerb on the streets and main roads);
//! - how many: `fill`, by the district's pattern and the road's class (terraces nose to tail);
//! - where across it: as near that line as lets every tyre stand clear of the kerb's face, the
//!   outer ones on the flags clear of the back of the pavement (`fit_line`; a van on a street goes
//!   two up on the kerb, a 4x4 that cannot clear a terrace's kerb is not left there), and it
//!   stands on the drawn road under its four wheels as any vehicle does (`kerb_lift`,
//!   `Car::rest`: worked out once, while it sleeps);
//! - both sides when a van parked on each still leaves the lane clear for a van going by
//!   (`both_sides`), otherwise one;
//! - gaps: 10 m (14 on streets and main roads, where the yellow lines are) from a junction's kerb
//!   (back-alley mouths are junctions of the graph), 20 m round a bus stop, 16 m round a zebra, a
//!   bridge's deck, bends tighter than a car can sit on, dropped kerbs (one place in eleven), a
//!   place's paved site's square where it reaches the road (`world::on_paved_site`, the whole
//!   square even where `graph::site_paving` paves only its part off the roads), and,
//!   when a car is made (`Sim::parking_tick`), anything solid (a lamp column, a wall), a bin or a
//!   postbox, another car, room round a job's or a scene's vehicle, a story's marks and the
//!   harness's fixed camera's line of sight.
use crate::footing::{self, Asker, Hint, Level};
use super::*;
use crate::grid::cell_of;
use crate::roads::layout::Pattern;
use crate::roads::{self, add, left, mul, sub, Class, P};
use std::collections::{BTreeMap, HashMap};

/// A spot is made a car within this distance of the player ...
pub(crate) const SPAWN_R: f32 = 150.0;
/// ... and an untouched one is taken away again beyond this.
pub(crate) const DROP_R: f32 = 185.0;
/// No kerb car stands within this of a job's or a scene's vehicle (and its own half length).
const JOB_BERTH: f32 = 6.0;
/// Seconds between looks at the spots.
const TICK: f32 = 0.25;
/// Half the width of the way somebody on foot needs past a car up on the pavement (he is a disc
/// of 0.36 m, `sim/carry.rs` `PLAYER_R`; a pram or a trolley a little more).
const WALK_BY: f32 = 0.45;

/// Tired late-90s paint: faded reds and maroons, bottle green, navy, white gone cream, silver,
/// beige, teal, brown, grey-blue, mustard, gunmetal, a dull blue.
pub const TIRED_COLORS: [u32; 14] = [0x8a2c26, 0x5c2026, 0x24402f, 0x1f2a46, 0xd6d3c6, 0xa2a6a6, 0xb6a880, 0x2c5858, 0x4a3628, 0x5a6878, 0xa08630, 0x3c3e42, 0x7a2e2a, 0x3a5a86];
/// A replacement door from the scrappy, or one in primer.
const PANEL_COLORS: [u32; 5] = [0x7c7e7a, 0x8a2c26, 0xd6d3c6, 0x1f2a46, 0x2c5858];

/// One place at a kerb and what stands there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KerbSpot {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) h: f32,
    pub(crate) kind: CarKind,
    pub(crate) color: u32,
    /// A door of another colour (0: none).
    pub(crate) panel: u32,
    pub(crate) wreck: bool,
    /// A wreck with its wheels gone, left up on bricks (`Car::bricks`).
    pub(crate) bricks: bool,
    /// The way out from the road to the kerb it stands at (a unit vector on the map), and how
    /// far its middle stands out beyond the kerb's line (over 0: up on the pavement).
    pub(crate) out: [f32; 2],
    pub(crate) up: f32,
}

/// One wheel of a kind of car, from its model: where the middle of its tread touches the ground
/// in the car's frame (metres to its left, metres ahead), half the tread's width, its radius.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Wheel {
    pub(crate) left: f32,
    pub(crate) ahead: f32,
    pub(crate) hw: f32,
    pub(crate) r: f32,
}

/// The wheels of a kind of car (read from its model once: +x ahead, +z the driver's side).
pub(crate) fn wheels(kind: CarKind) -> &'static [Wheel] {
    static CACHE: std::sync::Mutex<BTreeMap<usize, &'static [Wheel]>> = std::sync::Mutex::new(BTreeMap::new());
    let mut m = CACHE.lock().unwrap();
    m.entry(kind as usize).or_insert_with(|| {
        let mut out = vec![];
        for part in crate::meshgen::car_models(kind as usize).iter().filter(|m| m.name.starts_with("wheel_")) {
            let (mut lo, mut hi) = (V3::repeat(f32::MAX), V3::repeat(f32::MIN));
            for v in &part.geo.v {
                let p = v.position + part.pivot;
                lo = lo.inf(&p);
                hi = hi.sup(&p);
            }
            out.push(Wheel { left: -(lo.z + hi.z) * 0.5, ahead: (lo.x + hi.x) * 0.5, hw: (hi.z - lo.z) * 0.5, r: (hi.y - lo.y) * 0.5 });
        }
        Box::leak(out.into_boxed_slice())
    })
}

/// How the kerbs under a vehicle's tyres stand it off the plane of the carriageway under its
/// middle (`Car::footing`): how far up its model's origin (the bottom of its wheels) is, its
/// nose up and its left side up (radians). Nothing with every tyre on the road.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Rest {
    pub(crate) up: f32,
    pub(crate) pitch: f32,
    pub(crate) roll: f32,
}

/// How far down on its rim each flat tyre of a burnt-out wreck sits: not all alike, so it is not
/// quite level.
pub(crate) fn wreck_sink(id: u32, wheel: usize, r: f32) -> f32 {
    r * (0.22 + 0.16 * (hash(id as i32, wheel as i32, 83) % 1000) as f32 / 1000.0)
}

/// The lowest and the highest the drawn road is across one wheel's tread (a kerb's face inside
/// it makes them differ by the kerb).
fn footprint(x: f32, z: f32, h: f32, w: &Wheel) -> (f32, f32) {
    let (sh, ch) = (h.sin(), h.cos());
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for (l, a) in [(0.0f32, 0.0f32), (-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, -1.0)] {
        let (left, ahead) = (w.left + l * w.hw, w.ahead + a * 0.12);
        // (`Car::local`: the car's left is minus its right)
        let y = footing::at(x + ahead * sh + left * ch, z + ahead * ch - left * sh, Asker::Wheel, Hint::NONE).y;
        (lo, hi) = (lo.min(y), hi.max(y));
    }
    (lo, hi)
}

/// Some tyre of a car of this kind standing there would be on a kerb's face (on a bend the
/// wheels are not all on the line `fit_line` took).
fn on_a_kerb(kind: CarKind, x: f32, z: f32, h: f32) -> bool {
    wheels(kind).iter().any(|w| {
        let (lo, hi) = footprint(x, z, h, w);
        hi - lo > 0.05
    })
}

/// How a vehicle at (x, z) facing `h` on `level` is stood off the carriageway's plane by the
/// kerbs under its tyres (`footing`'s `Footing::kerb` under the middle of each tread, each let
/// down by `sink`): two wheels up on the flags, one up a verge's kerb as it is driven over it.
/// The plane through the four, fitted by least squares; nothing at all where no tyre is on a
/// kerb. One left at the kerb and one driven stand by the same rule, so that the first does not
/// move when somebody starts it. (On two wheels, or one axle: the kerb under its middle.)
pub(crate) fn kerb_lift(kind: CarKind, x: f32, z: f32, h: f32, level: Level, sink: impl Fn(usize, &Wheel) -> f32) -> Rest {
    // (the trap's wheels are its own model's, `render/traps.rs`)
    let ws = if kind == CarKind::Trap { &[] } else { wheels(kind) };
    let kerb = |left: f32, ahead: f32| {
        let (sh, ch) = (h.sin(), h.cos());
        // (`Car::local`: the car's left is minus its right)
        footing::at(x + ahead * sh + left * ch, z + ahead * ch - left * sh, Asker::Wheel, Hint::on(level)).kerb
    };
    if ws.len() < 3 {
        return Rest { up: kerb(0.0, 0.0), ..Default::default() };
    }
    // up = up0 + left * tan(roll) + ahead * tan(pitch)
    let (mut ata, mut atb) = (nalgebra::Matrix3::<f32>::zeros(), nalgebra::Vector3::<f32>::zeros());
    let mut level_road = true;
    for (i, w) in ws.iter().enumerate() {
        let up = kerb(w.left, w.ahead) - sink(i, w);
        level_road &= up == 0.0;
        let a = nalgebra::Vector3::new(1.0, w.left, w.ahead);
        ata += a * a.transpose();
        atb += a * up;
    }
    if level_road {
        return Rest::default();
    }
    let s = ata.try_inverse().map_or(nalgebra::Vector3::new(atb[0] / ws.len() as f32, 0.0, 0.0), |m| m * atb);
    Rest { up: s[0], pitch: s[2].atan(), roll: s[1].atan() }
}

/// Where across the road a car of this kind stands, nearest the class's line `want`, with no
/// tyre on a kerb's face (each tread 2 cm clear of the kerb line), the outer one on the flags
/// clear of the back of the pavement, and the car clear of the lane (`clear_line`). None: there
/// is no such place.
fn fit_line(class: Class, want: f32, kind: CarKind) -> Option<f32> {
    let ws = wheels(kind);
    let (t, hw) = ws.iter().fold((0.0f32, 0.0f32), |a, w| (a.0.max(w.left.abs()), a.1.max(w.hw)));
    let kerb = class.half();
    let back = class.corridor();
    // (`clear_line` has 30 cm to spare for the van going by: a few of them may go to keep a
    // terrace's car two wheels up rather than four)
    let least = clear_line(class) + kind.spec().w * 0.56 - 0.04;
    let ok = |l: f32| {
        l >= least
            && [l - t, l + t].iter().all(|o| (o - kerb).abs() >= hw + 0.02)
            && l + t + hw <= back - 0.05
    };
    (0..=60).flat_map(|k| [k as f32 * 0.01, -(k as f32) * 0.01]).map(|d| want + d).find(|&l| ok(l))
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    /// Not a car at present.
    Idle,
    /// The car standing there (its id).
    Live(u32),
    /// Its car was touched, driven off or taken away by something else: nothing is put here
    /// again until the cell is loaded afresh.
    Gone,
}

/// The kerb spots of the loaded cells and which are cars.
#[derive(Default)]
pub(crate) struct Parking {
    cells: BTreeMap<(i32, i32), Vec<(KerbSpot, State)>>,
    t: f32,
    /// STORY HOOK: the running scene's marks; no kerb car stands within 4.5 m of one.
    pub(crate) marks: Vec<(f32, f32)>,
    /// Harness: how many parked cars and traffic have been taken away while in view of the
    /// camera (`Sim::in_sight`); there should never be any.
    pub(crate) gone_in_sight: u32,
    /// Kerb cars just taken away from in front of the harness's fixed camera or for a job's
    /// vehicle just put down (not counted).
    pub(crate) lens: Vec<u32>,
    /// The job's and scenes' vehicles already given their room.
    pub(crate) berthed: Vec<u32>,
    /// The harness's fixed camera (`photo`, `placecam`): from (x, z) to (x, z). No kerb car stands
    /// in the first 30 m of its line of sight, so a patrol shot is never taken from inside one.
    pub(crate) sight: Option<[f32; 4]>,
}

/// How full a kerb is, 0..1, by what sort of place it is and what sort of road.
fn fill(pattern: Option<Pattern>, class: Class) -> f32 {
    use Pattern::*;
    let Some(p) = pattern else { return 0.0 };
    match (p, class) {
        (Village, _) => 0.0,
        // the terraces: nose to tail
        (Terraces, Class::Terrace) => 0.88,
        (Terraces, Class::Street) => 0.6,
        (Centre | Front, Class::Street | Class::Terrace) => 0.42,
        (Works, Class::Street | Class::Terrace) => 0.22,
        // they have drives (the through streets of the estates have a few more)
        (Estate | Avenues | Towers, Class::Estate) => 0.13,
        (Estate | Avenues | Towers, Class::Street) => 0.45,
        (Closes, Class::Estate | Class::Street) => 0.05,
        (_, Class::Terrace) => 0.5,
        (_, Class::Main) => 0.07,
        _ => 0.0,
    }
}

/// The line a car is left on, metres from the centre line (`Class::parking`: on a terrace two
/// wheels up on the flags, on an estate up on the verge, on a street at the kerb), and on a main
/// road at the kerb, clear of the lane.
fn kerb_off(class: Class) -> Option<f32> {
    class.parking().or((class == Class::Main).then_some(5.6))
}

/// The line, metres from the centre line, that a car at the kerb keeps outside of (its
/// `Car::rad` circles): a van going by in the lane, with a little to spare for its wander.
fn clear_line(class: Class) -> f32 {
    class.lane() + CarKind::Van.spec().w * 0.56 + 0.3
}

/// Where the middle of a car of this kind is left: on the class's line, or further out when it
/// is wide (a van on a terrace goes further up the flags).
fn kerb_line(class: Class, off: f32, kind: CarKind) -> f32 {
    off.max(clear_line(class) + kind.spec().w * 0.56)
}

/// A van left at the kerb on both sides still leaves the lane clear for a van going by.
fn both_sides(class: Class, off: f32) -> bool {
    kerb_line(class, off, CarKind::Van) - CarKind::Van.spec().w * 0.56 >= clear_line(class) - 0.01
}

/// What is left at a kerb: mostly hatchbacks and saloons, some vans, the odd hot hatch or 4x4.
fn parked_kind(r: u32) -> CarKind {
    match r % 100 {
        0..=33 => CarKind::Hatch,
        34..=53 => CarKind::Mini,
        54..=77 => CarKind::Sedan,
        78..=89 => CarKind::Van,
        90..=94 => CarKind::Sports,
        _ => CarKind::Jeep,
    }
}

/// Every kerb spot whose car stands in cell `(ci, cj)`, the same every time.
pub(crate) fn kerb_spots(ci: i32, cj: i32) -> Vec<KerbSpot> {
    let n = roads::net();
    let (x0, z0) = (crate::grid::road_x(ci), crate::grid::road_z(cj));
    let cell = crate::grid::CELL;
    n.edges_in(x0 - 8.0, z0 - 8.0, x0 + cell + 8.0, z0 + cell + 8.0).into_iter().flat_map(edge_spots).filter(|sp| cell_of(sp.x, sp.z) == (ci, cj)).collect()
}

/// Every kerb spot of one edge, along both its kerbs, wherever they stand.
pub(crate) fn edge_spots(e: u32) -> Vec<KerbSpot> {
    let n = roads::net();
    let gr = roads::ground::ground();
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let mut out = vec![];
    let Some(off) = kerb_off(c) else { return out };
    // (nobody lives on an unadopted estate road yet)
    if ed.unadopted {
        return out;
    }
    let run = ed.len - ed.ta - ed.tb;
    // clear of the corners: the yellow lines on the streets and main roads, a little less on a
    // terrace (where nobody minds the Highway Code)
    let end = match c {
        Class::Street | Class::Main => 14.0,
        Class::Terrace => 9.0,
        _ => 10.0,
    };
    let (lo, hi) = (ed.ta + end, ed.len - ed.tb - end);
    if hi - lo < 4.0 {
        return out;
    }
    // the district at the middle of the stretch decides how full it is
    // (a road drawn along a district's edge, as Garth Road is, takes the district beside it)
    let (mid, md) = ed.at(ed.ta + run * 0.5);
    let beside = [0.0f32, 1.0, -1.0].map(|k| add(mid, mul(left(md), k * (c.corridor() + 6.0))));
    let pattern = beside.iter().find_map(|&p| n.layout.district_at(p)).map(|d| n.layout.districts[d].pattern);
    let full = fill(pattern, c);
    if full <= 0.0 {
        return out;
    }
    // where the tile puts its zebra and its bus stops (`town::graph::edge_surface`)
    let he = hash(n.ekey(e), 9, 501);
    let zebra = (matches!(c, Class::Main | Class::Street) && run > 70.0 && he % 3 == 0).then_some(ed.ta + run * 0.5);
    let mut stops: Vec<f32> = crate::sim::bus::stops().filter(|b| b.spot.e == e).map(|b| b.spot.s).collect();
    if stops.is_empty() && c == Class::Main && run > 110.0 && (he >> 4) % 2 == 0 {
        stops.push(ed.ta + run * 0.28);
    }
    let one_side = if (hash(n.ekey(e), 3, 77) & 1) == 0 { 1.0 } else { -1.0 };
    let sides: &[f32] = if both_sides(c, off) { &[1.0, -1.0] } else if one_side > 0.0 { &[1.0] } else { &[-1.0] };
    let dropped = if c == Class::Terrace { 14 } else { 9 };
    // the street lamp columns the tile stands along the edge (`town::graph::lamp_spots`), at
    // `lamp_off` from the centre line: on a terrace that is within a car up on the flags
    let lamp_at = crate::town::graph::lamp_off(c);
    let lamps = crate::town::graph::lamp_spots(n, e);
    // each spot's place on the centre line, the way out to its kerb, and how far out it is
    let mut lines: Vec<(P, P, f32)> = vec![];
    for &side in sides {
        // the last car put on this side (on the inside of a bend the kerb is shorter than the
        // centre line, so they are spaced by where they stand)
        let mut prev: Option<(P, f32)> = None;
        let mut k = 0u32;
        let mut s = lo + (hash(n.ekey(e), side as i32, 78) % 300) as f32 / 100.0;
        loop {
            let h = hash(n.ekey(e), (k * 2 + (side > 0.0) as u32) as i32, 79);
            k += 1;
            let kind = parked_kind(h);
            let sp = kind.spec();
            let gap = 0.7 + ((h >> 8) % 100) as f32 / 100.0 * 1.2;
            if s + sp.len > hi {
                break;
            }
            let at = s + sp.len * 0.5;
            s += sp.len + gap;
            // a dropped kerb: a bit more room
            if (h >> 16) % dropped == 0 {
                s += 2.5;
                continue;
            }
            if ((h >> 20) % 1000) as f32 / 1000.0 >= full {
                continue;
            }
            if zebra.is_some_and(|z| (at - z).abs() < 16.0) || stops.iter().any(|b| (at - b).abs() < 20.0) {
                continue;
            }
            if gr.on_span(e, at) || gr.on_span(e, at - 8.0) || gr.on_span(e, at + 8.0) {
                continue;
            }
            // nobody is left stood on a speed hump (`roads::humps`)
            if roads::humps::on(e).iter().any(|h| (at - h.s).abs() < (sp.len + h.len()) * 0.5 + 0.5) {
                continue;
            }
            // not on a bend it would stick out of
            let (_, d0) = ed.at(at - sp.len * 0.5);
            let (_, d1) = ed.at(at + sp.len * 0.5);
            if (d0[0] * d1[1] - d0[1] * d1[0]).abs() > 0.12 {
                continue;
            }
            let (p, d) = ed.at(at);
            // (one that cannot stand clear of the kerb's face is not left there)
            let Some(line) = fit_line(c, kerb_line(c, off, kind), kind) else { continue };
            if (line - lamp_at).abs() < sp.w * 0.5 + 0.3 && lamps.iter().any(|l| l.1 == side && (l.0 - at).abs() < sp.len * 0.5 + 0.5) {
                continue;
            }
            let q = add(p, mul(left(d), side * line));
            // not where a place's paved site runs over the road (its paving is drawn over the kerb)
            let reach = mul(d, sp.len * 0.5 + 0.3);
            let side_r = mul(left(d), sp.w * 0.5 + 0.3);
            if [add(q, add(reach, side_r)), add(q, sub(reach, side_r)), sub(q, sub(reach, side_r)), sub(q, add(reach, side_r))].iter().any(|k| crate::world::on_paved_site(k[0], k[1])) {
                continue;
            }
            if prev.is_some_and(|(r, l)| roads::dist(q, r) < (l + sp.len) * 0.5 + 0.6) {
                continue;
            }
            // facing the way the traffic on that side goes, or now and then the other way
            let with = (h >> 4) % 100 >= 14;
            let f = if with { mul(d, side) } else { mul(d, -side) };
            if on_a_kerb(kind, q[0], q[1], f[0].atan2(f[1])) {
                continue;
            }
            prev = Some((q, sp.len));
            let r2 = hash(n.ekey(e), k as i32, 80);
            let color = TIRED_COLORS[(r2 % TIRED_COLORS.len() as u32) as usize];
            let panel = if (r2 >> 8) % 9 == 0 { PANEL_COLORS[((r2 >> 12) % PANEL_COLORS.len() as u32) as usize] } else { 0 };
            let panel = if panel == color { 0x7c7e7a } else { panel };
            out.push(KerbSpot { x: q[0], z: q[1], h: f[0].atan2(f[1]), kind, color, panel, wreck: false, bricks: false, out: mul(left(d), side), up: line - c.half() });
            lines.push((p, mul(left(d), side), line));
        }
    }
    // about one terraced street in four has a burnt-out shell left on it
    if c == Class::Terrace && pattern == Some(Pattern::Terraces) && hash(n.ekey(e), 0, 81) % 4 == 0 && !out.is_empty() {
        let pick = (hash(n.ekey(e), 1, 81) % out.len() as u32) as usize;
        let sp = &mut out[pick];
        // a car, not a van: it stands where a car of its size stands
        let line = if matches!(sp.kind, CarKind::Hatch | CarKind::Mini | CarKind::Sedan) { Some(lines[pick].2) } else { fit_line(c, kerb_line(c, off, CarKind::Hatch), CarKind::Hatch) };
        if let Some(line) = line {
            let q = add(lines[pick].0, mul(lines[pick].1, line));
            (sp.x, sp.z, sp.up) = (q[0], q[1], line - c.half());
            if !matches!(sp.kind, CarKind::Hatch | CarKind::Mini | CarKind::Sedan) {
                sp.kind = CarKind::Hatch;
            }
            sp.wreck = true;
            sp.panel = 0;
            // one in three has had its wheels taken as well, and is up on bricks (by where it is)
            sp.bricks = hash((q[0] * 2.0).round() as i32, (q[1] * 2.0).round() as i32, 82) % 3 == 0;
        }
    }
    out
}

/// Two cars, each [x, z, heading, `Car::off`, `Car::rad`], touch (three circles along each, as
/// `collide_cars` has them), with a little to spare.
fn overlap(a: &[f32; 5], b: &[f32; 5]) -> bool {
    if (a[0] - b[0]).hypot(a[1] - b[1]) > a[3] + b[3] + a[4] + b[4] + 0.5 {
        return false;
    }
    [-1.0f32, 0.0, 1.0].iter().any(|s| {
        let (ax, az) = (a[0] + a[2].sin() * a[3] * s, a[1] + a[2].cos() * a[3] * s);
        [-1.0f32, 0.0, 1.0].iter().any(|t| (ax - b[0] - b[2].sin() * b[3] * t).hypot(az - b[1] - b[2].cos() * b[3] * t) < a[4] + b[4] + 0.2)
    })
}

/// Distance from a point to the segment a-b.
fn seg_d(px: f32, pz: f32, s: &[f32; 4]) -> f32 {
    roads::seg_dist([px, pz], [s[0], s[1]], [s[2], s[3]]).0
}

impl Parking {
    /// The spots of a freshly made cell.
    pub(crate) fn absorb(&mut self, k: (i32, i32)) {
        self.cells.insert(k, kerb_spots(k.0, k.1).into_iter().map(|sp| (sp, State::Idle)).collect());
    }

    /// A kerb car may not stand here now: on a story's mark or in the fixed camera's view.
    fn kept_clear(&self, x: f32, z: f32) -> bool {
        self.marks.iter().any(|m| (m.0 - x).hypot(m.1 - z) < 4.5) || self.before_lens(x, z)
    }

    /// In front of the harness's fixed camera.
    fn before_lens(&self, x: f32, z: f32) -> bool {
        self.sight.is_some_and(|s| {
            // the first 30 m of the line from the camera to what it looks at
            let (dx, dz) = (s[2] - s[0], s[3] - s[1]);
            let l = dx.hypot(dz).max(1e-3);
            let k = (30.0 / l).min(1.0);
            seg_d(x, z, &[s[0], s[1], s[0] + dx * k, s[1] + dz * k]) < 2.6
        })
    }

    /// How many kerb cars there are, and how many of them are wrecks.
    pub(crate) fn counts(&self, cars: &[Car]) -> (usize, usize) {
        let kerb = cars.iter().filter(|c| c.kerb && c.asleep);
        kerb.fold((0, 0), |(n, w), c| (n + 1, w + c.wreck as usize))
    }
}

impl Sim {
    /// Makes kerb spots near the player cars and takes untouched ones far off away again (every
    /// `TICK` seconds, or at once with `now`).
    pub(crate) fn parking_tick(&mut self, dt: f32, now: bool) {
        self.parking.t -= dt;
        if self.parking.t > 0.0 && !now {
            return;
        }
        self.parking.t = TICK;
        let mut cells = std::mem::take(&mut self.parking.cells);
        cells.retain(|k, _| self.world.cells.contains_key(k));
        let (px, pz) = (self.player.x, self.player.z);
        let index: HashMap<u32, usize> = self.cars.iter().enumerate().map(|(i, c)| (c.id, i)).collect();
        // the other cars standing about (a story's motor, the starter car, a spawned one; not the
        // traffic): a kerb car never shares a place with one
        let others: Vec<[f32; 5]> = self.cars.iter().filter(|c| !c.kerb && !c.dead && c.driver != Driver::Ai && c.speed() < 0.5).map(|c| [c.x, c.z, c.h, c.off, c.rad]).collect();
        // a job's or a scene's vehicle (the chored gry's trap, a motor to fetch) gets room round
        // it: the car he walks up to and gets into must be that one, not a van at the kerb beside
        // it. One just put there clears its room at once (that is where the job's picture starts);
        // after that a kerb car beside it goes only out of view, and none at all while he drives
        // it: the kerbs it goes by keep their cars.
        let jobs: Vec<(f32, f32, bool)> = self.cars.iter().filter(|c| c.job && !c.kerb && !c.dead && c.driver != Driver::Player).map(|c| (c.x, c.z, !self.parking.berthed.contains(&c.id))).collect();
        self.parking.berthed = self.cars.iter().filter(|c| c.job && !c.kerb && !c.dead).map(|c| c.id).collect();
        let berth = |sp: &KerbSpot, fresh: bool| jobs.iter().any(|j| (fresh <= j.2) && (j.0 - sp.x).hypot(j.1 - sp.z) < JOB_BERTH + sp.kind.spec().len * 0.5);
        let near = |sp: &KerbSpot| {
            let s = sp.kind.spec();
            let me = [sp.x, sp.z, sp.h, s.len * 0.5 - s.w * 0.56, s.w * 0.56];
            others.iter().any(|o| overlap(o, &me)) || berth(sp, false)
        };
        let (pi, pj) = cell_of(px, pz);
        let reach = (DROP_R / crate::grid::CELL).ceil() as i32 + 1;
        for (k, spots) in cells.iter_mut() {
            if (k.0 - pi).abs() > reach || (k.1 - pj).abs() > reach {
                // (any car still standing out there is taken away below, as it is far)
                if spots.iter().all(|s| !matches!(s.1, State::Live(_))) {
                    continue;
                }
            }
            for (sp, st) in spots.iter_mut() {
                let d = (sp.x - px).hypot(sp.z - pz);
                match *st {
                    State::Gone => {}
                    State::Live(id) => {
                        let Some(&i) = index.get(&id) else {
                            *st = State::Gone;
                            continue;
                        };
                        if !self.cars[i].asleep || self.cars[i].dead {
                            *st = State::Gone;
                        } else if self.parking.before_lens(sp.x, sp.z) || berth(sp, true) {
                            // (the harness's own camera put down, a job's vehicle put there: a
                            // new picture)
                            self.cars[i].dead = true;
                            self.parking.lens.push(id);
                            *st = State::Idle;
                        } else if (d > DROP_R || self.parking.kept_clear(sp.x, sp.z) || near(sp)) && (now || !self.in_sight(sp.x, sp.z, sp.kind.spec().len * 0.5)) {
                            // never in view: it waits until the camera is off it (a scene's
                            // start, `now`, is a change of picture)
                            self.cars[i].dead = true;
                            *st = State::Idle;
                        }
                    }
                    State::Idle => {
                        if d > SPAWN_R || self.parking.kept_clear(sp.x, sp.z) || near(sp) {
                            continue;
                        }
                        if !self.kerb_free(sp) {
                            // something solid or set out is there: leave the spot empty for good
                            *st = State::Gone;
                            continue;
                        }
                        *st = State::Live(self.spawn_kerb_car(sp));
                    }
                }
            }
        }
        self.parking.cells = cells;
    }

    /// Nothing solid (a lamp column, a wall), no bin or postbox, and not the kerb in front of the
    /// starter car; and a car up on the pavement leaves somebody room to walk by it (P27: a
    /// terrace's car two wheels up beside a meter cabinet at the back of the flags shut Forge
    /// Street's pavement).
    fn kerb_free(&self, sp: &KerbSpot) -> bool {
        // keep the kerb ahead of the starter car clear so the first drive is not a crash
        if (sp.x + 74.0).abs() < 3.8 && (10.0..80.0).contains(&sp.z) {
            return false;
        }
        let s = sp.kind.spec();
        let rad = s.w * 0.5;
        let off = s.len * 0.5 - rad;
        for t in [-1.0f32, 0.0, 1.0] {
            let (mut x, mut z) = (sp.x + sp.h.sin() * off * t, sp.z + sp.h.cos() * off * t);
            if self.world.collide_circle(&mut x, &mut z, rad * 0.9).is_some() {
                return false;
            }
        }
        if self.props.iter().any(|p| (p.x - sp.x).hypot(p.z - sp.z) < s.len * 0.5 + 0.6) {
            return false;
        }
        sp.up <= 0.0 || self.walk_by(sp)
    }

    /// Somebody on foot can walk the pavement past a kerb car's outer side: a walker's width
    /// (`WALK_BY`) along the whole of it is clear of anything solid and of the street's things.
    fn walk_by(&self, sp: &KerbSpot) -> bool {
        let s = sp.kind.spec();
        let (ax, az) = (sp.h.sin(), sp.h.cos());
        let o = s.w * 0.5 + WALK_BY;
        let n = (s.len / 0.5).ceil() as i32;
        (0..=n).all(|k| {
            let a = (k as f32 / n as f32 - 0.5) * (s.len + 0.6);
            let (x, z) = (sp.x + ax * a + sp.out[0] * o, sp.z + az * a + sp.out[1] * o);
            !self.world.blocked(x, z, WALK_BY - 0.04) && !self.props.iter().any(|p| (p.x - x).hypot(p.z - z) < WALK_BY + 0.3)
        })
    }

    /// A car at a kerb spot: asleep, and a cold wreck if it is one.
    fn spawn_kerb_car(&mut self, sp: &KerbSpot) -> u32 {
        let id = self.spawn_car(sp.kind, sp.x, sp.z, sp.h, sp.color);
        let c = self.cars.last_mut().unwrap();
        c.kerb = true;
        c.asleep = true;
        c.panel = sp.panel;
        if sp.wreck {
            c.wreck = true;
            c.bricks = sp.bricks;
            c.hp = 0.0;
            // long burnt out and cold: no flames, no smoke
            c.wreck_t = super::WRECK_SMOULDER;
        }
        // on the road under its wheels: two up on the flags where it stands that far over, and
        // a wreck down on its rims (one on bricks stands at its height on them)
        c.rest = Some(kerb_lift(sp.kind, sp.x, sp.z, sp.h, Level::Ground, |i, w| if sp.wreck && !sp.bricks { wreck_sink(id, i, w.r) } else { 0.0 }));
        id
    }

    /// STORY HOOK: the scene's marks are kept clear of kerb cars while it runs (empty: none).
    pub(crate) fn keep_marks_clear(&mut self, marks: Vec<(f32, f32)>) {
        self.parking.marks = marks;
        if !self.parking.marks.is_empty() {
            self.parking_tick(0.0, true);
            self.cars.retain(|c| !c.dead);
        }
    }

    /// Harness: the nearest kerb car (a wreck, or one that is not) that is still as it was left.
    pub(crate) fn nearest_kerb(&self, wreck: bool) -> Option<usize> {
        let (px, pz) = (self.player.x, self.player.z);
        (0..self.cars.len()).filter(|&i| self.cars[i].kerb && self.cars[i].asleep && self.cars[i].wreck == wreck).min_by(|&a, &b| (self.cars[a].x - px).hypot(self.cars[a].z - pz).total_cmp(&(self.cars[b].x - px).hypot(self.cars[b].z - pz)))
    }
}

#[cfg(test)]
mod tests;
