//! A farm (`town/farm.rs`): the farmstead round its yard, whose open side looks at the farm's
//! road (`layout::farm_yard`), a track from the yard's gate to the road, and its stand-ins far
//! off. The farmstead reaches past its tile, so the tiles round it build it too to keep theirs.
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "farm",
    sign: Some((6, None)),
    reach: 60.0,
    build: Some(build),
    far: Some(crate::town::farm::far),
    paved: Some(paved),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, n: &Net, at: &At) {
    crate::town::farm::farm(g, n, at.k);
}

/// The concrete yard.
fn paved(_: &Net, pl: &Place, poly: &mut dyn FnMut(&F, &[(f32, f32)])) {
    let y = crate::roads::layout::FARM_YARD;
    poly(
        &F::facing(pl.x, pl.z, pl.face),
        &[(y.0, y.1), (y.2, y.1), (y.2, y.3), (y.0, y.3)],
    );
}
