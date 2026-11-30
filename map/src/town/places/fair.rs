//! The horse fair on its field.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "fair",
    sign: Some((5, None)),
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    fair(g, at.pl.x, at.pl.z);
}

/// The fair field: wagons drawn up along the back hedge, cobs on a tether line, traps, stalls
/// and a tea tent, motors and trailers by the gate.
fn fair(g: &mut Gen, cx: f32, cz: f32) {
    // bow-tops along the north hedge
    for (k, x) in [-18.0f32, -2.0, 15.0].iter().enumerate() {
        let (wx, wz) = (cx + x, cz - 22.0 + (k % 2) as f32 * 2.0);
        on_ground(g, wx, wz, |g| {
            let m = tr(wx + 1.6, 0.0, wz);
            for part in crate::meshgen::vardo_models() {
                g.p.tex(T_VARDO).append(&part.geo, &m);
            }
            let f = F::new(wx, wz, 0);
            g.coll(&f, -0.3, -1.15, 4.4, 1.15, 3.2, true);
            g.coll(&f, 4.2, -2.6, 5.6, -1.0, 1.2, false);
        });
    }
    // cobs tethered in a line down the middle for the dealers to look over, and a second line
    // behind it, so that every coat there is is shown at the fair; each with markings of its own
    use crate::coats::{self, Marks};
    let mark = |x: f32, z: f32, coat: u8| {
        Marks::pick(
            coat,
            crate::math::hash(x.floor() as i32, z.floor() as i32, 0xfa1),
        )
    };
    for k in 0..5 {
        let coat = [
            coats::PIEBALD,
            coats::SKEWBALD,
            coats::BAY,
            coats::PIEBALD,
            coats::GREY,
        ][k];
        let (x, z) = (cx - 16.0 + k as f32 * 8.0, cz - 2.0 + (k % 2) as f32 * 1.5);
        g.horse(HorseSpot {
            x,
            z,
            yaw: 0.4 + k as f32 * 1.3,
            coat,
            marks: mark(x, z, coat),
            scale: [1.0, 0.92, 1.04, 0.88, 0.97][k],
            roam: 0.0,
            home: false,
            mare: false,
        });
    }
    for k in 0..coats::COATS - 4 {
        let coat = 4 + k as u8;
        let (x, z) = (cx - 18.0 + k as f32 * 4.0, cz - 9.0 + (k % 2) as f32 * 0.8);
        let scale = 0.9 + 0.03 * ((k * 5) % 6) as f32;
        g.horse(HorseSpot {
            x,
            z,
            yaw: 1.2 + k as f32 * 0.9,
            coat,
            marks: mark(x, z, coat),
            scale,
            roam: 0.0,
            home: false,
            mare: false,
        });
    }
    // two traps stood on their props
    for (x, z, yaw) in [(cx + 22.0, cz - 8.0, 0.3f32), (cx + 19.0, cz + 2.0, -0.5)] {
        on_ground(g, x, z, |g| {
            g.scenery(T_CART, crate::meshgen::cart_models(), x, z, yaw);
            g.c.colliders.push(Collider {
                min_x: x - 1.2,
                max_x: x + 1.2,
                min_z: z - 1.2,
                max_z: z + 1.2,
                h: 1.4,
                los: false,
            });
        });
    }
    // stalls of harness and tack, and the tea tent
    for (k, (x, z)) in [(-20.0f32, 12.0f32), (-13.0, 14.0), (-6.0, 12.5)]
        .iter()
        .enumerate()
    {
        let (wx, wz) = (cx + x, cz + z);
        on_ground(g, wx, wz, |g| {
            g.model0(PropModel::Stall, wx, wz, k as f32 * 0.2 - 0.2);
            g.c.colliders.push(Collider {
                min_x: wx - 0.9,
                max_x: wx + 0.9,
                min_z: wz - 0.6,
                max_z: wz + 0.6,
                h: 1.2,
                los: false,
            });
        });
    }
    let f = F::new(cx + 8.0, cz + 14.0, 0);
    let tb = g.level(&f, 0.0, 0.0, 9.0, 6.0);
    g.lifted(tb, |g| {
        for s in 0..9 {
            let (xa, xb) = (s as f32, s as f32 + 1.0);
            let hex = if s % 2 == 0 { 0xc8281e } else { 0xf0efe8 };
            g.p.col(hex).quad2(
                [
                    f.v(xa, 2.1, 0.0),
                    f.v(xb, 2.1, 0.0),
                    f.v(xb, 3.3, 3.0),
                    f.v(xa, 3.3, 3.0),
                ],
                [(0.0, 0.0); 4],
            );
            g.p.col(hex).quad2(
                [
                    f.v(xa, 3.3, 3.0),
                    f.v(xb, 3.3, 3.0),
                    f.v(xb, 2.1, 6.0),
                    f.v(xa, 2.1, 6.0),
                ],
                [(0.0, 0.0); 4],
            );
            g.p.col(hex).quad2(
                [
                    f.v(xa, 0.0, 6.0),
                    f.v(xb, 0.0, 6.0),
                    f.v(xb, 2.1, 6.0),
                    f.v(xa, 2.1, 6.0),
                ],
                [(0.0, 0.0); 4],
            );
        }
        for (x, z, h) in [
            (0.0f32, 0.0f32, 2.1f32),
            (9.0, 0.0, 2.1),
            (4.5, 3.0, 3.3),
            (0.0, 3.0, 3.3),
            (9.0, 3.0, 3.3),
        ] {
            g.cbox(&f, 0x9a8a6a, x - 0.05, z - 0.05, x + 0.05, z + 0.05, 0.0, h);
        }
        g.cbox(&f, 0x7a5a3a, 1.0, 1.2, 8.0, 2.0, 0.78, 0.86);
        g.coll(&f, 0.0, 5.8, 9.0, 6.0, 2.1, false);
        g.coll(&f, 1.0, 1.2, 8.0, 2.0, 0.9, false);
    });
    // bunting from the tent to a pole, hay for sale, a trough
    g.washing(&WORLD, (cx + 8.0, cz + 14.0), (cx - 4.0, cz + 6.0), 3.0);
    for k in 0..4 {
        let (x, z) = (cx - 24.0 + (k % 2) as f32 * 1.5, cz + 22.0 - k as f32 * 1.4);
        on_ground(g, x, z, |g| g.model0(PropModel::RoundBale, x, z, 0.0));
    }
    g.c.colliders.push(Collider {
        min_x: cx - 25.0,
        max_x: cx - 21.6,
        min_z: cz + 17.0,
        max_z: cz + 23.0,
        h: ground_y(cx - 24.0, cz + 20.0) + 1.3,
        los: false,
    });
    // dealers' motors inside the gate
    for k in 0..4 {
        if g.rng.chance(0.8) {
            g.c.parked.push((
                cx + 4.0 + k as f32 * 5.0,
                cz + 25.0,
                PI / 2.0 + g.rng.range(-0.2, 0.2),
            ));
        }
    }
    g.c.pickups.push((cx + 2.0, cz + 6.0));
}
