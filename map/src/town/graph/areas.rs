//! The open spaces of the layout (`layout.areas`): parks, greens, paddocks, the fair field, the
//! docks, the prison's grounds, car parks and the rest, each with its own ground and furniture.
use super::*;

/// What an open space has in the part of it that is in this tile.
pub(super) fn areas(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    let lay = &n.layout;
    for (ai, a) in lay.areas.iter().enumerate() {
        if a.bb.2 < x0 || a.bb.0 > x0 + CELL || a.bb.3 < z0 || a.bb.1 > z0 + CELL {
            continue;
        }
        let kind = a.kind.as_str();
        // the boundary: railings round a park, a wall round the prison, a hedge round a pasture
        let m = a.poly.len();
        for k in 0..m {
            let (p, q) = (a.poly[k], a.poly[(k + 1) % m]);
            let len = dist(p, q);
            let d = unit(sub(q, p));
            let pieces = (len / 8.0).ceil().max(1.0) as usize;
            let span = |i: usize| (len * i as f32 / pieces as f32, len * (i + 1) as f32 / pieces as f32);
            // a gap in the middle of each side (the docks' fence has only its gates, where
            // the roads go through, and none along the quay's edge)
            // (and none across a road or a path: the whole piece is looked along, not only
            // its middle, or a footpath crossing a park meets the railings)
            let gap = |i: usize| {
                let (s0, s1) = span(i);
                (pieces > 2 && i == pieces / 2 && kind != "docks") || (0..=8).any(|k| !off_road(n, add(p, mul(d, s0 + (s1 - s0) * k as f32 / 8.0)), 0.4))
            };
            for i in 0..pieces {
                let (s0, s1) = span(i);
                let mid = add(p, mul(d, (s0 + s1) * 0.5));
                if !inside(x0, z0, mid) || gap(i) {
                    continue;
                }
                if kind == "docks" && [-3.0f32, 3.0].iter().any(|s| lay.area_at(add(mid, mul([-d[1], d[0]], *s))).is_some_and(|k| lay.areas[k].kind == "basin")) {
                    continue;
                }
                let o = add(p, mul(d, s0));
                let f = F::free(o[0], o[1], d[0], d[1]);
                match kind {
                    "park" | "green" | "field" => g.railing(&f, (0.0, 0.0), (s1 - s0, 0.0), 1.1, true),
                    "prison" => {
                        g.gwall(&f, T_PRISON_STONE, (0.0, 0.0), (s1 - s0, 0.0), 0.0, 5.5);
                        g.gwall(&f, T_PRISON_STONE, (s1 - s0, 0.3), (0.0, 0.3), 0.0, 5.5);
                        g.gcoll(&f, 0.0, 0.0, s1 - s0, 0.3, 5.5, true);
                    }
                    // a tidy hedge, rounded off where it stops for a gap (its corners overlap)
                    "pasture" | "fair" => g.hedgerow(&hedge::Line::tidy(p, q), s0, s1, (i == 0 || gap(i - 1), i + 1 == pieces || gap(i + 1))),
                    "paddock" => super::camp::post_and_rail(g, &f, s1 - s0),
                    "docks" => docks::chain_fence(g, &f, (0.0, 0.0), (s1 - s0, 0.0), 2.2, true),
                    _ => {}
                }
            }
        }
        let salt = 600 + ai as u32;
        match kind {
            "park" | "green" => scatter(x0, z0, 15.0, salt, |p, h| {
                // (not on a road a district's streets run across the open space: a bench stood
                // in Burnhope Grove's carriageway, `nothing_stands_in_a_carriageway`)
                if n.clearance(p, |_| true, |c| c.corridor()) < 1.0 {
                    return;
                }
                if lay.area_at(p) == Some(ai) && h % 100 < 34 && crate::roads::poly_dist(&a.poly, p) > 3.0 && !lay.places.iter().any(|pl| pl.kind == "camp" && (pl.x - p[0]).abs() < 34.0 && (pl.z - p[1]).abs() < 30.0) {
                    g.tree(p[0], p[1], 7.0 + (h % 5) as f32);
                } else if lay.area_at(p) == Some(ai) && h % 100 > 95 {
                    g.prop(PropKind::Bench, p[0], p[1], (h % 6) as f32, 0x4a3a2a);
                }
            }),
            // the two cell blocks of `BLENDSWAP_PRISON`, north and south of the gate lodge (in the
            // west wall), their fronts to the coast road
            "prison" if super::BLENDSWAP_PRISON => {
                let (cx, cz) = ((a.bb.0 + a.bb.2) * 0.5 + 2.0, (a.bb.1 + a.bb.3) * 0.5);
                for (x, z) in [(cx, cz - 38.0), (cx + 4.0, cz + 30.0)] {
                    if inside(x0, z0, [x, z]) {
                        g.prison_wing(x, z, 2);
                    }
                }
            }
            "prison" => scatter(x0, z0, 40.0, salt, |p, h| {
                if lay.area_at(p) == Some(ai) && crate::roads::poly_dist(&a.poly, p) > 22.0 {
                    // cell blocks
                    g.deck_flats(&F::new(p[0] - 14.0, p[1] - 4.0, (h % 2) as u8 * 2), 4, 4);
                }
            }),
            "carpark" => super::stadium::car_park(g, n, &a.poly, x0, z0),
            // a building site: its houses at every stage (`town/newbuild.rs`)
            "newbuild" => crate::town::newbuild::tile(g, ai, x0, z0),
            "docks" => scatter(x0, z0, 22.0, salt, |p, h| {
                // (none round Mallone's warehouse, which has its own: `town/docks.rs`)
                let near_shed = crate::docks::local(p[0], p[1]).is_some_and(|(lx, lz)| lx.abs() < 70.0 && lz.abs() < 50.0);
                if lay.area_at(p) == Some(ai) && crate::roads::poly_dist(&a.poly, p) > 6.0 && h % 100 < 55 && !near_shed {
                    // containers, some stacked
                    let cols = [0x7a2e22, 0x2b4a6a, 0x3d5a3a, 0x8a6a2a];
                    on_ground(g, p[0], p[1], |g| {
                        let n2 = 1 + (h >> 8) % 2;
                        for k in 0..n2 {
                            g.p.col(cols[((h >> (4 + k * 3)) % 4) as usize]).cuboid(v3(p[0], 1.3 + 2.6 * k as f32, p[1]), v3(12.0, 2.6, 2.5));
                        }
                        g.c.colliders.push(Collider { min_x: p[0] - 6.0, max_x: p[0] + 6.0, min_z: p[1] - 1.25, max_z: p[1] + 1.25, h: 2.6 * n2 as f32, los: true });
                    });
                }
            }),
            _ => {}
        }
    }
}
