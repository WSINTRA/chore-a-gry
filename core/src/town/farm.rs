//! The farms (`farm` places, core/MAP.md): a farmstead round each yard, no two alike.
//!
//! Each is laid out in the farm's frame (`F::facing` its point and face: local -z is the yard's
//! open front, looking down its track to the road; `layout::FARM_YARD` is the yard), mirrored
//! across it by `Plan::side`, and drawn from a `Plan` drawn on the farm's name (`layout::name_key`),
//! never on its number:
//!
//! - the farmhouse beside the yard, its front to the lane behind a walled garden: one of four
//!   (`HOUSES`): a double-fronted stone house under slate, a rendered one under pantiles with a
//!   glazed lean-to porch, a stone one with a lower kitchen wing, and a longhouse with its old
//!   byre in line; porch, chimneys, sash or casement windows, the washing out at the back;
//! - across the back of the yard the big barn, open to it: a steel portal-frame barn with round
//!   bales stacked in its bays, or a stone cart shed of arched openings; beside it the silage
//!   clamp, black sheeting weighted with tyres;
//! - down the far side what the farm lives by (`Kind`): a dairy's milking parlour with the bulk
//!   tank on stands outside, a sheep farm's pens of hurdles and its stock trailer, an arable
//!   farm's grain store; then the Dutch barn of hay under its curved roof; and at the back a
//!   slurry tank or feed silos, or neither;
//! - the yard concrete, mud and puddles; the gate at its mouth, a field gate in its side wall;
//!   the tractor, a trailer, the quad, the pickup, a stack of wrapped bales, the muck heap, old
//!   machinery rusting in the nettles, the collie by the house gate;
//! - at the lane end, the farm's name on a board, and on some a second: eggs, logs, hay.
//!
//! Everything outside the yard is put down only where it is clear of every road and of water
//! (`blocks`, `clear`), so that a farm hard by a lane loses a building rather than standing in
//! it. The small things (window bars, the kit, gates, hurdles, tyres, nettles) are drawn near by
//! only (`Parts::near`); the buildings have stand-ins on the distant map (`far`, from
//! `graph::place_far`).
use super::*;
use crate::roads::layout::{name_key, Place, FARM_YARD};
use crate::roads::{self, add, dist, ground, mul, sub, unit, Class, Net, P};

/// What a farm lives by.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub(crate) enum Kind {
    Dairy,
    Sheep,
    Arable,
}

/// The big barn across the back of the yard.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Barn {
    /// steel portal frame, open-fronted, bales in its bays
    Portal,
    /// a stone range of arched openings
    CartShed,
}

/// What stands in the back corner.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
enum Store {
    None,
    Slurry,
    Silos,
}

/// Everything about a farm that is drawn on its name.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Plan {
    pub(crate) kind: Kind,
    /// which of `HOUSES`
    house: usize,
    /// +1: the house on the yard's local -x side; -1: mirrored
    side: f32,
    barn: Barn,
    store: Store,
    /// the second board at the lane end
    board: Option<&'static str>,
    /// the barns' cladding: rusted sheet, painted sheet, or Yorkshire boarding
    clad: usize,
    /// colours: the house door, the tractor, the pickup, the quad
    door: u32,
    tractor: u32,
    pickup: u32,
    quad: u32,
    /// the farm's own dice for small things (puddles, which bays have bales)
    h: u32,
}

/// The four farmhouses (see the module's comment).
pub(crate) const HOUSES: usize = 4;

const DOORS: [u32; 5] = [0x2f4a32, 0x6a1e1e, 0x22304a, 0x1c1c1c, 0x7a5a2a];
/// Old tractors' paint, no maker's: red, blue, green, orange, grey.
const TRACTORS: [u32; 5] = [0xa8281e, 0x2a4a8a, 0x2f6a34, 0xc4561e, 0x8a8e8a];
/// The pickup: green, sand, blue, white, maroon.
const PICKUPS: [u32; 5] = [0x4a5a3a, 0xb8ae8a, 0x3a5a7a, 0xd8d8d0, 0x5a2428];
const QUADS: [u32; 3] = [0xa82820, 0x2f5a2e, 0x2a3a6a];

/// The boards a farm may have under its name (or none).
const BOARDS: [Option<&str>; 6] = [None, Some("FREE RANGE EGGS"), Some("LOGS FOR SALE"), None, Some("EGGS"), Some("HAY AND STRAW")];

/// A farm's plan, from its name.
pub(crate) fn plan(pl: &Place) -> Plan {
    let key = name_key(&pl.name);
    let r = |salt: i32, m: u32| hash(key, salt, 0x0fa2_4402) % m;
    let kind = [Kind::Dairy, Kind::Sheep, Kind::Arable][r(1, 3) as usize];
    let store = match (kind, r(5, 3)) {
        (Kind::Dairy, 0) | (Kind::Dairy, 1) => Store::Slurry,
        (Kind::Arable, 0) | (Kind::Arable, 1) => Store::Silos,
        (Kind::Sheep, 0) => Store::Silos,
        _ => Store::None,
    };
    Plan {
        kind,
        house: r(2, HOUSES as u32) as usize,
        side: if r(3, 2) == 0 { 1.0 } else { -1.0 },
        barn: if r(4, 3) == 0 { Barn::CartShed } else { Barn::Portal },
        store,
        board: BOARDS[r(6, BOARDS.len() as u32) as usize],
        clad: r(7, 3) as usize,
        door: DOORS[r(8, DOORS.len() as u32) as usize],
        tractor: TRACTORS[r(9, TRACTORS.len() as u32) as usize],
        pickup: PICKUPS[r(10, PICKUPS.len() as u32) as usize],
        quad: QUADS[r(11, QUADS.len() as u32) as usize],
        h: hash(key, 12, 0x0fa2_4402),
    }
}

// ---------------------------------------------------------------------------------------------
// The layout
// ---------------------------------------------------------------------------------------------

/// The farm's frame and its mirror: farm-local (x, z) to the map, x taken across by `side`.
#[derive(Clone, Copy)]
struct Yard {
    f: F,
    s: f32,
}

impl Yard {
    fn new(pl: &Place, p: &Plan) -> Yard {
        Yard { f: F::facing(pl.x, pl.z, pl.face), s: p.side }
    }
    /// A point on the map.
    fn at(&self, x: f32, z: f32) -> P {
        let (a, b) = self.f.p(self.s * x, z);
        [a, b]
    }
    /// A direction on the map (unit).
    fn dir(&self, dx: f32, dz: f32) -> P {
        unit(sub(self.at(dx, dz), self.at(0.0, 0.0)))
    }
    /// A building's frame: its middle at (x, z), its front (local -z) looking along (dx, dz).
    fn frame(&self, x: f32, z: f32, dx: f32, dz: f32) -> F {
        let o = self.at(x, z);
        F::facing(o[0], o[1], self.dir(dx, dz))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Bit {
    House,
    Barn,
    Clamp,
    /// the parlour, the pens or the grain store
    Side,
    Dutch,
    Store,
}

/// A building of the farmstead: its frame (middle and front), the rectangle it covers in it, its
/// height and colour for the distant map.
#[derive(Clone, Copy)]
struct Block {
    bit: Bit,
    f: F,
    r: (f32, f32, f32, f32),
    h: f32,
    hex: u32,
}

/// The house's footprint in its own frame (porch and wing included) and how far from the yard's
/// middle it stands: wings and byres go towards the yard (+x after `wing_sign`).
fn house_fit(v: usize) -> ((f32, f32, f32, f32), f32) {
    match v {
        0 => ((-5.2, -5.0, 5.2, 3.3), 28.6),
        1 => ((-4.8, -4.7, 4.8, 3.1), 28.2),
        2 => ((-4.4, -4.6, 9.0, 3.2), 32.6),
        _ => ((-4.5, -4.9, 12.5, 3.2), 36.0),
    }
}

/// Which way (+1 or -1 along the house frame's x) is towards the yard.
fn wing_sign(y: &Yard, hf: &F) -> f32 {
    let a = hf.p(1.0, 0.0);
    let o = hf.p(0.0, 0.0);
    let towards = y.dir(1.0, 0.0);
    if (a.0 - o.0) * towards[0] + (a.1 - o.1) * towards[1] >= 0.0 { 1.0 } else { -1.0 }
}

/// Is every part of a rectangle in a frame clear of every road (beyond its verge, `m` more) and
/// of water?
fn clear(n: &Net, f: &F, (x0, z0, x1, z1): (f32, f32, f32, f32), m: f32) -> bool {
    let gr = ground::ground();
    let (nx, nz) = ((((x1 - x0) / 2.5).ceil() as usize).max(1), (((z1 - z0) / 2.5).ceil() as usize).max(1));
    for i in 0..=nx {
        for j in 0..=nz {
            let (x, z) = f.p(x0 + (x1 - x0) * i as f32 / nx as f32, z0 + (z1 - z0) * j as f32 / nz as f32);
            if n.nearest(x, z, 30.0).is_some_and(|h| h.d < n.edges[h.edge as usize].class.corridor() + m) {
                return false;
            }
            if n.nodes_in(x - 30.0, z - 30.0, x + 30.0, z + 30.0).iter().any(|k| {
                let nd = &n.nodes[*k as usize];
                nd.r > 0.0 && dist([nd.x, nd.z], [x, z]) < nd.r + 3.0 + m
            }) {
                return false;
            }
            if gr.water(n, x, z) > 0.05 {
                return false;
            }
        }
    }
    true
}

/// The farmstead's buildings that stand (each clear of the roads and of water).
fn blocks(n: &Net, pl: &Place, p: &Plan) -> Vec<Block> {
    let y = Yard::new(pl, p);
    let mut v = vec![];
    // the house, its front to the lane
    let (r, off) = house_fit(p.house);
    let hf = y.frame(-off, 1.0, 0.0, -1.0);
    let ws = wing_sign(&y, &hf);
    let r = if ws > 0.0 { r } else { (-r.2, r.1, -r.0, r.3) };
    v.push(Block { bit: Bit::House, f: hf, r, h: 7.6, hex: if p.house == 1 { 0xd8d2c2 } else { 0x9a917e } });
    // the big barn across the back, open to the yard
    let bf = y.frame(-7.0, 30.0, 0.0, -1.0);
    v.push(Block { bit: Bit::Barn, f: bf, r: if p.barn == Barn::Portal { (-12.0, -6.0, 12.0, 6.0) } else { (-9.5, -3.6, 9.5, 3.6) }, h: 7.0, hex: if p.barn == Barn::Portal { 0x6a6e66 } else { 0x8e8674 } });
    // the clamp beside it
    v.push(Block { bit: Bit::Clamp, f: y.frame(12.5, 31.0, 0.0, -1.0), r: (-4.6, -7.0, 4.6, 7.0), h: 2.6, hex: 0x8a8a84 });
    // down the far side, facing across the yard
    let (sr, sh, shex) = match p.kind {
        Kind::Dairy => ((-5.5, -4.0, 5.5, 4.0), 4.0, 0x9a9890),
        Kind::Sheep => ((-5.0, -3.6, 5.0, 3.6), 1.0, 0x8a8e8a),
        Kind::Arable => ((-7.0, -5.5, 7.0, 5.5), 7.6, 0x5e6e62),
    };
    v.push(Block { bit: Bit::Side, f: y.frame(28.0, 0.5, -1.0, 0.0), r: sr, h: sh, hex: shex });
    v.push(Block { bit: Bit::Dutch, f: y.frame(27.0, 15.5, -1.0, 0.0), r: (-6.0, -3.8, 6.0, 3.8), h: 7.0, hex: 0x7a5a40 });
    match p.store {
        Store::Slurry => v.push(Block { bit: Bit::Store, f: y.frame(27.5, 30.5, -1.0, 0.0), r: (-5.6, -5.6, 5.6, 5.6), h: 3.2, hex: 0x55634e }),
        Store::Silos => v.push(Block { bit: Bit::Store, f: y.frame(26.0, 29.0, -1.0, 0.0), r: (-3.6, -1.8, 3.6, 1.8), h: 10.0, hex: 0xb0b4b2 }),
        Store::None => {}
    }
    v.retain(|b| clear(n, &b.f, b.r, 1.0));
    v
}

/// A farm's plan and the buildings that stand: on the side of the yard its name chose for the
/// house, or the other if there is no room for the house there.
fn fit(n: &Net, pl: &Place) -> (Plan, Vec<Block>) {
    let p = plan(pl);
    let b = blocks(n, pl, &p);
    if b.iter().any(|b| b.bit == Bit::House) {
        return (p, b);
    }
    let q = Plan { side: -p.side, ..p };
    let c = blocks(n, pl, &q);
    if c.iter().any(|b| b.bit == Bit::House) { (q, c) } else { (p, b) }
}

/// The farmstead's reach in the farm's own frame (unmirrored: either side), with the garden and
/// the back corner: no field hedge or wall runs through it, no wood grows in it, no sheep is put
/// down in it (`graph::country`, `graph::graze_ok`).
const STEAD: (f32, f32, f32, f32) = (-49.0, -9.0, 49.0, 40.0);

/// Is a point inside a farmstead (and `m` metres round it)?
pub(crate) fn in_farmstead(p: P, m: f32) -> bool {
    roads::net().layout.places.iter().filter(|q| q.kind == "farm").any(|q| {
        let (dx, dz) = (p[0] - q.x, p[1] - q.z);
        if dx.abs() > 80.0 || dz.abs() > 80.0 {
            return false;
        }
        // as `F::facing` turns it: local +x along (-face.z, face.x), local +z along -face
        let lx = dx * -q.face[1] + dz * q.face[0];
        let lz = -(dx * q.face[0] + dz * q.face[1]);
        lx > STEAD.0 - m && lx < STEAD.2 + m && lz > STEAD.1 - m && lz < STEAD.3 + m
    })
}

// ---------------------------------------------------------------------------------------------
// Small geometry
// ---------------------------------------------------------------------------------------------

/// A square-section bar `t` thick from a to b (world, in the lifted frame).
fn beam(geo: &mut crate::meshgen::Geo, a: V3, b: V3, t: f32) {
    let d = b - a;
    let len = d.norm();
    if len < 1e-4 {
        return;
    }
    let x = d / len;
    let up = if x.y.abs() > 0.9 { v3(1.0, 0.0, 0.0) } else { v3(0.0, 1.0, 0.0) };
    let z = x.cross(&up).normalize();
    let y = z.cross(&x);
    let c = (a + b) * 0.5;
    let m = Matrix4::new(x.x, y.x, z.x, c.x, x.y, y.y, z.y, c.y, x.z, y.z, z.z, c.z, 0.0, 0.0, 0.0, 1.0);
    geo.cuboid_m(&m, v3(len, t, t), (1.0, 1.0, 1.0));
}

/// A round bar (or drum) of radius r from a to b.
fn rod(geo: &mut crate::meshgen::Geo, a: V3, b: V3, r: f32, sides: usize, caps: bool) {
    let d = b - a;
    let len = d.norm();
    if len < 1e-4 {
        return;
    }
    let y = d / len;
    let x = if y.y.abs() > 0.9 { v3(1.0, 0.0, 0.0) } else { y.cross(&v3(0.0, 1.0, 0.0)).normalize() };
    let x = (x - y * x.dot(&y)).normalize();
    let z = x.cross(&y);
    let m = Matrix4::new(x.x, y.x, z.x, a.x, x.y, y.y, z.y, a.y, x.z, y.z, z.z, a.z, 0.0, 0.0, 0.0, 1.0);
    geo.prism(&m, r, r, len, sides, caps);
}

/// A quad wound so that it faces `out`.
fn quad_out(geo: &mut crate::meshgen::Geo, p: [V3; 4], uv: [(f32, f32); 4], out: V3) {
    let n = (p[1] - p[0]).cross(&(p[2] - p[0]));
    if n.dot(&out) >= 0.0 {
        geo.quad(p, uv);
    } else {
        geo.quad([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]]);
    }
}

impl Gen {
    /// `cbox`, near by only (`Parts::near`).
    fn nbox(&mut self, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32) {
        let m = f.mat((x0 + x1) / 2.0, (y0 + y1) / 2.0, (z0 + z1) / 2.0);
        self.p.near(hex).cuboid_m(&m, v3((x1 - x0).abs(), y1 - y0, (z1 - z0).abs()), (1.0, 1.0, 1.0));
    }
    /// A tiled wall seen from both sides (a barn's, from the yard and from inside).
    fn wall2(&mut self, f: &F, t: usize, a: (f32, f32), b: (f32, f32), y0: f32, y1: f32) {
        self.wall(f, t, a, b, y0, y1);
        self.wall(f, t, b, a, y0, y1);
    }
    /// Under a pitched roof (`gable_roof`'s slopes), seen from inside.
    fn roof_under(&mut self, f: &F, hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, y: f32, rise: f32) {
        let zc = (z0 + z1) / 2.0;
        let g = self.p.col(hex);
        g.quad([f.v(x0, y + rise, zc), f.v(x0, y, z0), f.v(x1, y, z0), f.v(x1, y + rise, zc)], [(0.0, 0.0); 4]);
        g.quad([f.v(x1, y + rise, zc), f.v(x1, y, z1), f.v(x0, y, z1), f.v(x0, y + rise, zc)], [(0.0, 0.0); 4]);
    }
    /// The floor level for a building over a rectangle in its frame, and how far its walls must
    /// go down to meet the lowest ground under it.
    fn floor(&self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32) -> (f32, f32) {
        let base = self.level(f, x0, z0, x1, z1);
        let mut lo = f32::MAX;
        for i in 0..=4 {
            for j in 0..=4 {
                lo = lo.min(self.gy(f, x0 + (x1 - x0) * i as f32 / 4.0, z0 + (z1 - z0) * j as f32 / 4.0));
            }
        }
        (base, base - lo + 0.25)
    }
}

// ---------------------------------------------------------------------------------------------
// The farm
// ---------------------------------------------------------------------------------------------

/// The farmstead at farm place `k`: see the module's comment.
pub(super) fn farm(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    let (p, built) = fit(n, pl);
    let y = Yard::new(pl, &p);
    let f = y.f;
    g.rng = Rng(hash(n.place_key(k), 92, 7));
    // the yard: concrete, run back to the barn, mud where the wheels go, puddles
    let yd = FARM_YARD;
    g.top(&f, T_CONCRETE, yd.0, yd.1, yd.2, yd.3 + 2.0, 0.06);
    let mud = |g: &mut Gen, x0: f32, z0: f32, x1: f32, z1: f32| {
        let (a, b) = (y.s * x0, y.s * x1);
        g.top(&f, T_BANK, a.min(b), z0, a.max(b), z1, 0.075);
    };
    mud(g, -4.0, -6.0, 4.0, 2.0);
    mud(g, -14.0, 18.0, 2.0, 23.5);
    mud(g, 8.0, 18.0, 17.0, 23.5);
    puddles(g, &y, &p);
    for b in &built {
        match b.bit {
            Bit::House => {
                let ws = wing_sign(&y, &b.f);
                house(g, &b.f, &p, ws);
                let d = b.f.p(door_x(p.house, ws), 0.0);
                garden(g, n, &y, &p, [d.0, d.1]);
            }
            Bit::Barn => match p.barn {
                Barn::Portal => portal_barn(g, &b.f, &p),
                Barn::CartShed => cart_shed(g, &b.f, &p),
            },
            Bit::Clamp => clamp(g, &b.f, &p),
            Bit::Side => match p.kind {
                Kind::Dairy => parlour(g, &b.f),
                Kind::Sheep => pens(g, &b.f),
                Kind::Arable => grain_store(g, &b.f, &p),
            },
            Bit::Dutch => dutch_barn(g, &b.f, &p),
            Bit::Store => match p.store {
                Store::Slurry => slurry_tank(g, &b.f),
                Store::Silos => silos(g, &b.f),
                Store::None => {}
            },
        }
    }
    let has = |bit: Bit| built.iter().any(|b| b.bit == bit);
    // the gate at the yard's mouth, swung back open; a field gate in the wall on the house side
    let gf = y.frame(0.0, -7.0, 0.0, -1.0);
    for s in [-1.0f32, 1.0] {
        gate_post(g, &gf, s * 2.3, 0.0);
    }
    gate(g, &gf, -2.3, 0.0, 4.4, -1.5, p.h % 2 == 0);
    if has(Bit::House) {
        let sf = y.frame(-22.3, 19.5, -1.0, 0.0);
        if clear(n, &sf, (-4.5, -1.0, 4.5, 1.0), 0.5) {
            for (a, b) in [(-4.5f32, -2.0f32), (2.0, 4.5)] {
                g.boundary(&sf, 5, a, 0.0, b, 0.0, true);
            }
            gate_post(g, &sf, -2.0, 0.0);
            gate_post(g, &sf, 2.0, 0.0);
            gate(g, &sf, -2.0, 0.0, 3.8, 0.0, false);
        }
    }
    // the kit
    let put = |x: f32, z: f32, dx: f32, dz: f32| y.frame(x, z, dx, dz);
    tractor(g, &put(-9.5, 16.5, 0.35, -1.0), p.tractor, p.h % 3 == 0);
    trailer(g, &put(5.0, 14.0, 0.15, -1.0), &p);
    quad_bike(g, &put(-17.5, 3.5, 1.0, -0.4), p.quad);
    pickup(g, &put(13.0, 3.0, -0.3, -1.0), p.pickup);
    bale_stack(g, &put(18.0, 19.5, 1.0, 0.0), PropModel::RoundBale, 2 + (p.h >> 11) as usize % 2);
    muck_heap(g, &y, -19.0, 20.5);
    // old machinery in the nettles, in the back corner behind the house
    machinery(g, &put(-27.0, 24.0, 0.6, -1.0), p.h);
    // the collie, by the house gate, watching the yard
    let c = y.at(-19.5, -3.0);
    let yaw = (p.h % 628) as f32 * 0.01;
    collie(g, c[0], c[1], yaw);
    // a water trough on the yard's side, and an old bath for one in a field
    let tf = put(21.0, 11.0, -1.0, 0.0);
    trough(g, &tf);
    // the hens' house where there are eggs to sell
    if matches!(p.board, Some("EGGS") | Some("FREE RANGE EGGS")) && has(Bit::House) {
        let off = house_fit(p.house).1;
        hen_house(g, &put(-off + 3.0, 13.8, 0.0, -1.0));
    }
    // the farmer's car (a hay job's farm has it: `jobs::catalog`)
    let (px, pz) = f.p(-6.0, -2.0);
    g.c.parked.push((px, pz, PI / 2.0 + f.heading()));
}

/// A few puddles in the yard where the concrete has sunk, by the farm's dice.
fn puddles(g: &mut Gen, y: &Yard, p: &Plan) {
    for k in 0..5 {
        let h = hash(p.h as i32, k, 0x0fa2_3e12);
        if h % 5 == 0 {
            continue;
        }
        let x = -18.0 + (h % 360) as f32 / 10.0;
        let z = 0.5 + ((h >> 9) % 190) as f32 / 10.0;
        // (keep off where the farmer's car stands)
        if (x * y.s + 6.0).abs() < 4.0 && z < 1.5 {
            continue;
        }
        let c = y.at(x, z);
        let (rx, rz) = (0.9 + ((h >> 17) % 18) as f32 / 10.0, 0.6 + ((h >> 22) % 10) as f32 / 10.0);
        let a0 = ((h >> 4) % 628) as f32 / 100.0;
        let geo = g.p.gloss(0x2e2c26);
        let ring: Vec<V3> = (0..10)
            .map(|i| {
                let a = i as f32 / 10.0 * TAU;
                let wob = 1.0 + 0.18 * ((a * 3.0 + a0).sin());
                let (lx, lz) = (a.cos() * rx * wob, a.sin() * rz * wob);
                let (wx, wz) = (c[0] + lx * a0.cos() - lz * a0.sin(), c[1] + lx * a0.sin() + lz * a0.cos());
                v3(wx, ground_y(wx, wz) + 0.09, wz)
            })
            .collect();
        let mid = v3(c[0], ground_y(c[0], c[1]) + 0.09, c[1]);
        for i in 0..10 {
            quad_out(geo, [mid, ring[i], ring[(i + 1) % 10], mid], [(0.0, 0.0); 4], v3(0.0, 1.0, 0.0));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The house
// ---------------------------------------------------------------------------------------------

const TRIM: u32 = 0xc2b9a4;
const FRAME: u32 = 0xe9e6dc;
const GLASS: u32 = 0x262e34;

/// A window on a front at local z (facing -z), its sill at y: dressed stone sill and lintel, the
/// glass, and its frame: a sash (two over two, the meeting rail half way) or a casement (lights
/// side by side under a transom).
fn window(g: &mut Gen, f: &F, x: f32, z: f32, y: f32, w: f32, h: f32, sash: bool, trim: u32) {
    let (x0, x1) = (x - w / 2.0, x + w / 2.0);
    g.cbox(f, trim, x0 - 0.1, z - 0.1, x1 + 0.1, z + 0.02, y - 0.1, y);
    g.cbox(f, trim, x0 - 0.12, z - 0.05, x1 + 0.12, z + 0.02, y + h, y + h + 0.2);
    let gl = f.mat(x, y + h / 2.0, z - 0.02);
    g.p.gloss(GLASS).cuboid_m(&gl, v3(w, h, 0.02), (1.0, 1.0, 1.0));
    let (fz0, fz1) = (z - 0.06, z - 0.02);
    let t = 0.06;
    g.nbox(f, FRAME, x0, fz0, x1, fz1, y, y + t);
    g.nbox(f, FRAME, x0, fz0, x1, fz1, y + h - t, y + h);
    g.nbox(f, FRAME, x0, fz0, x0 + t, fz1, y, y + h);
    g.nbox(f, FRAME, x1 - t, fz0, x1, fz1, y, y + h);
    if sash {
        g.nbox(f, FRAME, x0, fz0 - 0.02, x1, fz1, y + h / 2.0 - 0.04, y + h / 2.0 + 0.04);
        g.nbox(f, FRAME, x - 0.02, fz0, x + 0.02, fz1, y, y + h);
    } else {
        let lights = if w > 1.3 { 3 } else { 2 };
        for k in 1..lights {
            let xm = x0 + w * k as f32 / lights as f32;
            g.nbox(f, FRAME, xm - 0.03, fz0, xm + 0.03, fz1, y, y + h);
        }
        g.nbox(f, FRAME, x0, fz0, x1, fz1, y + h * 0.72 - 0.03, y + h * 0.72 + 0.03);
    }
}

/// A front door on a face at local z, centred at x: its stone surround, the panelled leaf, a
/// fanlight over it, the step.
fn front_door(g: &mut Gen, f: &F, x: f32, z: f32, col: u32, trim: u32, fan: bool) {
    let (w, h) = (0.95, 2.05);
    g.cbox(f, trim, x - w / 2.0 - 0.18, z - 0.06, x - w / 2.0, z + 0.02, 0.0, h + 0.5);
    g.cbox(f, trim, x + w / 2.0, z - 0.06, x + w / 2.0 + 0.18, z + 0.02, 0.0, h + 0.5);
    g.cbox(f, trim, x - w / 2.0 - 0.22, z - 0.08, x + w / 2.0 + 0.22, z + 0.02, h + 0.5, h + 0.72);
    g.cbox(f, col, x - w / 2.0, z - 0.04, x + w / 2.0, z + 0.01, 0.0, h);
    if fan {
        let gl = f.mat(x, h + 0.25, z - 0.02);
        g.p.gloss(GLASS).cuboid_m(&gl, v3(w, 0.42, 0.02), (1.0, 1.0, 1.0));
        g.nbox(f, FRAME, x - w / 2.0, z - 0.05, x + w / 2.0, z - 0.02, h, h + 0.05);
    } else {
        g.cbox(f, col, x - w / 2.0, z - 0.04, x + w / 2.0, z + 0.01, h, h + 0.46);
    }
    // the panels and the knocker
    for (a, b) in [(0.15f32, 0.9f32), (1.1, 1.9)] {
        for s in [-1.0f32, 1.0] {
            let xc = x + s * w * 0.22;
            g.nbox(f, col, xc - w * 0.17, z - 0.07, xc + w * 0.17, z - 0.04, a, b);
        }
    }
    g.nbox(f, 0xb08a3a, x - 0.05, z - 0.09, x + 0.05, z - 0.04, 1.45, 1.6);
    g.cbox(f, trim, x - w / 2.0 - 0.3, z - 0.45, x + w / 2.0 + 0.3, z + 0.02, -0.25, 0.12);
}

/// Where a house's front door is along its front (local x), with `ws` as in `house`.
fn door_x(v: usize, ws: f32) -> f32 {
    match v {
        2 => ws * -1.4,
        3 => ws * 1.5,
        _ => 0.0,
    }
}

/// The farmhouse (`HOUSES`), in its frame: front at local z -d/2 looking to the lane; `ws` the
/// side towards the yard, where a wing or a byre goes.
fn house(g: &mut Gen, b: &F, p: &Plan, ws: f32) {
    let v = p.house;
    let (r, _) = house_fit(v);
    let r = if ws > 0.0 { r } else { (-r.2, r.1, -r.0, r.3) };
    let (base, drop) = g.floor(b, r.0, r.1, r.2, r.3);
    let col = p.door;
    g.lifted(base, |g| {
        let (wall, roof, sash) = match v {
            1 => (T_RENDER, T_PANTILE, false),
            3 => (T_STONE, T_PANTILE, false),
            _ => (T_STONE, T_SLATE, true),
        };
        // the main block
        let (w, d, eaves, rise) = match v {
            0 => (10.4, 6.6, 5.3, 2.7),
            1 => (9.6, 6.2, 5.0, 2.6),
            2 => (8.8, 6.4, 5.4, 2.8),
            _ => (9.0, 6.4, 5.0, 2.7),
        };
        let (x0, x1, z0, z1) = (-w / 2.0, w / 2.0, -d / 2.0, d / 2.0);
        g.boxw(b, wall, x0, z0, x1, z1, -drop, eaves);
        // a dressed plinth and quoins where it is stone
        if wall == T_STONE {
            for x in [x0, x1] {
                for k in 0..((eaves / 0.6) as usize) {
                    let (ya, yb) = (k as f32 * 0.6, k as f32 * 0.6 + 0.3);
                    let lw = if k % 2 == 0 { 0.5 } else { 0.32 };
                    let s = if x < 0.0 { 1.0 } else { -1.0 };
                    g.nbox(b, TRIM, x.min(x + s * lw), z0 - 0.03, x.max(x + s * lw), z0 + 0.1, ya, yb);
                }
            }
        }
        g.gable_roof(b, roof, wall, x0, z0, x1, z1, eaves, rise, 0.3);
        // chimneys: on both gables, or one gable and the wing
        let ridge = eaves + rise;
        match v {
            0 | 1 => {
                for x in [x0 + 0.55, x1 - 0.55] {
                    g.chimney(b, x, 0.0, eaves, ridge + 0.9, wall);
                }
            }
            2 => g.chimney(b, -ws * (w / 2.0 - 0.55), 0.0, eaves, ridge + 0.9, wall),
            _ => {
                g.chimney(b, -ws * (w / 2.0 - 0.55), 0.0, eaves, ridge + 0.9, wall);
                g.chimney(b, ws * (w / 2.0 - 0.45), 0.0, eaves, ridge + 0.8, wall);
            }
        }
        // the front: door and windows
        let (gs, gh, us, uh) = (0.85, 1.35, eaves - 1.75, 1.15);
        let ww = if sash { 0.95 } else { 1.25 };
        let door_x = door_x(v, ws);
        let (lower, upper): (Vec<f32>, Vec<f32>) = match v {
            0 => (vec![-2.9, 2.9], vec![-2.9, 0.0, 2.9]),
            1 => (vec![-2.6, 2.6], vec![-2.6, 2.6]),
            2 => (vec![ws * -3.2, ws * 1.4], vec![ws * -3.2, ws * -1.0, ws * 1.4]),
            _ => (vec![ws * -1.9], vec![ws * -1.9, ws * 1.5]),
        };
        for x in &lower {
            window(g, b, *x, z0, gs, ww, gh, sash, TRIM);
        }
        for x in &upper {
            window(g, b, *x, z0, us, ww, uh, sash, TRIM);
        }
        // the back: a stair window and the kitchen's
        let back = b.turned();
        let lim = w / 2.0 - 0.9;
        window(g, &back, -door_x, z0, us - 0.3, 0.9, 1.4, sash, TRIM);
        window(g, &back, (-door_x - 2.6).clamp(-lim, lim), z0, gs + 0.3, ww, 1.0, sash, TRIM);
        window(g, &back, (-door_x + 2.6).clamp(-lim, lim), z0, us, ww, uh, sash, TRIM);
        // the porch over the front door
        match v {
            0 | 3 => {
                // gabled, stone, the door in its front
                let (pw, pd, pe) = (2.3, 1.7, 2.6);
                let (pa, pb) = (door_x - pw / 2.0, door_x + pw / 2.0);
                g.boxw(b, wall, pa, z0 - pd, pb, z0 + 0.05, -drop, pe);
                let (cx, cz) = b.p(door_x, z0 - pd / 2.0);
                let (fx, fz) = b.p(door_x + 1.0, z0 - pd / 2.0);
                let q = F::facing(cx, cz, [fx - cx, fz - cz]);
                g.gable_roof(&q, roof, wall, -pd / 2.0 - 0.1, -pw / 2.0, pd / 2.0 + 0.2, pw / 2.0, pe, 1.0, 0.15);
                g.roof_under(&q, 0x4a463e, -pd / 2.0 - 0.16, -pw / 2.0 - 0.15, pd / 2.0, pw / 2.0 + 0.15, pe - 0.06, 1.0);
                front_door(g, b, door_x, z0 - pd, col, TRIM, false);
                g.coll(b, pa, z0 - pd, pb, z0, pe, false);
            }
            1 => {
                // a glazed timber lean-to across the door
                let (pa, pb, pd) = (door_x - 1.6, door_x + 1.6, 1.5);
                let wood = 0xe4e0d4;
                g.cbox(b, wood, pa, z0 - pd, pb, z0, 0.0, 0.85);
                let gl = b.mat(door_x, 1.55, z0 - pd + 0.03);
                g.p.gloss(GLASS).cuboid_m(&gl, v3(pb - pa - 0.2, 1.3, 0.02), (1.0, 1.0, 1.0));
                for x in [pa, door_x - 0.5, door_x + 0.5, pb] {
                    g.cbox(b, wood, x - 0.05, z0 - pd - 0.02, x + 0.05, z0 - pd + 0.08, 0.0, 2.3);
                }
                for x in [pa, pb] {
                    let gl = b.mat(x, 1.55, z0 - pd / 2.0);
                    g.p.gloss(GLASS).cuboid_m(&gl, v3(0.02, 1.3, pd - 0.1), (1.0, 1.0, 1.0));
                    g.cbox(b, wood, x - 0.05, z0 - pd, x + 0.05, z0, 0.0, 0.85);
                }
                g.cbox(b, wood, pa, z0 - pd, pb, z0, 2.2, 2.3);
                g.lean_roof(b, T_PANTILE, pa - 0.15, z0 - pd - 0.2, pb + 0.15, z0 + 0.02, 2.4, 2.9);
                let (ya, yb) = (2.4, 2.9);
                g.p.col(0x6a5a48).quad([b.v(pa, ya - 0.02, z0 - pd - 0.2), b.v(pb, ya - 0.02, z0 - pd - 0.2), b.v(pb, yb - 0.02, z0), b.v(pa, yb - 0.02, z0)], [(0.0, 0.0); 4]);
                front_door(g, b, door_x, z0, col, TRIM, true);
                g.coll(b, pa, z0 - pd, pb, z0, 2.4, false);
            }
            _ => {
                // flat-roofed stone porch
                let (pa, pb, pd) = (door_x - 1.2, door_x + 1.2, 1.5);
                g.boxw(b, wall, pa, z0 - pd, pb, z0 + 0.05, -drop, 2.7);
                g.flat_roof(b, 0x9a927e, pa, z0 - pd, pb, z0, 2.7, 0.15);
                front_door(g, b, door_x, z0 - pd, col, TRIM, false);
                g.coll(b, pa, z0 - pd, pb, z0, 2.8, false);
            }
        }
        g.coll(b, x0, z0, x1, z1, ridge, true);
        // the wing or the byre, on the yard side
        match v {
            2 => {
                // a lower kitchen wing, set back a little, its own chimney
                let (xa, xb) = if ws > 0.0 { (x1, x1 + 4.6) } else { (x0 - 4.6, x0) };
                let (za, zb, e2, r2) = (z0 + 0.5, z1 - 0.3, 3.4, 2.1);
                g.boxw(b, wall, xa, za, xb, zb, -drop, e2);
                g.gable_roof(b, roof, wall, xa, za, xb, zb, e2, r2, 0.25);
                g.chimney(b, xb.min(xa) + if ws > 0.0 { 3.9 } else { 0.7 }, (za + zb) / 2.0, e2, e2 + r2 + 0.8, wall);
                window(g, b, (xa + xb) / 2.0, za, 0.95, 1.25, 1.1, false, TRIM);
                g.coll(b, xa, za, xb, zb, e2 + r2, true);
            }
            3 => {
                // the old byre in line with the house, lower: a stable door, a pitching hole
                // above, slit vents, and a muck door at its end
                let (xa, xb) = if ws > 0.0 { (x1, x1 + 8.0) } else { (x0 - 8.0, x0) };
                let e2 = 4.1;
                g.boxw(b, wall, xa, z0, xb, z1, -drop, e2);
                g.gable_roof(b, roof, wall, xa, z0, xb, z1, e2, 2.3, 0.3);
                let xm = (xa + xb) / 2.0;
                let green = 0x3a5a3e;
                g.cbox(b, TRIM, xm - 0.75, z0 - 0.06, xm + 0.75, z0 + 0.02, 2.05, 2.3);
                g.cbox(b, green, xm - 0.6, z0 - 0.04, xm + 0.6, z0 + 0.01, 0.0, 1.05);
                g.cbox(b, green, xm - 0.6, z0 - 0.04, xm + 0.6, z0 + 0.01, 1.1, 2.05);
                g.cbox(b, green, xm + 1.6, z0 - 0.04, xm + 2.5, z0 + 0.01, 2.6, 3.5);
                g.cbox(b, TRIM, xm + 1.5, z0 - 0.06, xm + 2.6, z0 + 0.02, 3.5, 3.68);
                for dx in [-2.6f32, 2.9] {
                    g.cbox(b, 0x1a1a18, xm + dx - 0.06, z0 - 0.02, xm + dx + 0.06, z0 + 0.01, 1.2, 2.1);
                }
                g.coll(b, xa, z0, xb, z1, e2 + 2.3, true);
            }
            _ => {}
        }
    });
}

/// The house's garden: a low stone wall round its front with a gate to the path, grass, the
/// path to the door, and the washing out on a line at the back.
fn garden(g: &mut Gen, n: &Net, y: &Yard, p: &Plan, door: P) {
    let (_, off) = house_fit(p.house);
    let (r, _) = house_fit(p.house);
    let wide = r.2 - r.0;
    let (ga, gb) = (-off - wide / 2.0 + if p.house >= 2 { -1.5 } else { -2.5 }, -22.6);
    // grass, front and back (laid over whatever the land is: a crop field behind the house
    // otherwise)
    let gf = y.frame((ga + gb) / 2.0, 4.0, 0.0, -1.0);
    let hw = (gb - ga) / 2.0;
    if !clear(n, &gf, (-hw, -11.0, hw, 11.0), 0.5) {
        return;
    }
    g.top(&gf, T_GRASS, -hw, -11.0, hw, 11.0, 0.04);
    // the front wall, open for the gate in front of the door
    let o = y.at((ga + gb) / 2.0, -7.0);
    let along = y.dir(1.0, 0.0);
    let dg = ((door[0] - o[0]) * along[0] + (door[1] - o[1]) * along[1]).clamp(-hw + 1.2, hw - 1.2);
    let wf = F::free(o[0], o[1], along[0], along[1]);
    g.boundary(&wf, 5, -hw, 0.0, dg - 0.8, 0.0, true);
    g.boundary(&wf, 5, dg + 0.8, 0.0, hw, 0.0, true);
    // the side walls, to the back of the garden
    for s in [-1.0f32, 1.0] {
        let q = y.at((ga + gb) / 2.0 + s * hw, -7.0);
        let back = y.dir(0.0, 1.0);
        g.boundary(&F::free(q[0], q[1], back[0], back[1]), 5, 0.0, 0.0, 22.0, 0.0, true);
    }
    // the path from the gate to the door
    let fwd = y.dir(0.0, -1.0);
    let gate = add(o, mul(along, dg));
    let mid = add(gate, mul(fwd, -1.5));
    let pf = F::facing(mid[0], mid[1], fwd);
    g.top(&pf, T_PAVE, -0.6, -1.6, 0.6, 1.6, 0.06);
    // the washing out at the back, between two posts
    let (a, b) = (y.at(ga + 2.0, 9.0), y.at(gb - 2.5, 10.5));
    g.washing(&WORLD, (a[0], a[1]), (b[0], b[1]), 1.95);
}

// ---------------------------------------------------------------------------------------------
// The barns
// ---------------------------------------------------------------------------------------------

/// The cladding over a barn's block walls (`Plan::clad`).
fn cladding(p: &Plan) -> usize {
    [T_CORRUG_RUST, T_CORRUG, T_FENCE][p.clad]
}

const STEEL: u32 = 0x3d4a3f;
const UNDER: u32 = 0x4e4c48;

/// A steel portal-frame barn, open to the yard: four bays, block walls to 2.2 m and cladding
/// over, a shallow roof on the frames, round bales stacked in the bays.
fn portal_barn(g: &mut Gen, b: &F, p: &Plan) {
    let (x0, z0, x1, z1) = (-12.0, -6.0, 12.0, 6.0);
    let (eaves, rise) = (6.2, 1.8);
    let (base, drop) = g.floor(b, x0, z0, x1, z1);
    let clad = cladding(p);
    g.top(b, T_CONCRETE, x0, z0, x1, z1, 0.08);
    g.lifted(base, |g| {
        // back and ends: block to 2.2, cladding over; both faces
        for (a, c) in [((x0, z1), (x1, z1)), ((x0, z0), (x0, z1)), ((x1, z1), (x1, z0))] {
            g.wall2(b, T_BLOCK, a, c, -drop, 2.2);
            g.wall2(b, clad, a, c, 2.2, eaves);
        }
        // the gables over the ends, both faces
        for x in [x0, x1] {
            let t = g.p.tex(clad);
            let (tu, tv) = tile_m(clad);
            let q = [b.v(x, eaves, z0), b.v(x, eaves, z1), b.v(x, eaves + rise, 0.0), b.v(x, eaves + rise, 0.0)];
            let uv = [(z0 / tu, rise / tv), (z1 / tu, rise / tv), (0.0, 0.0), (0.0, 0.0)];
            t.quad(q, uv);
            t.quad([q[3], q[2], q[1], q[0]], [uv[3], uv[2], uv[1], uv[0]]);
        }
        g.gable_roof(b, if p.clad == 2 { T_CORRUG } else { clad }, clad, x0, z0, x1, z1, eaves, rise, 0.3);
        g.roof_under(b, UNDER, x0 - 0.3, z0 - 0.3, x1 + 0.3, z1 + 0.3, eaves - 0.08, rise);
        // the frames: a stanchion each side of each bay line, a rafter over
        for k in 0..=4 {
            let x = x0 + k as f32 * 6.0;
            for z in [z0 + 0.2, z1 - 0.25] {
                g.cbox(b, STEEL, x - 0.15, z - 0.12, x + 0.15, z + 0.12, -drop, eaves);
                g.coll(b, x - 0.15, z - 0.12, x + 0.15, z + 0.12, eaves, false);
            }
            for s in [-1.0f32, 1.0] {
                let (za, zb) = (s * z1, 0.0);
                g.p.col(STEEL).quad2([b.v(x - 0.1, eaves - 0.35, za), b.v(x + 0.1, eaves - 0.35, za), b.v(x + 0.1, eaves + rise - 0.3, zb), b.v(x - 0.1, eaves + rise - 0.3, zb)], [(0.0, 0.0); 4]);
            }
        }
        g.cbox(b, STEEL, x0, z0, x1, z0 + 0.3, eaves - 0.4, eaves);
        // the walls are solid; the front is open
        g.coll(b, x0, z1 - 0.3, x1, z1, eaves, true);
        g.coll(b, x0, z0, x0 + 0.3, z1, eaves, true);
        g.coll(b, x1 - 0.3, z0, x1, z1, eaves, true);
        // round bales in some bays, stacked two or three high, the front ones lower
        for bay in 0..4 {
            let h = hash(p.h as i32, bay, 0x0fa2_3e13);
            if h % 4 == 0 {
                continue;
            }
            let xa = x0 + bay as f32 * 6.0 + 0.75;
            let rows = 2 + (h % 4) as usize;
            let layers = 2 + ((h >> 3) % 2) as usize;
            let ax = b.v(0.0, 0.0, 1.0) - b.v(0.0, 0.0, 0.0);
            for row in 0..rows {
                let z = z1 - 1.0 - row as f32 * 1.26;
                // (the front row a layer lower, as a stack is fed from)
                for layer in 0..(if row + 1 == rows { layers - 1 } else { layers }) {
                    for i in 0..(4 - layer) {
                        let x = xa + 0.62 + i as f32 * 1.24 + layer as f32 * 0.62;
                        hay(g, b.v(x, 0.62 + layer as f32 * 1.07, z), ax, false);
                    }
                }
            }
            g.coll(b, xa, z1 - 1.6 - rows as f32 * 1.26, xa + 4.9, z1 - 0.4, 1.3 + layers as f32 * 1.07, false);
        }
    });
}

/// A round bale (a shipped model, lying, its axis along its own x) at a point, `up` over the
/// floor of the lifted frame, turned by `yaw`.
fn bale_at(g: &mut Gen, m: PropModel, x: f32, z: f32, up: f32, yaw: f32) {
    let mat = tr(x, up, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
    let t = crate::meshgen::prop_tex(m);
    for part in crate::meshgen::prop_models(m) {
        g.p.tex(t).append(&part.geo, &(mat * tr(part.pivot.x, part.pivot.y, part.pivot.z)));
    }
}

/// A round bale drawn plainly in the palette's colours (a barn holds dozens): its middle `c`
/// (in the lifted frame), lying along the unit `ax`; hay, or wrapped black for silage.
fn hay(g: &mut Gen, c: V3, ax: V3, wrapped: bool) {
    let (side, end) = if wrapped { (0x161718, 0x202123) } else { (0xb29c5c, 0x9a8446) };
    let (a, b) = (c - ax * 0.6, c + ax * 0.6);
    // (eight sides and a fan at each end: a barn holds a couple of hundred)
    rod(g.p.col(side), a, b, 0.62, 8, false);
    let u = if ax.y.abs() > 0.9 { v3(1.0, 0.0, 0.0) } else { v3(0.0, 1.0, 0.0) };
    let (e1, e2) = (ax.cross(&u).normalize(), ax.cross(&ax.cross(&u)).normalize());
    let ring = |k: usize| {
        let t = (k as f32 + 0.5) / 8.0 * TAU;
        e1 * t.cos() * 0.6 + e2 * t.sin() * 0.6
    };
    let geo = g.p.col(end);
    for (o, out) in [(a, -ax), (b, ax)] {
        for k in 0..8 {
            quad_out(geo, [o, o + ring(k), o + ring(k + 1), o], [(0.0, 0.0); 4], out);
        }
    }
}

/// A stone cart shed: a range under slate or pantiles with arched openings to the yard, an old
/// trailer and a log pile in its bays.
fn cart_shed(g: &mut Gen, b: &F, p: &Plan) {
    let (x0, z0, x1, z1) = (-9.5, -3.6, 9.5, 3.6);
    let (eaves, rise) = (4.4, 2.6);
    let roof = if p.h % 2 == 0 { T_SLATE } else { T_PANTILE };
    let (base, drop) = g.floor(b, x0, z0, x1, z1);
    g.top(b, T_CONCRETE, x0, z0, x1, z1, 0.08);
    g.lifted(base, |g| {
        // back and ends, both faces
        for (a, c) in [((x0, z1), (x1, z1)), ((x0, z0), (x0, z1)), ((x1, z1), (x1, z0))] {
            g.wall2(b, T_STONE, a, c, -drop, eaves);
        }
        // the front: three arches, 3.4 wide, springing at 2.2, piers between
        let (aw, spring) = (3.4, 2.2);
        let rad = aw / 2.0;
        let centres = [-6.0f32, 0.0, 6.0];
        let mut edge = x0;
        for c in centres {
            let (a, e) = (c - aw / 2.0, c + aw / 2.0);
            g.wall2(b, T_STONE, (e, z0), (a, z0), -drop, -0.01);
            g.wall2(b, T_STONE, (a, z0), (edge, z0), -drop, eaves);
            g.coll(b, edge, z0, a, z0 + 0.4, eaves, true);
            // the wall over the arch, in slices down to the curve; the voussoirs round it
            let nseg = 8;
            for k in 0..nseg {
                let (u0, u1) = (k as f32 / nseg as f32, (k + 1) as f32 / nseg as f32);
                let (xa, xb) = (a + aw * u0, a + aw * u1);
                let arc = |x: f32| spring + (rad * rad - (x - c) * (x - c)).max(0.0).sqrt();
                let (ya, yb) = (arc(xa), arc(xb));
                let (tu, tv) = tile_m(T_STONE);
                let t = g.p.tex(T_STONE);
                let q = [b.v(xb, yb, z0), b.v(xa, ya, z0), b.v(xa, eaves, z0), b.v(xb, eaves, z0)];
                let uv = [(xb / tu, (eaves - yb) / tv), (xa / tu, (eaves - ya) / tv), (xa / tu, 0.0), (xb / tu, 0.0)];
                quad_out(t, q, uv, v3(0.0, 0.0, 0.0) + (b.v(0.0, 0.0, -1.0) - b.v(0.0, 0.0, 0.0)));
                quad_out(t, q, uv, b.v(0.0, 0.0, 1.0) - b.v(0.0, 0.0, 0.0));
                // the arch's soffit
                g.p.col(0x6e685c).quad2([b.v(xa, ya, z0), b.v(xb, yb, z0), b.v(xb, yb, z0 + 0.5), b.v(xa, ya, z0 + 0.5)], [(0.0, 0.0); 4]);
                let am = (u0 + u1) * 0.5;
                let xm = a + aw * am;
                let ang = ((xm - c) / rad).clamp(-1.0, 1.0).asin();
                let ym = arc(xm);
                let m = b.mat(xm, ym + 0.12, z0 - 0.04) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), -ang * 0.9).to_homogeneous();
                g.p.near(TRIM).cuboid_m(&m, v3(aw / nseg as f32 + 0.04, 0.3, 0.08), (1.0, 1.0, 1.0));
            }
            edge = e;
        }
        g.wall2(b, T_STONE, (x1, z0), (edge, z0), -drop, eaves);
        g.coll(b, edge, z0, x1, z0 + 0.4, eaves, true);
        g.coll(b, x0, z1 - 0.4, x1, z1, eaves, true);
        g.coll(b, x0, z0, x0 + 0.4, z1, eaves, true);
        g.coll(b, x1 - 0.4, z0, x1, z1, eaves, true);
        g.gable_roof(b, roof, T_STONE, x0, z0, x1, z1, eaves, rise, 0.3);
        g.roof_under(b, 0x3e3a34, x0 - 0.3, z0 - 0.3, x1 + 0.3, z1 + 0.3, eaves - 0.05, rise);
        // the gables from inside
        for x in [x0, x1] {
            g.p.col(0x6e685c).quad2([b.v(x, eaves, z0), b.v(x, eaves, z1), b.v(x, eaves + rise, 0.0), b.v(x, eaves + rise, 0.0)], [(0.0, 0.0); 4]);
        }
        // a log pile in the first bay, the hay rack in the last
        let (lx, lz) = (-6.0, 1.6);
        for row in 0..4 {
            for k in 0..(9 - row) {
                let x = lx - 1.9 + k as f32 * 0.44 + row as f32 * 0.22;
                let yv = 0.2 + row as f32 * 0.36;
                let a = b.v(x, yv, lz - 1.2);
                let c = b.v(x, yv, lz + 1.4);
                rod(g.p.near(if (k + row) % 3 == 0 { 0x8a6a48 } else { 0x6a5038 }), a, c, 0.19, 6, true);
            }
        }
        g.coll(b, lx - 2.1, lz - 1.2, lx + 2.1, lz + 1.4, 1.6, false);
        for k in 0..2 {
            let (wx, wz) = b.p(5.4 + k as f32 * 1.3, 1.9);
            bale_at(g, PropModel::RoundBaleHay, wx, wz, 0.0, b.yaw());
        }
    });
}

/// A Dutch barn: a curved roof of sheeting on steel columns, open all round, hay in round bales
/// stacked under it.
fn dutch_barn(g: &mut Gen, b: &F, p: &Plan) {
    let (x0, z0, x1, z1) = (-6.0, -3.8, 6.0, 3.8);
    let (eaves, rise) = (5.6, 1.9);
    let (base, drop) = g.floor(b, x0, z0, x1, z1);
    let sheet = if p.clad == 1 { T_CORRUG } else { T_CORRUG_RUST };
    g.lifted(base, |g| {
        for k in 0..=3 {
            let x = x0 + k as f32 * 4.0;
            for z in [z0, z1] {
                g.cbox(b, STEEL, x - 0.12, z - 0.12, x + 0.12, z + 0.12, -drop, eaves + 0.1);
                g.coll(b, x - 0.15, z - 0.15, x + 0.15, z + 0.15, eaves, false);
            }
        }
        for z in [z0, z1] {
            g.cbox(b, STEEL, x0, z - 0.1, x1, z + 0.1, eaves - 0.3, eaves);
        }
        // the roof: an arc across the span, sheeted along the barn
        let over = 0.4;
        let half = (z1 - z0) / 2.0 + over;
        let rr = (half * half + rise * rise) / (2.0 * rise);
        let th = (half / rr).asin();
        let nseg = 10;
        let (tu, tv) = tile_m(sheet);
        let pt = |k: usize| {
            let a = -th + 2.0 * th * k as f32 / nseg as f32;
            (rr * a.sin(), eaves - 0.15 + rr * a.cos() - rr * th.cos(), a)
        };
        for k in 0..nseg {
            let ((za, ya, aa), (zb, yb, ab)) = (pt(k), pt(k + 1));
            let up = |a: f32| b.v(0.0, a.cos(), a.sin()) - b.v(0.0, 0.0, 0.0);
            let out = (up(aa) + up(ab)) * 0.5;
            let (xa, xb) = (x0 - over, x1 + over);
            let q = [b.v(xa, ya, za), b.v(xb, ya, za), b.v(xb, yb, zb), b.v(xa, yb, zb)];
            let s0 = rr * (aa + th);
            let s1 = rr * (ab + th);
            quad_out(g.p.tex(sheet), q, [(xa / tu, s0 / tv), (xb / tu, s0 / tv), (xb / tu, s1 / tv), (xa / tu, s1 / tv)], out);
            quad_out(g.p.col(UNDER), q, [(0.0, 0.0); 4], -out);
        }
        // the hay: lying round bales, three bays, stacked
        // (ends to the yard; one bay to three of them full, the last one fed down)
        let full = 1 + (p.h >> 5) % 3;
        let ax = b.v(0.0, 0.0, 1.0) - b.v(0.0, 0.0, 0.0);
        for bay in 0..full.min(3) as usize {
            let xa = x0 + bay as f32 * 4.0 + 0.1;
            let layers = if bay + 1 == full as usize { 2 } else { 3 };
            for layer in 0..layers {
                for i in 0..(3 - layer.min(1)) {
                    let x = xa + 0.62 + i as f32 * 1.24 + if layer % 2 == 1 { 0.62 } else { 0.0 };
                    for row in 0..5 {
                        let z = z0 + 1.0 + row as f32 * 1.22;
                        hay(g, b.v(x, 0.62 + layer as f32 * 1.07, z), ax, false);
                    }
                }
            }
            g.coll(b, xa, z0 + 0.3, xa + 3.8, z1 - 0.3, 0.6 + layers as f32 * 1.07, false);
        }
    });
}

/// A silage clamp: concrete walls on three sides, the silage under black sheeting held down by
/// tyres, the face cut back at the open end where it is fed from.
fn clamp(g: &mut Gen, b: &F, p: &Plan) {
    let (x0, z0, x1, z1) = (-4.6, -7.0, 4.6, 7.0);
    let wall_h = 2.4;
    let (base, drop) = g.floor(b, x0, z0, x1, z1);
    g.top(b, T_CONCRETE, x0, z0 - 2.0, x1, z1, 0.08);
    g.lifted(base, |g| {
        let t = 0.3;
        g.boxw(b, T_PANEL, x0 - t, z0, x0, z1 + t, -drop, wall_h);
        g.boxw(b, T_PANEL, x1, z0, x1 + t, z1 + t, -drop, wall_h);
        g.boxw(b, T_PANEL, x0, z1, x1, z1 + t, -drop, wall_h);
        for (a, c, d, e) in [(x0 - t, z0, x0, z1 + t), (x1, z0, x1 + t, z1 + t), (x0, z1, x1, z1 + t)] {
            g.cbox(b, 0x8e8c84, a, c, d, e, wall_h, wall_h + 0.04);
        }
        g.coll(b, x0 - t, z0, x0, z1 + t, wall_h, true);
        g.coll(b, x1, z0, x1 + t, z1 + t, wall_h, true);
        g.coll(b, x0, z1, x1, z1 + t, wall_h, true);
        // the silage: crowned across, cut back square at the face
        let face = z0 + 1.6 + (p.h % 20) as f32 / 10.0;
        let (nx, nz) = (6, 8);
        let hgt = |u: f32, v: f32| 2.25 + 0.55 * (1.0 - (2.0 * u - 1.0).powi(2)) - 0.15 * v + 0.05 * ((u * 13.0 + v * 7.0).sin());
        let at = |i: usize, j: usize| {
            let (u, v) = (i as f32 / nx as f32, j as f32 / nz as f32);
            let x = x0 + 0.02 + (x1 - x0 - 0.04) * u;
            let z = face + (z1 - face - 0.02) * v;
            b.v(x, hgt(u, 1.0 - v), z)
        };
        for i in 0..nx {
            for j in 0..nz {
                let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                quad_out(g.p.gloss(0x121314), q, [(0.0, 0.0); 4], v3(0.0, 1.0, 0.0));
            }
        }
        // the cut face, and the sheet folded back over its edge
        for i in 0..nx {
            let (a, c) = (at(i, 0), at(i + 1, 0));
            let (a0, c0) = (v3(a.x, 0.0, a.z), v3(c.x, 0.0, c.z));
            let out = b.v(0.0, 0.0, -1.0) - b.v(0.0, 0.0, 0.0);
            quad_out(g.p.col(0x6a6a30), [a0, c0, c - v3(0.0, 0.25, 0.0), a - v3(0.0, 0.25, 0.0)], [(0.0, 0.0); 4], out);
            quad_out(g.p.gloss(0x121314), [a - v3(0.0, 0.25, 0.0), c - v3(0.0, 0.25, 0.0), c, a], [(0.0, 0.0); 4], out);
        }
        g.coll(b, x0, face, x1, z1, 2.6, false);
        // the tyres in rows over the sheet
        for j in 0..((z1 - face) / 1.1) as usize {
            for i in 0..5 {
                let u = (i as f32 + 0.5 + if j % 2 == 0 { 0.0 } else { 0.25 }) / 5.25;
                let z = face + 0.5 + j as f32 * 1.1;
                let x = x0 + (x1 - x0) * u;
                let v = (z - face) / (z1 - face);
                let yv = hgt(u, 1.0 - v);
                let (wx, wz) = b.p(x, z);
                g.p.near(0x1b1b1b).prism(&tr(wx, yv - 0.02, wz), 0.38, 0.34, 0.2, 8, true);
            }
        }
    });
}

/// The steel ring of a slurry store, open at the top over its crust, a ladder up its side.
fn slurry_tank(g: &mut Gen, b: &F) {
    let (cx, cz) = b.p(0.0, 0.0);
    let (base, drop) = g.floor(b, -5.5, -5.5, 5.5, 5.5);
    g.lifted(base, |g| {
        let r = 5.4;
        let m = tr(cx, -drop, cz);
        g.p.col(0x55634e).prism(&m, r, r, 3.2 + drop, 24, false);
        // the inside of the ring and the crust
        let inside = m * Matrix4::new_nonuniform_scaling(&v3(-1.0, 1.0, 1.0));
        g.p.col(0x3e4a38).prism(&inside, r - 0.05, r - 0.05, 3.2 + drop, 24, false);
        g.p.col(0x4a3e2a).prism(&tr(cx, 2.3, cz), r - 0.05, r - 0.05, 0.02, 24, true);
        for k in 0..4 {
            g.p.col(0x4a5844).prism(&tr(cx, k as f32 * 0.8 + 0.3, cz), r + 0.03, r + 0.03, 0.08, 24, false);
        }
        // the ladder on the yard side
        for s in [-0.25f32, 0.25] {
            let a = b.v(s, 0.0, -r - 0.15);
            rod(g.p.near(0x9da3a3), a, a + v3(0.0, 3.6, 0.0), 0.03, 4, false);
        }
        for k in 0..11 {
            let y = 0.3 + k as f32 * 0.3;
            beam(g.p.near(0x9da3a3), b.v(-0.25, y, -r - 0.15), b.v(0.25, y, -r - 0.15), 0.03);
        }
        g.c.colliders.push(Collider { min_x: cx - r * 0.75, max_x: cx + r * 0.75, min_z: cz - r * 0.75, max_z: cz + r * 0.75, h: 3.2, los: true });
        g.coll(b, -r * 0.95, -r * 0.35, r * 0.95, r * 0.35, 3.2, true);
        g.coll(b, -r * 0.35, -r * 0.95, r * 0.35, r * 0.95, 3.2, true);
    });
}

/// Two feed silos on legs, hoppers under, cone tops, the ladder and the blowing pipe.
fn silos(g: &mut Gen, b: &F) {
    let (base, drop) = g.floor(b, -3.6, -1.8, 3.6, 1.8);
    g.lifted(base, |g| {
        for x in [-1.8f32, 1.8] {
            let c = b.v(x, 0.0, 0.0);
            let r = 1.45;
            for (dx, dz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                let a = b.v(x + dx * 1.0, -drop, dz * 1.0);
                rod(g.p.col(0x8a9090), a, a + v3(0.0, 2.6 + drop, 0.0), 0.06, 5, false);
            }
            g.p.col(0xb4b8b6).prism(&tr(c.x, 1.3, c.z), 0.22, r, 1.3, 14, true);
            g.p.col(0xbcc0be).prism(&tr(c.x, 2.6, c.z), r, r, 6.2, 14, false);
            for k in 0..5 {
                g.p.col(0xa8acaa).prism(&tr(c.x, 2.9 + k as f32 * 1.2, c.z), r + 0.02, r + 0.02, 0.06, 14, false);
            }
            g.p.col(0xb4b8b6).prism(&tr(c.x, 8.8, c.z), r, 0.3, 1.0, 14, true);
            // the ladder and the blowing pipe up the yard side
            let lz = -r - 0.12;
            for s in [-0.22f32, 0.22] {
                let a = b.v(x + s, 2.0, lz);
                rod(g.p.near(0x9da3a3), a, a + v3(0.0, 6.9, 0.0), 0.025, 4, false);
            }
            for k in 0..20 {
                let yv = 2.2 + k as f32 * 0.33;
                beam(g.p.near(0x9da3a3), b.v(x - 0.22, yv, lz), b.v(x + 0.22, yv, lz), 0.025);
            }
            let pa = b.v(x + 0.7, 0.9, -r - 0.1);
            rod(g.p.near(0x9da3a3), pa, pa + v3(0.0, 8.0, 0.0), 0.06, 6, false);
            g.coll(b, x - 1.1, -1.1, x + 1.1, 1.1, 9.8, true);
        }
    });
}

// ---------------------------------------------------------------------------------------------
// By the farm's kind
// ---------------------------------------------------------------------------------------------

/// A dairy's milking parlour: low block walls under a fibre-cement roof, a row of high windows, a
/// steel door, the collecting yard's railings before it, and the bulk milk tank on its stands by
/// the end where the tanker pulls in.
fn parlour(g: &mut Gen, b: &F) {
    let (x0, z0, x1, z1) = (-5.5, -4.0, 5.5, 4.0);
    let (eaves, rise) = (3.1, 1.2);
    let (base, drop) = g.floor(b, x0, z0, x1 + 3.0, z1);
    g.lifted(base, |g| {
        g.boxw(b, T_BLOCK, x0, z0, x1, z1, -drop, eaves);
        g.gable_roof(b, T_CORRUG, T_BLOCK, x0, z0, x1, z1, eaves, rise, 0.25);
        for k in 0..4 {
            let x = x0 + 1.6 + k as f32 * 2.6;
            g.p.gloss(GLASS).cuboid_m(&b.mat(x, 2.4, z0 - 0.02), v3(1.4, 0.5, 0.02), (1.0, 1.0, 1.0));
            g.nbox(b, 0x9a9a92, x - 0.75, z0 - 0.08, x + 0.75, z0, 2.08, 2.14);
        }
        g.cbox(b, 0x3a5a3e, -1.0, z0 - 0.04, 1.0, z0 + 0.01, 0.0, 2.3);
        g.coll(b, x0, z0, x1, z1, eaves + rise, true);
        // the collecting yard's rails
        let (ya, yb) = (0.55, 1.15);
        let rails = [((x0 + 0.5, z0), (x0 + 0.5, z0 - 4.5)), ((x0 + 0.5, z0 - 4.5), (x1 - 2.0, z0 - 4.5)), ((x1 - 2.0, z0 - 4.5), (x1 - 2.0, z0))];
        for (a, c) in rails {
            for yv in [ya, yb] {
                rod(g.p.near(0x9da3a3), b.v(a.0, yv, a.1), b.v(c.0, yv, c.1), 0.035, 5, false);
            }
            let len = ((c.0 - a.0).powi(2) + (c.1 - a.1).powi(2)).sqrt();
            for k in 0..=((len / 2.0) as usize) {
                let u = k as f32 / (len / 2.0).floor().max(1.0);
                let (x, z) = (a.0 + (c.0 - a.0) * u, a.1 + (c.1 - a.1) * u);
                rod(g.p.near(0x9da3a3), b.v(x, 0.0, z), b.v(x, 1.25, z), 0.04, 5, false);
            }
        }
        g.coll(b, x0 + 0.4, z0 - 4.6, x0 + 0.6, z0, 1.2, false);
        g.coll(b, x0 + 0.5, z0 - 4.6, x1 - 2.0, z0 - 4.4, 1.2, false);
        // the bulk tank, stainless, on its stands at the end
        let (tx, tz) = (x1 + 1.6, 0.0);
        let r = 0.85;
        let a = b.v(tx, 1.55, tz - 1.7);
        let c = b.v(tx, 1.55, tz + 1.7);
        rod(g.p.gloss(0xc9cdd0), a, c, r, 16, true);
        for dz in [-1.2f32, 1.2] {
            for dx in [-0.6f32, 0.6] {
                let f0 = b.v(tx + dx, 0.0, tz + dz);
                rod(g.p.col(0x8a9090), f0, f0 + v3(0.0, 1.0, 0.0), 0.05, 5, false);
            }
            g.cbox(b, 0x8a9090, tx - 0.7, tz + dz - 0.06, tx + 0.7, tz + dz + 0.06, 0.95, 1.05);
        }
        g.p.gloss(0xb8bcc0).prism(&b.mat(tx, 2.38, tz - 0.4), 0.25, 0.25, 0.08, 10, true);
        g.coll(b, tx - r, tz - 1.8, tx + r, tz + 1.8, 2.4, false);
    });
}

/// A sheep farm's pens: galvanised hurdles in three pens and a race, a stack of spare hurdles,
/// and the stock trailer beside them.
fn pens(g: &mut Gen, b: &F) {
    let (base, _) = g.floor(b, -5.0, -3.6, 5.0, 3.6);
    g.lifted(base, |g| {
        let runs: [((f32, f32), (f32, f32)); 7] = [
            ((-5.0, -3.6), (5.0, -3.6)),
            ((5.0, -3.6), (5.0, 3.6)),
            ((5.0, 3.6), (-5.0, 3.6)),
            ((-5.0, 3.6), (-5.0, -1.4)),
            ((-1.6, -3.6), (-1.6, 3.6)),
            ((1.8, -3.6), (1.8, 3.6)),
            ((1.8, 0.0), (5.0, 0.0)),
        ];
        for (a, c) in runs {
            hurdles(g, b, a, c);
            let (xa, xb, za, zb) = (a.0.min(c.0), a.0.max(c.0), a.1.min(c.1), a.1.max(c.1));
            g.coll(b, xa - 0.05, za - 0.05, xb + 0.05, zb + 0.05, 1.0, false);
        }
        // spare hurdles leant on the end
        for k in 0..5 {
            let z = -3.3 + k as f32 * 0.12;
            let lean = 0.3;
            for yv in [0.15f32, 0.45, 0.75] {
                beam(g.p.near(0x9da3a3), b.v(-5.3 - yv * lean, yv, z - 0.9), b.v(-5.3 - yv * lean, yv, z + 0.9), 0.04);
            }
        }
        // the stock trailer: an aluminium box on two axles, its ramp up, the drawbar
        let tf = F::facing(b.p(0.0, -6.8).0, b.p(0.0, -6.8).1, {
            let (a, c) = (b.p(0.0, 0.0), b.p(1.0, 0.0));
            [c.0 - a.0, c.1 - a.1]
        });
        g.cbox(&tf, 0xb8bcbe, -1.0, -2.0, 1.0, 2.0, 0.45, 2.3);
        for k in 0..12 {
            let yv = 0.6 + k as f32 * 0.14;
            for s in [-1.0f32, 1.0] {
                g.nbox(&tf, 0xa0a4a6, s * 1.0 - 0.02, -2.0, s * 1.0 + 0.02, 2.0, yv, yv + 0.03);
            }
        }
        g.cbox(&tf, 0xa8acae, -1.0, -2.05, 1.0, -1.95, 0.45, 2.3);
        for z in [-0.45f32, 0.45] {
            for s in [-1.0f32, 1.0] {
                let a = tf.v(s * 0.95, 0.34, z);
                rod(g.p.col(0x1c1c1c), a, a + (tf.v(s * 1.25, 0.34, z) - tf.v(s * 0.95, 0.34, z)), 0.34, 10, true);
            }
        }
        g.cbox(&tf, 0x3a3a3a, -0.08, 2.0, 0.08, 3.4, 0.4, 0.5);
        g.coll(&tf, -1.0, -2.0, 1.0, 3.4, 2.3, true);
    });
}

/// A run of galvanised hurdles from a to c (local), on the ground of the lifted frame.
fn hurdles(g: &mut Gen, b: &F, a: (f32, f32), c: (f32, f32)) {
    let len = ((c.0 - a.0).powi(2) + (c.1 - a.1).powi(2)).sqrt();
    let n = (len / 1.8).ceil().max(1.0) as usize;
    let at = |u: f32, yv: f32| b.v(a.0 + (c.0 - a.0) * u, yv, a.1 + (c.1 - a.1) * u);
    for k in 0..=n {
        let u = k as f32 / n as f32;
        rod(g.p.near(0x9da3a3), at(u, 0.0), at(u, 0.95), 0.025, 4, false);
    }
    for yv in [0.2f32, 0.4, 0.6, 0.8, 0.95] {
        beam(g.p.near(0x9da3a3), at(0.0, yv), at(1.0, yv), 0.03);
    }
}

/// An arable farm's grain store: a tall steel shed, block walls to 2.5 m, sheeted over and on
/// the roof, a roller door to the yard and a door beside it, an auger leant up its end.
fn grain_store(g: &mut Gen, b: &F, p: &Plan) {
    let (x0, z0, x1, z1) = (-7.0, -5.5, 7.0, 5.5);
    let (eaves, rise) = (6.6, 1.8);
    let (base, drop) = g.floor(b, x0, z0, x1, z1);
    let sheet = if p.clad == 0 { T_CORRUG_RUST } else { T_CORRUG };
    g.lifted(base, |g| {
        g.boxw(b, T_BLOCK, x0, z0, x1, z1, -drop, 2.5);
        g.boxw(b, sheet, x0, z0, x1, z1, 2.5, eaves);
        g.gable_roof(b, sheet, sheet, x0, z0, x1, z1, eaves, rise, 0.3);
        // the roller door and its box, the side door
        g.cbox(b, 0x8a8e8a, -2.6, z0 - 0.06, 2.6, z0 + 0.01, 0.0, 5.0);
        for k in 0..24 {
            let yv = 0.2 + k as f32 * 0.2;
            g.nbox(b, 0x6e726e, -2.6, z0 - 0.08, 2.6, z0 - 0.05, yv, yv + 0.03);
        }
        g.cbox(b, 0x6e726e, -2.8, z0 - 0.4, 2.8, z0, 5.0, 5.5);
        g.cbox(b, 0x3a5a3e, 3.8, z0 - 0.04, 4.8, z0 + 0.01, 0.0, 2.1);
        g.coll(b, x0, z0, x1, z1, eaves + rise, true);
        // the auger leant up the end wall
        let a = b.v(2.0, 0.6, z1 + 3.5);
        let c = b.v(2.0, 6.2, z1 + 0.4);
        rod(g.p.col(0x9a9e9c), a, c, 0.13, 8, true);
        let foot = b.v(2.0, 0.0, z1 + 3.4);
        rod(g.p.near(0x2a2a2a), foot, foot + v3(0.0, 0.6, 0.0), 0.2, 8, true);
    });
}

// ---------------------------------------------------------------------------------------------
// The kit
// ---------------------------------------------------------------------------------------------

/// A wheel: tyre and hub, its axle across the frame's x at (x, y, z), `w` wide.
fn wheel(g: &mut Gen, f: &F, x: f32, z: f32, y: f32, r: f32, w: f32, hub: u32) {
    let a = f.v(x - w / 2.0, y, z);
    let c = f.v(x + w / 2.0, y, z);
    let d = c - a;
    rod(g.p.col(0x1c1c1c), a, c, r, 12, true);
    rod(g.p.col(hub), a - d * 0.02, c + d * 0.02, r * 0.55, 10, true);
}

/// An old two-wheel-drive tractor of the sixties or seventies, no maker's name: big rear wheels,
/// a long bonnet, mudguards, the seat and wheel in the open, or a square safety cab.
fn tractor(g: &mut Gen, f: &F, paint: u32, cab: bool) {
    let (cx, cz) = f.p(0.0, 0.0);
    on_ground(g, cx, cz, |g| {
        // local: x across, z along (front at -z)
        let grey = 0x55585a;
        // the bonnet and engine, the radiator grille at the front
        g.cbox(f, paint, -0.38, -2.2, 0.38, -0.2, 0.75, 1.45);
        g.cbox(f, grey, -0.32, -2.0, 0.32, -0.3, 0.45, 0.8);
        g.cbox(f, 0x2a2a2a, -0.33, -2.23, 0.33, -2.19, 0.85, 1.4);
        // the gearbox and back axle housing
        g.cbox(f, grey, -0.42, -0.3, 0.42, 0.65, 0.5, 1.15);
        g.cbox(f, grey, -0.85, 0.15, 0.85, 0.45, 0.62, 0.86);
        // mudguards over the back wheels
        for s in [-1.0f32, 1.0] {
            g.cbox(f, paint, s * 0.62 - 0.22, -0.55, s * 0.62 + 0.22, 1.0, 1.42, 1.48);
            g.cbox(f, paint, s * 0.62 - 0.22, 0.95, s * 0.62 + 0.22, 1.0, 0.95, 1.45);
        }
        // the back wheels, the front
        for s in [-1.0f32, 1.0] {
            wheel(g, f, s * 0.75, 0.3, 0.72, 0.72, 0.38, paint);
            wheel(g, f, s * 0.66, -1.75, 0.42, 0.42, 0.2, paint);
        }
        g.cbox(f, grey, -0.68, -1.82, 0.68, -1.68, 0.36, 0.48);
        // the exhaust stack, the seat, the wheel
        let ex = f.v(0.22, 1.4, -1.6);
        rod(g.p.near(0x1e1e1e), ex, ex + v3(0.0, 0.75, 0.0), 0.04, 6, true);
        g.cbox(f, 0x1e1e1e, -0.24, 0.35, 0.24, 0.75, 1.35, 1.42);
        g.cbox(f, 0x1e1e1e, -0.22, 0.7, 0.22, 0.78, 1.42, 1.75);
        let sw = f.v(0.0, 1.75, -0.15);
        rod(g.p.near(0x1e1e1e), f.v(0.0, 1.35, -0.3), sw, 0.025, 4, false);
        g.p.near(0x1e1e1e).prism(&tr(sw.x, sw.y, sw.z), 0.2, 0.2, 0.03, 10, true);
        if cab {
            // a square safety cab: a frame of posts, its glass, a white roof
            for (x, z) in [(-0.8f32, -0.25f32), (0.8, -0.25), (-0.8, 1.05), (0.8, 1.05)] {
                g.cbox(f, 0x2a2a2a, x - 0.04, z - 0.04, x + 0.04, z + 0.04, 1.0, 2.55);
            }
            g.cbox(f, 0xe8e6de, -0.88, -0.35, 0.88, 1.15, 2.55, 2.65);
            let gl = |g: &mut Gen, m: Matrix4<f32>, s: V3| g.p.gloss(GLASS).cuboid_m(&m, s, (1.0, 1.0, 1.0));
            gl(g, f.mat(0.0, 2.0, -0.25), v3(1.55, 1.0, 0.02));
            gl(g, f.mat(0.0, 2.0, 1.05), v3(1.55, 1.0, 0.02));
        }
        g.coll(f, -1.0, -2.25, 1.0, 1.1, if cab { 2.65 } else { 1.8 }, false);
    });
}

/// A farm trailer: a flat bed with low sides on one axle, the drawbar on its jack; on some a few
/// bales, on some an old pallet.
fn trailer(g: &mut Gen, f: &F, p: &Plan) {
    let (cx, cz) = f.p(0.0, 0.0);
    let paint = [0xa8281e, 0x2f5a2e, 0x2a4a8a, 0x7a6a3a][(p.h >> 7) as usize % 4];
    on_ground(g, cx, cz, |g| {
        g.cbox(f, 0x7a6a50, -1.1, -2.4, 1.1, 2.4, 0.95, 1.05);
        for s in [-1.0f32, 1.0] {
            g.cbox(f, paint, s * 1.1 - 0.04, -2.4, s * 1.1 + 0.04, 2.4, 1.05, 1.55);
        }
        g.cbox(f, paint, -1.1, -2.44, 1.1, -2.36, 1.05, 1.55);
        g.cbox(f, paint, -1.1, 2.36, 1.1, 2.44, 1.05, 1.55);
        g.cbox(f, 0x2a2a2a, -0.9, -2.3, 0.9, 2.3, 0.75, 0.95);
        for s in [-1.0f32, 1.0] {
            wheel(g, f, s * 1.05, 0.4, 0.5, 0.5, 0.3, 0x9a2a20);
        }
        // the drawbar to the front, down on its jack
        let (a, c) = (f.v(-0.6, 0.8, -2.3), f.v(0.0, 0.45, -3.6));
        beam(g.p.col(0x2a2a2a), a, c, 0.1);
        let (a, c) = (f.v(0.6, 0.8, -2.3), f.v(0.0, 0.45, -3.6));
        beam(g.p.col(0x2a2a2a), a, c, 0.1);
        let j = f.v(0.0, 0.0, -3.4);
        rod(g.p.near(0x2a2a2a), j, j + v3(0.0, 0.5, 0.0), 0.05, 5, true);
        g.coll(f, -1.15, -3.6, 1.15, 2.45, 1.55, false);
        if p.kind != Kind::Sheep {
            for k in 0..2 {
                let (wx, wz) = f.p(0.0, -1.2 + k as f32 * 2.4);
                bale_at(g, PropModel::RoundBaleHay, wx, wz, 1.05, f.yaw());
            }
        }
    });
}

/// A quad bike: four fat tyres, a seat, racks fore and aft, the bars.
fn quad_bike(g: &mut Gen, f: &F, paint: u32) {
    let (cx, cz) = f.p(0.0, 0.0);
    on_ground(g, cx, cz, |g| {
        for (x, z) in [(-0.45f32, -0.6f32), (0.45, -0.6), (-0.45, 0.6), (0.45, 0.6)] {
            wheel(g, f, x, z, 0.3, 0.3, 0.24, 0x8a8a8a);
        }
        g.cbox(f, paint, -0.38, -0.95, 0.38, 0.95, 0.45, 0.75);
        g.cbox(f, 0x1a1a1a, -0.18, -0.05, 0.18, 0.6, 0.75, 0.9);
        g.cbox(f, paint, -0.5, -0.95, 0.5, -0.55, 0.75, 0.8);
        for z in [-0.95f32, 0.7] {
            for k in 0..3 {
                let x = -0.4 + k as f32 * 0.4;
                g.nbox(f, 0x2a2a2a, x - 0.015, z, x + 0.015, z + 0.3, 0.85, 0.88);
            }
            g.nbox(f, 0x2a2a2a, -0.42, z, 0.42, z + 0.3, 0.82, 0.85);
        }
        let s = f.v(0.0, 0.8, -0.4);
        rod(g.p.col(0x2a2a2a), s, f.v(0.0, 1.05, -0.5), 0.04, 5, false);
        beam(g.p.col(0x2a2a2a), f.v(-0.4, 1.05, -0.5), f.v(0.4, 1.05, -0.5), 0.045);
        g.cbox(f, paint, -0.2, -0.62, 0.2, -0.45, 0.8, 0.98);
        g.coll(f, -0.6, -1.0, 0.6, 1.0, 1.05, false);
    });
}

/// A Land Rover-style pickup, no badges: a square body, flat-topped wings, a short cab with its
/// white roof, a dropside back, the spare on the bonnet.
fn pickup(g: &mut Gen, f: &F, paint: u32) {
    let (cx, cz) = f.p(0.0, 0.0);
    on_ground(g, cx, cz, |g| {
        // front at -z: the bonnet and wings, the grille
        g.cbox(f, 0x1e1e1e, -0.85, -2.25, 0.85, 2.1, 0.38, 0.55);
        g.cbox(f, paint, -0.88, -2.2, 0.88, -0.65, 0.55, 1.1);
        g.cbox(f, paint, -0.62, -2.15, 0.62, -0.65, 1.1, 1.22);
        g.cbox(f, 0x1e1e1e, -0.6, -2.24, 0.6, -2.19, 0.6, 1.1);
        for s in [-1.0f32, 1.0] {
            g.p.glow(0xe8e2c8).prism(&(f.mat(s * 0.68, 0.92, -2.21) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), -PI / 2.0).to_homogeneous()), 0.1, 0.1, 0.03, 8, true);
        }
        // the spare on the bonnet
        let sp = f.v(0.0, 1.22, -1.4);
        g.p.col(0x1c1c1c).prism(&tr(sp.x, sp.y, sp.z), 0.36, 0.36, 0.2, 10, true);
        // the cab: body, glass, white roof
        g.cbox(f, paint, -0.88, -0.65, 0.88, 0.55, 0.55, 1.3);
        g.cbox(f, paint, -0.86, -0.55, 0.86, 0.55, 1.3, 1.95);
        g.cbox(f, 0xe6e4dc, -0.89, -0.62, 0.89, 0.6, 1.95, 2.02);
        let glass = |g: &mut Gen, m: Matrix4<f32>, s: V3| g.p.gloss(GLASS).cuboid_m(&m, s, (1.0, 1.0, 1.0));
        glass(g, f.mat(0.0, 1.63, -0.57), v3(1.5, 0.55, 0.02));
        glass(g, f.mat(0.0, 1.63, 0.57), v3(1.2, 0.45, 0.02));
        for s in [-1.0f32, 1.0] {
            glass(g, f.mat(s * 0.875, 1.63, 0.0), v3(0.02, 0.5, 0.9));
        }
        // the back: a dropside tub
        g.cbox(f, paint, -0.88, 0.55, 0.88, 2.15, 0.55, 0.75);
        for s in [-1.0f32, 1.0] {
            g.cbox(f, paint, s * 0.86 - 0.03, 0.55, s * 0.86 + 0.03, 2.15, 0.75, 1.3);
        }
        g.cbox(f, paint, -0.88, 2.1, 0.88, 2.16, 0.75, 1.3);
        // wheels
        for (x, z) in [(-0.78f32, -1.45f32), (0.78, -1.45), (-0.78, 1.35), (0.78, 1.35)] {
            wheel(g, f, x, z, 0.4, 0.4, 0.26, 0x9a9e9c);
        }
        g.coll(f, -0.9, -2.25, 0.9, 2.16, 2.0, false);
    });
}

/// Round bales stacked lying, in a pyramid: `n` along the bottom (along the frame's z).
fn bale_stack(g: &mut Gen, f: &F, m: PropModel, n: usize) {
    let (cx, cz) = f.p(0.0, 0.0);
    on_ground(g, cx, cz, |g| {
        for layer in 0..n {
            for i in 0..(n - layer) {
                let z = (i as f32 - (n - layer - 1) as f32 / 2.0) * 1.26;
                for col in 0..2 {
                    let (wx, wz) = f.p(-0.62 + col as f32 * 1.24, z);
                    bale_at(g, m, wx, wz, layer as f32 * 1.07, f.yaw());
                }
            }
        }
        g.coll(f, -1.3, -(n as f32) * 0.63, 1.3, n as f32 * 0.63, n as f32 * 1.07 + 0.2, false);
    });
}

/// The muck heap: a steaming brown mound against the yard wall.
fn muck_heap(g: &mut Gen, y: &Yard, x: f32, z: f32) {
    let c = y.at(x, z);
    let gy = ground_y(c[0], c[1]);
    g.p.col(0x4a3a26).ball(v3(c[0], gy - 0.3, c[1]), v3(2.6, 1.7, 2.2), 10, 5, pal_uv(0x4a3a26));
    g.p.col(0x5e4a2e).ball(v3(c[0] + 0.8, gy + 0.6, c[1] - 0.4), v3(1.4, 0.9, 1.2), 8, 4, pal_uv(0x5e4a2e));
    g.c.colliders.push(Collider { min_x: c[0] - 1.8, max_x: c[0] + 1.8, min_z: c[1] - 1.6, max_z: c[1] + 1.6, h: gy + 1.3, los: false });
}

/// Old machinery left in the nettles: a plough and a hay turner, rusted, the nettles round them.
fn machinery(g: &mut Gen, f: &F, h: u32) {
    let (cx, cz) = f.p(0.0, 0.0);
    let rust = 0x7a4a2a;
    on_ground(g, cx, cz, |g| {
        // a three-furrow plough on its frame, down on its nose
        let a = f.v(-1.8, 0.45, -1.6);
        let c = f.v(-1.8, 0.65, 1.4);
        beam(g.p.near(rust), a, c, 0.12);
        for k in 0..3 {
            let z = -1.0 + k as f32 * 0.9;
            let top = f.v(-1.8, 0.6, z);
            let foot = f.v(-1.5, 0.1, z + 0.3);
            beam(g.p.near(rust), top, foot, 0.08);
            g.p.near(0x5a3a22).cuboid_m(&(f.mat(-1.4, 0.12, z + 0.35) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), 0.6).to_homogeneous()), v3(0.5, 0.2, 0.05), (1.0, 1.0, 1.0));
        }
        // a hay turner: its frame and two spoked wheels, one dropped
        for (x, tilt) in [(0.8f32, 0.0f32), (2.2, 0.5)] {
            let c = f.v(x, 0.75, 0.6);
            let m = tr(c.x, c.y, c.z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), f.yaw()).to_homogeneous() * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), tilt).to_homogeneous();
            for k in 0..6 {
                let a = k as f32 * PI / 6.0;
                let d = v3(0.0, a.cos() * 0.7, a.sin() * 0.7);
                let p0 = m.transform_point(&nalgebra::Point3::from(-d)).coords;
                let p1 = m.transform_point(&nalgebra::Point3::from(d)).coords;
                beam(g.p.near(rust), p0, p1, 0.03);
            }
        }
        beam(g.p.near(rust), f.v(0.8, 0.75, 0.6), f.v(2.2, 0.6, 0.6), 0.08);
        beam(g.p.near(rust), f.v(1.5, 0.7, 0.6), f.v(1.5, 0.45, -1.4), 0.07);
        // the nettles: dark clumps round and through it all
        for k in 0..16 {
            let hh = hash(h as i32, k, 0x0fa2_3e14);
            let x = -3.2 + (hh % 64) as f32 / 10.0;
            let z = -2.4 + ((hh >> 7) % 52) as f32 / 10.0;
            let s = 0.45 + ((hh >> 13) % 5) as f32 * 0.1;
            let p = f.v(x, 0.0, z);
            g.p.near(if k % 3 == 0 { 0x3a5a26 } else { 0x2e4a1e }).ball(p + v3(0.0, s * 0.45, 0.0), v3(s, s * 0.8, s), 6, 3, pal_uv(if k % 3 == 0 { 0x3a5a26 } else { 0x2e4a1e }));
        }
        g.coll(f, -2.0, -1.7, 2.6, 1.5, 0.9, false);
    });
}

/// A farm's collie standing watching the yard (the stray dogs' running dog, `T_COLLIE`): drawn
/// near by only, as the planting's nearest level (the mesh is the strays' close one).
fn collie(g: &mut Gen, x: f32, z: f32, yaw: f32) {
    let gy = ground_y(x, z) - g.lift;
    let m = tr(x, gy, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous() * Matrix4::new_scaling(0.82);
    for part in crate::meshgen::hound_models() {
        for lod in [0] {
            g.p.veg(lod, T_COLLIE).append(&part.geo, &(m * tr(part.pivot.x, part.pivot.y, part.pivot.z)));
        }
    }
}

/// A galvanised water trough on the yard's side.
fn trough(g: &mut Gen, f: &F) {
    let (cx, cz) = f.p(0.0, 0.0);
    on_ground(g, cx, cz, |g| {
        g.cbox(f, 0x9da3a3, -1.2, -0.35, 1.2, 0.35, 0.0, 0.6);
        g.p.gloss(0x3a4448).cuboid_m(&f.mat(0.0, 0.55, 0.0), v3(2.3, 0.02, 0.6), (1.0, 1.0, 1.0));
        g.coll(f, -1.2, -0.35, 1.2, 0.35, 0.6, false);
    });
}

/// The hens' house: a timber hut on legs, a ramp to its pop-hole, its felt roof.
fn hen_house(g: &mut Gen, f: &F) {
    let (cx, cz) = f.p(0.0, 0.0);
    on_ground(g, cx, cz, |g| {
        for (x, z) in [(-0.9f32, -0.7f32), (0.9, -0.7), (-0.9, 0.7), (0.9, 0.7)] {
            g.nbox(f, 0x5a4a36, x - 0.05, z - 0.05, x + 0.05, z + 0.05, 0.0, 0.5);
        }
        g.boxw(f, T_FENCE, -1.0, -0.8, 1.0, 0.8, 0.5, 1.6);
        g.lean_roof(f, T_FELT, -1.15, -0.95, 1.15, 0.95, 1.85, 1.55);
        g.cbox(f, 0x2a2420, -0.2, -0.82, 0.2, -0.79, 0.55, 0.9);
        beam(g.p.near(0x6a5a44), f.v(0.0, 0.55, -0.85), f.v(0.0, 0.02, -1.8), 0.05);
        g.coll(f, -1.0, -0.8, 1.0, 0.8, 1.85, false);
    });
}

/// A gatepost: a square timber post on the ground at (x, z).
fn gate_post(g: &mut Gen, f: &F, x: f32, z: f32) {
    let (wx, wz) = f.p(x, z);
    on_ground(g, wx, wz, |g| {
        g.cbox(f, 0x5e4a34, x - 0.1, z - 0.1, x + 0.1, z + 0.1, -0.2, 1.45);
        g.coll(f, x - 0.12, z - 0.12, x + 0.12, z + 0.12, 1.45, false);
    });
}

/// A five-barred field gate hung on the post at (x, z), `len` long along the frame's +x, swung by
/// `swing` radians about the post (towards local -z for a positive swing); galvanised or timber.
fn gate(g: &mut Gen, f: &F, x: f32, z: f32, len: f32, swing: f32, galv: bool) {
    let (wx, wz) = f.p(x, z);
    let col = if galv { 0x9da3a3 } else { 0x8a7a5a };
    let t = if galv { 0.045 } else { 0.08 };
    let gy = ground_y(wx, wz);
    let along = {
        let (a, c) = (f.p(0.0, 0.0), f.p(swing.cos(), -swing.sin()));
        v3(c.0 - a.0, 0.0, c.1 - a.1)
    };
    let p0 = v3(wx, gy, wz) + along * 0.12;
    let at = |u: f32, yv: f32| p0 + along * (u * len) + v3(0.0, yv, 0.0);
    g.lifted(0.0, |g| {
        for yv in [0.25f32, 0.48, 0.71, 0.94, 1.2] {
            beam(g.p.near(col), at(0.0, yv), at(1.0, yv), t);
        }
        for u in [0.0f32, 1.0] {
            beam(g.p.near(col), at(u, 0.18), at(u, 1.25), t * 1.4);
        }
        beam(g.p.near(col), at(0.0, 1.2), at(0.85, 0.3), t);
        beam(g.p.near(col), at(0.42, 0.25), at(0.42, 1.2), t);
    });
    let mid = at(0.5, 0.0);
    g.c.colliders.push(Collider { min_x: mid.x - 0.3, max_x: mid.x + 0.3, min_z: mid.z - 0.3, max_z: mid.z + 0.3, h: gy + 1.2, los: false });
}

// ---------------------------------------------------------------------------------------------
// The lane end
// ---------------------------------------------------------------------------------------------

/// Where a farm's track comes out on a road: the point there, and the way back up the track.
fn lane_end(n: &Net, pl: &Place) -> Option<(P, P)> {
    let start = add([pl.x, pl.z], mul(pl.face, FARM_YARD.1.abs() + 4.0));
    let (mut e, mut fwd) = n.edges.iter().enumerate().filter(|(_, ed)| ed.class == Class::Track).find_map(|(i, ed)| {
        if dist(ed.pts[0], start) < 4.0 {
            Some((i, true))
        } else if dist(ed.pts[ed.pts.len() - 1], start) < 4.0 {
            Some((i, false))
        } else {
            None
        }
    })?;
    for _ in 0..24 {
        let ed = &n.edges[e];
        let end = if fwd { ed.b } else { ed.a };
        let nd = &n.nodes[end as usize];
        let on: Vec<&(u32, bool)> = nd.out.iter().filter(|o| o.0 as usize != e).collect();
        if on.len() == 1 && n.edges[on[0].0 as usize].class == Class::Track {
            e = on[0].0 as usize;
            fwd = !on[0].1;
            continue;
        }
        if on.is_empty() {
            return None;
        }
        let pts = &ed.pts;
        let (q, back) = if fwd { (pts[pts.len() - 1], pts[pts.len().saturating_sub(4)]) } else { (pts[0], pts[3.min(pts.len() - 1)]) };
        return Some(([nd.x, nd.z], unit(sub(back, q))));
    }
    None
}

/// Where a farm's name board stands: beside its track, a little way up from the road it comes
/// out on, clear of every carriageway; and which way it faces (to the road).
pub(crate) fn board_spot(n: &Net, pl: &Place) -> Option<(P, P)> {
    let ok = |p: P| n.clearance(p, |_| true, |c| c.half() + c.verge()) >= 0.8 && super::signs::off_carriageway(n, p, 1.0);
    let side = if name_key(&pl.name) % 2 == 0 { 1.0 } else { -1.0 };
    if let Some((q, up)) = lane_end(n, pl) {
        for d in [7.0f32, 9.0, 11.0, 14.0, 18.0] {
            for s in [side, -side] {
                let p = add(add(q, mul(up, d)), mul([-up[1] * s, up[0] * s], 4.2));
                if ok(p) {
                    return Some((p, mul(up, -1.0)));
                }
            }
        }
    }
    // (a farm with no track, its yard hard by the road: beside the yard's mouth)
    let f = F::facing(pl.x, pl.z, pl.face);
    for x in [side * 6.0, -side * 6.0, side * 9.0, -side * 9.0] {
        let (a, b) = f.p(x, FARM_YARD.1 - 2.5);
        if ok([a, b]) {
            return Some(([a, b], pl.face));
        }
    }
    None
}

/// The farms' name boards (and their eggs and logs) that stand in this tile.
pub(super) fn boards(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    for pl in n.layout.places.iter().filter(|p| p.kind == "farm") {
        let Some((p, face)) = board_spot(n, pl) else { continue };
        if p[0] < x0 || p[0] >= x0 + CELL || p[1] < z0 || p[1] >= z0 + CELL {
            continue;
        }
        let plan = plan(pl);
        let f = F::facing(p[0], p[1], face);
        let name = pl.name.as_str();
        let px = (1.7 / (name.chars().count() as f32 * 6.0)).min(0.02);
        let w = name.chars().count() as f32 * 6.0 * px + 0.3;
        let (back, ink) = if plan.h % 3 == 0 { (0x2f4a32, 0xf2eee2) } else { (0xf0ece2, 0x1c1c1c) };
        on_ground(g, p[0], p[1], |g| {
            for s in [-1.0f32, 1.0] {
                let x = s * (w / 2.0 - 0.12);
                g.cbox(&f, 0x5e4a34, x - 0.05, 0.0, x + 0.05, 0.1, -0.2, 1.75);
            }
            g.cbox(&f, back, -w / 2.0, -0.04, w / 2.0, 0.0, 1.15, 1.6);
            g.sign(&f, name, 0.0, 1.3, -0.045, px, ink);
            if let Some(text) = plan.board {
                // a hand-painted board under it, red on white
                let px2 = (1.2 / (text.chars().count() as f32 * 6.0)).min(0.022);
                let w2 = text.chars().count() as f32 * 6.0 * px2 + 0.2;
                g.cbox(&f, 0xf4f0e6, -w2 / 2.0, -0.08, w2 / 2.0, -0.04, 0.55, 0.95);
                g.sign(&f, text, 0.0, 0.68, -0.085, px2, 0xb02018);
            }
            g.coll(&f, -w / 2.0, -0.1, w / 2.0, 0.1, 1.6, false);
            // a dairy's old churn stand at the lane end, two churns left on it
            if plan.kind == Kind::Dairy {
                // (on the side of the board away from the track)
                let room = |x: f32| {
                    let (a, b) = f.p(x, 0.0);
                    n.clearance([a, b], |_| true, |c| c.half() + c.verge())
                };
                let s = if room(w / 2.0 + 1.4) >= room(-w / 2.0 - 1.4) { w / 2.0 + 1.4 } else { -w / 2.0 - 1.4 };
                g.cbox(&f, 0x9a927e, s - 0.7, -0.6, s + 0.7, 0.6, 0.0, 0.95);
                for k in 0..2 {
                    let (cx, cz) = f.p(s - 0.3 + k as f32 * 0.6, 0.0);
                    g.p.col(0xb8bcbe).prism(&tr(cx, 0.95, cz), 0.2, 0.2, 0.55, 10, true);
                    g.p.col(0xa8acae).prism(&tr(cx, 1.5, cz), 0.2, 0.12, 0.12, 10, true);
                }
                g.coll(&f, s - 0.7, -0.6, s + 0.7, 0.6, 1.0, false);
            }
        });
    }
}

// ---------------------------------------------------------------------------------------------
// From afar
// ---------------------------------------------------------------------------------------------

/// The stand-ins for the distant map (`graph::place_far`): each building that stands as a box a
/// little inside it, drawn where the farm's tile is not.
pub(super) fn far(out: &mut FarCell, pl: &Place) {
    let n = roads::net();
    for b in fit(n, pl).1 {
        let (x0, z0, x1, z1) = b.r;
        let (mx, mz) = b.f.p((x0 + x1) * 0.5, (z0 + z1) * 0.5);
        let gy = ground_y(mx, mz);
        let g = &mut out.soft;
        g.uv_fix = Some(pal_uv(b.hex));
        g.cuboid_m(&b.f.mat((x0 + x1) * 0.5, gy + b.h * 0.5 - 0.6, (z0 + z1) * 0.5), v3((x1 - x0 - 1.2).max(0.4), b.h, (z1 - z0 - 1.2).max(0.4)), (1.0, 1.0, 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::graph::tests::{check, tile_hashes};

    /// The tile of each kind of farm, and one with a house of each kind (the farm's point: its
    /// house and barns, its yard, its stand-in from afar).
    const TILES: &[(&str, f32, f32)] = &[
        ("howe farm", -1090.0, -1500.0),
        ("gill head farm", -2200.0, -880.0),
        ("cold keld farm", -2440.0, 700.0),
        ("ings farm", -680.0, 700.0),
    ];

    /// What each farm's tile hashed to when this was written (`TILE_GOLDEN=1 cargo test -p
    /// chore_core --release golden_farm -- --nocapture` prints the table).
    /// Blessed: V38, the farmsteads as first built (a dairy, a sheep farm with a longhouse, an
    /// arable farm with a rendered house, a sheep farm with a cart shed).
    /// Re-blessed (integration F, the farms over the rest): every farm near tile and the far
    /// stand-ins of howe, cold keld and ings farm, for three causes, checked by building main with
    /// the ground and farm branches alone (merge-tree 6a68a13) and the sign font on top: (1) the
    /// lattice ground under everything (that tree gives every far value here); (2) T_COLLIE is
    /// slot T_PITCH + 16 here, not + 1, and the collie's `veg` part hashes its texture id (with it
    /// renumbered so, that tree gives howe, gill head and ings near here exactly); (3) cold keld
    /// near also has its lane-end name board lettered by `Gen::sign`, now in the sign font (the
    /// sign font on top gives it exactly).
    /// Re-blessed (integration F, the hedgerows over the farms): every farm tile near and far: the
    /// shaped hedgerows round the farmsteads' fields (still out of the farmsteads) and the far
    /// map's hedge ridges, which the merge keeps out of the farmsteads as the tile's hedges are
    /// kept (without that, cold keld far is 0x7e523b101c4f21e6 and gill head far
    /// 0xab6edad6893e12e1, ridges across their yards).
    const GOLDEN: &[(&str, u64, u64)] = &[
        ("howe farm", 0x1a5572f2e6a3f3d6, 0xf3d0abe92b1215ed),
        ("gill head farm", 0x6682264b8c36d64d, 0xb999fe35fb3e45a4),
        ("cold keld farm", 0x04a95994d632390a, 0xfabf6cd954ee71c1),
        ("ings farm", 0x225a701e24637a9d, 0x0a6c40468b4e308f),
    ];

    /// Characterisation: every farm tile of `TILES` is built as it was.
    #[test]
    fn every_golden_farm_tile_is_built_as_it_was() {
        check(&tile_hashes(TILES), GOLDEN);
    }

    /// What each layer of each farm's tile hashed to when this was written (`TILE_GOLDEN=1 cargo
    /// test -p chore_core --release golden_farm -- --nocapture` prints the table).
    const GOLDEN_LAYERS: &[(&str, &str, u64)] = &[
        ("howe farm", "ground",
            0xa92a65af19c7666a),
        ("howe farm", "carriageway",
            0xa8894635f17b2f58),
        ("howe farm", "country",
            0xfbf80a272be0bd03),
        ("howe farm", "site farm",
            0xf6ad1cf710c1599e),
        ("howe farm", "far",
            0xf3d0abe92b1215ed),
        ("gill head farm", "ground",
            0x898f081a00a7393d),
        ("gill head farm", "carriageway",
            0x28721d9ba83129be),
        ("gill head farm", "country",
            0xc9a34f71a5df74d7),
        ("gill head farm", "site farm",
            0x142fdc05a1f04211),
        ("gill head farm", "far",
            0xb999fe35fb3e45a4),
        ("cold keld farm", "ground",
            0xc90ef097c1c48ab1),
        ("cold keld farm", "carriageway",
            0x63546951cae6bb5e),
        ("cold keld farm", "pavements",
            0x53942924d8a95798),
        ("cold keld farm", "furniture",
            0x6b3f5b92f369993b),
        ("cold keld farm", "country",
            0xb07012d2ac71e2ec),
        ("cold keld farm", "site farm",
            0xf864b41d1d2c4153),
        ("cold keld farm", "far",
            0xfabf6cd954ee71c1),
        ("ings farm", "ground",
            0x31ded237129f628d),
        ("ings farm", "carriageway",
            0x5b6fcc8e94979813),
        ("ings farm", "country",
            0xa248fc04578ffd28),
        ("ings farm", "site farm",
            0xe1c17eef029a2b89),
        ("ings farm", "far",
            0x0a6c40468b4e308f),
    ];

    /// Characterisation: every layer of every farm tile of `TILES` is built as it was; and (once,
    /// as the layers came in) the whole tiles hash as they did.
    #[test]
    fn every_golden_farm_tile_layer_is_built_as_it_was() {
        let (rows, whole) = crate::town::graph::tests::tile_layers(TILES);
        let old: Vec<(&str, u64)> = GOLDEN.iter().map(|g| (g.0, g.1)).collect();
        assert_eq!(whole, old, "the tiles are not built as they were before the layers");
        crate::town::graph::tests::check_layers(&rows, GOLDEN_LAYERS);
    }

    /// The farms are not alike: no two have the same house, barn, side and store, there are
    /// dairies, sheep farms and arable farms among them, and every one has its house and barn
    /// standing clear of the roads.
    #[test]
    fn farms_differ_and_stand_clear() {
        let n = roads::net();
        let farms: Vec<&Place> = n.layout.places.iter().filter(|p| p.kind == "farm").collect();
        let mut seen = std::collections::HashSet::new();
        let mut kinds = std::collections::HashSet::new();
        for pl in &farms {
            let (p, b) = fit(n, pl);
            println!("{} at {:.1},{:.1} face {:.3},{:.3}: {:?} house {} side {} {:?} {:?} {:?} {:?}", pl.name, pl.x, pl.z, pl.face[0], pl.face[1], p.kind, p.house, p.side, p.barn, p.store, p.board, b.iter().map(|b| b.bit).collect::<Vec<_>>());
            assert!(seen.insert((p.house, p.side as i32, p.barn, p.kind, p.store)), "{} is the same as another farm", pl.name);
            kinds.insert(p.kind);
            assert!(b.iter().any(|b| b.bit == Bit::House) && b.iter().any(|b| b.bit == Bit::Barn), "{} has no room for its house or barn", pl.name);
        }
        assert_eq!(kinds.len(), 3, "dairy, sheep and arable farms");
        // what a farm's tile costs, drawn near and from mid-distance (`Parts::near` and the
        // collie's planting levels are left out beyond them)
        for pl in &farms {
            let (ci, cj) = crate::grid::cell_of(pl.x, pl.z);
            let parts = crate::town::gen_cell(ci, cj).1;
            let tris = |g: &crate::meshgen::Geo| g.t.len();
            let all = tris(&parts.solid) + tris(&parts.gloss) + tris(&parts.glow) + parts.tex.iter().map(|t| tris(&t.1)).sum::<usize>() + parts.glass.iter().map(|t| tris(&t.1)).sum::<usize>();
            let veg: usize = parts.veg[0].iter().map(|t| tris(&t.1)).sum();
            let (hi, hj) = crate::grid::cell_of(-1000.0, 205.0);
            let country = crate::town::gen_cell(hi, hj).1;
            let ctris = tris(&country.solid) + country.tex.iter().map(|t| tris(&t.1)).sum::<usize>();
            println!("(a country tile, hare ings: {ctris})");
            println!("{}: tile {} triangles always, {} more near (of which {} the collie)", pl.name, all, tris(&parts.near) + veg, parts.veg[0].iter().filter(|t| t.0 == T_COLLIE).map(|t| tris(&t.1)).sum::<usize>());
        }
        assert!(farms.iter().filter(|pl| board_spot(n, pl).is_some()).count() >= farms.len() - 1, "every farm (but at most one) has its name board at the lane end");
    }
}
