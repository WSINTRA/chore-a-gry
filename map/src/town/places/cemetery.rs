//! Howe Hill Cemetery: rows of graves, the chapel and the gates, on a site that faces its road at
//! any angle.
use super::*;
use crate::roads::layout::Place;
use crate::roads::{Net, P};

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "cemetery",
    sign: Some((5, None)),
    build: Some(build),
    clear: Some(clear),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    cemetery(g, &at.f);
}

/// Within the site (and a metre round it): no field hedge runs on through the graves (one ran
/// up the middle path from the gate and across the east wall, ditch and all).
fn clear(p: &Place, c: P) -> bool {
    let (dx, dz) = (c[0] - p.x, c[1] - p.z);
    (dx * p.face[0] + dz * p.face[1]).abs() < p.half + 1.0
        && (dz * p.face[0] - dx * p.face[1]).abs() < p.half + 1.0
}

fn cemetery(g: &mut Gen, c: &F) {
    // the lawn laid round the paths, not under them: the client grows tufts on every grass
    // triangle, and they came up through the concrete of the cross paths
    for (x0, z0, x1, z1) in [
        (-30.5, -30.5, -1.3, -1.2),
        (-30.5, 1.2, -1.3, 30.5),
        (-30.5, -1.2, -28.0, 1.2),
        (1.3, -30.5, 30.5, -1.2),
        (1.3, 1.2, 30.5, 30.5),
        (28.0, -1.2, 30.5, 1.2),
        (-1.3, 8.0, 1.3, 30.5),
        (-1.3, -30.5, 1.3, -30.0),
    ] {
        g.top(c, T_GRASS, x0, z0, x1, z1, 0.12);
    }
    SiteKit::wall(g, c, 30.0, 2.4);
    // gate piers and iron gates standing open
    for s in [-1.0f32, 1.0] {
        let (wx, wz) = c.p(s * 2.8, -30.0);
        on_ground(g, wx, wz, |g| {
            g.tblock(
                c,
                T_STONE,
                s * 2.8 - 0.45,
                -30.45,
                s * 2.8 + 0.45,
                -29.55,
                0.0,
                2.5,
            );
            g.cbox(
                c,
                0x8f8a7c,
                s * 2.8 - 0.55,
                -30.55,
                s * 2.8 + 0.55,
                -29.45,
                2.5,
                2.7,
            );
            g.coll(
                c,
                s * 2.8 - 0.45,
                -30.45,
                s * 2.8 + 0.45,
                -29.55,
                2.6,
                false,
            );
        });
        g.railing(c, (s * 2.4, -29.6), (s * 2.4, -27.2), 1.7, false);
    }
    g.top(c, T_CONCRETE, -1.3, -30.0, 1.3, 8.0, 0.14);
    g.top(c, T_CONCRETE, -28.0, -1.2, 28.0, 1.2, 0.14);
    // the chapel at the head of the path
    let k = sub(c, -4.0, 10.0);
    let base = g.level(&k, 0.0, 0.0, 8.0, 12.0);
    g.lifted(base, |g| {
        g.boxw(&k, T_STONE, 0.0, 0.0, 8.0, 12.0, 0.0, 4.6);
        // the ridge runs back from the door: build the roof in a frame turned a quarter
        let q = k.quarter(k.ox, k.oz);
        g.gable_roof(&q, T_SLATE, T_STONE, 0.0, -8.0, 12.0, 0.0, 4.6, 4.2, 0.25);
        g.cbox(&k, 0x3a2618, 3.1, -0.06, 4.9, 0.0, 0.0, 2.5);
        g.cbox(&k, 0x8f8a7c, 2.9, -0.05, 5.1, 0.02, 2.5, 2.75);
        g.glass(&k, 0x1b2540, 3.5, -0.05, 4.5, 0.0, 3.4, 5.6);
        for z in [3.0f32, 6.0, 9.0] {
            g.glass(&k, 0x1b2540, -0.05, z - 0.4, 0.0, z + 0.4, 1.6, 3.6);
            g.glass(&k, 0x1b2540, 8.0, z - 0.4, 8.05, z + 0.4, 1.6, 3.6);
        }
        g.cbox(&k, 0x8a8578, 3.6, 0.0, 4.4, 0.5, 8.6, 10.2);
        g.cbox(&k, 0x23221f, 3.8, -0.02, 4.2, 0.52, 9.1, 9.8);
        g.coll(&k, 0.0, 0.0, 8.0, 12.0, 8.0, true);
    });
    graves(g, c, -27.0, -26.5, -3.5, -4.0, 0.78);
    graves(g, c, 4.0, -26.5, 27.0, -4.0, 0.74);
    graves(g, c, -27.0, 4.5, -7.0, 27.0, 0.66);
    graves(g, c, 7.5, 4.5, 27.0, 27.0, 0.5);
    for (x, z, h, kind) in [
        (-27.5, -28.0, 8.0, 3),
        (27.5, -28.0, 8.5, 3),
        (-27.5, 27.5, 9.0, 3),
        (27.0, 27.0, 7.5, 3),
        (-14.0, 2.6, 6.0, 3),
        (14.0, 2.6, 6.5, 3),
        (26.0, 16.0, 13.0, 0),
    ] {
        let (wx, wz) = c.p(x, z);
        g.tree_kind(wx, wz, h, kind);
    }
    let (bx, bz) = c.p(2.6, -12.0);
    g.prop(PropKind::Bench, bx, bz, c.heading() + PI / 2.0, 0x4a3a2a);
    g.name_board(c, "Howe Hill Cemetery", 9.5, -30.6, 0x1c1c1e, 0xd9b55a);
}
