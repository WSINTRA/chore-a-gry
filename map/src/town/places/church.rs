//! St Hilda's: the church in its churchyard, on a site that faces its road at any angle.
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "church",
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    church(g, &at.f);
}

/// The nave, the chancel and the tower.
fn far(out: &mut FarCell, pl: &Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    SiteKit::far_box(&mut out.soft, &f, (-8.0, -2.0, 16.0, 10.0), 11.0, FAR_STONE);
    SiteKit::far_box(&mut out.soft, &f, (16.0, 0.5, 22.0, 7.5), 8.0, FAR_STONE);
    SiteKit::far_box(&mut out.soft, &f, (-14.0, 1.0, -8.0, 7.0), 19.0, FAR_STONE);
}

fn church(g: &mut Gen, c: &F) {
    g.top(c, T_GRASS, -30.0, -30.0, 30.0, 30.0, 0.12);
    // the churchyard wall, with a gateway on the front
    SiteKit::wall(g, c, 29.5, 2.2);
    g.top(c, T_PAVE, -1.3, -30.0, 1.3, -5.0, 0.14);
    g.top(c, T_PAVE, -1.3, -6.2, 4.0, -5.0, 0.14);
    let base = g.level(c, -14.0, -5.0, 22.0, 10.0);
    g.lifted(base, |g| {
        // nave, chancel to the (local) east, tower to the west
        g.boxw(c, T_STONE, -8.0, -2.0, 16.0, 10.0, 0.0, 8.0);
        g.gable_roof(c, T_SLATE, T_STONE, -8.0, -2.0, 16.0, 10.0, 8.0, 5.2, 0.3);
        g.boxw(c, T_STONE, 16.0, 0.5, 22.0, 7.5, 0.0, 6.0);
        g.gable_roof(c, T_SLATE, T_STONE, 16.0, 0.5, 22.0, 7.5, 6.0, 3.6, 0.2);
        g.boxw(c, T_STONE, -14.0, 1.0, -8.0, 7.0, 0.0, 19.0);
        g.slab(c, T_FELT, -14.0, 1.0, -8.0, 7.0, 18.6);
        g.cbox(c, 0x77736a, -14.2, 0.8, -7.8, 7.2, 12.0, 12.25);
        // battlements
        for k in 0..4 {
            let t = -13.6 + k as f32 * 1.73;
            g.cbox(c, 0x7d796f, t, 0.75, t + 0.95, 1.2, 19.0, 19.8);
            g.cbox(c, 0x7d796f, t, 6.8, t + 0.95, 7.25, 19.0, 19.8);
            let u = 1.4 + k as f32 * 1.73;
            g.cbox(c, 0x7d796f, -14.25, u, -13.8, u + 0.95, 19.0, 19.8);
            g.cbox(c, 0x7d796f, -8.2, u, -7.75, u + 0.95, 19.0, 19.8);
        }
        // belfry louvres on each face, the clock to the front, a short lead spire
        g.cbox(c, 0x23221f, -11.8, 0.94, -10.2, 1.0, 14.2, 17.2);
        g.cbox(c, 0x23221f, -11.8, 7.0, -10.2, 7.06, 14.2, 17.2);
        g.cbox(c, 0x23221f, -14.06, 3.2, -14.0, 4.8, 14.2, 17.2);
        g.cbox(c, 0x23221f, -8.0, 3.2, -7.94, 4.8, 14.2, 17.2);
        g.cbox(c, 0xe6e1d0, -11.9, 0.9, -10.1, 0.97, 9.4, 11.2);
        g.cbox(c, 0x1c1a18, -11.06, 0.86, -10.94, 0.93, 10.25, 11.0);
        g.cbox(c, 0x1c1a18, -11.5, 0.86, -10.95, 0.93, 10.22, 10.34);
        let (sx, sz) = c.p(-11.0, 4.0);
        let quarter =
            UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
        g.p.col(0x56606a)
            .prism(&(tr(sx, 18.6, sz) * quarter), 3.4, 0.06, 11.0, 4, false);
        g.p.col(0xc9a23a)
            .prism(&tr(sx, 29.4, sz), 0.03, 0.03, 1.5, 4, false);
        g.p.col(0xc9a23a)
            .cuboid(v3(sx, 30.6, sz), v3(0.7, 0.08, 0.08));
        // porch and door
        g.boxw(c, T_STONE, 1.0, -5.0, 5.0, -2.0, 0.0, 3.0);
        g.gable_roof(c, T_SLATE, T_STONE, 1.0, -5.0, 5.0, -2.0, 3.0, 1.5, 0.15);
        g.cbox(c, 0x3a2618, 2.1, -5.07, 3.9, -5.0, 0.0, 2.4);
        g.cbox(c, 0x8f8a7c, 1.9, -5.05, 4.1, -4.98, 2.4, 2.62);
        // lancet windows down both sides and the east window
        for k in 0..6 {
            let x = -6.2 + k as f32 * 4.0;
            for (z0, z1) in [(-2.07, -2.0), (10.0, 10.07)] {
                if z0 < 0.0 && (0.5..5.5).contains(&x) {
                    continue;
                }
                g.cbox(
                    c,
                    0x9a9485,
                    x - 0.7,
                    z0 - 0.02,
                    x + 0.7,
                    z1 + 0.02,
                    2.3,
                    2.5,
                );
                g.glass(c, 0x1b2540, x - 0.55, z0, x + 0.55, z1, 2.5, 5.9);
                g.cbox(
                    c,
                    0x9a9485,
                    x - 0.06,
                    z0 - 0.01,
                    x + 0.06,
                    z1 + 0.01,
                    2.5,
                    5.9,
                );
                g.glass(c, 0x1b2540, x - 0.3, z0, x + 0.3, z1, 5.9, 6.5);
            }
        }
        g.glass(c, 0x2a2f52, 22.0, 2.6, 22.07, 5.4, 2.0, 5.2);
        g.cbox(c, 0x9a9485, 22.0, 3.93, 22.09, 4.07, 2.0, 5.2);
        g.coll(c, -8.0, -2.0, 16.0, 10.0, 13.0, true);
        g.coll(c, 16.0, 0.5, 22.0, 7.5, 9.0, true);
        g.coll(c, -14.0, 1.0, -8.0, 7.0, 19.0, true);
        g.coll(c, 1.0, -5.0, 5.0, -2.0, 4.0, true);
    });
    // the graveyard, old yews, a seat by the path
    graves(g, c, -26.0, -25.0, -4.0, -8.0, 0.7);
    graves(g, c, 7.0, -25.0, 26.0, -8.0, 0.62);
    graves(g, c, -26.0, 14.0, 26.0, 26.0, 0.55);
    for (x, z, h) in [
        (-24.0, 22.0, 8.5),
        (25.0, 9.0, 7.5),
        (-21.0, -4.0, 7.0),
        (24.0, -27.0, 9.0),
    ] {
        let (wx, wz) = c.p(x, z);
        g.tree_kind(wx, wz, h, 3);
    }
    let (wx, wz) = c.p(-22.0, 11.0);
    g.tree_kind(wx, wz, 12.0, 0);
    let (bx, bz) = c.p(2.6, -15.0);
    g.prop(PropKind::Bench, bx, bz, c.heading() + PI / 2.0, 0x4a3a2a);
    SiteKit::fascia(g, c, "St Hilda's Church", 6.0, -28.6);
}
