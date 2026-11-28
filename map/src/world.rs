//! The map: layout rules, cell bookkeeping, collision helpers. The geometry of each cell is
//! built in `town.rs`.
//!
//! The map is an infinite street grid (80 m period) with the sea to the east. The middle of it,
//! about 3 km square round the start, is designed: `plan.rs` reads it from the files in
//! `map/data/`, and `district`, `cell_kind`, `terrain`, the road classes and the names ask the
//! plan first. Outside it (and where the plan says `?`) every 80 m cell is derived from a hash of
//! its coordinates, and the two are blended over the plan's outer blocks. Either way a cell is
//! generated the first time something gets near it and is the same every time.
use crate::meshgen::Parts;
use crate::grid::{cell_of, road_x, road_z, CELL};
use crate::math::hash;
use crate::plan::plan;
/// The land itself and the blocks of the old lattice (`terrain.rs`, `grid.rs`, `plan.rs`).
pub use crate::grid::block_center;
pub use crate::plan::District;
pub use crate::terrain::ruggedness;
pub use crate::terrain::{vnoise, SHORE};
use nalgebra::Vector3;
use std::collections::HashMap;

/// Index of the last north-south road (the beachfront drive).
pub const MAX_I: i32 = 5;
pub const BEACH0: f32 = 196.0;
pub const MAX_X: f32 = 288.0;
pub const LANE: f32 = 4.0;
pub(crate) const LOAD_R: i32 = 4;
/// The rings of cells round his own that `World::ensure` makes whatever its budget: out to 160 m
/// and more, further than the camera is ever behind him.
pub(crate) const NEAR_R: i32 = 2;
/// Height of the pavement above the carriageway.
pub const PAVE_Y: f32 = 0.1;

/// Where a junction is: a crossing of the lattice, or, on the road graph, node `i` of it.
pub fn node_pos(i: i32, _j: i32) -> (f32, f32) {
    let n = crate::roads::net();
    let nd = &n.nodes[(i.max(0) as usize).min(n.nodes.len() - 1)];
    (nd.x, nd.z)
}
pub fn nearest_node(x: f32, z: f32) -> (i32, i32) {
    (crate::roads::net().nearest_junction(x, z) as i32, 0)
}
/// Height of the land: the plan inside the heartland, the procedural hills outside it, and a
/// smooth mix of the two over the `plan::BLEND` metres inside the plan's edge.
pub fn terrain(x: f32, z: f32) -> f32 {
    crate::roads::ground::height(x, z)
}

/// Ground height at a point: terrain inland, the beach falling into the sea to the east.
pub fn ground_y(x: f32, z: f32) -> f32 {
    crate::roads::ground::height(x, z)
}

/// Height of what a vehicle runs on: the deck of the bridge it is on when it is on the upper
/// level (`upper`, see `level`); else, on a road, the carriageway as it is drawn there
/// (`town::wheel_top`: the tile lays it a skin over the ground, and where roads meet on a slope
/// the ground is let down as much as 0.6 m under it, `ground::Ground::sink`, so a vehicle stood
/// on the ground was sunk into the tarmac); else, and wherever the ground stands over the road,
/// the floor (`floor_y`: the ground, or the pier's deck).
pub fn road_y(x: f32, z: f32, upper: bool) -> f32 {
    if upper {
        if let Some(y) = crate::roads::ground::deck_y(x, z) {
            return y + crate::town::ROAD_SKIN;
        }
    }
    wheels_y(x, z)
}

/// `road_y` on the lower level. Kept for the last few thousand points asked: the map does not
/// change, and a vehicle left at the kerb or stood in the traffic asks for the same points every
/// frame, and one that moves for the same one several times in a frame.
fn wheels_y(x: f32, z: f32) -> f32 {
    const SLOTS: usize = 4096;
    thread_local! {
        static KEPT: std::cell::RefCell<Vec<(u32, u32, f32)>> = std::cell::RefCell::new(vec![(u32::MAX, u32::MAX, 0.0); SLOTS]);
    }
    let key = (x.to_bits(), z.to_bits());
    let slot = ((key.0.wrapping_mul(0x9e37_79b1) ^ key.1.wrapping_mul(0x85eb_ca6b)).wrapping_mul(0xc2b2_ae35) >> 20) as usize % SLOTS;
    if let Some(y) = KEPT.with(|k| Some(k.borrow()[slot]).filter(|k| (k.0, k.1) == key).map(|k| k.2)) {
        return y;
    }
    let floor = floor_y(x, z);
    let y = crate::town::wheel_top(x, z).map_or(floor, |top| top.max(floor));
    KEPT.with(|k| k.borrow_mut()[slot] = (key.0, key.1, y));
    y
}

/// The same surface's normal (for tilting vehicles).
pub fn road_normal(x: f32, z: f32, upper: bool) -> Vector3<f32> {
    normal_of(|x, z| road_y(x, z, upper), x, z)
}

/// What stands at ground level at a point stands on, in the simulation: the ground, or on the
/// pier the deck, which is closed all round (its railings stand from the sands up, and nothing
/// goes under it), so that inside it there is only the deck. The player, a vehicle, a ragdoll
/// and a body stand on it (`road_y`, `sim/moves.rs` `footing`, `ragdoll.rs`); the townspeople
/// are drawn on it by `surface_y`. (The levels of the spire's stair, one over another, are
/// `level_under`'s.)
pub fn floor_y(x: f32, z: f32) -> f32 {
    pier_deck(x, z).unwrap_or_else(|| ground_y(x, z))
}

/// On the pier's deck (not the sands or the sea under it: no wading, no soft sand).
pub fn on_pier(x: f32, z: f32) -> bool {
    pier_deck(x, z).is_some()
}

/// The highest of the levels built one over another at a point that is no higher than `reach`:
/// the treads of the spire's stair and its top (`town::places::spire`), for the player's
/// footing. None off them.
pub fn level_under(x: f32, z: f32, reach: f32) -> Option<f32> {
    crate::town::spire_level(x, z, reach)
}

/// How far east one may go on foot or in a vehicle at a point: the end of the pier on it, else
/// short of the sea (`MAX_X` less `margin`).
pub fn east_limit(x: f32, z: f32, margin: f32) -> f32 {
    if on_pier(x.min(PIER_END - 0.5), z) { PIER_END - 0.5 } else { MAX_X - margin }
}

/// The normal a vehicle at a point takes from a surface, sampled 1.5 m either way. Where the
/// two sides disagree by more than a slope can (a step: the harbour's edge, a wall's foot), the
/// vehicle stands on the nearer level, so it takes the slope of the side that stays near its
/// own height and is never stood on its nose over a drop it has not gone down.
fn normal_of(y: impl Fn(f32, f32) -> f32, x: f32, z: f32) -> Vector3<f32> {
    const E: f32 = 1.5;
    /// More change in slope than this over 1.5 m is a step, not a slope.
    const STEP: f32 = 0.5;
    let y0 = y(x, z);
    let slope = |lo: f32, hi: f32| {
        let (a, b) = (y0 - lo, hi - y0);
        if (a - b).abs() > STEP {
            if a.abs() < b.abs() { a / E } else { b / E }
        } else {
            (a + b) / (2.0 * E)
        }
    };
    let dx = slope(y(x - E, z), y(x + E, z));
    let dz = slope(y(x, z - E), y(x, z + E));
    Vector3::new(-dx, 1.0, -dz).normalize()
}

/// Which level a vehicle is on where a road crosses another on a bridge: on a deck it stays on
/// whichever it came in on (it comes onto the upper one from the embankment, at the deck's
/// height, and drives under it from the road below); anywhere else there is only the ground.
/// `was_y`: the height it was at a moment ago.
pub fn level(x: f32, z: f32, upper: bool, was_y: f32) -> bool {
    match crate::roads::ground::deck_y(x, z) {
        Some(deck) => upper || was_y > deck - 2.0,
        None => false,
    }
}

/// The deck of the pier at a point, if the plan has a pier there: a ramp up from the promenade,
/// then level out over the sands and the sea, wider at the landing by the shore and at the head
/// (`town::places::pier` builds it to these numbers).
pub fn pier_deck(x: f32, z: f32) -> Option<f32> {
    if !(BEACH0..=PIER_END).contains(&x) {
        return None;
    }
    let dz = (z - pier_z()?).abs();
    (dz < pier_half(x)).then(|| pier_y(x))
}

/// The pier's deck height `x` along it: up the ramp from the promenade, then level.
pub(crate) fn pier_y(x: f32) -> f32 {
    PAVE_Y + (PIER_Y - PAVE_Y) * ((x - BEACH0) / PIER_RAMP).clamp(0.0, 1.0)
}

/// Half the pier's width `x` along it: the neck, the landing by the shore, the head.
pub(crate) fn pier_half(x: f32) -> f32 {
    if x >= PIER_HEAD {
        PIER_HEAD_HALF
    } else if (PIER_LANDING.0..PIER_LANDING.1).contains(&x) {
        PIER_LANDING_HALF
    } else {
        PIER_HALF
    }
}
/// Where along the Front the pier stands: the z of "Skelby Pier" (a `pier` place in
/// `network.txt`).
pub fn pier_z() -> Option<f32> {
    static Z: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *Z.get_or_init(|| crate::roads::net().layout.places.iter().find(|p| p.kind == "pier").map(|p| p.z))
}
/// The seaward end of the pier, 122 m out from the promenade. (Its railings and seats are kept by
/// the tile of the sands, which `World`'s look-ups reach from the tile beyond it, not two.)
pub const PIER_END: f32 = 318.0;
/// Where the deck widens for the pavilion and the anglers.
pub const PIER_HEAD: f32 = 280.0;
/// Half the neck's width: a 9 m deck.
pub(crate) const PIER_HALF: f32 = 4.5;
/// Half the head's width.
pub(crate) const PIER_HEAD_HALF: f32 = 10.5;
/// The landing at the top of the ramp, over the sands, where the deck widens for the tea room.
pub(crate) const PIER_LANDING: (f32, f32) = (BEACH0 + PIER_RAMP + 2.0, BEACH0 + PIER_RAMP + 22.0);
pub(crate) const PIER_LANDING_HALF: f32 = 9.0;
/// The deck's height over the sea's datum (the sands are at 0, the sea at -0.5).
pub const PIER_Y: f32 = 3.2;
/// The ramp up from the promenade: 1 in 9.
pub(crate) const PIER_RAMP: f32 = 28.0;

/// Height of the walkable surface, where feet and what people push stand: on the roads (their
/// carriageways, pavements, kerbed verges, junctions' corners) the top the tile draws there
/// (`town::road_top`, which the road builders' own heights make); off them the sites of the named
/// places (`site_rise`); the promenade and the pier's deck as they were. Under a bridge's span,
/// or by a road that draws nothing of its own, the ground.
pub fn surface_y(x: f32, z: f32) -> f32 {
    use crate::roads::Surface;
    let (a, b) = front_range();
    if x >= 168.0 && z > a && z < b {
        if x >= 196.0 {
            return pier_deck(x, z).unwrap_or_else(|| ground_y(x, z));
        }
        return PAVE_Y;
    }
    let gy = ground_y(x, z);
    match crate::town::road_top(x, z) {
        // (a site's paving may run on over a corner's)
        (Surface::Off, top) => (gy + site_rise(x, z)).max(top.unwrap_or(f32::MIN)),
        (_, Some(top)) => top,
        (_, None) => gy,
    }
}

/// How far above the land people stand at a point off the roads on a named place's site: on
/// the highest raised level its builder lays there (`roads::sites::Site::raised`: the bus
/// station's concourse, a pub's bowling green), else on its paving (`PAVE_Y`) if it is paved;
/// 0 off every site.
fn site_rise(x: f32, z: f32) -> f32 {
    let mut rise = 0.0f32;
    for p in crate::roads::net().layout.places.iter().filter(|p| p.half > 0.0) {
        let (dx, dz) = (x - p.x, z - p.z);
        // in the site's frame (`roads::spots::local`): x along its front, z into it
        let (lx, lz) = (dz * p.face[0] - dx * p.face[1], -(dx * p.face[0] + dz * p.face[1]));
        if lx.abs() >= p.half || lz.abs() >= p.half {
            continue;
        }
        let site = crate::roads::sites::site(&p.kind);
        if !site.unpaved {
            rise = rise.max(PAVE_Y);
        }
        for r in site.raised {
            let (x0, z0, x1, z1) = r.rect;
            if lx > x0 && lx < x1 && lz > z0 && lz < z1 {
                rise = rise.max(r.y);
            }
        }
    }
    rise
}

/// On the square of a named place's paved site. `town::graph::site_paving` paves all of it, or
/// where a street still crosses it only its part off the roads; the whole square is asked here
/// all the same, so that no kerb car stands by such a site (`sim/parking.rs`): the road's edge
/// beside one is not kerbed, and its verge can stand above the carriageway (Chapel Street by The
/// Wagon and Horses, 8 cm).
pub fn on_paved_site(x: f32, z: f32) -> bool {
    crate::roads::net().layout.places.iter().any(|p| {
        let (dx, dz) = (x - p.x, z - p.z);
        p.half > 0.0 && !crate::roads::sites::site(&p.kind).unpaved && (dx * p.face[0] + dz * p.face[1]).abs() < p.half && (dz * p.face[0] - dx * p.face[1]).abs() < p.half
    })
}

/// The z range in which the old promenade, sands and pier are built along the Front: the least
/// and greatest z of its districts.
pub(crate) fn front_range() -> (f32, f32) {
    use crate::roads::layout::Pattern;
    static R: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new();
    *R.get_or_init(|| crate::roads::net().layout.districts.iter().filter(|d| d.pattern == Pattern::Front).fold((f32::MAX, f32::MIN), |r, d| (r.0.min(d.bb.1), r.1.max(d.bb.3))))
}


/// The junctions traffic can reach from one: up to four, fewer where the plan has closed a
/// road or left it a track or a path (a T-junction, a bend, a dead end, or nothing at all).
pub fn neighbors(i: i32, _j: i32) -> ([(i32, i32); 4], usize) {
    crate::roads::net().drive_neighbors(i)
}

/// The junctions ordinary traffic may go on to from one: `neighbors` less the dead ends (it was
/// all of them: traffic turned into the stub of Chapel Street, which ends without a turning
/// head, and turned round and round at its end into whatever came in after it, P24). All of
/// them where every way on is a dead end.
pub fn through_neighbors(i: i32, j: i32) -> ([(i32, i32); 4], usize) {
    let (nb, n) = neighbors(i, j);
    let mut out = [(i, j); 4];
    let mut m = 0;
    for k in &nb[..n] {
        if *k != (i, j) && !dead_end(k.0, i) {
            out[m] = *k;
            m += 1;
        }
    }
    if m == 0 { (nb, n) } else { (out, m) }
}

/// Is junction `k` a dead end to traffic coming from junction `from`: is the way back the only
/// way on from it?
pub fn dead_end(k: i32, from: i32) -> bool {
    let (nb, n) = neighbors(k, 0);
    nb[..n].iter().all(|q| q.0 == from || q.0 == k)
}

/// The name of the street a point is on or beside: the nearest road line's segment, if it
/// exists and the plan names it.
pub fn street_at(x: f32, z: f32) -> Option<&'static str> {
    let n = crate::roads::net();
    n.nearest_where(x, z, 26.0, |_, e| e.name != 0).map(|h| n.name(h.edge))
}




/// The district of a block: what the plan says inside the heartland; outside it districts are
/// 4x4 blocks chosen by hash, the column next to the sea is always the seafront, and the first
/// few blocks beyond the plan's edge are open country so that the designed fields run out into
/// procedural ones.
///
/// The variant names are historical: `Downtown` is a tower-block estate, `Midtown` the town centre,
/// `Suburb` a council estate of semis and `OldTown` the Victorian terraces.
pub fn district(ci: i32, cj: i32) -> District {
    use crate::roads::layout::{Land, Pattern};
    let n = crate::roads::net();
    let (cx, cz) = block_center(ci, cj);
    match n.layout.land([cx, cz]) {
        Land::Sea => District::Beach,
        Land::District(d) => match n.layout.districts[d as usize].pattern {
            Pattern::Terraces => District::OldTown,
            Pattern::Centre => District::Midtown,
            Pattern::Works => District::Industrial,
            Pattern::Towers => District::Downtown,
            Pattern::Front => District::Beach,
            _ => District::Suburb,
        },
        Land::Area(a) => match n.layout.areas[a as usize].kind.as_str() {
            "pasture" | "fair" | "wood" | "paddock" | "pitch" => District::Country,
            "docks" | "quay" | "prison" | "carpark" | "newbuild" => District::Industrial,
            _ => District::Suburb,
        },
        Land::Country => District::Country,
    }
}

/// The name of the plan's district or named area a tile's middle is in, if any.
fn layout_name(ci: i32, cj: i32) -> Option<String> {
    use crate::roads::layout::Land;
    let n = crate::roads::net();
    let (cx, cz) = block_center(ci, cj);
    match n.layout.land([cx, cz]) {
        Land::District(d) => Some(n.layout.districts[d as usize].name.clone()),
        Land::Area(a) if !n.layout.areas[a as usize].name.is_empty() => Some(n.layout.areas[a as usize].name.clone()),
        _ => None,
    }
}

/// The name shown for where the player is: the plan's named area inside the heartland, an
/// invented one outside it.
pub fn district_name(ci: i32, cj: i32) -> String {
    if let Some(n) = layout_name(ci, cj) {
        return n;
    }
    if let Some(n) = plan().area_name(ci, cj) {
        return n.to_string();
    }
    const A: [&str; 16] = ["Thorn", "Ash", "Brack", "Whin", "Marsh", "Lang", "Elder", "Coble", "Kelp", "Slag", "Iron", "Raby", "Harrow", "Stain", "Grange", "Wolvi"];
    const B: [&str; 4] = ["by", "ton", "thorpe", "wick"];
    let (ri, rj) = (ci.div_euclid(4), cj.div_euclid(4));
    let suffix: &[&str] = match district(ci, cj) {
        District::Beach => &["Sands", "Front"],
        District::Country => &["Moor", "Fields", "Carrs", "Bank", "Woods", "Dale"],
        _ => &["Estate", "Garth", "Rise"],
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
    let (cx, cz) = block_center(ci, cj);
    if cx - 40.0 > crate::roads::net().layout.shore(cz) + 30.0 {
        CellKind::Sea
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
    /// STORY HOOK: things a scene's lines are about, built in code (`models::brazier_parts` ...):
    /// an allotment brazier with the kettle on, a water butt, a patrin (a trail-sign of sticks),
    /// a camp fire.
    Brazier,
    Butt,
    Patrin,
    Campfire,
    /// STORY HOOK: an iron tether stake with a length of rope still knotted to its ring, the end
    /// cut clean (assets/props.py `tether`): the rope lies along the prop's facing, and a man
    /// examining it takes its end up in his hand (`core/src/act.rs`).
    Tether,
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
            PropKind::Brazier => (0.3, 0.9),
            PropKind::Butt => (0.34, 1.07),
            PropKind::Patrin => (0.1, 0.95),
            PropKind::Campfire => (0.5, 0.3),
            PropKind::Tether => (0.05, 0.35),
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
    /// The coat (`coats`: 0 piebald, 1 bay, 2 skewbald, 3 grey, ...).
    pub coat: u8,
    /// The white laid over it (`coats::Marks::NONE`: the coat's own).
    pub marks: crate::coats::Marks,
    /// Size against the standard 14.2 hand cob.
    pub scale: f32,
    /// How far it wanders from its spot, metres; 0 = tethered.
    pub roam: f32,
    /// The player's own cob, on the green by the wagon.
    pub home: bool,
    /// Maureen's mare, on the green by the wagon (the story's `mare`).
    pub mare: bool,
}

/// A sheep that lives in a cell, one of a little flock grazing a pasture or the moor (the
/// simulation gives it life, see animals.rs; `town::graph::flock` puts it down).
#[derive(Clone, Copy, Debug)]
pub struct SheepSpot {
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    /// 0 a Mule, 1 a Swaledale (horned), 2 a muddy fleece, 3 a lamb (`tex::SHEEP_COATS`).
    pub coat: u8,
    /// Size against a grown ewe.
    pub scale: f32,
    /// The field it grazes (`town::graph` fields), which it never leaves; on the moor, any moor
    /// (there are no walls between the moor's fields).
    pub field: (i32, i32),
    pub moor: bool,
}

/// Where the three men stand at a coursing field, as (metres right of the slip, metres behind
/// it) looking up the field. The first holds the dog.
pub const COURSE_MEN: [(f32, f32); 3] = [(0.75, 0.35), (-1.7, 1.3), (2.3, 1.6)];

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
    /// Sheep grazing in this cell.
    pub sheep: Vec<SheepSpot>,
    pub coursing: Vec<CourseSpot>,
    pub props: Vec<PropSpawn>,
    pub colliders: Vec<Collider>,
    pub parked: Vec<(f32, f32, f32)>,
    pub pickups: Vec<(f32, f32)>,
    pub kind: CellKind,
    /// Solid things that stand at an angle (the houses along a curving street).
    pub obbs: Vec<Obb>,
    /// What the follow camera keeps out of though nobody bumps into it, each with the height of
    /// its underside: a fingerpost's arms, up over the heads of whoever walks under them
    /// (`sim/camera.rs`, `World::cast_sphere`).
    pub screens: Vec<(Obb, f32)>,
    /// How far, in metres, its solid things reach beyond its own square: a collider belongs to
    /// the cell its middle is in (`town/graph.rs`, `keep_own`), so a long yard wall or a house
    /// may stand over the edge, and a search from the neighbour must still find it (`near`).
    pub spill: f32,
}

impl Cell {
    /// Works out `spill` for the cell (`ci`, `cj`) from what it holds.
    pub fn measure_spill(&mut self, ci: i32, cj: i32) {
        let (x0, z0) = (road_x(ci), road_z(cj));
        let (x1, z1) = (x0 + CELL, z0 + CELL);
        let over = |a: f32, b: f32, c: f32, d: f32| (x0 - a).max(c - x1).max(z0 - b).max(d - z1).max(0.0);
        let mut s = 0.0f32;
        for c in &self.colliders {
            s = s.max(over(c.min_x, c.min_z, c.max_x, c.max_z));
        }
        for o in self.obbs.iter().chain(self.screens.iter().map(|s| &s.0)) {
            let r = o.reach();
            s = s.max(over(o.cx - r, o.cz - r, o.cx + r, o.cz + r));
        }
        self.spill = s;
    }
}

/// What builds a tile (`ensure`): its solid things and spots, and its geometry. The town's
/// builder (`town::gen_cell`) in the game, handed in by whoever makes the world (`Sim::new`), so
/// that the world does not reach up into the town.
pub type TileSource = fn(i32, i32) -> (Cell, Parts);

pub struct World {
    pub cells: HashMap<(i32, i32), Cell>,
    /// Geometry of freshly generated cells, waiting for the renderer.
    pub new_geo: Vec<((i32, i32), Parts)>,
    /// Cells generated since last drained (sim spawns parked cars / pickups).
    pub fresh: Vec<(i32, i32)>,
    /// Cells dropped since last drained.
    pub dropped: Vec<(i32, i32)>,
    /// What builds the tiles `ensure` makes.
    source: TileSource,
}

/// A world with no tile source: its tiles are the ones put in its `cells` by hand (the tests');
/// asking it to make one is a mistake.
impl Default for World {
    fn default() -> Self {
        fn none(ci: i32, cj: i32) -> (Cell, Parts) {
            panic!("a World::default() was asked to make tile {ci},{cj}: make it with World::new and a tile source");
        }
        World::new(none)
    }
}

impl World {
    /// An empty world whose tiles `source` builds.
    pub fn new(source: TileSource) -> Self {
        World { cells: HashMap::new(), new_geo: vec![], fresh: vec![], dropped: vec![], source }
    }

    /// Makes sure every cell around the point exists, nearest first; drops far ones. `budget`
    /// limits new cells per call (`ensure_toward`).
    pub fn ensure(&mut self, x: f32, z: f32, budget: usize) {
        self.ensure_toward(x, z, (0.0, 0.0), budget);
    }

    /// `ensure`, and of the missing cells one ring out from his own, those furthest ahead along
    /// `dir` (any length; none: the ring in its usual order) first. `budget` counts cells, never
    /// time, so that what is made when does not depend on the machine; the cells within `NEAR_R`
    /// rings of his own are made whatever the budget, so that however far behind the rest are
    /// there is never a hole under him or the camera.
    pub fn ensure_toward(&mut self, x: f32, z: f32, dir: (f32, f32), budget: usize) {
        let (ci, cj) = cell_of(x, z);
        let mut made = 0;
        // nearest first
        'rings: for r in 0..=LOAD_R {
            let mut ring: Vec<(i32, i32)> = vec![];
            for di in -r..=r {
                for dj in -r..=r {
                    if di.abs().max(dj.abs()) == r && !self.cells.contains_key(&(ci + di, cj + dj)) {
                        ring.push((ci + di, cj + dj));
                    }
                }
            }
            // ahead first: by how far the cell's middle is along `dir` from him (a stable sort,
            // so with no heading, or abreast, the usual order)
            let along = |k: &(i32, i32)| (road_x(k.0) + CELL * 0.5 - x) * dir.0 + (road_z(k.1) + CELL * 0.5 - z) * dir.1;
            ring.sort_by(|a, b| along(b).partial_cmp(&along(a)).unwrap_or(std::cmp::Ordering::Equal));
            for k in ring {
                if made >= budget && r > NEAR_R {
                    break 'rings;
                }
                crate::roads::ground::cache(k.0, k.1);
                let (cell, parts) = (self.source)(k.0, k.1);
                self.cells.insert(k, cell);
                // (made again before the renderer heard it had gone: it is not gone)
                self.dropped.retain(|d| *d != k);
                self.new_geo.push((k, parts));
                self.fresh.push(k);
                made += 1;
            }
        }
        let far: Vec<(i32, i32)> = self.cells.keys().filter(|k| (k.0 - ci).abs() > LOAD_R + 1 || (k.1 - cj).abs() > LOAD_R + 1).copied().collect();
        for k in far {
            self.cells.remove(&k);
            // (gone before the renderer drew it: nothing for it to draw. A cell made, dropped
            // and made again in one frame, as a cut scene jumping across town and back can,
            // would otherwise be drawn and then taken away, and stay missing.)
            self.new_geo.retain(|g| g.0 != k);
            self.fresh.retain(|f| *f != k);
            self.dropped.push(k);
            crate::roads::ground::uncache(k.0, k.1);
        }
    }

    /// The cells whose solid things may reach the rectangle: those it lies in (and within a
    /// metre of), and the neighbours round them whose things spill over their edge as far as it.
    fn near_cells<'a>(&'a self, x0: f32, z0: f32, x1: f32, z1: f32) -> impl Iterator<Item = &'a Cell> + 'a {
        let (lx, lz, hx, hz) = (x0.min(x1) - 1.0, z0.min(z1) - 1.0, x0.max(x1) + 1.0, z0.max(z1) + 1.0);
        let a = cell_of(lx, lz);
        let b = cell_of(hx, hz);
        ((a.0 - 1)..=(b.0 + 1)).flat_map(move |i| ((a.1 - 1)..=(b.1 + 1)).map(move |j| (i, j))).filter_map(move |k| {
            let c = self.cells.get(&k)?;
            let inner = k.0 >= a.0 && k.0 <= b.0 && k.1 >= a.1 && k.1 <= b.1;
            let (cx0, cz0) = (road_x(k.0) - c.spill, road_z(k.1) - c.spill);
            let (cx1, cz1) = (road_x(k.0) + CELL + c.spill, road_z(k.1) + CELL + c.spill);
            (inner || (c.spill > 0.0 && hx >= cx0 && lx <= cx1 && hz >= cz0 && lz <= cz1)).then_some(c)
        })
    }

    fn near<'a>(&'a self, x0: f32, z0: f32, x1: f32, z1: f32) -> impl Iterator<Item = &'a Collider> + 'a {
        self.near_cells(x0, z0, x1, z1).flat_map(|c| c.colliders.iter())
    }

    fn near_obbs<'a>(&'a self, x0: f32, z0: f32, x1: f32, z1: f32) -> impl Iterator<Item = &'a Obb> + 'a {
        self.near_cells(x0, z0, x1, z1).flat_map(|c| c.obbs.iter())
    }

    /// Pushes circle out of static geometry. Returns the last contact normal.
    pub fn collide_circle(&self, x: &mut f32, z: &mut f32, r: f32) -> Option<(f32, f32)> {
        self.collide_circle_at(x, z, r, f32::NEG_INFINITY)
    }

    /// MOVES HOOK (`sim/moves.rs`): `collide_circle` for something whose feet are at height
    /// `feet`: a box whose top is at or below them is under him, not in his way. (A box whose top
    /// is not above the ground under it always stops him, as before.)
    pub fn collide_circle_at(&self, x: &mut f32, z: &mut f32, r: f32, feet: f32) -> Option<(f32, f32)> {
        let mut hit = self.collide_circle_boxes(x, z, r, feet);
        // the spire on the Front: solid from the promenade but at the foot of its stair, and on
        // the stair kept between its core and its balustrade (`town::places::spire`)
        if let Some(n) = crate::town::spire_keep(x, z, r, feet) {
            hit = Some(n);
        }
        let (sx, sz) = (*x, *z);
        for o in self.near_obbs(sx - r, sz - r, sx + r, sz + r) {
            if (*x - o.cx).abs() > o.reach() + r || (*z - o.cz).abs() > o.reach() + r {
                continue;
            }
            if o.h <= feet && o.h > ground_y(o.cx, o.cz) + 0.1 {
                continue;
            }
            // a box whose top is under the ground he stands on (the filled bays at a viaduct's
            // ends, under its deck) is no wall to him up there: it threw him off over the parapet
            if o.h <= feet && o.h < ground_y(*x, *z) - 0.1 {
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

    fn collide_circle_boxes(&self, x: &mut f32, z: &mut f32, r: f32, feet: f32) -> Option<(f32, f32)> {
        let mut hit = None;
        let (sx, sz) = (*x, *z);
        for c in self.near(sx - r, sz - r, sx + r, sz + r) {
            if *x < c.min_x - r || *x > c.max_x + r || *z < c.min_z - r || *z > c.max_z + r {
                continue;
            }
            if c.h <= feet && c.h > ground_y((c.min_x + c.max_x) * 0.5, (c.min_z + c.max_z) * 0.5) + 0.1 {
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

    /// MOVES HOOK (`sim/moves.rs`): the highest top of a solid box within `r` of a point that is
    /// no higher than `reach` and stands above the ground (a wall, a shed, a flat roof), if any.
    pub fn top_under(&self, x: f32, z: f32, r: f32, reach: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        for c in self.near(x - r, z - r, x + r, z + r) {
            if x > c.min_x - r && x < c.max_x + r && z > c.min_z - r && z < c.max_z + r && c.h <= reach && best.map_or(true, |b| c.h > b) && c.h > ground_y((c.min_x + c.max_x) * 0.5, (c.min_z + c.max_z) * 0.5) + 0.1 {
                best = Some(c.h);
            }
        }
        for o in self.near_obbs(x - r, z - r, x + r, z + r) {
            let (lx, lz) = o.local(x, z);
            if lx.abs() < o.hx + r && lz.abs() < o.hz + r && o.h <= reach && best.map_or(true, |b| o.h > b) && o.h > ground_y(o.cx, o.cz) + 0.1 {
                best = Some(o.h);
            }
        }
        best
    }

    /// Is the point (a person's middle) inside a solid box that stands on the ground, by more
    /// than `margin`? (Walls, sheds, houses: what nobody should ever be found standing in.)
    pub fn inside_solid(&self, x: f32, z: f32, margin: f32) -> bool {
        for c in self.near(x, z, x, z) {
            if x > c.min_x + margin && x < c.max_x - margin && z > c.min_z + margin && z < c.max_z - margin && c.h > ground_y(x, z) + 0.3 {
                return true;
            }
        }
        for o in self.near_obbs(x, z, x, z) {
            let (lx, lz) = o.local(x, z);
            if lx.abs() < o.hx - margin && lz.abs() < o.hz - margin && o.h > ground_y(x, z) + 0.3 {
                return true;
            }
        }
        false
    }

    /// The solid boxes `inside_solid` finds the point in, described (for a test's message).
    #[cfg(any(test, feature = "testkit"))]
    pub fn solids_at(&self, x: f32, z: f32) -> Vec<String> {
        self.solids_near(x, z, 0.0)
    }

    /// The solid boxes within `r` of the point, described (for a test's message).
    #[cfg(any(test, feature = "testkit"))]
    pub fn solids_near(&self, x: f32, z: f32, r: f32) -> Vec<String> {
        let mut v = vec![];
        for c in self.near(x - r, z - r, x + r, z + r) {
            if x > c.min_x - r && x < c.max_x + r && z > c.min_z - r && z < c.max_z + r && c.h > ground_y(x, z) + 0.3 {
                v.push(format!("box x {:.2}..{:.2} z {:.2}..{:.2} top {:.2}", c.min_x, c.max_x, c.min_z, c.max_z, c.h - ground_y(x, z)));
            }
        }
        for o in self.near_obbs(x - r, z - r, x + r, z + r) {
            let (lx, lz) = o.local(x, z);
            if lx.abs() < o.hx + r && lz.abs() < o.hz + r && o.h > ground_y(x, z) + 0.3 {
                v.push(format!("obb at {:.2}, {:.2} half {:.2} x {:.2} axis {:.2},{:.2} top {:.2} (point at {lx:.2}, {lz:.2} in it)", o.cx, o.cz, o.hx, o.hz, o.ax, o.az, o.h - ground_y(x, z)));
            }
        }
        v
    }

    /// Would a circle of radius `r` at the point touch a solid box standing on the ground? (A
    /// walker's feeler: `sim/people.rs`, `Sim::steer_clear`.)
    pub fn blocked(&self, x: f32, z: f32, r: f32) -> bool {
        if crate::town::spire_keep(&mut x.clone(), &mut z.clone(), r, f32::NEG_INFINITY).is_some() {
            return true;
        }
        for c in self.near(x - r, z - r, x + r, z + r) {
            let (qx, qz) = (x.clamp(c.min_x, c.max_x), z.clamp(c.min_z, c.max_z));
            if (x - qx).hypot(z - qz) < r && c.h > ground_y(qx, qz) + 0.3 {
                return true;
            }
        }
        for o in self.near_obbs(x - r, z - r, x + r, z + r) {
            if (x - o.cx).abs() > o.reach() + r || (z - o.cz).abs() > o.reach() + r {
                continue;
            }
            let (lx, lz) = o.local(x, z);
            let (qx, qz) = (lx.clamp(-o.hx, o.hx), lz.clamp(-o.hz, o.hz));
            if (lx - qx).hypot(lz - qz) < r && o.h > ground_y(o.cx, o.cz) + 0.3 {
                return true;
            }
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

    /// Is a point within `r` of anything solid, or of what the camera keeps out of (as
    /// `cast_sphere` sees them)?
    pub fn solid_at(&self, p: Vector3<f32>, r: f32) -> bool {
        let inside = |lx: f32, lz: f32, hx: f32, hz: f32, lo: f32, hi: f32| lx.abs() < hx + r && lz.abs() < hz + r && p.y > lo - r && p.y < hi + r;
        let (x0, z0, x1, z1) = (p.x - r, p.z - r, p.x + r, p.z + r);
        self.near_obbs(x0, z0, x1, z1).any(|b| {
            let (lx, lz) = b.local(p.x, p.z);
            inside(lx, lz, b.hx, b.hz, -1000.0, b.h)
        }) || self.near_cells(x0, z0, x1, z1).any(|c| {
            c.screens.iter().any(|(b, lo)| {
                let (lx, lz) = b.local(p.x, p.z);
                inside(lx, lz, b.hx, b.hz, *lo, b.h)
            })
        }) || self.near(x0, z0, x1, z1).any(|c| inside(p.x - (c.min_x + c.max_x) * 0.5, p.z - (c.min_z + c.max_z) * 0.5, (c.max_x - c.min_x) * 0.5, (c.max_z - c.min_z) * 0.5, -1000.0, c.h))
    }

    /// A ball of radius `r` sent from `o` along unit `d`: how far it goes, up to `max_t`, before
    /// it touches a building, a wall, a post, a lamp, a sign or anything else solid, or what the
    /// camera keeps out of (`Cell::screens`). The follow camera's (`sim/camera.rs`): a ray alone
    /// slipped past a fingerpost's post or a lamp column by a hand's breadth and left the camera
    /// in it. Each box is grown by `r` (a box with square corners, near enough for a camera);
    /// one the ball starts in, but not the box itself (he stands against a wall), is the box
    /// alone, so that it may leave it.
    pub fn cast_sphere(&self, o: Vector3<f32>, d: Vector3<f32>, max_t: f32, r: f32) -> Option<f32> {
        // entry along the ray into the slab box (local o, d per axis), if it is entered before `best`
        fn slabs(axes: [(f32, f32, f32, f32); 3], best: f32) -> Option<f32> {
            let (mut t0, mut t1) = (f32::NEG_INFINITY, best);
            for (o, d, mn, mx) in axes {
                if d.abs() < 1e-7 {
                    if o < mn || o > mx {
                        return None;
                    }
                } else {
                    let (mut a, mut c) = ((mn - o) / d, (mx - o) / d);
                    if a > c {
                        std::mem::swap(&mut a, &mut c);
                    }
                    t0 = t0.max(a);
                    t1 = t1.min(c);
                    if t0 > t1 || t1 < 0.0 {
                        return None;
                    }
                }
            }
            Some(t0)
        }
        // a box about the ray's own frame: (o, d) on each axis, its half sizes, its top and underside
        let hit = |axes: [(f32, f32); 3], (hx, hz): (f32, f32), (lo, hi): (f32, f32), best: f32| -> Option<f32> {
            let grown = [(axes[0].0, axes[0].1, -hx - r, hx + r), (axes[1].0, axes[1].1, lo - r, hi + r), (axes[2].0, axes[2].1, -hz - r, hz + r)];
            match slabs(grown, best)? {
                t if t >= 0.0 => Some(t),
                // (starting in the grown box: the box itself, if it is ahead)
                _ => slabs([(axes[0].0, axes[0].1, -hx, hx), (axes[1].0, axes[1].1, lo, hi), (axes[2].0, axes[2].1, -hz, hz)], best).map(|t| t.max(0.0)).filter(|t| *t > 0.0),
            }
        };
        let mut best = max_t;
        let mut found = false;
        let e = o + d * max_t;
        let (x0, z0, x1, z1) = (o.x.min(e.x) - r, o.z.min(e.z) - r, o.x.max(e.x) + r, o.z.max(e.z) + r);
        let mut obb = |b: &Obb, lo: f32, best: &mut f32| {
            let (lp, ld) = (b.local(o.x, o.z), (d.x * b.ax + d.z * b.az, -d.x * b.az + d.z * b.ax));
            if let Some(t) = hit([(lp.0, ld.0), (o.y, d.y), (lp.1, ld.1)], (b.hx, b.hz), (lo, b.h), *best) {
                *best = t;
                found = true;
            }
        };
        for b in self.near_obbs(x0, z0, x1, z1) {
            obb(b, -1000.0, &mut best);
        }
        for c in self.near_cells(x0, z0, x1, z1) {
            for (b, lo) in &c.screens {
                obb(b, *lo, &mut best);
            }
        }
        for c in self.near(x0, z0, x1, z1) {
            let (cx, cz) = ((c.min_x + c.max_x) * 0.5, (c.min_z + c.max_z) * 0.5);
            if let Some(t) = hit([(o.x - cx, d.x), (o.y, d.y), (o.z - cz, d.z)], ((c.max_x - c.min_x) * 0.5, (c.max_z - c.min_z) * 0.5), (-1000.0, c.h), best) {
                best = t;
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
    use crate::roads::{self, Class};

    #[test]
    fn every_street_has_a_name_that_can_be_written() {
        // every road in the town that carries traffic has a name, and the names read like names
        // and can be lettered on a sign
        let n = roads::net();
        let mut count = 0;
        for (e, ed) in n.edges.iter().enumerate() {
            let mid = ed.at(ed.len * 0.5).0;
            if !ed.class.traffic() || ed.oneway || n.layout.district_at(mid).is_none() {
                continue;
            }
            count += 1;
            let name = n.name(e as u32);
            assert!(!name.is_empty(), "the {} at {:.0}, {:.0} has no name", ed.class.key(), mid[0], mid[1]);
            assert!(name.len() >= 4 && name.chars().next().unwrap().is_uppercase(), "{name:?}");
            assert!(name.to_uppercase().chars().all(|c| crate::signfont::has(c) || c == ' '), "{name:?} cannot be written on a sign");
        }
        assert!(count > 300, "{count} named stretches in town");
        // the names the rest of the game shows: the HUD's street, and the ones the docs promise
        assert_eq!(street_at(-600.0, -562.0), Some("High Street"));
        for want in ["Langrigg Road", "Coast Road", "Beck Lane", "Garth Road", "High Street", "Staithe Bank", "Moor Road", "Skelby Bypass"] {
            assert!(!n.named_edges(want).is_empty(), "there is no {want}");
        }
    }

    #[test]
    fn landmarks_stand_clear_of_the_roads() {
        // nothing solid a named place builds stands in a carriageway
        let n = roads::net();
        for p in n.layout.places.iter().filter(|p| p.half > 0.0) {
            let (ci, cj) = cell_of(p.x, p.z);
            let (cell, _) = crate::town::gen_cell(ci, cj);
            for c in cell.colliders.iter().filter(|c| ((c.min_x + c.max_x) / 2.0 - p.x).abs() < p.half && ((c.min_z + c.max_z) / 2.0 - p.z).abs() < p.half) {
                for q in [[c.min_x, c.min_z], [c.max_x, c.min_z], [c.max_x, c.max_z], [c.min_x, c.max_z]] {
                    if let Some(h) = n.nearest(q[0], q[1], 20.0) {
                        let ed = &n.edges[h.edge as usize];
                        assert!(h.d > ed.class.half() - 0.2 || !ed.class.traffic(), "{}: something solid at {:.1}, {:.1} is in {}", p.name, q[0], q[1], n.name(h.edge));
                    }
                }
            }
        }
    }

    #[test]
    fn town_streets_are_gentle_and_the_front_is_flat() {
        let n = roads::net();
        let g = roads::ground::ground();
        assert!(ground_y(n.layout.shore(37.0) - 70.0, 37.0).abs() < 1.0, "the front is not at sea level");
        let mut worst = (0.0f32, 0u32);
        for (e, ed) in n.edges.iter().enumerate() {
            if !matches!(ed.class, Class::Main | Class::Street | Class::Estate | Class::Terrace) || ed.len < 20.0 {
                continue;
            }
            let mut s = 0.0;
            while s + 10.0 < ed.len {
                let slope = (g.profile(n, e as u32, s + 10.0) - g.profile(n, e as u32, s)).abs() / 10.0;
                if slope > worst.0 {
                    worst = (slope, e as u32);
                }
                s += 5.0;
            }
        }
        assert!(worst.0 < 0.16, "{} is steeper than 16%: {:.3}", n.name(worst.1), worst.0);
    }
}