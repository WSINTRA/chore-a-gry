//! A pub on its site (`town/pubs.rs`: the house on the front corner, its car park, the beer
//! garden and the bowling green), facing its road at any angle.
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "pub",
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    crate::town::pubs::pub_cell(g, &at.f, &at.pl.name);
}

/// The house.
fn far(out: &mut FarCell, pl: &Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    SiteKit::far_box(
        &mut out.soft,
        &f,
        (-27.0, -28.0, -15.0, -18.0),
        8.0,
        FAR_BRICK,
    );
}
