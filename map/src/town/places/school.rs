//! The school: its playground, teaching block and hall inside railings, the gate on the front
//! with the guard railing outside it, on a site that faces its road at any angle.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "school",
    sign: Some((5, None)),
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, n: &Net, at: &At) {
    school(g, &at.f);
    // guard railing outside the gate (`school` leaves it open at local x -21..-15)
    let (gx, gz) = at.f.p(-18.0, -31.0);
    crate::town::furniture::school(g, n, [gx, gz]);
}

fn school(g: &mut Gen, c: &F) {
    g.top(c, T_TARMAC, -30.5, -30.5, 30.5, 30.5, 0.115);
    g.top(c, T_GRASS, -30.5, -30.5, 30.5, -25.5, 0.13);
    SiteKit::perimeter(g, 30.5, (-21.0, -15.0), |g, a, b| {
        g.railing(c, a, b, 1.8, true)
    });
    // the teaching block: two storeys of window wall, flat roof
    let m = sub(c, -27.0, -24.0);
    let (w, d, h) = (42.0, 11.0, 6.4);
    let base = g.level(&m, 0.0, 0.0, w + 13.0, 16.0);
    g.lifted(base, |g| {
        for fl in 0..2 {
            let (y0, y1) = (fl as f32 * 3.2, (fl + 1) as f32 * 3.2);
            for b in 0..7 {
                let (x0, x1) = (b as f32 * 6.0, (b + 1) as f32 * 6.0);
                let front = if fl == 0 && b == 3 {
                    F_TOWER_BASE
                } else if (b + fl) % 2 == 0 {
                    F_TOWER_A
                } else {
                    F_TOWER_B
                };
                g.fac(&m, front, (x1, 0.0), (x0, 0.0), y0, y1, false);
                g.fac(
                    &m,
                    if (b + fl) % 2 == 0 {
                        F_TOWER_B
                    } else {
                        F_TOWER_A
                    },
                    (x0, d),
                    (x1, d),
                    y0,
                    y1,
                    false,
                );
            }
        }
        g.wall(&m, T_BRICK_BUFF, (0.0, 0.0), (0.0, d), 0.0, h);
        g.wall(&m, T_BRICK_BUFF, (w, d), (w, 0.0), 0.0, h);
        g.flat_roof(&m, 0x8d8b84, 0.0, 0.0, w, d, h, 0.35);
        g.roof_plant(&m, 0.0, 0.0, w, d, h);
        g.cbox(&m, 0x8d8b84, 17.0, -2.4, 25.0, 0.0, 2.95, 3.12);
        g.cbox(&m, 0x2c4a6a, 7.0, -0.12, 35.0, -0.02, 6.45, 7.15);
        g.sign(&m, "LANGRIGG SCHOOL", 21.0, 6.58, -0.14, 0.066, 0xf2efe2);
        g.coll(&m, 0.0, 0.0, w, d, h + 0.3, true);
        // the hall: taller, blank brick with a strip of high windows, and the boiler chimney
        g.boxw(&m, T_BRICK_BUFF, w, 0.0, w + 13.0, 16.0, 0.0, 8.0);
        g.flat_roof(&m, 0x8d8b84, w, 0.0, w + 13.0, 16.0, 8.0, 0.3);
        g.glass(&m, 0x2c3a44, w + 1.0, -0.05, w + 12.0, 0.0, 5.6, 7.2);
        g.glass(&m, 0x2c3a44, w + 13.0, 1.5, w + 13.05, 14.5, 5.6, 7.2);
        g.coll(&m, w, 0.0, w + 13.0, 16.0, 8.3, true);
        let (sx, sz) = m.p(w + 11.0, 18.0);
        g.p.col(0x7a4a3a)
            .prism(&tr(sx, 0.0, sz), 0.7, 0.5, 13.0, 8, false);
        g.coll(&m, w + 10.3, 17.3, w + 11.7, 18.7, 13.0, false);
    });
    // the yard: a netball court, hopscotch, a goal painted on the hall wall's side, the bike shed
    g.gbox_lines(c, 0xf2d23c, -24.0, -6.0, -4.0, 6.0, 0.1, 0.14);
    g.gline(c, 0xf2d23c, (-14.0, -6.0), (-14.0, 6.0), 0.1, 0.14);
    for k in 0..12 {
        let (a, b) = (k as f32 / 12.0 * TAU, (k + 1) as f32 / 12.0 * TAU);
        g.gline(
            c,
            0xf2d23c,
            (-14.0 + a.cos() * 1.2, a.sin() * 1.2),
            (-14.0 + b.cos() * 1.2, b.sin() * 1.2),
            0.1,
            0.14,
        );
    }
    for s in [-1.0f32, 1.0] {
        let (wx, wz) = c.p(-14.0 + s * 10.4, 0.0);
        let (rx, rz) = c.p(-14.0 + s * 10.1, 0.0);
        on_ground(g, wx, wz, |g| {
            g.p.col(0xe9e7df)
                .prism(&tr(wx, 0.1, wz), 0.05, 0.05, 3.0, 6, false);
            g.p.col(0xd8762a)
                .prism(&tr(rx, 3.0, rz), 0.24, 0.24, 0.04, 8, false);
            g.c.colliders.push(Collider {
                min_x: wx - 0.1,
                max_x: wx + 0.1,
                min_z: wz - 0.1,
                max_z: wz + 0.1,
                h: 3.0,
                los: false,
            });
        });
    }
    for k in 0..6 {
        g.gbox_lines(
            c,
            0xf2efe2,
            6.0 + (k % 2) as f32 * 0.35,
            8.0 + k as f32 * 0.8,
            6.8 + (k % 2) as f32 * 0.35,
            8.8 + k as f32 * 0.8,
            0.05,
            0.14,
        );
    }
    let b = sub(c, 12.0, 24.0);
    let bb = g.level(&b, 0.0, 0.0, 14.0, 3.0);
    g.lifted(bb, |g| {
        for k in 0..4 {
            let x = k as f32 * 4.6;
            g.cbox(&b, 0x2c4a6a, x, 2.8, x + 0.1, 2.9, 0.0, 2.3);
            g.cbox(&b, 0x2c4a6a, x, 0.0, x + 0.1, 0.1, 0.0, 2.0);
        }
        g.lean_roof(&b, T_CORRUG, -0.3, 3.2, 14.2, -0.3, 2.0, 2.35);
        g.p.tex(T_CORRUG).quad(
            [
                b.v(-0.3, 2.0, -0.3),
                b.v(14.2, 2.0, -0.3),
                b.v(14.2, 2.35, 3.2),
                b.v(-0.3, 2.35, 3.2),
            ],
            [(0.0, 0.0), (4.8, 0.0), (4.8, 1.2), (0.0, 1.2)],
        );
        g.coll(&b, 0.0, 2.7, 14.0, 3.0, 2.3, false);
    });
    // two huts for the overflow, by the back fence
    for k in 0..2 {
        let t = sub(c, -27.0 + k as f32 * 13.0, 20.0);
        let tb = g.level(&t, 0.0, 0.0, 11.0, 6.0);
        g.lifted(tb, |g| {
            g.cbox(&t, 0xb9b5a4, 0.0, 0.0, 11.0, 6.0, 0.4, 3.2);
            g.cbox(&t, 0x55524c, -0.2, -0.2, 11.2, 6.2, 3.2, 3.35);
            for x in [1.2f32, 4.4, 7.6] {
                g.glass(&t, 0x2c3a44, x, -0.05, x + 2.2, 0.0, 1.5, 2.7);
            }
            g.cbox(&t, 0x2c4a6a, 10.0, -0.05, 10.8, 0.0, 0.4, 2.5);
            g.cbox(&t, 0x55524c, 0.3, 0.3, 10.7, 5.7, 0.0, 0.4);
            g.coll(&t, 0.0, 0.0, 11.0, 6.0, 3.3, true);
        });
    }
    let (x, z) = c.p(-18.0, -28.0);
    g.tree_kind(x, z, 9.0, 0);
    let (x, z) = c.p(24.0, -28.0);
    g.tree_kind(x, z, 8.0, 1);
}
