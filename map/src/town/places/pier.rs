//! The pier off the Front: the fingerposts' "The Front". It is built with the old seafront
//! (`gen_beach`, in the Front's layer of its tile), not by the table's builders.
use super::*;

pub(in crate::town) const KIND: PlaceKind = PlaceKind { name: "pier", sign: Some((1, Some("The Front"))), ..PlaceKind::PLAIN };

/// The pier: a planked deck on iron legs from the promenade out over the sands, lamps and seats
/// down it and a pavilion of amusements on the head (`world::pier_deck` is its walking surface).
pub(in crate::town) fn pier(g: &mut Gen, cz: f32) {
    let (y, half, head) = (PIER_Y, PIER_HALF, PIER_HEAD_HALF);
    let (tu, tv) = tile_m(T_FENCE);
    let plank = |g: &mut Gen, x0: f32, x1: f32, hw: f32, y0: f32, y1: f32| {
        g.p.tex(T_FENCE).quad([v3(x0, y0, cz + hw), v3(x1, y1, cz + hw), v3(x1, y1, cz - hw), v3(x0, y0, cz - hw)], [((cz + hw) / tu, x0 / tv), ((cz + hw) / tu, x1 / tv), ((cz - hw) / tu, x1 / tv), ((cz - hw) / tu, x0 / tv)]);
        g.p.col(0x3d3228).cuboid(v3((x0 + x1) / 2.0, (y0 + y1) / 2.0 - 0.22, cz), v3(x1 - x0, 0.36, 2.0 * hw));
    };
    // the ramp up from the promenade, the neck, the head
    plank(g, BEACH0, BEACH0 + 16.0, half, PAVE_Y, y);
    plank(g, BEACH0 + 16.0, PIER_HEAD, half, y, y);
    plank(g, PIER_HEAD, PIER_END, head, y, y);
    // legs in pairs, braced
    let mut x = BEACH0 + 10.0;
    while x < PIER_END {
        let hw = if x > PIER_HEAD { head } else { half } - 0.5;
        let foot = ground_y(x, cz) - 1.2;
        for s in [-1.0f32, 1.0] {
            g.p.col(0x2c2f33).prism(&tr(x, foot, cz + s * hw), 0.16, 0.14, y - foot - 0.3, 6, false);
        }
        g.p.col(0x2c2f33).cuboid(v3(x, y - 0.9, cz), v3(0.12, 0.12, 2.0 * hw));
        x += 8.0;
    }
    // white railings both sides, and solid to walk into
    let rail = |g: &mut Gen, x0: f32, x1: f32, z: f32, y0: f32, y1: f32| {
        for h in [0.55f32, 1.05] {
            g.p.col(0xf0f0ec).quad2([v3(x0, y0 + h - 0.03, z), v3(x1, y1 + h - 0.03, z), v3(x1, y1 + h + 0.03, z), v3(x0, y0 + h + 0.03, z)], [(0.0, 0.0); 4]);
        }
        let n = ((x1 - x0) / 2.0).round().max(1.0) as usize;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            g.p.col(0xf0f0ec).cuboid(v3(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t + 0.55, z), v3(0.07, 1.1, 0.07));
        }
        g.c.colliders.push(Collider { min_x: x0, max_x: x1, min_z: z - 0.1, max_z: z + 0.1, h: 4.0, los: false });
    };
    for s in [-1.0f32, 1.0] {
        rail(g, BEACH0 + 0.6, BEACH0 + 16.0, cz + s * half, PAVE_Y, y);
        rail(g, BEACH0 + 16.0, PIER_HEAD, cz + s * half, y, y);
        rail(g, PIER_HEAD, PIER_END, cz + s * head, y, y);
        // across the step where the head widens, and the seaward end
        for (x, z0, z1) in [(PIER_HEAD, half, head)] {
            let (za, zb) = (cz + s * z0, cz + s * z1);
            for h in [0.55f32, 1.05] {
                g.p.col(0xf0f0ec).quad2([v3(x, y + h - 0.03, za), v3(x, y + h - 0.03, zb), v3(x, y + h + 0.03, zb), v3(x, y + h + 0.03, za)], [(0.0, 0.0); 4]);
            }
            g.c.colliders.push(Collider { min_x: x - 0.1, max_x: x + 0.1, min_z: za.min(zb), max_z: za.max(zb), h: 4.0, los: false });
        }
    }
    for h in [0.55f32, 1.05] {
        g.p.col(0xf0f0ec).quad2([v3(PIER_END, y + h - 0.03, cz - head), v3(PIER_END, y + h - 0.03, cz + head), v3(PIER_END, y + h + 0.03, cz + head), v3(PIER_END, y + h + 0.03, cz - head)], [(0.0, 0.0); 4]);
    }
    // the gateway on the promenade: two kiosks, a beam with the name, bollards to keep motors off
    let f = F::new(BEACH0 - 0.6, cz, 3);
    for s in [-1.0f32, 1.0] {
        let (x0, x1) = (s * (half + 0.2), s * (half + 3.0));
        g.cbox(&f, 0xf2efe2, x0.min(x1), -1.4, x0.max(x1), 1.4, 0.1, 3.0);
        g.cbox(&f, 0xb8322a, x0.min(x1) - 0.15, -1.55, x0.max(x1) + 0.15, 1.55, 3.0, 3.18);
        let (kx, kz) = f.p((x0 + x1) / 2.0, 0.0);
        g.p.col(0x2c4a6a).prism(&(tr(kx, 3.18, kz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous()), 2.2, 0.05, 1.7, 4, false);
        g.cbox(&f, 0x15161a, x0.min(x1) + 0.4, -1.44, x0.max(x1) - 0.4, -1.4, 1.1, 2.3);
        g.coll(&f, x0.min(x1), -1.4, x0.max(x1), 1.4, 3.2, false);
    }
    g.cbox(&f, 0x2c4a6a, -half - 0.2, -0.2, half + 0.2, 0.2, 3.6, 4.5);
    g.sign(&f, "SKELBY PIER", 0.0, 3.82, -0.22, 0.07, 0xf2d23c);
    for s in [-1.0f32, 1.0] {
        let (bx, bz) = f.p(s * 1.2, -1.0);
        g.p.col(0x1c1c1e).prism(&tr(bx, 0.1, bz), 0.12, 0.1, 0.95, 8, true);
        g.c.colliders.push(Collider { min_x: bx - 0.14, max_x: bx + 0.14, min_z: bz - 0.14, max_z: bz + 0.14, h: 1.0, los: false });
    }
    // lamps and seats down the neck
    let mut x = BEACH0 + 22.0;
    let mut k = 0;
    while x < PIER_HEAD - 4.0 {
        let s = if k % 2 == 0 { -1.0 } else { 1.0 };
        let z = cz + s * (half - 0.35);
        g.p.col(0x2c4a6a).prism(&tr(x, y, z), 0.07, 0.05, 3.2, 6, false);
        g.p.lamp.ball(v3(x, y + 3.35, z), v3(0.24, 0.24, 0.24), 8, 5, pal_uv(0xfff0c8));
        g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Lamp, pos: v3(x, y + 3.1, z), dir: v3(0.0, -1.0, 0.0), color: 0xfff0c8, power: 0.3 });
        g.p.col(0x6b5236).cuboid(v3(x + 3.0, y + 0.45, cz - s * (half - 0.5)), v3(1.8, 0.08, 0.45));
        g.p.col(0x6b5236).cuboid(v3(x + 3.0, y + 0.75, cz - s * (half - 0.3)), v3(1.8, 0.4, 0.06));
        g.p.col(0x2c2f33).cuboid(v3(x + 3.0, y + 0.22, cz - s * (half - 0.5)), v3(1.6, 0.44, 0.06));
        x += 11.0;
        k += 1;
    }
    // the pavilion: amusements on the landward front, a pitched roof with a turret at each corner
    let p = F::new(PIER_HEAD + 8.0, cz + 7.0, 2);
    g.lifted(y, |g| {
        let (w, d, h) = (14.0, 20.0, 5.0);
        g.fac(&p, F_ARCADE, (6.0, 0.0), (0.0, 0.0), 0.0, 4.2, false);
        g.fac(&p, F_BINGO, (12.0, 0.0), (6.0, 0.0), 0.0, 4.2, false);
        g.cbox(&p, 0xf2efe2, 12.0, 0.0, 14.0, 0.3, 0.0, 4.2);
        g.cbox(&p, 0xf2efe2, 0.0, 0.0, w, 0.3, 4.2, h);
        g.cbox(&p, 0xf2efe2, 0.0, 0.3, w, d, 0.0, h);
        g.gable_roof(&p, T_SLATE, T_FENCE, 0.0, 0.0, w, d, h, 3.4, 0.4);
        for (x, z) in [(0.0f32, 0.0f32), (w, 0.0), (0.0, d), (w, d)] {
            let (wx, wz) = p.p(x, z);
            g.p.col(0xf2efe2).prism(&tr(wx, 0.0, wz), 1.1, 1.1, h + 1.6, 8, false);
            g.p.col(0x2c4a6a).prism(&tr(wx, h + 1.6, wz), 1.35, 0.04, 2.6, 8, false);
        }
        let (fx, fz) = p.p(w / 2.0, d / 2.0);
        g.p.col(0xdedede).prism(&tr(fx, h + 3.4, fz), 0.05, 0.04, 5.0, 5, false);
        g.p.col(0xb8322a).cuboid(v3(fx, h + 7.9, fz + 0.7), v3(0.04, 0.8, 1.4));
        g.coll(&p, 0.0, 0.0, w, d, h + 3.0, true);
    });
}
