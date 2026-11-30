//! The bus station: its stands under the canopy, on a site that faces its road at any angle.
use super::*;
use crate::roads::layout::Place;
use crate::roads::sites::CONCOURSE;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "busstation",
    sign: Some((2, Some("Bus Station"))),
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    bus_station(g, &at.f);
}

/// The canopy.
fn far(out: &mut FarCell, pl: &Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    SiteKit::far_box(&mut out.soft, &f, (-26.0, 1.0, 26.0, 9.0), 4.2, FAR_SLATE);
}

fn bus_station(g: &mut Gen, c: &F) {
    g.top(c, T_TARMAC, -31.0, -31.0, 31.0, 31.0, 0.115);
    // the concourse: a long island under a flat canopy, stands down the front of it. The island
    // follows the ground, which falls a metre along it: its paving 0.2 above the ground, and a
    // kerb round it from the apron up to that (a level slab at the height of its highest corner
    // stood waist-high off the apron at the low end, over people walking at ground level)
    // (people stand on it at that height: `footing`'s `Asker::Feet`, from the same `CONCOURSE`)
    let ((x0, z0, x1, z1), y) = (CONCOURSE.rect, CONCOURSE.y);
    g.top(c, T_PAVE, x0, z0, x1, z1, y);
    g.gwall(c, T_CONCRETE, (x1, z0), (x0, z0), 0.0, y);
    g.gwall(c, T_CONCRETE, (x0, z0), (x0, z1), 0.0, y);
    g.gwall(c, T_CONCRETE, (x0, z1), (x1, z1), 0.0, y);
    g.gwall(c, T_CONCRETE, (x1, z1), (x1, z0), 0.0, y);
    // the canopy is level, at the height of the highest end; its posts stand on the paving
    let base = g.level(c, -26.0, 1.0, 26.0, 9.0);
    for k in 0..7 {
        let x = -24.0 + k as f32 * 8.0;
        for z in [2.0f32, 8.0] {
            let gy = g.gy(c, x, z);
            g.lifted(gy, |g| {
                g.cbox(
                    c,
                    0x2c4a6a,
                    x - 0.11,
                    z - 0.11,
                    x + 0.11,
                    z + 0.11,
                    0.2,
                    base + 3.5 - gy,
                );
                g.coll(
                    c,
                    x - 0.15,
                    z - 0.1,
                    x + 0.15,
                    z + 0.1,
                    base + 3.5 - gy,
                    false,
                );
            });
        }
    }
    // glazed screens and seats along the back, stand numbers along the front, each bay on the
    // paving where it stands
    for k in 0..6 {
        let x = -20.0 + k as f32 * 8.0;
        let gy = g.gy(c, x, 7.5);
        g.lifted(gy, |g| {
            g.glass(c, 0x2c3a44, x - 3.2, 7.96, x + 3.2, 8.04, 0.5, 2.6);
            g.cbox(c, 0x6b5236, x - 2.4, 7.2, x + 2.4, 7.6, 0.62, 0.7);
            g.cbox(c, 0x3a3d40, x - 2.3, 7.3, x - 2.2, 7.5, 0.15, 0.62);
            g.cbox(c, 0x3a3d40, x + 2.2, 7.3, x + 2.3, 7.5, 0.15, 0.62);
        });
        let gy = g.gy(c, x, 2.0);
        g.lifted(gy, |g| {
            g.cbox(c, 0xf2d23c, x - 0.35, 1.95, x + 0.35, 2.05, 2.6, 3.2);
            g.cbox(c, 0x3a3d40, x - 0.03, 1.97, x + 0.03, 2.03, 0.15, 2.6);
        });
    }
    g.lifted(base, |g| {
        g.cbox(c, 0xa9a69c, -27.0, -0.5, 27.0, 10.0, 3.5, 3.72);
        g.cbox(c, 0x2c4a6a, -27.05, -0.55, 27.05, -0.45, 3.2, 3.76);
        g.cbox(c, 0x2c4a6a, -27.05, 9.95, 27.05, 10.05, 3.2, 3.76);
        g.sign(c, "SKELBY BUS STATION", 0.0, 3.28, -0.58, 0.058, 0xf2efe2);
        g.coll(c, -23.0, 7.9, 23.0, 8.1, 2.6, false);
    });
    // stands marked on the apron
    for k in 0..7 {
        let x = -24.0 + k as f32 * 8.0;
        g.gline(c, 0xdcdcd4, (x, 0.6), (x - 4.0, -11.0), 0.14, 0.14);
    }
    g.gbox_lines(c, 0xd8b83a, -28.0, -29.0, 28.0, -13.0, 0.12, 0.14);
    // the office and a kiosk at the east end, a clock on a post
    let o = sub(c, 12.0, 14.0);
    let ob = g.level(&o, 0.0, 0.0, 16.0, 10.0);
    g.lifted(ob, |g| {
        g.fac(&o, F_SHOP_NEWS, (6.0, 0.0), (0.0, 0.0), 0.0, 3.6, false);
        g.fac(&o, F_TAXI, (12.0, 0.0), (6.0, 0.0), 0.0, 3.6, false);
        g.wall(&o, T_BRICK_BUFF, (16.0, 0.0), (12.0, 0.0), 0.0, 3.6);
        g.wall(&o, T_BRICK_BUFF, (0.0, 0.0), (0.0, 10.0), 0.0, 3.6);
        g.wall(&o, T_BRICK_BUFF, (0.0, 10.0), (16.0, 10.0), 0.0, 3.6);
        g.wall(&o, T_BRICK_BUFF, (16.0, 10.0), (16.0, 0.0), 0.0, 3.6);
        g.flat_roof(&o, 0x8a877f, 0.0, 0.0, 16.0, 10.0, 3.6, 0.3);
        g.roof_plant(&o, 0.0, 0.0, 16.0, 10.0, 3.6);
        g.coll(&o, 0.0, 0.0, 16.0, 10.0, 3.9, true);
    });
    let (px, pz) = c.p(-28.0, 12.0);
    on_ground(g, px, pz, |g| {
        g.p.col(0x2c4a6a)
            .prism(&tr(px, 0.0, pz), 0.09, 0.07, 4.2, 6, false);
        g.p.col(0x2c4a6a).cuboid(v3(px, 4.6, pz), v3(0.9, 0.9, 0.9));
        for (dx, dz) in [(0.46f32, 0.0f32), (-0.46, 0.0), (0.0, 0.46), (0.0, -0.46)] {
            g.p.col(0xf0efe8).cuboid(
                v3(px + dx, 4.6, pz + dz),
                v3(
                    if dx == 0.0 { 0.7 } else { 0.02 },
                    0.7,
                    if dz == 0.0 { 0.7 } else { 0.02 },
                ),
            );
        }
        g.c.colliders.push(Collider {
            min_x: px - 0.15,
            max_x: px + 0.15,
            min_z: pz - 0.15,
            max_z: pz + 0.15,
            h: 4.0,
            los: false,
        });
    });
    // a few motors left behind the concourse
    SiteKit::bays(
        g,
        c,
        &Bays {
            x0: -22.0,
            w: 6.0,
            n: 4,
            z: (19.0, 24.5),
            y: 0.14,
            line: 0.12,
            car_z: 21.5,
            chance: 0.5,
            heading: c.heading(),
            edge: 1.0,
        },
    );
    for (x, z) in [(-27.0f32, -30.0f32), (27.0, 28.0)] {
        let (wx, wz) = c.p(x, z);
        g.lamp(wx, wz);
    }
    let (x, z) = c.p(-18.0, 12.5);
    g.c.pickups.push((x, z));
}
