//! What is drawn and solid of the docks on Skel Beck staithe (`crate::docks` is the plan): Mallone's
//! warehouse with its interior (main floor and racking, the store room, the office, the back),
//! the quay with its coping, bollards and ladders, two dockside cranes, containers, pallets and
//! drums, the kennel, the watchman's cabin, sodium lamps on tall columns, and the chain-link
//! fence and gate round the yard (`chain_fence`, which the docks area's boundary uses too).
//! Built once, on the tile the warehouse stands in.
use super::*;
use crate::docks::*;
use crate::gfx::{Light, LightKind};
use crate::math::hash;

const STEEL: u32 = 0x2f4a5a;
const RACK_BLUE: u32 = 0x2a4f8a;
const RACK_ORANGE: u32 = 0xd06a2a;
const PALLET: u32 = 0x9a7a52;
const CARTON: u32 = 0xb89a6a;
const WRAP: u32 = 0xcac6ba;
const BLOCK: u32 = 0xb8b2a4;
const ROOF_IN: u32 = 0x55595c;
const CRANE: u32 = 0xc9a53a;

/// A chain-link fence from `a` to `b` (local to `f`), `h` high, on concrete-footed posts with
/// three strands of barbed wire along the top. The mesh is the railings' cut-out texture drawn
/// fine, so that it reads as wire at a distance and as a mesh close to.
pub(super) fn chain_fence(g: &mut Gen, f: &F, a: (f32, f32), b: (f32, f32), h: f32, solid: bool) {
    let len = (b.0 - a.0).hypot(b.1 - a.1);
    if len < 0.05 {
        return;
    }
    let n = (len / 3.0).ceil().max(1.0) as usize;
    let l = g.lift;
    for k in 0..n {
        let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
        let (pa, pb) = ((a.0 + (b.0 - a.0) * s0, a.1 + (b.1 - a.1) * s0), (a.0 + (b.0 - a.0) * s1, a.1 + (b.1 - a.1) * s1));
        let (ya, yb) = (g.gy(f, pa.0, pa.1) - l + 0.05, g.gy(f, pb.0, pb.1) - l + 0.05);
        // eight times as fine as a railing, and two rows of it up the height
        let (ua, ub) = (len * s0 * 4.0, len * s1 * 4.0);
        let q = [f.v(pa.0, ya, pa.1), f.v(pb.0, yb, pb.1), f.v(pb.0, yb + h, pb.1), f.v(pa.0, ya + h, pa.1)];
        g.p.tex(T_RAIL).quad2(q, [(ua, 2.4), (ub, 2.4), (ub, 0.0), (ua, 0.0)]);
        // the post at the start of each panel
        let (wx, wz) = f.p(pa.0, pa.1);
        g.p.col(0x8a9096).prism(&tr(wx, ya - 0.05, wz), 0.045, 0.045, h + 0.45, 6, true);
    }
    let (wx, wz) = f.p(b.0, b.1);
    let yb = g.gy(f, b.0, b.1) - l;
    g.p.col(0x8a9096).prism(&tr(wx, yb, wz), 0.045, 0.045, h + 0.5, 6, true);
    // barbed wire: three strands on the cranked tops
    for k in 0..3 {
        let y = h + 0.12 + k as f32 * 0.13;
        let (ya, yb) = (g.gy(f, a.0, a.1) - l + y, g.gy(f, b.0, b.1) - l + y);
        let q = [f.v(a.0, ya, a.1), f.v(b.0, yb, b.1), f.v(b.0, yb + 0.02, b.1), f.v(a.0, ya + 0.02, a.1)];
        g.p.col(0x55595c).quad2(q, [(0.0, 0.0); 4]);
    }
    if solid {
        g.gcoll(f, a.0.min(b.0) - 0.06, a.1.min(b.1) - 0.06, a.0.max(b.0) + 0.06, a.1.max(b.1) + 0.06, h, false);
    }
}

/// A point of an outside wall: `s` along it (x for the north and south walls, z for the others).
fn wall_pt(wall: u8, s: f32) -> (f32, f32) {
    match wall {
        0 => (s, -HALF_Z),
        1 => (s, HALF_Z),
        2 => (-HALF_X, s),
        _ => (HALF_X, s),
    }
}

/// One face of an outside wall between `s0` and `s1`, from `y0` to `y1`, seen from outside or in.
fn wall_face(g: &mut Gen, f: &F, wall: u8, s0: f32, s1: f32, y0: f32, y1: f32, outside: bool) {
    let (lo, hi) = (wall_pt(wall, s0), wall_pt(wall, s1));
    // (as `boxw` winds them: seen from outside, the first point is on the left)
    let out_first_hi = matches!(wall, 0 | 3);
    let (a, b) = if out_first_hi == outside { (hi, lo) } else { (lo, hi) };
    if outside {
        let lower = y1.min(2.0);
        if y0 < lower {
            // a Victorian warehouse: English-bond brick up to the sheeting
            g.wall(f, T_BRICK_EB, a, b, y0, lower);
        }
        if y1 > 2.0 {
            g.wall(f, T_CORRUG, a, b, y0.max(2.0), y1);
        }
    } else {
        let lower = y1.min(2.0);
        if y0 < lower {
            // inside, a later lining of concrete block
            g.wall(f, T_BLOCK, a, b, y0, lower);
        }
        if y1 > 2.0 {
            g.wall(f, T_CORRUG, a, b, y0.max(2.0), y1);
        }
    }
}

/// Height of the roof's underside at `z` (it falls from the ridge to the eaves both ways).
fn roof_y(z: f32) -> f32 {
    RIDGE - (RIDGE - EAVES) * z.abs() / HALF_Z
}

/// A piece of one slope of the roof, x from `a` to `b`, z from `c` to `d` (c < d, both on one
/// side of the ridge): the sheeting on top and the dark underside.
fn roof_piece(g: &mut Gen, f: &F, a: f32, b: f32, c: f32, d: f32) {
    let (tu, tv) = tile_m(T_CORRUG);
    let q = [f.v(a, roof_y(d), d), f.v(b, roof_y(d), d), f.v(b, roof_y(c), c), f.v(a, roof_y(c), c)];
    // the slope from the ridge: c and d are both on one side
    let (vc, vd) = (c.abs() / tv, d.abs() / tv);
    let uv = [(a / tu, vd), (b / tu, vd), (b / tu, vc), (a / tu, vc)];
    // the sheeting faces up on both slopes with this winding (as `gable_roof` has it)
    g.p.tex(T_CORRUG).quad(q, uv);
    let under = q.map(|p| p - v3(0.0, 0.05, 0.0));
    g.p.col(ROOF_IN).quad([under[3], under[2], under[1], under[0]], [(0.0, 0.0); 4]);
}

/// A carton load on a pallet: the pallet's boards and the wrapped cartons on it, from `y`.
fn load(g: &mut Gen, f: &F, x: f32, z: f32, hx: f32, hz: f32, y: f32, h: f32, k: u32) {
    g.cbox(f, PALLET, x - hx, z - hz, x + hx, z + hz, y, y + 0.14);
    let c = [CARTON, WRAP, 0xa88a5a, 0xd2ccbe][(k % 4) as usize];
    g.cbox(f, c, x - hx + 0.05, z - hz + 0.05, x + hx - 0.05, z + hz - 0.05, y + 0.14, y + h);
    // a band of tape round the middle
    g.cbox(f, 0x7a6a4a, x - hx + 0.04, z - 0.04, x + hx - 0.04, z + 0.04, y + 0.14, y + h + 0.005);
}

/// A shipping container, `rot` along x (false) or z (true), 12 by 2.5 by 2.6 m.
fn container(g: &mut Gen, f: &F, x: f32, z: f32, along_z: bool, y: f32, hex: u32) {
    let (hx, hz) = if along_z { (1.25, 6.0) } else { (6.0, 1.25) };
    g.cbox(f, hex, x - hx, z - hz, x + hx, z + hz, y, y + 2.6);
    // the corrugation as ribs on the long sides and the doors at one end
    let n = 16;
    for k in 0..=n {
        let s = -6.0 + 12.0 * k as f32 / n as f32;
        if along_z {
            g.cbox(f, hex, x - hx - 0.04, z + s - 0.08, x + hx + 0.04, z + s + 0.08, y + 0.1, y + 2.5);
        } else {
            g.cbox(f, hex, x + s - 0.08, z - hz - 0.04, x + s + 0.08, z + hz + 0.04, y + 0.1, y + 2.5);
        }
    }
    if along_z {
        g.cbox(f, 0x2a2a2a, x - 1.1, z + hz, x + 1.1, z + hz + 0.04, y + 0.2, y + 2.45);
    } else {
        g.cbox(f, 0x2a2a2a, x + hx, z - 1.1, x + hx + 0.04, z + 1.1, y + 0.2, y + 2.45);
    }
}

/// A dockside crane: a portal on four legs, the cab and machinery house turned on top, and the
/// jib raised out over the water.
fn crane(g: &mut Gen, f: &F, x: f32, z: f32, slew: f32) {
    for (dx, dz) in [(-3.0, -3.0), (3.0, -3.0), (-3.0, 3.0), (3.0, 3.0)] {
        let (wx, wz) = f.p(x + dx, z + dz);
        g.p.col(CRANE).prism(&tr(wx, 0.0, wz), 0.32, 0.26, 9.0, 4, true);
        g.coll(f, x + dx - 0.35, z + dz - 0.35, x + dx + 0.35, z + dz + 0.35, 9.0, true);
        // rail bogies
        g.cbox(f, 0x3a3a3a, x + dx - 0.6, z + dz - 0.3, x + dx + 0.6, z + dz + 0.3, 0.0, 0.5);
    }
    // the portal's top frame and the slewing deck
    g.cbox(f, CRANE, x - 3.3, z - 3.3, x + 3.3, z + 3.3, 9.0, 9.7);
    g.cbox(f, 0x8a7a3a, x - 2.2, z - 2.2, x + 2.2, z + 2.2, 9.7, 10.0);
    // the house, turned to the jib
    let (wx, wz) = f.p(x, z);
    let rot = |lx: f32, lz: f32| -> V3 { v3(wx + lx * slew.cos() + lz * slew.sin(), 0.0, wz - lx * slew.sin() + lz * slew.cos()) };
    let m = tr(wx, 11.6, wz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), slew).to_homogeneous();
    g.p.col(CRANE).cuboid_m(&m, v3(3.6, 3.2, 5.0), (1.0, 1.0, 1.0));
    let mc = tr(rot(0.0, 3.0).x, 11.2, rot(0.0, 3.0).z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), slew).to_homogeneous();
    g.p.col(0x2a3a44).cuboid_m(&mc, v3(1.8, 1.8, 1.6), (1.0, 1.0, 1.0));
    // the jib: a long box raised at forty degrees, out from the front of the house
    let lift = 0.7f32;
    let len = 24.0f32;
    let foot = rot(0.0, 3.4);
    let mj = tr(foot.x, 12.0, foot.z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), slew).to_homogeneous() * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), -lift).to_homogeneous() * tr(0.0, 0.0, len * 0.5);
    g.p.col(CRANE).cuboid_m(&mj, v3(0.9, 0.9, len), (1.0, 1.0, 1.0));
    // the hook hanging from its head
    let head = mj.transform_point(&nalgebra::Point3::new(0.0, 0.0, len * 0.5)).coords;
    let mh = tr(head.x, head.y - 9.0, head.z);
    g.p.col(0x2a2a2a).cuboid_m(&mh, v3(0.04, 18.0, 0.04), (1.0, 1.0, 1.0));
    g.p.col(0xd8a020).cuboid(v3(head.x, head.y - 18.2, head.z), v3(0.5, 0.6, 0.3));
    // the counterweight behind
    let back = rot(0.0, -3.2);
    g.p.col(0x4a4a48).cuboid(v3(back.x, 11.0, back.z), v3(3.2, 2.0, 1.4));
}

/// The gantry crane of `BLENDSWAP_DOCKCRANE` (assets/blendswap.py, `bs_dockcrane`): a slewing
/// crane on a gantry that runs along the quay over three trestles, centred on (x, z).
fn gantry_crane(g: &mut Gen, f: &F, x: f32, z: f32) {
    let (wx, wz) = f.p(x, z);
    // the model's gantry runs along its z: a quarter turn lays it along the quay
    g.model0(PropModel::BsDockCrane, wx, wz, f.yaw() + PI / 2.0);
    for t in GANTRY_TRESTLES {
        g.coll(f, x + t - 0.8, z + GANTRY_OFF - 1.4, x + t + 0.8, z + GANTRY_OFF + 1.4, 13.0, true);
    }
}
/// Where the gantry crane's trestles stand along it from its middle, and how far they stand to
/// the water's side of it (metres; the slewing house overhangs the other way).
const GANTRY_TRESTLES: [f32; 3] = [-16.5, -1.5, 13.5];
const GANTRY_OFF: f32 = 2.5;

/// A sodium lamp on a tall steel column, its lantern out over where it lights.
fn tall_lamp(g: &mut Gen, f: &F, x: f32, z: f32) {
    let (wx, wz) = f.p(x, z);
    let base = ground_y(wx, wz) - g.lift;
    g.p.col(0x5a5f63).prism(&tr(wx, base, wz), 0.16, 0.09, LAMP_H, 6, false);
    g.p.col(0x4a4f53).cuboid(v3(wx, base + LAMP_H + 0.04, wz), v3(1.1, 0.14, 0.4));
    g.p.lamp(0xffb45a).cuboid(v3(wx, base + LAMP_H - 0.06, wz), v3(0.9, 0.08, 0.3));
    let y = base + LAMP_H - 0.2;
    g.p.lights.push(Light { kind: LightKind::Lamp, pos: v3(wx, y, wz), dir: v3(0.0, -1.0, 0.0), color: LAMP_COLOR, power: 1.25 });
    g.coll(f, x - 0.2, z - 0.2, x + 0.2, z + 0.2, base + LAMP_H, false);
}

/// The warehouse and the docks round it, in the warehouse's frame. `g` is the tile it stands in.
pub(super) fn build(g: &mut Gen) {
    let Some((ox, oz, floor)) = origin() else { return };
    let f = F::new(ox, oz, 0);
    g.lifted(floor, |g| {
        shell(g, &f);
        inside(g, &f);
        rooms(g, &f);
        outside(g, &f);
    });
}

fn shell(g: &mut Gen, f: &F) {
    // the floor: power-floated concrete, a shade darker than the yard
    g.cbox(f, 0x8c8a84, -HALF_X, -HALF_Z, HALF_X, HALF_Z, 0.0, 0.07);
    // a painted walkway line along the loading floor
    g.cbox(f, 0xd8b83a, -20.0, 5.0, 10.0, 5.12, 0.07, 0.075);
    g.cbox(f, 0xd8b83a, -20.0, 12.0, 10.0, 12.12, 0.07, 0.075);
    // the walls, broken by their openings, with a lintel over each
    for wall in 0..4u8 {
        let (lo, hi) = if wall < 2 { (-HALF_X, HALF_X) } else { (-HALF_Z, HALF_Z) };
        let mut ops: Vec<(f32, f32, f32)> = OPENINGS.iter().filter(|o| o.0 == wall).map(|o| (o.1, o.2, o.3)).collect();
        ops.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut at = lo;
        let mut pieces = vec![];
        for (a, b, h) in &ops {
            pieces.push((at, *a, 0.0));
            pieces.push((*a, *b, *h));
            at = *b;
        }
        pieces.push((at, hi, 0.0));
        for (s0, s1, open) in pieces {
            if s1 - s0 < 0.01 {
                continue;
            }
            for outside in [true, false] {
                wall_face(g, f, wall, s0, s1, open, EAVES, outside);
            }
            let (p0, p1) = (wall_pt(wall, s0), wall_pt(wall, s1));
            if open == 0.0 {
                // solid: a collider the thickness of the wall
                let (x0, z0, x1, z1) = (p0.0.min(p1.0) - 0.15, p0.1.min(p1.1) - 0.15, p0.0.max(p1.0) + 0.15, p0.1.max(p1.1) + 0.15);
                g.coll(f, x0, z0, x1, z1, EAVES, true);
            } else {
                // the opening's frame: jambs and a head of steel
                for p in [p0, p1] {
                    g.cbox(f, 0x3a3f44, p.0 - 0.18, p.1 - 0.18, p.0 + 0.18, p.1 + 0.18, 0.0, open);
                }
                let (x0, z0, x1, z1) = (p0.0.min(p1.0) - 0.18, p0.1.min(p1.1) - 0.18, p0.0.max(p1.0) + 0.18, p0.1.max(p1.1) + 0.18);
                g.cbox(f, 0x3a3f44, x0, z0, x1, z1, open, open + 0.2);
                if open > 4.0 {
                    // a roller shutter, rolled up in its box over the bay, and its guides
                    g.cbox(f, 0x8a9096, x0, z0 - 0.25, x1, z1 + 0.25, open + 0.2, open + 0.85);
                    // hazard paint on the jambs
                    for p in [p0, p1] {
                        g.cbox(f, 0xd8b83a, p.0 - 0.2, p.1 - 0.2, p.0 + 0.2, p.1 + 0.2, 0.0, 1.0);
                    }
                }
            }
        }
    }
    // the gables
    for x in [-HALF_X, HALF_X] {
        let q = [f.v(x, EAVES, -HALF_Z), f.v(x, EAVES, HALF_Z), f.v(x, RIDGE, 0.0), f.v(x, RIDGE, 0.0)];
        g.p.col(0x7d868c).quad2(q, [(0.0, 0.0); 4]);
    }
    // the roof, with its roof-lights left open
    for (c, d) in [(-HALF_Z, 0.0), (0.0, HALF_Z)] {
        let lights: Vec<Rect> = SKYLIGHTS.iter().copied().filter(|s| s.1 >= c - 0.01 && s.3 <= d + 0.01).collect();
        let mut xs = vec![-HALF_X - 0.3, HALF_X + 0.3];
        for s in &lights {
            xs.push(s.0);
            xs.push(s.2);
        }
        xs.sort_by(|a, b| a.total_cmp(b));
        for w in xs.windows(2) {
            let (a, b) = (w[0], w[1]);
            if b - a < 0.01 {
                continue;
            }
            let mid = (a + b) * 0.5;
            let (c0, d0) = (if c < 0.0 { c - 0.3 } else { c }, if d > 0.0 { d + 0.3 } else { d });
            match lights.iter().find(|s| mid > s.0 && mid < s.2) {
                Some(s) => {
                    roof_piece(g, f, a, b, c0, s.1);
                    roof_piece(g, f, a, b, s.3, d0);
                    // the roof-light's kerb and two glazing bars across it
                    for z in [s.1, s.3] {
                        g.cbox(f, 0x6a7074, a, z - 0.08, b, z + 0.08, roof_y(z) - 0.05, roof_y(z) + 0.15);
                    }
                    for x in [a + (b - a) / 3.0, a + 2.0 * (b - a) / 3.0] {
                        let zm = (s.1 + s.3) * 0.5;
                        g.cbox(f, 0x6a7074, x - 0.04, s.1, x + 0.04, s.3, roof_y(zm) + 0.02, roof_y(zm) + 0.08);
                    }
                }
                None => roof_piece(g, f, a, b, c0, d0),
            }
        }
    }
    g.cbox(f, 0x6a7074, -HALF_X - 0.3, -0.15, HALF_X + 0.3, 0.15, RIDGE - 0.02, RIDGE + 0.12);
    // the steel frames: a stanchion against each long wall every six metres, and a tie across
    let mut x = -HALF_X + 4.0;
    while x < HALF_X - 1.0 {
        for z in [-HALF_Z + 0.3, HALF_Z - 0.3] {
            if OPENINGS.iter().any(|o| o.0 == (z > 0.0) as u8 && x > o.1 - 0.4 && x < o.2 + 0.4) {
                continue;
            }
            g.cbox(f, STEEL, x - 0.15, z - 0.15, x + 0.15, z + 0.15, 0.0, EAVES);
        }
        g.cbox(f, STEEL, x - 0.1, -HALF_Z, x + 0.1, HALF_Z, EAVES - 0.25, EAVES - 0.05);
        // the rafters up to the ridge, as two raked boxes
        for s in [-1.0f32, 1.0] {
            let (wx, wz) = f.p(x, s * HALF_Z * 0.5);
            let a = ((RIDGE - EAVES) / HALF_Z).atan();
            let m = tr(wx, (RIDGE + EAVES) * 0.5 - 0.25, wz) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), s * a).to_homogeneous();
            g.p.col(STEEL).cuboid_m(&m, v3(0.18, 0.35, HALF_Z * 1.01 / a.cos()), (1.0, 1.0, 1.0));
        }
        x += 6.0;
    }
    // the strip lights: tubes in their fittings, and the light they give
    for (x0, z, x1, y, _) in STRIPS {
        g.cbox(f, 0x50565a, x0, z - 0.12, x1, z + 0.12, y + 0.06, y + 0.12);
        g.cbox(f, 0xeef2f0, x0 + 0.1, z - 0.07, x1 - 0.1, z + 0.07, y, y + 0.06);
        let n = ((x1 - x0) / 6.0).round().max(1.0) as usize;
        for k in 0..n {
            let lx = x0 + (x1 - x0) * (k as f32 + 0.5) / n as f32;
            let (wx, wz) = f.p(lx, z);
            g.p.lights.push(Light { kind: LightKind::Strip, pos: v3(wx, y - 0.1, wz), dir: v3(0.0, -1.0, 0.0), color: 0xe8f4ff, power: if y < 4.0 { 0.5 } else { 1.0 } });
        }
    }
    // signs: the haulage firm Mallone trades as, on the quay side and to the road
    let fs = F::new(ox_of(f), oz_of(f), 1);
    g.sign(&fs, "MALLONE HAULAGE", 0.0, 6.4, -HALF_Z - 0.06, 0.09, 0xe8e2d0);
    g.cbox(f, 0x1e3a5a, -5.0, HALF_Z, 5.0, HALF_Z + 0.04, 5.95, 7.25);
    let fw = F::new(ox_of(f), oz_of(f), 2);
    g.cbox(f, 0x1e3a5a, -HALF_X - 0.04, -5.0, -HALF_X, 5.0, 5.95, 7.25);
    g.sign(&fw, "MALLONE HAULAGE", 0.0, 6.4, -HALF_X - 0.06, 0.09, 0xe8e2d0);
    g.sign(&fw, "NO ADMITTANCE", -8.7, 2.6, -HALF_X - 0.06, 0.05, 0xd84a3a);
}

fn ox_of(f: &F) -> f32 {
    f.ox
}
fn oz_of(f: &F) -> f32 {
    f.oz
}

fn inside(g: &mut Gen, f: &F) {
    // the racking: blue uprights, orange beams, three levels of pallets, the odd gap
    for (ri, r) in RACKS.iter().enumerate() {
        let (x0, z0, x1, z1) = *r;
        let bays = ((x1 - x0) / 2.7).round().max(1.0) as usize;
        let bw = (x1 - x0) / bays as f32;
        for b in 0..=bays {
            let x = x0 + b as f32 * bw;
            for z in [z0, z1] {
                g.cbox(f, RACK_BLUE, x - 0.05, z - 0.05, x + 0.05, z + 0.05, 0.0, RACK_H);
            }
            g.cbox(f, RACK_BLUE, x - 0.03, z0, x + 0.03, z1, 0.4, 0.46);
            g.cbox(f, RACK_BLUE, x - 0.03, z0, x + 0.03, z1, 3.0, 3.06);
        }
        for (li, y) in [0.12f32, 1.75, 3.4].into_iter().enumerate() {
            if li > 0 {
                for z in [z0, z1] {
                    g.cbox(f, RACK_ORANGE, x0, z - 0.06, x1, z + 0.06, y - 0.12, y);
                }
            }
            for b in 0..bays {
                let k = hash(ri as i32 * 7 + b as i32, li as i32, 811);
                if k % 7 == 0 {
                    continue;
                }
                let xc = x0 + (b as f32 + 0.5) * bw;
                load(g, f, xc, (z0 + z1) * 0.5, bw * 0.5 - 0.18, (z1 - z0) * 0.5 - 0.05, y, 1.15 + (k % 3) as f32 * 0.1, k);
            }
        }
        g.coll(f, x0 - 0.06, z0 - 0.06, x1 + 0.06, z1 + 0.06, RACK_H, true);
    }
    // the pallet that can be pulled off the top of a rack (`Spot::Drop`): standing proud
    let (_, dx, dz) = SPOTS.iter().copied().find(|s| s.0 == Spot::Drop).unwrap();
    load(g, f, dx, dz - 0.6, 0.55, 0.45, RACK_H - 1.6 + 1.75, 1.0, 3);
    // the pallets of product stood on the floor, low cover
    for (k, (x, z, hx, hz, h)) in PALLETS.iter().copied().enumerate() {
        load(g, f, x, z, hx, hz, 0.07, h, k as u32);
        g.coll(f, x - hx, z - hz, x + hx, z + hz, h, true);
    }
    // a pallet truck and a few empties by the bays
    g.cbox(f, 0xc8342a, -1.3, 10.2, -0.7, 11.4, 0.07, 0.25);
    g.cbox(f, 0x2a2a2a, -1.1, 9.9, -0.9, 10.2, 0.07, 1.1);
    for k in 0..4 {
        g.cbox(f, PALLET, 6.6, 10.5, 7.8, 11.5, 0.07 + k as f32 * 0.15, 0.2 + k as f32 * 0.15);
    }
    g.coll(f, 6.6, 10.5, 7.8, 11.5, 0.7, false);
    // the heap at the back (`Spot::Heap`): cardboard, a broken pallet, sacking
    let (_, hx, hz) = SPOTS.iter().copied().find(|s| s.0 == Spot::Heap).unwrap();
    for (k, (dx, dz, w, d, h)) in [(-0.6, -0.3, 0.9, 0.7, 0.5), (0.4, 0.2, 0.7, 0.6, 0.7), (0.0, 0.5, 1.2, 0.4, 0.25), (-0.2, -0.6, 0.5, 0.5, 0.9)].into_iter().enumerate() {
        let c = [0xb89a6a, 0xa88a5a, PALLET, 0x8a7a5a][k];
        g.cbox(f, c, hx + dx - w * 0.5, hz + dz - d * 0.5, hx + dx + w * 0.5, hz + dz + d * 0.5, 0.07, 0.07 + h);
    }
    g.coll(f, hx - 0.9, hz - 0.8, hx + 0.9, hz + 0.8, 0.8, false);
}

fn rooms(g: &mut Gen, f: &F) {
    // block walls, painted, both faces, with the doors where `docks` says
    let walls: [((f32, f32), (f32, f32), Option<(f32, f32)>); 4] = [
        ((EAST_X, -HALF_Z), (EAST_X, STORE.3), Some(STORE_DOOR)),
        ((EAST_X, STORE.3), (HALF_X, STORE.3), None),
        ((EAST_X, OFFICE.1), (HALF_X, OFFICE.1), None),
        ((EAST_X, OFFICE.1), (EAST_X, HALF_Z), Some(OFFICE_DOOR)),
    ];
    for (a, b, door) in walls {
        let along_z = (a.0 - b.0).abs() < 0.01;
        let mut spans = vec![];
        match door {
            Some((d0, d1)) => {
                spans.push((a, (a.0, d0), false));
                spans.push(((a.0, d0), (a.0, d1), true));
                spans.push(((a.0, d1), b, false));
            }
            None => spans.push((a, b, false)),
        }
        for (p, q, is_door) in spans {
            let y0 = if is_door { 2.2 } else { 0.0 };
            // the office and store room: rendered block, both faces
            g.wall(f, T_RENDER, p, q, y0, ROOM_H);
            g.wall(f, T_RENDER, q, p, y0, ROOM_H);
            if is_door {
                g.cbox(f, 0x5a4a3a, p.0 - 0.14, p.1 - 0.06, p.0 + 0.14, p.1 + 0.06, 0.0, 2.2);
                g.cbox(f, 0x5a4a3a, q.0 - 0.14, q.1 - 0.06, q.0 + 0.14, q.1 + 0.06, 0.0, 2.2);
                continue;
            }
            let (x0, z0, x1, z1) = if along_z { (p.0 - 0.12, p.1.min(q.1), p.0 + 0.12, p.1.max(q.1)) } else { (p.0.min(q.0), p.1 - 0.12, p.0.max(q.0), p.1 + 0.12) };
            g.coll(f, x0, z0, x1, z1, ROOM_H, true);
        }
    }
    // the flat ceilings of the two rooms (a slab, so they read from the floor and from inside)
    for r in [STORE, OFFICE] {
        g.cbox(f, 0x9a968c, r.0, r.1, r.2, r.3, ROOM_H, ROOM_H + 0.12);
    }
    // the office's window onto the floor
    g.glass(f, 0x8aa0a8, EAST_X - 0.03, 9.0, EAST_X + 0.03, 11.4, 1.0, 2.2);
    g.cbox(f, 0x5a4a3a, EAST_X - 0.1, 9.0, EAST_X + 0.1, 11.4, 0.95, 1.0);
    // the office: a desk with a lamp and the lighter on it, a chair, filing cabinets, the fuse
    // board, a calendar, a kettle on a cabinet; its door stood open against the wall
    g.cbox(f, 0x6a4a2e, 15.0, 10.0, 19.5, 11.3, 0.7, 0.76);
    for (x, z) in [(15.1, 10.1), (19.4, 10.1), (15.1, 11.2), (19.4, 11.2)] {
        g.cbox(f, 0x4a3420, x - 0.05, z - 0.05, x + 0.05, z + 0.05, 0.0, 0.7);
    }
    g.coll(f, 15.0, 10.0, 19.5, 11.3, 0.76, false);
    g.cbox(f, 0xc8342a, 16.95, 10.55, 17.05, 10.62, 0.76, 0.84);
    g.cbox(f, 0x2a2a2a, 18.2, 10.6, 18.5, 10.9, 0.76, 1.15);
    g.cbox(f, 0x3a3a3a, 16.6, 9.0, 17.4, 9.6, 0.0, 0.48);
    g.cbox(f, 0x3a3a3a, 16.6, 9.5, 17.4, 9.6, 0.48, 1.0);
    for k in 0..2 {
        let x = 20.4 + k as f32 * 0.6;
        g.cbox(f, 0x7a8a8a, x, 12.2, x + 0.55, 12.9, 0.0, 1.3);
    }
    g.coll(f, 20.4, 12.2, 21.6, 12.9, 1.3, false);
    g.cbox(f, 0x8a9096, HALF_X - 0.45, 4.8, HALF_X - 0.3, 5.6, 1.3, 2.1);
    g.cbox(f, 0xe8e2d0, 13.0, HALF_Z - 0.32, 13.6, HALF_Z - 0.3, 1.4, 2.1);
    g.cbox(f, 0x6a4a2e, EAST_X + 0.15, OFFICE_DOOR.1, EAST_X + 0.2, OFFICE_DOOR.1 + 1.35, 0.02, 2.15);
    // the store room: the bare bulb (no lamp in it), an old chair, sacks
    g.cbox(f, 0x3a3a3a, 17.48, -8.52, 17.52, -8.48, ROOM_H - 0.4, ROOM_H);
    let (bx, bz) = f.p(17.5, -8.5);
    g.p.lamp(0xfff0c0).cuboid(v3(bx, ROOM_H - 0.47, bz), v3(0.14, 0.15, 0.14));
    // a weak bulb: enough to make out the room by (`docks::light_at` has it too)
    g.p.lights.push(Light { kind: LightKind::Strip, pos: v3(bx, ROOM_H - 0.6, bz), dir: v3(0.0, -1.0, 0.0), color: 0xffd8a0, power: 0.18 });
    g.cbox(f, 0x4a3a2a, 14.5, -12.4, 15.0, -11.9, 0.0, 0.5);
    g.cbox(f, 0x4a3a2a, 14.5, -12.45, 15.0, -12.4, 0.5, 1.0);
    g.cbox(f, 0x8a7a5a, 15.6, -12.6, 16.8, -12.0, 0.07, 0.45);
}

fn outside(g: &mut Gen, f: &F) {
    // the quay: granite coping along the edge, cast-iron bollards, tyres for fenders, ladders
    let (qx0, qx1) = QUAY_X;
    g.cbox(f, 0x8a857a, qx0, QUAY_Z - 0.7, qx1, QUAY_Z, 0.0, 0.18);
    g.cbox(f, 0x6a665e, qx0, QUAY_Z - 0.05, qx1, QUAY_Z + 0.05, -2.6, 0.18);
    g.wall(f, T_QUAY_GRANITE, (qx0, QUAY_Z + 0.06), (qx1, QUAY_Z + 0.06), -2.6, 0.0);
    g.wall(f, T_QUAY_GRANITE, (qx1, QUAY_Z + 0.06), (qx0, QUAY_Z + 0.06), -2.6, 0.0);
    // the coping is a kerb to a swimmer (not to a man walking off it), broken at the ladders
    let mut at = qx0;
    for l in LADDERS.iter().copied().chain(std::iter::once(qx1 + 1.0)) {
        let to = (l - 0.6).min(qx1);
        let mut x = at;
        while x < to - 0.05 {
            let x1 = (x + 4.0).min(to);
            g.coll(f, x, QUAY_Z - 0.12, x1, QUAY_Z + 0.15, 0.18, false);
            x = x1;
        }
        at = l + 0.6;
    }
    for l in LADDERS {
        for s in [l - 0.25, l + 0.25] {
            g.cbox(f, 0x4a4c4e, s - 0.03, QUAY_Z + 0.06, s + 0.03, QUAY_Z + 0.14, -2.6, 0.8);
            // the hoops over the top to hold on to
            g.cbox(f, 0x4a4c4e, s - 0.03, QUAY_Z - 0.5, s + 0.03, QUAY_Z + 0.14, 0.75, 0.81);
        }
        let mut y = -2.4;
        while y < 0.2 {
            g.cbox(f, 0x4a4c4e, l - 0.25, QUAY_Z + 0.08, l + 0.25, QUAY_Z + 0.13, y, y + 0.04);
            y += 0.3;
        }
    }
    let mut x = qx0 + 4.0;
    while x < qx1 - 2.0 {
        let (wx, wz) = f.p(x, QUAY_Z - 1.2);
        g.p.col(0x2a2c2e).prism(&tr(wx, 0.0, wz), 0.22, 0.17, 0.75, 8, true);
        g.p.col(0x2a2c2e).prism(&tr(wx, 0.62, wz), 0.3, 0.3, 0.12, 8, true);
        g.coll(f, x - 0.25, QUAY_Z - 1.45, x + 0.25, QUAY_Z - 0.95, 0.75, false);
        // a tyre hung over the edge
        g.cbox(f, 0x1c1c1c, x + 3.0, QUAY_Z + 0.05, x + 3.8, QUAY_Z + 0.3, -1.4, -0.6);
        x += 10.0;
    }
    // the cranes, jibs out over the harbour
    if super::BLENDSWAP_DOCKCRANE {
        gantry_crane(g, f, -12.0, 29.5);
    } else {
        crane(g, f, -30.0, 31.0, 0.35);
        crane(g, f, 31.0, 30.0, -0.25);
    }
    // containers: a stack in the north yard, a row in the west yard, one on the quay
    let cols = [0x7a2e22, 0x2b4a6a, 0x3d5a3a, 0x8a6a2a, 0x6a6a6a];
    for (k, (x, z, along_z, tiers)) in [(-6.0, -22.0, false, 2), (8.0, -22.5, false, 1), (21.0, -22.0, false, 2), (-34.0, -10.0, true, 2), (-34.0, 5.0, true, 1), (14.0, 27.0, false, 1)].into_iter().enumerate() {
        for t in 0..tiers {
            container(g, f, x, z, along_z, t as f32 * 2.6, cols[(k * 2 + t) % 5]);
        }
        let (hx, hz) = if along_z { (1.25, 6.0) } else { (6.0, 1.25) };
        g.coll(f, x - hx, z - hz, x + hx, z + hz, tiers as f32 * 2.6, true);
    }
    // stacked pallets and oil drums
    for (k, (x, z, n)) in [(-26.0, 2.5, 6), (-24.5, 25.0, 4), (19.0, 24.0, 8), (26.0, 6.0, 5)].into_iter().enumerate() {
        for j in 0..n {
            g.cbox(f, if j % 3 == 2 { 0x8a6a42 } else { PALLET }, x - 0.6, z - 0.5, x + 0.6, z + 0.5, j as f32 * 0.15, j as f32 * 0.15 + 0.13);
        }
        g.coll(f, x - 0.6, z - 0.5, x + 0.6, z + 0.5, n as f32 * 0.15, k % 2 == 0);
    }
    for (x, z) in [(-25.5, -1.0), (-24.7, -1.3), (-25.2, -0.2), (24.4, 9.6), (25.1, 9.2)] {
        let (wx, wz) = f.p(x, z);
        g.p.col(0x2f5a3a).prism(&tr(wx, 0.0, wz), 0.29, 0.29, 0.88, 10, true);
        g.coll(f, x - 0.3, z - 0.3, x + 0.3, z + 0.3, 0.88, false);
    }
    // the kennel and its run of chain-link
    let (k0, k1, k2, k3) = KENNEL;
    chain_fence(g, f, (k0, k1), (k2, k1), 1.8, true);
    chain_fence(g, f, (k2, k1), (k2, k3), 1.8, true);
    chain_fence(g, f, (k0, k3), (k0, k1), 1.8, true);
    chain_fence(g, f, (k2, k3), (k0 + 1.6, k3), 1.8, true);
    // (the gate of the run, shut until the dogs are let out, is drawn with them)
    g.cbox(f, 0x5a4632, k2 - 2.0, k1 + 0.4, k2 - 0.4, k1 + 1.9, 0.0, 1.0);
    g.cbox(f, 0x3a2e22, k2 - 2.1, k1 + 0.3, k2 - 0.3, k1 + 2.0, 1.0, 1.25);
    g.coll(f, k2 - 2.1, k1 + 0.3, k2 - 0.3, k1 + 2.0, 1.25, false);
    // the watchman's cabin by the gate
    let (cx, cz) = (-33.0, -21.0);
    g.cbox(f, 0x6a8a9a, cx - 1.6, cz - 1.2, cx + 1.6, cz + 1.2, 0.2, 2.6);
    g.cbox(f, 0x4a5a64, cx - 1.7, cz - 1.3, cx + 1.7, cz + 1.3, 2.6, 2.75);
    g.glass(f, 0xfff0c0, cx + 1.61, cz - 0.7, cx + 1.64, cz + 0.4, 1.2, 2.0);
    g.coll(f, cx - 1.6, cz - 1.2, cx + 1.6, cz + 1.2, 2.75, true);
    g.p.lights.push(Light { kind: LightKind::Spill, pos: f.v(cx + 2.4, 1.8, cz), dir: v3(1.0, -0.35, 0.0).normalize(), color: 0xfff0c0, power: 0.6 });
    // the lamps
    for (x, z) in LAMPS {
        tall_lamp(g, f, x, z);
    }
    // the gate on the staithe road, both leaves swung open against the fence
    let (gx, gz) = (-46.0, -30.5);
    for s in [-1.0f32, 1.0] {
        let post = (gx + s * 4.6, gz);
        let (wx, wz) = f.p(post.0, post.1);
        let base = ground_y(wx, wz) - g.lift;
        g.p.col(0x8a9096).prism(&tr(wx, base, wz), 0.1, 0.1, 2.6, 8, true);
        chain_fence(g, f, post, (post.0 + s * 0.2, post.1 - 4.2), 2.2, false);
    }
    // a sign on the gate post
    let fg = F::new(f.ox, f.oz, 0);
    g.cbox(f, 0xe8e2d0, gx - 4.4, gz - 0.15, gx - 3.0, gz - 0.11, 1.2, 1.9);
    g.sign(&fg, "DOGS", gx - 3.7, 1.72, gz - 0.16, 0.04, 0xc8342a);
    g.sign(&fg, "LOOSE", gx - 3.7, 1.35, gz - 0.16, 0.04, 0xc8342a);
}
