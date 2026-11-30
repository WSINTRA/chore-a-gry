//! A pasture with cobs turned out loose on it.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "horses",
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    let (x, z) = (at.pl.x, at.pl.z);
    for k in 0..3 {
        let a = k as f32 * 2.1 + 0.4;
        g.loose_horse(x + a.cos() * 12.0, z + a.sin() * 12.0, 9.0);
    }
}
