//! A camp on a green: the vardo drawn up and a mare grazing by it. (The atching-place in the
//! hills is the `hide`.)
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "camp",
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    let (x, z) = (at.pl.x, at.pl.z);
    g.vardo(x - 20.0, z - 16.0);
    g.horse(HorseSpot {
        x: x + 19.0,
        z: z - 20.0,
        yaw: 4.1,
        coat: 2,
        marks: crate::coats::Marks::NONE,
        scale: 0.94,
        roam: 0.0,
        home: false,
        mare: true,
    });
}
