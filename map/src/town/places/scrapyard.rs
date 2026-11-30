//! Hartwell's scrapyard: the shells stacked in rows behind its fence, on a site that faces its
//! road at any angle.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "scrapyard",
    sign: Some((5, None)),
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    scrapyard(g, &at.f);
}

/// A scrapped car's shell for the scrapyard's stacks: a car model without its wheels, coarsened,
/// in the model's frame (+x ahead, y up from the ground its wheels stood on).
pub(super) struct Shell {
    /// the car atlas `body` is drawn with
    pub(super) tex: usize,
    /// what is not paint (`body`, `door_*`): trim, bumpers, the inside
    pub(super) body: crate::meshgen::Geo,
    /// the painted panels (`body_paint`, `door_*_paint`): drawn in a faded colour of the yard's
    pub(super) paint: crate::meshgen::Geo,
}

/// The shells of a few cars (sedan, hatch, mini, sports, jeep) for stacking in the scrapyard:
/// the whole car but its wheels and glass, so each has its roof, sills and doors to rest on and be
/// rested on.
pub(super) fn shells() -> &'static Vec<Shell> {
    static S: std::sync::OnceLock<Vec<Shell>> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        [0usize, 5, 6, 1, 7]
            .iter()
            .filter_map(|i| {
                let ms = crate::meshgen::car_models(*i);
                ms.iter().find(|m| m.name == "body")?;
                // one `place` for all the parts, so the coarse panels stay joined to the trim
                let mut place = std::collections::HashMap::new();
                let (mut body, mut paint) = (
                    crate::meshgen::Geo::default(),
                    crate::meshgen::Geo::default(),
                );
                for m in ms.iter().filter(|m| {
                    m.name == "body" || m.name == "body_paint" || m.name.starts_with("door_")
                }) {
                    let to = if m.name.ends_with("_paint") {
                        &mut paint
                    } else {
                        &mut body
                    };
                    // no glass left in a scrapped car
                    let mut part = crate::meshgen::Geo::default();
                    part.append(
                        &crate::meshgen::split_glass(&m.geo, m.pivot).0,
                        &tr(m.pivot.x, m.pivot.y, m.pivot.z),
                    );
                    to.append(
                        &crate::meshgen::coarse(&part, 0.2, 1.0 / 10.0, &mut place),
                        &Matrix4::identity(),
                    );
                }
                Some(Shell {
                    tex: crate::meshgen::car_tex(*i),
                    body,
                    paint,
                })
            })
            .collect()
    })
}

/// One shell where the scrapyard puts it: `m` takes the shell's model frame to the world.
pub(super) struct Stacked {
    pub(super) shell: usize,
    pub(super) m: Matrix4<f32>,
    /// the faded colour of its panels
    pub(super) paint: u32,
}

/// The faded and burnt colours of the panels of the yard's scrap.
const SCRAP_PAINT: [u32; 9] = [
    0x7a2e26, 0x3d5674, 0x6b6e58, 0xb3ad9c, 0x8a5a2e, 0x2b2724, 0x4b634a, 0x96874c, 0x34302c,
];

/// How the yard's concrete lies: the ground plus the depth of the slab (`scrapyard`'s `top`).
pub(super) fn scrap_floor(x: f32, z: f32) -> f32 {
    ground_y(x, z) + 0.115
}

/// The lowest and highest y of a shell's vertices under `m`: of the whole shell, and of its
/// painted panels (the roof the next car up rests on; the aerial in `body` pokes into that car).
pub(super) fn shell_bounds(s: &Shell, m: &Matrix4<f32>) -> (f32, f32) {
    let y = |v: &crate::meshgen::Vertex| m.transform_point(&nalgebra::Point3::from(v.position)).y;
    let bottom = s
        .body
        .v
        .iter()
        .chain(&s.paint.v)
        .map(y)
        .fold(f32::MAX, f32::min);
    let roof = s.paint.v.iter().map(y).fold(f32::MIN, f32::max);
    (bottom, roof)
}

/// How far a shell lies on the one under it (or into the yard's concrete): crushed a little, settled.
const SCRAP_SETTLE: f32 = 0.04;

/// The scrapyard's stacks of scrapped cars, two to four high down both sides and across the back:
/// the bottom shell on the concrete under it, each one above lying on the roof of the one below
/// (by the shells' own bounds), each turned and tipped a little, now and then one crushed flat.
/// Every draw is from where the stack stands (`hash_xz`), not from the order things are built in.
pub(super) fn scrap_stacks(c: &F) -> Vec<(f32, f32, bool, Vec<Stacked>)> {
    let sh = shells();
    if sh.is_empty() {
        return vec![];
    }
    let mut spots: Vec<(f32, f32, bool)> = vec![];
    for k in 0..5 {
        spots.push((-25.5, -20.0 + k as f32 * 9.5, false));
        spots.push((25.5, -8.0 + k as f32 * 7.2, false));
    }
    for k in 0..5 {
        spots.push((-14.0 + k as f32 * 6.2, 26.0, true));
    }
    let mut out = vec![];
    for (x, z, across) in spots {
        let (wx, wz) = c.p(x, z);
        let h = |salt: u32| crate::math::hash_xz(wx, wz, salt);
        let range = |salt: u32, a: f32, b: f32| a + (b - a) * h(salt);
        let n = 2 + ((h(1) * 3.0) as usize).min(2);
        // a shell lies along the fence it stands by: down the sides along the frame's z, across
        // the back along its x (the model's +x is its length)
        let along = c.yaw() + if across { 0.0 } else { PI / 2.0 };
        let mut cars: Vec<Stacked> = vec![];
        let mut roof = 0.0f32;
        for layer in 0..n {
            let s = 10 + layer as u32 * 16;
            let shell = ((h(s) * sh.len() as f32) as usize).min(sh.len() - 1);
            let yaw = along + if h(s + 1) < 0.5 { PI } else { 0.0 } + range(s + 2, -0.08, 0.08);
            // the odd one crushed flat, the rest squashed under the weight
            let squash = if h(s + 3) < 0.18 {
                range(s + 4, 0.4, 0.5)
            } else {
                range(s + 4, 0.64, 0.8)
            };
            let (ox, oz) = (range(s + 5, -0.18, 0.18), range(s + 6, -0.18, 0.18));
            let (px, pz) = (wx + ox, wz + oz);
            let rot = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw);
            let mut pitch = range(s + 7, -0.025, 0.025);
            let mut roll = range(s + 8, -0.025, 0.025);
            if layer == 0 {
                // the bottom one follows the concrete's fall under it
                let (a, l) = (rot * Vector3::x(), rot * Vector3::z());
                let (ax, az, lx, lz) = (a.x, a.z, l.x, l.z);
                let f = |a: f32, l: f32| scrap_floor(px + ax * a + lx * l, pz + az * a + lz * l);
                pitch += ((f(1.8, 0.0) - f(-1.8, 0.0)) / 3.6).atan();
                roll += ((f(0.0, -0.75) - f(0.0, 0.75)) / 1.5).atan();
            }
            let tilt = UnitQuaternion::from_euler_angles(roll, 0.0, pitch);
            let shape = (rot * tilt).to_homogeneous()
                * Matrix4::new_nonuniform_scaling(&v3(1.0, squash, 1.0));
            let at = |y: f32| tr(px, y, pz) * shape;
            let base = if layer == 0 {
                // down on the concrete under its lowest points
                let m = at(0.0);
                let ys: Vec<V3> = sh[shell]
                    .body
                    .v
                    .iter()
                    .chain(&sh[shell].paint.v)
                    .map(|v| {
                        m.transform_point(&nalgebra::Point3::from(v.position))
                            .coords
                    })
                    .collect();
                let low = ys.iter().map(|p| p.y).fold(f32::MAX, f32::min);
                -ys.iter()
                    .filter(|p| p.y < low + 0.25)
                    .map(|p| p.y - scrap_floor(p.x, p.z))
                    .fold(f32::MAX, f32::min)
                    - SCRAP_SETTLE
            } else {
                roof - shell_bounds(&sh[shell], &at(0.0)).0 - SCRAP_SETTLE
            };
            let m = at(base);
            roof = shell_bounds(&sh[shell], &m).1;
            let paint = SCRAP_PAINT
                [((h(s + 9) * SCRAP_PAINT.len() as f32) as usize).min(SCRAP_PAINT.len() - 1)];
            cars.push(Stacked { shell, m, paint });
        }
        out.push((wx, wz, across, cars));
    }
    out
}

fn scrapyard(g: &mut Gen, c: &F) {
    g.top(c, T_CONCRETE, -31.0, -31.0, 31.0, 31.0, 0.115);
    // sheeted fence all round, the gateway on the front under the firm's name
    SiteKit::perimeter(g, 30.0, (-5.0, 5.0), |g, a, b| {
        g.fence_run(c, T_CORRUG_RUST, a, b, 2.7)
    });
    let (gx, gz) = c.p(0.0, -30.0);
    on_ground(g, gx, gz, |g| {
        for s in [-1.0f32, 1.0] {
            g.cbox(
                c,
                0x3a3d40,
                s * 5.0 - 0.15,
                -30.15,
                s * 5.0 + 0.15,
                -29.85,
                0.0,
                5.2,
            );
        }
        g.cbox(c, 0x1d2a3a, -5.2, -30.1, 5.2, -29.9, 4.0, 5.3);
        g.sign(c, "HARTWELL'S", 0.0, 4.62, -30.12, 0.085, 0xf2d23c);
        g.sign(c, "SCRAP METAL & SPARES", 0.0, 4.12, -30.12, 0.05, 0xf2efe2);
    });
    g.gcoll(c, -5.2, -30.2, -4.8, -29.8, 5.0, false);
    g.gcoll(c, 4.8, -30.2, 5.2, -29.8, 5.0, false);
    // the weighbridge inside the gate and the cabin beside it
    g.top(c, T_CORRUG, -2.0, -26.0, 2.0, -14.0, 0.14);
    g.gbox_lines(c, 0xd8b83a, -2.1, -26.1, 2.1, -13.9, 0.14, 0.16);
    let k = sub(c, 5.5, -27.0);
    let kb = g.level(&k, 0.0, 0.0, 7.0, 3.0);
    g.lifted(kb, |g| {
        g.cbox(&k, 0x6f7f76, 0.0, 0.0, 7.0, 3.0, 0.25, 2.9);
        g.cbox(&k, 0x4d5952, -0.1, -0.1, 7.1, 3.1, 2.9, 3.0);
        g.glass(&k, 0x2c3a44, -0.04, 0.6, 0.0, 2.4, 1.2, 2.2);
        g.cbox(&k, 0x33393a, 2.0, 3.0, 2.9, 3.05, 0.25, 2.3);
        for x in [0.4f32, 6.6] {
            g.cbox(&k, 0x55524c, x - 0.3, 0.2, x + 0.3, 2.8, 0.0, 0.25);
        }
        g.coll(&k, 0.0, 0.0, 7.0, 3.0, 3.0, true);
    });
    // stacks of scrapped cars two to four high down both sides and across the back, each on the
    // roof of the one below (`scrap_stacks`)
    let sh = shells();
    for (wx, wz, across, cars) in scrap_stacks(c) {
        let mut top = scrap_floor(wx, wz);
        for car in &cars {
            let s = &sh[car.shell];
            let m = tr(0.0, -g.lift, 0.0) * car.m;
            g.p.tex(s.tex).append(&s.body, &m);
            let (u, v) = pal_uv(car.paint);
            let mut paint = s.paint.clone();
            for p in &mut paint.v {
                p.tex_coord.x = u;
                p.tex_coord.y = v;
            }
            g.p.solid.append(&paint, &m);
            top = top.max(shell_bounds(s, &car.m).1);
        }
        // (a shell lies along the frame's z unless the stack is turned across)
        let (hx, hz) = if across { (2.3, 1.0) } else { (1.0, 2.3) };
        let (ax, az) = (c.p(1.0, 0.0).0 - c.ox, c.p(1.0, 0.0).1 - c.oz);
        g.c.obbs.push(Obb {
            cx: wx,
            cz: wz,
            ax,
            az,
            hx,
            hz,
            h: top,
            los: true,
        });
    }
    // heaps of light iron with white goods on them, and the crane that feeds them
    for (x, z, r) in [
        (-9.0f32, 8.0f32, 5.5f32),
        (9.0, 12.0, 4.5),
        (-12.0, -6.0, 3.6),
    ] {
        let (wx, wz) = c.p(x, z);
        on_ground(g, wx, wz, |g| {
            g.p.solid.ball(
                v3(wx, 0.0, wz),
                v3(r, r * 0.42, r * 0.9),
                9,
                5,
                pal_uv(0x6b4a32),
            );
            g.p.solid.ball(
                v3(wx + r * 0.3, r * 0.1, wz - r * 0.2),
                v3(r * 0.6, r * 0.4, r * 0.6),
                7,
                4,
                pal_uv(0x55504a),
            );
            for k in 0..4 {
                let (a, m) = (
                    k as f32 * 1.7 + r,
                    [
                        PropModel::Fridge,
                        PropModel::Washer,
                        PropModel::Cooker,
                        PropModel::Washer,
                    ][k],
                );
                let mat = tr(wx + a.cos() * r * 0.55, r * 0.22, wz + a.sin() * r * 0.5)
                    * UnitQuaternion::from_euler_angles(0.5 * a.sin(), a, 0.4 * a.cos())
                        .to_homogeneous();
                for part in crate::meshgen::prop_models(m) {
                    g.p.tex(crate::meshgen::prop_tex(m)).append(
                        &part.geo,
                        &(mat * tr(part.pivot.x, part.pivot.y, part.pivot.z)),
                    );
                }
            }
            g.c.colliders.push(Collider {
                min_x: wx - r * 0.75,
                max_x: wx + r * 0.75,
                min_z: wz - r * 0.7,
                max_z: wz + r * 0.7,
                h: r * 0.4,
                los: false,
            });
        });
    }
    let (kx, kz) = c.p(1.0, 2.0);
    on_ground(g, kx, kz, |g| {
        let yaw = c.heading() + 2.2;
        let m = tr(kx, 0.0, kz)
            * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        // tracked base, slewing cab, a two-piece jib and the grab
        for s in [-1.0f32, 1.0] {
            g.p.col(0x2a2a2c).cuboid_m(
                &(m * tr(s * 1.3, 0.45, 0.0)),
                v3(0.6, 0.9, 4.2),
                (1.0, 1.0, 1.0),
            );
        }
        g.p.col(0x3a3a3c)
            .cuboid_m(&(m * tr(0.0, 0.8, 0.0)), v3(2.2, 0.5, 2.6), (1.0, 1.0, 1.0));
        g.p.col(0xd8a81e).cuboid_m(
            &(m * tr(0.0, 1.95, -0.6)),
            v3(2.6, 1.8, 3.4),
            (1.0, 1.0, 1.0),
        );
        g.p.gloss(0x2c3a44).cuboid_m(
            &(m * tr(-0.75, 2.3, 1.12)),
            v3(1.0, 1.0, 0.06),
            (1.0, 1.0, 1.0),
        );
        g.p.col(0x33363a).cuboid_m(
            &(m * tr(0.0, 1.9, -2.5)),
            v3(2.4, 1.4, 0.6),
            (1.0, 1.0, 1.0),
        );
        let up = UnitQuaternion::from_axis_angle(&Vector3::x_axis(), -0.95).to_homogeneous();
        g.p.col(0xd8a81e).cuboid_m(
            &(m * tr(0.4, 2.4, 0.8) * up * tr(0.0, 0.0, 4.5)),
            v3(0.5, 0.6, 9.0),
            (1.0, 1.0, 1.0),
        );
        let tip = v3(0.4, 2.4 + 9.0 * 0.813, 0.8 + 9.0 * 0.582);
        let down = UnitQuaternion::from_axis_angle(&Vector3::x_axis(), 0.5).to_homogeneous();
        g.p.col(0xd8a81e).cuboid_m(
            &(m * tr(tip.x, tip.y, tip.z) * down * tr(0.0, 0.0, 3.0)),
            v3(0.4, 0.45, 6.0),
            (1.0, 1.0, 1.0),
        );
        let end = v3(tip.x, tip.y - 6.0 * 0.479, tip.z + 6.0 * 0.878);
        g.p.col(0x1c1c1e).cuboid_m(
            &(m * tr(end.x, end.y - 1.2, end.z)),
            v3(0.08, 2.4, 0.08),
            (1.0, 1.0, 1.0),
        );
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU;
            g.p.col(0x2f2f31).cuboid_m(
                &(m * tr(end.x + a.cos() * 0.5, end.y - 2.9, end.z + a.sin() * 0.5)
                    * UnitQuaternion::from_euler_angles(a.sin() * 0.5, 0.0, -a.cos() * 0.5)
                        .to_homogeneous()),
                v3(0.16, 1.2, 0.16),
                (1.0, 1.0, 1.0),
            );
        }
        g.c.colliders.push(Collider {
            min_x: kx - 2.2,
            max_x: kx + 2.2,
            min_z: kz - 2.2,
            max_z: kz + 2.2,
            h: 3.0,
            los: true,
        });
    });
    for (x, z, yaw) in [(15.0f32, -20.0f32, 0.0f32), (18.0, -14.0, 1.2)] {
        let (wx, wz) = c.p(x, z);
        on_ground(g, wx, wz, |g| {
            g.model0(PropModel::Skip, wx, wz, yaw);
            g.c.colliders.push(Collider {
                min_x: wx - 1.7,
                max_x: wx + 1.7,
                min_z: wz - 1.7,
                max_z: wz + 1.7,
                h: 1.6,
                los: false,
            });
        });
    }
    let (x, z) = c.p(-18.0, -22.0);
    g.c.parked.push((x, z, c.heading() + PI));
    let (x, z) = c.p(12.0, -8.0);
    g.c.pickups.push((x, z));
}
