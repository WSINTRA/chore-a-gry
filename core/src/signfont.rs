//! The lettering on signs, boards and plates built in geometry (`town::Gen::sign`): a stroke
//! font in the manner of the road-sign sans (Transport) and the council signwriter, drawn as
//! the centre lines of strokes of one weight and turned into smooth flat ink (mitred corners,
//! bevelled points, square ends where a stroke ends square on). The 5 x 7 font of `tex.rs` stays
//! for lettering painted into textures (shop fronts, tags).
//!
//! Units are the capital height: the baseline at 0, capitals and ascenders to 1, the x-height
//! 0.7, tails down to -0.25. Text is laid out left to right as the reader sees it.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::sync::OnceLock;

/// Stroke weight (a little heavier than Transport Medium's, for reading at a distance).
pub const WEIGHT: f32 = 0.14;
const H: f32 = WEIGHT / 2.0;
/// Space between letters, beyond their ink.
const TRACK: f32 = 0.11;
/// The width of a word space.
const SPACE: f32 = 0.34;
/// How far below the baseline the tails reach (ink).
pub const DESCENT: f32 = 0.25;

/// The face: a plain sans for road signs and plates, or the same with slab serifs, as a
/// signwriter paints a name board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Face {
    Sans,
    Serif,
}

type Pt = (f32, f32);

/// A letter: its strokes' centre lines (from 0 at its left ink edge's centre line), and how far
/// the pen moves on after it.
struct Glyph {
    strokes: Vec<Vec<Pt>>,
    adv: f32,
}

// centre lines of the guide lines: baseline, capital, x-height, tail
const B: f32 = H;
const T: f32 = 1.0 - H;
const X: f32 = 0.7 - H;
const D: f32 = -DESCENT + H;

fn arc(cx: f32, cy: f32, rx: f32, ry: f32, a0: f32, a1: f32) -> Vec<Pt> {
    let n = (((a1 - a0).abs() / 12.0).ceil() as usize).max(2);
    (0..=n)
        .map(|i| {
            let a = (a0 + (a1 - a0) * i as f32 / n as f32) * PI / 180.0;
            (cx + rx * a.cos(), cy + ry * a.sin())
        })
        .collect()
}

fn l(p: &[Pt]) -> Vec<Pt> {
    p.to_vec()
}

/// Strokes joined end to end into one.
fn cat(parts: Vec<Vec<Pt>>) -> Vec<Pt> {
    let mut o: Vec<Pt> = vec![];
    for p in parts {
        for q in p {
            if o.last().is_none_or(|r| (r.0 - q.0).hypot(r.1 - q.1) > 1e-4) {
                o.push(q);
            }
        }
    }
    o
}

/// A bowl the x-height high (o, b, d, p, q, a, g): its middle at x `cx`, `rx` across.
fn bowl(cx: f32, rx: f32) -> Vec<Pt> {
    arc(cx, (X + B) / 2.0, rx, (X - B) / 2.0, 0.0, 360.0)
}

/// A dot (i, j, full stop, colon) with its bottom centre line at y.
fn dot(x: f32, y: f32) -> Vec<Pt> {
    l(&[(x, y), (x, y + 0.03)])
}

fn glyph_of(ch: char) -> Option<(f32, Vec<Vec<Pt>>)> {
    let m = (B + T) / 2.0;
    let g = |w: f32, s: Vec<Vec<Pt>>| Some((w, s));
    match ch {
        'A' => g(0.62, vec![l(&[(0.0, B), (0.31, T), (0.62, B)]), l(&[(0.1, 0.32), (0.52, 0.32)])]),
        'B' => g(0.52, vec![
            cat(vec![l(&[(0.0, m), (0.0, T), (0.27, T)]), arc(0.27, (T + m) / 2.0, 0.2, (T - m) / 2.0, 90.0, -90.0), l(&[(0.0, m)])]),
            cat(vec![l(&[(0.0, m), (0.27, m)]), arc(0.27, (m + B) / 2.0, 0.25, (m - B) / 2.0, 90.0, -90.0), l(&[(0.0, B), (0.0, m)])]),
        ]),
        'C' => g(0.58, vec![arc(0.34, m, 0.34, m - B, 48.0, 312.0)]),
        'D' => g(0.58, vec![cat(vec![l(&[(0.0, B), (0.0, T), (0.2, T)]), arc(0.2, m, 0.38, m - B, 90.0, -90.0), l(&[(0.0, B)])])]),
        'E' => g(0.48, vec![l(&[(0.48, T), (0.0, T), (0.0, B), (0.48, B)]), l(&[(0.0, m), (0.4, m)])]),
        'F' => g(0.46, vec![l(&[(0.46, T), (0.0, T), (0.0, B)]), l(&[(0.0, m), (0.4, m)])]),
        'G' => g(0.62, vec![cat(vec![arc(0.34, m, 0.34, m - B, 48.0, 355.0), l(&[(0.66, 0.44), (0.4, 0.44)])])]),
        'H' => g(0.56, vec![l(&[(0.0, B), (0.0, T)]), l(&[(0.56, B), (0.56, T)]), l(&[(0.0, m), (0.56, m)])]),
        'I' => g(0.0, vec![l(&[(0.0, B), (0.0, T)])]),
        'J' => g(0.42, vec![cat(vec![l(&[(0.42, T), (0.42, 0.32)]), arc(0.21, 0.32, 0.21, 0.25, 0.0, -165.0)])]),
        'K' => g(0.54, vec![l(&[(0.0, B), (0.0, T)]), l(&[(0.54, T), (0.0, 0.36)]), l(&[(0.19, 0.53), (0.56, B)])]),
        'L' => g(0.46, vec![l(&[(0.0, T), (0.0, B), (0.46, B)])]),
        'M' => g(0.72, vec![l(&[(0.0, B), (0.0, T), (0.36, 0.3), (0.72, T), (0.72, B)])]),
        'N' => g(0.58, vec![l(&[(0.0, B), (0.0, T), (0.58, B), (0.58, T)])]),
        'O' => g(0.7, vec![arc(0.35, m, 0.35, m - B, 0.0, 360.0)]),
        'P' => g(0.5, vec![cat(vec![l(&[(0.0, B), (0.0, T), (0.26, T)]), arc(0.26, 0.705, 0.24, T - 0.705, 90.0, -90.0), l(&[(0.0, 2.0 * 0.705 - T)])])]),
        'Q' => g(0.72, vec![arc(0.35, m, 0.35, m - B, 0.0, 360.0), l(&[(0.42, 0.28), (0.72, 0.04)])]),
        'R' => g(0.54, vec![
            cat(vec![l(&[(0.0, B), (0.0, T), (0.26, T)]), arc(0.26, 0.705, 0.24, T - 0.705, 90.0, -90.0), l(&[(0.0, 2.0 * 0.705 - T)])]),
            l(&[(0.24, 2.0 * 0.705 - T), (0.54, B)]),
        ]),
        'S' => g(0.54, vec![cat(vec![
            arc(0.27, (T + m) / 2.0, 0.25, (T - m) / 2.0, 28.0, 270.0),
            arc(0.27, (m + B) / 2.0, 0.27, (m - B) / 2.0, 90.0, -152.0),
        ])]),
        'T' => g(0.58, vec![l(&[(0.0, T), (0.58, T)]), l(&[(0.29, T), (0.29, B)])]),
        'U' => g(0.56, vec![cat(vec![l(&[(0.0, T), (0.0, 0.33)]), arc(0.28, 0.33, 0.28, 0.33 - B, 180.0, 360.0), l(&[(0.56, T)])])]),
        'V' => g(0.62, vec![l(&[(0.0, T), (0.31, B), (0.62, T)])]),
        'W' => g(0.88, vec![l(&[(0.0, T), (0.21, B), (0.44, 0.72), (0.67, B), (0.88, T)])]),
        'X' => g(0.6, vec![l(&[(0.0, T), (0.6, B)]), l(&[(0.6, T), (0.0, B)])]),
        'Y' => g(0.6, vec![l(&[(0.0, T), (0.3, 0.46), (0.6, T)]), l(&[(0.3, 0.46), (0.3, B)])]),
        'Z' => g(0.52, vec![l(&[(0.0, T), (0.52, T), (0.0, B), (0.52, B)])]),

        'a' => g(0.48, vec![bowl(0.23, 0.23), l(&[(0.48, X), (0.48, B)])]),
        'b' => g(0.5, vec![l(&[(0.0, T), (0.0, B)]), bowl(0.26, 0.24)]),
        'c' => g(0.45, vec![arc(0.25, (X + B) / 2.0, 0.25, (X - B) / 2.0, 45.0, 315.0)]),
        'd' => g(0.5, vec![bowl(0.24, 0.24), l(&[(0.5, T), (0.5, B)])]),
        'e' => g(0.48, vec![cat(vec![l(&[(0.02, 0.37), (0.48, 0.37)]), arc(0.25, 0.37, 0.23, X - 0.37, 0.0, 180.0), arc(0.25, 0.37, 0.23, 0.37 - B, 180.0, 318.0)])]),
        'f' => g(0.34, vec![cat(vec![arc(0.27, 0.8, 0.16, T - 0.8, 25.0, 180.0), l(&[(0.11, B)])]), l(&[(0.0, X), (0.32, X)])]),
        'g' => g(0.5, vec![bowl(0.24, 0.24), cat(vec![l(&[(0.5, X), (0.5, 0.0)]), arc(0.26, 0.0, 0.24, -D, 0.0, -165.0)])]),
        'h' => g(0.48, vec![l(&[(0.0, T), (0.0, B)]), cat(vec![arc(0.24, 0.4, 0.24, X - 0.4, 180.0, 0.0), l(&[(0.48, B)])])]),
        'i' => g(0.0, vec![l(&[(0.0, B), (0.0, X)]), dot(0.0, 0.87)]),
        'j' => g(0.22, vec![cat(vec![l(&[(0.22, X), (0.22, 0.0)]), arc(0.06, 0.0, 0.16, -D, 0.0, -140.0)]), dot(0.22, 0.87)]),
        'k' => g(0.46, vec![l(&[(0.0, T), (0.0, B)]), l(&[(0.44, X), (0.0, 0.25)]), l(&[(0.15, 0.36), (0.46, B)])]),
        'l' => g(0.0, vec![l(&[(0.0, T), (0.0, B)])]),
        'm' => g(0.74, vec![
            l(&[(0.0, B), (0.0, X)]),
            cat(vec![arc(0.185, 0.42, 0.185, X - 0.42, 180.0, 0.0), l(&[(0.37, B)])]),
            cat(vec![arc(0.555, 0.42, 0.185, X - 0.42, 180.0, 0.0), l(&[(0.74, B)])]),
        ]),
        'n' => g(0.48, vec![l(&[(0.0, B), (0.0, X)]), cat(vec![arc(0.24, 0.4, 0.24, X - 0.4, 180.0, 0.0), l(&[(0.48, B)])])]),
        'o' => g(0.52, vec![bowl(0.26, 0.26)]),
        'p' => g(0.5, vec![l(&[(0.0, X), (0.0, D)]), bowl(0.26, 0.24)]),
        'q' => g(0.5, vec![bowl(0.24, 0.24), l(&[(0.5, X), (0.5, D)])]),
        'r' => g(0.34, vec![l(&[(0.0, B), (0.0, X)]), arc(0.25, 0.38, 0.25, X - 0.38, 180.0, 62.0)]),
        's' => g(0.42, vec![cat(vec![
            arc(0.21, (X + 0.36) / 2.0, 0.19, (X - 0.36) / 2.0, 28.0, 270.0),
            arc(0.21, (0.36 + B) / 2.0, 0.21, (0.36 - B) / 2.0, 90.0, -152.0),
        ])]),
        't' => g(0.34, vec![cat(vec![l(&[(0.12, 0.88), (0.12, 0.2)]), arc(0.26, 0.2, 0.14, 0.2 - B, 180.0, 292.0)]), l(&[(0.0, X), (0.32, X)])]),
        'u' => g(0.48, vec![cat(vec![l(&[(0.0, X), (0.0, 0.3)]), arc(0.24, 0.3, 0.24, 0.3 - B, 180.0, 360.0)]), l(&[(0.48, X), (0.48, B)])]),
        'v' => g(0.5, vec![l(&[(0.0, X), (0.25, B), (0.5, X)])]),
        'w' => g(0.76, vec![l(&[(0.0, X), (0.18, B), (0.38, 0.52), (0.58, B), (0.76, X)])]),
        'x' => g(0.48, vec![l(&[(0.0, X), (0.48, B)]), l(&[(0.48, X), (0.0, B)])]),
        'y' => g(0.52, vec![l(&[(0.0, X), (0.27, 0.1)]), l(&[(0.52, X), (0.14, D)])]),
        'z' => g(0.44, vec![l(&[(0.0, X), (0.44, X), (0.0, B), (0.44, B)])]),

        '0' => g(0.56, vec![arc(0.28, m, 0.28, m - B, 0.0, 360.0)]),
        '1' => g(0.28, vec![l(&[(0.0, 0.76), (0.24, T), (0.24, B)])]),
        '2' => g(0.52, vec![cat(vec![arc(0.26, 0.68, 0.25, T - 0.68, 155.0, -32.0), l(&[(0.0, B), (0.54, B)])])]),
        '3' => g(0.52, vec![cat(vec![
            arc(0.25, (T + m) / 2.0, 0.23, (T - m) / 2.0, 150.0, -90.0),
            arc(0.25, (m + B) / 2.0, 0.27, (m - B) / 2.0, 90.0, -150.0),
        ])]),
        '4' => g(0.56, vec![l(&[(0.4, B), (0.4, T), (0.0, 0.3), (0.58, 0.3)])]),
        '5' => g(0.52, vec![cat(vec![l(&[(0.48, T), (0.05, T), (0.02, 0.52)]), arc(0.25, 0.32, 0.27, 0.32 - B, 132.0, -150.0)])]),
        '6' => g(0.54, vec![l(&[(0.44, T), (0.07, 0.4)]), arc(0.27, 0.3, 0.27, 0.3 - B, 0.0, 360.0)]),
        '7' => g(0.5, vec![l(&[(0.0, T), (0.5, T), (0.16, B)])]),
        '8' => g(0.54, vec![arc(0.27, (T + m) / 2.0, 0.23, (T - m) / 2.0, 0.0, 360.0), arc(0.27, (m + B) / 2.0, 0.27, (m - B) / 2.0, 0.0, 360.0)]),
        '9' => g(0.54, vec![arc(0.27, 0.7, 0.27, T - 0.7, 0.0, 360.0), l(&[(0.47, 0.6), (0.1, B)])]),

        '\'' | '\u{2019}' => g(0.04, vec![l(&[(0.04, T), (0.0, 0.7)])]),
        '-' => g(0.3, vec![l(&[(0.0, 0.4), (0.3, 0.4)])]),
        '.' => g(0.0, vec![dot(0.0, B)]),
        ',' => g(0.04, vec![l(&[(0.04, 0.12), (-0.03, -0.12)])]),
        '/' => g(0.4, vec![l(&[(0.0, 0.0), (0.4, 1.0)])]),
        ':' => g(0.0, vec![dot(0.0, B), dot(0.0, 0.5)]),
        '!' => g(0.0, vec![l(&[(0.0, 0.34), (0.0, T)]), dot(0.0, B)]),
        '?' => g(0.44, vec![cat(vec![arc(0.22, 0.72, 0.22, T - 0.72, 160.0, -60.0), l(&[(0.22, 0.34)])]), dot(0.22, B)]),
        '(' => g(0.18, vec![arc(0.5, 0.46, 0.5, 0.62, 140.0, 220.0)]),
        ')' => g(0.18, vec![arc(-0.32, 0.46, 0.5, 0.62, 40.0, -40.0)]),
        '&' => g(0.62, vec![cat(vec![
            l(&[(0.62, B), (0.15, 0.6)]),
            arc(0.26, 0.76, 0.14, T - 0.76, 236.0, -60.0),
            l(&[(0.04, 0.3)]),
            arc(0.24, 0.26, 0.21, 0.26 - B, 168.0, 350.0),
            l(&[(0.6, 0.4)]),
        ])]),
        '\u{a3}' => g(0.54, vec![cat(vec![arc(0.33, 0.72, 0.2, T - 0.72, 12.0, 180.0), l(&[(0.13, 0.3), (0.03, B), (0.54, B)])]), l(&[(0.0, 0.48), (0.36, 0.48)])]),
        _ => None,
    }
}

fn glyphs() -> &'static HashMap<char, Glyph> {
    static G: OnceLock<HashMap<char, Glyph>> = OnceLock::new();
    G.get_or_init(|| {
        let mut m = HashMap::new();
        let chars = ('A'..='Z').chain('a'..='z').chain('0'..='9').chain("'\u{2019}-.,/:!?()&\u{a3}".chars());
        for ch in chars {
            if let Some((w, strokes)) = glyph_of(ch) {
                // shift so the left ink edge is at 0
                let strokes = strokes.into_iter().map(|s| s.into_iter().map(|(x, y)| (x + H, y)).collect()).collect();
                m.insert(ch, Glyph { strokes, adv: w + WEIGHT + TRACK });
            }
        }
        m
    })
}

/// Whether the sign font has a glyph for the character (a space is left as a gap).
pub fn has(c: char) -> bool {
    glyphs().contains_key(&c)
}

/// Whether any of the text reaches below the baseline (g j p q y and the comma).
pub fn descends(text: &str) -> bool {
    text.chars().any(|c| matches!(c, 'g' | 'j' | 'p' | 'q' | 'y' | ','))
}

/// The width of the text's ink, in capital heights.
pub fn width(text: &str) -> f32 {
    let g = glyphs();
    let w: f32 = text.chars().map(|c| g.get(&c).map_or(SPACE, |g| g.adv)).sum();
    (w - TRACK).max(0.0)
}

/// The ink of a stroke: quads (a triangle repeats its last corner), counter-clockwise as the
/// reader sees them.
fn ink(pts: &[Pt], out: &mut Vec<[Pt; 4]>) {
    let n = pts.len();
    if n < 2 {
        return;
    }
    let norm = |a: Pt, b: Pt| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy).max(1e-6);
        ((dx / l, dy / l), (-dy / l, dx / l))
    };
    let add = |p: Pt, n: Pt, k: f32| (p.0 + n.0 * k, p.1 + n.1 * k);
    // a stroke that ends square on (along or across the lines of the page) ends square, half
    // its weight past the end, so that corners and stems are filled out; a slanted one ends
    // cut across
    let square = |d: Pt| d.0.abs() < 0.02 || d.1.abs() < 0.02;
    // each segment's two ends on its left and right, before the joins are worked out
    let segs: Vec<(Pt, Pt, Pt, Pt)> = (0..n - 1)
        .map(|i| {
            let (mut a, mut b) = (pts[i], pts[i + 1]);
            let (d, nn) = norm(a, b);
            if i == 0 && square(d) {
                a = add(a, d, -H);
            }
            if i == n - 2 && square(d) {
                b = add(b, d, H);
            }
            (add(a, nn, H), add(a, nn, -H), add(b, nn, H), add(b, nn, -H))
        })
        .collect();
    let mut segs = segs;
    for i in 1..n - 1 {
        let (_, n1) = norm(pts[i - 1], pts[i]);
        let (_, n2) = norm(pts[i], pts[i + 1]);
        let (sx, sy) = (n1.0 + n2.0, n1.1 + n2.1);
        let sl = sx.hypot(sy);
        let c = if sl > 1e-6 { (sx / sl) * n1.0 + (sy / sl) * n1.1 } else { 0.0 };
        if c > 0.5 {
            // a gentle turn: mitre the two ends together
            let mm = (sx / sl / c, sy / sl / c);
            let (l, r) = (add(pts[i], mm, H), add(pts[i], mm, -H));
            segs[i - 1].2 = l;
            segs[i - 1].3 = r;
            segs[i].0 = l;
            segs[i].1 = r;
        } else {
            // a point: bevel it, filling the wedges either side
            let p = pts[i];
            out.push([p, add(p, n1, H), add(p, n2, H), add(p, n2, H)]);
            out.push([p, add(p, n1, -H), add(p, n2, -H), add(p, n2, -H)]);
        }
    }
    for (l0, r0, l1, r1) in segs {
        out.push([r0, r1, l1, l0]);
    }
}

/// Slab serifs at the free ends of upright strokes standing on, or hanging from, the lines of
/// the page.
fn serifs(pts: &[Pt], out: &mut Vec<Vec<Pt>>) {
    let lines = [B, T, X, D];
    for (end, next) in [(pts[0], pts[1]), (pts[pts.len() - 1], pts[pts.len() - 2])] {
        let upright = (end.0 - next.0).abs() < 0.02 && (end.1 - next.1).abs() > 0.2;
        if upright && lines.iter().any(|y| (end.1 - y).abs() < 0.01) {
            let s = 0.13;
            out.push(vec![(end.0 - s, end.1), (end.0 + s, end.1)]);
        }
    }
}

/// The text's ink as quads (a triangle repeats its last corner), counter-clockwise as the
/// reader sees them, in capital heights from the left end of its baseline.
pub fn outline(text: &str, face: Face) -> Vec<[Pt; 4]> {
    let g = glyphs();
    let mut out = vec![];
    let mut x = 0.0;
    for c in text.chars() {
        let Some(gl) = g.get(&c) else {
            x += SPACE;
            continue;
        };
        let mut strokes: Vec<Vec<Pt>> = gl.strokes.iter().map(|s| s.iter().map(|p| (p.0 + x, p.1)).collect()).collect();
        if face == Face::Serif {
            let mut more = vec![];
            for s in &strokes {
                serifs(s, &mut more);
            }
            strokes.extend(more);
        }
        for s in &strokes {
            ink(s, &mut out);
        }
        x += gl.adv;
    }
    // every quad the right way round
    for q in out.iter_mut() {
        let area: f32 = (0..4).map(|i| q[i].0 * q[(i + 1) % 4].1 - q[(i + 1) % 4].0 * q[i].1).sum();
        if area < 0.0 {
            q.reverse();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every letter the signs use has a glyph, and its ink keeps to the guide lines.
    #[test]
    fn every_letter_is_drawn_inside_its_lines() {
        let all: String = ('A'..='Z').chain('a'..='z').chain('0'..='9').chain("'-.,/:&\u{a3}".chars()).collect();
        for c in all.chars() {
            let s = c.to_string();
            let o = outline(&s, Face::Sans);
            assert!(!o.is_empty(), "no ink for {c:?}");
            let (mut y0, mut y1, mut x0, mut x1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
            for q in &o {
                for p in q {
                    (x0, x1, y0, y1) = (x0.min(p.0), x1.max(p.0), y0.min(p.1), y1.max(p.1));
                }
            }
            let low = if descends(&s) { -DESCENT - 0.04 } else { -0.04 };
            assert!(y0 >= low && y1 <= 1.05, "{c:?} runs from {y0:.2} to {y1:.2} high");
            assert!(x0 >= -0.08 && x1 <= width(&s) + 0.08, "{c:?} runs from {x0:.2} to {x1:.2} across a width of {:.2}", width(&s));
        }
    }

    /// The sign font is narrower than the 5 x 7 font's six pixels a letter, so a board sized for
    /// that still holds its name.
    #[test]
    fn names_fit_the_old_measure() {
        for name in ["Whinney Garth Shops", "HOWE BANK PARADE", "St Hilda's Church", "Pigeon Bank Allotments", "Town Centre 1 1/2"] {
            let old = (name.chars().count() as f32 * 6.0 - 1.0) / 7.0;
            assert!(width(name) <= old, "{name}: {:.2} against {:.2}", width(name), old);
        }
    }
}
