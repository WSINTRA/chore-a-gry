//! A warehouse: a portal shed in a concrete yard behind palisade railings, on a site square to
//! the map.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "warehouse",
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    let (cx, cz) = (at.pl.x, at.pl.z);
    SiteKit::yard(g, at.pl);
    g.shed(&F::new(cx - 24.0, cz - 20.0, at.rot), 4, 26.0, true);
    for (a, b) in [
        ((-30.0, -30.0), (30.0, -30.0)),
        ((30.0, -30.0), (30.0, 30.0)),
        ((-30.0, 30.0), (-30.0, -30.0)),
    ] {
        g.railing(&F::new(cx, cz, 0), a, b, 2.2, true);
    }
}
