//! The allotments' atlas (`T_ALLOT`): alpha-cut cards for what grows on a plot, painted here
//! leaf by leaf, and a few flat colours for the canes, the twine and the hoops round them, so that
//! a whole bean row is one texture and one draw (`town/places/allot.rs` builds the plants).
//!
//! 512 px square, a grid of 4 by 4 cells of 128 px (`cell_uv`). Each card's foot is the bottom
//! middle of its cell; outside the leaves the alpha is nought, so a card is seen through between
//! them. The colour under the cut-away texels is a mid leaf green, so the edges do not darken as
//! the mips blend into them.
use super::*;

/// Cell side in pixels, and how many to a row.
const CELL: f32 = 128.0;
const SIZE: usize = 512;

/// The cells (column, row).
pub(crate) const BEAN: (u8, u8) = (0, 0);
pub(crate) const BEAN_FLOWER: (u8, u8) = (1, 0);
pub(crate) const BEAN_POD: (u8, u8) = (2, 0);
pub(crate) const SWEETPEA: (u8, u8) = (3, 0);
pub(crate) const CABBAGE: (u8, u8) = (0, 1);
pub(crate) const RHUBARB: (u8, u8) = (1, 1);
pub(crate) const ONION: (u8, u8) = (2, 1);
pub(crate) const LEEK: (u8, u8) = (3, 1);
pub(crate) const POTATO: (u8, u8) = (0, 2);
pub(crate) const SUN_HEAD: (u8, u8) = (1, 2);
pub(crate) const SUN_LEAF: (u8, u8) = (2, 2);
pub(crate) const NET: (u8, u8) = (3, 2);
pub(crate) const CARPET: (u8, u8) = (0, 3);
pub(crate) const CARPET_B: (u8, u8) = (1, 3);
pub(crate) const WEEDS: (u8, u8) = (2, 3);
/// The flat colours: a 4 by 4 grid of 32 px squares in the last cell (`swatch_uv`).
const SWATCHES: (u8, u8) = (3, 3);
pub(crate) const SW_CANE: u8 = 0;
pub(crate) const SW_TWINE: u8 = 1;
pub(crate) const SW_PIPE: u8 = 2;
pub(crate) const SW_PIPE_BLUE: u8 = 3;
pub(crate) const SW_STEM: u8 = 4;
pub(crate) const SW_RHUBARB: u8 = 5;
pub(crate) const SW_CABBAGE: u8 = 6;
const SWATCH_COLS: [u32; 8] = [0xb99a62, 0xc8b48a, 0x1e201e, 0x2c4c86, 0x4e7030, 0xa0303a, 0x6c8c78, 0x2a3a20];

/// The texture coordinates of a cell: (u0, v0, u1, v1), v down the image (the card's foot at v1).
pub(crate) fn cell_uv(c: (u8, u8)) -> (f32, f32, f32, f32) {
    // half a texel in, so the neighbour's edge does not bleed in at the first mips
    let (k, e) = (1.0 / 4.0, 0.5 / SIZE as f32);
    (c.0 as f32 * k + e, c.1 as f32 * k + e, (c.0 + 1) as f32 * k - e, (c.1 + 1) as f32 * k - e)
}

/// The middle of a flat-colour swatch (for parts drawn with one colour: `Geo::uv_fix`).
pub(crate) fn swatch_uv(s: u8) -> (f32, f32) {
    let (u0, v0, _, _) = cell_uv(SWATCHES);
    (u0 + ((s % 4) as f32 + 0.5) / 16.0, v0 + ((s / 4) as f32 + 0.5) / 16.0)
}

/// What is painted: one image and where its cell is.
struct Paint {
    im: Img,
    ox: f32,
    oy: f32,
}

impl Paint {
    fn at(&mut self, c: (u8, u8)) {
        self.ox = c.0 as f32 * CELL;
        self.oy = c.1 as f32 * CELL;
    }
    /// Sets a texel of the current cell (cell pixel coordinates), kept inside the cell.
    fn put(&mut self, x: i32, y: i32, c: C3, h: f32) {
        if !(0..CELL as i32).contains(&x) || !(0..CELL as i32).contains(&y) {
            return;
        }
        let i = (self.oy as usize + y as usize) * SIZE + self.ox as usize + x as usize;
        self.im.c[i] = c;
        self.im.hg[i] = h;
        self.im.a[i] = 1.0;
    }
    /// A leaf from `base` to `tip`, `w` at its widest; `round` (0..1) moves the widest part
    /// towards the base (a heart) and blunts the tip; `wave` crinkles the edge. Shaded paler
    /// along the midrib and the side veins, darker to the edge, and a little by noise.
    fn leaf(&mut self, base: (f32, f32), tip: (f32, f32), w: f32, col: u32, vein: u32, round: f32, wave: f32, seed: u32) {
        let (dx, dy) = (tip.0 - base.0, tip.1 - base.1);
        let len = dx.hypot(dy).max(1.0);
        let (ax, ay) = (dx / len, dy / len);
        let r = len.max(w) + 2.0;
        let (col, vein) = (hx(col), hx(vein));
        for y in (base.1.min(tip.1) - r) as i32..=(base.1.max(tip.1) + r) as i32 {
            for x in (base.0.min(tip.0) - r) as i32..=(base.0.max(tip.0) + r) as i32 {
                let (px, py) = (x as f32 + 0.5 - base.0, y as f32 + 0.5 - base.1);
                let u = (px * ax + py * ay) / len;
                let v = px * -ay + py * ax;
                if !(0.0..=1.0).contains(&u) {
                    continue;
                }
                // half width along the leaf: a sine bulge pushed towards the base by `round`
                let mut half = if round >= 0.95 {
                    // a broad round leaf (cabbage, rhubarb): an ellipse a little wider below the
                    // middle, with a shallow notch where the stalk comes in
                    let e = ((u - 0.45) / if u < 0.45 { 0.45 } else { 0.55 }).abs().min(1.0);
                    w * 0.5 * (1.0 - e * e).sqrt().powf(0.8) * (1.0 - 0.35 * (1.0 - u / 0.12).max(0.0))
                } else {
                    let s = u.powf(0.55 + 0.45 * (1.0 - round));
                    w * 0.5 * (PI * s).sin().powf(0.75) * (1.0 - 0.25 * u * round)
                };
                half *= 1.0 + wave * ((u * 9.0 + seed as f32).sin() * 0.5 + (u * 23.0).sin() * 0.25);
                if v.abs() > half {
                    continue;
                }
                let e = v.abs() / half.max(0.5);
                let n = nz(x as f32 + self.ox, y as f32 + self.oy, 5.0, seed);
                let side = ((u * 6.0 - e * 1.4).fract() < 0.12 && e > 0.15) as i32 as f32;
                let mid = (v.abs() < 0.9) as i32 as f32;
                let k = 0.82 + 0.28 * (1.0 - e) * (0.6 + 0.4 * u) + 0.18 * (n - 0.5);
                let c = mix3(mul(col, k), vein, (0.55 * mid + 0.3 * side).min(0.7));
                let h = 0.4 + 0.35 * (1.0 - e * e) - 0.15 * (mid + side * 0.6) + 0.12 * n;
                self.put(x, y, c, h);
            }
        }
    }
    /// A stalk or a strap leaf: a thick line from `a` to `b`, tapering from `w0` to `w1`.
    fn stalk(&mut self, a: (f32, f32), b: (f32, f32), w0: f32, w1: f32, col: u32, seed: u32) {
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
                    let n = nz(x as f32 + self.ox, y as f32 + self.oy, 4.0, seed);
                    self.put(x, y, mul(col, 0.8 + 0.3 * (1.0 - e) + 0.12 * (n - 0.5)), 0.6 + 0.3 * (1.0 - e * e));
                }
            }
        }
    }
    /// A curved strap through three points (a quadratic: `a`, bent towards `m`, to `b`).
    fn strap(&mut self, a: (f32, f32), m: (f32, f32), b: (f32, f32), w0: f32, w1: f32, col: u32, seed: u32) {
        const N: usize = 8;
        let q = |t: f32| {
            let s = 1.0 - t;
            (s * s * a.0 + 2.0 * s * t * m.0 + t * t * b.0, s * s * a.1 + 2.0 * s * t * m.1 + t * t * b.1)
        };
        for i in 0..N {
            let (t0, t1) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
            self.stalk(q(t0), q(t1), w0 + (w1 - w0) * t0, w0 + (w1 - w0) * t1, col, seed);
        }
    }
    fn blob(&mut self, c: (f32, f32), r: f32, col: u32, seed: u32) {
        let col = hx(col);
        for y in (c.1 - r - 1.0) as i32..=(c.1 + r + 1.0) as i32 {
            for x in (c.0 - r - 1.0) as i32..=(c.0 + r + 1.0) as i32 {
                let d = (x as f32 + 0.5 - c.0).hypot(y as f32 + 0.5 - c.1);
                if d <= r {
                    let n = h2(x + self.ox as i32, y + self.oy as i32, seed);
                    self.put(x, y, mul(col, 0.85 + 0.25 * (1.0 - d / r) + 0.1 * n), 0.5 + 0.4 * (1.0 - d / r));
                }
            }
        }
    }
}

/// A little stream of numbers for laying out a cell (the same every time).
fn rnd(i: u32, salt: u32) -> f32 {
    h2(i as i32, salt as i32, 977)
}

/// Runner-bean leaves: heart-shaped leaflets in threes on a twining vine up the middle of the
/// card (where the cane is), with gaps between the groups. `extra` 1 adds scarlet flower
/// trusses, 2 hanging pods.
fn bean(p: &mut Paint, extra: u8, seed: u32) {
    let (lc, vc) = (0x3e6a26, 0x5e8c3c);
    // the vine, wandering a little either side of the cane
    let mut prev = (64.0, 127.0);
    for k in 1..=8 {
        let y = 127.0 - k as f32 * 16.0;
        let x = 64.0 + ((k as f32 * 1.7 + seed as f32).sin()) * 5.0;
        p.stalk(prev, (x, y), 2.4, 2.0, 0x4e7a2c, seed);
        prev = (x, y);
    }
    // leaf groups at the nodes, alternately left and right, each a stalk and three leaflets
    for k in 0..5 {
        let side = if (k + seed) % 2 == 0 { -1.0 } else { 1.0 };
        let ny = 112.0 - k as f32 * 22.0 - rnd(k, seed) * 6.0;
        let node = (64.0 + side * 3.0, ny);
        let ang = side * (0.75 + 0.5 * rnd(k, seed + 1)) - 0.25 * rnd(k, seed + 7);
        let (sx, sy) = (ang.sin(), -ang.cos());
        let pl = 12.0 + 6.0 * rnd(k, seed + 2);
        let j = (node.0 + sx * pl, node.1 + sy * pl);
        p.stalk(node, j, 2.0, 1.4, 0x557f30, seed);
        let ll = 25.0 + 8.0 * rnd(k, seed + 3);
        let dark = if rnd(k, seed + 4) > 0.5 { lc } else { 0x355e22 };
        // the terminal leaflet on along the stalk, the two laterals out at either side, smaller
        p.leaf(j, (j.0 + sx * ll, j.1 + sy * ll), ll * 1.0, dark, vc, 0.85, 0.04, seed + k);
        for t in [-1.0f32, 1.0] {
            let a2 = ang + t * 1.25;
            let l2 = ll * 0.78;
            p.leaf(j, (j.0 + a2.sin() * l2, j.1 - a2.cos() * l2), l2 * 0.95, dark, vc, 0.85, 0.04, seed + k + 9);
        }
    }
    match extra {
        1 => {
            // flower trusses: a stalk out of a leaf axil and scarlet pea flowers along its end
            for k in 0..3 {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let (bx, by) = (64.0 + side * 4.0, 100.0 - k as f32 * 34.0);
                let tip = (bx + side * (22.0 + 8.0 * rnd(k, seed + 20)), by - 10.0 - 8.0 * rnd(k, seed + 21));
                p.stalk((bx, by), tip, 1.6, 1.2, 0x557f30, seed);
                for f in 0..6 {
                    let t = 0.45 + f as f32 * 0.11;
                    let c = (bx + (tip.0 - bx) * t + (rnd(f, seed + k) - 0.5) * 5.0, by + (tip.1 - by) * t + (rnd(f, seed + k + 3) - 0.5) * 5.0);
                    let col = if rnd(f, seed + k + 5) > 0.75 { 0xa01c16 } else { 0xe0321e };
                    p.blob(c, 3.2 + rnd(f, seed + k + 6) * 1.2, col, seed + f);
                }
            }
        }
        2 => {
            // pods hanging from the nodes: long, flat, slightly bent, pale green
            for k in 0..6 {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let (bx, by) = (64.0 + side * (5.0 + 8.0 * rnd(k, seed + 32)), 80.0 - k as f32 * 13.0);
                let l = 40.0 + 12.0 * rnd(k, seed + 30);
                let end = (bx + side * (4.0 + 6.0 * rnd(k, seed + 31)), (by + l).min(126.0));
                p.strap((bx, by), (bx + side * 8.0, by + l * 0.5), end, 6.0, 3.0, if k % 3 == 0 { 0x6a9c3a } else { 0x82b04a }, seed + k);
            }
        }
        _ => {}
    }
}

/// Sweet peas: grey-green paired leaflets and curling tendrils, and frilly flowers in pinks,
/// purples, salmon and white all up the card.
fn sweetpea(p: &mut Paint, seed: u32) {
    let mut prev = (64.0, 127.0);
    for k in 1..=8 {
        let (x, y) = (64.0 + ((k as f32 * 2.1).sin()) * 4.0, 127.0 - k as f32 * 15.5);
        p.stalk(prev, (x, y), 2.0, 1.6, 0x5a7c48, seed);
        prev = (x, y);
    }
    for k in 0..7 {
        let side = if k % 2 == 0 { -1.0 } else { 1.0 };
        let y = 116.0 - k as f32 * 15.0;
        for t in [0.0f32, 1.0] {
            let a = side * (0.9 + 0.35 * t);
            let l = 22.0 + 6.0 * rnd(k, seed + t as u32);
            p.leaf((64.0, y), (64.0 + a.sin() * l, y - a.cos() * l), l * 0.48, 0x5c7f4c, 0x9ab48a, 0.3, 0.0, seed + k);
        }
        // a tendril, curling
        p.strap((64.0, y - 4.0), (64.0 - side * 18.0, y - 18.0), (64.0 - side * 12.0, y - 26.0), 1.0, 0.8, 0x6a8c50, seed);
    }
    let cols = [0xe27aa6, 0x8c4aa2, 0xf2e6f0, 0xf09080, 0xc42a6a];
    for f in 0..14 {
        let c = (34.0 + rnd(f, seed + 40) * 60.0, 14.0 + rnd(f, seed + 41) * 92.0);
        let col = cols[(rnd(f, seed + 42) * 4.999) as usize];
        p.blob(c, 6.0 + rnd(f, seed + 43) * 2.0, col, seed + f);
        p.blob((c.0 + 4.0, c.1 + 4.0), 4.0, col, seed + f + 1);
    }
}

/// A cabbage's outer leaf, seen from above or the side: broad, round, blue-green with a waxy
/// bloom and pale veins fanning from a thick midrib.
fn cabbage(p: &mut Paint) {
    p.leaf((64.0, 126.0), (64.0, 6.0), 112.0, 0x5f8470, 0xb4ccb0, 0.95, 0.04, 51);
    p.stalk((64.0, 127.0), (64.0, 60.0), 7.0, 2.0, 0xb4ccb0, 52);
}

/// A rhubarb leaf: huge, crinkled and wavy-edged, dark glossy green, its veins running pale from
/// where the red stalk meets it.
fn rhubarb(p: &mut Paint) {
    p.leaf((64.0, 124.0), (64.0, 4.0), 122.0, 0x3a6424, 0x9ab470, 1.0, 0.12, 61);
    for a in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
        p.stalk((64.0, 122.0), (64.0 + a.sin() * 50.0, 122.0 - a.cos() * 60.0), 3.0, 1.0, 0x9ab470, 62);
    }
    // crinkles: a little height noise all over
    for y in 0..128 {
        for x in 0..128 {
            let i = (p.oy as usize + y) * SIZE + p.ox as usize + x;
            if p.im.a[i] > 0.5 {
                p.im.hg[i] += 0.25 * (nz(x as f32, y as f32, 3.0, 63) - 0.5);
            }
        }
    }
    p.stalk((64.0, 127.0), (64.0, 112.0), 6.0, 5.0, 0xa0303a, 64);
}

/// Onion sets in a row: four tufts of hollow blue-green leaves, some flopped over, over golden
/// bulbs half out of the soil.
fn onion(p: &mut Paint) {
    for t in 0..4u32 {
        let bx = 16.0 + t as f32 * 32.0;
        for k in 0..6u32 {
            let a = (k as f32 - 2.5) * 0.22 + (rnd(k, t) - 0.5) * 0.3;
            let l = 50.0 + 40.0 * rnd(k, t + 10);
            let flop = rnd(k, t + 20) > 0.75;
            let tip = if flop { (bx + a.signum() * l * 0.7, 127.0 - l * 0.45) } else { (bx + a.sin() * l, 122.0 - a.cos() * l) };
            let m = (bx + a.sin() * l * 0.4, 122.0 - l * 0.5);
            p.strap((bx, 122.0), m, tip, 3.4, 1.6, if k % 2 == 0 { 0x5c8a6c } else { 0x6a9672 }, t * 7 + k);
        }
        p.blob((bx, 122.0), 7.0, 0xc49a58, 71 + t);
    }
}

/// Leeks: three white shanks blanched up out of the soil, with flat blue-green leaves fanning
/// out of them in a plane.
fn leek(p: &mut Paint) {
    for t in 0..3u32 {
        let bx = 22.0 + t as f32 * 42.0;
        p.stalk((bx, 127.0), (bx, 100.0), 7.0, 6.0, 0x9cab88, 80 + t);
        for k in 0..6u32 {
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let y0 = 98.0 - k as f32 * 6.0;
            let l = 40.0 + 14.0 * rnd(k, t + 30);
            let a = side * (0.25 + 0.12 * k as f32);
            let tip = (bx + a.sin() * l * 1.3, y0 - a.cos() * l + if k < 2 { l * 0.3 } else { 0.0 });
            p.strap((bx, y0), (bx + a.sin() * l * 0.3, y0 - l * 0.6), tip, 6.0, 2.5, if k % 2 == 0 { 0x4c7a64 } else { 0x58866c }, t * 5 + k);
        }
    }
}

/// A potato plant: stems from the ridge fanning up, with pinnate leaves of rough ovate
/// leaflets, and a few white flowers with yellow eyes on top.
fn potato(p: &mut Paint) {
    for s in 0..6u32 {
        let a = (s as f32 - 2.5) * 0.32;
        let l = 70.0 + 30.0 * rnd(s, 90);
        let tip = (64.0 + a.sin() * l, 124.0 - a.cos() * l);
        p.stalk((64.0, 126.0), tip, 3.0, 1.8, 0x4f7432, 90 + s);
        for k in 0..4u32 {
            let t = 0.35 + k as f32 * 0.18;
            let at = (64.0 + (tip.0 - 64.0) * t, 126.0 + (tip.1 - 126.0) * t);
            for side in [-1.0f32, 1.0] {
                let b = a + side * 1.1;
                let ll = 15.0 + 6.0 * rnd(k, s + side as u32 + 3);
                p.leaf(at, (at.0 + b.sin() * ll, at.1 - b.cos() * ll), ll * 0.6, 0x45722c, 0x7ea456, 0.4, 0.03, s * 11 + k);
            }
        }
        p.leaf(tip, (tip.0 + a.sin() * 18.0, tip.1 - a.cos() * 18.0), 11.0, 0x4a782e, 0x7ea456, 0.4, 0.03, s);
    }
    for f in 0..5u32 {
        let c = (34.0 + rnd(f, 95) * 60.0, 22.0 + rnd(f, 96) * 30.0);
        p.blob(c, 4.0, 0xf0ece4, f);
        p.blob(c, 1.5, 0xe8c030, f + 1);
    }
}

/// A sunflower's head, face on: a brown disc of seeds in spirals, a ring of yellow petals.
fn sun_head(p: &mut Paint) {
    for k in 0..26u32 {
        let a = k as f32 / 26.0 * TAU + rnd(k, 100) * 0.1;
        let l = 56.0 + 6.0 * rnd(k, 101);
        p.leaf((64.0 + a.cos() * 26.0, 64.0 + a.sin() * 26.0), (64.0 + a.cos() * l, 64.0 + a.sin() * l), 12.0, if k % 3 == 0 { 0xe0a418 } else { 0xf2bc22 }, 0xf8d860, 0.2, 0.0, k);
    }
    for y in 0..128 {
        for x in 0..128 {
            let (dx, dy) = (x as f32 + 0.5 - 64.0, y as f32 + 0.5 - 64.0);
            let r = dx.hypot(dy);
            if r < 34.0 {
                // seeds in Fermat spirals: the golden angle
                let th = dy.atan2(dx);
                let s = ((r * 0.55).sqrt() * 9.0 + th * 3.0).sin() * ((r * 0.55).sqrt() * 9.0 - th * 5.0).sin();
                let c = if r < 9.0 { hx(0x5a4a1c) } else { mul(hx(0x4a2c14), 0.75 + 0.3 * s.abs()) };
                p.put(x, y, c, 0.5 + 0.2 * s);
            }
        }
    }
}

fn sun_leaf(p: &mut Paint) {
    p.leaf((64.0, 126.0), (64.0, 8.0), 100.0, 0x4a7a28, 0x8eb05a, 0.85, 0.03, 110);
}

/// Fruit-cage or butterfly netting: a square mesh of dark green twine, mostly holes.
fn net(p: &mut Paint) {
    for y in 0..128 {
        for x in 0..128 {
            let (fx, fy) = ((x as f32 / 7.0).fract(), (y as f32 / 7.0).fract());
            if fx < 0.23 || fy < 0.23 {
                p.put(x, y, mul(hx(0x2c5a36), 0.85 + 0.3 * h2(x, y, 120)), 0.6);
            }
        }
    }
}

/// Old carpet laid on the paths to keep the weeds down: a faded patterned rug in the soil's
/// mud. `b` is the other one, a brown cord.
fn carpet(p: &mut Paint, b: bool) {
    for y in 0..128 {
        for x in 0..128 {
            let (u, v) = (x as f32 / 128.0, y as f32 / 128.0);
            let mud = fbm(u, v, 4, 3, 130 + b as u32);
            let c = if b {
                mul(hx(0x6a5038), 0.8 + 0.25 * ((x % 4) as f32 / 3.0))
            } else {
                // a border and a swirl of 70s pattern in reds and ochre
                let border = !(10..118).contains(&x) || !(10..118).contains(&y);
                let sw = ((u * 9.0 + (v * 7.0).sin() * 1.5).sin() * (v * 9.0 + (u * 6.0).cos() * 1.5).sin()).abs();
                if border { hx(0x3a2418) } else if sw > 0.7 { hx(0xb07a3a) } else if sw > 0.35 { hx(0x7a2a22) } else { hx(0x4a1c18) }
            };
            let c = mix3(c, hx(0x4a3a2a), ((mud - 0.45) * 2.2).clamp(0.0, 0.8));
            p.put(x, y, mul(c, 0.8 + 0.25 * h2(x, y, 131)), 0.5 + 0.2 * mud);
        }
    }
}

/// Weeds and grass at the edge of a bed: thin blades and a dandelion or two.
fn weeds(p: &mut Paint) {
    for k in 0..26u32 {
        let x = 6.0 + rnd(k, 140) * 116.0;
        let l = 20.0 + rnd(k, 141) * 50.0;
        let a = (rnd(k, 142) - 0.5) * 0.8;
        p.strap((x, 127.0), (x + a * l * 0.3, 127.0 - l * 0.6), (x + a * l, 127.0 - l), 2.6, 0.8, if k % 3 == 0 { 0x6a8a3a } else { 0x4e7a2e }, k);
    }
    for k in 0..3u32 {
        let x = 20.0 + k as f32 * 40.0;
        p.leaf((x, 127.0), (x - 22.0, 112.0), 9.0, 0x4a7a2a, 0x7a9a4a, 0.2, 0.2, k);
        p.leaf((x, 127.0), (x + 22.0, 114.0), 9.0, 0x4a7a2a, 0x7a9a4a, 0.2, 0.2, k + 5);
        p.stalk((x, 125.0), (x + 2.0, 92.0), 1.6, 1.4, 0x6a8a3a, k);
        p.blob((x + 2.0, 90.0), 5.0, 0xe8c020, k);
    }
}

/// The atlas (`T_ALLOT`).
pub(crate) fn allot_atlas() -> TexOut {
    let mut im = Img::new(SIZE, SIZE);
    for i in 0..SIZE * SIZE {
        im.c[i] = hx(0x3e6026);
        im.a[i] = 0.0;
    }
    let mut p = Paint { im, ox: 0.0, oy: 0.0 };
    for (c, extra, seed) in [(BEAN, 0u8, 1u32), (BEAN_FLOWER, 1, 2), (BEAN_POD, 2, 3)] {
        p.at(c);
        bean(&mut p, extra, seed);
    }
    p.at(SWEETPEA);
    sweetpea(&mut p, 4);
    p.at(CABBAGE);
    cabbage(&mut p);
    p.at(RHUBARB);
    rhubarb(&mut p);
    p.at(ONION);
    onion(&mut p);
    p.at(LEEK);
    leek(&mut p);
    p.at(POTATO);
    potato(&mut p);
    p.at(SUN_HEAD);
    sun_head(&mut p);
    p.at(SUN_LEAF);
    sun_leaf(&mut p);
    p.at(NET);
    net(&mut p);
    p.at(CARPET);
    carpet(&mut p, false);
    p.at(CARPET_B);
    carpet(&mut p, true);
    p.at(WEEDS);
    weeds(&mut p);
    p.at(SWATCHES);
    for (s, col) in SWATCH_COLS.iter().enumerate() {
        let (x0, y0) = ((s % 4) as i32 * 32, (s / 4) as i32 * 32);
        for y in y0..y0 + 32 {
            for x in x0..x0 + 32 {
                p.put(x, y, mul(hx(*col), 0.95 + 0.08 * h2(x, y, 150)), 0.5);
            }
        }
    }
    let mut o = out(&p.im, 1.2, false, 0.86);
    o.alpha = true;
    o
}

/// Allotment soil (`T_SOIL`, tiling, 2.5 m): dug-over dark loam in crumbly clods, darker in the
/// hollows between them, with grit and the odd pale stone, a bit of old straw and a seedling weed.
pub(crate) fn soil_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 160);
        // clods: cells of a coarse noise, each a little lighter on top, dark in the cracks
        let clod = fbm(u, v, 18, 3, 161);
        let fine = fbm(u, v, 40, 2, 162);
        let big = fbm(u, v, 3, 3, 163);
        let crack = ((clod - 0.5).abs() < 0.018) as i32 as f32;
        let mut c = mul(mix3(hx(0x3a2a1c), hx(0x5e4630), big * 0.7 + clod * 0.5), 0.78 + 0.25 * fine + 0.1 * g);
        c = mix3(c, hx(0x2a1e14), crack * 0.45);
        let s = h2((x / 3.0) as i32, (y / 3.0) as i32, 164);
        if s > 0.996 {
            c = mix3(hx(0x6e665a), hx(0x8a8274), g);
        } else if s < 0.002 {
            c = hx(0x8a7848);
        } else if s < 0.004 {
            c = hx(0x4e7a2a);
        }
        (c, 0.3 + 0.5 * clod + 0.15 * fine - 0.15 * crack)
    });
    out(&im, 4.0, true, 0.95)
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// Each plant's card is cut out round it with its foot at the bottom, the colour under what
    /// is cut away is the mid leaf green (so the edges do not darken in the mips), the swatches
    /// are their colours, and no cell reaches into another.
    #[test]
    fn every_card_of_the_allotment_atlas_is_cut_out_round_its_plant() {
        let o = allot_atlas();
        assert_eq!((o.w, o.h, o.alpha), (SIZE as u32, SIZE as u32, true));
        for c in [BEAN, BEAN_FLOWER, BEAN_POD, SWEETPEA, CABBAGE, RHUBARB, ONION, LEEK, POTATO, SUN_HEAD, SUN_LEAF, NET, WEEDS] {
            let r = cell_uv(c);
            let k = opaque(&o, r);
            assert!((0.02..0.97).contains(&k), "card {:?}: {:.2} of it solid", c, k);
            assert!(spread(&o, r) > 0.02, "card {:?} is one flat colour", c);
        }
        // (the old carpets laid over a plot are a solid sheet)
        for c in [CARPET, CARPET_B] {
            assert!(opaque(&o, cell_uv(c)) > 0.5 && spread(&o, cell_uv(c)) > 0.02, "carpet {:?}", c);
        }
        // the low plants: more of them at the foot of the card than along its top (the beans
        // and sweet peas climb their canes to the top)
        for c in [ONION, LEEK, POTATO, WEEDS] {
            let r = cell_uv(c);
            let (low, top) = (opaque(&o, (r.0, (r.1 + r.3) / 2.0, r.2, r.3)), opaque(&o, (r.0, r.1, r.2, r.1 + 0.01)));
            assert!(low > top, "card {:?} stands on its head", c);
        }
        let leaf = hex(0x3e6026);
        let cut: Vec<usize> = (0..o.rgba.len() / 4).filter(|i| o.rgba[i * 4 + 3] < 128).collect();
        assert!(cut.iter().all(|i| dist(rgb(&o.rgba, *i), leaf) < 0.02), "a cut-away texel that is not leaf green");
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

    /// The soil repeats without a seam either way.
    #[test]
    fn the_soil_tiles_without_a_seam() {
        let (a, b) = seams(&soil_tile());
        assert!(a < 1.6 && b < 1.6, "seams {a:.2} across, {b:.2} down");
    }
}
