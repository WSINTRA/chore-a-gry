//! The docks on Skel Beck staithe and Mallone's warehouse: the plan of the place as data, with
//! no drawing in it. `town/docks.rs` builds what is drawn and solid from this; `stealth.rs`
//! walks its guards along its paths, asks it how much light falls where, and opens and shuts its
//! doors; the camera asks it whether there is a roof overhead (`ceiling`); a client asks it how
//! far indoors the camera is (`indoor`, through `gfx::Scene::indoor`) to dim the sky's light.
//!
//! Everything is written in the warehouse's own frame, metres from the middle of its floor, x
//! east (towards the sea) and z south (towards the quay), square to the map. The frame stands
//! where `core/map/network.txt` puts `place docks "Mallone's Warehouse"`. The whole building and
//! its yards stay inside one 80 m tile of the town (a test checks it), so everything solid it
//! has belongs to the tile it is drawn in.
//!
//! The building: a steel-framed shed of the sixties, brick to the cills and sheeted above,
//! 44 by 26 m, eaves at 8 m and a shallow pitched roof with roof-lights. Inside: the main floor
//! with three runs of pallet racking and the product on pallets; at the east end a block-built
//! store room (where they hold Ladjo) and the office, with the back between them and a side
//! door to the east yard (the dogs' kennel); two roller-shutter bays on the quay side, a door on
//! the west side to the staithe road and a fire door to the north yard.
use crate::math::smooth;

/// A rectangle in the warehouse frame: (x0, z0, x1, z1), x0 < x1, z0 < z1.
pub type Rect = (f32, f32, f32, f32);

/// The shell: half its length (x) and width (z), the eaves and the ridge.
pub const HALF_X: f32 = 22.0;
pub(crate) const HALF_Z: f32 = 13.0;
pub(crate) const EAVES: f32 = 8.0;
pub(crate) const RIDGE: f32 = 10.0;
/// What the camera is kept under on the main floor (under the roof's purlins).
pub(crate) const MAIN_CEIL: f32 = 7.6;
/// The block-built rooms at the east end: their walls and flat ceilings.
pub const ROOM_H: f32 = 3.2;
/// The x of the partition that closes off the east end's rooms.
pub const EAST_X: f32 = 12.0;

/// Openings in the outside walls: (which wall: 0 north, 1 south, 2 west, 3 east; from, to along
/// the wall (x for north and south, z for west and east); height).
pub const OPENINGS: [(u8, f32, f32, f32); 5] = [
    // the two loading bays on the quay, shutters rolled up
    (1, -16.0, -11.0, 5.0),
    (1, -6.0, -1.0, 5.0),
    // the door to the staithe road
    (2, 8.0, 9.4, 2.2),
    // the side door to the east yard
    (3, -1.0, 0.4, 2.2),
    // the fire door to the north yard
    (0, -16.0, -14.6, 2.2),
];

/// The store room and the office, and the door into each from the main floor (on the partition
/// at `EAST_X`: from, to along z).
pub const STORE: Rect = (EAST_X, -HALF_Z, HALF_X, -4.0);
pub(crate) const STORE_DOOR: (f32, f32) = (-8.6, -7.2);
pub(crate) const OFFICE: Rect = (EAST_X, 4.0, HALF_X, HALF_Z);
pub(crate) const OFFICE_DOOR: (f32, f32) = (6.0, 7.4);

/// Runs of pallet racking: (x0, z0, x1, z1), 5 m high, with a cross aisle at x -6..-4.
pub const RACK_H: f32 = 5.0;
pub(crate) const RACKS: [Rect; 6] = [(-19.0, -9.6, -6.0, -8.4), (-4.0, -9.6, 8.0, -8.4), (-19.0, -3.6, -6.0, -2.4), (-4.0, -3.6, 8.0, -2.4), (-19.0, 2.4, -6.0, 3.6), (-4.0, 2.4, 8.0, 3.6)];

/// Pallets of product stood on the floor: low cover (a man crouched behind one is hidden from
/// one standing on the other side). (x, z, half x, half z, height)
pub const PALLETS: [(f32, f32, f32, f32, f32); 11] = [
    (-17.5, 6.4, 0.6, 0.5, 1.3),
    (-16.2, 6.4, 0.6, 0.5, 1.3),
    (-9.5, 6.6, 0.6, 0.5, 1.1),
    (2.0, 9.6, 0.6, 0.5, 1.4),
    (5.8, 6.8, 0.6, 0.5, 1.2),
    (-14.0, 1.6, 0.6, 0.5, 1.3),
    (3.0, -1.6, 0.6, 0.5, 1.2),
    (-10.0, -12.2, 0.6, 0.5, 1.3),
    (4.5, -12.2, 0.6, 0.5, 1.2),
    // in the store room: the product they put him in with
    (20.4, -11.4, 0.6, 0.5, 1.4),
    (20.4, -6.2, 0.6, 0.5, 1.2),
];

/// Strip lights hung under the roof: a line from (x0, z) to (x1, z) at a height, and whether the
/// fuse in the office puts it out (the office's own lamp does not go off with the others).
pub const STRIPS: [(f32, f32, f32, f32, bool); 4] = [
    // over the middle aisle of the racking and over the loading bays; the north and the south
    // aisles have no lights of their own (the dark ones)
    (-18.0, 8.0, -6.0, 7.1, true),
    (-2.0, 8.0, 10.0, 7.1, true),
    (-16.0, -6.0, 6.0, 7.1, true),
    (15.0, 8.6, 19.0, 2.9, false),
];

/// Roof-lights: openings in the roof over the main floor (sunlight comes through by day).
pub const SKYLIGHTS: [Rect; 3] = [(-17.0, -7.0, -13.0, -4.0), (-3.0, -7.0, 1.0, -4.0), (-11.0, 4.0, -7.0, 7.0)];

/// Sodium lamps on tall poles round the outside (x, z), 9 m high.
pub const LAMPS: [(f32, f32); 7] = [(-26.0, 16.5), (0.0, 21.0), (24.0, 20.0), (-31.0, -4.0), (-30.0, -23.0), (30.0, -24.0), (-41.0, -23.0)];
pub(crate) const LAMP_H: f32 = 9.0;
pub(crate) const LAMP_COLOR: u32 = 0xffa040;

/// Where the quay's edge is (z). Its coping is a kerb a swimmer cannot get over except at the
/// ladders (x of each), which he climbs.
pub const QUAY_Z: f32 = 37.0;
pub(crate) const QUAY_X: (f32, f32) = (-46.0, 66.0);
pub(crate) const LADDERS: [f32; 3] = [-29.75, 0.25, 30.25];

/// A swimmer at the foot of one of the quay's ladders: the point on the quay it brings him up to.
pub fn ladder_top(x: f32, z: f32) -> Option<(f32, f32)> {
    let (lx, lz) = local(x, z)?;
    LADDERS.iter().find(|l| (lx - **l).abs() < 1.0 && lz > QUAY_Z - 0.2 && lz < QUAY_Z + 1.8).map(|l| world(*l, QUAY_Z - 0.9))
}

/// Things he can do with F (`stealth.rs`): what, where (x, z), how near he must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// The kennel in the east yard: let the dogs out.
    Kennel,
    /// The heap of cardboard and broken pallets at the back: set it alight (needs the lighter).
    Heap,
    /// A pallet stood on the edge of the top of a rack: pull it down.
    Drop,
    /// The desk in the office: the lighter on it.
    Desk,
    /// The fuse board in the office: the lights out on the main floor.
    Fuse,
}

pub const SPOTS: [(Spot, f32, f32); 5] = [(Spot::Kennel, 25.8, -10.3), (Spot::Heap, 19.0, 2.6), (Spot::Drop, -12.0, -1.6), (Spot::Desk, 17.0, 10.6), (Spot::Fuse, 21.4, 5.2)];
pub(crate) const SPOT_REACH: f32 = 2.2;

/// The kennel's run, where the dogs are while they are penned (x0, z0, x1, z1), and the yard
/// they roam once let out.
pub const KENNEL: Rect = (25.0, -16.5, 30.0, -11.0);
pub(crate) const DOG_YARD: Rect = (-30.0, -30.0, 32.0, 30.0);

/// Where the van stands at the loading bays (x, z, heading), for the way out by road, and how
/// far from the middle of the warehouse he must get in a vehicle for that to count.
pub const VAN: (f32, f32, f32) = (-9.0, 21.0, -1.571);
pub(crate) const ESCAPE_ROAD: f32 = 75.0;
/// Out by water: he has swum, and is this far from the middle of the warehouse.
pub const ESCAPE_WATER: f32 = 60.0;

/// The paths the guards walk: points (x, z) and the pairs of them that are joined by a clear
/// straight walk. Doors are in the edges, so a guard goes round by them.
pub const NODES: [(f32, f32); 33] = [
    (-20.5, -11.0), // 0 north aisle, west
    (-5.0, -11.0),  // 1 north aisle at the cross aisle
    (10.0, -11.0),  // 2 north aisle, east
    (-20.5, -6.0),  // 3 middle aisle, west
    (-5.0, -6.0),   // 4
    (10.0, -6.0),   // 5
    (-20.5, 0.0),   // 6 south aisle, west
    (-5.0, 0.0),    // 7
    (10.0, 0.0),    // 8
    (-20.5, 8.7),   // 9 loading floor, west, by the west door
    (-5.0, 8.0),    // 10
    (10.0, 8.0),    // 11
    (17.0, 0.0),    // 12 the back
    (17.0, -8.5),   // 13 in the store room
    (17.0, 8.5),    // 14 in the office
    (-13.5, 11.0),  // 15 inside bay A
    (-3.5, 11.0),   // 16 inside bay B
    (-13.5, 17.0),  // 17 the quay before bay A
    (-3.5, 17.0),   // 18 the quay before bay B
    (10.0, 18.0),   // 19 the quay, east
    (-27.0, 8.7),   // 20 outside the west door
    (25.0, -0.3),   // 21 outside the side door
    (25.5, -9.0),   // 22 the east yard by the kennel
    (-27.0, 20.0),  // 23 the quay's west end, by the staithe road
    (-27.0, -20.0), // 24 the north-west yard
    (-46.0, -26.0), // 25 the dock gate
    (-15.3, -16.0), // 26 outside the fire door
    (25.0, 18.0),   // 27 the quay, east end
    (10.0, -7.9),   // 28 before the store room door
    (14.0, -7.9),   // 29 inside the store room door
    (10.0, 6.7),    // 30 before the office door
    (14.0, 6.7),    // 31 inside the office door
    (-15.3, -11.0), // 32 inside the fire door
];

pub(crate) const EDGES: [(u8, u8); 41] = [
    (0, 32), (32, 1), (1, 2), (3, 4), (4, 5), (6, 7), (7, 8), (9, 10), (10, 11),
    (0, 3), (3, 6), (6, 9), (1, 4), (4, 7), (7, 10), (2, 5), (5, 8), (8, 11),
    (8, 12), (12, 21), (5, 28), (2, 28), (28, 29), (29, 13), (11, 30), (8, 30), (30, 31), (31, 14),
    (9, 15), (10, 15), (10, 16), (15, 17), (16, 18), (17, 18), (18, 19), (19, 27), (27, 21), (21, 22),
    (9, 20), (20, 23), (23, 17),
];
/// More edges of the yards (kept apart so that the lists stay readable).
pub(crate) const YARD_EDGES: [(u8, u8); 4] = [(20, 24), (24, 26), (24, 25), (32, 26)];

/// The edge that goes through the store room's door (shut to anyone without the key).
pub(crate) const STORE_EDGE: (u8, u8) = (28, 29);

/// The guards' rounds: the nodes they walk in turn, and the seconds they stop at each.
pub const ROUNDS: [&[(u8, f32)]; 4] = [
    // the floor: up the lit aisle and back down the dark one
    &[(9, 3.0), (3, 0.0), (4, 0.0), (5, 2.0), (8, 0.0), (7, 0.0), (6, 2.5), (9, 0.0), (10, 0.0), (11, 2.0), (10, 0.0)],
    // the back and the store room's door
    &[(12, 4.0), (8, 0.0), (5, 0.0), (28, 3.5), (2, 0.0), (1, 0.0), (4, 0.0), (5, 0.0), (8, 0.0)],
    // the quay
    &[(17, 2.0), (18, 0.0), (19, 0.0), (27, 3.0), (21, 2.0), (22, 3.0), (21, 0.0), (27, 0.0), (19, 0.0), (18, 0.0), (17, 0.0), (23, 4.0)],
    // the gate and the north yard
    &[(25, 5.0), (24, 0.0), (26, 3.0), (24, 0.0), (20, 2.5), (24, 0.0)],
];

/// Where he is put for the captivity start: in the store room, facing its door.
pub const CAPTIVE: (f32, f32, f32) = (18.5, -10.5, -1.2);

/// The rooms of the warehouse, for the camera and the light.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Main,
    Store,
    Office,
}

impl Room {
    pub fn name(self) -> &'static str {
        match self {
            Room::Main => "floor",
            Room::Store => "store",
            Room::Office => "office",
        }
    }
    /// The height the camera is kept under in it.
    pub fn ceiling(self) -> f32 {
        match self {
            Room::Main => MAIN_CEIL,
            Room::Store | Room::Office => ROOM_H - 0.2,
        }
    }
}

/// Where the warehouse stands: the middle of its floor on the map, and the floor's height.
pub fn origin() -> Option<(f32, f32, f32)> {
    static O: std::sync::OnceLock<Option<(f32, f32, f32)>> = std::sync::OnceLock::new();
    *O.get_or_init(|| {
        let n = crate::roads::net();
        n.layout.places.iter().find(|p| p.kind == "docks").map(|p| (p.x, p.z, crate::world::ground_y(p.x, p.z)))
    })
}

/// A point of the map in the warehouse's frame (and back).
pub fn local(x: f32, z: f32) -> Option<(f32, f32)> {
    origin().map(|(ox, oz, _)| (x - ox, z - oz))
}
pub(crate) fn world(lx: f32, lz: f32) -> (f32, f32) {
    let (ox, oz, _) = origin().unwrap_or((0.0, 0.0, 0.0));
    (lx + ox, lz + oz)
}

fn inr(r: Rect, x: f32, z: f32) -> bool {
    x >= r.0 && x <= r.2 && z >= r.1 && z <= r.3
}

/// The room of the warehouse a point of the map is in, if any.
pub fn room_at(x: f32, z: f32) -> Option<Room> {
    let (lx, lz) = local(x, z)?;
    room_local(lx, lz)
}

pub(crate) fn room_local(lx: f32, lz: f32) -> Option<Room> {
    if lx.abs() > HALF_X || lz.abs() > HALF_Z {
        return None;
    }
    Some(if inr(STORE, lx, lz) {
        Room::Store
    } else if inr(OFFICE, lx, lz) {
        Room::Office
    } else {
        Room::Main
    })
}

/// The height (above the floor) the camera must stay under at a point, if there is a roof.
pub fn ceiling(x: f32, z: f32) -> Option<f32> {
    room_at(x, z).map(|r| r.ceiling())
}

/// How far indoors a point is, 0..1: 1 inside, falling to 0 a metre and a half outside the
/// walls (so that the light changes over the threshold, not at it).
pub fn indoor(x: f32, z: f32) -> f32 {
    let Some((lx, lz)) = local(x, z) else { return 0.0 };
    let out = (lx.abs() - HALF_X).max(lz.abs() - HALF_Z);
    (1.0 - out.max(0.0) / 1.5).clamp(0.0, 1.0)
}

/// Daylight outdoors at an hour, 0 (night) .. 1 (full day).
pub(crate) fn daylight(hour: f32) -> f32 {
    smooth(crate::sun::sun_at(hour)[1], -0.06, 0.22)
}

fn seg_dist(px: f32, pz: f32, ax: f32, az: f32, bx: f32, bz: f32) -> f32 {
    let (dx, dz) = (bx - ax, bz - az);
    let l2 = dx * dx + dz * dz;
    let t = if l2 > 1e-6 { (((px - ax) * dx + (pz - az) * dz) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (px - ax - dx * t).hypot(pz - az - dz * t)
}

/// What decides the light at a point besides where it is: the hour, whether the main floor's
/// lights are on, and fires burning (map x, z).
#[derive(Clone, Copy, Default)]
pub struct Lighting<'a> {
    pub(crate) hour: f32,
    pub(crate) lights_off: bool,
    pub(crate) fires: &'a [(f32, f32)],
}

/// How much light falls on a man stood at a point of the map, 0 (black) .. 1 (broad day or
/// right under a lamp). The stealth's guards see by it; it is what the client draws, roughly:
/// daylight outside and through the roof-lights and open bays, the strip lights inside, the
/// sodium lamps round the outside after dark, and fires.
pub fn light_at(x: f32, z: f32, l: &Lighting) -> f32 {
    let day = daylight(l.hour);
    let mut v: f32;
    match local(x, z) {
        Some((lx, lz)) if room_local(lx, lz).is_some() => {
            let room = room_local(lx, lz).unwrap();
            v = 0.05f32;
            if room == Room::Store {
                // the bare bulb over the product
                v = v.max(0.22 * (1.0 - (lx - 17.5).hypot(lz + 8.5) / 6.0).max(0.0));
            }
            if room == Room::Main {
                for s in SKYLIGHTS {
                    let out = (s.0 - lx).max(lx - s.2).max(s.1 - lz).max(lz - s.3);
                    v = v.max(day * 0.8 * (1.0 - smooth(out, -0.5, 2.0)));
                }
                // daylight through the open bays and doors, a few metres in
                for (wall, a, b, _) in OPENINGS {
                    let d = match wall {
                        0 => seg_dist(lx, lz, a, -HALF_Z, b, -HALF_Z),
                        1 => seg_dist(lx, lz, a, HALF_Z, b, HALF_Z),
                        2 => seg_dist(lx, lz, -HALF_X, a, -HALF_X, b),
                        _ => seg_dist(lx, lz, HALF_X, a, HALF_X, b),
                    };
                    let w = (b - a).min(5.0) / 5.0;
                    v = v.max(day * 0.65 * w * (1.0 - d / 7.0).max(0.0));
                }
            }
            for (x0, z0, x1, h, fused) in STRIPS {
                if fused && l.lights_off {
                    continue;
                }
                // a strip in another room lights nothing here
                if room_local((x0 + x1) * 0.5, z0) != Some(room) {
                    continue;
                }
                let d = seg_dist(lx, lz, x0, z0, x1, z0);
                let reach = if h < 4.0 { 4.5 } else { 6.5 };
                v = v.max(0.95 * (1.0 - d / reach).max(0.0).powf(0.8));
            }
        }
        Some((lx, lz)) => {
            v = 0.08 + 0.92 * day;
            // the sodium lamps after dark
            if day < 0.6 {
                for (px, pz) in LAMPS {
                    let d = (lx - px).hypot(lz - pz);
                    v = v.max(0.85 * (1.0 - d / 13.0).max(0.0) * (1.0 - day));
                }
            }
        }
        None => v = 0.08 + 0.92 * day,
    }
    for (fx, fz) in l.fires {
        let d = (x - fx).hypot(z - fz);
        v = v.max((1.0 - d / 10.0).max(0.0));
    }
    v.clamp(0.0, 1.0)
}

/// The nodes of the guards' paths on the map.
pub fn node(k: usize) -> (f32, f32) {
    world(NODES[k].0, NODES[k].1)
}

/// Every edge of the guards' paths.
pub fn edges() -> impl Iterator<Item = (usize, usize)> {
    EDGES.iter().chain(YARD_EDGES.iter()).map(|e| (e.0 as usize, e.1 as usize))
}

/// The shortest way along the guards' paths from one node to another (`store_open`: the store
/// room's door may be gone through), as the nodes after `a`, ending with `b`.
pub fn route(a: usize, b: usize, store_open: bool) -> Option<Vec<usize>> {
    let n = NODES.len();
    let mut dist = vec![f32::MAX; n];
    let mut prev = vec![usize::MAX; n];
    let mut done = vec![false; n];
    dist[a] = 0.0;
    loop {
        let Some(u) = (0..n).filter(|k| !done[*k] && dist[*k] < f32::MAX).min_by(|p, q| dist[*p].total_cmp(&dist[*q])) else { break };
        if u == b {
            break;
        }
        done[u] = true;
        for (p, q) in edges() {
            let v = if p == u { q } else if q == u { p } else { continue };
            let through_store = (p, q) == (STORE_EDGE.0 as usize, STORE_EDGE.1 as usize);
            if through_store && !store_open {
                continue;
            }
            let w = (NODES[u].0 - NODES[v].0).hypot(NODES[u].1 - NODES[v].1);
            if dist[u] + w < dist[v] {
                dist[v] = dist[u] + w;
                prev[v] = u;
            }
        }
    }
    if dist[b] == f32::MAX {
        return None;
    }
    let mut out = vec![b];
    let mut k = b;
    while prev[k] != a && prev[k] != usize::MAX {
        k = prev[k];
        out.push(k);
    }
    out.reverse();
    if a == b {
        out.clear();
    }
    Some(out)
}

/// The things he can do with F, on the map.
pub fn spots() -> impl Iterator<Item = (Spot, f32, f32)> {
    SPOTS.iter().map(|(s, x, z)| {
        let (wx, wz) = world(*x, *z);
        (*s, wx, wz)
    })
}

/// The store room's door in the map: its middle and its rectangle (shut, it fills the opening).
pub fn store_door() -> Rect {
    let (x0, z0) = world(EAST_X - 0.12, STORE_DOOR.0);
    let (x1, z1) = world(EAST_X + 0.12, STORE_DOOR.1);
    (x0, z0, x1, z1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_warehouse_and_its_yards_stand_in_one_tile() {
        let (ox, oz, _) = origin().expect("network.txt has a docks place");
        let (x0, z0) = (crate::grid::road_x(crate::grid::cell_of(ox, oz).0), crate::grid::road_z(crate::grid::cell_of(ox, oz).1));
        // the shell, the rooms, the kennel and the yards it builds solid things in
        for (lx, lz) in [(-HALF_X - 6.0, -HALF_Z - 6.0), (HALF_X + 9.0, HALF_Z + 6.0), (KENNEL.2, KENNEL.1)] {
            let (x, z) = (ox + lx, oz + lz);
            assert!(x > x0 + 1.5 && x < x0 + 78.5 && z > z0 + 1.5 && z < z0 + 78.5, "({lx}, {lz}) of the warehouse is not inside its tile at ({x0}, {z0})");
        }
        // the quay's edge in network.txt is where the docks expect it
        let n = crate::roads::net();
        let (qx, qz) = world(0.0, QUAY_Z + 1.5);
        assert!(n.layout.area_at([qx, qz]).is_some_and(|a| n.layout.areas[a].kind == "basin"), "no water off the quay at {qx},{qz}");
        let (qx, qz) = world(0.0, QUAY_Z - 1.5);
        assert!(!n.layout.area_at([qx, qz]).is_some_and(|a| n.layout.areas[a].kind == "basin"), "the quay at {qx},{qz} is in the water");
    }

    #[test]
    fn rooms_and_ceilings() {
        let (x, z) = world(17.0, -9.0);
        assert_eq!(room_at(x, z), Some(Room::Store));
        let (x, z) = world(17.0, 9.0);
        assert_eq!(room_at(x, z), Some(Room::Office));
        let (x, z) = world(-10.0, 0.0);
        assert_eq!(room_at(x, z), Some(Room::Main));
        assert!(ceiling(x, z).unwrap() > 7.0);
        let (x, z) = world(-10.0, 20.0);
        assert_eq!(room_at(x, z), None);
        assert!(indoor(x, z) == 0.0);
    }

    #[test]
    fn the_lit_aisle_is_lit_and_the_dark_one_is_dark_at_night() {
        let l = Lighting { hour: 23.0, ..Default::default() };
        let lit = { let (x, z) = world(-10.0, -6.0); light_at(x, z, &l) };
        let dark = { let (x, z) = world(-10.0, -11.5); light_at(x, z, &l) };
        let store = { let (x, z) = world(18.0, -10.0); light_at(x, z, &l) };
        assert!(lit > 0.7, "lit aisle {lit}");
        assert!(dark < 0.3, "dark aisle {dark}");
        assert!(store < 0.25, "store room {store}");
        // the fuse puts the floor out
        let off = Lighting { hour: 23.0, lights_off: true, ..Default::default() };
        let (x, z) = world(-10.0, -6.0);
        assert!(light_at(x, z, &off) < 0.2);
        // by day the quay is bright and the roof-lights throw daylight on the floor
        let day = Lighting { hour: 12.0, ..Default::default() };
        let (x, z) = world(0.0, 25.0);
        assert!(light_at(x, z, &day) > 0.9);
        let (x, z) = world(-15.0, -5.5);
        assert!(light_at(x, z, &day) > 0.6);
        // a fire lights what is round it
        let (fx, fz) = world(19.0, 2.6);
        let f = Lighting { hour: 23.0, lights_off: true, fires: &[(fx, fz)] };
        assert!(light_at(fx + 2.0, fz, &f) > 0.7);
    }

    #[test]
    fn the_guards_paths_keep_clear_of_the_racking_and_the_pallets() {
        let mut solid: Vec<Rect> = RACKS.to_vec();
        solid.extend(PALLETS.iter().map(|p| (p.0 - p.2, p.1 - p.3, p.0 + p.2, p.1 + p.3)));
        for (a, b) in edges() {
            let (p, q) = (NODES[a], NODES[b]);
            for k in 0..=40 {
                let t = k as f32 / 40.0;
                let (x, z) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
                for r in &solid {
                    let d = (r.0 - x).max(x - r.2).max(r.1 - z).max(z - r.3);
                    assert!(d > 0.4, "the path {a}-{b} runs through {r:?} at ({x:.1}, {z:.1})");
                }
            }
        }
    }

    #[test]
    fn every_node_is_reachable_and_the_store_needs_its_door() {
        for k in 0..NODES.len() {
            assert!(route(25, k, true).is_some(), "node {k} cannot be reached from the gate");
        }
        assert!(route(25, 13, false).is_none(), "the store room is reachable with its door shut");
        let r = route(9, 14, false).unwrap();
        assert_eq!(*r.last().unwrap(), 14);
        for round in ROUNDS {
            for w in round.windows(2) {
                assert!(route(w[0].0 as usize, w[1].0 as usize, false).is_some());
            }
        }
    }
}
