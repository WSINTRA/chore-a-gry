//! The ruined engine house on Blea Rigg, a track up to it from the lane.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "enginehouse",
    sign: Some((4, Some("Blea Rigg"))),
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    engine_house(g, at.pl.x, at.pl.z);
}

fn engine_house(g: &mut Gen, cx: f32, cz: f32) {
    let f = F::new(cx - 4.0, cz - 5.5, 0);
    let base = g.level(&f, 0.0, 0.0, 8.0, 11.0);
    g.lifted(base, |g| {
        // roofless shell: thick walls with the tall bob opening in the front and windows in
        // the sides, broken off unevenly at the top
        let t = 1.0;
        let piece = |g: &mut Gen, x0: f32, z0: f32, x1: f32, z1: f32, y0: f32, y1: f32| {
            g.tblock(&f, T_STONE, x0, z0, x1, z1, y0, y1)
        };
        // front (north): two jambs and what is left of the arch
        piece(g, 0.0, 0.0, 2.6, t, -1.0, 12.5);
        piece(g, 5.4, 0.0, 8.0, t, -1.0, 13.6);
        piece(g, 2.6, 0.0, 5.4, t, 9.2, 11.4);
        piece(g, 2.6, 0.0, 5.4, t, -1.0, 1.0);
        // back gable
        piece(g, 0.0, 11.0 - t, 8.0, 11.0, -1.0, 11.0);
        piece(g, 2.0, 11.0 - t, 6.0, 11.0, 11.0, 13.2);
        piece(g, 3.2, 11.0 - t, 4.8, 11.0, 13.2, 14.6);
        // sides with window gaps on two floors
        for (x0, x1, top) in [(0.0, t, 12.0), (8.0 - t, 8.0, 9.4)] {
            piece(g, x0, t, x1, 3.6, -1.0, top);
            piece(g, x0, 5.0, x1, 7.2, -1.0, top - 1.2);
            piece(g, x0, 8.6, x1, 11.0 - t, -1.0, top + 0.6);
            for (z0, z1) in [(3.6, 5.0), (7.2, 8.6)] {
                piece(g, x0, z0, x1, z1, -1.0, 2.2);
                piece(g, x0, z0, x1, z1, 4.6, 6.6);
                piece(g, x0, z0, x1, z1, 8.6, top - 1.6);
            }
        }
        g.cbox(&f, 0x55504a, t, t, 8.0 - t, 11.0 - t, -0.2, 0.25);
        g.coll(&f, 0.0, 0.0, 8.0, t, 12.0, true);
        g.coll(&f, 0.0, 11.0 - t, 8.0, 11.0, 12.0, true);
        g.coll(&f, 0.0, 0.0, t, 11.0, 12.0, true);
        g.coll(&f, 8.0 - t, 0.0, 8.0, 11.0, 10.0, true);
    });
    // the stack beside it, round and tapering, its top course gone
    let (sx, sz) = (cx + 9.0, cz + 2.0);
    on_ground(g, sx, sz, |g| {
        // rubble stone like the house, a square plinth, and the top in brick (as they finished
        // them), with a band of stone below it
        g.tblock(&F::new(sx, sz, 0), T_STONE, -2.1, -2.1, 2.1, 2.1, -1.0, 1.6);
        let stone: Vec<(f32, f32)> = (0..=6)
            .map(|k| (1.6 + k as f32 / 6.0 * 16.4, 1.9 - 0.62 * k as f32 / 6.0))
            .collect();
        g.shaft(T_STONE, sx, sz, &stone, 14);
        g.shaft(
            T_STONE,
            sx,
            sz,
            &[(18.0, 1.28), (18.0, 1.4), (18.4, 1.4), (18.4, 1.28)],
            14,
        );
        g.shaft(T_BRICK, sx, sz, &[(18.4, 1.28), (21.7, 1.14)], 14);
        g.p.col(0x1c1c1e)
            .prism(&tr(sx, 21.6, sz), 0.8, 0.8, 0.1, 10, true);
        g.c.colliders.push(Collider {
            min_x: sx - 1.7,
            max_x: sx + 1.7,
            min_z: sz - 1.7,
            max_z: sz + 1.7,
            h: 22.0,
            los: true,
        });
    });
    // spoil heaps of shale and stone, a capped shaft in a fence
    for (k, (x, z, r)) in [
        (cx - 16.0, cz + 10.0, 7.0f32),
        (cx - 21.0, cz - 2.0, 5.0),
        (cx + 4.0, cz + 19.0, 6.0),
    ]
    .into_iter()
    .enumerate()
    {
        on_ground(g, x, z, |g| {
            g.heap(T_BANK, x, z, r, r * 0.85, r * 0.4, k as u32);
            g.c.colliders.push(Collider {
                min_x: x - r * 0.6,
                max_x: x + r * 0.6,
                min_z: z - r * 0.5,
                max_z: z + r * 0.5,
                h: r * 0.3,
                los: false,
            });
        });
    }
    let s = F::new(cx + 3.0, cz - 17.0, 0);
    for (a, b) in [
        ((-3.0, -3.0), (3.0, -3.0)),
        ((3.0, -3.0), (3.0, 3.0)),
        ((3.0, 3.0), (-3.0, 3.0)),
        ((-3.0, 3.0), (-3.0, -3.0)),
    ] {
        g.railing(&s, a, b, 1.4, true);
    }
    on_ground(g, cx + 3.0, cz - 17.0, |g| {
        g.p.col(0x8d8b84)
            .cuboid(v3(cx + 3.0, 0.15, cz - 17.0), v3(3.6, 0.3, 3.6))
    });
}
