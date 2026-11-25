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
    fn glaze(&mut self, x: f32, y: f32, w: f32, h: f32, lit: bool, glow: f32) {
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
    fn text_edged(&mut self, s: &str, cx: f32, cy: f32, mw: f32, mh: f32, col: u32, edge: u32, em: f32) {
        let d = 1.5 / self.sx;
        for (ox, oy) in [(d, d), (-d, d), (d, -d), (-d, -d), (d * 1.6, d * 1.6)] {
            self.text(s, cx + ox, cy + oy, mw, mh, edge, 0.0);
        }
        self.text(s, cx, cy, mw, mh, col, em);
    }

    /// A disc in metres.
    fn dot(&mut self, x: f32, y: f32, r: f32, c: u32, em: f32) {
        let (cx, cy) = self.px(x, y);
        let r = r * self.sx;
        self.im.disc(cx, cy, r, hx(c), 0.6, em);
    }

    /// A line a few pixels wide from one point to another (metres).
    fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, c: u32) {
        let n = (((b.0 - a.0).hypot(b.1 - a.1)) * self.sx / 1.5).ceil().max(1.0) as i32;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            self.dot(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, width * 0.5, c, 0.0);
        }
    }

    /// A smooth fill behind the glass: `top` to `bottom` down the window, with some noise.
    fn backdrop(&mut self, x: f32, y: f32, w: f32, h: f32, top: u32, bottom: u32, noise: f32) {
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

/// Atlas 3: 2048 x 2048, the slots in rows of three (`slot_uv`).
pub(super) fn atlas3() -> TexOut {
    let mut im = Img::new(2048, 2048).with_em();
    barber(&mut im);
    bookies_b(&mut im);
    bookies_c(&mut im);
    out(&im, 5.0, false, 0.85)
}
