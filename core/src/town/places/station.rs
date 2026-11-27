//! The railway station (`town/station.rs`): built from the end of the nearest railway line, not
//! from its site, which is railway land, left as grass but for the forecourt it lays itself, and
//! not moved off the roads (the railway decides where it is).
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "station",
    unpaved: true,
    resite: false,
    sign: Some((2, Some("Station"))),
    build: Some(build),
    far: Some(far),
    paved: Some(paved),
    ..PlaceKind::SITE
};

fn build(g: &mut Gen, n: &Net, at: &At) {
    crate::town::station::station(g, n, at.pl);
}

fn far(out: &mut FarCell, pl: &Place) {
    crate::town::station::station_far(out, pl.x, pl.z);
}

/// The forecourt.
fn paved(n: &Net, pl: &Place, poly: &mut dyn FnMut(&F, &[(f32, f32)])) {
    if let Some((f, rects)) = crate::town::station::forecourt(n, pl.x, pl.z) {
        for (x0, z0, x1, z1) in rects {
            poly(&f, &[(x0, z0), (x1, z0), (x1, z1), (x0, z1)]);
        }
    }
}
