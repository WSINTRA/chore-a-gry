//! The field hedges' atlas (`T_HEDGEROW`): what `town/hedge.rs` builds a hedgerow from, painted
//! here leaf by leaf so that the whole of a hedge, with its gate and its fence, is one texture and
//! one draw at each level of detail.
//!
//! 1024 px square, a grid of 4 by 4 cells of 256 px (`cell_uv`). The top two rows are the leaf
//! sprays that stand out of a hedge, one a species, alpha-cut, each card's foot at the bottom
//! middle of its cell: the foliage shader (`webgpu/src/leaf.wesl`) moves what is in the top half
//! of an atlas in the wind and holds the rest still. The bottom two rows are still: the hedge's
//! body, a cell a kind of hedge, which repeats across (a body is wrapped round a hedge with u
//! along it, `BODY_M` metres a repeat, and v from its foot at the bottom of the cell to its crest
//! at the top), dark and bare among the stems at the foot and in the hollows between the leafy
//! clumps; the verge's tall plants and the stems of a laid hedge (alpha-cut cards); and a few flat
//! colours for the gate, the posts and the wire (`swatch_uv`).
use super::*;

const CELL: f32 = 256.0;
const SIZE: usize = 1024;

/// The sprays (swaying): hawthorn, hawthorn with its haws turning red, blackthorn with sloes,
/// hazel, holly, elder in berry, dog rose in hip, and a bramble's arching shoot (all August).
pub(crate) const HAWTHORN: (u8, u8) = (0, 0);
pub(crate) const HAWS: (u8, u8) = (1, 0);
pub(crate) const BLACKTHORN: (u8, u8) = (2, 0);
pub(crate) const HAZEL: (u8, u8) = (3, 0);
pub(crate) const HOLLY: (u8, u8) = (0, 1);
pub(crate) const ELDER: (u8, u8) = (1, 1);
pub(crate) const ROSE: (u8, u8) = (2, 1);
pub(crate) const BRAMBLE: (u8, u8) = (3, 1);
/// The bodies (still): a hawthorn hedge's mid green, the dark of blackthorn and holly, hazel's
/// paler broad leaves, and a flailed top's cut twigs among fresh shoots.
pub(crate) const BODY_THORN: (u8, u8) = (0, 2);
pub(crate) const BODY_DARK: (u8, u8) = (1, 2);
pub(crate) const BODY_HAZEL: (u8, u8) = (2, 2);
pub(crate) const BODY_CUT: (u8, u8) = (3, 2);
/// The foot of a hedge (still, alpha-cut): long grass, nettles and cow parsley; the stems of a
/// laid hedge with its stakes and binding; and the swatches.
pub(crate) const VERGE: (u8, u8) = (0, 3);
pub(crate) const STEMS: (u8, u8) = (1, 3);
pub(crate) const NETTLES: (u8, u8) = (2, 3);
const SWATCHES: (u8, u8) = (3, 3);
pub(crate) const SW_GALV: u8 = 0;
pub(crate) const SW_TIMBER: u8 = 1;
pub(crate) const SW_POST: u8 = 2;
pub(crate) const SW_WIRE: u8 = 3;
pub(crate) const SW_MUD: u8 = 4;
pub(crate) const SW_DITCH: u8 = 5;
const SWATCH_COLS: [u32; 6] = [0x8a9092, 0x86745a, 0x5a4834, 0x6a6a62, 0x3e3426, 0x23271c];

/// Metres of hedge one repeat of a body cell covers along it.
pub(crate) const BODY_M: f32 = 1.6;

/// The texture coordinates of a cell: (u0, v0, u1, v1), v down the image (a card's foot, a
/// body's foot, at v1).
pub(crate) fn cell_uv(c: (u8, u8)) -> (f32, f32, f32, f32) {
    // a texel and a half in, so the neighbour's edge does not bleed in at the first mips
    let (k, e) = (1.0 / 4.0, 1.5 / SIZE as f32);
    (c.0 as f32 * k + e, c.1 as f32 * k + e, (c.0 + 1) as f32 * k - e, (c.1 + 1) as f32 * k - e)
}

/// The middle of a flat-colour swatch (for parts drawn with one colour: `Geo::uv_fix`).
pub(crate) fn swatch_uv(s: u8) -> (f32, f32) {
    let (u0, v0, _, _) = cell_uv(SWATCHES);
    (u0 + ((s % 4) as f32 + 0.5) / 16.0, v0 + ((s / 4) as f32 + 0.5) / 16.0)
}

/// What is painted: the image, where the current cell is, and whether it wraps across (a body).
pub(super) struct Paint {
    pub(super) im: Img,
    pub(super) ox: f32,
    pub(super) oy: f32,
    pub(super) wrap: bool,
}

/// A little stream of numbers for laying out a cell (the same every time).
pub(super) fn rnd(i: u32, salt: u32) -> f32 {
    h2(i as i32, salt as i32, 983)
}

impl Paint {
    pub(super) fn at(&mut self, c: (u8, u8), wrap: bool) {
        self.ox = c.0 as f32 * CELL;
        self.oy = c.1 as f32 * CELL;
        self.wrap = wrap;
    }
    pub(super) fn index(&self, x: i32, y: i32) -> Option<usize> {
        let n = CELL as i32;
        let x = if self.wrap { x.rem_euclid(n) } else { x };
        if !(0..n).contains(&x) || !(0..n).contains(&y) {
            return None;
        }
        Some((self.oy as usize + y as usize) * SIZE + self.ox as usize + x as usize)
    }
    /// Sets a texel of the current cell (cell pixel coordinates).
    pub(super) fn put(&mut self, x: i32, y: i32, c: C3, h: f32) {
        if let Some(i) = self.index(x, y) {
            self.im.c[i] = c;
            self.im.hg[i] = h;
            self.im.a[i] = 1.0;
        }
    }
    /// Clears the current cell to `c` (cut away, or solid when `solid`), at height `h`.
    pub(super) fn clear(&mut self, c: u32, h: f32, solid: bool) {
        for y in 0..CELL as i32 {
            for x in 0..CELL as i32 {
                let i = self.index(x, y).unwrap();
                self.im.c[i] = hx(c);
                self.im.hg[i] = h;
                self.im.a[i] = if solid { 1.0 } else { 0.0 };
            }
        }
    }
    /// A leaf from `base` to `tip`, `w` at its widest; `round` (0..1) moves the widest part
    /// towards the base and blunts the tip; `lobes` cuts the edge into that many lobes a side
    /// (`depth` deep, 0..1); `teeth` serrates it. Shaded paler along the midrib, darker to the
    /// edge, by `shade` overall, its height `lift` over what is under it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn leaf(&mut self, base: (f32, f32), tip: (f32, f32), w: f32, col: u32, round: f32, lobes: f32, depth: f32, teeth: f32, shade: f32, lift: f32, seed: u32) {
        let (dx, dy) = (tip.0 - base.0, tip.1 - base.1);
        let len = dx.hypot(dy).max(1.0);
        let (ax, ay) = (dx / len, dy / len);
        let r = len.max(w) * 0.6 + 2.0;
        let (cx, cy) = ((base.0 + tip.0) * 0.5, (base.1 + tip.1) * 0.5);
        let col = hx(col);
        for y in (cy - r) as i32..=(cy + r) as i32 {
            for x in (cx - r) as i32..=(cx + r) as i32 {
                let (px, py) = (x as f32 + 0.5 - base.0, y as f32 + 0.5 - base.1);
                let u = (px * ax + py * ay) / len;
                let v = px * -ay + py * ax;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                let s = u.powf(0.55 + 0.45 * (1.0 - round));
                let mut half = w * 0.5 * (PI * s).sin().powf(0.75);
                if lobes > 0.0 {
                    half *= 1.0 - depth * (0.5 - 0.5 * (u * lobes * TAU + seed as f32).cos()).powf(3.0) * (u * 1.4).min(1.0);
                }
                half *= 1.0 - teeth * (u * 40.0).fract();
                if v.abs() > half {
                    continue;
                }
                let e = v.abs() / half.max(0.5);
                let n = nz(x as f32 + self.ox, y as f32 + self.oy, 4.0, seed);
                let mid = (v.abs() < 0.7) as i32 as f32;
                let k = shade * (0.8 + 0.3 * (1.0 - e) * (0.5 + 0.5 * u) + 0.16 * (n - 0.5));
                let c = mix3(mul(col, k), mul(col, 1.35), 0.35 * mid);
                self.put(x, y, c, lift + 0.18 * (1.0 - e * e) - 0.06 * mid + 0.05 * n);
            }
        }
    }
    /// A stem or a strap: a thick line from `a` to `b`, tapering from `w0` to `w1`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn stalk(&mut self, a: (f32, f32), b: (f32, f32), w0: f32, w1: f32, col: u32, lift: f32, seed: u32) {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len = dx.hypot(dy).max(0.5);
        let col = hx(col);
        let r = w0.max(w1) + 1.0;
        for y in (a.1.min(b.1) - r) as i32..=(a.1.max(b.1) + r) as i32 {
            for x in (a.0.min(b.0) - r) as i32..=(a.0.max(b.0) + r) as i32 {
                let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                let u = ((px * dx + py * dy) / (len * len)).clamp(0.0, 1.0);
                let d = (px - dx * u).hypot(py - dy * u);
                let half = (w0 + (w1 - w0) * u) * 0.5;
                if d <= half.max(0.55) {
                    let e = d / half.max(0.55);
                    let n = nz(x as f32 + self.ox, y as f32 + self.oy, 3.0, seed);
                    self.put(x, y, mul(col, 0.75 + 0.35 * (1.0 - e) + 0.15 * (n - 0.5)), lift + 0.15 * (1.0 - e * e));
                }
            }
        }
    }
    /// A curved stem through three points (a quadratic: `a`, bent towards `m`, to `b`).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn strap(&mut self, a: (f32, f32), m: (f32, f32), b: (f32, f32), w0: f32, w1: f32, col: u32, lift: f32, seed: u32) {
        const N: usize = 8;
        let q = |t: f32| {
            let s = 1.0 - t;
            (s * s * a.0 + 2.0 * s * t * m.0 + t * t * b.0, s * s * a.1 + 2.0 * s * t * m.1 + t * t * b.1)
        };
        for i in 0..N {
            let (t0, t1) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
            self.stalk(q(t0), q(t1), w0 + (w1 - w0) * t0, w0 + (w1 - w0) * t1, col, lift, seed);
        }
    }
    pub(super) fn blob(&mut self, c: (f32, f32), r: f32, col: u32, lift: f32, seed: u32) {
        let col = hx(col);
        for y in (c.1 - r - 1.0) as i32..=(c.1 + r + 1.0) as i32 {
            for x in (c.0 - r - 1.0) as i32..=(c.0 + r + 1.0) as i32 {
                let d = (x as f32 + 0.5 - c.0).hypot(y as f32 + 0.5 - c.1);
                if d <= r {
                    let n = h2(x + self.ox as i32, y + self.oy as i32, seed);
                    // a highlight up and to the left, as on a berry
                    let hl = ((x as f32 + 0.5 - c.0 + r * 0.35).hypot(y as f32 + 0.5 - c.1 + r * 0.35) < r * 0.3) as i32 as f32;
                    self.put(x, y, mix3(mul(col, 0.8 + 0.3 * (1.0 - d / r) + 0.1 * n), [1.0, 0.95, 0.9], 0.35 * hl), lift + 0.2 * (1.0 - d / r));
                }
            }
        }
    }
    /// A five-petalled flower (a dog rose, a bramble's), `r` across, its middle yellow.
    pub(super) fn flower(&mut self, c: (f32, f32), r: f32, col: u32, lift: f32, seed: u32) {
        let col = hx(col);
        let turn = rnd(seed, 3) * TAU;
        for y in (c.1 - r - 1.0) as i32..=(c.1 + r + 1.0) as i32 {
            for x in (c.0 - r - 1.0) as i32..=(c.0 + r + 1.0) as i32 {
                let (px, py) = (x as f32 + 0.5 - c.0, y as f32 + 0.5 - c.1);
                let d = px.hypot(py) / r;
                let a = py.atan2(px) + turn;
                let petal = 0.75 + 0.25 * (a * 5.0).cos();
                if d > petal {
                    continue;
                }
                let k = if d < 0.25 { mix3(hx(0xd8b030), col, d * 2.0) } else { mul(col, 0.88 + 0.12 * (1.0 - d)) };
                self.put(x, y, k, lift + 0.12 * (1.0 - d));
            }
        }
    }
    /// A flat head of tiny flowers (elder, cow parsley), `r` across: a dome of cream dots on
    /// thin rays from the stalk below.
    pub(super) fn umbel(&mut self, c: (f32, f32), r: f32, col: u32, ray: u32, lift: f32, seed: u32) {
        for k in 0..9 {
            let a = -PI * 0.92 + PI * 0.84 * k as f32 / 8.0;
            let tip = (c.0 + a.cos() * r, c.1 + a.sin() * r * 0.45);
            self.stalk((c.0, c.1 + r * 0.5), tip, 1.2, 0.8, ray, lift, seed);
            for j in 0..7 {
                let (ox, oy) = ((rnd(k * 7 + j, seed) - 0.5) * r * 0.5, (rnd(k * 7 + j, seed + 1) - 0.7) * r * 0.35);
                self.blob((tip.0 + ox, tip.1 + oy), 1.6 + rnd(k * 7 + j, seed + 2) * 1.2, col, lift + 0.1, seed);
            }
        }
    }
}

/// How a spray's leaves are drawn: colour, length and width (px), roundness, lobes and their
/// depth, teeth, and how many leaves.
struct Kind {
    col: u32,
    alt: u32,
    len: f32,
    w: f32,
    round: f32,
    lobes: f32,
    depth: f32,
    teeth: f32,
    n: u32,
}

/// A spray of leaves on a branching twig rising from the bottom middle of the cell: a main
/// shoot and side shoots, leaves along them all and in a clump round each tip, the outline
/// ragged; darker towards the foot (where it comes out of the hedge). `berries`: (colour,
/// radius, how many clusters).
fn spray(p: &mut Paint, k: &Kind, twig: u32, berries: Option<(u32, f32, u32)>, seed: u32) {
    p.clear(k.col, 0.0, false);
    let foot = (128.0, 252.0);
    // the shoots: (from, bend, to)
    let mut shoots: Vec<((f32, f32), (f32, f32), (f32, f32))> = Vec::new();
    let top = (128.0 + (rnd(1, seed) - 0.5) * 50.0, 26.0 + rnd(2, seed) * 20.0);
    shoots.push((foot, (128.0 + (rnd(3, seed) - 0.5) * 40.0, 150.0), top));
    for s in 0..5u32 {
        let t = 0.25 + 0.14 * s as f32;
        let from = (foot.0 + (top.0 - foot.0) * t, foot.1 + (top.1 - foot.1) * t);
        let side = if s % 2 == 0 { -1.0 } else { 1.0 };
        let to = (from.0 + side * (55.0 + rnd(s + 10, seed) * 45.0), from.1 - 30.0 - rnd(s + 20, seed) * 50.0);
        shoots.push((from, ((from.0 + to.0) * 0.5, from.1 - 10.0), to));
    }
    for (i, (a, m, b)) in shoots.iter().enumerate() {
        let w = if i == 0 { 5.0 } else { 3.0 };
        p.strap(*a, *m, *b, w, 1.5, twig, 0.15, seed);
    }
    // a mass of leaves over the upper part of the card, its outline ragged (a hedge's spray is
    // thick with them: the twigs hardly show), the inner ones darker, drawn first
    let lobes: Vec<f32> = (0..9u32).map(|j| 0.7 + 0.45 * rnd(j, seed + 60)).collect();
    let cloud = k.n * 2;
    for i in 0..cloud {
        let a = rnd(i, seed + 61) * TAU;
        let j = ((a / TAU) * 9.0) as usize % 9;
        let f = (a / TAU * 9.0).fract();
        let reach = lobes[j] * (1.0 - f) + lobes[(j + 1) % 9] * f;
        let r = rnd(i, seed + 62).sqrt() * reach;
        let (cx, cy) = (128.0 + a.cos() * r * 104.0, 112.0 + a.sin() * r * 92.0);
        let out = a + (rnd(i, seed + 63) - 0.5) * 1.6;
        let l = k.len * (0.75 + 0.5 * rnd(i, seed + 64));
        let col = if rnd(i, seed + 65) < 0.3 { k.alt } else { k.col };
        let depth = i as f32 / cloud as f32;
        let shade = (0.5 + 0.55 * depth) * (0.75 + 0.35 * (1.0 - cy / CELL)) * (0.85 + 0.3 * rnd(i, seed + 66));
        p.leaf((cx, cy), (cx + out.cos() * l, cy + out.sin() * l), l * k.w, col, k.round, k.lobes, k.depth, k.teeth, shade, 0.2 + 0.6 * depth, seed + 500 + i);
    }
    // the leaves: along the shoots and round their tips
    for i in 0..k.n {
        let (a, m, b) = shoots[(i as usize) % shoots.len()];
        let t = 0.3 + 0.75 * rnd(i, seed + 30);
        let s = 1.0 - t.min(1.0);
        let at = (s * s * a.0 + 2.0 * s * t.min(1.0) * m.0 + t.min(1.0) * t.min(1.0) * b.0, s * s * a.1 + 2.0 * s * t.min(1.0) * m.1 + t.min(1.0) * t.min(1.0) * b.1);
        let jit = (k.len * 0.9 * (rnd(i, seed + 31) - 0.5), k.len * 0.9 * (rnd(i, seed + 32) - 0.5));
        let base = (at.0 + jit.0, at.1 + jit.1);
        // pointing away from the foot, upwards and outwards, as they like
        let ang = (base.0 - foot.0).atan2(foot.1 - base.1) * 0.6 + (rnd(i, seed + 33) - 0.5) * 2.4;
        let l = k.len * (0.75 + 0.5 * rnd(i, seed + 34));
        let tip = (base.0 + ang.sin() * l, base.1 - ang.cos() * l);
        let col = if rnd(i, seed + 35) < 0.3 { k.alt } else { k.col };
        // the foot of the card is in the hedge's shade; the leaves drawn last lie on top
        let shade = (0.62 + 0.45 * (1.0 - base.1 / CELL)) * (0.85 + 0.3 * rnd(i, seed + 36));
        p.leaf(base, tip, l * k.w, col, k.round, k.lobes, k.depth, k.teeth, shade, 0.3 + 0.5 * i as f32 / k.n as f32, seed + i);
    }
    if let Some((col, r, n)) = berries {
        for c in 0..n {
            let (_, _, b) = shoots[1 + (c as usize) % (shoots.len() - 1)];
            let at = (b.0 + (rnd(c, seed + 40) - 0.5) * 50.0, b.1 + 10.0 + rnd(c, seed + 41) * 50.0);
            for j in 0..6 {
                let o = ((rnd(c * 6 + j, seed + 42) - 0.5) * r * 5.0, (rnd(c * 6 + j, seed + 43) - 0.5) * r * 4.0);
                p.blob((at.0 + o.0, at.1 + o.1), r * (0.8 + 0.4 * rnd(c * 6 + j, seed + 44)), col, 0.95, seed + j);
            }
        }
    }
}

/// A hedge's body: the dark among the stems, bare twigs showing at the foot, and leaves in
/// clumps over it, thick at the crest and thinning to the foot (the browse line), the hollows
/// between the clumps in shade. Wraps across. `cut`: the flail's cut twig ends at the top.
fn body(p: &mut Paint, cols: [u32; 3], len: f32, n: u32, cut: bool, seed: u32) {
    p.clear(0x0e160b, 0.0, true);
    // stems and twigs, mostly upright, branching
    for i in 0..26u32 {
        let x = rnd(i, seed) * CELL;
        let lean = (rnd(i, seed + 1) - 0.5) * 70.0;
        let h = 120.0 + rnd(i, seed + 2) * 130.0;
        p.strap((x, 258.0), (x + lean * 0.3, 256.0 - h * 0.5), (x + lean, 256.0 - h), 4.0, 1.2, 0x2e261c, 0.05, seed + i);
    }
    for i in 0..n {
        let (x, yr) = (rnd(i, seed + 10) * CELL, rnd(i, seed + 11));
        // more of them towards the top
        let y = CELL * yr.powf(0.75);
        let up = 1.0 - y / CELL;
        let clump = fbm(x / CELL, y / CELL, 5, 3, seed + 12);
        // thin and in shade towards the foot and in the hollows between the clumps
        let keep = clump + 0.55 * up - 0.45;
        if keep < 0.0 || rnd(i, seed + 13) > keep * 2.2 {
            continue;
        }
        let ang = (rnd(i, seed + 14) - 0.5) * 3.2;
        let l = len * (0.7 + 0.6 * rnd(i, seed + 15));
        let tip = (x + ang.sin() * l, y - ang.cos() * l);
        let col = cols[(rnd(i, seed + 16) * 2.999) as usize];
        let shade = (0.48 + 0.72 * up.powf(0.7)) * (0.66 + 0.55 * clump) * (0.85 + 0.3 * rnd(i, seed + 17));
        p.leaf((x, y), tip, l * 0.55, col, 0.45, 0.0, 0.0, 0.08, shade, 0.2 + 0.6 * clump + 0.2 * up, seed + i);
    }
    if cut {
        // the flail's work: a band of pale snapped twig ends along the top, shoots grown out of it
        for i in 0..140u32 {
            let (x, y) = (rnd(i, seed + 20) * CELL, 8.0 + rnd(i, seed + 21) * 70.0);
            let a = (rnd(i, seed + 22) - 0.5) * 1.6;
            let l = 4.0 + rnd(i, seed + 23) * 6.0;
            p.stalk((x, y), (x + a.sin() * l, y - a.cos() * l), 1.8, 1.4, 0x9c8664, 0.85, seed + i);
        }
    }
}

/// The foot of a hedge: long grass, and either cow parsley over nettles (`parsley`) or nettles
/// and docks alone.
fn verge(p: &mut Paint, parsley: bool, seed: u32) {
    p.clear(0x56682e, 0.0, false);
    // grass: blades from the bottom, arching
    for i in 0..170u32 {
        let x = rnd(i, seed) * CELL;
        let h = 50.0 + rnd(i, seed + 1) * 90.0;
        let bend = (rnd(i, seed + 2) - 0.5) * 50.0;
        let col = [0x5e7432, 0x7a8a3e, 0x9a965a, 0x4e6a2c][(rnd(i, seed + 3) * 3.999) as usize];
        p.strap((x, 256.0), (x + bend * 0.3, 256.0 - h * 0.6), (x + bend, 256.0 - h), 3.2, 0.8, col, 0.3, seed + i);
    }
    // nettles: upright stems with pairs of toothed heart-shaped leaves, darker
    for s in 0..7u32 {
        let x = 18.0 + rnd(s, seed + 10) * 220.0;
        let h = 110.0 + rnd(s, seed + 11) * 60.0;
        p.stalk((x, 256.0), (x + 3.0, 256.0 - h), 3.0, 2.0, 0x3e5424, 0.4, seed + s);
        for j in 0..6u32 {
            let y = 250.0 - h * (0.2 + 0.13 * j as f32);
            let l = 26.0 - j as f32 * 3.0;
            for side in [-1.0f32, 1.0] {
                p.leaf((x + 1.5, y), (x + side * l * 0.9, y - l * 0.45), l * 0.6, 0x2f4a1e, 0.85, 0.0, 0.0, 0.25, 0.9 + 0.1 * side, 0.5 + 0.04 * j as f32, seed + s * 7 + j);
            }
        }
    }
    if parsley {
        // cow parsley: thin stems to the top of the card, ferny leaves low, flat heads (gone to seed)
        for s in 0..6u32 {
            let x = 24.0 + rnd(s, seed + 20) * 208.0;
            let top = 18.0 + rnd(s, seed + 21) * 50.0;
            let lean = (rnd(s, seed + 22) - 0.5) * 30.0;
            p.strap((x, 256.0), (x + lean * 0.4, (256.0 + top) * 0.5), (x + lean, top + 12.0), 2.4, 1.4, 0x5a7434, 0.6, seed + s);
            for j in 0..4u32 {
                let y = 240.0 - j as f32 * 18.0;
                let side = if (j + s) % 2 == 0 { -1.0 } else { 1.0 };
                p.leaf((x + lean * 0.1, y), (x + side * 30.0, y - 20.0), 22.0, 0x4e7030, 0.3, 6.0, 0.6, 0.0, 0.95, 0.55, seed + s * 5 + j);
            }
            // August: gone to seed, the heads brown
            p.umbel((x + lean, top + 10.0), 22.0 + rnd(s, seed + 23) * 10.0, 0x8a7652, 0x7a6a44, 0.8, seed + s);
        }
    } else {
        // docks: broad leaves low down
        for s in 0..3u32 {
            let x = 40.0 + rnd(s, seed + 30) * 170.0;
            for j in 0..3u32 {
                let a = -0.9 + 0.9 * j as f32 + (rnd(s * 3 + j, seed + 31) - 0.5) * 0.4;
                p.leaf((x, 254.0), (x + a.sin() * 70.0, 254.0 - a.cos() * 70.0), 30.0, 0x46622a, 0.4, 0.0, 0.0, 0.0, 0.9, 0.45, seed + s * 3 + j);
            }
        }
    }
}

/// A laid hedge's stems: the pleachers cut half through and laid over at a slant, all one way,
/// the stakes driven upright among them every so often, the twisted hazel binding along their
/// tops, and fresh shoots coming from the laid stems.
fn stems(p: &mut Paint, seed: u32) {
    p.clear(0x4e4232, 0.0, false);
    for i in 0..11u32 {
        // laid over at their own slants, some thick, some thin, crossing
        let x = -60.0 + i as f32 * 30.0 + rnd(i, seed) * 22.0;
        let (dx, dy) = (130.0 + rnd(i, seed + 2) * 90.0, 120.0 + rnd(i, seed + 3) * 70.0);
        let w = 5.0 + rnd(i, seed + 4) * 8.0;
        let col = [0x5c4c3a, 0x4a4036, 0x66584a][(i % 3) as usize];
        p.strap((x, 254.0), (x + dx * 0.4, 254.0 - dy * 0.55 + rnd(i, seed + 5) * 20.0), (x + dx, 254.0 - dy), w, w * 0.5, col, 0.3, seed + i);
    }
    for (i, x) in [(0u32, 70.0f32), (1, 190.0)] {
        let x = x + rnd(i, seed + 1) * 20.0;
        p.stalk((x, 256.0), (x + 3.0, 70.0), 7.0, 6.0, 0x8a7a5c, 0.6, seed + 20 + i);
    }
    // the binders: two thin rods twisted round each other along the top
    for b in 0..2u32 {
        for k in 0..16u32 {
            let (x0, x1) = (k as f32 * 16.0, (k + 1) as f32 * 16.0);
            let ph = b as f32 * PI;
            let y = |x: f32| 76.0 + (x * 0.2 + ph).sin() * 5.0 + (x * 0.031).sin() * 6.0;
            p.stalk((x0, y(x0)), (x1, y(x1)), 4.0, 4.0, 0x6e5638, 0.8, seed + 40 + k);
        }
    }
    // shoots from the laid stems: small leaves in tufts
    for i in 0..260u32 {
        let (x, y) = (rnd(i, seed + 50) * CELL, 20.0 + rnd(i, seed + 51).powf(1.6) * 190.0);
        let a = (rnd(i, seed + 52) - 0.5) * 2.0;
        let l = 12.0 + rnd(i, seed + 53) * 8.0;
        p.leaf((x, y), (x + a.sin() * l, y - a.cos() * l), l * 0.6, [0x4f7530, 0x5e8238][(i % 2) as usize], 0.4, 0.0, 0.0, 0.05, 0.85 + 0.2 * rnd(i, seed + 54), 0.9, seed + i);
    }
}

/// The atlas.
pub(crate) fn hedge_atlas() -> TexOut {
    let mut p = Paint { im: Img::new(SIZE, SIZE), ox: 0.0, oy: 0.0, wrap: false };
    let thorn = Kind { col: 0x4c7230, alt: 0x5d8236, len: 15.0, w: 0.75, round: 0.35, lobes: 2.5, depth: 0.55, teeth: 0.04, n: 260 };
    p.at(HAWTHORN, false);
    spray(&mut p, &thorn, 0x4a3c2e, None, 1);
    p.at(HAWS, false);
    spray(&mut p, &thorn, 0x4a3c2e, Some((0xb02a1c, 3.2, 7)), 2);
    p.at(BLACKTHORN, false);
    spray(&mut p, &Kind { col: 0x34502a, alt: 0x2c4424, len: 13.0, w: 0.5, round: 0.5, lobes: 0.0, depth: 0.0, teeth: 0.1, n: 300 }, 0x2a2420, Some((0x3a2c44, 3.6, 4)), 3);
    p.at(HAZEL, false);
    spray(&mut p, &Kind { col: 0x5e8238, alt: 0x6c8c3c, len: 30.0, w: 0.85, round: 0.8, lobes: 0.0, depth: 0.0, teeth: 0.12, n: 120 }, 0x6a5440, None, 4);
    p.at(HOLLY, false);
    spray(&mut p, &Kind { col: 0x1f3a1c, alt: 0x284a22, len: 24.0, w: 0.55, round: 0.5, lobes: 3.5, depth: 0.5, teeth: 0.0, n: 170 }, 0x3a4630, None, 5);
    p.at(ELDER, false);
    spray(&mut p, &Kind { col: 0x557a30, alt: 0x648a36, len: 24.0, w: 0.45, round: 0.4, lobes: 0.0, depth: 0.0, teeth: 0.1, n: 190 }, 0x7a6c56, None, 6);
    // August: the heads in berry, near black on red-purple stalks (the flowers are June's)
    for (x, y) in [(70.0, 70.0), (180.0, 90.0), (120.0, 40.0)] {
        p.umbel((x, y), 26.0, 0x2c1a26, 0x7a3a44, 1.0, 7);
    }
    p.at(ROSE, false);
    spray(&mut p, &Kind { col: 0x46682c, alt: 0x52763a, len: 13.0, w: 0.6, round: 0.6, lobes: 0.0, depth: 0.0, teeth: 0.1, n: 260 }, 0x5a5a30, None, 8);
    // August: hips, orange-red, in twos and threes (the flowers are June's)
    for c in 0..7u32 {
        let (x, y) = (40.0 + rnd(c, 9) * 176.0, 30.0 + rnd(c, 10) * 130.0);
        for j in 0..(2 + c % 2) {
            p.blob((x + j as f32 * 6.0 - 4.0, y + (j % 2) as f32 * 5.0), 3.6, if j == 1 { 0xa8301a } else { 0xc4441e }, 1.0, 9 + c);
        }
    }
    p.at(BRAMBLE, false);
    p.clear(0x3e5e28, 0.0, false);
    // an arching shoot from the foot over to one side, leaves in threes along it
    for a in 0..2u32 {
        let (s, e) = if a == 0 { ((60.0, 254.0), (240.0, 150.0)) } else { ((150.0, 254.0), (10.0, 120.0)) };
        let m = ((s.0 + e.0) * 0.5, 30.0 + a as f32 * 20.0);
        p.strap(s, m, e, 6.0, 3.0, 0x6a2e30, 0.2, 11 + a);
        for k in 1..9u32 {
            let t = k as f32 / 9.0;
            let q = ((1.0 - t) * (1.0 - t) * s.0 + 2.0 * (1.0 - t) * t * m.0 + t * t * e.0, (1.0 - t) * (1.0 - t) * s.1 + 2.0 * (1.0 - t) * t * m.1 + t * t * e.1);
            for j in 0..3u32 {
                let ang = -1.0 + j as f32 + (rnd(k * 3 + j, 12 + a) - 0.5) * 0.5;
                let l = 22.0 + rnd(k * 3 + j, 13) * 8.0;
                p.leaf(q, (q.0 + ang.sin() * l, q.1 - ang.cos() * l), l * 0.6, 0x3e5e28, 0.5, 0.0, 0.0, 0.18, 0.85 + 0.25 * rnd(k, 14), 0.4 + 0.05 * k as f32, 15 + k * 3 + j);
            }
            if k % 3 == 1 {
                p.flower((q.0 + 8.0, q.1 + 10.0), 8.0, 0xf2e4e8, 0.9, 30 + k);
            }
            if k % 3 == 2 {
                for j in 0..4u32 {
                    p.blob((q.0 - 6.0 + j as f32 * 4.0, q.1 + 12.0 + (j % 2) as f32 * 4.0), 3.4, if j % 2 == 0 { 0x8a1c22 } else { 0x1c1418 }, 0.95, 40 + k);
                }
            }
        }
    }
    p.at(BODY_THORN, true);
    body(&mut p, [0x4c7230, 0x5a7e34, 0x3e6228], 13.0, 2600, false, 50);
    p.at(BODY_DARK, true);
    body(&mut p, [0x2f4a26, 0x26401f, 0x3a5a2c], 12.0, 2800, false, 51);
    p.at(BODY_HAZEL, true);
    body(&mut p, [0x5c8038, 0x68893c, 0x4e7030], 20.0, 1500, false, 52);
    p.at(BODY_CUT, true);
    body(&mut p, [0x547a32, 0x648a3a, 0x46682a], 11.0, 2600, true, 53);
    p.at(VERGE, false);
    verge(&mut p, true, 60);
    p.at(STEMS, false);
    stems(&mut p, 61);
    p.at(NETTLES, false);
    verge(&mut p, false, 62);
    p.at(SWATCHES, true);
    p.clear(0x6a6a62, 0.5, true);
    for (s, col) in SWATCH_COLS.iter().enumerate() {
        let (x0, y0) = ((s % 4) as i32 * 64, (s / 4) as i32 * 64);
        for y in y0..y0 + 64 {
            for x in x0..x0 + 64 {
                p.put(x, y, mul(hx(*col), 0.95 + 0.08 * h2(x, y, 990)), 0.5);
            }
        }
    }
    // holly's leaves are glossy; everything else matt
    let (u0, v0, u1, v1) = cell_uv(HOLLY);
    let s = SIZE as f32;
    p.im.gloss(u0 * s, v0 * s, u1 * s, v1 * s, 0.5);
    let mut o = out(&p.im, 2.2, false, 0.86);
    o.alpha = true;
    o
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// Each cell holds what it is named for: the sprays and the verge cards cut out round their
    /// leaves with their feet at the bottom, the bodies solid and repeating across without a
    /// seam, the swatches their colours; and no cell reaches into another.
    #[test]
    fn every_cell_of_the_hedge_atlas_is_painted_as_it_is_used() {
        let o = hedge_atlas();
        assert_eq!((o.w, o.h, o.alpha), (SIZE as u32, SIZE as u32, true));
        for c in [HAWTHORN, HAWS, BLACKTHORN, HAZEL, HOLLY, ELDER, ROSE, BRAMBLE, VERGE, STEMS, NETTLES] {
            let r = cell_uv(c);
            let k = opaque(&o, r);
            assert!((0.05..0.9).contains(&k), "card {:?}: {:.2} of it solid", c, k);
            assert!(spread(&o, r) > 0.04, "card {:?} is one flat colour", c);
            let (low, top) = (opaque(&o, (r.0, (r.1 + r.3) / 2.0, r.2, r.3)), opaque(&o, (r.0, r.1, r.2, r.1 + 0.01)));
            assert!(low > top, "card {:?} stands on its head ({:.2} below, {:.2} along the top)", c, low, top);
        }
        for c in [BODY_THORN, BODY_DARK, BODY_HAZEL, BODY_CUT] {
            let cell = (c.0 as f32 / 4.0, c.1 as f32 / 4.0, (c.0 + 1) as f32 / 4.0, (c.1 + 1) as f32 / 4.0);
            assert!(opaque(&o, cell) > 0.999, "body {:?} has holes", c);
            let (across, _) = seams_in(&o, cell);
            assert!(across < 1.6, "body {:?} shows a seam where it repeats ({:.2})", c, across);
        }
        let lum = |c: (u8, u8)| mean(&o, cell_uv(c)).iter().sum::<f32>();
        assert!(lum(HOLLY) < lum(HAZEL) && lum(BODY_DARK) < lum(BODY_THORN));
        for (s, col) in SWATCH_COLS.iter().enumerate() {
            let (u, v) = swatch_uv(s as u8);
            let m = mean(&o, (u - 0.01, v - 0.01, u + 0.01, v + 0.01));
            assert!(dist(m, hex(*col)) < 0.1, "swatch {s}: {:?} not {:06x}", m, col);
        }
        for a in 0..4u8 {
            for b in 0..4u8 {
                let r = cell_uv((a, b));
                assert!(r.0 > a as f32 / 4.0 && r.2 < (a + 1) as f32 / 4.0 && r.1 > b as f32 / 4.0 && r.3 < (b + 1) as f32 / 4.0);
            }
        }
    }
}
