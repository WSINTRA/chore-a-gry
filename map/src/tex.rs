//! Procedural textures: everything the town is painted with is generated here. `tools/maps`
//! bakes them (`gen.rs`) into the compressed files the WebGPU client downloads, so it generates
//! at start-up only what is not baked; re-run it after changing a texture or adding one (the test
//! `the_baked_textures_are_what_generate_makes` fails until you do).
//!
//! Two kinds of texture are produced:
//! * tiling surfaces (brick, tarmac, slate ...) that repeat by the metre, and
//! * facade atlases, where each slot is one complete building bay (a terrace front, a shopfront ...).
//!
//! Every texture gets a normal map derived from a painted height field, and optionally an emission map.
use crate::math::{hash, mix3};
use std::f32::consts::{PI, TAU};

pub(crate) mod allot;
mod dial;
mod softtrees;
/// The soft clocks' small seconds dial: its middle (b of the face's unit disc) and radius.
pub use dial::SUB as DIAL_SUB;
pub(crate) mod decals;
mod fronts;
pub(crate) mod garage;
mod limestone;
pub(crate) mod newbuild;
pub(crate) mod hedge;
mod superstore;
pub(crate) mod townhall;
pub(crate) mod verge;
mod works;
pub(crate) use superstore::{KIT_ALU, KIT_AUTO, KIT_M, KIT_MAT, KIT_MIND, KIT_SENSOR, KIT_STRIP, KIT_TRANSOM, LOBBY_M};

pub(crate) type C3 = [f32; 3];

pub fn hx(hex: u32) -> C3 {
    [((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0]
}
/// A colour darkened (or lightened) by `k`, as 0xRRGGBB.
pub(crate) fn shade(hex: u32, k: f32) -> u32 {
    let c = mul(hx(hex), k);
    ((c[0].clamp(0.0, 1.0) * 255.0) as u32) << 16 | ((c[1].clamp(0.0, 1.0) * 255.0) as u32) << 8 | (c[2].clamp(0.0, 1.0) * 255.0) as u32
}
pub(crate) fn mul(a: C3, k: f32) -> C3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn h2(x: i32, y: i32, s: u32) -> f32 {
    (hash(x, y, s) & 0xffff) as f32 / 65535.0
}

/// Value noise that repeats every (px, py) lattice cells.
fn vnoise(x: f32, y: f32, px: i32, py: i32, s: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (fx, fy) = (x - xi, y - yi);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (xi, yi) = (xi as i32, yi as i32);
    let g = |i: i32, j: i32| h2(i.rem_euclid(px), j.rem_euclid(py), s);
    let a = g(xi, yi) + (g(xi + 1, yi) - g(xi, yi)) * sx;
    let b = g(xi, yi + 1) + (g(xi + 1, yi + 1) - g(xi, yi + 1)) * sx;
    a + (b - a) * sy
}

/// Tileable fractal noise over the unit square; `f` lattice cells across at the first octave.
pub(crate) fn fbm(u: f32, v: f32, f: i32, oct: u32, s: u32) -> f32 {
    let (mut a, mut t, mut fr, mut n) = (0.5, 0.0, f, 0.0);
    for o in 0..oct {
        t += a * vnoise(u * fr as f32, v * fr as f32, fr, fr, s + o);
        n += a;
        a *= 0.5;
        fr *= 2;
    }
    t / n
}

/// Non-tiling fractal noise in pixel space.
fn nz(x: f32, y: f32, scale: f32, s: u32) -> f32 {
    let (u, v) = (x / scale, y / scale);
    (vnoise(u, v, 1 << 14, 1 << 14, s) * 0.5 + vnoise(u * 2.0, v * 2.0, 1 << 14, 1 << 14, s + 1) * 0.3 + vnoise(u * 4.0, v * 4.0, 1 << 14, 1 << 14, s + 2) * 0.2).clamp(0.0, 1.0)
}

pub(crate) struct Img {
    pub(crate) w: usize,
    pub(crate) h: usize,
    pub(crate) c: Vec<C3>,
    pub(crate) hg: Vec<f32>,
    pub(crate) a: Vec<f32>,
    pub(crate) em: Vec<C3>,
    pub(crate) has_em: bool,
    /// Roughness per texel where it differs from the texture's uniform value (0 = the uniform
    /// value, else roughness x 255): window glass, damp patches. Empty when nothing differs.
    pub(crate) rg: Vec<u8>,
}

impl Img {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, c: vec![[0.5; 3]; w * h], hg: vec![0.5; w * h], a: vec![1.0; w * h], em: vec![], has_em: false, rg: vec![] }
    }
    fn with_em(mut self) -> Self {
        self.em = vec![[0.0; 3]; self.w * self.h];
        self.has_em = true;
        self
    }
    #[inline]
    fn idx(&self, x: i32, y: i32) -> usize {
        y.rem_euclid(self.h as i32) as usize * self.w + x.rem_euclid(self.w as i32) as usize
    }
    /// Fills a pixel rectangle; the closure gets pixel-centre coordinates.
    pub fn fill(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, mut f: impl FnMut(f32, f32) -> (C3, f32)) {
        for y in y0.round() as i32..y1.round() as i32 {
            for x in x0.round() as i32..x1.round() as i32 {
                let (c, h) = f(x as f32 + 0.5, y as f32 + 0.5);
                let i = self.idx(x, y);
                self.c[i] = c;
                self.hg[i] = h;
            }
        }
    }
    pub fn tint(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, f: impl Fn(f32, f32) -> f32) {
        for y in y0.round() as i32..y1.round() as i32 {
            for x in x0.round() as i32..x1.round() as i32 {
                let k = f(x as f32 + 0.5, y as f32 + 0.5);
                let i = self.idx(x, y);
                self.c[i] = mul(self.c[i], k);
            }
        }
    }
    /// Gives a pixel rectangle a roughness of its own.
    pub fn gloss(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, rough: f32) {
        if self.rg.is_empty() {
            self.rg = vec![0; self.w * self.h];
        }
        let r = (rough.clamp(0.0, 1.0) * 255.0).max(1.0) as u8;
        for y in y0.round() as i32..y1.round() as i32 {
            for x in x0.round() as i32..x1.round() as i32 {
                let i = self.idx(x, y);
                self.rg[i] = r;
            }
        }
    }
    pub fn glow(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, k: f32) {
        if !self.has_em {
            return;
        }
        for y in y0.round() as i32..y1.round() as i32 {
            for x in x0.round() as i32..x1.round() as i32 {
                let i = self.idx(x, y);
                self.em[i] = mul(self.c[i], k);
            }
        }
    }
    fn disc(&mut self, cx: f32, cy: f32, r: f32, c: C3, h: f32, em: f32) {
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
                if dx * dx + dy * dy <= r * r {
                    let i = self.idx(x, y);
                    self.c[i] = c;
                    self.hg[i] = h;
                    if self.has_em {
                        self.em[i] = mul(c, em);
                    }
                }
            }
        }
    }

    fn rgba(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(self.w * self.h * 4);
        for i in 0..self.w * self.h {
            for k in 0..3 {
                b.push((self.c[i][k].clamp(0.0, 1.0) * 255.0) as u8);
            }
            b.push((self.a[i].clamp(0.0, 1.0) * 255.0) as u8);
        }
        b
    }
    fn em_rgba(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(self.w * self.h * 4);
        for i in 0..self.w * self.h {
            for k in 0..3 {
                b.push((self.em[i][k].clamp(0.0, 1.0) * 255.0) as u8);
            }
            b.push(255);
        }
        b
    }
    /// Normal map from the height field. `wrap` selects tiling or clamped sampling at the edges.
    fn normal_rgba(&self, strength: f32, wrap: bool) -> Vec<u8> {
        let (w, h) = (self.w as i32, self.h as i32);
        let at = |x: i32, y: i32| {
            let (x, y) = if wrap { (x.rem_euclid(w), y.rem_euclid(h)) } else { (x.clamp(0, w - 1), y.clamp(0, h - 1)) };
            self.hg[(y * w + x) as usize]
        };
        let mut b = Vec::with_capacity(self.w * self.h * 4);
        for y in 0..h {
            for x in 0..w {
                let dx = (at(x + 1, y) - at(x - 1, y)) * strength;
                let dy = (at(x, y + 1) - at(x, y - 1)) * strength;
                let l = (dx * dx + dy * dy + 1.0).sqrt();
                b.push(((-dx / l) * 127.0 + 128.0) as u8);
                b.push(((-dy / l) * 127.0 + 128.0) as u8);
                b.push(((1.0 / l) * 127.0 + 128.0) as u8);
                b.push(255);
            }
        }
        b
    }
}

/// Raw output of one generated texture.
pub struct TexOut {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
    pub normal: Option<Vec<u8>>,
    pub emission: Option<Vec<u8>>,
    /// Uniform roughness (1 = matt).
    pub rough: f32,
    pub alpha: bool,
    /// One byte per texel where some texels have a roughness of their own (window glass, damp
    /// tarmac): 0 = `rough`, else roughness x 255. Only the WebGPU client reads it.
    pub rough_map: Option<Vec<u8>>,
}

fn out(im: &Img, nstr: f32, wrap: bool, rough: f32) -> TexOut {
    TexOut {
        w: im.w as u32,
        h: im.h as u32,
        rgba: im.rgba(),
        normal: (nstr > 0.0).then(|| im.normal_rgba(nstr, wrap)),
        emission: im.has_em.then(|| im.em_rgba()),
        rough,
        alpha: false,
        rough_map: (!im.rg.is_empty()).then(|| im.rg.clone()),
    }
}

// ---------------------------------------------------------------------------------------------
// Surface materials (functions of pixel position)
// ---------------------------------------------------------------------------------------------

pub(crate) struct BrickPal {
    pub(crate) a: u32,
    pub(crate) b: u32,
    pub(crate) dark: u32,
    pub(crate) light: u32,
    pub(crate) mortar: u32,
}
pub(crate) const BRICK_RED: BrickPal = BrickPal { a: 0x8a4633, b: 0xa55a41, dark: 0x5e3227, light: 0xbd8262, mortar: 0x9a9284 };
pub(crate) const BRICK_SOOT: BrickPal = BrickPal { a: 0x6e4234, b: 0x83503d, dark: 0x45302a, light: 0x95705a, mortar: 0x7b756b };
pub(crate) const BRICK_BUFF: BrickPal = BrickPal { a: 0xb49a72, b: 0xc4ab82, dark: 0x8e7654, light: 0xd4c09c, mortar: 0xa39c8c };
pub(crate) const BRICK_LBC: BrickPal = BrickPal { a: 0x9b5f48, b: 0xb0704f, dark: 0x7c4a3a, light: 0xc48d68, mortar: 0xa8a092 };

/// Stretcher-bond brickwork. (sx, sy) = pixels per metre; (wc, wr) = wrap counts for tiling (0 = none).
fn brick_at(x: f32, y: f32, sx: f32, sy: f32, p: &BrickPal, wc: i32, wr: i32, seed: u32) -> (C3, f32) {
    let (bw, bh) = (0.225 * sx, 0.075 * sy);
    let row = (y / bh).floor();
    let fy = y - row * bh;
    let bx = x / bw + if (row as i32) & 1 == 1 { 0.5 } else { 0.0 };
    let col = bx.floor();
    let fx = (bx - col) * bw;
    let (mx, my) = ((0.012 * sx).max(1.0), (0.012 * sy).max(1.0));
    let g = h2(x as i32, y as i32, seed + 2);
    if fx < mx || fy < my {
        return (mul(hx(p.mortar), 0.88 + 0.2 * g), 0.36 + 0.05 * g);
    }
    let (mut ci, mut ri) = (col as i32, row as i32);
    if wc > 0 {
        ci = ci.rem_euclid(wc);
    }
    if wr > 0 {
        ri = ri.rem_euclid(wr);
    }
    let (r, r2) = (h2(ci, ri, seed), h2(ci, ri, seed + 1));
    let mut c = mix3(hx(p.a), hx(p.b), r);
    if r2 > 0.86 {
        c = mix3(c, hx(p.dark), 0.75);
    } else if r2 < 0.09 {
        c = mix3(c, hx(p.light), 0.7);
    }
    c = mul(c, 0.86 + 0.26 * g);
    let e = (fx - mx).min(bw - fx).min(fy - my).min(bh - fy);
    (c, 0.5 + 0.08 * (e / 1.5).min(1.0) + 0.05 * g + 0.03 * r)
}

fn pebble_at(x: f32, y: f32, base: C3, seed: u32) -> (C3, f32) {
    let r = h2(x as i32, y as i32, seed);
    let r2 = h2((x * 0.5) as i32, (y * 0.5) as i32, seed + 5);
    let mut c = mul(base, 0.8 + 0.3 * r2);
    if r > 0.9 {
        c = mul(c, 0.62);
    } else if r < 0.1 {
        c = mix3(c, [0.95, 0.93, 0.88], 0.5);
    } else if r > 0.8 {
        c = mix3(c, hx(0x8a6f58), 0.35);
    }
    (c, 0.42 + 0.3 * r2 + 0.2 * r)
}

fn render_at(x: f32, y: f32, base: C3, seed: u32) -> (C3, f32) {
    let n = nz(x, y, 40.0, seed);
    let g = h2(x as i32, y as i32, seed + 3);
    (mul(base, 0.9 + 0.14 * n + 0.05 * g), 0.5 + 0.03 * g)
}

fn concrete_at(x: f32, y: f32, seed: u32) -> (C3, f32) {
    let n = nz(x, y, 50.0, seed);
    let g = h2(x as i32, y as i32, seed + 3);
    let streak = nz(x * 6.0, y * 0.25, 30.0, seed + 9);
    let c = mul(hx(0x9c9a92), 0.72 + 0.3 * n + 0.08 * g - 0.16 * (streak - 0.5).max(0.0));
    (c, 0.5 + 0.06 * g)
}

// ---------------------------------------------------------------------------------------------
// 5x7 sign-writing font
// ---------------------------------------------------------------------------------------------

const FONT: [[u8; 7]; 27] = [
    [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
    [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
    [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
    [0x1E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1E],
    [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
    [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
    [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
    [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
    [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
    [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0C],
    [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
    [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
    [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
    [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
    [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
    [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
    [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
    [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
    [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
    [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
    [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
    [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
    [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
    [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
    [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
    [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
    [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D],
];

/// The rows of a letter, digit or mark (bit 4 is the left-hand pixel).
pub fn glyph_rows(ch: char) -> Option<[u8; 7]> {
    glyph(ch).copied()
}

fn glyph(ch: char) -> Option<&'static [u8; 7]> {
    match ch {
        'A'..='Z' => Some(&FONT[ch as usize - 'A' as usize]),
        '&' => Some(&FONT[26]),
        'a'..='z' => Some(&FONT_LOWER[ch as usize - 'a' as usize]),
        '0'..='9' => Some(&FONT_DIGITS[ch as usize - '0' as usize]),
        '\'' | '\u{2019}' => Some(&FONT_MARKS[0]),
        '-' => Some(&FONT_MARKS[1]),
        '.' => Some(&FONT_MARKS[2]),
        ',' => Some(&FONT_MARKS[3]),
        '/' => Some(&FONT_MARKS[4]),
        ':' => Some(&FONT_MARKS[5]),
        '\u{a3}' => Some(&FONT_MARKS[6]),
        _ => None,
    }
}

/// Lower case for the same 5 x 7 cell: ascenders use the top two rows, and letters with a tail
/// (g j p q y) are drawn raised so that they keep to the seven rows.
const FONT_LOWER: [[u8; 7]; 26] = [
    [0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F],
    [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x1E],
    [0x00, 0x00, 0x0E, 0x10, 0x10, 0x11, 0x0E],
    [0x01, 0x01, 0x0D, 0x13, 0x11, 0x11, 0x0F],
    [0x00, 0x00, 0x0E, 0x11, 0x1F, 0x10, 0x0E],
    [0x06, 0x09, 0x08, 0x1C, 0x08, 0x08, 0x08],
    [0x00, 0x0F, 0x11, 0x11, 0x0F, 0x01, 0x0E],
    [0x10, 0x10, 0x16, 0x19, 0x11, 0x11, 0x11],
    [0x04, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E],
    [0x02, 0x00, 0x06, 0x02, 0x02, 0x12, 0x0C],
    [0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12],
    [0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
    [0x00, 0x00, 0x1A, 0x15, 0x15, 0x11, 0x11],
    [0x00, 0x00, 0x16, 0x19, 0x11, 0x11, 0x11],
    [0x00, 0x00, 0x0E, 0x11, 0x11, 0x11, 0x0E],
    // p: the shoulder and bowl over four rows (as `b`'s, turned over) and the stem on below it
    // (it was two full-width bars round a one-pixel bowl over a two-row stem, which read as an
    // `f`: "The Shif Launch")
    [0x00, 0x00, 0x16, 0x19, 0x11, 0x1E, 0x10],
    // q: `p` turned over, a full bowl over three rows and the stem on below it (it was a
    // one-row bowl squeezed over a two-row stem)
    [0x00, 0x00, 0x0D, 0x13, 0x11, 0x0F, 0x01],
    [0x00, 0x00, 0x16, 0x19, 0x10, 0x10, 0x10],
    [0x00, 0x00, 0x0E, 0x10, 0x0E, 0x01, 0x1E],
    [0x08, 0x08, 0x1C, 0x08, 0x08, 0x09, 0x06],
    [0x00, 0x00, 0x11, 0x11, 0x11, 0x13, 0x0D],
    [0x00, 0x00, 0x11, 0x11, 0x11, 0x0A, 0x04],
    [0x00, 0x00, 0x11, 0x11, 0x15, 0x15, 0x0A],
    [0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11],
    [0x00, 0x00, 0x11, 0x11, 0x0F, 0x01, 0x0E],
    [0x00, 0x00, 0x1F, 0x02, 0x04, 0x08, 0x1F],
];
const FONT_DIGITS: [[u8; 7]; 10] = [
    [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
    [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
    [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
    [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
    [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
    [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
    [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
    [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
    [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
    [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
];
/// Apostrophe, hyphen, full stop, comma, stroke, colon, pound sign.
const FONT_MARKS: [[u8; 7]; 7] = [
    [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x0E, 0x00, 0x00, 0x00],
    [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
    [0x00, 0x00, 0x00, 0x00, 0x0C, 0x04, 0x08],
    [0x01, 0x02, 0x02, 0x04, 0x08, 0x08, 0x10],
    [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
    [0x06, 0x09, 0x08, 0x1E, 0x08, 0x08, 0x1F],
];

// ---------------------------------------------------------------------------------------------
// Facade painter: works in metres inside one atlas slot
// ---------------------------------------------------------------------------------------------

struct P<'a> {
    im: &'a mut Img,
    ox: f32,
    oy: f32,
    sx: f32,
    sy: f32,
    wm: f32,
    hm: f32,
    seed: u32,
}

#[derive(Clone, Copy)]
struct Win {
    frame: u32,
    /// vertical / horizontal glazing bar positions (fractions)
    vb: &'static [f32],
    hb: &'static [f32],
    net: bool,
    lit: bool,
    lintel: u32,
    sill: u32,
    blind: u32,
}
const SASH: Win = Win { frame: 0xe9e6dc, vb: &[], hb: &[0.5], net: false, lit: false, lintel: 0xb9ae98, sill: 0xb9ae98, blind: 0 };
const UPVC: Win = Win { frame: 0xf2f2ee, vb: &[0.5], hb: &[0.3], net: true, lit: false, lintel: 0, sill: 0xe2e0d8, blind: 0 };
const UPVC3: Win = Win { frame: 0xf2f2ee, vb: &[0.333, 0.667], hb: &[0.3], net: true, lit: false, lintel: 0, sill: 0xe2e0d8, blind: 0 };

impl<'a> P<'a> {
    fn px(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x * self.sx, self.oy + y * self.sy)
    }
    fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, f: impl FnMut(f32, f32) -> (C3, f32)) {
        let (x0, y0) = self.px(x.max(0.0), y.max(0.0));
        let (x1, y1) = self.px((x + w).min(self.wm), (y + h).min(self.hm));
        self.im.fill(x0, y0, x1, y1, f);
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, c: u32, hg: f32) {
        let (col, seed) = (hx(c), self.seed);
        self.fill(x, y, w, h, |px, py| (mul(col, 0.94 + 0.1 * h2(px as i32, py as i32, seed + 77)), hg));
    }
    fn shade(&mut self, x: f32, y: f32, w: f32, h: f32, k: f32) {
        let (x0, y0) = self.px(x.max(0.0), y.max(0.0));
        let (x1, y1) = self.px((x + w).min(self.wm), (y + h).min(self.hm));
        self.im.tint(x0, y0, x1, y1, |_, _| k);
    }
    fn glow(&mut self, x: f32, y: f32, w: f32, h: f32, k: f32) {
        let (x0, y0) = self.px(x.max(0.0), y.max(0.0));
        let (x1, y1) = self.px((x + w).min(self.wm), (y + h).min(self.hm));
        self.im.glow(x0, y0, x1, y1, k);
    }
    fn brick(&mut self, x: f32, y: f32, w: f32, h: f32, p: &BrickPal) {
        let (sx, sy, seed, ox, oy) = (self.sx, self.sy, self.seed, self.ox, self.oy);
        self.fill(x, y, w, h, |px, py| brick_at(px - ox, py - oy, sx, sy, p, 0, 0, seed));
    }
    fn pebble(&mut self, x: f32, y: f32, w: f32, h: f32, base: u32) {
        let (seed, b) = (self.seed, hx(base));
        self.fill(x, y, w, h, |px, py| pebble_at(px, py, b, seed));
    }
    fn render(&mut self, x: f32, y: f32, w: f32, h: f32, base: u32) {
        let (seed, b) = (self.seed, hx(base));
        self.fill(x, y, w, h, |px, py| render_at(px, py, b, seed));
    }
    fn concrete(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let seed = self.seed;
        self.fill(x, y, w, h, |px, py| concrete_at(px, py, seed));
    }
    /// Vertical corrugated cladding.
    fn corrug(&mut self, x: f32, y: f32, w: f32, h: f32, base: u32, horiz: bool) {
        let (seed, b, sx, sy) = (self.seed, hx(base), self.sx, self.sy);
        self.fill(x, y, w, h, |px, py| {
            let t = if horiz { py / sy / 0.09 } else { px / sx / 0.16 };
            let s = (t * TAU).sin();
            let n = nz(px, py, 60.0, seed + 4);
            (mul(b, 0.78 + 0.12 * s + 0.16 * n), 0.5 + 0.2 * s)
        });
    }

    fn glass(&mut self, x: f32, y: f32, w: f32, h: f32, o: &Win, wseed: u32) {
        let (x0, y0) = self.px(x, y);
        let (ph, pw) = (h * self.sy, w * self.sx);
        let seed = self.seed + wseed;
        let (net, lit, blind) = (o.net, o.lit, o.blind);
        self.fill(x, y, w, h, |px, py| {
            let (u, v) = ((px - x0) / pw, (py - y0) / ph);
            let sky = nz(px, py, 28.0, seed);
            let mut c = mix3(hx(0x93a6b6), hx(0x1c252d), v.powf(0.6));
            c = mix3(c, hx(0xc8d2d8), (sky - 0.55).max(0.0) * 1.2 * (1.0 - v));
            if lit {
                let cur = (u - 0.5).abs() * 2.0;
                c = mul(hx(0xf2cf96), 0.7 + 0.3 * sky);
                if cur > 0.66 {
                    c = mul(hx(0xb08a6a), 0.75 + 0.2 * ((px * 0.9).sin()));
                }
                if v > 0.55 && (u - 0.4).abs() < 0.12 {
                    c = mul(c, 0.55);
                }
            } else if blind != 0 {
                c = mul(hx(blind), 0.8 + 0.1 * ((py * 1.4).sin()));
            } else if net {
                let fold = 0.78 + 0.2 * (px * 1.1).sin();
                let scallop = 0.9 + 0.06 * (u * 18.0).sin();
                if v < scallop {
                    c = mix3(c, mul(hx(0xdcd9cf), fold), 0.72);
                }
            }
            (c, 0.3)
        });
        // panes are the one polished thing on a house front
        let (gx1, gy1) = self.px((x + w).min(self.wm), (y + h).min(self.hm));
        let (gx0, gy0) = self.px(x.max(0.0), y.max(0.0));
        self.im.gloss(gx0, gy0, gx1, gy1, if net || blind != 0 { 0.12 } else { 0.07 });
        if lit {
            self.glow(x, y, w, h, 0.55);
        }
    }

    fn window(&mut self, x: f32, y: f32, w: f32, h: f32, o: &Win, wseed: u32) {
        if o.lintel != 0 {
            self.rect(x - 0.12, y - 0.22, w + 0.24, 0.22, o.lintel, 0.62);
        }
        self.rect(x - 0.03, y - 0.03, w + 0.06, h + 0.06, 0x2a2622, 0.3);
        self.rect(x, y, w, h, o.frame, 0.6);
        let ft = 0.055;
        self.glass(x + ft, y + ft, w - 2.0 * ft, h - 2.0 * ft, o, wseed);
        for &v in o.vb {
            self.rect(x + w * v - 0.025, y, 0.05, h, o.frame, 0.6);
        }
        for &hb in o.hb {
            self.rect(x, y + h * hb - 0.025, w, 0.05, o.frame, 0.6);
        }
        if o.sill != 0 {
            self.rect(x - 0.1, y + h, w + 0.2, 0.09, o.sill, 0.8);
            self.shade(x - 0.1, y + h + 0.09, w + 0.2, 0.1, 0.72);
        }
    }

    fn door(&mut self, x: f32, y: f32, w: f32, h: f32, col: u32, fan: f32, surround: u32, upvc: bool) {
        self.rect(x - 0.1, y - fan - 0.1, w + 0.2, h + fan + 0.1, surround, 0.62);
        if fan > 0.0 {
            let o = Win { lit: self.seed % 3 == 0, ..SASH };
            self.glass(x + 0.04, y - fan, w - 0.08, fan - 0.05, &o, 91);
        }
        self.rect(x, y, w, h, col, 0.48);
        let dark = |c: u32| {
            let v = hx(c);
            (((v[0] * 0.72 * 255.0) as u32) << 16) | (((v[1] * 0.72 * 255.0) as u32) << 8) | (v[2] * 0.72 * 255.0) as u32
        };
        if upvc {
            // two glazed slots
            for k in 0..2 {
                let o = Win { net: false, ..UPVC };
                self.glass(x + 0.14 + k as f32 * (w - 0.28) * 0.52, y + 0.22, (w - 0.28) * 0.44, h * 0.38, &o, 50 + k);
            }
            self.rect(x + 0.12, y + h * 0.62, w - 0.24, h * 0.3, dark(col), 0.44);
        } else {
            for r in 0..3 {
                for k in 0..2 {
                    let (pw, ph) = ((w - 0.3) / 2.0, if r == 1 { h * 0.34 } else { h * 0.2 });
                    let py = y + 0.12 + [0.0, h * 0.24, h * 0.62][r];
                    let pxm = x + 0.1 + k as f32 * (pw + 0.1);
                    self.rect(pxm, py, pw, ph, dark(col), 0.42);
                    self.rect(pxm + 0.035, py + 0.035, pw - 0.07, ph - 0.07, col, 0.47);
                }
            }
        }
        self.rect(x + w * 0.3, y + h * 0.52, w * 0.4, 0.05, 0xb59a4a, 0.56);
        self.rect(x + w - 0.16, y + h * 0.5, 0.07, 0.1, 0xc2a85a, 0.6);
        self.rect(x - 0.15, y + h, w + 0.3, 0.2, 0xa9a294, 0.78);
    }

    /// Sign lettering centred in a box (metres). Returns nothing; glows if `em` > 0.
    fn text(&mut self, s: &str, cx: f32, cy: f32, max_w: f32, max_h: f32, col: u32, em: f32) {
        let n = s.chars().count() as f32;
        let dot = ((max_w * self.sx) / (n * 6.0 - 1.0)).min(max_h * self.sy / 7.0).floor().max(1.0);
        let (x0, y0) = self.px(cx, cy);
        let (sx0, sy0) = (x0 - (n * 6.0 - 1.0) * dot / 2.0, y0 - 3.5 * dot);
        let c = hx(col);
        for (i, ch) in s.chars().enumerate() {
            let Some(g) = glyph(ch) else { continue };
            for (r, bits) in g.iter().enumerate() {
                for b in 0..5 {
                    if bits & (0x10 >> b) != 0 {
                        let (gx, gy) = (sx0 + (i as f32 * 6.0 + b as f32) * dot, sy0 + r as f32 * dot);
                        self.im.fill(gx, gy, gx + dot, gy + dot, |_, _| (c, 0.66));
                        if em > 0.0 {
                            self.im.glow(gx, gy, gx + dot, gy + dot, em);
                        }
                    }
                }
            }
        }
    }

    /// Spray-can bubble lettering.
    fn tag(&mut self, s: &str, x: f32, y: f32, hgt: f32, fill: u32, outline: u32) {
        let dot = hgt * self.sy / 7.0;
        let (x0, y0) = self.px(x, y);
        for pass in 0..2 {
            let (r, c) = if pass == 0 { (dot * 1.05, hx(outline)) } else { (dot * 0.68, hx(fill)) };
            for (i, ch) in s.chars().enumerate() {
                let Some(g) = glyph(ch) else { continue };
                let wob = (h2(i as i32, 3, self.seed) - 0.5) * dot * 1.4;
                for (row, bits) in g.iter().enumerate() {
                    for b in 0..5 {
                        if bits & (0x10 >> b) != 0 {
                            let gx = x0 + (i as f32 * 5.6 + b as f32 + 0.5) * dot;
                            let gy = y0 + (row as f32 + 0.5) * dot + wob;
                            if gx + r < self.ox + self.wm * self.sx && gx - r > self.ox && gy - r > self.oy && gy + r < self.oy + self.hm * self.sy {
                                self.im.disc(gx, gy, r, c, 0.5, 0.0);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Soot, damp and rain streaks over the whole slot.
    fn weather(&mut self, amount: f32) {
        let (x0, y0) = self.px(0.0, 0.0);
        let (x1, y1) = self.px(self.wm, self.hm);
        let (seed, hpx) = (self.seed, y1 - y0);
        self.im.tint(x0, y0, x1, y1, |px, py| {
            let big = nz(px, py, 90.0, seed + 31);
            let streak = nz(px * 5.0, py * 0.3, 40.0, seed + 32);
            let v = (py - y0) / hpx;
            let damp = ((v - 0.9) * 10.0).clamp(0.0, 1.0) * 0.14;
            1.0 - amount * (0.5 * (0.55 - big).max(0.0) + 0.6 * (streak - 0.62).max(0.0) + damp)
        });
    }
    fn gutter(&mut self) {
        let (wm, hm) = (self.wm, self.hm);
        self.rect(0.0, 0.0, wm, 0.13, 0x202124, 0.85);
        self.shade(0.0, 0.13, wm, 0.14, 0.7);
        self.rect(wm - 0.14, 0.13, 0.09, hm - 0.13, 0x232427, 0.75);
    }
}

// ---------------------------------------------------------------------------------------------
// Facade slots
// ---------------------------------------------------------------------------------------------

/// Atlas 1: 4x4 slots of 512x512.
pub const F_TERR_A: usize = 0;
pub(crate) const F_TERR_B: usize = 1;
pub(crate) const F_TERR_C: usize = 2;
pub(crate) const F_TERR_BACK: usize = 3;
pub(crate) const F_SEMI_A: usize = 4;
pub(crate) const F_SEMI_B: usize = 5;
pub(crate) const F_SEMI_BACK: usize = 6;
pub(crate) const F_GUEST_A: usize = 7;
pub(crate) const F_GUEST_B: usize = 8;
pub(crate) const F_SHOP_CHIPPY: usize = 9;
pub(crate) const F_SHOP_OFFY: usize = 10;
pub(crate) const F_SHOP_BOOKIES: usize = 11;
pub(crate) const F_SHOP_NEWS: usize = 12;
pub(crate) const F_SHOP_SHUT: usize = 13;
pub(crate) const F_PUB: usize = 14;
pub(crate) const F_ARCADE: usize = 15;
/// Atlas 2: 4x4 slots of 512x256.
pub const F_TOWER_A: usize = 16;
pub(crate) const F_TOWER_B: usize = 17;
pub(crate) const F_FLATS: usize = 18;
pub(crate) const F_SHOP_UP_A: usize = 19;
pub(crate) const F_SHOP_UP_B: usize = 20;
pub(crate) const F_IND: usize = 21;
pub(crate) const F_GARAGES: usize = 22;
pub(crate) const F_SUPER: usize = 23;
pub(crate) const F_VARDO: usize = 24;
pub(crate) const F_GRAFF_A: usize = 25;
pub(crate) const F_GRAFF_B: usize = 26;
pub(crate) const F_KEBAB: usize = 27;
pub(crate) const F_TAXI: usize = 28;
pub(crate) const F_BINGO: usize = 29;
pub(crate) const F_BILLBOARD: usize = 30;
pub(crate) const F_TOWER_BASE: usize = 31;
/// Atlas 3 (`T_ATLAS3`, `fronts.rs`): 3 x 5 slots of 682.7 x 409.6, one shop front of 6 x 3.6 m
/// each at 114 px to the metre both ways, so that lettering is square.
pub(crate) const F_BARBER: usize = 32;
pub(crate) const F_BOOKIES_B: usize = 33;
pub(crate) const F_BOOKIES_C: usize = 34;
pub(crate) const F_CRYSTALS: usize = 35;
pub(crate) const F_BOOKS: usize = 36;
pub(crate) const F_LAUNDERETTE: usize = 37;
pub(crate) const F_VIDEO: usize = 38;
pub(crate) const F_CHARITY: usize = 39;
pub(crate) const F_PARMOS: usize = 40;
pub(crate) const F_SHAWARMA: usize = 41;
pub(crate) const F_CHEGGS: usize = 42;
/// The supermarkets' front (`tex/superstore.rs`, built by `town/superstore.rs`): two shop
/// windows, the lobby behind the automatic doors, and a sheet of the doors' fittings.
pub(crate) const F_SUPER_WIN_A: usize = 43;
pub(crate) const F_SUPER_WIN_B: usize = 44;
pub(crate) const F_SUPER_LOBBY: usize = 45;
pub(crate) const F_SUPER_KIT: usize = 46;

/// (texture id, u0, v0, u1, v1) of a facade slot.
pub fn slot_uv(slot: usize) -> (usize, f32, f32, f32, f32) {
    let e = 0.0006;
    if slot < 16 {
        let (c, r) = ((slot % 4) as f32, (slot / 4) as f32);
        (T_ATLAS1, c * 0.25 + e, r * 0.25 + e, c * 0.25 + 0.25 - e, r * 0.25 + 0.25 - e)
    } else if slot >= F_BARBER {
        let s = slot - F_BARBER;
        let (c, r) = ((s % 3) as f32 / 3.0, (s / 3) as f32 / 5.0);
        (T_ATLAS3, c + e, r + e, c + 1.0 / 3.0 - e, r + 0.2 - e)
    } else {
        let s = slot - 16;
        let (c, r) = ((s % 4) as f32, (s / 4) as f32);
        (T_ATLAS2, c * 0.25 + e, r * 0.25 + e, c * 0.25 + 0.25 - e, r * 0.25 + 0.25 - e)
    }
}

fn painter<'a>(im: &'a mut Img, slot: usize, wm: f32, hm: f32) -> P<'a> {
    let (ox, oy, pw, ph) = if slot < 16 {
        ((slot % 4) as f32 * 512.0, (slot / 4) as f32 * 512.0, 512.0, 512.0)
    } else if slot >= F_BARBER {
        let s = slot - F_BARBER;
        let (pw, ph) = (2048.0 / 3.0, 2048.0 / 5.0);
        ((s % 3) as f32 * pw, (s / 3) as f32 * ph, pw, ph)
    } else {
        let s = slot - 16;
        ((s % 4) as f32 * 512.0, (s / 4) as f32 * 256.0, 512.0, 256.0)
    };
    P { im, ox, oy, sx: pw / wm, sy: ph / hm, wm, hm, seed: 1000 + slot as u32 * 37 }
}

fn terrace(im: &mut Img, slot: usize, pal: &BrickPal, rendered: u32, door: u32, upvc: bool, lit: (bool, bool)) {
    let mut p = painter(im, slot, 4.8, 5.6);
    if rendered != 0 {
        p.pebble(0.0, 0.0, 4.8, 5.6, rendered);
        p.rect(0.0, 5.25, 4.8, 0.35, 0x3a3a3c, 0.52);
    } else {
        p.brick(0.0, 0.0, 4.8, 5.6, pal);
        // dentil course under the eaves and a plinth
        for k in 0..22 {
            p.rect(k as f32 * 0.225, 0.16, 0.11, 0.09, pal.light, 0.62);
        }
        p.shade(0.0, 5.3, 4.8, 0.3, 0.8);
    }
    let base = if upvc { Win { lintel: 0xb9ae98, sill: 0xb9ae98, ..UPVC } } else { SASH };
    p.window(0.45, 0.95, 1.0, 1.5, &Win { lit: lit.0, net: true, ..base }, 1);
    p.window(2.55, 0.95, 1.35, 1.5, &Win { lit: lit.1, net: true, ..base }, 2);
    p.window(2.55, 3.45, 1.35, 1.6, &Win { net: true, ..base }, 3);
    p.door(0.5, 3.55, 0.9, 1.85, door, 0.32, if rendered != 0 { 0xdedad0 } else { 0xb9ae98 }, false);
    p.gutter();
    p.weather(0.9);
}

fn terrace_back(im: &mut Img) {
    let mut p = painter(im, F_TERR_BACK, 4.8, 5.6);
    p.brick(0.0, 0.0, 4.8, 5.6, &BRICK_SOOT);
    p.window(0.6, 1.0, 1.0, 1.3, &Win { net: true, ..SASH }, 1);
    p.window(3.0, 1.2, 0.7, 0.9, &Win { blind: 0xd8d2c0, ..UPVC }, 2);
    p.window(0.5, 3.6, 1.2, 1.2, &Win { lit: true, ..UPVC }, 3);
    p.door(3.2, 3.6, 0.85, 1.85, 0x3a4a3a, 0.0, 0x8a8478, false);
    p.gutter();
    p.rect(2.2, 0.13, 0.1, 5.47, 0x232427, 0.75);
    p.weather(1.3);
}

fn semi(im: &mut Img, slot: usize, upper: u32, lower: Option<&BrickPal>, door: u32, lit: bool) {
    let mut p = painter(im, slot, 6.0, 5.4);
    p.pebble(0.0, 0.0, 6.0, 5.4, upper);
    if let Some(pal) = lower {
        p.brick(0.0, 2.75, 6.0, 2.65, pal);
        p.rect(0.0, 2.68, 6.0, 0.08, 0xcfcabd, 0.66);
    } else {
        p.rect(0.0, 5.05, 6.0, 0.35, 0x4a4a4c, 0.54);
    }
    p.window(0.5, 0.8, 1.3, 1.25, &Win { net: true, ..UPVC }, 1);
    p.window(2.7, 0.8, 2.4, 1.25, &Win { lit, ..UPVC3 }, 2);
    p.window(2.7, 3.25, 2.4, 1.45, &Win { net: true, ..UPVC3 }, 3);
    p.door(0.65, 3.3, 0.95, 1.9, door, 0.0, 0xf0f0ec, true);
    // house number plate and meter box
    p.rect(1.8, 3.9, 0.16, 0.12, 0xf4f4f0, 0.6);
    p.rect(5.45, 4.3, 0.4, 0.55, 0xd9d6cc, 0.6);
    p.gutter();
    p.weather(1.0);
}

fn semi_back(im: &mut Img) {
    let mut p = painter(im, F_SEMI_BACK, 6.0, 5.4);
    p.pebble(0.0, 0.0, 6.0, 5.4, 0xb9b2a2);
    p.brick(0.0, 2.75, 6.0, 2.65, &BRICK_LBC);
    p.window(0.6, 0.85, 1.2, 1.1, &Win { blind: 0xe6dfcf, ..UPVC }, 1);
    p.window(3.4, 0.85, 1.8, 1.2, &Win { net: true, ..UPVC }, 2);
    p.window(0.6, 3.5, 1.5, 1.1, &Win { lit: true, net: false, ..UPVC }, 3);
    // patio doors
    p.window(3.1, 3.2, 2.2, 2.0, &Win { vb: &[0.5], hb: &[], net: false, sill: 0, ..UPVC }, 4);
    p.gutter();
    p.rect(2.5, 0.13, 0.1, 5.27, 0x232427, 0.75);
    p.weather(1.1);
}

fn guest(im: &mut Img, slot: usize, col: u32, trim: u32, sign: &str) {
    let mut p = painter(im, slot, 6.0, 8.4);
    p.render(0.0, 0.0, 6.0, 8.4, col);
    p.rect(0.0, 0.0, 6.0, 0.3, trim, 0.7);
    p.rect(0.0, 2.75, 6.0, 0.12, trim, 0.62);
    p.rect(0.0, 5.55, 6.0, 0.12, trim, 0.62);
    // three-storey bay on the right
    p.rect(2.6, 0.5, 3.0, 7.9, trim, 0.66);
    for (k, y) in [0.75f32, 3.2, 6.0].iter().enumerate() {
        let w = Win { frame: 0xf4f2ea, vb: &[0.25, 0.75], hb: &[0.5], net: true, lit: k == 1, lintel: 0, sill: trim, blind: 0 };
        p.window(2.8, *y, 2.6, 1.7, &w, k as u32);
        if k < 2 {
            p.window(0.6, *y + 0.1, 1.2, 1.5, &Win { lintel: trim, sill: trim, lit: k == 0, ..SASH }, 10 + k as u32);
        }
    }
    p.door(0.7, 6.2, 1.0, 2.0, 0x1d2c44, 0.35, trim, false);
    // lit vacancy board
    p.rect(0.25, 5.0, 2.0, 0.42, 0x13161a, 0.62);
    p.text(sign, 1.25, 5.21, 1.8, 0.28, 0xff5a4a, 1.0);
    p.weather(0.7);
}

struct Shop<'s> {
    name: &'s str,
    fascia: u32,
    ink: u32,
    lit_sign: f32,
    interior: u32,
    lit: bool,
    riser: u32,
    posters: bool,
}

fn shop(im: &mut Img, slot: usize, wm: f32, hm: f32, s: &Shop) {
    let mut p = painter(im, slot, wm, hm);
    let fh = hm * 0.22;
    p.brick(0.0, 0.0, wm, hm, &BRICK_LBC);
    p.rect(0.0, 0.0, wm, fh, s.fascia, 0.68);
    p.rect(0.0, fh - 0.05, wm, 0.05, 0x1a1a1c, 0.72);
    p.text(s.name, wm / 2.0, fh / 2.0, wm * 0.88, fh * 0.56, s.ink, s.lit_sign);
    if s.lit_sign > 0.0 {
        p.glow(0.0, 0.0, wm, fh - 0.05, 0.28);
        p.text(s.name, wm / 2.0, fh / 2.0, wm * 0.88, fh * 0.56, s.ink, s.lit_sign);
    }
    p.shade(0.0, fh, wm, 0.14, 0.6);
    let (gy, gh) = (fh + 0.14, hm - fh - 0.14 - 0.5);
    // pilasters
    p.rect(0.0, fh, 0.22, hm - fh, 0x55514a, 0.64);
    p.rect(wm - 0.22, fh, 0.22, hm - fh, 0x55514a, 0.64);
    // window
    let (wx, ww) = (0.32, wm - 0.64 - 1.25);
    p.rect(wx - 0.04, gy, ww + 0.08, gh, 0x2b2b2e, 0.58);
    let seed = p.seed;
    let (ic, lit) = (hx(s.interior), s.lit);
    let (x0, y0) = p.px(wx, gy);
    let (pw, ph) = (ww * p.sx, gh * p.sy);
    p.fill(wx, gy + 0.04, ww, gh - 0.08, |px, py| {
        let (u, v) = ((px - x0) / pw, (py - y0) / ph);
        let n = nz(px, py, 30.0, seed + 6);
        let mut c = if lit { mul(ic, 0.6 + 0.5 * n) } else { mix3(hx(0x8fa2b0), hx(0x1a2026), v.powf(0.7)) };
        if lit {
            // shelves / counter silhouettes
            let shelf = ((v * 5.0).fract() < 0.12) as i32 as f32;
            c = mul(c, 1.0 - 0.45 * shelf);
            if v > 0.72 {
                c = mul(c, 0.55);
            }
            let item = h2((u * 26.0) as i32, (v * 5.0) as i32, seed + 8);
            if (v * 5.0).fract() > 0.45 && v < 0.72 {
                c = mix3(c, [item, h2((u * 26.0) as i32, 7, seed + 9), 1.0 - item], 0.35);
            }
        }
        (c, 0.3)
    });
    if s.lit {
        p.glow(wx, gy + 0.04, ww, gh - 0.08, 0.8);
    }
    p.rect(wx + ww * 0.5 - 0.03, gy, 0.06, gh, 0x2b2b2e, 0.58);
    if s.posters {
        for k in 0..5 {
            let c = [0xf2d23c, 0xe8483a, 0xf4f4f4, 0x39a0d8, 0xf58a2a][k % 5];
            let (x, y) = (wx + 0.15 + k as f32 * (ww - 0.6) / 4.6, gy + 0.2 + (k % 2) as f32 * 0.75);
            p.rect(x, y, 0.5, 0.62, c, 0.33);
            p.rect(x + 0.07, y + 0.12, 0.36, 0.07, 0x222222, 0.33);
            p.rect(x + 0.07, y + 0.3, 0.26, 0.05, 0x222222, 0.33);
        }
    }
    p.rect(wx - 0.04, gy + gh, ww + 0.08, 0.5, s.riser, 0.6);
    // door
    let dx = wm - 0.32 - 1.05;
    p.rect(dx - 0.05, gy, 1.1, gh + 0.5, 0x2b2b2e, 0.58);
    let o = Win { lit: s.lit, net: false, ..UPVC };
    p.glass(dx + 0.05, gy + 0.08, 0.9, gh + 0.5 - 0.5, &o, 5);
    p.rect(dx + 0.05, gy + gh * 0.52, 0.9, 0.07, 0x9a9a9a, 0.6);
    p.rect(dx, gy + gh + 0.38, 1.0, 0.12, 0x8d8a82, 0.7);
    p.weather(0.8);
}

fn shutter_shop(im: &mut Img) {
    let mut p = painter(im, F_SHOP_SHUT, 6.0, 3.6);
    p.brick(0.0, 0.0, 6.0, 3.6, &BRICK_LBC);
    p.rect(0.0, 0.0, 6.0, 0.8, 0xd8d4c6, 0.68);
    // the old name's ghost where its letters kept the sun off the board (the board saying what
    // it is to let, and the tags on the shutter, are each shop's own: `Gen::agent_board`,
    // `Gen::graffiti`)
    p.text("NEWSAGENT", 3.0, 0.4, 3.6, 0.36, 0xcdc8b8, 0.0);
    p.rect(0.0, 0.8, 0.22, 2.8, 0x55514a, 0.64);
    p.rect(5.78, 0.8, 0.22, 2.8, 0x55514a, 0.64);
    p.corrug(0.3, 0.9, 5.4, 2.6, 0x8e9499, true);
    p.rect(0.3, 3.45, 5.4, 0.15, 0x4a4c50, 0.7);
    p.weather(1.2);
}

fn pub_front(im: &mut Img) {
    let mut p = painter(im, F_PUB, 6.0, 3.6);
    p.render(0.0, 0.0, 6.0, 3.6, 0xd8cfb6);
    p.rect(0.0, 0.0, 6.0, 0.62, 0x14201a, 0.68);
    p.text("THE COBLE", 3.0, 0.31, 5.0, 0.36, 0xd9b55a, 0.5);
    // glazed tile dado
    let seed = p.seed;
    p.fill(0.0, 2.3, 6.0, 1.3, |px, py| {
        let (tx, ty) = ((px / 12.0).fract(), (py / 12.0).fract());
        let edge = tx < 0.1 || ty < 0.1;
        (mul(hx(0x1d4a36), if edge { 0.6 } else { 0.9 + 0.2 * h2((px / 12.0) as i32, (py / 12.0) as i32, seed) }), if edge { 0.42 } else { 0.55 })
    });
    for k in 0..2 {
        let w = Win { frame: 0x14201a, vb: &[0.5], hb: &[0.35], net: false, lit: true, lintel: 0x14201a, sill: 0x14201a, blind: 0 };
        p.window(0.5 + k as f32 * 3.4, 0.95, 1.6, 1.3, &w, k);
    }
    p.door(2.5, 1.35, 1.0, 2.05, 0x14201a, 0.3, 0xd9b55a, false);
    p.weather(0.8);
}

fn arcade(im: &mut Img, slot: usize, wm: f32, hm: f32, name: &str, col: u32) {
    let mut p = painter(im, slot, wm, hm);
    p.rect(0.0, 0.0, wm, hm, 0x16161c, 0.5);
    let fh = hm * 0.34;
    p.rect(0.0, 0.0, wm, fh, col, 0.66);
    p.glow(0.0, 0.0, wm, fh, 0.35);
    p.text(name, wm / 2.0, fh / 2.0, wm * 0.84, fh * 0.5, 0xfff2a0, 1.0);
    // chaser bulbs round the sign
    let n = 22;
    for k in 0..n {
        let t = k as f32 / (n - 1) as f32;
        for y in [0.09, fh - 0.09] {
            let (cx, cy) = p.px(0.12 + t * (wm - 0.24), y);
            let c = if k % 2 == 0 { hx(0xffe9a0) } else { hx(0xff6a5a) };
            p.im.disc(cx, cy, 3.2, c, 0.8, 1.0);
        }
    }
    // open front: rows of glowing machines
    let seed = p.seed;
    let (x0, y0) = p.px(0.0, fh);
    let (pw, ph) = (wm * p.sx, (hm - fh) * p.sy);
    p.fill(0.2, fh + 0.1, wm - 0.4, hm - fh - 0.1, |px, py| {
        let (u, v) = ((px - x0) / pw, (py - y0) / ph);
        let m = (u * 7.0).floor();
        let (fu, r) = ((u * 7.0).fract(), h2(m as i32, 2, seed));
        let mut c = hx(0x0d0d12);
        if v > 0.3 && fu > 0.12 && fu < 0.88 {
            c = mul([0.4 + 0.6 * r, 0.3 + 0.5 * h2(m as i32, 3, seed), 0.9 - 0.6 * r], if v < 0.6 { 1.0 } else { 0.35 });
            if v < 0.6 && ((v * 40.0).fract() < 0.2) {
                c = mul(c, 0.5);
            }
        }
        (c, 0.3)
    });
    p.glow(0.2, fh + 0.1, wm - 0.4, hm - fh - 0.1, 0.9);
    p.rect(0.0, fh, 0.2, hm - fh, 0xb8b0a0, 0.6);
    p.rect(wm - 0.2, fh, 0.2, hm - fh, 0xb8b0a0, 0.6);
}

fn tower(im: &mut Img, slot: usize, panel: u32, balcony: bool) {
    let mut p = painter(im, slot, 6.0, 2.8);
    p.pebble(0.0, 0.0, 6.0, 2.8, 0xa6a39a);
    // panel joints and floor band
    p.rect(0.0, 0.0, 6.0, 0.22, 0x8b8981, 0.6);
    p.shade(0.0, 0.22, 6.0, 0.08, 0.7);
    p.rect(2.97, 0.0, 0.06, 2.8, 0x4c4b47, 0.34);
    p.rect(0.0, 0.0, 0.03, 2.8, 0x4c4b47, 0.34);
    for k in 0..2 {
        let x = 0.55 + k as f32 * 3.0;
        let lit = (slot + k) % 2 == 0;
        if balcony && k == 1 {
            p.rect(x - 0.15, 0.45, 2.2, 2.2, 0x23262a, 0.2);
            p.window(x + 0.1, 0.6, 1.0, 1.7, &Win { vb: &[], hb: &[], lit: true, sill: 0, ..UPVC }, 7);
            p.rect(x - 0.15, 1.6, 2.2, 1.05, panel, 0.62);
            p.rect(x - 0.15, 1.55, 2.2, 0.07, 0x3a3c40, 0.7);
        } else {
            p.window(x, 0.55, 1.9, 1.2, &Win { lit, net: !lit, ..UPVC3 }, k as u32);
            p.rect(x, 1.9, 1.9, 0.7, panel, 0.56);
        }
    }
    p.weather(1.5);
}

fn flats(im: &mut Img) {
    let mut p = painter(im, F_FLATS, 6.0, 2.8);
    p.brick(0.0, 0.0, 6.0, 2.8, &BRICK_BUFF);
    p.rect(0.0, 0.0, 6.0, 0.25, 0xa7a59c, 0.64);
    p.shade(0.0, 0.25, 6.0, 0.5, 0.62);
    p.door(0.8, 0.75, 0.9, 1.85, 0x2b4f7a, 0.0, 0xdad6cc, true);
    p.window(2.4, 0.8, 1.5, 1.15, &Win { net: true, ..UPVC }, 1);
    p.window(4.5, 0.9, 0.8, 0.8, &Win { blind: 0xd9d4c5, ..UPVC }, 2);
    // deck balustrade
    p.rect(0.0, 1.75, 6.0, 1.05, 0x9a9890, 0.7);
    for k in 0..12 {
        p.rect(0.2 + k as f32 * 0.5, 1.9, 0.3, 0.6, 0x77756e, 0.55);
    }
    p.weather(1.3);
}

/// The flats over a shop. (B carried a red TO LET board between its windows, and was every
/// parade's back and one front bay in three: a row of the same board. The boards are their own
/// now, one a parade at most and each its own: `Gen::agent_board`.)
fn shop_upper(im: &mut Img, slot: usize, pal: &BrickPal, lit: bool) {
    let mut p = painter(im, slot, 6.0, 3.0);
    p.brick(0.0, 0.0, 6.0, 3.0, pal);
    p.rect(0.0, 0.0, 6.0, 0.2, 0xb5b0a2, 0.66);
    p.window(0.7, 0.75, 1.7, 1.35, &Win { lit, ..UPVC }, 1);
    p.window(3.6, 0.75, 1.7, 1.35, &Win { net: true, lintel: 0xb5b0a2, ..UPVC }, 2);
    p.weather(1.1);
}

fn industrial(im: &mut Img) {
    let mut p = painter(im, F_IND, 12.0, 6.0);
    p.corrug(0.0, 0.0, 12.0, 6.0, 0x6f8494, false);
    p.brick(0.0, 4.4, 12.0, 1.6, &BRICK_SOOT);
    p.rect(0.0, 0.0, 12.0, 0.3, 0x4d5c68, 0.7);
    p.rect(3.6, 1.5, 4.9, 4.5, 0x2c2f33, 0.4);
    p.corrug(3.75, 1.65, 4.6, 4.35, 0xb7b29a, true);
    p.door(9.6, 3.9, 1.0, 2.0, 0x8c2f28, 0.0, 0x3a3d42, false);
    p.rect(0.8, 1.0, 2.2, 0.9, 0xe8e6de, 0.62);
    p.text("UNIT", 1.9, 1.45, 1.8, 0.5, 0x23405c, 0.0);
    // (it painted "DAZ" on the brick here, on every unit of every shed: the tags are each its
    // own now, `Gen::shed0`, V43)
    p.weather(1.4);
}

/// A row of four lock-ups painted flat. The town no longer draws it (`Gen::garage_front` builds
/// the doors in their openings, from `garage.rs`'s atlas); it stays so that the atlas is as it was.
fn garages(im: &mut Img) {
    let mut p = painter(im, F_GARAGES, 10.4, 2.6);
    p.brick(0.0, 0.0, 10.4, 2.6, &BRICK_BUFF);
    p.rect(0.0, 0.0, 10.4, 0.28, 0x8f8d86, 0.7);
    let cols = [0x355a86, 0x8a3028, 0x3f6a4a, 0x8a8f94];
    for k in 0..4 {
        let x = 0.2 + k as f32 * 2.6;
        p.rect(x - 0.05, 0.4, 2.3, 2.2, 0x2a2a2c, 0.4);
        let (c, seed) = (hx(cols[k]), p.seed + k as u32);
        p.fill(x, 0.45, 2.2, 2.15, |px, py| {
            let rib = ((px / 9.0).fract() < 0.14) as i32 as f32;
            let rust = nz(px, py, 22.0, seed);
            let mut col = mul(c, 0.85 + 0.2 * nz(px, py, 50.0, seed + 1) - 0.2 * rib);
            if rust > 0.72 {
                col = mix3(col, hx(0x6b3e22), (rust - 0.72) * 3.0);
            }
            (col, 0.5 - 0.1 * rib)
        });
        p.rect(x + 1.0, 1.5, 0.2, 0.08, 0x1a1a1a, 0.6);
    }
    p.tag("WS", 2.9, 0.9, 1.3, 0xd8322e, 0xf2f2f2);
    p.tag("SKELBY", 5.6, 1.3, 0.8, 0x8a4fd0, 0xf2e85a);
    p.weather(1.5);
}

fn supermarket(im: &mut Img) {
    let mut p = painter(im, F_SUPER, 12.0, 5.0);
    p.brick(0.0, 0.0, 12.0, 5.0, &BRICK_BUFF);
    p.rect(0.0, 0.0, 12.0, 1.6, 0xf2f0e8, 0.66);
    p.rect(0.0, 1.45, 12.0, 0.15, 0xd0281e, 0.7);
    p.text("OPEN 7 DAYS", 6.0, 0.75, 9.0, 0.9, 0xd0281e, 0.9);
    p.glow(0.0, 0.0, 12.0, 1.45, 0.25);
    p.text("OPEN 7 DAYS", 6.0, 0.75, 9.0, 0.9, 0xd0281e, 0.9);
    // (the windows and the doors under the fascia are their own pieces in front of the wall:
    // `town/superstore.rs`, `tex/superstore.rs`; here it is brick, a darker course at the foot)
    p.rect(0.0, 1.6, 12.0, 0.05, 0x8f8d86, 0.7);
    p.shade(0.0, 1.65, 12.0, 0.1, 0.7);
    p.brick(0.0, 4.7, 12.0, 0.3, &BRICK_SOOT);
    p.weather(0.8);
}

fn vardo(im: &mut Img) {
    // Side of a traditional bow-top wagon: carved, painted boards under a green canvas bow.
    let mut p = painter(im, F_VARDO, 3.2, 1.6);
    p.rect(0.0, 0.0, 3.2, 1.6, 0x7a1a1a, 0.5);
    let seed = p.seed;
    p.fill(0.0, 0.0, 3.2, 1.6, |px, py| {
        let plank = ((px / 16.0).fract() < 0.08) as i32 as f32;
        (mul(hx(0x8a1f1c), 0.9 + 0.12 * nz(px, py, 30.0, seed) - 0.3 * plank), 0.5 - 0.1 * plank)
    });
    p.rect(0.0, 0.0, 3.2, 0.1, 0xd9b03a, 0.66);
    p.rect(0.0, 1.5, 3.2, 0.1, 0xd9b03a, 0.66);
    for k in 0..4 {
        let x = 0.12 + k as f32 * 0.78;
        p.rect(x, 0.2, 0.62, 1.2, 0xd9b03a, 0.6);
        p.rect(x + 0.04, 0.24, 0.54, 1.12, 0x1f5a3a, 0.52);
        // scrollwork: stacked gold discs and a red diamond
        for j in 0..5 {
            let (cx, cy) = p.px(x + 0.31 + 0.14 * ((j as f32) * 1.9).sin(), 0.38 + j as f32 * 0.21);
            p.im.disc(cx, cy, 5.5, hx(0xe2bd4a), 0.62, 0.0);
            p.im.disc(cx, cy, 2.6, hx(0xb5281e), 0.66, 0.0);
        }
    }
    p.weather(0.4);
}

fn graff_wall(im: &mut Img, slot: usize, tags: &[(&str, f32, f32, f32, u32, u32)]) {
    let mut p = painter(im, slot, 6.0, 3.0);
    p.concrete(0.0, 0.0, 6.0, 3.0);
    p.rect(0.0, 0.0, 6.0, 0.14, 0x77756e, 0.7);
    // paint clouds behind the lettering
    let seed = p.seed;
    let (x0, y0) = p.px(0.0, 0.0);
    for k in 0..7 {
        let c = hx([0x38b6c4, 0xe84a8a, 0x6ac04a, 0xf2c230, 0x7a4fd0][k % 5]);
        let (cx, cy, r) = (x0 + h2(k as i32, 1, seed) * 512.0, y0 + 60.0 + h2(k as i32, 2, seed) * 150.0, 26.0 + h2(k as i32, 3, seed) * 30.0);
        for y in (cy - r) as i32..(cy + r) as i32 {
            for x in (cx - r) as i32..(cx + r) as i32 {
                let d = ((x as f32 - cx).powi(2) + (y as f32 - cy).powi(2)).sqrt() / r;
                if d < 1.0 && x as f32 > x0 + 2.0 && (x as f32) < x0 + 510.0 && y as f32 > y0 + 14.0 && (y as f32) < y0 + 254.0 {
                    let i = p.im.idx(x, y);
                    let t = (1.0 - d) * 0.75 * (0.6 + 0.4 * h2(x, y, seed));
                    p.im.c[i] = mix3(p.im.c[i], c, t);
                }
            }
        }
    }
    for t in tags {
        p.tag(t.0, t.1, t.2, t.3, t.4, t.5);
    }
    p.weather(0.9);
}

fn billboard(im: &mut Img) {
    let mut p = painter(im, F_BILLBOARD, 6.0, 3.0);
    p.rect(0.0, 0.0, 6.0, 3.0, 0xf0e8d0, 0.5);
    let seed = p.seed;
    p.fill(0.1, 0.1, 5.8, 2.8, |px, py| {
        let n = nz(px, py, 80.0, seed);
        (mix3(hx(0xf2b632), hx(0xe2562a), n), 0.5)
    });
    p.text("KUSHTI", 3.0, 1.0, 4.6, 0.9, 0x1a1a1a, 0.0);
    p.text("COLA", 3.0, 2.1, 3.0, 0.7, 0xffffff, 0.0);
    p.weather(1.0);
}

fn tower_base(im: &mut Img) {
    let mut p = painter(im, F_TOWER_BASE, 6.0, 3.2);
    p.brick(0.0, 0.0, 6.0, 3.2, &BRICK_SOOT);
    p.rect(0.0, 0.0, 6.0, 0.3, 0x8b8981, 0.66);
    p.window(0.5, 0.8, 2.0, 2.2, &Win { frame: 0x3a4a5a, vb: &[0.5], hb: &[0.7], lit: true, net: false, sill: 0, lintel: 0, blind: 0 }, 1);
    // a panel over the old bin store's opening (the tags on a tower's foot are each its own:
    // `Gen::graffiti`; this one painted "NE" on every bay of every tower)
    p.rect(3.2, 0.9, 2.3, 2.3, 0x4e5358, 0.56);
    p.weather(1.4);
}

fn atlas1() -> TexOut {
    let mut im = Img::new(2048, 2048).with_em();
    terrace(&mut im, F_TERR_A, &BRICK_RED, 0, 0x1f4d3a, false, (true, false));
    terrace(&mut im, F_TERR_B, &BRICK_SOOT, 0, 0x7a1f1f, true, (false, false));
    terrace(&mut im, F_TERR_C, &BRICK_RED, 0xcfc6ae, 0x23406b, true, (false, true));
    terrace_back(&mut im);
    semi(&mut im, F_SEMI_A, 0xb9b2a2, Some(&BRICK_LBC), 0xf2f2ee, true);
    semi(&mut im, F_SEMI_B, 0xd6cdb4, None, 0x7a2424, false);
    semi_back(&mut im);
    guest(&mut im, F_GUEST_A, 0xe8c9c2, 0xf6f2e8, "VACANCIES");
    guest(&mut im, F_GUEST_B, 0xbfd3dc, 0xf6f2e8, "SEA VIEW");
    shop(&mut im, F_SHOP_CHIPPY, 6.0, 3.6, &Shop { name: "FISH & CHIPS", fascia: 0x1d4f8a, ink: 0xfff4c0, lit_sign: 0.9, interior: 0xffe2a0, lit: true, riser: 0xe8e8e2, posters: false });
    shop(&mut im, F_SHOP_OFFY, 6.0, 3.6, &Shop { name: "OFF LICENCE", fascia: 0xc8281e, ink: 0xffe84a, lit_sign: 0.0, interior: 0xd8e8f0, lit: true, riser: 0x4a4a4c, posters: true });
    shop(&mut im, F_SHOP_BOOKIES, 6.0, 3.6, &Shop { name: "TURF BETTING", fascia: 0x12603a, ink: 0xffffff, lit_sign: 0.0, interior: 0x1a5a3a, lit: false, riser: 0x12603a, posters: true });
    shop(&mut im, F_SHOP_NEWS, 6.0, 3.6, &Shop { name: "NEWS & BOOZE", fascia: 0xf2d02c, ink: 0x1a1a6a, lit_sign: 0.0, interior: 0xf0e6c8, lit: true, riser: 0x7a3a2a, posters: true });
    shutter_shop(&mut im);
    pub_front(&mut im);
    arcade(&mut im, F_ARCADE, 6.0, 4.2, "ARCADE", 0xc41e5a);
    out(&im, 5.0, false, 0.85)
}

fn atlas2() -> TexOut {
    let mut im = Img::new(2048, 1024).with_em();
    tower(&mut im, F_TOWER_A, 0x5f86a8, false);
    tower(&mut im, F_TOWER_B, 0xc47a3a, true);
    flats(&mut im);
    shop_upper(&mut im, F_SHOP_UP_A, &BRICK_LBC, false);
    shop_upper(&mut im, F_SHOP_UP_B, &BRICK_BUFF, true);
    industrial(&mut im);
    garages(&mut im);
    supermarket(&mut im);
    vardo(&mut im);
    graff_wall(&mut im, F_GRAFF_A, &[("WS", 0.4, 0.7, 1.5, 0xd8322e, 0xf4f4f4), ("INTRA", 2.2, 1.2, 1.2, 0xd8322e, 0xf4f4f4)]);
    graff_wall(&mut im, F_GRAFF_B, &[("KUSHTI", 0.5, 0.8, 1.3, 0xf2c230, 0x141414), ("DAZ", 4.1, 1.9, 0.7, 0x4fd0c8, 0x141414)]);
    shop(&mut im, F_KEBAB, 6.0, 3.6, &Shop { name: "KEBAB KING", fascia: 0xb01818, ink: 0xffe84a, lit_sign: 0.9, interior: 0xffd2a0, lit: true, riser: 0xe0e0da, posters: false });
    shop(&mut im, F_TAXI, 6.0, 3.6, &Shop { name: "TAXIS", fascia: 0xf2c81e, ink: 0x161616, lit_sign: 0.7, interior: 0xb8c8b0, lit: true, riser: 0x3a3a3c, posters: false });
    arcade(&mut im, F_BINGO, 6.0, 4.2, "BINGO", 0x2a3fc0);
    billboard(&mut im);
    tower_base(&mut im);
    out(&im, 5.0, false, 0.85)
}

// ---------------------------------------------------------------------------------------------
// The texture table
// ---------------------------------------------------------------------------------------------

/// What a client needs to know of a surface besides its pixels: one value a texture
/// (`traits`), written in the tables with `S` and its builders (`S.rough(0.9).ground()`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceTraits {
    /// The client's roughness: for a generated texture in place of the uniform one it was made
    /// with (`TexOut::rough`: those were chosen for the retired client, which read them
    /// differently); for a shipped atlas its roughness where it has no maps (`shipped_rough`).
    /// `None` keeps those.
    pub rough: Option<f32>,
    /// Metres one repeat of a tiling surface covers (u, v; `tile_m`). A photographic set's own
    /// take their place while the set is there.
    pub tile: (f32, f32),
    /// Ground that stands water when wet: roads, pavements, yards, setts.
    pub ground: bool,
    /// Open country, drawn by the client's country shader: 1 the heather moor, 2 a crop in rows,
    /// 3 meadow; 0 none.
    pub country: u8,
    /// Lies flat on what it is on (the ground of a map cell, water, boards and graffiti on
    /// walls): a client need not let it cast a sun shadow.
    pub flat: bool,
    /// A vehicle's atlas: painted metal (`is_car`).
    pub car: bool,
    /// How thick grass tufts grow on it in the client (1 the verges' and the green's; 0 none).
    pub grass: f32,
}

/// A surface with no traits of its own; the start of every line of the tables.
pub(crate) const S: SurfaceTraits = SurfaceTraits { rough: None, tile: (1.0, 1.0), ground: false, country: 0, flat: false, car: false, grass: 0.0 };

impl SurfaceTraits {
    pub(crate) const fn rough(self, r: f32) -> Self {
        Self { rough: Some(r), ..self }
    }
    pub(crate) const fn tile(self, u: f32, v: f32) -> Self {
        Self { tile: (u, v), ..self }
    }
    pub(crate) const fn ground(self) -> Self {
        Self { ground: true, ..self }
    }
    pub(crate) const fn country(self, mode: u8) -> Self {
        Self { country: mode, ..self }
    }
    pub(crate) const fn flat(self) -> Self {
        Self { flat: true, ..self }
    }
    pub(crate) const fn car(self) -> Self {
        Self { car: true, ..self }
    }
    pub(crate) const fn grass(self, k: f32) -> Self {
        Self { grass: k, ..self }
    }
}

/// Where a texture's pixels come from.
#[derive(Clone, Copy)]
pub enum Src {
    /// Made in code, here (`generate`).
    Gen(fn() -> TexOut),
    /// Shipped: `game/assets/<name>.png`, baked in Blender (with its maps in
    /// `game/assets-webgpu/`, `assets/MAPS.md`).
    File,
    /// A photographic texture set (`photo!`), with a generated stand-in for `generate`.
    Photo { set: &'static str, png: &'static str, u: f32, v: f32, stand_in: fn() -> TexOut },
}
use Src::{File, Gen};

/// One texture: its name, where it comes from, and its traits.
#[derive(Clone, Copy)]
pub struct TexDef {
    pub name: &'static str,
    /// `<name>.png`: the file of a shipped one (`Src::File`).
    pub png: &'static str,
    pub src: Src,
    pub traits: SurfaceTraits,
}

/// A surface backed by a photographic texture set instead of a generated texture: the set (a
/// folder `assets/textures/<set>/` holding `color`, `normal` (OpenGL convention), `rough` and
/// optionally `ao`, `metal` maps and a `set.txt`), the metres one repeat of the set covers across
/// and down, and the generated stand-in. `tools/maps` turns the folder into
/// `game/assets/surf_<set>.png` (colour) and `game/assets-webgpu/surf_<set>_n.png`, `_r.png`
/// (normal; roughness and metallic), which the client loads in place of the stand-in.
/// `assets/MAPS.md`, "Photographic surfaces".
macro_rules! photo {
    ($set:literal, $u:expr, $v:expr, $stand_in:expr) => {
        Src::Photo { set: $set, png: concat!("surf_", $set, ".png"), u: $u, v: $v, stand_in: $stand_in }
    };
}

/// The textures of this file: one line each, `"name" T_CONST: source, traits;`, in order of
/// name (the build fails otherwise). A texture's id is its place among these and the models'
/// atlases (`meshgen::shipped!`, which name theirs after the model) together, so ids move when
/// one is added: hold on to the constants, and to names (`id`, `find`) wherever an id is kept or
/// hashed. Adding a texture is a line here and its generator.
macro_rules! textures {
    ($($name:literal $c:ident: $src:expr, $tr:expr;)*) => {
        const OWN: &[TexDef] = &[$(TexDef { name: $name, png: concat!($name, ".png"), src: $src, traits: $tr }),*];
        $(pub const $c: usize = id($name);)*
    };
}

textures! {
    "aircrete" T_AIRCRETE: Gen(newbuild::aircrete_tile), S.rough(0.95).tile(1.76, 1.72);
    "allot" T_ALLOT: Gen(allot::allot_atlas), S;
    "atlas1" T_ATLAS1: Gen(atlas1), S.rough(0.88);
    "atlas2" T_ATLAS2: Gen(atlas2), S.rough(0.88);
    "atlas3" T_ATLAS3: Gen(fronts::atlas3), S.rough(0.88);
    "bank" T_BANK: Gen(bank_tile), S.tile(5.0, 5.0).flat();
    "binder" T_BINDER: Gen(newbuild::binder_tile), S.rough(0.95).tile(4.0, 4.0).ground().flat();
    "block" T_BLOCK: photo!("concrete_blocks", 0.9, 0.9, concrete_tile), S.tile(4.0, 4.0);
    "board" T_BOARD: Gen(newbuild::board_tile), S.rough(0.9).tile(3.9, 0.9);
    "bracken" T_BRACKEN: Gen(bracken_tile), S.tile(5.0, 5.0).flat();
    "brick" T_BRICK: photo!("brick_estate", 1.4, 1.4, || brick_tile(&BRICK_RED, 41)), S.tile(1.8, 1.8);
    "brick_buff" T_BRICK_BUFF: Gen(|| brick_tile(&BRICK_BUFF, 45)), S.rough(0.9).tile(1.8, 1.8);
    "brick_eb" T_BRICK_EB: photo!("brick_english", 1.25, 1.25, || brick_tile(&BRICK_SOOT, 47)), S.tile(1.8, 1.8);
    "brick_new" T_BRICK_NEW: Gen(newbuild::brick_new_tile), S.rough(0.9).tile(1.8, 1.8);
    "burnt" T_BURNT: Gen(decals::burnt_tile), S;
    "clad" T_CLAD: Gen(clad_tile), S.tile(2.0, 2.0);
    "cobble" T_COBBLE: photo!("setts", 2.0, 2.0, cobble_tile), S.tile(2.0, 2.0).ground().flat();
    "concrete" T_CONCRETE: Gen(concrete_tile), S.rough(0.88).tile(4.0, 4.0).ground();
    "corrug" T_CORRUG: photo!("corrugated_painted", 2.0, 2.0, corrug_tile), S.tile(3.0, 3.0);
    "corrug_rust" T_CORRUG_RUST: photo!("corrugated_rusty", 2.0, 2.0, corrug_tile), S.tile(3.0, 3.0);
    "crag" T_CRAG: Gen(crag_tile), S.tile(4.0, 4.0);
    "crop" T_CROP: Gen(crop_tile), S.tile(6.0, 6.0).country(2);
    "decals" T_DECALS: Gen(decals::atlas), S.flat();
    "deck" T_DECK: Gen(deck_tile), S.tile(2.4, 2.4).flat();
    "dial" T_DIAL: Gen(dial::dial_tile), S;
    "felt" T_FELT: Gen(felt_tile), S.tile(4.0, 4.0);
    "fence" T_FENCE: Gen(fence_tile), S.tile(1.8, 1.8);
    "field" T_FIELD: Gen(field_tile), S.tile(6.0, 6.0).country(3).flat().grass(0.55);
    "foliage" T_FOLIAGE: Gen(foliage_tile), S;
    "garage_door" T_GARAGE_DOOR: Gen(garage::atlas), S;
    "grass" T_GRASS: Gen(grass), S.tile(5.0, 5.0).flat().grass(1.0);
    "hedge" T_HEDGE: Gen(hedge_tile), S.tile(2.0, 2.0);
    "hedgerow" T_HEDGEROW: Gen(hedge::hedge_atlas), S;
    "heras" T_HERAS: Gen(newbuild::heras_tile), S.rough(0.45).tile(3.5, 2.0);
    "hoarding" T_HOARDING: Gen(newbuild::hoarding_atlas), S.rough(0.6);
    "holder" T_HOLDER: Gen(works::holder_tile), S.tile(3.0, 1.5);
    "horse_bay" T_HORSE_BAY: File, S;
    "horse_black" T_HORSE_BLACK: File, S;
    "horse_blueroan" T_HORSE_BLUEROAN: File, S;
    "horse_chestnut" T_HORSE_CHESTNUT: File, S;
    "horse_chestnut_flaxen" T_HORSE_CHESTNUT_FLAXEN: File, S;
    "horse_dapple" T_HORSE_DAPPLE: File, S;
    "horse_dun" T_HORSE_DUN: File, S;
    "horse_grey" T_HORSE_GREY: File, S;
    "horse_palomino" T_HORSE_PALOMINO: File, S;
    "horse_skewbald" T_HORSE_SKEW: File, S;
    "horse_spotted" T_HORSE_SPOTTED: File, S;
    "horse_tricolour" T_HORSE_TRICOLOUR: File, S;
    "hound_blacktan" T_STRAY_TERRIER: File, S;
    "hound_brindle" T_STRAY_BRINDLE: File, S;
    "hound_collie" T_COLLIE: File, S;
    "hound_grey" T_STRAY_GREY: File, S;
    "interlock" T_INTERLOCK: Gen(newbuild::interlock_tile), S.rough(0.9).tile(2.4, 2.4);
    "limestone" T_LIMESTONE: Gen(limestone::limestone_tile), S.tile(4.0, 4.0);
    "limestone_top" T_LIMESTONE_TOP: Gen(limestone::limestone_top_tile), S.tile(4.0, 4.0);
    "moor" T_MOOR: Gen(moor_tile), S.tile(7.0, 7.0).country(1);
    "osb" T_OSB: Gen(newbuild::osb_tile), S.rough(0.85).tile(2.44, 1.22);
    "panel" T_PANEL: photo!("concrete_panels", 4.0, 4.0, concrete_tile), S.tile(4.0, 4.0);
    "pantile" T_PANTILE: photo!("pantile", 2.2, 2.2, || roof_tile(false)), S.tile(2.4, 2.4);
    "pave" T_PAVE: Gen(paving), S.rough(0.82).tile(2.4, 2.4).ground().flat();
    "pebble" T_PEBBLE: Gen(pebble_tile), S.rough(0.95).tile(2.5, 2.5);
    // the author's family photograph, used with the author's permission, not under the MIT licence
    // (CREDITS.md); only ever in its frame at the camp (town/photo_frame.rs)
    "photo_grandad" T_PHOTO_GRANDAD: File, S.rough(0.4);
    "piebald" T_PIEBALD: Gen(piebald_tile), S;
    "pitch" T_PITCH: Gen(pitch_tile), S.tile(12.0, 12.0);
    "prison_stone" T_PRISON_STONE: photo!("prison_stone", 3.0, 3.0, stone_tile), S.tile(2.4, 1.2);
    "quay_granite" T_QUAY_GRANITE: photo!("quay_granite", 2.0, 2.0, stone_tile), S.tile(2.4, 1.2);
    "rail" T_RAIL: Gen(rail_tile), S.tile(2.0, 1.1);
    "render" T_RENDER: photo!("render", 3.0, 3.0, render_tile), S.tile(2.5, 2.5);
    "rubble" T_RUBBLE: Gen(works::rubble_tile), S.tile(2.0, 1.2);
    "sand" T_SAND: Gen(sand_tile), S.rough(0.85).tile(8.0, 8.0).flat();
    "scar" T_SCAR: Gen(scar_tile), S.tile(4.0, 4.0).flat();
    "seats" T_SEATS: Gen(seats_tile), S.tile(2.0, 0.8);
    "sheep_dark" T_SHEEP_DARK: File, S;
    "sheep_lamb" T_SHEEP_LAMB: File, S;
    "sheep_swale" T_SHEEP_SWALE: File, S;
    "slate" T_SLATE: Gen(|| roof_tile(true)), S.rough(0.48).tile(2.4, 2.4);
    "softtrees" T_SOFTTREES: Gen(softtrees::atlas), S.rough(0.7);
    "soil" T_SOIL: Gen(allot::soil_tile), S.tile(2.5, 2.5).flat();
    "stone" T_STONE: Gen(stone_tile), S.tile(2.4, 1.2);
    "subsoil" T_SUBSOIL: Gen(newbuild::subsoil_tile), S.rough(0.92).tile(10.0, 10.0).ground().flat();
    "tarmac" T_TARMAC: Gen(tarmac), S.rough(0.9).tile(6.0, 6.0).ground().flat();
    "topsoil" T_TOPSOIL: Gen(newbuild::topsoil_tile), S.rough(0.97).tile(3.0, 3.0);
    "tower" T_TOWER: Gen(works::tower_tile), S.tile(8.0, 8.0);
    "townhall" T_TOWNHALL: Gen(townhall::atlas), S.rough(0.6);
    "townhall_ashlar" T_TOWNHALL_ASHLAR: Gen(townhall::ashlar), S.rough(0.88).tile(6.0, 6.0);
    "verge" T_VERGE: Gen(verge::verge_atlas), S.rough(0.9).flat();
    "walling" T_WALLING: Gen(works::walling_tile), S.rough(0.9).tile(2.8, 1.4);
    "water" T_WATER: Gen(water_tile), S.rough(0.08).tile(16.0, 16.0).flat();
    "wetsand" T_WETSAND: Gen(wet_sand_tile), S.tile(8.0, 8.0).flat();
}

/// The models' atlases that code names (each is `<model>.png`, `meshgen::shipped!`).
pub const T_BUS: usize = id("car_bus");
pub const T_CART: usize = id("cart");
pub const T_FOLK_PROP: usize = id("prop_folk");
pub const T_HARE: usize = id("hare");
pub const T_HORSE: usize = id("horse");
pub const T_HOUND: usize = id("hound");
pub const T_MOTO: usize = id("car_moto");
pub const T_PICKUP: usize = id("car_pickup");
pub const T_PLAYER: usize = id("player");
pub const T_QUAD: usize = id("car_quad");
pub const T_SHEEP: usize = id("sheep");
pub const T_TRACTOR: usize = id("car_tractor");
pub const T_TRAILER: usize = id("car_trailer");
pub const T_TREES: usize = id("trees");
pub const T_VARDO: usize = id("vardo");

/// How many textures there are: ids run from 0 to this.
pub const T_COUNT: usize = OWN.len() + crate::meshgen::MODEL_TEX.len();
const TABLE: [TexDef; T_COUNT] = merged(OWN, crate::meshgen::MODEL_TEX);
/// Every texture, by id: this file's and the models' atlases, in order of name.
pub static TEXTURES: [TexDef; T_COUNT] = TABLE;

/// Does `a` sort before `b` (as `str`'s `Ord`: by bytes)?
const fn before(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut i = 0;
    while i < a.len() && i < b.len() {
        if a[i] != b[i] {
            return a[i] < b[i];
        }
        i += 1;
    }
    a.len() < b.len()
}

pub(crate) const fn same(a: &str, b: &str) -> bool {
    !before(a, b) && !before(b, a)
}

/// The two lists, each in order of name, as one in order of name.
const fn merged(a: &[TexDef], b: &[TexDef]) -> [TexDef; T_COUNT] {
    let mut out = [TexDef { name: "", png: "", src: File, traits: S }; T_COUNT];
    let (mut i, mut j) = (0, 0);
    while i + j < T_COUNT {
        if i > 0 && i < a.len() {
            assert!(before(a[i - 1].name, a[i].name), "tex.rs's textures are not in order of name (or one is named twice)");
        }
        if j > 0 && j < b.len() {
            assert!(before(b[j - 1].name, b[j].name), "meshgen's models are not in order of name (or one is named twice)");
        }
        if j == b.len() || (i < a.len() && before(a[i].name, b[j].name)) {
            out[i + j] = a[i];
            i += 1;
        } else {
            assert!(i == a.len() || !same(a[i].name, b[j].name), "a texture in tex.rs has the name of a model");
            out[i + j] = b[j];
            j += 1;
        }
    }
    out
}

/// The id of the texture called `name` (at compile time: an unknown name fails the build).
pub const fn id(name: &str) -> usize {
    let mut i = 0;
    while i < T_COUNT {
        if same(TABLE[i].name, name) {
            return i;
        }
        i += 1;
    }
    panic!("no texture of that name")
}

/// The ids of the textures called `names`, in their order.
pub(crate) const fn ids<const N: usize>(names: [&str; N]) -> [usize; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = id(names[i]);
        i += 1;
    }
    out
}

/// The id of the texture called `name`, if there is one.
pub fn find(name: &str) -> Option<usize> {
    TEXTURES.binary_search_by(|d| d.name.cmp(name)).ok()
}

/// The name of texture `t`: what to keep or hash in place of its id, which moves when a
/// texture is added.
pub fn name(t: usize) -> &'static str {
    TEXTURES[t].name
}

/// What a client needs to know of texture `t`'s surface.
pub fn traits(t: usize) -> &'static SurfaceTraits {
    &TEXTURES[t].traits
}

/// The photographic set of texture `t`, if it has one: (set, colour file in `game/assets/`,
/// metres across, metres down).
pub fn photo(t: usize) -> Option<(&'static str, &'static str, f32, f32)> {
    match TEXTURES[t].src {
        Src::Photo { set, png, u, v, .. } => Some((set, png, u, v)),
        _ => None,
    }
}

/// The colour file (in `game/assets/`) of a slot backed by a photographic set.
pub fn photo_png(t: usize) -> Option<&'static str> {
    photo(t).map(|p| p.1)
}

/// File name (in `game/assets/`) of the PNG a client binds for texture `t`, if it is not
/// generated in code: a Blender-built model's atlas or coat, or the colour of a photographic
/// surface set, whose maps are `assets-webgpu/surf_<set>_n.png`, `_r.png`.
pub fn shipped_png(t: usize) -> Option<&'static str> {
    match TEXTURES[t].src {
        Src::File => Some(TEXTURES[t].png),
        Src::Photo { png, .. } => Some(png),
        Src::Gen(_) => None,
    }
}

/// Uniform roughness of a shipped atlas or set where it has no maps (the generated textures
/// carry their own, `TexOut::rough`).
pub fn shipped_rough(t: usize) -> f32 {
    match (traits(t).rough, photo(t)) {
        (Some(r), _) => r,
        // masonry, render, roofs, setts: their maps carry the rest
        (None, Some(_)) => 0.85,
        (None, None) => 0.745,
    }
}

/// What a `gfx::Mat::Tint` colour is multiplied by besides the texture: the tinted parts are
/// baked in a neutral grey (0.8 on the cars, about 0.6 on the wheelie bin), not white.
pub fn tint_gain(t: usize) -> f32 {
    if is_car(t) { 1.25 } else { 1.6 }
}
/// Is this the atlas of a vehicle (painted metal: a client may give it a polished finish)?
pub fn is_car(t: usize) -> bool {
    traits(t).car
}
/// Horse coat textures, indexed by `world::HorseSpot::coat` (the numbers in `coats`).
pub const HORSE_COATS: [usize; crate::coats::COATS] = [
    T_HORSE,
    T_HORSE_BAY,
    T_HORSE_SKEW,
    T_HORSE_GREY,
    T_HORSE_CHESTNUT,
    T_HORSE_CHESTNUT_FLAXEN,
    T_HORSE_BLACK,
    T_HORSE_BLUEROAN,
    T_HORSE_DUN,
    T_HORSE_PALOMINO,
    T_HORSE_DAPPLE,
    T_HORSE_SPOTTED,
    T_HORSE_TRICOLOUR,
];
/// Sheep colours, indexed by `world::SheepSpot::coat`: Mule, Swaledale, muddy, lamb.
pub const SHEEP_COATS: [usize; 4] = [T_SHEEP, T_SHEEP_SWALE, T_SHEEP_DARK, T_SHEEP_LAMB];
/// The stray dogs' coats, indexed by `strays::Stray::coat`.
pub const STRAY_COATS: [usize; 3] = [T_STRAY_BRINDLE, T_STRAY_TERRIER, T_STRAY_GREY];

/// Metres covered by one repeat of each tiling texture (u, v).
pub fn tile_m(t: usize) -> (f32, f32) {
    match photo(t) {
        Some((_, _, u, v)) => (u, v),
        None => traits(t).tile,
    }
}

// ---------------------------------------------------------------------------------------------
// Tiling surfaces
// ---------------------------------------------------------------------------------------------

fn tile(n: usize, mut f: impl FnMut(f32, f32, f32, f32) -> (C3, f32)) -> Img {
    let mut im = Img::new(n, n);
    let s = n as f32;
    im.fill(0.0, 0.0, s, s, |x, y| f(x, y, x / s, y / s));
    im
}

fn tarmac() -> TexOut {
    let mut im = tile(512, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 11);
        let g2 = h2((x * 0.5) as i32, (y * 0.5) as i32, 12);
        let big = fbm(u, v, 4, 4, 13);
        let patch = fbm(u, v, 3, 2, 17);
        let mut c = mul(hx(0x3b3c3f), 0.7 + 0.35 * g * g2 + 0.3 * big);
        if g > 0.93 {
            c = mix3(c, hx(0x8a8882), 0.6);
        }
        // repair patches: newer tarmac, a little darker (how wet the road is, and where the
        // water stands, is for whoever draws it: see the WebGPU client's ground.wesl)
        c = mul(c, 1.0 - 0.09 * ((patch - 0.58) * 25.0).clamp(0.0, 1.0));
        let crack = (fbm(u, v, 3, 4, 19) - 0.5).abs() < 0.0025 && fbm(u, v, 2, 2, 20) > 0.52;
        if crack {
            c = mul(c, 0.6);
        }
        (c, 0.5 + 0.25 * g * g2 - if crack { 0.15 } else { 0.0 })
    });
    // worn smoother in the wheel tracks, open-textured elsewhere: the roughness wanders a
    // little between the two, so a low sun glints unevenly, not as one sheet
    im.rg = vec![0; 512 * 512];
    for y in 0..512 {
        for x in 0..512 {
            let (u, v) = (x as f32 / 512.0, y as f32 / 512.0);
            let damp = ((fbm(u, v, 3, 3, 23) - 0.5) * 5.0).clamp(0.0, 1.0);
            let grit = h2(x, y, 11) * h2(x / 2, y / 2, 12);
            im.rg[(y * 512 + x) as usize] = ((0.9 - 0.12 * damp * damp + 0.08 * grit).clamp(0.3, 1.0) * 255.0) as u8;
        }
    }
    out(&im, 3.5, true, 0.5)
}

fn paving() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let (fx, fy) = ((u * 4.0).fract(), (v * 4.0 + if ((u * 4.0) as i32) & 1 == 1 { 0.5 } else { 0.0 }).fract());
        let (ci, ri) = ((u * 4.0) as i32, ((v * 4.0 + if ((u * 4.0) as i32) & 1 == 1 { 0.5 } else { 0.0 }) as i32).rem_euclid(4));
        let g = h2(x as i32, y as i32, 21);
        let joint = fx < 0.03 || fy < 0.03;
        if joint {
            return (mul(hx(0x4e4c46), 0.8 + 0.3 * g), 0.3);
        }
        let r = h2(ci, ri, 22);
        let stain = fbm(u, v, 5, 3, 23);
        let mut c = mul(mix3(hx(0x8f8c84), hx(0xa29e94), r), 0.82 + 0.16 * g + 0.2 * stain);
        // chewing gum
        if h2((x / 3.0) as i32, (y / 3.0) as i32, 24) > 0.992 {
            c = mix3(c, hx(0xd8d6cf), 0.6);
        }
        (c, 0.52 + 0.04 * g + 0.03 * r)
    });
    out(&im, 3.0, true, 0.8)
}

fn grass() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 31);
        let blade = h2(x as i32, (y / 3.0) as i32, 32);
        let big = fbm(u, v, 3, 4, 33);
        // (no worn patches: anything that stands out in one 5 m repeat is a grid of spots across
        // a green or a pasture seen from above; the variation is kept low and fine)
        let mut c = mix3(hx(0x3e5a26), hx(0x6f8a3a), 0.4 + 0.2 * big + 0.4 * blade);
        // dandelions
        if h2((x / 2.0) as i32, (y / 2.0) as i32, 34) > 0.996 {
            c = hx(0xe6d43a);
        }
        // The relief is soft and fine: smooth blades a couple of centimetres across over a
        // gentle swell. (It was a hash a texel, 0.4 to 0.8 at a strength of 2.5: hard-edged
        // raised patches and pits that the low sun lit as little terraces, so that where the
        // grass meets a kerb or the paving, seen from above at an angle, the straight edge
        // read as a saw-tooth, V33.)
        let soft = vnoise(x * 0.5, y * 0.25, 128, 64, 36);
        let swell = fbm(u, v, 24, 2, 35);
        (mul(c, 0.8 + 0.3 * g), 0.5 + 0.2 * (soft - 0.5) + 0.2 * (swell - 0.5))
    });
    out(&im, 1.2, true, 0.95)
}

fn brick_tile(p: &BrickPal, seed: u32) -> TexOut {
    let s = 256.0 / 1.8;
    let mut im = tile(256, |x, y, _, _| brick_at(x, y, s, s, p, 8, 24, seed));
    let c: Vec<f32> = (0..256 * 256).map(|i| 0.86 + 0.24 * fbm((i % 256) as f32 / 256.0, (i / 256) as f32 / 256.0, 3, 3, seed + 40)).collect();
    for (px, k) in im.c.iter_mut().zip(c) {
        *px = mul(*px, k);
    }
    out(&im, 5.0, true, 0.9)
}

fn pebble_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let (c, h) = pebble_at(x, y, hx(0xb9b2a2), 51);
        (mul(c, 0.84 + 0.26 * fbm(u, v, 3, 3, 52)), h)
    });
    out(&im, 4.0, true, 0.95)
}

fn render_tile() -> TexOut {
    let im = tile(256, |x, y, _, _| render_at(x, y, hx(0xb4b0a6), 66));
    out(&im, 2.0, true, 0.9)
}

fn concrete_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 61);
        let n = fbm(u, v, 4, 4, 62);
        let streak = fbm(u * 1.0, v, 16, 2, 63);
        let joint = (u * 2.0).fract() < 0.012 || (v * 2.0).fract() < 0.012;
        let c = mul(hx(0x9c9a92), 0.7 + 0.34 * n + 0.08 * g - 0.1 * (streak - 0.5).max(0.0) - if joint { 0.25 } else { 0.0 });
        (c, if joint { 0.35 } else { 0.5 + 0.05 * g })
    });
    out(&im, 3.0, true, 0.85)
}

fn roof_tile(slate: bool) -> TexOut {
    let (cols, rows) = if slate { (8.0, 10.0) } else { (10.0, 8.0) };
    let im = tile(256, |x, y, u, v| {
        let row = (v * rows).floor();
        let fy = (v * rows).fract();
        let bx = u * cols + if (row as i32) & 1 == 1 { 0.5 } else { 0.0 };
        let (ci, fx) = ((bx.floor() as i32).rem_euclid(cols as i32), bx.fract());
        let r = h2(ci, row as i32, if slate { 71 } else { 81 });
        let g = h2(x as i32, y as i32, 72);
        let moss = fbm(u, v, 4, 3, 73);
        if slate {
            let mut c = mul(mix3(hx(0x3d434c), hx(0x56596a), r), 0.8 + 0.25 * g);
            if moss > 0.66 {
                c = mix3(c, hx(0x5a6638), 0.5);
            }
            let edge = fx < 0.04 || fy < 0.07;
            (mul(c, if edge { 0.55 } else { 1.0 }), 0.35 + 0.3 * fy + if edge { -0.1 } else { 0.0 })
        } else {
            // clay pantiles: an S-profile across each tile
            let prof = (fx * TAU).sin() * 0.5 + 0.5;
            let mut c = mul(mix3(hx(0xa5492c), hx(0xc0623a), r), 0.62 + 0.4 * prof + 0.1 * g);
            if moss > 0.68 {
                c = mix3(c, hx(0x4c4a3a), 0.45);
            }
            let lap = fy < 0.08;
            (mul(c, if lap { 0.6 } else { 1.0 }), 0.3 + 0.35 * prof + 0.2 * fy)
        }
    });
    out(&im, 5.0, true, if slate { 0.55 } else { 0.9 })
}

fn corrug_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let s = (u * 18.0 * TAU).sin();
        let n = fbm(u, v, 4, 3, 91);
        let rust = fbm(u, v, 6, 3, 92);
        let mut c = mul(hx(0x7c8a94), 0.76 + 0.12 * s + 0.2 * n + 0.04 * h2(x as i32, y as i32, 93));
        if rust > 0.66 {
            c = mix3(c, hx(0x7a4424), ((rust - 0.66) * 5.0).min(0.8));
        }
        let lap = (v * 2.0).fract() < 0.015;
        (mul(c, if lap { 0.6 } else { 1.0 }), 0.5 + 0.25 * s)
    });
    out(&im, 4.0, true, 0.6)
}

fn fence_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let b = (u * 12.0).floor();
        let fx = (u * 12.0).fract();
        let r = h2(b as i32, 0, 101);
        let grain = fbm(u * 6.0, v * 0.6, 8, 3, 102 + b as u32);
        let mut c = mul(mix3(hx(0x7a5a3c), hx(0x96744c), r), 0.72 + 0.4 * grain);
        let gap = fx < 0.06;
        let rail = ((v - 0.2).abs() < 0.03) || ((v - 0.8).abs() < 0.03);
        if rail {
            c = mul(c, 0.8);
        }
        if v < 0.04 {
            c = mul(c, 0.7);
        }
        let _ = (x, y);
        (mul(c, if gap { 0.35 } else { 1.0 }), if gap { 0.25 } else if rail { 0.7 } else { 0.5 + 0.1 * grain })
    });
    out(&im, 4.0, true, 0.9)
}

/// A pier's decking: weathered softwood boards laid across the deck (along u), 20 cm wide with
/// a finger's gap between, their ends butted over a joist here and there; a few boards newer than
/// the rest where they have been replaced, and the nail heads in lines over the joists.
fn deck_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        const BOARDS: f32 = 12.0;
        let b = (v * BOARDS).floor();
        let fv = (v * BOARDS).fract();
        // a butt joint across this board, at one of the joists (every 0.6 m: a quarter tile)
        let joint = h2(b as i32, 3, 131);
        let ju = (joint * 4.0).floor() / 4.0;
        let du = (u - ju).rem_euclid(1.0);
        let piece = if du < 0.5 { 0 } else { 1 };
        let r = h2(b as i32, piece, 132);
        let grain = fbm(u * 0.8 + r * 3.0, v * 9.0, 10, 3, 133 + b as u32);
        let streak = fbm(u * 0.3, v * 12.0 + r, 3, 2, 134);
        let base = if r > 0.93 { mix3(hx(0x84705a), hx(0x917a60), grain) } else { mix3(hx(0x6f6252), hx(0x8a7a64), r * 0.6 + streak * 0.4) };
        let mut c = mul(base, 0.78 + 0.34 * grain);
        let gap = fv < 0.05 || fv > 0.985;
        let butt = joint > 0.45 && (du < 0.004 || du > 0.996);
        // the nail heads, two a board over each joist
        let ju4 = (u * 4.0).fract();
        let nail = (ju4 < 0.012 || ju4 > 0.988) && ((fv - 0.25).abs() < 0.035 || (fv - 0.75).abs() < 0.035);
        if nail {
            c = mul(c, 0.45);
        }
        // the edges of a board are worn darker
        if fv < 0.09 || fv > 0.95 {
            c = mul(c, 0.86);
        }
        let _ = (x, y);
        (mul(c, if gap || butt { 0.3 } else { 1.0 }), if gap || butt { 0.2 } else { 0.55 + 0.15 * grain })
    });
    out(&im, 3.0, true, 0.86)
}

fn hedge_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let a = fbm(u, v, 16, 3, 111);
        let b = h2((x / 2.0) as i32, (y / 2.0) as i32, 112);
        let c = mix3(hx(0x17280f), hx(0x3d5a24), (a * 0.7 + b * 0.5).clamp(0.0, 1.0));
        (c, a * 0.7 + b * 0.3)
    });
    out(&im, 5.0, true, 0.95)
}

fn sand_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 121);
        let ripple = ((v * 22.0 + fbm(u, v, 4, 2, 122) * 5.0) * TAU).sin() * 0.5 + 0.5;
        let big = fbm(u, v, 3, 3, 123);
        let mut c = mul(mix3(hx(0x9c8a66), hx(0xbca87e), big), 0.84 + 0.12 * g + 0.1 * ripple);
        // sea coal specks and shingle
        if g > 0.985 {
            c = hx(0x2a2826);
        } else if g < 0.012 {
            c = hx(0xd8d2c2);
        }
        (c, 0.4 + 0.25 * ripple + 0.1 * g)
    });
    out(&im, 2.5, true, 0.9)
}

fn cobble_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let row = (v * 10.0).floor();
        let bx = u * 8.0 + if (row as i32) & 1 == 1 { 0.5 } else { 0.0 };
        let (fx, fy) = (bx.fract() - 0.5, (v * 10.0).fract() - 0.5);
        let r = h2((bx.floor() as i32).rem_euclid(8), row as i32, 131);
        let d = (fx * fx * 1.1 + fy * fy * 1.1).sqrt();
        let dome = (1.0 - (d * 2.1).powf(4.0)).max(0.0);
        let g = h2(x as i32, y as i32, 132);
        let c = mul(mix3(hx(0x4c4a48), hx(0x77726a), r), 0.4 + 0.65 * dome + 0.1 * g);
        (c, 0.2 + 0.6 * dome)
    });
    out(&im, 6.0, true, 0.6)
}

fn water_tile() -> TexOut {
    let im = tile(256, |_, _, u, v| {
        let a = fbm(u, v * 2.0, 6, 4, 141);
        let b = fbm(u + 0.37, v * 2.0 + 0.11, 12, 3, 142);
        let h = a * 0.6 + b * 0.4;
        // a near-white that each kind of water's colour multiplies (`gfx::Mat::Water`), a little
        // darker in the troughs; no foam painted on: that is the shader's, where it is shallow
        (mix3(hx(0xd8d8d8), hx(0xffffff), h), h)
    });
    out(&im, 1.5, true, 0.08)
}

fn felt_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 151);
        let n = fbm(u, v, 4, 3, 152);
        let seam = (u * 4.0).fract() < 0.02;
        let puddle = n < 0.36;
        let c = mul(hx(0x4a4b4d), 0.7 + 0.3 * g * 0.6 + 0.3 * n - if seam { 0.2 } else { 0.0 } - if puddle { 0.18 } else { 0.0 });
        (c, 0.5 + 0.1 * g)
    });
    out(&im, 2.0, true, 0.7)
}

fn foliage_tile() -> TexOut {
    let mut im = Img::new(256, 256);
    for y in 0..256 {
        for x in 0..256 {
            let (u, v) = (x as f32 / 256.0, y as f32 / 256.0);
            let a = fbm(u, v, 10, 3, 161);
            let leaf = h2(x / 3, y / 3, 162);
            let r = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt() * 2.0;
            let i = y as usize * 256 + x as usize;
            im.c[i] = mix3(hx(0x243a18), hx(0x6a8a34), (a * 0.6 + leaf * 0.5).clamp(0.0, 1.0));
            // leafy, ragged silhouette
            im.a[i] = if a + leaf * 0.35 - r * 0.62 > 0.2 { 1.0 } else { 0.0 };
            im.hg[i] = a;
        }
    }
    let mut o = out(&im, 3.0, false, 0.9);
    o.alpha = true;
    o
}

fn rail_tile() -> TexOut {
    // seafront / park railings: posts, top rail and uprights with gaps cut out by alpha
    let mut im = Img::new(256, 128);
    for y in 0..128 {
        for x in 0..256 {
            let (u, v) = (x as f32 / 256.0, y as f32 / 128.0);
            let post = u < 0.05 || u > 0.95;
            let rail = v < 0.09 || (v - 0.86).abs() < 0.04 || (v - 0.2).abs() < 0.025;
            let bar = (u * 14.0).fract() < 0.2 && v > 0.09;
            let i = y as usize * 256 + x as usize;
            let rust = nz(x as f32, y as f32, 12.0, 171);
            im.c[i] = mix3(hx(0x1c3a34), hx(0x6a4426), ((rust - 0.6) * 3.0).clamp(0.0, 0.8));
            im.a[i] = if post || rail || bar { 1.0 } else { 0.0 };
        }
    }
    let mut o = out(&im, 0.0, false, 0.6);
    o.alpha = true;
    o
}

fn piebald_tile() -> TexOut {
    let im = tile(128, |x, y, u, v| {
        let n = fbm(u, v, 3, 3, 181);
        let g = h2(x as i32, y as i32, 182);
        let c = if n > 0.5 { hx(0xe9e4d8) } else { hx(0x1c1814) };
        (mul(c, 0.9 + 0.12 * g), 0.5)
    });
    out(&im, 0.0, true, 0.8)
}

fn field_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 201);
        let blade = h2(x as i32, (y / 4.0) as i32, 202);
        let big = fbm(u, v, 3, 4, 203);
        let mut c = mix3(hx(0x6f8a34), hx(0xa9b45a), 0.2 + 0.6 * big + 0.2 * blade);
        // buttercups and seed heads
        let f = h2((x / 2.0) as i32, (y / 2.0) as i32, 204);
        if f > 0.99 {
            c = hx(0xe8d43a);
        } else if f < 0.012 {
            c = hx(0xd8d0b0);
        }
        // (soft relief, as the grass's: `grass`, V33)
        let soft = vnoise(x * 0.5, y * 0.25, 128, 64, 205);
        let swell = fbm(u, v, 24, 2, 206);
        (mul(c, 0.82 + 0.3 * g), 0.5 + 0.22 * (soft - 0.5) + 0.2 * (swell - 0.5))
    });
    out(&im, 1.2, true, 0.95)
}

fn crop_tile() -> TexOut {
    // a cereal crop in drilled rows, filling in and turning from green to gold: the canopy closes
    // over the drills, so the rows show as a soft ripple of shade with the earth only glimpsed
    // between them (hard stripes of green and brown were corduroy at eye level, V46); nothing in
    // the repeat stands out from above (the field's larger variation is the ground shader's)
    let im = tile(256, |x, y, u, v| {
        let row = ((u * 24.0).fract() - 0.5).abs() * 2.0;
        let g = h2(x as i32, y as i32, 211);
        let n = fbm(u, v, 5, 3, 212);
        let ear = h2(x as i32, (y / 3.0) as i32, 213);
        // how thick the crop stands: full over the drill, thinner between, never bare in a line
        let fill = (1.0 - row * row * (0.55 + 0.25 * ear)).clamp(0.0, 1.0);
        let soil = mul(hx(0x5a4630), 0.75 + 0.35 * n + 0.15 * g);
        let crop = mul(mix3(hx(0x76903c), hx(0x9c9a52), 0.35 + 0.4 * n + 0.25 * ear), 0.8 + 0.3 * g);
        let t = (fill * 1.25 - 0.1 + 0.15 * (ear - 0.5)).clamp(0.0, 1.0);
        (mul(mix3(soil, crop, t), 0.88 + 0.12 * fill), 0.3 + 0.45 * t + 0.15 * ear)
    });
    out(&im, 2.5, true, 0.95)
}

fn moor_tile() -> TexOut {
    // heather in flower through bleached moor grass, mottled finely: nothing in one 7 m repeat
    // stands out (its blotches of heather and peat, a metre or two across, were a chequer of the
    // same marks across the moor from above, V46); the larger patches of heather, grass and peat
    // are laid over the map by the WebGPU client's ground shader (`ground.wesl`)
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 221);
        let a = fbm(u, v, 12, 4, 222);
        let b = fbm(u, v, 20, 3, 223);
        let tuft = h2((x / 2.0) as i32, (y / 2.0) as i32, 224);
        let mut c = mix3(hx(0x625238), hx(0x8a8050), 0.25 + 0.45 * a + 0.3 * tuft);
        c = mix3(c, hx(0x6a4660), ((b - 0.45) * 2.5).clamp(0.0, 0.55));
        if a < 0.34 {
            c = mix3(c, hx(0x3a2e24), ((0.34 - a) * 4.0).min(0.45));
        }
        (mul(c, 0.8 + 0.35 * g), 0.3 + 0.5 * b + 0.2 * g)
    });
    out(&im, 3.5, true, 0.95)
}

fn bracken_tile() -> TexOut {
    // bracken in August: a deep tangle of green fronds, a few going rusty, dark gaps between
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 251);
        let a = fbm(u, v, 6, 4, 252);
        let b = fbm(u + 0.37, v, 14, 3, 253);
        // fronds: little diagonal strokes
        let frond = (((u * 64.0 + v * 40.0).fract() - 0.5).abs() * 2.0).powf(3.0) * h2((u * 32.0) as i32, (v * 48.0) as i32, 254);
        let mut c = mix3(hx(0x2a3e12), hx(0x5c7826), 0.25 + 0.6 * a + 0.3 * frond);
        if b > 0.66 {
            c = mix3(c, hx(0x9a6a2e), ((b - 0.66) * 3.0).min(0.7));
        }
        if a < 0.28 {
            c = mix3(c, hx(0x1e2a12), ((0.28 - a) * 4.0).min(0.8));
        }
        (mul(c, 0.78 + 0.35 * g), 0.25 + 0.55 * a + 0.2 * frond)
    });
    out(&im, 3.5, true, 0.9)
}

fn clad_tile() -> TexOut {
    // new profiled steel sheeting, silver-grey: a trapezoidal rib every third of a metre (six
    // to the 2 m repeat), the flats between a shade darker, a faint sheen across the sheets and
    // a lap every 2 m where one sheet meets the next
    let im = tile(256, |x, y, u, v| {
        let r = (u * 6.0).fract();
        // (the rib's crown, its two sloping webs, the flat pan)
        let (k, h) = if r < 0.12 {
            (1.06, 1.0)
        } else if r < 0.2 {
            (0.86, 1.0 - (r - 0.12) / 0.08)
        } else if r > 0.92 {
            (0.93, (r - 0.92) / 0.08)
        } else {
            (0.97, 0.0)
        };
        let n = fbm(u, v, 3, 3, 281);
        let mut c = mul(hx(0xb4b9bd), k * (0.94 + 0.08 * n + 0.02 * h2(x as i32, y as i32, 282)));
        if v < 0.012 {
            c = mul(c, 0.7);
        }
        (c, 0.3 + 0.5 * h)
    });
    out(&im, 3.0, true, 0.45)
}

fn seats_tile() -> TexOut {
    // a row of tip-up seats on the rake (v from the back of the tread at 0 down to its riser at
    // 1), four to the repeat: the red backs standing up, the seats in shadow under them, the
    // grey concrete tread in front and the riser's dark edge
    let im = tile(256, |x, y, u, v| {
        let s = (u * 4.0).fract();
        let gap = !(0.06..0.94).contains(&s);
        let red = hx(0xb0141c);
        let (c, h) = if v < 0.42 {
            // the seat back, its top rounded
            if gap { (hx(0x3a3c40), 0.2) } else { (mul(red, 0.82 + 0.3 * (1.0 - v / 0.42)), 0.9) }
        } else if v < 0.6 {
            if gap { (hx(0x3a3c40), 0.2) } else { (mul(red, 0.55), 0.6) }
        } else if v < 0.93 {
            (mul(hx(0x8c8a84), 0.9 + 0.1 * fbm(u, v, 6, 2, 291)), 0.3)
        } else {
            (hx(0x3a3a38), 0.1)
        };
        (mul(c, 0.94 + 0.08 * h2(x as i32, y as i32, 292)), h)
    });
    out(&im, 2.0, true, 0.7)
}

fn pitch_tile() -> TexOut {
    // a football pitch's turf, cut short and mown in stripes: the first half of the repeat
    // (along u) mown one way, the second the other
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 301);
        let blade = h2(x as i32, (y / 2.0) as i32, 302);
        let big = fbm(u, v, 3, 3, 303);
        let light = u < 0.5;
        let c = mix3(hx(if light { 0x4f8a34 } else { 0x386e28 }), hx(if light { 0x67a040 } else { 0x4c8434 }), 0.35 + 0.2 * big + 0.35 * blade);
        (mul(c, 0.9 + 0.15 * g), 0.4 + 0.3 * blade)
    });
    out(&im, 1.5, true, 0.9)
}

fn scar_tile() -> TexOut {
    // a worn path or the trampled top: pale sandstone grit and broken flags, black peat between,
    // tufts of grass hanging on
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 261);
        let a = fbm(u, v, 5, 4, 262);
        let grit = h2((x / 2.0) as i32, (y / 2.0) as i32, 263);
        let flag = fbm(u + 0.5, v + 0.2, 9, 2, 264);
        let mut c = mix3(hx(0x9a8a6c), hx(0xc8b896), a);
        let mut h = 0.4 + 0.2 * a;
        if a < 0.36 {
            c = mix3(c, hx(0x2c241c), ((0.36 - a) * 5.0).min(0.9));
            h = 0.25;
        }
        if flag > 0.62 {
            c = mix3(c, hx(0xb8a888), 0.6);
            h = 0.7 + 0.2 * (flag - 0.62);
        }
        if fbm(u, v + 0.6, 7, 3, 265) > 0.7 {
            c = mix3(c, hx(0x6a7a3a), 0.7);
        }
        (mul(c, 0.8 + 0.25 * g + 0.1 * grit), h + 0.1 * grit)
    });
    out(&im, 3.0, true, 0.95)
}

fn crag_tile() -> TexOut {
    // the crag's sandstone: buff and honey beds split by joints, weathered darker and greened at
    // the edges, rusty iron staining down the faces
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 271);
        let beds = 5.0;
        let row = (v * beds).floor();
        let fy = (v * beds).fract();
        let wob = fbm(u, v, 4, 3, 272);
        let n = 2.0 + (h2(row as i32, 1, 273) * 3.0).floor();
        let bx = u * n + h2(row as i32, 2, 273) + wob * 0.2;
        let fx = bx.fract();
        let r = h2(bx.floor() as i32, row as i32, 274);
        let mut c = mul(mix3(hx(0x9c8462), hx(0xc4aa80), r), 0.82 + 0.3 * wob);
        let stain = fbm(u * 0.5, v * 3.0, 6, 3, 275);
        if stain > 0.6 {
            c = mix3(c, hx(0x8a5a32), ((stain - 0.6) * 2.5).min(0.6));
        }
        let lichen = fbm(u, v, 11, 2, 276);
        if lichen > 0.68 {
            c = mix3(c, hx(0x8a9070), 0.5);
        }
        let joint = fx < 0.035 || fy < 0.06;
        let e = (fx - 0.035).min(1.0 - fx).min(fy - 0.06).min(1.0 - fy).max(0.0);
        (mul(c, if joint { 0.35 } else { 0.85 + 0.25 * g }), if joint { 0.1 } else { 0.45 + 0.4 * (e * 5.0).min(1.0) + 0.1 * r })
    });
    out(&im, 5.0, true, 0.95)
}

fn wet_sand_tile() -> TexOut {
    // the same sand, darkened and smoothed by the water standing in it
    let mut o = sand_tile();
    for px in o.rgba.chunks_exact_mut(4) {
        for c in &mut px[..3] {
            *c = (*c as f32 * 0.62) as u8;
        }
    }
    o.rough = 0.3;
    o
}

fn bank_tile() -> TexOut {
    // a beck's edge: dark peaty mud, shingle washed out of it, a few tussocks of grass
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 241);
        let mud = fbm(u, v, 5, 4, 242);
        let peb = fbm(u, v, 22, 2, 243);
        let tuft = fbm(u + 0.3, v, 7, 3, 244);
        let mut c = mul(mix3(hx(0x2e251b), hx(0x4a3d2d), mud), 0.85 + 0.25 * g);
        let mut h = 0.35 + 0.2 * mud;
        if peb > 0.64 {
            let r = h2(x as i32 / 3, y as i32 / 3, 245);
            c = mul(mix3(hx(0x57524a), hx(0x76716a), r), 0.75 + 0.3 * g);
            h = 0.6 + 0.3 * (peb - 0.6);
        }
        if tuft > 0.68 {
            c = mix3(c, mul(hx(0x5d6b34), 0.8 + 0.3 * g), 0.8);
        }
        (c, h)
    });
    out(&im, 3.0, true, 0.75)
}

fn stone_tile() -> TexOut {
    // dry-stone walling: irregular courses, no mortar
    let im = tile(256, |x, y, u, v| {
        let rows = 9.0;
        let row = (v * rows).floor();
        let fy = (v * rows).fract();
        let shift = h2(row as i32, 3, 231);
        let n = 5.0 + (h2(row as i32, 4, 231) * 3.0).floor();
        let bx = u * n + shift;
        let (ci, fx) = ((bx.floor() as i32).rem_euclid(n as i32), bx.fract());
        let r = h2(ci, row as i32, 232);
        let g = h2(x as i32, y as i32, 233);
        let gap = fx < 0.05 || fy < 0.1;
        let lichen = fbm(u, v, 6, 3, 234);
        let mut c = mul(mix3(hx(0x77736a), hx(0xa29c8c), r), 0.8 + 0.3 * g);
        if lichen > 0.66 {
            c = mix3(c, hx(0x9aa06a), 0.4);
        }
        let e = (fx - 0.05).min(1.0 - fx).min(fy - 0.1).min(1.0 - fy).max(0.0);
        (mul(c, if gap { 0.28 } else { 1.0 }), if gap { 0.15 } else { 0.45 + 0.4 * (e * 6.0).min(1.0) + 0.1 * r })
    });
    out(&im, 6.0, true, 0.95)
}

/// Sun direction (pointing from the ground towards the sun): low over the sea, early morning.
pub fn sun_dir() -> [f32; 3] {
    let v = [0.66f32, 0.33, -0.52];
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

/// Makes texture `t`: a generated one, or a photographic set's generated stand-in. A shipped
/// file is not made here (`shipped_png`).
pub fn generate(t: usize) -> TexOut {
    match TEXTURES[t].src {
        Src::Gen(f) | Src::Photo { stand_in: f, .. } => f(),
        Src::File => panic!("texture {} is shipped as a file, not generated", TEXTURES[t].name),
    }
}

/// The textures a client makes from `generate` (every one that is not a shipped file or a
/// photographic set): what `tools/maps` bakes into `game/assets-webgpu/ktx2/gen/`, and what a
/// client generates at start-up when it has no baked copy (`webgpu/src/lib.rs`).
pub fn generated() -> impl Iterator<Item = usize> {
    (0..T_COUNT).filter(|t| shipped_png(*t).is_none())
}

/// FNV-1a over everything a generated texture is: size, colour, normal, emission and roughness
/// maps, and its flags. A baked copy is the generator's while this is what was baked
/// (`ktx2/gen/index.txt`, tested in `tests::the_baked_textures_are_what_generate_makes`).
pub fn fingerprint(t: &TexOut) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |b: &[u8]| {
        for x in b {
            h = (h ^ *x as u64).wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(&t.w.to_le_bytes());
    eat(&t.h.to_le_bytes());
    eat(&t.rgba);
    for m in [&t.normal, &t.emission, &t.rough_map] {
        eat(&[m.is_some() as u8]);
        if let Some(m) = m {
            eat(m);
        }
    }
    eat(&t.rough.to_bits().to_le_bytes());
    eat(&[t.alpha as u8]);
    h
}

/// The roughness a generated texture `t` is drawn with: its surface's (`SurfaceTraits::rough`:
/// wet-looking things low, masonry and soil high; the tarmac's damp patches are in its roughness
/// map), or else the uniform value it was made with (`TexOut::rough`).
pub fn generated_rough(t: usize, made: f32) -> f32 {
    traits(t).rough.unwrap_or(made.clamp(0.08, 1.0))
}

/// Does a generated texture cut through anywhere (alpha under a half, where it has alpha)?
pub fn cuts(o: &TexOut) -> bool {
    o.alpha && o.rgba.chunks_exact(4).any(|p| p[3] < 128)
}

/// The mean colour of RGBA8 sRGB texels as sRGB bytes (never quite black), averaged as light, as
/// the mips average it: what a texture comes to in the distance.
pub fn mean_colour(rgba: &[u8]) -> [u8; 3] {
    let lut: Vec<f32> = (0..256)
        .map(|i| {
            let c = i as f32 / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        })
        .collect();
    let back: Vec<u8> = (0..4097)
        .map(|i| {
            let v = i as f32 / 4096.0;
            let c = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
            (c * 255.0 + 0.5).clamp(0.0, 255.0) as u8
        })
        .collect();
    let n = (rgba.len() / 4).max(1) as f32;
    [0, 1, 2].map(|k| back[(rgba.chunks_exact(4).map(|p| lut[p[k] as usize]).sum::<f32>() / n * 4096.0 + 0.5) as usize].max(1))
}

/// The parts of a generated texture that are baked, each a file `<name><part>.<family>.ktx2`:
/// the colour, and the normal map with its roughness map, and the emission, where it has them.
pub fn baked_parts(o: &TexOut) -> Vec<&'static str> {
    let mut p = vec![""];
    if o.normal.is_some() {
        p.extend(["_n", "_r"]);
    }
    if o.emission.is_some() {
        p.push("_e");
    }
    p
}

/// The line of `ktx2/gen/index.txt` that says what a client needs of generated texture `t` (made
/// as `o`) besides its files, and which generator output they were made from:
/// `<name> <fingerprint> <w>x<h> rough=<r> mean=<rrggbb>[ cut][ lit][ normal]`. `tools/maps`
/// writes it, followed by its files' hashes; a client reads it in place of generating.
pub fn baked_entry(t: usize, o: &TexOut) -> String {
    let m = mean_colour(&o.rgba);
    format!(
        "{} {:016x} {}x{} rough={} mean={:02x}{:02x}{:02x}{}{}{}",
        name(t),
        fingerprint(o),
        o.w,
        o.h,
        generated_rough(t, o.rough),
        m[0],
        m[1],
        m[2],
        if cuts(o) { " cut" } else { "" },
        if o.emission.is_some() { " lit" } else { "" },
        if o.normal.is_some() { " normal" } else { "" },
    )
}

/// Measures of a generated texture, for the tests of each painter (in its own file).
#[cfg(test)]
pub(crate) mod probe {
    use super::TexOut;

    /// (u0, v0, u1, v1), v down the image.
    pub(crate) type Rect = (f32, f32, f32, f32);

    /// The texels of a rectangle, by index.
    pub(crate) fn texels(o: &TexOut, r: Rect) -> Vec<usize> {
        let (w, h) = (o.w as usize, o.h as usize);
        let px = |a: f32, n: usize| ((a * n as f32).round() as usize).min(n);
        let (x0, y0, x1, y1) = (px(r.0, w), px(r.1, h), px(r.2, w), px(r.3, h));
        (y0..y1).flat_map(|y| (x0..x1).map(move |x| y * w + x)).collect()
    }

    pub(crate) fn rgb(b: &[u8], i: usize) -> [f32; 3] {
        [0, 1, 2].map(|k| b[i * 4 + k] as f32 / 255.0)
    }

    /// The share of a rectangle's texels that are not cut away.
    pub(crate) fn opaque(o: &TexOut, r: Rect) -> f32 {
        let t = texels(o, r);
        t.iter().filter(|i| o.rgba[**i * 4 + 3] >= 128).count() as f32 / t.len().max(1) as f32
    }

    /// The mean colour of a rectangle's texels that are not cut away (`b`: the colour, or the
    /// emission).
    pub(crate) fn mean_of(o: &TexOut, b: &[u8], r: Rect) -> [f32; 3] {
        let t: Vec<usize> = texels(o, r).into_iter().filter(|i| o.rgba[*i * 4 + 3] >= 128).collect();
        let mut m = [0.0; 3];
        for i in &t {
            let c = rgb(b, *i);
            (0..3).for_each(|k| m[k] += c[k] / t.len() as f32);
        }
        m
    }

    pub(crate) fn mean(o: &TexOut, r: Rect) -> [f32; 3] {
        mean_of(o, &o.rgba, r)
    }

    /// How much the colour of a rectangle varies: the mean distance of its texels (those not
    /// cut away) from their mean, summed over the channels.
    pub(crate) fn spread(o: &TexOut, r: Rect) -> f32 {
        let m = mean(o, r);
        let t: Vec<usize> = texels(o, r).into_iter().filter(|i| o.rgba[*i * 4 + 3] >= 128).collect();
        t.iter().map(|i| rgb(&o.rgba, *i).iter().zip(m).map(|(a, b)| (a - b).abs()).sum::<f32>()).sum::<f32>() / t.len().max(1) as f32
    }

    /// The mean difference (summed over the channels) between two rectangles of the same size.
    pub(crate) fn differ(o: &TexOut, a: Rect, b: Rect) -> f32 {
        let (ta, tb) = (texels(o, a), texels(o, b));
        let n = ta.len().min(tb.len());
        (0..n).map(|k| rgb(&o.rgba, ta[k]).iter().zip(rgb(&o.rgba, tb[k])).map(|(x, y)| (x - y).abs()).sum::<f32>()).sum::<f32>() / n.max(1) as f32
    }

    pub(crate) fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
        a.iter().zip(b).map(|(x, y)| (x - y).abs()).sum()
    }

    pub(crate) fn hex(c: u32) -> [f32; 3] {
        [(c >> 16) & 255, (c >> 8) & 255, c & 255].map(|k| k as f32 / 255.0)
    }

    /// How a tiling texture meets itself: the difference between strips 6 texels wide either
    /// side of its edge (the last and the first columns; then rows), against the same either
    /// side of lines inside it. About 1 where it tiles without a seam.
    pub(crate) fn seams(o: &TexOut) -> (f32, f32) {
        seams_in(o, (0.0, 0.0, 1.0, 1.0))
    }

    /// `seams` for a part of a texture that tiles in itself (an atlas cell).
    pub(crate) fn seams_in(o: &TexOut, r: Rect) -> (f32, f32) {
        let (ox, oy) = ((r.0 * o.w as f32).round() as usize, (r.1 * o.h as f32).round() as usize);
        let (w, h) = ((r.2 * o.w as f32).round() as usize - ox, (r.3 * o.h as f32).round() as usize - oy);
        // (blocks this wide either side of a line, this long along it: long enough that the
        // texel-to-texel grain averages out and what is left is the picture's)
        const S: usize = 6;
        const L: usize = 32;
        // mean colour of the columns [x0, x0 + S) (wrapping) over the rows [y0, y0 + L)
        let block = |x0: usize, y0: usize, across: bool| {
            let mut m = [0.0f32; 3];
            for a in 0..S {
                for b in 0..L {
                    let (x, y) = if across { ((x0 + a) % w, (y0 + b) % h) } else { ((y0 + b) % w, (x0 + a) % h) };
                    let c = rgb(&o.rgba, (oy + y) * o.w as usize + ox + x);
                    (0..3).for_each(|k| m[k] += c[k] / (S * L) as f32);
                }
            }
            m
        };
        let line = |at: usize, across: bool| {
            let n = if across { h } else { w };
            let along = if across { w } else { h };
            (0..n / L).map(|j| dist(block((at + along - S) % along, j * L, across), block(at % along, j * L, across))).sum::<f32>() / (n / L) as f32
        };
        let ratio = |across: bool| {
            let n = if across { w } else { h };
            let inside = (1..16).map(|k| line(k * n / 16, across)).sum::<f32>() / 15.0;
            line(0, across) / inside.max(1e-4)
        };
        (ratio(true), ratio(false))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every texture `generate` makes, made once for the tests here (in parallel): by id, its
    /// `fingerprint` and its line of the bake's index (`baked_entry`), with the files it is baked
    /// into.
    fn made() -> &'static std::collections::BTreeMap<usize, (u64, String, Vec<&'static str>)> {
        static MADE: std::sync::OnceLock<std::collections::BTreeMap<usize, (u64, String, Vec<&'static str>)>> = std::sync::OnceLock::new();
        MADE.get_or_init(|| {
            let ids: Vec<usize> = generated().collect();
            std::thread::scope(|sc| {
                let hs: Vec<_> = ids
                    .iter()
                    .map(|t| {
                        sc.spawn(move || {
                            let o = generate(*t);
                            (*t, (fingerprint(&o), baked_entry(*t, &o), baked_parts(&o)))
                        })
                    })
                    .collect();
                hs.into_iter().map(|h| h.join().unwrap()).collect()
            })
        })
    }

    /// Hash of what a texture is drawn with: for one backed by a photographic set, the bytes of
    /// its three shipped files and its metres per repeat; otherwise what `generate` makes.
    fn slot_hash(t: usize) -> u64 {
        let Some((set, _, u, v)) = photo(t) else { return made()[&t].0 };
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/..");
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for f in [format!("{root}/game/assets/surf_{set}.png"), format!("{root}/game/assets-webgpu/surf_{set}_n.png"), format!("{root}/game/assets-webgpu/surf_{set}_r.png")] {
            let b = std::fs::read(&f).unwrap_or_else(|e| panic!("{f}: {e} (run tools/maps -- --surf)"));
            for x in b.iter().chain(u.to_le_bytes().iter()).chain(v.to_le_bytes().iter()) {
                h = (h ^ *x as u64).wrapping_mul(0x0100_0000_01b3);
            }
        }
        h
    }

    /// What every texture that is not a shipped file hashed to when this was written
    /// (`slot_hash`: the photographic sets' files, the generated textures' pixels), by name. A
    /// change meant to alter a texture, or a texture or set added, replaced or re-graded,
    /// updates its line: run
    /// `TEX_GOLDEN=1 cargo test -p chore_map --release every_texture_slot -- --nocapture`
    /// and copy the table it prints; say what changed and why in the commit message, not here.
    const GOLDEN: &[(&str, u64)] = &[
        ("aircrete", 0x9a5dbbf27847368b),
        ("allot", 0xe85dc9ebd5aced5b),
        ("atlas1", 0x4542a4e69e237746),
        ("atlas2", 0x69f1187253f32f0e),
        ("atlas3", 0xc8e2f583ded575b6),
        ("bank", 0xa0150cdd212bec9d),
        ("binder", 0x1ee72e085b4afc0a),
        ("block", 0xed57756a669d0ef4), // photo: concrete_blocks
        ("board", 0x4edb2e5ad0a6102d),
        ("bracken", 0x8b1ddf65ac5cec14),
        ("brick", 0x99e4419942944959), // photo: brick_estate
        ("brick_buff", 0x60c96f997534a1b0),
        ("brick_eb", 0x25a6187bd6a8ae5b), // photo: brick_english
        ("brick_new", 0xb2fe5509947ea2ff),
        ("burnt", 0x2c80a2b020ce6cc3),
        ("clad", 0xf3f07c6dbab9b24e),
        ("cobble", 0x693bf040653067dd), // photo: setts
        ("concrete", 0x5c8eb35bf6301bb8),
        ("corrug", 0x963e3d4b9961691b), // photo: corrugated_painted
        ("corrug_rust", 0x9e7f38df93b8b2a5), // photo: corrugated_rusty
        ("crag", 0xf2e9b9ecbeb63ace),
        ("crop", 0x9a3ee8ea57245729),
        ("decals", 0xea7babd2eab41c83),
        ("deck", 0x8ac54e70bf9cea0b),
        ("dial", 0x8f9b5e7da9b2f305),
        ("felt", 0x74c1c9fdce4c6022),
        ("fence", 0xfbcfc24b69d5f49b),
        ("field", 0xbde1b73dd4b0249c),
        ("foliage", 0x4c19fef9ae3a91f6),
        ("garage_door", 0xa879f8e3f65681b9),
        ("grass", 0x044efecd7deffd0c),
        ("hedge", 0xf05e63cc5a292eee),
        ("hedgerow", 0x751730c45d820535),
        ("heras", 0xca21b27b06c66e47),
        ("hoarding", 0x737e84cb3e609a36),
        ("holder", 0x39afe6bef16eeb42),
        ("interlock", 0xda92ff6471c6626f),
        ("limestone", 0x47b0730df9e262ec),
        ("limestone_top", 0x49e74ebd4bd476f6),
        ("moor", 0x494cb17c5b236593),
        ("osb", 0x32425644cced0a8f),
        ("panel", 0xf95c74ef0ec5dcfe), // photo: concrete_panels
        ("pantile", 0xf55b6c180ea33396), // photo: pantile
        ("pave", 0x930d13be411bf70a),
        ("pebble", 0xbd54b2cc65b9f7a8),
        ("piebald", 0xb01608d025397d1a),
        ("pitch", 0x2ecf7832949e82b8),
        ("prison_stone", 0x7e3758040ab63335), // photo: prison_stone
        ("quay_granite", 0x5eb2aa7cb928aa62), // photo: quay_granite
        ("rail", 0xc16b963defcfc7f6),
        ("render", 0xbb133fb152860f27), // photo: render
        ("rubble", 0x969c4ae4d51e9d23),
        ("sand", 0xa614d1fa362f58fd),
        ("scar", 0xc8ce93ba0f9df782),
        ("seats", 0x2df83cfdd1c87eee),
        ("slate", 0xaf1626ece18420e3),
        ("softtrees", 0xb8a4b34e4170c610),
        ("soil", 0xb3932a6c6e0a7db6),
        ("stone", 0xb7f96c2a551c56ca),
        ("subsoil", 0xd1c98aa6d0e385f2),
        ("tarmac", 0xfcb55505d9d49d6e),
        ("topsoil", 0x3ade658f7f9231c9),
        ("tower", 0xed558d873acd0c0d),
        ("townhall", 0xc523c2e15f0e1f04),
        ("townhall_ashlar", 0xea81e15547052c35),
        ("verge", 0x0c7d67a5e88c7d4e),
        ("walling", 0x0a39e36ca8c541d9),
        ("water", 0xe6e9faede0034cd1),
        ("wetsand", 0x05ad29633981ee80),
    ];

    /// Writes a generated texture's colour (and emission, `<file>.em.ppm`; normal map,
    /// `<file>.n.ppm`; roughness map, `<file>.r.pgm`) as PPM files to look
    /// at: `TEX_DUMP=<name or id> TEX_DUMP_TO=<file.ppm> cargo test -p chore_map --release dump_texture -- --ignored`.
    #[test]
    #[ignore]
    fn dump_texture() {
        let (Ok(id), Ok(to)) = (std::env::var("TEX_DUMP"), std::env::var("TEX_DUMP_TO")) else { return };
        let id = find(&id).or_else(|| id.parse().ok()).expect("TEX_DUMP: a texture's name (tex::TEXTURES) or id");
        let o = generate(id);
        let ppm = |b: &[u8]| {
            let mut v = format!("P6 {} {} 255\n", o.w, o.h).into_bytes();
            // (what is cut away shows magenta)
            v.extend(b.chunks(4).flat_map(|p| if o.alpha && p[3] < 128 { [255, 0, 255] } else { [p[0], p[1], p[2]] }));
            v
        };
        std::fs::write(&to, ppm(&o.rgba)).unwrap();
        if let Some(e) = &o.emission {
            std::fs::write(format!("{to}.em.ppm"), ppm(e)).unwrap();
        }
        if let Some(n) = &o.normal {
            std::fs::write(format!("{to}.n.ppm"), ppm(n)).unwrap();
        }
        if let Some(r) = &o.rough_map {
            let mut v = format!("P5 {} {} 255\n", o.w, o.h).into_bytes();
            v.extend(r.iter().map(|x| if *x == 0 { (o.rough * 255.0) as u8 } else { *x }));
            std::fs::write(format!("{to}.r.pgm"), v).unwrap();
        }
    }

    /// Characterisation: every texture that is not a shipped file is drawn with what it was (the
    /// files of the photographic sets, or what `generate` makes).
    #[test]
    fn every_texture_slot_is_as_it_was() {
        let ids: Vec<usize> = (0..T_COUNT).filter(|t| !matches!(TEXTURES[*t].src, Src::File)).collect();
        let got: Vec<(&str, u64)> = ids.iter().map(|t| (name(*t), slot_hash(*t))).collect();
        if std::env::var("TEX_GOLDEN").is_ok() {
            println!("    const GOLDEN: &[(&str, u64)] = &[");
            for (n, h) in &got {
                let what = photo(find(n).unwrap()).map(|p| format!(" // photo: {}", p.0)).unwrap_or_default();
                println!("        ({n:?}, 0x{h:016x}),{what}");
            }
            println!("    ];");
        }
        let golden: std::collections::BTreeMap<&str, u64> = GOLDEN.iter().copied().collect();
        let changed: Vec<&str> = got.iter().filter(|(n, h)| golden.get(n) != Some(h)).map(|(n, _)| *n).collect();
        let gone: Vec<&str> = golden.keys().filter(|n| find(n).is_none_or(|t| matches!(TEXTURES[t].src, Src::File))).copied().collect();
        assert!(changed.is_empty() && gone.is_empty(), "textures changed or added: {changed:?}; gone: {gone:?} (GOLDEN says how to update them when that is meant)");
    }

    /// The generated textures the client downloads in place of generating them
    /// (`game/assets-webgpu/ktx2/gen/`) are what `generate` makes now: each has its line in the
    /// bake's index, made from the same output (`baked_entry`: the fingerprint, size, roughness,
    /// mean colour and flags), and every file that line names is there with the bytes `tools/maps`
    /// wrote; nothing is baked that is no longer generated.
    #[test]
    fn the_baked_textures_are_what_generate_makes() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../game/assets-webgpu/ktx2/gen");
        let run = "run `cargo run --release --manifest-path tools/maps/Cargo.toml -- --gen` and commit game/assets-webgpu \
                   (on the build machine: CAG_SLOT=<slot> harness/remote.sh sh '<that command>', then fetch \
                   game/assets-webgpu/ back as harness/README.md says)";
        let index = std::fs::read_to_string(dir.join("index.txt")).unwrap_or_else(|e| panic!("game/assets-webgpu/ktx2/gen/index.txt: {e}; {run}"));
        let fnv = |p: &std::path::Path| std::fs::read(p).ok().map(|b| format!("{:016x}", b.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ *x as u64).wrapping_mul(0x0100_0000_01b3))));
        let mut baked: std::collections::BTreeMap<&str, &str> = index.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).filter_map(|l| Some((l.split(' ').next()?, l))).collect();
        let mut stale = vec![];
        for (t, (_, entry, parts)) in made() {
            let n = name(*t);
            let Some(line) = baked.remove(n) else {
                stale.push(format!("{n}: not baked"));
                continue;
            };
            if !line.starts_with(&format!("{entry} ")) {
                stale.push(format!("{n}: made differently now (baked: {line:.80}...; now: {entry})"));
                continue;
            }
            let files: std::collections::BTreeMap<&str, &str> = line[entry.len()..].split_whitespace().filter_map(|w| w.split_once('=')).collect();
            for part in parts {
                for fam in ["bc", "astc"] {
                    let f = format!("{n}{part}.{fam}.ktx2");
                    match files.get(f.as_str()) {
                        None => stale.push(format!("{f}: not in the index")),
                        Some(h) if fnv(&dir.join(&f)).as_deref() != Some(*h) => stale.push(format!("{f}: missing, or not the file baked")),
                        _ => {}
                    }
                }
            }
        }
        for n in baked.keys() {
            stale.push(format!("{n}: baked, but no longer generated"));
        }
        assert!(stale.is_empty(), "the baked generated textures are out of date with tex.rs: {run}\n{}", stale.join("\n"));
    }

    /// The table is what the ids hang on: in order of name (the build checks), `find` and `id`
    /// agree, and every texture is made one way or shipped as a file of its name.
    #[test]
    fn textures_are_found_by_name() {
        for (t, d) in TEXTURES.iter().enumerate() {
            assert_eq!(find(d.name), Some(t));
            assert_eq!(id(d.name), t);
            assert_eq!(d.png, format!("{}.png", d.name));
        }
        assert!(TEXTURES.windows(2).all(|w| w[0].name < w[1].name));
        assert_eq!(name(T_TARMAC), "tarmac");
        assert_eq!(shipped_png(T_STRAY_TERRIER), Some("hound_blacktan.png"));
        assert_eq!(shipped_png(T_BRICK), Some("surf_brick_estate.png"));
        assert_eq!(shipped_png(T_GRASS), None);
    }
}
