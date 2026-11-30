//! A pasture where a hare is coursed: the course laid out from the place's point, the men who
//! stand along it, and no field hedge across it.
use super::*;
use crate::roads::layout::Place;
use crate::roads::{Net, P};

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "coursing",
    build: Some(build),
    clear: Some(clear),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    let (x, z) = (at.pl.x, at.pl.z);
    g.c.coursing.push(CourseSpot {
        x,
        z: z + 24.0,
        yaw: PI,
        len: 54.0,
        half: 24.0,
    });
    for (dx, dz) in crate::world::COURSE_MEN {
        let (mx, mz) = (x + dx, z + 24.0 + dz);
        g.c.colliders.push(Collider {
            min_x: mx - 0.3,
            max_x: mx + 0.3,
            min_z: mz - 0.3,
            max_z: mz + 0.3,
            h: ground_y(mx, mz) + 1.8,
            los: false,
        });
    }
}

/// Inside the field (and a few metres round it): no field hedge runs across the course.
fn clear(p: &Place, c: P) -> bool {
    let (along, right) = (p.z + 24.0 - c[1], c[0] - p.x);
    (-4.0..60.0).contains(&along) && right.abs() < 24.0 + crate::town::hedge::REACH + 1.0
}
