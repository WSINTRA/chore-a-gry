//! The Quarry's rock (`roads::hill`, `network.txt` `hill`): what the 4 m ground lattice cannot
//! make, all of it rugged limestone (`rock.rs`, `T_LIMESTONE`). The near-vertical band of the
//! collapsed face as one broken, bedded and jointed mass standing out from the slope, scree
//! banked at its foot (`rock::Crag`, solid); the scree strewn with fallen blocks; and the cap:
//! broken pavement and huddles of boulders along the summit ridge and round the top, and the
//! rough walls of the old quarry pit by the summit (the pit itself is a `rise` in `network.txt`). And the furniture of walking it: a
//! kissing gate wherever a path goes through a wall, the moor wall across the col with its gate,
//! a fence down the south shoulder, the car park on Keld Lane with its estate board (the
//! author's parody trust, "National Trust Me Bro", with an emblem of our own: a hill with one
//! sheer side) and another at the wood gate. Each tile builds what stands in it.
use super::*;
use crate::roads::hill::Hill;
use super::rock::{boulder, Crag, Rock};
use crate::roads::{add, dist, lerp, mul, sub, unit, Class, Net, P};
use super::graph::{field_at, field_land, hill_cover};

/// The old quarry pit on the summit ridge: its middle (from the summit, bearing and metres) and
/// how far its rim is from it.
pub(crate) const PIT: (f32, f32, f32) = (115.0, 22.0, 9.0);

fn mine(x0: f32, z0: f32, p: P) -> bool {
    p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL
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

/// The crag: the face as one broken mass of bedded limestone (`rock::Crag`), the scree banked
/// against its foot, and the boxes that keep walkers out of it.
fn face(g: &mut Gen, h: &Hill, x0: f32, z0: f32) {
    let c = Crag::new(h);
    c.build(g, x0, z0);
    c.colliders(g, x0, z0);
}

/// A rock's frame on the map: local x along `yaw` as `rock::boulder` turns it.
fn yaw_axis(yaw: f32) -> P {
    [yaw.cos(), -yaw.sin()]
}

/// A boulder of the limestone lying at `p`, `half` its half sizes, sunk so that its top stands
/// `up` over the ground; solid (a box a little inside it) if `solid`.
fn lying(g: &mut Gen, p: P, half: V3, up: f32, yaw: f32, key: u32, detail: usize, solid: bool) {
    let gy = ground_y(p[0], p[1]);
    let cy = gy + up - half.y;
    let mut rock = Rock::default();
    boulder(&mut rock, v3(p[0], cy, p[1]), half, yaw, key, detail);
    rock.emit(&mut g.p);
    if solid {
        let a = yaw_axis(yaw);
        g.c.obbs.push(Obb { cx: p[0], cz: p[1], ax: a[0], az: a[1], hx: half.x * 0.8, hz: half.z * 0.8, h: gy + up * 0.9, los: false });
    }
}

/// Fallen blocks strewn over the scree fan below the face: thick and big at the foot, smaller
/// and fewer further out, each where a jittered 3 m grid puts it.
fn scree(g: &mut Gen, h: &Hill, x0: f32, z0: f32) {
    let cr = &h.crag;
    let mut z = z0 + 1.5;
    while z < z0 + CELL {
        let mut x = x0 + 1.5;
        while x < x0 + CELL {
            let r = hash(x as i32, z as i32, 952);
            let p = [x + (r % 7) as f32 * 0.3, z + ((r >> 3) % 7) as f32 * 0.3];
            x += 3.0;
            let (d, b) = h.polar(p);
            let rf = Hill::drawn_at(h.crag_lines(b).1);
            let r_scree = Hill::drawn_at(cr.r_scree);
            if h.crag_weight(b) < 0.6 || d < rf + 3.5 || d > r_scree + 8.0 {
                continue;
            }
            let t = ((d - rf) / (r_scree - rf)).clamp(0.0, 1.0);
            if (r >> 8) % 100 > (64.0 - 54.0 * t.sqrt()) as u32 {
                continue;
            }
            let s = 0.3 + ((r >> 16) % 100) as f32 / 100.0 * (2.1 - 1.5 * t);
            let a = ((r >> 20) % 360) as f32 * PI / 180.0;
            let flat = 0.35 + 0.25 * ((r >> 12) % 4) as f32 / 3.0;
            let half = v3(s * 0.7, s * flat, s * 0.52);
            lying(g, p, half, half.y * 1.45, a, r, if s > 0.8 { 3 } else { 1 }, s > 1.0);
        }
        z += 3.0;
    }
}

/// The limestone cap: broken pavement (clints split by grikes) and huddles of weathered
/// boulders along the summit ridge (bearing 160, out to the top of the steps) and round the top,
/// each where a jittered 4 m grid puts it, kept off the trig, the paths and the brink of the
/// face; and the old quarry pit's rough walls.
fn cap(g: &mut Gen, h: &Hill, x0: f32, z0: f32) {
    let n = crate::roads::net();
    let mut z = z0 + 2.0;
    while z < z0 + CELL {
        let mut x = x0 + 2.0;
        while x < x0 + CELL {
            let r = hash(x as i32, z as i32, 953);
            let p = [x + (r % 9) as f32 * 0.3 - 1.2, z + ((r >> 4) % 9) as f32 * 0.3 - 1.2];
            x += 4.0;
            let (d, b) = h.polar(p);
            let off = ((b - 160.0 + 540.0).rem_euclid(360.0) - 180.0).abs();
            let ridge = d < 128.0 && off < 18.0 + 30.0 * d / 126.0;
            let top = (8.0..27.0).contains(&d);
            if !(ridge || top) || (r >> 8) % 100 >= if top { 30 } else { 20 } {
                continue;
            }
            // not on the trig's ground, nor on a path, nor at the brink (the crag's own top)
            if d < 11.0 || h.crag_weight(b) > 0.3 && d > 14.0 || n.nearest(p[0], p[1], 3.5).is_some() {
                continue;
            }
            let a = ((r >> 12) % 360) as f32 * PI / 180.0;
            if (r >> 20) % 3 == 0 {
                pavement(g, p, a, r);
            } else {
                // a huddle of weathered boulders, the biggest first, low and broad
                let (hw, hd) = (0.6 + ((r >> 4) % 5) as f32 * 0.3, 0.5 + ((r >> 7) % 4) as f32 * 0.3);
                let lumps = 2 + (r >> 24) % 3;
                for k in 0..lumps {
                    let rb = hash(p[0] as i32 * 7 + k as i32, p[1] as i32, 954);
                    let s = (1.0 - k as f32 * 0.22) * (0.7 + (rb % 5) as f32 * 0.15);
                    let ab = a + k as f32 * 2.1;
                    let c = add(p, [ab.cos() * s * 0.9 * k as f32, ab.sin() * s * 0.9 * k as f32]);
                    let ht = s * (0.45 + ((rb >> 4) % 4) as f32 * 0.12);
                    let half = v3(s * hw, ht * 0.75, s * hd * 1.1);
                    lying(g, c, half, ht * 1.1, ab + 0.7, rb, if k == 0 { 3 } else { 2 }, k == 0 && ht > 0.6);
                }
            }
        }
        z += 4.0;
    }
    // the quarry pit's walls, looking into it: rough rock from its floor to over its rim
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
        let along = [-out[1], out[0]];
        let yaw = (-along[1]).atan2(along[0]);
        let (y0, y1) = (low - 0.8, top + 0.2);
        let key = hash(c[0] as i32, c[1] as i32, 955);
        let mut rock = Rock::default();
        boulder(&mut rock, v3(c[0], (y0 + y1) * 0.5, c[1]), v3(2.9, (y1 - y0) * 0.5 + 0.3, 1.5), yaw, key, 3);
        rock.emit(&mut g.p);
        g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: along[0], az: along[1], hx: 2.6, hz: 1.2, h: y1, los: true });
    }
}

/// A patch of limestone pavement at `p`: clints in a broken grid along `a`, split by grikes,
/// standing a hand or two out of the turf, some missing.
fn pavement(g: &mut Gen, p: P, a: f32, key: u32) {
    let (ax, az) = ([a.cos(), a.sin()], [-a.sin(), a.cos()]);
    for i in -1..=1 {
        for j in -1..=1 {
            let r = hash(key as i32 + i * 13, j, 956);
            if r % 5 == 0 {
                continue;
            }
            let (w, d) = (1.05, 0.8);
            let jit = (((r >> 8) % 7) as f32 - 3.0) * 0.05;
            let c = add(p, add(mul(ax, i as f32 * 1.25 + jit), mul(az, j as f32 * 0.95)));
            let half = v3(w * 0.5 * (0.85 + ((r >> 12) % 5) as f32 * 0.05), 0.24, d * 0.5 * (0.85 + ((r >> 16) % 5) as f32 * 0.05));
            let up = 0.1 + ((r >> 20) % 4) as f32 * 0.05;
            let yaw = (-ax[1]).atan2(ax[0]) + (((r >> 24) % 9) as f32 - 4.0) * 0.03;
            lying(g, c, half, up, yaw, r, 2, false);
        }
    }
}

/// The stand-ins for the distant map (`graph::far_tile`, always drawn): the crag's face, coarse
/// and in the stone's colour (`rock::Crag::far`), so that it reads as a pale notch in the outline
/// from the town.
pub(super) fn far(out: &mut crate::meshgen::Geo, n: &Net, x0: f32, z0: f32) {
    for h in &n.layout.hills {
        if h.polar([x0 + CELL * 0.5, z0 + CELL * 0.5]).0 > h.crag.r_scree + CELL {
            continue;
        }
        Crag::new(h).far(out, x0, z0);
    }
}

/// The tiles a hill covers (within its reach): the skyline the distant map draws whatever the
/// camera's distance (`far::skyline_cells`, `render::far`), so that The Quarry stands on the
/// skyline from the pier and the far side of the town, beyond the far map's square.
pub(super) fn hill_cells(n: &crate::roads::Net) -> Vec<(i32, i32)> {
    let mut v = vec![];
    for h in &n.layout.hills {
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
