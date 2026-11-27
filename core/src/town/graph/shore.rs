//! The sea front: the promenade's reach, the quays' walls and the illuminations along the Front.
use super::*;

/// The z range in which the old promenade, sands and pier are built along the Front.
pub(super) fn front_range() -> (f32, f32) {
    static R: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new();
    *R.get_or_init(|| roads::net().layout.districts.iter().filter(|d| d.pattern == Pattern::Front).fold((f32::MAX, f32::MIN), |r, d| (r.0.min(d.bb.1), r.1.max(d.bb.3))))
}

pub(super) fn promenade(cj: i32) -> bool {
    let (a, b) = front_range();
    let z0 = road_z(cj);
    z0 >= a - 20.0 && z0 + CELL <= b + 20.0
}

/// The water over one square of the ground lattice, west of the shore, from the level and the
/// ground at its corners: the harbour's level where its middle is in the basin; a beck's where
/// the ground at any corner is under that corner's level (each corner at its own level, and a
/// corner outside the channel at the mean of the others), so that the surface is one sheet from
/// bank to bank and the ground cuts the shoreline. The heights of the corners, and which water.
/// A square of the ground across the edge of the harbour (its corners `v`, the basin's at
/// `BASIN_Y`): in half-metre pieces, the quay level out to the edge and the basin's floor
/// beyond it, so that the ground steps down at the edge where its wall stands (`quay_walls`)
/// and does not slope out into the water. `ground::land` gives the same heights.
pub(super) fn quay_square(p: &mut Parts, n: &Net, gr: &ground::Ground, v: [V3; 4]) {
    const M: usize = ground::QUAY_CUTS;
    let lay = &n.layout;
    let basin = |q: P| lay.area_at(q).is_some_and(|a| lay.areas[a].kind == "basin");
    // v is (x0, z1), (x1, z1), (x1, z0), (x0, z0); the quay's level at each corner
    let dry = v.map(|c| if c.y == ground::BASIN_Y { ground::quay_y(c.x, c.z) } else { c.y });
    let at = |a: f32, b: f32| -> V3 {
        let y = (dry[3] * (1.0 - a) + dry[2] * a) * (1.0 - b) + (dry[0] * (1.0 - a) + dry[1] * a) * b;
        v3(v[3].x + (v[2].x - v[3].x) * a, y, v[3].z + (v[0].z - v[3].z) * b)
    };
    for jb in 0..M {
        for ia in 0..M {
            let (a0, a1, b0, b1) = (ia as f32 / M as f32, (ia + 1) as f32 / M as f32, jb as f32 / M as f32, (jb + 1) as f32 / M as f32);
            let mid = at((a0 + a1) * 0.5, (b0 + b1) * 0.5);
            let mut q = [at(a0, b1), at(a1, b1), at(a1, b0), at(a0, b0)];
            let t = if basin([mid.x, mid.z]) {
                for c in &mut q {
                    c.y = ground::BASIN_Y;
                }
                T_SAND
            } else {
                ground_cover(n, gr, [mid.x, mid.z])
            };
            let (tu, tv) = tile_m(t);
            p.tex(t).quad_n(q, q.map(|c| (c.x / tu, c.z / tv)), [Vector3::y(); 4]);
        }
    }
}

/// The harbour's walls: a stone face down into the water along every side of the basin and a
/// coping along its top, but where the docks' own quay is (`town::docks` builds its edge),
/// across its mouth to the sea, and where a beck comes in. The coping is a kerb to a vehicle:
/// its wheels meet it as a low wall, so nothing is driven over the edge to hang there (a man on
/// foot steps up on it and off). Where a working quay's paving (`quay`, `docks`) comes to the
/// edge, cast-iron bollards stand back from it every ten metres, as on the docks' own quay; not
/// by the Coble Landing, where the cobles are hauled up.
pub(super) fn quay_walls(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    let lay = &n.layout;
    let is = |q: P, k: &str| lay.area_at(q).is_some_and(|a| lay.areas[a].kind == k);
    // the stretch `town::docks` gives its own coping, bollards and ladders
    let docks_quay = |q: P| crate::docks::local(q[0], q[1]).is_some_and(|(lx, lz)| (lz - crate::docks::QUAY_Z).abs() < 2.0 && lx > crate::docks::QUAY_X.0 - 1.0 && lx < crate::docks::QUAY_X.1 + 1.0);
    let landing: Vec<P> = lay.places.iter().filter(|p| p.kind == "harbour").map(|p| [p.x, p.z]).collect();
    for a in lay.areas.iter().filter(|a| a.kind == "basin") {
        let m = a.poly.len();
        for k in 0..m {
            let (p0, p1) = (a.poly[k], a.poly[(k + 1) % m]);
            let len = dist(p0, p1);
            let d = unit(sub(p1, p0));
            // which side the water is
            let mid = lerp(p0, p1, 0.5);
            let side = if is(add(mid, mul(left(d), 1.0)), "basin") { 1.0 } else { -1.0 };
            let into = mul(left(d), side);
            let pieces = (len / 2.0).ceil().max(1.0) as usize;
            let (tu, tv) = tile_m(T_QUAY_GRANITE);
            for i in 0..pieces {
                let (s0, s1) = (len * i as f32 / pieces as f32, len * (i + 1) as f32 / pieces as f32);
                let (a0, a1) = (add(p0, mul(d, s0)), add(p0, mul(d, s1)));
                let c = lerp(a0, a1, 0.5);
                let out = add(c, mul(into, -3.0));
                // (a beck comes in only where its channel is under its water: its level reaches
                // well over its banks, `ground::water_level`, and the wall goes on along those)
                let beck = matches!(ground::water_level(out[0], out[1]), Some((l, ground::Body::Beck)) if ground::land(out[0], out[1]) < l);
                if !inside(x0, z0, c) || c[0] > lay.shore(c[1]) - 0.5 || docks_quay(c) || beck {
                    continue;
                }
                let top = |q: P| ground::quay_y(q[0] - into[0] * 0.3, q[1] - into[1] * 0.3);
                let (t0, t1) = (top(a0), top(a1));
                // the face, seen from the water
                let fa = v3(a0[0], ground::BASIN_Y - 0.3, a0[1]);
                let fb = v3(a1[0], ground::BASIN_Y - 0.3, a1[1]);
                let (ua, ub) = (s0 / tu, s1 / tu);
                let face = [fb, fa, v3(a0[0], t0, a0[1]), v3(a1[0], t1, a1[1])];
                let uv = [(ub, -fb.y / tv), (ua, -fa.y / tv), (ua, -t0 / tv), (ub, -t1 / tv)];
                g.p.tex(T_QUAY_GRANITE).quad2(face, uv);
                // the coping: dressed stone a kerb's height proud, a little over the water, its
                // landward face showing above the quay
                let (c0, c1) = (add(a0, mul(into, 0.25)), add(a1, mul(into, 0.25)));
                let (b0, b1) = (add(a0, mul(into, -0.45)), add(a1, mul(into, -0.45)));
                let h = COPING_H;
                let top_q = [v3(c0[0], t0 + h, c0[1]), v3(c1[0], t1 + h, c1[1]), v3(b1[0], t1 + h, b1[1]), v3(b0[0], t0 + h, b0[1])];
                g.p.col(0x8a857a).quad2(top_q, [(0.0, 0.0); 4]);
                let lip = [v3(c1[0], t1 - 0.05, c1[1]), v3(c0[0], t0 - 0.05, c0[1]), v3(c0[0], t0 + h, c0[1]), v3(c1[0], t1 + h, c1[1])];
                g.p.col(0x77736a).quad2(lip, [(0.0, 0.0); 4]);
                let back = [v3(b0[0], t0 - 0.05, b0[1]), v3(b1[0], t1 - 0.05, b1[1]), v3(b1[0], t1 + h, b1[1]), v3(b0[0], t0 + h, b0[1])];
                g.p.col(0x6e6a62).quad2(back, [(0.0, 0.0); 4]);
                // solid to wheels across the edge (centred on it, so the tile that draws a
                // piece keeps its collider); a man's step clears it
                g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: d[0], az: d[1], hx: (s1 - s0) * 0.5 + 0.05, hz: 0.45, h: t0.max(t1) + h, los: false });
            }
            // bollards on the working quays
            let mut s = 5.0;
            while s < len - 2.0 {
                let e = add(p0, mul(d, s));
                let b = add(e, mul(into, -1.1));
                s += 10.0;
                // (where the quay's paving comes to the edge, not on a strip of grass or sand)
                let w = add(e, mul(into, -2.5));
                let working = is(w, "quay") || is(w, "docks");
                if !inside(x0, z0, b) || !working || b[0] > lay.shore(b[1]) - 2.0 || docks_quay(e) || landing.iter().any(|l| dist(*l, e) < 30.0) {
                    continue;
                }
                let y = ground::quay_y(b[0], b[1]);
                g.p.col(0x2a2c2e).prism(&tr(b[0], y, b[1]), 0.22, 0.17, 0.75, 8, true);
                g.p.col(0x2a2c2e).prism(&tr(b[0], y + 0.62, b[1]), 0.3, 0.3, 0.12, 8, true);
                g.c.obbs.push(Obb { cx: b[0], cz: b[1], ax: d[0], az: d[1], hx: 0.25, hz: 0.25, h: y + 0.75, los: false });
            }
        }
    }
}

/// How far the harbour's coping stands proud of the quay: a kerb to a wheel, a step to a man
/// (`sim::moves::STEP`).
pub(super) const COPING_H: f32 = 0.2;

/// The illuminations along the Front: coloured bulbs on a line strung from post to post on the
/// sea side, sagging between them. Each is (where, its height, its colour); the posts are every
/// 24 m, the bulbs a metre and a half apart. The same for the real tile and the far map.
pub(in crate::town) fn front_bulbs(n: &Net, e: u32, x0: f32, z0: f32) -> Vec<(P, f32, u32)> {
    const COLS: [u32; 5] = [0xff3020, 0x30ff40, 0x3060ff, 0xffd020, 0xff40c0];
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let o = c.half() + c.verge() + c.pavement() - 0.4;
    let mut out = vec![];
    let (s0, s1) = (ed.ta + 2.0, ed.len - ed.tb - 2.0);
    let mut s = s0;
    let mut k = 0usize;
    while s < s1 {
        let (p, d) = ed.at(s);
        let l = left(d);
        // the sea is east: the side whose normal points that way
        let side = if l[0] > 0.0 { 1.0 } else { -1.0 };
        let q = add(p, mul(l, side * o));
        let t = ((s - s0) % 24.0) / 24.0;
        let sag = 1.4 * 4.0 * t * (1.0 - t);
        if inside(x0, z0, q) {
            out.push((q, ground_y(q[0], q[1]) + 6.6 - sag, COLS[k % 5]));
        }
        s += 1.5;
        k += 1;
    }
    out
}

/// The posts of the illuminations along the Front (every 24 m on the sea side), for the tile.
pub(super) fn front_posts(n: &Net, e: u32, x0: f32, z0: f32) -> Vec<P> {
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let o = c.half() + c.verge() + c.pavement() - 0.4;
    let (s0, s1) = (ed.ta + 2.0, ed.len - ed.tb - 2.0);
    let mut out = vec![];
    let mut s = s0;
    while s < s1 {
        let (p, d) = ed.at(s);
        let l = left(d);
        let side = if l[0] > 0.0 { 1.0 } else { -1.0 };
        let q = add(p, mul(l, side * o));
        if inside(x0, z0, q) {
            out.push(q);
        }
        s += 24.0;
    }
    out
}
