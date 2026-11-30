//! A village green: a name on the map, and on some of them (by hash of the name) a tethered cob.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "green",
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, n: &Net, at: &At) {
    if hash(n.place_key(at.k), 4, 93) % 2 == 0 {
        g.tethered(at.pl.x + 6.0, at.pl.z - 4.0);
    }
}
