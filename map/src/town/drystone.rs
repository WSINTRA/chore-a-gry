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
