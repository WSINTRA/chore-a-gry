//! The transmitter mast on Raven Howe, its compound and hut, a track up to it from the lane.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "mast",
    sign: Some((4, Some("Skelby Moor"))),
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    mast(g, at.pl.x, at.pl.z);
}

/// The mast's height to the top of its banded tube.
const MAST_H: f32 = 74.0;

fn mast(g: &mut Gen, cx: f32, cz: f32) {
    let f = F::new(cx, cz, 0);
    // the track up from the lane, the compound and the transmitter hut
    g.top(&f, T_COBBLE, -1.6, -34.0, 1.6, -9.0, 0.06);
    SiteKit::perimeter(g, 9.0, (-2.0, 2.0), |g, a, b| {
        g.railing(&f, a, b, 2.2, true)
    });
    let h = sub(&f, 2.5, 2.0);
    let hb = g.level(&h, 0.0, 0.0, 5.5, 4.0);
    g.lifted(hb, |g| {
        g.boxw(&h, T_BRICK_BUFF, 0.0, 0.0, 5.5, 4.0, 0.0, 3.0);
        g.flat_roof(&h, 0x55524c, -0.05, -0.05, 5.55, 4.05, 3.0, 0.12);
        g.cbox(&h, 0x4d5952, 1.0, -0.05, 2.0, 0.0, 0.0, 2.1);
        g.coll(&h, 0.0, 0.0, 5.5, 4.0, 3.0, true);
    });
    on_ground(g, cx, cz, |g| {
        g.p.col(0x8d8b84).cuboid(v3(cx, 0.2, cz), v3(3.0, 0.6, 3.0));
        // the mast in red and white bands, a cluster of aerials near the top, lights
        let n = 10;
        let sec: Vec<(f32, f32, f32, f32)> = (0..=n)
            .map(|k| (0.5 + k as f32 / n as f32 * (MAST_H - 0.5), 0.75, 0.75, 0.0))
            .collect();
        g.p.solid.tube(
            &tr(cx, 0.0, cz),
            &sec,
            3,
            |s, _| Some(pal_uv(if s % 2 == 0 { 0xb8322a } else { 0xe8e6de })),
            (None, None),
        );
        g.p.col(0xe8e6de)
            .prism(&tr(cx, MAST_H, cz), 0.5, 0.42, 9.0, 8, true);
        for (k, y) in [48.0f32, 54.0, 60.0, 66.0].iter().enumerate() {
            let a = k as f32 * 1.9;
            let m = tr(cx + a.cos() * 1.3, *y, cz + a.sin() * 1.3)
                * UnitQuaternion::from_euler_angles(0.0, -a + PI / 2.0, PI / 2.0).to_homogeneous();
            g.p.col(0xdcdad2).prism(&m, 0.9, 0.9, 0.5, 10, true);
        }
        for y in [MAST_H * 0.5, MAST_H + 9.2] {
            g.p.glow(0xff3030).cuboid(v3(cx, y, cz), v3(0.5, 0.5, 0.5));
        }
        // stays to three anchors, at two heights
        for k in 0..3 {
            let a = k as f32 / 3.0 * TAU + 0.5;
            let (ax, az) = (cx + a.cos() * 30.0, cz + a.sin() * 30.0);
            let anchor = v3(ax, ground_y(ax, az) - g.lift + 0.3, az);
            g.p.col(0x8d8b84).cuboid(anchor, v3(1.0, 0.8, 1.0));
            for top in [MAST_H * 0.55, MAST_H * 0.95] {
                let (p, q) = (anchor, v3(cx, top, cz));
                let side = v3(-a.sin(), 0.0, a.cos()) * 0.035;
                g.p.col(0x2a2c2e)
                    .quad2([p - side, q - side, q + side, p + side], [(0.0, 0.0); 4]);
                g.p.col(0x2a2c2e).quad2(
                    [
                        p - v3(0.0, 0.035, 0.0),
                        q - v3(0.0, 0.035, 0.0),
                        q + v3(0.0, 0.035, 0.0),
                        p + v3(0.0, 0.035, 0.0),
                    ],
                    [(0.0, 0.0); 4],
                );
            }
            g.c.colliders.push(Collider {
                min_x: ax - 0.5,
                max_x: ax + 0.5,
                min_z: az - 0.5,
                max_z: az + 0.5,
                h: ground_y(ax, az) - g.lift + 0.7,
                los: false,
            });
        }
        g.c.colliders.push(Collider {
            min_x: cx - 1.5,
            max_x: cx + 1.5,
            min_z: cz - 1.5,
            max_z: cz + 1.5,
            h: MAST_H,
            los: true,
        });
    });
}
