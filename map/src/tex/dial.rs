//! The soft clocks' face (`T_DIAL`, `clocks.rs`): a pocket watch's dial filling the square, the
//! disc's edge at the square's: a cream enamel face gone a little yellow and crazed with age,
//! Roman numerals with their feet to the middle (the four as IIII, as watches have it), a minute
//! track, a small seconds dial over the VI, the maker's name under the XII ("SKELBY"), and round
//! it all a reeded brass bezel. The hands are not painted: they are made and turned by
//! `render/clocks.rs`. The face's point (a, b) of the unit disc (b towards XII) is at
//! uv (0.5 + 0.5 a, 0.5 - 0.5 b).
use super::*;
use crate::math::smooth;

const SIZE: usize = 512;
/// The numerals, from the XII round.
const NUMERALS: [&str; 12] = ["XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI"];
/// Radii (of the unit disc): where the bezel starts, the minute track, the numerals' middles.
const BEZEL: f32 = 0.86;
const TRACK: (f32, f32) = (0.8, 0.83);
const NUM_R: f32 = 0.645;
const NUM_H: f32 = 0.15;
/// The small seconds dial: its middle (b) and radius.
pub const SUB: (f32, f32) = (-0.4, 0.15);

/// Distance from (x, y) to the segment a-b.
fn seg(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
    (x - a.0 - dx * t).hypot(y - a.1 - dy * t)
}

/// How much of a numeral's ink covers (x, y): x across its middle, y from its foot (0) to its
/// top (1), in numeral heights; `px` a pixel's size there.
pub(super) fn numeral(s: &str, x: f32, y: f32, px: f32) -> f32 {
    let width = |c: char| if c == 'I' { 0.3 } else { 0.66 };
    let gap = 0.1;
    let total: f32 = s.chars().map(width).sum::<f32>() + gap * (s.len() as f32 - 1.0);
    let mut ox = -total * 0.5;
    let (thick, thin, serif) = (0.075, 0.03, 0.024);
    let ink = |d: f32, half: f32| (0.5 - (d - half) / px).clamp(0.0, 1.0);
    let mut cov: f32 = 0.0;
    for c in s.chars() {
        let w = width(c);
        let lx = x - ox;
        let mut k: f32 = 0.0;
        let bar = |a: f32, b: f32, yy: f32| ink(seg(lx, y, (a, yy), (b, yy)), serif);
        match c {
            'I' => {
                k = k.max(ink(seg(lx, y, (w * 0.5, 0.0), (w * 0.5, 1.0)), thick));
                k = k.max(bar(0.0, w, 0.0)).max(bar(0.0, w, 1.0));
            }
            'V' => {
                k = k.max(ink(seg(lx, y, (0.1, 1.0), (w * 0.5, 0.02)), thick));
                k = k.max(ink(seg(lx, y, (w * 0.5, 0.02), (w - 0.1, 1.0)), thin));
                k = k.max(bar(-0.02, 0.24, 1.0)).max(bar(w - 0.2, w + 0.02, 1.0));
            }
            _ => {
                k = k.max(ink(seg(lx, y, (0.1, 1.0), (w - 0.1, 0.0)), thick));
                k = k.max(ink(seg(lx, y, (w - 0.1, 1.0), (0.1, 0.0)), thin));
                for yy in [0.0, 1.0] {
                    k = k.max(bar(-0.02, 0.24, yy)).max(bar(w - 0.24, w + 0.02, yy));
                }
            }
        }
        cov = cov.max(k);
        ox += w + gap;
    }
    cov
}

/// The colour, height and roughness of the face at (a, b) of the unit disc.
pub(super) fn face(a: f32, b: f32, px: f32) -> (C3, f32, f32) {
    let r = a.hypot(b);
    let ang = a.atan2(b);
    let brass = hx(0xb8923e);
    if r > BEZEL {
        // the bezel: a dark groove where it meets the face, then a bright rounded band, reeded
        // round its outer edge like a coin's
        let groove = 1.0 - smooth(r, BEZEL, BEZEL + 0.012) * (1.0 - smooth(r, BEZEL + 0.018, BEZEL + 0.03));
        let band = (std::f32::consts::PI * ((r - BEZEL) / (1.0 - BEZEL)).clamp(0.0, 1.0)).sin();
        let reed = if r > 0.94 && r <= 1.0 { 0.88 + 0.12 * (ang * 140.0).cos() } else { 1.0 };
        let k = (0.62 + 0.5 * band) * reed * (1.0 - 0.55 * groove);
        return (mul(brass, k), 0.55 + 0.25 * band * reed - 0.3 * groove, 0.3);
    }
    // the enamel: cream gone a little yellow towards the edge, stained, crazed
    let (u, v) = (0.5 + 0.5 * a, 0.5 - 0.5 * b);
    let n = fbm(u, v, 4, 4, 951);
    let mut c = mix3(hx(0xf0e8d0), hx(0xdccb9c), (0.35 * r * r + 0.6 * (n - 0.55)).clamp(0.0, 1.0));
    if (fbm(u, v, 9, 3, 952) - 0.5).abs() < 0.0035 {
        c = mul(c, 0.9);
    }
    let mut ink: f32 = 0.0;
    // the minute track: two rings, a tick a minute, longer each five
    for rr in [TRACK.0, TRACK.1] {
        ink = ink.max((0.5 - ((r - rr).abs() - 0.003) / px).clamp(0.0, 1.0));
    }
    let step = std::f32::consts::TAU / 60.0;
    let m = (ang / step).round();
    let along = r * crate::math::wrap_angle(ang - m * step).abs();
    let five = (m as i32).rem_euclid(5) == 0;
    let (r0, half) = if five { (TRACK.0 - 0.035, 0.008) } else { (TRACK.0, 0.0035) };
    if r > r0 && r < TRACK.1 {
        ink = ink.max((0.5 - (along - half) / px).clamp(0.0, 1.0));
    }
    // the numeral nearest, its foot to the middle
    let k = (ang / (std::f32::consts::TAU / 12.0)).round();
    let ak = k * std::f32::consts::TAU / 12.0;
    let (er, et) = ((ak.sin(), ak.cos()), (ak.cos(), -ak.sin()));
    let (dx, dy) = (a - er.0 * NUM_R, b - er.1 * NUM_R);
    let (lx, ly) = ((dx * et.0 + dy * et.1) / NUM_H, (dx * er.0 + dy * er.1) / NUM_H + 0.5);
    if lx.abs() < 1.2 && (-0.2..1.2).contains(&ly) {
        ink = ink.max(numeral(NUMERALS[(k as i32).rem_euclid(12) as usize], lx, ly, px / NUM_H));
    }
    // the small seconds: a sunk ring with its ticks
    let (sa, sb) = (a, b - SUB.0);
    let sr = sa.hypot(sb);
    if sr < SUB.1 + 0.01 {
        c = mul(c, 0.97);
        ink = ink.max((0.5 - ((sr - SUB.1).abs() - 0.0025) / px).clamp(0.0, 1.0));
        let st = std::f32::consts::TAU / 12.0;
        let sang = sa.atan2(sb);
        let sm = (sang / st).round();
        if sr > SUB.1 - 0.03 && sr < SUB.1 {
            ink = ink.max((0.5 - (sr * crate::math::wrap_angle(sang - sm * st).abs() - 0.0025) / px).clamp(0.0, 1.0));
        }
    }
    // the maker's name under the XII, small capitals
    let name = "SKELBY";
    let g = 0.011;
    let (nx, ny) = ((a + name.len() as f32 * 3.0 * g) / g, (0.43 - b) / g);
    if nx >= 0.0 && ny >= 0.0 && ny < 7.0 && nx < name.len() as f32 * 6.0 {
        let (ci, col, row) = ((nx / 6.0) as usize, (nx as i32 % 6) as u32, ny as usize);
        if col < 5 && glyph_rows(name.chars().nth(ci).unwrap()).is_some_and(|rows| rows[row] & (0x10 >> col) != 0) {
            ink = ink.max(0.85);
        }
    }
    let c = mix3(c, hx(0x1a1816), ink);
    // (the boss under the hands)
    if r < 0.03 {
        return (mul(brass, 0.9), 0.6, 0.3);
    }
    (c, 0.5 - 0.04 * ink, 0.22)
}

/// The dial texture.
pub(super) fn dial_tile() -> TexOut {
    let mut im = Img::new(SIZE, SIZE);
    im.rg = vec![0; SIZE * SIZE];
    let s = SIZE as f32;
    let px = 2.0 / s;
    for y in 0..SIZE {
        for x in 0..SIZE {
            // (one sample a texel: the ink is anti-aliased by its distance, `px`)
            let (u, v) = ((x as f32 + 0.5) / s, (y as f32 + 0.5) / s);
            let (c, h, rg) = face(2.0 * u - 1.0, 1.0 - 2.0 * v, px);
            let i = y * SIZE + x;
            im.c[i] = c;
            im.hg[i] = h;
            im.rg[i] = (rg * 255.0) as u8;
        }
    }
    out(&im, 2.0, false, 0.3)
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// The dial is where `clocks.rs` turns its hands over it: the numerals round it at their
    /// hours (the wide ones with more ink than the I), the enamel pale between them and in the
    /// middle, the brass bezel round the edge.
    #[test]
    fn the_numerals_stand_at_their_hours_on_a_pale_face() {
        let o = dial_tile();
        let at = |a: f32, b: f32, half: f32| (0.5 + 0.5 * (a - half), 0.5 - 0.5 * (b + half), 0.5 + 0.5 * (a + half), 0.5 - 0.5 * (b - half));
        let lum = |r: Rect| mean(&o, r).iter().sum::<f32>();
        let ink = |k: usize| {
            let t = k as f32 * std::f32::consts::TAU / 12.0;
            lum(at(t.sin() * NUM_R, t.cos() * NUM_R, NUM_H * 0.5))
        };
        let face = lum(at(0.25, 0.25, 0.05));
        assert!(face > 2.2, "the enamel is not pale: {face:.2}");
        for k in 0..12 {
            // between this hour and the next, at the numerals' radius: bare enamel
            let t = (k as f32 + 0.5) * std::f32::consts::TAU / 12.0;
            let gap = lum(at(t.sin() * NUM_R, t.cos() * NUM_R, 0.03));
            assert!(ink(k) < gap - 0.15, "no numeral at hour {k}: {:.2} against {:.2} between", ink(k), gap);
        }
        // IIII (at four) and VIII carry more ink than I
        assert!(ink(4) < ink(1) && ink(8) < ink(1));
        // brass round the edge: warm, and darker than the enamel
        let bezel = mean(&o, at(0.0, 0.93, 0.02));
        assert!(bezel[0] > bezel[2] + 0.2 && bezel.iter().sum::<f32>() < face, "the bezel is {:?}", bezel);
    }
}
