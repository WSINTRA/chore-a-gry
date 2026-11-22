//! Skel Beck and where it meets the sea: the winding channel with its pools, bridges, stepping
//! stones and bankside trees (`world::beck_course` and `beck_depth` are its shape), the Coble
//! Landing where it runs walled through the Front, and its outfall across the sands with the
//! cobles drawn up beside it.
use super::*;

/// Trees on the beck's banks in a cell: (metres east of the cell's middle, which bank, height).
/// By hash, so the distant stand-in has them where the cell does.
pub fn beck_trees(ci: i32, cj: i32) -> Vec<(f32, f32, f32)> {
    (0..3 + hash(ci, cj, 320) % 4)
        .map(|k| {
            let hk = hash(ci, cj, 321 + k);
            ((hk % 60) as f32 - 30.0, if (hk >> 8) % 2 == 0 { -1.0 } else { 1.0 }, 6.0 + (hk >> 12) as f32 % 6.0)
        })
        .collect()
}

/// Is there a line of stepping stones over the beck in this cell?
pub fn stepping_stones(ci: i32, cj: i32) -> bool {
    hash(ci, cj, 330) % 5 == 0 && beck_depth(block_center(ci, cj).0 + 6.0, block_center(ci, cj).1 + beck_course(block_center(ci, cj).0 + 6.0).0) > 1.2
}

/// Ground cut finely enough to show the channel, over a rectangle of a beck cell.
fn banks(g: &mut Gen, tex: usize, x0: f32, z0: f32, x1: f32, z1: f32, dx: f32, dz: f32) {
    let cuts = |lo: f32, hi: f32, d: f32| {
        let mut v = vec![lo];
        let mut k = (lo / d).floor() * d + d;
        while k < hi - 0.05 {
            if k > lo + 0.05 {
                v.push(k);
            }
            k += d;
        }
        v.push(hi);
        v
    };
    let (xs, zs) = (cuts(x0, x1, dx), cuts(z0, z1, dz));
    let (tu, tv) = tile_m(tex);
    let geo = g.p.tex(tex);
    for i in 0..xs.len() - 1 {
        for j in 0..zs.len() - 1 {
            let (xa, xb, za, zb) = (xs[i], xs[i + 1], zs[j], zs[j + 1]);
            let h = |x: f32, z: f32| ground_y(x, z);
            geo.quad([v3(xa, h(xa, zb), zb), v3(xb, h(xb, zb), zb), v3(xb, h(xb, za), za), v3(xa, h(xa, za), za)], [(xa / tu, zb / tv), (xb / tu, zb / tv), (xb / tu, za / tv), (xa / tu, za / tv)]);
        }
    }
}

/// The water: a ribbon along the bed from `x0` to `x1`, a little above it, as wide as the
/// channel is there.
fn water(g: &mut Gen, cz: f32, x0: f32, x1: f32) {
    let (wu, wv) = tile_m(T_WATER);
    let at = |x: f32| {
        let (off, wide) = beck_course(x);
        let z = cz + off;
        (z, 2.0 * wide + 2.4, ground_y(x, z) + 0.5, beck_depth(x, z) > 0.9)
    };
    let mut x = x0;
    while x < x1 - 1e-3 {
        let xb = (x + 2.0).min(x1);
        let (a, b) = (at(x), at(xb));
        if a.3 && b.3 {
            g.p.tex(T_WATER).quad([v3(x, a.2, a.0 + a.1), v3(xb, b.2, b.0 + b.1), v3(xb, b.2, b.0 - b.1), v3(x, a.2, a.0 - a.1)], [(x / wu, (a.0 + a.1) / wv), (xb / wu, (b.0 + b.1) / wv), (xb / wu, (b.0 - b.1) / wv), (x / wu, (a.0 - a.1) / wv)]);
        }
        x = xb;
    }
}

/// The stone face of a bridge across the channel at `xf`, the water on the side `s` points
/// away from (`s` = 1: this is the cell's east end). `parapet` is its height above the road.
fn bridge_face(g: &mut Gen, cz: f32, xf: f32, s: f32, half: f32, parapet: f32) {
    let zc = cz + beck_course(xf).0;
    if beck_depth(xf - s * 1.5, cz + beck_course(xf - s * 1.5).0) < 0.8 {
        return;
    }
    let road = ground_y(xf + s * 1.2, zc);
    let low = ground_y(xf - s * 1.0, zc) - 0.6;
    let f = F::new(xf, zc, 0);
    g.lifted(road, |g| {
        g.tblock(&f, T_STONE, -0.45, -half, 0.45, half, low - road, parapet);
        g.cbox(&f, 0x77736a, -0.55, -half - 0.1, 0.55, half + 0.1, parapet, parapet + 0.14);
        // the arch, on the side the water is
        let (a, b) = if s > 0.0 { (-0.5, -0.44) } else { (0.44, 0.5) };
        let top = -0.8f32;
        let k = (half / 11.0).min(1.0);
        g.cbox(&f, 0x101214, a, -3.4 * k, b, 3.4 * k, low - road, top - 1.3);
        g.cbox(&f, 0x101214, a, -2.9 * k, b, 2.9 * k, top - 1.3, top - 0.6);
        g.cbox(&f, 0x101214, a, -1.9 * k, b, 1.9 * k, top - 0.6, top - 0.15);
        g.coll(&f, -0.7, -half, 0.7, half, parapet.max(0.3), false);
    });
}

/// A cell the beck runs through: its banks, the water, the bridges where a road, track or path
/// crosses at the west and east edges, stepping stones here and there, and alders and willows.
/// `bounds` is the land between the carriageways (`frame_country`).
pub(super) fn beck(g: &mut Gen, ci: i32, cj: i32, bounds: [f32; 4]) {
    let (cx, cz) = block_center(ci, cj);
    let [xw, zn, xe, zs] = bounds;
    banks(g, T_GRASS, xw, zn, xe, zs, 4.0, 2.0);
    water(g, cz, xw, xe);
    for (s, line) in [(-1.0f32, ci), (1.0, ci + 1)] {
        let Some(w) = beck_closed(line, cj) else { continue };
        match road_ns(line, cj) {
            Road::Path => bridge_face(g, cz, cx + s * w, s, 5.0, 0.5),
            Road::Track => bridge_face(g, cz, cx + s * w, s, 6.0, 0.7),
            _ => bridge_face(g, cz, cx + s * w, s, 11.0, 1.1),
        }
    }
    if stepping_stones(ci, cj) {
        let x = cx + 6.0;
        let (off, wide) = beck_course(x);
        let y = ground_y(x, cz + off) + 0.5;
        let n = (2.0 * wide + 2.4) as i32 + 1;
        for k in -n..=n {
            let hk = hash(ci * 8 + k, cj, 331);
            let (sx, sz) = (x + (hk % 5) as f32 * 0.12 - 0.3, cz + off + k as f32 * 1.0);
            g.p.solid.ball(v3(sx, y - 0.02, sz), v3(0.42, 0.14, 0.36), 6, 3, pal_uv([0x77736a, 0x6a665c, 0x85817a][(hk >> 4) as usize % 3]));
        }
    }
    for (dx, side, h) in beck_trees(ci, cj) {
        let x = cx + dx;
        let (off, wide) = beck_course(x);
        let z = cz + off + side * (9.0 * wide + 2.5);
        if (z - cz).abs() < 30.0 && x > xw + 1.0 && x < xe - 1.0 {
            g.tree_kind(x, z, h, 1);
        }
    }
}

/// A coble: the flat-sterned, high-bowed open boat of this coast, about 8 m long, built in the
/// frame `m` (bow towards +z, keel on y = 0).
fn coble(g: &mut Gen, m: &Matrix4<f32>, sheer: u32, hull: u32) {
    // stations from the stern to the stem: (z, half beam, depth of the sheer above the keel, keel rise)
    let st: [(f32, f32, f32, f32); 7] = [(-3.6, 0.82, 0.86, 0.3), (-2.6, 1.02, 0.84, 0.12), (-1.0, 1.12, 0.86, 0.0), (0.8, 1.05, 0.95, 0.0), (2.2, 0.8, 1.12, 0.0), (3.2, 0.42, 1.32, 0.08), (3.9, 0.04, 1.5, 0.35)];
    let pt = |x: f32, y: f32, z: f32| m.transform_point(&nalgebra::Point3::new(x, y, z)).coords;
    let rings: Vec<Vec<V3>> = st
        .iter()
        .map(|&(z, b, d, k)| {
            // port sheer, turn of the bilge, keel, and up the other side; then back across the
            // inside a plank's thickness in, so the boat is open
            vec![pt(-b, d, z), pt(-b * 0.92, k + (d - k) * 0.45, z), pt(-b * 0.5, k + 0.06, z), pt(0.0, k, z), pt(b * 0.5, k + 0.06, z), pt(b * 0.92, k + (d - k) * 0.45, z), pt(b, d, z), pt(b * 0.86, d - 0.04, z), pt(b * 0.45, k + 0.3, z), pt(-b * 0.45, k + 0.3, z), pt(-b * 0.86, d - 0.04, z)]
        })
        .collect();
    let (cs, ch, ci, cb) = (pal_uv(sheer), pal_uv(hull), pal_uv(0x6a5a44), pal_uv(0x3a2a22));
    g.p.solid.loft(&rings, true, |_, strip| Some(match strip { 0 | 5 => cs, 1 | 4 => ch, 2 | 3 => cb, _ => ci }), (Some(ch), None));
    // thwarts, and the registration on the bow as two pale blocks
    for z in [-2.2f32, -0.4, 1.4] {
        g.p.col(0x8a7a62).cuboid_m(&(m * tr(0.0, 0.72, z)), v3(1.9, 0.05, 0.26), (1.0, 1.0, 1.0));
    }
    g.p.col(0x1c1c1e).cuboid_m(&(m * tr(0.0, 0.5, -3.62)), v3(1.5, 0.7, 0.05), (1.0, 1.0, 1.0));
}

/// A coble standing on the ground at a world point, heeled a little, with something solid to
/// walk round.
fn beached(g: &mut Gen, x: f32, z: f32, yaw: f32, heel: f32, sheer: u32, hull: u32) {
    let y = ground_y(x, z) - g.lift;
    let m = tr(x, y + 0.05, z) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous() * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), heel).to_homogeneous();
    coble(g, &m, sheer, hull);
    let (s, c) = (yaw.sin().abs(), yaw.cos().abs());
    let (hx, hz) = (1.1 * c + 3.6 * s, 1.1 * s + 3.6 * c);
    g.c.colliders.push(Collider { min_x: x - hx, max_x: x + hx, min_z: z - hz, max_z: z + hz, h: y + g.lift + 1.2, los: false });
}

const SHEERS: [u32; 5] = [0x2f5fa8, 0xb8322a, 0xf2efe2, 0x2a6a44, 0xd8b83a];
const HULLS: [u32; 5] = [0xf2efe2, 0xf2efe2, 0x2f5fa8, 0xf2efe2, 0x1c2a44];

/// A stack of lobster pots.
fn pots(g: &mut Gen, x: f32, z: f32, n: usize) {
    on_ground(g, x, z, |g| {
        for k in 0..n {
            let (px, pz, py) = (x + (k % 3) as f32 * 0.7, z + ((k / 3) % 2) as f32 * 0.55, (k / 6) as f32 * 0.42);
            g.p.col(0x4a4034).cuboid(v3(px, py + 0.22, pz), v3(0.62, 0.4, 0.46));
            g.p.col(0xd8762a).cuboid(v3(px, py + 0.44, pz), v3(0.3, 0.03, 0.3));
        }
        g.c.colliders.push(Collider { min_x: x - 0.35, max_x: x + 1.75, min_z: z - 0.3, max_z: z + 0.85, h: 0.9, los: false });
    });
}

/// The Coble Landing: the block of the Front the beck runs through, in a stone-walled channel
/// between Coast Road and the promenade, with a cobbled hard on its north side where the boats
/// are hauled out, tarred net sheds, a winch and pots, and the smoke house on the south side.
pub(super) fn landing(g: &mut Gen, ci: i32, cj: i32) {
    let (cx, cz) = block_center(ci, cj);
    let r = sides(ci, cj).map(|c| if c.drivable() { c.half() } else { 0.0 });
    let (xw, zn, xe, zs) = (cx - 40.0 + r[0], cz - 40.0 + r[1], cx + 40.0 - r[2], cz + 40.0 - r[3]);
    // the channel between its walls, and the hards either side
    banks(g, T_STONE, xw, cz - 6.5, xe, cz + 6.5, 4.0, 0.8);
    g.top(&WORLD, T_COBBLE, xw, zn, xe, cz - 6.5, 0.0);
    g.top(&WORLD, T_COBBLE, xw, cz + 6.5, xe, zs, 0.0);
    water(g, cz, xw, xe);
    let f = F::new(cx, cz, 0);
    for s in [-1.0f32, 1.0] {
        // quay walls with a coping, and iron rings; a gap on the north side for the slip
        let z = s * 5.6;
        let runs: &[(f32, f32)] = if s < 0.0 { &[(-28.0, -6.0), (4.0, 25.0)] } else { &[(-28.0, 25.0)] };
        for &(a, b) in runs {
            g.gwall(&f, T_STONE, (a, z - 0.3), (b, z - 0.3), -3.0, 0.75);
            g.gwall(&f, T_STONE, (b, z + 0.3), (a, z + 0.3), -3.0, 0.75);
            let mut x = a;
            while x < b - 0.1 {
                let xb = (x + 8.0).min(b);
                let y = g.gy(&f, (x + xb) / 2.0, z + s * 2.0) - g.lift;
                g.cbox(&f, 0x77736a, x, z - 0.4, xb, z + 0.4, y + 0.72, y + 0.86);
                x = xb;
            }
            g.gcoll(&f, a, z - 0.35, b, z + 0.35, 0.9, false);
        }
    }
    for (s, line) in [(-1.0f32, ci), (1.0, ci + 1)] {
        if let Some(w) = beck_closed(line, cj) {
            bridge_face(g, cz, cx + s * w, s, 9.0, 1.1);
        }
    }
    // cobles hauled out on the hard, bows to the road
    for (k, (x, z, yaw, heel)) in [(-17.0f32, -15.0f32, -1.45f32, 0.16f32), (-6.0, -22.0, -1.7, -0.14), (7.0, -14.5, -1.3, 0.12), (19.0, -23.0, -1.62, 0.15)].into_iter().enumerate() {
        beached(g, cx + x, cz + z, yaw, heel, SHEERS[k % 5], HULLS[k % 5]);
    }
    // one afloat in the channel
    let (bx, bz) = (cx + 12.0, cz + 1.2);
    let wy = ground_y(bx, cz) + 0.5 - 0.35;
    coble(g, &(tr(bx, wy, bz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), -PI / 2.0).to_homogeneous()), SHEERS[4], HULLS[4]);
    // the winch at the head of the slip, and pots
    on_ground(g, cx - 1.0, cz - 9.5, |g| {
        g.p.col(0x3a3d40).cuboid(v3(cx - 1.0, 0.45, cz - 9.5), v3(1.3, 0.9, 0.9));
        g.p.col(0x6a3a2a).prism(&(tr(cx - 1.65, 0.75, cz - 9.5) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), -PI / 2.0).to_homogeneous()), 0.32, 0.32, 1.3, 10, true);
        g.c.colliders.push(Collider { min_x: cx - 1.7, max_x: cx - 0.3, min_z: cz - 10.0, max_z: cz - 9.0, h: 1.0, los: false });
    });
    pots(g, cx - 26.0, cz - 26.0, 9);
    pots(g, cx + 26.0, cz - 9.5, 6);
    pots(g, cx - 12.0, cz + 9.0, 7);
    // tarred net sheds along the north edge, gable to the hard
    for k in 0..5 {
        let x = -29.0 + k as f32 * 6.2;
        let s = F::new(cx + x, cz - 30.0 + r[1].max(8.0) - 8.0, 1);
        let s = F::new(s.ox + 5.0, s.oz + 6.0, 1);
        let base = g.level(&s, 0.0, 0.0, 5.0, 6.0);
        g.lifted(base, |g| {
            let tar = [0x1c1c1e, 0x26221e, 0x1c1c1e, 0x2a2622, 0x1e2226][k];
            g.cbox(&s, tar, 0.0, 0.0, 5.0, 6.0, 0.0, 3.0);
            g.cbox(&s, [0x2a6a44, 0xb8322a, 0x2f5fa8, 0xd8b83a, 0xe8e6de][k], 1.6, -0.04, 3.4, 0.0, 0.0, 2.2);
            g.gable_roof(&s, T_PANTILE, T_FENCE, 0.0, 0.0, 5.0, 6.0, 3.0, 1.5, 0.25);
            g.coll(&s, 0.0, 0.0, 5.0, 6.0, 4.5, true);
        });
    }
    // the smoke house and an ice store south of the channel, and a yard of fish boxes
    let s = F::new(cx - 26.0, cz + 14.0, 0);
    let base = g.level(&s, 0.0, 0.0, 18.0, 9.0);
    g.lifted(base, |g| {
        g.boxw(&s, T_BRICK, 0.0, 0.0, 18.0, 9.0, 0.0, 4.2);
        g.gable_roof(&s, T_PANTILE, T_BRICK, 0.0, 0.0, 18.0, 9.0, 4.2, 2.6, 0.3);
        g.cbox(&s, 0x26221e, 7.5, -0.05, 10.5, 0.0, 0.0, 2.8);
        for x in [3.0f32, 9.0, 15.0] {
            // the smoke louvres on the ridge
            g.cbox(&s, 0x3a3632, x - 0.9, 3.9, x + 0.9, 5.1, 6.6, 7.5);
        }
        g.sign(&s, "Skelby Kipper Co.", 9.0, 3.25, -0.06, 0.085, 0xf2efe2);
        g.coll(&s, 0.0, 0.0, 18.0, 9.0, 6.8, true);
    });
    let s = F::new(cx + 6.0, cz + 16.0, 0);
    let base = g.level(&s, 0.0, 0.0, 12.0, 8.0);
    g.lifted(base, |g| {
        g.boxw(&s, T_CORRUG, 0.0, 0.0, 12.0, 8.0, 0.0, 3.4);
        g.lean_roof(&s, T_CORRUG, -0.2, -0.2, 12.2, 8.2, 3.9, 3.4);
        g.cbox(&s, 0x2f5fa8, 4.0, -0.05, 8.0, 0.0, 0.0, 3.0);
        g.coll(&s, 0.0, 0.0, 12.0, 8.0, 3.9, true);
    });
    for k in 0..10 {
        let (x, z) = (cx + 21.0 + (k % 2) as f32 * 0.9, cz + 10.0 + (k / 2) as f32 * 0.7);
        on_ground(g, x, z, |g| g.p.col([0x2f5fa8, 0xd8762a, 0xe8e6de][k % 3]).cuboid(v3(x, 0.14 + (k % 3) as f32 * 0.02, z), v3(0.8, 0.26, 0.5)));
    }
    g.name_board(&F::new(cx, cz, 2), "Coble Landing", -20.0, -30.5 + r[0], 0x1f2f5a, 0xf2efe2);
    g.c.pickups.push((cx + 20.0, cz - 12.0));
}

/// Does the beck come out across the sands in this cell of the beach?
pub fn outfall_at(cj: i32) -> bool {
    plan().landmark(4, cj).map_or(false, |l| l.kind == Kind::Harbour)
}

/// The beck's outfall: an arch in the sea wall, the water spreading over the sands to the sea,
/// a cobbled slip down from the promenade, and the working cobles drawn up above the tide.
pub(super) fn outfall(g: &mut Gen, cz: f32) {
    // the arch in the sea wall
    g.p.col(0x101214).cuboid(v3(BEACH0 + 0.03, -0.1, cz), v3(0.1, 0.5, 5.6));
    g.p.col(0x77736a).cuboid(v3(BEACH0 + 0.05, 0.2, cz), v3(0.16, 0.14, 6.4));
    // the run across the sands: shallow water in a braided fan
    let (wu, wv) = tile_m(T_WATER);
    let fan = |x: f32| 2.6 + (x - BEACH0) * 0.085 + 1.2 * (x / 7.0).sin().abs();
    let mid = |x: f32| cz + 2.5 * ((x - BEACH0) / 17.0).sin();
    let mut x = BEACH0;
    while x < 262.0 {
        let xb = x + 3.0;
        let (ya, yb) = (ground_y(x, cz) + 0.035, ground_y(xb, cz) + 0.035);
        g.p.tex(T_WATER).quad([v3(x, ya, mid(x) + fan(x)), v3(xb, yb, mid(xb) + fan(xb)), v3(xb, yb, mid(xb) - fan(xb)), v3(x, ya, mid(x) - fan(x))], [(x / wu, (mid(x) + fan(x)) / wv), (xb / wu, (mid(xb) + fan(xb)) / wv), (xb / wu, (mid(xb) - fan(xb)) / wv), (x / wu, (mid(x) - fan(x)) / wv)]);
        x = xb;
    }
    // the slip, and its gap in the railings is the steps' gap north of it
    g.top(&WORLD, T_COBBLE, BEACH0, cz - 22.0, BEACH0 + 30.0, cz - 15.0, 0.04);
    for (k, (x, z, yaw, heel)) in [(206.0f32, -27.0f32, 1.5f32, 0.14f32), (216.0, -11.0, 1.75, -0.12), (228.0, -25.0, 1.38, 0.15), (210.0, 14.0, 1.66, 0.13), (224.0, 24.0, 1.45, -0.15), (238.0, 12.0, 1.6, 0.12)].into_iter().enumerate() {
        beached(g, x, cz + z, yaw, heel, SHEERS[(k + 2) % 5], HULLS[(k + 2) % 5]);
    }
    pots(g, 200.0, cz - 31.0, 8);
    pots(g, 203.0, cz + 18.0, 6);
    // marker posts either side of the run
    for s in [-1.0f32, 1.0] {
        for x in [214.0f32, 236.0, 256.0] {
            let z = mid(x) + s * (fan(x) + 1.6);
            g.p.col(0x3d3228).prism(&tr(x, ground_y(x, z) - 0.3, z), 0.16, 0.13, 2.4, 6, true);
        }
    }
}
