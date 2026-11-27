//! The soft clocks in their clearing, as the tile builds them (`clocks.rs` says where everything
//! is and how a dial lies): the dead oak, bare, in bark gone silver; its broken crown and limb
//! ends pale and splintered; the watches draped over three of its limbs, over the edge of a stump
//! at its foot and over a fallen limb on the ground, each a face (`T_DIAL`) on a thin brass shell
//! with its crown and bow; the deer track up from the lane, trodden to mud and broken; and after dark a
//! still, cold light over the tree. The hands and the ants are `render/clocks.rs`'s.
use super::*;
use super::softclocks::{self as ck, Dial, Layout, LIMBS};
use crate::meshgen::Geo;
use crate::roads::P;
use nalgebra::Vector3 as Vec3;

/// The bark: the oak's tile of the trees' atlas (`assets/trees.py`: the bottom row, here v 0.5
/// to 1): u0, u1, v0, v1.
const BARK: (f32, f32, f32, f32) = (0.007, 0.243, 0.512, 0.988);
/// Metres of bark one pass up the tile covers (then back down it, mirrored).
const BARK_M: f32 = 1.7;
/// Bare, weathered wood where a limb has broken off, and the stump's cut top.
const WOOD: u32 = 0x9a8a6e;
/// The watches' brass, and how thick their shell is.
const BRASS: u32 = 0xb08a3c;
const SHELL: f32 = 0.012;

fn inside(x0: f32, z0: f32, p: P) -> bool {
    p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL
}

/// What of the clocks stands in the tile at (x0, z0).
pub(super) fn build(g: &mut Gen, x0: f32, z0: f32) {
    let Some(l) = ck::layout() else { return };
    track(g, l, x0, z0);
    if !inside(x0, z0, l.c) {
        return;
    }
    snag(g, l);
    stump(g, l);
    fallen(g, l);
    for d in &l.dials {
        dial(&mut g.p, d);
    }
    // after dark, a still pale light over the tree (`LightKind::Spill`: on with the lamps)
    g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Spill, pos: v3(l.c[0], l.y + 7.5, l.c[1]), dir: v3(0.0, -1.0, 0.0), color: 0xc4d0ff, power: 0.5 });
    let (x, z) = (l.c[0], l.c[1]);
    g.c.colliders.push(Collider { min_x: x - 0.5, max_x: x + 0.5, min_z: z - 0.5, max_z: z + 0.5, h: l.y + 4.4, los: false });
    let (s, rs, _) = l.stump;
    g.c.colliders.push(Collider { min_x: s.x - rs, max_x: s.x + rs, min_z: s.z - rs, max_z: s.z + rs, h: s.y, los: false });
    let (a, b, r) = l.log;
    let (m, d) = ((a + b) * 0.5, (b - a).normalize());
    let dl = Vec3::new(d.x, 0.0, d.z).normalize();
    g.c.obbs.push(Obb { cx: m.x, cz: m.z, ax: dl.x, az: dl.z, hx: (b - a).norm() * 0.5, hz: r, h: a.y.max(b.y) + r, los: false });
}

/// A quad seen from the side its normals point to, whichever way round its corners were given.
fn quad_out(g: &mut Geo, p: [V3; 4], uv: [(f32, f32); 4], n: [V3; 4]) {
    let face = (p[1] - p[0]).cross(&(p[2] - p[0])) + (p[2] - p[0]).cross(&(p[3] - p[0]));
    if face.dot(&(n[0] + n[1] + n[2] + n[3])) >= 0.0 {
        g.quad_n(p, uv, n);
    } else {
        g.quad_n([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]], [n[3], n[2], n[1], n[0]]);
    }
}

/// Up and back down the bark tile: its v for `s` metres along a limb.
fn bark_v(s: f32) -> f32 {
    let k = (s / BARK_M).rem_euclid(2.0);
    let k = if k > 1.0 { 2.0 - k } else { k };
    BARK.2 + (BARK.3 - BARK.2) * k
}

/// A tube of bark through rings (each a middle and a radius, in the world), `sides` round, the
/// rings turned along it without twisting; `lobes` swells a ring at an angle (a root flare).
/// The last ring's frame, for whatever ends it.
fn bark_tube(g: &mut Geo, rings: &[(V3, f32)], sides: usize, lobes: impl Fn(usize, f32) -> f32) -> (V3, V3) {
    let n = rings.len();
    let tangent = |i: usize| (rings[(i + 1).min(n - 1)].0 - rings[i.saturating_sub(1)].0).normalize();
    let mut side = {
        let t = tangent(0);
        let up = if t.y.abs() > 0.9 { V3::x() } else { V3::y() };
        t.cross(&up).normalize()
    };
    let mut frames = Vec::with_capacity(n);
    let mut along = 0.0;
    for i in 0..n {
        let t = tangent(i);
        side = (side - t * side.dot(&t)).normalize();
        let other = t.cross(&side);
        if i > 0 {
            along += (rings[i].0 - rings[i - 1].0).norm();
        }
        frames.push((side, other, along));
    }
    let ring = |i: usize, k: usize| {
        let (s, o, _) = frames[i];
        let a = k as f32 / sides as f32 * TAU;
        let dir = s * a.cos() + o * a.sin();
        (rings[i].0 + dir * rings[i].1 * lobes(i, a), dir)
    };
    for i in 0..n - 1 {
        for k in 0..sides {
            let (p00, n00) = ring(i, k);
            let (p01, n01) = ring(i, k + 1);
            let (p10, n10) = ring(i + 1, k);
            let (p11, n11) = ring(i + 1, k + 1);
            let (u0, u1) = (BARK.0 + (BARK.1 - BARK.0) * k as f32 / sides as f32, BARK.0 + (BARK.1 - BARK.0) * (k + 1) as f32 / sides as f32);
            let (v0, v1) = (bark_v(frames[i].2), bark_v(frames[i + 1].2));
            quad_out(g, [p00, p01, p11, p10], [(u0, v0), (u1, v0), (u1, v1), (u0, v1)], [n00, n01, n11, n10]);
        }
    }
    (frames[n - 1].0, frames[n - 1].1)
}

/// A limb's curve in the world, every 0.25 m or so.
fn limb_rings(l: &Layout, pts: &[(f32, f32, f32, f32)]) -> Vec<(V3, f32)> {
    let steps = ((pts.len() - 1) * 4).max(2);
    (0..=steps)
        .map(|k| {
            let (p, r) = ck::limb_at(pts, k as f32 / steps as f32 * (pts.len() - 1) as f32);
            (l.world(p), r)
        })
        .collect()
}

/// A broken end: splinters of bare wood standing up out of the last ring.
fn splinters(p: &mut Parts, c: V3, t: V3, side: V3, other: V3, r: f32, key: i32) {
    let geo = p.col(WOOD);
    let n = 9;
    let tip = |k: usize| {
        let a = k as f32 / n as f32 * TAU;
        let h = hash(key, k as i32, 979);
        let up = r * (0.15 + 0.9 * ((h % 100) as f32 / 100.0).powi(2));
        c + (side * a.cos() + other * a.sin()) * r * 0.97 + t * up
    };
    let mid = c + t * r * 0.35;
    for k in 0..n {
        let (a, b) = (tip(k), tip((k + 1) % n));
        let fnm = (a - mid).cross(&(b - mid)).try_normalize(1e-9).unwrap_or(t);
        let nm = if fnm.dot(&t) < 0.0 { -fnm } else { fnm };
        quad_out(geo, [mid, a, b, mid], [(0.0, 0.0); 4], [nm; 4]);
    }
}

/// The dead oak: its trunk with a flared foot, its limbs (broken off short, or tapering to a
/// point), a few dead twigs off them.
fn snag(g: &mut Gen, l: &Layout) {
    let key = hash(l.c[0] as i32, l.c[1] as i32, 980) as i32;
    for (li, limb) in LIMBS.iter().enumerate() {
        let rings = limb_rings(l, limb.pts);
        let trunk = li == 0;
        // the trunk flared into its roots at the foot; every limb gnarled, never quite round
        let k = li as f32 * 1.3;
        let gnarl = move |i: usize, a: f32| {
            let fi = i as f32;
            let flare = if trunk && i < 4 { (0.32 - 0.08 * fi) * (0.5 + 0.5 * (3.0 * a + 0.7).cos()) } else { 0.0 };
            1.0 + flare + 0.07 * (2.0 * a + fi * 0.9 + k).sin() + 0.04 * (5.0 * a - fi * 1.7 + k).sin()
        };
        let sides = if trunk { 16 } else if limb.pts[0].3 > 0.15 { 10 } else { 7 };
        let (side, other) = bark_tube(g.p.tex(T_TREES), &rings, sides, gnarl);
        let n = rings.len();
        let (end, r) = rings[n - 1];
        let t = (end - rings[n - 2].0).normalize();
        if limb.broken {
            splinters(&mut g.p, end, t, side, other, r, key + li as i32);
        } else {
            bark_tube(g.p.tex(T_TREES), &[(end, r), (end + t * r * 2.5, 0.004)], 6, |_, _| 1.0);
        }
    }
    // dead twigs off the limbs, each a short crooked spur
    for (li, limb) in LIMBS.iter().enumerate().skip(1) {
        let m = limb.pts.len() as f32 - 1.0;
        for k in 0..4 {
            let h = hash(key, (li * 8 + k) as i32, 981);
            let u = 0.8 + (m - 1.2) * ((h % 1000) as f32 / 1000.0);
            // (none where a watch hangs)
            if ck::DRAPED.iter().any(|&(dl, du)| dl == li && (u - du).abs() < 0.7) {
                continue;
            }
            let (p, r) = ck::limb_at(limb.pts, u);
            let (q, _) = ck::limb_at(limb.pts, (u + 0.05).min(m));
            let t = l.dir(q - p).normalize();
            let a = ((h >> 10) % 628) as f32 / 100.0;
            let up = if t.y.abs() > 0.9 { V3::x() } else { V3::y() };
            let s = t.cross(&up).normalize();
            let o = t.cross(&s);
            let out = (s * a.cos() + o * a.sin() + t * 0.6 + V3::y() * 0.5).normalize();
            let len = 0.6 + ((h >> 20) % 100) as f32 / 100.0 * 0.9;
            let root = l.world(p) + out * r * 0.5;
            let bend = (out + V3::y() * 0.35 - t * 0.2).normalize();
            let mid = root + out * len * 0.5;
            let tip = mid + bend * len * 0.5;
            let rr = (r * 0.35).min(0.045);
            bark_tube(g.p.tex(T_TREES), &[(root, rr), (mid, rr * 0.6), (tip, 0.006)], 5, |_, _| 1.0);
        }
    }
}

/// The stump at the oak's foot: a short barked drum, its top cut and grey.
fn stump(g: &mut Gen, l: &Layout) {
    let (top, rs, h) = l.stump;
    let foot = top - V3::y() * (h + 0.3);
    let rings: Vec<(V3, f32)> = (0..=4).map(|k| (foot + (top - foot) * (k as f32 / 4.0), rs)).collect();
    bark_tube(g.p.tex(T_TREES), &rings, 16, |_, _| 1.0);
    // the top: cut long ago, gone grey, a darker ring under the bark
    let geo = g.p.col(WOOD);
    let n = 14;
    for k in 0..n {
        let (a0, a1) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
        let at = |a: f32, r: f32| top + v3(a.cos() * r, 0.0, a.sin() * r);
        quad_out(geo, [top, at(a0, rs * 0.9), at(a1, rs * 0.9), top], [(0.0, 0.0); 4], [V3::y(); 4]);
    }
    let geo = g.p.col(0x5e4e3a);
    for k in 0..n {
        let (a0, a1) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
        let at = |a: f32, r: f32| top + v3(a.cos() * r, 0.0, a.sin() * r);
        quad_out(geo, [at(a0, rs * 0.9), at(a0, rs * 1.0), at(a1, rs * 1.0), at(a1, rs * 0.9)], [(0.0, 0.0); 4], [V3::y(); 4]);
    }
}

/// The fallen limb on the ground: bark, its ends broken.
fn fallen(g: &mut Gen, l: &Layout) {
    let (a, b, r) = l.log;
    let rings: Vec<(V3, f32)> = (0..=6).map(|k| (a + (b - a) * (k as f32 / 6.0), r * (1.0 - 0.15 * k as f32 / 6.0))).collect();
    let (side, other) = bark_tube(g.p.tex(T_TREES), &rings, 9, |_, _| 1.0);
    let t = (b - a).normalize();
    let key = hash(l.c[0] as i32, l.c[1] as i32, 982) as i32;
    splinters(&mut g.p, b, t, side, other, r * 0.85, key);
    splinters(&mut g.p, a, -t, other, side, r, key + 1);
}

/// One soft watch: its face, the brass shell behind it and round its edge, the crown and the bow
/// at the XII, the boss in the middle.
fn dial(p: &mut Parts, d: &Dial) {
    const RINGS: usize = 12;
    const SECTORS: usize = 48;
    let pt = |i: usize, j: usize| {
        let rho = i as f32 / RINGS as f32;
        let th = j as f32 / SECTORS as f32 * TAU;
        (rho * th.sin(), rho * th.cos())
    };
    let uv = |a: f32, b: f32| (0.5 + 0.5 * a, 0.5 - 0.5 * b);
    let face = p.tex(T_DIAL);
    for i in 0..RINGS {
        for j in 0..SECTORS {
            let c = [pt(i, j), pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j)];
            let v = c.map(|(a, b)| d.at(a, b, 0.0));
            quad_out(face, v.map(|x| x.0), c.map(|(a, b)| uv(a, b)), v.map(|x| x.1));
        }
    }
    let shell = p.gloss(BRASS);
    for i in 0..RINGS {
        for j in 0..SECTORS {
            let c = [pt(i, j), pt(i, j + 1), pt(i + 1, j + 1), pt(i + 1, j)];
            let v = c.map(|(a, b)| d.at(a, b, -SHELL));
            quad_out(shell, v.map(|x| x.0), [(0.0, 0.0); 4], v.map(|x| -x.1));
        }
    }
    // the edge between them, rounded a little outwards
    for j in 0..SECTORS {
        let (a0, b0) = pt(RINGS, j);
        let (a1, b1) = pt(RINGS, j + 1);
        let (f0, n0) = d.at(a0, b0, 0.0);
        let (f1, n1) = d.at(a1, b1, 0.0);
        let out = |a: f32, b: f32| (d.at(a, b, 0.0).0 - d.at(a * 0.95, b * 0.95, 0.0).0).try_normalize(1e-9).unwrap_or(V3::y());
        let (o0, o1) = (out(a0, b0), out(a1, b1));
        quad_out(shell, [f0, f1, f1 - n1 * SHELL, f0 - n0 * SHELL], [(0.0, 0.0); 4], [o0, o1, o1, o0]);
    }
    // the crown on its stem at the XII, and the bow through it: bent with the rest
    let (stem, _) = d.at(0.0, 1.06, -SHELL * 0.5);
    shell.ball(stem, v3(0.05 * d.r, 0.05 * d.r, 0.05 * d.r), 8, 5, pal_uv(BRASS));
    let (crown, _) = d.at(0.0, 1.13, -SHELL * 0.5);
    shell.ball(crown, v3(0.075 * d.r, 0.075 * d.r, 0.075 * d.r), 10, 6, pal_uv(BRASS));
    let ring: Vec<V3> = (0..=16)
        .map(|k| {
            let a = k as f32 / 16.0 * TAU;
            d.at(0.2 * a.sin(), 1.33 + 0.2 * a.cos(), -SHELL * 0.5).0
        })
        .collect();
    for w in ring.windows(2) {
        let (a, b) = (w[0], w[1]);
        let len = (b - a).norm();
        if len < 1e-5 {
            continue;
        }
        let y = (b - a) / len;
        let rot = UnitQuaternion::rotation_between(&V3::y(), &y).unwrap_or_else(UnitQuaternion::identity);
        let m = Matrix4::new_translation(&a) * rot.to_homogeneous();
        shell.prism(&m, 0.03 * d.r, 0.03 * d.r, len, 6, false);
    }
    // the boss the hands turn on
    let (boss, _) = d.at(0.0, 0.0, 0.006);
    shell.ball(boss, v3(0.045 * d.r, 0.02, 0.045 * d.r), 8, 4, pal_uv(BRASS));
}

/// The deer track: from the lane's verge through the pines to the clearing, a narrow strip trodden
/// to mud where the deer go, broken where they have not worn it through; each piece in the tile
/// its middle is in.
fn track(g: &mut Gen, l: &Layout, x0: f32, z0: f32) {
    let (tu, tv) = tile_m(T_BANK);
    let n = l.track.len();
    for (i, w) in l.track.windows(2).enumerate() {
        let (a, b) = (w[0], w[1]);
        let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
        if !inside(x0, z0, mid) {
            continue;
        }
        let h = hash((mid[0] * 10.0) as i32, (mid[1] * 10.0) as i32, 983);
        if h % 100 < 30 {
            continue;
        }
        // narrower where it leaves the lane and where it comes out into the clearing
        let u = i as f32 / (n - 1) as f32;
        let half = (0.11 + 0.06 * ((h >> 8) % 100) as f32 / 100.0) * (0.6 + 0.4 * (u * PI).sin());
        // (each worn piece starts and stops a little way in from its ends)
        let (cut0, cut1) = (((h >> 16) % 30) as f32 / 100.0, 1.0 - ((h >> 22) % 30) as f32 / 100.0);
        let d = [b[0] - a[0], b[1] - a[1]];
        let len = d[0].hypot(d[1]).max(1e-4);
        let across = [-d[1] / len * half, d[0] / len * half];
        let pieces = 3;
        for k in 0..pieces {
            let (s0, s1) = (cut0 + (cut1 - cut0) * k as f32 / pieces as f32, cut0 + (cut1 - cut0) * (k + 1) as f32 / pieces as f32);
            let at = |s: f32, side: f32| {
                let x = a[0] + d[0] * s + across[0] * side;
                let z = a[1] + d[1] * s + across[1] * side;
                v3(x, ground_y(x, z) + 0.035, z)
            };
            let q = [at(s0, -1.0), at(s1, -1.0), at(s1, 1.0), at(s0, 1.0)];
            quad_out(g.p.tex(T_BANK), q, q.map(|v| (v.x / tu, v.z / tv)), [V3::y(); 4]);
        }
    }
}
