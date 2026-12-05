//! The atching-place the families keep in the hills (`town/camp.rs`): on its `pitch` area, the
//! fire, the wagons, the caravan, the cobs on the nearest `paddock`. The camp reaches 27 m from
//! its point, and Raven Gill's is 4 m inside its tile's west edge: the tiles round it build it
//! too to keep their share of what is solid (`reach`; without it the wagons, the log seats, the
//! rail, the wood pile and the tethered cob west of the edge were nobody's, and walked through).
use super::*;
use crate::roads::layout::Place;
use crate::roads::{self, dist, lerp, sub, unit, Net};
use crate::town::far::col;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "hide",
    reach: 40.0,
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, n: &Net, at: &At) {
    crate::town::camp::camp(g, n, at.k);
}

/// The wagons and the caravan, and the fence round its grazing as low strips where the real
/// tile is not.
fn far(out: &mut FarCell, pl: &Place) {
    crate::town::camp::far(out, pl.x, pl.z, pl.face);
    let n = roads::net();
    for a in n.layout.areas.iter().filter(|a| {
        a.kind == "paddock" && dist(roads::poly_centroid(&a.poly), [pl.x, pl.z]) < 200.0
    }) {
        for k in 0..a.poly.len() {
            let (p, q) = (a.poly[k], a.poly[(k + 1) % a.poly.len()]);
            let m = lerp(p, q, 0.5);
            let d = unit(sub(q, p));
            let fr = F::free(m[0], m[1], d[0], d[1]);
            col(&mut out.soft, 0x6b5236).cuboid_m(
                &fr.mat(0.0, ground_y(m[0], m[1]) + 0.8, 0.0),
                v3(dist(p, q), 0.5, 0.08),
                (1.0, 1.0, 1.0),
            );
        }
    }
}
