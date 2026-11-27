//! The supermarkets' front (Kwik Valu and Savemore; `town/superstore.rs` builds it), in the
//! last free slots of the third facade atlas: two shop windows (the store seen through the
//! glass, the week's offers stuck on it), the lobby behind the automatic doors, and a sheet of
//! the doors' fittings (stickers, the stop strip, the sensor's face, the transom panel, the coir
//! mat, brushed aluminium) that the builder cuts its pieces from.
//!
//! Every name, brand and mark here is made up (the lottery's star included).
use super::*;

/// What the windows are painted as (metres): one 6 m bay, from the pavement to the fascia.
pub(crate) const WIN_M: (f32, f32) = (6.0, 3.4);
/// The lobby's back wall, floor to ceiling.
pub(crate) const LOBBY_M: (f32, f32) = (6.0, 3.0);
/// The kit sheet.
pub(crate) const KIT_M: (f32, f32) = (6.0, 3.6);
/// Pieces of the kit sheet: left, top, width, height (metres in the slot).
pub(crate) const KIT_AUTO: (f32, f32, f32, f32) = (0.1, 0.1, 1.6, 0.5);
pub(crate) const KIT_MIND: (f32, f32, f32, f32) = (1.9, 0.1, 1.6, 0.5);
pub(crate) const KIT_SENSOR: (f32, f32, f32, f32) = (3.7, 0.1, 1.2, 0.3);
pub(crate) const KIT_STRIP: (f32, f32, f32, f32) = (0.1, 0.8, 2.4, 0.12);
pub(crate) const KIT_TRANSOM: (f32, f32, f32, f32) = (0.1, 1.1, 5.8, 0.8);
pub(crate) const KIT_MAT: (f32, f32, f32, f32) = (0.1, 2.1, 3.0, 1.4);
pub(crate) const KIT_ALU: (f32, f32, f32, f32) = (3.3, 2.1, 2.6, 1.4);

/// The glazing of a window: its head and sill (metres down the slot), and the mullion between
/// its two panes.
const HEAD: f32 = 0.1;
const SILL: f32 = 2.92;
const ALU: u32 = 0xaeb2b6;

pub(super) fn paint(im: &mut Img) {
    window(im, F_SUPER_WIN_A, false);
    window(im, F_SUPER_WIN_B, true);
    lobby(im);
    kit(im);
}

/// Brushed aluminium: fine streaks along `x` (or along `y`).
fn brushed(p: &mut P, x: f32, y: f32, w: f32, h: f32, along_x: bool) {
    let seed = p.seed;
    let c = hx(ALU);
    p.fill(x, y, w, h, |px, py| {
        let (a, b) = if along_x { (px, py) } else { (py, px) };
        let s = nz(a * 0.04, b * 3.0, 6.0, seed + 61);
        (mul(c, 0.88 + 0.2 * s), 0.55)
    });
}

/// The store seen through glass over the rectangle (metres): strip lights on a tiled ceiling, the
/// far wall with its shelving, the floor, and the shelving runs end on to the window with an
/// aisle running away between each two. `ends`: the middles of the runs' ends, `w` their width.
/// The light is not glowed here (the caller does, pane by pane).
fn store(p: &mut P, x0: f32, y0: f32, x1: f32, y1: f32, ends: &[f32], w: f32, seed: u32) {
    let h = y1 - y0;
    let at = |v: f32| y0 + v * h;
    let (sx, sy, ox, oy) = (p.sx, p.sy, p.ox, p.oy);
    let (ceil_c, wall_c, floor_c) = (hx(0xe6e4da), hx(0xe9dcaa), hx(0xcfccc2));
    p.fill(x0, y0, x1 - x0, h, |px, py| {
        let (mx, my) = ((px - ox) / sx, (py - oy) / sy);
        let v = (my - y0) / h;
        if v < 0.27 {
            // ceiling tiles, their joints closing up towards the back
            let rows = [0.05f32, 0.11, 0.16, 0.2, 0.23, 0.25, 0.265];
            let joint = rows.iter().any(|r| (v - r).abs() < 0.004) || (mx * 1.6).fract() < 0.012;
            let c = mul(ceil_c, 0.86 + 0.12 * (v / 0.27) - if joint { 0.12 } else { 0.0 });
            (c, 0.5)
        } else if v < 0.36 {
            // the far wall over its shelving: a red band with the departments
            let c = if (0.31..0.33).contains(&v) { hx(0xc8281e) } else { wall_c };
            (mul(c, 0.92 + 0.08 * h2(px as i32 / 3, 0, seed)), 0.5)
        } else if v < 0.47 {
            // the shelving along the far wall, small with distance
            let row = ((v - 0.36) / 0.022) as i32;
            let cell = (mx / 0.06) as i32;
            let r = h2(cell, row, seed + 3);
            let c = if (v - 0.36) % 0.022 < 0.004 { hx(0x6a6e72) } else { [0.35 + 0.6 * r, 0.3 + 0.6 * h2(cell, row, seed + 4), 0.3 + 0.6 * h2(cell, row, seed + 5)] };
            (mul(c, 0.85), 0.5)
        } else {
            // the vinyl floor, the lights shining in it
            let d = (v - 0.47) / 0.53;
            let shine = ((mx * 0.67).fract() - 0.5).abs() < 0.08 && d < 0.7;
            let c = mul(floor_c, 0.78 + 0.18 * d + if shine { 0.12 * (1.0 - d) } else { 0.0 });
            (c, 0.45)
        }
    });
    // the sides of the runs, along each aisle to the back
    let top_n = 0.3;
    let bot_n = 0.97;
    for k in 0..ends.len().saturating_sub(1) {
        let (a, b) = (ends[k] + w * 0.5, ends[k + 1] - w * 0.5);
        let mid = (a + b) * 0.5;
        for edge in [a, b] {
            let far = edge + (mid - edge) * 0.72;
            let (xa, xb) = (edge.min(far), edge.max(far));
            let (s2, ox2, sx2, oy2, sy2) = (seed + k as u32 * 7, ox, sx, oy, sy);
            p.fill(xa, at(top_n), xb - xa, at(bot_n) - at(top_n), |px, py| {
                let (mx, my) = ((px - ox2) / sx2, (py - oy2) / sy2);
                // how far back along the aisle (0 at the window end, 1 at the back)
                let t = ((mx - edge) / (far - edge)).clamp(0.0, 1.0);
                let (top, bot) = (top_n + (0.38 - top_n) * t, bot_n + (0.6 - bot_n) * t);
                let v = (my - y0) / h;
                if v < top || v > bot {
                    // floor or ceiling as painted
                    return if v > bot { (mul(floor_c, 0.8 + 0.1 * t), 0.45) } else { (mul(ceil_c, 0.9), 0.5) };
                }
                let f = (v - top) / (bot - top);
                let shelf = (f * 5.0).fract();
                let (row, cell) = ((f * 5.0) as i32, (t.powf(0.6) * 14.0) as i32);
                let r = h2(cell, row, s2);
                let c = if shelf < 0.08 || f > 0.92 {
                    hx(0x8a8e92)
                } else {
                    [0.3 + 0.65 * r, 0.25 + 0.65 * h2(cell, row, s2 + 1), 0.25 + 0.6 * h2(cell, row, s2 + 2)]
                };
                (mul(c, 0.72 + 0.2 * (1.0 - t)), 0.5)
            });
        }
    }
    // strip lights, in rows going back
    for (v, len, th, step) in [(0.08f32, 1.1f32, 0.07f32, 1.5f32), (0.17, 0.8, 0.05, 1.1), (0.225, 0.55, 0.035, 0.8), (0.255, 0.35, 0.02, 0.6)] {
        let mut x = x0 + (h2(v as i32 * 100, 3, seed) * step);
        while x < x1 {
            p.rect(x, at(v) - th * 0.5, len.min(x1 - x), th, 0xfbfbf2, 0.7);
            x += step + len;
        }
    }
    // the runs' ends: a header card, five shelves of stock, the kick plate
    let pal = [0xd8282a, 0xf2c21c, 0x2a5fb0, 0x2f9a48, 0xf4f2ea, 0xe8742a, 0x7a3fa0, 0x9a2a2a, 0x40b0d0, 0xf0e070];
    for (k, &c) in ends.iter().enumerate() {
        let (ex, top, bot) = (c - w * 0.5, at(0.3), at(0.97));
        p.rect(ex, top, w, bot - top, 0x7d8286, 0.55);
        let heads = [("OFFER", 0xf6d21e, 0xc8102a), ("SAVE", 0xc8102a, 0xffffff), ("NEW", 0x2a5fb0, 0xffffff), ("HALF PRICE", 0xf6d21e, 0xc8102a)];
        let (word, bg, ink) = heads[(h2(k as i32, 9, seed) * 3.999) as usize];
        p.rect(ex - 0.03, top - 0.18, w + 0.06, 0.2, bg, 0.6);
        p.text(word, c, top - 0.08, w * 0.9, 0.13, ink, 0.0);
        let sh = (bot - top - 0.14) / 5.0;
        for s in 0..5 {
            let base = top + 0.04 + (s + 1) as f32 * sh;
            // stock: packets, tins and bottles in blocks of a colour
            let mut x = ex + 0.03;
            let mut j = 0;
            while x < ex + w - 0.05 {
                let r = h2(k as i32 * 16 + s as i32, j, seed + 11);
                let bw = (0.06 + 0.12 * r).min(ex + w - 0.03 - x);
                let bh = sh * (0.55 + 0.35 * h2(k as i32, j * 3 + s as i32, seed + 12));
                let col = pal[(h2(j, s as i32 + k as i32 * 5, seed + 13) * 9.999) as usize];
                p.rect(x, base - 0.03 - bh, bw, bh, col, 0.6);
                // labels across the fronts
                p.rect(x + bw * 0.15, base - 0.03 - bh * 0.6, bw * 0.7, bh * 0.2, if col == 0xf4f2ea { 0x2a5fb0 } else { 0xf4f2ea }, 0.6);
                x += bw + 0.012;
                j += 1;
            }
            // the shelf's edge, its price tickets
            p.rect(ex, base - 0.03, w, 0.03, 0xeeeeea, 0.62);
            for t in 0..4 {
                p.rect(ex + 0.06 + t as f32 * w / 4.0, base - 0.028, 0.06, 0.024, 0xf6d21e, 0.62);
            }
        }
        p.rect(ex, bot - 0.1, w, 0.1, 0x55585c, 0.6);
    }
    // the aisle signs hung over the aisles
    let names = [("1", "FRUIT & VEG"), ("2", "BAKERY"), ("3", "TINS"), ("4", "DRINKS"), ("5", "FROZEN"), ("6", "HOUSEHOLD"), ("7", "BEERS & WINES"), ("8", "PET FOOD")];
    for k in 0..ends.len().saturating_sub(1) {
        let mid = (ends[k] + ends[k + 1]) * 0.5;
        let (n, what) = names[((seed as usize / 7) + k * 3) % names.len()];
        let y = at(0.2);
        p.rect(mid - 0.005, at(0.0), 0.01, y - at(0.0), 0x55585c, 0.6);
        p.rect(mid - 0.36, y, 0.72, 0.2, 0x1d4f9a, 0.62);
        p.text(&format!("AISLE {n}"), mid, y + 0.055, 0.6, 0.07, 0xffffff, 0.0);
        p.text(what, mid, y + 0.145, 0.66, 0.06, 0xf6d21e, 0.0);
    }
}

/// An upright chiller cabinet seen from across the store: white sides, glass doors, milk and
/// cans lit inside.
fn chiller(p: &mut P, x: f32, y: f32, w: f32, h: f32, seed: u32) {
    p.rect(x, y, w, h, 0xf2f2ee, 0.6);
    p.rect(x, y, w, 0.16, 0x2a5fb0, 0.6);
    p.text("CHILLED", x + w / 2.0, y + 0.08, w * 0.7, 0.1, 0xffffff, 0.0);
    let doors = ((w / 0.6) as usize).max(1);
    let dw = (w - 0.06) / doors as f32;
    for d in 0..doors {
        let dx = x + 0.03 + d as f32 * dw;
        p.rect(dx, y + 0.2, dw - 0.03, h - 0.32, 0xdfe9f2, 0.4);
        let sh = (h - 0.4) / 5.0;
        for s in 0..5 {
            let base = y + 0.24 + (s + 1) as f32 * sh;
            let mut cx = dx + 0.03;
            let mut j = 0;
            while cx < dx + dw - 0.08 {
                let r = h2(d as i32 * 8 + s, j, seed + 21);
                // milk (white, coloured tops), juice cartons, cans
                let (col, top) = if s < 2 { (0xf8f8f4, [0x2a5fb0, 0x2f9a48, 0xd8282a][(r * 2.999) as usize]) } else if r < 0.5 { (0xf2a21c, 0xf2a21c) } else { (0xc8c8cc, 0xd8282a) };
                let bh = sh * 0.7;
                p.rect(cx, base - bh - 0.02, 0.07, bh, col, 0.5);
                p.rect(cx, base - bh - 0.02, 0.07, 0.03, top, 0.5);
                cx += 0.085;
                j += 1;
            }
            p.rect(dx, base - 0.02, dw - 0.03, 0.02, 0xc8ccd0, 0.6);
        }
        p.rect(dx + dw - 0.09, y + 0.5, 0.02, h * 0.4, 0xb8bcc0, 0.65);
    }
}

/// A day-glo card stuck in a window: `bg` with a border, its words in lines down it.
fn card(p: &mut P, x: f32, y: f32, w: f32, h: f32, bg: u32, edge: u32) {
    p.rect(x - 0.02, y - 0.02, w + 0.04, h + 0.04, edge, 0.4);
    p.rect(x, y, w, h, bg, 0.4);
    // the tape at the corners
    for (cx, cy) in [(x - 0.03, y - 0.03), (x + w - 0.05, y - 0.03)] {
        p.rect(cx, cy, 0.08, 0.05, 0xe8e4cc, 0.45);
    }
}

/// A five-pointed star (the lottery's made-up mark).
fn star(p: &mut P, cx: f32, cy: f32, r: f32, col: u32) {
    let (pcx, pcy) = p.px(cx, cy);
    let rp = r * p.sx;
    let c = hx(col);
    for y in (pcy - rp) as i32..=(pcy + rp) as i32 {
        for x in (pcx - rp) as i32..=(pcx + rp) as i32 {
            let (dx, dy) = (x as f32 + 0.5 - pcx, y as f32 + 0.5 - pcy);
            let k = (dx.atan2(-dy) / TAU * 5.0).rem_euclid(1.0);
            let d = k.min(1.0 - k) * 2.0;
            if (dx * dx + dy * dy).sqrt() <= rp * (1.0 - d) + rp * 0.4 * d {
                let i = p.im.idx(x, y);
                p.im.c[i] = c;
                p.im.hg[i] = 0.6;
            }
        }
    }
}

/// One window bay: the dwarf wall and sill, the store behind the glass, the offers on it, two
/// panes in a brushed aluminium frame.
fn window(im: &mut Img, slot: usize, b: bool) {
    let mut p = painter(im, slot, WIN_M.0, WIN_M.1);
    let seed = p.seed;
    p.brick(0.0, SILL, 6.0, WIN_M.1 - SILL, &BRICK_BUFF);
    p.rect(0.0, SILL, 6.0, 0.07, 0x9a968c, 0.78);
    p.shade(0.0, SILL + 0.07, 6.0, 0.06, 0.75);
    if b {
        store(&mut p, 0.0, HEAD, 6.0, SILL, &[0.55, 2.2, 3.85], 1.0, seed + 100);
        chiller(&mut p, 4.45, HEAD + 0.84, 1.55, 1.9, seed);
    } else {
        store(&mut p, 0.0, HEAD, 6.0, SILL, &[0.9, 2.55, 4.2, 5.85], 1.0, seed);
    }
    // the offers, stuck on the inside of the glass
    if b {
        // lager: a red card, a four-pack drawn on it
        let (x, y) = (0.35, 1.05);
        card(&mut p, x, y, 1.05, 1.25, 0xb01818, 0xf6d21e);
        p.text("LAGER", x + 0.525, y + 0.16, 0.9, 0.2, 0xf6d21e, 0.0);
        for k in 0..4 {
            let cx = x + 0.2 + k as f32 * 0.17;
            p.rect(cx, y + 0.34, 0.14, 0.34, 0xc8ccd2, 0.6);
            p.rect(cx, y + 0.42, 0.14, 0.12, 0x1d4f9a, 0.6);
            p.rect(cx + 0.03, y + 0.36, 0.03, 0.3, 0xf2f4f6, 0.6);
        }
        p.rect(x + 0.15, y + 0.5, 0.75, 0.04, 0xe8e4cc, 0.5);
        p.text("4 PACK", x + 0.525, y + 0.82, 0.9, 0.13, 0xffffff, 0.0);
        p.text("\u{a3}3.49", x + 0.525, y + 1.04, 0.95, 0.24, 0xf6d21e, 0.0);
        // the lottery: white card, blue edge, the star mark
        let (x, y) = (1.75, 1.2);
        card(&mut p, x, y, 1.0, 1.05, 0xfaf8f0, 0x1d3f8a);
        p.dot(x + 0.5, y + 0.33, 0.24, 0xc8102a, 0.0);
        star(&mut p, x + 0.5, y + 0.33, 0.2, 0xf6d21e);
        p.text("STAR DRAW", x + 0.5, y + 0.64, 0.9, 0.1, 0x1d3f8a, 0.0);
        p.text("LOTTERY", x + 0.5, y + 0.78, 0.9, 0.11, 0xc8102a, 0.0);
        p.text("SOLD HERE", x + 0.5, y + 0.93, 0.9, 0.11, 0xc8102a, 0.0);
        // a long strip along the foot of the glass
        p.rect(3.1, SILL - 0.3, 1.25, 0.22, 0xf6d21e, 0.4);
        p.text("CASHBACK", 3.72, SILL - 0.19, 1.1, 0.12, 0x1d3f8a, 0.0);
    } else {
        // two for a pound: the yellow star card
        super::fronts::starburst(&mut p, 0.95, 1.6, 0.48, ["OFFER", "2 FOR", "\u{a3}1"]);
        // bread: a white card, a loaf, the price
        let (x, y) = (1.75, 1.1);
        card(&mut p, x, y, 0.95, 1.2, 0xfaf8f0, 0xc8102a);
        p.rect(x, y, 0.95, 0.24, 0xc8102a, 0.4);
        p.text("BREAD", x + 0.475, y + 0.12, 0.8, 0.15, 0xffffff, 0.0);
        p.oval(x + 0.475, y + 0.47, 0.3, 0.14, 0xd89a52, 0x8a5222);
        p.oval(x + 0.475, y + 0.42, 0.24, 0.07, 0xe8b46a, 0xc88a42);
        p.text("WHITE SLICED", x + 0.475, y + 0.7, 0.85, 0.07, 0x333333, 0.0);
        p.text("39p", x + 0.475, y + 0.93, 0.85, 0.28, 0xc8102a, 0.0);
        // a long strip along the foot of the glass
        p.rect(3.1, SILL - 0.3, 2.8, 0.22, 0xc8102a, 0.4);
        p.text("LOW PRICES EVERY DAY", 4.5, SILL - 0.19, 2.6, 0.12, 0xf6d21e, 0.0);
    }
    // the light of the store through the glass (the panes only: not the frame drawn over them)
    for (x, w) in [(0.05, 2.9), (3.05, 2.9)] {
        p.glow(x, HEAD, w, SILL - HEAD, 0.5);
        let (x0, y0) = p.px(x, HEAD);
        let (x1, y1) = p.px(x + w, SILL);
        p.im.gloss(x0, y0, x1, y1, 0.08);
    }
    // the strip lights brighter than the rest
    for y in [0.08f32, 0.17, 0.225, 0.255] {
        let yy = HEAD + y * (SILL - HEAD);
        for (x, w) in [(0.05, 2.9), (3.05, 2.9)] {
            let (x0, y0) = p.px(x, yy - 0.04);
            let (x1, y1) = p.px(x + w, yy + 0.04);
            let im = &mut *p.im;
            for py in y0 as usize..y1 as usize {
                for px in x0 as usize..x1 as usize {
                    let i = py * im.w + px;
                    if im.c[i][0] > 0.9 && im.c[i][2] > 0.85 {
                        im.em[i] = im.c[i];
                    }
                }
            }
        }
    }
    // a sky sheen down the glass
    let (_, gy0) = p.px(0.0, HEAD);
    let gh = (SILL - HEAD) * p.sy;
    let (ax, ay) = p.px(0.0, HEAD);
    let (bx, by) = p.px(6.0, SILL);
    let s2 = p.seed;
    p.im.tint(ax, ay, bx, by, |px, py| {
        let v = (py - gy0) / gh;
        let streak = ((px * 0.004 + v * 0.6).fract() - 0.5).abs();
        1.0 + 0.12 * (1.0 - v).powi(2) * nz(px, py, 60.0, s2 + 41) + if streak < 0.04 { 0.06 } else { 0.0 }
    });
    // the frame: head, sill, the jambs at each end (half, the next bay has the other half) and
    // the mullion
    brushed(&mut p, 0.0, 0.0, 6.0, HEAD, true);
    brushed(&mut p, 0.0, SILL - 0.06, 6.0, 0.06, true);
    brushed(&mut p, 0.0, HEAD, 0.05, SILL - HEAD, false);
    brushed(&mut p, 5.95, HEAD, 0.05, SILL - HEAD, false);
    brushed(&mut p, 2.95, HEAD, 0.1, SILL - HEAD, false);
    p.rect(0.0, HEAD - 0.012, 6.0, 0.012, 0x3a3c40, 0.5);
    p.weather(0.35);
}

/// The lobby's back wall, seen through the doors: the inner doorway into the bright store, a
/// nest of trolleys and a stack of baskets on one side, the newspaper stand and the notice board
/// on the other.
fn lobby(im: &mut Img) {
    let mut p = painter(im, F_SUPER_LOBBY, LOBBY_M.0, LOBBY_M.1);
    let seed = p.seed;
    let (w, h) = LOBBY_M;
    // painted blockwork, a grey skirting, the tiled floor at the foot
    p.rect(0.0, 0.0, w, h, 0xeae4d2, 0.5);
    p.fill(0.0, 0.0, w, h - 0.15, |px, py| {
        let joint = (py / 26.0).fract() < 0.04 || ((px / 52.0 + if (py / 26.0) as i32 % 2 == 0 { 0.0 } else { 0.5 }).fract() < 0.02);
        (mul(hx(0xeae4d2), if joint { 0.86 } else { 0.96 + 0.04 * nz(px, py, 30.0, seed) }), if joint { 0.45 } else { 0.5 })
    });
    p.rect(0.0, h - 0.15, w, 0.15, 0x8f8f8a, 0.55);
    p.rect(0.0, h - 0.27, w, 0.12, 0x5a5c60, 0.6);
    // the sign over it all
    p.rect(1.5, 0.12, 3.0, 0.3, 0xc8281e, 0.6);
    p.text("PLEASE TAKE A TROLLEY OR BASKET", 3.0, 0.27, 2.8, 0.12, 0xffffff, 0.0);
    // the inner doorway: open, the store bright beyond
    let (dx, dy, dw) = (1.95, 0.6, 2.1);
    store(&mut p, dx, dy, dx + dw, h - 0.27, &[2.35, 3.65], 0.7, seed + 7);
    p.glow(dx, dy, dw, h - 0.27 - dy, 0.75);
    brushed(&mut p, dx - 0.08, dy - 0.08, dw + 0.16, 0.08, true);
    brushed(&mut p, dx - 0.08, dy, 0.08, h - 0.27 - dy, false);
    brushed(&mut p, dx + dw, dy, 0.08, h - 0.27 - dy, false);
    // the trolleys nested along the left: wire baskets one behind another, red handles
    let (tx, ty) = (0.12, 1.5);
    for k in 0..6 {
        let x = tx + k as f32 * 0.17;
        let (x0, y0) = p.px(x, ty);
        let (x1, y1) = p.px(x + 0.62, ty + 0.62);
        let (sx, sy) = (p.sx, p.sy);
        p.im.fill(x0, y0, x1, y1, |px, py| {
            let (u, v) = ((px - x0) / sx, (py - y0) / sy);
            let wire = (u / 0.05).fract() < 0.18 || (v / 0.06).fract() < 0.18 || u < 0.02 || v > 0.58;
            (if wire { mul(hx(0xc8ccd0), 0.85 + 0.15 * (k as f32 / 6.0)) } else { mul(hx(0xd8d2c0), 0.8) }, if wire { 0.7 } else { 0.5 })
        });
        p.rect(x - 0.04, ty - 0.08, 0.1, 0.06, 0xc8281e, 0.65);
    }
    for k in 0..6 {
        let x = tx + 0.05 + k as f32 * 0.17;
        p.rect(x, ty + 0.62, 0.55, 0.03, 0xaeb2b6, 0.7);
        p.rect(x + 0.02, ty + 0.65, 0.02, h - 0.3 - ty - 0.65, 0xaeb2b6, 0.7);
        p.dot(x + 0.03, h - 0.27, 0.035, 0x2a2a2c, 0.0);
        p.dot(x + 0.5, h - 0.27, 0.035, 0x2a2a2c, 0.0);
    }
    // the baskets, stacked
    for k in 0..6 {
        let y = h - 0.3 - (k + 1) as f32 * 0.09;
        p.rect(0.2, y, 0.48, 0.09, if k % 2 == 0 { 0xc8281e } else { 0xb02018 }, 0.6);
        p.rect(0.22, y + 0.03, 0.44, 0.012, 0x7a1410, 0.6);
    }
    // the notice board over the newspapers
    let (nx, ny) = (4.35, 0.62);
    p.rect(nx, ny, 1.5, 0.7, 0x7a5a3a, 0.5);
    p.rect(nx + 0.04, ny + 0.04, 1.42, 0.62, 0xb08a5a, 0.45);
    p.text("COMMUNITY NOTICES", nx + 0.75, ny + 0.11, 1.3, 0.07, 0x2a1a0a, 0.0);
    for k in 0..7 {
        let (cx, cy) = (nx + 0.08 + (k % 4) as f32 * 0.34, ny + 0.2 + (k / 4) as f32 * 0.22);
        let c = [0xfaf8f0, 0xf6e88a, 0xd8f0f8, 0xf8d8e0][(h2(k, 1, seed) * 3.999) as usize];
        p.rect(cx, cy, 0.28, 0.18, c, 0.45);
        for l in 0..3 {
            p.rect(cx + 0.03, cy + 0.04 + l as f32 * 0.04, 0.2 - l as f32 * 0.04, 0.012, 0x555555, 0.45);
        }
        p.dot(cx + 0.14, cy + 0.015, 0.012, 0xc8281e, 0.0);
    }
    // the newspaper stand: a wire rack, three tiers of papers
    let (sx0, sy0) = (4.35, 1.6);
    p.rect(sx0, sy0 - 0.2, 1.5, 0.18, 0x1d3f8a, 0.6);
    p.text("NEWSPAPERS", sx0 + 0.75, sy0 - 0.11, 1.3, 0.1, 0xffffff, 0.0);
    // (a masthead has room for five letters at this size)
    let heads = [("NEWS", 0x1d3f8a), ("DAILY", 0xc8102a), ("POST", 0x2a2a2a), ("STAR", 0xc8102a)];
    for tier in 0..3 {
        let y = sy0 + tier as f32 * 0.42;
        p.rect(sx0, y + 0.36, 1.5, 0.03, 0x8a8e92, 0.7);
        for k in 0..4 {
            let x = sx0 + 0.04 + k as f32 * 0.37;
            let (name, band) = heads[(k + tier) % 4];
            p.rect(x, y, 0.33, 0.36, 0xf2f0e8, 0.5);
            p.rect(x, y, 0.33, 0.07, band, 0.5);
            p.text(name, x + 0.165, y + 0.035, 0.3, 0.04, 0xffffff, 0.0);
            p.rect(x + 0.03, y + 0.1, 0.27, 0.05, 0x1a1a1a, 0.5);
            p.rect(x + 0.03, y + 0.18, 0.13, 0.12, [0x8a9ab0, 0xb08a6a, 0x6a8a6a][(k + tier * 2) % 3], 0.5);
            for l in 0..4 {
                p.rect(x + 0.18, y + 0.19 + l as f32 * 0.03, 0.11, 0.01, 0x777777, 0.5);
            }
        }
    }
    p.rect(sx0, h - 0.32, 1.5, 0.05, 0x8a8e92, 0.7);
    // the lobby's own light on all of it (the store beyond brighter, above)
    p.glow(0.0, 0.0, dx - 0.08, h, 0.42);
    p.glow(dx + dw + 0.08, 0.0, w - dx - dw - 0.08, h, 0.42);
    p.glow(dx - 0.08, 0.0, dw + 0.16, dy - 0.08, 0.42);
    p.weather(0.15);
}

/// The fittings of the doors, each in its own piece of the slot (the `KIT_*` rectangles).
fn kit(im: &mut Img) {
    let mut p = painter(im, F_SUPER_KIT, KIT_M.0, KIT_M.1);
    let seed = p.seed;
    p.rect(0.0, 0.0, KIT_M.0, KIT_M.1, 0x808080, 0.5);
    // AUTOMATIC DOOR: a blue sticker, white edge, the arrows apart
    let (x, y, w, h) = KIT_AUTO;
    p.rect(x, y, w, h, 0xffffff, 0.45);
    p.rect(x + 0.03, y + 0.03, w - 0.06, h - 0.06, 0x1d4f9a, 0.45);
    p.text("AUTOMATIC DOOR", x + w / 2.0, y + 0.16, w - 0.2, 0.15, 0xffffff, 0.0);
    let cy = y + 0.35;
    for (from, to) in [(x + w / 2.0 - 0.1, x + 0.25), (x + w / 2.0 + 0.1, x + w - 0.25)] {
        p.line((from, cy), (to, cy), 0.035, 0xffffff);
        let d = if to < from { 0.07 } else { -0.07 };
        p.line((to, cy), (to + d, cy - 0.06), 0.035, 0xffffff);
        p.line((to, cy), (to + d, cy + 0.06), 0.035, 0xffffff);
    }
    // MIND THE DOORS: yellow, black edge
    let (x, y, w, h) = KIT_MIND;
    p.rect(x, y, w, h, 0x141414, 0.45);
    p.rect(x + 0.04, y + 0.04, w - 0.08, h - 0.08, 0xf6d21e, 0.45);
    p.text("MIND THE DOORS", x + w / 2.0, y + 0.17, w - 0.2, 0.15, 0x141414, 0.0);
    p.text("KEEP CLEAR", x + w / 2.0, y + 0.35, w - 0.5, 0.1, 0x141414, 0.0);
    // the sensor's face: dark grey, its black window, a red light that is on
    let (x, y, w, h) = KIT_SENSOR;
    p.rect(x, y, w, h, 0x34363a, 0.6);
    p.rect(x + 0.08, y + 0.07, w - 0.36, h - 0.14, 0x0c0c0e, 0.3);
    p.dot(x + w - 0.14, y + h / 2.0, 0.035, 0xff2a1a, 1.0);
    p.rect(x, y + h - 0.025, w, 0.025, 0x1a1a1c, 0.6);
    // the stop strip: a frosted band across the glass, a row of red dots along it
    let (x, y, w, h) = KIT_STRIP;
    p.rect(x, y, w, h, 0xe6ecee, 0.4);
    p.rect(x, y, w, 0.012, 0xc8102a, 0.4);
    p.rect(x, y + h - 0.012, w, 0.012, 0xc8102a, 0.4);
    for k in 0..24 {
        p.dot(x + 0.05 + k as f32 * (w - 0.1) / 23.0, y + h / 2.0, 0.025, 0xc8102a, 0.0);
    }
    // the transom over the doors: brushed panel, its joints, small lettering
    let (x, y, w, h) = KIT_TRANSOM;
    brushed(&mut p, x, y, w, h, true);
    for k in 1..4 {
        p.rect(x + k as f32 * w / 4.0, y, 0.012, h, 0x6a6e72, 0.4);
    }
    p.rect(x, y + h - 0.02, w, 0.02, 0x5a5e62, 0.4);
    p.text("ENTRANCE", x + w / 2.0, y + h * 0.45, 1.6, 0.16, 0x2a2c30, 0.0);
    // the coir mat: black bristle in a rubber edge
    let (x, y, w, h) = KIT_MAT;
    p.rect(x, y, w, h, 0x111111, 0.5);
    p.fill(x + 0.06, y + 0.06, w - 0.12, h - 0.12, |px, py| {
        let fib = h2(px as i32, py as i32, seed + 71);
        let tuft = nz(px, py, 5.0, seed + 72);
        let worn = nz(px, py, 120.0, seed + 73);
        (mul(hx(0x2a2420), 0.55 + 0.45 * fib * tuft + 0.25 * (worn - 0.5).max(0.0)), 0.35 + 0.35 * fib)
    });
    // brushed aluminium for the frames
    let (x, y, w, h) = KIT_ALU;
    brushed(&mut p, x, y, w, h, false);
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    fn part(slot: usize, wm: f32, hm: f32, r: (f32, f32, f32, f32)) -> Rect {
        let (_, u0, v0, u1, v1) = slot_uv(slot);
        let (su, sv) = ((u1 - u0) / wm, (v1 - v0) / hm);
        (u0 + r.0 * su, v0 + r.1 * sv, u0 + (r.0 + r.2) * su, v0 + (r.1 + r.3) * sv)
    }

    /// The two stores' windows are not the same window; the glazing stops at the sill with the
    /// brick under it; every piece of the kit sheet the builder cuts out is painted where its
    /// constant says, on the grey ground between them.
    #[test]
    fn the_windows_differ_and_every_kit_piece_is_where_it_is_cut_from() {
        let mut im = Img::new(2048, 2048).with_em();
        paint(&mut im);
        let o = out(&im, 0.0, false, 0.85);
        let glazing = (0.2, HEAD + 0.1, 5.6, SILL - HEAD - 0.2);
        let (a, b) = (part(F_SUPER_WIN_A, WIN_M.0, WIN_M.1, glazing), part(F_SUPER_WIN_B, WIN_M.0, WIN_M.1, glazing));
        assert!(differ(&o, a, b) > 0.1, "the two windows are alike");
        for s in [F_SUPER_WIN_A, F_SUPER_WIN_B] {
            let brick = mean(&o, part(s, WIN_M.0, WIN_M.1, (0.2, SILL + 0.2, 5.6, WIN_M.1 - SILL - 0.25)));
            assert!(brick[0] > brick[2] + 0.05, "slot {s}: no brick under the sill: {:?}", brick);
        }
        assert!(spread(&o, part(F_SUPER_LOBBY, LOBBY_M.0, LOBBY_M.1, (0.0, 0.0, LOBBY_M.0, LOBBY_M.1))) > 0.03);
        let ground = hex(0x808080);
        for (n, r) in [("auto", KIT_AUTO), ("mind", KIT_MIND), ("sensor", KIT_SENSOR), ("strip", KIT_STRIP), ("transom", KIT_TRANSOM), ("mat", KIT_MAT), ("alu", KIT_ALU)] {
            let inset = (r.0 + 0.02, r.1 + 0.02, r.2 - 0.04, r.3 - 0.04);
            let m = mean(&o, part(F_SUPER_KIT, KIT_M.0, KIT_M.1, inset));
            assert!(dist(m, ground) > 0.12, "kit piece {n} is not painted: {:?}", m);
        }
        let gap = mean(&o, part(F_SUPER_KIT, KIT_M.0, KIT_M.1, (5.0, 0.15, 0.8, 0.5)));
        assert!(dist(gap, ground) < 0.05, "the kit's ground is {:?}", gap);
    }
}
