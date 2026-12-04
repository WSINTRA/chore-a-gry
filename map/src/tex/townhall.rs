//! What is lettered and lit on Skelby Town Hall (`T_TOWNHALL`, `town/places/townhall.rs`; the
//! building itself is the baked model `prop_townhall`): the clock's dial, stopped at 1:37 on all
//! four faces and lit from behind after dark; the box office's sign; and the three bills on its
//! boards, late-1990s gig posters for acts that never were (a comedian, Chubby Frown, and two
//! bands, The Verge and Arctic Chunkies): no likeness, no logo, nobody's artwork, only lettering
//! in the sign font and flat shapes.
use super::*;
use crate::signfont::{self, Face};

const W: usize = 1024;
const H: usize = 512;
/// A bill: 256 x 362 px (0.6 m x 0.85 m), side by side from the top left.
const BILL: (f32, f32) = (256.0, 362.0);
/// The sign, under the bills; the dial's middle and radius, top right.
const SIGN: (f32, f32, f32, f32) = (0.0, 384.0, 768.0, 512.0);
const DIAL: (f32, f32, f32) = (896.0, 128.0, 128.0);
/// The time the clock stopped at (hours, minutes).
pub(crate) const STOPPED: (f32, f32) = (1.0, 37.0);

fn uv(x0: f32, y0: f32, x1: f32, y1: f32) -> (f32, f32, f32, f32) {
    let e = 1.0;
    ((x0 + e) / W as f32, (y0 + e) / H as f32, (x1 - e) / W as f32, (y1 - e) / H as f32)
}

/// (u0, v0, u1, v1) of bill `i` (0 Chubby Frown, 1 The Verge, 2 Arctic Chunkies).
pub(crate) fn bill_uv(i: usize) -> (f32, f32, f32, f32) {
    let x = (i % 3) as f32 * BILL.0;
    uv(x, 0.0, x + BILL.0, BILL.1)
}

/// (u0, v0, u1, v1) of the box office's sign.
pub(crate) fn sign_uv() -> (f32, f32, f32, f32) {
    uv(SIGN.0, SIGN.1, SIGN.2, SIGN.3)
}

/// The uv of the dial's point (a, b) of its unit disc (b towards XII).
pub(crate) fn dial_uv(a: f32, b: f32) -> (f32, f32) {
    ((DIAL.0 + a * (DIAL.2 - 1.5)) / W as f32, (DIAL.1 - b * (DIAL.2 - 1.5)) / H as f32)
}

/// A sheet being printed: its corner in the atlas.
struct Bill<'a> {
    im: &'a mut Img,
    ox: f32,
    oy: f32,
    seed: u32,
}

impl Bill<'_> {
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: u32) {
        let (c, seed) = (hx(col), self.seed);
        self.im.fill(self.ox + x, self.oy + y, self.ox + x + w, self.oy + y + h, |px, py| (mul(c, 0.95 + 0.08 * h2(px as i32, py as i32, seed)), 0.5));
    }
    /// A line of capitals `cap` px high centred on `cx`, their feet at `y`, smaller if it would
    /// be wider than `max_w`.
    #[allow(clippy::too_many_arguments)]
    fn line(&mut self, text: &str, cx: f32, y: f32, cap: f32, max_w: f32, col: u32, face: Face) {
        let w = signfont::width(text);
        let cap = cap.min(max_w / w.max(1e-3));
        newbuild::ink(self.im, text, self.ox + cx - w * cap * 0.5, self.oy + y, cap, col, face);
    }
    /// Flat colour wherever `inside` (the sheet's own pixels).
    fn shape(&mut self, col: u32, inside: impl Fn(f32, f32) -> bool) {
        let c = hx(col);
        for y in 0..BILL.1 as i32 {
            for x in 0..BILL.0 as i32 {
                if inside(x as f32 + 0.5, y as f32 + 0.5) {
                    let i = self.im.idx(self.ox as i32 + x, self.oy as i32 + y);
                    self.im.c[i] = c;
                }
            }
        }
    }
    /// A summer on the board: faded a little, the paste's cockles, a grubby foot.
    fn weather(&mut self) {
        let seed = self.seed;
        let (ox, oy) = (self.ox, self.oy);
        self.im.tint(ox, oy, ox + BILL.0, oy + BILL.1, |px, py| {
            let (u, v) = ((px - ox) / BILL.0, (py - oy) / BILL.1);
            0.9 + 0.14 * fbm(u, v, 3, 3, seed + 5) - 0.1 * (v - 0.85).max(0.0) / 0.15
        });
    }
}

fn chubby(b: &mut Bill) {
    use Face::{Sans, Serif};
    let (yellow, black, red) = (0xf4d51c, 0x151414, 0xd0281e);
    b.rect(0.0, 0.0, BILL.0, BILL.1, yellow);
    b.rect(0.0, 0.0, BILL.0, 34.0, black);
    b.line("SKELBY TOWN HALL", 128.0, 24.0, 14.0, 230.0, yellow, Sans);
    b.line("AN EVENING WITH", 128.0, 62.0, 13.0, 220.0, black, Sans);
    b.line("CHUBBY", 128.0, 122.0, 50.0, 232.0, black, Serif);
    b.line("FROWN", 128.0, 182.0, 50.0, 232.0, black, Serif);
    // a frown and nothing else: a red arc, its ends turned down
    b.shape(red, |x, y| {
        let (dx, dy) = (x - 128.0, y - 262.0);
        (dx.hypot(dy) - 44.0).abs() < 5.0 && dy < -18.0
    });
    b.rect(18.0, 268.0, 220.0, 3.0, black);
    b.line("LIVE!", 62.0, 306.0, 24.0, 84.0, red, Sans);
    b.line("FRI 14 AUG", 172.0, 294.0, 15.0, 130.0, black, Sans);
    b.line("8 PM", 172.0, 314.0, 13.0, 130.0, black, Sans);
    b.rect(0.0, 324.0, BILL.0, 38.0, black);
    b.line("TICKETS \u{a3}7.50", 128.0, 351.0, 16.0, 230.0, yellow, Sans);
}

fn verge(b: &mut Bill) {
    use Face::Sans;
    let (navy, blue, white, orange) = (0x131f4a, 0x24408c, 0xf2f0e8, 0xf08a1c);
    b.rect(0.0, 0.0, BILL.0, BILL.1, navy);
    // rays fanning up from behind the edge of a cliff
    b.shape(blue, |x, y| y < 250.0 && ((x - 128.0).atan2(250.0 - y) * 7.0).sin() > 0.0);
    b.shape(0x0b0f24, |x, y| y > 250.0 || (x < 150.0 && y > 250.0 - 40.0 * ((150.0 - x) / 150.0).clamp(0.0, 1.0).powf(0.4)));
    b.line("THE", 128.0, 70.0, 26.0, 200.0, orange, Sans);
    b.line("VERGE", 128.0, 138.0, 60.0, 236.0, white, Sans);
    b.rect(30.0, 150.0, 196.0, 4.0, orange);
    b.line("LIVE", 128.0, 186.0, 22.0, 200.0, white, Sans);
    b.line("SAT 22 AUG", 128.0, 284.0, 18.0, 230.0, white, Sans);
    b.line("DOORS 7.30", 128.0, 306.0, 13.0, 230.0, orange, Sans);
    b.line("\u{a3}6 ADV  \u{a3}7 DOOR", 128.0, 328.0, 13.0, 230.0, white, Sans);
    b.line("SKELBY TOWN HALL", 128.0, 352.0, 13.0, 236.0, orange, Sans);
}

fn chunkies(b: &mut Bill) {
    use Face::Sans;
    let (ice, navy, red, white) = (0xcde6ee, 0x16305a, 0xc8231c, 0xf6f8f8);
    b.rect(0.0, 0.0, BILL.0, BILL.1, ice);
    b.rect(0.0, 0.0, BILL.0, 30.0, navy);
    b.line("SKELBY TOWN HALL", 128.0, 21.0, 13.0, 230.0, white, Sans);
    b.line("ARCTIC", 128.0, 88.0, 44.0, 230.0, red, Sans);
    b.line("CHUNKIES", 128.0, 140.0, 44.0, 236.0, navy, Sans);
    // bergs on a dark sea: blocks of ice, chunky
    b.rect(0.0, 262.0, BILL.0, 100.0, navy);
    for (cx, w, h) in [(52.0f32, 44.0f32, 62.0f32), (128.0, 62.0, 92.0), (206.0, 40.0, 50.0)] {
        b.shape(white, |x, y| {
            let t = (262.0 - y) / h;
            (0.0..1.0).contains(&t) && (x - cx).abs() < w * (1.0 - 0.75 * t)
        });
        b.shape(0x9fc4d4, |x, y| {
            let t = (262.0 - y) / h;
            (0.0..1.0).contains(&t) && x > cx + w * 0.15 * (1.0 - t) && (x - cx) < w * (1.0 - 0.75 * t)
        });
    }
    b.line("LIVE", 128.0, 294.0, 20.0, 200.0, white, Sans);
    b.line("SAT 29 AUG", 128.0, 320.0, 17.0, 230.0, white, Sans);
    b.line("ALL TICKETS \u{a3}5", 128.0, 348.0, 15.0, 230.0, 0xf4d51c, Sans);
}

/// Distance from (x, y) to the segment a-b.
fn seg(x: f32, y: f32, a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
    (x - a.0 - dx * t).hypot(y - a.1 - dy * t)
}

/// The dial at (a, b) of its unit disc: opal glass gone grey at the rim, a black chapter ring,
/// Roman numerals, both hands where they stopped. Returns the colour and how much of the light
/// behind comes through.
fn dial(a: f32, b: f32, px: f32) -> (C3, f32) {
    let r = a.hypot(b);
    let ang = a.atan2(b);
    let n = fbm(0.5 + 0.5 * a, 0.5 - 0.5 * b, 4, 3, 4471);
    let c = mix3(hx(0xe9e4d2), hx(0x9a968a), (0.5 * r * r + 0.7 * (n - 0.5)).clamp(0.0, 1.0));
    let cover = |d: f32, half: f32| (0.5 - (d - half) / px).clamp(0.0, 1.0);
    let mut ink = cover((r - 0.94).abs(), 0.04).max(cover((r - 0.54).abs(), 0.012));
    let k = (ang / (TAU / 12.0)).round();
    let ak = k * TAU / 12.0;
    let (er, et) = ((ak.sin(), ak.cos()), (ak.cos(), -ak.sin()));
    let (nr, nh) = (0.72, 0.24);
    let (dx, dy) = (a - er.0 * nr, b - er.1 * nr);
    let (lx, ly) = ((dx * et.0 + dy * et.1) / nh, (dx * er.0 + dy * er.1) / nh + 0.5);
    const NUMERALS: [&str; 12] = ["XII", "I", "II", "III", "IIII", "V", "VI", "VII", "VIII", "IX", "X", "XI"];
    if lx.abs() < 1.3 && (-0.2..1.2).contains(&ly) {
        ink = ink.max(dial::numeral(NUMERALS[(k as i32).rem_euclid(12) as usize], lx, ly, px / nh));
    }
    let hour = (STOPPED.0 + STOPPED.1 / 60.0) / 12.0 * TAU;
    let minute = STOPPED.1 / 60.0 * TAU;
    for (t, len, half) in [(hour, 0.5, 0.05), (minute, 0.8, 0.034)] {
        let (sx, sy) = (t.sin(), t.cos());
        ink = ink.max(cover(seg(a, b, (-0.16 * sx, -0.16 * sy), (len * sx, len * sy)), half));
    }
    ink = ink.max(cover(r, 0.075));
    (mix3(c, hx(0x121212), ink), 1.0 - ink)
}

/// The town hall's atlas.
pub(super) fn atlas() -> TexOut {
    let mut im = Img::new(W, H).with_em();
    im.fill(0.0, 0.0, W as f32, H as f32, |_, _| (hx(0x1f3a2c), 0.5));
    for (i, print) in [chubby as fn(&mut Bill), verge, chunkies].into_iter().enumerate() {
        let mut b = Bill { im: &mut im, ox: i as f32 * BILL.0, oy: 0.0, seed: 4400 + i as u32 * 7 };
        print(&mut b);
        b.weather();
    }
    // the sign: cream letters on the box office's maroon, a cream line round it, lit a little
    let (maroon, cream) = (0x5a1a1e, 0xefe6c8);
    im.fill(SIGN.0, SIGN.1, SIGN.2, SIGN.3, |_, _| (hx(cream), 0.5));
    im.fill(SIGN.0 + 6.0, SIGN.1 + 6.0, SIGN.2 - 6.0, SIGN.3 - 6.0, |x, y| (mul(hx(maroon), 0.95 + 0.08 * h2(x as i32, y as i32, 4490)), 0.5));
    let cap = 68.0;
    let w = signfont::width("BOX OFFICE") * cap;
    newbuild::ink(&mut im, "BOX OFFICE", (SIGN.0 + SIGN.2 - w) * 0.5, SIGN.3 - 30.0, cap, cream, Face::Serif);
    im.glow(SIGN.0, SIGN.1, SIGN.2, SIGN.3, 0.12);
    // the dial
    let px = 2.0 / DIAL.2;
    for y in 0..256 {
        for x in 0..256 {
            let (a, b) = ((x as f32 + 0.5 - 128.0) / DIAL.2, (128.0 - y as f32 - 0.5) / DIAL.2);
            let i = im.idx(DIAL.0 as i32 - 128 + x, DIAL.1 as i32 - 128 + y);
            let (c, glow) = if a.hypot(b) <= 1.0 { dial(a, b, px) } else { (hx(0x121212), 0.0) };
            im.c[i] = c;
            im.em[i] = mul(c, 0.5 * glow);
        }
    }
    im.gloss(DIAL.0 - 128.0, DIAL.1 - 128.0, DIAL.0 + 128.0, DIAL.1 + 128.0, 0.25);
    out(&im, 0.0, false, 0.6)
}

/// Metres a repeat of the walling covers (the model's `TILE`: keep the two in step); its courses
/// down a repeat.
const ASHLAR_M: f32 = 6.0;
const COURSES: usize = 16;

/// Where the joints fall along each course of the walling, in metres from the course's start:
/// stones of 0.55 to 1.2 m, the last one taking what is left of the repeat.
fn ashlar_joints() -> Vec<(f32, Vec<f32>)> {
    (0..COURSES)
        .map(|k| {
            let k = k as i32;
            let mut at = vec![0.0f32];
            let mut i = 0;
            while ASHLAR_M - at[at.len() - 1] > 1.75 {
                at.push(at[at.len() - 1] + 0.55 + 0.65 * h2(k, i, 812));
                i += 1;
            }
            at.push(ASHLAR_M);
            (h2(k, 1, 811), at)
        })
        .collect()
}

/// The town hall's walling (`T_TOWNHALL_ASHLAR`, the model's part `ashlar`): sooted sandstone
/// ashlar laid in level courses, a 6 m repeat at about 170 texels to the metre, so that the walls
/// read stone by stone at the porch and the box office (the baked atlas gives them 20 to 35).
/// Sixteen courses of 0.375 m, stones of 0.55 to 1.2 m, fine joints; each stone with a drafted
/// margin round a face tooled in close, nearly upright strokes, its arrises worn round, its own
/// shade of soot; broad crusts of soot, pale rain-washed streaks, and now and then a newer stone.
pub(super) fn ashlar() -> TexOut {
    const N: usize = 1024;
    let px_m = N as f32 / ASHLAR_M;
    let joints = ashlar_joints();
    let mut rough = vec![0u8; N * N];
    let mut im = tile(N, |x, y, u, v| {
        let k = ((v * COURSES as f32) as usize).min(COURSES - 1);
        let fv = v * COURSES as f32 - k as f32;
        let (off, at) = &joints[k];
        let along = (u - off).rem_euclid(1.0) * ASHLAR_M;
        let i = at.iter().rposition(|a| *a <= along).unwrap_or(0).min(at.len() - 2);
        let (ki, ii) = (k as i32, i as i32);
        let course_h = ASHLAR_M / COURSES as f32;
        let dx = (along - at[i]).min(at[i + 1] - along);
        let dy = (fv * course_h).min((1.0 - fv) * course_h);
        let d = dx.min(dy);
        let g = h2(x as i32, y as i32, 815);
        // the stone's own shade, and the newer one now and then
        let tone = h2(ki, ii, 813);
        let newer = h2(ki, ii, 814) > 0.985;
        let mut c = mix3(hx(0x3d352d), hx(0x29231e), tone);
        if newer {
            c = mix3(c, hx(0x6c5e4a), 0.7);
        }
        c = mul(c, 0.9 + 0.12 * g + 0.05 * (0.5 - fv));
        // the face: a drafted margin, smooth, round a face tooled in close strokes, the strokes
        // a little out of upright, one way on one stone and the other on the next
        let lean = (h2(ki, ii, 816) - 0.5) * 0.35;
        let xm = u * ASHLAR_M + v * ASHLAR_M * lean;
        let stroke = ((xm * px_m / 3.4 + 0.8 * h2(ki, ii, 817)) * std::f32::consts::TAU).sin();
        let peck = h2((x / 2.0) as i32, (y / 2.0) as i32, 818);
        let (mut h, mut r) = if d < 0.035 { (0.62, 0.8f32) } else { (0.66 + 0.035 * stroke + 0.03 * (peck - 0.5), 0.88) };
        if d < 0.035 {
            c = mul(c, 1.05);
        }
        // the arrises worn round, the joint between, dark with soot
        h *= crate::math::smooth(d, 0.002, 0.016) * 0.7 + 0.3;
        if d < 0.004 {
            c = mul(hx(0x201c18), 0.85 + 0.3 * g);
            h = 0.12;
            r = 0.93;
        }
        // broad crusts of soot, and the rain's pale streaks running down through them
        let crust = fbm(u, v, 3, 4, 819);
        c = mix3(c, hx(0x1b1815), 0.55 * crate::math::smooth(crust, 0.52, 0.72));
        let streak = vnoise(u * 44.0, v * 3.0, 44, 3, 820) * 0.7 + vnoise(u * 13.0, v * 2.0, 13, 2, 821) * 0.3;
        let washed = crate::math::smooth(streak, 0.6, 0.78) * (1.0 - 0.6 * crate::math::smooth(crust, 0.5, 0.7));
        c = mix3(c, hx(0x5c5042), 0.4 * washed);
        rough[y as usize * N + x as usize] = (r * 255.0) as u8;
        (c, h)
    });
    im.rg = rough;
    out(&im, 3.0, true, 0.88)
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// The walling is dark sooted stone, as dark as the baked stone round it (no clean buff),
    /// its joints darker than its faces, and every course's stones fill the repeat.
    #[test]
    fn the_walling_is_sooted_ashlar() {
        for (_, at) in ashlar_joints() {
            assert!(at.windows(2).all(|w| w[1] - w[0] >= 0.5), "a stone shorter than half a metre: {at:?}");
            assert_eq!(*at.last().unwrap(), ASHLAR_M);
        }
        let o = ashlar();
        let all = mean(&o, (0.0, 0.0, 1.0, 1.0));
        let lum = all.iter().sum::<f32>() / 3.0;
        assert!(lum > 0.1 && lum < 0.26, "the walling's mean is {all:?}");
        assert!(all[0] >= all[2], "the walling is not warm: {all:?}");
    }

    /// The dial is pale with its hands where the clock stopped (dark along each hand, pale
    /// across from it) and it glows; the three bills are three different sheets; the sign is
    /// pale letters on a dark ground.
    #[test]
    fn the_dial_stopped_at_1_37_and_the_bills_are_three() {
        let o = atlas();
        let lum = |r: Rect| mean(&o, r).iter().sum::<f32>();
        let at = |t: f32, r: f32| {
            let (u, v) = dial_uv(r * t.sin(), r * t.cos());
            (u - 0.004, v - 0.008, u + 0.004, v + 0.008)
        };
        let minute = STOPPED.1 / 60.0 * TAU;
        let hour = (STOPPED.0 + STOPPED.1 / 60.0) / 12.0 * TAU;
        assert!(lum(at(minute, 0.4)) < lum(at(minute + PI * 0.5, 0.4)) - 0.8, "no minute hand at 37");
        assert!(lum(at(hour, 0.3)) < lum(at(hour + PI * 0.5, 0.3)) - 0.8, "no hour hand past 1");
        let e = o.emission.as_ref().unwrap();
        let (u, v) = dial_uv(0.0, -0.3);
        let i = ((v * H as f32) as usize * W + (u * W as f32) as usize) * 4;
        assert!(e[i] > 25, "the dial does not glow: {}", e[i]);
        let bills: Vec<[f32; 3]> = (0..3).map(|i| mean(&o, bill_uv(i))).collect();
        for (a, b) in [(0, 1), (1, 2), (0, 2)] {
            let d: f32 = (0..3).map(|k| (bills[a][k] - bills[b][k]).abs()).sum();
            assert!(d > 0.3, "bills {a} and {b} look alike");
        }
        let s = sign_uv();
        assert!(lum(s) < 1.6 && lum(s) > 0.5, "the sign is {:.2}", lum(s));
    }
}
