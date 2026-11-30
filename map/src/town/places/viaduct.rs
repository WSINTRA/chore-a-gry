//! The viaduct's name on the map (the viaduct itself is the road's, `graph::viaducts`), and its
//! stand-in far off.
use super::*;
use crate::roads::layout::Place;
use crate::roads::{self, add, dist, ground, left, lerp, mul};
use crate::town::far::{col, speck};
use crate::town::graph::{viaduct_piers, VIADUCT_PIER};

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "viaduct",
    far: Some(far),
    ..PlaceKind::PLAIN
};

/// The deck as a slab and the piers as posts, inside the real ones; its lamps.
fn far(out: &mut FarCell, pl: &Place) {
    let (n, gr) = (roads::net(), ground::ground());
    let Some(d) = gr
        .decks
        .iter()
        .filter(|d| d.viaduct)
        .min_by(|a, b| dist(a.at, [pl.x, pl.z]).total_cmp(&dist(b.at, [pl.x, pl.z])))
    else {
        return;
    };
    let ed = &n.edges[d.e as usize];
    let w = ground::viaduct_half(ed.class) - 0.3;
    let piers = viaduct_piers(d);
    for (i, p) in piers.windows(2).enumerate() {
        let ((a, dir), (b, _)) = (ed.at(p[0]), ed.at(p[1]));
        let (ya, yb) = (gr.profile(n, d.e, p[0]), gr.profile(n, d.e, p[1]));
        let m = lerp(a, b, 0.5);
        let y = (ya + yb) * 0.5;
        let fr = F::free(m[0], m[1], dir[0], dir[1]);
        col(&mut out.hard, FAR_BRICK).cuboid_m(
            &fr.mat(0.0, y - 1.2, 0.0),
            v3(dist(a, b), 1.8, w * 2.0),
            (1.0, 1.0, 1.0),
        );
        if i > 0 {
            let foot = ground::land(a[0], a[1]) - 1.0;
            if ya - 2.0 > foot + 1.0 {
                let fp = F::free(a[0], a[1], dir[0], dir[1]);
                col(&mut out.hard, FAR_BRICK).cuboid_m(
                    &fp.mat(0.0, (foot + ya - 2.0) * 0.5, 0.0),
                    v3(VIADUCT_PIER * 1.6, ya - 2.0 - foot, w * 2.0),
                    (1.0, 1.0, 1.0),
                );
            }
        }
        if i % 2 == 0 {
            let side = if i % 4 == 0 { 1.0 } else { -1.0 };
            let q = add(m, mul(left(dir), side * (ed.class.corridor() - 0.35)));
            speck(&mut out.lit_soft, 0xffb45a, v3(q[0], y + 7.93, q[1]), 1.1);
        }
    }
}
