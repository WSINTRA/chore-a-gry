//! Beck Lane Ground, the football ground (`town/stadium.rs`, `docs/STADIUM.md`): on a site
//! larger than the others, facing its road at any angle, and on the skyline.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "football",
    half: crate::town::STADIUM_HALF,
    sign: Some((3, Some("Football Ground"))),
    skyline: true,
    build: Some(build),
    far: Some(crate::town::stadium::far),
    ..PlaceKind::FREE_SITE
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    crate::town::stadium::build(g, &at.f);
}
