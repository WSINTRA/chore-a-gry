//! The chippy: a town-centre block (`centre_block`) with the fish shop on the corner and its name
//! over the front, on a site that faces its road at any angle.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "chippy",
    build: Some(build),
    far: Some(SiteKit::centre_far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    centre_block(g, &at.f, Some(F_SHOP_CHIPPY));
    SiteKit::fascia(g, &at.f, &at.pl.name, -6.0, -30.7);
}
