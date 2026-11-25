//! An authored hill on the lie of the land (`hill "<name>" x,z <profile>` in `network.txt`): a
//! shape read from a table of heights along rays from its summit (`core/map/<profile>.txt`), with
//! a collapsed face (a crag over a fan of scree) in one sector, blended onto the land by a smooth
//! maximum so the land's own fields and lanes run up to its foot. `ground::base` puts it on the
//! land with the `rise` shapes, so roads, paths, sites and everything else are built on it.
//!
//! The Quarry on the west fields is the one there is: Roseberry Topping at 0.55 scale, turned +70
//! degrees (`docs/ROSEBERRY.md`, `harness/tasks/roseberry.md`). Its rock meshes (the near-vertical
//! band of the crag, which the 4 m ground lattice cannot make) are `crag_blocks`, built by
//! `town::quarry`; what grows where is `cover`.
use super::*;

/// The collapsed face: the sector it is in and its section.
#[derive(Clone, Debug)]
pub struct Crag {
    /// From and to bearing (degrees clockwise from north), clockwise.
    pub b0: f32,
    pub b1: f32,
    /// Metres from the summit: the top of the crag, its foot, the foot of the scree.
    pub r_top: f32,
    pub r_foot: f32,
    pub r_scree: f32,
    /// Their heights.
    pub h_top: f32,
    pub h_foot: f32,
    pub h_scree: f32,
}

/// What covers a point of the hill (`Hill::cover`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cover {
    /// Below the intake wall: the land's own fields.
    Field,
    /// Newton Wood: broadleaf on the lower north and west slopes.
    Wood,
    /// The open hill: bracken, high and green in August.
    Bracken,
    /// The top: heather and grass in patches.
    Heather,
    /// Bare trampled sandstone and peat at the summit.
    Bare,
    /// The crag and the scree under it.
    Rock,
}

#[derive(Clone, Debug)]
pub struct Hill {
    pub name: String,
    /// The summit.
    pub c: P,
    dist: Vec<f32>,
    /// (bearing, heights at `dist`), every `step` degrees clockwise from the first.
    rays: Vec<(f32, Vec<f32>)>,
    step: f32,
    pub crag: Crag,
    /// Beyond `free` metres the hill sinks at `fall` in one; nothing beyond `reach`.
    free: f32,
    fall: f32,
    pub reach: f32,
    /// Fields below this height, the top above `top`.
    pub intake: f32,
    pub top: f32,
    /// Newton Wood: bearings from and to, nearest and furthest out, lowest and highest.
    pub wood: [f32; 6],
}

/// How far the land and the hill are eased into each other where they meet (metres).
const BLEND: f32 = 6.0;

/// The profiles there are (compiled in).
fn profile_text(name: &str) -> Option<&'static str> {
    match name {
        "quarry" => Some(include_str!("../../map/quarry.txt")),
        _ => None,
    }
}

/// Degrees clockwise from `a` to `b`, 0..360.
fn cw(a: f32, b: f32) -> f32 {
    (b - a).rem_euclid(360.0)
}

/// Monotone cubic (Fritsch-Carlson) through `(xs, ys)` at `x`, flat beyond the ends.
fn monotone(xs: &[f32], ys: &[f32], x: f32) -> f32 {
    let n = xs.len();
    if x <= xs[0] {
        return ys[0];
    }
    if x >= xs[n - 1] {
        return ys[n - 1];
    }
    let k = (0..n - 1).find(|k| x < xs[k + 1]).unwrap();
    let sl = |i: usize| (ys[i + 1] - ys[i]) / (xs[i + 1] - xs[i]);
    let tan = |i: usize| -> f32 {
        if i == 0 {
            return sl(0);
        }
        if i == n - 1 {
            return sl(n - 2);
        }
        let (a, b) = (sl(i - 1), sl(i));
        if a * b <= 0.0 {
            0.0
        } else {
            // the harmonic mean keeps it from overshooting
            2.0 * a * b / (a + b)
        }
    };
    let h = xs[k + 1] - xs[k];
    let t = (x - xs[k]) / h;
    let (t2, t3) = (t * t, t * t * t);
    ys[k] * (2.0 * t3 - 3.0 * t2 + 1.0) + tan(k) * h * (t3 - 2.0 * t2 + t) + ys[k + 1] * (-2.0 * t3 + 3.0 * t2) + tan(k + 1) * h * (t3 - t2)
}

impl Hill {
    /// Reads `hill "<name>" x,z <profile>`'s profile.
    pub(crate) fn new(name: &str, c: P, profile: &str) -> Result<Hill, String> {
        let text = profile_text(profile).ok_or_else(|| format!("no hill profile called '{profile}' (core/map/<name>.txt, listed in roads::hill)"))?;
        let mut h = Hill {
            name: name.to_string(),
            c,
            dist: vec![],
            rays: vec![],
            step: 45.0,
            crag: Crag { b0: 0.0, b1: 0.0, r_top: 0.0, r_foot: 0.0, r_scree: 0.0, h_top: 0.0, h_foot: 0.0, h_scree: 0.0 },
            free: 400.0,
            fall: 0.45,
            reach: 760.0,
            intake: 60.0,
            top: 120.0,
            wood: [0.0; 6],
        };
        for (n, raw) in text.lines().enumerate() {
            let l = raw.split('#').next().unwrap().trim();
            if l.is_empty() {
                continue;
            }
            let err = |what: &str| format!("{profile}.txt line {}: {what}", n + 1);
            let mut it = l.split_whitespace();
            let key = it.next().unwrap();
            let v: Vec<f32> = it.map(|t| t.parse().map_err(|_| err(&format!("bad number '{t}'")))).collect::<Result<_, _>>()?;
            let need = |k: usize| if v.len() == k { Ok(()) } else { Err(err(&format!("{key} takes {k} numbers"))) };
            match key {
                "dist" => h.dist = v,
                "ray" => {
                    if v.len() != h.dist.len() + 1 {
                        return Err(err("a ray is its bearing and a height for every `dist`"));
                    }
                    h.rays.push((v[0], v[1..].to_vec()));
                }
                "crag" => {
                    need(8)?;
                    h.crag = Crag { b0: v[0], b1: v[1], r_top: v[2], r_foot: v[3], r_scree: v[4], h_top: v[5], h_foot: v[6], h_scree: v[7] };
                }
                "free" => {
                    need(3)?;
                    (h.free, h.fall, h.reach) = (v[0], v[1], v[2]);
                }
                "intake" => {
                    need(1)?;
                    h.intake = v[0];
                }
                "top" => {
                    need(1)?;
                    h.top = v[0];
                }
                "wood" => {
                    need(6)?;
                    h.wood = [v[0], v[1], v[2], v[3], v[4], v[5]];
                }
                _ => return Err(err(&format!("unknown keyword '{key}'"))),
            }
        }
        if h.dist.len() < 3 || h.rays.len() < 4 {
            return Err(format!("{profile}.txt: needs a `dist` line and at least four rays"));
        }
        h.step = 360.0 / h.rays.len() as f32;
        for (k, r) in h.rays.iter().enumerate() {
            if (cw(h.rays[0].0, r.0) - k as f32 * h.step).abs() > 0.5 {
                return Err(format!("{profile}.txt: the rays must go round clockwise, evenly spaced ({} degrees apart)", h.step));
            }
        }
        Ok(h)
    }

    /// Metres from the summit and the bearing (degrees clockwise from north, 0..360).
    pub fn polar(&self, p: P) -> (f32, f32) {
        let v = sub(p, self.c);
        (len(v), v[0].atan2(-v[1]).to_degrees().rem_euclid(360.0))
    }

    /// The point `d` metres out along bearing `b`.
    pub fn at(&self, b: f32, d: f32) -> P {
        let r = b.to_radians();
        [self.c[0] + r.sin() * d, self.c[1] - r.cos() * d]
    }

    /// The rays' height at bearing `b`, `d` out: monotone along each ray, Catmull-Rom round.
    fn profile(&self, b: f32, d: f32) -> f32 {
        let n = self.rays.len();
        let u = cw(self.rays[0].0, b) / self.step;
        let k = u.floor() as usize % n;
        let t = u - u.floor();
        let r = |i: isize| monotone(&self.dist, &self.rays[(k as isize + i).rem_euclid(n as isize) as usize].1, d);
        let (p0, p1, p2, p3) = (r(-1), r(0), r(1), r(2));
        p1 + 0.5 * t * (p2 - p0 + t * (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3 + t * (3.0 * (p1 - p2) + p3 - p0)))
    }

    /// How much of the collapsed face a bearing is in: 1 inside the sector, easing out over 14
    /// degrees either side.
    pub fn crag_weight(&self, b: f32) -> f32 {
        let span = cw(self.crag.b0, self.crag.b1);
        let into = cw(self.crag.b0, b);
        let out = if into <= span { 0.0 } else { (into - span).min(360.0 - into) };
        1.0 - crate::math::smooth01(out / 14.0)
    }

    /// The face's own section along bearing `b` (`d` out): the cap falling to the top of the crag,
    /// the face, the scree. Its edge wanders a few metres with the bearing.
    pub fn crag_lines(&self, b: f32) -> (f32, f32, f32) {
        let c = &self.crag;
        let j = crate::world::vnoise(b, 0.0, 9.0, 931) - 0.5;
        let k = crate::world::vnoise(b, 3.0, 5.0, 932) - 0.5;
        (c.r_top + j * 7.0, c.r_foot + j * 6.0 + k * 3.0, c.h_top + k * 3.0)
    }

    fn crag_h(&self, b: f32, d: f32, base: f32) -> f32 {
        let c = &self.crag;
        let (rt, rf, ht) = self.crag_lines(b);
        let summit = self.profile(b, 0.0);
        if d <= rt {
            summit - (summit - ht) * (d / rt).powi(2)
        } else if d <= rf {
            let t = (d - rt) / (rf - rt);
            // (straight down the face: about 1.2 in 1, as steep as the 4 m lattice will draw;
            // the rock blocks stand on it for the rest)
            ht + (c.h_foot - ht) * t
        } else {
            let t = ((d - rf) / (c.r_scree - rf)).clamp(0.0, 1.0);
            let scree = c.h_scree + (c.h_foot - c.h_scree) * (1.0 - t).powf(1.6);
            // into the rays' own slope over the last 30 m of the scree
            let w = crate::math::smooth((d - c.r_scree + 30.0) / 30.0, 0.0, 1.0);
            scree + (base - scree) * w
        }
    }

    /// The hill's own height at a point (not yet put on the land), if the point is within its
    /// reach.
    pub fn shape(&self, p: P) -> Option<f32> {
        let (d, b) = self.polar(p);
        if d >= self.reach {
            return None;
        }
        // (the summit is a little rounded, not a point)
        let de = (d * d + 64.0).sqrt() - 8.0;
        let base = self.profile(b, de);
        let cwt = self.crag_weight(b);
        let mut h = if cwt > 0.0 && d < self.crag.r_scree + 10.0 { base + (self.crag_h(b, de, base) - base) * cwt } else { base };
        // a little roll of its own, kept off the cap and the face
        let calm = (1.0 - cwt * (1.0 - crate::math::smooth(d, self.crag.r_scree, self.crag.r_scree + 40.0))) * crate::math::smooth(d, 30.0, 90.0);
        h += ((crate::world::vnoise(p[0], p[1], 70.0, 933) - 0.5) * 3.0 + (crate::world::vnoise(p[0], p[1], 23.0, 934) - 0.5) * 0.8) * calm;
        Some(h - (d - self.free).max(0.0) * self.fall)
    }

    /// Whether a point is on the hill itself, where no generated lane or track may go (within
    /// `free` metres of the summit, less a little, and `more` further).
    pub fn keeps(&self, p: P, more: f32) -> bool {
        self.polar(p).0 < self.free - 30.0 + more
    }

    /// The land with the hill on it: the smooth maximum of the two.
    pub fn on(&self, land: f32, p: P) -> f32 {
        match self.shape(p) {
            Some(h) => smax(land, h, BLEND),
            None => land,
        }
    }

    /// What covers a point: `None` off the hill (where the land stands over it).
    pub fn cover(&self, p: P, land: f32) -> Option<Cover> {
        let h = self.shape(p)?;
        if h < land + 1.0 {
            return None;
        }
        let (d, b) = self.polar(p);
        let (rt, _, _) = self.crag_lines(b);
        let cwt = self.crag_weight(b);
        let n = crate::world::vnoise(p[0], p[1], 34.0, 935) - 0.5;
        let m = crate::world::vnoise(p[0], p[1], 11.0, 936);
        if cwt > 0.5 && d > rt - 2.0 && d < self.crag.r_scree * (0.82 + 0.25 * n) {
            return Some(Cover::Rock);
        }
        let hj = h + n * 14.0;
        if hj > self.top {
            return Some(if d < 26.0 + 10.0 * m || m > 0.72 { Cover::Bare } else { Cover::Heather });
        }
        let w = &self.wood;
        let bj = b + n * 24.0;
        if cw(w[0], bj) <= cw(w[0], w[1]) && d > w[2] + n * 30.0 && d < w[3] + n * 40.0 && hj > w[4] && hj < w[5] {
            return Some(Cover::Wood);
        }
        Some(if hj < self.intake { Cover::Field } else { Cover::Bracken })
    }
}

/// The smooth maximum of `a` and `b`, eased over `k`: `max` wherever they are `k` apart.
pub fn smax(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    a + (b - a) * h + k * h * (1.0 - h) * 0.5
}

/// The crag's rock: solid blocks standing along the face, from the scree up to the cap, each a
/// box (centre x, z; bottom and top heights; half width along the face and half depth into the
/// hill; the way its face looks, a unit vector). Jointed: each a few metres wide, stepping back
/// as they climb, so nothing overhangs.
pub fn crag_blocks(h: &Hill) -> Vec<([f32; 2], f32, f32, f32, f32, P)> {
    let c = &h.crag;
    let mut out = vec![];
    let span = cw(c.b0, c.b1);
    let mut b = c.b0 - 4.0;
    let mut k = 0u32;
    while cw(c.b0 - 4.0, b) <= span + 8.0 {
        let (rt, rf, ht) = h.crag_lines(b);
        let r = crate::math::hash(k as i32, 7, 941);
        let wgt = h.crag_weight(b).min(1.0);
        // the face's outward direction and how high it stands here
        let face = {
            let a = b.to_radians();
            [a.sin(), -a.cos()]
        };
        let hf = c.h_foot + (ht - c.h_foot) * wgt;
        // the bottom course stands on the scree just out from the foot; the top one reaches the
        // cap's edge; two to three courses between, each set back
        let courses = 2 + (r % 2) as usize;
        let rr = (rf - rt).max(4.0);
        for q in 0..courses {
            let f0 = q as f32 / courses as f32;
            let f1 = (q + 1) as f32 / courses as f32;
            // each course set back from the one under it by half a metre or so, and reaching
            // back into the hill to the top of the crag, so the face stands near sheer
            let out_r = rf + 1.5 - f0 * (0.9 + ((r >> (4 + q)) % 3) as f32 * 0.3);
            let depth = ((out_r - (rt - 1.0)) * 0.5).max(1.5);
            let _ = rr;
            let mid_r = out_r - depth;
            let y0 = c.h_foot - 4.0 + (hf - c.h_foot) * f0 - 1.0;
            let y1 = c.h_foot + (hf - c.h_foot) * f1 + ((r >> (8 + q)) % 3) as f32 * 0.6 - 0.6;
            if y1 - y0 < 1.0 || wgt < 0.25 {
                continue;
            }
            let p = h.at(b, mid_r);
            let half_w = 2.0 + ((r >> (12 + q)) % 4) as f32 * 0.5;
            out.push((p, y0, y1, half_w, depth, face));
        }
        // the next block along: about its width further round
        let step = (4.0 + (r % 3) as f32) / (rf.max(10.0) * std::f32::consts::PI / 180.0);
        b += step;
        k += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quarry() -> &'static Hill {
        net().layout.hills.iter().find(|h| h.name == "The Quarry").expect("The Quarry is in network.txt")
    }

    #[test]
    fn the_quarry_stands_where_the_research_puts_it() {
        let h = quarry();
        let g = |x: f32, z: f32| crate::world::ground_y(x, z);
        let top = g(h.c[0], h.c[1]);
        assert!((top - 146.0).abs() < 3.0, "summit {top}");
        let col = g(-1856.0, 508.0);
        assert!((col - 100.0).abs() < 5.0, "col {col}");
        // the plain beyond 400 m to the north and the west
        for b in [330.0f32, 0.0, 30.0, 300.0] {
            for d in [450.0, 520.0] {
                let p = h.at(b, d);
                let y = g(p[0], p[1]);
                assert!((22.0..=42.0).contains(&y), "the plain at bearing {b}, {d} m out is {y} m");
            }
        }
    }

    #[test]
    fn the_face_is_steep_and_the_far_side_is_not() {
        let h = quarry();
        // (the land itself, before the paths are cut into it)
        let g = |p: P| super::super::ground::base(p[0], p[1]);
        // across the face (bearing 10): over 30 m down in the 20 m from the cap's edge
        let (a, b) = (g(h.at(10.0, 16.0)), g(h.at(10.0, 40.0)));
        assert!(a - b > 15.0, "the face falls only {} m", a - b);
        // the long shoulder (bearing 250): no step over 1 in 1.3 on the 4 m lattice
        for k in 0..60 {
            let (p, q) = (g(h.at(250.0, 30.0 + k as f32 * 4.0)), g(h.at(250.0, 34.0 + k as f32 * 4.0)));
            assert!((p - q).abs() < 4.0 / 1.3, "the shoulder steps {} m at {} m out", p - q, 30 + k * 4);
        }
    }

    #[test]
    fn the_monotone_curve_never_overshoots() {
        let xs = [0.0, 10.0, 20.0, 30.0];
        let ys = [10.0, 10.0, 0.0, 0.0];
        for k in 0..=300 {
            let y = monotone(&xs, &ys, k as f32 * 0.1);
            assert!((-1e-4..=10.0001).contains(&y), "{y}");
        }
    }
}
