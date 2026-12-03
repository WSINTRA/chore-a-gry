//! The field hedges: hedgerows as they are in the farmland of Teesside and North Yorkshire, not
//! boxes. A hedge stands along a field boundary (`graph::country`) or round a pasture
//! (`graph::areas`); what kind of hedge it is, how high, how wide, how it leans, which shrubs
//! grow in it where, where it is thin or gapped, whether it has a ditch, all follow from a key of
//! where the boundary is (`Line::key`) and from how far along it a point is, never from the order
//! things are built in, so a hedge is one hedge across the tiles it runs through and adding a
//! road elsewhere changes nothing here.
//!
//! The kinds (`Kind`): trimmed (the roadside hedges and some of the fields', flailed to an A, a
//! paler cut top), overgrown (taller and shaggier, brambles spilling out at the foot), laid (low
//! and tidy, the laid stems and stakes showing along the sides) and gappy (old, thin, its gaps
//! patched with post and wire). Along any of them the height goes from about 1.2 to 2.5 m, the
//! top billows and is never level, the sides bulge, the whole leans a little, the ends are
//! rounded; the shrubs change in patches (hawthorn mostly, blackthorn, hazel, holly, elder, dog
//! rose: `Species`).
//!
//! Each piece is drawn three times over on the hedges' atlas (`tex/hedge.rs`, `T_HEDGEROW`), in
//! the cell's planting (`Parts::veg`), as the trees are: near, a body of nine points round with
//! the leaf sprays standing out of it, the verge's cow parsley and nettles at its foot, a laid
//! hedge's stems; in the middle distance a body of five points with fewer, larger sprays; far
//! off a tent of three. Solid to everyone along its own footprint (`Gen::hedge_solid`), in short
//! oriented boxes as wide as the body is there; sheep keep `REACH` clear of every field
//! boundary's line besides their own clearance (`graph::graze_ok`).
use super::{Gen, ground_y};
use crate::math::{hash, v3, V3};
use crate::tex::hedge::*;
use crate::tex::T_HEDGEROW;
use crate::world::Obb;
use nalgebra::Vector3;

/// The furthest a hedge's body reaches either side of its line, metres (the widest overgrown
/// one's foot and bulge with its lean); its brambles may spill a little further.
pub(crate) const REACH: f32 = 1.55;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Kind {
    Trimmed,
    Overgrown,
    Laid,
    Gappy,
}

/// The shrubs a stretch of hedge is of: which body cell and which sprays.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Species {
    Hawthorn,
    Blackthorn,
    Hazel,
    Holly,
    Elder,
    Rose,
}

impl Species {
    fn body(self) -> (u8, u8) {
        match self {
            Species::Hawthorn | Species::Rose => BODY_THORN,
            Species::Blackthorn | Species::Holly => BODY_DARK,
            Species::Hazel | Species::Elder => BODY_HAZEL,
        }
    }
    /// The spray for a card, `r` a number 0..1 of the card's own.
    fn spray(self, r: f32) -> (u8, u8) {
        match self {
            Species::Hawthorn if r < 0.3 => HAWS,
            Species::Hawthorn => HAWTHORN,
            Species::Blackthorn => BLACKTHORN,
            Species::Hazel => HAZEL,
            Species::Holly if r < 0.3 => HAWTHORN,
            Species::Holly => HOLLY,
            Species::Elder if r < 0.4 => HAWTHORN,
            Species::Elder => ELDER,
            // a dog rose scrambles through hawthorn
            Species::Rose if r < 0.5 => HAWTHORN,
            Species::Rose => ROSE,
        }
    }
}

/// A hedge's line: from `o` along the unit `d` for `len` metres, its key (from where it is), its
/// kind and the side its ditch is on (+1 left of `d`, -1 right, 0 none).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Line {
    pub(crate) o: [f32; 2],
    pub(crate) d: [f32; 2],
    pub(crate) key: u32,
    pub(crate) kind: Kind,
    pub(crate) ditch: f32,
}

/// Smooth value noise along a line, 0..1: `wl` metres between its knots.
fn n1(key: u32, s: f32, wl: f32, salt: u32) -> f32 {
    let x = s / wl;
    let i = x.floor();
    let f = x - i;
    let f = f * f * (3.0 - 2.0 * f);
    let h = |k: f32| (hash(k as i32, key as i32, salt) & 0xffff) as f32 / 65535.0;
    h(i) + (h(i + 1.0) - h(i)) * f
}

/// A number 0..1 for the `i`th thing of its kind along a line.
fn r1(key: u32, i: i32, salt: u32) -> f32 {
    (hash(i, key as i32, salt) & 0xffff) as f32 / 65535.0
}

/// One cross-section: the height, the half-widths at the widest each side (left of `d` first),
/// how far the crest leans to the left, and how much hedge there is (1 full, 0 a gap).
#[derive(Clone, Copy, Debug)]
struct Sec {
    h: f32,
    wl: f32,
    wr: f32,
    lean: f32,
    f: f32,
}

/// A point of a cross-section: across (left of `d`), up, its normal (across, up), and how far
/// round from the left foot to the right one it is (0..2: the crest at 1).
#[derive(Clone, Copy, Debug)]
struct Pt {
    x: f32,
    y: f32,
    nx: f32,
    ny: f32,
    t: f32,
}

impl Line {
    /// The line of a field boundary from `p` to `q` (a key from where its ends are), its kind:
    /// trimmed along a road (`roadside`), otherwise by the key.
    pub(crate) fn new(p: [f32; 2], q: [f32; 2], roadside: bool) -> Line {
        let len = (q[0] - p[0]).hypot(q[1] - p[1]).max(1e-3);
        let d = [(q[0] - p[0]) / len, (q[1] - p[1]) / len];
        let key = hash((p[0] * 10.0).round() as i32 ^ ((q[1] * 10.0).round() as i32).rotate_left(16), (p[1] * 10.0).round() as i32 ^ ((q[0] * 10.0).round() as i32).rotate_left(16), 431);
        let r = (key >> 8) % 100;
        let kind = if roadside {
            if r < 82 { Kind::Trimmed } else { Kind::Laid }
        } else {
            match r {
                0..=29 => Kind::Trimmed,
                30..=64 => Kind::Overgrown,
                65..=76 => Kind::Laid,
                _ => Kind::Gappy,
            }
        };
        // a ditch along one side of one hedge in four, more of them by the roads
        let dr = (key >> 16) % 100;
        let ditch = if dr < if roadside { 35 } else { 22 } { if dr % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
        Line { o: p, d, key, kind, ditch }
    }

    /// The same line for a hedge round an open space (a pasture, the fair field): tidy, cut by
    /// whoever keeps it.
    pub(crate) fn tidy(p: [f32; 2], q: [f32; 2]) -> Line {
        Line { kind: Kind::Trimmed, ditch: 0.0, ..Line::new(p, q, true) }
    }

    /// A few metres of a hedge that follows a road (`graph::roadside`): the chord from `a` to
    /// `b`, which is `s` metres along the whole hedge that `key` names and `kind` says the kind
    /// of, so that the pieces of one hedge take up from each other (a point of this line is as
    /// far along it as it is along the hedge).
    pub(crate) fn chord(a: [f32; 2], b: [f32; 2], key: u32, kind: Kind, s: f32) -> Line {
        let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-3);
        let d = [(b[0] - a[0]) / len, (b[1] - a[1]) / len];
        Line { o: [a[0] - d[0] * s, a[1] - d[1] * s], d, key, kind, ditch: 0.0 }
    }

    fn at(&self, s: f32) -> [f32; 2] {
        [self.o[0] + self.d[0] * s, self.o[1] + self.d[1] * s]
    }
    fn left(&self) -> [f32; 2] {
        [-self.d[1], self.d[0]]
    }

    /// How much of the hedge stands here (1 all, 0 a gap): an old gappy hedge's holes, and
    /// thinner stretches in the others.
    fn presence(&self, s: f32) -> f32 {
        let k = self.key;
        let thin = n1(k, s, 9.0, 1) * 0.7 + n1(k, s, 3.5, 2) * 0.3;
        match self.kind {
            // holes where the noise is high, closing off over half a metre or so
            Kind::Gappy => 1.0 - crate::math::smooth01(((thin - 0.56) / 0.12).clamp(0.0, 1.0)),
            Kind::Overgrown => 1.0 - 0.35 * ((thin - 0.7) / 0.3).clamp(0.0, 1.0),
            Kind::Trimmed => 1.0 - 0.15 * ((thin - 0.7) / 0.3).clamp(0.0, 1.0),
            Kind::Laid => 1.0,
        }
    }

    /// The hedge from afar at `s` (`far::far_hedges`): its height and half-width at the foot, a
    /// little wider than the body (drawn only where the real tile is not, it must show from
    /// afar), whatever its holes.
    pub(crate) fn far_shape(&self, s: f32) -> (f32, f32) {
        let c = self.sec(s);
        (c.h * 0.95, c.wl.min(c.wr) * 1.2)
    }

    /// Whether the hedge is thick at `s` (a hedgerow tree may stand there).
    pub(crate) fn stands(&self, s: f32) -> bool {
        self.presence(s) > 0.6
    }

    /// The shrubs at `s`: in patches a few metres long, mostly hawthorn.
    fn species(&self, s: f32) -> Species {
        let patch = (s / 5.5 + 0.8 * n1(self.key, s, 7.0, 3)).floor() as i32;
        let r = r1(self.key, patch, 4);
        // some hedges are planted thick with one thing
        let blackthorn_hedge = (self.key >> 4) % 7 == 0;
        match r {
            _ if blackthorn_hedge && r < 0.7 => Species::Blackthorn,
            r if r < 0.46 => Species::Hawthorn,
            r if r < 0.62 => Species::Blackthorn,
            r if r < 0.74 => Species::Hazel,
            r if r < 0.82 => Species::Holly,
            r if r < 0.91 => Species::Elder,
            _ => Species::Rose,
        }
    }

    /// The cross-section at `s`.
    fn sec(&self, s: f32) -> Sec {
        let k = self.key;
        let n = |wl: f32, salt: u32| n1(k, s, wl, salt) * 2.0 - 1.0;
        // (height: base, slow swell, billow; half-width: base, swell; each side's bulge; lean)
        let (h0, hs, hb, w0, ws, bulge, lean) = match self.kind {
            Kind::Trimmed => (1.42, 0.14, 0.05, 0.78, 0.07, 0.04, 0.06),
            Kind::Overgrown => (2.08, 0.32, 0.2, 1.02, 0.13, 0.14, 0.24),
            Kind::Laid => (1.3, 0.07, 0.04, 0.62, 0.04, 0.03, 0.03),
            Kind::Gappy => (1.62, 0.3, 0.14, 0.8, 0.12, 0.1, 0.14),
        };
        let h = (h0 + hs * n(13.0, 10) + hb * n(2.6, 11) + hb * 0.5 * n(1.1, 12)).clamp(1.2, 2.5);
        let w = w0 + ws * n(11.0, 13);
        let (wl, wr) = (w + bulge * n(3.1, 14), w + bulge * n(3.3, 15));
        let lean = lean * (0.6 * n(23.0, 16) + 0.4 * n(5.0, 17));
        let f = self.presence(s);
        // ragged ends: an overgrown hedge sags and a gappy one thins over its last metre or two
        Sec { h, wl, wr, lean, f }
    }

    /// The points round a section, left foot to right foot: nine near, five in the middle
    /// distance, three far off.
    fn profile(&self, c: &Sec, lod: usize) -> Vec<Pt> {
        // (how far out at the widest, up as a part of the height) from the foot to below the crest
        let shape: [(f32, f32); 4] = match self.kind {
            // flailed: an A, widest at the foot, the shoulders cut back
            Kind::Trimmed => [(1.0, -0.12), (0.97, 0.28), (0.8, 0.62), (0.5, 0.92)],
            // grazed in under, bulging out above, a round full top
            Kind::Overgrown => [(0.78, -0.12), (1.0, 0.3), (1.03, 0.62), (0.74, 0.88)],
            Kind::Laid => [(0.95, -0.12), (0.93, 0.3), (0.86, 0.66), (0.62, 0.93)],
            Kind::Gappy => [(0.82, -0.12), (0.96, 0.3), (0.94, 0.62), (0.68, 0.88)],
        };
        let keep: &[usize] = match lod {
            0 => &[0, 1, 2, 3],
            1 => &[0, 2],
            _ => &[0],
        };
        let g = c.f.max(0.0).sqrt();
        let h = c.h * g;
        let mut v = Vec::with_capacity(9);
        let n = keep.len() as f32;
        for (i, &k) in keep.iter().enumerate() {
            let (a, y) = shape[k];
            let y = y * h;
            v.push(Pt { x: c.wl * g * a + c.lean * (y / c.h.max(0.1)), y, nx: 0.0, ny: 0.0, t: i as f32 / n });
        }
        v.push(Pt { x: c.lean * g, y: h, nx: 0.0, ny: 0.0, t: 1.0 });
        for (i, &k) in keep.iter().enumerate().rev() {
            let (a, y) = shape[k];
            let y = y * h;
            v.push(Pt { x: -c.wr * g * a + c.lean * (y / c.h.max(0.1)), y, nx: 0.0, ny: 0.0, t: 2.0 - i as f32 / n });
        }
        // soft normals: half the outline's own, half out from the middle of the body, a little up
        let m = v.len();
        for i in 0..m {
            let (a, b) = (v[i.saturating_sub(1)], v[(i + 1).min(m - 1)]);
            let (tx, ty) = (b.x - a.x, b.y - a.y);
            // the outline runs left foot to right foot over the top: out is to its left
            let (ox, oy) = (-ty, tx);
            let ol = ox.hypot(oy).max(1e-4);
            let (rx, ry) = (v[i].x - c.lean * 0.4, v[i].y - 0.35 * h);
            let rl = rx.hypot(ry).max(1e-4);
            let (nx, ny) = (0.5 * ox / ol + 0.5 * rx / rl, 0.5 * oy / ol + 0.5 * ry / rl + 0.2);
            let l = nx.hypot(ny).max(1e-4);
            v[i].nx = nx / l;
            v[i].ny = ny / l;
        }
        v
    }

    /// The widest the body is on its left and its right over `s0..s1` (for the collider).
    fn widths(&self, s0: f32, s1: f32) -> (f32, f32, f32) {
        let n = ((s1 - s0) / 0.5).ceil().max(1.0) as usize;
        let (mut l, mut r, mut h) = (0.0f32, 0.0f32, 0.0f32);
        for i in 0..=n {
            let c = self.sec(s0 + (s1 - s0) * i as f32 / n as f32);
            for p in self.profile(&c, 0) {
                l = l.max(p.x);
                r = r.max(-p.x);
            }
            h = h.max(c.h * c.f.max(0.0).sqrt());
        }
        (l, r, h)
    }
}

/// Lengths a body is cut into along the line near, in the middle distance and far off: each
/// divides the body cell's repeat, so no strip runs across the end of one.
const STEP: [f32; 3] = [BODY_M / 2.0, BODY_M, BODY_M * 2.0];

impl Gen {
    /// A hedge along `l` from `s0` to `s1` metres, rounded off at the ends that `ends` says are
    /// the ends of the hedge (a corner, a gateway, a lane), solid along its footprint.
    pub(super) fn hedgerow(&mut self, l: &Line, s0: f32, s1: f32, ends: (bool, bool)) {
        if s1 - s0 < 0.2 {
            return;
        }
        for lod in 0..3 {
            self.hedge_body(l, s0, s1, ends, lod);
        }
        self.hedge_cards(l, s0, s1, ends);
        if l.ditch != 0.0 {
            self.hedge_ditch(l, s0, s1);
        }
        if l.kind == Kind::Gappy {
            self.hedge_wire(l, s0, s1);
        }
        self.hedge_solid(l, s0, s1, ends);
    }

    /// `hedgerow` as it is drawn, with nothing made solid (whoever asks sees to that).
    pub(super) fn hedgerow_drawn(&mut self, l: &Line, s0: f32, s1: f32, ends: (bool, bool)) {
        if s1 - s0 < 0.2 {
            return;
        }
        for lod in 0..3 {
            self.hedge_body(l, s0, s1, ends, lod);
        }
        self.hedge_cards(l, s0, s1, ends);
    }

    /// The point `y` above the ground at `s` along `l`, `x` to its left.
    fn hp(&self, l: &Line, s: f32, x: f32, y: f32) -> V3 {
        let p = l.at(s);
        let lf = l.left();
        let (wx, wz) = (p[0] + lf[0] * x, p[1] + lf[1] * x);
        // (each side's foot on the ground under it, the crest over the line's)
        v3(wx, ground_y(wx, wz) + y - self.lift, wz)
    }

    fn hedge_body(&mut self, l: &Line, s0: f32, s1: f32, ends: (bool, bool), lod: usize) {
        let step = STEP[lod];
        // the stations: the ends and every multiple of the step between
        let mut st = vec![s0];
        let mut k = (s0 / step).floor() + 1.0;
        while k * step < s1 - 0.05 {
            if k * step > s0 + 0.05 {
                st.push(k * step);
            }
            k += 1.0;
        }
        st.push(s1);
        let secs: Vec<(f32, Sec)> = st.iter().map(|s| (*s, l.sec(*s))).collect();
        let lf = l.left();
        let (lx, lz) = (lf[0], lf[1]);
        let nrm = |p: &Pt| Vector3::new(lx * p.nx, p.ny, lz * p.nx);
        for w in secs.windows(2) {
            let ((sa, ca), (sb, cb)) = (w[0], w[1]);
            if ca.f <= 0.02 && cb.f <= 0.02 {
                continue;
            }
            let mid = (sa + sb) * 0.5;
            let sp = l.species(mid);
            let (pa, pb) = (l.profile(&ca, lod), l.profile(&cb, lod));
            let rep = (mid / BODY_M).floor();
            let (ua, ub) = (sa / BODY_M - rep, sb / BODY_M - rep);
            let mut quads = Vec::with_capacity(pa.len());
            for i in 0..pa.len() - 1 {
                // a trimmed hedge's flailed top, a cut look over the upper bands
                let top = pa[i].t.min(pa[i + 1].t) >= 0.5 && pa[i].t.max(pa[i + 1].t) <= 1.5;
                let cell = if l.kind == Kind::Trimmed && top { BODY_CUT } else { sp.body() };
                let (u0, v0, u1, v1) = cell_uv(cell);
                let uv = |u: f32, t: f32| {
                    let t = if t > 1.0 { 2.0 - t } else { t };
                    let u = if lod == 2 { 0.5 } else { u };
                    (u0 + (u1 - u0) * u, v1 - (v1 - v0) * t)
                };
                let (a0, a1, b0, b1) = (pa[i], pa[i + 1], pb[i], pb[i + 1]);
                let q = [self.hp(l, sa, a0.x, a0.y), self.hp(l, sb, b0.x, b0.y), self.hp(l, sb, b1.x, b1.y), self.hp(l, sa, a1.x, a1.y)];
                quads.push((q, [uv(ua, a0.t), uv(ub, b0.t), uv(ub, b1.t), uv(ua, a1.t)], [nrm(&a0), nrm(&b0), nrm(&b1), nrm(&a1)]));
            }
            let g = self.p.veg(lod, T_HEDGEROW);
            for (q, uv, n) in quads {
                g.quad_n(q, uv, n);
            }
        }
        // rounded ends: the section drawn in and down to a point beyond the end
        for (end, s, dir) in [(ends.0, s0, -1.0f32), (ends.1, s1, 1.0)] {
            if !end {
                continue;
            }
            let c = l.sec(s);
            if c.f <= 0.05 {
                continue;
            }
            let p = l.profile(&c, lod);
            let w = c.wl.max(c.wr) * c.f.sqrt();
            let rings: Vec<(f32, f32, f32)> = match lod {
                0 => vec![(0.0, 1.0, 1.0), (0.42 * w, 0.72, 0.86), (0.7 * w, 0.38, 0.62)],
                1 => vec![(0.0, 1.0, 1.0), (0.5 * w, 0.6, 0.78)],
                _ => vec![(0.0, 1.0, 1.0)],
            };
            let apex = (0.9 * w * dir, 0.4 * c.h * c.f.sqrt());
            let cell = l.species(s).body();
            let (u0, v0, u1, v1) = cell_uv(cell);
            let uv = |k: usize, t: f32| {
                let t = if t > 1.0 { 2.0 - t } else { t };
                (u0 + (u1 - u0) * (0.3 + 0.2 * k as f32), v1 - (v1 - v0) * t)
            };
            let ring = |r: &(f32, f32, f32)| -> Vec<(V3, Vector3<f32>, f32)> {
                p.iter()
                    .map(|q| {
                        let along = r.0 * dir;
                        let n = Vector3::new(lx * q.nx * r.1 + l.d[0] * dir * (1.0 - r.1), q.ny, lz * q.nx * r.1 + l.d[1] * dir * (1.0 - r.1)).normalize();
                        let x = q.x * r.1;
                        let y = (q.y + 0.12) * r.2 - 0.12;
                        (self.hp(l, s + along, x, y), n, q.t)
                    })
                    .collect()
            };
            let rs: Vec<Vec<(V3, Vector3<f32>, f32)>> = rings.iter().map(ring).collect();
            let tip = self.hp(l, s + apex.0, 0.0, apex.1);
            let tipn = Vector3::new(l.d[0] * dir, 0.5, l.d[1] * dir).normalize();
            let g = self.p.veg(lod, T_HEDGEROW);
            for k in 0..rs.len() {
                let (a, b) = (&rs[k], rs.get(k + 1));
                for i in 0..a.len() - 1 {
                    // wound to face out of the end whichever end it is
                    let (p0, p1) = (a[i], a[i + 1]);
                    match b {
                        Some(b) => {
                            let (q0, q1) = (b[i], b[i + 1]);
                            let (pts, uvs, ns) = ([p0.0, q0.0, q1.0, p1.0], [uv(k, p0.2), uv(k + 1, q0.2), uv(k + 1, q1.2), uv(k, p1.2)], [p0.1, q0.1, q1.1, p1.1]);
                            if dir > 0.0 {
                                g.quad_n(pts, uvs, ns);
                            } else {
                                g.quad_n([pts[3], pts[2], pts[1], pts[0]], [uvs[3], uvs[2], uvs[1], uvs[0]], [ns[3], ns[2], ns[1], ns[0]]);
                            }
                        }
                        None => {
                            let (pts, uvs, ns) = ([p0.0, tip, tip, p1.0], [uv(k, p0.2), uv(k + 1, 1.0), uv(k + 1, 1.0), uv(k, p1.2)], [p0.1, tipn, tipn, p1.1]);
                            if dir > 0.0 {
                                g.quad_n(pts, uvs, ns);
                            } else {
                                g.quad_n([pts[3], pts[2], pts[1], pts[0]], [uvs[3], uvs[2], uvs[1], uvs[0]], [ns[3], ns[2], ns[1], ns[0]]);
                            }
                        }
                    }
                }
            }
        }
    }

    /// The leaf sprays standing out of the body (near, and fewer and larger in the middle
    /// distance), the brambles, a laid hedge's stems, and the verge's plants at the foot.
    fn hedge_cards(&mut self, l: &Line, s0: f32, s1: f32, ends: (bool, bool)) {
        let lf = l.left();
        let (side3, along3) = (v3(lf[0], 0.0, lf[1]), v3(l.d[0], 0.0, l.d[1]));
        let up = v3(0.0, 1.0, 0.0);
        let k = l.key;
        let base = match l.kind {
            Kind::Trimmed => 0.46,
            Kind::Overgrown => 0.72,
            Kind::Laid => 0.42,
            Kind::Gappy => 0.6,
        };
        // the cards are numbered along the whole line, so a piece draws its own share of them
        let card_range = |gap: f32| ((s0 / gap).floor() as i32, (s1 / gap).ceil() as i32);
        // on the sides: one-sided, facing out of the body, their feet in it
        let gap = if l.kind == Kind::Overgrown { 0.36 } else { 0.42 };
        let (i0, i1) = card_range(gap);
        for i in i0..i1 {
            for (sgn, salt) in [(1.0f32, 100u32), (-1.0, 200)] {
                let s = (i as f32 + r1(k, i, salt)) * gap;
                if s < s0 || s >= s1 {
                    continue;
                }
                let c = l.sec(s);
                if c.f < 0.25 || r1(k, i, salt + 1) > 0.25 + 0.75 * c.f {
                    continue;
                }
                let prof = l.profile(&c, 0);
                // up the side, mostly in the upper part where the leaves are
                let t = 0.18 + 0.78 * r1(k, i, salt + 2).powf(0.7);
                let t = if sgn > 0.0 { t } else { 2.0 - t };
                let Some((x, y, nx, ny)) = on_profile(&prof, t) else { continue };
                let out = (side3 * nx + up * ny).normalize();
                let sz = base * (0.8 + 0.5 * r1(k, i, salt + 3)) * c.f.sqrt();
                let foot = self.hp(l, s, x, y);
                let tilt = 0.55 + 0.5 * r1(k, i, salt + 4);
                let rise = (up * (1.0 - tilt) + out * tilt + along3 * (r1(k, i, salt + 5) - 0.5) * 0.6).normalize();
                // (mirrored or not, as it falls)
                let flip = if r1(k, i, salt + 6) > 0.5 { 1.0 } else { -1.0 };
                let right = along3 * flip * sz * (0.9 + 0.3 * r1(k, i, salt + 7));
                let cell = l.species(s).spray(r1(k, i, salt + 8));
                let n = (out * 0.7 + up * 0.45).normalize();
                let cen = foot + rise * sz * 0.3 - out * 0.12;
                card1(self.p.veg(0, T_HEDGEROW), cen, right, rise * sz, n, cell);
                // the middle distance keeps one in three, larger
                if i % 3 == 0 {
                    card1(self.p.veg(1, T_HEDGEROW), cen + rise * sz * 0.2, right * 1.5, rise * sz * 1.4, n, cell);
                }
            }
        }
        // along the crest: upright, two-sided, every which way, so the top is never level
        let gap = if l.kind == Kind::Trimmed || l.kind == Kind::Laid { 0.42 } else { 0.32 };
        let (i0, i1) = card_range(gap);
        for i in i0..i1 {
            let s = (i as f32 + r1(k, i, 300)) * gap;
            if s < s0 || s >= s1 {
                continue;
            }
            let c = l.sec(s);
            if c.f < 0.3 {
                continue;
            }
            let g = c.f.sqrt();
            let across = (r1(k, i, 301) - 0.5) * 0.9 * c.wl.min(c.wr) * g;
            let sz = base * (0.85 + 0.55 * r1(k, i, 302)) * g * if l.kind == Kind::Trimmed { 0.85 } else { 1.0 };
            let top = self.hp(l, s, c.lean * g + across, c.h * g - 0.35 * sz - 0.1 * across.abs());
            let yaw = r1(k, i, 303) * std::f32::consts::PI;
            let face = side3 * yaw.cos() + along3 * yaw.sin();
            let right = face.cross(&up).normalize() * sz;
            let lean = (up + along3 * (r1(k, i, 304) - 0.5) * 1.2 + side3 * (r1(k, i, 305) - 0.5) * 1.4 + side3 * c.lean).normalize();
            let cell = l.species(s).spray(r1(k, i, 306));
            let n = (up * 0.85 + side3 * (across.signum() * 0.35)).normalize();
            card2(self.p.veg(0, T_HEDGEROW), top + lean * sz * 0.6, right, lean * sz * 0.75, n, cell);
            if i % 3 == 0 {
                card2(self.p.veg(1, T_HEDGEROW), top + lean * sz * 0.7, right * 1.6, lean * sz * 1.1, n, cell);
            }
        }
        // round the rounded ends: a few sprays, so the end is ragged
        for (end, s, dir) in [(ends.0, s0, -1.0f32), (ends.1, s1, 1.0)] {
            let c = l.sec(s);
            if !end || c.f < 0.3 {
                continue;
            }
            let w = c.wl.max(c.wr) * c.f.sqrt();
            let ki = (s * 10.0) as i32;
            for j in 0..4 {
                let a = (j as f32 - 1.5) * 0.7 + (r1(k, ki + j, 310) - 0.5) * 0.4;
                let out = (along3 * dir * a.cos() + side3 * a.sin() + up * 0.3).normalize();
                let foot = self.hp(l, s, 0.0, c.h * c.f.sqrt() * (0.3 + 0.4 * r1(k, ki + j, 311))) + along3 * dir * w * 0.55 + side3 * a.sin() * w * 0.5;
                let sz = base * (0.9 + 0.4 * r1(k, ki + j, 312));
                let rise = (out + up * 0.5).normalize();
                let right = out.cross(&up).normalize() * sz;
                card1(self.p.veg(0, T_HEDGEROW), foot + rise * sz * 0.5, right, rise * sz, (out + up * 0.4).normalize(), l.species(s).spray(r1(k, ki + j, 313)));
            }
        }
        // brambles spilling out at the foot of an overgrown or a gappy hedge, in patches
        if matches!(l.kind, Kind::Overgrown | Kind::Gappy) {
            let gap = 1.1;
            let (i0, i1) = card_range(gap);
            for i in i0..i1 {
                for (sgn, salt) in [(1.0f32, 400u32), (-1.0, 500)] {
                    let s = (i as f32 + r1(k, i, salt)) * gap;
                    if s < s0 || s >= s1 || n1(k, s, 6.0, salt + 1) < 0.5 {
                        continue;
                    }
                    let c = l.sec(s);
                    if c.f < 0.2 {
                        continue;
                    }
                    let foot = if sgn > 0.0 { c.wl } else { c.wr } * c.f.sqrt();
                    let out = side3 * sgn;
                    let sz = 0.55 + 0.3 * r1(k, i, salt + 2);
                    let rise = (out * 0.8 + up * 0.55).normalize();
                    let right = along3 * sgn * sz * 1.1;
                    let c0 = self.hp(l, s, sgn * (foot * 0.8), 0.25) + rise * sz * 0.8;
                    card1(self.p.veg(0, T_HEDGEROW), c0, right, rise * sz, (out * 0.6 + up * 0.6).normalize(), BRAMBLE);
                }
            }
        }
        // a laid hedge's stems and stakes along both sides, low down, side by side
        if l.kind == Kind::Laid {
            let gap = 0.9;
            let (i0, i1) = card_range(gap);
            for i in i0..i1 {
                let s = (i as f32 + 0.5) * gap;
                if s < s0 || s >= s1 {
                    continue;
                }
                let c = l.sec(s);
                for sgn in [1.0f32, -1.0] {
                    let w = if sgn > 0.0 { c.wl } else { c.wr } * 0.9;
                    let out = side3 * sgn;
                    let cen = self.hp(l, s, sgn * w, 0.36);
                    card1(self.p.veg(0, T_HEDGEROW), cen, along3 * sgn * 0.52, up * 0.4, (out * 0.8 + up * 0.3).normalize(), STEMS);
                }
            }
        }
        // the verge: long grass with cow parsley or nettles along the foot, in patches, near only
        let gap = 0.75;
        let (i0, i1) = card_range(gap);
        for i in i0..i1 {
            for (sgn, salt) in [(1.0f32, 600u32), (-1.0, 700)] {
                let s = (i as f32 + r1(k, i, salt)) * gap;
                if s < s0 || s >= s1 || n1(k, s, 8.0, salt + 1) < 0.5 || r1(k, i, salt + 9) < 0.3 {
                    continue;
                }
                let c = l.sec(s);
                let foot = if sgn > 0.0 { c.wl } else { c.wr } * c.f.max(0.4).sqrt();
                let out = side3 * sgn;
                let hh = 0.24 + 0.32 * r1(k, i, salt + 2) * r1(k, i, salt + 8);
                let x = sgn * (foot * 0.8 + 0.15 + 0.55 * r1(k, i, salt + 3));
                let cen = self.hp(l, s, x, hh - 0.04);
                let cell = if n1(k, s, 11.0, salt + 4) < 0.55 { VERGE } else { NETTLES };
                let yaw = (r1(k, i, salt + 5) - 0.5) * 1.2;
                let right = (along3 * yaw.cos() + out * yaw.sin()) * sgn * (0.4 + 0.15 * r1(k, i, salt + 6));
                card1(self.p.veg(0, T_HEDGEROW), cen, right, up * hh, (out * 0.5 + up * 0.7).normalize(), cell);
            }
        }
    }

    /// A ditch along one side: dark wet bottom between muddy edges, following the ground a
    /// little above it, near and in the middle distance.
    fn hedge_ditch(&mut self, l: &Line, s0: f32, s1: f32) {
        let n = ((s1 - s0) / 1.6).ceil().max(1.0) as usize;
        let sgn = l.ditch;
        let off = 1.25 + 0.35 * r1(l.key, 0, 800);
        for lod in 0..2 {
            for i in 0..n {
                let (a, b) = (s0 + (s1 - s0) * i as f32 / n as f32, s0 + (s1 - s0) * (i + 1) as f32 / n as f32);
                for (x0, x1, sw, dy) in [(off - 0.55, off - 0.25, SW_MUD, 0.05), (off - 0.25, off + 0.25, SW_DITCH, 0.04), (off + 0.25, off + 0.5, SW_MUD, 0.05)] {
                    let p = |s: f32, x: f32| {
                        let w = l.at(s);
                        let lf = l.left();
                        let (wx, wz) = (w[0] + lf[0] * x * sgn, w[1] + lf[1] * x * sgn);
                        v3(wx, ground_y(wx, wz) + dy - self.lift, wz)
                    };
                    let q = [p(a, x0), p(b, x0), p(b, x1), p(a, x1)];
                    let q = if sgn > 0.0 { [q[3], q[2], q[1], q[0]] } else { q };
                    let g = self.p.veg(lod, T_HEDGEROW);
                    let keep = g.uv_fix;
                    g.uv_fix = Some(swatch_uv(sw));
                    g.quad_n(q, [(0.0, 0.0); 4], [Vector3::y(); 4]);
                    g.uv_fix = keep;
                }
            }
        }
    }

    /// Post and wire across a gappy hedge's holes: a post every two and a half metres where the
    /// hedge is thin, three strands between, near (the posts in the middle distance too).
    fn hedge_wire(&mut self, l: &Line, s0: f32, s1: f32) {
        const GAP: f32 = 2.5;
        let thin = |s: f32| l.presence(s) < 0.6;
        let (i0, i1) = ((s0 / GAP).floor() as i32, (s1 / GAP).ceil() as i32);
        let mut prev: Option<f32> = None;
        for i in i0..=i1 {
            let s = i as f32 * GAP;
            if s < s0 || s > s1 || !(thin(s) || thin(s - GAP * 0.5) || thin(s + GAP * 0.5)) {
                prev = None;
                continue;
            }
            let y = 1.15;
            let foot = self.hp(l, s, 0.0, -0.1);
            for lod in 0..2 {
                let g = self.p.veg(lod, T_HEDGEROW);
                let keep = g.uv_fix;
                g.uv_fix = Some(swatch_uv(SW_POST));
                g.prism(&nalgebra::Matrix4::new_translation(&foot), 0.055, 0.05, y + 0.1, 4, true);
                g.uv_fix = keep;
            }
            if let Some(ps) = prev {
                let g = self.p.veg(0, T_HEDGEROW);
                let keep = g.uv_fix;
                g.uv_fix = Some(swatch_uv(SW_WIRE));
                for hy in [0.35f32, 0.7, 1.05] {
                    let (a, b) = (l.at(ps), l.at(s));
                    let ya = ground_y(a[0], a[1]) + hy - self.lift;
                    let yb = ground_y(b[0], b[1]) + hy - self.lift;
                    let e = 0.008;
                    let q = [v3(a[0], ya - e, a[1]), v3(b[0], yb - e, b[1]), v3(b[0], yb + e, b[1]), v3(a[0], ya + e, a[1])];
                    g.quad_n(q, [(0.0, 0.0); 4], [Vector3::y(); 4]);
                    g.quad_n([q[3], q[2], q[1], q[0]], [(0.0, 0.0); 4], [Vector3::y(); 4]);
                }
                g.uv_fix = keep;
            }
            prev = Some(s);
        }
    }

    /// Solid along the footprint: boxes a few metres long, each as wide each side as the body is
    /// along it and as high, rounded ends included.
    fn hedge_solid(&mut self, l: &Line, s0: f32, s1: f32, ends: (bool, bool)) {
        let (a, b) = (s0 - if ends.0 { 0.6 } else { 0.0 }, s1 + if ends.1 { 0.6 } else { 0.0 });
        let n = ((b - a) / 2.7).ceil().max(1.0) as usize;
        let lf = l.left();
        for i in 0..n {
            let (sa, sb) = (a + (b - a) * i as f32 / n as f32, a + (b - a) * (i + 1) as f32 / n as f32);
            let (wl, wr, h) = l.widths(sa.max(s0), sb.min(s1));
            // a gappy hedge's holes are fenced: still solid, as high as the wire
            let h = h.max(1.15);
            let (wl, wr) = (wl.max(0.1), wr.max(0.1));
            let off = (wl - wr) * 0.5;
            let m = l.at((sa + sb) * 0.5);
            let (cx, cz) = (m[0] + lf[0] * off, m[1] + lf[1] * off);
            self.c.obbs.push(Obb { cx, cz, ax: l.d[0], az: l.d[1], hx: (sb - sa) * 0.5, hz: (wl + wr) * 0.5, h: ground_y(m[0], m[1]) + h, los: h > 1.5 });
        }
    }

    /// A field gate in the gateway from `g0` to `g1` along `l`: a post at each side and the gate
    /// hung on one, standing open into one of the fields (so the way through is clear), five-bar
    /// galvanised steel or weathered timber, with a worn muddy patch in the opening.
    pub(super) fn field_gate(&mut self, l: &Line, g0: f32, g1: f32) {
        let k = hash((g0 * 10.0) as i32, l.key as i32, 820);
        let steel = k % 3 != 0;
        let hinge_at_start = (k >> 4) % 2 == 0;
        let side = if (k >> 5) % 2 == 0 { 1.0f32 } else { -1.0 };
        // open a little past square, as far as it was pushed
        let open = 1.62 + 0.3 * ((k >> 8) % 100) as f32 / 100.0;
        let lf = l.left();
        let (along3, side3) = (v3(l.d[0], 0.0, l.d[1]), v3(lf[0], 0.0, lf[1]));
        let up = Vector3::y();
        let posts = [g0 + 0.1, g1 - 0.1];
        for lod in 0..2 {
            // the posts: square timber, a little taller than the gate
            for s in posts {
                let foot = self.hp(l, s, 0.0, -0.15);
                let g = self.p.veg(lod, T_HEDGEROW);
                let keep = g.uv_fix;
                g.uv_fix = Some(swatch_uv(SW_POST));
                g.prism(&nalgebra::Matrix4::new_translation(&foot), 0.12, 0.11, 1.55, 4, true);
                g.uv_fix = keep;
            }
        }
        let (hs, shut) = if hinge_at_start { (posts[0], along3) } else { (posts[1], -along3) };
        let w = posts[1] - posts[0] - 0.2;
        let dir = shut * open.cos() + side3 * side * open.sin();
        let hinge = self.hp(l, hs, 0.0, 0.0) + shut * 0.12;
        let sw = if steel { SW_GALV } else { SW_TIMBER };
        let (bar, stile) = if steel { (0.045, 0.05) } else { (0.08, 0.1) };
        let bx = |g: &mut crate::meshgen::Geo, a: V3, b: V3, t: f32| {
            // a bar from a to b, t thick
            let along = b - a;
            let len = along.norm();
            if len < 1e-3 {
                return;
            }
            let x = along / len;
            let z = x.cross(&up).try_normalize(1e-6).unwrap_or(side3);
            let y = z.cross(&x);
            let m = nalgebra::Matrix4::new(x.x, y.x, z.x, (a.x + b.x) * 0.5, x.y, y.y, z.y, (a.y + b.y) * 0.5, x.z, y.z, z.z, (a.z + b.z) * 0.5, 0.0, 0.0, 0.0, 1.0);
            g.cuboid_m(&m, v3(len, t, t * 0.7), (1.0, 1.0, 1.0));
        };
        for lod in 0..2 {
            let g = self.p.veg(lod, T_HEDGEROW);
            let keep = g.uv_fix;
            g.uv_fix = Some(swatch_uv(sw));
            let p = |x: f32, y: f32| hinge + dir * x + up * y;
            // stiles at each end, five bars, and the brace from the foot of the hinge to the top
            bx(g, p(0.0, 0.1), p(0.0, 1.15), stile);
            bx(g, p(w, 0.1), p(w, 1.15), stile);
            let bars: &[f32] = if lod == 0 { &[0.15, 0.4, 0.62, 0.84, 1.1] } else { &[0.15, 0.62, 1.1] };
            for y in bars {
                bx(g, p(0.0, *y), p(w, *y), bar);
            }
            if lod == 0 {
                bx(g, p(0.05, 0.15), p(w * 0.55, 1.1), bar);
            }
            g.uv_fix = keep;
        }
        // the posts and the open gate are solid; the gateway between is not
        for s in posts {
            let m = l.at(s);
            self.c.obbs.push(Obb { cx: m[0], cz: m[1], ax: l.d[0], az: l.d[1], hx: 0.12, hz: 0.12, h: ground_y(m[0], m[1]) + 1.4, los: false });
        }
        let mid = hinge + dir * (w * 0.5);
        let dl = dir.xz().norm().max(1e-4);
        self.c.obbs.push(Obb { cx: mid.x, cz: mid.z, ax: dir.x / dl, az: dir.z / dl, hx: w * 0.5, hz: 0.06, h: ground_y(mid.x, mid.z) + 1.2, los: false });
        // the mud of the gateway, worn by hooves and tyres, near only
        let g = self.p.veg(0, T_HEDGEROW);
        let keep = g.uv_fix;
        g.uv_fix = Some(swatch_uv(SW_MUD));
        let n = 4;
        for i in 0..n {
            let (a, b) = (g0 + (g1 - g0) * i as f32 / n as f32, g0 + (g1 - g0) * (i + 1) as f32 / n as f32);
            let wid = |s: f32| 1.4 + 0.5 * ((s - g0) / (g1 - g0) * std::f32::consts::PI).sin();
            let p = |s: f32, x: f32| {
                let w = l.at(s);
                let (wx, wz) = (w[0] + lf[0] * x, w[1] + lf[1] * x);
                v3(wx, ground_y(wx, wz) + 0.035 - self.lift, wz)
            };
            g.quad_n([p(a, -wid(a)), p(a, wid(a)), p(b, wid(b)), p(b, -wid(b))], [(0.0, 0.0); 4], [Vector3::y(); 4]);
        }
        g.uv_fix = keep;
    }
}

/// The point at `t` round a profile (0 the left foot, 1 the crest, 2 the right foot): across,
/// up and its normal.
fn on_profile(p: &[Pt], t: f32) -> Option<(f32, f32, f32, f32)> {
    let i = p.windows(2).position(|w| t >= w[0].t && t <= w[1].t)?;
    let (a, b) = (p[i], p[i + 1]);
    let f = ((t - a.t) / (b.t - a.t).max(1e-4)).clamp(0.0, 1.0);
    let (nx, ny) = (a.nx + (b.nx - a.nx) * f, a.ny + (b.ny - a.ny) * f);
    let l = nx.hypot(ny).max(1e-4);
    Some((a.x + (b.x - a.x) * f, a.y + (b.y - a.y) * f, nx / l, ny / l))
}

/// A one-sided card about `c`, `right` and `up` its half-sizes, facing along `right x up`,
/// showing atlas cell `cell` with its foot at the bottom.
fn card1(g: &mut crate::meshgen::Geo, c: V3, right: V3, up: V3, n: V3, cell: (u8, u8)) {
    let (u0, v0, u1, v1) = cell_uv(cell);
    let p = [c - right - up, c + right - up, c + right + up, c - right + up];
    let uv = [(u0, v1), (u1, v1), (u1, v0), (u0, v0)];
    // facing the way the normal says
    if (p[1] - p[0]).cross(&(p[3] - p[0])).dot(&n) >= 0.0 {
        g.quad_n(p, uv, [n; 4]);
    } else {
        g.quad_n([p[1], p[0], p[3], p[2]], [uv[1], uv[0], uv[3], uv[2]], [n; 4]);
    }
}

/// The same seen from both sides, with one soft normal so both faces take the light alike.
fn card2(g: &mut crate::meshgen::Geo, c: V3, right: V3, up: V3, n: V3, cell: (u8, u8)) {
    let (u0, v0, u1, v1) = cell_uv(cell);
    let p = [c - right - up, c + right - up, c + right + up, c - right + up];
    let uv = [(u0, v1), (u1, v1), (u1, v0), (u0, v0)];
    g.quad_n(p, uv, [n; 4]);
    g.quad_n([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]], [n; 4]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hedges_vary_along_and_between_and_keep_inside_their_reach() {
        let mut kinds = std::collections::HashSet::new();
        let mut species = std::collections::HashSet::new();
        let (mut lo, mut hi) = (f32::MAX, 0.0f32);
        for i in 0..400 {
            let p = [i as f32 * 37.3 - 3000.0, (i * 7 % 50) as f32 * 41.0 - 900.0];
            let q = [p[0] + 60.0 + (i % 9) as f32 * 7.0, p[1] + 30.0 - (i % 5) as f32 * 13.0];
            let l = Line::new(p, q, i % 6 == 0);
            kinds.insert(format!("{:?}", l.kind));
            let mut s = 0.0;
            while s < (q[0] - p[0]).hypot(q[1] - p[1]) {
                let c = l.sec(s);
                species.insert(format!("{:?}", l.species(s)));
                assert!((1.2..=2.5).contains(&c.h), "height {} at {s} on {:?}", c.h, l.kind);
                lo = lo.min(c.h);
                hi = hi.max(c.h);
                for p in l.profile(&c, 0) {
                    assert!(p.x.abs() <= REACH, "{:?} reaches {} m from its line", l.kind, p.x);
                }
                s += 0.5;
            }
        }
        assert_eq!(kinds.len(), 4, "{kinds:?}");
        assert_eq!(species.len(), 6, "{species:?}");
        assert!(lo < 1.3 && hi > 2.3, "heights only {lo} to {hi}");
        // the same line from the same ends is the same hedge
        let (a, b) = (Line::new([10.0, 20.0], [80.0, 33.0], false), Line::new([10.0, 20.0], [80.0, 33.0], false));
        assert_eq!((a.key, a.kind), (b.key, b.kind));
    }

    #[test]
    fn a_hedges_top_is_never_level() {
        let l = Line { kind: Kind::Trimmed, ..Line::new([0.0, 0.0], [100.0, 0.0], true) };
        let hs: Vec<f32> = (0..200).map(|i| l.sec(i as f32 * 0.5).h).collect();
        let spread = hs.iter().fold(0.0f32, |m, h| m.max(*h)) - hs.iter().fold(9.0f32, |m, h| m.min(*h));
        assert!(spread > 0.12, "a trimmed hedge's top only varies by {spread} m");
        assert!(hs.windows(2).all(|w| (w[0] - w[1]).abs() < 0.15), "steps in the top");
    }
}
