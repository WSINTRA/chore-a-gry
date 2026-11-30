//! The Coble Landing: the cobles drawn up on the quay, keels on the setts, with their pots
//! stacked by. (Its quay and basin are the `quay` and `basin` areas'.)
use super::*;
use crate::roads::Net;
use crate::town::water;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "harbour",
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    let (x, z) = (at.pl.x, at.pl.z);
    for k in 0..3 {
        let (cx, cz) = (x - 14.0 + k as f32 * 9.0, z + 4.0 + (k % 2) as f32 * 2.0);
        let (sheer, hull) = [
            (0x2f6b8a, 0xd8d2c0),
            (0xb83a2a, 0x2f4f6a),
            (0x3a7a4a, 0xe0d8c4),
        ][k];
        water::beached(g, cx, cz, 1.2 + k as f32 * 0.15, 0.06, sheer, hull);
        water::pots(g, cx + 3.0, cz - 3.5, 3 + k);
    }
}
