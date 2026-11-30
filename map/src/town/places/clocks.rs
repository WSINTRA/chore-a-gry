//! The soft clocks in their clearing (`town/clocks.rs`, built with the country by `gen_tile`):
//! a name on the map, and the dead oak's stand-in far off.
use super::*;
use crate::roads::layout::Place;
use crate::town::far::col;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "clocks",
    far: Some(far),
    ..PlaceKind::PLAIN
};

/// The dead oak: a grey pole inside its trunk, where the real tile is not (in the pines' blobs it
/// is hardly seen; the clocks themselves are too small to stand in).
fn far(out: &mut FarCell, pl: &Place) {
    if let Some(l) = crate::town::softclocks::layout() {
        col(&mut out.soft, 0x77736a).cuboid(v3(pl.x, l.y + 2.2, pl.z), v3(0.5, 4.4, 0.5));
    }
}
