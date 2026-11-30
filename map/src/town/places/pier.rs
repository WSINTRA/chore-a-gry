//! The pier off the Front: the fingerposts' "The Front". It is built with the old seafront
//! (`gen_beach`, in the Front's layer of its tile), not by the table's builders; its stand-in on
//! the far map is the table's.
use super::*;
use crate::roads::layout::Place;
use crate::town::far::col;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "pier",
    sign: Some((1, Some("The Front"))),
    far: Some(far),
    ..PlaceKind::PLAIN
};

/// Cast iron, painted: the legs, girders and lamp standards.
const IRON: u32 = 0x2b3a44;
/// The railings and the woodwork of the buildings.
const WHITE: u32 = 0xf0f0ea;
/// The council's seaside blue: the gateway's beam, the kiosks' roofs, the benches' ends.
const BLUE: u32 = 0x2c4a6a;
const TIMBER: u32 = 0x6b5236;

/// The pier as it was built in 1871 and kept up since, more or less: from the promenade a ramp
/// up onto a planked deck 9 m wide on cast-iron legs, a landing over the sands with the tea room
/// and a kiosk, the long neck out over the sea with its lamps, seats and life rings, and the head,
/// 21 m wide, with the pavilion of amusements and, at its end, the anglers' rail.
/// `pier_deck` (below) is its walking surface; everything here is built to its numbers.
pub(in crate::town) fn pier(g: &mut Gen, cz: f32) {
    deck(g, cz);
    legs(g, cz);
    rails(g, cz);
    gateway(g, cz);
    landing(g, cz);
    neck(g, cz);
    head(g, cz);
}

/// The stretches of the deck: (from x, to x, half its width).
fn stretches() -> [(f32, f32, f32); 4] {
    let (l0, l1) = PIER_LANDING;
    [
        (BEACH0, l0, PIER_HALF),
        (l0, l1, PIER_LANDING_HALF),
        (l1, PIER_HEAD, PIER_HALF),
        (PIER_HEAD, PIER_END, PIER_HEAD_HALF),
    ]
}

/// A box from `a` to `b`, `w` thick: a girder, a brace, a rod.
fn beam(g: &mut Gen, hex: u32, a: V3, b: V3, w: f32) {
    let d = b - a;
    let len = d.norm();
    if len < 1e-3 {
        return;
    }
    let q = UnitQuaternion::rotation_between(&Vector3::y(), &(d / len))
        .unwrap_or_else(|| UnitQuaternion::from_axis_angle(&Vector3::x_axis(), PI));
    let m = tr((a.x + b.x) * 0.5, (a.y + b.y) * 0.5, (a.z + b.z) * 0.5) * q.to_homogeneous();
    g.p.col(hex).cuboid_m(&m, v3(w, len, w), (1.0, 1.0, 1.0));
}

/// The planked deck, its edge beams and the girders under it.
fn deck(g: &mut Gen, cz: f32) {
    let (tu, tv) = tile_m(T_DECK);
    for (x0, x1, hw) in stretches() {
        // (the ramp is drawn to its top, then the level beyond it)
        let cuts: Vec<f32> = if x0 < BEACH0 + PIER_RAMP {
            vec![x0, BEACH0 + PIER_RAMP, x1]
        } else {
            vec![x0, x1]
        };
        for ab in cuts.windows(2) {
            let (a, b) = (ab[0], ab[1]);
            let (ya, yb) = (pier_y(a), pier_y(b));
            g.p.tex(T_DECK).quad(
                [
                    v3(a, ya, cz + hw),
                    v3(b, yb, cz + hw),
                    v3(b, yb, cz - hw),
                    v3(a, ya, cz - hw),
                ],
                [
                    ((cz + hw) / tu, a / tv),
                    ((cz + hw) / tu, b / tv),
                    ((cz - hw) / tu, b / tv),
                    ((cz - hw) / tu, a / tv),
                ],
            );
            // the underside, and the painted edge beam either side
            g.p.col(0x2a2620).quad(
                [
                    v3(a, ya - 0.3, cz - hw),
                    v3(b, yb - 0.3, cz - hw),
                    v3(b, yb - 0.3, cz + hw),
                    v3(a, ya - 0.3, cz + hw),
                ],
                [(0.0, 0.0); 4],
            );
            for s in [-1.0f32, 1.0] {
                beam(
                    g,
                    IRON,
                    v3(a, ya - 0.28, cz + s * (hw - 0.1)),
                    v3(b, yb - 0.28, cz + s * (hw - 0.1)),
                    0.36,
                );
            }
        }
    }
    // girders across under the deck, every 4 m, and two along it
    let mut x = BEACH0 + 14.0;
    while x < PIER_END - 0.5 {
        let hw = pier_half(x);
        let y = pier_y(x);
        g.p.col(0x24282c)
            .cuboid(v3(x, y - 0.6, cz), v3(0.22, 0.5, 2.0 * hw - 0.2));
        x += 4.0;
    }
    for s in [-1.0f32, 1.0] {
        for (x0, x1, hw) in stretches() {
            let (a, b) = (x0.max(BEACH0 + 14.0), x1);
            if b > a {
                beam(
                    g,
                    0x24282c,
                    v3(a, pier_y(a) - 0.7, cz + s * (hw * 0.45)),
                    v3(b, pier_y(b) - 0.7, cz + s * (hw * 0.45)),
                    0.3,
                );
            }
        }
    }
    // the abutment under the foot of the ramp: a stone pier from the sea wall out onto the sands
    let ab = BEACH0 + 14.0;
    for s in [-1.0f32, 1.0] {
        let z = cz + s * (PIER_HALF - 0.05);
        let (ga, gb) = (ground_y(BEACH0, z) - 0.4, ground_y(ab, z) - 0.4);
        let q = [
            v3(BEACH0, ga, z),
            v3(ab, gb, z),
            v3(ab, pier_y(ab) - 0.3, z),
            v3(BEACH0, pier_y(BEACH0) - 0.3, z),
        ];
        g.p.tex(T_CONCRETE).quad2(
            q,
            [
                (0.0, 0.0),
                ((ab - BEACH0) / 4.0, 0.0),
                ((ab - BEACH0) / 4.0, 1.0),
                (0.0, 1.0),
            ],
        );
    }
    g.p.tex(T_CONCRETE).quad2(
        [
            v3(ab, ground_y(ab, cz) - 0.4, cz + PIER_HALF),
            v3(ab, ground_y(ab, cz) - 0.4, cz - PIER_HALF),
            v3(ab, pier_y(ab) - 0.3, cz - PIER_HALF),
            v3(ab, pier_y(ab) - 0.3, cz + PIER_HALF),
        ],
        [(0.0, 0.0), (2.2, 0.0), (2.2, 0.5), (0.0, 0.5)],
    );
}

/// The cast-iron legs, in bents of three (five under the head) every 8 m, braced crosswise, on
/// screw piles into the sands and the sea bed.
fn legs(g: &mut Gen, cz: f32) {
    let mut x = BEACH0 + 16.0;
    while x < PIER_END {
        let hw = pier_half(x) - 0.5;
        let y = pier_y(x) - 0.85;
        let zs: Vec<f32> = if hw > 6.0 {
            vec![-hw, -hw * 0.5, 0.0, hw * 0.5, hw]
        } else {
            vec![-hw, 0.0, hw]
        };
        let foot = |z: f32| crate::roads::ground::height(x, cz + z).min(-0.2) - 1.0;
        for &z in &zs {
            let f0 = foot(z);
            g.p.col(IRON)
                .prism(&tr(x, f0, cz + z), 0.19, 0.16, y - f0, 8, false);
            // the collar where the pile meets the column
            g.p.col(IRON)
                .prism(&tr(x, f0 + 0.9, cz + z), 0.27, 0.27, 0.25, 8, false);
        }
        // the cross bracing, and a tie beam under the girder
        for w in zs.windows(2) {
            let (za, zb) = (w[0], w[1]);
            let lo = foot(za).max(foot(zb)) + 1.3;
            beam(g, IRON, v3(x, lo, cz + za), v3(x, y - 0.3, cz + zb), 0.08);
            beam(g, IRON, v3(x, y - 0.3, cz + za), v3(x, lo, cz + zb), 0.08);
        }
        g.p.col(IRON)
            .cuboid(v3(x, y - 1.4, cz), v3(0.12, 0.12, 2.0 * hw));
        x += 8.0;
    }
}

/// White railings down both sides and across the ends, solid from the sands up: the deck is
/// closed all round (`footing`'s `Asker::Walker`).
fn rails(g: &mut Gen, cz: f32) {
    let run = |g: &mut Gen, x0: f32, x1: f32, z: f32| {
        let (y0, y1) = (pier_y(x0), pier_y(x1));
        // the handrail, a mid rail and a kick board
        beam(g, WHITE, v3(x0, y0 + 1.08, z), v3(x1, y1 + 1.08, z), 0.09);
        beam(g, WHITE, v3(x0, y0 + 0.55, z), v3(x1, y1 + 0.55, z), 0.05);
        beam(
            g,
            0x2b3a44,
            v3(x0, y0 + 0.08, z),
            v3(x1, y1 + 0.08, z),
            0.12,
        );
        let n = ((x1 - x0) / 1.6).round().max(1.0) as usize;
        for k in 0..=n {
            let x = x0 + (x1 - x0) * k as f32 / n as f32;
            let y = pier_y(x);
            g.p.col(WHITE)
                .cuboid(v3(x, y + 0.55, z), v3(0.07, 1.1, 0.07));
            // a cast scroll between the posts (a lighter baluster)
            if k < n {
                let xm = x + (x1 - x0) / n as f32 * 0.5;
                g.p.col(WHITE)
                    .cuboid(v3(xm, pier_y(xm) + 0.32, z), v3(0.04, 0.46, 0.04));
                g.p.col(WHITE)
                    .cuboid(v3(xm, pier_y(xm) + 0.8, z), v3(0.04, 0.46, 0.04));
            }
        }
        g.c.colliders.push(Collider {
            min_x: x0.min(x1),
            max_x: x0.max(x1),
            min_z: z - 0.1,
            max_z: z + 0.1,
            h: PIER_Y + 6.0,
            los: false,
        });
    };
    let across = |g: &mut Gen, x: f32, z0: f32, z1: f32| {
        let y = pier_y(x);
        let (za, zb) = (z0.min(z1), z0.max(z1));
        for (h, w) in [(1.08f32, 0.09f32), (0.55, 0.05)] {
            g.p.col(WHITE)
                .cuboid(v3(x, y + h, (za + zb) * 0.5), v3(w, w, zb - za));
        }
        let n = ((zb - za) / 1.6).round().max(1.0) as usize;
        for k in 0..=n {
            g.p.col(WHITE).cuboid(
                v3(x, y + 0.55, za + (zb - za) * k as f32 / n as f32),
                v3(0.07, 1.1, 0.07),
            );
        }
        g.c.colliders.push(Collider {
            min_x: x - 0.1,
            max_x: x + 0.1,
            min_z: za,
            max_z: zb,
            h: PIER_Y + 6.0,
            los: false,
        });
    };
    let st = stretches();
    for s in [-1.0f32, 1.0] {
        // (the first 0.6 m is the gateway's)
        for (k, (x0, x1, hw)) in st.iter().enumerate() {
            let a = if k == 0 { BEACH0 + 0.6 } else { *x0 };
            // the long runs in pieces of 25 m or less, so that each keeps to the tiles near it
            let n = ((x1 - a) / 25.0).ceil().max(1.0) as usize;
            for i in 0..n {
                run(
                    g,
                    a + (x1 - a) * i as f32 / n as f32,
                    a + (x1 - a) * (i + 1) as f32 / n as f32,
                    cz + s * hw,
                );
            }
        }
        // across the steps in width
        for w in st.windows(2) {
            let (x, ha, hb) = (w[0].1, w[0].2, w[1].2);
            across(g, x, cz + s * ha, cz + s * hb);
        }
    }
    across(g, PIER_END, cz - PIER_HEAD_HALF, cz + PIER_HEAD_HALF);
}

/// The gateway on the promenade: two kiosks with hipped roofs, a beam with the pier's name over
/// the way between them (lettered both sides), bollards to keep cars off.
fn gateway(g: &mut Gen, cz: f32) {
    let half = PIER_HALF;
    let f = F::new(BEACH0 - 1.8, cz, 3);
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = (s * (half + 0.3), s * (half + 3.1));
        g.cbox(&f, 0xf2efe2, x0.min(x1), -1.4, x0.max(x1), 1.4, 0.1, 3.0);
        g.cbox(
            &f,
            0xb8322a,
            x0.min(x1) - 0.15,
            -1.55,
            x0.max(x1) + 0.15,
            1.55,
            3.0,
            3.18,
        );
        let (kx, kz) = f.p((x0 + x1) / 2.0, 0.0);
        g.p.col(BLUE).prism(
            &(tr(kx, 3.18, kz)
                * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous()),
            2.2,
            0.05,
            1.7,
            4,
            false,
        );
        // a serving hatch each way: to the promenade and to the pier
        g.cbox(
            &f,
            0x15161a,
            x0.min(x1) + 0.4,
            -1.44,
            x0.max(x1) - 0.4,
            -1.4,
            1.1,
            2.3,
        );
        g.cbox(
            &f,
            0x15161a,
            x0.min(x1) + 0.4,
            1.4,
            x0.max(x1) - 0.4,
            1.44,
            1.1,
            2.3,
        );
        g.coll(&f, x0.min(x1), -1.4, x0.max(x1), 1.4, 3.2, false);
    }
    g.cbox(&f, BLUE, -half - 0.3, -0.2, half + 0.3, 0.2, 3.6, 4.5);
    g.sign(&f, "SKELBY PIER", 0.0, 3.82, -0.22, 0.07, 0xf2d23c);
    // the same name on the landward face, and the tolls board
    let w = F::new(BEACH0 - 1.8, cz, 2);
    g.sign(&w, "SKELBY PIER", 0.0, 3.82, -0.22, 0.07, 0xf2d23c);
    g.sign(
        &w,
        "ADMISSION 20P",
        -half - 1.7,
        2.45,
        -1.46,
        0.03,
        0xf2efe2,
    );
    for s in [-1.0f32, 1.0] {
        let (bx, bz) = f.p(s * 1.2, -1.0);
        g.p.col(0x1c1c1e)
            .prism(&tr(bx, 0.1, bz), 0.12, 0.1, 0.95, 8, true);
        g.c.colliders.push(Collider {
            min_x: bx - 0.14,
            max_x: bx + 0.14,
            min_z: bz - 0.14,
            max_z: bz + 0.14,
            h: 1.0,
            los: false,
        });
    }
}

/// A slatted seat with its back to the rail, the seat facing `face` (+1: +z, -1: -z).
fn bench(g: &mut Gen, x: f32, z: f32, face: f32, y: f32) {
    let len = 1.9;
    for k in 0..3 {
        g.p.col(TIMBER).cuboid(
            v3(x, y + 0.45, z + face * (0.1 + k as f32 * 0.14)),
            v3(len, 0.04, 0.11),
        );
    }
    for k in 0..2 {
        g.p.col(TIMBER).cuboid(
            v3(x, y + 0.66 + k as f32 * 0.16, z - face * 0.12),
            v3(len, 0.1, 0.035),
        );
    }
    for e in [-1.0f32, 1.0] {
        g.p.col(BLUE).cuboid(
            v3(x + e * (len * 0.5 - 0.1), y + 0.42, z + face * 0.1),
            v3(0.06, 0.84, 0.5),
        );
    }
    // (its back: somebody sits on the seat, `crowd::place_spots`)
    g.c.colliders.push(Collider {
        min_x: x - len * 0.5,
        max_x: x + len * 0.5,
        min_z: z - face * 0.12 - 0.1,
        max_z: z - face * 0.12 + 0.1,
        h: y + 0.85,
        los: false,
    });
}

/// A litter bin on a post.
fn bin(g: &mut Gen, x: f32, z: f32, y: f32) {
    g.p.col(0x1f4a34)
        .prism(&tr(x, y + 0.35, z), 0.26, 0.28, 0.6, 10, true);
    g.p.col(0x1c1c1e)
        .prism(&tr(x, y, z), 0.04, 0.04, 0.4, 6, false);
    g.c.colliders.push(Collider {
        min_x: x - 0.3,
        max_x: x + 0.3,
        min_z: z - 0.3,
        max_z: z + 0.3,
        h: y + 0.95,
        los: false,
    });
}

/// A lifebuoy in its frame on a post by the rail, `side` the rail's (+1 or -1 from the middle).
fn life_ring(g: &mut Gen, x: f32, z: f32, side: f32, y: f32) {
    g.p.col(0x1c1c1e)
        .cuboid(v3(x, y + 0.75, z), v3(0.08, 1.5, 0.08));
    g.p.col(0xd8d0b8)
        .cuboid(v3(x, y + 1.25, z - side * 0.06), v3(0.9, 0.95, 0.03));
    let m = tr(x, y + 1.22, z - side * 0.1)
        * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), PI / 2.0).to_homogeneous();
    for k in 0..4 {
        // red and white quarters round the ring
        let a0 = k as f32 * PI / 2.0;
        let mm = m * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), a0).to_homogeneous();
        let c = if k % 2 == 0 { 0xd8322e } else { 0xf2f2ee };
        for j in 0..3 {
            let a = (j as f32 + 0.5) / 3.0 * PI / 2.0;
            let p = mm * nalgebra::Vector4::new(a.cos() * 0.3, 0.0, a.sin() * 0.3, 1.0);
            g.p.col(c)
                .ball(v3(p.x, p.y, p.z), v3(0.075, 0.075, 0.075), 6, 4, pal_uv(c));
        }
    }
}

/// A lamp standard: a fluted iron column and two lanterns on a crosspiece, lit after dark.
fn lamp(g: &mut Gen, x: f32, z: f32, y: f32) {
    g.p.col(IRON).prism(&tr(x, y, z), 0.13, 0.13, 0.5, 8, true);
    g.p.col(IRON)
        .prism(&tr(x, y + 0.5, z), 0.08, 0.055, 3.3, 8, false);
    g.p.col(IRON)
        .cuboid(v3(x, y + 3.75, z), v3(1.1, 0.07, 0.07));
    for s in [-1.0f32, 1.0] {
        g.p.lamp.ball(
            v3(x + s * 0.5, y + 3.55, z),
            v3(0.17, 0.22, 0.17),
            8,
            5,
            pal_uv(0xfff0c8),
        );
        g.p.col(IRON)
            .prism(&tr(x + s * 0.5, y + 3.76, z), 0.14, 0.02, 0.14, 6, false);
    }
    g.p.lights.push(crate::gfx::Light {
        kind: crate::gfx::LightKind::Lamp,
        pos: v3(x, y + 3.4, z),
        dir: v3(0.0, -1.0, 0.0),
        color: 0xfff0c8,
        power: 0.3,
    });
    g.c.colliders.push(Collider {
        min_x: x - 0.15,
        max_x: x + 0.15,
        min_z: z - 0.15,
        max_z: z + 0.15,
        h: y + 4.0,
        los: false,
    });
}

/// A little timber building on the deck: walls, a glazed front onto the way (`front` +1: it looks
/// to +z), a pitched roof with the ridge along the pier, and a name over the windows.
#[allow(clippy::too_many_arguments)]
fn hut(
    g: &mut Gen,
    x0: f32,
    x1: f32,
    z0: f32,
    z1: f32,
    front: f32,
    h: f32,
    wall: u32,
    name: &str,
    ink: u32,
) {
    let y = PIER_Y;
    let (zf, zb) = if front > 0.0 { (z1, z0) } else { (z0, z1) };
    g.p.col(wall).cuboid(
        v3((x0 + x1) * 0.5, y + h * 0.5, (z0 + z1) * 0.5),
        v3(x1 - x0, h, z1 - z0),
    );
    // the shop front: a dark glazed band in white frames, a door in the middle
    let n = ((x1 - x0) / 1.4).floor().max(1.0) as usize;
    for k in 0..n {
        let a = x0 + 0.3 + (x1 - x0 - 0.6) * k as f32 / n as f32;
        let b = x0 + 0.3 + (x1 - x0 - 0.6) * (k + 1) as f32 / n as f32 - 0.12;
        let door = k == n / 2;
        g.p.col(if door { 0x3a2c22 } else { 0x1d2630 }).cuboid(
            v3(
                (a + b) * 0.5,
                y + if door { 1.05 } else { 1.45 },
                zf + front * 0.02,
            ),
            v3(b - a, if door { 2.1 } else { 1.3 }, 0.04),
        );
    }
    g.p.col(0xd8322e).cuboid(
        v3((x0 + x1) * 0.5, y + h - 0.35, zf + front * 0.04),
        v3(x1 - x0 - 0.2, 0.5, 0.04),
    );
    let f = F::new(
        (x0 + x1) * 0.5,
        zf + front * 0.07,
        if front > 0.0 { 1 } else { 0 },
    );
    g.sign(&f, name, 0.0, y + h - 0.5, 0.0, 0.032, ink);
    // the roof: two slopes, ridge along x
    let (zm, rise, over) = ((z0 + z1) * 0.5, 1.3, 0.35);
    for (za, s) in [(zf, front), (zb, -front)] {
        let ze = za + s * over;
        let q = [
            v3(x0 - over, y + h - 0.1, ze),
            v3(x1 + over, y + h - 0.1, ze),
            v3(x1 + over, y + h + rise, zm),
            v3(x0 - over, y + h + rise, zm),
        ];
        g.p.tex(T_SLATE).quad2(
            q,
            [
                (0.0, 0.0),
                ((x1 - x0) / 3.0, 0.0),
                ((x1 - x0) / 3.0, 1.0),
                (0.0, 1.0),
            ],
        );
    }
    for x in [x0, x1] {
        let q = [
            v3(x, y + h, z0),
            v3(x, y + h, z1),
            v3(x, y + h + rise, zm),
            v3(x, y + h + rise, zm),
        ];
        g.p.col(wall).quad2(q, [(0.0, 0.0); 4]);
    }
    let _ = zb;
    g.c.colliders.push(Collider {
        min_x: x0,
        max_x: x1,
        min_z: z0,
        max_z: z1,
        h: y + h + rise,
        los: true,
    });
}

/// The landing at the top of the ramp, over the sands: the tea room on the north side, a kiosk
/// for rock, ices and teas and a shelter on the south.
fn landing(g: &mut Gen, cz: f32) {
    let (l0, l1) = PIER_LANDING;
    let y = PIER_Y;
    let hw = PIER_LANDING_HALF;
    hut(
        g,
        l0 + 1.0,
        l1 - 1.0,
        cz - hw + 0.5,
        cz - PIER_HALF - 0.3,
        1.0,
        3.2,
        0xe8e2cc,
        "PIER TEA ROOMS",
        0xf6f1e2,
    );
    hut(
        g,
        l0 + 1.5,
        l0 + 5.0,
        cz + PIER_HALF + 0.6,
        cz + hw - 0.6,
        -1.0,
        2.6,
        0xf2efe2,
        "ROCK ICES",
        0xf6f1e2,
    );
    // the shelter: a glazed screen down the middle under a roof, seats either side of it
    let (sx0, sx1) = (l0 + 8.0, l0 + 15.0);
    let sz = cz + (PIER_HALF + hw) * 0.5;
    g.p.col(0x1c3a34)
        .cuboid(v3((sx0 + sx1) * 0.5, y + 1.3, sz), v3(sx1 - sx0, 2.2, 0.06));
    g.p.col(0x4f6670).cuboid(
        v3((sx0 + sx1) * 0.5, y + 1.5, sz),
        v3(sx1 - sx0 - 0.4, 1.4, 0.07),
    );
    for x in [sx0, sx1] {
        g.p.col(0x1c3a34)
            .cuboid(v3(x, y + 1.3, sz), v3(0.1, 2.6, 2.6));
    }
    g.p.col(0x1c3a34).cuboid(
        v3((sx0 + sx1) * 0.5, y + 2.7, sz),
        v3(sx1 - sx0 + 0.4, 0.12, 3.0),
    );
    for s in [-1.0f32, 1.0] {
        g.p.col(TIMBER).cuboid(
            v3((sx0 + sx1) * 0.5, y + 0.45, sz + s * 0.45),
            v3(sx1 - sx0 - 0.5, 0.05, 0.5),
        );
    }
    g.c.colliders.push(Collider {
        min_x: sx0,
        max_x: sx1,
        min_z: sz - 0.8,
        max_z: sz + 0.8,
        h: y + 2.8,
        los: false,
    });
    bin(g, l0 + 6.2, cz + PIER_HALF + 0.6, y);
    bin(g, l1 - 0.8, cz - PIER_HALF + 0.2, y);
    life_ring(g, l1 - 2.0, cz + hw - 0.25, 1.0, y);
}

/// The neck: lamp standards down both sides, seats with their backs to the rails facing across,
/// bins and life rings.
fn neck(g: &mut Gen, cz: f32) {
    let y = PIER_Y;
    let (_, l1) = PIER_LANDING;
    let mut x = l1 + 5.0;
    let mut k = 0;
    while x < PIER_HEAD - 3.0 {
        for s in [-1.0f32, 1.0] {
            lamp(g, x, cz + s * (PIER_HALF - 0.35), y);
            bench(g, x + 3.5, cz + s * (PIER_HALF - 0.3), -s, y);
        }
        if k % 2 == 1 {
            let s = if k % 4 == 1 { 1.0 } else { -1.0 };
            life_ring(g, x - 2.6, cz + s * (PIER_HALF - 0.2), s, y);
            bin(g, x + 6.4, cz - s * (PIER_HALF - 0.45), y);
        }
        x += 10.0;
        k += 1;
    }
}

/// The head: the pavilion of amusements on the landward half, the open deck beyond it where the
/// anglers fish off the end, their rods propped at the rail; a shelter, lamps, seats, a light on
/// the end post.
fn head(g: &mut Gen, cz: f32) {
    let y = PIER_Y;
    // the pavilion: amusements on the landward front, a pitched roof with a turret at each corner
    let p = F::new(PIER_HEAD + 4.0, cz + 7.0, 2);
    g.lifted(y, |g| {
        let (w, d, h) = (14.0, 20.0, 5.0);
        g.fac(&p, F_ARCADE, (6.0, 0.0), (0.0, 0.0), 0.0, 4.2, false);
        g.fac(&p, F_BINGO, (12.0, 0.0), (6.0, 0.0), 0.0, 4.2, false);
        g.cbox(&p, 0xf2efe2, 12.0, 0.0, 14.0, 0.3, 0.0, 4.2);
        g.cbox(&p, 0xf2efe2, 0.0, 0.0, w, 0.3, 4.2, h);
        g.cbox(&p, 0xf2efe2, 0.0, 0.3, w, d, 0.0, h);
        g.gable_roof(&p, T_SLATE, T_FENCE, 0.0, 0.0, w, d, h, 3.4, 0.4);
        for (x, z) in [(0.0f32, 0.0f32), (w, 0.0), (0.0, d), (w, d)] {
            let (wx, wz) = p.p(x, z);
            g.p.col(0xf2efe2)
                .prism(&tr(wx, 0.0, wz), 1.1, 1.1, h + 1.6, 8, false);
            g.p.col(BLUE)
                .prism(&tr(wx, h + 1.6, wz), 1.35, 0.04, 2.6, 8, false);
        }
        let (fx, fz) = p.p(w / 2.0, d / 2.0);
        g.p.col(0xdedede)
            .prism(&tr(fx, h + 3.4, fz), 0.05, 0.04, 5.0, 5, false);
        g.p.col(0xb8322a)
            .cuboid(v3(fx, h + 7.9, fz + 0.7), v3(0.04, 0.8, 1.4));
        g.coll(&p, 0.0, 0.0, w, d, h + 3.0, true);
    });
    let hw = PIER_HEAD_HALF;
    // lamps and seats down the sides of the pavilion
    for s in [-1.0f32, 1.0] {
        lamp(g, PIER_HEAD + 2.0, cz + s * (hw - 0.35), y);
        bench(g, PIER_HEAD + 12.0, cz + s * (hw - 0.3), -s, y);
        lamp(g, PIER_HEAD + 24.5, cz + s * (hw - 0.35), y);
    }
    // the anglers' end: rods propped at the rail, out over the sea, a bucket and a tackle box by
    // each; a shelter in the middle; life rings; the light on the end
    let rods: [(f32, f32); 6] = [
        (PIER_HEAD + 28.0, -1.0),
        (PIER_HEAD + 31.5, -1.0),
        (PIER_HEAD + 35.0, -1.0),
        (PIER_HEAD + 29.5, 1.0),
        (PIER_HEAD + 33.5, 1.0),
        (PIER_END - 0.4, 0.0),
    ];
    for (x, s) in rods {
        let (rx, rz, out) = if s == 0.0 {
            (x, cz - 3.0, v3(1.0, 0.0, 0.0))
        } else {
            (x, cz + s * (hw - 0.15), v3(0.0, 0.0, s))
        };
        let butt = v3(rx, y + 0.05, rz) - out * 0.45;
        let tip = v3(rx, y + 2.9, rz)
            + out * 2.6
            + v3(0.4, 0.0, 0.3).component_mul(&v3(out.z.abs(), 0.0, out.x.abs()));
        beam(g, 0x1a1a1c, butt, butt + (tip - butt) * 0.35, 0.035);
        beam(g, 0x3a3f4a, butt + (tip - butt) * 0.35, tip, 0.018);
        g.p.col(0x8a8d92).cuboid(
            butt + (tip - butt) * 0.12 + v3(0.0, -0.02, 0.0),
            v3(0.09, 0.09, 0.09),
        );
        // the line down to the water
        let sea = v3(tip.x, -0.5, tip.z) + out * 3.0;
        beam(g, 0xe8e8e0, tip, sea, 0.006);
        let side = v3(out.z, 0.0, -out.x);
        g.p.col(0xd8d4c8).prism(
            &tr(
                rx - out.x * 1.2 + side.x * 0.6,
                y,
                rz - out.z * 1.2 + side.z * 0.6,
            ),
            0.16,
            0.18,
            0.3,
            8,
            true,
        );
        g.p.col(0x2f5a3a).cuboid(
            v3(
                rx - out.x * 1.0 - side.x * 0.5,
                y + 0.14,
                rz - out.z * 1.0 - side.z * 0.5,
            ),
            v3(0.42, 0.28, 0.42),
        );
    }
    let sx = PIER_HEAD + 31.5;
    g.p.col(0x1c3a34)
        .cuboid(v3(sx, y + 1.3, cz), v3(5.0, 2.2, 0.06));
    for x in [sx - 2.5, sx + 2.5] {
        g.p.col(0x1c3a34)
            .cuboid(v3(x, y + 1.3, cz), v3(0.1, 2.6, 2.6));
    }
    g.p.col(0x1c3a34)
        .cuboid(v3(sx, y + 2.7, cz), v3(5.4, 0.12, 3.0));
    for s in [-1.0f32, 1.0] {
        g.p.col(TIMBER)
            .cuboid(v3(sx, y + 0.45, cz + s * 0.45), v3(4.5, 0.05, 0.5));
    }
    g.c.colliders.push(Collider {
        min_x: sx - 2.5,
        max_x: sx + 2.5,
        min_z: cz - 0.8,
        max_z: cz + 0.8,
        h: y + 2.8,
        los: false,
    });
    for s in [-1.0f32, 1.0] {
        life_ring(g, PIER_HEAD + 26.0, cz + s * (hw - 0.2), s, y);
        bin(g, PIER_HEAD + 27.5, cz + s * 3.0, y);
    }
    life_ring(g, PIER_END - 0.25, cz + 4.0, 1.0, y);
    // the light on the end: a green lantern on a post
    let (lx, lz) = (PIER_END - 0.3, cz + 6.0);
    g.p.col(IRON)
        .prism(&tr(lx, y, lz), 0.07, 0.06, 3.0, 8, false);
    g.p.glow(0x30d060)
        .cuboid(v3(lx, y + 3.15, lz), v3(0.3, 0.35, 0.3));
    g.p.col(IRON)
        .prism(&tr(lx, y + 3.32, lz), 0.22, 0.02, 0.2, 6, false);
}

/// Its deck, legs-height of shadow and pavilion on the far map: a dark slab at the deck's height
/// the length of the pier, and the pavilion's walls and roof, a little inside the real ones.
fn far(out: &mut FarCell, pl: &Place) {
    let cz = pl.z;
    for (x0, x1, hw) in stretches() {
        // (inside the planks and the underside, which the far map is drawn under as well: up the
        // ramp in steps under its slope)
        let n = if x0 < BEACH0 + PIER_RAMP { 8 } else { 1 };
        for k in 0..n {
            let (a, b) = (
                x0 + (x1 - x0) * k as f32 / n as f32,
                x0 + (x1 - x0) * (k + 1) as f32 / n as f32,
            );
            let y = pier_y(a);
            col(&mut out.hard, 0x5c4e40).cuboid(
                v3((a + b) * 0.5, y - 0.15, cz),
                v3(b - a, 0.22, 2.0 * hw - 0.4),
            );
        }
    }
    col(&mut out.hard, 0xe8e4d6)
        .cuboid(v3(PIER_HEAD + 14.0, PIER_Y + 2.5, cz), v3(19.0, 4.9, 13.0));
    col(&mut out.hard, 0x55585c).prism(
        &(tr(PIER_HEAD + 14.0, PIER_Y + 4.9, cz)
            * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous()
            * Matrix4::new_nonuniform_scaling(&v3(1.0, 1.0, 1.4))),
        7.0,
        0.5,
        3.2,
        4,
        true,
    );
}

// ---------------------------------------------------------------------------------------------
// The deck as it is stood on
// ---------------------------------------------------------------------------------------------

/// The deck of the pier at a point, if the plan has a pier there: a ramp up from the promenade,
/// then level out over the sands and the sea, wider at the landing by the shore and at the head
/// (everything in this file is built to these numbers; `footing`'s `PIER` and `SEAFRONT` stand
/// people, bodies and vehicles on it).
pub(crate) fn pier_deck(x: f32, z: f32) -> Option<f32> {
    if !(BEACH0..=PIER_END).contains(&x) {
        return None;
    }
    let dz = (z - pier_z()?).abs();
    (dz < pier_half(x)).then(|| pier_y(x))
}

/// The pier's deck height `x` along it: up the ramp from the promenade, then level.
pub(crate) fn pier_y(x: f32) -> f32 {
    PAVE_Y + (PIER_Y - PAVE_Y) * ((x - BEACH0) / PIER_RAMP).clamp(0.0, 1.0)
}

/// Half the pier's width `x` along it: the neck, the landing by the shore, the head.
pub(crate) fn pier_half(x: f32) -> f32 {
    if x >= PIER_HEAD {
        PIER_HEAD_HALF
    } else if (PIER_LANDING.0..PIER_LANDING.1).contains(&x) {
        PIER_LANDING_HALF
    } else {
        PIER_HALF
    }
}
/// Where along the Front the pier stands: the z of "Skelby Pier" (a `pier` place in
/// `network.txt`).
pub fn pier_z() -> Option<f32> {
    static Z: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *Z.get_or_init(|| {
        crate::roads::net()
            .layout
            .places
            .iter()
            .find(|p| p.kind == "pier")
            .map(|p| p.z)
    })
}
/// The seaward end of the pier, 122 m out from the promenade. (Its railings and seats are kept by
/// the tile of the sands, which `World`'s look-ups reach from the tile beyond it, not two.)
pub const PIER_END: f32 = 318.0;
/// Where the deck widens for the pavilion and the anglers.
pub const PIER_HEAD: f32 = 280.0;
/// Half the neck's width: a 9 m deck.
pub(crate) const PIER_HALF: f32 = 4.5;
/// Half the head's width.
pub(crate) const PIER_HEAD_HALF: f32 = 10.5;
/// The landing at the top of the ramp, over the sands, where the deck widens for the tea room.
pub(crate) const PIER_LANDING: (f32, f32) = (BEACH0 + PIER_RAMP + 2.0, BEACH0 + PIER_RAMP + 22.0);
pub(crate) const PIER_LANDING_HALF: f32 = 9.0;
/// The deck's height over the sea's datum (the sands are at 0, the sea at -0.5).
pub const PIER_Y: f32 = 3.2;
/// The ramp up from the promenade: 1 in 9.
pub(crate) const PIER_RAMP: f32 = 28.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::footing::{self, Asker, Hint};
    use crate::world::World;

    /// The height of the planks the pier's tile draws at a point (its `T_DECK` triangles), if
    /// any are drawn there.
    fn drawn_deck(p: &crate::meshgen::Parts, x: f32, z: f32) -> Option<f32> {
        let mut best: Option<f32> = None;
        for (_, geo) in p.tex.iter().filter(|(t, _)| *t == T_DECK) {
            for tri in &geo.t {
                let [a, b, c] = tri.0.map(|i| geo.v[i as usize].position);
                let d = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
                if d.abs() < 1e-9 {
                    continue;
                }
                let l1 = ((b.z - c.z) * (x - c.x) + (c.x - b.x) * (z - c.z)) / d;
                let l2 = ((c.z - a.z) * (x - c.x) + (a.x - c.x) * (z - c.z)) / d;
                let l3 = 1.0 - l1 - l2;
                if l1 >= -1e-4 && l2 >= -1e-4 && l3 >= -1e-4 {
                    let y = l1 * a.y + l2 * b.y + l3 * c.y;
                    best = Some(best.map_or(y, |q: f32| q.max(y)));
                }
            }
        }
        best
    }

    /// The pier's deck is what is stood on: all along it, up the ramp from the promenade, over the
    /// landing, the neck and the head out over the sea, people (`Asker::Feet`), the player and a
    /// body (`Asker::Walker`) and vehicles (`Asker::Wheel`, level but on the ramp) stand on the planks the
    /// tile draws there; the ramp starts level with the promenade; the deck stands well over the
    /// sands; and it is closed all round but at the promenade, where it is walked and ridden
    /// onto. Was: the deck was drawn 1.7 m up, and the player and his bike stood on the sands
    /// under it, his head through the planks.
    #[test]
    fn the_pier_deck_is_stood_on_where_it_is_drawn() {
        let cz = pier_z().expect("a pier on the map");
        let (ci, cj) = crate::grid::cell_of(BEACH0 + 10.0, cz);
        let parts = crate::town::gen_cell(ci, cj).1;
        let mut checked = 0;
        let mut x = BEACH0 + 0.3;
        while x < PIER_END - 0.3 {
            let hw = pier_half(x);
            for f in [-0.9f32, -0.5, 0.0, 0.5, 0.9] {
                let z = cz + f * hw;
                let drawn = drawn_deck(&parts, x, z)
                    .unwrap_or_else(|| panic!("no deck drawn at {x:.1}, {z:.1}"));
                for (what, y) in [
                    ("people", footing::at(x, z, Asker::Feet, Hint::NONE).y),
                    ("the player", footing::at(x, z, Asker::Walker, Hint::NONE).y),
                    ("a vehicle", footing::at(x, z, Asker::Wheel, Hint::NONE).y),
                ] {
                    assert!(
                        (y - drawn).abs() < 0.01,
                        "{what} at {x:.1}, {z:.1} stand at {y:.3}, the deck is drawn at {drawn:.3}"
                    );
                }
                checked += 1;
            }
            if x > BEACH0 + PIER_RAMP + 1.0 {
                assert!(
                    footing::at(x, cz, Asker::Wheel, Hint::NONE).normal().y > 0.999,
                    "a vehicle tilts on the level deck at {x:.1}"
                );
                assert!(
                    PIER_Y - crate::roads::ground::height(x, cz) > 2.9,
                    "the deck is low over the sands at {x:.1}"
                );
            }
            x += 1.7;
        }
        assert!(checked > 300);
        // up the ramp: level with the promenade at its foot, no steeper than 1 in 8
        assert!((pier_y(BEACH0) - crate::world::PAVE_Y).abs() < 1e-4);
        assert!((PIER_Y - crate::world::PAVE_Y) / PIER_RAMP < 1.0 / 8.0);
        // closed all round: no way on from the sands at the sides, or from the sea at the end
        let mut w = World::default();
        for dj in -1..=1 {
            w.cells
                .insert((ci, cj + dj), crate::town::gen_cell(ci, cj + dj).0);
        }
        let mut x = BEACH0 + 2.0;
        while x < PIER_END - 1.0 {
            for s in [-1.0f32, 1.0] {
                let hw = pier_half(x);
                // walking in from the sands beside it, square on
                let (mut px, mut pz) = (x, cz + s * (hw + 0.5));
                for _ in 0..20 {
                    pz -= s * 0.05;
                    w.collide_circle(&mut px, &mut pz, 0.3);
                }
                assert!(
                    (pz - cz).abs() > hw,
                    "came onto the deck from the side at {x:.1}: {pz:.2}"
                );
            }
            x += 3.1;
        }
        let (mut px, mut pz) = (PIER_END + 0.5, cz + 2.0);
        for _ in 0..20 {
            px -= 0.05;
            w.collide_circle(&mut px, &mut pz, 0.3);
        }
        assert!(px > PIER_END, "came onto the deck from the sea");
        // from the promenade: up the middle, between the bollards, onto the ramp
        let (mut px, mut pz) = (BEACH0 - 4.0, cz);
        for _ in 0..200 {
            px += 0.05;
            w.collide_circle(&mut px, &mut pz, 0.3);
        }
        assert!(
            px > BEACH0 + 5.0 && (pz - cz).abs() < 0.5,
            "kept off the pier at the promenade: {px:.2}, {pz:.2}"
        );
    }
}
