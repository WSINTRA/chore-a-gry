//! The works by the river (V47): Beckfoot Gas Works and Skelby Power Station, both fictional.
//!
//! The gas works: a column-guided gas holder, its bell up in two lifts of riveted plate
//! (`T_HOLDER`) inside a frame of sixteen lattice standards tied by three tiers of girders and
//! braced across every bay, the rollers of each lift running on them; the mains out of it on
//! concrete sleepers with their valves to the governor house, a vent stack, the old works shed,
//! and a palisade round the compound with its gate to the road.
//!
//! The power station: two cooling towers of weathered concrete (`T_TOWER`) on raked legs over
//! their ponds, a tall turbine hall of brick with tall windows, the boiler house behind it with
//! the flue to the banded chimney and its warning lights, the coal stock with the conveyor up
//! from its transfer tower, and the switchyard: transformers by the hall, gantries and a pylon
//! taking the lines away; all inside a palisade. The towers and the chimney stand where the far
//! map's stand-ins are (`graph::place_far`).
use super::*;
use crate::roads::P;

const STEEL: u32 = 0x33403a;
const GALV: u32 = 0x8e938f;

/// A square member from `a` to `b` (in the lifted frame), `w` thick.
fn rod(g: &mut Gen, hex: u32, a: V3, b: V3, w: f32) {
    let d = b - a;
    let l = d.norm();
    if l < 1e-3 {
        return;
    }
    let x = d / l;
    let up = if x.y.abs() > 0.9 { v3(1.0, 0.0, 0.0) } else { v3(0.0, 1.0, 0.0) };
    let z = x.cross(&up).normalize();
    let y = z.cross(&x);
    let m = (a + b) * 0.5;
    let mat = Matrix4::new(x.x, y.x, z.x, m.x, x.y, y.y, z.y, m.y, x.z, y.z, z.z, m.z, 0.0, 0.0, 0.0, 1.0);
    g.p.col(hex).cuboid_m(&mat, v3(l, w, w), (1.0, 1.0, 1.0));
}

/// A round pipe from `a` to `b`, `r` in radius.
fn pipe(g: &mut Gen, hex: u32, a: V3, b: V3, r: f32) {
    let d = b - a;
    let len = d.norm();
    if len < 1e-3 {
        return;
    }
    let rot = UnitQuaternion::rotation_between(&Vector3::y(), &(d / len)).unwrap_or_else(|| UnitQuaternion::from_axis_angle(&Vector3::x_axis(), PI));
    g.p.col(hex).prism(&(Matrix4::new_translation(&a) * rot.to_homogeneous()), r, r, len, 10, true);
}

/// A wire from `a` to `b` sagging `sag` in the middle.
fn wire(g: &mut Gen, a: V3, b: V3, sag: f32) {
    const N: usize = 6;
    let at = |k: usize| {
        let t = k as f32 / N as f32;
        a + (b - a) * t - v3(0.0, sag * 4.0 * t * (1.0 - t), 0.0)
    };
    let w = 0.025;
    for k in 0..N {
        let (p, q) = (at(k), at(k + 1));
        let d = (q - p).normalize();
        let side = v3(-d.z, 0.0, d.x).try_normalize(1e-6).unwrap_or(v3(1.0, 0.0, 0.0)) * w;
        g.p.col(0x2a2c2e).quad2([p - side, q - side, q + side, p + side], [(0.0, 0.0); 4]);
        let up = v3(0.0, w, 0.0);
        g.p.col(0x2a2c2e).quad2([p - up, q - up, q + up, p + up], [(0.0, 0.0); 4]);
    }
}

/// The palisade round a works' site (half its side `half`), its gate (8 m) in the side that
/// faces the road (`face`, the place's front, on the map).
fn compound(g: &mut Gen, cx: f32, cz: f32, half: f32, face: P) {
    let f = F::new(cx, cz, 0);
    let h = half - 0.5;
    // the sides, each from corner to corner (anticlockwise), and their outward normal
    let sides = [((-h, -h), (h, -h), (0.0, -1.0)), ((h, -h), (h, h), (1.0, 0.0)), ((h, h), (-h, h), (0.0, 1.0)), ((-h, h), (-h, -h), (-1.0, 0.0))];
    let front = (0..4).max_by(|a, b| {
        let d = |k: usize| sides[k].2 .0 * face[0] + sides[k].2 .1 * face[1];
        d(*a).total_cmp(&d(*b))
    });
    for (k, (a, b, _)) in sides.iter().enumerate() {
        if Some(k) == front {
            let m = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
            let (dx, dz) = ((b.0 - a.0) / (2.0 * h), (b.1 - a.1) / (2.0 * h));
            let (g0, g1) = ((m.0 - dx * 4.0, m.1 - dz * 4.0), (m.0 + dx * 4.0, m.1 + dz * 4.0));
            g.railing(&f, *a, g0, 2.4, true);
            g.railing(&f, g1, *b, 2.4, true);
            // the gateposts
            for p in [g0, g1] {
                let y = g.gy(&f, p.0, p.1) - g.lift;
                g.cbox(&f, 0x3a3e3c, p.0 - 0.12, p.1 - 0.12, p.0 + 0.12, p.1 + 0.12, y - 0.2, y + 2.7);
            }
        } else {
            g.railing(&f, *a, *b, 2.4, true);
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The gas works
// ---------------------------------------------------------------------------------------------

/// Beckfoot Gas Works on its site centred at (`cx`, `cz`), its front to `face`.
pub(super) fn gas_works(g: &mut Gen, cx: f32, cz: f32, face: P) {
    let (hx, hz) = (cx - 6.0, cz - 4.0);
    on_ground(g, hx, hz, |g| holder(g, hx, hz));
    mains(g, cx, cz);
    g.shed(&F::new(cx + 4.0, cz + 12.0, 0), 2, 12.0, true);
    compound(g, cx, cz, 30.0, face);
}

/// The holder's tank wall, lifts and frame (radii), and the frame's height.
const TANK_R: f32 = 12.2;
const LIFT1_R: f32 = 11.6;
const LIFT2_R: f32 = 11.0;
const FRAME_R: f32 = 12.9;
const FRAME_H: f32 = 22.0;

/// A column-guided gas holder at (`x`, `z`), in the lifted frame (y = 0 the ground there).
fn holder(g: &mut Gen, x: f32, z: f32) {
    // the tank: a low brick ring wall, the water inside it hidden under the lifts
    g.shaft(T_BRICK_EB, x, z, &[(-1.0, TANK_R), (1.4, TANK_R)], 40);
    ring(g, 0x6a665e, x, z, LIFT1_R + 0.05, TANK_R + 0.05, 1.4);
    // the outer lift up to its cup, the cup a band of plate round its top, the inner lift
    // (the bell) up out of it, and the crown: a shallow dome
    let (y1, y2) = (7.4, 13.8);
    g.shaft(T_HOLDER, x, z, &[(0.0, LIFT1_R), (y1, LIFT1_R)], 40);
    g.shaft(T_HOLDER, x, z, &[(y1 - 0.7, LIFT1_R + 0.28), (y1 + 0.12, LIFT1_R + 0.28)], 40);
    ring(g, 0x3e4a40, x, z, LIFT2_R, LIFT1_R + 0.28, y1 + 0.12);
    g.shaft(T_HOLDER, x, z, &[(y1, LIFT2_R), (y2, LIFT2_R)], 40);
    g.shaft(T_HOLDER, x, z, &[(y2, LIFT2_R), (y2 + 0.7, LIFT2_R * 0.82), (y2 + 1.3, LIFT2_R * 0.5), (y2 + 1.6, 0.6)], 40);
    // on the crown: the handrail round its edge, the vent and the inspection hatch
    for k in 0..24 {
        let a0 = k as f32 / 24.0 * TAU;
        let a1 = (k + 1) as f32 / 24.0 * TAU;
        let r = LIFT2_R - 0.5;
        let p = |a: f32, y: f32| v3(x + a.sin() * r, y, z + a.cos() * r);
        rod(g, STEEL, p(a0, y2 + 1.25), p(a1, y2 + 1.25), 0.05);
        rod(g, STEEL, p(a0, y2 + 0.25), p(a0, y2 + 1.25), 0.05);
    }
    pipe(g, STEEL, v3(x, y2 + 1.5, z), v3(x, y2 + 3.2, z), 0.25);
    g.p.col(0x4a5a4c).cuboid(v3(x + 2.0, y2 + 1.55, z - 1.0), v3(1.2, 0.3, 1.0));
    // the frame: sixteen lattice standards (two flanges laced together) standing on the tank
    // wall, three tiers of girders round them, every bay braced across
    const N: usize = 16;
    let at = |k: usize, r: f32, y: f32| {
        let a = k as f32 / N as f32 * TAU;
        v3(x + a.sin() * r, y, z + a.cos() * r)
    };
    let tiers = [1.4f32, 8.2, 15.1, FRAME_H];
    for k in 0..N {
        let (ri, ro) = (FRAME_R, FRAME_R + 0.6);
        rod(g, STEEL, at(k, ri, 1.2), at(k, ri, FRAME_H + 0.3), 0.2);
        rod(g, STEEL, at(k, ro, 1.2), at(k, ro, FRAME_H), 0.2);
        let mut y = 1.4;
        let mut up = true;
        while y < FRAME_H - 0.6 {
            let (a, b) = if up { (at(k, ri, y), at(k, ro, y + 1.1)) } else { (at(k, ro, y), at(k, ri, y + 1.1)) };
            rod(g, STEEL, a, b, 0.07);
            y += 1.1;
            up = !up;
        }
        // its cap, and the rollers the two lifts run on: an arm out from each lift's top
        rod(g, STEEL, at(k, ri - 0.1, FRAME_H + 0.35), at(k, ro + 0.1, FRAME_H + 0.35), 0.3);
        for (r, y) in [(LIFT1_R + 0.28, y1 + 0.05), (LIFT2_R, y2 + 0.1)] {
            rod(g, 0x2a302c, at(k, r, y), at(k, ri - 0.12, y), 0.18);
            g.p.col(0x1e2220).cuboid(at(k, ri - 0.2, y), v3(0.3, 0.3, 0.3));
        }
        // girders to the next standard, and the bracing between the tiers
        let n = (k + 1) % N;
        for t in &tiers[1..] {
            rod(g, STEEL, at(k, ro, *t), at(n, ro, *t), 0.32);
        }
        for w in tiers.windows(2) {
            rod(g, STEEL, at(k, ro, w[0]), at(n, ro, w[1]), 0.06);
            rod(g, STEEL, at(n, ro, w[0]), at(k, ro, w[1]), 0.06);
        }
    }
    g.c.colliders.push(Collider { min_x: x - TANK_R * 0.8, max_x: x + TANK_R * 0.8, min_z: z - TANK_R * 0.8, max_z: z + TANK_R * 0.8, h: y2 + 1.6, los: true });
}

/// A flat ring from radius `r0` to `r1` round (`x`, `z`) at height `y`, facing up.
fn ring(g: &mut Gen, hex: u32, x: f32, z: f32, r0: f32, r1: f32, y: f32) {
    const N: usize = 40;
    for k in 0..N {
        let (a0, a1) = (k as f32 / N as f32 * TAU, (k + 1) as f32 / N as f32 * TAU);
        let p = |a: f32, r: f32| v3(x + a.sin() * r, y, z + a.cos() * r);
        g.p.col(hex).quad([p(a0, r1), p(a1, r1), p(a1, r0), p(a0, r0)], [(0.0, 0.0); 4]);
    }
}

/// The mains from the holder to the governor house: two pipes on concrete sleepers, a valve on
/// each with its spindle and handwheel; the governor house of brick, the outlet main going down
/// into the ground beyond it, and a vent stack.
fn mains(g: &mut Gen, cx: f32, cz: f32) {
    let f = F::new(cx, cz, 0);
    let (x0, x1) = (6.0 + 0.2, 14.0);
    let lift = g.lift;
    for (k, zz) in [-5.6f32, -2.8].iter().enumerate() {
        let (zz, r) = (*zz, if k == 0 { 0.32 } else { 0.24 });
        let y = move |x: f32| {
            let (a, b) = f.p(x, zz);
            ground_y(a, b) - lift
        };
        let (ya, yb) = (y(x0), y(x1));
        let pa = f.v(x0, ya + 0.9, zz);
        let pb = f.v(x1, yb + 0.9, zz);
        pipe(g, 0x3c4a40, pa, pb, r);
        // sleepers every two and a half metres
        let mut x = x0 + 1.0;
        while x < x1 - 0.5 {
            let yy = y(x);
            g.cbox(&f, 0x8a877e, x - 0.25, zz - 0.5, x + 0.25, zz + 0.5, yy - 0.3, yy + 0.9 - r);
            x += 2.5;
        }
        // the valve: a fat body, its bonnet and spindle up, the handwheel flat on top
        let vx = 10.0 + k as f32 * 0.8;
        let vy = y(vx) + 0.9;
        let c = f.v(vx, vy, zz);
        pipe(g, 0x2e3832, c - v3(0.35, 0.0, 0.0), c + v3(0.35, 0.0, 0.0), r + 0.16);
        pipe(g, 0x2e3832, c, c + v3(0.0, r + 0.6, 0.0), 0.12);
        pipe(g, GALV, c + v3(0.0, r + 0.6, 0.0), c + v3(0.0, r + 1.3, 0.0), 0.03);
        let w = c + v3(0.0, r + 1.3, 0.0);
        g.p.col(0xb8322a).prism(&tr(w.x, w.y, w.z), 0.34, 0.34, 0.05, 14, false);
        rod(g, 0xb8322a, w + v3(-0.32, 0.03, 0.0), w + v3(0.32, 0.03, 0.0), 0.03);
        rod(g, 0xb8322a, w + v3(0.0, 0.03, -0.32), w + v3(0.0, 0.03, 0.32), 0.03);
    }
    // the governor house
    let h = super::places::sub(&f, 14.0, -8.5);
    let base = g.level(&h, 0.0, 0.0, 7.0, 7.0);
    g.lifted(base, |g| {
        g.boxw(&h, T_BRICK_EB, 0.0, 0.0, 7.0, 7.0, 0.0, 3.4);
        g.flat_roof(&h, 0x6f6a61, -0.1, -0.1, 7.1, 7.1, 3.4, 0.15);
        g.cbox(&h, 0x2f4a3a, 7.0, 2.4, 7.06, 3.6, 0.0, 2.2);
        for zz in [1.2f32, 5.4] {
            g.glass(&h, 0x2c3a44, -0.04, zz - 0.5, 0.0, zz + 0.5, 1.4, 2.5);
        }
        g.coll(&h, 0.0, 0.0, 7.0, 7.0, 3.6, true);
    });
    // the outlet main down into the ground east of it
    let gy = g.gy(&f, 22.0, -4.2) - g.lift;
    pipe(g, 0x3c4a40, f.v(21.0, gy + 0.9, -4.2), f.v(23.0, gy + 0.9, -4.2), 0.32);
    pipe(g, 0x3c4a40, f.v(23.0, gy - 0.5, -4.2), f.v(23.0, gy + 1.2, -4.2), 0.34);
    // the vent stack beside it
    let gy = g.gy(&f, 22.5, -9.0) - g.lift;
    pipe(g, 0x4a524c, f.v(22.5, gy, -9.0), f.v(22.5, gy + 8.0, -9.0), 0.16);
    g.p.col(0x4a524c).prism(&tr(cx + 22.5, gy + 8.0, cz - 9.0), 0.3, 0.05, 0.4, 10, false);
    g.coll(&f, 22.2, -9.3, 22.8, -8.7, gy + 8.0, false);
}

// ---------------------------------------------------------------------------------------------
// The power station
// ---------------------------------------------------------------------------------------------

/// Skelby Power Station on its site centred at (`cx`, `cz`), its front to `face`.
pub(super) fn power_station(g: &mut Gen, cx: f32, cz: f32, face: P) {
    for (x, z) in [(cx - 13.0, cz - 8.0), (cx + 12.0, cz - 12.0)] {
        on_ground(g, x, z, |g| cooling_tower(g, x, z, 11.0, 38.0));
    }
    let (sx, sz) = (cx + 18.0, cz + 16.0);
    on_ground(g, sx, sz, |g| chimney(g, sx, sz, 55.0));
    halls(g, cx, cz);
    coal(g, cx, cz);
    switchyard(g, cx, cz);
    compound(g, cx, cz, 30.0, face);
}

/// A cooling tower at (`x`, `z`), in the lifted frame: the shell a hyperboloid of weathered
/// concrete standing on a ring of raked legs over its pond, a lip round the top, the dark
/// inside showing between the legs and in its mouth, red lights round the rim.
fn cooling_tower(g: &mut Gen, x: f32, z: f32, r: f32, h: f32) {
    const LEGS: f32 = 3.2;
    // (rings a metre and a quarter apart: with fewer, the low sun's terminator ran round the
    // shell in a sawtooth, each ring's flat faces in shadow where its smooth normals were lit)
    let n = 28;
    let sec: Vec<(f32, f32)> = (0..=n)
        .map(|k| {
            let t = k as f32 / n as f32;
            let y = LEGS + t * (h - LEGS);
            // narrowest at the throat, three quarters up
            let th = (t - 0.75) / 0.75;
            let rr = r * (0.6 + 0.4 * th * th).min(1.0) * if t > 0.75 { 1.0 + (t - 0.75) * 0.3 } else { 1.0 };
            (y, rr)
        })
        .collect();
    g.shaft(T_TOWER, x, z, &sec, 40);
    let r0 = sec[0].1;
    let (rt, ht) = (sec[n].1, h);
    // the lip and the dark mouth
    g.p.col(0x6a6862).prism(&tr(x, ht - 0.7, z), rt + 0.15, rt + 0.15, 0.7, 40, false);
    ring(g, 0x7a7870, x, z, rt - 0.3, rt + 0.15, ht);
    g.p.col(0x1c1c1e).prism(&tr(x, ht - 2.0, z), rt - 0.3, rt - 0.3, 0.1, 40, true);
    // the shell's foot (a ring beam) and the dark of the packing behind the legs
    g.p.col(0x8a877e).prism(&tr(x, LEGS - 0.5, z), r0 + 0.1, r0 + 0.1, 0.5, 40, false);
    g.p.col(0x1a1c1c).prism(&tr(x, 0.0, z), r0 - 1.0, r0 - 1.0, LEGS, 40, true);
    // the raked legs, in pairs leaning opposite ways
    const PAIRS: usize = 30;
    for k in 0..PAIRS {
        let a = k as f32 / PAIRS as f32 * TAU;
        let da = 0.5 / PAIRS as f32 * TAU;
        let foot = |a: f32| v3(x + a.sin() * (r0 + 0.3), 0.0, z + a.cos() * (r0 + 0.3));
        let top = |a: f32| v3(x + a.sin() * r0, LEGS - 0.4, z + a.cos() * r0);
        rod(g, 0x9a978e, foot(a - da), top(a + da), 0.35);
        rod(g, 0x9a978e, foot(a + da), top(a - da), 0.35);
    }
    // the pond's kerb
    g.p.col(0x8a877e).prism(&tr(x, -0.3, z), r0 + 1.6, r0 + 1.6, 0.8, 40, false);
    ring(g, 0x7a776e, x, z, r0 + 0.6, r0 + 1.6, 0.5);
    for a in [0.0f32, 2.1, 4.2] {
        g.p.glow(0xff3030).cuboid(v3(x + (rt + 0.2) * a.cos(), ht + 0.3, z + (rt + 0.2) * a.sin()), v3(0.4, 0.4, 0.4));
    }
    g.c.colliders.push(Collider { min_x: x - r * 0.78, max_x: x + r * 0.78, min_z: z - r * 0.78, max_z: z + r * 0.78, h, los: true });
}

/// The chimney at (`x`, `z`), in the lifted frame, `h` high: tapering concrete, two red and
/// white bands under a sooty top, a gallery two thirds up, warning lights round it at two heights.
fn chimney(g: &mut Gen, x: f32, z: f32, h: f32) {
    let r = |y: f32| 2.4 - 0.8 * y / h;
    let band = [(0.0, h - 9.0, None), (h - 9.0, h - 7.0, Some(0xb8322a)), (h - 7.0, h - 5.0, Some(0xe8e6de)), (h - 5.0, h - 3.0, Some(0xb8322a)), (h - 3.0, h, Some(0x2a2826))];
    for (y0, y1, c) in band {
        match c {
            None => g.shaft(T_TOWER, x, z, &[(y0, r(y0)), (y1, r(y1))], 20),
            Some(hex) => g.p.col(hex).prism(&tr(x, y0, z), r(y0) + 0.01, r(y1) + 0.01, y1 - y0, 20, false),
        }
    }
    g.p.col(0x141414).prism(&tr(x, h - 0.05, z), r(h) - 0.25, r(h) - 0.25, 0.06, 20, true);
    ring(g, 0x3a3836, x, z, r(h) - 0.25, r(h) + 0.01, h);
    // the gallery: a ring of grating and its rail
    let yg = h * 0.62;
    ring(g, 0x5a5e5c, x, z, r(yg), r(yg) + 1.0, yg);
    for k in 0..16 {
        let (a0, a1) = (k as f32 / 16.0 * TAU, (k + 1) as f32 / 16.0 * TAU);
        let p = |a: f32, y: f32| v3(x + a.sin() * (r(yg) + 0.95), y, z + a.cos() * (r(yg) + 0.95));
        rod(g, GALV, p(a0, yg + 1.0), p(a1, yg + 1.0), 0.05);
        rod(g, GALV, p(a0, yg), p(a0, yg + 1.0), 0.05);
    }
    for y in [30.0f32, h + 0.4] {
        for a in [0.4f32, 2.5, 4.6] {
            let rr = r(y.min(h)) + 0.15;
            g.p.glow(0xff3030).cuboid(v3(x + a.sin() * rr, y, z + a.cos() * rr), v3(0.35, 0.35, 0.35));
        }
    }
    g.c.colliders.push(Collider { min_x: x - 2.2, max_x: x + 2.2, min_z: z - 2.2, max_z: z + 2.2, h, los: true });
}

/// The turbine hall (brick, tall windows down both long sides, a roller door in its end) and
/// the boiler house behind it (concrete panels and cladding, a band of glazing), with the flue
/// across to the chimney.
fn halls(g: &mut Gen, cx: f32, cz: f32) {
    let f = F::new(cx, cz, 0);
    // the turbine hall: x -28..-6, z 8..20, 16 m to the eaves
    let t = super::places::sub(&f, -28.0, 8.0);
    let (w, d, hh) = (22.0, 12.0, 16.0);
    let base = g.level(&t, 0.0, 0.0, w, d);
    g.lifted(base, |g| {
        g.boxw(&t, T_BRICK_EB, 0.0, 0.0, w, d, 0.0, hh);
        g.gable_roof(&t, T_SLATE, T_BRICK_EB, 0.0, 0.0, w, d, hh, 2.2, 0.3);
        // tall windows down both long sides, each in a stone surround, mullioned and transomed
        for side in [0.0f32, d] {
            let out = if side == 0.0 { -1.0 } else { 1.0 };
            let mut x = 1.6;
            while x + 1.8 < w - 1.0 {
                let (z0, z1) = if out < 0.0 { (-0.06, 0.0) } else { (d, d + 0.06) };
                let (zs0, zs1) = if out < 0.0 { (-0.14, 0.0) } else { (d, d + 0.14) };
                g.cbox(&t, 0xb8b0a0, x - 0.2, zs0, x + 2.0, zs1, 2.6, 2.9);
                g.cbox(&t, 0xb8b0a0, x - 0.2, zs0, x + 2.0, zs1, 13.6, 14.1);
                g.glass(&t, 0x34424a, x, z0, x + 1.8, z1, 2.9, 13.6);
                let (zm0, zm1) = if out < 0.0 { (-0.1, 0.0) } else { (d, d + 0.1) };
                g.cbox(&t, 0x3a3e40, x + 0.86, zm0, x + 0.94, zm1, 2.9, 13.6);
                let mut y = 4.6;
                while y < 13.6 {
                    g.cbox(&t, 0x3a3e40, x, zm0, x + 1.8, zm1, y, y + 0.08);
                    y += 1.8;
                }
                x += 3.0;
            }
        }
        // the roller door in the west end and a man door beside it
        g.cbox(&t, 0x5a6066, -0.06, 3.0, 0.0, 8.0, 0.0, 6.5);
        g.cbox(&t, 0x2f4a3a, -0.06, 9.2, 0.0, 10.2, 0.0, 2.1);
        g.coll(&t, 0.0, 0.0, w, d, hh + 2.2, true);
    });
    // the boiler house: x -6..7, z 6..21, 26 m
    let b = super::places::sub(&f, -6.0, 6.0);
    let (w, d, hb) = (13.0, 15.0, 26.0);
    let base = g.level(&b, 0.0, 0.0, w, d);
    g.lifted(base, |g| {
        g.boxw(&b, T_PANEL, 0.0, 0.0, w, d, 0.0, 6.0);
        g.boxw(&b, T_CLAD, 0.0, 0.0, w, d, 6.0, hb);
        g.flat_roof(&b, 0x7a7870, -0.1, -0.1, w + 0.1, d + 0.1, hb, 0.3);
        // a band of glazing round it under the cladding, and louvres up top (the west side is
        // against the turbine hall)
        g.glass(&b, 0x34424a, 0.5, -0.05, w - 0.5, 0.0, 6.4, 8.2);
        g.glass(&b, 0x34424a, 0.5, d, w - 0.5, d + 0.05, 6.4, 8.2);
        g.glass(&b, 0x34424a, w, 0.5, w + 0.05, d - 0.5, 6.4, 8.2);
        g.cbox(&b, 0x4a4e50, 0.5, -0.08, w - 0.5, 0.0, 22.0, 24.0);
        g.cbox(&b, 0x4a4e50, 0.5, d, w - 0.5, d + 0.08, 22.0, 24.0);
        g.cbox(&b, 0x4a4e50, w, 0.5, w + 0.08, d - 0.5, 22.0, 24.0);
        // roof plant: two ventilators
        for x in [3.0f32, 9.0] {
            g.cbox(&b, 0x6a6e70, x - 1.0, 6.0, x + 1.0, 8.0, hb, hb + 1.6);
        }
        g.coll(&b, 0.0, 0.0, w, d, hb, true);
        // the flue duct across to the chimney (local x 13..21.6 at z 9..11.4)
        g.cbox(&b, 0x5e5a54, w, 9.0, 21.8, 11.4, 18.0, 21.0);
        for x in [16.0f32, 19.5] {
            let y = g.gy(&b, x, 10.2) - g.lift;
            g.cbox(&b, STEEL, x - 0.2, 10.0, x + 0.2, 10.4, y, 18.0);
        }
    });
}

/// The coal stock by the east side of the site, the transfer tower over its hopper, and the
/// conveyor up from it into the boiler house.
fn coal(g: &mut Gen, cx: f32, cz: f32) {
    let f = F::new(cx, cz, 0);
    let (hx, hz) = (cx + 24.0, cz + 2.6);
    on_ground(g, hx, hz, |g| g.heap(T_TARMAC, hx, hz, 4.6, 3.6, 3.4, 77));
    g.c.colliders.push(Collider { min_x: hx - 3.6, max_x: hx + 3.6, min_z: hz - 2.8, max_z: hz + 2.8, h: ground_y(hx, hz) + 2.6, los: false });
    // the transfer tower: a steel frame clad at the top, the hopper at its foot
    let t = super::places::sub(&f, 22.5, 8.0);
    let base = g.level(&t, 0.0, 0.0, 3.4, 3.4);
    g.lifted(base, |g| {
        for (x, z) in [(0.0f32, 0.0f32), (3.4, 0.0), (3.4, 3.4), (0.0, 3.4)] {
            g.cbox(&t, STEEL, x - 0.15, z - 0.15, x + 0.15, z + 0.15, 0.0, 9.0);
        }
        g.boxw(&t, T_CORRUG, 0.0, 0.0, 3.4, 3.4, 5.5, 9.0);
        g.flat_roof(&t, 0x5a5e5c, -0.1, -0.1, 3.5, 3.5, 9.0, 0.15);
        g.cbox(&t, 0x4a4844, 0.4, -1.4, 3.0, 0.0, 0.0, 1.6);
        g.coll(&t, -0.2, -0.2, 3.6, 3.6, 9.0, true);
    });
    // the conveyor gallery: a clad box on trestles, rising from the tower to the boiler house
    let a = v3(cx + 22.5, base + 7.4, cz + 9.7);
    let bh = g.level(&super::places::sub(&f, -6.0, 6.0), 0.0, 0.0, 13.0, 15.0);
    let b = v3(cx + 7.0, bh + 15.0, cz + 13.0);
    let dir = (b - a).normalize();
    let x = dir;
    let z = x.cross(&Vector3::y()).normalize();
    let y = z.cross(&x);
    let mid = (a + b) * 0.5;
    let m = Matrix4::new(x.x, y.x, z.x, mid.x, x.y, y.y, z.y, mid.y, x.z, y.z, z.z, mid.z, 0.0, 0.0, 0.0, 1.0);
    g.p.col(0x6e746c).cuboid_m(&m, v3((b - a).norm(), 2.2, 2.4), (1.0, 1.0, 1.0));
    // its underside truss and the trestles it stands on
    rod(g, STEEL, a - y * 1.2 + z * 1.1, b - y * 1.2 + z * 1.1, 0.18);
    rod(g, STEEL, a - y * 1.2 - z * 1.1, b - y * 1.2 - z * 1.1, 0.18);
    for t in [0.33f32, 0.66] {
        let p = a + (b - a) * t - v3(0.0, 1.2, 0.0);
        let gy = ground_y(p.x, p.z) - g.lift;
        for s in [-1.0f32, 1.0] {
            rod(g, STEEL, p + z * 1.1 * s, v3(p.x, gy, p.z) + z * 1.5 * s, 0.25);
        }
        rod(g, STEEL, p + z * 1.1, p - z * 1.1, 0.18);
        g.c.colliders.push(Collider { min_x: p.x - 1.6, max_x: p.x + 1.6, min_z: p.z - 1.6, max_z: p.z + 1.6, h: p.y, los: false });
    }
}

/// A lattice steel pylon at (`x`, `z`), its arms along `along` (unit, on the map), `h` high,
/// in the lifted frame: four legs to a waist, braced across each face, three pairs of
/// crossarms with their insulators hanging. Returns where its conductors hang.
fn pylon(g: &mut Gen, x: f32, z: f32, h: f32, along: P) -> Vec<V3> {
    let (ax, az) = (along[0], along[1]);
    let (bx, bz) = (-az, ax);
    let half = |y: f32| if y < h * 0.62 { 2.6 - 1.8 * y / (h * 0.62) } else { 0.8 - 0.2 * (y - h * 0.62) / (h * 0.38) };
    let corner = |k: usize, y: f32| {
        let (sa, sb) = ([1.0f32, -1.0, -1.0, 1.0][k], [1.0f32, 1.0, -1.0, -1.0][k]);
        let w = half(y);
        v3(x + (ax * sa + bx * sb) * w, y, z + (az * sa + bz * sb) * w)
    };
    let levels: Vec<f32> = (0..=9).map(|k| k as f32 / 9.0 * h).collect();
    for wv in levels.windows(2) {
        let (y0, y1) = (wv[0], wv[1]);
        for k in 0..4 {
            let n = (k + 1) % 4;
            rod(g, GALV, corner(k, y0), corner(k, y1), 0.16);
            rod(g, GALV, corner(k, y1), corner(n, y1), 0.08);
            rod(g, GALV, corner(k, y0), corner(n, y1), 0.06);
            rod(g, GALV, corner(n, y0), corner(k, y1), 0.06);
        }
    }
    // a peak over the top
    for k in 0..4 {
        rod(g, GALV, corner(k, h), v3(x, h + 2.5, z), 0.08);
    }
    let mut hang = vec![];
    for (y, reach) in [(h * 0.62, 6.0f32), (h * 0.77, 5.2), (h * 0.92, 4.4)] {
        for s in [-1.0f32, 1.0] {
            let tip = v3(x + ax * reach * s, y, z + az * reach * s);
            for k in 0..4 {
                rod(g, GALV, corner(k, y), tip, 0.07);
            }
            let ins = tip - v3(0.0, 2.0, 0.0);
            pipe(g, 0xd8d4c8, ins, tip, 0.12);
            hang.push(ins);
        }
    }
    g.c.colliders.push(Collider { min_x: x - 2.6, max_x: x + 2.6, min_z: z - 2.6, max_z: z + 2.6, h, los: false });
    hang
}

/// The switchyard behind the halls (z 22..29): a fence along its front, three transformers on
/// their plinths by the hall, the busbars on a row of gantries, and a pylon taking the lines
/// off to the east.
fn switchyard(g: &mut Gen, cx: f32, cz: f32) {
    let f = F::new(cx, cz, 0);
    g.railing(&f, (-28.0, 21.6), (12.0, 21.6), 2.4, true);
    g.railing(&f, (12.0, 21.6), (12.0, 29.0), 2.4, true);
    // transformers: a tank with cooling fins, its conservator on top, the bushings
    for x in [-24.0f32, -17.0, -10.0] {
        let t = super::places::sub(&f, x, 23.0);
        let base = g.level(&t, 0.0, 0.0, 4.0, 3.2);
        g.lifted(base, |g| {
            g.cbox(&t, 0x8a877e, -0.3, -0.3, 4.3, 3.5, -0.4, 0.3);
            g.cbox(&t, 0x5e6a60, 0.4, 0.4, 3.6, 2.8, 0.3, 3.2);
            for i in 0..7 {
                let xx = 0.6 + i as f32 * 0.45;
                g.cbox(&t, 0x56625a, xx, 0.0, xx + 0.08, 0.4, 0.6, 2.9);
                g.cbox(&t, 0x56625a, xx, 2.8, xx + 0.08, 3.2, 0.6, 2.9);
            }
            let c = t.v(2.0, 3.9, 1.6);
            let m = tr(c.x - 1.2, c.y, c.z) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), -PI / 2.0).to_homogeneous();
            g.p.col(0x5e6a60).prism(&m, 0.35, 0.35, 2.4, 10, true);
            for i in 0..3 {
                let b = t.v(1.0 + i as f32 * 1.0, 3.2, 2.2);
                g.p.col(0x7a4a32).prism(&tr(b.x, b.y, b.z), 0.12, 0.08, 1.6, 8, true);
            }
            g.coll(&t, -0.3, -0.3, 4.3, 3.5, 4.0, true);
        });
    }
    // the gantries: two lattice legs and a beam, the busbars strung between them
    let mut tops: Vec<Vec<V3>> = vec![];
    for x in [-26.0f32, -14.0, -2.0, 10.0] {
        let p = f.v(x, 0.0, 27.0);
        let gy = ground_y(p.x, p.z) - g.lift;
        let mut hang = vec![];
        for s in [-2.6f32, 2.6] {
            let q = v3(p.x, gy, p.z + s);
            for (dx, dz) in [(-0.3f32, -0.3f32), (0.3, -0.3), (0.3, 0.3), (-0.3, 0.3)] {
                rod(g, GALV, q + v3(dx, 0.0, dz), q + v3(dx * 0.6, 9.0, dz * 0.6), 0.1);
            }
            let mut y = 0.0;
            while y < 9.0 {
                rod(g, GALV, q + v3(-0.3, y, -0.3), q + v3(0.3, y + 1.2, 0.3), 0.05);
                y += 1.2;
            }
            g.c.colliders.push(Collider { min_x: q.x - 0.4, max_x: q.x + 0.4, min_z: q.z - 0.4, max_z: q.z + 0.4, h: gy + 9.0 + g.lift, los: false });
        }
        rod(g, GALV, v3(p.x, gy + 9.0, p.z - 2.9), v3(p.x, gy + 9.0, p.z + 2.9), 0.3);
        for s in [-1.6f32, 0.0, 1.6] {
            let a = v3(p.x, gy + 9.0, p.z + s);
            pipe(g, 0xd8d4c8, a - v3(0.0, 1.2, 0.0), a, 0.1);
            hang.push(a - v3(0.0, 1.2, 0.0));
            // a post insulator under it carrying an isolator
            pipe(g, 0x8a877e, v3(p.x + 2.5, gy, p.z + s), v3(p.x + 2.5, gy + 2.4, p.z + s), 0.12);
            pipe(g, 0xd8d4c8, v3(p.x + 2.5, gy + 2.4, p.z + s), v3(p.x + 2.5, gy + 3.4, p.z + s), 0.09);
            g.p.col(0x5a5e5c).cuboid(v3(p.x + 2.5, gy + 3.55, p.z + s), v3(0.5, 0.3, 0.3));
        }
        tops.push(hang);
    }
    for w in tops.windows(2) {
        for i in 0..3 {
            wire(g, w[0][i], w[1][i], 0.4);
        }
    }
    // the pylon in the corner, and the lines from the last gantry up to its arms
    let p = f.v(22.0, 0.0, 26.0);
    let gy = ground_y(p.x, p.z);
    let mut hang = vec![];
    g.lifted(gy, |g| hang = pylon(g, p.x, p.z, 28.0, [0.0, 1.0]));
    let last = tops.last().cloned().unwrap_or_default();
    for (i, a) in last.iter().enumerate() {
        if let Some(b) = hang.get(i * 2) {
            wire(g, *a, *b + v3(0.0, gy - g.lift, 0.0), 0.6);
        }
    }
}
