//! A trig point on a moor top, with a walkers' cairn by it.
use super::*;
use crate::roads::Net;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "trig",
    build: Some(build),
    ..PlaceKind::PLAIN
};

fn build(g: &mut Gen, _: &Net, at: &At) {
    trig(g, at.pl.x, at.pl.z);
}

fn trig(g: &mut Gen, cx: f32, cz: f32) {
    on_ground(g, cx, cz, |g| {
        let quarter =
            UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
        g.p.col(0x8d8b84)
            .cuboid(v3(cx, 0.05, cz), v3(1.5, 0.3, 1.5));
        g.p.col(0xdedcd2)
            .prism(&(tr(cx, 0.2, cz) * quarter), 0.42, 0.28, 1.25, 4, true);
        g.p.col(0x7a7f6a)
            .cuboid(v3(cx, 1.47, cz), v3(0.12, 0.04, 0.12));
        g.c.colliders.push(Collider {
            min_x: cx - 0.4,
            max_x: cx + 0.4,
            min_z: cz - 0.4,
            max_z: cz + 0.4,
            h: 1.4,
            los: false,
        });
    });
    // a walkers' cairn beside it: a rough heap of stones each walker has added to, wider at
    // the foot, a few lying loose round it (V54: it was five turned discs)
    let (kx, kz) = (cx + 6.0, cz - 3.0);
    on_ground(g, kx, kz, |g| cairn(g, kx, kz));
    // a dry-stone wall over the top with a tumbled length, and a shelter off it: a short wall
    // built on to its lee side (V45: the windbreak was two blocks of ashlar on a brick footing).
    // On The Quarry's summit, among its slabs and paths, only the shelter's few metres, where
    // the windbreak stood
    let crowded = crate::roads::net()
        .layout
        .hills
        .iter()
        .any(|h| h.polar([cx, cz]).0 < h.reach);
    if crowded {
        crate::town::drystone::wall(g, [cx - 10.0, cz + 4.0], [cx - 4.0, cz + 4.0], false);
        crate::town::drystone::wall(g, [cx - 9.6, cz + 4.4], [cx - 9.8, cz + 7.0], false);
    } else {
        crate::town::drystone::wall(g, [cx - 17.0, cz + 3.5], [cx - 2.5, cz + 5.5], true);
        crate::town::drystone::wall(g, [cx - 12.0, cz + 4.4], [cx - 12.6, cz + 8.6], false);
    }
}

/// A walkers' cairn at (`kx`, `kz`), in the lifted frame: stones of every size heaped in
/// rough rings, each ring narrower, to about one metre sixty, and the topmost on end.
pub(super) fn cairn(g: &mut Gen, kx: f32, kz: f32) {
    let r = |k: usize, salt: u32| {
        (hash(k as i32, (kx * 10.0) as i32 ^ (kz * 10.0) as i32, salt) & 0xffff) as f32 / 65535.0
    };
    let pal = [0x6e6a60, 0x77736a, 0x66625a, 0x7d796f, 0x5c584f, 0x837e70];
    let mut k = 0;
    // (ring radius, stone height there, stones in the ring)
    for (ring, (rad, y, count)) in [
        (1.15f32, 0.1f32, 13usize),
        (0.85, 0.35, 10),
        (0.6, 0.6, 8),
        (0.38, 0.85, 6),
        (0.18, 1.1, 4),
        (0.0, 1.35, 1),
    ]
    .iter()
    .enumerate()
    {
        for i in 0..*count {
            let a = (i as f32 + r(k, 601) * 0.6) / *count as f32 * TAU + ring as f32 * 0.7;
            let rr = rad * (0.85 + 0.3 * r(k, 602));
            let size = v3(
                0.3 + 0.25 * r(k, 603) - ring as f32 * 0.025,
                0.16 + 0.12 * r(k, 604),
                0.22 + 0.18 * r(k, 605),
            );
            let size = if ring == 5 {
                v3(0.22, 0.42, 0.16)
            } else {
                size
            };
            let rot = UnitQuaternion::from_euler_angles(
                (r(k, 606) - 0.5) * 0.6,
                -a + r(k, 607) * 0.8,
                (r(k, 608) - 0.5) * 0.6,
            );
            let m =
                tr(kx + a.sin() * rr, y + size.y * 0.3, kz + a.cos() * rr) * rot.to_homogeneous();
            g.p.col(pal[(r(k, 609) * 5.99) as usize])
                .cuboid_m(&m, size, (1.0, 1.0, 1.0));
            k += 1;
        }
    }
    // a few fallen off it into the grass
    for i in 0..5 {
        let a = r(100 + i, 610) * TAU;
        let d = 1.5 + 0.8 * r(100 + i, 611);
        let rot = UnitQuaternion::from_euler_angles((r(100 + i, 612) - 0.5) * 0.5, a, 0.0);
        let m = tr(kx + a.sin() * d, 0.04, kz + a.cos() * d) * rot.to_homogeneous();
        g.p.col(pal[(r(100 + i, 613) * 5.99) as usize]).cuboid_m(
            &m,
            v3(0.24, 0.12, 0.18),
            (1.0, 1.0, 1.0),
        );
    }
    g.c.colliders.push(Collider {
        min_x: kx - 1.1,
        max_x: kx + 1.1,
        min_z: kz - 1.1,
        max_z: kz + 1.1,
        h: 1.6,
        los: false,
    });
}
