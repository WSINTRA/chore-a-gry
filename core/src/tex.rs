//! Procedural textures: everything the town is painted with is generated here at start-up.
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
/// The soft clocks' small seconds dial: its middle (b of the face's unit disc) and radius.
pub(crate) use dial::SUB as DIAL_SUB;
pub(crate) mod decals;
mod fronts;
pub(crate) mod garage;
mod limestone;
pub(crate) mod hedge;
mod superstore;
mod works;
pub(crate) use superstore::{KIT_ALU, KIT_AUTO, KIT_M, KIT_MAT, KIT_MIND, KIT_SENSOR, KIT_STRIP, KIT_TRANSOM, LOBBY_M};

pub(crate) type C3 = [f32; 3];

pub fn hx(hex: u32) -> C3 {
    [((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0]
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
// Tiling surfaces
// ---------------------------------------------------------------------------------------------

pub const T_TARMAC: usize = 0;
pub const T_PAVE: usize = 1;
pub const T_GRASS: usize = 2;
pub const T_BRICK: usize = 3;
pub const T_BRICK_BUFF: usize = 4;
pub const T_PEBBLE: usize = 5;
pub const T_CONCRETE: usize = 6;
pub const T_SLATE: usize = 7;
pub const T_PANTILE: usize = 8;
pub const T_CORRUG: usize = 9;
pub(crate) const T_FENCE: usize = 10;
pub(crate) const T_HEDGE: usize = 11;
pub const T_SAND: usize = 12;
pub const T_COBBLE: usize = 13;
pub const T_WATER: usize = 14;
pub(crate) const T_FELT: usize = 15;
pub(crate) const T_FOLIAGE: usize = 16;
pub(crate) const T_RAIL: usize = 17;
pub(crate) const T_PIEBALD: usize = 18;
pub const T_ATLAS1: usize = 19;
pub const T_ATLAS2: usize = 20;
/// Reserved, unused: the painted sky of the retired WebGL client's dome. Nothing draws it and
/// the client loads nothing for it; the slot stays so that the slots after it keep their
/// numbers. `generate` gives it (as any id it does not know) the old sky.
pub const T_RESERVED_21: usize = 21;
pub const T_FIELD: usize = 22;
pub const T_CROP: usize = 23;
pub const T_MOOR: usize = 24;
pub(crate) const T_STONE: usize = 25;
/// Leaf and bark atlas rendered in Blender (game/assets/trees.png); not generated here.
pub const T_TREES: usize = 26;
/// Baked atlases of the Blender-built wagon and horse (assets/vardo.py, assets/horse.py).
pub const T_VARDO: usize = 27;
pub(crate) const T_HORSE: usize = 28;
/// Baked atlas of the Blender-built player (assets/player.py).
pub const T_PLAYER: usize = 29;
/// The cob's other coats (same mesh and unwrap as T_HORSE): bay, skewbald, dapple grey.
pub const T_HORSE_BAY: usize = 30;
pub(crate) const T_HORSE_SKEW: usize = 31;
pub(crate) const T_HORSE_GREY: usize = 32;
/// The trap, the running dog and the hare (assets/cart.py, hound.py, hare.py).
pub const T_CART: usize = 33;
pub(crate) const T_HOUND: usize = 34;
pub(crate) const T_HARE: usize = 35;
/// Baked atlases of the Blender-built vehicles (`meshgen::CAR_NAMES`, assets/cars.py), people
/// (`meshgen::PERSON_NAMES`, assets/people.py) and props (`meshgen::PROP_NAMES`, assets/props.py):
/// one texture id each, in the order of those lists.
pub const T_CARS: usize = 36;
pub(crate) const T_PEOPLE: usize = T_CARS + 8;
pub(crate) const T_PROPS: usize = T_PEOPLE + crate::meshgen::PERSON_COUNT;
/// A beck's banks at the waterline: mud and shingle (generated; after the shipped atlases).
pub const T_BANK: usize = T_PROPS + crate::meshgen::PROP_COUNT;
/// The sand the tide has just left: darker and glossy (generated).
pub const T_WETSAND: usize = T_BANK + 1;
/// Surfaces the town needed besides the first generated set (each backed by a photographic set,
/// see `PHOTO`, with a generated stand-in in `generate`): English-bond brick (Victorian
/// industrial walls), the prison's sandstone ashlar, the granite of the quays, cement render,
/// rusted corrugated sheeting, concrete block and board-marked concrete panels.
pub const T_BRICK_EB: usize = T_WETSAND + 1;
pub const T_PRISON_STONE: usize = T_BRICK_EB + 1;
pub const T_QUAY_GRANITE: usize = T_PRISON_STONE + 1;
pub const T_RENDER: usize = T_QUAY_GRANITE + 1;
pub const T_CORRUG_RUST: usize = T_RENDER + 1;
pub const T_BLOCK: usize = T_CORRUG_RUST + 1;
pub const T_PANEL: usize = T_BLOCK + 1;
/// Baked atlases of the third-party models (`meshgen::PropModel::BsBusStop` .., assets/blendswap.py)
/// and of ours made after them (`PropModel::PrisonGate`), after every other slot so that adding
/// one renumbers nothing.
pub const T_BLENDSWAP: usize = T_PANEL + 1;
/// The hill ewe (assets/sheep.py) and her other colours (same mesh and unwrap): a Swaledale, a
/// muddy fleece, a lamb (`world::SheepSpot::coat`, `SHEEP_COATS`).
pub const T_SHEEP: usize = T_BLENDSWAP + crate::meshgen::BLENDSWAP_COUNT;
pub(crate) const T_SHEEP_SWALE: usize = T_SHEEP + 1;
pub(crate) const T_SHEEP_DARK: usize = T_SHEEP + 2;
pub(crate) const T_SHEEP_LAMB: usize = T_SHEEP + 3;
/// The town bus's atlas (assets/bus.py, `meshgen::car_tex`), after every other slot.
pub const T_BUS: usize = T_SHEEP + 4;
/// The atlases of the named cast who have models after the townspeople's (`meshgen::cast_person`:
/// the lads, the dealer, Brenda), after every other slot.
pub const T_CAST_MORE: usize = T_BUS + 1;
/// The third facade atlas: the shop fronts that came after the first two were full (`fronts.rs`),
/// after every other slot so that adding it renumbered nothing.
pub const T_ATLAS3: usize = T_CAST_MORE + crate::meshgen::CAST_MORE;
/// The townsfolk's atlases (`meshgen::FOLK`, assets/people.py) and what they carry
/// (`meshgen::folk_props`), after every other slot.
pub const T_FOLK: usize = T_ATLAS3 + 1;
pub const T_FOLK_PROP: usize = T_FOLK + crate::meshgen::FOLK_COUNT;
/// The stray dogs' coats (assets/hound.py's variants, on the running dog's mesh and unwrap): a
/// brindle mongrel, a black-and-tan terrier cross, a scruffy grey (`STRAY_COATS`), after every
/// other slot.
pub(crate) const T_STRAY_BRINDLE: usize = T_FOLK_PROP + 1;
pub(crate) const T_STRAY_TERRIER: usize = T_FOLK_PROP + 2;
pub(crate) const T_STRAY_GREY: usize = T_FOLK_PROP + 3;
/// The Quarry's cover (`roads::hill::Cover`, generated; after every other slot): bracken, high and
/// green in August; bare trampled sandstone grit and peat (the top, the worn paths); the crag's
/// jointed sandstone and its scree.
pub const T_BRACKEN: usize = T_STRAY_GREY + 1;
pub const T_SCAR: usize = T_STRAY_GREY + 2;
pub const T_CRAG: usize = T_STRAY_GREY + 3;
/// The council lock-ups' doors, sixteen to an atlas (`tex/garage.rs`: steel up-and-over, a bare
/// rusted one, timber side-hung pairs), after every other slot.
pub const T_GARAGE_DOOR: usize = T_CRAG + 1;
/// The allotments' atlas of alpha-cut cards (`tex/allot.rs`: bean, pea and crop leaves, netting,
/// carpet, and the canes' flat colours), after every other slot (after the garage doors: both
/// branches took T_CRAG + 1, and the later merged moved to the end, integration E).
pub const T_ALLOT: usize = T_GARAGE_DOOR + 1;
/// Dug allotment soil (generated, `tex/allot.rs`; after every other slot): the plots' beds.
pub const T_SOIL: usize = T_ALLOT + 1;
/// Beck Lane Ground (`town/stadium.rs`, generated; after every other slot): the stands' silver
/// profiled steel cladding, the rows of red seats on a rake (a row a repeat of `tile_m`'s v,
/// four seats its u), and the pitch mown in stripes (two stripes a repeat of u). (The branch
/// took T_CRAG + 1 to + 3, as the garage doors and the allotments had; merged after them, they
/// move to the end, integration E.)
pub const T_CLAD: usize = T_SOIL + 1;
pub const T_SEATS: usize = T_SOIL + 2;
pub const T_PITCH: usize = T_SOIL + 3;
/// The soft clocks' face (`tex/dial.rs`, `clocks.rs`; generated): a pocket watch's enamel dial
/// and its brass bezel filling the square.
pub const T_DIAL: usize = T_PITCH + 1;
/// The cob's further coats (assets/horse.py, 2026-11-26; same mesh, unwrap and maps as
/// T_HORSE), after the dial: `HORSE_MORE` of them, in the order of `coats` from
/// `coats::CHESTNUT` (`meshgen::HORSE_MORE_PNG` names their files).
pub const T_HORSE_MORE: usize = T_DIAL + 1;
pub const HORSE_MORE: usize = 9;
/// The moor's dry-stone walls (gritstone rubble, `tex/works.rs`), a gas holder's riveted lifts
/// and a cooling tower's weathered shell (`town/works.rs`), generated, after the coats.
pub const T_RUBBLE: usize = T_HORSE_MORE + HORSE_MORE;
pub const T_HOLDER: usize = T_RUBBLE + 1;
pub const T_TOWER: usize = T_RUBBLE + 2;
/// The Quarry's crag, its fallen blocks and the cap's pavement and boulders (`town/rock.rs`,
/// generated, `tex/limestone.rs`; after the works): pale cream-grey weathered limestone,
/// laid on in world metres.
pub const T_LIMESTONE: usize = T_TOWER + 1;
/// The same stone's tops (what looks up: the clints of the pavement, the tops of blocks and
/// ledges), weathered flat with no beds to show.
pub const T_LIMESTONE_TOP: usize = T_TOWER + 2;
/// A farm's collie (`town/farm.rs`): the stray dogs' running dog in a black-and-white working
/// coat (assets/hound.py's `collie` variant, `hound_collie.png`), after the limestone.
pub(crate) const T_COLLIE: usize = T_LIMESTONE_TOP + 1;
/// Estate agents' boards and graffiti, each its own picture, put on walls by where they stand
/// (`tex/decals.rs`, `Gen::agent_board`, `Gen::graffiti`; generated, cut out; after the collie).
pub const T_DECALS: usize = T_COLLIE + 1;
/// A burnt-out car's finish: soot, rust, primer (`tex/decals.rs` `burnt_tile`; generated), drawn by the client's `Mat::Burnt` over a wreck's own relief.
pub const T_BURNT: usize = T_COLLIE + 2;
/// The field hedges' atlas (`tex/hedge.rs`, generated; after the burnt finish): the species'
/// leaf sprays, the hedges' bodies, the verge's tall plants, a laid hedge's stems, and flat
/// colours for gates, posts and wire. Drawn by `town/hedge.rs` in the cells' planting.
pub const T_HEDGEROW: usize = T_BURNT + 1;
pub const T_COUNT: usize = T_HEDGEROW + 1;

/// Texture slots backed by a photographic texture set instead of a generated texture.
///
/// One line a slot: the slot, the set (a folder `assets/textures/<set>/` holding `color`, `normal`
/// (OpenGL convention), `rough` and optionally `ao`, `metal` maps and a `set.txt`), and the
/// metres one repeat of the set covers across and down. `tools/maps` turns the folder into
/// `game/assets/surf_<set>.png` (colour) and `game/assets-webgpu/surf_<set>_n.png`, `_r.png`
/// (normal; roughness and metallic), which the client loads in place of `generate(t)`. A slot
/// without a line here stays generated. `assets/MAPS.md`, "Photographic surfaces".
macro_rules! photo {
    ($($t:ident => $set:literal, $u:expr, $v:expr;)*) => {
        /// (slot, set, colour file in `game/assets/`, metres across, metres down)
        pub const PHOTO: &[(usize, &str, &str, f32, f32)] = &[$(($t, $set, concat!("surf_", $set, ".png"), $u, $v)),*];
    };
}

photo! {
    T_BRICK => "brick_estate", 1.4, 1.4;
    T_BRICK_EB => "brick_english", 1.25, 1.25;
    T_RENDER => "render", 3.0, 3.0;
    T_PANEL => "concrete_panels", 4.0, 4.0;
    T_BLOCK => "concrete_blocks", 0.9, 0.9;
    T_CORRUG => "corrugated_painted", 2.0, 2.0;
    T_CORRUG_RUST => "corrugated_rusty", 2.0, 2.0;
    T_PRISON_STONE => "prison_stone", 3.0, 3.0;
    T_QUAY_GRANITE => "quay_granite", 2.0, 2.0;
    T_PANTILE => "pantile", 2.2, 2.2;
    T_COBBLE => "setts", 2.0, 2.0;
}

fn photo_line(t: usize) -> Option<usize> {
    PHOTO.iter().position(|p| p.0 == t)
}

/// The colour file (in `game/assets/`) of a slot backed by a photographic set.
pub fn photo_png(t: usize) -> Option<&'static str> {
    Some(PHOTO[photo_line(t)?].2)
}

/// What a `gfx::Mat::Tint` colour is multiplied by besides the texture: the tinted parts are
/// baked in a neutral grey (0.8 on the cars, about 0.6 on the wheelie bin), not white.
pub fn tint_gain(t: usize) -> f32 {
    if is_car(t) { 1.25 } else { 1.6 }
}
/// Is this the atlas of a vehicle (painted metal: a client may give it a polished finish)?
pub fn is_car(t: usize) -> bool {
    (T_CARS..T_PEOPLE).contains(&t) || t == T_BUS
}
/// Horse coat textures, indexed by `world::HorseSpot::coat` (the numbers in `coats`).
pub const HORSE_COATS: [usize; crate::coats::COATS] = {
    let mut c = [T_HORSE, T_HORSE_BAY, T_HORSE_SKEW, T_HORSE_GREY, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let mut i = 0;
    while i < HORSE_MORE {
        c[4 + i] = T_HORSE_MORE + i;
        i += 1;
    }
    c
};
/// Sheep colours, indexed by `world::SheepSpot::coat`: Mule, Swaledale, muddy, lamb.
pub const SHEEP_COATS: [usize; 4] = [T_SHEEP, T_SHEEP_SWALE, T_SHEEP_DARK, T_SHEEP_LAMB];
/// The stray dogs' coats, indexed by `strays::Stray::coat`.
pub const STRAY_COATS: [usize; 3] = [T_STRAY_BRINDLE, T_STRAY_TERRIER, T_STRAY_GREY];

/// Metres covered by one repeat of each tiling texture (u, v).
pub fn tile_m(t: usize) -> (f32, f32) {
    if let Some(i) = photo_line(t) {
        return (PHOTO[i].3, PHOTO[i].4);
    }
    match t {
        T_TARMAC => (6.0, 6.0),
        T_PAVE => (2.4, 2.4),
        T_GRASS => (5.0, 5.0),
        T_BRICK | T_BRICK_BUFF => (1.8, 1.8),
        T_PEBBLE => (2.5, 2.5),
        T_CONCRETE => (4.0, 4.0),
        T_SLATE | T_PANTILE => (2.4, 2.4),
        T_CORRUG => (3.0, 3.0),
        T_FENCE => (1.8, 1.8),
        T_HEDGE => (2.0, 2.0),
        T_SAND => (8.0, 8.0),
        T_COBBLE => (2.0, 2.0),
        T_WATER => (16.0, 16.0),
        T_FELT => (4.0, 4.0),
        T_RAIL => (2.0, 1.1),
        T_FIELD => (6.0, 6.0),
        T_CROP => (6.0, 6.0),
        T_MOOR => (7.0, 7.0),
        T_STONE => (2.4, 1.2),
        T_BANK => (5.0, 5.0),
        T_WETSAND => (8.0, 8.0),
        T_BRACKEN => (5.0, 5.0),
        T_SCAR => (4.0, 4.0),
        T_CRAG => (4.0, 4.0),
        T_SOIL => (2.5, 2.5),
        T_CLAD => (2.0, 2.0),
        T_SEATS => (2.0, 0.8),
        T_PITCH => (12.0, 12.0),
        T_RUBBLE => (2.0, 1.2),
        T_HOLDER => (3.0, 1.5),
        T_TOWER => (8.0, 8.0),
        T_LIMESTONE | T_LIMESTONE_TOP => (4.0, 4.0),
        // (the generated stand-ins of the newer slots, when their sets are taken out)
        T_BRICK_EB => (1.8, 1.8),
        T_PRISON_STONE | T_QUAY_GRANITE => (2.4, 1.2),
        T_RENDER => (2.5, 2.5),
        T_CORRUG_RUST => (3.0, 3.0),
        T_BLOCK | T_PANEL => (4.0, 4.0),
        _ => (1.0, 1.0),
    }
}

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

/// Equirectangular sky: u = azimuth, v = 0 at the zenith to 1 just below the horizon. What
/// `generate` makes for an id it does not know (and the reserved `T_RESERVED_21`).
fn sky() -> TexOut {
    let (w, h) = (2048usize, 512usize);
    let mut im = Img::new(w, h).with_em();
    let s = sun_dir();
    for y in 0..h {
        for x in 0..w {
            let az = (x as f32 + 0.5) / w as f32 * TAU;
            let el = (1.0 - (y as f32 + 0.5) / h as f32 * 1.08) * PI / 2.0;
            let d = [az.sin() * el.cos(), el.sin(), az.cos() * el.cos()];
            let up = d[1].max(0.0);
            let sd = (d[0] * s[0] + d[1] * s[1] + d[2] * s[2]).clamp(-1.0, 1.0);
            let mut c = mix3(hx(0xd8c3a0), hx(0x4a6c98), up.powf(0.45));
            // warm haze towards the sun
            c = mix3(c, hx(0xffd9a0), (sd.max(0.0)).powf(6.0) * 0.6 * (1.0 - up));
            // cloud deck projected on a plane overhead
            let k = 1.0 / (d[1] + 0.12).max(0.05);
            let (cu, cv) = (d[0] * k * 0.1, d[2] * k * 0.1);
            let n = fbm(cu.rem_euclid(1.0), cv.rem_euclid(1.0), 5, 4, 191);
            let n2 = fbm((cu + 0.03 * s[0]).rem_euclid(1.0), (cv + 0.03 * s[2]).rem_euclid(1.0), 5, 4, 191);
            let cover = ((n - 0.46) * 4.5).clamp(0.0, 1.0);
            let lit = ((n - n2) * 7.0 + 0.5).clamp(0.0, 1.0);
            let warm = mix3(hx(0xf6e6cc), hx(0xffd0a0), (sd.max(0.0)).powf(3.0));
            let cloud = mix3(hx(0x5d6672), warm, lit * 0.8 + 0.1);
            let fade = ((d[1] + 0.02) * 9.0).clamp(0.0, 1.0);
            c = mix3(c, cloud, cover * 0.92 * fade);
            // sun disc and glare
            let glare = (sd.max(0.0)).powf(180.0) * (1.0 - cover * 0.6) * 2.0 + (sd.max(0.0)).powf(24.0) * 0.35;
            c = [c[0] + glare * 1.0, c[1] + glare * 0.86, c[2] + glare * 0.6];
            let i = y * w + x;
            // the engine multiplies emission by albedo, so the albedo stays white
            im.c[i] = [1.0; 3];
            im.em[i] = c;
        }
    }
    out(&im, 0.0, false, 1.0)
}

pub fn generate(t: usize) -> TexOut {
    match t {
        T_TARMAC => tarmac(),
        T_PAVE => paving(),
        T_GRASS => grass(),
        T_BRICK => brick_tile(&BRICK_RED, 41),
        T_BRICK_BUFF => brick_tile(&BRICK_BUFF, 45),
        T_PEBBLE => pebble_tile(),
        T_CONCRETE => concrete_tile(),
        T_SLATE => roof_tile(true),
        T_PANTILE => roof_tile(false),
        T_CORRUG => corrug_tile(),
        T_FENCE => fence_tile(),
        T_HEDGE => hedge_tile(),
        T_SAND => sand_tile(),
        T_COBBLE => cobble_tile(),
        T_WATER => water_tile(),
        T_FELT => felt_tile(),
        T_FOLIAGE => foliage_tile(),
        T_RAIL => rail_tile(),
        T_PIEBALD => piebald_tile(),
        T_ATLAS1 => atlas1(),
        T_ATLAS2 => atlas2(),
        T_ATLAS3 => fronts::atlas3(),
        T_FIELD => field_tile(),
        T_CROP => crop_tile(),
        T_MOOR => moor_tile(),
        T_STONE => stone_tile(),
        T_BANK => bank_tile(),
        T_WETSAND => wet_sand_tile(),
        T_BRACKEN => bracken_tile(),
        T_SCAR => scar_tile(),
        T_CRAG => crag_tile(),
        T_GARAGE_DOOR => garage::atlas(),
        T_ALLOT => allot::allot_atlas(),
        T_SOIL => allot::soil_tile(),
        T_CLAD => clad_tile(),
        T_SEATS => seats_tile(),
        T_PITCH => pitch_tile(),
        T_DIAL => dial::dial_tile(),
        T_RUBBLE => works::rubble_tile(),
        T_HOLDER => works::holder_tile(),
        T_TOWER => works::tower_tile(),
        T_LIMESTONE => limestone::limestone_tile(),
        T_LIMESTONE_TOP => limestone::limestone_top_tile(),
        T_DECALS => decals::atlas(),
        T_BURNT => decals::burnt_tile(),
        T_HEDGEROW => hedge::hedge_atlas(),
        // the newer slots are drawn from photographs (`PHOTO`); these stand in without them
        T_BRICK_EB => brick_tile(&BRICK_SOOT, 47),
        T_PRISON_STONE | T_QUAY_GRANITE => stone_tile(),
        T_RENDER => render_tile(),
        T_CORRUG_RUST => corrug_tile(),
        T_BLOCK | T_PANEL => concrete_tile(),
        _ => sky(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FNV-1a over everything a generated texture is: size, colour, normal, emission and
    /// roughness maps, and its flags.
    fn hash(t: &TexOut) -> u64 {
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

    /// Hash of what a slot is drawn with: for a slot backed by a photographic set (`PHOTO`),
    /// the bytes of its three shipped files and its metres per repeat; otherwise what `generate`
    /// makes.
    fn slot_hash(t: usize) -> u64 {
        let Some(i) = photo_line(t) else { return hash(&generate(t)) };
        let (_, set, _, u, v) = PHOTO[i];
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

    /// The slots the table covers: the first generated set (`T_TARMAC` .. `T_STONE`;
    /// `T_RESERVED_21` among them), then the newer surface slots (`T_BRICK_EB` .. `T_PANEL`), then the third
    /// facade atlas, the garage doors' atlas, then the allotments' atlas and soil, then the decals
    /// and the burnt finish.
    fn golden_ids() -> Vec<usize> {
        (0..26).chain(T_BRICK_EB..T_BLENDSWAP).chain([T_ATLAS3, T_GARAGE_DOOR, T_ALLOT, T_SOIL, T_DIAL, T_RUBBLE, T_HOLDER, T_TOWER, T_LIMESTONE, T_LIMESTONE_TOP, T_DECALS, T_BURNT, T_HEDGEROW]).collect()
    }

    /// What every texture slot hashed to when this was written (`slot_hash`: the photographic
    /// sets' files, the generated textures' pixels). A change meant to alter a texture, or a set
    /// added, replaced or re-graded, updates its line: run
    /// `TEX_GOLDEN=1 cargo test -p chore_core --release every_texture_slot -- --nocapture`
    /// and copy the table it prints.
    /// Grown: the third facade atlas was added (`T_ATLAS3`, `tex/fronts.rs`), after the newer
    /// surface slots; every other line as it was (the first two atlases are drawn as before).
    /// Re-blessed: T_ATLAS3's line as takeaways join its free slots (Parmos, Cedar Grill,
    /// Cheggs), nothing else.
    /// Grown: the garage doors' atlas (`T_GARAGE_DOOR`, `tex/garage.rs`) at the end; every other
    /// line as it was.
    /// Grown: the allotments' atlas and soil (`T_ALLOT`, `T_SOIL`, `tex/allot.rs`) added at the
    /// end of the slots and of the table; every other line as it was.
    /// Re-blessed: the supermarkets' front (`tex/superstore.rs`): atlas 2's `F_SUPER` loses its
    /// four house-style windows (curtains, a door-shaped shadow) for plain brick under the fascia,
    /// and T_ATLAS3's four free slots take the two shop windows, the lobby's wall and the doors'
    /// kit sheet; every other slot as it was.
    /// Re-blessed: T_ATLAS3 only, for the lowercase `p` redrawn (Parmos' "Skelby's famous parmo" is
    /// painted there); every other slot hashes as before.
    /// Grown: the soft clocks' dial (`T_DIAL`, `tex/dial.rs`) at the end of the slots and of the
    /// table; every other line as it was.
    /// Re-blessed and grown (V46, V45, V47): the crop and the moor (23, 24) mottled finely, with
    /// nothing in a repeat to stand out from above (the crop's rows soft, its canopy closed), and
    /// three slots at the end: T_RUBBLE, T_HOLDER, T_TOWER (`tex/works.rs`); every other line as
    /// it was.
    /// Grown (integration F, the moor pass over the clocks and the cobs): T_RUBBLE, T_HOLDER and
    /// T_TOWER after T_DIAL (the coats between are shipped, not in the table); every value is one
    /// branch's own.
    /// Grown (integration F): The Quarry's T_LIMESTONE and T_LIMESTONE_TOP, which its branch left
    /// out of the table, after T_TOWER; every other line as it was.
    /// Re-blessed and grown: V43, V41. Atlas 1: the empty shop's fascia loses its TO LET (a ghost
    /// of the old name instead) and its shutter its two tags; atlas 2: `F_SHOP_UP_B` loses its red
    /// TO LET board, `F_TOWER_BASE` its "NE" tag and `F_IND` its "DAZ" (the boards and the tags are their own now,
    /// each picked by where it goes). Added at the end: `T_DECALS` (the boards and the graffiti,
    /// `tex/decals.rs`) and `T_BURNT` (a burnt-out car's finish). Every other slot as it was.
    /// Grown (integration F, the decals over the farms): T_DECALS and T_BURNT after
    /// T_LIMESTONE_TOP; atlas 1 and 2 the decals branch's values; every other line as it was.
    /// Grown: the field hedges' atlas (`T_HEDGEROW`, `tex/hedge.rs`) at the end of the slots and
    /// of the table; every other line as it was.
    /// Grown (integration F, the hedgerows over the rest): T_HEDGEROW after T_BURNT; every other
    /// line as it was.
    const GOLDEN: [u64; 46] = [
        0xfcb55505d9d49d6e, // 0 tarmac
        0x930d13be411bf70a, // 1 paving
        0x044efecd7deffd0c, // 2 grass (V18: its worn brown patches taken out, they made a 5 m grid of spots; V33: soft relief)
        0x99e4419942944959, // 3 brick: photo, brick_estate
        0x60c96f997534a1b0, // 4 buff brick
        0xbd54b2cc65b9f7a8, // 5 pebble dash
        0x5c8eb35bf6301bb8, // 6 concrete
        0xaf1626ece18420e3, // 7 slate
        0xf55b6c180ea33396, // 8 pantile: photo, pantile
        0x963e3d4b9961691b, // 9 corrugated: photo, corrugated_painted
        0xfbcfc24b69d5f49b, // 10 fence
        0xf05e63cc5a292eee, // 11 hedge
        0xa614d1fa362f58fd, // 12 sand
        0x693bf040653067dd, // 13 cobbles: photo, setts
        0xe6e9faede0034cd1, // 14 water
        0x74c1c9fdce4c6022, // 15 felt
        0x4c19fef9ae3a91f6, // 16 foliage
        0xc16b963defcfc7f6, // 17 rail
        0xb01608d025397d1a, // 18 piebald
        0x4542a4e69e237746, // 19 atlas 1 (V43: the empty shop's fascia and shutter bare)
        0x69f1187253f32f0e, // 20 atlas 2 (the supermarket bay: brick under its fascia, no house windows; V43: no TO LET on the flats, no "NE" on the tower's foot, no "DAZ" on the industrial unit)
        0x703dfbf1203bf632, // 21 sky
        0xbde1b73dd4b0249c, // 22 field (V33: soft relief)
        0x9a3ee8ea57245729, // 23 crop (V46: rows soft under a closing canopy, fine mottle)
        0x494cb17c5b236593, // 24 moor (V46: heather and grass mottled finely, no blotches to repeat)
        0xb7f96c2a551c56ca, // 25 stone
        0x25a6187bd6a8ae5b, // T_BRICK_EB: photo, brick_english
        0x7e3758040ab63335, // T_PRISON_STONE: photo, prison_stone
        0x5eb2aa7cb928aa62, // T_QUAY_GRANITE: photo, quay_granite
        0xbb133fb152860f27, // T_RENDER: photo, render
        0x9e7f38df93b8b2a5, // T_CORRUG_RUST: photo, corrugated_rusty
        0xed57756a669d0ef4, // T_BLOCK: photo, concrete_blocks
        0xf95c74ef0ec5dcfe, // T_PANEL: photo, concrete_panels
        0xc8e2f583ded575b6, // T_ATLAS3: generated, the third facade atlas (tex/fronts.rs; tex/superstore.rs in its last four slots; the lowercase p redrawn)
        0xa879f8e3f65681b9, // T_GARAGE_DOOR: generated, the garage doors (tex/garage.rs)
        0xe85dc9ebd5aced5b, // T_ALLOT: generated, the allotments' cards (tex/allot.rs)
        0xb3932a6c6e0a7db6, // T_SOIL: generated, the allotments' dug soil (tex/allot.rs)
        0x8f9b5e7da9b2f305, // T_DIAL: generated, the soft clocks' face (tex/dial.rs)
        0x969c4ae4d51e9d23, // T_RUBBLE: generated, dry-stone gritstone rubble (tex/works.rs)
        0x39afe6bef16eeb42, // T_HOLDER: generated, a gas holder's riveted lifts (tex/works.rs)
        0xed558d873acd0c0d, // T_TOWER: generated, a cooling tower's weathered shell (tex/works.rs)
        0x47b0730df9e262ec, // T_LIMESTONE: generated, The Quarry's limestone (tex/limestone.rs)
        0x49e74ebd4bd476f6, // T_LIMESTONE_TOP: generated, the limestone's weathered tops (tex/limestone.rs)
        0xea7babd2eab41c83, // T_DECALS: generated, agents' boards and graffiti (tex/decals.rs)
        0x2c80a2b020ce6cc3, // T_BURNT: generated, a burnt-out car's finish (tex/decals.rs)
        0xe8772287af090794, // T_HEDGEROW: generated, the field hedges' atlas (tex/hedge.rs)
    ];

    /// Writes a generated texture's colour (and emission, `<file>.em.ppm`; normal map,
    /// `<file>.n.ppm`; roughness map, `<file>.r.pgm`) as PPM files to look
    /// at: `TEX_DUMP=<id or atlasN> TEX_DUMP_TO=<file.ppm> cargo test -p chore_core --release dump_texture -- --ignored`.
    #[test]
    #[ignore]
    fn dump_texture() {
        let (Ok(id), Ok(to)) = (std::env::var("TEX_DUMP"), std::env::var("TEX_DUMP_TO")) else { return };
        let id = match id.as_str() {
            "atlas1" => T_ATLAS1,
            "atlas2" => T_ATLAS2,
            "atlas3" => T_ATLAS3,
            "garage" => T_GARAGE_DOOR,
            "allot" => T_ALLOT,
            "soil" => T_SOIL,
            "dial" => T_DIAL,
            "decals" => T_DECALS,
            "burnt" => T_BURNT,
            "hedge" => T_HEDGEROW,
            n => n.parse().expect("TEX_DUMP: a texture id or atlas1, atlas2, atlas3, garage, allot, soil, dial, decals, burnt, hedge"),
        };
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

    /// Characterisation: every texture slot is drawn with what it was (the files of the
    /// photographic sets, or what `generate` makes).
    #[test]
    fn every_texture_slot_is_as_it_was() {
        let ids = golden_ids();
        let got: Vec<u64> = std::thread::scope(|sc| {
            let hs: Vec<_> = ids.iter().map(|t| sc.spawn(move || slot_hash(*t))).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        if std::env::var("TEX_GOLDEN").is_ok() {
            println!("    const GOLDEN: [u64; {}] = [", got.len());
            for (t, h) in ids.iter().zip(&got) {
                let what = PHOTO.iter().find(|p| p.0 == *t).map(|p| format!("photo: {}", p.1)).unwrap_or_else(|| "generated".into());
                println!("        0x{h:016x}, // {t} {what}");
            }
            println!("    ];");
        }
        assert_eq!(got.len(), GOLDEN.len(), "slots were added: GOLDEN says how to update the table");
        let changed: Vec<usize> = (0..got.len()).filter(|k| got[*k] != GOLDEN[*k]).map(|k| ids[k]).collect();
        assert!(changed.is_empty(), "texture slots changed: ids {changed:?} (GOLDEN says how to update them when that is meant)");
    }
}
