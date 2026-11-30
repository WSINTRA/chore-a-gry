//! Beckfoot power station (`town/works.rs`) in its concrete yard, on a site square to the map.
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;
use crate::town::far::{col, speck};

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "power",
    sign: Some((3, Some("Beckfoot Works"))),
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    SiteKit::yard(g, at.pl);
    crate::town::works::power_station(g, at.pl.x, at.pl.z, at.pl.face);
}

/// The cooling towers as drums a little lower and smaller than the real ones (they show from
/// kilometres off), the warning lights on them and on the stack after dark.
fn far(out: &mut FarCell, pl: &Place) {
    for (x, z) in [(pl.x - 13.0, pl.z - 8.0), (pl.x + 12.0, pl.z - 12.0)] {
        let gy = ground_y(x, z);
        col(&mut out.hard, 0xb8b4aa).prism(&tr(x, gy, z), 9.0, 7.0, 34.0, 10, false);
        for a in [0.0f32, 2.1, 4.2] {
            speck(
                &mut out.lit,
                0xff2a10,
                v3(x + 11.2 * a.cos(), gy + 38.3, z + 11.2 * a.sin()),
                0.7,
            );
        }
    }
    let (x, z) = (pl.x + 18.0, pl.z + 16.0);
    let gy = ground_y(x, z);
    for y in [30.0, 55.4] {
        speck(
            &mut out.lit,
            0xff2a10,
            v3(x, gy + y, z),
            if y > 50.0 { 1.2 } else { 0.9 },
        );
    }
}
