//! What gets stuck or sprayed on the town's walls (`T_DECALS`): estate agents' boards and
//! graffiti, each its own small picture so that a parade or a tower block can pick a different
//! one for each wall by where it stands (`town.rs`: `Gen::agent_board`, `Gen::graffiti`), instead
//! of one painted into a facade slot and repeated bay after bay.
//!
//! The atlas is 2048 x 1024 and cut out (alpha): the top half holds `BOARDS` boards in cells of
//! 256 x 256 (each board 256 x 192 at the top of its cell, 0.8 x 0.6 m), the bottom half `TAGS`
//! pieces of graffiti in cells of 256 x 128 (each `TAG_W` x `TAG_H` m on the wall).
//!
//! Every agent, name and tag here is made up: the agents carry Skelby's own place names or
//! invented partnerships, and the tags are short made-up names and the odd "woz ere" of the late
//! 90s. No real crew, writer, agent or brand, and nothing offensive.
use super::*;
use crate::math::smooth;

const W: usize = 2048;
const H: usize = 1024;
/// How many boards and how many pieces of graffiti the atlas holds.
pub(crate) const BOARDS: usize = 16;
pub(crate) const TAGS: usize = 32;
/// A board's size on the wall (metres).
pub(crate) const BOARD_W: f32 = 0.8;
pub(crate) const BOARD_H: f32 = 0.6;
/// A piece of graffiti's cell on the wall (metres): what is painted fills most of it.
pub(crate) const TAG_W: f32 = 1.9;
pub(crate) const TAG_H: f32 = 0.95;

/// (u0, v0, u1, v1) of board `i`.
pub(crate) fn board_uv(i: usize) -> (f32, f32, f32, f32) {
    let i = i % BOARDS;
    let (x, y) = ((i % 8) as f32 * 256.0, (i / 8) as f32 * 256.0);
    let e = 1.0;
    ((x + e) / W as f32, (y + e) / H as f32, (x + 256.0 - e) / W as f32, (y + 192.0 - e) / H as f32)
}

/// (u0, v0, u1, v1) of piece of graffiti `i`.
pub(crate) fn tag_uv(i: usize) -> (f32, f32, f32, f32) {
    let i = i % TAGS;
    let (x, y) = ((i % 8) as f32 * 256.0, 512.0 + (i / 8) as f32 * 128.0);
    let e = 1.0;
    ((x + e) / W as f32, (y + e) / H as f32, (x + 256.0 - e) / W as f32, (y + 128.0 - e) / H as f32)
}

#[derive(Clone, Copy)]
enum Look {
    /// The whole board one colour, the word large, the agent under it.
    Plain,
    /// White, the word reversed out of a band of colour across the top, the agent under it in
    /// the colour.
    Band,
    /// White, the agent's initials in a square of colour on the left, the word beside it.
    Block,
}

struct Board {
    look: Look,
    ground: u32,
    ink: u32,
    word: &'static str,
    agent: &'static str,
    tel: &'static str,
}

const fn b(look: Look, ground: u32, ink: u32, word: &'static str, agent: &'static str, tel: &'static str) -> Board {
    Board { look, ground, ink, word, agent, tel }
}

/// The boards: lettings, sales and shops, in the colours of a dozen made-up agents.
const BOARD_SET: [Board; BOARDS] = [
    b(Look::Plain, 0xc8281e, 0xffffff, "TO LET", "SKELBY LETTINGS", "TEL 2280"),
    b(Look::Band, 0x1d3a6a, 0x1d3a6a, "FOR SALE", "BRAITHWAITE & COE", "TEL 4417"),
    b(Look::Plain, 0xf2c81e, 0x161616, "SHOP TO LET", "APPLY WITHIN", ""),
    b(Look::Plain, 0x1f5a3a, 0xffffff, "TO LET", "STAITHE ESTATES", "TEL 3192"),
    b(Look::Band, 0x6a1a26, 0x6a1a26, "FOR SALE", "GOWLAND HEPPLE", "TEL 5530"),
    b(Look::Block, 0x2a4aa0, 0x2a4aa0, "LET", "BECKFOOT HOMES", "TEL 6021"),
    b(Look::Plain, 0x4a2a6a, 0xffffff, "TO LET", "HOWE BANK LETS", "TEL 2917"),
    b(Look::Band, 0x1a6a6a, 0x1a6a6a, "UNDER OFFER", "KIRKUP DOBSON", "TEL 4088"),
    b(Look::Band, 0xc8281e, 0xc8281e, "FLAT TO LET", "ENQUIRE WITHIN", ""),
    b(Look::Plain, 0xe07020, 0x161616, "OFFICES TO LET", "CARR & MOOREY", "TEL 3376"),
    b(Look::Block, 0x2a6a2a, 0x2a6a2a, "FOR SALE", "STAITHE ESTATES", "TEL 3192"),
    b(Look::Plain, 0x2a4aa0, 0xffffff, "TO LET", "BEECROFT & SON", "TEL 5814"),
    b(Look::Band, 0x1a1a1a, 0x1a1a1a, "SHOP TO LET", "TEL SKELBY 5150", ""),
    b(Look::Block, 0xc8281e, 0xc8281e, "SOLD", "SKELBY LETTINGS", "TEL 2280"),
    b(Look::Plain, 0xf6d23a, 0x1d3a6a, "FOR SALE", "GOWLAND HEPPLE", "TEL 5530"),
    b(Look::Plain, 0xefe6cc, 0x5a2a14, "TO LET", "CARR & MOOREY", "TEL 3376"),
];

/// Is board `i` one for an empty shop (rather than a flat or a house)?
pub(crate) fn board_for_shop(i: usize) -> bool {
    let w = BOARD_SET[i % BOARDS].word;
    w.starts_with("SHOP") || w.starts_with("OFFICES")
}

fn initials(s: &str) -> String {
    s.split_whitespace().filter(|w| w.chars().next().is_some_and(|c| c.is_ascii_alphabetic())).take(2).filter_map(|w| w.chars().next()).collect()
}

fn paint_board(im: &mut Img, i: usize, bd: &Board) {
    let (ox, oy) = ((i % 8) as f32 * 256.0, (i / 8) as f32 * 256.0);
    let mut p = P { im, ox, oy, sx: 256.0 / BOARD_W, sy: 192.0 / BOARD_H, wm: BOARD_W, hm: BOARD_H, seed: 7100 + i as u32 * 13 };
    let (wm, hm) = (BOARD_W, BOARD_H);
    // the board is solid all over its rectangle
    let (x1, y1) = p.px(wm, hm);
    for y in oy as usize..y1 as usize {
        for x in ox as usize..x1 as usize {
            p.im.a[y * W + x] = 1.0;
        }
    }
    let white = 0xf6f4ee;
    match bd.look {
        Look::Plain => {
            p.rect(0.0, 0.0, wm, hm, bd.ground, 0.6);
            p.text(bd.word, wm / 2.0, 0.24, wm - 0.1, 0.22, bd.ink, 0.0);
            p.rect(0.06, 0.40, wm - 0.12, 0.008, bd.ink, 0.6);
            p.text(bd.agent, wm / 2.0, 0.465, wm - 0.14, 0.07, bd.ink, 0.0);
            if !bd.tel.is_empty() {
                p.text(bd.tel, wm / 2.0, 0.545, wm * 0.5, 0.045, bd.ink, 0.0);
            }
        }
        Look::Band => {
            p.rect(0.0, 0.0, wm, hm, white, 0.6);
            p.rect(0.0, 0.0, wm, 0.33, bd.ground, 0.6);
            p.text(bd.word, wm / 2.0, 0.165, wm - 0.1, 0.19, white, 0.0);
            p.text(bd.agent, wm / 2.0, 0.42, wm - 0.12, 0.075, bd.ink, 0.0);
            if !bd.tel.is_empty() {
                p.text(bd.tel, wm / 2.0, 0.52, wm * 0.5, 0.05, 0x2a2a2a, 0.0);
            }
        }
        Look::Block => {
            p.rect(0.0, 0.0, wm, hm, white, 0.6);
            p.rect(0.04, 0.04, 0.3, 0.3, bd.ground, 0.6);
            p.text(&initials(bd.agent), 0.19, 0.19, 0.24, 0.16, white, 0.0);
            p.text(bd.word, 0.565, 0.19, 0.4, 0.2, bd.ink, 0.0);
            p.rect(0.04, 0.39, wm - 0.08, 0.035, bd.ground, 0.6);
            p.text(bd.agent, wm / 2.0, 0.475, wm - 0.12, 0.065, bd.ink, 0.0);
            if !bd.tel.is_empty() {
                p.text(bd.tel, wm / 2.0, 0.55, wm * 0.5, 0.04, 0x2a2a2a, 0.0);
            }
        }
    }
    // a thin frame, the screws, and a season or two of weather
    for (x, y, w, h) in [(0.0, 0.0, wm, 0.012), (0.0, hm - 0.012, wm, 0.012), (0.0, 0.0, 0.012, hm), (wm - 0.012, 0.0, 0.012, hm)] {
        p.rect(x, y, w, h, 0x8a8a86, 0.7);
    }
    for (x, y) in [(0.03, 0.03), (wm - 0.03, 0.03), (0.03, hm - 0.03), (wm - 0.03, hm - 0.03)] {
        let (cx, cy) = p.px(x, y);
        p.im.disc(cx, cy, 2.2, hx(0x9a9a96), 0.8, 0.0);
    }
    p.weather(0.5);
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    /// A throw-up: fat bubble letters, filled, a thick outline, a highlight.
    Throw,
    /// The same with a silver fill and a black outline, a second colour round that.
    Chrome,
    /// A tag: one joined-up line of spray, drips under it.
    Tag,
    /// Straight block letters with a drop shadow.
    Block,
    /// Felt-tip or thin spray, small and slanted: a message.
    Scrawl,
}

struct Piece {
    text: &'static str,
    style: Style,
    fill: u32,
    edge: u32,
    /// How faded it is (0 new, 1 nearly gone).
    fade: f32,
}

const fn t(text: &'static str, style: Style, fill: u32, edge: u32, fade: f32) -> Piece {
    Piece { text, style, fill, edge, fade }
}

/// Made-up writers' names and the odd message, in the colours that were in the shops' cans.
const TAG_SET: [Piece; TAGS] = [
    t("ZEKE", Style::Throw, 0xe84a8a, 0x141414, 0.1),
    t("DEKS", Style::Tag, 0x1a1a1a, 0, 0.2),
    t("ONER", Style::Chrome, 0xd8322e, 0x141414, 0.3),
    t("JAX", Style::Block, 0x38b6c4, 0x141414, 0.15),
    t("KROM", Style::Throw, 0x6ac04a, 0x141414, 0.35),
    t("VEX", Style::Tag, 0xd8322e, 0, 0.1),
    t("TEZ WOZ ERE", Style::Scrawl, 0x1a1a1a, 0, 0.25),
    t("MAKS", Style::Chrome, 0x2a5ad0, 0x141414, 0.2),
    t("TAZ", Style::Throw, 0xf2c230, 0x2a1a6a, 0.2),
    t("BLIK", Style::Tag, 0x2a5ad0, 0, 0.3),
    t("FLEX", Style::Block, 0xe8e8e0, 0x7a1a1a, 0.4),
    t("DOZY", Style::Throw, 0x9a5ad0, 0xf2f2f2, 0.15),
    t("NERK", Style::Tag, 0x6ac04a, 0, 0.2),
    t("KEV 4 SHAZ", Style::Scrawl, 0xd8322e, 0, 0.1),
    t("WIZ", Style::Chrome, 0x38b6c4, 0x141414, 0.45),
    t("LUX", Style::Throw, 0xf08a2a, 0x141414, 0.25),
    t("RIZ", Style::Tag, 0xf2f2f2, 0, 0.15),
    t("SKEL", Style::Block, 0xf2c230, 0x141414, 0.3),
    t("OBY", Style::Throw, 0x4fd0c8, 0x141414, 0.05),
    t("KAOS", Style::Chrome, 0xe84a8a, 0x141414, 0.25),
    t("SNUG", Style::Tag, 0x9a5ad0, 0, 0.35),
    t("MIK 98", Style::Scrawl, 0x2a5ad0, 0, 0.1),
    t("BUZZ", Style::Throw, 0xd8322e, 0xf2f2f2, 0.3),
    t("JONO", Style::Tag, 0x1a1a1a, 0, 0.45),
    t("STIG", Style::Block, 0x6ac04a, 0x141414, 0.2),
    t("ZOOM", Style::Throw, 0x2a5ad0, 0xf2c230, 0.2),
    t("BOFF", Style::Tag, 0xd8322e, 0, 0.25),
    t("GAZ & LOU", Style::Scrawl, 0x1a1a1a, 0, 0.15),
    t("MONK", Style::Chrome, 0x6ac04a, 0x141414, 0.3),
    t("ROXY", Style::Throw, 0xe84a8a, 0xf2f2f2, 0.4),
    t("DAZ 97", Style::Tag, 0x38b6c4, 0, 0.2),
    t("VIBE", Style::Block, 0x9a5ad0, 0xf2f2f2, 0.1),
];

/// A cell to spray into: everything painted is made solid, everything else stays cut away.
struct Can<'a> {
    im: &'a mut Img,
    ox: f32,
    oy: f32,
    seed: u32,
}

impl Can<'_> {
    fn inside(&self, x: i32, y: i32) -> bool {
        x as f32 >= self.ox + 2.0 && (x as f32) < self.ox + 254.0 && y as f32 >= self.oy + 2.0 && (y as f32) < self.oy + 126.0
    }
    /// A round dab of radius `r` pixels; just outside it a little overspray on paint already there.
    fn dab(&mut self, cx: f32, cy: f32, r: f32, c: C3) {
        let rr = r * 1.3;
        for y in (cy - rr).floor() as i32..=(cy + rr).ceil() as i32 {
            for x in (cx - rr).floor() as i32..=(cx + rr).ceil() as i32 {
                if !self.inside(x, y) {
                    continue;
                }
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() / r;
                let i = self.im.idx(x, y);
                if d <= 1.0 {
                    self.im.c[i] = c;
                    self.im.a[i] = 1.0;
                    self.im.hg[i] = 0.55;
                } else if d < 1.3 && self.im.a[i] > 0.5 {
                    self.im.c[i] = mix3(self.im.c[i], c, 0.35 * (1.3 - d) / 0.3);
                }
            }
        }
    }
    /// A line of dabs from `a` to `b`.
    fn stroke(&mut self, a: (f32, f32), b: (f32, f32), r: f32, c: C3) {
        let n = ((b.0 - a.0).hypot(b.1 - a.1) / (r * 0.5).max(0.5)).ceil().max(1.0) as i32;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            self.dab(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, r, c);
        }
    }
}

/// The segments of a letter of the 5 x 7 font (column, row to column, row): each lit dot to its
/// lit neighbours right, below and diagonally below (a diagonal only where no square corner
/// carries the line), and a lone dot as a point.
fn segments(ch: char) -> Vec<((f32, f32), (f32, f32))> {
    let Some(g) = glyph(ch) else { return vec![] };
    let lit = |b: i32, row: i32| (0..5).contains(&b) && (0..7).contains(&row) && g[row as usize] & (0x10 >> b) != 0;
    let mut v = vec![];
    for row in 0..7 {
        for b in 0..5 {
            if !lit(b, row) {
                continue;
            }
            let p = (b as f32, row as f32);
            v.push((p, p));
            for (db, dr) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                let diag = db != 0 && dr != 0;
                if lit(b + db, row + dr) && !(diag && (lit(b + db, row) || lit(b, row + dr))) {
                    v.push((p, ((b + db) as f32, (row + dr) as f32)));
                }
            }
        }
    }
    v
}

fn paint_tag(im: &mut Img, i: usize, pc: &Piece) {
    let (ox, oy) = ((i % 8) as f32 * 256.0, 512.0 + (i / 8) as f32 * 128.0);
    let seed = 7300 + i as u32 * 29;
    let mut can = Can { im, ox, oy, seed };
    let n = pc.text.chars().count() as f32;
    // letter advance and size: fat letters set close, a tag's joined up, a scrawl small
    let (adv, fill_w, max_h) = match pc.style {
        Style::Throw | Style::Chrome => (5.3, 0.84, 0.6),
        Style::Block => (6.2, 0.86, 0.6),
        Style::Tag => (5.4, 0.84, 0.66),
        Style::Scrawl => (6.0, 0.92, 0.5),
    };
    let dot = (256.0 * fill_w / (n * adv + 1.5)).min(128.0 * max_h / 7.0);
    let x0 = ox + (256.0 - (n * adv - (adv - 5.0)) * dot) * 0.5;
    let y0 = oy + (128.0 - 7.0 * dot) * 0.5;
    let slant = match pc.style {
        Style::Scrawl => 0.35,
        Style::Tag => 0.28,
        Style::Throw | Style::Chrome => 0.12,
        Style::Block => 0.2,
    };
    // where a point of letter `k` lands: slanted, the letters bobbing and a little different in size
    let at = |k: usize, p: (f32, f32)| {
        let bob = (h2(k as i32, 1, seed) - 0.5) * dot * if pc.style == Style::Block { 0.3 } else { 1.4 };
        let grow = 1.0 + (h2(k as i32, 2, seed) - 0.5) * if matches!(pc.style, Style::Throw | Style::Chrome) { 0.24 } else { 0.1 };
        let (cx, cy) = (p.0 - 2.0, p.1 - 3.0);
        let (lx, ly) = (2.0 + cx * grow, 3.0 + cy * grow);
        (x0 + (k as f32 * adv + lx + 0.5 + slant * (6.0 - ly)) * dot, y0 + (ly + 0.5) * dot + bob)
    };
    let letters: Vec<Vec<((f32, f32), (f32, f32))>> = pc.text.chars().map(segments).collect();
    let pass = |can: &mut Can, r: f32, c: C3, off: (f32, f32)| {
        for (k, segs) in letters.iter().enumerate() {
            for (a, b) in segs {
                let (pa, pb) = (at(k, *a), at(k, *b));
                can.stroke((pa.0 + off.0, pa.1 + off.1), (pb.0 + off.0, pb.1 + off.1), r, c);
            }
        }
    };
    let (fill, edge) = (hx(pc.fill), hx(pc.edge));
    match pc.style {
        Style::Throw | Style::Chrome => {
            if pc.style == Style::Chrome {
                // the outer line in the colour, then black, then the silver
                pass(&mut can, dot * 1.45, fill, (0.0, 0.0));
                pass(&mut can, dot * 1.15, edge, (0.0, 0.0));
                pass(&mut can, dot * 0.8, hx(0xc8ccd0), (0.0, 0.0));
            } else {
                pass(&mut can, dot * 1.2, edge, (dot * 0.22, dot * 0.22));
                pass(&mut can, dot * 0.82, fill, (0.0, 0.0));
            }
            // shading down each letter, and the highlights
            let (top, y_span) = (y0, 7.0 * dot);
            let sheen = if pc.style == Style::Chrome { hx(0xf4f6f8) } else { mix3(fill, [1.0; 3], 0.45) };
            let low = if pc.style == Style::Chrome { hx(0x8a9098) } else { mul(fill, 0.72) };
            for y in oy as i32..(oy + 128.0) as i32 {
                for x in ox as i32..(ox + 256.0) as i32 {
                    let i = can.im.idx(x, y);
                    if can.im.a[i] < 0.5 {
                        continue;
                    }
                    let c = can.im.c[i];
                    let is_fill = (c[0] - fill[0]).abs() + (c[1] - fill[1]).abs() + (c[2] - fill[2]).abs() < 0.02;
                    let is_chrome = pc.style == Style::Chrome && (c[0] - 0.784).abs() < 0.02 && (c[2] - 0.816).abs() < 0.02;
                    if is_fill && pc.style == Style::Throw || is_chrome {
                        let v = ((y as f32 - top) / y_span).clamp(0.0, 1.0);
                        let base = if pc.style == Style::Chrome { mix3(sheen, low, (v * 1.6 - 0.2).clamp(0.0, 1.0)) } else { mix3(c, low, v * 0.8) };
                        can.im.c[i] = base;
                    }
                }
            }
            for (k, segs) in letters.iter().enumerate() {
                for (a, _) in segs.iter().filter(|(a, b)| a == b && a.1 < 2.0 && h2(a.0 as i32 + k as i32 * 7, a.1 as i32, seed + 5) > 0.7) {
                    let p = at(k, *a);
                    can.dab(p.0 - dot * 0.3, p.1 - dot * 0.3, dot * 0.22, [1.0; 3]);
                }
            }
        }
        Style::Block => {
            for s in (1..=5).rev() {
                let o = s as f32 * dot * 0.14;
                pass(&mut can, dot * 0.62, edge, (o, o));
            }
            pass(&mut can, dot * 0.55, fill, (0.0, 0.0));
        }
        Style::Tag => {
            pass(&mut can, dot * 0.36, fill, (0.0, 0.0));
            // drips off the foot of a few strokes
            for (k, segs) in letters.iter().enumerate() {
                for (a, _) in segs.iter().filter(|(a, b)| a == b && a.1 >= 5.0) {
                    if h2(a.0 as i32 + k as i32 * 11, a.1 as i32, seed + 7) > 0.6 {
                        let p = at(k, *a);
                        let len = dot * (1.0 + 3.0 * h2(a.0 as i32, k as i32, seed + 8));
                        can.stroke(p, (p.0, p.1 + len), dot * 0.16, fill);
                        can.dab(p.0, p.1 + len, dot * 0.24, fill);
                    }
                }
            }
        }
        Style::Scrawl => pass(&mut can, dot * 0.36, fill, (0.0, 0.0)),
    }
    // the paint faded and dirtied by its time on the wall
    let s2 = can.seed;
    for y in oy as i32..(oy + 128.0) as i32 {
        for x in ox as i32..(ox + 256.0) as i32 {
            let i = can.im.idx(x, y);
            if can.im.a[i] < 0.5 {
                continue;
            }
            let n = nz(x as f32, y as f32, 14.0, s2 + 3);
            let k = (pc.fade * (0.6 + 0.8 * n)).clamp(0.0, 0.85);
            can.im.c[i] = mix3(can.im.c[i], hx(0x8e8a84), k * 0.6);
            // and where it is wearing through, gone
            if pc.fade > 0.2 && nz(x as f32, y as f32, 6.0, s2 + 4) < pc.fade * 0.32 - 0.04 {
                can.im.a[i] = 0.0;
            }
        }
    }
}

/// The atlas (`T_DECALS`).
pub(crate) fn atlas() -> TexOut {
    let mut im = Img::new(W, H);
    im.a.iter_mut().for_each(|a| *a = 0.0);
    im.c.iter_mut().for_each(|c| *c = [0.55, 0.54, 0.52]);
    for (i, bd) in BOARD_SET.iter().enumerate() {
        paint_board(&mut im, i, bd);
    }
    for (i, pc) in TAG_SET.iter().enumerate() {
        paint_tag(&mut im, i, pc);
    }
    let mut o = out(&im, 0.0, false, 0.8);
    o.alpha = true;
    o
}

/// A burnt-out car's finish (`T_BURNT`, tiling): soot near black, rust from dark brown to
/// orange in patches and runs, the paint burnt back to grey primer and bare zinc in places, a
/// little warm scorched paint left at the edges of it. Drawn over a wreck's own relief and
/// occlusion (the client's `Mat::Burnt`), on the model's own unwrap.
pub(crate) fn burnt_tile() -> TexOut {
    let mut im = Img::new(512, 512);
    im.rg = vec![0; 512 * 512];
    for y in 0..512usize {
        for x in 0..512usize {
            let (u, v) = (x as f32 / 512.0, y as f32 / 512.0);
            let g = h2(x as i32, y as i32, 8101);
            let rust = fbm(u, v, 5, 4, 8102);
            let ash = fbm(u, v, 4, 4, 8103);
            let fine = fbm(u, v, 32, 2, 8104);
            // rust runs: long in v
            let run = vnoise(u * 48.0, v * 6.0, 48, 6, 8105);
            let soot = mul(hx(0x1a1613), 0.7 + 0.5 * fine + 0.15 * g);
            let rust_c = mix3(hx(0x341c12), hx(0x6c3a20), smooth(fine * 0.7 + run * 0.5, 0.3, 0.95));
            let mut c = soot;
            let mut rough = 0.9;
            let r = smooth(rust + 0.12 * run, 0.54, 0.7);
            c = mix3(c, rust_c, r);
            if r > 0.5 {
                rough = 0.97;
            }
            // grey primer and bare zinc where the paint burnt off cleanest, edged with scorched
            // paint gone brown
            let a = smooth(ash, 0.66, 0.71);
            let edge = smooth(ash, 0.6, 0.66) * (1.0 - a);
            c = mix3(c, mul(hx(0x4a2e22), 0.8 + 0.4 * g), edge * 0.7);
            c = mix3(c, mul(mix3(hx(0x56544f), hx(0x76726a), fine), 0.85 + 0.2 * g), a);
            if a > 0.5 {
                rough = 0.82;
            }
            let i = y * 512 + x;
            im.c[i] = c;
            im.hg[i] = 0.4 + 0.3 * fine + 0.2 * r;
            im.rg[i] = (rough * 255.0) as u8;
        }
    }
    out(&im, 2.0, true, 0.92)
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// Every board fills its rectangle and nothing is painted under it in its cell; every piece
    /// of graffiti is cut out round its letters, in the middle of its cell; neighbouring boards
    /// differ; the shop boards are the ones that say so.
    #[test]
    fn every_board_and_tag_is_where_its_uv_says() {
        let o = atlas();
        assert_eq!((o.w, o.h, o.alpha), (W as u32, H as u32, true));
        for i in 0..BOARDS {
            let r = board_uv(i);
            assert!(r.0 >= 0.0 && r.2 <= 1.0 && r.3 <= 0.5, "board {i} at {:?}", r);
            assert!(opaque(&o, r) > 0.97, "board {i} has holes: {:.2}", opaque(&o, r));
            let under = (r.0, r.3 + 2.0 / H as f32, r.2, r.1 + 254.0 / H as f32);
            assert!(opaque(&o, under) < 0.01, "board {i} spills under itself");
            if i > 0 {
                assert!(differ(&o, r, board_uv(i - 1)) > 0.1, "boards {} and {i} alike", i - 1);
            }
        }
        for i in 0..TAGS {
            let r = tag_uv(i);
            assert!(r.1 >= 0.5 && r.3 <= 1.0, "tag {i} at {:?}", r);
            let k = opaque(&o, r);
            assert!((0.03..0.9).contains(&k), "tag {i}: {:.2} of it painted", k);
            // painted about the middle of its cell, across and down
            let t: Vec<usize> = texels(&o, r).into_iter().filter(|j| o.rgba[j * 4 + 3] >= 128).collect();
            let (mx, my) = t.iter().fold((0.0, 0.0), |a, j| (a.0 + (j % W) as f32 / t.len() as f32, a.1 + (j / W) as f32 / t.len() as f32));
            let (cx, cy) = ((r.0 + r.2) * 0.5 * W as f32, (r.1 + r.3) * 0.5 * H as f32);
            assert!((mx - cx).abs() < 40.0 && (my - cy).abs() < 24.0, "tag {i} painted off its middle: ({mx:.0}, {my:.0}) not ({cx:.0}, {cy:.0})");
        }
        let shops: Vec<usize> = (0..BOARDS).filter(|i| board_for_shop(*i)).collect();
        assert_eq!(shops, vec![2, 9, 12]);
        assert_eq!(board_uv(BOARDS + 3), board_uv(3));
    }

    /// The burnt finish repeats without a seam either way.
    #[test]
    fn the_burnt_finish_tiles_without_a_seam() {
        let (a, b) = seams(&burnt_tile());
        assert!(a < 1.6 && b < 1.6, "seams {a:.2} across, {b:.2} down");
    }
}
