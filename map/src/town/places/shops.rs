//! A parade of shops on an estate: the shops behind their car park, lock-up garages and a green
//! behind, on a site that faces its road at any angle.
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "shops",
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    shops(g, &at.f);
    SiteKit::fascia(g, &at.f, &at.pl.name, -6.0, -30.7);
}

/// The parade.
fn far(out: &mut FarCell, pl: &Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    SiteKit::far_box(
        &mut out.soft,
        &f,
        (-24.0, -14.0, 24.0, -4.0),
        6.6,
        FAR_BRICK,
    );
}

/// A parade of shops on an estate: the chippy first, flats over, parking in front and a
/// patch of worn grass behind with the bottle banks.
fn shops(g: &mut Gen, c: &F) {
    g.top(c, T_TARMAC, -30.0, -30.0, 30.0, -16.0, 0.115);
    SiteKit::bays(
        g,
        c,
        &Bays {
            x0: -21.0,
            w: 6.0,
            n: 8,
            z: (-29.5, -24.0),
            y: 0.14,
            line: 0.12,
            car_z: -26.7,
            chance: 0.4,
            heading: c.heading() + PI,
            edge: 1.0,
        },
    );
    g.parade(
        &sub(c, -24.0, -14.0),
        8,
        1,
        Some(F_SHOP_CHIPPY),
        &crate::town::shopfronts::ESTATE_SHOPS,
    );
    g.top(c, T_GRASS, -30.0, 2.0, 30.0, 30.0, 0.12);
    g.garage_row(&sub(c, -26.0, 20.0), 3, true);
    for (k, col) in [0x2f6a3f, 0x6a4a2a, 0xdedede].iter().enumerate() {
        let (x, z) = c.p(22.0 + k as f32 * 2.6, -1.0);
        on_ground(g, x, z, |g| {
            g.p.col(*col).prism(&tr(x, -0.5, z), 1.1, 0.9, 2.5, 8, true);
            g.c.colliders.push(Collider {
                min_x: x - 1.0,
                max_x: x + 1.0,
                min_z: z - 1.0,
                max_z: z + 1.0,
                h: 2.0,
                los: false,
            });
        });
    }
    let (x, z) = c.p(-28.0, -18.0);
    g.phone_box(x, z);
    let (x, z) = c.p(26.5, -18.5);
    g.prop(PropKind::Postbox, x, z, 0.0, 0xc01c1c);
    for (x, z, h) in [(14.0, 22.0, 9.0), (24.0, 14.0, 7.5)] {
        let (wx, wz) = c.p(x, z);
        g.tree(wx, wz, h);
    }
    let (x, z) = c.p(8.0, 10.0);
    g.c.pickups.push((x, z));
}
