//! The paving of a named place's site (`graph::build_site`): the square is paved where the
//! builder has laid nothing of its own (a car park's tarmac, a beer garden's grass, a bowling
//! green, a school's playground), so that no two surfaces a centimetre or two apart lie over each
//! other and cross where the ground bends (they did on the Drovers Arms' car park: blobs of
//! paving through the tarmac, the bay lines cut off). Where a street laid out round the site
//! still comes onto it (`layout::resite` could move it nowhere clear), the paving, and every
//! surface the builder lays, stops at the back of that road's pavement along the true line
//! (`Net::clearance`), cut square by square of a 2 m lattice like the ground (`mixed_ground`),
//! not in a staircase of whole squares; the kerb round the square stops where the road comes on.
use super::*;
use crate::roads::Net;

pub(super) type Q = (f32, f32);
/// A convex polygon in the site's frame.
pub(super) type Poly = Vec<Q>;
/// A rectangle in the site's frame: (x0, z0, x1, z1), x0 < x1, z0 < z1.
pub(super) type Rect = (f32, f32, f32, f32);

/// Squares of the lattice the site is cut on, each way.
const CELLS: usize = 32;

/// A named place's square, how far each point of it is off the roads, and what its builder has
/// laid over it.
pub(super) struct SiteClip {
    pub(super) f: F,
    pub(super) h: f32,
    /// The whole square is clear of the roads (a hand's breadth onto the back of a pavement is
    /// let be, `graph::SITE_SLACK`).
    pub(super) whole: bool,
    /// The surfaces the builder has laid on the site (`Gen::top`), in its frame.
    pub(super) tops: Vec<Rect>,
    /// (tests) Every surface the builder has laid while building the site: its corners in the
    /// world and its height above the ground.
    #[cfg(test)]
    pub(super) laid: Vec<([Q; 4], f32)>,
    /// How far each corner of the lattice stands off the roads (empty when `whole`).
    c: Vec<f32>,
    n: &'static Net,
}

fn area(p: &[Q]) -> f32 {
    (0..p.len()).map(|i| {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        a.0 * b.1 - b.0 * a.1
    }).sum::<f32>() * 0.5
}

/// The part of a convex polygon where `side` is not negative (`side` linear: a half-plane).
fn clip_half(p: &[Q], side: impl Fn(Q) -> f32) -> Poly {
    let mut out = vec![];
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        let (da, db) = (side(a), side(b));
        if da >= 0.0 {
            out.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            let t = da / (da - db);
            out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        }
    }
    if out.len() >= 3 && area(&out).abs() > 1e-4 { out } else { vec![] }
}

/// A convex polygon less a rectangle: the pieces of it outside the rectangle (at most four).
fn less_rect(p: &[Q], r: Rect) -> Vec<Poly> {
    let mut v = vec![];
    v.push(clip_half(p, |q| r.0 - q.0));
    v.push(clip_half(p, |q| q.0 - r.2));
    let mid = clip_half(&clip_half(p, |q| q.0 - r.0), |q| r.2 - q.0);
    if !mid.is_empty() {
        v.push(clip_half(&mid, |q| r.1 - q.1));
        v.push(clip_half(&mid, |q| q.1 - r.3));
    }
    v.retain(|q| !q.is_empty());
    v
}

/// Is a polygon a rectangle square to the frame (as `Gen::top` lays one)?
pub(super) fn as_rect(p: &[Q]) -> Option<Rect> {
    let r = p.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, q| (b.0.min(q.0), b.1.min(q.1), b.2.max(q.0), b.3.max(q.1)));
    (p.len() == 4 && (area(p).abs() - (r.2 - r.0) * (r.3 - r.1)).abs() < 1e-3).then_some(r)
}

impl SiteClip {
    pub(super) fn new(n: &'static Net, pl: &crate::roads::layout::Place) -> SiteClip {
        let (h, f) = (pl.half, F::facing(pl.x, pl.z, pl.face));
        let step = 2.0 * h / CELLS as f32;
        let at = |k: usize| -h + k as f32 * step;
        let c: Vec<f32> = (0..(CELLS + 1) * (CELLS + 1))
            .map(|k| {
                let (x, z) = f.p(at(k % (CELLS + 1)), at(k / (CELLS + 1)));
                n.clearance([x, z], |_| true, |c| c.corridor())
            })
            .collect();
        let whole = c.iter().all(|c| *c >= -super::graph::SITE_SLACK);
        SiteClip { f, h, whole, tops: vec![], #[cfg(test)] laid: vec![], c: if whole { vec![] } else { c }, n }
    }

    fn step(&self) -> f32 {
        2.0 * self.h / CELLS as f32
    }

    /// How far a point of the frame stands off the roads (negative: on one or its pavement).
    fn clear(&self, q: Q) -> f32 {
        let (x, z) = self.f.p(q.0, q.1);
        self.n.clearance([x, z], |_| true, |c| c.corridor())
    }

    /// The part of a convex polygon off the roads, its edge where it meets the back of a
    /// pavement found on each side by halving (as `mixed_ground` finds where the cover changes),
    /// and cut straight between; where the road's edge crosses it more than once, its quarters.
    fn off_roads(&self, p: &[Q], depth: u32, out: &mut Vec<Poly>) {
        let d: Vec<f32> = p.iter().map(|q| self.clear(*q)).collect();
        if d.iter().all(|d| *d >= 0.0) {
            out.push(p.to_vec());
            return;
        }
        let changes = (0..p.len()).filter(|&i| (d[i] >= 0.0) != (d[(i + 1) % p.len()] >= 0.0)).count();
        if changes == 0 {
            return;
        }
        if changes > 2 && depth < 3 {
            let r = p.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, q| (b.0.min(q.0), b.1.min(q.1), b.2.max(q.0), b.3.max(q.1)));
            let (mx, mz) = ((r.0 + r.2) * 0.5, (r.1 + r.3) * 0.5);
            for (sx, sz) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let q = clip_half(&clip_half(p, |q| (q.0 - mx) * sx), |q| (q.1 - mz) * sz);
                if !q.is_empty() {
                    self.off_roads(&q, depth + 1, out);
                }
            }
            return;
        }
        let mut ring = vec![];
        for i in 0..p.len() {
            let (a, b, da, db) = (p[i], p[(i + 1) % p.len()], d[i], d[(i + 1) % p.len()]);
            if da >= 0.0 {
                ring.push(a);
            }
            if (da >= 0.0) != (db >= 0.0) {
                let (mut lo, mut hi) = (0.0f32, 1.0f32);
                for _ in 0..8 {
                    let m = (lo + hi) * 0.5;
                    let q = (a.0 + (b.0 - a.0) * m, a.1 + (b.1 - a.1) * m);
                    if (self.clear(q) >= 0.0) == (da >= 0.0) { lo = m } else { hi = m }
                }
                let t = (lo + hi) * 0.5;
                ring.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
            }
        }
        if ring.len() >= 3 && area(&ring).abs() > 1e-3 {
            out.push(ring);
        }
    }

    /// The part of a rectangle of the site that is off the roads: the rectangle itself when the
    /// whole site is clear; otherwise square by square of the lattice, whole squares in runs.
    pub(super) fn region(&self, r: Rect) -> Vec<Poly> {
        let rect = |r: Rect| vec![(r.0, r.3), (r.2, r.3), (r.2, r.1), (r.0, r.1)];
        if self.whole {
            return vec![rect(r)];
        }
        let (h, s) = (self.h, self.step());
        let idx = |v: f32| (((v + h) / s).floor().max(0.0) as usize).min(CELLS - 1);
        let (i0, i1, j0, j1) = (idx(r.0 + 1e-4), idx(r.2 - 1e-4), idx(r.1 + 1e-4), idx(r.3 - 1e-4));
        let ok = |i: usize, j: usize| self.c[j * (CELLS + 1) + i] >= 0.0;
        let mut out = vec![];
        for j in j0..=j1 {
            let (za, zb) = ((-h + j as f32 * s).max(r.1), (-h + (j + 1) as f32 * s).min(r.3));
            let mut run: Option<f32> = None;
            for i in i0..=i1 {
                let (xa, xb) = ((-h + i as f32 * s).max(r.0), (-h + (i + 1) as f32 * s).min(r.2));
                let full = ok(i, j) && ok(i + 1, j) && ok(i, j + 1) && ok(i + 1, j + 1);
                if full {
                    run.get_or_insert(xa);
                    continue;
                }
                if let Some(x) = run.take() {
                    out.push(rect((x, za, xa, zb)));
                }
                if xb > xa + 1e-4 && zb > za + 1e-4 {
                    self.off_roads(&rect((xa, za, xb, zb)), 0, &mut out);
                }
            }
            if let Some(x) = run.take() {
                out.push(rect((x, za, (-h + (i1 + 1) as f32 * s).min(r.2), zb)));
            }
        }
        out
    }

    /// The paving: the square off the roads, less what the builder has laid on it.
    pub(super) fn paving(&self) -> Vec<Poly> {
        let h = self.h;
        let mut v = self.region((-h, -h, h, h));
        for t in &self.tops {
            v = v.into_iter().flat_map(|p| less_rect(&p, *t)).collect();
        }
        v.retain(|p| area(p).abs() > 0.01);
        v
    }

    /// The kerb round the square: each side where it is off the roads, cut where a road comes on.
    pub(super) fn kerbs(&self) -> Vec<(Q, Q)> {
        let h = self.h;
        let sides = [((-h, -h), (-h, h)), ((-h, h), (h, h)), ((h, h), (h, -h)), ((h, -h), (-h, -h))];
        if self.whole {
            return sides.to_vec();
        }
        let mut out = vec![];
        for (a, b) in sides {
            let k = CELLS * 2;
            let pt = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let ds: Vec<f32> = (0..=k).map(|i| self.clear(pt(i as f32 / k as f32))).collect();
            let mut from: Option<f32> = (ds[0] >= 0.0).then_some(0.0);
            for i in 0..k {
                let (t0, t1) = (i as f32 / k as f32, (i + 1) as f32 / k as f32);
                if (ds[i] >= 0.0) == (ds[i + 1] >= 0.0) {
                    continue;
                }
                let (mut lo, mut hi) = (t0, t1);
                for _ in 0..8 {
                    let m = (lo + hi) * 0.5;
                    if (self.clear(pt(m)) >= 0.0) == (ds[i] >= 0.0) { lo = m } else { hi = m }
                }
                let t = (lo + hi) * 0.5;
                match from.take() {
                    Some(s) => out.push((pt(s), pt(t))),
                    None => from = Some(t),
                }
            }
            if let Some(s) = from {
                out.push((pt(s), b));
            }
        }
        out.retain(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1) > 0.05);
        out
    }

    /// The runs of a line a builder lays in frame `f`, from `a` to `b` (as fractions of it, in
    /// order), that stand `margin` or more off every road and its pavement: the whole line when
    /// the site is clear of the roads; none shorter than half a metre.
    pub(super) fn off_road_runs(&self, f: &F, a: Q, b: Q, margin: f32) -> Vec<(f32, f32)> {
        if self.whole {
            return vec![(0.0, 1.0)];
        }
        let len = (b.0 - a.0).hypot(b.1 - a.1);
        let k = ((len / 0.25).ceil() as usize).max(1);
        let ok: Vec<bool> = (0..=k)
            .map(|i| {
                let t = i as f32 / k as f32;
                let (x, z) = f.p(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                self.n.clearance([x, z], |_| true, |c| c.corridor()) >= margin
            })
            .collect();
        if ok.iter().all(|o| *o) {
            return vec![(0.0, 1.0)];
        }
        let mut out = vec![];
        let mut from: Option<usize> = None;
        for i in 0..=k {
            match (ok[i], from) {
                (true, None) => from = Some(i),
                (false, Some(s)) => {
                    out.push((s as f32 / k as f32, (i - 1) as f32 / k as f32));
                    from = None;
                }
                _ => {}
            }
        }
        if let Some(s) = from {
            out.push((s as f32 / k as f32, 1.0));
        }
        out.retain(|(t0, t1)| (t1 - t0) * len >= 0.5);
        out
    }

    /// A rectangle a builder lays in frame `f`, in the site's frame, if it is square to it.
    pub(super) fn local_rect(&self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32) -> Option<Rect> {
        let (ex, ez) = (self.f.p(1.0, 0.0), self.f.p(0.0, 1.0));
        let (ox, oz) = self.f.p(0.0, 0.0);
        let (ax, az) = (ex.0 - ox, ex.1 - oz);
        let (bx, bz) = (ez.0 - ox, ez.1 - oz);
        let loc = |x: f32, z: f32| {
            let (wx, wz) = f.p(x, z);
            let (dx, dz) = (wx - ox, wz - oz);
            (dx * ax + dz * az, dx * bx + dz * bz)
        };
        let q = [loc(x0, z0), loc(x1, z0), loc(x1, z1), loc(x0, z1)];
        let r = q.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, q| (b.0.min(q.0), b.1.min(q.1), b.2.max(q.0), b.3.max(q.1)));
        let square = q.iter().all(|p| ((p.0 - r.0).abs() < 0.02 || (p.0 - r.2).abs() < 0.02) && ((p.1 - r.1).abs() < 0.02 || (p.1 - r.3).abs() < 0.02));
        let h = self.h + 0.01;
        (square && r.2 - r.0 > 0.01 && r.3 - r.1 > 0.01 && r.0 >= -h && r.2 <= h && r.1 >= -h && r.3 <= h).then_some(r)
    }
}

impl Gen {
    /// A convex polygon of a surface in frame `f`, draped over the ground `y` above it like
    /// `top` (a fan from its first corner; the pieces are a couple of metres across).
    pub(super) fn poly_top(&mut self, f: &F, t: usize, p: &[Q], y: f32) {
        if p.len() < 3 {
            return;
        }
        let (tu, tv) = tile_m(t);
        let l = self.lift;
        // the same turn as `top`'s quads: clockwise in the frame's (x, z)
        let mut p = p.to_vec();
        if area(&p) > 0.0 {
            p.reverse();
        }
        let w: Vec<V3> = p.iter().map(|q| {
            let (x, z) = f.p(q.0, q.1);
            v3(x, ground_y(x, z) + y - l, z)
        }).collect();
        // (a frame turned over flips the turn on the map)
        let flip = {
            let (a, b, c) = (f.p(0.0, 0.0), f.p(1.0, 0.0), f.p(0.0, 1.0));
            (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0) < 0.0
        };
        let g = self.p.tex(t);
        for i in 1..w.len() - 1 {
            let (a, b, c) = if flip { (w[0], w[i + 1], w[i]) } else { (w[0], w[i], w[i + 1]) };
            let q = [a, b, c, c];
            g.quad(q, q.map(|v| (v.x / tu, v.z / tv)));
        }
    }

    /// Lays the paving and the kerb of the site whose builder has just run (`graph::build_site`).
    pub(super) fn pave_site(&mut self, sc: SiteClip) {
        for p in sc.paving() {
            match as_rect(&p) {
                Some(r) => self.top(&sc.f, T_PAVE, r.0, r.1, r.2, r.3, PAVE_Y),
                None => self.poly_top(&sc.f, T_PAVE, &p, PAVE_Y),
            }
        }
        for (a, b) in sc.kerbs() {
            self.gwall(&sc.f, T_CONCRETE, a, b, -0.4, PAVE_Y);
        }
    }
}
