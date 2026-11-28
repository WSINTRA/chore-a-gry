//! The furniture of the building site (`super`): the printed hoarding along the council's road
//! and the mesh panels round the rest, the gate and what stands inside it, the sales cabin and
//! its boards, the compound (cabins two high with their stair, the site office, the plant pen,
//! the store, the bays of sand and stone, pipes, kerbs and truss packs), the silt fence along
//! the gill, the second phase pegged out behind its board, and on the road front the old field
//! gateway with the council's sign beside it, older than everything else here.
use super::house::{bar, picture, sheet};
use super::*;
use crate::tex::newbuild as sitetex;

/// A hoarding sheet's width and height, a mesh panel's.
const SHEET: f32 = 2.44;
const HOARD_H: f32 = 2.4;
const MESH: f32 = 3.5;
const MESH_H: f32 = 2.0;
/// The old field gateway: how far short of the far end of the road front (the compound's side)
/// its middle is.
const OLD_GATE: f32 = 12.0;
const STEEL: u32 = 0x9aa0a4;
const TIMBER: u32 = 0x8a7350;

/// A frame at `p` with its x along `d` or against it, whichever puts its z into the site (`into`
/// is any vector that points in).
fn inward(p: P, d: P, into: P) -> F {
    let d = if dot([-d[1], d[0]], into) >= 0.0 { d } else { mul(d, -1.0) };
    F::free(p[0], p[1], d[0], d[1])
}

/// The frame of a length of fence from `a` to `b`, its face (local -z) looking out of the site,
/// and how long it is.
fn run_frame(a: P, b: P, into: P) -> (F, f32) {
    let d = unit(sub(b, a));
    if dot([-d[1], d[0]], into) >= 0.0 {
        (F::free(a[0], a[1], d[0], d[1]), dist(a, b))
    } else {
        (F::free(b[0], b[1], -d[0], -d[1]), dist(a, b))
    }
}

/// The way into the site from a point of its boundary whose line runs along `d`.
fn into_at(n: &Net, s: &Site, p: P, d: P) -> P {
    let l = left(d);
    if poly_contains(&n.layout.areas[s.area].poly, add(p, mul(l, 1.2))) { l } else { mul(l, -1.0) }
}

/// One sheet of the hoarding in its frame, `len` long: the printed face to the road, the back
/// of the board with its post and rails, following the ground.
fn hoarding(g: &mut Gen, f: &F, len: f32, pic: (f32, f32, f32, f32)) {
    let (ya, yb) = (g.gy(f, 0.0, 0.0) - g.lift, g.gy(f, len, 0.0) - g.lift);
    let (u0, v0, u1, v1) = pic;
    g.p.tex(T_HOARDING).quad([f.v(len, yb, 0.0), f.v(0.0, ya, 0.0), f.v(0.0, ya + HOARD_H, 0.0), f.v(len, yb + HOARD_H, 0.0)], [(u0, v1), (u1, v1), (u1, v0), (u0, v0)]);
    let (tu, tv) = tile_m(T_OSB);
    g.p.tex(T_OSB).quad([f.v(0.0, ya, 0.03), f.v(len, yb, 0.03), f.v(len, yb + HOARD_H, 0.03), f.v(0.0, ya + HOARD_H, 0.03)], [(0.0, HOARD_H / tv), (len / tu, HOARD_H / tv), (len / tu, 0.0), (0.0, 0.0)]);
    g.cbox(f, TIMBER, -0.05, 0.03, 0.05, 0.13, ya - 0.3, ya + HOARD_H);
    for h in [0.5, 1.9] {
        bar(g, f, TIMBER, (0.0, ya + h, 0.08), (len, yb + h, 0.08), 0.05, 0.1);
    }
    g.coll(f, 0.0, -0.03, len, 0.13, ya.max(yb) + HOARD_H, true);
}

/// One panel of mesh fencing in its frame, `len` long, standing in its two feet.
fn mesh(g: &mut Gen, f: &F, len: f32) {
    let (ya, yb) = (g.gy(f, 0.0, 0.0) - g.lift, g.gy(f, len, 0.0) - g.lift);
    g.p.tex(T_HERAS).quad2([f.v(0.0, ya + 0.12, 0.0), f.v(len, yb + 0.12, 0.0), f.v(len, yb + 0.12 + MESH_H, 0.0), f.v(0.0, ya + 0.12 + MESH_H, 0.0)], [(0.0, 1.0), (len / MESH, 1.0), (len / MESH, 0.0), (0.0, 0.0)]);
    for (x, y) in [(0.12, ya), (len - 0.12, yb)] {
        g.cbox(f, 0x8e8c84, x - 0.11, -0.3, x + 0.11, 0.3, y - 0.05, y + 0.14);
    }
    g.coll(f, 0.0, -0.05, len, 0.05, ya.max(yb) + MESH_H, false);
}

/// Mesh panels from `a` to `b`, those whose middle is in the tile.
fn mesh_run(g: &mut Gen, x0: f32, z0: f32, a: P, b: P, into: P) {
    let len = dist(a, b);
    let n = (len / MESH).round().max(1.0) as usize;
    for k in 0..n {
        let (p, q) = (roads::lerp(a, b, k as f32 / n as f32), roads::lerp(a, b, (k + 1) as f32 / n as f32));
        if graph::inside(x0, z0, roads::lerp(p, q, 0.5)) {
            let (f, l) = run_frame(p, q, into);
            mesh(g, &f, l);
        }
    }
}

/// A low white rail on posts along the show homes' lawns, in its frame.
fn knee_rail(g: &mut Gen, f: &F, len: f32) {
    let (ya, yb) = (g.gy(f, 0.0, 0.0) - g.lift, g.gy(f, len, 0.0) - g.lift);
    g.cbox(f, 0xe8e6de, -0.05, -0.05, 0.05, 0.05, ya - 0.1, ya + 0.5);
    bar(g, f, 0xe8e6de, (0.0, ya + 0.42, 0.0), (len, yb + 0.42, 0.0), 0.06, 0.09);
}

/// Where the hoarding starts along a road front from the gate: clear of the estate road.
fn front_start(n: &Net, chain: &[P]) -> f32 {
    let mut s = 0.0;
    while s < 30.0 && !graph::off_road(n, along_line(chain, s).0, 0.4) {
        s += 0.25;
    }
    s
}

fn chain_len(chain: &[P]) -> f32 {
    chain.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// The first of the two sheets left out of the compound's side of the hoarding for the old
/// field gateway.
fn old_gate_sheet(n: &Net, s: &Site) -> i32 {
    let s0 = front_start(n, &s.front_yard);
    ((chain_len(&s.front_yard) - OLD_GATE - s0) / SHEET - 1.0).round() as i32
}

/// The boundary: hoarding along the council's road (a knee rail along the sales front and the
/// show homes' lawns, the old gateway left in it), mesh panels round the rest, a silt fence
/// inside them along the beck.
fn boundary(g: &mut Gen, n: &Net, s: &Site, x0: f32, z0: f32) {
    let a = &n.layout.areas[s.area];
    for (chain, yard) in [(&s.front_yard, true), (&s.front_show, false)] {
        let (s0, total) = (front_start(n, chain), chain_len(chain));
        let gap = old_gate_sheet(n, s);
        let mut k = 0;
        while s0 + (k as f32 + 0.5) * SHEET < total {
            let (sa, sb) = (s0 + k as f32 * SHEET, (s0 + (k + 1) as f32 * SHEET).min(total));
            let ((p, d), q) = (along_line(chain, sa), along_line(chain, sb).0);
            let into = into_at(n, s, p, d);
            let here = graph::inside(x0, z0, roads::lerp(p, q, 0.5));
            let (f, len) = run_frame(p, q, into);
            if !here || (yard && (k == gap || k == gap + 1)) {
            } else if !yard && (sa + sb) * 0.5 < SHOW_RUN {
                knee_rail(g, &f, len);
            } else {
                // the printed sheets come round in turn between plain ones
                let pic = match k % 6 {
                    1 => sitetex::panel_uv((k as usize / 6) % sitetex::PANELS),
                    4 => sitetex::sign_uv([sitetex::SIGN_PART_EX, sitetex::SIGN_SELLING][(k as usize / 6) % 2]),
                    _ => sitetex::sign_uv(sitetex::SIGN_PLAIN),
                };
                hoarding(g, &f, len, pic);
                // the site's signs by the gate
                let signs: &[usize] = match (yard, k) {
                    (true, 0) => &[sitetex::SIGN_VISITORS, sitetex::SIGN_HARD_HATS],
                    (true, 2) => &[sitetex::SIGN_NO_VALUE, sitetex::SIGN_DOGS],
                    (true, 3) => &[sitetex::SIGN_MUD],
                    _ => &[],
                };
                let y = g.gy(&f, len * 0.5, 0.0) - g.lift;
                for (i, &sg) in signs.iter().enumerate() {
                    picture(g, &f, sitetex::sign_uv(sg), len * (0.27 + 0.46 * i as f32), -0.02, y + 1.25, 0.62, 0.62, false);
                }
            }
            k += 1;
        }
    }
    // the rest: every side of the area that is not on the road front
    let front = |p: P| s.front_show.iter().chain(&s.front_yard).any(|q| dist(*q, p) < 0.01);
    let m = a.poly.len();
    for i in 0..m {
        let (p, q) = (a.poly[i], a.poly[(i + 1) % m]);
        if front(p) && front(q) {
            continue;
        }
        let d = unit(sub(q, p));
        let into = into_at(n, s, roads::lerp(p, q, 0.5), d);
        mesh_run(g, x0, z0, p, q, into);
        // along the beck: a silt fence a couple of metres inside
        let by_beck = n.layout.water.iter().any(|w| w.pts.windows(2).any(|v| seg_dist(roads::lerp(p, q, 0.5), v[0], v[1]).0 < 32.0));
        if by_beck {
            let (p, q) = (add(p, mul(into, 2.2)), add(q, mul(into, 2.2)));
            let pieces = (dist(p, q) / 2.0).round().max(1.0) as usize;
            for k in 0..pieces {
                let (u, v) = (roads::lerp(p, q, k as f32 / pieces as f32), roads::lerp(p, q, (k + 1) as f32 / pieces as f32));
                if graph::inside(x0, z0, roads::lerp(u, v, 0.5)) {
                    let (f, len) = run_frame(u, v, into);
                    let (ya, yb) = (g.gy(&f, 0.0, 0.0) - g.lift, g.gy(&f, len, 0.0) - g.lift);
                    g.p.col(0x1b1c1e).quad2([f.v(0.0, ya, 0.0), f.v(len, yb, 0.0), f.v(len, yb + 0.6, 0.0), f.v(0.0, ya + 0.6, 0.0)], [(0.0, 0.0); 4]);
                    g.cbox(&f, TIMBER, -0.025, -0.025, 0.025, 0.025, ya - 0.1, ya + 0.75);
                }
            }
        }
    }
}

/// The old field gateway on the road front and the council's sign beside it: two leaning
/// timber posts, a rusted tubular gate chained shut between them, and a little way along,
/// in front of the hoarding, the enamel sign on its own post.
fn old_gateway(g: &mut Gen, n: &Net, s: &Site) {
    let s0 = front_start(n, &s.front_yard);
    let sa = s0 + old_gate_sheet(n, s) as f32 * SHEET;
    let ((p, d), q) = (along_line(&s.front_yard, sa), along_line(&s.front_yard, sa + 2.0 * SHEET).0);
    let into = into_at(n, s, p, d);
    let (f, len) = run_frame(p, q, into);
    let (ya, yb) = (g.gy(&f, 0.0, 0.0) - g.lift, g.gy(&f, len, 0.0) - g.lift);
    let grey = 0x6e6a60;
    for (x, y, lean) in [(0.15, ya, -0.06f32), (len - 0.15, yb, 0.05)] {
        bar(g, &f, grey, (x, y - 0.3, 0.0), (x + lean, y + 1.55, 0.02), 0.22, 0.22);
    }
    let rust = 0x6b4a34;
    let y = |t: f32| ya + (yb - ya) * t;
    for h in [0.25f32, 0.48, 0.72, 0.96, 1.2] {
        bar(g, &f, rust, (0.3, y(0.06) + h, 0.0), (len - 0.3, y(0.94) + h, 0.0), 0.04, 0.04);
    }
    for t in [0.06f32, 0.5, 0.94] {
        let x = 0.3 + (len - 0.6) * (t - 0.06) / 0.88;
        bar(g, &f, rust, (x, y(t) + 0.2, 0.0), (x, y(t) + 1.24, 0.0), 0.04, 0.04);
    }
    bar(g, &f, rust, (0.3, y(0.06) + 0.25, 0.0), (len - 0.3, y(0.94) + 1.2, 0.0), 0.035, 0.035);
    // the chain and its padlock round the shutting post
    g.cbox(&f, 0x3a3a3c, len - 0.42, -0.06, len - 0.2, 0.06, yb + 0.86, yb + 0.92);
    g.cbox(&f, 0xb08a3a, len - 0.36, -0.09, len - 0.28, -0.05, yb + 0.76, yb + 0.86);
    g.coll(&f, 0.0, -0.1, len, 0.1, ya.max(yb) + 1.3, false);
    // the council's sign, just beyond it, proud of the hoarding
    let x = len + 1.3;
    let ys = g.gy(&f, x, -0.2) - g.lift;
    g.cbox(&f, 0x55585c, x - 0.04, -0.24, x + 0.04, -0.16, ys - 0.2, ys + 2.3);
    picture(g, &f, sitetex::sign_uv(sitetex::SIGN_COUNCIL), x, -0.25, ys + 1.5, 0.8, 0.8, false);
    g.cbox(&f, 0x6a665e, x - 0.4, -0.245, x + 0.4, -0.235, ys + 1.5, ys + 2.3);
}

/// A site cabin in a frame: a steel box from (x0, z0) to (x1, z1) on the floor line `y0`, its
/// door and shuttered windows on its local -z side (`flip`: on its +z side).
fn cabin(g: &mut Gen, f: &F, r: (f32, f32, f32, f32), y0: f32, hex: u32, flip: bool) {
    let (x0, z0, x1, z1) = r;
    let h = 2.5;
    g.cbox(f, hex, x0, z0, x1, z1, y0 + 0.12, y0 + h);
    g.cbox(f, crate::tex::shade(hex, 0.7), x0 - 0.03, z0 - 0.03, x1 + 0.03, z1 + 0.03, y0, y0 + 0.12);
    g.cbox(f, crate::tex::shade(hex, 1.15), x0 - 0.04, z0 - 0.04, x1 + 0.04, z1 + 0.04, y0 + h, y0 + h + 0.1);
    let (zf, s) = if flip { (z1, 1.0f32) } else { (z0, -1.0) };
    let face = |g: &mut Gen, hex: u32, xa: f32, xb: f32, ya: f32, yb: f32, out: f32| {
        let (za, zb) = (zf, zf + s * out);
        g.cbox(f, hex, xa, za.min(zb), xb, za.max(zb), y0 + ya, y0 + yb);
    };
    face(g, crate::tex::shade(hex, 0.8), x0 + 0.8, x0 + 1.7, 0.15, 2.15, 0.03);
    face(g, 0x2a2a2c, x0 + 1.55, x0 + 1.62, 1.05, 1.2, 0.06);
    let mut x = x0 + 2.6;
    while x + 1.3 < x1 - 0.4 {
        // a window behind its steel shutter
        face(g, crate::tex::shade(hex, 0.62), x, x + 1.2, 1.0, 2.0, 0.035);
        for k in 1..5 {
            face(g, crate::tex::shade(hex, 0.5), x + 0.03, x + 1.17, 1.0 + 0.2 * k as f32 - 0.008, 1.0 + 0.2 * k as f32 + 0.008, 0.045);
        }
        x += 2.6;
    }
}

/// A floodlight on a pole at a point of a frame: two lamp heads on a crossbar 8 m up.
pub(super) fn floodlight(g: &mut Gen, f: &F, x: f32, z: f32) {
    let (wx, wz) = f.p(x, z);
    on_ground(g, wx, wz, |g| {
        g.p.col(STEEL).prism(&tr(wx, 0.0, wz), 0.09, 0.06, 8.0, 8, true);
        g.cbox(f, 0x4a4f53, x - 0.7, z - 0.04, x + 0.7, z + 0.04, 7.9, 7.98);
        for dx in [-0.5f32, 0.5] {
            g.cbox(f, 0x2a2c2e, x + dx - 0.2, z - 0.12, x + dx + 0.2, z + 0.22, 7.6, 7.9);
            let m = f.mat(x + dx, 7.58, z + 0.05);
            g.p.lamp(0xfff2d8).cuboid_m(&m, v3(0.34, 0.04, 0.28), (1.0, 1.0, 1.0));
        }
        g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Lamp, pos: v3(wx, 7.5, wz), dir: v3(0.0, -1.0, 0.0), color: 0xfff0d8, power: 1.7 });
        g.coll(f, x - 0.1, z - 0.1, x + 0.1, z + 0.1, 8.0, false);
    });
}

/// The gate across the estate road (its two mesh leaves stood open back into the site, a chain
/// and padlock hanging on one), the fence back from its posts to the road front with the way
/// through for people on foot, the watchman's hut and the hose bay inside it.
fn gate(g: &mut Gen, n: &Net, s: &Site, x0: f32, z0: f32) {
    // (local x into the site along the road, z to the right of the way in)
    let f = F::free(s.gate_at[0], s.gate_at[1], s.into[0], s.into[1]);
    let half = n.nearest(s.gate[0], s.gate[1], 4.0).map_or(4.5, |h| n.edges[h.edge as usize].class.half()) + 0.3;
    let back = n.nearest(s.gate[0], s.gate[1], 4.0).map_or(8.3, |h| n.edges[h.edge as usize].class.corridor());
    let (px, pz) = f.p(0.0, 0.0);
    stood(g, x0, z0, [px, pz], 12.0, |g| {
        for side in [-1.0f32, 1.0] {
            let z = side * half;
            let y = g.gy(&f, 0.0, z) - g.lift;
            g.cbox(&f, 0x3d4a57, -0.08, z - 0.08, 0.08, z + 0.08, y - 0.2, y + 2.3);
            // the leaf, swung in
            let (ex, ez) = (4.4, z + side * 0.9);
            let ye = g.gy(&f, ex, ez) - g.lift;
            g.p.tex(T_HERAS).quad2([f.v(0.1, y + 0.15, z), f.v(ex, ye + 0.15, ez), f.v(ex, ye + 2.1, ez), f.v(0.1, y + 2.1, z)], [(0.0, 1.0), (1.3, 1.0), (1.3, 0.0), (0.0, 0.0)]);
            for h in [0.15f32, 2.1] {
                bar(g, &f, STEEL, (0.1, y + h, z), (ex, ye + h, ez), 0.05, 0.05);
            }
            bar(g, &f, STEEL, (ex, ye + 0.15, ez), (ex, ye + 2.1, ez), 0.05, 0.05);
            g.coll(&f, 0.1, z.min(ez) - 0.05, ex, z.max(ez) + 0.05, y + 2.1, false);
            if side > 0.0 {
                g.cbox(&f, 0x3a3a3c, ex - 0.3, ez - 0.05, ex - 0.05, ez + 0.05, ye + 1.05, ye + 1.1);
                g.cbox(&f, 0xb08a3a, ex - 0.22, ez - 0.08, ex - 0.14, ez - 0.04, ye + 0.93, ye + 1.05);
            }
        }
        // the limit on its post, inside on the left
        let (sx, sz) = (6.0, -half - 1.2);
        let ys = g.gy(&f, sx, sz) - g.lift;
        let sf = F::facing(f.p(sx, sz).0, f.p(sx, sz).1, mul(s.into, -1.0));
        g.cbox(&sf, 0x55585c, -0.04, 0.0, 0.04, 0.08, ys - 0.2, ys + 2.2);
        picture(g, &sf, sitetex::sign_uv(sitetex::SIGN_TRAFFIC), 0.0, -0.01, ys + 1.5, 0.7, 0.7, false);
        g.cbox(&sf, 0x8a8c8e, -0.35, 0.0, 0.35, 0.01, ys + 1.5, ys + 2.2);
    });
    // the fence back from each post to where the road front's begins; on the sales side the
    // first of it is left open for people on foot
    for (side, chain) in [(-1.0f32, &s.front_yard), (1.0, &s.front_show)] {
        // (which side of the way in each front is on)
        let end = along_line(chain, front_start(n, chain)).0;
        // (round the back of the estate road's pavement, not across its mouth)
        let side = if dot(sub(end, s.gate), [-s.into[1], s.into[0]]) < 0.0 { -1.0 } else { side.abs() };
        let open = if std::ptr::eq(chain, &s.front_show) { 1.4 } else { 0.0 };
        let (ax, az) = f.p(0.0, side * (half + open));
        let (cx, cz) = f.p(0.0, side * (back + 0.4));
        mesh_run(g, x0, z0, [ax, az], [cx, cz], s.into);
        mesh_run(g, x0, z0, [cx, cz], end, sub([cx, cz], roads::lerp(s.gate, s.gate_at, 0.5)));
    }
    // the watchman's hut, and the hose bay beyond it
    let hut = (6.0, -half - 9.0, 8.4, -half - 7.1);
    let (hx, hz) = f.p(7.2, -half - 8.0);
    stood(g, x0, z0, [hx, hz], 8.0, |g| {
        let base = g.level(&f, hut.0, hut.1, hut.2, hut.3);
        g.lifted(base, |g| {
            cabin(g, &f, hut, 0.0, 0x56645c, true);
            // its window, the light on in it after dark
            let m = f.mat(7.9, 1.5, hut.3 + 0.02);
            g.p.lamp(0xe8d8a8).cuboid_m(&m, v3(0.7, 0.6, 0.03), (1.0, 1.0, 1.0));
            let (lx, lz) = f.p(7.9, hut.3 + 0.9);
            g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Spill, pos: v3(lx, 1.5, lz), dir: v3(lx - hx, -0.4, lz - hz).normalize(), color: 0xffd8a0, power: 0.5 });
            g.coll(&f, hut.0, hut.1, hut.2, hut.3, 2.6, true);
        });
    });
    let (bx, bz) = f.p(13.0, -half - 7.5);
    stood(g, x0, z0, [bx, bz], 6.0, |g| {
        g.top(&f, T_CONCRETE, 11.0, -half - 9.2, 15.0, -half - 5.8, 0.04);
        on_ground(g, bx, bz, |g| {
            // the standpipe, the hose in a heap, the washer on its wheels
            let (sx, sz) = f.p(11.3, -half - 9.0);
            g.p.col(0x2a5a9a).prism(&tr(sx, 0.0, sz), 0.04, 0.04, 1.1, 6, true);
            g.cbox(&f, 0xb08a3a, 11.2, -half - 9.0, 11.3, -half - 8.9, 0.95, 1.02);
            for k in 0..3 {
                let (cx, cz) = f.p(11.9, -half - 8.6);
                g.p.col(0x2e3a2a).prism(&tr(cx, 0.04 + 0.05 * k as f32, cz), 0.34 - 0.03 * k as f32, 0.34 - 0.03 * k as f32, 0.05, 10, false);
            }
            g.cbox(&f, 0xc8a020, 13.6, -half - 8.9, 14.3, -half - 8.4, 0.18, 0.75);
            g.cbox(&f, 0x1c1c1e, 13.55, -half - 8.95, 13.75, -half - 8.35, 0.0, 0.3);
            g.coll(&f, 13.5, -half - 9.0, 14.3, -half - 8.3, 0.75, false);
        });
    });
}

/// The sales front: the cabin with its pitched roof, porch and boards, a flag, the V-board at
/// the gate, the visitors' bays, and a floodlight.
fn sales(g: &mut Gen, n: &Net, s: &Site, x0: f32, z0: f32) {
    let (p, d) = along_line(&s.front_show, 13.5);
    let f = inward(p, d, s.into);
    let (cx, cz) = f.p(0.0, 5.5);
    stood(g, x0, z0, [cx, cz], 12.0, |g| {
        let (bx0, bz0, bx1, bz1) = (-4.9, 4.0, 4.9, 7.0);
        let base = g.level(&f, bx0, bz0, bx1, bz1) + 0.25;
        g.lifted(base, |g| {
            let cream = 0xe9e4d2;
            g.cbox(&f, cream, bx0, bz0, bx1, bz1, 0.0, 2.5);
            g.cbox(&f, 0x12525e, bx0 - 0.02, bz0 - 0.02, bx1 + 0.02, bz1 + 0.02, 2.2, 2.5);
            g.cbox(&f, 0x4a4640, bx0 - 0.02, bz0 - 0.02, bx1 + 0.02, bz1 + 0.02, -1.0, 0.0);
            g.gable_roof(&f, T_FELT, T_RENDER, bx0, bz0, bx1, bz1, 2.5, 0.75, 0.3);
            // the door under its porch, up two steps
            g.cbox(&f, 0x12525e, -0.5, bz0 - 0.03, 0.5, bz0, 0.0, 2.05);
            g.p.gloss(0x1c2228).cuboid_m(&f.mat(0.0, 1.45, bz0 - 0.04), v3(0.6, 0.8, 0.02), (1.0, 1.0, 1.0));
            g.cbox(&f, 0xf2f2ee, -1.0, bz0 - 1.3, 1.0, bz0, 2.15, 2.25);
            let (a, b, c) = (f.v(-1.0, 2.25, bz0 - 1.3), f.v(1.0, 2.25, bz0 - 1.3), f.v(0.0, 2.75, bz0 - 1.3));
            g.p.col(0xf2f2ee).quad2([b, a, c, c], [(0.0, 0.0); 4]);
            g.p.col(0x4a4b4d).quad2([a, c, f.v(0.0, 2.75, bz0), f.v(-1.0, 2.25, bz0)], [(0.0, 0.0); 4]);
            g.p.col(0x4a4b4d).quad2([c, b, f.v(1.0, 2.25, bz0), f.v(0.0, 2.75, bz0)], [(0.0, 0.0); 4]);
            for x in [-0.92f32, 0.92] {
                g.cbox(&f, 0xf2f2ee, x - 0.04, bz0 - 1.26, x + 0.04, bz0 - 1.18, -0.3, 2.15);
            }
            g.cbox(&f, TIMBER, -1.0, bz0 - 1.3, 1.0, bz0, -0.4, 0.0);
            g.cbox(&f, TIMBER, -0.8, bz0 - 1.65, 0.8, bz0 - 1.3, -0.6, -0.14);
            // a window either side: one open, one behind its roller shutter
            g.p.gloss(0x1c2228).cuboid_m(&f.mat(2.7, 1.45, bz0 - 0.02), v3(1.8, 1.0, 0.03), (1.0, 1.0, 1.0));
            g.cbox(&f, 0x9a9ea2, 1.75, bz0 - 0.1, 3.65, bz0, 1.95, 2.12);
            g.cbox(&f, 0x9a9ea2, -3.65, bz0 - 0.06, -1.75, bz0, 0.9, 2.12);
            for k in 1..8 {
                g.cbox(&f, 0x7c8084, -3.62, bz0 - 0.066, -1.78, bz0 - 0.06, 0.9 + 0.15 * k as f32, 0.91 + 0.15 * k as f32);
            }
            // the opening hours by the door, the name on the end towards the gate
            picture(g, &f, sitetex::sign_uv(sitetex::SIGN_HOURS), 1.15, bz0 - 0.03, 1.0, 0.62, 0.62, false);
            let ef = F::facing(f.p(bx1 + 0.03, 5.5).0, f.p(bx1 + 0.03, 5.5).1, [f.ex, f.ez]);
            picture(g, &ef, sitetex::panel_uv(sitetex::PANEL_NAME), 0.0, 0.0, 0.4, 1.9, 1.9, false);
            g.coll(&f, bx0, bz0, bx1, bz1, 3.2, true);
            g.coll(&f, -1.0, bz0 - 1.3, 1.0, bz0, 0.0, false);
        });
        // the flag before it
        let (fx, fz) = (5.6, 1.6);
        let (wx, wz) = f.p(fx, fz);
        on_ground(g, wx, wz, |g| {
            g.p.col(0xd8d8d4).prism(&tr(wx, 0.0, wz), 0.05, 0.03, 7.6, 8, true);
            picture(g, &f, sitetex::sign_uv(sitetex::SIGN_FLAG), fx - 0.78, fz, 5.5, 1.45, 1.9, true);
            g.coll(&f, fx - 0.08, fz - 0.08, fx + 0.08, fz + 0.08, 7.6, false);
        });
        floodlight(g, &f, -6.2, 6.0);
    });
    // the V-board inside the rail by the gate: a sheet to each way along the road
    let (p, d) = along_line(&s.front_show, front_start(n, &s.front_show) + 2.6);
    let vf = inward(p, d, s.into);
    let (vx, vz) = vf.p(0.0, 1.6);
    stood(g, x0, z0, [vx, vz], 5.0, |g| {
        on_ground(g, vx, vz, |g| {
            for (side, pic) in [(-1.0f32, sitetex::PANEL_SHOW), (1.0, sitetex::PANEL_HOMES)] {
                // (each turned from square on to the road towards the traffic it faces)
                let a = side * 0.6;
                let out = [-(vf.ez * a.cos() + vf.ex * a.sin()), vf.ex * a.cos() - vf.ez * a.sin()];
                let (ox, oz) = vf.p(side * 0.95, 1.6);
                let bf = F::facing(ox, oz, out);
                picture(g, &bf, sitetex::panel_uv(pic), 0.0, 0.0, 1.0, 2.0, 2.0, false);
                g.cbox(&bf, 0xe8e6de, -1.0, 0.012, 1.0, 0.04, 1.0, 3.0);
                for x in [-0.9f32, 0.9] {
                    g.cbox(&bf, TIMBER, x - 0.05, 0.04, x + 0.05, 0.14, -0.3, 3.0);
                }
            }
            g.coll(&vf, -1.9, 0.9, 1.9, 2.3, 3.0, false);
        });
    });
    // the visitors' bays, block-paved, off the estate road's pavement on the sales side
    let gf = F::free(s.gate[0], s.gate[1], s.into[0], s.into[1]);
    let show_side = if dot(sub(s.front_show[1], s.gate), [-s.into[1], s.into[0]]) > 0.0 { 1.0f32 } else { -1.0 };
    let back = n.nearest(s.gate[0], s.gate[1], 4.0).map_or(8.3, |h| n.edges[h.edge as usize].class.corridor());
    let (z_a, z_b) = (show_side * (back + 0.3), show_side * (back + 5.3));
    let (bx, bz) = gf.p(8.7, (z_a + z_b) * 0.5);
    stood(g, x0, z0, [bx, bz], 0.0, |g| {
        g.top(&gf, T_COBBLE, 6.0, z_a.min(z_b), 11.4, z_a.max(z_b), 0.035);
        for k in 0..3 {
            let x = 6.0 + 2.7 * k as f32;
            g.gline(&gf, 0xdcdcd4, (x, z_a), (x, z_b), 0.1, 0.05);
        }
        if hash(s.gate[0] as i32, s.gate[1] as i32, 0xba7) % 3 != 0 {
            let (wx, wz) = gf.p(7.35, (z_a + z_b) * 0.5);
            g.c.parked.push((wx, wz, gf.heading() + PI * 0.5 * show_side));
        }
    });
}

/// The compound's frame: x along the road front from eight metres past the gate, z into the site.
pub(super) fn compound_frame(s: &Site) -> F {
    let (o, e) = (along_line(&s.front_yard, 8.0).0, along_line(&s.front_yard, 50.0).0);
    let d = unit(sub(e, o));
    // (kept this way round whichever side of it the site is: the layout is written from the gate)
    if dot([-d[1], d[0]], s.into) >= 0.0 { F::free(o[0], o[1], d[0], d[1]) } else { F::free(o[0], o[1], d[0], d[1]).turned() }
}

/// Where the site's dumpers are left in the plant pen, in the compound's frame.
pub(super) const DUMPERS: [(f32, f32); 2] = [(13.5, 11.0), (17.0, 11.0)];

/// Where the site's dumpers are left (`super::dumpers`): in the pen, nose to its way in, and
/// one beside the plot whose slab is down, along the side of it.
pub(super) fn dumpers(s: &Site) -> Vec<(P, f32)> {
    let f = compound_frame(s);
    // (a heading is the angle from +z towards +x: the pen's way in is on its +z side)
    let (zx, zz) = (f.p(0.0, 1.0).0 - f.ox, f.p(0.0, 1.0).1 - f.oz);
    let mut v: Vec<(P, f32)> = DUMPERS.iter().map(|&(x, z)| ([f.p(x, z).0, f.p(x, z).1], zx.atan2(zz))).collect();
    if let Some(p) = s.plots.iter().find(|p| p.stage == Stage::Slab) {
        // (on whichever side of it no other plot is)
        let (pf, sh) = (p.frame(), p.shape());
        let side = [sh.gx1() + 3.2, sh.x0 - 3.2].into_iter().map(|x| pf.p(x, sh.d * 0.5)).find(|&(x, z)| !s.plots.iter().any(|o| !std::ptr::eq(o, p) && o.holds([x, z])));
        if let Some((x, z)) = side {
            v.push(([x, z], (-pf.ez).atan2(pf.ex)));
        }
    }
    v
}

/// The compound, between the gate and the beck: the plant pen with the bowser in it, the
/// welfare cabins two high with the stair up their end, the site office, two portaloos, the
/// container store, three bays of sand and stone, and the laydown of pipes, kerbs and trusses.
fn compound(g: &mut Gen, s: &Site, x0: f32, z0: f32) {
    let f = compound_frame(s);
    let w = |x: f32, z: f32| {
        let (a, b) = f.p(x, z);
        [a, b]
    };
    // the plant pen: mesh on three sides and either side of its way in
    for (a, b) in [((9.0, 7.0), (20.0, 7.0)), ((9.0, 7.0), (9.0, 17.0)), ((20.0, 7.0), (20.0, 17.0)), ((9.0, 17.0), (12.5, 17.0)), ((16.5, 17.0), (20.0, 17.0))] {
        let (p, q) = (w(a.0, a.1), w(b.0, b.1));
        mesh_run(g, x0, z0, p, q, sub(w(14.5, 12.0), roads::lerp(p, q, 0.5)));
    }
    stood(g, x0, z0, w(11.0, 9.3), 4.0, |g| {
        // the diesel bowser: a bunded tank on a single axle, its hose hung on its end
        let (wx, wz) = f.p(11.0, 9.3);
        on_ground(g, wx, wz, |g| {
            g.cbox(&f, 0x7d8388, 10.0, 8.7, 12.0, 9.9, 0.55, 1.5);
            g.cbox(&f, 0x5a5f63, 9.9, 8.6, 12.1, 10.0, 0.45, 0.6);
            g.cbox(&f, 0x2a2a2c, 12.0, 9.2, 13.1, 9.4, 0.5, 0.58);
            for z in [8.62f32, 9.98] {
                let m = f.mat(11.0, 0.32, z) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), std::f32::consts::FRAC_PI_2).to_homogeneous() * tr(0.0, -0.09, 0.0);
                g.p.col(0x161616).prism(&m, 0.32, 0.32, 0.18, 12, true);
            }
            g.cbox(&f, 0xb02a22, 10.05, 8.66, 10.5, 8.7, 0.9, 1.2);
            g.cbox(&f, 0x1c1c1e, 9.93, 9.1, 10.0, 9.5, 0.7, 1.4);
            g.coll(&f, 9.9, 8.6, 12.1, 10.0, 1.5, false);
        });
    });
    // the welfare cabins, two high, and the stair up the end of them
    stood(g, x0, z0, w(27.0, 8.5), 10.0, |g| {
        let base = g.level(&f, 22.0, 7.0, 33.0, 12.0);
        g.lifted(base, |g| {
            cabin(g, &f, (22.0, 7.0, 31.75, 10.05), 0.0, 0x4f6652, true);
            cabin(g, &f, (22.0, 7.0, 31.75, 10.05), 2.6, 0x5a6a78, true);
            g.coll(&f, 22.0, 7.0, 31.75, 10.05, 5.2, true);
            // the landing at the upper door, and the flight down from it
            let (sx0, sx1) = (31.85, 32.85);
            g.cbox(&f, 0x6a6e73, sx0, 7.0, sx1, 8.2, 2.52, 2.6);
            g.coll(&f, sx0, 7.0, sx1, 8.2, 2.6, false);
            g.cbox(&f, crate::tex::shade(0x5a6a78, 0.8), 31.75, 7.15, 31.78, 8.05, 2.75, 4.7);
            const STEPS: usize = 13;
            for i in 0..STEPS {
                let (za, h) = (8.2 + 0.27 * i as f32, 2.6 - 0.2 * (i + 1) as f32);
                if h > 0.05 {
                    g.cbox(&f, 0x6a6e73, sx0, za, sx1, za + 0.27, h - 0.05, h);
                    g.coll(&f, sx0, za, sx1, za + 0.27, h, false);
                }
            }
            let end = 8.2 + 0.27 * STEPS as f32;
            for x in [sx0 + 0.03, sx1 - 0.03] {
                bar(g, &f, STEEL, (x, 3.6, 8.2), (x, 1.0, end), 0.04, 0.04);
                bar(g, &f, STEEL, (x, 2.6, 8.2), (x, 0.0, end), 0.05, 0.12);
                bar(g, &f, STEEL, (x, 2.6, 7.0), (x, 3.6, 7.0), 0.04, 0.04);
                bar(g, &f, STEEL, (x, 3.6, 7.0), (x, 3.6, 8.2), 0.04, 0.04);
                bar(g, &f, STEEL, (x, 0.0, end), (x, 1.0, end), 0.04, 0.04);
            }
            bar(g, &f, STEEL, (sx0, 3.6, 7.0), (sx1, 3.6, 7.0), 0.04, 0.04);
        });
    });
    // the site office, an OSB lobby on its door, and the two portaloos
    stood(g, x0, z0, w(37.0, 8.5), 9.0, |g| {
        let base = g.level(&f, 34.0, 7.0, 43.5, 11.2);
        g.lifted(base, |g| {
            cabin(g, &f, (34.0, 7.0, 40.0, 10.0), 0.0, 0x5d646c, true);
            g.tblock(&f, T_OSB, 34.6, 10.0, 36.1, 11.1, 0.0, 2.2);
            g.coll(&f, 34.0, 7.0, 40.0, 10.0, 2.6, true);
            g.coll(&f, 34.6, 10.0, 36.1, 11.1, 2.2, false);
            for x in [41.5f32, 42.9] {
                g.cbox(&f, 0x2a6f8a, x - 0.55, 7.65, x + 0.55, 8.75, 0.0, 2.2);
                g.cbox(&f, 0xe6e6e0, x - 0.6, 7.6, x + 0.6, 8.8, 2.2, 2.32);
                g.cbox(&f, 0x235d74, x - 0.4, 8.75, x + 0.4, 8.78, 0.1, 2.0);
                g.coll(&f, x - 0.55, 7.65, x + 0.55, 8.75, 2.3, false);
            }
        });
    });
    // the container store
    stood(g, x0, z0, w(25.0, 15.7), 6.0, |g| {
        let base = g.level(&f, 22.0, 14.5, 28.06, 16.94);
        g.lifted(base, |g| {
            g.tblock(&f, T_CORRUG_RUST, 22.0, 14.5, 28.06, 16.94, 0.0, 2.59);
            for z in [15.1f32, 15.72, 16.34] {
                g.cbox(&f, 0x55585c, 21.96, z - 0.03, 22.0, z + 0.03, 0.2, 2.4);
            }
            g.coll(&f, 22.0, 14.5, 28.06, 16.94, 2.59, true);
        });
    });
    // the bays: sharp sand, stone, hardcore
    stood(g, x0, z0, w(36.0, 17.0), 9.0, |g| {
        let base = g.level(&f, 30.0, 15.0, 42.0, 19.0);
        g.lifted(base, |g| {
            g.tblock(&f, T_BLOCK, 30.0, 18.7, 42.3, 19.0, -0.5, 1.3);
            g.coll(&f, 30.0, 18.7, 42.3, 19.0, 1.3, false);
            for k in 0..4 {
                let x = 30.0 + 4.0 * k as f32;
                g.tblock(&f, T_BLOCK, x, 15.4, x + 0.3, 18.7, -0.5, 1.3);
                g.coll(&f, x, 15.4, x + 0.3, 18.7, 1.3, false);
            }
        });
        for (k, t) in [T_SAND, T_PEBBLE, T_RUBBLE].into_iter().enumerate() {
            let (wx, wz) = f.p(32.15 + 4.0 * k as f32, 17.3);
            on_ground(g, wx, wz, |g| g.heap(t, wx, wz, 1.7, 1.5, 1.0, 0x5a + k as u32));
        }
    });
    // the laydown: drain pipes on bearers, kerbs on pallets, trusses in banded packs
    stood(g, x0, z0, w(45.0, 14.0), 9.0, |g| {
        let (wx, wz) = f.p(45.0, 14.0);
        on_ground(g, wx, wz, |g| {
            for (row, n) in [(0usize, 4usize), (1, 3)] {
                for i in 0..n {
                    let z = 11.0 + 0.36 * i as f32 + 0.18 * row as f32;
                    let m = f.mat(43.0, 0.26 + 0.31 * row as f32, z) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), -std::f32::consts::FRAC_PI_2).to_homogeneous();
                    g.p.col(0xb4622e).prism(&m, 0.17, 0.17, 3.0, 10, true);
                }
            }
            g.cbox(&f, TIMBER, 43.4, 10.8, 43.5, 12.5, 0.0, 0.09);
            g.cbox(&f, TIMBER, 45.4, 10.8, 45.5, 12.5, 0.0, 0.09);
            g.coll(&f, 43.0, 10.8, 46.0, 12.5, 0.75, false);
            for (x, z) in [(43.6f32, 14.0f32), (45.0, 14.2)] {
                g.cbox(&f, TIMBER, x - 0.55, z - 0.5, x + 0.55, z + 0.5, 0.0, 0.14);
                g.cbox(&f, 0x9a988f, x - 0.48, z - 0.45, x + 0.48, z + 0.45, 0.14, 0.9);
                g.coll(&f, x - 0.55, z - 0.5, x + 0.55, z + 0.5, 0.9, false);
            }
            // two packs of trusses lying flat, banded
            for (px, pz) in [(42.5f32, 16.0f32), (42.9, 19.6)] {
                for k in 0..6 {
                    let y = 0.16 + 0.05 * k as f32;
                    bar(g, &f, 0xc9ab72, (px, y, pz), (px + 6.4, y, pz), 0.1, 0.045);
                    bar(g, &f, 0xc9ab72, (px, y, pz), (px + 3.2, y, pz + 2.2), 0.1, 0.045);
                    bar(g, &f, 0xc9ab72, (px + 6.4, y, pz), (px + 3.2, y, pz + 2.2), 0.1, 0.045);
                }
                for x in [px + 1.2, px + 5.2] {
                    g.cbox(&f, 0x2a4a9a, x - 0.02, pz - 0.06, x + 0.02, pz + 0.06, 0.1, 0.46);
                    g.cbox(&f, TIMBER, x - 0.05, pz - 0.1, x + 0.05, pz + 1.0, 0.0, 0.12);
                }
                g.coll(&f, px, pz - 0.05, px + 6.4, pz + 0.6, 0.45, false);
            }
        });
    });
    stood(g, x0, z0, w(21.0, 12.0), 2.0, |g| floodlight(g, &f, 21.0, 12.0));
}

/// The pegs of a house set out on the second phase: a peg at each corner of a rectangle `w` by
/// `d` in a frame, a string line round them.
fn set_out(g: &mut Gen, f: &F, w: f32, d: f32) {
    let c = [(-w * 0.5, 0.0), (w * 0.5, 0.0), (w * 0.5, d), (-w * 0.5, d)];
    let top: Vec<(f32, f32, f32)> = c.iter().map(|&(x, z)| (x, g.gy(f, x, z) - g.lift + 0.5, z)).collect();
    for (k, &(x, y, z)) in top.iter().enumerate() {
        g.cbox(f, 0xc9ab72, x - 0.025, z - 0.025, x + 0.025, z + 0.025, y - 0.6, y);
        g.cbox(f, 0xff6a1a, x - 0.03, z - 0.03, x + 0.03, z + 0.03, y, y + 0.06);
        bar(g, f, 0xff6a1a, (x, y - 0.05, z), (top[(k + 1) % 4].0, top[(k + 1) % 4].1 - 0.05, top[(k + 1) % 4].2), 0.018, 0.018);
    }
}

/// The second phase: houses set out in pegs and string on the stripped ground beyond the end
/// of the estate road (the heaps of its topsoil are the land's: `rise` lines in the network),
/// the line of the road to come pegged on from the turning head, and the board to the main
/// road over the fence.
fn phase2(g: &mut Gen, n: &Net, s: &Site, x0: f32, z0: f32) {
    let a = &n.layout.areas[s.area];
    // the head of the road from the gate: the unadopted turning head furthest from it
    let head = n.nodes.iter().filter(|nd| nd.kind == roads::NodeKind::Head && nd.out.iter().all(|&(e, _)| n.edges[e as usize].unadopted) && poly_contains(&a.poly, [nd.x, nd.z])).max_by(|p, q| dist([p.x, p.z], s.gate).total_cmp(&dist([q.x, q.z], s.gate)));
    if let Some(h) = head {
        let f = F::free(h.x, h.z, s.into[0], s.into[1]);
        let dig = digger(s).map(|d| d.0);
        let ok = |p: P, m: f32| poly_contains(&a.poly, p) && poly_dist(&a.poly, p) > m && !s.plots.iter().any(|o| o.holds(p)) && n.layout.rises.iter().all(|r| r.at(p) < 0.2) && dig.is_none_or(|d| dist(d, p) > 10.0);
        for (x, z, w, d) in [(-4.0f32, -31.0f32, 9.6f32, 8.6f32), (12.0, -29.0, 7.4, 8.0), (12.0, -43.0, 10.4, 7.6), (-6.0, 15.0, 12.0, 8.0), (10.0, 17.0, 7.4, 8.0), (10.0, 31.0, 9.6, 8.6)] {
            let (wx, wz) = f.p(x, z + d * 0.5);
            let corners = [(-w * 0.5, 0.0), (w * 0.5, 0.0), (w * 0.5, d), (-w * 0.5, d)].map(|(cx, cz)| f.p(x + cx, z + cz));
            if graph::inside(x0, z0, [wx, wz]) && corners.iter().all(|c| ok([c.0, c.1], 5.0)) {
                set_out(g, &F::free(f.p(x, z).0, f.p(x, z).1, f.ex, f.ez), w, d);
            }
        }
        // the road to come: a peg either side of its line every six metres
        for k in 1..6 {
            let x = h.r + 1.0 + 6.0 * k as f32;
            for z in [-4.5f32, 4.5] {
                let (wx, wz) = f.p(x, z);
                if graph::inside(x0, z0, [wx, wz]) && ok([wx, wz], 3.0) {
                    let y = ground_y(wx, wz) - g.lift;
                    g.p.col(0xc9ab72).cuboid(v3(wx, y + 0.3, wz), v3(0.05, 0.6, 0.05));
                    g.p.col(0x2a5ad0).cuboid(v3(wx, y + 0.63, wz), v3(0.06, 0.06, 0.06));
                }
            }
        }
    }
    // the board over the fence on the side furthest from the gate
    let m = a.poly.len();
    let Some(i) = (0..m).max_by(|&i, &j| {
        let at = |k: usize| dot(sub(roads::lerp(a.poly[k], a.poly[(k + 1) % m], 0.5), s.gate), s.into);
        at(i).total_cmp(&at(j))
    }) else {
        return;
    };
    let (p, q) = (a.poly[i], a.poly[(i + 1) % m]);
    let mid = roads::lerp(p, q, 0.5);
    let into = into_at(n, s, mid, unit(sub(q, p)));
    let c = add(mid, mul(into, 1.6));
    stood(g, x0, z0, c, 4.0, |g| {
        let f = F::facing(c[0], c[1], mul(into, -1.0));
        on_ground(g, c[0], c[1], |g| {
            for x in [-1.5f32, 1.5] {
                g.cbox(&f, TIMBER, x - 0.07, 0.03, x + 0.07, 0.17, -0.4, 5.4);
            }
            g.cbox(&f, 0xe8e6de, -1.85, 0.0, 1.85, 0.03, 1.9, 5.5);
            picture(g, &f, sitetex::sign_uv(sitetex::SIGN_PHASE2), 0.0, -0.01, 3.7, 1.8, 1.8, false);
            picture(g, &f, sitetex::panel_uv(sitetex::PANEL_NAME), 0.0, -0.01, 1.9, 1.8, 1.8, false);
            g.p.tex(T_OSB).quad([f.v(-1.85, 1.9, 0.031), f.v(1.85, 1.9, 0.031), f.v(1.85, 5.5, 0.031), f.v(-1.85, 5.5, 0.031)], [(0.0, 3.0), (1.5, 3.0), (1.5, 0.0), (0.0, 0.0)]);
            g.coll(&f, -1.6, 0.0, 1.6, 0.2, 5.4, false);
        });
    });
}

/// The boxes that stand in for the cabins far off, in the compound's frame: the welfare cabins,
/// the site office, the store; and the sales cabin in its own (x0, z0, x1, z1, height).
const FAR_YARD: [(f32, f32, f32, f32, f32, u32); 3] = [(22.0, 7.0, 31.75, 10.05, 5.2, 0x54685f), (34.0, 7.0, 40.0, 10.0, 2.6, 0x5d646c), (22.0, 14.5, 28.06, 16.94, 2.59, 0x6a4a3a)];

/// The furniture's stand-ins on the far map in this tile: the cabins and the store as boxes and
/// the hoarding as a strip (where the real tile is not), and after dark the two floodlights and
/// the watchman's window.
pub(super) fn far(out: &mut FarCell, n: &Net, s: &Site, x0: f32, z0: f32) {
    use crate::town::far::col;
    let here = |x: f32, z: f32| graph::inside(x0, z0, [x, z]);
    let boxed = |out: &mut FarCell, f: &F, r: (f32, f32, f32, f32), h: f32, hex: u32| {
        let (mx, mz) = f.p((r.0 + r.2) * 0.5, (r.1 + r.3) * 0.5);
        if here(mx, mz) {
            col(&mut out.soft, hex).cuboid_m(&f.mat((r.0 + r.2) * 0.5, ground_y(mx, mz) + h * 0.5 - 0.3, (r.1 + r.3) * 0.5), v3(r.2 - r.0 - 0.4, h, r.3 - r.1 - 0.4), (1.0, 1.0, 1.0));
        }
    };
    let cf = compound_frame(s);
    for (a, b, c, d, h, hex) in FAR_YARD {
        boxed(out, &cf, (a, b, c, d), h, hex);
    }
    let (p, d) = along_line(&s.front_show, 13.5);
    let sf = inward(p, d, s.into);
    boxed(out, &sf, (-4.9, 4.0, 4.9, 7.0), 3.0, 0xd9d4c2);
    // the hoarding, a sheet at a time as it is built
    for (chain, yard) in [(&s.front_yard, true), (&s.front_show, false)] {
        let (s0, total) = (front_start(n, chain), chain_len(chain));
        let gap = old_gate_sheet(n, s);
        let mut k = 0;
        while s0 + (k as f32 + 0.5) * SHEET < total {
            let (sa, sb) = (s0 + k as f32 * SHEET, (s0 + (k + 1) as f32 * SHEET).min(total));
            let (a, b) = (along_line(chain, sa).0, along_line(chain, sb).0);
            let mid = roads::lerp(a, b, 0.5);
            if here(mid[0], mid[1]) && !(yard && (k == gap || k == gap + 1)) && (yard || (sa + sb) * 0.5 >= SHOW_RUN) {
                let dir = unit(sub(b, a));
                let f = F::free(mid[0], mid[1], dir[0], dir[1]);
                col(&mut out.soft, 0xd6cfba).cuboid_m(&f.mat(0.0, ground_y(mid[0], mid[1]) + 1.1, 0.0), v3(dist(a, b), 2.4, 0.08), (1.0, 1.0, 1.0));
            }
            k += 1;
        }
    }
    // after dark: the floodlights over the compound and the sales front, the watchman's window
    let gf = F::free(s.gate_at[0], s.gate_at[1], s.into[0], s.into[1]);
    let half = n.nearest(s.gate[0], s.gate[1], 4.0).map_or(4.5, |h| n.edges[h.edge as usize].class.half()) + 0.3;
    for ((x, z), up, hex, w) in [(cf.p(21.0, 12.0), 7.6, 0xfff2d8, 1.2), (sf.p(-6.2, 6.0), 7.6, 0xfff2d8, 1.2), (gf.p(7.9, -half - 7.0), 1.5, 0xe8d8a8, 0.6)] {
        if here(x, z) {
            crate::town::far::speck(&mut out.lit_soft, hex, v3(x, ground_y(x, z) + up, z), w);
        }
    }
}

/// The 360 excavator (`town/plant.rs`), dug in beside the plot whose footings are going in:
/// where it stands and the way it faces (a vehicle's heading), its arm towards the trenches.
fn digger(s: &Site) -> Option<(P, f32)> {
    let p = s.plots.iter().find(|p| p.stage == Stage::Footings)?;
    let (f, sh) = (p.frame(), p.shape());
    let (x, z) = f.p(sh.gx1() + 6.2, sh.d * 0.5);
    Some(([x, z], (-f.ex).atan2(-f.ez)))
}

/// The site's furniture in the part of it that is in this tile.
pub(super) fn build(g: &mut Gen, n: &Net, s: &Site, x0: f32, z0: f32) {
    boundary(g, n, s, x0, z0);
    let og = along_line(&s.front_yard, chain_len(&s.front_yard) - OLD_GATE).0;
    stood(g, x0, z0, og, 6.0, |g| old_gateway(g, n, s));
    gate(g, n, s, x0, z0);
    sales(g, n, s, x0, z0);
    compound(g, s, x0, z0);
    phase2(g, n, s, x0, z0);
    if let Some((at, yaw)) = digger(s) {
        stood(g, x0, z0, at, 8.0, |g| crate::town::plant::excavator(g, at[0], at[1], yaw, true));
    }
    let _ = sheet;
}
