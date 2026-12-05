//! A dry-stone wall on the open moor (the trig points' walls, `places::trig`; V45): gritstone
//! rubble in rough courses (`T_RUBBLE`), battered (wider at the foot than the top) and sunk into
//! the ground wherever it stands, metre by metre, with a row of coping stones set on edge along
//! its top, each its own thickness and lean; here and there a length tumbled down to a stub with
//! its stones spilled out on the heather. No footing shows: the faces go on down into the
//! ground. Everything varies with where the wall is, never with the order it is built in.
use super::*;
use crate::roads::P;

/// The body's height to the bed of the coping, the half-widths at its foot and its top (the
/// batter), how far it goes down into the ground, and the length of a piece along it.
const BODY: f32 = 0.95;
const FOOT: f32 = 0.34;
const TOPW: f32 = 0.2;
const SINK: f32 = 0.35;
const STEP: f32 = 0.5;

/// A number 0..1 from a place on the map (to the centimetre) and a salt.
fn hr(x: f32, z: f32, salt: u32) -> f32 {
    (hash((x * 100.0).round() as i32, (z * 100.0).round() as i32, salt) & 0xffff) as f32 / 65535.0
}

/// Half the wall's width at height `y` over the ground (below it the batter runs on down).
fn half_at(y: f32) -> f32 {
    FOOT - (FOOT - TOPW) * y / BODY
}

/// Emits a textured quad whose face looks along `out`, whichever way its corners were given.
fn face(g: &mut Gen, q: [V3; 4], uv: [(f32, f32); 4], out: V3) {
    let n = (q[1] - q[0]).cross(&(q[2] - q[0]));
    let geo = g.p.tex(T_RUBBLE);
    if n.dot(&out) >= 0.0 {
        geo.quad(q, uv);
    } else {
        geo.quad([q[3], q[2], q[1], q[0]], [uv[3], uv[2], uv[1], uv[0]]);
    }
}

/// A dry-stone wall from `a` to `b` on the map, standing on the ground (whatever `lifted` frame
/// it is built in). With `tumble` a length of it, somewhere along it by where it stands, has
/// fallen. Lengths that would stand on a road or a path are left out.
pub(super) fn wall(g: &mut Gen, a: P, b: P, tumble: bool) {
    let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
    let len = dx.hypot(dz);
    if len < 0.5 {
        return;
    }
    let d = v3(dx / len, 0.0, dz / len);
    let side = v3(-d.z, 0.0, d.x);
    let n = (len / STEP).ceil().max(1.0) as usize;
    let l = g.lift;
    let net = crate::roads::net();
    let at = |s: f32| [a[0] + d.x * s, a[1] + d.z * s];
    let clear = |s: f32| net.clearance(at(s), |_| true, |c| c.half()) > 0.9;
    // where it has tumbled: a metre and a half to two and a half, away from the ends
    let gap = if tumble && len > 6.0 {
        let c = 2.0 + (len - 4.0) * hr(a[0] + b[0], a[1] + b[1], 501);
        let w = 1.5 + hr(a[0], b[1], 502);
        Some((c - w * 0.5, c + w * 0.5))
    } else {
        None
    };
    // the height of the body at each station: full, or down to a ragged stub in the gap (its
    // broken ends stepping down over half a metre)
    let height = |s: f32| -> f32 {
        let Some((g0, g1)) = gap else { return BODY };
        let into = (s - g0).min(g1 - s);
        if into < -0.5 {
            return BODY;
        }
        let p = at(s);
        let stub = 0.25 + 0.2 * hr(p[0], p[1], 503);
        if into > 0.0 { stub } else { stub + (BODY - stub) * (-into / 0.5) }
    };
    let st: Vec<(f32, V3, f32, bool)> = (0..=n)
        .map(|k| {
            let s = len * k as f32 / n as f32;
            let p = at(s);
            (s, v3(p[0], ground_y(p[0], p[1]) - l, p[1]), height(s), clear(s))
        })
        .collect();
    // (the texture runs on from a point fixed along the wall's line, so each wall is its own)
    let (tu, tv) = tile_m(T_RUBBLE);
    let u0 = hr(a[0], a[1], 504) * tu * 4.0;
    let mut runs: Vec<(usize, usize)> = vec![];
    for k in 0..n {
        let (s0, p0, h0, c0) = st[k];
        let (s1, p1, h1, c1) = st[k + 1];
        if !(c0 && c1) {
            continue;
        }
        match runs.last_mut() {
            Some(r) if r.1 == k => r.1 = k + 1,
            _ => runs.push((k, k + 1)),
        }
        let (ua, ub) = ((u0 + s0) / tu, (u0 + s1) / tu);
        let foot = FOOT + (FOOT - TOPW) * SINK / BODY;
        for sg in [-1.0f32, 1.0] {
            let o = side * sg;
            let q = [p0 + o * foot - v3(0.0, SINK, 0.0), p1 + o * foot - v3(0.0, SINK, 0.0), p1 + o * half_at(h1) + v3(0.0, h1, 0.0), p0 + o * half_at(h0) + v3(0.0, h0, 0.0)];
            let uv = [(ua * sg, (BODY + SINK) / tv), (ub * sg, (BODY + SINK) / tv), (ub * sg, (BODY - h1) / tv), (ua * sg, (BODY - h0) / tv)];
            face(g, q, uv, o + v3(0.0, 0.3, 0.0));
        }
        // the top of the body (under the coping, and the stub's broken top in the gap)
        let q = [p0 + side * half_at(h0) + v3(0.0, h0, 0.0), p1 + side * half_at(h1) + v3(0.0, h1, 0.0), p1 - side * half_at(h1) + v3(0.0, h1, 0.0), p0 - side * half_at(h0) + v3(0.0, h0, 0.0)];
        face(g, q, [(ua, 0.0), (ub, 0.0), (ub, 0.4 / tv), (ua, 0.4 / tv)], v3(0.0, 1.0, 0.0));
    }
    // the ends of each run
    for &(k0, k1) in &runs {
        for (k, out) in [(k0, -d), (k1, d)] {
            let (_, p, h, _) = st[k];
            let foot = FOOT + (FOOT - TOPW) * SINK / BODY;
            let q = [p - side * foot - v3(0.0, SINK, 0.0), p + side * foot - v3(0.0, SINK, 0.0), p + side * half_at(h) + v3(0.0, h, 0.0), p - side * half_at(h) + v3(0.0, h, 0.0)];
            face(g, q, [(0.0, (BODY + SINK) / tv), (2.0 * foot / tu, (BODY + SINK) / tv), (2.0 * foot / tu, (BODY - h) / tv), (0.0, (BODY - h) / tv)], out);
        }
    }
    // the coping: stones on edge across the top, each 7 to 13 cm thick, 20 to 30 high, leaning a
    // little this way or that, a few green with moss; none over the tumbled length
    let ground_at = |s: f32| {
        let t = (s / len * n as f32).clamp(0.0, n as f32 - 1e-4);
        let k = t.floor() as usize;
        let f = t - k as f32;
        (st[k].1.y * (1.0 - f) + st[k + 1].1.y * f, st[k].2.min(st[k + 1].2), st[k].3 && st[k + 1].3)
    };
    let mut s = 0.04;
    while s < len - 0.04 {
        let p = at(s);
        let r = |salt: u32| hr(p[0], p[1], salt);
        let th = 0.07 + 0.06 * r(510);
        let (y, h, ok) = ground_at(s + th * 0.5);
        if ok && h >= BODY - 1e-3 {
            let ht = 0.15 + 0.1 * r(511);
            let across = 2.0 * TOPW + 0.06 + 0.06 * r(512);
            let lean = (r(513) - 0.5) * 0.45;
            let yaw = (r(514) - 0.5) * 0.12;
            let c = v3(p[0] + d.x * th * 0.5, y + BODY + ht * 0.5 - 0.03, p[1] + d.z * th * 0.5);
            let x_axis = d;
            let rot = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw) * UnitQuaternion::from_axis_angle(&nalgebra::Unit::new_normalize(side), lean);
            let xa = rot * x_axis;
            let ya = rot * Vector3::y();
            let za = rot * side;
            let m = Matrix4::new(xa.x, ya.x, za.x, c.x, xa.y, ya.y, za.y, c.y, xa.z, ya.z, za.z, c.z, 0.0, 0.0, 0.0, 1.0);
            let pal = [0x6e685c, 0x7a7262, 0x5e5a50, 0x847a68, 0x686256];
            let hex = if r(516) > 0.85 { 0x55603a } else { pal[(r(515) * 4.99) as usize] };
            g.p.col(hex).cuboid_m(&m, v3(th, ht, across), (1.0, 1.0, 1.0));
        }
        s += th + 0.005 + 0.02 * r(517);
    }
    // the tumbled stones: spilled out on one side of the gap, half in the heather, and a few
    // left lying on the stub
    if let Some((g0, g1)) = gap {
        let mid = at((g0 + g1) * 0.5);
        let way = if hr(mid[0], mid[1], 520) > 0.5 { 1.0 } else { -1.0 };
        for k in 0..12 {
            let kk = k as f32;
            let r = |salt: u32| hr(mid[0] + kk * 0.37, mid[1] - kk * 0.53, salt);
            let s = g0 - 0.2 + (g1 - g0 + 0.4) * r(521);
            let out = if k < 9 { (0.4 + 1.6 * r(522).powf(1.5)) * way } else { 0.0 };
            let p = at(s);
            let (x, z) = (p[0] + side.x * out, p[1] + side.z * out);
            let y = if k < 9 { ground_y(x, z) - l + 0.04 } else { ground_at(s).0 + ground_at(s).1 + 0.06 };
            let sz = v3(0.22 + 0.2 * r(523), 0.1 + 0.08 * r(524), 0.16 + 0.12 * r(525));
            let rot = UnitQuaternion::from_euler_angles((r(526) - 0.5) * 0.7, r(527) * TAU, (r(528) - 0.5) * 0.7);
            let m = Matrix4::new_translation(&v3(x, y, z)) * rot.to_homogeneous();
            let pal = [0x6e685c, 0x7a7262, 0x5e5a50, 0x847a68, 0x5a6238];
            g.p.col(pal[(r(529) * 4.99) as usize]).cuboid_m(&m, sz, (1.0, 1.0, 1.0));
        }
    }
    // solid along each run (the stub of the gap stepped over)
    for &(k0, k1) in &runs {
        let mut i = k0;
        while i < k1 {
            let full = st[i].2 >= BODY - 1e-3;
            let mut j = i + 1;
            while j < k1 && (st[j].2 >= BODY - 1e-3) == full && (st[j + 1].2 >= BODY - 1e-3) == full {
                j += 1;
            }
            let (pa, pb) = (st[i].1, st[j].1);
            let top = st[i..=j].iter().map(|s| s.1.y).fold(f32::MIN, f32::max) + if full { BODY + 0.25 } else { 0.45 };
            let c = (pa + pb) * 0.5;
            g.c.obbs.push(Obb { cx: c.x, cz: c.z, ax: d.x, az: d.z, hx: (pb - pa).norm() * 0.5, hz: FOOT, h: top, los: full });
            i = j;
        }
    }
}

/// How the stones along the top of a roadside wall are set (`along`): the copes of the Moors
/// and the Dales fringe, by the length of wall (`docs/lanes/report.html`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Cope {
    /// Stones on edge, each its own thickness and height, leaning a little either way.
    Edge,
    /// Stones on edge all leaning one way along the wall, like books fallen on a shelf.
    Lean,
    /// A coverband of flat slabs standing proud of both faces, with rough blocks on their sides
    /// along it: the sandstone country's.
    Slab,
    /// Buck and doe: a tall stone and a short one, turn about (rare on the Moors).
    BuckDoe,
}

/// A wall that follows a road (`along`): its height to the bed of the cope, its cope, whether a
/// length of it has tumbled, the side its fallen stones lie on (+1 left of the way it runs, -1
/// right: the field's, never the road's) and whether it has a row of throughs standing proud.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Spec {
    pub(crate) body: f32,
    pub(crate) cope: Cope,
    pub(crate) tumble: bool,
    pub(crate) spill: f32,
    pub(crate) throughs: bool,
}

/// Half the width of a roadside wall at its foot and at the bed of its cope, how far it goes
/// down into the ground, and how far apart the ground is asked along it.
pub(crate) const ROAD_FOOT: f32 = 0.36;
const ROAD_TOP: f32 = 0.2;
const ROAD_SINK: f32 = 0.35;
const ROAD_STEP: f32 = 1.0;
/// How high the cope stands over the body, for the plain ridge that stands in for it further
/// off and for what is solid.
pub(crate) const RIDGE: f32 = 0.24;

/// `face`, into any of a cell's surfaces.
fn face_in(geo: &mut crate::meshgen::Geo, q: [V3; 4], uv: [(f32, f32); 4], out: V3) {
    let n = (q[1] - q[0]).cross(&(q[2] - q[0]));
    if n.dot(&out) >= 0.0 {
        geo.quad(q, uv);
    } else {
        geo.quad([q[3], q[2], q[1], q[0]], [uv[3], uv[2], uv[1], uv[0]]);
    }
}

/// A box of walling stone (`T_WALLING`: a window of the repeat as big as the stone, somewhere in
/// it by `r`) at `c` on the axes `x`, `y`, `z`, without its underside.
pub(crate) fn stone(geo: &mut crate::meshgen::Geo, c: V3, x: V3, y: V3, z: V3, size: V3, r: f32) {
    let (tu, tv) = tile_m(T_WALLING);
    let (uo, vo) = (r * 7.31, (r * 13.7).fract() * 0.55);
    let (hx, hy, hz) = (size.x * 0.5, size.y * 0.5, size.z * 0.5);
    let p = |a: f32, b: f32, k: f32| c + x * (a * hx) + y * (b * hy) + z * (k * hz);
    let (du, dv, dw) = (size.x / tu, size.y / tv, size.z / tu);
    geo.quad([p(-1., -1., 1.), p(1., -1., 1.), p(1., 1., 1.), p(-1., 1., 1.)], [(uo, vo + dv), (uo + du, vo + dv), (uo + du, vo), (uo, vo)]);
    geo.quad([p(1., -1., -1.), p(-1., -1., -1.), p(-1., 1., -1.), p(1., 1., -1.)], [(uo, vo + dv), (uo + du, vo + dv), (uo + du, vo), (uo, vo)]);
    geo.quad([p(1., -1., 1.), p(1., -1., -1.), p(1., 1., -1.), p(1., 1., 1.)], [(uo, vo + dv), (uo + dw, vo + dv), (uo + dw, vo), (uo, vo)]);
    geo.quad([p(-1., -1., -1.), p(-1., -1., 1.), p(-1., 1., 1.), p(-1., 1., -1.)], [(uo, vo + dv), (uo + dw, vo + dv), (uo + dw, vo), (uo, vo)]);
    geo.quad([p(-1., 1., 1.), p(1., 1., 1.), p(1., 1., -1.), p(-1., 1., -1.)], [(uo, vo + dw * tu / tv), (uo + du, vo + dw * tu / tv), (uo + du, vo), (uo, vo)]);
}

/// A dry-stone wall along the line through `pts` (a few metres of a road's edge, gently curved:
/// `roadside`), as `wall` builds one, but: the body is drawn once and its cope three times over
/// in the cell's planting (`Parts::veg`, as the hedges are), stone by stone near by (with the
/// throughs) and as a plain ridge of the same stone further off; and it is solid as one box from
/// end to end, whose middle is the middle of the chord from its first point to its last (so that
/// whoever builds it knows which tile keeps it). `ends` says which of its two ends are squared
/// off as wall heads (the others run on into the next length).
pub(crate) fn along(g: &mut Gen, pts: &[P], spec: &Spec, ends: (bool, bool)) {
    let m = pts.len();
    if m < 2 {
        return;
    }
    let mut cum = vec![0.0f32; m];
    for k in 1..m {
        cum[k] = cum[k - 1] + (pts[k][0] - pts[k - 1][0]).hypot(pts[k][1] - pts[k - 1][1]);
    }
    let len = cum[m - 1];
    if len < 0.5 {
        return;
    }
    let l = g.lift;
    // a point of the line and the way it runs there
    let at = |s: f32| -> (P, V3) {
        let k = cum.partition_point(|c| *c <= s).clamp(1, m - 1);
        let (a, b) = (pts[k - 1], pts[k]);
        let seg = (cum[k] - cum[k - 1]).max(1e-4);
        let t = (s - cum[k - 1]) / seg;
        ([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t], v3((b[0] - a[0]) / seg, 0.0, (b[1] - a[1]) / seg))
    };
    let (a, b) = (pts[0], pts[m - 1]);
    let (body, foot_w, top_w) = (spec.body, ROAD_FOOT, ROAD_TOP);
    let half_at = |y: f32| foot_w - (foot_w - top_w) * y / body;
    let gap = if spec.tumble && len > 6.0 {
        let c = 2.0 + (len - 4.0) * hr(a[0] + b[0], a[1] + b[1], 501);
        let w = 1.6 + 1.2 * hr(a[0], b[1], 502);
        Some((c - w * 0.5, c + w * 0.5))
    } else {
        None
    };
    // (a gap is a V: its broken ends step down over most of a metre)
    let height = |s: f32, p: P| -> f32 {
        let Some((g0, g1)) = gap else { return body };
        let into = (s - g0).min(g1 - s);
        if into < -0.8 {
            return body;
        }
        let stub = 0.25 + 0.25 * hr(p[0], p[1], 503);
        if into > 0.0 { stub } else { stub + (body - stub) * (-into / 0.8) }
    };
    let n = (len / ROAD_STEP).ceil().max(1.0) as usize;
    // each station: how far along, where (on the ground), the way the wall runs, its left, its height
    let st: Vec<(f32, V3, V3, V3, f32)> = (0..=n)
        .map(|k| {
            let s = len * k as f32 / n as f32;
            let (p, d) = at(s);
            (s, v3(p[0], ground_y(p[0], p[1]) - l, p[1]), d, v3(-d.z, 0.0, d.x), height(s, p))
        })
        .collect();
    let (tu, tv) = tile_m(T_WALLING);
    let u0 = hr(a[0], a[1], 504) * tu * 4.0;
    let foot = foot_w + (foot_w - top_w) * ROAD_SINK / body;
    let down = v3(0.0, ROAD_SINK, 0.0);
    let up = |h: f32| v3(0.0, h, 0.0);
    for k in 0..n {
        let (s0, p0, _, l0, h0) = st[k];
        let (s1, p1, _, l1, h1) = st[k + 1];
        let (ua, ub) = ((u0 + s0) / tu, (u0 + s1) / tu);
        for sg in [-1.0f32, 1.0] {
            let (o0, o1) = (l0 * sg, l1 * sg);
            let q = [p0 + o0 * foot - down, p1 + o1 * foot - down, p1 + o1 * half_at(h1) + up(h1), p0 + o0 * half_at(h0) + up(h0)];
            let uv = [(ua * sg, (body + ROAD_SINK) / tv), (ub * sg, (body + ROAD_SINK) / tv), (ub * sg, (body - h1) / tv), (ua * sg, (body - h0) / tv)];
            face_in(g.p.tex(T_WALLING), q, uv, o0 + v3(0.0, 0.3, 0.0));
        }
        // (the top shows only where the wall is down: elsewhere the cope or its ridge is on it)
        if h0 < body - 1e-3 || h1 < body - 1e-3 {
            let q = [p0 + l0 * half_at(h0) + up(h0), p1 + l1 * half_at(h1) + up(h1), p1 - l1 * half_at(h1) + up(h1), p0 - l0 * half_at(h0) + up(h0)];
            face_in(g.p.tex(T_WALLING), q, [(ua, 0.0), (ub, 0.0), (ub, 0.4 / tv), (ua, 0.4 / tv)], v3(0.0, 1.0, 0.0));
        }
    }
    // its squared ends (wall heads)
    for (k, shut, sg) in [(0, ends.0, -1.0f32), (n, ends.1, 1.0)] {
        if !shut {
            continue;
        }
        let (_, p, d, lf, h) = st[k];
        let q = [p - lf * foot - down, p + lf * foot - down, p + lf * half_at(h) + up(h + RIDGE * 0.8), p - lf * half_at(h) + up(h + RIDGE * 0.8)];
        face_in(g.p.tex(T_WALLING), q, [(0.0, (body + ROAD_SINK) / tv), (2.0 * foot / tu, (body + ROAD_SINK) / tv), (2.0 * foot / tu, 0.0), (0.0, 0.0)], d * sg);
    }
    // the wall at `s`: on the ground there, the way it runs, its left, its height
    let frame = |s: f32| -> (V3, V3, V3, f32) {
        let t = (s / len * n as f32).clamp(0.0, n as f32 - 1e-4);
        let k = t.floor() as usize;
        let f = t - k as f32;
        (st[k].1 * (1.0 - f) + st[k + 1].1 * f, st[k].2, st[k].3, st[k].4.min(st[k + 1].4))
    };
    // further off: a ridge of the same stone where the cope is (and the coverband under it)
    let band = spec.cope == Cope::Slab;
    for lod in 1..3 {
        let geo = g.p.veg(lod, T_WALLING);
        for k in 0..n {
            let (s0, p0, _, l0, h0) = st[k];
            let (s1, p1, _, l1, h1) = st[k + 1];
            if h0 < body - 1e-3 || h1 < body - 1e-3 {
                continue;
            }
            let (ua, ub) = ((u0 + s0) / tu * 1.7, (u0 + s1) / tu * 1.7);
            let w = top_w + if band { 0.08 } else { 0.02 };
            for sg in [-1.0f32, 1.0] {
                let q = [p0 + l0 * (w * sg) + up(body - 0.02), p1 + l1 * (w * sg) + up(body - 0.02), p1 + l1 * (0.05 * sg) + up(body + RIDGE), p0 + l0 * (0.05 * sg) + up(body + RIDGE)];
                face_in(geo, q, [(ua, 0.3), (ub, 0.3), (ub, 0.02), (ua, 0.02)], l0 * sg + v3(0.0, 0.5, 0.0));
            }
        }
    }
    // near by: the cope stone by stone, each a box of the wall's own stone
    let way = if hr(a[0], b[1], 530) > 0.5 { 1.0f32 } else { -1.0 };
    let mut s = 0.03;
    let mut i = 0u32;
    while s < len - 0.05 {
        let (p, _) = at(s);
        let r = |salt: u32| hr(p[0], p[1], salt);
        // (thickness along the wall, height, lean along it)
        let (th, ht, lean) = match spec.cope {
            Cope::Edge => (0.07 + 0.07 * r(510), 0.2 + 0.11 * r(511), (r(513) - 0.5) * 0.4),
            Cope::Lean => (0.07 + 0.05 * r(510), 0.24 + 0.08 * r(511), way * (0.42 + 0.2 * r(513))),
            Cope::Slab => (0.22 + 0.26 * r(510), 0.13 + 0.09 * r(511), (r(513) - 0.5) * 0.1),
            Cope::BuckDoe => (0.11 + 0.05 * r(510), if i % 2 == 0 { 0.34 + 0.05 * r(511) } else { 0.17 + 0.04 * r(511) }, (r(513) - 0.5) * 0.12),
        };
        let (c0, d, lf, h) = frame(s + th * 0.5);
        if h >= body - 1e-3 {
            let across = match spec.cope {
                Cope::Slab => 0.24 + 0.1 * r(512),
                _ => 2.0 * top_w + 0.05 + 0.07 * r(512),
            };
            let bed = body + if band { 0.07 } else { 0.0 };
            let rot = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), (r(514) - 0.5) * 0.14) * UnitQuaternion::from_axis_angle(&nalgebra::Unit::new_normalize(lf), lean);
            // (a leaning stone is let down so that its low corner beds on the wall)
            let c = c0 + up(bed + ht * 0.5 * lean.cos() - 0.02 - 0.3 * th * lean.sin().abs());
            stone(g.p.veg(0, T_WALLING), c, rot * d, rot * Vector3::y(), rot * lf, v3(th, ht, across), r(515));
        }
        s += th * if spec.cope == Cope::Lean { 0.95 } else { 1.0 } + 0.006 + 0.02 * r(517);
        i += 1;
    }
    // the coverband under a slab cope, and the throughs half way up, standing proud of the face
    if band {
        let mut s = 0.0;
        while s < len - 0.2 {
            let (p, _) = at(s);
            let r = |salt: u32| hr(p[0], p[1], salt);
            let w = (0.42 + 0.4 * r(540)).min(len - s);
            let (c0, d, lf, h) = frame(s + w * 0.5);
            if h >= body - 1e-3 {
                stone(g.p.veg(0, T_WALLING), c0 + up(body + 0.03), d, Vector3::y(), lf, v3(w - 0.012, 0.075, 2.0 * top_w + 0.13 + 0.08 * r(541)), r(542));
            }
            s += w;
        }
    }
    if spec.throughs {
        let mut s = 0.3 + 0.5 * hr(a[0], a[1], 545);
        while s < len - 0.3 {
            let (p, _) = at(s);
            let r = |salt: u32| hr(p[0], p[1], salt);
            let (c0, d, lf, h) = frame(s);
            let y = body * 0.52 + 0.04 * (r(546) - 0.5);
            if h >= body - 1e-3 {
                stone(g.p.veg(0, T_WALLING), c0 + up(y), d, Vector3::y(), lf, v3(0.2 + 0.14 * r(547), 0.07 + 0.03 * r(548), 2.0 * half_at(y) + 0.1 + 0.08 * r(549)), r(550));
            }
            s += 0.75 + 0.5 * r(551);
        }
    }
    // the tumbled stones: most in the field, a few fallen at the verge's side of the stub, a
    // few left lying on it
    if let Some((g0, g1)) = gap {
        let (mid, _) = at((g0 + g1) * 0.5);
        for k in 0..20 {
            let kk = k as f32;
            let r = |salt: u32| hr(mid[0] + kk * 0.37, mid[1] - kk * 0.53, salt);
            let s = g0 - 0.3 + (g1 - g0 + 0.6) * r(521);
            let (c0, _, lf, h) = frame(s.clamp(0.0, len));
            let out = match k {
                0..13 => (0.45 + 1.6 * r(522).powf(1.5)) * spec.spill,
                13..16 => -(0.48 + 0.2 * r(522)) * spec.spill,
                _ => 0.0,
            };
            let (x, z) = (c0.x + lf.x * out, c0.z + lf.z * out);
            let y = if k < 16 { ground_y(x, z) - l + 0.05 } else { c0.y + h + 0.06 };
            let sz = v3(0.22 + 0.22 * r(523), 0.1 + 0.09 * r(524), 0.16 + 0.14 * r(525));
            let rot = UnitQuaternion::from_euler_angles((r(526) - 0.5) * 0.7, r(527) * TAU, (r(528) - 0.5) * 0.7);
            stone(g.p.tex(T_WALLING), v3(x, y, z), rot * Vector3::x(), rot * Vector3::y(), rot * Vector3::z(), sz, r(529));
        }
    }
    // solid from end to end, as one box about the chord (a gap's stub with the rest: he goes
    // round, or over the top of it)
    let (cx, cz) = ((a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5);
    let chord = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-3);
    let (ax, az) = ((b[0] - a[0]) / chord, (b[1] - a[1]) / chord);
    // (as wide as the wall, and as the line bows off its chord)
    let bow = pts.iter().map(|p| ((p[0] - a[0]) * -az + (p[1] - a[1]) * ax).abs()).fold(0.0, f32::max);
    let top = st.iter().map(|s| s.1.y).fold(f32::MIN, f32::max) + body + RIDGE;
    g.c.obbs.push(Obb { cx, cz, ax, az, hx: chord * 0.5, hz: ROAD_FOOT + bow, h: top, los: gap.is_none() });
}
