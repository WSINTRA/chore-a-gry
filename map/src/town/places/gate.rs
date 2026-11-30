//! The gateposts where a lane leaves the road, moved onto the lane's centre line looking along it
//! (`layout::snap_spots`).
use super::*;
use crate::roads::layout::Place;
use crate::roads::{self, add, left, mul, Net, P};
use crate::town::far::col;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "gate",
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, n: &Net, at: &At) {
    gateposts(g, n, at.pl.x, at.pl.z, at.pl.face);
}

/// The two pillars.
fn far(out: &mut FarCell, pl: &Place) {
    let (l, half) = (left(pl.face), gate_half(roads::net(), pl.x, pl.z));
    for side in [-1.0f32, 1.0] {
        let (x, z) = (pl.x + l[0] * side * half, pl.z + l[1] * side * half);
        col(&mut out.hard, 0x77736a).cuboid(v3(x, ground_y(x, z) + 0.7, z), v3(0.36, 1.4, 0.36));
    }
}

/// Half the distance between the gateposts of a lane: its carriageway and a little.
fn gate_half(n: &Net, x: f32, z: f32) -> f32 {
    n.nearest(x, z, 6.0)
        .map_or(2.0, |h| n.edges[h.edge as usize].class.half() + 0.9)
}

/// The gateposts where a lane leaves the road: two stone pillars either side of it and a few
/// yards of dry-stone wall running off each along the road (the place's point is on the lane,
/// `face` the way on).
fn gateposts(g: &mut Gen, n: &Net, x: f32, z: f32, face: P) {
    let half = gate_half(n, x, z);
    let l = left(face);
    let turn = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), -face[1].atan2(face[0]))
        .to_homogeneous();
    for side in [-1.0f32, 1.0] {
        let (px, pz) = (x + l[0] * side * half, z + l[1] * side * half);
        let gy = ground_y(px, pz);
        g.p.col(0x77736a).cuboid_m(
            &(tr(px, gy + 0.75, pz) * turn),
            v3(0.5, 1.5, 0.5),
            (1.0, 1.0, 1.0),
        );
        g.p.col(0x8a857a).cuboid_m(
            &(tr(px, gy + 1.55, pz) * turn),
            v3(0.62, 0.12, 0.62),
            (1.0, 1.0, 1.0),
        );
        g.c.obbs.push(Obb {
            cx: px,
            cz: pz,
            ax: face[0],
            az: face[1],
            hx: 0.26,
            hz: 0.26,
            h: gy + 1.6,
            los: false,
        });
        // the wall off it, along the road
        let o = add([px, pz], mul(l, side * 0.3));
        let f = F::free(o[0], o[1], l[0] * side, l[1] * side);
        g.boundary(&f, 5, 0.0, 0.0, 7.0, 0.0, true);
    }
}
