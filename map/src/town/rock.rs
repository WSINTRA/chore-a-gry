//! Natural rock for The Quarry (`quarry.rs`): the crag's face as one broken mass of bedded
//! limestone, and the loose blocks and boulders (fallen on the scree, weathered out of the cap,
//! the old pit's walls). All of it in `T_LIMESTONE`, laid on in world metres along whichever way
//! each facet looks, so the stone's thin beds lie level on every face and nothing stretches.
//!
//! The face (`Crag`): a sheet standing out from the 4 m ground lattice's own steep slope between
//! the top of the crag and its foot (`roads::hill::Hill::crag_lines`), sampled on a grid along
//! the face (metres round it at a fixed radius) and up it (absolute heights). How far out it
//! stands at each point is built of the rock's structure, all of it fixed by where it is:
//! - beds between partings at uneven heights, each set out or back on its neighbours (a soft one
//!   well back, so the bed over it overhangs), the partings notched in;
//! - joints across each pair of beds at uneven spacing, each block between them leaning out or
//!   in by its own amount;
//! - deep fissures every 6 to 12 m, cutting the face and notching its skyline;
//! - the whole leaning back as it climbs, the lip broken back, and noise over everything.
//! Over the lip the sheet runs back as the rock's top, its grikes along the joints, and dives
//! under the cap. At its foot a skirt of scree (`T_SCAR`, laid on as the ground is) is banked
//! against it. Its colliders are boxes along the face, each standing where the rock is at a
//! walker's height; its stand-in for the distant map is the same sheet, coarse, in one colour.
use super::*;
use crate::meshgen::Geo;
use crate::roads::hill::Hill;
use crate::roads::P;

/// The radius the distance round the face is measured at (metres).
const RREF: f32 = 30.0;
/// How far round either side of the crag's sector the rock runs on, sinking into the slope.
const RUN_ON: f32 = 16.0;

/// A quad of rock, flat-shaded, its texture laid on in world metres along the axis it faces most
/// (`t`'s repeat; v runs down the faces, so the beds lie level). Corners counter-clockwise seen
/// from the front.
pub(super) fn rock_quad(geo: &mut Geo, t: usize, p: [V3; 4]) {
    let n = (p[2] - p[0]).cross(&(p[3] - p[1]));
    let Some(n) = n.try_normalize(1e-9) else { return };
    let (tu, tv) = tile_m(t);
    let uv = |q: V3| {
        if n.y.abs() > 0.7 {
            (q.x / tu, q.z / tv)
        } else if n.x.abs() > n.z.abs() {
            (q.z / tu, -q.y / tv)
        } else {
            (q.x / tu, -q.y / tv)
        }
    };
    geo.quad_n(p, p.map(uv), [n; 4]);
}

/// Facets of rock under construction: those that look up go to the stone's top (`T_LIMESTONE_TOP`,
/// weathered flat: no beds to show), the rest to its face (`T_LIMESTONE`).
#[derive(Default)]
pub(super) struct Rock {
    side: Vec<[V3; 4]>,
    top: Vec<[V3; 4]>,
}

impl Rock {
    pub(super) fn quad(&mut self, p: [V3; 4]) {
        let n = (p[2] - p[0]).cross(&(p[3] - p[1]));
        if let Some(n) = n.try_normalize(1e-9) {
            if n.y > 0.7 { self.top.push(p) } else { self.side.push(p) }
        }
    }
    /// Into the tile's parts, each facet in its texture.
    pub(super) fn emit(self, parts: &mut crate::meshgen::Parts) {
        for (t, qs) in [(T_LIMESTONE, self.side), (T_LIMESTONE_TOP, self.top)] {
            if !qs.is_empty() {
                let geo = parts.tex(t);
                for p in qs {
                    rock_quad(geo, t, p);
                }
            }
        }
    }
    /// Into one mesh (the distant map's, in one colour).
    fn emit_into(self, geo: &mut Geo) {
        for p in self.side.into_iter().chain(self.top) {
            rock_quad(geo, T_LIMESTONE, p);
        }
    }
}

/// A block of the limestone: a box with its edges broken and rounded, a few flat facets cut
/// across it, bulging and dented, `half` its half sizes, its middle at `c`, turned `yaw` about
/// the upright and tipped a little. `key` (from where it lies) makes each one its own; `detail`
/// is the grid on each side (2 for small stones, 3 for blocks).
pub(super) fn boulder(rock: &mut Rock, c: V3, half: V3, yaw: f32, key: u32, detail: usize) {
    let hk = |i: u32| (hash(key as i32, i as i32, 981) % 10_000) as f32 / 10_000.0;
    // the cuts: planes across corners and edges, flattening them
    let cuts: Vec<(V3, f32)> = (0..4)
        .map(|i| {
            let (a, e) = (hk(i * 3) * TAU, (hk(i * 3 + 1) - 0.35) * 2.2);
            (v3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()), 0.72 + 0.2 * hk(i * 3 + 2))
        })
        .collect();
    let (tip_x, tip_z) = ((hk(20) - 0.5) * 0.25, (hk(21) - 0.5) * 0.25);
    let rot = UnitQuaternion::from_euler_angles(tip_x, yaw, tip_z);
    let seed = key % 10_007;
    let at = |q: V3| -> V3 {
        // the cube's point pushed out to a rounded box (an L4 ball), dented by noise
        let l4 = (q.x.powi(4) + q.y.powi(4) + q.z.powi(4)).powf(0.25).max(1e-6);
        let mut s = q / l4;
        let n = crate::world::vnoise(q.x * 1.7 + seed as f32, q.y * 1.7 + q.z * 0.9, 1.0, 982) * 0.6 + crate::world::vnoise(q.z * 3.1 - seed as f32, q.x * 3.1 + q.y, 1.0, 983) * 0.4;
        s *= 0.86 + 0.24 * n;
        for (nrm, d) in &cuts {
            let k = s.dot(nrm);
            if k > *d {
                s -= nrm * (k - d);
            }
        }
        c + rot * v3(s.x * half.x, s.y * half.y, s.z * half.z)
    };
    let m = detail.max(1);
    // the six sides of the cube, each as (origin corner, u step, v step) seen from outside
    let sides: [(V3, V3, V3); 6] = [
        (v3(-1.0, -1.0, 1.0), v3(2.0, 0.0, 0.0), v3(0.0, 2.0, 0.0)),
        (v3(1.0, -1.0, -1.0), v3(-2.0, 0.0, 0.0), v3(0.0, 2.0, 0.0)),
        (v3(1.0, -1.0, 1.0), v3(0.0, 0.0, -2.0), v3(0.0, 2.0, 0.0)),
        (v3(-1.0, -1.0, -1.0), v3(0.0, 0.0, 2.0), v3(0.0, 2.0, 0.0)),
        (v3(-1.0, 1.0, 1.0), v3(2.0, 0.0, 0.0), v3(0.0, 0.0, -2.0)),
        (v3(-1.0, -1.0, -1.0), v3(2.0, 0.0, 0.0), v3(0.0, 0.0, 2.0)),
    ];
    for (o, du, dv) in sides {
        let pt = |i: usize, j: usize| at(o + du * (i as f32 / m as f32) + dv * (j as f32 / m as f32));
        for j in 0..m {
            for i in 0..m {
                rock.quad([pt(i, j), pt(i + 1, j), pt(i + 1, j + 1), pt(i, j + 1)]);
            }
        }
    }
}

fn h01(a: i32, b: i32, salt: u32) -> f32 {
    (hash(a, b, salt) % 10_000) as f32 / 10_000.0
}

/// The face of a hill's crag: its partings, joints and fissures, fixed by height and by the
/// distance round the face.
pub(super) struct Crag<'a> {
    h: &'a Hill,
    /// where the face's distance round (`s`, metres at `RREF`) starts, and how far it runs
    b_start: f32,
    pub(super) s_end: f32,
    /// the partings between the beds, from below the foot to over the top (absolute heights)
    parts: Vec<f32>,
    /// the joints along the face, for each pair of beds: (where, how deep)
    joints: Vec<Vec<(f32, f32)>>,
    /// the fissures: (where, how deep, half their width)
    fissures: Vec<(f32, f32, f32)>,
    /// the blocks between the fissures: where each begins
    big: Vec<f32>,
}

/// One column of the face: the bearing, its section's lines, how much of the crag it is in, and
/// the bottom and top of the rock.
#[derive(Clone, Copy)]
pub(super) struct Col {
    pub(super) s: f32,
    pub(super) b: f32,
    rt: f32,
    rf: f32,
    ht: f32,
    wgt: f32,
    pub(super) y_bot: f32,
    pub(super) y_top: f32,
}

impl<'a> Crag<'a> {
    pub(super) fn new(h: &'a Hill) -> Crag<'a> {
        let c = &h.crag;
        let b_start = c.b0 - RUN_ON;
        let span = (c.b1 - c.b0).rem_euclid(360.0) + 2.0 * RUN_ON;
        let s_end = span.to_radians() * RREF;
        // partings from 14 m under the foot up, every 0.6 to 2.3 m (the k-th from that datum)
        let mut parts = vec![];
        let mut y = c.h_foot - 14.0;
        let mut k = 0;
        while y < c.h_top + 6.0 {
            parts.push(y);
            y += 0.6 + 1.7 * h01(k, 0, 961);
            k += 1;
        }
        let groups = parts.len() / 2 + 1;
        let joints = (0..groups as i32)
            .map(|g| {
                let mut v = vec![];
                let mut s = -2.0 + h01(g, 1, 962) * 2.0;
                let mut m = 0;
                while s < s_end + 3.0 {
                    v.push((s, 0.25 + 0.4 * h01(g, m, 963)));
                    s += 1.1 + 2.6 * h01(g, m, 964);
                    m += 1;
                }
                v
            })
            .collect();
        let (mut fissures, mut big) = (vec![], vec![-10.0]);
        let mut s = 2.0 + 4.0 * h01(0, 0, 965);
        let mut m = 0;
        while s < s_end + 6.0 {
            fissures.push((s, 1.0 + 1.3 * h01(m, 1, 966), 0.45 + 0.5 * h01(m, 2, 966)));
            big.push(s);
            s += 5.5 + 6.5 * h01(m, 3, 966);
            m += 1;
        }
        Crag { h, b_start, s_end, parts, joints, fissures, big }
    }

    fn bearing(&self, s: f32) -> f32 {
        (self.b_start + (s / RREF).to_degrees()).rem_euclid(360.0)
    }

    /// The bed a height is in (its index; the partings under and over it).
    fn bed(&self, y: f32) -> (usize, f32, f32) {
        let k = self.parts.partition_point(|&p| p <= y).max(1) - 1;
        let k = k.min(self.parts.len() - 2);
        (k, self.parts[k], self.parts[k + 1])
    }

    /// The nearest joint across the beds `k` is in: how far off and how deep.
    fn joint(&self, k: usize, s: f32) -> (f32, f32, usize) {
        let js = &self.joints[(k / 2).min(self.joints.len() - 1)];
        let i = js.partition_point(|j| j.0 <= s);
        let mut best = (f32::MAX, 0.0, 0);
        for q in [i.saturating_sub(1), i.min(js.len() - 1)] {
            let d = (s - js[q].0).abs();
            if d < best.0 {
                best = (d, js[q].1, q);
            }
        }
        // (the block: the joint under it, counting along)
        (best.0, best.1, if js[best.2].0 <= s { best.2 } else { best.2.saturating_sub(1) })
    }

    /// The fissures' cut at `s`: how far in, and how far its notch drops the skyline.
    fn fissure(&self, s: f32) -> (f32, f32) {
        let mut cut: (f32, f32) = (0.0, 0.0);
        for &(at, deep, hw) in &self.fissures {
            let d = (s - at).abs();
            if d < hw * 2.0 {
                cut.0 = cut.0.max(deep * (1.0 - crate::math::smooth(d, 0.0, hw)));
                cut.1 = cut.1.max(1.8 * (1.0 - crate::math::smooth(d, 0.0, hw * 1.7)));
            }
        }
        cut
    }

    /// The column at `s`.
    pub(super) fn col(&self, s: f32) -> Col {
        let h = self.h;
        let c = &h.crag;
        let b = self.bearing(s);
        // (the section's lines where they stand on the ground: `Hill::drawn_at`)
        let (rt, rf, ht) = h.crag_lines(b);
        let (rt, rf) = (Hill::drawn_at(rt), Hill::drawn_at(rf));
        let wgt = h.crag_weight(b).min(1.0);
        // the top: the crag's height here, each block between fissures up or down a little and
        // the odd block of the top beds fallen out, broken back to a parting; then the fissures'
        // notches, and never far over the cap behind
        let bi = self.big.partition_point(|&x| x <= s) as i32;
        let mut raw = c.h_foot + (ht - c.h_foot) * wgt + (h01(bi, 4, 967) - 0.5) * 2.2;
        let top_k = self.bed(raw).0;
        let (_, _, blk) = self.joint(top_k, s);
        if h01(blk as i32, top_k as i32, 968) < 0.3 {
            raw -= 1.3;
        }
        let (k, p0, _) = self.bed(raw);
        let mut y_top = if raw - p0 < 2.5 && k > 0 { p0 } else { raw };
        y_top -= self.fissure(s).1 * wgt;
        let back = h.at(b, rt - 1.0);
        y_top = y_top.min(ground_y(back[0], back[1]) + 0.8);
        let foot = h.at(b, rf + 3.0);
        let y_bot = ground_y(foot[0], foot[1]) - 1.8;
        Col { s, b, rt, rf, ht, wgt, y_bot, y_top: y_top.max(y_bot) }
    }

    /// How far from the summit the face stands in column `q` at height `y`.
    pub(super) fn r_at(&self, q: &Col, y: f32) -> f32 {
        let c = &self.h.crag;
        let s = q.s;
        let t = ((y - c.h_foot) / (q.ht - c.h_foot).max(1.0)).clamp(0.0, 1.0);
        let base = q.rf + 1.2 - 4.0 * t;
        let (k, p0, p1) = self.bed(y);
        let (dj, deep, blk) = self.joint(k, s);
        let ki = k as i32;
        // the bed set out or back (a soft one well back), the block in it leaning its own way
        let mut bed = (h01(ki, 5, 969) - 0.5) * 0.9;
        if h01(ki, 6, 969) < 0.16 {
            bed -= 1.0;
        }
        let bk = blk as i32 * 31 + ki;
        let block = (h01(bk, 7, 970) - 0.5) * 1.0 + (h01(bk, 8, 970) - 0.5) * 0.5 * (y - (p0 + p1) * 0.5);
        // (each parting notched in by its own amount: some hardly at all)
        let pk = if y - p0 < p1 - y { ki } else { ki + 1 };
        let notch = (0.05 + 0.4 * h01(pk, 9, 969)) * (1.0 - crate::math::smooth((y - p0).min(p1 - y), 0.0, 0.3));
        let joint = deep * (1.0 - crate::math::smooth(dj, 0.0, 0.22));
        let lip = 0.7 * crate::math::smooth(y, q.y_top - 0.8, q.y_top);
        let noise = (crate::world::vnoise(s, y, 2.3, 971) - 0.5) * 0.7 + (crate::world::vnoise(s, y, 0.7, 972) - 0.5) * 0.25;
        base + (bed + block + noise) * q.wgt - notch - joint - self.fissure(s).0 * q.wgt - lip
    }

    /// The point of the face in column `q` at height `y`, `r` from the summit.
    fn pt(&self, q: &Col, r: f32, y: f32) -> V3 {
        let p = self.h.at(q.b, r);
        v3(p[0], y, p[1])
    }

    /// The heights the face is sampled at: through each bed, closer by its partings.
    pub(super) fn rows(&self, fine: bool) -> Vec<f32> {
        let mut v = vec![];
        for w in self.parts.windows(2) {
            let (a, b) = (w[0], w[1]);
            if fine {
                v.push(a);
                v.push(a + 0.12);
                v.push(a + 0.32);
                let n = ((b - a - 0.6) / 0.45).floor().max(0.0) as usize;
                for i in 1..=n {
                    v.push(a + 0.32 + (b - a - 0.6) * i as f32 / (n + 1) as f32);
                }
                v.push(b - 0.22);
            } else {
                v.push(a);
            }
        }
        v.push(*self.parts.last().unwrap_or(&0.0));
        v
    }

    /// The section of column `q`: its points from the buried foot up the face, over the lip and
    /// back under the cap (the rows' heights clamped to the column's bottom and top, so a column
    /// lower than its neighbour has some points standing together).
    pub(super) fn section(&self, q: &Col, rows: &[f32], top_rows: usize) -> Vec<V3> {
        let mut v: Vec<V3> = rows.iter().map(|&y| {
            let y = y.clamp(q.y_bot, q.y_top);
            self.pt(q, self.r_at(q, y), y)
        }).collect();
        let r_lip = self.r_at(q, q.y_top);
        let r_in = q.rt - 3.0;
        let (k, _, _) = self.bed(q.y_top - 0.1);
        for i in 1..=top_rows {
            let f = i as f32 / top_rows as f32;
            let r = r_lip + (r_in - r_lip) * f;
            let y = if i == top_rows {
                q.y_top - 2.4
            } else {
                // the top: rough, its joints opened into grikes
                let (dj, _, _) = self.joint(k, q.s + (r_lip - r) * 0.3);
                q.y_top + (crate::world::vnoise(q.s, r, 1.6, 973) - 0.5) * 0.35 - 0.4 * (1.0 - crate::math::smooth(dj, 0.0, 0.2)) - 0.12
            };
            v.push(self.pt(q, r, y));
        }
        v
    }

    /// The columns along the face, `ds` apart (their distances round, from the start).
    pub(super) fn steps(&self, ds: f32) -> Vec<f32> {
        let n = (self.s_end / ds).ceil() as usize;
        (0..=n).map(|i| i as f32 * ds).collect()
    }

    /// The scree banked against the face's foot in column `q` (from inside the rock out onto
    /// the ground): three points.
    fn skirt(&self, q: &Col) -> [V3; 3] {
        let g0 = {
            let p = self.h.at(q.b, q.rf + 2.0);
            ground_y(p[0], p[1])
        };
        let r0 = self.r_at(q, g0 + 0.4);
        let bump = crate::world::vnoise(q.s, 0.0, 1.9, 974);
        let at = |r: f32, up: f32| {
            let p = self.h.at(q.b, r);
            v3(p[0], ground_y(p[0], p[1]) + up, p[1])
        };
        [at(r0 - 0.5, 0.35 + 0.35 * bump), at(r0 + 1.3 + bump, 0.1), at(r0 + 3.2 + bump, -0.25)]
    }

    /// Where the strip of the face round `s` (its middle) stands: at the foot of the crag there.
    /// The tile this is in builds the strip.
    fn owner(&self, s: f32) -> P {
        let b = self.bearing(s);
        self.h.at(b, Hill::drawn_at(self.h.crag_lines(b).1))
    }

    /// Whether column `q` has any rock showing above the ground.
    pub(super) fn shows(&self, q: &Col) -> bool {
        q.wgt > 0.05 && q.y_top > q.y_bot + 2.2
    }

    /// The face's mesh in the tile at (x0, z0): each strip between two columns built by the
    /// tile its foot's middle is in.
    pub(super) fn build(&self, g: &mut Gen, x0: f32, z0: f32) {
        let rows = self.rows(true);
        const TOP: usize = 6;
        let steps = self.steps(0.45);
        let mine = |p: P| p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL;
        let mut last: Option<(Col, Vec<V3>, [V3; 3])> = None;
        for &s in &steps {
            let q = self.col(s);
            // (only the strips this tile builds need their sections)
            let mid = self.owner(s - 0.225);
            if !mine(mid) && !mine(self.owner(s + 0.225)) {
                last = None;
                continue;
            }
            let sec = self.section(&q, &rows, TOP);
            let sk = self.skirt(&q);
            if let Some((pq, ps, psk)) = &last {
                if mine(mid) && (self.shows(pq) || self.shows(&q)) {
                    let mut rock = Rock::default();
                    for j in 0..sec.len() - 1 {
                        let quad = [sec[j], ps[j], ps[j + 1], sec[j + 1]];
                        let tall = (quad[0] - quad[3]).norm().max((quad[1] - quad[2]).norm());
                        if tall > 1e-3 {
                            rock.quad(quad);
                        }
                    }
                    rock.emit(&mut g.p);
                    let (tu, tv) = tile_m(T_SCAR);
                    let geo = g.p.tex(T_SCAR);
                    for j in 0..2 {
                        let quad = [sk[j + 1], psk[j + 1], psk[j], sk[j]];
                        let n = (quad[2] - quad[0]).cross(&(quad[3] - quad[1]));
                        if let Some(n) = n.try_normalize(1e-9) {
                            geo.quad_n(quad, quad.map(|p| (p.x / tu, p.z / tv)), [n; 4]);
                        }
                    }
                }
            }
            last = Some((q, sec, sk));
        }
    }

    /// The face's colliders whose middle is in the tile at (x0, z0): a box every 0.9 m along it,
    /// from where the rock stands furthest out at a walker's knee, waist or head (there and a
    /// little either side of the box's middle: a joint's mouth is no way in) back into the hill under the cap, as high as its
    /// top.
    pub(super) fn colliders(&self, g: &mut Gen, x0: f32, z0: f32) {
        let w = 0.9;
        let n = (self.s_end / w).ceil() as i32;
        for i in 0..n {
            let s = (i as f32 + 0.5) * w;
            let mut r_out = 0.0;
            let mut top = f32::MIN;
            let mut shown = 0;
            let mut q_mid = self.col(s);
            for d in [-0.3f32, 0.0, 0.3] {
                let q = self.col(s + d);
                if self.shows(&q) {
                    shown += 1;
                }
                let foot = {
                    let p = self.h.at(q.b, self.r_at(&q, q.y_bot + 2.0) + 0.3);
                    ground_y(p[0], p[1])
                };
                let r = [0.3f32, 1.0, 1.8].iter().map(|u| self.r_at(&q, (foot + u).clamp(q.y_bot, q.y_top))).fold(f32::MIN, f32::max);
                r_out = f32::max(r_out, r);
                top = top.max(q.y_top);
                if d == 0.0 {
                    q_mid = q;
                }
            }
            if shown < 2 {
                continue;
            }
            let r_in = q_mid.rt - 2.0;
            let c = self.h.at(q_mid.b, (r_out + r_in) * 0.5);
            if !(c[0] >= x0 && c[0] < x0 + CELL && c[1] >= z0 && c[1] < z0 + CELL) {
                continue;
            }
            let a = q_mid.b.to_radians();
            let along = [a.cos(), a.sin()];
            let hx = w * 0.5 * r_out / RREF + 0.06;
            let hz = ((r_out - r_in) * 0.5).max(0.5);
            g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: along[0], az: along[1], hx, hz, h: top, los: true });
        }
    }

    /// The stand-in for the distant map: the same face, coarse (a column every 2.5 m, a row at
    /// each parting), a little inside the real one, in the stone's colour.
    pub(super) fn far(&self, out: &mut Geo, x0: f32, z0: f32) {
        let rows = self.rows(false);
        let steps = self.steps(2.5);
        let mine = |p: P| p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL;
        let mut rock = Rock::default();
        let mut last: Option<(Col, Vec<V3>)> = None;
        for &s in &steps {
            if !mine(self.owner(s - 1.25)) && !mine(self.owner(s + 1.25)) {
                last = None;
                continue;
            }
            let q = self.col(s);
            let sec: Vec<V3> = self.section(&q, &rows, 2).into_iter().map(|p| {
                let c = v3(self.h.c[0], p.y, self.h.c[1]);
                p - (p - c).normalize() * 0.3
            }).collect();
            if let Some((pq, ps)) = &last {
                if mine(self.owner(s - 1.25)) && (self.shows(pq) || self.shows(&q)) {
                    for j in 0..sec.len() - 1 {
                        let quad = [sec[j], ps[j], ps[j + 1], sec[j + 1]];
                        if (quad[0] - quad[3]).norm().max((quad[1] - quad[2]).norm()) > 1e-3 {
                            rock.quad(quad);
                        }
                    }
                }
            }
            last = Some((q, sec));
        }
        // (the colour set only when there is rock to draw: it stays on the mesh for what follows)
        if !rock.side.is_empty() || !rock.top.is_empty() {
            rock.emit_into(super::far::col(out, 0xbab3a0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::roads::net;

    fn quarry() -> &'static Hill {
        net().layout.hills.iter().find(|h| h.name == "The Quarry").expect("The Quarry is in network.txt")
    }

    /// The tiles the crag stands in, built.
    fn tiles(h: &Hill) -> Vec<(Cell, crate::meshgen::Parts)> {
        let (a, b) = (crate::grid::cell_of(h.c[0] - 60.0, h.c[1] - 60.0), crate::grid::cell_of(h.c[0] + 60.0, h.c[1] + 10.0));
        let mut v = vec![];
        for cj in a.1..=b.1 {
            for ci in a.0..=b.0 {
                v.push(super::super::gen_cell(ci, cj));
            }
        }
        v
    }

    fn inside(o: &Obb, p: P) -> bool {
        let (dx, dz) = (p[0] - o.cx, p[1] - o.cz);
        let (lx, lz) = (dx * o.ax + dz * o.az, -dx * o.az + dz * o.ax);
        lx.abs() < o.hx && lz.abs() < o.hz
    }

    /// Nobody walks into the face at its foot, and its colliders stand no further out than the
    /// rock (no walking into thin air a metre short of it).
    #[test]
    fn the_crag_is_solid_where_it_stands() {
        let h = quarry();
        let c = Crag::new(h);
        let built = tiles(h);
        let obbs: Vec<&Obb> = built.iter().flat_map(|(cell, _)| cell.obbs.iter()).collect();
        let (mut shown, mut open, mut walls) = (0, vec![], vec![]);
        let mut s = 0.0;
        while s < c.s_end {
            let q = c.col(s);
            s += 0.7;
            if !c.shows(&q) || q.wgt < 0.9 {
                continue;
            }
            shown += 1;
            let foot = h.at(q.b, c.r_at(&q, q.y_bot + 2.0) + 0.3);
            let gy = ground_y(foot[0], foot[1]);
            let r = c.r_at(&q, (gy + 1.0).clamp(q.y_bot, q.y_top));
            // (out beyond where the rock stands furthest out at knee, waist or head, here or
            // half a metre either side: a joint's mouth is no way in)
            let r_max = [-0.45f32, 0.0, 0.45].iter().flat_map(|d| {
                let q = c.col(q.s + d);
                [0.3f32, 1.0, 1.8].map(|u| c.r_at(&q, (gy + u).clamp(q.y_bot, q.y_top)))
            }).fold(f32::MIN, f32::max);
            let (into, out) = (h.at(q.b, r - 0.45), h.at(q.b, r_max + 1.0));
            if !obbs.iter().any(|o| inside(o, into) && o.h > gy + 1.5) {
                open.push(q.b);
            }
            // (the face's own boxes, not the fallen blocks' at its foot)
            if obbs.iter().any(|o| o.hz > 2.0 && inside(o, out)) {
                walls.push(q.b);
            }
        }
        assert!(shown > 40, "only {shown} columns of the face show");
        assert!(open.len() * 20 <= shown, "the face lets a walker in at bearings {open:?}");
        assert!(walls.len() * 20 <= shown, "invisible walls out from the face at bearings {walls:?}");
    }

    /// The face is drawn the right way out: its facets look out from the hill (and up, over the
    /// top), not into it.
    #[test]
    fn the_crag_faces_out() {
        let h = quarry();
        let built = tiles(h);
        let (mut out, mut all) = (0.0f64, 0.0f64);
        for (_, parts) in &built {
            for (t, g) in &parts.tex {
                if *t != T_LIMESTONE && *t != T_LIMESTONE_TOP {
                    continue;
                }
                for tri in &g.t {
                    let [a, b, c] = tri.0.map(|i| g.v[i as usize].position);
                    let n = (b - a).cross(&(c - a));
                    let m = (a + b + c) / 3.0;
                    if h.polar([m.x, m.z]).0 > 50.0 {
                        continue;
                    }
                    let away = v3(m.x - h.c[0], 0.0, m.z - h.c[1]).normalize() + v3(0.0, 0.5, 0.0);
                    out += n.dot(&away) as f64;
                    all += n.norm() as f64;
                }
            }
        }
        assert!(all > 0.0, "no rock built");
        assert!(out > all * 0.15, "the rock faces into the hill ({out:.0} of {all:.0})");
    }
}
