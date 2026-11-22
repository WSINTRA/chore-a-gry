//! The map: layout rules, cell bookkeeping, collision helpers. The geometry of each cell is
//! built in `town.rs`.
//!
//! The map is an infinite street grid (80 m period) with the sea to the east. The middle of it,
//! about 3 km square round the start, is designed: `plan.rs` reads it from the files in
//! `core/map/`, and `district`, `cell_kind`, `terrain`, the road classes and the names ask the
//! plan first. Outside it (and where the plan says `?`) every 80 m cell is derived from a hash of
//! its coordinates, and the two are blended over the plan's outer blocks. Either way a cell is
//! generated the first time something gets near it and is the same every time.
use crate::meshgen::Parts;
use crate::plan::{self, plan};
use nalgebra::Vector3;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

pub const CELL: f32 = 80.0;
/// Index of the last north-south road (the beachfront drive).
pub const MAX_I: i32 = 5;
pub const BEACH0: f32 = 196.0;
pub const SHORE: f32 = 262.0;
pub const MAX_X: f32 = 288.0;
pub const LANE: f32 = 4.0;
pub const LOAD_R: i32 = 4;
/// Height of the pavement above the carriageway.
pub const PAVE_Y: f32 = 0.1;

pub fn road_x(i: i32) -> f32 {
    -240.0 + CELL * i as f32
}
pub fn road_z(j: i32) -> f32 {
    -240.0 + CELL * j as f32
}
/// Where a junction is: a crossing of the lattice, or, on the road graph, node `i` of it.
pub fn node_pos(i: i32, j: i32) -> (f32, f32) {
    if crate::roads::on() {
        let n = crate::roads::net();
        let nd = &n.nodes[(i.max(0) as usize).min(n.nodes.len() - 1)];
        return (nd.x, nd.z);
    }
    (road_x(i), road_z(j))
}
pub fn cell_of(x: f32, z: f32) -> (i32, i32) {
    (((x + 240.0) / CELL).floor() as i32, ((z + 240.0) / CELL).floor() as i32)
}
pub fn nearest_node(x: f32, z: f32) -> (i32, i32) {
    if crate::roads::on() {
        return (crate::roads::net().nearest_junction(x, z) as i32, 0);
    }
    ((((x + 240.0) / CELL).round() as i32).min(MAX_I), ((z + 240.0) / CELL).round() as i32)
}
pub fn block_center(bi: i32, bj: i32) -> (f32, f32) {
    (-200.0 + CELL * bi as f32, -200.0 + CELL * bj as f32)
}
fn lattice(x: i32, z: i32, s: u32) -> f32 {
    (hash(x, z, s) & 0xffff) as f32 / 65535.0
}

/// Smooth value noise in 0..1 with one lattice cell every `scale` metres.
fn vnoise(x: f32, z: f32, scale: f32, s: u32) -> f32 {
    let (u, v) = (x / scale, z / scale);
    let (xi, zi) = (u.floor(), v.floor());
    let (fx, fz) = (u - xi, v - zi);
    // quintic fade: continuous slope, so cars do not feel creases
    let (sx, sz) = (fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0), fz * fz * fz * (fz * (fz * 6.0 - 15.0) + 10.0));
    let (xi, zi) = (xi as i32, zi as i32);
    let a = lattice(xi, zi, s) + (lattice(xi + 1, zi, s) - lattice(xi, zi, s)) * sx;
    let b = lattice(xi, zi + 1, s) + (lattice(xi + 1, zi + 1, s) - lattice(xi, zi + 1, s)) * sx;
    a + (b - a) * sz
}

/// Procedural ruggedness, as used everywhere outside the planned heartland.
fn rugged_proc(x: f32, z: f32) -> f32 {
    let r = vnoise(x, z, 1500.0, 71) * 0.7 + vnoise(x, z, 640.0, 72) * 0.3;
    // the coast strip is always gentle
    let coast = ((150.0 - x) / 500.0).clamp(0.0, 1.0);
    (((r - 0.38) * 2.6).clamp(0.0, 1.0)) * coast
}

/// How rugged the land is around a point, 0..1. Towns sit where this is low; high values are
/// open hill country. Inside the plan it is where the plan says moor.
pub fn ruggedness(x: f32, z: f32) -> f32 {
    let w = plan::weight(x, z);
    let p = if w > 0.0 { plan().moor(x, z) * 0.8 } else { 0.0 };
    let r = if w < 1.0 { rugged_proc(x, z) } else { 0.0 };
    p * w + r * (1.0 - w)
}

/// Procedural height of the land. Flat at the seafront, rolling inland, proper hills in rugged country.
fn terrain_proc(x: f32, z: f32) -> f32 {
    let coast = ((150.0 - x) / 380.0).clamp(0.0, 1.0);
    let coast = coast * coast * (3.0 - 2.0 * coast);
    let r = rugged_proc(x, z);
    let roll = (vnoise(x, z, 820.0, 73) - 0.5) * 18.0 + (vnoise(x, z, 310.0, 74) - 0.5) * 6.0 + (vnoise(x, z, 115.0, 75) - 0.5) * 1.3;
    let hills = r * r * 95.0 + r * (vnoise(x, z, 420.0, 76) - 0.3) * 30.0 + r * (vnoise(x, z, 140.0, 77) - 0.5) * 8.0;
    // the hills round the planned heartland are held down, and grow to their full height
    // over the first mile from its edge, so the plan does not sit in a pit
    let out = (road_x(plan::I0) - x).max(road_z(plan::J0) - z).max(z - road_z(plan::J0 + plan::H)).max(0.0);
    let t = (out / CALM).min(1.0);
    let calm = 0.3 + 0.7 * t * t * (3.0 - 2.0 * t);
    coast * (roll * (0.45 + 1.1 * r) + hills * calm + 6.0)
}
/// Distance from the plan's edge over which the procedural hills reach their full height, metres.
pub const CALM: f32 = 1600.0;

/// The plan's height: the surface through `height.txt`, a little small-scale roll so that it is
/// not glass-smooth (more on the moor), and level ground at the front.
fn terrain_plan(x: f32, z: f32) -> f32 {
    let p = plan();
    let coast = ((150.0 - x) / 120.0).clamp(0.0, 1.0);
    let coast = coast * coast * (3.0 - 2.0 * coast);
    let moor = p.moor(x, z);
    let roll = (vnoise(x, z, 310.0, 74) - 0.5) * 2.4 + (vnoise(x, z, 115.0, 75) - 0.5) * 1.0 + moor * (vnoise(x, z, 140.0, 77) - 0.5) * 7.0;
    coast * (p.height(x, z).max(0.0) + roll)
}

/// The beck's course: how far north (-) or south (+) of the middle of its row of cells the
/// channel runs at `x`, and how wide it is there against its usual width (pools and narrows).
/// A function of x alone, so the meanders run on from cell to cell.
pub fn beck_course(x: f32) -> (f32, f32) {
    // it straightens for the walled channel through the Front
    let t = ((90.0 - x) / 60.0).clamp(0.0, 1.0);
    let straight = t * t * (3.0 - 2.0 * t);
    let off = 8.0 * (x / 26.0).sin() + 4.0 * (x / 11.3 + 1.0).sin() + 1.5 * (x / 5.1).sin();
    let wide = 1.0 + 0.42 * (x / 19.0 + 0.3).sin() * (x / 53.0).sin();
    (off * straight, 1.0 + (wide - 1.0) * straight)
}

/// How far from the middle of a beck cell the channel is closed where something crosses it at
/// the cell's edge on line `i`: a road on a causeway with a bridge face, a track or a path on a
/// narrow stone bridge. `None` where nothing crosses and the channel runs straight through.
pub fn beck_closed(i: i32, cj: i32) -> Option<f32> {
    match road_ns(i, cj) {
        Road::None => None,
        Road::Path => Some(CELL / 2.0 - 1.3),
        Road::Track => Some(CELL / 2.0 - 2.2),
        _ => Some(BECK_WALL),
    }
}

/// How far the beck has cut below the land at a point: a winding channel (`beck_course`)
/// through each `Beck` cell of the plan, closed where a road, track or path crosses it at a
/// cell's west or east edge (`town::beck` draws the bridges and the water).
pub fn beck_depth(x: f32, z: f32) -> f32 {
    let (ci, cj) = cell_of(x, z);
    if plan().land(ci, cj) != Some(plan::Use::Beck) {
        return 0.0;
    }
    let (lx, lz) = ((x + 240.0).rem_euclid(CELL) - 40.0, (z + 240.0).rem_euclid(CELL) - 40.0);
    let s = |a: f32, b: f32, v: f32| {
        let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    // the beck rises out of nothing at the west end of its run
    let head = if plan().land(ci - 1, cj) == Some(plan::Use::Beck) { 1.0 } else { s(-20.0, 24.0, lx) };
    let open = match beck_closed(if lx < 0.0 { ci } else { ci + 1 }, cj) {
        Some(w) => 1.0 - s(w - 0.4, w + 0.4, lx.abs()),
        None => 1.0,
    };
    let (off, wide) = beck_course(x);
    // deeper in the gill under the viaduct and through the works, shallow across the fields
    let deep = BECK_DEPTH * (0.72 + 0.28 * (x / 61.0).sin());
    deep * (1.0 - s(2.0 * wide, 9.0 * wide, (lz - off).abs())) * open * head
}
pub const BECK_DEPTH: f32 = 3.2;
/// Distance of a road bridge's faces from the middle of a beck cell.
pub const BECK_WALL: f32 = 24.8;

/// Height of the land: the plan inside the heartland, the procedural hills outside it, and a
/// smooth mix of the two over the `plan::BLEND` metres inside the plan's edge.
pub fn terrain(x: f32, z: f32) -> f32 {
    if crate::roads::on() {
        return crate::roads::ground::height(x, z);
    }
    if x >= 150.0 {
        return 0.0;
    }
    let w = plan::weight(x, z);
    if w <= 0.0 {
        return terrain_proc(x, z);
    }
    let p = terrain_plan(x, z) - beck_depth(x, z);
    if w >= 1.0 {
        p
    } else {
        p * w + terrain_proc(x, z) * (1.0 - w)
    }
}

/// The land without the beck's channel or anything roads do to it: what `roads::ground` starts from.
pub(crate) fn terrain_base(x: f32, z: f32) -> f32 {
    if x >= 150.0 {
        return 0.0;
    }
    let w = plan::weight(x, z);
    if w <= 0.0 {
        terrain_proc(x, z)
    } else if w >= 1.0 {
        terrain_plan(x, z)
    } else {
        terrain_plan(x, z) * w + terrain_proc(x, z) * (1.0 - w)
    }
}

/// Ground height at a point: terrain inland, the beach falling into the sea to the east.
pub fn ground_y(x: f32, z: f32) -> f32 {
    if crate::roads::on() {
        return crate::roads::ground::height(x, z);
    }
    if x > 250.0 {
        -(x - 250.0) * 0.04
    } else {
        terrain(x, z)
    }
}

/// Unit normal of the ground (for tilting vehicles).
pub fn ground_normal(x: f32, z: f32) -> Vector3<f32> {
    let e = 1.5;
    let dx = (ground_y(x + e, z) - ground_y(x - e, z)) / (2.0 * e);
    let dz = (ground_y(x, z + e) - ground_y(x, z - e)) / (2.0 * e);
    Vector3::new(-dx, 1.0, -dz).normalize()
}

/// The deck of the pier at a point, if the plan has a pier there: a ramp up from the promenade,
/// then level out over the sands to the pavilion (`town::pier` builds it to these numbers).
pub fn pier_deck(x: f32, z: f32) -> Option<f32> {
    if !(BEACH0..=PIER_END).contains(&x) {
        return None;
    }
    let (_, cj) = cell_of(x, z);
    plan().landmark(5, cj).filter(|l| l.kind == plan::Kind::Pier)?;
    let dz = (z - block_center(5, cj).1).abs();
    let half = if x > PIER_HEAD { PIER_HEAD_HALF } else { PIER_HALF };
    (dz < half).then(|| PAVE_Y + (PIER_Y - PAVE_Y) * ((x - BEACH0) / 16.0).clamp(0.0, 1.0))
}
pub const PIER_END: f32 = 300.0;
/// Where the deck widens for the pavilion.
pub const PIER_HEAD: f32 = 262.0;
pub const PIER_HALF: f32 = 3.6;
pub const PIER_HEAD_HALF: f32 = 9.0;
pub const PIER_Y: f32 = 1.7;

/// Height of the walkable surface: pavements, verges and the promenade sit a kerb above the
/// road, and the pier's deck above the sands.
pub fn surface_y(x: f32, z: f32) -> f32 {
    if crate::roads::on() {
        return crate::town::surface_y_graph(x, z);
    }
    if x >= 196.0 {
        return pier_deck(x, z).unwrap_or_else(|| ground_y(x, z));
    }
    if x >= 168.0 {
        return PAVE_Y;
    }
    let (ci, cj) = cell_of(x, z);
    if district(ci, cj) == District::Country {
        return ground_y(x, z);
    }
    let (lx, lz) = ((x + 240.0).rem_euclid(CELL) - 40.0, (z + 240.0).rem_euclid(CELL) - 40.0);
    // inside the block, or on the verge of a road narrower than the 16 m between blocks
    let west = || road_ns(if lx < 0.0 { ci } else { ci + 1 }, cj).half();
    let north = || road_ew(ci, if lz < 0.0 { cj } else { cj + 1 }).half();
    let raised = match (lx.abs() < 32.0, lz.abs() < 32.0) {
        (true, true) => true,
        (false, true) => 40.0 - lx.abs() > west(),
        (true, false) => 40.0 - lz.abs() > north(),
        (false, false) => 40.0 - lx.abs() > west() && 40.0 - lz.abs() > north(),
    };
    ground_y(x, z) + if raised { PAVE_Y } else { 0.0 }
}

/// What sort of road a stretch of the grid is. The grid itself never changes (a road every
/// 80 m, 16 m between blocks); the class sets how much of that width is carriageway, where the
/// traffic keeps to in it, and how it is marked and dressed (`town::frame`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Road {
    /// Wide main road through town: hatched middle, bus stops, no parking.
    Main,
    /// Town-centre or works street, kerb to kerb.
    Street,
    /// Estate road with grass verges.
    Estate,
    /// Narrow terraced street: wide flags, cars half on the pavement.
    Terrace,
    /// Main road out in the country: two lanes with a centre line.
    Aroad,
    /// Country lane.
    Lane,
    /// A farm track or private drive: two ruts of gravel. Nothing is routed down it.
    Track,
    /// A footpath, alley or ginnel: people only.
    Path,
    /// The plan has left the road out: the land runs straight across.
    None,
}

impl Road {
    /// Half the width of the carriageway, metres.
    pub fn half(self) -> f32 {
        match self {
            Road::Main | Road::Street => 8.0,
            Road::Estate => 6.4,
            Road::Terrace => 5.2,
            Road::Aroad => 4.6,
            Road::Lane => 3.6,
            Road::Track => 1.7,
            Road::Path => 1.1,
            Road::None => 0.0,
        }
    }
    /// Does traffic use it? (Tracks and paths can be driven down, but nobody is sent that way.)
    pub fn drivable(self) -> bool {
        !matches!(self, Road::Track | Road::Path | Road::None)
    }
    /// Is anything there at all?
    pub fn exists(self) -> bool {
        self != Road::None
    }
    /// How far left of the middle the traffic drives.
    pub fn lane(self) -> f32 {
        match self {
            Road::Main | Road::Street => LANE,
            Road::Estate => 3.0,
            Road::Terrace => 2.7,
            Road::Aroad => 2.6,
            Road::Lane => 2.2,
            Road::Track | Road::Path | Road::None => 0.0,
        }
    }
    /// Where cars are left at the kerb, from the middle of the road; `None` where nobody parks.
    pub fn parking(self) -> Option<f32> {
        match self {
            Road::Street => Some(6.8),
            Road::Estate => Some(5.4),
            Road::Terrace => Some(5.0),
            _ => None,
        }
    }
    pub fn is_town(self) -> bool {
        !matches!(self, Road::Aroad | Road::Lane | Road::Track | Road::Path | Road::None)
    }
}

fn edge_class(set: Option<Road>, a: (i32, i32), b: (i32, i32), line: i32, country_main: bool) -> Road {
    if let Some(c) = set {
        if !c.drivable() {
            return c;
        }
    }
    let (da, db) = (district(a.0, a.1), district(b.0, b.1));
    let country = da == District::Country && db == District::Country;
    // outside the plan every fourth road is a main one in town, and every twelfth out of it
    let planned = plan::inside(a.0, a.1) && plan::inside(b.0, b.1);
    let main = match set {
        Some(c) => c == Road::Main,
        None => !planned && if country { country_main } else { line.rem_euclid(4) == 0 },
    };
    if main {
        return if country { Road::Aroad } else { Road::Main };
    }
    if let Some(c) = set {
        return c;
    }
    if country {
        return Road::Lane;
    }
    let any = |f: &dyn Fn(District) -> bool| f(da) || f(db);
    if any(&|d| matches!(d, District::Midtown | District::Industrial | District::Beach)) {
        Road::Street
    } else if any(&|d| d == District::OldTown) {
        Road::Terrace
    } else {
        Road::Estate
    }
}

/// Class of the north-south road on line `i` between cross roads `j` and `j + 1`: the west edge
/// of cell (i, j).
pub fn road_ns(i: i32, j: i32) -> Road {
    edge_class(plan().road_ns(i, j), (i - 1, j), (i, j), i, i.rem_euclid(12) == 4)
}

/// Class of the east-west road on line `j` between `i` and `i + 1`: the north edge of cell (i, j).
pub fn road_ew(i: i32, j: i32) -> Road {
    edge_class(plan().road_ew(i, j), (i, j - 1), (i, j), j, j.rem_euclid(12) == 8)
}

/// The road between two neighbouring junctions.
pub fn road_between(fi: i32, fj: i32, ti: i32, tj: i32) -> Road {
    if (fi, fj) == (ti, tj) {
        Road::Street
    } else if fi == ti {
        road_ns(fi, fj.min(tj))
    } else {
        road_ew(fi.min(ti), fj)
    }
}
/// Is there a road for traffic between two neighbouring junctions?
pub fn drivable(fi: i32, fj: i32, ti: i32, tj: i32) -> bool {
    fi.max(ti) <= MAX_I && (fi, fj) != (ti, tj) && road_between(fi, fj, ti, tj).drivable()
}

/// The junctions traffic can reach from one: up to four, fewer where the plan has closed a
/// road or left it a track or a path (a T-junction, a bend, a dead end, or nothing at all).
pub fn neighbors(i: i32, j: i32) -> ([(i32, i32); 4], usize) {
    if crate::roads::on() {
        return crate::roads::net().drive_neighbors(i);
    }
    let mut out = [(0, 0); 4];
    let mut n = 0;
    for k in [(i + 1, j), (i - 1, j), (i, j + 1), (i, j - 1)] {
        if drivable(i, j, k.0, k.1) {
            out[n] = k;
            n += 1;
        }
    }
    (out, n)
}

/// Junctions that are on the way to somewhere: what is left of the road network when every dead
/// end has been trimmed back to the junction it leaves from (the graph's 2-core). Ordinary
/// traffic keeps to these, so it never has to turn round in a lane. Outside the plan every
/// junction is one.
pub fn through_node(i: i32, j: i32) -> bool {
    use std::sync::OnceLock;
    static CORE: OnceLock<Vec<bool>> = OnceLock::new();
    let (w, h) = (MAX_I - plan::I0 + 1, plan::H + 1);
    let at = |i: i32, j: i32| (i >= plan::I0 && i <= MAX_I && j >= plan::J0 && j <= plan::J0 + plan::H).then(|| ((j - plan::J0) * w + (i - plan::I0)) as usize);
    if i > MAX_I {
        return false;
    }
    let Some(k) = at(i, j) else { return true };
    CORE.get_or_init(|| {
        let mut core = vec![true; (w * h) as usize];
        loop {
            let mut changed = false;
            for j in plan::J0..=plan::J0 + plan::H {
                for i in plan::I0..=MAX_I {
                    let k = at(i, j).unwrap();
                    if !core[k] {
                        continue;
                    }
                    let (nb, n) = neighbors(i, j);
                    let live = nb[..n].iter().filter(|q| at(q.0, q.1).map_or(true, |k| core[k])).count();
                    if live < 2 {
                        core[k] = false;
                        changed = true;
                    }
                }
            }
            if !changed {
                break core;
            }
        }
    })[k]
}

/// The junctions ordinary traffic may go on to from one: `neighbors` less the dead ends.
pub fn through_neighbors(i: i32, j: i32) -> ([(i32, i32); 4], usize) {
    let (nb, n) = neighbors(i, j);
    if crate::roads::on() {
        return (nb, n);
    }
    let mut out = [(0, 0); 4];
    let mut m = 0;
    for k in &nb[..n] {
        if through_node(k.0, k.1) {
            out[m] = *k;
            m += 1;
        }
    }
    (out, m)
}

/// A side of a block that has a road traffic uses: `want` if it has one, else the next that has
/// (`want` itself if none has). Sides are numbered as `town::gate_side`: 0 north, 1 south,
/// 2 west, 3 east.
pub fn road_side(ci: i32, cj: i32, want: usize) -> usize {
    let class = |s: usize| match s {
        0 => road_ew(ci, cj),
        1 => road_ew(ci, cj + 1),
        2 => road_ns(ci, cj),
        _ => road_ns(ci + 1, cj),
    };
    (0..4).map(|k| (want + k) % 4).find(|s| class(*s).drivable()).or_else(|| (0..4).map(|k| (want + k) % 4).find(|s| class(*s).exists())).unwrap_or(want)
}

/// The nearest junction to a point that at least `min` roads meet at.
pub fn nearest_road_node(x: f32, z: f32, min: usize) -> (i32, i32) {
    let (ni, nj) = nearest_node(x, z);
    let mut best = ((ni, nj), f32::MAX);
    for r in 0..6i32 {
        for di in -r..=r {
            for dj in -r..=r {
                if di.abs().max(dj.abs()) != r {
                    continue;
                }
                let k = (ni + di, nj + dj);
                if k.0 > MAX_I || neighbors(k.0, k.1).1 < min {
                    continue;
                }
                let (nx, nz) = node_pos(k.0, k.1);
                let d = (nx - x).hypot(nz - z);
                if d < best.1 {
                    best = (k, d);
                }
            }
        }
        if best.1 < f32::MAX && r as f32 * CELL > best.1 {
            break;
        }
    }
    best.0
}

/// The name of the street a point is on or beside: the nearest road line's segment, if it
/// exists and the plan names it.
pub fn street_at(x: f32, z: f32) -> Option<&'static str> {
    if crate::roads::on() {
        let n = crate::roads::net();
        return n.nearest_where(x, z, 26.0, |_, e| e.name != 0).map(|h| n.name(h.edge));
    }
    let (ci, cj) = cell_of(x, z);
    let (lx, lz) = ((x + 240.0).rem_euclid(CELL), (z + 240.0).rem_euclid(CELL));
    // distance to the four sides: west, north, east, south
    let mut c = [(lx, 0), (lz, 1), (CELL - lx, 2), (CELL - lz, 3)];
    c.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (d, side) in c {
        if d > 26.0 {
            break;
        }
        let (class, name) = match side {
            0 => (road_ns(ci, cj), plan().street_ns(ci, cj)),
            1 => (road_ew(ci, cj), plan().street_ew(ci, cj)),
            2 => (road_ns(ci + 1, cj), plan().street_ns(ci + 1, cj)),
            _ => (road_ew(ci, cj + 1), plan().street_ew(ci, cj + 1)),
        };
        if class.exists() {
            if let Some(n) = name {
                return Some(n);
            }
        }
    }
    None
}

pub fn wrap_angle(mut a: f32) -> f32 {
    while a > PI {
        a -= TAU;
    }
    while a < -PI {
        a += TAU;
    }
    a
}

pub fn hash(a: i32, b: i32, salt: u32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x85eb_ca6b) ^ (b as u32).wrapping_mul(0xc2b2_ae35) ^ salt.wrapping_mul(0x27d4_eb2f);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

pub struct Rng(pub u32);
impl Rng {
    pub fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(1 | t);
        t = (t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t))) ^ t;
        (((t ^ (t >> 14)) >> 8) as f32) / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + self.f() * (b - a)
    }
    pub fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }
    pub fn idx(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.saturating_sub(1))
    }
    pub fn sign(&mut self) -> f32 {
        if self.f() < 0.5 {
            -1.0
        } else {
            1.0
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum District {
    Beach,
    Downtown,
    Midtown,
    Suburb,
    Industrial,
    OldTown,
    /// Open countryside: fields, hedges, woods and moor.
    Country,
}

/// The district of a block: what the plan says inside the heartland; outside it districts are
/// 4x4 blocks chosen by hash, the column next to the sea is always the seafront, and the first
/// few blocks beyond the plan's edge are open country so that the designed fields run out into
/// procedural ones.
///
/// The variant names are historical: `Downtown` is a tower-block estate, `Midtown` the town centre,
/// `Suburb` a council estate of semis and `OldTown` the Victorian terraces.
pub fn district(ci: i32, cj: i32) -> District {
    if crate::roads::on() {
        return crate::town::district_graph(ci, cj);
    }
    if let Some(d) = plan().district(ci, cj) {
        return d;
    }
    if ci >= 4 {
        return District::Beach;
    }
    if plan::cells_outside(ci, cj) <= GREEN_BELT {
        return District::Country;
    }
    let (ri, rj) = (ci.div_euclid(4), cj.div_euclid(4));
    // the town thins out into countryside where the land gets rugged, and at random on the flat
    let (rx, rz) = (-200.0 + CELL * (ri * 4) as f32 + 120.0, -200.0 + CELL * (rj * 4) as f32 + 120.0);
    let rough = [(0.0, 0.0), (-170.0, -170.0), (170.0, -170.0), (-170.0, 170.0), (170.0, 170.0)].iter().fold(0.0f32, |m, o| m.max(ruggedness(rx + o.0, rz + o.1)));
    if rough > 0.1 || hash(ri, rj, 19) % 100 < 34 {
        return District::Country;
    }
    match hash(ri, rj, 7) % 100 {
        0..=13 => District::Downtown,
        14..=27 => District::Midtown,
        28..=57 => District::Suburb,
        58..=70 => District::Industrial,
        _ => District::OldTown,
    }
}
/// Blocks of open country kept round the plan before procedural towns may begin.
pub const GREEN_BELT: i32 = 3;

/// The name shown for where the player is: the plan's named area inside the heartland, an
/// invented one outside it.
pub fn district_name(ci: i32, cj: i32) -> String {
    if crate::roads::on() {
        if let Some(n) = crate::town::district_name_graph(ci, cj) {
            return n;
        }
    }
    if let Some(n) = plan().area_name(ci, cj) {
        return n.to_string();
    }
    const A: [&str; 16] = ["Thorn", "Ash", "Brack", "Whin", "Marsh", "Lang", "Elder", "Coble", "Kelp", "Slag", "Iron", "Raby", "Harrow", "Stain", "Grange", "Wolvi"];
    const B: [&str; 4] = ["by", "ton", "thorpe", "wick"];
    let d = district(ci, cj);
    if d == District::Beach {
        const S: [&str; 6] = ["Seafront", "Sands", "Promenade", "Esplanade", "Front", "Parade"];
        let k = cj.div_euclid(6);
        return format!("{}{} {}", A[(hash(99, k, 3) % 16) as usize], B[(hash(97, k, 5) % 4) as usize], S[(hash(98, k, 4) % 6) as usize]);
    }
    let (ri, rj) = (ci.div_euclid(4), cj.div_euclid(4));
    let suffix: &[&str] = match d {
        District::Downtown => &["Towers", "Heights", "Court", "Flats"],
        District::Midtown => &["Precinct", "High Street", "Market", "Centre"],
        District::Suburb => &["Estate", "Garth", "Grange Estate", "Rise"],
        District::Industrial => &["Works", "Trading Estate", "Sidings", "Wharf"],
        District::Country => &["Moor", "Fields", "Carrs", "Bank", "Woods", "Dale"],
        _ => &["Terraces", "Rows", "Streets", "Bottoms"],
    };
    format!("{}{} {}", A[(hash(ri, rj, 11) % 16) as usize], B[(hash(ri, rj, 13) % 4) as usize], suffix[(hash(ri, rj, 12) % suffix.len() as u32) as usize])
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CellKind {
    Built,
    Park,
    Lot,
    Beach,
    Sea,
    /// A town landmark of the plan takes the block (`plan::Kind::takes_block`).
    Place,
}

pub fn cell_kind(ci: i32, cj: i32) -> CellKind {
    if crate::roads::on() {
        return if block_center(ci, cj).0 - 40.0 > crate::roads::net().layout.shore(block_center(ci, cj).1) + 30.0 { CellKind::Sea } else { CellKind::Built };
    }
    if ci > 5 {
        return CellKind::Sea;
    }
    if ci == 5 {
        return CellKind::Beach;
    }
    if let Some(u) = plan().land(ci, cj) {
        if plan().landmark(ci, cj).map_or(false, |l| l.kind.takes_block()) {
            return CellKind::Place;
        }
        return match u {
            plan::Use::Green => CellKind::Park,
            plan::Use::Lot => CellKind::Lot,
            _ => CellKind::Built,
        };
    }
    if district(ci, cj) == District::Country {
        return CellKind::Built;
    }
    let h = hash(ci, cj, 21) % 100;
    let ind = district(ci, cj) == District::Industrial;
    if h < 7 && !ind {
        CellKind::Park
    } else if h < 13 {
        CellKind::Lot
    } else {
        CellKind::Built
    }
}

#[derive(Clone, Copy)]
pub struct Collider {
    pub min_x: f32,
    pub max_x: f32,
    pub min_z: f32,
    pub max_z: f32,
    /// Absolute height of the top.
    pub h: f32,
    pub los: bool,
}

/// Something solid standing at an angle to the map: a box of half-sizes `hx` by `hz` about
/// (`cx`, `cz`), its local x axis along the unit vector (`ax`, `az`).
#[derive(Clone, Copy)]
pub struct Obb {
    pub cx: f32,
    pub cz: f32,
    pub ax: f32,
    pub az: f32,
    pub hx: f32,
    pub hz: f32,
    /// Absolute height of the top.
    pub h: f32,
    pub los: bool,
}

impl Obb {
    /// A point of the map in the box's own frame.
    fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.cx, z - self.cz);
        (dx * self.ax + dz * self.az, -dx * self.az + dz * self.ax)
    }
    fn world_dir(&self, x: f32, z: f32) -> (f32, f32) {
        (x * self.ax - z * self.az, x * self.az + z * self.ax)
    }
    /// The same box as a collider in its own frame.
    fn as_local(&self) -> Collider {
        Collider { min_x: -self.hx, max_x: self.hx, min_z: -self.hz, max_z: self.hz, h: self.h, los: self.los }
    }
    fn reach(&self) -> f32 {
        self.hx.hypot(self.hz)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum PropKind {
    #[default]
    /// Wheelie bin, in the council's colour.
    Bin,
    /// Pillar box.
    Postbox,
    Cone,
    Bench,
    /// Striped windbreak on the sands (the one prop still built in code).
    Windbreak,
    /// Abandoned shopping trolley.
    Trolley,
    /// Scrap left out for the scrap man.
    Fridge,
    Washer,
    Cooker,
    /// Small hay bale.
    Bale,
    /// Car-boot pitch: a pasting table of bric-a-brac.
    Stall,
    /// Work noticeboard.
    Board,
}

impl PropKind {
    /// (collision radius, height)
    pub fn size(self) -> (f32, f32) {
        match self {
            PropKind::Bin => (0.36, 1.07),
            PropKind::Postbox => (0.26, 1.56),
            PropKind::Cone => (0.2, 0.76),
            PropKind::Bench => (0.7, 0.9),
            PropKind::Windbreak => (0.2, 1.25),
            PropKind::Trolley => (0.36, 1.05),
            PropKind::Fridge => (0.36, 1.56),
            PropKind::Washer | PropKind::Cooker => (0.38, 0.95),
            PropKind::Bale => (0.4, 0.42),
            PropKind::Stall => (0.7, 1.19),
            PropKind::Board => (0.5, 2.14),
        }
    }
}

#[derive(Clone, Copy)]
pub struct PropSpawn {
    pub kind: PropKind,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub color: u32,
}

/// A horse that lives in a cell (the simulation gives it life, see animals.rs).
#[derive(Clone, Copy, Debug)]
pub struct HorseSpot {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    /// 0 piebald, 1 bay, 2 skewbald, 3 grey.
    pub coat: u8,
    /// Size against the standard 14.2 hand cob.
    pub scale: f32,
    /// How far it wanders from its spot, metres; 0 = tethered.
    pub roam: f32,
    /// The player's own cob, on the green by the wagon.
    pub home: bool,
}

/// A coursing field: where the men stand with the dog, and the line the hare is run on.
#[derive(Clone, Copy, Debug)]
pub struct CourseSpot {
    /// The slip: where the dog is held.
    pub x: f32,
    pub z: f32,
    /// Heading of the run, up the field from the slip.
    pub yaw: f32,
    /// Distance to the far hedge.
    pub len: f32,
    /// Room either side of the line.
    pub half: f32,
}

pub struct Cell {
    /// Horses standing or loose in this cell.
    pub horses: Vec<HorseSpot>,
    pub coursing: Vec<CourseSpot>,
    pub props: Vec<PropSpawn>,
    pub colliders: Vec<Collider>,
    pub parked: Vec<(f32, f32, f32)>,
    pub pickups: Vec<(f32, f32)>,
    pub kind: CellKind,
    /// Solid things that stand at an angle (the houses along a curving street).
    pub obbs: Vec<Obb>,
}

#[derive(Default)]
pub struct World {
    pub cells: HashMap<(i32, i32), Cell>,
    /// Geometry of freshly generated cells, waiting for the renderer.
    pub new_geo: Vec<((i32, i32), Parts)>,
    /// Cells generated since last drained (sim spawns parked cars / pickups).
    pub fresh: Vec<(i32, i32)>,
    /// Cells dropped since last drained.
    pub dropped: Vec<(i32, i32)>,
}

impl World {
    /// Makes sure every cell around the point exists; drops far ones. `budget` limits new cells per call.
    pub fn ensure(&mut self, x: f32, z: f32, budget: usize) {
        let (ci, cj) = cell_of(x, z);
        let mut made = 0;
        // nearest first
        for r in 0..=LOAD_R {
            for di in -r..=r {
                for dj in -r..=r {
                    if di.abs().max(dj.abs()) != r {
                        continue;
                    }
                    let k = (ci + di, cj + dj);
                    if self.cells.contains_key(&k) {
                        continue;
                    }
                    if made >= budget {
                        return;
                    }
                    if crate::roads::on() {
                        crate::roads::ground::cache(k.0, k.1);
                    }
                    let (cell, parts) = crate::town::gen_cell(k.0, k.1);
                    self.cells.insert(k, cell);
                    self.new_geo.push((k, parts));
                    self.fresh.push(k);
                    made += 1;
                }
            }
        }
        let far: Vec<(i32, i32)> = self.cells.keys().filter(|k| (k.0 - ci).abs() > LOAD_R + 1 || (k.1 - cj).abs() > LOAD_R + 1).copied().collect();
        for k in far {
            self.cells.remove(&k);
            self.dropped.push(k);
            if crate::roads::on() {
                crate::roads::ground::uncache(k.0, k.1);
            }
        }
    }

    fn near<'a>(&'a self, x0: f32, z0: f32, x1: f32, z1: f32) -> impl Iterator<Item = &'a Collider> + 'a {
        let a = cell_of(x0.min(x1) - 1.0, z0.min(z1) - 1.0);
        let b = cell_of(x0.max(x1) + 1.0, z0.max(z1) + 1.0);
        (a.0..=b.0).flat_map(move |i| (a.1..=b.1).map(move |j| (i, j))).filter_map(move |k| self.cells.get(&k)).flat_map(|c| c.colliders.iter())
    }

    fn near_obbs<'a>(&'a self, x0: f32, z0: f32, x1: f32, z1: f32) -> impl Iterator<Item = &'a Obb> + 'a {
        let a = cell_of(x0.min(x1) - 1.0, z0.min(z1) - 1.0);
        let b = cell_of(x0.max(x1) + 1.0, z0.max(z1) + 1.0);
        (a.0..=b.0).flat_map(move |i| (a.1..=b.1).map(move |j| (i, j))).filter_map(move |k| self.cells.get(&k)).flat_map(|c| c.obbs.iter())
    }

    /// Pushes circle out of static geometry. Returns the last contact normal.
    pub fn collide_circle(&self, x: &mut f32, z: &mut f32, r: f32) -> Option<(f32, f32)> {
        let mut hit = self.collide_circle_boxes(x, z, r);
        let (sx, sz) = (*x, *z);
        for o in self.near_obbs(sx - r, sz - r, sx + r, sz + r) {
            if (*x - o.cx).abs() > o.reach() + r || (*z - o.cz).abs() > o.reach() + r {
                continue;
            }
            let (mut lx, mut lz) = o.local(*x, *z);
            if let Some((nx, nz)) = circle_vs_box(&o.as_local(), &mut lx, &mut lz, r) {
                let (wx, wz) = o.world_dir(lx, lz);
                *x = o.cx + wx;
                *z = o.cz + wz;
                hit = Some(o.world_dir(nx, nz));
            }
        }
        hit
    }

    fn collide_circle_boxes(&self, x: &mut f32, z: &mut f32, r: f32) -> Option<(f32, f32)> {
        let mut hit = None;
        let (sx, sz) = (*x, *z);
        for c in self.near(sx - r, sz - r, sx + r, sz + r) {
            if *x < c.min_x - r || *x > c.max_x + r || *z < c.min_z - r || *z > c.max_z + r {
                continue;
            }
            let qx = x.clamp(c.min_x, c.max_x);
            let qz = z.clamp(c.min_z, c.max_z);
            let (dx, dz) = (*x - qx, *z - qz);
            let d2 = dx * dx + dz * dz;
            if d2 >= r * r {
                continue;
            }
            let (nx, nz, pen);
            if d2 > 1e-8 {
                let d = d2.sqrt();
                nx = dx / d;
                nz = dz / d;
                pen = r - d;
            } else {
                let l = *x - c.min_x;
                let rr = c.max_x - *x;
                let t = *z - c.min_z;
                let b = c.max_z - *z;
                let m = l.min(rr).min(t).min(b);
                if m == l {
                    nx = -1.0;
                    nz = 0.0;
                    pen = l + r;
                } else if m == rr {
                    nx = 1.0;
                    nz = 0.0;
                    pen = rr + r;
                } else if m == t {
                    nx = 0.0;
                    nz = -1.0;
                    pen = t + r;
                } else {
                    nx = 0.0;
                    nz = 1.0;
                    pen = b + r;
                }
            }
            *x += nx * pen;
            *z += nz * pen;
            hit = Some((nx, nz));
        }
        hit
    }

    pub fn los_blocked(&self, x1: f32, z1: f32, x2: f32, z2: f32) -> bool {
        for o in self.near_obbs(x1, z1, x2, z2).filter(|o| o.los) {
            let (a, b) = (o.local(x1, z1), o.local(x2, z2));
            if seg_hits_box(&o.as_local(), a.0, a.1, b.0, b.1) {
                return true;
            }
        }
        let (dx, dz) = (x2 - x1, z2 - z1);
        'outer: for c in self.near(x1, z1, x2, z2) {
            if !c.los {
                continue;
            }
            let (mut t0, mut t1) = (0.0f32, 1.0f32);
            for (o, d, mn, mx) in [(x1, dx, c.min_x, c.max_x), (z1, dz, c.min_z, c.max_z)] {
                if d.abs() < 1e-6 {
                    if o < mn || o > mx {
                        continue 'outer;
                    }
                } else {
                    let (mut a, mut b) = ((mn - o) / d, (mx - o) / d);
                    if a > b {
                        std::mem::swap(&mut a, &mut b);
                    }
                    t0 = t0.max(a);
                    t1 = t1.min(b);
                    if t0 > t1 {
                        continue 'outer;
                    }
                }
            }
            return true;
        }
        false
    }

    /// Tallest collider within `r` of a point.
    pub fn max_height(&self, x: f32, z: f32, r: f32) -> f32 {
        let mut h = 0.0f32;
        for c in self.near(x - r, z - r, x + r, z + r) {
            if x > c.min_x - r && x < c.max_x + r && z > c.min_z - r && z < c.max_z + r {
                h = h.max(c.h);
            }
        }
        for o in self.near_obbs(x - r, z - r, x + r, z + r) {
            let (lx, lz) = o.local(x, z);
            if lx.abs() < o.hx + r && lz.abs() < o.hz + r {
                h = h.max(o.h);
            }
        }
        h
    }

    /// 3D ray against building boxes; returns hit distance.
    pub fn ray_boxes(&self, o: Vector3<f32>, d: Vector3<f32>, max_t: f32) -> Option<f32> {
        let mut best = max_t;
        let mut found = false;
        let e = o + d * max_t;
        for b in self.near_obbs(o.x, o.z, e.x, e.z) {
            let (lo, ld) = (b.local(o.x, o.z), (d.x * b.ax + d.z * b.az, -d.x * b.az + d.z * b.ax));
            let (mut t0, mut t1) = (0.0f32, best);
            let mut miss = false;
            for (o, d, mn, mx) in [(lo.0, ld.0, -b.hx, b.hx), (o.y, d.y, -1000.0, b.h), (lo.1, ld.1, -b.hz, b.hz)] {
                if d.abs() < 1e-7 {
                    if o < mn || o > mx {
                        miss = true;
                        break;
                    }
                } else {
                    let (mut a, mut c) = ((mn - o) / d, (mx - o) / d);
                    if a > c {
                        std::mem::swap(&mut a, &mut c);
                    }
                    t0 = t0.max(a);
                    t1 = t1.min(c);
                    if t0 > t1 {
                        miss = true;
                        break;
                    }
                }
            }
            if !miss && t0 < best {
                best = t0;
                found = true;
            }
        }
        'outer: for c in self.near(o.x, o.z, e.x, e.z) {
            let (mut t0, mut t1) = (0.0f32, best);
            for (o, d, mn, mx) in [(o.x, d.x, c.min_x, c.max_x), (o.y, d.y, -1000.0, c.h), (o.z, d.z, c.min_z, c.max_z)] {
                if d.abs() < 1e-7 {
                    if o < mn || o > mx {
                        continue 'outer;
                    }
                } else {
                    let (mut a, mut b) = ((mn - o) / d, (mx - o) / d);
                    if a > b {
                        std::mem::swap(&mut a, &mut b);
                    }
                    t0 = t0.max(a);
                    t1 = t1.min(b);
                    if t0 > t1 {
                        continue 'outer;
                    }
                }
            }
            if t0 < best {
                best = t0;
                found = true;
            }
        }
        found.then_some(best)
    }
}


/// Pushes a circle out of one box; returns the contact normal.
fn circle_vs_box(c: &Collider, x: &mut f32, z: &mut f32, r: f32) -> Option<(f32, f32)> {
    if *x < c.min_x - r || *x > c.max_x + r || *z < c.min_z - r || *z > c.max_z + r {
        return None;
    }
    let (qx, qz) = (x.clamp(c.min_x, c.max_x), z.clamp(c.min_z, c.max_z));
    let (dx, dz) = (*x - qx, *z - qz);
    let d2 = dx * dx + dz * dz;
    if d2 >= r * r {
        return None;
    }
    let (nx, nz, pen);
    if d2 > 1e-8 {
        let d = d2.sqrt();
        nx = dx / d;
        nz = dz / d;
        pen = r - d;
    } else {
        let (l, rr, t, b) = (*x - c.min_x, c.max_x - *x, *z - c.min_z, c.max_z - *z);
        let m = l.min(rr).min(t).min(b);
        if m == l {
            (nx, nz, pen) = (-1.0, 0.0, l + r);
        } else if m == rr {
            (nx, nz, pen) = (1.0, 0.0, rr + r);
        } else if m == t {
            (nx, nz, pen) = (0.0, -1.0, t + r);
        } else {
            (nx, nz, pen) = (0.0, 1.0, b + r);
        }
    }
    *x += nx * pen;
    *z += nz * pen;
    Some((nx, nz))
}

/// Does the segment pass through the box (in plan)?
fn seg_hits_box(c: &Collider, x1: f32, z1: f32, x2: f32, z2: f32) -> bool {
    let (dx, dz) = (x2 - x1, z2 - z1);
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for (o, d, mn, mx) in [(x1, dx, c.min_x, c.max_x), (z1, dz, c.min_z, c.max_z)] {
        if d.abs() < 1e-6 {
            if o < mn || o > mx {
                return false;
            }
        } else {
            let (mut a, mut b) = ((mn - o) / d, (mx - o) / d);
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            t0 = t0.max(a);
            t1 = t1.min(b);
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints the map as the game will build it: the planned heartland inside the frame, the
    /// procedural country and towns round it. Run with:
    /// `cargo test -p chore_core --release map_overview -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn map_overview() {
        let p = plan();
        let (i0, i1, j0, j1) = (plan::I0 - 6, 5, plan::J0 - 5, plan::J0 + plan::H + 4);
        println!("rows: cj {}..{} (north to south), columns: ci {}..{} (west to east). Left: what is built (capitals town, '#' a landmark, '|' '-' the plan's edge); right: height / 10 m", j0, j1, i0, i1);
        println!("S semis  O terraces  T towers  M centre  I works  B seafront  p green  l supermarket  , pasture  \" meadow  c crop  w wood  f pines  ^ moor  F farm  = beck  . sands");
        for cj in j0..=j1 {
            let (mut a, mut b) = (String::new(), String::new());
            for ci in i0..=i1 {
                let (cx, cz) = block_center(ci, cj);
                let edge = ci == plan::I0 - 1 && (plan::J0..plan::J0 + plan::H).contains(&cj);
                let cap = (cj == plan::J0 - 1 || cj == plan::J0 + plan::H) && ci >= plan::I0;
                a.push(if edge {
                    '|'
                } else if cap {
                    '-'
                } else if p.landmark(ci, cj).map_or(false, |l| !matches!(l.kind, plan::Kind::Power | plan::Kind::GasWorks | plan::Kind::Amusements)) {
                    '#'
                } else {
                    match (cell_kind(ci, cj), district(ci, cj)) {
                        (CellKind::Sea, _) => '~',
                        (CellKind::Beach, _) => '.',
                        (_, District::Country) => match crate::town::land_of(ci, cj) {
                            crate::town::Land::Pasture => ',',
                            crate::town::Land::Meadow => '"',
                            crate::town::Land::Crop => 'c',
                            crate::town::Land::Wood => 'w',
                            crate::town::Land::Pines => 'f',
                            crate::town::Land::Moor => '^',
                            crate::town::Land::Farm => 'F',
                            crate::town::Land::Beck => '=',
                        },
                        (CellKind::Park, _) => 'p',
                        (CellKind::Lot, _) => 'l',
                        (_, District::Suburb) => 'S',
                        (_, District::OldTown) => 'O',
                        (_, District::Downtown) => 'T',
                        (_, District::Midtown) => 'M',
                        (_, District::Industrial) => 'I',
                        (_, District::Beach) => 'B',
                    }
                });
                b.push(char::from_digit(((ground_y(cx, cz) / 10.0).max(0.0) as u32).min(35), 36).unwrap());
            }
            println!("{:4} {}   {}", cj, a, b);
        }
        println!("\nlandmarks (the point on the map is the middle of the block):");
        for l in &p.landmarks {
            let (x, z) = l.pos();
            println!("  {:12} cell {:4},{:4}  x {:6.0} z {:6.0}  y {:5.1}  {}", l.kind.key(), l.ci, l.cj, x, z, ground_y(x, z), l.name);
        }
        println!("\nnamed roads:");
        for r in &p.roads {
            println!("  {:?} {} line {} from {} to {}: {}", r.class, if r.ns { "north-south, x =" } else { "east-west, z =" }, road_x(r.at), road_x(r.from), road_x(r.to), r.name);
        }
    }

    #[test]
    fn every_plan_cell_maps_to_something_that_builds() {
        let p = plan();
        for cj in plan::J0..plan::J0 + plan::H {
            for ci in plan::I0..plan::I0 + plan::W {
                // a district and a kind come back for every cell, and the cell builds
                let (kind, d) = (cell_kind(ci, cj), district(ci, cj));
                let (cell, parts) = crate::town::gen_cell(ci, cj);
                assert_eq!(cell.kind, kind);
                assert!(!parts.is_empty(), "cell {},{} ({:?}, {:?}) built nothing", ci, cj, kind, d);
                if let Some(l) = p.landmark(ci, cj) {
                    // a landmark leaves something solid to walk round
                    assert!(!cell.colliders.is_empty() || matches!(l.kind, plan::Kind::Horses | plan::Kind::Coursing), "{} has nothing solid", l.name);
                    if l.kind.takes_block() {
                        assert_eq!(kind, CellKind::Place, "{}", l.name);
                    }
                }
                let far = crate::town::far_cell(ci, cj);
                assert!(far.inner < crate::tex::T_COUNT);
            }
        }
    }

    #[test]
    fn the_border_blend_is_continuous_in_height() {
        let (x0, z0, z1) = (road_x(plan::I0), road_z(plan::J0), road_z(plan::J0 + plan::H));
        // at the edge the plan has no say; past the band the procedural rules have none; in
        // between the ground lies between the two
        assert_eq!(plan::weight(x0 - 1.0, 0.0), 0.0);
        assert_eq!(plan::weight(x0, 0.0), 0.0);
        assert_eq!(plan::weight(x0 + plan::BLEND + 1.0, 0.0), 1.0);
        let (mut worst, mut n) = (0.0f32, 0);
        let mut check = |x: f32, z: f32, dx: f32, dz: f32| {
            let (h, p, q) = (ground_y(x, z), terrain_plan(x, z) - beck_depth(x, z), terrain_proc(x, z));
            let w = plan::weight(x, z);
            assert!(h >= p.min(q) - 1e-3 && h <= p.max(q) + 1e-3, "ground {} is not between the plan's {} and the procedural {} at {}, {}", h, p, q, x, z);
            if w == 0.0 {
                assert_eq!(h, q);
            }
            // walking on half a metre, the ground never steps (the steepest real slope is a
            // bridge face on the beck, which is not in the band)
            let d = (ground_y(x + dx, z + dz) - h).abs();
            assert!(d < 0.4, "ground steps {:.2} m in half a metre at {:.1}, {:.1}", d, x, z);
            worst = worst.max(d);
            n += 1;
        };
        let mut k = 3.0f32;
        while k < 3040.0 {
            let mut t = -200.0f32;
            while t < plan::BLEND + 100.0 {
                check(x0 + t, z0 + k, 0.5, 0.0);
                if x0 + k < 140.0 {
                    check(x0 + k, z0 + t, 0.0, 0.5);
                    check(x0 + k, z1 - t, 0.0, -0.5);
                }
                t += 0.5;
            }
            k += 41.0;
        }
        assert!(n > 100_000 && worst < 0.4, "{} samples, biggest step {}", n, worst);
    }

    #[test]
    fn land_use_and_roads_run_on_across_the_border() {
        // the first blocks beyond the plan are open country, as the plan's own outer ring is,
        // and a road keeps its class where it crosses the edge
        for k in plan::J0..plan::J0 + plan::H {
            for o in 1..=GREEN_BELT {
                assert_eq!(district(plan::I0 - o, k), District::Country);
                if k < 4 {
                    assert_eq!(district(k, plan::J0 - o), District::Country);
                    assert_eq!(district(k, plan::J0 + plan::H - 1 + o), District::Country);
                }
            }
        }
        for j in plan::J0..plan::J0 + plan::H {
            assert_eq!(district(plan::I0, j), District::Country, "the plan's west column should be left to the country");
        }
        // the three main roads go on as main roads outside
        assert_eq!(road_ns(-8, plan::J0), road_ns(-8, plan::J0 - 1));
        assert_eq!(road_ns(-8, plan::J0 + plan::H - 1), road_ns(-8, plan::J0 + plan::H));
        assert_eq!(road_ew(plan::I0, -4), road_ew(plan::I0 - 1, -4));
        assert_eq!(road_ew(plan::I0, -4), Road::Aroad);
        assert_eq!(road_ns(4, plan::J0 - 1), Road::Main);
    }

    #[test]
    fn roads_have_the_classes_the_plan_gives_them() {
        // the High Street, the home estate's spine and its side roads, a terraced street, a lane
        assert_eq!(road_ew(-5, -4), Road::Main);
        assert_eq!(road_ns(2, 3), Road::Street);
        assert_eq!(road_ns(1, 3), Road::Estate);
        assert_eq!(road_ew(1, -6), Road::Terrace);
        assert_eq!(road_ew(-20, 3), Road::Lane);
        // and the plan leaves roads out and makes paths of others
        assert_eq!(road_ns(-14, -9), Road::None);
        assert_eq!(road_ew(1, -5), Road::Path);
        assert!(!drivable(1, -5, 2, -5) && drivable(-8, -4, -7, -4));
        for c in [Road::Main, Road::Street, Road::Estate, Road::Terrace, Road::Aroad, Road::Lane] {
            // traffic keeps inside the carriageway with room for a car's half width
            assert!(c.lane() + 0.95 <= c.half(), "{:?}", c);
            if let Some(p) = c.parking() {
                // a parked car is clear of the traffic's line: the AI brakes for anything within
                // 1.8 m of it, and two vans' collision circles reach 2.2 m
                assert!(p - c.lane() >= 2.3, "{:?}", c);
            }
            // and two of them can pass each other
            assert!(2.0 * c.lane() >= 2.3, "{:?}", c);
            if false {
            }
        }
        // the pavement, the verge of a narrow road and the carriageway
        let (cx, cz) = block_center(1, 3);
        assert!(surface_y(cx, cz - 31.0) > ground_y(cx, cz - 31.0));
        assert!(surface_y(cx - 33.0, cz) > ground_y(cx - 33.0, cz), "an estate road's verge is raised");
        assert_eq!(surface_y(cx - 36.0, cz), ground_y(cx - 36.0, cz));
    }

    #[test]
    fn the_roads_that_are_left_still_join_up() {
        // with the roads the plan leaves out gone, every junction that still has a road can be
        // driven to from the middle of the town, and the through network (what is left when
        // the dead ends are trimmed back) is one piece that reaches every part of the map
        let inside = |n: (i32, i32)| n.0 >= plan::I0 && n.0 <= MAX_I && n.1 >= plan::J0 && n.1 <= plan::J0 + plan::H;
        let flood = |start: (i32, i32), next: &dyn Fn(i32, i32) -> ([(i32, i32); 4], usize)| {
            let mut seen = std::collections::HashSet::new();
            let mut todo = vec![start];
            seen.insert(start);
            while let Some(n) = todo.pop() {
                let (nb, k) = next(n.0, n.1);
                for m in &nb[..k] {
                    if inside(*m) && seen.insert(*m) {
                        todo.push(*m);
                    }
                }
            }
            seen
        };
        let start = (-5, -4);
        assert!(through_node(start.0, start.1), "the High Street is a dead end");
        let (all, through) = (flood(start, &neighbors), flood(start, &through_neighbors));
        let (mut roads, mut closed, mut dead_ends) = (0, 0, 0);
        for j in plan::J0..=plan::J0 + plan::H {
            for i in plan::I0..=MAX_I {
                let n = neighbors(i, j).1;
                if n == 0 {
                    closed += 1;
                    continue;
                }
                roads += 1;
                assert!(all.contains(&(i, j)), "the junction {i}, {j} has a road but cannot be reached");
                if through_node(i, j) {
                    assert!(through.contains(&(i, j)), "the through junction {i}, {j} is cut off from the rest");
                    // and there is always a way on that is not the way back
                    assert!(through_neighbors(i, j).1 >= 2, "traffic at {i}, {j} would have to turn round");
                } else {
                    dead_ends += 1;
                }
            }
        }
        assert!(closed > 60 && dead_ends > 20 && through.len() > 600, "{roads} junctions with roads, {closed} with none, {dead_ends} on dead ends, {} through", through.len());
        // every block of the town, every farm and every landmark that work or a fare can send
        // you to has a road on at least one side
        for cj in plan::J0..plan::J0 + plan::H {
            for ci in plan::I0..MAX_I {
                let town = district(ci, cj) != District::Country;
                let lm = plan().landmark(ci, cj).map(|l| l.kind);
                let farm = plan().land(ci, cj) == Some(plan::Use::Farm);
                if town || farm || lm.is_some_and(|k| k.has_board() || matches!(k, plan::Kind::Fair | plan::Kind::Station | plan::Kind::Harbour | plan::Kind::Horses | plan::Kind::Coursing)) {
                    assert!(crate::town::sides(ci, cj).iter().any(|r| r.drivable()), "the block {ci}, {cj} has no road to it");
                }
            }
        }
    }

    #[test]
    fn every_street_of_the_plan_has_a_name() {
        // every stretch of road, track or path the plan has is named in streets.txt, and the
        // names read like names
        let p = plan();
        let mut n = 0;
        for j in plan::J0..plan::J0 + plan::H {
            for i in plan::I0..=MAX_I {
                for ns in [true, false] {
                    let (class, name) = if ns { (road_ns(i, j), p.street_ns(i, j)) } else { (road_ew(i, j), p.street_ew(i, j)) };
                    // (east of the promenade road there are only the sands)
                    if !class.exists() || (!ns && i >= MAX_I) {
                        continue;
                    }
                    n += 1;
                    let name = name.unwrap_or_else(|| panic!("the {} street on line {} at {} has no name", if ns { "north-south" } else { "east-west" }, if ns { i } else { j }, if ns { j } else { i }));
                    assert!(name.len() >= 4 && name.chars().next().unwrap().is_uppercase(), "{name:?}");
                    assert!(name.chars().all(|c| crate::tex::glyph_rows(c).is_some() || c == ' '), "{name:?} cannot be written on a sign");
                }
            }
        }
        assert!(n > 1200 && p.streets.len() > 300, "{n} named stretches, {} names", p.streets.len());
        // the names the rest of the game shows: the HUD's street, and the ones the docs promise
        assert_eq!(street_at(-600.0, -562.0), Some("High Street"));
        assert_eq!(street_at(-200.0, -200.0), None, "the middle of a block is on no street");
        for want in ["Langrigg Road", "Coast Road", "Staithe Steps", "Beck Lane", "Station Road", "Garth Road"] {
            assert!(p.streets.iter().any(|s| s == want), "{want} is not in streets.txt");
        }
    }

    #[test]
    fn landmarks_stand_clear_of_the_roads() {
        // nothing solid a landmark builds is in a carriageway (the viaduct's piers stand on the verge)
        for l in &plan().landmarks {
            let (cell, _) = crate::town::gen_cell(l.ci, l.cj);
            let (cx, cz) = block_center(l.ci, l.cj);
            let h = crate::town::sides(l.ci, l.cj).map(|c| c.half());
            if l.ci >= 5 {
                continue;
            }
            for c in cell.colliders.iter().filter(|c| ((c.min_x + c.max_x) / 2.0 - cx).abs() < 40.0 && ((c.min_z + c.max_z) / 2.0 - cz).abs() < 40.0) {
                // (a field hedge beside a full-width town road overhangs the kerb by a hand's breadth)
                let e = 0.15;
                let clear = c.min_x >= cx - 40.0 + h[0] - e && c.max_x <= cx + 40.0 - h[2] + e && c.min_z >= cz - 40.0 + h[1] - e && c.max_z <= cz + 40.0 - h[3] + e;
                assert!(clear, "{}: something solid at x {:.1}..{:.1}, z {:.1}..{:.1} is in the road (block middle {}, {})", l.name, c.min_x, c.max_x, c.min_z, c.max_z, cx, cz);
            }
            // and its point on the map is on the map
            assert!(plan::inside(l.ci, l.cj));
        }
    }

    #[test]
    fn terrain_is_gentle_in_town_and_flat_at_the_coast() {
        assert_eq!(ground_y(170.0, 37.0), 0.0);
        let mut worst = 0.0f32;
        for ci in -12..4 {
            for cj in -12..12 {
                if district(ci, cj) == District::Country {
                    continue;
                }
                let (cx, cz) = block_center(ci, cj);
                let slope = ((ground_y(cx + 20.0, cz) - ground_y(cx - 20.0, cz)).abs().max((ground_y(cx, cz + 20.0) - ground_y(cx, cz - 20.0)).abs())) / 40.0;
                worst = worst.max(slope);
            }
        }
        assert!(worst < 0.14, "town street steeper than 14%: {}", worst);
    }
}
