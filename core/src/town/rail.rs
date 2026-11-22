//! The branch line: plain track through a country block (`rail`), the level crossing where a
//! road crosses it at a block's edge, and the terminus (`station`): a platform, a small brick
//! station house, the running-in board, buffer stops and a two-car diesel unit standing in.
//! The track runs north to south through the middle of its blocks, off the end of the viaduct.
use super::*;

pub const TRACK_HALF: f32 = 1.7;
/// Half the standard gauge.
const GAUGE: f32 = 0.72;

fn is_rail(ci: i32, cj: i32) -> bool {
    plan().landmark(ci, cj).map_or(false, |l| matches!(l.kind, Kind::Rail | Kind::Station | Kind::Viaduct))
}

/// Does the track run on over this edge of the cell (north: `-1`, south: `1`)?
fn runs_on(ci: i32, cj: i32, d: i32) -> bool {
    is_rail(ci, cj + d)
}

/// Rails and sleepers from `z0` to `z1` along x = `cx`, lying `y` above the ground, or level
/// at absolute height `deck` if given (the viaduct).
pub(super) fn rails(g: &mut Gen, cx: f32, z0: f32, z1: f32, y: f32, deck: Option<f32>) {
    let l = g.lift;
    let h = |x: f32, z: f32, up: f32| deck.unwrap_or_else(|| ground_y(x, z) + y) + up - l;
    let mut z = z0;
    while z < z1 - 1e-3 {
        let zb = (z + 4.0).min(z1);
        for s in [-1.0f32, 1.0] {
            let x = cx + s * GAUGE;
            // the head of the rail, bright, and its dark web
            g.p.col(0x8a8e92).quad([v3(x - 0.035, h(x, zb, 0.16), zb), v3(x + 0.035, h(x, zb, 0.16), zb), v3(x + 0.035, h(x, z, 0.16), z), v3(x - 0.035, h(x, z, 0.16), z)], [(0.0, 0.0); 4]);
            for (xa, xb) in [(x - 0.035, x - 0.035), (x + 0.035, x + 0.035)] {
                g.p.col(0x4a3a30).quad2([v3(xa, h(x, z, 0.0), z), v3(xb, h(x, zb, 0.0), zb), v3(xb, h(x, zb, 0.16), zb), v3(xa, h(x, z, 0.16), z)], [(0.0, 0.0); 4]);
            }
        }
        z = zb;
    }
    let mut z = z0 + 0.35;
    while z < z1 {
        g.p.col(0x4a4034).quad([v3(cx - 1.25, h(cx, z + 0.13, 0.03), z + 0.13), v3(cx + 1.25, h(cx, z + 0.13, 0.03), z + 0.13), v3(cx + 1.25, h(cx, z - 0.13, 0.03), z - 0.13), v3(cx - 1.25, h(cx, z - 0.13, 0.03), z - 0.13)], [(0.0, 0.0); 4]);
        z += 0.7;
    }
}

/// The ballast bed from `z0` to `z1`: a low bank of grey stone under the track.
fn ballast(g: &mut Gen, cx: f32, z0: f32, z1: f32) {
    let l = g.lift;
    let mut z = z0;
    while z < z1 - 1e-3 {
        let zb = (z + 4.0).min(z1);
        let h = |x: f32, z: f32, up: f32| ground_y(x, z) + up - l;
        let (a, b) = (TRACK_HALF, TRACK_HALF + 0.9);
        g.p.col(0x6a665e).quad([v3(cx - a, h(cx, zb, 0.3), zb), v3(cx + a, h(cx, zb, 0.3), zb), v3(cx + a, h(cx, z, 0.3), z), v3(cx - a, h(cx, z, 0.3), z)], [(0.0, 0.0); 4]);
        for s in [-1.0f32, 1.0] {
            g.p.col(0x5c5850).quad2([v3(cx + s * b, h(cx + s * b, z, -0.1), z), v3(cx + s * b, h(cx + s * b, zb, -0.1), zb), v3(cx + s * a, h(cx, zb, 0.3), zb), v3(cx + s * a, h(cx, z, 0.3), z)], [(0.0, 0.0); 4]);
        }
        z = zb;
    }
}

/// Half a level crossing, on this cell's side of the road along its north (`d` = -1) or south
/// edge: the rails let into the road, a pair of lifted barriers with their lamps, and the
/// cattle-grid of timbers either side.
fn crossing(g: &mut Gen, cx: f32, cz: f32, d: f32, half: f32) {
    let zr = cz + d * 40.0;
    let (za, zb) = (zr.min(zr - d * half), zr.max(zr - d * half));
    rails(g, cx, za, zb, -0.12, None);
    g.flat(0xd8b83a, cx - 4.4, (za + zb) / 2.0, 0.06, half / 2.0, 0.035);
    g.flat(0xd8b83a, cx + 4.4, (za + zb) / 2.0, 0.06, half / 2.0, 0.035);
    // the barrier on this side of the road, on the left of the traffic coming towards the line
    let (bx, bz) = (cx - d * 5.2, zr - d * (half + 1.0));
    on_ground(g, bx, bz, |g| {
        g.p.col(0x3a3d40).cuboid(v3(bx, 0.55, bz), v3(0.5, 1.1, 0.5));
        // the arm, lifted
        let m = tr(bx, 1.0, bz) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), d * 0.22).to_homogeneous();
        for k in 0..6 {
            g.p.col(if k % 2 == 0 { 0xc8281e } else { 0xf2f0e6 }).cuboid_m(&(m * tr(0.0, 0.5 + k as f32 * 0.9, 0.0)), v3(0.09, 0.9, 0.12), (1.0, 1.0, 1.0));
        }
        // warning lights on a post, and the cross
        let (px, pz) = (bx - d * 1.1, bz);
        g.p.col(0xf2f0e6).prism(&tr(px, 0.0, pz), 0.06, 0.06, 3.2, 6, false);
        g.p.col(0x1c1c1e).cuboid(v3(px, 2.5, pz), v3(0.9, 0.5, 0.1));
        for s in [-0.25f32, 0.25] {
            g.p.glow(0xb8322a).cuboid(v3(px + s, 2.5, pz - d * 0.06), v3(0.22, 0.22, 0.04));
        }
        g.p.glow(0xd8a23a).cuboid(v3(px, 2.05, pz - d * 0.06), v3(0.22, 0.22, 0.04));
        g.c.colliders.push(Collider { min_x: bx - 0.3, max_x: bx + 0.3, min_z: bz - 0.3, max_z: bz + 0.3, h: 1.2, los: false });
    });
}

/// The track through a block, with its fences, and a crossing or the end of the line at each
/// end as the plan has it. Returns the stretch of z the plain track covers.
fn line(g: &mut Gen, ci: i32, cj: i32, north_end: f32, south_end: f32) {
    let (cx, cz) = block_center(ci, cj);
    let r = sides(ci, cj);
    let (z0, z1) = (cz + north_end, cz + south_end);
    ballast(g, cx, z0, z1);
    rails(g, cx, z0, z1, 0.3, None);
    // where the line crosses a road at the block's edge
    for (d, class, on) in [(-1.0f32, r[1], runs_on(ci, cj, -1)), (1.0, r[3], runs_on(ci, cj, 1))] {
        if on && class.drivable() {
            crossing(g, cx, cz, d, class.half());
        }
    }
    // post-and-rail fences either side
    for s in [-1.0f32, 1.0] {
        let x = cx + s * 6.0;
        let (a, b) = (cz - 40.0 + if r[1].drivable() { r[1].half() + 1.0 } else { 0.0 }, cz + 40.0 - if r[3].drivable() { r[3].half() + 1.0 } else { 0.0 });
        g.bound_line(2, &[(x, a), (x, b)], true);
    }
}

pub(super) fn track_cell(g: &mut Gen, ci: i32, cj: i32) {
    let r = sides(ci, cj);
    let end = |k: usize| 40.0 - if r[k].drivable() { r[k].half() } else { 0.0 };
    line(g, ci, cj, -end(1), end(3));
}

/// The diesel unit: two cars in the frame `f` (x across, z along), standing on the rails.
fn unit(g: &mut Gen, f: &F, z0: f32, top: f32) {
    for car in 0..2 {
        let (a, b) = (z0 + car as f32 * 16.4, z0 + car as f32 * 16.4 + 16.0);
        g.cbox(f, 0x1c1c1e, -1.1, a + 1.2, 1.1, b - 1.2, top + 0.2, top + 0.95);
        g.cbox(f, 0x2a4a7a, -1.38, a, 1.38, b, top + 0.95, top + 1.9);
        g.cbox(f, 0xd9d4c2, -1.38, a, 1.38, b, top + 1.9, top + 2.15);
        g.cbox(f, 0x2a4a7a, -1.38, a, 1.38, b, top + 2.15, top + 3.35);
        g.cbox(f, 0x8a8f94, -1.25, a + 0.1, 1.25, b - 0.1, top + 3.35, top + 3.62);
        // windows down both sides, and the doors
        for k in 0..7 {
            let z = a + 1.6 + k as f32 * 2.0;
            for s in [-1.0f32, 1.0] {
                g.glass(f, 0x1f2a33, s * 1.385 - 0.012, z, s * 1.385 + 0.012, z + 1.5, top + 2.2, top + 3.05);
            }
        }
        for dz in [a + 0.5, b - 1.5] {
            for s in [-1.0f32, 1.0] {
                g.cbox(f, 0xd9d4c2, s * 1.39 - 0.012, dz, s * 1.39 + 0.012, dz + 1.0, top + 1.0, top + 3.1);
            }
        }
        // the cab end: yellow, with a windscreen
        let (e, s) = if car == 0 { (a, -1.0) } else { (b, 1.0) };
        g.cbox(f, 0xe8c21e, -1.36, e - 0.03, 1.36, e + 0.03, top + 0.95, top + 2.2);
        g.glass(f, 0x1f2a33, -1.15, e + s * 0.04 - 0.012, 1.15, e + s * 0.04 + 0.012, top + 2.25, top + 3.1);
        for x in [-0.9f32, 0.9] {
            g.p.lamp(0xfff2d0).cuboid(f.v(x, top + 1.25, e + s * 0.05), v3(0.22, 0.16, 0.06));
        }
    }
    g.coll(f, -1.4, z0, 1.4, z0 + 32.4, top + 3.6, true);
}

/// The terminus. The station house and its yard are on the east side, towards the town; the
/// line comes in from the north and ends at the buffers.
pub(super) fn station(g: &mut Gen, ci: i32, cj: i32, name: &str) {
    let (cx, cz) = block_center(ci, cj);
    let r = sides(ci, cj);
    let end = 40.0 - if r[1].drivable() { r[1].half() } else { 0.0 };
    line(g, ci, cj, -end, 27.0);
    let f = F::new(cx, cz, 0);
    let base = g.level(&f, -3.0, -30.0, 12.0, 30.0);
    g.lifted(base, |g| {
        // buffer stops
        g.cbox(&f, 0xb8322a, -1.3, 27.0, 1.3, 27.4, 0.9, 1.25);
        for s in [-0.9f32, 0.9] {
            g.cbox(&f, 0x3a3d40, s - 0.08, 27.0, s + 0.08, 29.2, 0.0, 1.2);
        }
        g.coll(&f, -1.4, 26.9, 1.4, 29.3, 1.3, false);
        // the platform: a brick face, flags on top, a white edge
        g.boxw(&f, T_BRICK, 1.85, -26.0, 6.4, 26.0, -1.5, 1.15);
        g.slab(&f, T_PAVE, 1.85, -26.0, 6.4, 26.0, 1.15);
        g.cbox(&f, 0xe9e7df, 1.85, -26.0, 2.15, 26.0, 1.15, 1.165);
        // the ramp down to the yard at each end
        for (a, b) in [(-30.0f32, -26.0f32), (26.0, 30.0)] {
            let (hi, lo) = if a < 0.0 { (b, a) } else { (a, b) };
            g.p.tex(T_PAVE).quad2([f.v(1.85, 1.15, hi), f.v(6.4, 1.15, hi), f.v(6.4, 0.0, lo), f.v(1.85, 0.0, lo)], [(0.0, 0.0), (1.5, 0.0), (1.5, 1.4), (0.0, 1.4)]);
        }
        // the station house: brick, slate, a canopy over the platform
        g.boxw(&f, T_BRICK, 6.4, -9.0, 13.4, 9.0, 0.0, 4.9);
        g.gable_roof(&F::new(cx + 6.4, cz + 9.0, 2), T_SLATE, T_BRICK, 0.0, 0.0, 18.0, 7.0, 4.9, 2.3, 0.3);
        g.chimney(&f, 9.9, -6.0, 6.0, 8.6, T_BRICK);
        g.chimney(&f, 9.9, 6.0, 6.0, 8.6, T_BRICK);
        g.cbox(&f, 0x2a4a34, 2.2, -10.5, 6.5, 10.5, 4.0, 4.14);
        for z in [-10.0f32, -3.4, 3.4, 10.0] {
            g.cbox(&f, 0x2a4a34, 2.5, z - 0.06, 2.62, z + 0.06, 1.15, 4.0);
        }
        for k in 0..14 {
            // the valance
            g.cbox(&f, if k % 2 == 0 { 0xe9e7df } else { 0x2a4a34 }, 2.2, -10.5 + k as f32 * 1.5, 2.24, -9.0 + k as f32 * 1.5, 3.7, 4.0);
        }
        // doors and windows on both long sides (painted panels and glass)
        for (x, s) in [(6.38f32, -1.0f32), (13.42, 1.0)] {
            for z in [-6.5f32, -2.2, 6.5] {
                g.glass(&f, 0x1f2a33, x - 0.01, z - 0.7, x + 0.01, z + 0.7, 2.3, 3.9);
                g.cbox(&f, 0xe9e7df, x - 0.02 * s.abs(), z - 0.8, x + 0.02, z + 0.8, 2.2, 2.3);
            }
            g.cbox(&f, 0x2a4a34, x - 0.03, 1.2, x + 0.03, 2.6, if s < 0.0 { 1.15 } else { 0.0 }, 3.4);
        }
        g.coll(&f, 1.85, -26.0, 6.4, 26.0, 1.15, false);
        g.coll(&f, 6.4, -9.0, 13.4, 9.0, 7.0, true);
        // running-in boards on the platform, and a row of lamps
        for z in [-20.0f32, 20.0] {
            let b = F::new(cx + 5.9, cz + z, 2);
            for s in [-1.3f32, 1.3] {
                g.cbox(&b, 0xe9e7df, s - 0.05, -0.05, s + 0.05, 0.05, 1.15, 3.3);
            }
            g.cbox(&b, 0x2a4a34, -1.6, -0.04, 1.6, 0.04, 2.3, 3.2);
            g.sign(&b, &name.to_uppercase().replace(" STATION", ""), 0.0, 2.55, -0.05, 0.06, 0xf2efe2);
        }
        for z in [-14.0f32, 14.0] {
            g.p.col(0x2a4a34).prism(&tr(cx + 5.6, 1.15, cz + z), 0.06, 0.05, 3.2, 6, false);
            g.p.lamp(0xffe2a8).cuboid(v3(cx + 5.6, 4.45, cz + z), v3(0.3, 0.22, 0.3));
        }
        // the name over the door on the yard side
        let y = F::new(cx + 13.44, cz, 3);
        g.cbox(&y, 0x2a4a34, -3.2, -0.02, 3.2, 0.03, 3.5, 4.2);
        g.sign(&y, name, 0.0, 3.68, -0.03, 0.05, 0xf2efe2);
        unit(g, &f, -24.0, 0.45);
    });
    // the station yard: tarmac out to the east road, cars left for the day, a fence round
    g.top(&f, T_TARMAC, 13.4, -30.0, 40.0 - if r[2].drivable() { r[2].half() } else { 0.0 }, 22.0, 0.05);
    for k in 0..5 {
        let (x, z) = f.p(20.0 + k as f32 * 3.4, 17.0);
        if hash(ci, cj, 500 + k) % 3 != 0 {
            g.c.parked.push((x, z, 0.0));
        }
        g.flat(0xdcdcd4, x + 1.7, z, 0.05, 2.4, 0.07);
    }
    g.bound_line(0, &[(cx + 13.4, cz + 22.5), (cx + 31.0, cz + 22.5)], true);
    g.prop(PropKind::Bench, cx + 5.4, cz - 15.0, -PI / 2.0, 0x2a4a34);
    g.prop(PropKind::Bench, cx + 5.4, cz + 13.0, -PI / 2.0, 0x2a4a34);
    g.prop(PropKind::Bin, cx + 14.2, cz - 10.5, 0.0, 0x33363a);
}
