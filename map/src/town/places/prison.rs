//! HMP North Sands' gatehouse (`town/gatehouse.rs`), forward of the perimeter wall with its arch
//! and gates to the road, on a site square to the map. The wall and the wings inside it are the
//! `prison` area's (`graph::areas`).
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "prison",
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    crate::town::gatehouse::gatehouse(g, &at.f);
}

/// The gatehouse and its lodge wings.
fn far(out: &mut FarCell, pl: &Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    SiteKit::far_box(
        &mut out.soft,
        &f,
        (-8.6, -29.6, 8.6, -19.4),
        10.0,
        FAR_STONE,
    );
    SiteKit::far_box(
        &mut out.soft,
        &f,
        (-14.6, -28.4, 14.6, -21.4),
        6.0,
        FAR_STONE,
    );
}
