//! Beckfoot Gas Works (`town/works.rs`) in its concrete yard, on a site square to the map.
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;
use crate::town::far::col;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "gasworks",
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    SiteKit::yard(g, at.pl);
    crate::town::works::gas_works(g, at.pl.x, at.pl.z, at.pl.face);
}

/// The gas holder as a drum a little lower and smaller than the real one.
fn far(out: &mut FarCell, pl: &Place) {
    let (x, z) = (pl.x - 6.0, pl.z - 4.0);
    col(&mut out.hard, 0x6a7a6a).prism(&tr(x, ground_y(x, z), z), 12.0, 12.0, 12.0, 12, false);
}
