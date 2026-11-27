//! The garage door atlas (`T_GARAGE_DOOR`): sixteen doors of the council's lock-ups, each the
//! 2.3 x 2.1 m opening (`DOOR_W`, `DOOR_H`) in a 512 px cell of a 4 x 4 atlas, its thin steel
//! frame round three sides and the gap under the door at the foot.
//!
//! Most are late-90s steel up-and-over doors, pressed with horizontal ribs, vertical ribs or
//! vertical grooves, in faded council paint: chipped at the edges, rusting from the bottom edge
//! and in a streak under the handle, dented, kicked, and now and then numbered by hand or tagged.
//! One is bare rusted steel and two are older timber side-hung pairs. The relief (ribs, boards,
//! dents, the frame) is in the height field, so the normal map catches a low sun; rust, bare wood,
//! the lock and the spray paint have roughness of their own. `town::Gen::garage_front` builds the
//! openings, puts the T-handle (or the padlock) on as geometry, and picks each door by where it
//! stands (`door_for`).
use super::*;

/// Width and height of a door's opening (metres): what one cell of the atlas covers.
pub(crate) const DOOR_W: f32 = 2.3;
pub(crate) const DOOR_H: f32 = 2.1;
/// The T-handle's height above the door's foot (metres), where the lock is drawn.
pub(crate) const HANDLE_Y: f32 = 1.02;
/// The cells of the atlas.
pub(crate) const DOORS: usize = 16;

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    /// Steel up-and-over, pressed with horizontal ribs.
    Ribs,
    /// Steel up-and-over, pressed with vertical ribs.
    VRibs,
    /// Steel up-and-over, flat with vertical V-grooves.
    Grooves,
    /// Steel up-and-over (horizontal ribs) gone to bare rust, a little grey primer left.
    Bare,
    /// A pair of side-hung timber doors, tongue-and-groove boards on strap hinges.
    Timber,
}

#[derive(Clone, Copy)]
struct Door {
    kind: Kind,
    paint: u32,
    /// How far gone: 0 sound .. 1 rusting through.
    rust: f32,
    /// How far the sun has chalked the paint.
    fade: f32,
    /// A number painted on by hand ("" none).
    num: &'static str,
    /// A spray tag: the letters, fill, outline.
    tag: Option<(&'static str, u32, u32)>,
    dents: u32,
    kick: bool,
}

const fn d(kind: Kind, paint: u32, rust: f32, fade: f32, num: &'static str, tag: Option<(&'static str, u32, u32)>, dents: u32, kick: bool) -> Door {
    Door { kind, paint, rust, fade, num, tag, dents, kick }
}

/// The council greens, greys and blues, the odd red and brown; three odd ones out (the bare one,
/// the two timber pairs). Three are numbered by hand and two tagged.
const SET: [Door; DOORS] = [
    d(Kind::Ribs, 0x4c6a48, 0.45, 0.35, "", None, 2, true),
    d(Kind::Ribs, 0x70746f, 0.30, 0.25, "14", None, 1, false),
    d(Kind::VRibs, 0x3d5c7e, 0.40, 0.30, "", None, 2, false),
    d(Kind::Grooves, 0xcbc4a8, 0.35, 0.15, "", None, 1, true),
    d(Kind::Ribs, 0x8a3228, 0.75, 0.45, "", None, 3, false),
    d(Kind::VRibs, 0x5e4430, 0.50, 0.30, "", None, 2, true),
    d(Kind::Ribs, 0x667684, 0.35, 0.30, "23", Some(("WS", 0xd8322e, 0xf2f2f2)), 1, false),
    d(Kind::Timber, 0x3e5a3c, 0.60, 0.50, "", None, 0, false),
    d(Kind::VRibs, 0x4a6a4e, 0.55, 0.30, "", None, 2, true),
    d(Kind::Grooves, 0x4e6a50, 0.40, 0.35, "", Some(("KEV", 0x6ac04a, 0x101010)), 1, false),
    d(Kind::Bare, 0x7a7c78, 1.0, 0.0, "", None, 3, true),
    d(Kind::Ribs, 0x5e6c70, 0.40, 0.30, "", None, 2, true),
    d(Kind::Timber, 0x4a3424, 0.50, 0.25, "31", None, 0, false),
    d(Kind::Ribs, 0x2e4a72, 0.50, 0.45, "", None, 1, false),
    d(Kind::VRibs, 0x7a7c76, 0.65, 0.25, "", None, 2, false),
    d(Kind::Grooves, 0x6a3a2c, 0.55, 0.40, "", None, 2, true),
];

/// What kind door `i` is.
pub(crate) fn kind(i: usize) -> Kind {
    SET[i % DOORS].kind
}

/// The door that stands at world point (x, z): a hash of where it is, so that it does not change
/// when a plot or a road is renumbered.
pub(crate) fn door_for(x: f32, z: f32) -> usize {
    (crate::math::hash((x * 2.0).round() as i32, (z * 2.0).round() as i32, 0x6a7a_9e11) % DOORS as u32) as usize
}

/// (u0, v0, u1, v1) of door `i` in `T_GARAGE_DOOR`, v0 at the top.
pub(crate) fn door_uv(i: usize) -> (f32, f32, f32, f32) {
    let (c, r) = ((i % 4) as f32 * 0.25, (i / 4 % 4) as f32 * 0.25);
    let e = 0.0006;
    (c + e, r + e, c + 0.25 - e, r + 0.25 - e)
}

const CELL: usize = 512;
/// Frame round the sides and top; the gap under the door.
const FRAME: f32 = 0.035;
const GAP: f32 = 0.022;

/// A trapezoid ridge across a period: 0 in the trough, 1 on the crown, with short ramps.
fn ridge(t: f32, crown: f32, ramp: f32) -> f32 {
    let d = (t.fract() - 0.5).abs();
    let half = crown * 0.5;
    ((half + ramp - d) / ramp).clamp(0.0, 1.0)
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Rust, from dark to orange by `n`.
fn rust_col(n: f32) -> C3 {
    if n < 0.5 {
        mix3(hx(0x3a2014), hx(0x6a3418), n * 2.0)
    } else {
        mix3(hx(0x6a3418), hx(0x9a5426), (n - 0.5) * 2.0)
    }
}

struct Cell<'a> {
    im: &'a mut Img,
    ox: f32,
    oy: f32,
    sx: f32,
    sy: f32,
    seed: u32,
}

impl Cell<'_> {
    /// Pixel of (metres across, metres down from the top).
    fn px(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x * self.sx, self.oy + y * self.sy)
    }
    fn inside(&self, x: f32, y: f32) -> bool {
        x >= self.ox + 2.0 && x < self.ox + CELL as f32 - 2.0 && y >= self.oy + 2.0 && y < self.oy + CELL as f32 - 2.0
    }
    /// Paint laid over whatever is there (the relief shows through): a soft disc of radius `r`
    /// pixels, `k` opaque, `rough` its roughness.
    fn daub(&mut self, cx: f32, cy: f32, r: f32, c: C3, k: f32, rough: f32) {
        for y in (cy - r).floor() as i32..=(cy + r).ceil() as i32 {
            for x in (cx - r).floor() as i32..=(cx + r).ceil() as i32 {
                if !self.inside(x as f32, y as f32) {
                    continue;
                }
                let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt() / r;
                if d < 1.0 {
                    let a = k * (1.0 - smooth(0.85, 1.0, d));
                    let i = self.im.idx(x, y);
                    self.im.c[i] = mix3(self.im.c[i], c, a);
                    if a > 0.5 {
                        self.im.rg[i] = (rough * 255.0) as u8;
                    }
                }
            }
        }
    }
    /// A number brushed on by hand: `hgt` metres high, its left foot at (x, y).
    fn scrawl(&mut self, s: &str, x: f32, y: f32, hgt: f32, col: u32) {
        let dot = hgt / 7.0;
        let c = hx(col);
        for (i, ch) in s.chars().enumerate() {
            let lean = (h2(i as i32, 5, self.seed) - 0.5) * 0.25;
            for (j, (b, row)) in strokes(ch).into_iter().enumerate() {
                // a dab, wandering a little: a brush, not a stencil
                let wx = (h2(j as i32, i as i32, self.seed + 1) - 0.5) * dot * 0.35;
                let wy = (h2(j as i32, i as i32, self.seed + 2) - 0.5) * dot * 0.35;
                let gx = x + (i as f32 * 5.8 + b + 0.5) * dot + (6.0 - row) * dot * lean + wx;
                let gy = y - hgt + (row + 0.5) * dot + wy;
                let (px, py) = self.px(gx, gy);
                self.daub(px, py, dot * 0.6 * self.sx, c, 0.9, 0.55);
            }
        }
    }
    /// Spray-can letters (after `P::tag`, but joined up), the relief left under the paint.
    fn tag(&mut self, s: &str, x: f32, y: f32, hgt: f32, fill: u32, outline: u32) {
        let dot = hgt / 7.0;
        for pass in 0..2 {
            let (r, c) = if pass == 0 { (dot * 1.15, hx(outline)) } else { (dot * 0.7, hx(fill)) };
            for (i, ch) in s.chars().enumerate() {
                let wob = (h2(i as i32, 3, self.seed) - 0.5) * dot * 1.4;
                for (b, row) in strokes(ch) {
                    let (px, py) = self.px(x + (i as f32 * 5.6 + b + 0.5) * dot, y + (row + 0.5) * dot + wob);
                    self.daub(px, py, r * self.sx, c, 0.95, 0.45);
                }
            }
        }
    }
}

/// Points along the strokes of a letter of the 5 x 7 font (column, row): each lit dot, and
/// between it and its lit neighbours to the right, below and diagonally below, so that the
/// letter is drawn in lines rather than beads.
fn strokes(ch: char) -> Vec<(f32, f32)> {
    let Some(g) = glyph(ch) else { return vec![] };
    let lit = |b: i32, row: i32| (0..5).contains(&b) && (0..7).contains(&row) && g[row as usize] & (0x10 >> b) != 0;
    let mut v = vec![];
    for row in 0..7 {
        for b in 0..5 {
            if !lit(b, row) {
                continue;
            }
            v.push((b as f32, row as f32));
            for (db, dr) in [(1, 0), (0, 1), (1, 1), (-1, 1)] {
                // (a diagonal only where the square corner is not there to carry the line)
                let diag = db != 0 && dr != 0;
                if lit(b + db, row + dr) && !(diag && (lit(b + db, row) || lit(b, row + dr))) {
                    v.push((b as f32 + db as f32 * 0.5, row as f32 + dr as f32 * 0.5));
                }
            }
        }
    }
    v
}

/// Height of a dent at (x, y) metres: the sum of soft hollows.
fn dents(door: &Door, seed: u32, x: f32, up: f32) -> f32 {
    let mut h = 0.0;
    for k in 0..door.dents as i32 {
        let cx = 0.3 + h2(k, 1, seed) * (DOOR_W - 0.6);
        let cy = 0.25 + h2(k, 2, seed) * 1.5;
        let r = 0.08 + h2(k, 3, seed) * 0.14;
        let d2 = ((x - cx).powi(2) + (up - cy).powi(2)) / (r * r);
        h += 0.45 * (-d2).exp();
    }
    if door.kick {
        let d2 = ((x - kick_x(seed)) / 0.13).powi(2) + ((up - 0.34) / 0.1).powi(2);
        h += 0.5 * (-d2).exp();
    }
    h
}

fn kick_x(seed: u32) -> f32 {
    DOOR_W * 0.5 + (h2(9, 9, seed) - 0.5) * 1.1
}

fn paint_door(im: &mut Img, i: usize, door: &Door) {
    let (ox, oy) = ((i % 4 * CELL) as f32, (i / 4 * CELL) as f32);
    let (sx, sy) = (CELL as f32 / DOOR_W, CELL as f32 / DOOR_H);
    let seed = 5100 + i as u32 * 131;
    let paint = hx(door.paint);
    let chalk = hx(0xc9c7bd);
    let primer = hx(0x8e8c86);
    let steel = !matches!(door.kind, Kind::Timber);
    let (hx0, hy0) = (DOOR_W * 0.5, HANDLE_Y);
    for py in 0..CELL {
        for px in 0..CELL {
            let (gx, gy) = (ox + px as f32 + 0.5, oy + py as f32 + 0.5);
            let (x, y) = ((px as f32 + 0.5) / sx, (py as f32 + 0.5) / sy);
            let up = DOOR_H - y;
            let big = nz(gx, gy, 70.0, seed);
            let fine = nz(gx, gy, 6.0, seed + 3);
            let (mut c, mut h, mut r);
            // the steel angle frame round the opening, and the dark line where the door meets it
            let edge = x.min(DOOR_W - x).min(y);
            if up < GAP {
                // the gap under the door: the dark of the garage, a little light on the sill
                let k = up / GAP;
                c = mul(hx(0x0c0c0d), 0.6 + 0.8 * k * k);
                h = 0.3;
                r = 1.0;
            } else if edge < FRAME {
                let fc = if steel { mul(paint, 0.62) } else { hx(0x4a3a2a) };
                c = mix3(fc, chalk, door.fade * 0.35 * big);
                c = mix3(c, rust_col(fine), (door.rust * (fine - 0.45) * 2.0).clamp(0.0, 0.8) * if up < 0.3 { 1.0 } else { 0.4 });
                h = 0.66 - 0.06 * smooth(0.0, FRAME, edge);
                r = 0.7;
            } else if edge < FRAME + 0.008 {
                c = hx(0x161514);
                h = 0.34;
                r = 1.0;
            } else {
                // the leaf: x and up measured inside the frame
                let (lx, lu) = (x - FRAME, up - GAP);
                let (lw, lh) = (DOOR_W - 2.0 * FRAME, DOOR_H - FRAME - GAP);
                let border = lx.min(lw - lx).min(lu).min(lh - lu);
                let inset = smooth(0.045, 0.06, border);
                let (relief, crease) = match door.kind {
                    Kind::Ribs | Kind::Bare => {
                        let t = ridge(lu / 0.105, 0.42, 0.13);
                        (0.17 * t * inset, (1.0 - t) * t * 4.0)
                    }
                    Kind::VRibs => {
                        let t = ridge(lx / 0.128, 0.4, 0.14);
                        (0.17 * t * inset, (1.0 - t) * t * 4.0)
                    }
                    Kind::Grooves => {
                        let g = ridge(lx / 0.287 + 0.5, 0.0, 0.035 / 0.287 * 0.5);
                        (-0.18 * g * inset, g)
                    }
                    Kind::Timber => {
                        // two leaves meeting in the middle, boards 95 mm wide, V-jointed
                        let mid = (x - DOOR_W * 0.5).abs();
                        let leaf_x = if x < DOOR_W * 0.5 { lx } else { lx - lw * 0.5 };
                        let j = ridge(leaf_x / 0.095 + 0.5, 0.0, 0.11);
                        let split = 1.0 - smooth(0.004, 0.008, mid);
                        (-0.16 * j - 0.3 * split, j.max(split))
                    }
                };
                // a pressed lip round the leaf, standing a little proud
                let lip = 0.05 * (1.0 - smooth(0.0, 0.03, border));
                h = 0.5 + relief + lip - dents(door, seed, x, up);
                r = 0.58 + 0.12 * big;
                c = match door.kind {
                    Kind::Timber => {
                        // grain along the boards
                        let grain = nz(gx * 6.0, gy * 0.25, 30.0, seed + 7);
                        let wood = mix3(hx(0x6e675a), hx(0x9a9282), grain);
                        let painted = mul(paint, 0.9 + 0.2 * grain);
                        // the paint peels in flakes from the lower boards and the joints
                        let peel = (nz(gx, gy, 14.0, seed + 8) + 0.25 * (1.0 - up / DOOR_H) + 0.2 * crease) > 1.02 - door.rust * 0.3;
                        if peel {
                            r = 0.85;
                            h -= 0.03;
                            wood
                        } else {
                            mix3(painted, chalk, door.fade * (0.3 + 0.5 * big))
                        }
                    }
                    Kind::Bare => {
                        // galvanising and grey primer in patches, the rest gone to rust
                        let n = nz(gx, gy, 24.0, seed + 9);
                        r = 0.9;
                        h += 0.025 * fine;
                        if n > 0.7 {
                            r = 0.65;
                            mul(mix3(primer, paint, fine), 0.7 + 0.2 * big)
                        } else {
                            rust_col(0.25 + 0.6 * fine * (0.6 + 0.4 * big))
                        }
                    }
                    _ => {
                        let base = mul(paint, 0.9 + 0.16 * big);
                        // chalked by the sun, the crowns of the ribs most
                        mix3(base, chalk, (door.fade * (0.2 + 0.5 * big) + 0.1 * relief.max(0.0)).min(0.6))
                    }
                };
                // grime in the creases and up from the ground
                c = mul(c, 1.0 - 0.08 * crease - 0.2 * (1.0 - smooth(0.0, 0.45, up)));
                // rain streaks down from the top
                let streak = nz(gx * 3.0, gy * 0.15, 40.0, seed + 11);
                c = mul(c, 1.0 - 0.18 * (streak - 0.58).max(0.0) * 3.0);
                if !steel {
                    // the foot of the boards gone dark with wet
                    c = mul(c, 1.0 - 0.35 * door.rust * (1.0 - smooth(0.0, 0.25 * (0.6 + big), lu)));
                } else if door.kind != Kind::Bare {
                    // rust: up from the bottom edge, in a streak below the handle, in chips
                    let foot = door.rust * (0.03 + 0.16 * nz(gx, 0.0, 26.0, seed + 12));
                    let mut rust = smooth(foot, foot * 0.55, lu);
                    let below = hy0 - 0.08 - up;
                    let w = 0.018 + 0.05 * below.max(0.0);
                    let run = (0.3 + 0.7 * door.rust) * (0.7 + 0.3 * nz(gx * 0.5, gy * 0.05, 12.0, seed + 13));
                    if below > 0.0 && below < run {
                        let across = (x - hx0).abs() / w;
                        let s = (1.0 - across * across).max(0.0) * (1.0 - below / run).powf(0.7) * (0.55 + 0.45 * nz(gx * 2.0, gy * 0.1, 10.0, seed + 16));
                        rust = rust.max(s * 0.75);
                    }
                    // chips: at the edges and the lower part most, the paint off to primer or rust
                    let wear = door.rust * 0.22 + 0.16 * (1.0 - smooth(0.0, 0.12, border)) + 0.12 * (1.0 - smooth(0.0, 0.6, up)) + 0.05 * crease;
                    let chip = fine * (0.75 + 0.25 * h2(gx as i32, gy as i32, seed + 14));
                    if chip > 0.86 - wear {
                        c = if chip > 0.9 - wear * 0.6 { rust_col(fine) } else { mix3(primer, c, 0.2) };
                        h -= 0.025;
                        r = r.max(0.8);
                    }
                    if rust > 0.0 {
                        c = mix3(c, rust_col(fine * (0.5 + 0.5 * big)), rust.min(1.0));
                        r = r + (0.92 - r) * rust.min(1.0);
                        h += 0.02 * rust * fine;
                    }
                }
                // a kick, low down: a rubber scuff in the dent
                if door.kind != Kind::Timber && door.kick {
                    let d2 = ((x - kick_x(seed)) / 0.12).powi(2) + ((up - 0.32) / 0.07).powi(2);
                    if d2 < 1.0 {
                        // scuffed in strokes, not a blot
                        let s = nz(gx * 0.3, gy * 3.0, 8.0, seed + 15);
                        let k = (1.0 - d2).sqrt() * ((s - 0.35) * 2.5).clamp(0.0, 1.0);
                        c = mix3(c, hx(0x2a2622), k * 0.8);
                    }
                }
            }
            let k = im.idx(gx as i32, gy as i32);
            im.c[k] = c;
            im.hg[k] = h;
            im.rg[k] = (r.clamp(0.05, 1.0) * 255.0) as u8;
        }
    }
    let mut cell = Cell { im, ox, oy, sx, sy, seed };
    // the lock (steel doors; the T-handle itself is geometry), or the timber doors' strap hinges
    // and hasp (the padlock is geometry)
    let plate = |cell: &mut Cell, x: f32, up: f32, w: f32, hgt: f32, col: u32, height: f32, rough: f32| {
        let (x0, y0) = cell.px(x - w * 0.5, DOOR_H - up - hgt * 0.5);
        let (x1, y1) = cell.px(x + w * 0.5, DOOR_H - up + hgt * 0.5);
        let (c, s) = (hx(col), cell.seed);
        for y in y0.round() as i32..y1.round() as i32 {
            for x in x0.round() as i32..x1.round() as i32 {
                let i = cell.im.idx(x, y);
                cell.im.c[i] = mul(c, 0.85 + 0.25 * h2(x, y, s + 20));
                cell.im.hg[i] = height;
                cell.im.rg[i] = (rough * 255.0) as u8;
            }
        }
    };
    if steel {
        plate(&mut cell, hx0, hy0, 0.05, 0.15, 0x7e807c, 0.74, 0.38);
        let (lx, ly) = cell.px(hx0, DOOR_H - hy0 + 0.045);
        cell.im.disc(lx, ly, 0.013 * sx, hx(0xa8945a), 0.8, 0.0);
        cell.im.disc(lx, ly, 0.004 * sx, hx(0x111111), 0.7, 0.0);
    } else {
        for side in [0.0, 1.0] {
            for upk in [0.45, 1.65] {
                let x = if side == 0.0 { FRAME + 0.25 } else { DOOR_W - FRAME - 0.25 };
                plate(&mut cell, x, upk, 0.46, 0.045, 0x2a2826, 0.62, 0.7);
            }
        }
        plate(&mut cell, hx0, hy0 + 0.08, 0.24, 0.05, 0x5a5a56, 0.66, 0.5);
    }
    if !door.num.is_empty() {
        let x = 0.25 + h2(1, 7, seed) * 0.35;
        let col = 0xe8e4d6;
        cell.scrawl(door.num, x, 0.6, 0.27, col);
    }
    if let Some((s, fill, line)) = door.tag {
        let hgt = 0.4;
        let wide = s.len() as f32 * 5.6 * hgt / 7.0;
        let x = 0.2 + h2(2, 7, seed) * (DOOR_W - 0.4 - wide).max(0.0);
        cell.tag(s, x, 1.25 + h2(3, 7, seed) * 0.2, hgt, fill, line);
    }
}

/// The atlas: `DOORS` doors in a 4 x 4 grid of 512 px cells.
pub(crate) fn atlas() -> TexOut {
    let mut im = Img::new(4 * CELL, 4 * CELL);
    im.rg = vec![0; im.w * im.h];
    for (i, door) in SET.iter().enumerate() {
        paint_door(&mut im, i, door);
    }
    out(&im, 4.0, false, 0.6)
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// Every door is painted in its own cell in (about) its own paint, the bare one rusty, with
    /// relief and a roughness of its own here and there; the doors stand along a street in no
    /// pattern and every one is used.
    #[test]
    fn every_door_is_painted_in_its_cell_and_used() {
        let o = atlas();
        assert_eq!((o.w, o.h), (4 * CELL as u32, 4 * CELL as u32));
        assert!(o.normal.is_some() && o.rough_map.as_ref().is_some_and(|r| r.iter().any(|x| *x != 0)));
        for (i, d) in SET.iter().enumerate() {
            let r = door_uv(i);
            assert!(r.0 > (i % 4) as f32 * 0.25 && r.2 < (i % 4 + 1) as f32 * 0.25 && r.1 > (i / 4) as f32 * 0.25 && r.3 < (i / 4 + 1) as f32 * 0.25);
            // the middle of the door, clear of the frame and the rust along its foot
            let mid = (r.0 + 0.06, r.1 + 0.05, r.2 - 0.06, r.1 + 0.15);
            let m = mean(&o, mid);
            let want = hex(d.paint);
            assert!(spread(&o, r) > 0.03, "door {i} is one flat colour");
            if d.kind == Kind::Bare {
                assert!(m[0] > m[2] + 0.15, "the bare door is not rusty: {:?}", m);
            } else {
                assert!(dist(m, want) < 0.45, "door {i} is {:?}, not near its paint {:06x}", m, d.paint);
            }
            if i > 0 {
                assert!(differ(&o, r, door_uv(i - 1)) > 0.05, "doors {} and {i} alike", i - 1);
            }
        }
        // along a row of lock-ups: every door turns up, and none twice running more than now and then
        let row: Vec<usize> = (0..400).map(|k| door_for(k as f32 * 3.1, 17.0)).collect();
        assert!((0..DOORS).all(|d| row.contains(&d)), "a door never used");
        assert!(row.windows(2).filter(|w| w[0] == w[1]).count() < 60);
        assert_eq!(door_for(12.1, -3.0), door_for(12.1, -3.0));
        assert_eq!(SET.iter().filter(|d| d.kind == Kind::Timber).count(), 2);
        assert!(kind(DOORS + 7) == SET[7].kind);
    }
}
