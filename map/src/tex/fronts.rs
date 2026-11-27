//! The third facade atlas (`T_ATLAS3`): the shop fronts that came after the first two atlases
//! were full. Each is a 6 x 3.6 m bay like `shop`'s, on the same plan (a fascia board across the
//! top, pilasters, the window on the left over a stall riser, the door on the right), so that
//! they stand in a parade beside the older ones, but each has a window display of its own.
//!
//! Every name here is made up: no real chain, brand, logo or trade dress.
use super::*;

/// The shop window: left, top, width, height (metres, from the slot's top left).
const WIN: (f32, f32, f32, f32) = (0.36, 1.04, 4.05, 2.02);
/// The door: left and width (it runs from the window's top to the step).
const DOOR: (f32, f32) = (4.66, 1.0);
/// The foot of the window and door: the riser runs from here to the pavement.
const SILL: f32 = WIN.1 + WIN.3;

struct Front<'s> {
    brick: &'s BrickPal,
    fascia: u32,
    pilaster: u32,
    riser: u32,
    door: u32,
    /// The colour of the shop inside, as the door's glass shows it.
    inside: u32,
    /// Lit inside after dark.
    lit: bool,
}

impl<'a> P<'a> {
    /// The parts every front shares: brickwork, the fascia board (left blank for the name), its
    /// shadow line, the pilasters, the window's frame and riser, and the door.
    fn front(&mut self, f: &Front) {
        let (wm, hm) = (self.wm, self.hm);
        self.brick(0.0, 0.0, wm, hm, f.brick);
        self.rect(0.0, 0.08, wm, 0.8, f.fascia, 0.7);
        self.rect(0.0, 0.08, wm, 0.03, 0x1a1a1c, 0.72);
        self.rect(0.0, 0.85, wm, 0.04, 0x1a1a1c, 0.72);
        self.shade(0.0, 0.89, wm, 0.12, 0.6);
        self.rect(0.0, 0.89, 0.24, hm - 0.89, f.pilaster, 0.64);
        self.rect(wm - 0.24, 0.89, 0.24, hm - 0.89, f.pilaster, 0.64);
        self.rect(0.0, 0.89, 0.24, 0.12, 0x2b2b2e, 0.66);
        self.rect(wm - 0.24, 0.89, 0.24, 0.12, 0x2b2b2e, 0.66);
        // the window's frame and the riser under it
        let (wx, wy, ww, wh) = WIN;
        self.rect(wx - 0.06, wy - 0.04, ww + 0.12, wh + 0.08, 0x2b2b2e, 0.58);
        self.rect(wx - 0.06, SILL + 0.04, ww + 0.12, hm - SILL - 0.04, f.riser, 0.6);
        self.rect(wx - 0.08, SILL + 0.02, ww + 0.16, 0.06, 0x8d8a82, 0.74);
        // the door: half glazed, a kick plate, a push bar, the step
        let (dx, dw) = DOOR;
        let dh = hm - wy;
        self.rect(dx - 0.06, wy - 0.04, dw + 0.12, dh + 0.04, 0x2b2b2e, 0.58);
        self.rect(dx, wy, dw, dh - 0.12, f.door, 0.5);
        let (gx, gy, gw, gh) = (dx + 0.1, wy + 0.1, dw - 0.2, dh * 0.55);
        let (ic, seed, lit) = (hx(f.inside), self.seed, f.lit);
        self.fill(gx, gy, gw, gh, |px, py| (mul(ic, if lit { 0.75 } else { 0.35 } + 0.2 * nz(px, py, 20.0, seed + 3)), 0.3));
        self.glaze(gx, gy, gw, gh, f.lit, 0.5);
        self.rect(dx + 0.12, wy + dh * 0.62, dw - 0.24, 0.05, 0xb8b4aa, 0.66);
        self.rect(dx + 0.1, wy + dh - 0.42, dw - 0.2, 0.26, 0x9a9890, 0.66);
        self.rect(dx - 0.1, hm - 0.12, dw + 0.2, 0.12, 0xa9a294, 0.78);
    }

    /// Glass over what has been painted behind it: a sky sheen at the top, the polish, and the
    /// glow after dark.
    pub(super) fn glaze(&mut self, x: f32, y: f32, w: f32, h: f32, lit: bool, glow: f32) {
        let (_, y0) = self.px(x, y);
        let ph = h * self.sy;
        let seed = self.seed;
        let (x0p, y0p) = self.px(x, y);
        let (x1p, y1p) = self.px(x + w, y + h);
        self.im.tint(x0p, y0p, x1p, y1p, |px, py| {
            let v = (py - y0) / ph;
            1.0 + 0.18 * (1.0 - v).powi(3) * nz(px, py, 40.0, seed + 41)
        });
        self.im.gloss(x0p, y0p, x1p, y1p, 0.08);
        if lit {
            self.glow(x, y, w, h, glow);
        }
    }

    /// Lettering with an edge round it (a sign-writer's shadow or outline).
    pub(super) fn text_edged(&mut self, s: &str, cx: f32, cy: f32, mw: f32, mh: f32, col: u32, edge: u32, em: f32) {
        let d = 1.5 / self.sx;
        for (ox, oy) in [(d, d), (-d, d), (d, -d), (-d, -d), (d * 1.6, d * 1.6)] {
            self.text(s, cx + ox, cy + oy, mw, mh, edge, 0.0);
        }
        self.text(s, cx, cy, mw, mh, col, em);
    }

    /// Hand-painted lettering: round dots, each letter a little off the line.
    fn script(&mut self, s: &str, cx: f32, cy: f32, max_w: f32, max_h: f32, col: u32, edge: u32, em: f32) {
        let n = s.chars().count() as f32;
        let dot = ((max_w * self.sx) / (n * 6.0 - 1.0)).min(max_h * self.sy / 7.0).max(1.0);
        let (x0, y0) = self.px(cx, cy);
        let (sx0, sy0) = (x0 - (n * 6.0 - 1.0) * dot / 2.0, y0 - 3.5 * dot);
        for pass in 0..2 {
            let (c, r) = if pass == 0 { (hx(edge), dot * 0.95) } else { (hx(col), dot * 0.68) };
            for (i, ch) in s.chars().enumerate() {
                let Some(g) = glyph(ch) else { continue };
                let wob = (h2(i as i32, 5, self.seed) - 0.5) * dot * 0.9;
                let lean = (h2(i as i32, 6, self.seed) - 0.5) * 0.25;
                for (row, bits) in g.iter().enumerate() {
                    for b in 0..5 {
                        if bits & (0x10 >> b) != 0 {
                            let gx = sx0 + (i as f32 * 6.0 + b as f32 + 0.5 + lean * (3.0 - row as f32)) * dot;
                            let gy = sy0 + (row as f32 + 0.5) * dot + wob;
                            self.im.disc(gx + if pass == 0 { dot * 0.18 } else { 0.0 }, gy + if pass == 0 { dot * 0.18 } else { 0.0 }, r, c, 0.68, if pass == 1 { em } else { 0.0 });
                        }
                    }
                }
            }
        }
    }

    /// Lettering `mh` metres high at most, its left-hand end at `x` (a menu's dish).
    fn text_l(&mut self, s: &str, x: f32, cy: f32, mh: f32, col: u32, em: f32) {
        let w = self.text_w(s, mh);
        self.text(s, x + w / 2.0, cy, w + 0.5 / self.sx, mh, col, em);
    }

    /// Lettering `mh` metres high at most, its right-hand end at `x` (a menu's price).
    fn text_r(&mut self, s: &str, x: f32, cy: f32, mh: f32, col: u32, em: f32) {
        let w = self.text_w(s, mh);
        self.text(s, x - w / 2.0, cy, w + 0.5 / self.sx, mh, col, em);
    }

    /// How wide `text` draws a line `mh` metres high, when the width does not limit it.
    fn text_w(&self, s: &str, mh: f32) -> f32 {
        let dot = (mh * self.sy / 7.0).floor().max(1.0);
        (s.chars().count() as f32 * 6.0 - 1.0) * dot / self.sx
    }

    /// An ellipse in metres, `c` at the middle shading to `edge` at the rim.
    pub(super) fn oval(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, c: u32, edge: u32) {
        let (pcx, pcy) = self.px(cx, cy);
        let (prx, pry) = (rx * self.sx, ry * self.sy);
        let (a, b, seed) = (hx(c), hx(edge), self.seed);
        let (x0, y0) = self.px(cx - rx, cy - ry);
        let (x1, y1) = self.px(cx + rx, cy + ry);
        for y in y0.floor() as i32..y1.ceil() as i32 {
            for x in x0.floor() as i32..x1.ceil() as i32 {
                let (u, v) = ((x as f32 + 0.5 - pcx) / prx, (y as f32 + 0.5 - pcy) / pry);
                let d = u * u + v * v;
                if d <= 1.0 {
                    let k = 0.92 + 0.1 * h2(x, y, seed + 51);
                    self.im.fill(x as f32, y as f32, x as f32 + 1.0, y as f32 + 1.0, |_, _| (mul(mix3(a, b, d * d), k), 0.55));
                }
            }
        }
    }

    /// A disc in metres.
    pub(super) fn dot(&mut self, x: f32, y: f32, r: f32, c: u32, em: f32) {
        let (cx, cy) = self.px(x, y);
        let r = r * self.sx;
        self.im.disc(cx, cy, r, hx(c), 0.6, em);
    }

    /// A line a few pixels wide from one point to another (metres).
    pub(super) fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, c: u32) {
        let n = (((b.0 - a.0).hypot(b.1 - a.1)) * self.sx / 1.5).ceil().max(1.0) as i32;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            self.dot(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, width * 0.5, c, 0.0);
        }
    }

    /// A smooth fill behind the glass: `top` to `bottom` down the window, with some noise.
    pub(super) fn backdrop(&mut self, x: f32, y: f32, w: f32, h: f32, top: u32, bottom: u32, noise: f32) {
        let (_, y0) = self.px(x, y);
        let ph = h * self.sy;
        let (a, b, seed) = (hx(top), hx(bottom), self.seed);
        self.fill(x, y, w, h, |px, py| {
            let v = ((py - y0) / ph).clamp(0.0, 1.0);
            (mul(mix3(a, b, v), 1.0 - noise * 0.5 + noise * nz(px, py, 24.0, seed + 9)), 0.4)
        });
    }
}

/// A barber's chair seen from the window, its back to the glass: chrome column and foot plate,
/// red leather seat and back, the head rest.
fn chair(p: &mut P, cx: f32, floor: f32) {
    p.rect(cx - 0.32, floor - 0.06, 0.64, 0.06, 0xb8bcc0, 0.7);
    p.rect(cx - 0.05, floor - 0.42, 0.1, 0.36, 0xc8ccd0, 0.7);
    p.rect(cx - 0.36, floor - 0.62, 0.72, 0.2, 0x8a1a1c, 0.62);
    p.rect(cx - 0.42, floor - 0.72, 0.1, 0.32, 0xb8bcc0, 0.66);
    p.rect(cx + 0.32, floor - 0.72, 0.1, 0.32, 0xb8bcc0, 0.66);
    p.rect(cx - 0.3, floor - 1.2, 0.6, 0.6, 0x9e2224, 0.64);
    for k in 0..3 {
        p.rect(cx - 0.28, floor - 1.12 + k as f32 * 0.18, 0.56, 0.02, 0x6a1214, 0.6);
    }
    p.rect(cx - 0.14, floor - 1.42, 0.28, 0.2, 0x8a1a1c, 0.64);
    p.rect(cx - 0.03, floor - 1.24, 0.06, 0.06, 0xc8ccd0, 0.66);
}

fn barber(im: &mut Img) {
    let mut p = painter(im, F_BARBER, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_LBC, fascia: 0x15181f, pilaster: 0x2a2d33, riser: 0x15181f, door: 0x2a2d33, inside: 0xf0ece0, lit: true });
    // a gold line round the board, the name over the trade
    p.rect(0.12, 0.14, 5.76, 0.025, 0xd8b048, 0.66);
    p.rect(0.12, 0.8, 5.76, 0.025, 0xd8b048, 0.66);
    p.text_edged("SELIM'S", 3.0, 0.36, 3.2, 0.3, 0xf4f2ea, 0x8a1a1c, 0.9);
    p.text("TURKISH BARBERS", 3.0, 0.65, 4.8, 0.2, 0xd8b048, 0.9);
    p.glow(0.0, 0.11, 6.0, 0.74, 0.22);
    p.text("TURKISH BARBERS", 3.0, 0.65, 4.8, 0.2, 0xd8b048, 0.9);
    p.text_edged("SELIM'S", 3.0, 0.36, 3.2, 0.3, 0xf4f2ea, 0x8a1a1c, 0.9);
    // inside: a long mirror on the back wall with its row of bulbs, a shelf of bottles, the
    // tiled floor, and two chairs facing the mirror
    let (wx, wy, ww, wh) = WIN;
    p.backdrop(wx, wy, ww, wh, 0xf2eee2, 0xd8d0c0, 0.25);
    p.backdrop(wx + 0.25, wy + 0.3, ww - 0.5, 0.95, 0xb8c8d0, 0x8a9aa4, 0.3);
    p.rect(wx + 0.2, wy + 0.08, ww - 0.4, 0.22, 0x2a2d33, 0.6);
    for k in 0..12 {
        p.dot(wx + 0.4 + k as f32 * (ww - 0.8) / 11.0, wy + 0.17, 0.035, 0xfff4d0, 1.0);
    }
    p.rect(wx + 0.2, wy + 1.25, ww - 0.4, 0.05, 0xf4f4f0, 0.66);
    for k in 0..16 {
        let c = [0x3a7ab8, 0xd8b048, 0x2a8a5a, 0xe8e4d8][k % 4];
        p.rect(wx + 0.35 + k as f32 * 0.22, wy + 1.06, 0.08, 0.19, c, 0.5);
    }
    let seed = p.seed;
    let (fx, fy) = p.px(wx, wy + 1.62);
    p.fill(wx, wy + 1.62, ww, wh - 1.62, |px, py| {
        let (i, j) = (((px - fx) / 18.0) as i32, ((py - fy) / 9.0) as i32);
        (if (i + j) % 2 == 0 { mul(hx(0x1a1a1c), 0.9 + 0.1 * h2(i, j, seed)) } else { hx(0xe8e6de) }, 0.4)
    });
    chair(&mut p, wx + 1.15, wy + wh - 0.05);
    chair(&mut p, wx + 2.9, wy + wh - 0.05);
    // the prices in white on the glass, as the sign-writer did them
    p.text("Gents cut  \u{a3}5", wx + 1.0, wy + 0.5, 1.8, 0.12, 0xffffff, 0.0);
    p.text("Hot towel shave  \u{a3}6", wx + 1.25, wy + 0.68, 2.3, 0.12, 0xffffff, 0.0);
    p.text("Boys  \u{a3}3", wx + 0.8, wy + 0.86, 1.2, 0.12, 0xffffff, 0.0);
    p.glaze(wx, wy, ww, wh, true, 0.6);
    p.rect(wx + ww * 0.5 - 0.03, wy, 0.06, wh, 0x2b2b2e, 0.58);
    p.text("OPEN", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.4, 0.5, 0.1, 0xe83a2a, 0.6);
    p.rect(DOOR.0 + 0.12, WIN.1 + 0.7, DOOR.1 - 0.24, 0.3, 0xf6f4ec, 0.5);
    p.text("Walk-ins", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.78, 0.7, 0.09, 0x15181f, 0.0);
    p.text("welcome", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.92, 0.7, 0.09, 0x15181f, 0.0);
    p.weather(0.6);
}

/// The frosted, postered window of a bookmaker's, its race and football boards in it.
fn odds_board(p: &mut P, x: f32, y: f32, w: f32, head: &str, head_col: u32, rows: &[&str]) {
    p.rect(x - 0.03, y - 0.03, w + 0.06, 0.2 + rows.len() as f32 * 0.14 + 0.1, 0x1a1a1c, 0.5);
    p.rect(x, y, w, 0.2, head_col, 0.5);
    p.text(head, x + w / 2.0, y + 0.1, w - 0.1, 0.12, 0xffffff, 0.0);
    p.rect(x, y + 0.2, w, rows.len() as f32 * 0.14 + 0.04, 0xf6f4ec, 0.5);
    for (k, r) in rows.iter().enumerate() {
        p.text(r, x + w / 2.0, y + 0.29 + k as f32 * 0.14, w - 0.12, 0.09, 0x1a1a1c, 0.0);
    }
}

fn frosted(p: &mut P, tint: u32) {
    let (wx, wy, ww, wh) = WIN;
    let (seed, t) = (p.seed, hx(tint));
    p.fill(wx, wy, ww, wh, |px, py| {
        let n = nz(px, py, 6.0, seed + 12);
        (mul(t, 0.86 + 0.14 * n), 0.42)
    });
}

fn bookies_b(im: &mut Img) {
    // an old independent: the family name and "Turf Accountant", maroon and cream
    let mut p = painter(im, F_BOOKIES_B, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_RED, fascia: 0x5e1420, pilaster: 0x5e1420, riser: 0x5e1420, door: 0x5e1420, inside: 0x6a6450, lit: false });
    p.rect(0.12, 0.14, 5.76, 0.025, 0xe8d8a8, 0.66);
    p.rect(0.12, 0.8, 5.76, 0.025, 0xe8d8a8, 0.66);
    p.text_edged("J.R. HEWITSON", 3.0, 0.38, 4.6, 0.32, 0xf2e8c8, 0x2a0a10, 0.0);
    p.text("TURF ACCOUNTANT", 3.0, 0.68, 3.0, 0.14, 0xe8d8a8, 0.0);
    let (wx, wy, ww, wh) = WIN;
    frosted(&mut p, 0xd8dcd8);
    // an etched band and the boards stuck to the glass
    p.rect(wx, wy + 0.08, ww, 0.04, 0xc8ccc8, 0.4);
    p.rect(wx, wy + wh - 0.12, ww, 0.04, 0xc8ccc8, 0.4);
    p.text("LICENSED BETTING OFFICE", wx + ww / 2.0, wy + wh - 0.28, 3.2, 0.11, 0x5e1420, 0.0);
    odds_board(&mut p, wx + 0.15, wy + 0.25, 1.2, "REDCAR 2.15", 0x5e1420, &["Dun Lad   5/2", "Sea Fret  7/2", "Kirk Belle  4/1", "Coble Boy  9/1"]);
    odds_board(&mut p, wx + 1.45, wy + 0.25, 1.2, "CATTERICK 3.05", 0x1d3f6a, &["Moor Mist  2/1", "Gill Run  11/4", "Long Tom  6/1", "Ironstone  12/1"]);
    odds_board(&mut p, wx + 2.75, wy + 0.25, 1.15, "FOOTBALL", 0x1e6a3a, &["Home  6/4", "Draw  9/4", "Away  7/4", "1-0  11/2"]);
    p.text("EACH WAY 1/4 ODDS", wx + ww / 2.0, wy + 1.3, 2.6, 0.13, 0x5e1420, 0.0);
    p.glaze(wx, wy, ww, wh, false, 0.0);
    for k in 1..3 {
        p.rect(wx + ww * k as f32 / 3.0 - 0.025, wy, 0.05, wh, 0x5e1420, 0.6);
    }
    p.weather(0.9);
}

fn bookies_c(im: &mut Img) {
    // a newer shop: navy and orange, the window all posters
    let mut p = painter(im, F_BOOKIES_C, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_BUFF, fascia: 0x14244e, pilaster: 0x3a3a3c, riser: 0x14244e, door: 0x3a3a3c, inside: 0x50607a, lit: true });
    for k in 0..6 {
        let x = 0.15 + k as f32 * 0.14;
        p.rect(x, 0.2, 0.07, 0.6, 0xf07a1a, 0.66);
        p.rect(6.0 - x - 0.07, 0.2, 0.07, 0.6, 0xf07a1a, 0.66);
    }
    p.text("FURLONGS", 3.0, 0.4, 3.8, 0.36, 0xffffff, 0.9);
    p.text("BOOKMAKERS", 3.0, 0.72, 2.4, 0.1, 0xf07a1a, 0.9);
    p.glow(0.0, 0.11, 6.0, 0.74, 0.25);
    p.text("FURLONGS", 3.0, 0.4, 3.8, 0.36, 0xffffff, 0.9);
    let (wx, wy, ww, wh) = WIN;
    frosted(&mut p, 0x23345e);
    // the posters: the football coupon, the day's racing, the dogs
    p.rect(wx + 0.12, wy + 0.12, 1.5, 1.75, 0xf07a1a, 0.45);
    p.text("FOOTBALL", wx + 0.87, wy + 0.28, 1.3, 0.17, 0x14244e, 0.0);
    p.text("COUPONS", wx + 0.87, wy + 0.5, 1.3, 0.17, 0xffffff, 0.0);
    p.rect(wx + 0.22, wy + 0.68, 1.3, 1.05, 0xffffff, 0.45);
    for (k, r) in ["SKELBY   6/4", "DRAW     9/4", "AWAY     7/4", "2-1     15/2", "FIRST GOAL", "ANY TIME 3/1"].iter().enumerate() {
        p.text(r, wx + 0.87, wy + 0.8 + k as f32 * 0.16, 1.2, 0.1, 0x14244e, 0.0);
    }
    p.rect(wx + 1.75, wy + 0.12, 1.15, 0.85, 0xf6f4ec, 0.45);
    p.rect(wx + 1.75, wy + 0.12, 1.15, 0.22, 0xc81e2a, 0.45);
    p.text("RACING", wx + 2.32, wy + 0.23, 1.0, 0.13, 0xffffff, 0.0);
    p.text("LIVE ON", wx + 2.32, wy + 0.48, 1.0, 0.12, 0x14244e, 0.0);
    p.text("SATELLITE", wx + 2.32, wy + 0.66, 1.0, 0.12, 0x14244e, 0.0);
    p.text("FROM 1.30", wx + 2.32, wy + 0.84, 1.0, 0.11, 0xc81e2a, 0.0);
    p.rect(wx + 1.75, wy + 1.07, 1.15, 0.8, 0xf2d230, 0.45);
    p.text("DOGS", wx + 2.32, wy + 1.27, 0.9, 0.2, 0x14244e, 0.0);
    p.text("EVERY NIGHT", wx + 2.32, wy + 1.55, 1.0, 0.1, 0x14244e, 0.0);
    // a football on the third
    p.rect(wx + 3.02, wy + 0.12, 0.9, 1.75, 0x1e6a3a, 0.45);
    let (bx, by) = (wx + 3.47, wy + 0.75);
    p.dot(bx, by, 0.3, 0x0a0a0a, 0.0);
    p.dot(bx, by, 0.28, 0xf6f6f2, 0.0);
    p.dot(bx, by, 0.08, 0x1a1a1c, 0.0);
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU - PI / 2.0;
        p.line((bx + 0.09 * a.cos(), by + 0.09 * a.sin()), (bx + 0.19 * a.cos(), by + 0.19 * a.sin()), 0.02, 0x1a1a1c);
        p.dot(bx + 0.23 * a.cos(), by + 0.23 * a.sin(), 0.045, 0x1a1a1c, 0.0);
    }
    p.text("ODDS ON", wx + 3.47, wy + 1.4, 0.8, 0.13, 0xffffff, 0.0);
    p.text("EVERY MATCH", wx + 3.47, wy + 1.6, 0.8, 0.09, 0xf2d230, 0.0);
    p.glaze(wx, wy, ww, wh, true, 0.18);
    p.weather(0.7);
}

fn crystals(im: &mut Img) {
    let mut p = painter(im, F_CRYSTALS, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_LBC, fascia: 0x4a2266, pilaster: 0x1e6a6a, riser: 0x4a2266, door: 0x1e6a6a, inside: 0x6a3a7a, lit: true });
    // a hand-painted board: stars and a moon on the purple, the name in teal edged gold
    let seed = p.seed;
    for k in 0..18 {
        let (x, y) = (0.2 + h2(k, 1, seed) * 5.6, 0.18 + h2(k, 2, seed) * 0.6);
        if (x - 3.0).abs() > 2.1 || y > 0.7 {
            p.dot(x, y, 0.018 + 0.02 * h2(k, 3, seed), 0xf2d880, 0.0);
        }
    }
    p.dot(0.55, 0.45, 0.2, 0xf2e6a8, 0.0);
    p.dot(0.63, 0.41, 0.17, 0x4a2266, 0.0);
    p.script("Moonstone", 3.0, 0.38, 3.6, 0.34, 0x3ad0c0, 0xd8b048, 0.0);
    p.script("CRYSTALS  GEMS  INCENSE", 3.0, 0.72, 3.4, 0.11, 0xf2e6a8, 0x2a1040, 0.0);
    let (wx, wy, ww, wh) = WIN;
    p.backdrop(wx, wy, ww, wh, 0x3a1a52, 0x1e0e2e, 0.4);
    // three glass shelves of crystals: amethyst, rose quartz, clear quartz, citrine
    for s in 0..3 {
        let y = wy + 0.85 + s as f32 * 0.45;
        p.rect(wx + 0.1, y, ww - 0.2, 0.03, 0xc8e8f0, 0.7);
        for k in 0..14 {
            let x = wx + 0.25 + k as f32 * (ww - 0.5) / 13.0 + (h2(k, s, seed) - 0.5) * 0.08;
            let c = [0x8a4ac8, 0xe8a0b8, 0xe8f2f6, 0xe8b830, 0x5ac8b8][((k * 7 + s * 3) % 5) as usize];
            let h = 0.12 + 0.18 * h2(k, s + 10, seed);
            for j in 0..3 {
                let (dx, hh) = ((j as f32 - 1.0) * 0.04, h * [0.7, 1.0, 0.8][j as usize]);
                p.line((x + dx, y), (x + dx * 1.6, y - hh), 0.035, c);
            }
            p.dot(x, y - h * 0.95, 0.012, 0xffffff, 0.0);
        }
    }
    // dreamcatchers hung from the top of the window: a hoop, its web, beads and feathers
    for (k, &x) in [wx + 0.6, wx + 2.0, wx + 3.4].iter().enumerate() {
        let (cx, cy, r) = (x, wy + 0.42, 0.2 + 0.03 * k as f32);
        p.line((cx, wy), (cx, cy - r), 0.012, 0xd8d0c0);
        for a in 0..40 {
            let t = a as f32 / 40.0 * TAU;
            p.dot(cx + r * t.cos(), cy + r * t.sin(), 0.016, 0xc89a5a, 0.0);
        }
        for a in 0..8 {
            let t = a as f32 / 8.0 * TAU;
            let t2 = (a + 3) as f32 / 8.0 * TAU;
            p.line((cx + r * t.cos(), cy + r * t.sin()), (cx + r * 0.45 * t2.cos(), cy + r * 0.45 * t2.sin()), 0.006, 0xeae4d8);
        }
        for f in 0..3 {
            let fx = cx + (f as f32 - 1.0) * r * 0.7;
            let fy = cy + r * 0.8;
            p.line((fx, fy), (fx, fy + 0.14), 0.008, 0xeae4d8);
            p.dot(fx, fy + 0.1, 0.02, [0xe83a7a, 0x3ad0c0, 0xf2d230][f], 0.0);
            p.line((fx, fy + 0.15), (fx + 0.02, fy + 0.3), 0.04, 0xf2ece0);
        }
    }
    // wind chimes: a disc and tubes of different lengths
    for &x in &[wx + 1.3, wx + 2.7] {
        p.line((x, wy), (x, wy + 0.18), 0.01, 0xd8d0c0);
        p.rect(x - 0.12, wy + 0.18, 0.24, 0.03, 0xb88a4a, 0.6);
        for t in 0..5 {
            let tx = x - 0.1 + t as f32 * 0.05;
            p.rect(tx, wy + 0.23, 0.018, 0.18 + 0.05 * ((t * 3) % 5) as f32, 0xd8dce0, 0.75);
        }
    }
    // incense: a holder at the front, its sticks, a curl of smoke
    let (ix, iy) = (wx + ww - 0.5, wy + wh - 0.1);
    p.rect(ix - 0.2, iy - 0.04, 0.4, 0.04, 0x6a4a2a, 0.6);
    for s in 0..3 {
        let x = ix - 0.08 + s as f32 * 0.08;
        p.line((x, iy - 0.04), (x + 0.03, iy - 0.32), 0.008, 0x5a2a1a);
        p.dot(x + 0.03, iy - 0.32, 0.007, 0xff6a2a, 1.0);
        for k in 0..20 {
            let t = k as f32 / 20.0;
            p.dot(x + 0.03 + 0.04 * (t * 9.0 + s as f32).sin(), iy - 0.34 - t * 0.5, 0.006, 0xa89ab8, 0.0);
        }
    }
    p.script("Oils  Candles  Joss sticks", wx + ww / 2.0 - 0.3, wy + wh - 0.12, 2.6, 0.1, 0xf2e6a8, 0x1e0e2e, 0.0);
    p.glaze(wx, wy, ww, wh, true, 0.5);
    p.rect(wx + ww * 0.5 - 0.025, wy, 0.05, wh, 0x1e6a6a, 0.58);
    p.weather(0.6);
}

fn books(im: &mut Img) {
    let mut p = painter(im, F_BOOKS, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_SOOT, fascia: 0x1a3a26, pilaster: 0x1a3a26, riser: 0x1a3a26, door: 0x1a3a26, inside: 0x8a6a3a, lit: true });
    p.rect(0.12, 0.15, 5.76, 0.02, 0xe8dcb0, 0.66);
    p.rect(0.12, 0.8, 5.76, 0.02, 0xe8dcb0, 0.66);
    p.script("Dog-Eared Books", 3.0, 0.42, 4.8, 0.36, 0xf2e8c8, 0x0a1a10, 0.0);
    p.script("secondhand  bought & sold", 3.0, 0.72, 2.8, 0.1, 0xe8dcb0, 0x0a1a10, 0.0);
    let (wx, wy, ww, wh) = WIN;
    p.backdrop(wx, wy, ww, wh, 0x5a4026, 0x2a1e12, 0.3);
    // shelves of spines, and piles laid flat on the window bed
    let seed = p.seed;
    let spines = [0x7a1e1e, 0x1e3a6a, 0x2a5a2a, 0xc8a870, 0x3a2a1a, 0xe8e0c8, 0x8a5a2a, 0x5a1e4a, 0xd85a2a, 0x2a2a2a];
    for s in 0..4 {
        let y1 = wy + 0.5 + s as f32 * 0.42;
        p.rect(wx, y1, ww, 0.04, 0x4a3218, 0.6);
        let mut x = wx + 0.05;
        let mut k = 0;
        while x < wx + ww - 0.08 {
            let w = 0.035 + 0.05 * h2(k, s, seed);
            let h = 0.22 + 0.12 * h2(k, s + 7, seed);
            let c = spines[(hash(k, s, seed) % spines.len() as u32) as usize];
            p.rect(x, y1 - h, w - 0.006, h, c, 0.5);
            if h2(k, s + 3, seed) > 0.6 {
                p.rect(x, y1 - h * 0.8, w - 0.006, 0.012, 0xd8b048, 0.6);
            }
            x += w;
            k += 1;
            // now and then a pile laid flat
            if h2(k, s + 20, seed) > 0.9 {
                for j in 0..5 {
                    let c = spines[((k + j) % 10) as usize];
                    p.rect(x + 0.01 * (j % 2) as f32, y1 - 0.045 * (j + 1) as f32, 0.28, 0.04, c, 0.5);
                }
                x += 0.32;
            }
        }
    }
    // the card in the window
    p.rect(wx + ww - 1.5, wy + wh - 0.42, 1.1, 0.36, 0xf6f0dc, 0.5);
    p.script("Paperbacks 50p", wx + ww - 0.95, wy + wh - 0.24, 1.0, 0.13, 0x7a1e1e, 0xf6f0dc, 0.0);
    p.glaze(wx, wy, ww, wh, true, 0.45);
    // small panes: the old shop window's glazing bars
    for k in 1..4 {
        p.rect(wx + ww * k as f32 / 4.0 - 0.025, wy, 0.05, wh, 0x1a3a26, 0.6);
    }
    p.rect(wx, wy + 0.5, ww, 0.05, 0x1a3a26, 0.6);
    p.weather(0.8);
}

fn launderette(im: &mut Img) {
    let mut p = painter(im, F_LAUNDERETTE, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_BUFF, fascia: 0xf4f4f0, pilaster: 0x2a6ab8, riser: 0x2a6ab8, door: 0xd8dcdc, inside: 0xe8f0f4, lit: true });
    p.rect(0.0, 0.11, 6.0, 0.06, 0x2a6ab8, 0.68);
    p.rect(0.0, 0.77, 6.0, 0.06, 0x2a6ab8, 0.68);
    p.text("SUDS", 1.2, 0.47, 1.6, 0.4, 0x2a6ab8, 0.8);
    p.text("LAUNDERETTE", 3.95, 0.47, 3.4, 0.26, 0x1a3a6a, 0.8);
    for k in 0..6 {
        let x = 2.1 + (k % 3) as f32 * 0.06;
        p.dot(x + (k / 3) as f32 * 0.07, 0.3 + (k as f32 * 0.09), 0.025 + 0.01 * (k % 2) as f32, 0x8ac8f0, 0.0);
    }
    p.glow(0.0, 0.11, 6.0, 0.72, 0.3);
    p.text("SUDS", 1.2, 0.47, 1.6, 0.4, 0x2a6ab8, 0.8);
    p.text("LAUNDERETTE", 3.95, 0.47, 3.4, 0.26, 0x1a3a6a, 0.8);
    let (wx, wy, ww, wh) = WIN;
    p.backdrop(wx, wy, ww, wh, 0xf0f4f2, 0xc8d0cc, 0.15);
    // the tumble dryers in the wall above, the washers below, the bench in front
    for k in 0..4 {
        let x = wx + 0.3 + k as f32 * 0.92;
        p.rect(x, wy + 0.1, 0.8, 0.62, 0xd8dcdc, 0.6);
        p.dot(x + 0.4, wy + 0.42, 0.22, 0x5a6066, 0.0);
        p.dot(x + 0.4, wy + 0.42, 0.18, 0x2a2e32, 0.0);
        p.rect(x + 0.1, wy + 0.14, 0.2, 0.05, 0x2a2e32, 0.6);
    }
    for k in 0..4 {
        let x = wx + 0.3 + k as f32 * 0.92;
        p.rect(x, wy + 0.85, 0.8, 0.9, 0xf4f4f0, 0.6);
        p.rect(x, wy + 0.85, 0.8, 0.14, 0xc8ccd0, 0.6);
        p.rect(x + 0.55, wy + 0.89, 0.18, 0.06, 0xd83a2a, 0.5);
        p.dot(x + 0.4, wy + 1.32, 0.27, 0xa8b0b8, 0.0);
        p.dot(x + 0.4, wy + 1.32, 0.22, 0x3a4a5a, 0.0);
        // the washing going round in two of them
        if k % 2 == 0 {
            for j in 0..5 {
                let a = j as f32 * 1.3 + k as f32;
                p.dot(x + 0.4 + 0.1 * a.cos(), wy + 1.36 + 0.08 * a.sin(), 0.06, [0xd83a5a, 0x3a7ad8, 0xf2f2f0, 0xe8c83a, 0x5aa85a][j], 0.0);
            }
        }
        p.dot(x + 0.33, wy + 1.24, 0.05, 0xe8f0f8, 0.0);
    }
    p.rect(wx + 0.2, wy + wh - 0.2, ww - 0.4, 0.06, 0x8a5a2a, 0.6);
    p.text("SERVICE WASHES", wx + ww / 2.0, wy + wh - 0.45, 2.4, 0.13, 0x2a6ab8, 0.0);
    p.text("OPEN 7 DAYS 8 TIL 8", wx + ww / 2.0, wy + 0.79, 2.4, 0.09, 0x1a3a6a, 0.0);
    p.glaze(wx, wy, ww, wh, true, 0.65);
    p.weather(0.7);
}

fn video(im: &mut Img) {
    let mut p = painter(im, F_VIDEO, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_LBC, fascia: 0x111114, pilaster: 0x111114, riser: 0xb01818, door: 0x111114, inside: 0x3a3a6a, lit: true });
    let seed = p.seed;
    for k in 0..10 {
        let x = 0.25 + k as f32 * 0.6;
        let y = 0.2 + 0.5 * h2(k, 4, seed);
        if (x - 3.0).abs() > 2.25 || (y - 0.45).abs() > 0.22 {
            p.dot(x, y, 0.03, 0xf2d230, 0.8);
        }
    }
    p.text_edged("STARLIGHT", 3.0, 0.36, 3.8, 0.34, 0xf2d230, 0xb01818, 0.9);
    p.text("VIDEO", 3.0, 0.7, 1.4, 0.14, 0xffffff, 0.9);
    p.glow(0.0, 0.11, 6.0, 0.72, 0.2);
    p.text_edged("STARLIGHT", 3.0, 0.36, 3.8, 0.34, 0xf2d230, 0xb01818, 0.9);
    p.text("VIDEO", 3.0, 0.7, 1.4, 0.14, 0xffffff, 0.9);
    let (wx, wy, ww, wh) = WIN;
    p.backdrop(wx, wy, ww, wh, 0x2a2a4a, 0x14141e, 0.3);
    // racks of cases behind
    for s in 0..3 {
        let y = wy + 0.55 + s as f32 * 0.5;
        for k in 0..30 {
            let c = [0x1a1a1a, 0xd8d8d0, 0x2a4a8a, 0xb01818, 0x2a2a2a][(hash(k, s, seed) % 5) as usize];
            p.rect(wx + 0.05 + k as f32 * 0.133, y - 0.3, 0.11, 0.3, c, 0.5);
        }
    }
    // made-up films' posters stuck to the glass
    let posters: [(&str, u32, u32); 4] = [("NIGHT RUN", 0x1a2a4a, 0xf24a2a), ("DEEP WATER", 0x0e3a4a, 0x8ae0f0), ("LAST ROUND", 0x3a1a0e, 0xf2c23a), ("THE VISIT", 0x0e0e12, 0xd8d8d0)];
    for (k, (title, bg, fg)) in posters.iter().enumerate() {
        let x = wx + 0.12 + k as f32 * 0.98;
        let y = wy + 0.12;
        p.backdrop(x, y, 0.82, 1.15, *bg, 0x050508, 0.2);
        // a figure, and a glare behind it
        p.dot(x + 0.41, y + 0.4, 0.22, *fg, 0.0);
        p.dot(x + 0.41, y + 0.4, 0.16, *bg, 0.0);
        p.dot(x + 0.41, y + 0.45, 0.07, 0x0a0a0a, 0.0);
        p.rect(x + 0.33, y + 0.52, 0.16, 0.35, 0x0a0a0a, 0.5);
        p.text(title, x + 0.41, y + 0.98, 0.74, 0.1, *fg, 0.0);
    }
    p.rect(wx + 0.12, wy + 1.4, 1.9, 0.28, 0xf2d230, 0.5);
    p.text("NEW RELEASES", wx + 1.07, wy + 1.54, 1.7, 0.14, 0xb01818, 0.0);
    p.rect(wx + 2.2, wy + 1.4, 1.7, 0.28, 0xb01818, 0.5);
    p.text("3 NIGHTS \u{a3}2", wx + 3.05, wy + 1.54, 1.5, 0.14, 0xffffff, 0.0);
    p.text("MEMBERS WELCOME  OPEN TIL 10", wx + ww / 2.0, wy + wh - 0.14, 3.2, 0.09, 0xf2d230, 0.0);
    p.glaze(wx, wy, ww, wh, true, 0.55);
    p.weather(0.8);
}

fn charity(im: &mut Img) {
    let mut p = painter(im, F_CHARITY, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_RED, fascia: 0x1e7a5a, pilaster: 0xe8e8e2, riser: 0x1e7a5a, door: 0x1e7a5a, inside: 0xf0e8d8, lit: false });
    p.text("SKELBY HOSPICE", 3.0, 0.38, 4.6, 0.3, 0xffffff, 0.0);
    p.text("CHARITY SHOP", 3.0, 0.68, 2.4, 0.14, 0xd8f0e0, 0.0);
    let (wx, wy, ww, wh) = WIN;
    p.backdrop(wx, wy, ww, wh, 0xf0ece0, 0xd0c8b4, 0.2);
    // a dummy in a frock and a cardigan, a hat on a stand, a shelf of china and a stack of
    // jigsaws, a pair of shoes
    let (mx, my) = (wx + 0.9, wy + 0.3);
    p.dot(mx, my + 0.1, 0.1, 0xe8d8c0, 0.0);
    p.rect(mx - 0.25, my + 0.22, 0.5, 0.5, 0x3a5a9a, 0.5);
    p.rect(mx - 0.3, my + 0.22, 0.12, 0.45, 0x9a3a4a, 0.5);
    p.rect(mx + 0.18, my + 0.22, 0.12, 0.45, 0x9a3a4a, 0.5);
    let seed = p.seed;
    let (dx0, dy0) = p.px(mx, my + 0.7);
    let s = p.sx;
    p.fill(mx - 0.4, my + 0.7, 0.8, 0.75, |px, py| {
        let (u, v) = ((px - dx0) / s, (py - dy0) / s);
        let inside = u.abs() < 0.22 + v * 0.25;
        let c = if inside { if (((px / 8.0) as i32 + (py / 8.0) as i32) % 2) == 0 { hx(0x3a5a9a) } else { hx(0xe8e0d0) } } else { mul(hx(0xd8d0bc), 0.9 + 0.1 * nz(px, py, 20.0, seed)) };
        (c, 0.45)
    });
    p.rect(mx - 0.03, my + 1.45, 0.06, 0.25, 0x5a5a5a, 0.6);
    // shelf
    p.rect(wx + 1.8, wy + 0.95, 2.0, 0.04, 0x8a6a3a, 0.6);
    for k in 0..7 {
        let x = wx + 1.95 + k as f32 * 0.27;
        let c = [0xf4f4f0, 0x3a6a9a, 0xe8c070, 0x9a3a2a, 0x5a8a5a][k % 5];
        if k % 2 == 0 {
            p.rect(x, wy + 0.67, 0.12, 0.28, c, 0.6);
            p.dot(x + 0.06, wy + 0.67, 0.06, c, 0.0);
        } else {
            p.dot(x + 0.06, wy + 0.82, 0.12, c, 0.0);
            p.dot(x + 0.06, wy + 0.82, 0.07, 0xf4f4f0, 0.0);
        }
    }
    for j in 0..4 {
        p.rect(wx + 2.0 + 0.02 * (j % 2) as f32, wy + 1.75 - j as f32 * 0.09, 0.6, 0.08, [0xc83a2a, 0x2a6ab8, 0xe8c83a, 0x3a8a4a][j], 0.5);
    }
    p.rect(wx + 2.9, wy + 1.72, 0.22, 0.1, 0x3a1a0e, 0.5);
    p.rect(wx + 3.15, wy + 1.72, 0.22, 0.1, 0x3a1a0e, 0.5);
    p.rect(wx + 2.2, wy + 1.15, 1.4, 0.3, 0xffffff, 0.5);
    p.text("VOLUNTEERS WANTED", wx + 2.9, wy + 1.3, 1.3, 0.1, 0x1e7a5a, 0.0);
    p.text("Donations welcome - please do not leave bags outside", wx + ww / 2.0, wy + wh - 0.1, 3.8, 0.08, 0x1e7a5a, 0.0);
    p.glaze(wx, wy, ww, wh, false, 0.0);
    p.weather(0.8);
}

/// A lit menu board: a band across the top with `head` in it, then a dish to a line, its name
/// on the left and its price on the right.
fn menu(p: &mut P, x: f32, y: f32, w: f32, board: u32, band: u32, head: &str, head_ink: u32, ink: u32, price_ink: u32, rows: &[(&str, &str)]) {
    let h = 0.24 + rows.len() as f32 * 0.145;
    p.rect(x - 0.04, y - 0.04, w + 0.08, h + 0.08, 0xb8bcc0, 0.7);
    p.rect(x, y, w, h, board, 0.5);
    p.rect(x, y, w, 0.2, band, 0.5);
    p.text(head, x + w / 2.0, y + 0.1, w - 0.2, 0.15, head_ink, 0.0);
    for (k, (dish, price)) in rows.iter().enumerate() {
        let cy = y + 0.31 + k as f32 * 0.145;
        p.text_l(dish, x + 0.1, cy, 0.13, ink, 0.0);
        p.text_r(price, x + w - 0.1, cy, 0.13, price_ink, 0.0);
    }
}

/// A parmo in its box as the menu's photograph shows it: the breaded escalope under browned
/// bechamel and cheese, chips at its side.
fn parmo_photo(p: &mut P, x: f32, y: f32, w: f32, h: f32) {
    let seed = p.seed;
    p.backdrop(x, y, w, h, 0x3a2418, 0x1e120c, 0.3);
    // the box: the lid up behind, the base in front
    p.rect(x + 0.06, y + 0.04, w - 0.12, h * 0.3, 0xc8a070, 0.5);
    p.rect(x + 0.06, y + h * 0.34, w - 0.12, h * 0.62, 0xd8b484, 0.5);
    let (cx, cy) = (x + w * 0.42, y + h * 0.64);
    p.oval(cx, cy, w * 0.3, h * 0.25, 0xa8601e, 0x7a3e10);
    p.oval(cx, cy - h * 0.01, w * 0.27, h * 0.21, 0xf6dc78, 0xe8b448);
    for k in 0..14 {
        let (dx, dy) = ((h2(k, 1, seed) - 0.5) * w * 0.44, (h2(k, 2, seed) - 0.5) * h * 0.3);
        p.dot(cx + dx, cy + dy, 0.012 + 0.014 * h2(k, 3, seed), 0xb8742a, 0.0);
    }
    for k in 0..9 {
        let cxk = x + w * 0.78 + (h2(k, 4, seed) - 0.5) * w * 0.16;
        let cyk = y + h * 0.5 + k as f32 * h * 0.045;
        p.rect(cxk - 0.05, cyk, 0.12, 0.022, [0xf2c850, 0xe8b440, 0xf6d468][(k % 3) as usize], 0.55);
    }
}

fn parmos(im: &mut Img) {
    let mut p = painter(im, F_PARMOS, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_BUFF, fascia: 0xf6c41a, pilaster: 0xd0201a, riser: 0xf4f2ec, door: 0xd0201a, inside: 0xfff0d0, lit: true });
    // a bright yellow board ruled in red, red and white chequers at the ends, the name in red
    p.rect(0.0, 0.12, 6.0, 0.05, 0xd0201a, 0.68);
    p.rect(0.0, 0.76, 6.0, 0.05, 0xd0201a, 0.68);
    for k in 0..12 {
        let (i, j) = (k % 4, k / 4);
        let c = if (i + j) % 2 == 0 { 0xd0201a } else { 0xf6f4ee };
        p.rect(0.2 + i as f32 * 0.15, 0.24 + j as f32 * 0.15, 0.15, 0.15, c, 0.68);
        p.rect(5.2 + i as f32 * 0.15, 0.24 + j as f32 * 0.15, 0.15, 0.15, c, 0.68);
    }
    let board = |p: &mut P| {
        p.text_edged("PARMOS", 3.0, 0.4, 3.6, 0.45, 0xd0201a, 0x5a0a08, 0.9);
        p.text("SKELBY'S FAMOUS PARMO", 3.0, 0.69, 3.0, 0.14, 0x5a0a08, 0.9);
    };
    board(&mut p);
    p.glow(0.0, 0.11, 6.0, 0.72, 0.28);
    board(&mut p);
    // inside: a white-tiled back wall, the menu board up on it and a photograph of the dish,
    // the fryers glowing behind the counter, the counter across the front
    let (wx, wy, ww, wh) = WIN;
    let (tx, ty) = p.px(wx, wy);
    let tile = 0.15 * p.sx;
    p.fill(wx, wy, ww, wh, |px, py| {
        let grout = ((px - tx) % tile) < 1.5 || ((py - ty) % tile) < 1.5;
        (if grout { hx(0xc8c4b8) } else { hx(0xf6f4ec) }, 0.4)
    });
    menu(&mut p, wx + 0.12, wy + 0.06, 2.5, 0x141416, 0xd0201a, "PARMOS MENU", 0xf6c41a, 0xf6f4ee, 0xf6c41a, &[
        ("Parmo", "\u{a3}3.80"),
        ("Half parmo", "\u{a3}2.60"),
        ("Chicken parmo", "\u{a3}3.80"),
        ("Parmo & chips", "\u{a3}4.50"),
        ("Garlic parmo", "\u{a3}4.20"),
        ("Hotshot parmo", "\u{a3}4.40"),
    ]);
    let (fx, fw) = (wx + 2.78, 1.15);
    p.rect(fx - 0.04, wy + 0.02, fw + 0.08, 1.12, 0xb8bcc0, 0.7);
    p.rect(fx, wy + 0.06, fw, 1.04, 0xf6f4ee, 0.5);
    parmo_photo(&mut p, fx + 0.05, wy + 0.11, fw - 0.1, 0.7);
    p.text("PARMO & CHIPS", fx + fw / 2.0, wy + 0.92, fw - 0.1, 0.13, 0xd0201a, 0.0);
    p.text("\u{a3}4.50", fx + fw / 2.0, wy + 1.04, fw - 0.1, 0.1, 0x141416, 0.0);
    // the fryers: a stainless range, its baskets hooked up, the oil lit orange under the hood
    let ry = wy + 1.19;
    p.rect(wx + 2.65, ry, 1.35, 0.22, 0xa8acb0, 0.7);
    for k in 0..3 {
        let x = wx + 2.72 + k as f32 * 0.43;
        p.rect(x, ry + 0.03, 0.36, 0.07, 0xff9a2a, 0.4);
        p.rect(x + 0.04, ry + 0.1, 0.28, 0.1, 0x3a3a3c, 0.5);
        p.rect(x + 0.17, ry - 0.05, 0.02, 0.1, 0x2a2a2c, 0.6);
    }
    // a hot cabinet on the counter, chips and parmos in it
    p.rect(wx + 0.2, ry + 0.02, 1.4, 0.2, 0xffd890, 0.4);
    for k in 0..6 {
        p.oval(wx + 0.33 + k as f32 * 0.23, ry + 0.14, 0.1, 0.05, if k % 2 == 0 { 0xf2d468 } else { 0xe8b440 }, 0xb8742a);
    }
    p.rect(wx + 0.18, ry, 1.44, 0.025, 0xd8dcdc, 0.7);
    // the counter: a steel top, a red front, a band of red and white tiles along its foot
    let cy = wy + 1.38;
    p.rect(wx, cy, ww, 0.05, 0xd8dcdc, 0.7);
    p.rect(wx, cy + 0.05, ww, 0.45, 0xc81e1a, 0.45);
    p.rect(wx, cy + 0.08, ww, 0.03, 0xf6f4ee, 0.45);
    let (cx0, cy0) = p.px(wx, cy + 0.5);
    let t2 = 0.07 * p.sx;
    p.fill(wx, cy + 0.5, ww, wy + wh - cy - 0.5, |px, py| {
        let (i, j) = (((px - cx0) / t2) as i32, ((py - cy0) / t2) as i32);
        (if (i + j) % 2 == 0 { hx(0xc81e1a) } else { hx(0xf6f4ee) }, 0.45)
    });
    // sign-written on the glass
    p.text_edged("OPEN TIL 2AM FRI & SAT", wx + ww / 2.0, wy + 1.76, 3.4, 0.2, 0xf6c41a, 0x3a0a08, 0.0);
    p.glaze(wx, wy, ww, wh, true, 0.55);
    // the menu's lightbox and the fryers brighter than the shop
    p.glow(wx + 0.12, wy + 0.06, 2.5, 1.11, 0.85);
    p.glow(fx, wy + 0.06, fw, 1.04, 0.8);
    p.glow(wx + 2.72, ry + 0.03, 1.25, 0.07, 1.3);
    p.glow(wx + 0.2, ry + 0.02, 1.4, 0.2, 0.9);
    // the riser and the door
    p.text("FREE DELIVERY OVER \u{a3}8", wx + ww / 2.0, SILL + 0.3, 3.8, 0.24, 0xd0201a, 0.0);
    p.text("OPEN", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.4, 0.5, 0.1, 0xf6c41a, 0.8);
    p.rect(DOOR.0 + 0.12, WIN.1 + 0.62, DOOR.1 - 0.24, 0.34, 0xf6c41a, 0.5);
    p.text("PHONE", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.71, 0.7, 0.09, 0xd0201a, 0.0);
    p.text("YOUR ORDER", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.86, 0.7, 0.09, 0xd0201a, 0.0);
    p.weather(0.5);
}

/// A shawarma spit as it turns before its burner: a stack of meat on a steel skewer, wider at the
/// top, browned at the edges where the burner has caught it, the slices' layers across it.
fn spit(p: &mut P, cx: f32, top: f32, bottom: f32, wt: f32, wb: f32, col: u32) {
    let (seed, c) = (p.seed, hx(col));
    let (pcx, y0) = p.px(cx, top);
    let (_, y1) = p.px(cx, bottom);
    for y in y0.round() as i32..y1.round() as i32 {
        let t = (y as f32 - y0) / (y1 - y0);
        let hw = (wt + (wb - wt) * t) * p.sx;
        for x in (pcx - hw).round() as i32..(pcx + hw).round() as i32 {
            let u = (x as f32 + 0.5 - pcx) / hw;
            let layer = 0.88 + 0.12 * (y as f32 * 0.9 + 3.0 * h2(y, 1, seed)).sin();
            let burnt = (u.abs() - 0.55).max(0.0) * 1.1 + 0.25 * (h2(x / 2, y / 2, seed + 61) - 0.7).max(0.0);
            let k = layer * (1.08 - 0.25 * u * u) * (1.0 - burnt);
            p.im.fill(x as f32, y as f32, x as f32 + 1.0, y as f32 + 1.0, |_, _| (mul(c, k), 0.55));
        }
    }
    // the skewer through it, its cap, the tray it drips into
    p.rect(cx - 0.012, top - 0.08, 0.024, bottom - top + 0.16, 0xc8ccd0, 0.7);
    p.dot(cx, top - 0.08, 0.025, 0xd8dcdc, 0.0);
    p.rect(cx - 0.22, bottom + 0.02, 0.44, 0.04, 0xb8bcc0, 0.7);
    p.rect(cx - 0.18, bottom + 0.06, 0.36, 0.09, 0x6a6e72, 0.6);
}

/// A photograph on the shawarma shop's menu: a wrap, a plate of falafel or a mixed grill, on a
/// dark wooden board.
fn dish_photo(p: &mut P, x: f32, y: f32, w: f32, h: f32, dish: usize) {
    let seed = p.seed;
    p.backdrop(x, y, w, h, 0x6a4628, 0x3a2414, 0.35);
    let (cx, cy) = (x + w / 2.0, y + h * 0.55);
    if dish == 0 {
        // two halves of a wrap, cut on the slant, the filling showing at the cut
        for (k, (ax, ay, bx, by)) in [(0.12, 0.8, 0.62, 0.38), (0.42, 0.9, 0.9, 0.5)].iter().enumerate() {
            let (a, b) = ((x + w * ax, y + h * ay), (x + w * bx, y + h * by));
            p.line(a, b, 0.17, 0xb8884a);
            p.line(a, b, 0.13, 0xecd29a);
            for j in 0..14 {
                let (dx, dy) = ((h2(j, k as i32, seed) - 0.5) * 0.12, (h2(j, k as i32 + 5, seed) - 0.5) * 0.1);
                let c = [0x8a4a20, 0x4a9a3a, 0xc83a2a, 0xf6f2e6, 0x9a5a28][(j % 5) as usize];
                p.dot(b.0 + dx, b.1 + dy, 0.022, c, 0.0);
            }
            for j in 0..5 {
                let t = 0.15 + j as f32 * 0.15;
                p.dot(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t - 0.03, 0.012, 0xa87838, 0.0);
            }
        }
        return;
    }
    p.oval(cx, cy, w * 0.42, h * 0.38, 0xf8f6f0, 0xd8d4cc);
    if dish == 1 {
        // falafel round a dish of houmous
        p.oval(cx + w * 0.12, cy - h * 0.02, w * 0.13, h * 0.13, 0xe8d0a0, 0xc8a870);
        p.dot(cx + w * 0.12, cy - h * 0.02, 0.015, 0x8a8a2a, 0.0);
        for k in 0..6 {
            let a = k as f32 / 6.0 * TAU;
            let (fx, fy) = (cx - w * 0.14 + 0.1 * a.cos(), cy + 0.07 * a.sin());
            p.dot(fx, fy, 0.05, 0x5a3412, 0.0);
            p.dot(fx - 0.01, fy - 0.01, 0.035, 0x8a5a26, 0.0);
        }
    } else {
        // yellow rice, lamb and chicken off the grill, a kofta
        p.oval(cx - w * 0.17, cy, w * 0.16, h * 0.22, 0xf0cc50, 0xd8a838);
        for k in 0..7 {
            let (mx, my) = (cx + w * 0.02 + (k % 4) as f32 * 0.06, cy - 0.06 + (k / 4) as f32 * 0.08);
            p.rect(mx, my, 0.05, 0.04, [0x7a3a18, 0xc88a3a][k % 2], 0.55);
        }
        p.line((cx + w * 0.02, cy + 0.11), (cx + w * 0.3, cy + 0.08), 0.045, 0x6a3014);
        p.dot(cx + w * 0.3, cy - 0.05, 0.03, 0x4a9a3a, 0.0);
        p.dot(cx + w * 0.33, cy - 0.02, 0.025, 0xc83a2a, 0.0);
    }
    // salad, and a wedge of lemon
    for k in 0..5 {
        p.dot(cx + (h2(k, 9, seed) - 0.5) * w * 0.5, cy + h * 0.26, 0.022, [0x4a9a3a, 0xc83a2a, 0x5aa83a][(k % 3) as usize], 0.0);
    }
    p.dot(cx - w * 0.3, cy + h * 0.2, 0.03, 0xf2e050, 0.0);
}

/// The shop's emblem: the stepped tiers of a cedar on a cream disc ringed in gold.
fn cedar(p: &mut P, cx: f32, cy: f32) {
    p.dot(cx, cy, 0.29, 0xd8b048, 0.0);
    p.dot(cx, cy, 0.26, 0xf4eedc, 0.0);
    p.rect(cx - 0.025, cy - 0.18, 0.05, 0.38, 0x6a4022, 0.6);
    for t in 0..3 {
        // broad flat tiers, the trunk showing between them
        let (y, w) = (cy - 0.14 + t as f32 * 0.1, 0.09 + t as f32 * 0.055);
        p.rect(cx - w, y, 2.0 * w, 0.045, 0x1e6a3a, 0.6);
        p.rect(cx - w + 0.04, y - 0.025, 2.0 * w - 0.08, 0.03, 0x1e6a3a, 0.6);
    }
}

fn shawarma(im: &mut Img) {
    let mut p = painter(im, F_SHAWARMA, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_LBC, fascia: 0x1a5a3a, pilaster: 0xece4cc, riser: 0x1a5a3a, door: 0x1a5a3a, inside: 0xfff0d8, lit: true });
    p.rect(0.12, 0.14, 5.76, 0.025, 0xd8b048, 0.66);
    p.rect(0.12, 0.8, 5.76, 0.025, 0xd8b048, 0.66);
    cedar(&mut p, 0.75, 0.47);
    cedar(&mut p, 5.25, 0.47);
    let board = |p: &mut P| {
        p.text_edged("CEDAR GRILL", 3.0, 0.4, 3.8, 0.38, 0xf6f2e6, 0x0a2a18, 0.9);
        p.text("SHAWARMA  FALAFEL  MIXED GRILL", 3.0, 0.7, 3.4, 0.13, 0xe0b850, 0.9);
    };
    board(&mut p);
    p.glow(0.0, 0.11, 6.0, 0.72, 0.22);
    board(&mut p);
    let (wx, wy, ww, wh) = WIN;
    let (tx, ty) = p.px(wx, wy);
    let tile = 0.2 * p.sx;
    p.fill(wx, wy, ww, wh, |px, py| {
        let grout = ((px - tx) % tile) < 1.5 || ((py - ty) % tile) < 1.5;
        (if grout { hx(0xb8ac94) } else { hx(0xf0e6d0) }, 0.4)
    });
    // the lit menu across the back: three photographs, each dish's name and price under it
    p.rect(wx + 0.06, wy + 0.04, ww - 0.12, 0.9, 0x1a1a1c, 0.6);
    let dishes = [("SHAWARMA", "WRAP  \u{a3}3.20"), ("FALAFEL", "PLATE  \u{a3}2.80"), ("MIXED GRILL", "PLATE  \u{a3}5.50")];
    for (k, (name, price)) in dishes.iter().enumerate() {
        let x = wx + 0.12 + k as f32 * 1.28;
        p.rect(x, wy + 0.08, 1.22, 0.82, 0xf8f6f0, 0.5);
        dish_photo(&mut p, x + 0.06, wy + 0.12, 1.1, 0.44, k);
        p.text(name, x + 0.61, wy + 0.65, 1.2, 0.13, 0x1a5a3a, 0.0);
        p.text(price, x + 0.61, wy + 0.8, 1.12, 0.13, 0xb01818, 0.0);
    }
    // the spits before their burners: chicken, and lamb
    for (k, col) in [0xd8a048u32, 0x9a5a2a].iter().enumerate() {
        let bx = wx + 0.3 + k as f32 * 0.95;
        p.rect(bx, wy + 1.0, 0.64, 0.72, 0x2a2a2c, 0.6);
        for b in 0..7 {
            p.rect(bx + 0.06, wy + 1.06 + b as f32 * 0.09, 0.52, 0.035, 0xff6a1a, 0.5);
        }
        spit(&mut p, bx + 0.32, wy + 1.1, wy + 1.56, 0.2, 0.11, *col);
    }
    // the salad bar on the right: a steel rim, trays of salad and pickles, flatbreads stacked
    let sy = wy + 1.3;
    let seed = p.seed;
    p.rect(wx + 2.3, sy, 1.7, 0.05, 0xd8dcdc, 0.7);
    for (k, c) in [0x5aa83a, 0xd03a2a, 0x7a2a6a, 0xece6d8, 0xe86a9a, 0x3a7a2a].iter().enumerate() {
        let x = wx + 2.34 + k as f32 * 0.27;
        p.rect(x, sy + 0.05, 0.25, 0.14, 0xb8bcc0, 0.7);
        for j in 0..10 {
            p.dot(x + 0.03 + h2(j, k as i32, seed) * 0.19, sy + 0.08 + h2(j, k as i32 + 9, seed) * 0.08, 0.025, *c, 0.0);
        }
    }
    for j in 0..6 {
        p.oval(wx + 3.55, sy - 0.03 - j as f32 * 0.025, 0.3, 0.035, 0xecd8a8, 0xc8a870);
    }
    p.rect(wx + 2.3, sy + 0.19, 1.7, 0.53, 0xa8acb0, 0.7);
    // the counter along the front
    let cy = wy + 1.74;
    p.rect(wx, cy, ww, 0.04, 0xd8dcdc, 0.7);
    p.rect(wx, cy + 0.04, ww, wy + wh - cy - 0.04, 0x1a5a3a, 0.45);
    p.rect(wx, cy + 0.07, ww, 0.02, 0xd8b048, 0.5);
    p.text("EAT IN OR TAKE AWAY", wx + ww / 2.0, wy + 1.92, 3.0, 0.14, 0xf4eedc, 0.0);
    p.glaze(wx, wy, ww, wh, true, 0.55);
    // the menu's lightbox and the burners brighter than the shop
    p.glow(wx + 0.06, wy + 0.04, ww - 0.12, 0.9, 0.85);
    for k in 0..2 {
        let bx = wx + 0.3 + k as f32 * 0.95;
        for b in 0..7 {
            let y = wy + 1.06 + b as f32 * 0.09;
            p.glow(bx + 0.06, y, 0.06, 0.035, 1.4);
            p.glow(bx + 0.52, y, 0.06, 0.035, 1.4);
        }
    }
    p.text("OPEN", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.4, 0.5, 0.1, 0xe83a2a, 0.8);
    p.rect(DOOR.0 + 0.12, WIN.1 + 0.6, DOOR.1 - 0.24, 0.38, 0xf4eedc, 0.5);
    p.text("HALAL", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.7, 0.7, 0.12, 0x1a5a3a, 0.0);
    p.text("OPEN TIL LATE", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.88, 0.72, 0.09, 0x1a1a1c, 0.0);
    p.weather(0.6);
}

/// A finger bun on a tray, `x` its middle and `y` the tray: white icing, or pink with a cherry.
fn iced_bun(p: &mut P, x: f32, y: f32, pink: bool) {
    p.oval(x, y - 0.055, 0.135, 0.055, 0xd89a58, 0xa86a30);
    p.oval(x, y - 0.085, 0.12, 0.035, if pink { 0xf2a8c0 } else { 0xfaf6ee }, if pink { 0xe890b0 } else { 0xe0dcd4 });
    if pink {
        p.dot(x, y - 0.125, 0.025, 0xc8102a, 0.0);
    }
}

/// A sausage roll lying on a tray, its left-hand end at `x`: the flaky pastry scored across the
/// top, the meat showing at the cut ends.
fn sausage_roll(p: &mut P, x: f32, y: f32) {
    p.oval(x + 0.13, y - 0.045, 0.13, 0.045, 0xecbc68, 0xb87a30);
    p.oval(x + 0.02, y - 0.045, 0.016, 0.03, 0xc08070, 0x9a5a48);
    p.oval(x + 0.24, y - 0.045, 0.016, 0.03, 0xc08070, 0x9a5a48);
    for k in 0..3 {
        let sx = x + 0.07 + k as f32 * 0.06;
        p.line((sx, y - 0.08), (sx + 0.025, y - 0.03), 0.012, 0x9a5a20);
    }
}

/// A pasty on its tray, `x` its middle: a half moon crimped along the top.
fn pasty(p: &mut P, x: f32, y: f32) {
    p.oval(x, y, 0.15, 0.12, 0xe0a858, 0xb0742a);
    for a in 0..10 {
        let t = PI + (a as f32 + 0.5) / 10.0 * PI;
        p.dot(x + 0.145 * t.cos(), y + 0.115 * t.sin(), 0.022, 0x9a6024, 0.0);
        p.dot(x + 0.14 * t.cos(), y + 0.11 * t.sin(), 0.014, 0xecbc68, 0.0);
    }
}

/// A steak bake, its left-hand end at `x`: a slab of puff pastry scored in a lattice.
fn steak_bake(p: &mut P, x: f32, y: f32) {
    p.rect(x, y - 0.12, 0.27, 0.12, 0xd89a48, 0.6);
    p.rect(x, y - 0.12, 0.27, 0.02, 0xecc070, 0.62);
    for k in 0..5 {
        let lx = x + 0.02 + k as f32 * 0.06;
        p.line((lx, y - 0.1), (lx + 0.05, y - 0.02), 0.008, 0xa86a28);
        p.line((lx + 0.05, y - 0.1), (lx, y - 0.02), 0.008, 0xa86a28);
    }
}

/// A shelf of the bakery's window: the tray's lip, and its ticket strip with what is on it and
/// what it costs.
fn bake_shelf(p: &mut P, y: f32, ticket: &str) {
    let (wx, _, ww, _) = WIN;
    p.rect(wx + 0.05, y - 0.02, ww - 0.1, 0.03, 0xf4f0e6, 0.6);
    for k in 0..40 {
        p.dot(wx + 0.1 + k as f32 * (ww - 0.2) / 39.0, y + 0.01, 0.02, 0xf8f4ea, 0.0);
    }
    p.rect(wx, y + 0.02, ww, 0.15, 0xf2e6c8, 0.55);
    p.rect(wx, y + 0.165, ww, 0.015, 0x4a2a18, 0.55);
    p.text(ticket, wx + ww / 2.0, y + 0.095, ww - 0.2, 0.13, 0x4a2a18, 0.0);
}

/// A star-shaped card: yellow, its points round it, the offer in red.
pub(super) fn starburst(p: &mut P, cx: f32, cy: f32, r: f32, lines: [&str; 3]) {
    for k in 0..18 {
        let a = k as f32 / 18.0 * TAU;
        p.line((cx, cy), (cx + (r + 0.06) * a.cos(), cy + (r + 0.06) * a.sin()), 0.07, 0xc8102a);
    }
    for k in 0..18 {
        let a = k as f32 / 18.0 * TAU;
        p.line((cx, cy), (cx + (r + 0.03) * a.cos(), cy + (r + 0.03) * a.sin()), 0.05, 0xf6d23a);
    }
    p.dot(cx, cy, r, 0xf6d23a, 0.0);
    p.text(lines[0], cx, cy - r * 0.52, r * 1.4, 0.1, 0xc8102a, 0.0);
    p.text(lines[1], cx, cy - r * 0.08, r * 1.65, 0.14, 0xc8102a, 0.0);
    p.text(lines[2], cx, cy + r * 0.48, r * 1.4, 0.21, 0xc8102a, 0.0);
}

/// A wheatsheaf: three stalks fanned out, their ears up.
fn wheatsheaf(p: &mut P, cx: f32, foot: f32) {
    for k in 0..3 {
        let lean = (k as f32 - 1.0) * 0.12;
        let top = (cx + lean, foot - 0.42 + (k as f32 - 1.0).abs() * 0.04);
        p.line((cx, foot), top, 0.02, 0xc89838);
        for j in 0..5 {
            let t = j as f32 / 5.0;
            let (ex, ey) = (top.0 - lean * 0.15 * t, top.1 + t * 0.15);
            p.oval(ex - 0.022, ey, 0.02, 0.03, 0xe8c060, 0xb88a30);
            p.oval(ex + 0.022, ey, 0.02, 0.03, 0xe8c060, 0xb88a30);
        }
        p.oval(top.0, top.1 - 0.02, 0.018, 0.03, 0xe8c060, 0xb88a30);
    }
    p.rect(cx - 0.06, foot - 0.13, 0.12, 0.03, 0xc8102a, 0.6);
}

fn cheggs(im: &mut Img) {
    let mut p = painter(im, F_CHEGGS, 6.0, 3.6);
    p.front(&Front { brick: &BRICK_RED, fascia: 0x4a2a18, pilaster: 0xf2e6c8, riser: 0x4a2a18, door: 0xf2e6c8, inside: 0xffe8c0, lit: true });
    // a chocolate-brown board, the name hand-lettered in cream edged with gold, a wheatsheaf
    // at each end
    p.rect(0.12, 0.14, 5.76, 0.02, 0xd8b048, 0.66);
    p.rect(0.12, 0.79, 5.76, 0.02, 0xd8b048, 0.66);
    wheatsheaf(&mut p, 0.75, 0.74);
    wheatsheaf(&mut p, 5.25, 0.74);
    let board = |p: &mut P, em: f32| {
        p.script("Cheggs", 3.0, 0.4, 3.0, 0.46, 0xf6ecd0, 0xc89838, em);
        p.script("family bakers", 3.0, 0.71, 2.4, 0.12, 0xe8d8a8, 0x2a160c, em);
    };
    board(&mut p, 0.0);
    p.glow(0.0, 0.11, 6.0, 0.72, 0.2);
    board(&mut p, 0.9);
    // a striped blind rolled up in its box over the window
    p.rect(0.3, 0.89, 4.17, 0.12, 0x3a2012, 0.6);
    for k in 0..28 {
        p.rect(0.32 + k as f32 * 0.148, 0.91, 0.074, 0.08, 0xf2e6c8, 0.6);
    }
    let (wx, wy, ww, wh) = WIN;
    p.backdrop(wx, wy, ww, wh, 0xc8965e, 0x8a5a32, 0.25);
    // the top shelf: iced buns, and the offer
    let s1 = wy + 0.62;
    for k in 0..9 {
        iced_bun(&mut p, wx + 0.28 + k as f32 * 0.3, s1, k % 3 == 1);
    }
    bake_shelf(&mut p, s1, "ICED BUNS 25p");
    // the middle: sausage rolls stacked two deep
    let s2 = wy + 1.17;
    for k in 0..13 {
        sausage_roll(&mut p, wx + 0.12 + k as f32 * 0.29, s2);
    }
    for k in 0..12 {
        sausage_roll(&mut p, wx + 0.26 + k as f32 * 0.29, s2 - 0.09);
    }
    bake_shelf(&mut p, s2, "SAUSAGE ROLL 45p");
    // the bottom: pasties, and steak bakes
    let s3 = wy + 1.72;
    for k in 0..6 {
        pasty(&mut p, wx + 0.28 + k as f32 * 0.31, s3);
    }
    for k in 0..6 {
        steak_bake(&mut p, wx + 2.15 + k as f32 * 0.3, s3);
    }
    bake_shelf(&mut p, s3, "PASTY 55p        STEAK BAKE 70p");
    starburst(&mut p, wx + ww - 0.5, wy + 0.36, 0.28, ["PASTIES", "2 FOR", "\u{a3}1"]);
    // sign-written across the top of the glass
    p.text_edged("HOT FOOD TO GO", wx + 1.6, wy + 0.17, 2.8, 0.2, 0xf6ecd0, 0x3a2012, 0.0);
    p.glaze(wx, wy, ww, wh, true, 0.5);
    p.script("fresh baked every morning", wx + ww / 2.0, SILL + 0.27, 3.6, 0.17, 0xf6ecd0, 0x2a160c, 0.0);
    p.text("OPEN", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.4, 0.5, 0.1, 0xc8102a, 0.6);
    p.rect(DOOR.0 + 0.12, WIN.1 + 0.6, DOOR.1 - 0.24, 0.4, 0xfaf6ee, 0.5);
    p.text("BREAD", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.68, 0.7, 0.09, 0x4a2a18, 0.0);
    p.text("CAKES", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.8, 0.7, 0.09, 0x4a2a18, 0.0);
    p.text("SANDWICHES", DOOR.0 + DOOR.1 / 2.0, WIN.1 + 0.92, 0.72, 0.09, 0x4a2a18, 0.0);
    p.weather(0.6);
}

/// Atlas 3: 2048 x 2048, the slots in rows of three (`slot_uv`).
pub(super) fn atlas3() -> TexOut {
    let mut im = Img::new(2048, 2048).with_em();
    barber(&mut im);
    bookies_b(&mut im);
    bookies_c(&mut im);
    crystals(&mut im);
    books(&mut im);
    launderette(&mut im);
    video(&mut im);
    charity(&mut im);
    parmos(&mut im);
    shawarma(&mut im);
    cheggs(&mut im);
    super::superstore::paint(&mut im);
    out(&im, 5.0, false, 0.85)
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// A rectangle of a front (metres from its slot's top left) in the atlas.
    fn part(slot: usize, wm: f32, hm: f32, r: (f32, f32, f32, f32)) -> Rect {
        let (_, u0, v0, u1, v1) = slot_uv(slot);
        let (su, sv) = ((u1 - u0) / wm, (v1 - v0) / hm);
        (u0 + r.0 * su, v0 + r.1 * sv, u0 + (r.0 + r.2) * su, v0 + (r.1 + r.3) * sv)
    }

    /// Every shop front has its own window display and lettering on its fascia; the door's glass
    /// is glossy and shows the shop lit inside after dark, but for the two that shut at night.
    #[test]
    fn every_front_has_its_own_window_and_lights_as_it_should() {
        let o = atlas3();
        assert_eq!((o.w, o.h), (2048, 2048));
        let (em, rough) = (o.emission.as_ref().unwrap(), o.rough_map.as_ref().unwrap());
        let shops: Vec<usize> = (F_BARBER..=F_CHEGGS).collect();
        let win = |s: usize| part(s, 6.0, 3.6, (WIN.0 + 0.1, WIN.1 + 0.1, WIN.2 - 0.2, WIN.3 - 0.2));
        let (dx, dw) = DOOR;
        let glass = |s: usize| part(s, 6.0, 3.6, (dx + 0.15, WIN.1 + 0.15, dw - 0.3, (3.6 - WIN.1) * 0.55 - 0.1));
        for (k, s) in shops.iter().enumerate() {
            assert!(spread(&o, part(*s, 6.0, 3.6, (0.3, 0.15, 5.4, 0.6))) > 0.05, "slot {s}: a blank fascia");
            for t in &shops[..k] {
                assert!(differ(&o, win(*s), win(*t)) > 0.08, "slots {t} and {s} have the same window");
            }
            let lit = ![F_BOOKIES_B, F_CHARITY].contains(s);
            let glow = mean_of(&o, em, glass(*s)).iter().sum::<f32>();
            assert_eq!(glow > 0.1, lit, "slot {s}: the door glows {glow:.2}");
            let g = texels(&o, glass(*s));
            assert!(g.iter().all(|i| (1..60).contains(&rough[*i])), "slot {s}: the door's glass is not glossy");
        }
    }
}
