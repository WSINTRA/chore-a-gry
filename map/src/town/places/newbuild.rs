//! A volume builder's estate going up on its `newbuild` area (Duck Pond Meadow, Harker
//! Properties', on Whinney Ings: `harness/tasks/building-site/`). A name on its area, as the
//! fair and the atching-place are: the place stands at the gate, the area is the site, and its
//! estate roads are `unadopted` roads of the network.
//!
//! The site itself (its houses at every stage, the hoarding, the compound, the sales front) is
//! `town/newbuild.rs`, built tile by tile over the whole area from `graph::areas`, and its far
//! stand-ins tile by tile from `far::far_tile`, so this kind's own builder and stand-in, which
//! are asked for the one tile the place's point is in, have nothing left to do.
use super::*;
use crate::roads::{layout::Place, Net, P};

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "newbuild",
    build: Some(build),
    far: Some(far),
    clear: Some(clear),
    ..PlaceKind::PLAIN
};

/// How far outside its area's edge field hedges are kept off (the hoarding and the Heras panels
/// stand on the edge): a hedge's reach and a little more.
const HEDGE_CLEAR: f32 = crate::town::hedge::REACH + 3.0;

/// The `newbuild` area a place of this kind is on, if any.
pub(in crate::town) fn site_area(n: &Net, pl: &Place) -> Option<usize> {
    let a = n.layout.area_at([pl.x, pl.z])?;
    (n.layout.areas[a].kind == "newbuild").then_some(a)
}

fn build(_: &mut Gen, _: &Net, _: &At) {}

fn far(_: &mut FarCell, _: &Place) {}

/// No field hedge runs along the site's edge, where the hoarding and the fencing go.
fn clear(pl: &Place, c: P) -> bool {
    let n = crate::roads::net();
    let Some(k) = site_area(n, pl) else {
        return false;
    };
    let a = &n.layout.areas[k];
    let m = HEDGE_CLEAR;
    c[0] > a.bb.0 - m
        && c[0] < a.bb.2 + m
        && c[1] > a.bb.1 - m
        && c[1] < a.bb.3 + m
        && (n.layout.area_at(c) == Some(k) || crate::roads::poly_dist(&a.poly, c) < m)
}
