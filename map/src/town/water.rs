//! Skel Beck and where it meets the sea: the winding channel with its pools, bridges, stepping
//! stones and bankside trees (`world::beck_course` and `beck_depth` are its shape), the Coble
//! Landing where it runs walled through the Front, and its outfall across the sands with the
//! cobles drawn up beside it.
use super::*;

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
pub(super) fn beached(g: &mut Gen, x: f32, z: f32, yaw: f32, heel: f32, sheer: u32, hull: u32) {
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
pub(super) fn pots(g: &mut Gen, x: f32, z: f32, n: usize) {
    on_ground(g, x, z, |g| {
        for k in 0..n {
            let (px, pz, py) = (x + (k % 3) as f32 * 0.7, z + ((k / 3) % 2) as f32 * 0.55, (k / 6) as f32 * 0.42);
            g.p.col(0x4a4034).cuboid(v3(px, py + 0.22, pz), v3(0.62, 0.4, 0.46));
            g.p.col(0xd8762a).cuboid(v3(px, py + 0.44, pz), v3(0.3, 0.03, 0.3));
        }
        g.c.colliders.push(Collider { min_x: x - 0.35, max_x: x + 1.75, min_z: z - 0.3, max_z: z + 0.85, h: 0.9, los: false });
    });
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
        g.p.water(crate::gfx::WaterKind::Beck).quad(
            [v3(x, ya, mid(x) + fan(x)), v3(xb, yb, mid(xb) + fan(xb)), v3(xb, yb, mid(xb) - fan(xb)), v3(x, ya, mid(x) - fan(x))],
            [(x / wu, (mid(x) + fan(x)) / wv), (xb / wu, (mid(xb) + fan(xb)) / wv), (xb / wu, (mid(xb) - fan(xb)) / wv), (x / wu, (mid(x) - fan(x)) / wv)]
        );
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
