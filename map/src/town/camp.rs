//! The atching-place the families keep (a `hide`, `map/MAP.md`), where the story ends (beat 12,
//! "Home": the fire, the old man, his daughter, the horses on the skyline at first light). It
//! lies in a fold of the moor (the `rise` lines round Raven Gill in `network.txt`): the level
//! pitch, the hearth towards the back of it, two bow-top wagons drawn up behind the fire with a
//! touring caravan beside them (the family's home; the varder is the old man's pride), cobs on
//! tethers, harness over a rail, washing out, a wood pile, crates and a chair round the fire (a
//! framed photograph on the stacked crates, `photo_frame.rs`),
//! and the families' cobs loose up on the top of the grazing (its `paddock` area) against the sky.
//!
//! Everything is laid out in the camp's own frame: local +x along the place's face (towards the
//! lane's end), local +z a quarter turn clockwise from it; the fire stands 9 m back from the
//! place's point. The story's marks round the fire (`story/scenes/12-home.txt`) are kept clear.
use super::*;
use crate::roads::{self, poly_contains, poly_dist, Net, P};

/// The wagons, drawn up behind the fire with their shafts down towards it (the old man's varder
/// nearly square on, another family's turned in beside it): where (in the camp's frame) and
/// which way their shafts point (radians from the frame's +x).
const WAGONS: [(f32, f32, f32); 2] = [(-23.5, -1.5, 0.33), (-19.0, 9.5, -0.6)];
/// Half the side of the square the fire's ring of stones stands in (the stones are 1.05 m out
/// and 0.26 m long), and how high its boxes stand: over a step (`moves::STEP`), under a camera
/// low over the fire.
const HEARTH_R: f32 = 1.18;
const HEARTH_H: f32 = 0.5;
/// The caravan across the north side, its door to the fire, its drawbar away from the lane.
const CARAVAN: (f32, f32, f32) = (-10.5, -13.5, PI);

/// The camp's frame (see the module's comment) and a heading in it as a unit vector on the map.
fn frame(x: f32, z: f32, face: P) -> (F, impl Fn(f32) -> (f32, f32)) {
    let cf = F::free(x, z, face[0], face[1]);
    (cf, move |a: f32| {
        let (px, pz) = cf.p(a.cos(), a.sin());
        (px - x, pz - z)
    })
}

/// The stand-ins for the distant map (`far::place_far`): the wagons and the caravan as boxes,
/// drawn only where the camp's tile is not (`soft`): they do not sit inside the real ones (a box
/// cannot sit inside a bow top), and drawn always they stood through the real wagons' roofs, a
/// flat dark green slab along each bow under the chimney.
pub(super) fn far(out: &mut FarCell, x: f32, z: f32, face: P) {
    let (cf, dir) = frame(x, z, face);
    let mut put = |lx: f32, lz: f32, a: f32, hex: u32, size: V3, up: f32| {
        let (wx, wz) = cf.p(lx, lz);
        let d = dir(a);
        let m = F::free(wx, wz, d.0, d.1).mat(0.0, ground_y(wx, wz) + up, 0.0);
        super::far::col(&mut out.soft, hex).cuboid_m(&m, size, (1.0, 1.0, 1.0));
    };
    for &(lx, lz, a) in &WAGONS {
        put(lx, lz, a, 0x2c3a2a, v3(3.0, 1.4, 1.8), 2.2);
        put(lx, lz, a, 0x6a1c18, v3(3.2, 1.0, 1.4), 1.0);
    }
    let (lx, lz, a) = CARAVAN;
    put(lx, lz, a, 0xd8d4c6, v3(4.7, 1.9, 2.1), 1.4);
}

/// Tests: the camp's things that are solid, by name, and a point inside each on the map (the
/// cobs on tethers are in the tile's `horses`).
#[cfg(any(test, feature = "testkit"))]
pub fn solid_things(x: f32, z: f32, face: P) -> Vec<(&'static str, f32, f32)> {
    let (cf, dir) = frame(x, z, face);
    let at = |x: f32, z: f32| cf.p(x, z);
    let mut v = vec![];
    let (fx, fz) = at(-9.0, 0.0);
    v.push(("hearth's ring", fx + HEARTH_R - 0.13, fz));
    for (dx, dz) in [(2.6f32, 1.4f32), (-2.4, 1.8), (-0.6, -2.7)] {
        v.push(("log seat", fx + dx, fz + dz));
    }
    for &(lx, lz, _) in &WAGONS {
        let (wx, wz) = at(lx, lz);
        v.push(("wagon", wx, wz));
    }
    let (lx, lz, a) = CARAVAN;
    let (cx, cz) = at(lx, lz);
    v.push(("caravan", cx, cz));
    let d = dir(a);
    v.push(("caravan's drawbar", cx + 3.25 * d.0, cz + 3.25 * d.1));
    let (a, b) = (at(-21.5, -6.5), at(-18.0, -7.4));
    v.push(("harness rail", (a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5));
    let (wx, wz) = at(-15.0, 5.0);
    v.push(("wood pile", wx, wz));
    for (name, lx, lz) in [("milk crates", -12.4, -3.6), ("milk crate", -5.2, 3.8), ("chair", -12.6, 1.6), ("water carrier", -8.5, -11.0), ("gas bottle", -12.9, -11.3)] {
        let (px, pz) = at(lx, lz);
        v.push((name, px, pz));
    }
    v
}

/// The atching-place: see the module's comment.
pub(super) fn camp(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    let (cf, dir) = frame(pl.x, pl.z, pl.face);
    let at = |x: f32, z: f32| cf.p(x, z);
    let (fx, fz) = at(-9.0, 0.0);
    hearth(g, fx, fz);
    for &(x, z, a) in &WAGONS {
        let (wx, wz) = at(x, z);
        wagon(g, wx, wz, dir(a));
    }
    let (x, z, a) = CARAVAN;
    let (cx, cz) = at(x, z);
    caravan(g, cx, cz, dir(a));
    // washing out from its back corner to a prop pole
    let (a, b) = (at(-6.6, -12.4), at(1.5, -8.6));
    g.washing(&WORLD, a, b, 1.75);
    // harness over a rail by the varder
    let (a, b) = (at(-21.5, -6.5), at(-18.0, -7.4));
    harness_rail(g, a, b);
    // a wood pile and the block it is split on
    let (lx, lz) = at(-15.0, 5.0);
    wood_pile(g, lx, lz, dir(1.2));
    // round the fire: milk crates (one with a mug on it), a white plastic chair, the water and the gas
    let (x, z) = at(-12.4, -3.6);
    crate_box(g, x, z, 0.3, 0x2a58a8, 0);
    crate_box(g, x, z, 0.3, 0xb02a28, 1);
    // on them, looking to the fire: the old man's photograph in its frame (`photo_frame.rs`)
    super::photo_frame::photo_frame(g, x, z, ground_y(x, z) + 0.6, unit2(fx - x, fz - z));
    let (x, z) = at(-5.2, 3.8);
    crate_box(g, x, z, -0.4, 0x2f7a3a, 0);
    let mug = ground_y(x, z) + 0.3;
    g.p.col(0xece8dc).prism(&tr(x + 0.05, mug, z - 0.04), 0.045, 0.045, 0.1, 8, true);
    let (x, z) = at(-12.6, 1.6);
    chair(g, x, z, dir(0.0));
    let (x, z) = at(-8.5, -11.0);
    water_roll(g, x, z);
    let (x, z) = at(-12.9, -11.3);
    gas_bottle(g, x, z);
    // two cobs on tethers, grazing the pitch's edges
    let (x, z) = at(2.0, -16.0);
    g.horse(HorseSpot { x, z, yaw: 2.2, coat: 2, marks: crate::coats::Marks::NONE, scale: 0.97, roam: 0.0, home: false, mare: false });
    let (x, z) = at(-21.0, 15.5);
    g.horse(HorseSpot { x, z, yaw: 0.5, coat: 1, marks: crate::coats::Marks::NONE, scale: 0.93, roam: 0.0, home: false, mare: false });
    // the families' cobs, up on the top of the grazing where they stand against the sky
    if let Some(top) = paddock_top(n, [pl.x, pl.z]) {
        for (dx, dz, roam) in [(0.0f32, 0.0f32, 3.0f32), (1.5, 6.5, 3.0), (-2.0, -7.0, 4.0)] {
            g.loose_horse(top[0] + dx, top[1] + dz, roam);
        }
    }
}

/// The fire spot: a round bed of grey ash with charcoal in the middle in a ring of stones, the
/// fire laid on it, the kettle iron with the black kettle hung over the flames, logs to sit on.
/// The ring of stones is a low wall he walks round, four boxes along its four sides (the iron's
/// upright, a rod, is not): hollow, so that a camera low over it still sees the fire in the
/// middle (`clear_view` stops at any box, and a box over the fire hid it from 07's `firecam`).
fn hearth(g: &mut Gen, fx: f32, fz: f32) {
    let gy = ground_y(fx, fz);
    let (o, i, h) = (HEARTH_R, HEARTH_R - 0.26, gy + HEARTH_H);
    for s in [-1.0f32, 1.0] {
        let (a, b) = (fx + s * i, fx + s * o);
        g.c.colliders.push(Collider { min_x: a.min(b), max_x: a.max(b), min_z: fz - i, max_z: fz + i, h, los: false });
        let (a, b) = (fz + s * i, fz + s * o);
        g.c.colliders.push(Collider { min_x: fx - o, max_x: fx + o, min_z: a.min(b), max_z: a.max(b), h, los: false });
    }
    g.p.col(0x4a4640).prism(&tr(fx, gy, fz), 1.0, 0.96, 0.05, 14, true);
    g.p.col(0x1a1714).prism(&tr(fx, gy + 0.04, fz), 0.62, 0.5, 0.04, 12, true);
    for i in 0..9 {
        let a = i as f32 * TAU / 9.0;
        let (sx, sz) = (fx + a.cos() * 1.05, fz + a.sin() * 1.05);
        g.p.col(if i % 3 == 0 { 0x5a5650 } else { 0x8a857c }).cuboid(v3(sx, gy + 0.08, sz), v3(0.26, 0.16, 0.22));
    }
    // four split logs leant together over the middle, charred black
    for k in 0..4 {
        let a = k as f32 * TAU / 4.0 + 0.4;
        let m = tr(fx + a.cos() * 0.22, gy + 0.16, fz + a.sin() * 0.22) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), -a).to_homogeneous() * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), 0.42).to_homogeneous();
        g.p.col(if k % 2 == 0 { 0x2a2119 } else { 0x3a2c20 }).cuboid_m(&m, v3(0.62, 0.09, 0.1), (1.0, 1.0, 1.0));
    }
    // the kettle iron: an upright driven in by the fire, its arm out over it, and the black kettle
    // hung from the arm by a hook, its spout and handle, over the flames
    g.p.col(0x1a1a1c).prism(&tr(fx + 1.4, gy, fz), 0.03, 0.03, 1.15, 6, false);
    g.p.col(0x1a1a1c).cuboid(v3(fx + 0.75, gy + 1.12, fz), v3(1.3, 0.04, 0.04));
    let (kx, ky) = (fx + 0.15, gy + 0.62);
    g.p.col(0x1a1a1c).cuboid(v3(kx, ky + 0.39, fz), v3(0.02, 0.22, 0.02));
    g.p.col(0x1a1a1c).prism(&(tr(kx, ky + 0.29, fz) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), std::f32::consts::FRAC_PI_2).to_homogeneous() * tr(0.0, -0.01, 0.0)), 0.13, 0.13, 0.02, 10, false);
    g.p.col(0x202022).prism(&tr(kx, ky - 0.12, fz), 0.13, 0.17, 0.08, 12, true);
    g.p.col(0x202022).prism(&tr(kx, ky - 0.04, fz), 0.17, 0.1, 0.14, 12, true);
    g.p.col(0x2a2a2c).prism(&tr(kx, ky + 0.1, fz), 0.05, 0.03, 0.04, 8, true);
    let spout = tr(kx + 0.15, ky - 0.02, fz) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), -0.9).to_homogeneous();
    g.p.col(0x202022).prism(&spout, 0.035, 0.018, 0.16, 6, true);
    // logs to sit on, round it
    for (dx, dz, along) in [(2.6f32, 1.4f32, true), (-2.4, 1.8, false), (-0.6, -2.7, true)] {
        let size = if along { v3(1.8, 0.36, 0.36) } else { v3(0.36, 0.36, 1.8) };
        let (lx, lz) = (fx + dx, fz + dz);
        g.p.col(0x4a3a2a).cuboid(v3(lx, ground_y(lx, lz) + 0.18, lz), size);
        g.c.colliders.push(Collider { min_x: lx - size.x * 0.5, max_x: lx + size.x * 0.5, min_z: lz - size.z * 0.5, max_z: lz + size.z * 0.5, h: ground_y(lx, lz) + 0.36, los: false });
    }
}

/// A bow-top wagon (assets/vardo.py, without the hearth it is baked with) at a point, its shafts
/// along the unit vector `d`.
fn wagon(g: &mut Gen, x: f32, z: f32, d: (f32, f32)) {
    let f = F::free(x, z, d.0, d.1);
    let base = g.level(&f, -1.9, -1.0, 2.6, 1.0);
    g.lifted(base, |g| {
        let m = f.mat(0.0, 0.0, 0.0);
        g.p.tex(T_VARDO).append(crate::meshgen::vardo_bare(), &m);
        g.coll(&f, -1.9, -1.15, 2.8, 1.15, 3.2, true);
    });
}

/// A late-90s touring caravan, built here: a cream two-berth body with a sloped front, a brown
/// and orange stripe down each side, dark windows, the door on the nearside (local -z), the
/// A-frame drawbar with its jockey wheel and gas bottle, one axle, corner steadies wound down,
/// and a TV aerial on a pole at the back. Its drawbar points along the unit vector `d`.
fn caravan(g: &mut Gen, x: f32, z: f32, d: (f32, f32)) {
    let f = F::free(x, z, d.0, d.1);
    let base = g.level(&f, -2.5, -1.1, 2.5, 1.1);
    g.lifted(base, |g| {
        const W: f32 = 1.1;
        let body = 0xe6e1d2;
        // the body: a side profile (x, y) put across the width
        let prof = [(-2.45f32, 0.42f32), (2.45, 0.42), (2.58, 1.25), (2.28, 2.2), (1.92, 2.42), (-2.3, 2.42), (-2.45, 2.3)];
        let v = |p: (f32, f32), s: f32| f.v(p.0, p.1, s);
        for i in 0..prof.len() {
            let (a, b) = (prof[i], prof[(i + 1) % prof.len()]);
            g.p.col(if i == 0 { 0x6a6a66 } else { body }).quad2([v(a, -W), v(b, -W), v(b, W), v(a, W)], [(0.0, 0.0); 4]);
        }
        let c = (0.0, 1.4);
        for s in [-W, W] {
            for i in 0..prof.len() {
                let (a, b) = (prof[i], prof[(i + 1) % prof.len()]);
                g.p.col(body).quad2([v(c, s), v(a, s), v(b, s), v(c, s)], [(0.0, 0.0); 4]);
            }
        }
        let bx = |g: &mut Gen, hex: u32, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32| {
            g.p.col(hex).cuboid_m(&f.mat((x0 + x1) * 0.5, (y0 + y1) * 0.5, (z0 + z1) * 0.5), v3(x1 - x0, y1 - y0, z1 - z0), (1.0, 1.0, 1.0));
        };
        let gl = |g: &mut Gen, x0: f32, y0: f32, z0: f32, x1: f32, y1: f32, z1: f32| {
            g.p.gloss(0x1c2228).cuboid_m(&f.mat((x0 + x1) * 0.5, (y0 + y1) * 0.5, (z0 + z1) * 0.5), v3(x1 - x0, y1 - y0, z1 - z0), (1.0, 1.0, 1.0));
        };
        // the stripes down each side, the skirt under them, the windows
        for s in [-1.0f32, 1.0] {
            let z0 = s * (W + 0.006);
            let (za, zb) = (z0.min(z0 + s * 0.012), z0.max(z0 + s * 0.012));
            bx(g, 0x7a4826, -2.45, 0.92, za, 2.5, 1.08, zb);
            bx(g, 0xd27a28, -2.45, 1.12, za, 2.55, 1.18, zb);
            bx(g, 0xb8b2a2, -2.45, 0.42, za, 2.45, 0.56, zb);
            // the wheel arch over the axle
            bx(g, 0x1e1e1e, -0.32, 0.42, za, 0.62, 0.74, zb);
            let (wa, wb) = (z0.min(z0 + s * 0.02), z0.max(z0 + s * 0.02));
            if s > 0.0 {
                gl(g, -2.0, 1.32, wa, -0.9, 1.95, wb);
                gl(g, 0.5, 1.32, wa, 1.7, 1.95, wb);
            } else {
                gl(g, -2.0, 1.32, wa, -1.0, 1.95, wb);
                gl(g, 1.05, 1.32, wa, 1.9, 1.95, wb);
                // the door, its window, its handle
                bx(g, 0xd6d0c0, -0.12, 0.5, wa, 0.6, 2.12, wb);
                gl(g, -0.02, 1.45, wa - 0.004, 0.5, 1.95, wb);
                bx(g, 0x9a9a96, 0.46, 1.12, wa - 0.03, 0.54, 1.16, wa);
            }
        }
        // the front window on the slope, the back window, the rear lamps and plate
        let (a, b) = (prof[2], prof[3]);
        let lerp2 = |t: f32| (a.0 + (b.0 - a.0) * t + 0.012, a.1 + (b.1 - a.1) * t);
        let (p0, p1) = (lerp2(0.12), lerp2(0.82));
        g.p.gloss(0x1c2228).quad2([v(p0, -0.9), v(p0, 0.9), v(p1, 0.9), v(p1, -0.9)], [(0.0, 0.0); 4]);
        gl(g, -2.47, 1.42, -0.75, -2.44, 1.98, 0.75);
        for s in [-1.0f32, 1.0] {
            bx(g, 0xa01a14, -2.48, 0.62, s * 0.95 - 0.1, -2.44, 0.84, s * 0.95 + 0.1);
        }
        bx(g, 0xf0cc2a, -2.48, 0.62, -0.26, -2.45, 0.74, 0.26);
        // the roof vent
        bx(g, 0xd8d8d2, -0.3, 2.42, -0.3, 0.3, 2.5, 0.3);
        // the chassis, the A-frame, the hitch, the jockey wheel, the gas bottle in its strap
        for s in [-1.0f32, 1.0] {
            bx(g, 0x1a1a1a, -2.3, 0.3, s * 0.62 - 0.04, 2.45, 0.42, s * 0.62 + 0.04);
            let (ax, az, bx2, bz) = (2.45f32, s * 0.62, 3.7f32, s * 0.04);
            let (mx, mz, len) = ((ax + bx2) * 0.5, (az + bz) * 0.5, (bx2 - ax).hypot(bz - az));
            let m = f.mat(mx, 0.36, mz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), -(bz - az).atan2(bx2 - ax)).to_homogeneous();
            g.p.col(0x1a1a1a).cuboid_m(&m, v3(len, 0.08, 0.07), (1.0, 1.0, 1.0));
        }
        bx(g, 0x2a2a2a, 3.66, 0.3, -0.07, 3.92, 0.46, 0.07);
        let (jx, jz) = f.p(3.25, 0.1);
        g.p.col(0x6a6a66).prism(&tr(jx, 0.1, jz), 0.035, 0.035, 0.34, 6, false);
        g.p.col(0x161616).cuboid(v3(jx, 0.1, jz), v3(0.07, 0.2, 0.2));
        let (gx, gz) = f.p(2.95, 0.0);
        g.p.col(0x2f62a8).prism(&tr(gx, 0.42, gz), 0.15, 0.15, 0.5, 10, true);
        g.p.col(0x8a8a86).prism(&tr(gx, 0.92, gz), 0.05, 0.04, 0.08, 6, true);
        // the axle and its wheels
        for s in [-1.0f32, 1.0] {
            let (wx, wz) = f.p(0.15, s * 0.95);
            let m = f.mat(0.0, 0.0, 0.0);
            let turn = UnitQuaternion::from_axis_angle(&Vector3::x_axis(), std::f32::consts::FRAC_PI_2).to_homogeneous();
            let rot = Matrix4::new_translation(&v3(wx, 0.3, wz)) * Matrix4::from(m.fixed_view::<3, 3>(0, 0).clone_owned().to_homogeneous()) * turn * tr(0.0, -0.1, 0.0);
            g.p.col(0x141414).prism(&rot, 0.3, 0.3, 0.2, 14, true);
            let hub = Matrix4::new_translation(&v3(wx, 0.3, wz)) * Matrix4::from(m.fixed_view::<3, 3>(0, 0).clone_owned().to_homogeneous()) * turn * tr(0.0, s * 0.101 - 0.005, 0.0);
            g.p.col(0xb8bcc0).prism(&hub, 0.17, 0.17, 0.01, 12, true);
        }
        // the corner steadies, wound down onto pads
        for (sx, sz) in [(-2.2f32, -0.75f32), (-2.2, 0.75), (2.2, -0.75), (2.2, 0.75)] {
            bx(g, 0x3a3a38, sx - 0.03, 0.0, sz - 0.03, sx + 0.03, 0.34, sz + 0.03);
            bx(g, 0x5a4a38, sx - 0.12, -0.02, sz - 0.12, sx + 0.12, 0.02, sz + 0.12);
        }
        // the step at the door
        bx(g, 0x8a8a86, -0.05, 0.0, -1.5, 0.55, 0.22, -1.15);
        // the aerial on its pole at the back corner
        let (px, pz) = f.p(-2.25, 0.85);
        g.p.col(0x9a9a96).prism(&tr(px, 1.6, pz), 0.02, 0.02, 1.9, 6, false);
        bx(g, 0x9a9a96, -2.25 - 0.45, 3.42, 0.84, -2.25 + 0.45, 3.45, 0.86);
        for k in 0..5 {
            let ex = -2.25 - 0.4 + k as f32 * 0.2;
            bx(g, 0x9a9a96, ex - 0.008, 3.42, 0.85 - 0.2, ex + 0.008, 3.45, 0.85 + 0.2);
        }
        g.coll(&f, -2.45, -W, 2.6, W, 2.45, true);
        g.coll(&f, 2.6, -0.4, 3.9, 0.4, 0.5, false);
    });
}

/// A rail on two posts with the harness hung over it: a collar with its brass hames, the
/// bridle, and the straps hanging down.
fn harness_rail(g: &mut Gen, a: (f32, f32), b: (f32, f32)) {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dz);
    let f = F::free(a.0, a.1, dx / len, dz / len);
    let base = g.level(&f, 0.0, -0.1, len, 0.1);
    g.lifted(base, |g| {
        for s in [0.0, len] {
            g.p.col(0x5a4632).cuboid_m(&f.mat(s, 0.6, 0.0), v3(0.1, 1.3, 0.1), (1.0, 1.0, 1.0));
        }
        g.p.col(0x6b5236).cuboid_m(&f.mat(len * 0.5, 1.15, 0.0), v3(len + 0.2, 0.08, 0.08), (1.0, 1.0, 1.0));
        // the collar: a ring of leather in the rail's plane, hung from it
        let (cx, cy) = (len * 0.3, 0.84);
        for i in 0..12 {
            let t = i as f32 / 12.0 * TAU;
            let m = f.mat(cx + t.sin() * 0.24, cy + t.cos() * 0.3, 0.06) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), -t).to_homogeneous();
            g.p.col(0x22160e).cuboid_m(&m, v3(0.16, 0.08, 0.1), (1.0, 1.0, 1.0));
            if (2..=10).contains(&i) {
                let m = f.mat(cx + t.sin() * 0.3, cy + t.cos() * 0.36, 0.06) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), -t).to_homogeneous();
                g.p.col(0xb08a3a).cuboid_m(&m, v3(0.17, 0.03, 0.03), (1.0, 1.0, 1.0));
            }
        }
        // straps and traces hanging either side of the rail, the bridle with its brass browband
        for (s, l, side) in [(0.65f32, 0.8f32, 1.0f32), (0.8, 0.6, -1.0), (1.05, 0.9, 1.0), (1.25, 0.7, -1.0), (len * 0.75, 0.55, 1.0)] {
            g.p.col(0x1c120a).cuboid_m(&f.mat(s, 1.15 - l * 0.5, side * 0.05), v3(0.05, l, 0.012), (1.0, 1.0, 1.0));
        }
        g.p.col(0x1c120a).cuboid_m(&f.mat(len * 0.82, 0.95, 0.06), v3(0.22, 0.32, 0.03), (1.0, 1.0, 1.0));
        g.p.col(0xc09a40).cuboid_m(&f.mat(len * 0.82, 1.08, 0.08), v3(0.2, 0.03, 0.02), (1.0, 1.0, 1.0));
        g.coll(&f, -0.08, -0.1, len + 0.08, 0.1, 1.2, false);
    });
}

/// A pile of split logs, stacked along `d`, and the chopping block beside it with the axe in it.
fn wood_pile(g: &mut Gen, x: f32, z: f32, d: (f32, f32)) {
    let f = F::free(x, z, d.0, d.1);
    let base = g.level(&f, -0.6, -0.6, 0.6, 1.2);
    g.lifted(base, |g| {
        let flat = UnitQuaternion::from_axis_angle(&Vector3::z_axis(), std::f32::consts::FRAC_PI_2).to_homogeneous();
        let mut k = 0;
        for row in 0..3 {
            for i in 0..(4 - row) {
                let lz = (i as f32 - (3 - row) as f32 * 0.5) * 0.25;
                let m = f.mat(0.45 - 0.45, 0.12 + row as f32 * 0.21, lz) * flat * tr(0.0, -0.45, 0.0);
                let r = 0.1 + 0.025 * ((k * 7) % 3) as f32;
                g.p.col(if k % 3 == 0 { 0x6b5038 } else { 0x56402c }).prism(&m, r, r, 0.9, 7, true);
                k += 1;
            }
        }
        let (bx, bz) = f.p(0.0, 1.0);
        g.p.col(0x5e4a34).prism(&tr(bx, 0.0, bz), 0.26, 0.24, 0.42, 10, true);
        g.p.col(0x9a7a52).prism(&tr(bx, 0.42, bz), 0.24, 0.24, 0.005, 10, true);
        let haft = tr(bx + 0.05, 0.62, bz) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), 0.7).to_homogeneous();
        g.p.col(0x8a6a42).cuboid_m(&haft, v3(0.04, 0.6, 0.04), (1.0, 1.0, 1.0));
        g.p.col(0x3a3a3c).cuboid(v3(bx - 0.08, 0.47, bz), v3(0.14, 0.08, 0.03));
        g.coll(&f, -0.5, -0.5, 0.5, 0.5, 0.75, false);
    });
}

/// The unit vector along (`x`, `z`).
fn unit2(x: f32, z: f32) -> (f32, f32) {
    let l = x.hypot(z).max(1e-6);
    (x / l, z / l)
}

/// A milk crate on the ground (`stack` 1: on top of another), turned `yaw`.
fn crate_box(g: &mut Gen, x: f32, z: f32, yaw: f32, hex: u32, stack: u32) {
    let y = ground_y(x, z) + 0.15 + stack as f32 * 0.3;
    let m = tr(x, y, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw + stack as f32 * 0.25).to_homogeneous();
    g.p.col(hex).cuboid_m(&m, v3(0.36, 0.3, 0.36), (1.0, 1.0, 1.0));
    if stack == 0 {
        g.c.colliders.push(Collider { min_x: x - 0.22, max_x: x + 0.22, min_z: z - 0.22, max_z: z + 0.22, h: y + 0.15, los: false });
    } else if let Some(c) = g.c.colliders.iter_mut().rev().find(|c| ((c.min_x + c.max_x) * 0.5 - x).abs() < 1e-3 && ((c.min_z + c.max_z) * 0.5 - z).abs() < 1e-3) {
        // (the one under it stands as high as the two)
        c.h = y + 0.15;
    }
}

/// A white plastic garden chair, facing along `d`.
fn chair(g: &mut Gen, x: f32, z: f32, d: (f32, f32)) {
    let f = F::free(x, z, d.0, d.1);
    let base = ground_y(x, z);
    g.lifted(base, |g| {
        let w = 0xe8e6de;
        g.p.col(w).cuboid_m(&f.mat(0.0, 0.42, 0.0), v3(0.46, 0.04, 0.46), (1.0, 1.0, 1.0));
        let back = f.mat(-0.24, 0.68, 0.0) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), 0.18).to_homogeneous();
        g.p.col(w).cuboid_m(&back, v3(0.04, 0.5, 0.46), (1.0, 1.0, 1.0));
        for (sx, sz) in [(-0.2f32, -0.2f32), (-0.2, 0.2), (0.2, -0.2), (0.2, 0.2)] {
            g.p.col(w).cuboid_m(&f.mat(sx, 0.21, sz), v3(0.04, 0.42, 0.04), (1.0, 1.0, 1.0));
        }
        for s in [-0.22f32, 0.22] {
            g.p.col(w).cuboid_m(&f.mat(0.0, 0.62, s), v3(0.42, 0.04, 0.05), (1.0, 1.0, 1.0));
        }
        g.coll(&f, -0.3, -0.25, 0.25, 0.25, 0.9, false);
    });
}

/// A rolling water carrier, on its side.
fn water_roll(g: &mut Gen, x: f32, z: f32) {
    let y = ground_y(x, z);
    let m = tr(x - 0.24, y + 0.23, z) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), -std::f32::consts::FRAC_PI_2).to_homogeneous();
    g.p.col(0x2a62a8).prism(&m, 0.23, 0.23, 0.48, 12, true);
    g.p.col(0xd8d4c8).prism(&tr(x, y + 0.46, z), 0.05, 0.05, 0.03, 6, true);
    g.c.colliders.push(Collider { min_x: x - 0.26, max_x: x + 0.26, min_z: z - 0.24, max_z: z + 0.24, h: y + 0.47, los: false });
}

/// A red bottled-gas cylinder.
fn gas_bottle(g: &mut Gen, x: f32, z: f32) {
    let y = ground_y(x, z);
    g.p.col(0xb01c18).prism(&tr(x, y, z), 0.15, 0.15, 0.58, 10, true);
    g.p.col(0xb01c18).prism(&tr(x, y + 0.58, z), 0.15, 0.06, 0.08, 10, true);
    g.p.col(0x8a8a86).prism(&tr(x, y + 0.66, z), 0.03, 0.03, 0.06, 6, true);
    g.c.colliders.push(Collider { min_x: x - 0.17, max_x: x + 0.17, min_z: z - 0.17, max_z: z + 0.17, h: y + 0.72, los: false });
}

/// The top of the fenced grazing nearest a point (within 200 m): the highest ground across it
/// through its middle, 8 m or more in from its fence, where the cobs stand to look out.
fn paddock_top(n: &Net, p: P) -> Option<P> {
    let a = n.layout.areas.iter().filter(|a| a.kind == "paddock").min_by(|a, b| roads::dist(roads::poly_centroid(&a.poly), p).total_cmp(&roads::dist(roads::poly_centroid(&b.poly), p)))?;
    let c = roads::poly_centroid(&a.poly);
    if roads::dist(c, p) > 200.0 {
        return None;
    }
    // across it on the line from the point through its middle
    let d = roads::unit(roads::sub(c, p));
    let mut best: Option<(f32, P)> = None;
    for k in -40..=40 {
        let q = roads::add(c, roads::mul(d, k as f32 * 1.5));
        if poly_contains(&a.poly, q) && poly_dist(&a.poly, q) > 8.0 {
            let y = ground_y(q[0], q[1]);
            if best.is_none_or(|b| y > b.0) {
                best = Some((y, q));
            }
        }
    }
    best.map(|b| b.1)
}

/// A post-and-rail fence along a frame's local x from 0 to `len`, following the ground: posts
/// about 2.4 m apart, two rails, solid.
pub(super) fn post_and_rail(g: &mut Gen, f: &F, len: f32) {
    let n = (len / 2.4).ceil().max(1.0) as usize;
    let l = g.lift;
    let y = |g: &Gen, s: f32| g.gy(f, s, 0.0) - l;
    for k in 0..=n {
        let s = len * k as f32 / n as f32;
        let gy = y(g, s);
        g.p.col(0x5e4c38).cuboid_m(&f.mat(s, gy + 0.55, 0.0), v3(0.11, 1.2, 0.11), (1.0, 1.0, 1.0));
    }
    for k in 0..n {
        let (s0, s1) = (len * k as f32 / n as f32, len * (k + 1) as f32 / n as f32);
        let (y0, y1) = (y(g, s0), y(g, s1));
        let slope = (y1 - y0).atan2(s1 - s0);
        for (h, hex) in [(0.55f32, 0x7a6448), (1.02, 0x806a4c)] {
            let m = f.mat((s0 + s1) * 0.5, (y0 + y1) * 0.5 + h, 0.06) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), slope).to_homogeneous();
            g.p.col(hex).cuboid_m(&m, v3((s1 - s0).hypot(y1 - y0) + 0.06, 0.1, 0.04), (1.0, 1.0, 1.0));
        }
    }
    g.gcoll(f, 0.0, -0.08, len, 0.08, 1.15, false);
}
