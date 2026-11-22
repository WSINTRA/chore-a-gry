//! The map seen from a long way off: for any cell, a cheap stand-in for what `gen_cell` will
//! build there, worked out from the same plan and rules without building the cell. Buildings
//! are plain boxes with a roof colour, a little smaller than the real thing so that they are
//! hidden inside it once the real cell is loaded; trees, woods and hedges are low blobs and
//! strips that the renderer leaves out wherever the real cell is drawn (`render.rs`,
//! `far_terrain`).
use super::places::{viaduct_deck, MAST_H, VIADUCT_HALF, VIADUCT_PIER, VIADUCT_PIERS};
use super::*;
use crate::meshgen::Geo;

#[derive(Default)]
pub struct FarCell {
    /// Buildings and structures (palette colours). Safe to draw under the real cell.
    pub hard: Geo,
    /// Trees, woods, hedges and walls. Only for cells that are not loaded.
    pub soft: Geo,
    /// What the middle of the block is covered with (a tiling texture id).
    pub inner: usize,
    /// What lies between the block and the carriageway.
    pub verge: usize,
}

#[derive(Clone, Copy)]
enum Roof {
    Flat,
    Gable(f32),
    Hip(f32),
}

const INSET: f32 = 0.5;

/// Highest ground under a rectangle of a frame: the floor a building there stands on
/// (the same sampling as `Gen::level`).
fn level(f: &F, x0: f32, z0: f32, x1: f32, z1: f32) -> f32 {
    let mut h = f32::MIN;
    for i in 0..=4 {
        for j in 0..=4 {
            let (a, b) = f.p(x0 + (x1 - x0) * i as f32 / 4.0, z0 + (z1 - z0) * j as f32 / 4.0);
            h = h.max(ground_y(a, b));
        }
    }
    h
}

fn col(g: &mut Geo, hex: u32) -> &mut Geo {
    g.uv_fix = Some(pal_uv(hex));
    g
}

/// A building as a box standing on `floor`, `h` to the eaves, with its roof; the ridge runs
/// along local x. Everything is drawn `INSET` inside the real walls and roof.
fn block(g: &mut Geo, f: &F, walls: u32, roof_hex: u32, x0: f32, z0: f32, x1: f32, z1: f32, floor: f32, h: f32, roof: Roof) {
    let (a, b, c, d) = f.aabb(x0 + INSET, z0 + INSET, x1 - INSET, z1 - INSET);
    let top = floor + h - INSET;
    col(g, walls).cuboid(v3((a + c) / 2.0, (floor - 3.0 + top) / 2.0, (b + d) / 2.0), v3(c - a, top - floor + 3.0, d - b));
    let (rise, hip) = match roof {
        Roof::Flat => {
            col(g, roof_hex).cuboid(v3((a + c) / 2.0, top + 0.06, (b + d) / 2.0), v3(c - a - 0.2, 0.12, d - b - 0.2));
            return;
        }
        Roof::Gable(r) => (r - 0.2, 0.0),
        Roof::Hip(r) => (r - 0.2, (z1 - z0) / 2.0),
    };
    let (zc, xa, xb) = ((z0 + z1) / 2.0, x0 + INSET + hip, x1 - INSET - hip);
    let (e0, e1, e2, e3) = (f.v(x0 + INSET, top, z0 + INSET), f.v(x1 - INSET, top, z0 + INSET), f.v(x1 - INSET, top, z1 - INSET), f.v(x0 + INSET, top, z1 - INSET));
    let (r0, r1) = (f.v(xa, top + rise, zc), f.v(xb, top + rise, zc));
    let g = col(g, roof_hex);
    g.quad([r0, r1, e1, e0], [(0.0, 0.0); 4]);
    g.quad([e3, e2, r1, r0], [(0.0, 0.0); 4]);
    g.quad([e3, r0, r0, e0], [(0.0, 0.0); 4]);
    g.quad([r1, e2, e1, r1], [(0.0, 0.0); 4]);
}

fn round(g: &mut Geo, hex: u32, x: f32, z: f32, r0: f32, r1: f32, y0: f32, y1: f32, sides: usize) {
    col(g, hex).prism(&tr(x, y0, z), r0, r1, y1 - y0, sides, true);
}

/// A terrace of `n` houses in the row's own frame, in runs of four that step down a slope.
fn terrace(g: &mut Geo, f: &F, n: usize) {
    let mut k = 0;
    while k < n {
        let m = (n - k).min(4);
        let floor = (k..k + m).map(|i| level(f, i as f32 * 4.8, 0.0, (i + 1) as f32 * 4.8, 8.0)).fold(f32::MAX, f32::min);
        block(g, f, 0x7a4a3a, 0x4a4e55, k as f32 * 4.8, 0.0, (k + m) as f32 * 4.8, 8.0, floor, 5.6, Roof::Gable(2.4));
        k += m;
    }
}

fn shed(g: &mut Geo, f: &F, bays: usize, d: f32) {
    let w = bays as f32 * 12.0;
    block(g, f, 0x7d8a8f, 0x6f7b80, 0.0, 0.0, w, d, level(f, 0.0, 0.0, w, d), 6.0, Roof::Gable(2.2));
}

fn stack(g: &mut Geo, x: f32, z: f32, h: f32) {
    let y = ground_y(x, z);
    round(g, 0x7a4a3a, x, z, 1.4, 0.8, y - 1.0, y + h - 0.6, 8);
}

/// Front and back of a town-centre block in a frame centred on it (`centre_block`): what is
/// there whichever way its random choices fall.
fn centre(g: &mut Geo, c: &F) {
    let front = {
        let (a, b) = c.p(-24.0, -28.5);
        F::new(a, b, c.rot)
    };
    let back = {
        let (a, b) = c.p(24.0, 28.5);
        F::new(a, b, c.rot ^ 1)
    };
    block(g, &front, 0x8a5a48, 0x55524c, 0.0, 0.0, 48.0, 10.0, level(&front, 0.0, 0.0, 48.0, 10.0), 6.6, Roof::Flat);
    block(g, &back, 0x8a5a48, 0x55524c, 0.0, 0.0, 30.0, 10.0, level(&back, 0.0, 0.0, 30.0, 10.0), 6.6, Roof::Flat);
}

fn sub(c: &F, x: f32, z: f32) -> F {
    let (a, b) = c.p(x, z);
    F::new(a, b, c.rot)
}

/// A tree as a blob on the ground: broadleaf (a flattened ball) or, `pine`, a cone.
pub(super) fn blob(g: &mut Geo, x: f32, z: f32, h: f32, pine: bool, shade: u32) {
    let y = ground_y(x, z);
    let hex = if pine { [0x24402a, 0x1f3826, 0x2a4630][shade as usize % 3] } else { [0x35542b, 0x2f4a26, 0x3d5c2e, 0x2a4322][shade as usize % 4] };
    if pine {
        col(g, hex).prism(&tr(x, y + h * 0.18, z), h * 0.26, 0.05, h * 0.82, 6, false);
    } else {
        g.ball(v3(x, y + h * 0.62, z), v3(h * 0.42, h * 0.4, h * 0.42), 6, 4, pal_uv(hex));
    }
}

/// The stand-in for a cell. Cheap: a few height samples and a handful of boxes.
pub fn far_cell(ci: i32, cj: i32) -> FarCell {
    if crate::roads::on() {
        return super::graph::far_tile(ci, cj);
    }
    let mut out = FarCell { inner: T_GRASS, verge: T_TARMAC, ..Default::default() };
    let kind = cell_kind(ci, cj);
    let (cx, cz) = block_center(ci, cj);
    let lm = plan().landmark(ci, cj);
    if kind == CellKind::Sea {
        return out;
    }
    if kind == CellKind::Beach {
        if lm.map_or(false, |l| l.kind == Kind::Pier) {
            let g = &mut out.hard;
            col(g, 0x5a4a3a).cuboid(v3((BEACH0 + 16.0 + PIER_HEAD) / 2.0, PIER_Y - 0.4, cz), v3(PIER_HEAD - BEACH0 - 16.0, 0.5, 2.0 * PIER_HALF - 0.4));
            col(g, 0x5a4a3a).cuboid(v3((PIER_HEAD + PIER_END) / 2.0, PIER_Y - 0.4, cz), v3(PIER_END - PIER_HEAD - 0.4, 0.5, 2.0 * PIER_HEAD_HALF - 0.4));
            col(g, 0xe6e3d6).cuboid(v3(PIER_HEAD + 18.0, PIER_Y + 2.3, cz), v3(19.0, 4.4, 13.0));
            col(g, 0x4a4e55).cuboid(v3(PIER_HEAD + 18.0, PIER_Y + 5.4, cz), v3(17.0, 1.8, 6.0));
        }
        return out;
    }
    let d = district(ci, cj);
    let h = &mut out.hard;
    if d == District::Country {
        let land = land_of(ci, cj);
        let rug = ruggedness(cx, cz);
        out.verge = if rug > 0.5 { T_MOOR } else { T_GRASS };
        out.inner = match land {
            Land::Meadow => T_FIELD,
            Land::Crop => T_CROP,
            Land::Moor => T_MOOR,
            _ => T_GRASS,
        };
        let s = &mut out.soft;
        // field boundaries: hedges as dark strips, walls as grey ones
        let hh = hash(ci, cj, 51) % 100;
        let wall = rug > 0.5 || (rug > 0.3 && hh % 2 == 0);
        if (land != Land::Moor || rug < 0.6) && lm.map_or(true, |l| !matches!(l.kind, Kind::Mast | Kind::EngineHouse)) {
            let (hex, top, w) = if wall { (0x6e6a60, 1.1, 0.5) } else { (0x2c4420, 1.8, 1.1) };
            let e = 31.5;
            // as `country`: no boundary on a side whose road the plan has left out, and the
            // others run on to the block's edge there
            let rd = sides(ci, cj);
            let gone = [rd[1] == Road::None, rd[3] == Road::None, rd[0] == Road::None, rd[2] == Road::None];
            let ext = |k: usize| if gone[k] { 40.0 } else { e };
            let mut strip = |s: &mut Geo, ax: f32, az: f32, bx: f32, bz: f32| {
                let len = (bx - ax).hypot(bz - az).max(0.01);
                let n = v3(-(bz - az) / len * w / 2.0, 0.0, (bx - ax) / len * w / 2.0);
                // two lengths, so the strip follows the ground
                for k in 0..2 {
                    let (t0, t1) = (k as f32 / 2.0, (k + 1) as f32 / 2.0);
                    let (px, pz, qx, qz) = (ax + (bx - ax) * t0, az + (bz - az) * t0, ax + (bx - ax) * t1, az + (bz - az) * t1);
                    let (pa, pb) = (v3(px, ground_y(px, pz), pz), v3(qx, ground_y(qx, qz), qz));
                    let up = v3(0.0, top, 0.0);
                    let g = col(s, hex);
                    g.quad2([pa - n, pb - n, pb - n + up, pa - n + up], [(0.0, 0.0); 4]);
                    g.quad2([pb + n, pa + n, pa + n + up, pb + n + up], [(0.0, 0.0); 4]);
                    g.quad2([pa - n + up, pb - n + up, pb + n + up, pa + n + up], [(0.0, 0.0); 4]);
                }
            };
            for (side, (x0, z0, x1, z1)) in [(-ext(2), -e, ext(3), -e), (-ext(2), e, ext(3), e), (-e, -ext(0), -e, ext(1)), (e, -ext(0), e, ext(1))].into_iter().enumerate() {
                if (land == Land::Beck && side >= 2) || gone[side] || lm.map_or(false, |l| matches!(l.kind, Kind::Harbour | Kind::Rail | Kind::Station)) {
                    continue;
                }
                strip(s, cx + x0, cz + z0, cx + x1, cz + z1);
            }
            for (a, b) in lanes::inner_lines(ci, cj) {
                strip(s, a.0, a.1, b.0, b.1);
            }
            if !wall {
                for (side, t, hgt) in hedge_trees(ci, cj) {
                    if gone[side] {
                        continue;
                    }
                    let (x, z) = [(cx + t, cz - e), (cx + t, cz + e), (cx - e, cz + t), (cx + e, cz + t)][side];
                    blob(s, x, z, hgt, false, (t.abs() as u32) * 7);
                }
            }
        }
        match land {
            Land::Wood | Land::Pines => {
                let pine = land == Land::Pines;
                for k in 0..(if pine { 18 } else { 13 }) {
                    let hk = hash(ci, cj, 300 + k);
                    let (gx, gz) = ((k % 4) as f32, (k / 4) as f32);
                    let (x, z) = (cx - 23.0 + gx * 15.0 + (hk % 9) as f32 - 4.0, cz - 23.0 + gz * 11.5 + ((hk >> 8) % 9) as f32 - 4.0);
                    blob(s, x.clamp(cx - 28.0, cx + 28.0), z.clamp(cz - 28.0, cz + 28.0), if pine { 14.5 } else { 11.5 } + (hk >> 16) as f32 % 3.0, pine, hk >> 4);
                }
                // and over the roads the plan has left out, as the cell has it
                let rd = sides(ci, cj);
                let gone = [rd[1] == Road::None, rd[3] == Road::None, rd[0] == Road::None, rd[2] == Road::None];
                for (k, off) in [(0usize, (0.0f32, -35.5f32)), (1, (0.0, 35.5)), (2, (-35.5, 0.0)), (3, (35.5, 0.0))] {
                    if !gone[k] {
                        continue;
                    }
                    for q in 0..6 {
                        let hk = hash(ci * 4 + k as i32, cj, 360 + q);
                        let (t, o) = (-33.0 + q as f32 * 13.0 + (hk % 7) as f32, (hk >> 8) as f32 % 7.0 - 3.5);
                        let (x, z) = if k < 2 { (cx + t, cz + off.1 + o) } else { (cx + off.0 + o, cz + t) };
                        blob(s, x, z, 9.0 + (hk >> 16) as f32 % 6.0, pine, hk >> 4);
                    }
                }
            }
            Land::Beck => {
                if lm.map_or(true, |l| l.kind != Kind::Harbour) {
                    for (dx, side, t) in water::beck_trees(ci, cj) {
                        let (off, wide) = beck_course(cx + dx);
                        let z = cz + off + side * (9.0 * wide + 2.5);
                        if (z - cz).abs() < 30.0 {
                            blob(s, cx + dx, z, t, false, (dx.abs() as u32) * 5);
                        }
                    }
                }
            }
            Land::Farm => {
                terrace(h, &F::new(cx - 18.0, cz - 20.0, 1), 2);
                shed(h, &F::new(cx - 2.0, cz - 20.0, 0), 2, 14.0);
            }
            _ => {}
        }
        match lm.map(|l| l.kind) {
            Some(Kind::Viaduct) => {
                if let Some(deck) = viaduct_deck(ci, cj) {
                    let soffit = deck - 1.3;
                    let buried = |z: f32| ground_y(cx, cz + z) > soffit - 2.5;
                    for p in VIADUCT_PIERS {
                        let foot = ground_y(cx, cz + p) - 2.0;
                        if foot + 2.0 > soffit - 4.5 {
                            continue;
                        }
                        col(h, 0x7a4a3a).cuboid(v3(cx, (foot + soffit) / 2.0, cz + p), v3(2.0 * VIADUCT_HALF - 0.4, soffit - foot, 2.0 * VIADUCT_PIER - 0.4));
                        // haunches, so the spans read as arches
                        for s in [-1.0f32, 1.0] {
                            col(h, 0x7a4a3a).cuboid(v3(cx, soffit - 1.7, cz + p + s * (VIADUCT_PIER + 0.55)), v3(2.0 * VIADUCT_HALF - 0.4, 3.4, 0.9));
                            col(h, 0x7a4a3a).cuboid(v3(cx, soffit - 0.9, cz + p + s * (VIADUCT_PIER + 1.7)), v3(2.0 * VIADUCT_HALF - 0.4, 1.4, 1.4));
                        }
                    }
                    if !(buried(-40.0) && buried(0.0) && buried(40.0)) {
                        col(h, 0x7a4a3a).cuboid(v3(cx, deck - 0.75, cz), v3(2.0 * VIADUCT_HALF - 0.3, 1.5, 79.6));
                        col(h, 0x6f463a).cuboid(v3(cx, deck + 0.55, cz), v3(2.0 * VIADUCT_HALF - 0.3, 1.2, 79.6));
                    }
                }
            }
            Some(Kind::Harbour) => {
                // the net sheds, the smoke house and the ice store
                for k in 0..5 {
                    let f = F::new(cx - 24.0 + k as f32 * 6.2, cz - 24.0, 1);
                    block(h, &f, 0x1c1c1e, 0x9a5a3c, 0.0, 0.0, 5.0, 6.0, level(&f, 0.0, 0.0, 5.0, 6.0), 3.0, Roof::Gable(1.5));
                }
                let f = F::new(cx - 26.0, cz + 14.0, 0);
                block(h, &f, 0x7a4a3a, 0x9a5a3c, 0.0, 0.0, 18.0, 9.0, level(&f, 0.0, 0.0, 18.0, 9.0), 4.2, Roof::Gable(2.6));
                let f = F::new(cx + 6.0, cz + 16.0, 0);
                block(h, &f, 0x7d8a8f, 0x7d8a8f, 0.0, 0.0, 12.0, 8.0, level(&f, 0.0, 0.0, 12.0, 8.0), 3.4, Roof::Flat);
            }
            Some(Kind::Station) => {
                let f = F::new(cx, cz, 0);
                let fl = level(&f, -3.0, -30.0, 12.0, 30.0);
                block(h, &f, 0x7a4a3a, 0x4a4e55, 6.4, -9.0, 13.4, 9.0, fl, 4.9, Roof::Flat);
                block(h, &f, 0x2a4a7a, 0x8a8f94, -1.4, -24.0, 1.4, 8.4, fl + 0.45, 3.6, Roof::Flat);
                col(h, 0x9a978f).cuboid(v3(cx + 4.1, fl + 0.5, cz), v3(4.0, 1.0, 51.0));
            }
            Some(Kind::Mast) => {
                let y = ground_y(cx, cz);
                round(h, 0xc8807a, cx, cz, 0.6, 0.6, y, y + MAST_H - 0.5, 3);
                round(h, 0xe8e6de, cx, cz, 0.42, 0.36, y + MAST_H - 0.5, y + MAST_H + 8.6, 6);
            }
            Some(Kind::EngineHouse) => {
                let f = F::new(cx - 4.0, cz - 5.5, 0);
                let fl = level(&f, 0.0, 0.0, 8.0, 11.0);
                // the shell is hollow: stand-in walls only, as two slabs
                col(h, 0x77736a).cuboid(v3(cx, fl + 4.5, cz - 5.0), v3(7.4, 11.0, 0.5));
                col(h, 0x77736a).cuboid(v3(cx, fl + 4.5, cz + 5.0), v3(7.4, 11.0, 0.5));
                col(h, 0x77736a).cuboid(v3(cx - 3.5, fl + 4.0, cz), v3(0.5, 10.0, 9.5));
                col(h, 0x77736a).cuboid(v3(cx + 3.5, fl + 3.4, cz), v3(0.5, 8.8, 9.5));
                let y = ground_y(cx + 9.0, cz + 2.0);
                round(h, 0x6e6a60, cx + 9.0, cz + 2.0, 1.6, 0.9, y - 1.0, y + 21.3, 8);
            }
            _ => {}
        }
        return out;
    }
    // town
    let c = F::new(cx, cz, lm.map_or(0, |l| l.rot));
    out.inner = match (kind, d) {
        (CellKind::Lot, _) => T_TARMAC,
        (CellKind::Park, _) => T_GRASS,
        (CellKind::Place, _) => match lm.map(|l| l.kind) {
            Some(Kind::Market) => T_COBBLE,
            Some(Kind::BusStation | Kind::School | Kind::PostOffice | Kind::Chippy) => T_TARMAC,
            Some(Kind::Scrapyard) => T_CONCRETE,
            _ => T_GRASS,
        },
        (_, District::Suburb | District::Downtown) => T_GRASS,
        (_, District::OldTown) => T_PAVE,
        (_, District::Industrial) => T_CONCRETE,
        _ => T_TARMAC,
    };
    match kind {
        CellKind::Park => {
            let s = &mut out.soft;
            for (x, z, t) in park_trees(ci, cj) {
                blob(s, x, z, t, false, (x.abs() as u32) * 3);
            }
        }
        CellKind::Lot => {
            let f = F::new(cx + 18.0, cz - 12.0, 1);
            block(h, &f, 0xb9a98a, 0x7d8a8f, 0.0, 0.0, 36.0, 16.0, level(&f, 0.0, 0.0, 36.0, 16.0), 5.0, Roof::Gable(2.0));
        }
        CellKind::Place => match lm.map(|l| l.kind) {
            Some(Kind::Church) => {
                let fl = level(&c, -14.0, -5.0, 22.0, 10.0);
                block(h, &c, 0x7d786c, 0x4a4e55, -8.0, -2.0, 16.0, 10.0, fl, 8.0, Roof::Gable(5.2));
                block(h, &c, 0x7d786c, 0x4a4e55, -14.0, 1.0, -8.0, 7.0, fl, 19.0, Roof::Flat);
                let (sx, sz) = c.p(-11.0, 4.0);
                col(h, 0x56606a).prism(&(tr(sx, fl + 18.4, sz) * UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous()), 3.0, 0.05, 10.4, 4, false);
                let s = &mut out.soft;
                for (x, z, t) in [(-24.0, 22.0, 8.5), (25.0, 9.0, 7.5), (-21.0, -4.0, 7.0), (24.0, -27.0, 9.0)] {
                    let (wx, wz) = c.p(x, z);
                    blob(s, wx, wz, t, true, 1);
                }
            }
            Some(Kind::Market) => {
                let f = sub(&c, -24.0, 20.5);
                block(h, &f, 0x8a5a48, 0x55524c, 0.0, 0.0, 48.0, 10.0, level(&f, 0.0, 0.0, 48.0, 10.0), 9.6, Roof::Flat);
            }
            Some(Kind::BusStation) => {
                let fl = level(&c, -26.0, 1.0, 26.0, 9.0);
                let (a, b, cc, dd) = c.aabb(-26.5, 0.0, 26.5, 9.5);
                col(h, 0xa9a69c).cuboid(v3((a + cc) / 2.0, fl + 3.3, (b + dd) / 2.0), v3(cc - a, 0.3, dd - b));
                let o = sub(&c, 12.0, 14.0);
                block(h, &o, 0xb9a98a, 0x55524c, 0.0, 0.0, 16.0, 10.0, level(&o, 0.0, 0.0, 16.0, 10.0), 3.6, Roof::Flat);
            }
            Some(Kind::Football) => {
                let fl = level(&c, -28.0, -14.0, 28.0, 20.0);
                let (a, b, cc, dd) = c.aabb(-21.5, -25.4, 21.5, -16.5);
                col(h, 0x7d8a8f).cuboid(v3((a + cc) / 2.0, fl + 6.3, (b + dd) / 2.0), v3(cc - a, 0.5, dd - b));
                let (a, b, cc, dd) = c.aabb(-21.5, -25.6, 21.5, -25.2);
                col(h, 0x7a4a3a).cuboid(v3((a + cc) / 2.0, fl + 3.2, (b + dd) / 2.0), v3(cc - a, 6.4, dd - b));
                for (x, z) in [(-28.5f32, -28.0f32), (28.5, -28.0), (-28.5, 28.5), (28.5, 28.5)] {
                    let (wx, wz) = c.p(x, z);
                    let y = ground_y(wx, wz);
                    round(h, 0x6a6f74, wx, wz, 0.28, 0.2, y, y + 21.6, 5);
                    col(h, 0x3c4044).cuboid(v3(wx, y + 22.0, wz), v3(2.4, 1.8, 2.4));
                }
            }
            Some(Kind::Cemetery) => {
                let k = sub(&c, -4.0, 10.0);
                block(h, &k, 0x7d786c, 0x4a4e55, 0.0, 0.0, 8.0, 12.0, level(&k, 0.0, 0.0, 8.0, 12.0), 4.6, Roof::Flat);
                let s = &mut out.soft;
                for (x, z, t) in [(-27.5, -28.0, 8.0), (27.5, -28.0, 8.5), (-27.5, 27.5, 9.0), (27.0, 27.0, 7.5)] {
                    let (wx, wz) = c.p(x, z);
                    blob(s, wx, wz, t, true, 2);
                }
            }
            Some(Kind::School) => {
                let m = sub(&c, -27.0, -24.0);
                let fl = level(&m, 0.0, 0.0, 55.0, 16.0);
                block(h, &m, 0x9aa7ad, 0x55524c, 0.0, 0.0, 42.0, 11.0, fl, 6.4, Roof::Flat);
                block(h, &m, 0xb9a98a, 0x55524c, 42.0, 0.0, 55.0, 16.0, fl, 8.0, Roof::Flat);
            }
            Some(Kind::Pub) => {
                let p = sub(&c, -27.0, -28.0);
                block(h, &p, 0x7a4a3a, 0x4a4e55, 0.0, 0.0, 12.0, 10.0, level(&p, 0.0, 0.0, 12.0, 10.0), 6.6, Roof::Gable(2.8));
            }
            Some(Kind::PostOffice | Kind::Chippy) => centre(h, &c),
            Some(Kind::Shops) => {
                let p = sub(&c, -24.0, -14.0);
                block(h, &p, 0x8a5a48, 0x55524c, 0.0, 0.0, 48.0, 10.0, level(&p, 0.0, 0.0, 48.0, 10.0), 6.6, Roof::Flat);
            }
            Some(Kind::Scrapyard) => {
                // the sheeted fence shows from a distance as a low grey band
                for (x0, z0, x1, z1) in [(-30.0, -30.2, 30.0, -29.8), (-30.0, 29.8, 30.0, 30.2), (-30.2, -30.0, -29.8, 30.0), (29.8, -30.0, 30.2, 30.0)] {
                    let (a, b, cc, dd) = c.aabb(x0, z0, x1, z1);
                    let y = ground_y((a + cc) / 2.0, (b + dd) / 2.0);
                    col(&mut out.soft, 0x7d8a8f).cuboid(v3((a + cc) / 2.0, y + 1.2, (b + dd) / 2.0), v3(cc - a, 2.6, dd - b));
                }
            }
            _ => {}
        },
        _ => match d {
            District::Suburb => {
                for f in [F::new(cx - 30.0, cz - 23.0, 0), F::new(cx + 30.0, cz + 23.0, 1)] {
                    for k in 0..4 {
                        let x = k as f32 * 16.0;
                        block(h, &f, 0xcfc8b4, 0x9a5a3c, x, 0.0, x + 12.0, 7.5, level(&f, x, 0.0, x + 12.0, 7.5), 5.4, Roof::Hip(2.5));
                    }
                }
            }
            District::OldTown => {
                terrace(h, &F::new(cx - 28.8, cz - 28.5, 0), 12);
                terrace(h, &F::new(cx + 28.8, cz + 28.5, 1), 12);
                terrace(h, &F::new(cx - 28.5, cz + 9.6, 2), 4);
                terrace(h, &F::new(cx + 28.5, cz - 9.6, 3), 4);
            }
            District::Downtown => match tower_floors(ci, cj) {
                Some(floors) => {
                    let f = F::new(cx - 22.0, cz - 24.0, 0);
                    let (fl, top) = (level(&f, 0.0, 0.0, 24.0, 18.0), 3.2 + floors as f32 * 2.8);
                    block(h, &f, 0xa9a59a, 0x55524c, 0.0, 0.0, 24.0, 18.0, fl, top, Roof::Flat);
                    block(h, &f, 0x8d8b84, 0x55524c, 8.0, 6.0, 16.0, 12.0, fl, top + 3.2, Roof::Flat);
                }
                None => {
                    let top = deck_floors(ci, cj) as f32 * 2.8;
                    for f in [F::new(cx - 26.0, cz - 26.0, 0), F::new(cx + 26.0, cz + 26.0, 1)] {
                        block(h, &f, 0xb9a98a, 0x55524c, 0.0, 0.0, 48.0, 9.0, level(&f, 0.0, 0.0, 52.0, 9.0), top, Roof::Flat);
                    }
                }
            },
            District::Midtown => centre(h, &F::new(cx, cz, 0)),
            District::Industrial => match works_kind(ci, cj) {
                0 => shed(h, &F::new(cx - 24.0, cz - 26.0, 0), 4, 26.0),
                1 => {
                    for (x, z, r, t) in [(cx - 13.0, cz - 10.0, 14.0f32, 44.0f32), (cx + 15.0, cz + 8.0, 12.0, 38.0)] {
                        let y = ground_y(x, z);
                        round(h, 0x8f8d86, x, z, r * 0.94, r * 0.6, y - 1.0, y + t * 0.72, 12);
                        round(h, 0x94928a, x, z, r * 0.6, r * 0.64, y + t * 0.72, y + t - 0.6, 12);
                    }
                    stack(h, cx + 20.0, cz - 20.0, 52.0);
                }
                k => {
                    if k == 2 {
                        let y = ground_y(cx - 12.0, cz - 12.0);
                        round(h, 0x4f6a5a, cx - 12.0, cz - 12.0, 10.4, 10.4, y - 1.0, y + 12.6, 12);
                    } else {
                        shed(h, &F::new(cx - 26.0, cz - 26.0, 0), 2, 20.0);
                    }
                    shed(h, &F::new(cx + 26.0, cz + 26.0, 1), 2, 18.0);
                    stack(h, cx + 18.0, cz - 18.0, 36.0);
                }
            },
            District::Beach => {
                let f = F::new(cx + 28.5, cz - 27.0, 3);
                block(h, &f, 0xd8cfc0, 0x4a4e55, 0.0, 0.0, 54.0, 10.0, level(&f, 0.0, 0.0, 54.0, 10.0), 8.4, Roof::Gable(3.0));
                terrace(h, &F::new(cx - 28.5, cz + 28.8, 2), 12);
            }
            District::Country => {}
        },
    }
    out
}
