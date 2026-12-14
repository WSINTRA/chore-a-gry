//! Builds one 80 m map cell of the town: a North East coastal town of terraces, council semis,
//! tower blocks, shop parades, works and a seafront.
use crate::meshgen::{pal_uv, Parts, PropModel};
use crate::math::{V3, v3};
use crate::tex::*;
use crate::plan::{plan, Kind, Use};
use crate::world::*;
use nalgebra::{Matrix4, UnitQuaternion, Vector3};
use std::f32::consts::{PI, TAU};
use crate::grid::{CELL, road_z};
use crate::math::{Rng, hash};

/// Local frame for a building: x runs along its front, z into its depth; the front faces local -z.
#[derive(Clone, Copy)]
struct F {
    ox: f32,
    oz: f32,
    /// 0..3: one of the four ways round a lattice block; 4: any angle, local +x along (`ex`, `ez`).
    rot: u8,
    ex: f32,
    ez: f32,
}

const WORLD: F = F { ox: 0.0, oz: 0.0, rot: 0, ex: 1.0, ez: 0.0 };

// Street furniture modelled for the game (assets/furniture.py, no third-party files), each family
// behind its own switch: off, the town keeps what it had (the stand-in lamp column and signal
// heads) or goes without (railings, cabinets, poles, barriers, signs). Placement is in
// `town/furniture.rs`; the numbers below are where the models' working parts are.
/// Street lights: galvanised steel columns on the main roads, concrete ones on estates and
/// terraces (`PropModel::Lamp`).
const FURN_LAMPS: bool = true;
/// Pedestrian guard railings at zebra crossings, signalled junctions and the school gate.
const FURN_RAILINGS: bool = true;
/// Green roadside cabinets: the telephone network's along the streets, a controller at each set
/// of signals.
const FURN_CABINETS: bool = true;
/// Wooden telephone poles with their wires along the lanes and terraced streets.
const FURN_POLES: bool = true;
/// 3-aspect signal heads on grey poles with push-button units, at signalled junctions.
const FURN_SIGNALS: bool = true;
/// Corrugated beam barrier down the bypass's central reservation.
const FURN_ARMCO: bool = true;
/// Road signs: roundabout and school warnings, speed limit and mini-roundabout roundels, the
/// green primary-route direction signs on the bypass.
const FURN_SIGNS: bool = true;
/// The steel lamp's lantern: how far out along its bracket, and the height of the canopy's foot.
const LAMP_STEEL_REACH: f32 = 0.95;
const LAMP_STEEL_Z: f32 = 7.95;
const LAMP_CONCRETE_REACH: f32 = 1.0;
const LAMP_CONCRETE_Z: f32 = 6.95;

mod camp;
mod clocks;
pub mod softclocks;
pub mod mushrooms;
mod newbuild;
mod docks;
mod drystone;
mod far;
mod farm;
pub use farm::{kit as farm_kit, Kit as FarmKit, KitSpot as FarmKitSpot};
mod furniture;
mod gatehouse;
pub(crate) mod hedge;
pub mod graph;
mod layers;
mod photo_frame;
mod places;
mod plant;
pub use plant::{dumper_spots, DumperSpot};
pub use places::grid::{grids, Grid};
pub use places::market_stall;
pub use places::wayside::NAME as WAYSIDE;
mod pubs;
/// The beer garden's plan (`garden.rs` reads it).
pub use pubs::{has_screen, BENCH_OFF, GARDEN, SCREEN, SCREENS, SCREEN_H, SCREEN_W, TABLES, TABLE_HALF};
mod quarry;
mod rock;
mod dress;
mod shopfronts;
mod signs;
mod sitepave;
#[cfg(test)]
mod solid_tests;
mod stadium;
mod station;
mod superstore;
mod water;
mod works;
pub use far::{far_cell, far_ground_graph, skyline_cells, FarCell, BLOB_LEAF, BLOB_PINE};
#[cfg(any(test, feature = "testkit"))]
pub use far::skyline_of;
#[cfg(any(test, feature = "testkit"))]
pub use camp::solid_things as camp_solid_things;
pub use graph::{map_json, verge_horses, ROAD_SKIN};
pub(crate) use graph::{road_top, wheel_top};
pub use graph::{flocks_near, graze_ok, hard_ground, hedge_view, GRAZE_CLEAR, GRAZE_HARD};
pub use signs::{fingerpost_arms, fingerpost_at, miles, plates_at, town_signs};
pub use water::outfall_at;
pub use station::station_spots;
/// Where a signal head's lenses are (`render/signals.rs` lights them).
pub use furniture::{SIGNAL_LENS, SIGNAL_LENS_OUT};
/// Half the side of Beck Lane Ground's site (`stadium.rs`; `roads::layout::site_half`).
pub use crate::roads::sites::STADIUM_HALF;
/// What each kind of named place is (`places::KINDS`).
pub(crate) use places::place_kind;
pub(crate) use places::spire_level;
pub(crate) use newbuild::{floor_at as site_floor, level_under as site_level};
/// Where the game's own things stand on the building site (`core/src/site.rs`).
pub use newbuild::spots as site_spots;
pub use places::{pier_z, PIER_END, PIER_HEAD, PIER_Y};
pub(crate) use places::{pier_deck, PIER_LANDING_HALF};
use places::{At, Bays, SiteKit};

impl F {
    /// rot 0 faces north (-z), 1 south (+z), 2 west (-x), 3 east (+x).
    fn new(ox: f32, oz: f32, rot: u8) -> Self {
        Self { ox, oz, rot, ex: 1.0, ez: 0.0 }
    }
    /// A frame at any angle: local +x runs along the unit vector (`ex`, `ez`), local +z (into
    /// the depth of the building) a quarter turn clockwise from it on the map.
    fn free(ox: f32, oz: f32, ex: f32, ez: f32) -> Self {
        Self { ox, oz, rot: 4, ex, ez }
    }
    fn is_free(&self) -> bool {
        self.rot == 4
    }
    /// The same origin facing the other way.
    fn turned(&self) -> F {
        if self.is_free() {
            F::free(self.ox, self.oz, -self.ex, -self.ez)
        } else {
            F::new(self.ox, self.oz, [1u8, 0, 3, 2][self.rot as usize])
        }
    }
    /// How far the frame's local x axis is turned from the world's (as `mat` turns things).
    fn yaw(&self) -> f32 {
        let (ax, az) = (self.p(1.0, 0.0).0 - self.ox, self.p(1.0, 0.0).1 - self.oz);
        (-az).atan2(ax)
    }
    /// A frame at another origin turned a quarter: its x axis along this one's z.
    fn quarter(&self, ox: f32, oz: f32) -> F {
        if self.is_free() {
            let (zx, zz) = (self.p(0.0, 1.0).0 - self.ox, self.p(0.0, 1.0).1 - self.oz);
            F::free(ox, oz, zx, zz)
        } else {
            F::new(ox, oz, [3, 2, 0, 1][self.rot as usize])
        }
    }
    /// A frame whose front looks along the unit vector `f` (on the map), origin at `o`.
    fn facing(ox: f32, oz: f32, f: [f32; 2]) -> F {
        F::free(ox, oz, -f[1], f[0])
    }
    fn p(&self, x: f32, z: f32) -> (f32, f32) {
        match self.rot {
            0 => (self.ox + x, self.oz + z),
            1 => (self.ox - x, self.oz - z),
            2 => (self.ox + z, self.oz - x),
            3 => (self.ox - z, self.oz + x),
            _ => (self.ox + x * self.ex - z * self.ez, self.oz + x * self.ez + z * self.ex),
        }
    }
    fn v(&self, x: f32, y: f32, z: f32) -> V3 {
        let (a, b) = self.p(x, z);
        v3(a, y, b)
    }
    /// Heading of something facing out of the front.
    fn heading(&self) -> f32 {
        if self.is_free() {
            return self.ez.atan2(-self.ex);
        }
        [PI, 0.0, -PI / 2.0, PI / 2.0][self.rot as usize]
    }
    /// The matrix that puts a box written in local coordinates (centre `x`, `y`, `z`) in the world.
    fn mat(&self, x: f32, y: f32, z: f32) -> Matrix4<f32> {
        let (wx, wz) = self.p(x, z);
        let (ax, az) = (self.p(1.0, 0.0).0 - self.ox, self.p(1.0, 0.0).1 - self.oz);
        tr(wx, y, wz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), (-az).atan2(ax)).to_homogeneous()
    }
    fn aabb(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> (f32, f32, f32, f32) {
        let (a, b) = self.p(x0, z0);
        let (c, d) = self.p(x1, z1);
        (a.min(c), b.min(d), a.max(c), b.max(d))
    }
}

struct Gen {
    p: Parts,
    c: Cell,
    rng: Rng,
    ci: i32,
    cj: i32,
    /// Absolute height that y = 0 of the geometry being emitted will end up at (see `lifted`).
    lift: f32,
    /// Where this cell's trees stand, so animals are not put inside one.
    trees: Vec<(f32, f32)>,
    /// The named place's site being built (`graph::build_site`): what its builder lays with
    /// `top` is kept off the roads and kept, so that the site is paved only round it.
    site: Option<sitepave::SiteClip>,
}

/// Trees and standing horses keep at least this far apart (metres, trunk to horse's middle).
const TREE_CLEAR: f32 = 2.6;
/// No tree stands within this of a railway line's middle (metres): the track bed and its cess
/// are kept clear, and a crown stands back from the line rather than hang over it (V31).
pub(crate) const RAIL_TREE_CLEAR: f32 = 8.0;
/// Nor a field's hedge or wall across or along the line within this: it stops at the fence.
pub(crate) const RAIL_HEDGE_CLEAR: f32 = 4.5;

// Third-party models (assets/blendswap/README.md, CREDITS.md), each behind its own switch: off,
// the builder draws what it drew before. Placed by `Gen::bus_shelter0`, `docks::crane` and
// `Gen::prison_wing` (from `graph::areas`).
/// Russian Bus Stop (singroff, CC0): the open shelter at the stops out of the town centre.
const BLENDSWAP_BUSSTOP: bool = true;
/// Bus Shelter (oparaskos, CC-BY 3.0): the glass shelter at the stops in the centre and on the Front.
const BLENDSWAP_SHELTER: bool = true;
/// Crane (yazjack, CC0): one gantry crane on the staithe in place of the two portal cranes.
const BLENDSWAP_DOCKCRANE: bool = true;
/// Prison (nathanblanchard12, CC-BY 3.0): two cell blocks inside HMP North Sands' wall in place
/// of the deck-access flats that stood in for them.
const BLENDSWAP_PRISON: bool = true;

fn tr(x: f32, y: f32, z: f32) -> Matrix4<f32> {
    Matrix4::new_translation(&v3(x, y, z))
}

/// Tests: every shop front a parade has built, (x, z of its middle, the way it faces, the front),
/// for `graph::tests::no_shop_front_twice_side_by_side`.
#[cfg(test)]
pub(crate) static FRONTS: std::sync::Mutex<Vec<(f32, f32, f32, f32, usize)>> = std::sync::Mutex::new(Vec::new());

/// A key for something at (`x`, `z`) in frame `f`: the same wherever the town is built from,
/// whatever order things are built in (by where it is, to half a metre).
fn spot_key(f: &F, x: f32, z: f32, salt: u32) -> u32 {
    let (wx, wz) = f.p(x, z);
    hash((wx * 2.0).round() as i32, (wz * 2.0).round() as i32, salt)
}

/// One of the agents' boards (`tex/decals.rs`) from `key`: for an empty shop mostly one that
/// says SHOP or OFFICES TO LET, otherwise one for a flat or a house.
fn pick_board(key: u32, shop: bool) -> usize {
    let fits = |i: usize| if shop { decals::board_for_shop(i) || key % 5 < 2 } else { !decals::board_for_shop(i) };
    let mut i = (key % decals::BOARDS as u32) as usize;
    while !fits(i) {
        i = (i + 1) % decals::BOARDS;
    }
    i
}

impl Gen {
    // ----- primitives -----

    /// Terrain height under a local point.
    fn gy(&self, f: &F, x: f32, z: f32) -> f32 {
        let (a, b) = f.p(x, z);
        ground_y(a, b)
    }

    /// Highest ground under a local rectangle: the floor level for a building standing there.
    fn level(&self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32) -> f32 {
        let mut h = f32::MIN;
        for i in 0..=4 {
            for j in 0..=4 {
                h = h.max(self.gy(f, x0 + (x1 - x0) * i as f32 / 4.0, z0 + (z1 - z0) * j as f32 / 4.0));
            }
        }
        h
    }

    /// Runs `f`, then raises everything it emitted so that its y = 0 sits at absolute height `gy`.
    /// Building parts are written relative to their own floor; terrain-following parts (`top`,
    /// `flat`, `gwall`, `boundary`, `railing`) compensate so they still land on the ground.
    fn lifted(&mut self, gy: f32, f: impl FnOnce(&mut Gen)) {
        let (delta, old) = (gy - self.lift, self.lift);
        self.lift = gy;
        let n = (self.p.solid.v.len(), self.p.glow.v.len(), self.p.gloss.v.len(), self.p.lamp.v.len());
        let nt: Vec<(usize, usize)> = self.p.tex.iter().map(|t| (t.0, t.1.v.len())).collect();
        let ng: Vec<(usize, usize)> = self.p.glass.iter().map(|t| (t.0, t.1.v.len())).collect();
        let (nc, no, nn) = (self.c.colliders.len(), self.c.obbs.len(), self.p.near.v.len());
        let (nl, ntr) = (self.p.lights.len(), [0, 1, 2].map(|k| self.p.trees[k].v.len()));
        let nv: Vec<Vec<(usize, usize)>> = self.p.veg.iter().map(|l| l.iter().map(|t| (t.0, t.1.v.len())).collect()).collect();
        f(self);
        self.lift = old;
        if delta == 0.0 {
            return;
        }
        for l in &mut self.p.lights[nl..] {
            l.pos.y += delta;
        }
        for k in 0..3 {
            for v in &mut self.p.trees[k].v[ntr[k]..] {
                v.position.y += delta;
            }
        }
        for (l, before) in self.p.veg.iter_mut().zip(&nv) {
            for (id, g) in l.iter_mut() {
                let start = before.iter().find(|t| t.0 == *id).map_or(0, |t| t.1);
                for v in &mut g.v[start..] {
                    v.position.y += delta;
                }
            }
        }
        for v in &mut self.p.solid.v[n.0..] {
            v.position.y += delta;
        }
        for v in &mut self.p.near.v[nn..] {
            v.position.y += delta;
        }
        for v in &mut self.p.glow.v[n.1..] {
            v.position.y += delta;
        }
        for v in &mut self.p.gloss.v[n.2..] {
            v.position.y += delta;
        }
        for v in &mut self.p.lamp.v[n.3..] {
            v.position.y += delta;
        }
        for (id, g) in self.p.tex.iter_mut() {
            let start = nt.iter().find(|t| t.0 == *id).map_or(0, |t| t.1);
            for v in &mut g.v[start..] {
                v.position.y += delta;
            }
        }
        for (id, g) in self.p.glass.iter_mut() {
            let start = ng.iter().find(|t| t.0 == *id).map_or(0, |t| t.1);
            for v in &mut g.v[start..] {
                v.position.y += delta;
            }
        }
        for c in &mut self.c.colliders[nc..] {
            c.h += delta;
        }
        for c in &mut self.c.obbs[no..] {
            c.h += delta;
        }
    }

    /// Tiled wall from a to b (local); visible from the side where a is on the left.
    fn wall(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), y0: f32, y1: f32) {
        let (tu, tv) = tile_m(t);
        let (u1, v1) = ((b.0 - a.0).hypot(b.1 - a.1) / tu, (y1 - y0) / tv);
        self.p.tex(t).quad([f.v(a.0, y0, a.1), f.v(b.0, y0, b.1), f.v(b.0, y1, b.1), f.v(a.0, y1, a.1)], [(0.0, v1), (u1, v1), (u1, 0.0), (0.0, 0.0)]);
        self.plinth(f, a, b, y0);
    }

    /// `wall` with a sloping top: `ya` high at a, `yb` at b (the side of a lean-to, up to its roof).
    fn slope_wall(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), y0: f32, ya: f32, yb: f32) {
        let (tu, tv) = tile_m(t);
        let u1 = (b.0 - a.0).hypot(b.1 - a.1) / tu;
        let (va, vb) = ((ya - y0) / tv, (yb - y0) / tv);
        self.p.tex(t).quad([f.v(a.0, y0, a.1), f.v(b.0, y0, b.1), f.v(b.0, yb, b.1), f.v(a.0, ya, a.1)], [(0.0, va), (u1, vb), (u1, 0.0), (0.0, 0.0)]);
        self.plinth(f, a, b, y0);
    }

    /// A brick yard wall from a to b (local; along x or along z), `h` high and 0.22 thick, its
    /// foot on the ground: both faces and both ends closed, a concrete coping a little proud of
    /// it, and solid. Two that meet at a corner should butt (one runs to the other's face).
    pub(crate) fn yard_wall(&mut self, f: &F, a: (f32, f32), b: (f32, f32), h: f32) {
        const W: f32 = 0.11;
        let along_x = (b.0 - a.0).abs() > (b.1 - a.1).abs();
        let (x0, z0, x1, z1) = if along_x { (a.0.min(b.0), a.1 - W, a.0.max(b.0), a.1 + W) } else { (a.0 - W, a.1.min(b.1), a.0 + W, a.1.max(b.1)) };
        if x1 - x0 < 0.05 || z1 - z0 < 0.05 {
            return;
        }
        // four faces wound outwards (as `boxw`), from a little below the ground
        let faces = |x0: f32, z0: f32, x1: f32, z1: f32| [((x1, z0), (x0, z0)), ((x0, z0), (x0, z1)), ((x0, z1), (x1, z1)), ((x1, z1), (x1, z0))];
        for (p, q) in faces(x0, z0, x1, z1) {
            // the bricks laid from a point fixed in the world, so walls in line run on
            let (wp, wq) = (f.p(p.0, p.1), f.p(q.0, q.1));
            let l = (wq.0 - wp.0).hypot(wq.1 - wp.1).max(1e-4);
            let u0 = (wp.0 * (wq.0 - wp.0) + wp.1 * (wq.1 - wp.1)) / l;
            self.gwall_u(f, T_BRICK, p, q, -0.25, h, u0.rem_euclid(tile_m(T_BRICK).0 * 40.0));
        }
        // the coping: proud by 3 cm each side, 6 cm deep, its top following the wall's
        const C: f32 = 0.03;
        let (cx0, cz0, cx1, cz1) = (x0 - C, z0 - C, x1 + C, z1 + C);
        for (p, q) in faces(cx0, cz0, cx1, cz1) {
            self.gwall(f, T_CONCRETE, p, q, h, h + 0.06);
        }
        let len = if along_x { cx1 - cx0 } else { cz1 - cz0 };
        let n = (len / 8.0).ceil().max(1.0) as usize;
        let l = self.lift;
        for k in 0..n {
            let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let q = if along_x {
                let (xa, xb) = (cx0 + len * s0, cx0 + len * s1);
                [(xa, cz1), (xb, cz1), (xb, cz0), (xa, cz0)]
            } else {
                let (za, zb) = (cz0 + len * s0, cz0 + len * s1);
                [(cx0, zb), (cx1, zb), (cx1, za), (cx0, za)]
            };
            let p = q.map(|p| f.v(p.0, self.gy(f, p.0, p.1) + h + 0.06 - l, p.1));
            self.p.col(0x7a756b).quad(p, [(0.0, 0.0); 4]);
        }
        self.gcoll(f, x0, z0, x1, z1, h, true);
    }

    /// Foundation under a ground-level wall, so buildings on a slope do not hang in the air.
    fn plinth(&mut self, f: &F, a: (f32, f32), b: (f32, f32), y0: f32) {
        if y0 > 0.11 {
            return;
        }
        let (tu, tv) = tile_m(T_BRICK);
        let (u1, d) = ((b.0 - a.0).hypot(b.1 - a.1) / tu, 5.0);
        self.p.tex(T_BRICK).quad([f.v(a.0, y0 - d, a.1), f.v(b.0, y0 - d, b.1), f.v(b.0, y0, b.1), f.v(a.0, y0, a.1)], [(0.0, d / tv), (u1, d / tv), (u1, 0.0), (0.0, 0.0)]);
    }

    /// One facade bay from the atlas.
    fn fac(&mut self, f: &F, slot: usize, a: (f32, f32), b: (f32, f32), y0: f32, y1: f32, flip: bool) {
        let (t, u0, v0, u1, v1) = slot_uv(slot);
        let (ua, ub) = if flip { (u1, u0) } else { (u0, u1) };
        self.p.tex(t).quad([f.v(a.0, y0, a.1), f.v(b.0, y0, b.1), f.v(b.0, y1, b.1), f.v(a.0, y1, a.1)], [(ua, v1), (ub, v1), (ub, v0), (ua, v0)]);
        dress::front_light(&mut self.p, slot, f.v(a.0, y0, a.1), f.v(b.0, y0, b.1), y1 - y0);
        self.plinth(f, a, b, y0);
    }

    /// A picture from the decals' atlas (`tex/decals.rs`) laid on the wall from `a` to `b` (its
    /// ends as `fac` takes them: left to right as the wall is seen), `w` x `h` metres, its middle
    /// `along` metres from `a`, its foot `y` up, `out` metres proud of the wall.
    #[allow(clippy::too_many_arguments)]
    fn decal(&mut self, f: &F, uv: (f32, f32, f32, f32), a: (f32, f32), b: (f32, f32), along: f32, y: f32, w: f32, h: f32, out: f32) {
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dz).max(1e-3);
        let (ux, uz) = (dx / l, dz / l);
        // (the wall's face looks out to the right of the way from `a` to `b`, seen from above)
        let (nx, nz) = (-uz, ux);
        let c = (a.0 + ux * along + nx * out, a.1 + uz * along + nz * out);
        let (p0, p1) = ((c.0 - ux * w * 0.5, c.1 - uz * w * 0.5), (c.0 + ux * w * 0.5, c.1 + uz * w * 0.5));
        let (u0, v0, u1, v1) = uv;
        self.p.tex(T_DECALS).quad([f.v(p0.0, y, p0.1), f.v(p1.0, y, p1.1), f.v(p1.0, y + h, p1.1), f.v(p0.0, y + h, p0.1)], [(u0, v1), (u1, v1), (u1, v0), (u0, v0)]);
    }

    /// An estate agent's board (`decals::board_uv`, board `i`) screwed to the wall from `a` to
    /// `b`, on a backing two centimetres thick: its middle `along` metres from `a`, its foot `y` up.
    fn agent_board(&mut self, f: &F, a: (f32, f32), b: (f32, f32), along: f32, y: f32, i: usize) {
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dz).max(1e-3);
        let (ux, uz) = (dx / l, dz / l);
        let (nx, nz) = (-uz, ux);
        let hw = decals::BOARD_W * 0.5;
        let c = (a.0 + ux * along, a.1 + uz * along);
        let ends = [(c.0 - ux * hw, c.1 - uz * hw), (c.0 + ux * hw, c.1 + uz * hw)];
        let (mut x0, mut z0, mut x1, mut z1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for e in ends {
            for o in [0.0, 0.022] {
                let (x, z) = (e.0 + nx * o, e.1 + nz * o);
                (x0, z0, x1, z1) = (x0.min(x), z0.min(z), x1.max(x), z1.max(z));
            }
        }
        self.cbox(f, 0x6e6c66, x0, z0, x1, z1, y, y + decals::BOARD_H);
        self.decal(f, decals::board_uv(i), a, b, along, y, decals::BOARD_W, decals::BOARD_H, 0.025);
    }

    /// Piece of graffiti `i` (`decals::tag_uv`) sprayed on the wall from `a` to `b`, at `scale`
    /// of its cell: its middle `along` metres from `a`, its foot `y` up.
    #[allow(clippy::too_many_arguments)]
    fn graffiti(&mut self, f: &F, a: (f32, f32), b: (f32, f32), along: f32, y: f32, i: usize, scale: f32) {
        self.decal(f, decals::tag_uv(i), a, b, along, y, decals::TAG_W * scale, decals::TAG_H * scale, 0.012);
    }

    /// Wall whose foot follows the ground from a to b, standing from `h0` to `h1` above it.
    fn gwall(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), h0: f32, h1: f32) {
        self.gwall_su(f, t, a, b, h0, h1, 8.0, 0.0);
    }

    /// `gwall` in pieces of at most `step` metres, each meeting the ground at its ends.
    fn gwall_step(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), h0: f32, h1: f32, step: f32) {
        self.gwall_su(f, t, a, b, h0, h1, step, 0.0);
    }

    /// `gwall` with its texture starting `u0` metres along (so that walls in line, built
    /// apiece, run on without a seam).
    fn gwall_u(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), h0: f32, h1: f32, u0: f32) {
        self.gwall_su(f, t, a, b, h0, h1, 8.0, u0);
    }

    /// `gwall` in pieces of at most `step` metres, its texture starting `u0` metres along.
    #[allow(clippy::too_many_arguments)]
    fn gwall_su(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), h0: f32, h1: f32, step: f32, u0: f32) {
        let (tu, tv) = tile_m(t);
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        let n = (len / step).ceil().max(1.0) as usize;
        let l = self.lift;
        for k in 0..n {
            let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let (pa, pb) = ((a.0 + (b.0 - a.0) * s0, a.1 + (b.1 - a.1) * s0), (a.0 + (b.0 - a.0) * s1, a.1 + (b.1 - a.1) * s1));
            let (ya, yb) = (self.gy(f, pa.0, pa.1) - l, self.gy(f, pb.0, pb.1) - l);
            let (ua, ub, v1) = ((u0 + len * s0) / tu, (u0 + len * s1) / tu, (h1 - h0) / tv);
            self.p.tex(t).quad([f.v(pa.0, ya + h0, pa.1), f.v(pb.0, yb + h0, pb.1), f.v(pb.0, yb + h1, pb.1), f.v(pa.0, ya + h1, pa.1)], [(ua, v1), (ub, v1), (ub, 0.0), (ua, 0.0)]);
        }
    }

    /// Four tiled walls round a rectangle.
    fn boxw(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
        self.wall(f, t, (x1, z0), (x0, z0), y0, y1);
        self.wall(f, t, (x0, z0), (x0, z1), y0, y1);
        self.wall(f, t, (x0, z1), (x1, z1), y0, y1);
        self.wall(f, t, (x1, z1), (x1, z0), y0, y1);
    }

    /// Ground surface draped over the terrain, `y` above it, with world-space UVs so it tiles
    /// across cells. Split on a fixed 8 m lattice so stacked layers never cut through each other.
    fn top(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, y: f32) {
        // on a named place's site: kept (the site is paved round it), and where a road comes
        // onto the site, laid only off it (`sitepave`)
        if let Some(mut sc) = self.site.take() {
            #[cfg(test)]
            sc.laid.push(([(x0, z0), (x1, z0), (x1, z1), (x0, z1)].map(|(x, z)| f.p(x, z)), y));
            let r = sc.local_rect(f, x0, z0, x1, z1);
            if let Some(r) = r {
                sc.tops.push(r);
            }
            if let Some(polys) = r.filter(|_| !sc.whole).map(|r| sc.region(r)) {
                // (the whole squares in runs, draped as any `top`; the cut ones as polygons)
                for p in polys {
                    match sitepave::as_rect(&p) {
                        Some(q) => self.top(&sc.f, t, q.0, q.1, q.2, q.3, y),
                        None => self.poly_top(&sc.f, t, &p, y),
                    }
                }
                self.site = Some(sc);
                return;
            }
            self.site = Some(sc);
        }
        let (tu, tv) = tile_m(t);
        let l = self.lift;
        if f.is_free() {
            // at an angle: a grid of its own, a few metres to the square
            let (nx, nz) = ((((x1 - x0).abs() / 6.0).ceil() as usize).max(1), (((z1 - z0).abs() / 6.0).ceil() as usize).max(1));
            let at = |i: usize, j: usize| {
                let (wx, wz) = f.p(x0 + (x1 - x0) * i as f32 / nx as f32, z0 + (z1 - z0) * j as f32 / nz as f32);
                (v3(wx, ground_y(wx, wz) + y - l, wz), (wx / tu, wz / tv))
            };
            let flip = (x1 - x0) * (z1 - z0) < 0.0;
            let g = self.p.tex(t);
            for i in 0..nx {
                for j in 0..nz {
                    let q = [at(i, j + 1), at(i + 1, j + 1), at(i + 1, j), at(i, j)];
                    let q = if flip { [q[3], q[2], q[1], q[0]] } else { q };
                    g.quad(q.map(|k| k.0), q.map(|k| k.1));
                }
            }
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        const G: f32 = 8.0;
        let cuts = |lo: f32, hi: f32| {
            let mut v = vec![lo];
            let mut k = (lo / G).floor() * G + G;
            while k < hi - 1e-3 {
                if k > lo + 1e-3 {
                    v.push(k);
                }
                k += G;
            }
            v.push(hi);
            v
        };
        let (xs, zs) = (cuts(a, c), cuts(b, d));
        let h = |x: f32, z: f32| ground_y(x, z) + y - l;
        let g = self.p.tex(t);
        for i in 0..xs.len() - 1 {
            for j in 0..zs.len() - 1 {
                let (xa, xb, za, zb) = (xs[i], xs[i + 1], zs[j], zs[j + 1]);
                g.quad([v3(xa, h(xa, zb), zb), v3(xb, h(xb, zb), zb), v3(xb, h(xb, za), za), v3(xa, h(xa, za), za)], [(xa / tu, zb / tv), (xb / tu, zb / tv), (xb / tu, za / tv), (xa / tu, za / tv)]);
            }
        }
    }

    /// Level textured surface at a building's own height (flat roofs).
    fn slab(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, y: f32) {
        let (tu, tv) = tile_m(t);
        if f.is_free() {
            let (xa, xb, za, zb) = (x0.min(x1), x0.max(x1), z0.min(z1), z0.max(z1));
            let q = [(xa, zb), (xb, zb), (xb, za), (xa, za)].map(|k| f.p(k.0, k.1));
            self.p.tex(t).quad(q.map(|k| v3(k.0, y, k.1)), q.map(|k| (k.0 / tu, k.1 / tv)));
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        self.p.tex(t).quad([v3(a, y, d), v3(c, y, d), v3(c, y, b), v3(a, y, b)], [(a / tu, d / tv), (c / tu, d / tv), (c / tu, b / tv), (a / tu, b / tv)]);
    }

    /// A flat roof over the rectangle: felt laid at `h`, and round its edge a concrete coping
    /// (`hex`) `up` high, overhanging the walls a little. The felt shows inside the coping.
    fn flat_roof(&mut self, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, h: f32, up: f32) {
        self.slab(f, T_FELT, x0, z0, x1, z1, h);
        let (o, t) = (0.15, 0.3);
        for (a, b, c, d) in [(x0 - o, z0 - o, x1 + o, z0 + t), (x0 - o, z1 - t, x1 + o, z1 + o), (x0 - o, z0 + t, x0 + t, z1 - t), (x1 - t, z0 + t, x1 + o, z1 - t)] {
            self.cbox(f, hex, a, b, c, d, h - 0.12, h + up);
        }
    }

    /// What stands on a flat roof: the soil-vent pipes of the flats under it, here and there a
    /// cowled extract, and on a long roof the tank room, rendered, under felt of its own.
    fn roof_plant(&mut self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32, h: f32) {
        let (w, d) = (x1 - x0, z1 - z0);
        for k in 0..((w / 6.0).round() as usize).max(1) {
            let x = x0 + (k as f32 + self.rng.range(0.25, 0.75)) * w / (w / 6.0).round().max(1.0);
            let z = z0 + d * self.rng.range(0.55, 0.8);
            self.cbox(f, 0x2a2c2e, x - 0.06, z - 0.06, x + 0.06, z + 0.06, h, h + 0.9);
            if self.rng.chance(0.3) {
                self.cbox(f, 0x8f9499, x + 0.6, z - 0.3, x + 1.2, z + 0.3, h, h + 0.5);
                self.cbox(f, 0x6a6e73, x + 0.5, z - 0.4, x + 1.3, z + 0.4, h + 0.5, h + 0.58);
            }
        }
        if w > 14.0 && d > 6.0 {
            let cx = x0 + w * self.rng.range(0.3, 0.7);
            let cz = z0 + d * 0.5;
            self.boxw(f, T_RENDER, cx - 1.8, cz - 1.3, cx + 1.8, cz + 1.3, h, h + 2.1);
            self.flat_roof(f, 0x8d8b84, cx - 1.8, cz - 1.3, cx + 1.8, cz + 1.3, h + 2.1, 0.12);
            self.cbox(f, 0x3d4a57, cx - 0.45, cz - 1.34, cx + 0.45, cz - 1.3, h, h + 1.9);
        }
    }

    /// Collider whose top is `h` above the ground at its middle.
    fn gcoll(&mut self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32, h: f32, los: bool) {
        let top = self.gy(f, (x0 + x1) / 2.0, (z0 + z1) / 2.0) + h - self.lift;
        self.coll(f, x0, z0, x1, z1, top, los);
    }

    fn cbox(&mut self, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
        if f.is_free() {
            let m = f.mat((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
            self.p.col(hex).cuboid_m(&m, v3((x1 - x0).abs(), y1 - y0, (z1 - z0).abs()), (1.0, 1.0, 1.0));
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        self.p.col(hex).cuboid(v3((a + c) / 2.0, (y0 + y1) / 2.0, (b + d) / 2.0), v3(c - a, y1 - y0, d - b));
    }

    fn coll(&mut self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32, h: f32, los: bool) {
        if f.is_free() {
            let (cx, cz) = f.p((x0 + x1) / 2.0, (z0 + z1) / 2.0);
            self.c.obbs.push(Obb { cx, cz, ax: f.ex, az: f.ez, hx: (x1 - x0).abs() / 2.0, hz: (z1 - z0).abs() / 2.0, h, los });
            return;
        }
        let (a, b, c, d) = f.aabb(x0, z0, x1, z1);
        self.c.colliders.push(Collider { min_x: a, max_x: c, min_z: b, max_z: d, h, los });
    }

    /// Pitched roof with the ridge along local x; `gt` textures the two gable triangles.
    fn gable_roof(&mut self, f: &F, t: usize, gt: usize, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, rise: f32, over: f32) {
        let (zc, half) = ((z0 + z1) / 2.0, (z1 - z0) / 2.0);
        let sl = rise / half;
        let (ye, yr) = (y - over * sl, y + rise);
        let (xa, xb) = (x0 - over * 0.6, x1 + over * 0.6);
        let (tu, tv) = tile_m(t);
        let (u0, u1, vl) = (xa / tu, xb / tu, (half + over).hypot(rise + over * sl) / tv);
        let g = self.p.tex(t);
        g.quad([f.v(xa, yr, zc), f.v(xb, yr, zc), f.v(xb, ye, z0 - over), f.v(xa, ye, z0 - over)], [(u0, 0.0), (u1, 0.0), (u1, vl), (u0, vl)]);
        g.quad([f.v(xa, ye, z1 + over), f.v(xb, ye, z1 + over), f.v(xb, yr, zc), f.v(xa, yr, zc)], [(u0, vl), (u1, vl), (u1, 0.0), (u0, 0.0)]);
        let (gu, gv) = tile_m(gt);
        let (d, rv) = ((z1 - z0) / gu, rise / gv);
        let g = self.p.tex(gt);
        g.quad([f.v(x0, y, z0), f.v(x0, y, z1), f.v(x0, yr, zc), f.v(x0, yr, zc)], [(0.0, rv), (d, rv), (d / 2.0, 0.0), (d / 2.0, 0.0)]);
        g.quad([f.v(x1, y, z1), f.v(x1, y, z0), f.v(x1, yr, zc), f.v(x1, yr, zc)], [(0.0, rv), (d, rv), (d / 2.0, 0.0), (d / 2.0, 0.0)]);
        self.cbox(f, 0x34363a, xa, zc - 0.12, xb, zc + 0.12, yr - 0.03, yr + 0.09);
    }

    fn hip_roof(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, rise: f32, over: f32) {
        let (x0, z0, x1, z1, y) = (x0 - over, z0 - over, x1 + over, z1 + over, y - over * 0.4);
        let (zc, d) = ((z0 + z1) / 2.0, (z1 - z0) / 2.0);
        let yr = y + rise;
        let (tu, tv) = tile_m(t);
        let vl = d.hypot(rise) / tv;
        let g = self.p.tex(t);
        g.quad([f.v(x0 + d, yr, zc), f.v(x1 - d, yr, zc), f.v(x1, y, z0), f.v(x0, y, z0)], [((x0 + d) / tu, 0.0), ((x1 - d) / tu, 0.0), (x1 / tu, vl), (x0 / tu, vl)]);
        g.quad([f.v(x0, y, z1), f.v(x1, y, z1), f.v(x1 - d, yr, zc), f.v(x0 + d, yr, zc)], [(x0 / tu, vl), (x1 / tu, vl), ((x1 - d) / tu, 0.0), ((x0 + d) / tu, 0.0)]);
        let r0 = f.v(x0 + d, yr, zc);
        let r1 = f.v(x1 - d, yr, zc);
        g.quad([f.v(x0, y, z1), r0, r0, f.v(x0, y, z0)], [(z1 / tu, vl), (zc / tu, 0.0), (zc / tu, 0.0), (z0 / tu, vl)]);
        g.quad([r1, f.v(x1, y, z1), f.v(x1, y, z0), r1], [(zc / tu, 0.0), (z1 / tu, vl), (z0 / tu, vl), (zc / tu, 0.0)]);
        self.cbox(f, 0x6a3a2a, x0 + d, zc - 0.1, x1 - d, zc + 0.1, yr - 0.03, yr + 0.08);
    }

    /// Single-pitch roof falling from `yh` at z0 to `yl` at z1.
    fn lean_roof(&mut self, f: &F, t: usize, x0: f32, z0: f32, x1: f32, z1: f32, yh: f32, yl: f32) {
        let (tu, tv) = tile_m(t);
        let vl = (z1 - z0).hypot(yh - yl) / tv;
        self.p.tex(t).quad([f.v(x0, yl, z1), f.v(x1, yl, z1), f.v(x1, yh, z0), f.v(x0, yh, z0)], [(x0 / tu, vl), (x1 / tu, vl), (x1 / tu, 0.0), (x0 / tu, 0.0)]);
    }

    fn chimney(&mut self, f: &F, x: f32, z: f32, y0: f32, y1: f32, t: usize) {
        self.boxw(f, t, x - 0.5, z - 0.32, x + 0.5, z + 0.32, y0, y1);
        self.cbox(f, 0x5d5a54, x - 0.56, z - 0.38, x + 0.56, z + 0.38, y1, y1 + 0.1);
        for s in [-0.24f32, 0.24] {
            let (wx, wz) = f.p(x + s, z);
            self.p.col(0xb5653a).prism(&tr(wx, y1 + 0.1, wz), 0.13, 0.1, 0.42, 6, false);
        }
    }

    fn dish(&mut self, f: &F, x: f32, y: f32, z: f32) {
        let (wx, wz) = f.p(x, z - 0.28);
        let q = UnitQuaternion::from_euler_angles(1.0, f.heading() + 0.6, 0.0);
        self.p.col(0x8f9499).prism(&(tr(wx, y, wz) * q.to_homogeneous()), 0.05, 0.36, 0.14, 8, true);
        self.cbox(f, 0x55585c, x - 0.03, z - 0.25, x + 0.03, z, y - 0.03, y + 0.03);
    }

    fn prop(&mut self, kind: PropKind, x: f32, z: f32, yaw: f32, color: u32) {
        self.c.props.push(PropSpawn { kind, x, z, yaw, color });
    }

    // ----- vegetation and street furniture -----

    /// A tree of roughly height `h`: one of the Blender-built models (see assets/trees.py).
    fn tree(&mut self, x: f32, z: f32, h: f32) {
        let kind = if h < 5.0 { 2 } else if self.rng.chance(0.55) { 0 } else { 1 };
        self.tree_kind(x, z, h, kind);
    }

    /// kind: 0 oak, 1 ash, 2 thorn, 3 pine.
    fn tree_kind(&mut self, x: f32, z: f32, h: f32, kind: usize) {
        let models = crate::meshgen::tree_models();
        let i = (kind * 2 + self.rng.idx(2)).min(models.len() - 1);
        let m = &models[i];
        let s = h / m.height;
        let gy = ground_y(x, z) - self.lift;
        let yaw = self.rng.range(0.0, TAU);
        let mat = tr(x, gy - 0.1, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous() * Matrix4::new_nonuniform_scaling(&v3(s * self.rng.range(0.9, 1.1), s, s * self.rng.range(0.9, 1.1)));
        // never grow a tree through a horse that is already standing here
        if self.c.horses.iter().any(|s| (s.x - x).hypot(s.z - z) < TREE_CLEAR) {
            return;
        }
        // nor on or over the railway (every tree comes here: woods, hedgerows, parks, sites)
        if crate::roads::net().layout.rail_dist([x, z], RAIL_TREE_CLEAR) < RAIL_TREE_CLEAR {
            return;
        }
        self.trees.push((x, z));
        dress::tree_lods(&mut self.p, i, &mat);
        self.c.colliders.push(Collider { min_x: x - 0.3, max_x: x + 0.3, min_z: z - 0.3, max_z: z + 0.3, h: gy + h, los: false });
    }

    /// Sodium street light on a steel column, its lantern out over the nearest road.
    fn lamp(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        if FURN_LAMPS {
            let dir = furniture::towards_road(x, z);
            self.lifted(base, |g| g.lamp_model(x, z, dir, false));
            return;
        }
        self.lifted(base, |g| g.lamp0(x, z));
    }
    /// A street light whose lantern reaches out along `dir` (a unit vector on the map, towards
    /// the road): the galvanised steel column of the main roads, or the older concrete one of
    /// the estates and terraces. The stand-in column when `FURN_LAMPS` is off.
    fn lamp_to(&mut self, x: f32, z: f32, dir: [f32; 2], concrete: bool) {
        let base = ground_y(x, z);
        if FURN_LAMPS {
            self.lifted(base, |g| g.lamp_model(x, z, dir, concrete));
        } else {
            self.lifted(base, |g| g.lamp0(x, z));
        }
    }
    fn lamp_model(&mut self, x: f32, z: f32, dir: [f32; 2], concrete: bool) {
        let (part, reach, lz) = if concrete { ("concrete", LAMP_CONCRETE_REACH, LAMP_CONCRETE_Z) } else { ("steel", LAMP_STEEL_REACH, LAMP_STEEL_Z) };
        let yaw = dir[0].atan2(dir[1]);
        self.model0_part(PropModel::Lamp, part, x, z, yaw);
        // the lit bowl under the lantern's canopy (the model leaves a dark recess for it)
        let (lx, lzz) = (x + dir[0] * reach, z + dir[1] * reach);
        let rot = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        if concrete {
            self.p.lamp(0xffb45a).prism(&tr(lx, lz - 0.13, lzz), 0.11, 0.21, 0.125, 10, true);
        } else {
            self.p.lamp(0xffb45a).cuboid_m(&(tr(lx, lz - 0.05, lzz) * rot), v3(0.19, 0.07, 0.56), (1.0, 1.0, 1.0));
        }
        self.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Lamp, pos: v3(lx, lz - 0.15, lzz), dir: v3(0.0, -1.0, 0.0), color: 0xffa040, power: 1.0 });
        self.c.colliders.push(Collider { min_x: x - 0.16, max_x: x + 0.16, min_z: z - 0.16, max_z: z + 0.16, h: lz - 0.4, los: false });
    }
    /// A lamp column put up along an unadopted estate road before its lantern: a bare galvanised
    /// pole with a cap on its top, no light.
    fn lamp_column(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| {
            g.p.col(0x8c9094).prism(&tr(x, 0.0, z), 0.09, 0.065, 6.0, 8, false);
            g.p.col(0x6a6e72).prism(&tr(x, 6.0, z), 0.075, 0.075, 0.08, 8, true);
            g.c.colliders.push(Collider { min_x: x - 0.12, max_x: x + 0.12, min_z: z - 0.12, max_z: z + 0.12, h: 6.0, los: false });
        });
    }
    fn lamp0(&mut self, x: f32, z: f32) {
        self.p.col(0x5a5f63).prism(&tr(x, 0.0, z), 0.12, 0.07, 8.0, 6, false);
        self.p.col(0x4a4f53).cuboid(v3(x, 8.02, z), v3(0.9, 0.12, 0.3));
        self.p.lamp(0xffb45a).cuboid(v3(x, 7.93, z), v3(0.7, 0.08, 0.24));
        self.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Lamp, pos: v3(x, 7.8, z), dir: v3(0.0, -1.0, 0.0), color: 0xffa040, power: 1.0 });
        self.c.colliders.push(Collider { min_x: x - 0.18, max_x: x + 0.18, min_z: z - 0.18, max_z: z + 0.18, h: 8.0, los: false });
    }

    fn belisha(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.belisha0(x, z));
    }
    fn belisha0(&mut self, x: f32, z: f32) {
        for k in 0..6 {
            let c = if k % 2 == 0 { 0x15161a } else { 0xf0f0ec };
            self.p.col(c).prism(&tr(x, 0.1 + k as f32 * 0.42, z), 0.06, 0.06, 0.42, 6, false);
        }
        self.p.glow.ball(v3(x, 2.82, z), v3(0.2, 0.2, 0.2), 8, 5, pal_uv(0xffa21e));
        self.c.colliders.push(Collider { min_x: x - 0.12, max_x: x + 0.12, min_z: z - 0.12, max_z: z + 0.12, h: 3.0, los: false });
    }

    fn phone_box(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.phone_box0(x, z));
    }
    fn phone_box0(&mut self, x: f32, z: f32) {
        self.model0(PropModel::PhoneBox, x, z, 0.0);
        self.c.colliders.push(Collider { min_x: x - 0.5, max_x: x + 0.5, min_z: z - 0.5, max_z: z + 0.5, h: 2.5, los: false });
    }

    /// One of the Blender-built props (assets/props.py, assets/blendswap.py) as fixed scenery, in the lifted frame
    /// (see `lifted`): its origin on the ground at (x, z), its front turned by `yaw` from +z.
    fn model0(&mut self, m: PropModel, x: f32, z: f32, yaw: f32) {
        let mat = tr(x, 0.0, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        let t = crate::meshgen::prop_tex(m);
        for part in crate::meshgen::prop_models(m) {
            // window glass (the kiosk's panes) is its own surface, so that only it is see-through
            let g = if part.name == "glass" { self.p.glass(t) } else { self.p.tex(t) };
            g.append(&part.geo, &(mat * tr(part.pivot.x, part.pivot.y, part.pivot.z)));
        }
    }

    /// One part of a Blender-built model of several (a family of street furniture,
    /// assets/furniture.py: each part is exported about its own foot), as `model0` places a whole
    /// model.
    fn model0_part(&mut self, m: PropModel, part: &str, x: f32, z: f32, yaw: f32) {
        let mat = tr(x, 0.0, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        let t = crate::meshgen::prop_tex(m);
        for p in crate::meshgen::prop_models(m).iter().filter(|p| p.name == part) {
            self.p.tex(t).append(&p.geo, &mat);
        }
    }

    /// A bus shelter, its back on local z = `z`, its open front looking to local -z. `outer`:
    /// away from the town centre and the Front (the open frame and bench of `BLENDSWAP_BUSSTOP`
    /// there, the glass shelter of `BLENDSWAP_SHELTER` in town, where they are on).
    fn bus_shelter(&mut self, f: &F, x: f32, z: f32, outer: bool) {
        let base = self.gy(f, x, z);
        self.lifted(base, |g| g.bus_shelter0(f, x, z, outer));
    }
    fn bus_shelter0(&mut self, f: &F, x: f32, z: f32, outer: bool) {
        let model = if outer && BLENDSWAP_BUSSTOP {
            Some((PropModel::BsBusStop, 0.66))
        } else if !outer && BLENDSWAP_SHELTER {
            Some((PropModel::BsShelter, 0.9))
        } else {
            None
        };
        if let Some((m, depth)) = model {
            // the models stand on their middle with their fronts to +z: turned to look out of the
            // frame's front, the back on the line the old shelter's back stood on
            let (wx, wz) = f.p(x, z - depth);
            self.model0(m, wx, wz, f.yaw() + PI);
            self.coll(f, x - 1.9, z - 0.1, x + 1.9, z + 0.1, 2.6, false);
            return;
        }
        self.cbox(f, 0x3a4046, x - 2.0, z - 0.05, x + 2.0, z + 0.05, 0.1, 0.25);
        for s in [-1.95f32, 0.0, 1.95] {
            self.cbox(f, 0x3a4046, x + s - 0.04, z - 0.04, x + s + 0.04, z + 0.04, 0.1, 2.5);
        }
        self.cbox(f, 0x3a4046, x - 2.1, z - 1.3, x + 2.1, z + 0.1, 2.5, 2.58);
        let (a, b, c, d) = f.aabb(x - 1.9, z - 0.02, x - 0.05, z + 0.02);
        self.p.gloss(0x2c3a44).cuboid(v3((a + c) / 2.0, 1.45, (b + d) / 2.0), v3((c - a).max(0.04), 1.9, (d - b).max(0.04)));
        self.fac(f, F_BILLBOARD, (x + 1.9, z - 0.06), (x + 0.05, z - 0.06), 0.5, 2.4, false);
        self.fac(f, F_BILLBOARD, (x + 0.05, z + 0.06), (x + 1.9, z + 0.06), 0.5, 2.4, false);
        self.coll(f, x - 2.0, z - 0.1, x + 2.0, z + 0.1, 2.6, false);
    }

    /// Boundary that follows the ground: 0 low brick wall, 1 hedge, 2 low fence, 3 tall fence,
    /// 5 dry-stone wall, 6 a yard's high brick wall. (A field hedge is a hedgerow:
    /// `town/hedge.rs`.)
    fn boundary(&mut self, f: &F, kind: usize, x0: f32, z0: f32, x1: f32, z1: f32, solid: bool) {
        let (t, h, w, cap) = match kind {
            0 => (T_BRICK, 0.95, 0.11, 0x6f6a61),
            1 => (T_HEDGE, 1.35, 0.3, 0x2c4420),
            2 => (T_FENCE, 1.1, 0.04, 0x6b5236),
            3 => (T_FENCE, 1.9, 0.04, 0x6b5236),
            // the high brick wall of a back yard
            6 => (T_BRICK, 1.9, 0.11, 0x6f6a61),
            _ => (T_STONE, 1.25, 0.28, 0x6e6a60),
        };
        let along_x = (x1 - x0).abs() > (z1 - z0).abs();
        // on a named place's site that a road still comes onto (`layout::resite` could move it
        // nowhere clear), only the runs of it off that road and its pavement (the back hedge of
        // the Wagon and Horses' bowling green stood on Chapel Street's kerb, and the people on
        // the pavement walked in the road round it)
        if let Some(sc) = self.site.take() {
            let runs = sc.off_road_runs(f, (x0, z0), (x1, z1), w);
            self.site = Some(sc);
            if runs != [(0.0, 1.0)] {
                let at = |t: f32| (x0 + (x1 - x0) * t, z0 + (z1 - z0) * t);
                let sc = self.site.take();
                for (t0, t1) in runs {
                    let (a, b) = (at(t0), at(t1));
                    self.boundary(f, kind, a.0, a.1, b.0, b.1, solid);
                }
                self.site = sc;
                return;
            }
        }
        // a dry-stone field wall follows the ground closely, metre by metre, goes down a little
        // into it (so that it never stands on air where the ground falls between two samples),
        // and is closed at its ends
        let (step, sink) = if kind == 5 { (2.0, 0.3) } else { (8.0, 0.0) };
        // the two faces, wound to look outwards
        let (a, b, c, d) = if along_x { ((x1, z0 - w), (x0, z0 - w), (x0, z0 + w), (x1, z0 + w)) } else { ((x0 - w, z0), (x0 - w, z1), (x0 + w, z1), (x0 + w, z0)) };
        self.gwall_step(f, t, a, b, -sink, h, step);
        self.gwall_step(f, t, c, d, -sink, h, step);
        if kind == 5 {
            // the ends: from b to c and from d to a
            self.gwall_step(f, t, b, c, -sink, h, step);
            self.gwall_step(f, t, d, a, -sink, h, step);
        }
        // capping strip
        let len = if along_x { (x1 - x0).abs() } else { (z1 - z0).abs() };
        let n = (len / step).ceil().max(1.0) as usize;
        let l = self.lift;
        for k in 0..n {
            let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let q = if along_x {
                let (xa, xb) = (x0.min(x1) + len * s0, x0.min(x1) + len * s1);
                [(xa, z0 + w), (xb, z0 + w), (xb, z0 - w), (xa, z0 - w)]
            } else {
                let (za, zb) = (z0.min(z1) + len * s0, z0.min(z1) + len * s1);
                [(x0 - w, zb), (x0 + w, zb), (x0 + w, za), (x0 - w, za)]
            };
            let p = q.map(|p| f.v(p.0, self.gy(f, p.0, p.1) + h - l, p.1));
            self.p.col(cap).quad(p, [(0.0, 0.0); 4]);
        }
        if t == T_HEDGE {
            if along_x { self.hedge_fringe(f, x0, z0, x1, z0, w, h) } else { self.hedge_fringe(f, x0, z0, x0, z1, w, h) }
        }
        if solid {
            let (ax, az, bx, bz) = if along_x { (x0.min(x1), z0 - w, x0.max(x1), z0 + w) } else { (x0 - w, z0.min(z1), x0 + w, z0.max(z1)) };
            self.gcoll(f, ax, az, bx, bz, h, h > 1.5);
        }
    }

    /// Washing on a line between two points, `y` above the ground at each end.
    fn washing(&mut self, f: &F, a: (f32, f32), b: (f32, f32), y: f32) {
        // (walked through: the line, what hangs on it and its two thin poles)
        layers::through(self, true);
        let cols = [0xf2f2ee, 0xd8322e, 0x2f5fa8, 0xf2d23c, 0x1a1a1c, 0xe88ab0, 0xf2f2ee, 0x3aa06a];
        let l = self.lift;
        let (pa, pb) = (f.v(a.0, self.gy(f, a.0, a.1) + y - l, a.1), f.v(b.0, self.gy(f, b.0, b.1) + y - l, b.1));
        let d = pb - pa;
        let n = (d.norm() / 0.9) as usize;
        let side = v3(0.0, 0.01, 0.0);
        self.p.col(0xdddddd).quad2([pa - side, pb - side, pb + side, pa + side], [(0.0, 0.0); 4]);
        for e in [pa, pb] {
            self.p.col(0x8a8f94).prism(&tr(e.x, e.y - y, e.z), 0.035, 0.035, y, 5, false);
        }
        for k in 1..n {
            if self.rng.chance(0.3) {
                continue;
            }
            let c = pa + d * (k as f32 / n as f32);
            let w = d.normalize() * self.rng.range(0.22, 0.38);
            let hgt = self.rng.range(0.5, 0.95);
            let sway = v3(-d.z, 0.0, d.x).normalize() * self.rng.range(-0.12, 0.12);
            let col = cols[self.rng.idx(8)];
            self.p.col(col).quad2([c - w - v3(0.0, hgt, 0.0) + sway, c + w - v3(0.0, hgt, 0.0) + sway, c + w, c - w], [(0.0, 0.0); 4]);
        }
        layers::through(self, false);
    }

    // ----- houses -----

    /// Victorian terrace: `n` houses with yards behind. Each house takes its own floor level, so
    /// the row steps down a slope the way hillside terraces do. Each yard has its own wall on the
    /// left (the local x = 0 side) and the one on its right is the next house's: `ends` says how
    /// far back the first house's left wall runs (a deeper yard beside it: the wall they share
    /// goes to the back of the deeper), and whether the last house closes its right side itself
    /// (nobody beside it has a yard wall of their own there).
    pub(crate) fn terrace_row(&mut self, f: &F, n: usize, yard: f32, ends: (f32, bool)) {
        const W: f32 = 4.8;
        const D: f32 = 8.0;
        const H: f32 = 5.6;
        for k in 0..n {
            let (x0, x1) = (k as f32 * W, (k + 1) as f32 * W);
            let slot = [F_TERR_A, F_TERR_B, F_TERR_C, F_TERR_A, F_TERR_B][self.rng.idx(5)];
            let flip = k % 2 == 1;
            let base = self.level(f, x0, 0.0, x1, D);
            self.lifted(base, |g| {
                g.fac(f, slot, (x1, 0.0), (x0, 0.0), 0.0, H, flip);
                g.fac(f, F_TERR_BACK, (x0, D), (x1, D), 0.0, H, flip);
                if g.rng.chance(0.3) {
                    g.dish(f, x0 + 2.2, H - 0.7, 0.0);
                }
                // party walls show where the row steps; gables close the ends
                g.wall(f, T_BRICK, (x0, 0.0), (x0, D), 0.0, H);
                g.wall(f, T_BRICK, (x1, D), (x1, 0.0), 0.0, H);
                g.gable_roof(f, T_SLATE, T_BRICK, x0, 0.0, x1, D, H, 2.4, 0.2);
                if k % 2 == 0 {
                    g.chimney(f, x0 + 0.6, D * 0.5 - 0.9, H + 1.5, H + 3.5, T_BRICK);
                }
                g.coll(f, x0, 0.0, x1, D, H + 2.4, true);
                if yard > 0.0 {
                    g.scullery(f, x0 + 2.6, x1 - 0.11, D, 3.2);
                }
            });
            if yard > 0.0 {
                // the yard follows the ground behind the house: a wall on its left (the
                // neighbour's right), its back wall to the alley with the gate in it, butting
                // into the side walls' faces
                let zb = D + yard;
                let yb = self.level(f, x0, D, x1, zb);
                let left_to = if k == 0 { ends.0.max(zb) } else { zb };
                let right = k + 1 == n && ends.1;
                let gate = [0x2f4f3a, 0x6a2a22, 0x2b3f5c, 0x4a4a48][self.rng.idx(4)];
                let gx = if flip { x0 + 1.1 } else { x1 - 1.1 };
                let bin = [0x2f5a3a, 0x33363a, 0x5a4630][self.rng.idx(3)];
                self.yard_wall(f, (x0, D), (x0, left_to + 0.11), 1.8);
                if right {
                    self.yard_wall(f, (x1, D), (x1, zb + 0.11), 1.8);
                }
                self.yard_wall(f, (x0 + 0.11, zb), (gx - 0.46, zb), 1.9);
                self.yard_wall(f, (gx + 0.46, zb), (x1 - if right { 0.11 } else { 0.0 }, zb), 1.9);
                let gb = self.gy(f, gx, zb);
                self.lifted(gb, |g| g.yard_gate(f, gx, zb, gate));
                self.lifted(yb, |g| {
                    g.slab(f, T_CONCRETE, x0, D, x1, zb, 0.02);
                    g.cbox(f, bin, gx - 1.5, zb - 0.85, gx - 0.95, zb - 0.25, 0.0, 1.1);
                    g.coll(f, x0, D, x1, zb + 0.11, 1.9, true);
                });
                if self.rng.chance(0.45) {
                    let lx = if flip { x1 - 1.3 } else { x0 + 1.3 };
                    self.washing(f, (lx, D + 3.6), (lx, D + yard - 0.4), 1.95);
                }
            }
        }
    }

    /// The scullery of a terraced house: a brick outrigger from `x0` to `x1`, `d` out from the
    /// back wall at local z = `z0`, under a slate lean-to flashed into the back wall. Its sides
    /// rise as gables up to the roof's slope and its front to the eaves, so no gap shows under
    /// the roof; a fascia closes the eaves and the roof has an underside.
    fn scullery(&mut self, f: &F, x0: f32, x1: f32, z0: f32, d: f32) {
        let (yh, yl, ze) = (3.8, 2.85, z0 + d + 0.2);
        let roof = |z: f32| yh + (yl - yh) * (z - z0) / (ze - z0);
        let z1 = z0 + d;
        let yf = roof(z1) - 0.02;
        self.wall(f, T_BRICK, (x0, z1), (x1, z1), 0.1, yf);
        self.slope_wall(f, T_BRICK, (x0, z0), (x0, z1), 0.1, yh - 0.02, yf);
        self.slope_wall(f, T_BRICK, (x1, z1), (x1, z0), 0.1, yf, yh - 0.02);
        // the roof overhangs at the front and on the open (left) side
        let (rx0, rx1) = (x0 - 0.12, x1);
        self.lean_roof(f, T_SLATE, rx0, z0, rx1, ze, yh, yl);
        let (tu, tv) = tile_m(T_SLATE);
        let vl = (ze - z0).hypot(yh - yl) / tv;
        let dy = 0.05;
        self.p.tex(T_SLATE).quad([f.v(rx0, yh - dy, z0), f.v(rx1, yh - dy, z0), f.v(rx1, yl - dy, ze), f.v(rx0, yl - dy, ze)], [(rx0 / tu, 0.0), (rx1 / tu, 0.0), (rx1 / tu, vl), (rx0 / tu, vl)]);
        // fascia board along the eaves, and the lead flashing where it meets the house
        self.cbox(f, 0x3d3833, rx0, ze - 0.03, rx1, ze, yl - 0.16, yl + 0.01);
        self.cbox(f, 0x62676b, rx0, z0, rx1, z0 + 0.16, yh - 0.05, yh + 0.05);
        // the roof's two ends, its thickness
        let e = |x: f32| [f.v(x, yh - dy, z0), f.v(x, yl - dy, ze), f.v(x, yl, ze), f.v(x, yh, z0)];
        let [a, b, c, d] = e(rx0);
        self.p.col(0x3d3833).quad([a, b, c, d], [(0.0, 0.0); 4]);
        let [a, b, c, d] = e(rx1);
        self.p.col(0x3d3833).quad([d, c, b, a], [(0.0, 0.0); 4]);
    }

    /// A planked yard door in the back wall at local x = `gx` (the wall's line at z = `zb`, the
    /// yard on the low-z side): timber posts either side of the opening and a head under the
    /// coping, six vertical boards set back in the wall, two ledges on the yard side and a latch
    /// on the alley side.
    fn yard_gate(&mut self, f: &F, gx: f32, zb: f32, col: u32) {
        let shade = |c: u32, k: f32| {
            let ch = |s: u32| ((((c >> s) & 0xff) as f32 * k).min(255.0) as u32) << s;
            ch(16) | ch(8) | ch(0)
        };
        let frame = shade(col, 0.7);
        for (a, b) in [(gx - 0.46, gx - 0.4), (gx + 0.4, gx + 0.46)] {
            self.cbox(f, frame, a, zb - 0.11, b, zb + 0.11, -0.1, 1.84);
        }
        self.cbox(f, frame, gx - 0.46, zb - 0.11, gx + 0.46, zb + 0.11, 1.8, 1.9);
        let bw = 0.8 / 6.0;
        for k in 0..6 {
            let a = gx - 0.4 + k as f32 * bw;
            let c = shade(col, if k % 2 == 0 { 1.0 } else { 0.86 });
            self.cbox(f, c, a + 0.004, zb - 0.01, a + bw - 0.004, zb + 0.03, 0.03, 1.79);
        }
        for y in [0.3f32, 1.42] {
            self.cbox(f, frame, gx - 0.38, zb - 0.045, gx + 0.38, zb - 0.01, y, y + 0.12);
        }
        self.cbox(f, 0x1c1c1e, gx - 0.33, zb + 0.03, gx - 0.25, zb + 0.06, 1.0, 1.05);
    }

    /// A block of `n` council houses under one hipped roof: a pair of semis (2) or a short
    /// terrace (4), 6 m a house, 7.5 m deep, the front at local z = 0, with their front
    /// gardens, paths and gates, and back gardens `back` deep with fences, sheds and washing.
    fn council_block(&mut self, f: &F, x: f32, back: f32, n: usize) {
        let w = 6.0 * n as f32;
        let base = self.level(f, x, 0.0, x + w, 7.5);
        self.lifted(base, |g| g.council_block0(f, x, back, n));
    }
    fn council_block0(&mut self, f: &F, x: f32, back: f32, n: usize) {
        const D: f32 = 7.5;
        const H: f32 = 5.4;
        let w = 6.0 * n as f32;
        let style = self.rng.idx(2);
        let slot = if style == 0 { F_SEMI_A } else { F_SEMI_B };
        for k in 0..n {
            let (x0, x1) = (x + k as f32 * 6.0, x + (k + 1) as f32 * 6.0);
            // doors in pairs, back to back where two houses meet
            let flip = k % 2 == 0;
            self.fac(f, slot, (x1, 0.0), (x0, 0.0), 0.0, H, !flip);
            self.fac(f, F_SEMI_BACK, (x0, D), (x1, D), 0.0, H, flip);
            // door canopy and step
            let dx = if flip { x1 - 1.12 } else { x0 + 1.12 };
            self.cbox(f, 0xb9b5aa, dx - 0.75, -0.8, dx + 0.75, 0.0, 2.2, 2.32);
            self.cbox(f, 0x8f8b82, dx - 0.6, -0.5, dx + 0.6, 0.0, 0.1, 0.25);
            // front garden
            self.top(f, T_CONCRETE, dx - 0.5, -5.2, dx + 0.5, -0.5, 0.125);
            let b = self.rng.idx(3);
            let (ga, gb) = if flip { (x0, dx - 0.6) } else { (dx + 0.6, x1) };
            self.boundary(f, b, ga, -5.3, gb, -5.3, true);
            let (ha, hb) = if flip { (dx + 0.6, x1) } else { (x0, dx - 0.6) };
            if hb - ha > 0.3 {
                self.boundary(f, b, ha, -5.3, hb, -5.3, true);
            }
            if self.rng.chance(0.35) {
                self.dish(f, if flip { x0 + 0.5 } else { x1 - 0.5 }, H - 0.8, 0.0);
            }
            // back garden bits: a shed at the bottom, the washing out
            let gx = (x0 + x1) / 2.0;
            if self.rng.chance(0.55) && back > 4.5 {
                let (sx, sz) = (if flip { x1 - 2.4 } else { x0 + 0.4 }, D + back - 2.4);
                let sb = self.level(f, sx, sz, sx + 2.0, sz + 1.8);
                self.lifted(sb, |g| {
                    g.boxw(f, T_FENCE, sx, sz, sx + 2.0, sz + 1.8, 0.0, 2.0);
                    g.slab(f, T_FELT, sx - 0.1, sz - 0.1, sx + 2.1, sz + 1.9, 2.0);
                    // solid: a car driven down the garden stops at it (it stood wedged in it);
                    // what is seen past it is as it was (`garden_fence`)
                    g.coll(f, sx, sz, sx + 2.0, sz + 1.8, 2.0, false);
                });
            }
            if self.rng.chance(0.6) && back > 8.0 {
                self.washing(f, (gx - 1.8, D + 4.0), (gx + 1.8, D + 6.5), 1.9);
            }
            self.top(f, T_PAVE, x0 + 0.6, D, x1 - 0.6, D + 2.4, 0.125);
            if k > 0 {
                // the fence between the front gardens, and between the back gardens
                self.boundary(f, 2, x0, -5.3, x0, 0.0, true);
                self.garden_fence(f, x0, D + 2.4, D + back);
            }
        }
        let side = if style == 0 { T_BRICK } else { T_PEBBLE };
        self.wall(f, side, (x, 0.0), (x, D), 0.0, 2.65);
        self.wall(f, T_PEBBLE, (x, 0.0), (x, D), 2.65, H);
        self.wall(f, side, (x + w, D), (x + w, 0.0), 0.0, 2.65);
        self.wall(f, T_PEBBLE, (x + w, D), (x + w, 0.0), 2.65, H);
        self.hip_roof(f, T_PANTILE, x, 0.0, x + w, D, H, 2.5, 0.35);
        for k in (2..=n).step_by(2) {
            self.chimney(f, x + 6.0 * (k as f32 - 1.0), D * 0.5, H + 1.9, H + 3.5, T_BRICK);
        }
        // the outer garden fences, down to the bottom of the gardens
        self.garden_fence(f, x, D, D + back);
        self.garden_fence(f, x + w, D, D + back);
        self.coll(f, x, 0.0, x + w, D, H + 2.5, true);
    }

    /// A tall fence down the side of a back garden at local `x`, from `z0` to `z1`: solid to a
    /// car or a body (cars drove through the panels from garden to garden), but no change to
    /// who sees whom across the gardens (no line of sight is cut by it, as before).
    fn garden_fence(&mut self, f: &F, x: f32, z0: f32, z1: f32) {
        self.boundary(f, 3, x, z0, x, z1, false);
        // (in lengths of 8 m or less, each as high as the fence over the ground under it, as
        // the fence is drawn)
        let n = ((z1 - z0) / 8.0).ceil().max(1.0) as usize;
        for k in 0..n {
            let (a, b) = (z0 + (z1 - z0) * k as f32 / n as f32, z0 + (z1 - z0) * (k + 1) as f32 / n as f32);
            self.gcoll(f, x - 0.04, a, x + 0.04, b, 1.9, false);
        }
    }

    /// A row of lock-up garages behind a concrete apron, the doors facing the road: the
    /// council's garage court. `n` garages of 3 m.
    fn garages(&mut self, f: &F, n: usize) {
        let w = 3.0 * n as f32;
        let base = self.level(f, 0.0, 0.0, w, 14.0);
        self.lifted(base, |g| {
            g.top(f, T_CONCRETE, -0.5, 0.0, w + 0.5, 8.0, 0.1);
            // the ends and the back; the front, with the doors, after
            g.wall(f, T_BRICK, (0.0, 8.0), (0.0, 14.0), 0.0, 2.4);
            g.wall(f, T_BRICK, (0.0, 14.0), (w, 14.0), 0.0, 2.4);
            g.wall(f, T_BRICK, (w, 14.0), (w, 8.0), 0.0, 2.4);
            g.slab(f, T_FELT, -0.15, 7.85, w + 0.15, 14.15, 2.4);
            let doors: Vec<(f32, f32)> = (0..n).map(|k| (k as f32 * 3.0 + 0.35, k as f32 * 3.0 + 2.65)).collect();
            for _ in 0..n {
                // (the doors once took their colour from here: drawn still, so that what is built
                // after them in the tile comes out as it did)
                g.rng.idx(5);
            }
            g.garage_front(f, T_BRICK, w, 8.0, 2.4, &doors);
            g.coll(f, 0.0, 8.0, w, 14.0, 2.6, true);
        });
    }

    /// The front of a row of lock-ups, from x = 0 to `w` along z = `z` and facing -z, `h` high in
    /// brick `t`: piers and a course over each door opening `(x0, x1)`, the door set back in it
    /// between brick reveals. Each door is one of `tex::garage`'s, chosen by where it stands (a
    /// steel up-and-over door gets its T-handle, a timber pair its padlock).
    fn garage_front(&mut self, f: &F, t: usize, w: f32, z: f32, h: f32, doors: &[(f32, f32)]) {
        use crate::tex::garage::{door_for, door_uv, kind, Kind, DOORS, DOOR_H, HANDLE_Y};
        const SET: f32 = 0.1;
        let (tu, tv) = tile_m(t);
        let mut last = DOORS;
        // a piece of the face, its brick running on from x = w (where `wall` would start it)
        let face = |g: &mut Gen, x0: f32, x1: f32, y0: f32| {
            let (ua, ub, va, vb) = ((w - x1) / tu, (w - x0) / tu, (h - y0) / tv, 0.0);
            g.p.tex(t).quad([f.v(x1, y0, z), f.v(x0, y0, z), f.v(x0, h, z), f.v(x1, h, z)], [(ua, va), (ub, va), (ub, vb), (ua, vb)]);
        };
        let mut x = 0.0;
        for &(x0, x1) in doors {
            if x0 > x {
                face(self, x, x0, 0.0);
                self.plinth(f, (x0, z), (x, z), 0.0);
            }
            face(self, x0, x1, DOOR_H);
            // the reveals and the soffit
            self.wall(f, t, (x0, z + SET), (x0, z), 0.0, DOOR_H);
            self.wall(f, t, (x1, z), (x1, z + SET), 0.0, DOOR_H);
            self.p.tex(t).quad([f.v(x0, DOOR_H, z), f.v(x1, DOOR_H, z), f.v(x1, DOOR_H, z + SET), f.v(x0, DOOR_H, z + SET)], [(x0 / tu, 0.0), (x1 / tu, 0.0), (x1 / tu, SET / tv), (x0 / tu, SET / tv)]);
            // the door
            let (zd, xc) = (z + SET, (x0 + x1) * 0.5);
            let (wx, wz) = f.p(xc, zd);
            let mut i = door_for(wx, wz);
            if i == last {
                // (never the same door twice side by side)
                i = (i + 1) % DOORS;
            }
            last = i;
            let (u0, v0, u1, v1) = door_uv(i);
            self.p.tex(T_GARAGE_DOOR).quad([f.v(x1, 0.0, zd), f.v(x0, 0.0, zd), f.v(x0, DOOR_H, zd), f.v(x1, DOOR_H, zd)], [(u0, v1), (u1, v1), (u1, v0), (u0, v0)]);
            self.plinth(f, (x1, zd), (x0, zd), 0.0);
            if kind(i) == Kind::Timber {
                // a padlock on the hasp
                self.cbox(f, 0x8a7438, xc - 0.025, zd - 0.03, xc + 0.025, zd - 0.008, HANDLE_Y, HANDLE_Y + 0.06);
            } else {
                // the T-handle: a stem out of the lock and the bar across it
                self.cbox(f, 0x8c8e8a, xc - 0.011, zd - 0.045, xc + 0.011, zd, HANDLE_Y - 0.011, HANDLE_Y + 0.011);
                self.cbox(f, 0x8c8e8a, xc - 0.075, zd - 0.06, xc + 0.075, zd - 0.04, HANDLE_Y - 0.012, HANDLE_Y + 0.012);
            }
            x = x1;
        }
        if w > x {
            face(self, x, w, 0.0);
            self.plinth(f, (w, z), (x, z), 0.0);
        }
    }

    /// Point block of council flats.
    fn tower(&mut self, f: &F, floors: usize) {
        let base = self.level(f, 0.0, 0.0, 24.0, 18.0);
        self.lifted(base, |g| g.tower0(f, floors));
    }
    fn tower0(&mut self, f: &F, floors: usize) {
        let (bx, bz) = (4usize, 3usize);
        let (w, d) = (bx as f32 * 6.0, bz as f32 * 6.0);
        let base = 3.2;
        let cols: Vec<usize> = (0..2 * (bx + bz)).map(|_| if self.rng.chance(0.4) { F_TOWER_B } else { F_TOWER_A }).collect();
        self.tower_tags(f, w, d);
        for fl in 0..=floors {
            let (y0, y1) = if fl == 0 { (0.0, base) } else { (base + (fl - 1) as f32 * 2.8, base + fl as f32 * 2.8) };
            for b in 0..bx {
                let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
                let (s0, s1) = if fl == 0 { (F_TOWER_BASE, F_TOWER_BASE) } else { (cols[b], cols[bx + b]) };
                self.fac(f, s0, (x1, 0.0), (x0, 0.0), y0, y1, fl == 0 && b % 2 == 1);
                self.fac(f, s1, (x0, d), (x1, d), y0, y1, false);
            }
            for b in 0..bz {
                let (z0, z1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
                let (s0, s1) = if fl == 0 { (F_TOWER_BASE, F_TOWER_BASE) } else { (cols[2 * bx + b], cols[2 * bx + bz + b]) };
                self.fac(f, s0, (0.0, z0), (0.0, z1), y0, y1, false);
                self.fac(f, s1, (w, z1), (w, z0), y0, y1, false);
            }
        }
        let h = base + floors as f32 * 2.8;
        self.slab(f, T_FELT, 0.0, 0.0, w, d, h);
        for (x0, z0, x1, z1) in [(-0.1, -0.1, w + 0.1, 0.2), (-0.1, d - 0.2, w + 0.1, d + 0.1), (-0.1, 0.2, 0.2, d - 0.2), (w - 0.2, 0.2, w + 0.1, d - 0.2)] {
            self.cbox(f, 0x8d8b84, x0, z0, x1, z1, h - 0.1, h + 0.9);
        }
        self.boxw(f, T_PANEL, w / 2.0 - 4.0, d / 2.0 - 3.0, w / 2.0 + 4.0, d / 2.0 + 3.0, h, h + 3.2);
        self.slab(f, T_FELT, w / 2.0 - 4.0, d / 2.0 - 3.0, w / 2.0 + 4.0, d / 2.0 + 3.0, h + 3.2);
        let (ax, az) = f.p(w / 2.0 + 2.0, d / 2.0);
        self.p.col(0x6a6e73).prism(&tr(ax, h + 3.2, az), 0.12, 0.04, 8.0, 5, false);
        self.p.glow(0xff3030).cuboid(v3(ax, h + 11.3, az), v3(0.3, 0.3, 0.3));
        // entrance canopy
        self.cbox(f, 0x8d8b84, w / 2.0 - 3.0, -2.2, w / 2.0 + 3.0, 0.0, 2.9, 3.1);
        self.coll(f, 0.0, 0.0, w, d, h + 3.2, true);
    }

    /// The tags round the foot of a tower block `w` x `d`: on a few of the ground floor's bays,
    /// picked by where each bay is, never two bays side by side (round the corners too) and never
    /// the same tag twice on one block. (The bays' own texture, `F_TOWER_BASE`, painted the same
    /// "NE" on every one.)
    fn tower_tags(&mut self, f: &F, w: f32, d: f32) {
        // the bays round the block from the front's left end as it is seen, each left to right
        let mut ring: Vec<((f32, f32), (f32, f32))> = vec![];
        let (nx, nz) = ((w / 6.0).round() as usize, (d / 6.0).round() as usize);
        ring.extend((0..nx).rev().map(|b| ((b as f32 * 6.0 + 6.0, 0.0), (b as f32 * 6.0, 0.0))));
        ring.extend((0..nz).map(|b| ((0.0, b as f32 * 6.0), (0.0, b as f32 * 6.0 + 6.0))));
        ring.extend((0..nx).map(|b| ((b as f32 * 6.0, d), (b as f32 * 6.0 + 6.0, d))));
        ring.extend((0..nz).rev().map(|b| ((w, b as f32 * 6.0 + 6.0), (w, b as f32 * 6.0))));
        let key = |&(a, b): &((f32, f32), (f32, f32))| spot_key(f, (a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, 4105);
        let tagged = |h: u32| h % 100 < 32;
        let first = ring.first().map_or(false, |r| tagged(key(r)));
        let (mut was, mut used) = (false, vec![]);
        for (k, bay) in ring.iter().enumerate() {
            let h = key(bay);
            if was || !tagged(h) || (k + 1 == ring.len() && first) {
                was = false;
                continue;
            }
            let mut i = ((h / 100) % decals::TAGS as u32) as usize;
            while used.contains(&i) {
                i = (i + 1) % decals::TAGS;
            }
            used.push(i);
            was = true;
            let scale = 0.75 + ((h >> 12) % 30) as f32 / 100.0;
            let half = 0.95 * scale + 0.15;
            let along = half + ((h >> 16) % 100) as f32 / 100.0 * (6.0 - 2.0 * half);
            self.graffiti(f, bay.0, bay.1, along, 0.3 + ((h >> 24) % 50) as f32 / 100.0, i, scale);
        }
    }

    /// Deck-access maisonette slab.
    fn deck_flats(&mut self, f: &F, bays: usize, floors: usize) {
        let base = self.level(f, 0.0, 0.0, bays as f32 * 6.0 + 4.0, 9.0);
        self.lifted(base, |g| g.deck_flats0(f, bays, floors));
    }
    fn deck_flats0(&mut self, f: &F, bays: usize, floors: usize) {
        let (w, d) = (bays as f32 * 6.0, 9.0);
        for fl in 0..floors {
            let (y0, y1) = (fl as f32 * 2.8, (fl + 1) as f32 * 2.8);
            for b in 0..bays {
                let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
                self.fac(f, F_FLATS, (x1, 0.0), (x0, 0.0), y0, y1, b % 2 == 1);
                self.fac(f, F_SHOP_UP_B, (x0, d), (x1, d), y0, y1, b % 2 == 1);
            }
        }
        let h = floors as f32 * 2.8;
        self.wall(f, T_BRICK_BUFF, (0.0, 0.0), (0.0, d), 0.0, h);
        self.wall(f, T_BRICK_BUFF, (w, d), (w, 0.0), 0.0, h);
        self.flat_roof(f, 0x8d8b84, 0.0, 0.0, w, d, h, 0.3);
        self.roof_plant(f, 0.0, 0.0, w, d, h);
        // stair tower
        self.boxw(f, T_PANEL, w, 1.5, w + 4.0, 7.5, 0.0, h + 2.0);
        self.slab(f, T_FELT, w, 1.5, w + 4.0, 7.5, h + 2.0);
        self.coll(f, 0.0, 0.0, w + 4.0, d, h + 2.0, true);
    }

    fn garage_row(&mut self, f: &F, units: usize, graffiti_back: bool) {
        let base = self.level(f, 0.0, 0.0, units as f32 * 10.4, 5.5);
        self.lifted(base, |g| g.garage_row0(f, units, graffiti_back));
    }
    fn garage_row0(&mut self, f: &F, units: usize, graffiti_back: bool) {
        let w = units as f32 * 10.4;
        // four lock-ups to a 10.4 m unit
        let doors: Vec<(f32, f32)> = (0..units * 4).map(|k| (k / 4) as f32 * 10.4 + 0.15 + (k % 4) as f32 * 2.6).map(|x| (x, x + 2.3)).collect();
        self.garage_front(f, T_BRICK_BUFF, w, 0.0, 2.6, &doors);
        if graffiti_back {
            let n = (w / 6.0).round().max(1.0) as usize;
            for k in 0..n {
                let (x0, x1) = (k as f32 * w / n as f32, (k + 1) as f32 * w / n as f32);
                self.fac(f, if k % 2 == 0 { F_GRAFF_A } else { F_GRAFF_B }, (x0, 5.5), (x1, 5.5), 0.0, 2.6, false);
            }
        } else {
            self.wall(f, T_BRICK_BUFF, (0.0, 5.5), (w, 5.5), 0.0, 2.6);
        }
        self.wall(f, T_BRICK_BUFF, (0.0, 0.0), (0.0, 5.5), 0.0, 2.6);
        self.wall(f, T_BRICK_BUFF, (w, 5.5), (w, 0.0), 0.0, 2.6);
        self.flat_roof(f, 0x55524c, -0.05, -0.1, w + 0.05, 5.55, 2.6, 0.12);
        self.coll(f, 0.0, 0.0, w, 5.5, 2.7, true);
    }

    /// Parade of shops with flats over, its fronts in the order of `shops` (`shopfronts.rs`)
    /// from a place of its own in the list.
    /// `first`: the shop in the first bay, when it matters which.
    fn parade(&mut self, f: &F, bays: usize, uppers: usize, first: Option<usize>, shops: &'static [usize]) {
        let base = self.level(f, 0.0, 0.0, bays as f32 * 6.0, 10.0);
        let mut slots = vec![];
        self.lifted(base, |g| slots = g.parade0(f, bays, uppers, first, shops));
        self.parade_backs(f, bays);
        self.shop_extras(f, base, &slots);
    }
    fn parade0(&mut self, f: &F, bays: usize, uppers: usize, first: Option<usize>, shops: &[usize]) -> Vec<usize> {
        let (w, d) = (bays as f32 * 6.0, 10.0);
        let h = 3.6 + uppers as f32 * 3.0;
        let mut start = self.rng.idx(shops.len());
        // a shop put in the first bay is not followed by one that may not stand beside it (the
        // same front again, or a second takeaway: `shopfronts::neighbours_ok`)
        if let Some(s) = first {
            while bays > 1 && !shopfronts::neighbours_ok(s, shops[(start + 1) % shops.len()]) {
                start += 1;
            }
        }
        let mut slots = Vec::with_capacity(bays);
        for b in 0..bays {
            let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
            let s = match first {
                Some(s) if b == 0 => s,
                _ => shops[(start + b) % shops.len()],
            };
            slots.push(s);
            self.fac(f, s, (x1, 0.0), (x0, 0.0), 0.0, 3.6, false);
            #[cfg(test)]
            {
                let (c, o) = (f.p((x0 + x1) * 0.5, 0.0), f.p((x0 + x1) * 0.5, -1.0));
                FRONTS.lock().unwrap().push((c.0, c.1, o.0 - c.0, o.1 - c.1, s));
            }
            for u in 0..uppers {
                let (y0, y1) = (3.6 + u as f32 * 3.0, 3.6 + (u + 1) as f32 * 3.0);
                // (which flats have the buff brick and a light on, by where they are)
                let up = if spot_key(f, x0 + 3.0, y0, 4101) % 3 == 0 { F_SHOP_UP_B } else { F_SHOP_UP_A };
                self.fac(f, up, (x1, 0.0), (x0, 0.0), y0, y1, b % 2 == 1);
                self.fac(f, F_SHOP_UP_B, (x0, d), (x1, d), y0, y1, b % 2 == 0);
            }
            if s == F_SHOP_SHUT {
                self.empty_shop(f, x0, x1);
            }
        }
        // a flat to let over the shops now and then, never more than one a parade, and none over
        // a parade that has an empty shop to let already
        let key = spot_key(f, 0.0, 0.0, 4102);
        if uppers > 0 && !slots.contains(&F_SHOP_SHUT) && (key % 100) < (bays as u32 * 12).min(50) {
            let b = (key / 100) as usize % bays;
            let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
            let i = pick_board(key / 997, false);
            self.agent_board(f, (x1, 0.0), (x0, 0.0), 3.0, 3.6 + 3.0 - 1.72, i);
        }
        self.wall(f, T_BRICK, (0.0, d), (w, d), 0.0, 3.6);
        self.wall(f, T_BRICK, (0.0, 0.0), (0.0, d), 0.0, h);
        self.wall(f, T_BRICK, (w, d), (w, 0.0), 0.0, h);
        self.flat_roof(f, 0x8a877f, 0.0, 0.0, w, d, h, 0.35);
        // the flats' chimney stacks on the party walls, and the vents
        for b in (0..=bays).step_by(2) {
            let x = (b as f32 * 6.0).clamp(0.6, w - 0.6);
            self.chimney(f, x, d * 0.62, h - 0.2, h + 1.4, T_BRICK);
        }
        self.roof_plant(f, 0.0, 0.0, w, d, h);
        // concrete canopy over the pavement
        self.cbox(f, 0x9a978f, -0.2, -2.2, w + 0.2, 0.0, 3.5, 3.68);
        self.coll(f, 0.0, 0.0, w, d, h + 0.3, true);
        slots
    }

    /// An empty shop (`F_SHOP_SHUT`) in the bay from `x0` to `x1` of a parade's front: an
    /// agent's board on its blank fascia, and as often as not a tag or two on the shutter, each
    /// picked by where the shop is.
    fn empty_shop(&mut self, f: &F, x0: f32, x1: f32) {
        let key = spot_key(f, (x0 + x1) * 0.5, 0.0, 4103);
        let (a, b) = ((x1, 0.0), (x0, 0.0));
        self.agent_board(f, a, b, 2.2 + (key % 5) as f32 * 0.4, 2.9, pick_board(key / 5, true));
        let n = (key / 600) % 3;
        let mut last = usize::MAX;
        for k in 0..n {
            let h = hash(key as i32, k as i32, 4104);
            let mut i = (h % decals::TAGS as u32) as usize;
            if i == last {
                i = (i + 1) % decals::TAGS;
            }
            last = i;
            let scale = 0.6 + ((h >> 8) % 30) as f32 / 100.0;
            let along = 0.4 + 0.95 * scale + k as f32 * 2.4 + ((h >> 16) % 100) as f32 / 100.0 * 1.2;
            self.graffiti(f, a, b, along.min(5.7 - 0.95 * scale), 0.3 + ((h >> 24) % 60) as f32 / 100.0, i, scale);
        }
    }

    /// The yard doors and bins behind a parade, each on the ground where it stands: the parade
    /// stands on the highest ground of its footprint, and where the back is lower (a shop's back
    /// on a side street) its doors hung on the wall and its bins floated head high off the flags.
    fn parade_backs(&mut self, f: &F, bays: usize) {
        let d = 10.0;
        for b in 0..bays {
            let x = b as f32 * 6.0 + 2.0;
            let y = self.level(f, x, d, x + 1.0, d + 0.06);
            self.lifted(y, |g| g.cbox(f, 0x3d4a57, x, d, x + 1.0, d + 0.06, 0.0, 2.0));
            if self.rng.chance(0.5) {
                let bc = [0x2f5a3a, 0x33363a, 0x8a3028][self.rng.idx(3)];
                let y = self.level(f, x + 2.0, d + 0.2, x + 3.2, d + 1.0);
                self.lifted(y, |g| g.cbox(f, bc, x + 2.0, d + 0.2, x + 3.2, d + 1.0, 0.0, 1.2));
            }
        }
    }

    /// A cell block of `BLENDSWAP_PRISON` (47 m by 45 m, its entrance tower 15.8 m high, the wing
    /// behind it 9.4 m) centred on (`cx`, `cz`), its front, with the tower and the barred cell
    /// windows, facing as a frame of `rot` does (`F::new`).
    fn prison_wing(&mut self, cx: f32, cz: f32, rot: u8) {
        let (w, d) = (47.0, 45.0);
        let (dx, dz) = F::new(0.0, 0.0, rot).p(w / 2.0, d / 2.0);
        let f = F::new(cx - dx, cz - dz, rot);
        let base = self.level(&f, 0.0, 0.0, w, d);
        self.lifted(base, |g| {
            // the model's front is its +z: a half turn puts it to the frame's -z
            g.model0(PropModel::BsPrison, cx, cz, f.yaw() + PI);
            g.coll(&f, 0.0, 0.0, w, d, 9.4, true);
        });
    }

    /// An industrial shed of `bays` 12 m units, `d` deep; `tags`: a tag now and then on the
    /// brick under the cladding (not on a farm's).
    fn shed(&mut self, f: &F, bays: usize, d: f32, tags: bool) {
        let base = self.level(f, 0.0, 0.0, bays as f32 * 12.0, d);
        self.lifted(base, |g| g.shed0(f, bays, d, tags));
    }
    fn shed0(&mut self, f: &F, bays: usize, d: f32, tags: bool) {
        let w = bays as f32 * 12.0;
        let mut last = usize::MAX;
        for b in 0..bays {
            let (a, e) = (((b + 1) as f32 * 12.0, 0.0), (b as f32 * 12.0, 0.0));
            self.fac(f, F_IND, a, e, 0.0, 6.0, b % 2 == 1);
            // (the unit's texture painted the same "DAZ" on every one: V43) a tag on the brick
            // left of the roller door on about one unit in three, by where it is, never the same
            // as the unit's beside it
            let h = spot_key(f, b as f32 * 12.0 + 6.0, 0.0, 4106);
            if tags && h % 100 < 35 {
                let mut i = ((h / 100) % decals::TAGS as u32) as usize;
                if i == last {
                    i = (i + 1) % decals::TAGS;
                }
                last = i;
                let scale = 0.55 + ((h >> 12) % 20) as f32 / 100.0;
                // the space left of the door as the texture is painted (`industrial`), mirrored on
                // the flipped units
                let x = 0.3 + 0.95 * scale + ((h >> 16) % 100) as f32 / 100.0 * (3.4 - 0.6 - 1.9 * scale);
                let along = if b % 2 == 1 { 12.0 - x } else { x };
                self.graffiti(f, a, e, along, 0.2 + ((h >> 24) % 30) as f32 / 100.0, i, scale);
            } else {
                last = usize::MAX;
            }
        }
        // one shed in three has gone to rust (by where it stands: no draw from the generator)
        let (sx, sz) = f.p(0.0, 0.0);
        let sheet = if crate::math::hash(sx as i32, sz as i32, 311) % 3 == 0 { T_CORRUG_RUST } else { T_CORRUG };
        self.wall(f, sheet, (0.0, 0.0), (0.0, d), 0.0, 6.0);
        self.wall(f, sheet, (0.0, d), (w, d), 0.0, 6.0);
        self.wall(f, sheet, (w, d), (w, 0.0), 0.0, 6.0);
        // ridge runs front to back on big sheds: build the roof in a frame turned a quarter
        self.gable_roof(f, sheet, sheet, 0.0, 0.0, w, d, 6.0, 2.2, 0.2);
        self.coll(f, 0.0, 0.0, w, d, 8.2, true);
    }

    /// Run of railings (alpha-cut texture) following the ground, optionally solid.
    fn railing(&mut self, f: &F, a: (f32, f32), b: (f32, f32), h: f32, solid: bool) {
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        let n = (len / 8.0).ceil().max(1.0) as usize;
        let l = self.lift;
        // (a length that would stand across a road's carriageway is left out, so that a street
        // laid out over the edge of a named place's site runs on through its fence: Langrigg
        // School's stood across Moss Road and Gasworks Road, `graph::site_paving`)
        let net = crate::roads::net();
        let on_road = |p: (f32, f32)| {
            let (x, z) = f.p(p.0, p.1);
            net.clearance([x, z], |e| e.class.traffic(), |c| c.half()) < 0.3
        };
        let piece = |k: usize| {
            let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            ((a.0 + (b.0 - a.0) * s0, a.1 + (b.1 - a.1) * s0), (a.0 + (b.0 - a.0) * s1, a.1 + (b.1 - a.1) * s1))
        };
        let cut: Vec<bool> = (0..n).map(|k| {
            let (pa, pb) = piece(k);
            on_road(pa) || on_road(pb) || on_road(((pa.0 + pb.0) * 0.5, (pa.1 + pb.1) * 0.5))
        }).collect();
        let gap = cut.iter().any(|c| *c);
        for k in 0..n {
            let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
            let (pa, pb) = piece(k);
            if cut[k] {
                continue;
            }
            let (ya, yb) = (self.gy(f, pa.0, pa.1) - l + 0.05, self.gy(f, pb.0, pb.1) - l + 0.05);
            let (ua, ub) = ((len * s0 / 2.0).round(), (len * s1 / 2.0).round().max((len * s0 / 2.0).round() + 1.0));
            let q = [f.v(pa.0, ya, pa.1), f.v(pb.0, yb, pb.1), f.v(pb.0, yb + h, pb.1), f.v(pa.0, ya + h, pa.1)];
            self.p.tex(T_RAIL).quad2(q, [(ua, 1.0), (ub, 1.0), (ub, 0.0), (ua, 0.0)]);
            if solid && gap {
                self.gcoll(f, pa.0.min(pb.0) - 0.08, pa.1.min(pb.1) - 0.08, pa.0.max(pb.0) + 0.08, pa.1.max(pb.1) + 0.08, h, false);
            }
        }
        if solid && !gap {
            self.gcoll(f, a.0.min(b.0) - 0.08, a.1.min(b.1) - 0.08, a.0.max(b.0) + 0.08, a.1.max(b.1) + 0.08, h, false);
        }
    }

    /// Bow-top wagon with a piebald cob grazing beside it.
    fn vardo(&mut self, x: f32, z: f32) {
        let base = ground_y(x, z);
        self.lifted(base, |g| g.vardo0(x, z));
    }
    fn vardo0(&mut self, x: f32, z: f32) {
        // the model is built in Blender (assets/vardo.py): origin under the middle of the bed,
        // +x towards the shafts
        let m = tr(x + 1.6, 0.0, z);
        for part in crate::meshgen::vardo_models() {
            self.p.tex(T_VARDO).append(&part.geo, &m);
        }
        let f = F::new(x, z, 0);
        self.coll(&f, -0.3, -1.15, 4.4, 1.15, 3.2, true);
        // hearth: fire ring, kettle iron and water jack
        self.coll(&f, 4.2, -2.6, 5.6, -1.0, 1.2, false);
        self.horse(HorseSpot { x: x + 7.5, z: z + 4.5, yaw: 2.4, coat: 0, marks: crate::coats::Marks::NONE, scale: 1.0, roam: 0.0, home: true, mare: false });
    }
    /// A tethered horse: the animal itself is an animated model drawn by the renderer; here it
    /// gets its place, something solid to bump into, and the tether peg.
    /// Moves a spot out from under any tree already planted in this cell.
    fn clear_of_trees(&self, mut x: f32, mut z: f32) -> (f32, f32) {
        for _ in 0..4 {
            let Some(&(tx, tz)) = self.trees.iter().find(|t| (t.0 - x).hypot(t.1 - z) < TREE_CLEAR) else { break };
            let (dx, dz) = (x - tx, z - tz);
            let d = dx.hypot(dz);
            let (ux, uz) = if d > 0.05 { (dx / d, dz / d) } else { (1.0, 0.0) };
            x = tx + ux * (TREE_CLEAR + 0.2);
            z = tz + uz * (TREE_CLEAR + 0.2);
        }
        (x, z)
    }
    fn horse(&mut self, mut spot: HorseSpot) {
        /// From the home stake to the foot of the wagon's steps: (-4.5, -6.1) m.
        const HOME_STAKE_YAW: f32 = -2.5059;
        (spot.x, spot.z) = self.clear_of_trees(spot.x, spot.z);
        let (x, z) = (spot.x, spot.z);
        let base = ground_y(x, z);
        self.c.horses.push(spot);
        let home = spot.home;
        self.lifted(base, |g| {
            g.c.colliders.push(Collider { min_x: x - 0.9, max_x: x + 0.9, min_z: z - 0.9, max_z: z + 0.9, h: 1.8, los: false });
            if home {
                // his cob's: an iron stake with its ring and knot (assets/props.py `tether`), the
                // knot's lead turned towards the wagon's steps (02-the-green lays the cut rope
                // that way from it)
                g.model0_part(PropModel::Tether, "stake", x + 2.4, z + 1.6, HOME_STAKE_YAW);
            } else {
                g.p.col(0x6b5236).prism(&tr(x + 2.4, -0.1, z + 1.6), 0.035, 0.03, 0.45, 6, true);
            }
        });
    }
    /// A horse loose in a field: it wanders, so it has no fixed collider (animals.rs keeps people
    /// from walking through it).
    fn loose_horse(&mut self, x: f32, z: f32, roam: f32) {
        let (x, z) = self.clear_of_trees(x, z);
        let (coat, marks) = self.any_coat(x, z);
        let (yaw, scale) = (self.rng.range(0.0, TAU), self.rng.range(0.86, 1.08));
        self.c.horses.push(HorseSpot { x, z, yaw, coat, marks, scale, roam, home: false, mare: false });
    }
    fn tethered(&mut self, x: f32, z: f32) {
        let (coat, marks) = self.any_coat(x, z);
        let (yaw, scale) = (self.rng.range(0.0, TAU), self.rng.range(0.88, 1.06));
        self.horse(HorseSpot { x, z, yaw, coat, marks, scale, roam: 0.0, home: false, mare: false });
    }
    /// A coat and markings for a horse that is nobody in the story: the coat by the cell's own
    /// draw (one, as it always took, so the rest of the cell is built as it was), weighted to
    /// the coloured cobs, and the markings by where it stands.
    fn any_coat(&mut self, x: f32, z: f32) -> (u8, crate::coats::Marks) {
        let coat = crate::coats::pick((self.rng.f() * 16_777_216.0) as u32);
        (coat, crate::coats::Marks::pick(coat, crate::math::hash(x.floor() as i32, z.floor() as i32, 0x0c0b)))
    }

    // ----- roads -----

}

// ---------------------------------------------------------------------------------------------
// Districts
// ---------------------------------------------------------------------------------------------

/// Small thing standing on the ground at (x, z): runs `f` with y = 0 at ground level.
fn on_ground(g: &mut Gen, x: f32, z: f32, f: impl FnOnce(&mut Gen)) {
    g.lifted(ground_y(x, z), f);
}

/// A block of the town centre in a frame centred on the block, its front (local -z) to one road:
/// a parade of shops on the front and another, or a shorter one and a pub, on the back, with the
/// service yard between. `first` picks the shop on the front's first bay.
fn centre_block(g: &mut Gen, c: &F, first: Option<usize>) {
    // (turned with the block's frame at whatever angle it stands: these were square to the map
    // whatever the site's angle, and the Post Office's front parade stood out of its site across
    // the High Street's pavement to the kerb, P26, and its back one across Dorman Street, where
    // the traffic ran into it, P24)
    let sub = |x: f32, z: f32, turn: bool| {
        let f = places::sub(c, x, z);
        if turn { f.turned() } else { f }
    };
    let up = 1 + g.rng.idx(2);
    g.parade(&sub(-24.0, -28.5, false), 8, up, first, &shopfronts::TOWN_SHOPS);
    if g.rng.chance(0.5) {
        let up2 = 1 + g.rng.idx(2);
        g.parade(&sub(24.0, 28.5, true), 8, up2, None, &shopfronts::TOWN_SHOPS);
    } else {
        g.parade(&sub(24.0, 28.5, true), 5, 1, None, &shopfronts::TOWN_SHOPS);
        g.pub_house(&sub(-14.0, 28.5, true), None);
    }
    // service yard between the parades
    g.top(c, T_TARMAC, -32.0, -17.5, 32.0, 17.5, 0.115);
    for k in 0..2 {
        let (x, z) = c.p(-14.0 + k as f32 * 22.0 + g.rng.range(-3.0, 3.0), g.rng.range(-8.0, 8.0));
        // builder's skip
        let ax = c.p(1.0, 0.0);
        let along = (ax.1 - c.oz).abs() > (ax.0 - c.ox).abs();
        on_ground(g, x, z, |g| {
            g.model0(PropModel::Skip, x, z, if along { PI / 2.0 } else { 0.0 });
            let (hx, hz) = if along { (0.95, 1.75) } else { (1.75, 0.95) };
            g.c.colliders.push(Collider { min_x: x - hx, max_x: x + hx, min_z: z - hz, max_z: z + hz, h: 1.6, los: false });
        });
    }
    for k in -2..=2 {
        if g.rng.chance(0.5) {
            let (x, z) = c.p(k as f32 * 9.0, g.rng.range(-3.0, 3.0));
            g.c.parked.push((x, z, c.heading() + PI / 2.0));
        }
    }
    let (x, z) = c.p(-27.0, -26.0);
    g.phone_box(x, z);
    let (x, z) = c.p(6.0, -31.0);
    g.bus_shelter(&places::sub(c, x, z), 0.0, 0.0, false);
    let (x, z) = c.p(30.5, g.rng.range(-14.0, 14.0));
    g.c.pickups.push((x, z));
}

/// The trees on a green: (x, z, height). By hash, so the distant stand-in has the same ones.
pub fn park_trees(ci: i32, cj: i32) -> Vec<(f32, f32, f32)> {
    let (cx, cz) = block_center(ci, cj);
    let home = (ci, cj) == (2, 2);
    (0..12u32)
        .filter_map(|k| {
            let hk = hash(ci, cj, 340 + k);
            let (x, z) = (cx + (hk % 540) as f32 / 10.0 - 27.0, cz + ((hk >> 10) % 540) as f32 / 10.0 - 27.0);
            // clear of the paths, the kick-about pitch and the playground (the wagon at home)
            let clear = (x - cx).abs() >= 3.5 && (z - cz).abs() >= 3.5 && !(x - cx > 2.0 && z - cz > 2.0) && !(x - cx < -2.0 && z - cz < -2.0 && !home) && !(home && x - cx < -8.0 && z - cz < -6.0);
            clear.then(|| (x, z, 7.0 + (hk >> 20) as f32 % 4.0))
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Countryside
// ---------------------------------------------------------------------------------------------

/// Five-bar field gate across a gap in a boundary running along local x.
fn gate(g: &mut Gen, f: &F, x0: f32, x1: f32, z: f32) {
    let base = g.gy(f, (x0 + x1) / 2.0, z);
    g.lifted(base, |g| {
        for k in 0..5 {
            g.cbox(f, 0x8a7a62, x0, z - 0.03, x1, z + 0.03, 0.25 + k as f32 * 0.22, 0.33 + k as f32 * 0.22);
        }
        for x in [x0, x1 - 0.12] {
            g.cbox(f, 0x6b5a44, x, z - 0.07, x + 0.12, z + 0.07, 0.0, 1.35);
        }
    });
}

/// What a country cell is.
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Land {
    Pasture,
    Meadow,
    Crop,
    Wood,
    Pines,
    Moor,
    Farm,
    /// Grass banks with the beck through the middle (only where the plan puts it).
    Beck,
}

pub fn land_of(ci: i32, cj: i32) -> Land {
    if let Some(u) = plan().land(ci, cj) {
        return match u {
            Use::Meadow => Land::Meadow,
            Use::Crop => Land::Crop,
            Use::Wood => Land::Wood,
            Use::Pines => Land::Pines,
            Use::Moor => Land::Moor,
            Use::Farm => Land::Farm,
            Use::Beck => Land::Beck,
            _ => Land::Pasture,
        };
    }
    let (cx, cz) = block_center(ci, cj);
    let rug = ruggedness(cx, cz);
    let h = hash(ci, cj, 51) % 100;
    if rug > 0.5 {
        if h < 22 { Land::Pines } else { Land::Moor }
    } else if rug > 0.28 {
        if h < 45 { Land::Pasture } else if h < 62 { Land::Moor } else if h < 82 { Land::Wood } else { Land::Pines }
    } else if h < 34 {
        Land::Pasture
    } else if h < 52 {
        Land::Meadow
    } else if h < 72 {
        Land::Crop
    } else if h < 92 {
        Land::Wood
    } else {
        Land::Farm
    }
}

/// What goes on in a pasture besides sheep.
#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Pasture {
    Sheep,
    /// Cobs turned out loose.
    Horses,
    /// Men with a running dog: the hare is coursed up the field (and always gets away).
    Coursing,
}

/// The trees in a field's hedges: (side as the hedges are numbered, metres along it from the
/// middle, height). By hash, so the cell and its distant stand-in agree.
pub fn hedge_trees(ci: i32, cj: i32) -> Vec<(usize, f32, f32)> {
    (0..2 + hash(ci, cj, 54) % 4)
        .map(|k| {
            let hk = hash(ci, cj, 55 + k);
            let t = 6.0 + (hk % 22) as f32;
            ((hk >> 8) as usize % 4, if (hk >> 11) % 2 == 0 { t } else { -t }, 8.0 + (hk >> 12) as f32 % 5.0)
        })
        .collect()
}

fn new_gen(ci: i32, cj: i32, kind: CellKind) -> Gen {
    Gen { p: Parts::default(), c: Cell { horses: vec![], sheep: vec![], coursing: vec![], props: vec![], colliders: vec![], parked: vec![], pickups: vec![], kind, obbs: vec![], screens: vec![], keeps: vec![], spill: 0.0 }, rng: Rng(hash(ci, cj, 1)), ci, cj, lift: 0.0, trees: vec![], site: None }
}

pub fn gen_cell(ci: i32, cj: i32) -> (Cell, Parts) {
    graph::gen_tile(ci, cj)
}

fn gen_beach(g: &mut Gen, ci: i32, cj: i32, cz: f32) {
    let z0 = road_z(cj);
    // promenade
    g.gwall(&WORLD, T_CONCRETE, (BEACH0, z0 + 80.0), (BEACH0, z0), -0.3, PAVE_Y);
    g.gwall(&WORLD, T_CONCRETE, (168.0, z0), (168.0, z0 + 80.0), -0.05, PAVE_Y);
    g.top(&WORLD, T_PAVE, 168.0, z0, BEACH0, z0 + 80.0, PAVE_Y);
    // sea wall railings with gaps for the steps down to the sand
    // (the pier stands where `network.txt` puts "Skelby Pier", on whichever tile of the Front
    // that is; the railing opens for it)
    let pz = pier_z().filter(|z| *z >= z0 && *z < z0 + CELL);
    let pier = pz.is_some();
    let mut gaps: Vec<(f32, f32)> = vec![(17.0, 23.0), (57.0, 63.0)];
    if let Some(z) = pz {
        let (a, b) = (z - z0 - 8.2, z - z0 + 8.2);
        gaps.retain(|g| g.1 < a || g.0 > b);
        gaps.push((a, b));
        gaps.sort_by(|x, y| x.0.total_cmp(&y.0));
    }
    let mut at = 0.0f32;
    for (a, b) in gaps.iter().copied().chain(std::iter::once((80.0, 80.0))) {
        if a > at + 0.5 {
            g.railing(&WORLD, (BEACH0 - 0.3, z0 + at.max(0.0)), (BEACH0 - 0.3, z0 + a.min(80.0)), 1.1, true);
        }
        at = b;
    }
    // (on the promenade, half a metre clear of The Front's kerb, which runs a little east of
    // the promenade's own edge here and there)
    let n = crate::roads::net();
    for k in [10.0f32, 40.0, 70.0] {
        let clear = [-0.2f32, 0.2].iter().map(|dz| n.clearance([169.8, z0 + k + dz], |e| e.class.traffic(), |c| c.half())).fold(f32::MAX, f32::min);
        g.lamp(170.0 + (0.45 - clear).max(0.0), z0 + k);
    }
    // seafront shelter
    let spire = places::spire_on_tile(z0);
    if hash(ci, cj, 36) % 2 == 0 && !pier && !spire {
        let f = F::new(188.0, cz - 6.0, 3);
        g.cbox(&f, 0x1c3a34, 0.0, 0.0, 5.0, 0.12, 0.1, 2.4);
        g.cbox(&f, 0x1c3a34, -0.3, -1.4, 5.3, 1.4, 2.4, 2.55);
        g.cbox(&f, 0x6b5236, 0.2, -0.6, 4.8, -0.12, 0.5, 0.58);
        g.cbox(&f, 0x6b5236, 0.2, 0.12, 4.8, 0.6, 0.5, 0.58);
        for e in [0.0f32, 4.9] {
            g.cbox(&f, 0x1c3a34, e, -1.2, e + 0.1, 1.2, 0.1, 2.4);
        }
        g.coll(&f, 0.0, -0.7, 5.0, 0.7, 2.5, false);
    }
    for k in [28.0f32, 52.0] {
        g.prop(PropKind::Bench, 192.5, z0 + k, PI / 2.0, 0x4a3a2a);
    }
    if !spire {
        g.prop(PropKind::Bin, 180.5, z0 + 40.0, 0.0, 0x33363a);
    }
    // windbreaks and towels on the sand
    let ucols = [0xd8322e, 0x2f5fa8, 0xf2d23c, 0xf08a2a, 0x3aa06a, 0xf2f2ee];
    for _ in 0..4 {
        let (x, z) = (g.rng.range(203.0, 244.0), cz + g.rng.range(-38.0, 38.0));
        let c = ucols[g.rng.idx(6)];
        // (not under the pier)
        if pz.is_some_and(|p| (z - p).abs() < PIER_LANDING_HALF + 3.0) {
            continue;
        }
        g.prop(PropKind::Windbreak, x, z, 0.0, c);
        let c2 = ucols[g.rng.idx(6)];
        let (ox, oz) = (g.rng.range(-1.5, 1.5), g.rng.range(-1.5, 1.5));
        g.p.col(c2).cuboid(v3(x + ox, 0.03, z + oz), v3(1.0, 0.04, 2.0));
    }
    // a row of beach huts
    if hash(ci, cj, 31) % 3 == 0 {
        let hc = [0xe8c9c2, 0xbfd3dc, 0xf2e6b0, 0xb8d8b8, 0xf2f2ee];
        for k in 0..6 {
            let z = cz - 8.0 + k as f32 * 2.7;
            let c = hc[g.rng.idx(5)];
            g.p.col(c).cuboid(v3(199.4, 1.2, z), v3(2.6, 2.2, 2.3));
            g.p.col(0xf4f2ea).cuboid(v3(200.72, 1.0, z), v3(0.04, 1.7, 0.8));
            let m = tr(199.4, 2.3, z) * Matrix4::new_nonuniform_scaling(&v3(2.0, 1.0, 1.75)) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
            g.p.col(0x4a4c50).prism(&m, 1.0, 0.0, 0.9, 4, true);
        }
        g.c.colliders.push(Collider { min_x: 198.1, max_x: 200.7, min_z: cz - 9.2, max_z: cz + 6.7, h: 3.2, los: true });
        g.c.pickups.push((204.0, cz));
    }
    // timber groynes running into the sea
    if hash(ci, cj, 35) % 2 == 0 {
        let z = cz + 26.0;
        let mut x = 224.0;
        while x < 284.0 {
            let h = 1.3 - (x - 224.0) * 0.004;
            g.p.col(0x3d3228).prism(&tr(x, ground_y(x, z) - 0.3, z), 0.18, 0.16, h + 0.3, 6, true);
            x += 1.4;
        }
        g.p.col(0x4a3d30).cuboid(v3(254.0, 0.45, z + 0.2), v3(60.0, 0.5, 0.1));
        g.c.colliders.push(Collider { min_x: 224.0, max_x: 262.0, min_z: z - 0.2, max_z: z + 0.3, h: 1.0, los: false });
    }
    if hash(ci, cj, 32) % 2 == 0 {
        g.c.pickups.push((183.0, cz + 2.0));
    }
    if let Some(z) = pz {
        places::pier(g, z);
    }
    if water::outfall_at(cj) {
        water::outfall(g, cz);
    }
    // a pier every so often on the procedural coast
    if hash(ci, cj, 33) % 5 == 0 && !crate::plan::inside(ci, cj) {
        let z = cz - 20.0;
        g.p.col(0x6b5a44).cuboid(v3(287.0, 0.35, z), v3(50.0, 0.3, 5.0));
        let mut x = 266.0;
        while x <= 308.0 {
            for s in [-1.0f32, 1.0] {
                g.p.col(0x3d3228).prism(&tr(x, -3.0, z + s * 2.2), 0.22, 0.22, 3.2, 6, false);
                g.p.col(0xf0f0ec).cuboid(v3(x, 1.0, z + s * 2.45), v3(0.08, 1.1, 0.08));
            }
            x += 6.0;
        }
        for s in [-1.0f32, 1.0] {
            g.p.col(0xf0f0ec).cuboid(v3(287.0, 1.55, z + s * 2.45), v3(50.0, 0.07, 0.07));
        }
    }
}

#[cfg(test)]
mod horse_tree_tests {
    use super::*;
    /// No horse is placed inside a tree (trees are the 0.6 m square colliders with no sight block).
    #[test]
    fn horses_stand_clear_of_trees() {
        for ci in -24..8 {
            for cj in -22..18 {
                let (c, _) = gen_cell(ci, cj);
                for h in &c.horses {
                    for t in c.colliders.iter().filter(|t| !t.los && (t.max_x - t.min_x - 0.6).abs() < 1e-3 && (t.max_z - t.min_z - 0.6).abs() < 1e-3) {
                        let (tx, tz) = ((t.min_x + t.max_x) * 0.5, (t.min_z + t.max_z) * 0.5);
                        assert!((h.x - tx).hypot(h.z - tz) > 2.0, "horse at {:.1},{:.1} in a tree in cell {ci},{cj}", h.x, h.z);
                    }
                }
            }
        }
    }
}
