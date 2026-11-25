//! The Quarry's rock (`roads::hill`, `network.txt` `hill`): what the 4 m ground lattice cannot
//! make. The near-vertical band of the collapsed face as jointed sandstone blocks standing on the
//! scree (`hill::crag_blocks`: solid, each course set back from the one under it, so nothing
//! overhangs), the scree strewn with fallen blocks, and the sandstone cap: slabs and outcrops
//! along the summit ridge and round the top, and the rock faces of the old quarry pit by the
//! summit (the pit itself is a `rise` in `network.txt`). And the furniture of walking it: a
//! kissing gate wherever a path goes through a wall, the moor wall across the col with its gate,
//! a fence down the south shoulder, the car park on Keld Lane with its estate board (the
//! author's parody trust, "National Trust Me Bro", with an emblem of our own: a hill with one
//! sheer side) and another at the wood gate. Each tile builds what stands in it.
use super::*;
use crate::roads::hill::{crag_blocks, Hill};
use crate::roads::{add, dist, lerp, mul, sub, unit, Class, Net, P};
use super::graph::{field_at, field_land, hill_cover};

/// The old quarry pit on the summit ridge: its middle (from the summit, bearing and metres) and
/// how far its rim is from it.
pub(crate) const PIT: (f32, f32, f32) = (115.0, 22.0, 9.0);

fn mine(x0: f32, z0: f32, p: P) -> bool {
    p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL
}

/// A block of sandstone: centre on the map, absolute bottom and top, half its length along
/// `along` (a unit vector) and half its depth across, solid if `solid`.
fn block(g: &mut Gen, c: P, y0: f32, y1: f32, half_w: f32, half_d: f32, along: P, solid: bool) {
    let f = F::free(c[0], c[1], along[0], along[1]);
    let m = f.mat(0.0, (y0 + y1) * 0.5, 0.0);
    let (tu, tv) = tile_m(T_CRAG);
    let s = v3(half_w * 2.0, y1 - y0, half_d * 2.0);
    g.p.tex(T_CRAG).cuboid_m(&m, s, (s.x / tu, s.z / tu, s.y / tv));
    if solid {
        g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: along[0], az: along[1], hx: half_w, hz: half_d, h: y1, los: true });
    }
}

/// Everything of The Quarry's rock that stands in the tile at (x0, z0).
pub(super) fn build(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    for h in &n.layout.hills {
        let (d, _) = h.polar([x0 + CELL * 0.5, z0 + CELL * 0.5]);
        if d > h.reach + CELL {
            continue;
        }
        if d < h.crag.r_scree + CELL {
            face(g, h, x0, z0);
            scree(g, h, x0, z0);
            cap(g, h, x0, z0);
        }
        gates(g, n, h, x0, z0);
    }
    car_park(g, n, x0, z0);
    mine_traces(g, x0, z0);
}

/// The old mine's traces (with Blea Rigg Mine's engine house, `places::engine_house`): the
/// blocked drift mouth in its bank (a `rise` in `network.txt`), looking out from it, and the
/// ruined powder magazine, where they stand.
pub(crate) const MINE: [(f32, f32); 2] = [(-1680.0, 879.0), (-1658.0, 912.0)];

fn mine_traces(g: &mut Gen, x0: f32, z0: f32) {
    let (m, mag) = (MINE[0], MINE[1]);
    if mine(x0, z0, [m.0, m.1]) {
        // the portal: a stone face set into the bank, piers and a lintel round an opening
        // boarded up long since, looking away from the bank's middle
        let out = unit(sub([m.0, m.1], [-1688.0, 890.0]));
        let f = F::facing(m.0, m.1, out);
        let gy = ground_y(m.0, m.1);
        g.lifted(gy, |g| {
            g.tblock(&f, T_STONE, -3.0, -0.3, 3.0, 1.5, -1.0, 3.6);
            g.cbox(&f, 0x14120e, -1.1, -0.34, 1.1, -0.28, 0.0, 2.3);
            for k in 0..6 {
                let y = 0.1 + k as f32 * 0.37;
                g.cbox(&f, [0x4a3a2a, 0x5a4632, 0x3e3024][k % 3], -1.05, -0.4, 1.05, -0.34, y, y + 0.32);
            }
            g.tblock(&f, T_STONE, -1.4, -0.5, 1.4, -0.3, 2.3, 2.8);
            g.coll(&f, -3.0, -0.3, 3.0, 1.5, 3.6, true);
        });
    }
    if mine(x0, z0, [mag.0, mag.1]) {
        // the powder magazine: a little square of thick stone walls, roofless, broken down
        // unevenly, its doorway away from the mine
        let f = F::new(mag.0, mag.1, 1);
        let gy = g.level(&f, -1.8, -1.8, 1.8, 1.8);
        g.lifted(gy, |g| {
            let t = 0.45;
            for (x0, z0, x1, z1, top) in [(-1.8f32, -1.8f32, -0.5f32, -1.8 + t, 2.1f32), (0.5, -1.8, 1.8, -1.8 + t, 1.5), (-1.8, 1.8 - t, 1.8, 1.8, 2.4), (-1.8, -1.8 + t, -1.8 + t, 1.8 - t, 1.9), (1.8 - t, -1.8 + t, 1.8, 1.8 - t, 1.2)] {
                g.tblock(&f, T_STONE, x0, z0, x1, z1, -0.6, top);
                g.coll(&f, x0, z0, x1, z1, top, true);
            }
        });
    }
}

/// The crag: its blocks (`hill::crag_blocks`), each standing on the scree with its face looking
/// out from the summit.
fn face(g: &mut Gen, h: &Hill, x0: f32, z0: f32) {
    for (c, y0, y1, hw, hd, out) in crag_blocks(h) {
        if !mine(x0, z0, c) {
            continue;
        }
        // (a few degrees off square to the face, so the joints do not line up)
        let k = hash(c[0] as i32, c[1] as i32, 951);
        let a = ((k % 100) as f32 / 100.0 - 0.5) * 0.25;
        let t = [-out[1], out[0]];
        let along = [t[0] * a.cos() - t[1] * a.sin(), t[1] * a.cos() + t[0] * a.sin()];
        // the block's foot is sunk well into the scree, wherever the ground under it is lowest
        let low = [[-hw, -hd], [hw, -hd], [-hw, hd], [hw, hd]].iter().map(|q| ground_y(c[0] + along[0] * q[0] - along[1] * q[1], c[1] + along[1] * q[0] + along[0] * q[1])).fold(f32::MAX, f32::min);
        // and its top no higher than the cap's ground just behind it (else it stood up along the
        // top of the face like a wall)
        let back = h.at(h.polar(c).1, h.polar(c).0 - hd - 1.0);
        let y1 = y1.min(ground_y(back[0], back[1]) + 0.15);
        if y1 - y0.min(low - 1.0) > 0.5 {
            block(g, c, y0.min(low - 1.0), y1, hw, hd, along, true);
        }
    }
}

/// Fallen blocks strewn over the scree fan below the face: big ones near the foot, smaller and
/// fewer further out.
fn scree(g: &mut Gen, h: &Hill, x0: f32, z0: f32) {
    let cr = &h.crag;
    let mut k = 0u32;
    let mut z = z0 + 1.5;
    while z < z0 + CELL {
        let mut x = x0 + 1.5;
        while x < x0 + CELL {
            k += 1;
            let r = hash(x as i32, z as i32, 952);
            let p = [x + (r % 7) as f32 * 0.3, z + ((r >> 3) % 7) as f32 * 0.3];
            x += 3.0;
            let (d, b) = h.polar(p);
            let (_, rf, _) = h.crag_lines(b);
            if h.crag_weight(b) < 0.6 || d < rf + 1.0 || d > cr.r_scree + 8.0 {
                continue;
            }
            let t = ((d - rf) / (cr.r_scree - rf)).clamp(0.0, 1.0);
            if (r >> 8) % 100 > (55.0 - 45.0 * t) as u32 {
                continue;
            }
            let s = 0.3 + ((r >> 16) % 100) as f32 / 100.0 * (1.6 - 0.9 * t);
            let gy = ground_y(p[0], p[1]);
            if s > 0.9 {
                let a = ((r >> 20) % 360) as f32 * std::f32::consts::PI / 180.0;
                block(g, p, gy - s * 0.5, gy + s * 0.55, s * 0.8, s * 0.6, [a.cos(), a.sin()], true);
            } else {
                let tone = [0xa08a68, 0xb8a07a, 0x8a7658, 0xc2ae88][(r >> 24) as usize % 4];
                g.p.solid.ball(v3(p[0], gy + s * 0.15, p[1]), v3(s, s * 0.55, s * 0.8), 6, 4, pal_uv(tone));
            }
        }
        z += 3.0;
    }
    let _ = k;
}

/// The sandstone cap: slabs and outcrops along the summit ridge (bearing 160, out to the top of
/// the steps) and round the top, kept off the trig and the paths' line up the middle; the rock
/// faces round the quarry pit.
fn cap(g: &mut Gen, h: &Hill, x0: f32, z0: f32) {
    let n = crate::roads::net();
    for k in 0..70u32 {
        let r = hash(k as i32, 3, 953);
        // along the ridge, or scattered round the top
        let (b, d) = if k < 44 {
            (160.0 + ((r % 60) as f32 - 30.0) * (0.6 + (k as f32 / 44.0)), 6.0 + (k as f32 / 44.0) * 120.0)
        } else {
            ((r % 360) as f32, 8.0 + ((r >> 9) % 18) as f32)
        };
        let p = h.at(b, d);
        if !mine(x0, z0, p) || h.crag_weight(b) > 0.3 && d > 14.0 {
            continue;
        }
        // not on the trig's ground, nor on a path
        if d < 11.0 || n.nearest(p[0], p[1], 3.5).is_some() {
            continue;
        }
        let gy = ground_y(p[0], p[1]);
        let a = ((r >> 12) % 360) as f32 * std::f32::consts::PI / 180.0;
        let (hw, hd) = (0.6 + ((r >> 4) % 5) as f32 * 0.3, 0.5 + ((r >> 7) % 4) as f32 * 0.3);
        if (r >> 20) % 3 != 0 {
            // an outcrop of the cap: a few weathered, faceted lumps of the sandstone huddled
            // together, the biggest first (low and broad: nothing overhangs to walk under)
            let lumps = 2 + (r >> 24) % 3;
            for b in 0..lumps {
                let rb = hash(k as i32, b as i32, 954);
                let s = (1.0 - b as f32 * 0.22) * (0.7 + (rb % 5) as f32 * 0.15);
                let ab = a + b as f32 * 2.1;
                let c = add(p, [ab.cos() * s * 0.9 * b as f32, ab.sin() * s * 0.9 * b as f32]);
                let ht = s * (0.45 + ((rb >> 4) % 4) as f32 * 0.12);
                let tone = [0xa89270, 0x9a8464, 0xb8a27c, 0x8c785a][(rb >> 8) as usize % 4];
                let cy = ground_y(c[0], c[1]);
                g.p.solid.ball(v3(c[0], cy + ht * 0.25, c[1]), v3(s * hw, ht, s * hd * 1.2), 5, 3, pal_uv(tone));
                if b == 0 && ht > 0.6 {
                    g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: 1.0, az: 0.0, hx: s * hw * 0.7, hz: s * hd * 0.8, h: cy + ht, los: false });
                }
            }
        } else {
            // a bed of the sandstone just breaking the turf
            block(g, p, gy - 0.6, gy + 0.1 + ((r >> 22) % 3) as f32 * 0.05, hw * 0.7, hd * 0.5, [a.cos(), a.sin()], false);
        }
    }
    // the quarry pit's faces, looking into it
    let pc = h.at(PIT.0, PIT.1);
    for k in 0..7 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU + 0.4;
        let out = [a.cos(), a.sin()];
        let c = [pc[0] + out[0] * (PIT.2 + 0.8), pc[1] + out[1] * (PIT.2 + 0.8)];
        if !mine(x0, z0, c) {
            continue;
        }
        let top = ground_y(pc[0] + out[0] * (PIT.2 + 3.0), pc[1] + out[1] * (PIT.2 + 3.0));
        let low = ground_y(pc[0] + out[0] * (PIT.2 - 2.0), pc[1] + out[1] * (PIT.2 - 2.0));
        block(g, c, low - 0.8, top + 0.2, 2.6, 1.2, [-out[1], out[0]], true);
    }
}

/// The stand-ins for the distant map (`graph::far_tile`, always drawn): the crag's blocks whose
/// middle is in the tile at (x0, z0), each a box a little inside the real one, in the crag's
/// colour, so that the face reads as a pale notch in the outline from the town.
pub(super) fn far(out: &mut crate::meshgen::Geo, n: &Net, x0: f32, z0: f32) {
    for h in &n.layout.hills {
        if h.polar([x0 + CELL * 0.5, z0 + CELL * 0.5]).0 > h.crag.r_scree + CELL {
            continue;
        }
        for (c, y0, y1, hw, hd, out_d) in crag_blocks(h) {
            if !mine(x0, z0, c) || hw < 0.6 || hd < 0.6 {
                continue;
            }
            let back = h.at(h.polar(c).1, h.polar(c).0 - hd - 1.0);
            let y1 = y1.min(ground_y(back[0], back[1]) + 0.15) - 0.3;
            if y1 - y0 < 1.0 {
                continue;
            }
            let along = [-out_d[1], out_d[0]];
            let m = F::free(c[0], c[1], along[0], along[1]).mat(0.0, (y0 + y1) * 0.5, 0.0);
            super::far::col(out, 0xb09c78).cuboid_m(&m, v3(hw * 2.0 - 0.5, y1 - y0, hd * 2.0 - 0.5), (1.0, 1.0, 1.0));
        }
    }
}

/// The tiles a hill covers (within its reach): the distant map draws these whatever the
/// camera's distance (`render::far`), so that The Quarry stands on the skyline from the pier and
/// the far side of the town, beyond the far map's square.
pub fn hill_cells() -> &'static Vec<(i32, i32)> {
    static C: std::sync::OnceLock<Vec<(i32, i32)>> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        let mut v = vec![];
        for h in &crate::roads::net().layout.hills {
            let (c0, c1) = (crate::grid::cell_of(h.c[0] - h.reach, h.c[1] - h.reach), crate::grid::cell_of(h.c[0] + h.reach, h.c[1] + h.reach));
            for cj in c0.1..=c1.1 {
                for ci in c0.0..=c1.0 {
                    let (x, z) = (crate::grid::road_x(ci) + CELL * 0.5, crate::grid::road_z(cj) + CELL * 0.5);
                    if h.polar([x, z]).0 < h.reach + CELL * 0.71 && !v.contains(&(ci, cj)) {
                        v.push((ci, cj));
                    }
                }
            }
        }
        v
    })
}

/// Where a wall stands between two fields (`graph::country` draws one wherever pasture meets
/// the open hill or its wood, or a field meets a field).
fn walled(a: Land, b: Land) -> bool {
    a != b && !(matches!(a, Land::Moor | Land::Wood) && matches!(b, Land::Moor | Land::Wood))
}

/// A kissing gate in a dry-stone wall where a path goes through it at `p` along `d`: two
/// stone gateposts either side of the path, the iron gate swinging in its little pen.
fn kissing_gate(g: &mut Gen, p: P, d: P) {
    let f = F::free(p[0], p[1], -d[1], d[0]);
    on_ground(g, p[0], p[1], |g| {
        for x in [-1.7f32, 1.7] {
            g.tblock(&f, T_STONE, x - 0.2, -0.2, x + 0.2, 0.2, -0.3, 1.35);
            g.coll(&f, x - 0.2, -0.2, x + 0.2, 0.2, 1.35, false);
        }
        // the pen: a U of iron railings (top and bottom rails, uprights) on one side, the gate
        // across it, all of thin bar
        let iron = 0x2a3a30;
        let bar = |g: &mut Gen, x0: f32, z0: f32, x1: f32, z1: f32| {
            for (y0, y1) in [(1.02f32, 1.1f32), (0.15, 0.22)] {
                g.cbox(&f, iron, x0, z0, x1, z1, y0, y1);
            }
            let n = ((x1 - x0).abs().max((z1 - z0).abs()) / 0.5).ceil() as usize;
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let (x, z) = (x0 + (x1 - x0) * t, z0 + (z1 - z0) * t);
                g.cbox(&f, iron, x - 0.02, z - 0.02, x + 0.02, z + 0.02, 0.0, 1.1);
            }
        };
        bar(g, -1.5, 0.0, -1.5, 1.0);
        bar(g, 1.5, 0.0, 1.5, 1.0);
        bar(g, -1.5, 1.0, 1.5, 1.0);
        bar(g, -1.4, 0.42, 0.2, 0.42);
    });
}

/// The edge of the network called `name`, if there is one.
fn edge_named<'a>(n: &'a Net, name: &str) -> Option<&'a crate::roads::Edge> {
    (0..n.edges.len()).find(|&e| n.name(e as u32) == name).map(|e| &n.edges[e])
}

/// Furniture on the paths over the hill: a kissing gate wherever one goes through a wall; the
/// moor wall across the col with a gate where the steps come down to it; a post-and-wire fence
/// beside the path down the south shoulder.
fn gates(g: &mut Gen, n: &Net, h: &Hill, x0: f32, z0: f32) {
    for e in n.edges_in(x0 - 4.0, z0 - 4.0, x0 + CELL + 4.0, z0 + CELL + 4.0) {
        let ed = &n.edges[e as usize];
        if ed.class != Class::Path || h.polar(ed.at(ed.len * 0.5).0).0 > h.reach {
            continue;
        }
        let mut s = 0.5;
        let mut last = field_at(ed.at(0.0).0).0;
        while s < ed.len {
            let (p, d) = ed.at(s);
            let id = field_at(p).0;
            if id != last {
                let (la, lb) = (field_land(last), field_land(id));
                if walled(la, lb) && mine(x0, z0, p) && hill_cover(p).is_some() {
                    kissing_gate(g, p, d);
                }
                last = id;
            }
            s += 0.5;
        }
    }
    // the moor wall across the col, square to the steps, with the gate in it
    if let Some(e) = edge_named(n, "Quarry Steps") {
        let (c, d) = (e.pts[0], unit(sub(e.pts[1], e.pts[0])));
        let gate = add(c, mul(d, 6.0));
        let across = [-d[1], d[0]];
        if mine(x0, z0, gate) {
            kissing_gate(g, gate, d);
        }
        for side in [-1.0f32, 1.0] {
            let a = add(gate, mul(across, side * 1.9));
            let w = mul(across, side);
            // in 8 m lengths, each built by the tile its middle is in
            for k in 0..12 {
                let o = add(a, mul(w, k as f32 * 8.0));
                if mine(x0, z0, add(o, mul(w, 4.0))) {
                    g.boundary(&F::free(o[0], o[1], w[0], w[1]), 5, 0.0, 0.0, 8.0, 0.0, true);
                }
            }
        }
    }
    // the fence down the south shoulder: beside the Folly Path, below the shooting box
    if let Some(e) = edge_named(n, "Folly Path") {
        let mut s = e.len * 0.55;
        while s + 6.0 < e.len - 12.0 {
            let (p, d) = e.at(s);
            let (q, d2) = e.at(s + 6.0);
            let o = add(p, mul([-d[1], d[0]], 5.5));
            let o2 = add(q, mul([-d2[1], d2[0]], 5.5));
            if mine(x0, z0, lerp(o, o2, 0.5)) {
                let w = unit(sub(o2, o));
                g.boundary(&F::free(o[0], o[1], w[0], w[1]), 2, 0.0, 0.0, dist(o, o2), 0.0, false);
            }
            s += 6.0;
        }
    }
}

/// An estate board of the parody trust that keeps The Quarry, on two posts, facing along `face`:
/// brown with white letters and our own emblem (a white roundel, and in it a hill with one sheer
/// side). Not the real trust's leaf or lettering.
fn trust_board(g: &mut Gen, p: P, face: P, big: bool) {
    let f = F::facing(p[0], p[1], face);
    let k = if big { 1.0 } else { 0.7 };
    on_ground(g, p[0], p[1], |g| {
        let brown = 0x4a2e1c;
        for x in [-0.85f32 * k, 0.85 * k] {
            g.cbox(&f, 0x3a2416, x - 0.05, -0.05, x + 0.05, 0.05, 0.0, 2.0 * k);
        }
        let (y0, y1) = (if big { 0.62 } else { 0.95 * k }, 2.0 * k);
        g.cbox(&f, brown, -1.0 * k, -0.06, 1.0 * k, -0.02, y0, y1);
        g.cbox(&f, 0xe8e2d0, -0.98 * k, -0.065, 0.98 * k, -0.06, y1 - 0.03 * k, y1 - 0.02 * k);
        // the emblem: the roundel as four crossed bars, and the hill stepped in from the left
        // only, so that its right side stays sheer
        let (ex, ey) = (0.0, y1 - 0.2 * k);
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::PI / 4.0;
            let m = f.mat(ex, ey, -0.07) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), a).to_homogeneous();
            g.p.col(0xf0ece0).cuboid_m(&m, v3(0.3 * k, 0.125 * k, 0.01), (1.0, 1.0, 1.0));
        }
        for (i, w) in [0.24f32, 0.18, 0.12, 0.07].iter().enumerate() {
            let y = ey - 0.09 * k + i as f32 * 0.04 * k;
            g.cbox(&f, brown, 0.06 * k - w * k, -0.085, 0.06 * k, -0.075, y, y + 0.04 * k);
        }
        let txt = 0xf2eee2;
        g.sign(&f, "THE QUARRY", 0.0, y1 - 0.52 * k, -0.075, 0.021 * k, txt);
        g.sign(&f, "NATIONAL TRUST ME BRO", 0.0, y1 - 0.72 * k, -0.075, 0.0115 * k, txt);
        if big {
            g.sign(&f, "CAR PARK", 0.0, y1 - 0.92 * k, -0.075, 0.009, txt);
            // and the old saying, under a rule
            g.cbox(&f, 0xe8e2d0, -0.7, -0.065, 0.7, -0.06, 0.99, 1.0);
            g.sign(&f, "WHEN THE QUARRY WEARS A CAP,", 0.0, 0.84, -0.075, 0.0078, txt);
            g.sign(&f, "LET SKELBY BEWARE OF A CLAP", 0.0, 0.7, -0.075, 0.0078, txt);
        }
        g.coll(&f, -1.0 * k, -0.1, 1.0 * k, 0.1, 2.0 * k, false);
    });
}

/// The car park off Keld Lane (its `pitch` area, levelled): a low dry-stone wall round it but
/// on the way in, a bin, the trust's board by the way in, and a few cars left by walkers; and
/// the trust's smaller board at the gate into Keld Wood.
fn car_park(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    let Some(a) = n.layout.areas.iter().find(|a| a.name == "Quarry Car Park") else { return };
    let q = &a.poly;
    let c = crate::roads::poly_centroid(q);
    // the way in: the side nearest a road
    let near = |m: P| n.nearest(m[0], m[1], 40.0).map_or(f32::MAX, |h| h.d);
    let mid = |k: usize| lerp(q[k], q[(k + 1) % q.len()], 0.5);
    let k_in = (0..q.len()).min_by(|&i, &j| near(mid(i)).total_cmp(&near(mid(j)))).unwrap_or(0);
    for k in 0..q.len() {
        let (p0, p1) = (q[k], q[(k + 1) % q.len()]);
        if k == k_in || !mine(x0, z0, mid(k)) {
            continue;
        }
        let w = unit(sub(p1, p0));
        g.boundary(&F::free(p0[0], p0[1], w[0], w[1]), 5, 0.0, 0.0, dist(p0, p1), 0.0, true);
    }
    let (i0, i1) = (q[k_in], q[(k_in + 1) % q.len()]);
    let way = mid(k_in);
    let inward = unit(sub(c, way));
    let side = unit(sub(i1, i0));
    // the board beside the way in, facing out to the lane; the bin by it
    let bp = add(add(way, mul(side, 7.0)), mul(inward, 1.5));
    if mine(x0, z0, bp) {
        trust_board(g, bp, mul(inward, -1.0), true);
    }
    let bin = add(add(way, mul(side, -7.0)), mul(inward, 1.2));
    if mine(x0, z0, bin) {
        on_ground(g, bin[0], bin[1], |g| {
            g.p.col(0x2e3a2c).prism(&tr(bin[0], 0.0, bin[1]), 0.06, 0.06, 0.7, 6, true);
            g.p.col(0x2a4430).prism(&tr(bin[0], 0.55, bin[1]), 0.3, 0.32, 0.7, 10, true);
        });
        g.c.colliders.push(Collider { min_x: bin[0] - 0.3, max_x: bin[0] + 0.3, min_z: bin[1] - 0.3, max_z: bin[1] + 0.3, h: ground_y(bin[0], bin[1]) + 1.25, los: false });
    }
    // walkers' cars, nose to the back wall
    for (k, off) in [-6.0f32, 3.5, 9.0].iter().enumerate() {
        let p = add(add(c, mul(side, *off)), mul(inward, 4.0));
        if mine(x0, z0, p) && hash(k as i32, 2, 971) % 4 != 0 {
            g.c.parked.push((p[0], p[1], inward[0].atan2(inward[1])));
        }
    }
    if let Some(pl) = n.layout.places.iter().find(|p| p.kind == "gate" && p.name == "Keld Wood Gate") {
        let dir = n.nearest(pl.x, pl.z, 20.0).map_or([0.0, 1.0], |h| n.edges[h.edge as usize].at(h.s).1);
        let p = add([pl.x, pl.z], add(mul(dir, -4.0), mul([-dir[1], dir[0]], 3.2)));
        if mine(x0, z0, p) {
            trust_board(g, p, mul(dir, -1.0), false);
        }
    }
}
