//! The market place: its stalls and the hall along its back, on a site that faces its road at
//! any angle; the fingerposts' "Town Centre".
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "market",
    sign: Some((0, Some("Town Centre"))),
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

/// Is the market stall in row `r`, place `k` put up? (The crowd stands at the same ones.)
pub fn market_stall(ci: i32, cj: i32, r: usize, k: usize) -> bool {
    // (the first column is under the shops down the side of the square)
    k != 0
        && !((-25.0 + k as f32 * 10.0).abs() < 6.0 && r == 1)
        && hash(ci, cj, 700 + (r * 6 + k) as u32) % 100 < 88
}

fn build(g: &mut Gen, _: &Net, at: &At) {
    market(g, &at.f);
    SiteKit::fascia(g, &at.f, &at.pl.name, 16.0, -30.7);
}

/// The hall along the back and the row down the side.
fn far(out: &mut FarCell, pl: &Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    SiteKit::far_box(&mut out.soft, &f, (-24.0, 20.5, 24.0, 30.5), 9.6, FAR_BRICK);
    SiteKit::far_box(
        &mut out.soft,
        &f,
        (-31.0, -24.0, -21.0, 18.0),
        9.6,
        FAR_BRICK,
    );
}

fn stall(g: &mut Gen, c: &F, x: f32, z: f32, col: u32) {
    let (wx, wz) = c.p(x, z);
    let goods = [
        0xd8762a, 0x6aa84f, 0xc8281e, 0xf2d23c, 0x8a5a2b, 0xdedede, 0x2f5fa8,
    ];
    on_ground(g, wx, wz, |g| {
        g.cbox(c, 0x7a5a3a, x - 1.5, z - 0.5, x + 1.5, z + 0.5, 0.76, 0.84);
        g.cbox(c, 0x2c4a30, x - 1.5, z - 0.5, x + 1.5, z - 0.46, 0.2, 0.76);
        for k in 0..5 {
            let (gx, gc) = (x - 1.2 + k as f32 * 0.6, goods[g.rng.idx(7)]);
            let h = g.rng.range(0.12, 0.3);
            g.cbox(
                c,
                gc,
                gx - 0.24,
                z - 0.36,
                gx + 0.24,
                z + 0.36,
                0.84,
                0.84 + h,
            );
        }
        for (px, pz, top) in [
            (-1.7f32, -1.25f32, 2.1f32),
            (1.7, -1.25, 2.1),
            (-1.7, 1.0, 2.45),
            (1.7, 1.0, 2.45),
        ] {
            g.cbox(
                c,
                0x8a8f94,
                x + px - 0.03,
                z + pz - 0.03,
                x + px + 0.03,
                z + pz + 0.03,
                0.0,
                top,
            );
        }
        // striped awning falling to the front, and its valance
        for s in 0..7 {
            let (xa, xb) = (x - 1.75 + s as f32 * 0.5, x - 1.75 + (s + 1) as f32 * 0.5);
            let hex = if s % 2 == 0 { col } else { 0xf0efe8 };
            g.p.col(hex).quad2(
                [
                    c.v(xa, 2.1, z - 1.3),
                    c.v(xb, 2.1, z - 1.3),
                    c.v(xb, 2.48, z + 1.05),
                    c.v(xa, 2.48, z + 1.05),
                ],
                [(0.0, 0.0); 4],
            );
            g.p.col(hex).quad2(
                [
                    c.v(xa, 1.85, z - 1.3),
                    c.v(xb, 1.85, z - 1.3),
                    c.v(xb, 2.1, z - 1.3),
                    c.v(xa, 2.1, z - 1.3),
                ],
                [(0.0, 0.0); 4],
            );
        }
        g.coll(c, x - 1.5, z - 0.5, x + 1.5, z + 0.5, 0.9, false);
    });
}

fn market(g: &mut Gen, c: &F) {
    g.top(c, T_COBBLE, -31.0, -31.0, 31.0, 21.0, 0.115);
    // shops along the back of the square and down one side of it, so that it is one place
    // closed in by shop fronts with flats over (the traders' vans stand down the other)
    g.parade(
        &sub(c, -24.0, 20.5),
        8,
        2,
        Some(F_SHOP_OFFY),
        &crate::town::shopfronts::TOWN_SHOPS,
    );
    let (o, ux) = (c.p(0.0, 0.0), c.p(1.0, 0.0));
    let ux = [ux.0 - o.0, ux.1 - o.1];
    let (lx, lz) = c.p(-21.0, -24.0);
    g.parade(
        &F::facing(lx, lz, ux),
        7,
        2,
        None,
        &crate::town::shopfronts::TOWN_SHOPS,
    );
    // the market cross
    let (mx, mz) = c.p(0.0, -4.0);
    on_ground(g, mx, mz, |g| {
        for (k, r) in [3.0f32, 2.3, 1.6].iter().enumerate() {
            g.p.col(0x8a8578)
                .prism(&tr(mx, 0.1 + k as f32 * 0.32, mz), *r, *r, 0.32, 8, true);
        }
        g.p.col(0x7d786c)
            .prism(&tr(mx, 1.06, mz), 0.36, 0.24, 4.2, 8, false);
        g.p.col(0x8a8578).cuboid(v3(mx, 5.4, mz), v3(0.7, 0.3, 0.7));
        g.p.col(0x8a8578)
            .cuboid(v3(mx, 6.0, mz), v3(0.22, 1.0, 0.22));
        g.p.col(0x8a8578).cuboid(v3(mx, 6.1, mz), v3(0.8, 0.2, 0.2));
        g.c.colliders.push(Collider {
            min_x: mx - 2.4,
            max_x: mx + 2.4,
            min_z: mz - 2.4,
            max_z: mz + 2.4,
            h: 1.0,
            los: false,
        });
    });
    // three rows of stalls either side of the cross
    let cols = [0xc8281e, 0x2f5fa8, 0x2a6a44, 0xd8a81e, 0x7a2a5a];
    for r in 0..3 {
        for k in 0..6 {
            let (x, z) = (-25.0 + k as f32 * 10.0, -22.0 + r as f32 * 13.0);
            // (which stalls are up is by hash: the people at them are placed by the same rule)
            if market_stall(g.ci, g.cj, r, k) {
                let col = cols[(r * 2 + k) % 5];
                stall(g, c, x, z, col);
            }
        }
    }
    // traders' vans along one side, bins, seats, a phone box
    for k in 0..3 {
        if g.rng.chance(0.7) {
            let (x, z) = c.p(27.5, -20.0 + k as f32 * 11.0);
            g.c.parked.push((x, z, c.heading()));
        }
    }
    let (x, z) = c.p(-17.0, 14.0);
    g.phone_box(x, z);
    for (x, z) in [(-6.0f32, -4.0f32), (6.0, -4.0)] {
        let (wx, wz) = c.p(x, z);
        g.prop(PropKind::Bench, wx, wz, c.heading() + PI / 2.0, 0x4a3a2a);
    }
    let (x, z) = c.p(3.6, -8.0);
    g.prop(PropKind::Bin, x, z, 0.0, 0x33363a);
    let (x, z) = c.p(-12.0, 16.0);
    g.c.pickups.push((x, z));
}
