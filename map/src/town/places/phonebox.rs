//! A red telephone kiosk, moved onto the back of the pavement of the nearest road with traffic,
//! its door to the road (`layout::snap_spots`).
use super::*;
use crate::roads::layout::Place;
use crate::roads::{Net, P};
use crate::town::far::{col, speck};

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "phonebox",
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    phone_kiosk(g, at.pl.x, at.pl.z, at.pl.face);
}

/// The kiosk as a red box, lit inside after dark.
fn far(out: &mut FarCell, pl: &Place) {
    let gy = ground_y(pl.x, pl.z) + PAVE_Y;
    col(&mut out.hard, 0x8a1810).cuboid(v3(pl.x, gy + 1.15, pl.z), v3(0.8, 2.3, 0.8));
    speck(&mut out.lit, 0xfff2d8, v3(pl.x, gy + 1.5, pl.z), 0.6);
}

/// A red telephone kiosk at the back of the pavement, its door to the road (`face`), lit inside
/// after dark.
fn phone_kiosk(g: &mut Gen, x: f32, z: f32, face: P) {
    let base = ground_y(x, z) + PAVE_Y;
    let yaw = face[0].atan2(face[1]);
    g.lifted(base, |g| {
        // the model has real glass and a ceiling lamp of its own; the light it throws:
        g.model0(PropModel::PhoneBox, x, z, yaw);
        g.p.lights.push(crate::gfx::Light {
            kind: crate::gfx::LightKind::Spill,
            pos: v3(x, 2.0, z),
            dir: v3(face[0], -0.4, face[1]),
            color: 0xfff0d0,
            power: 0.35,
        });
        g.c.colliders.push(Collider {
            min_x: x - 0.48,
            max_x: x + 0.48,
            min_z: z - 0.48,
            max_z: z + 0.48,
            h: 2.5,
            los: false,
        });
    });
}
