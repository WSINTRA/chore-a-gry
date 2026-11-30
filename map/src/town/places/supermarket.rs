//! A supermarket (`town/superstore.rs`): its car park on the road side of a site square to the
//! map, the shop at the back facing it and the road under its name board.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "supermarket",
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    crate::town::superstore::supermarket(g, &at.f, &at.pl.name);
}
