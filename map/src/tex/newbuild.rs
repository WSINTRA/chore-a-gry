//! The textures of a building site (`town/newbuild.rs`; Duck Pond Meadow, Harker Properties'
//! estate going up on Whinney Ings): the road's binder course, the stripped ground and the heaps
//! of topsoil, the blocks, bricks and roof tiles of the houses, the boards of the site, the mesh
//! of the fence panels and the printed hoarding with the site's signs (`T_HOARDING`, an atlas).
//!
//! The developer is made up, and so is everything printed here: its name, its mark (a roofline
//! across an H) and its colours (petrol blue and tangerine on cream) are no real builder's. The
//! site's safety signs say what such signs say. The lettering is the sign font's (`signfont`).
use super::*;
use crate::signfont::{self, Face};
use std::f32::consts::{PI, TAU};

/// Bright orange-red multi brick with clean pale joints: a late-90s facing brick, just laid.
pub(crate) const BRICK_NEW: BrickPal = BrickPal { a: 0xb4573a, b: 0xc8683f, dark: 0x8a4230, light: 0xd98c58, mortar: 0xb9b2a2 };

pub(super) fn brick_new_tile() -> TexOut {
    brick_tile(&BRICK_NEW, 49)
}

/// The binder (base) course of an estate road before its wearing course: dark, coarse and
/// open-textured, with no patches, cracks or wear in it yet.
pub(super) fn binder_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        // the stone of the mix, a couple of centimetres across, in a black binder
        let stone = h2((x / 2.0) as i32, (y / 2.0) as i32, 811);
        let g = h2(x as i32, y as i32, 812);
        let big = fbm(u, v, 3, 3, 813);
        let mut c = mul(hx(0x2b2c2f), 0.62 + 0.5 * stone * g + 0.22 * big);
        if stone > 0.9 {
            c = mix3(c, hx(0x77766f), 0.45);
        }
        // mud walked and driven onto it
        let mud = fbm(u, v, 5, 3, 814);
        if mud > 0.63 {
            c = mix3(c, hx(0x6a5a46), ((mud - 0.63) * 5.0).min(0.55));
        }
        (c, 0.3 + 0.55 * stone * g)
    });
    out(&im, 5.0, true, 0.95)
}

/// The ground of the site with its topsoil stripped: brown-grey clay, cloddy, with the ruts of
/// the plant across it and water standing in the deepest of them.
pub(super) fn subsoil_tile() -> TexOut {
    const N: usize = 512;
    let mut rough = vec![0u8; N * N];
    let im = tile(N, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 821);
        let clod = fbm(u, v, 14, 3, 822);
        let big = fbm(u, v, 3, 3, 823);
        let grey = fbm(u, v, 5, 2, 824);
        let mut c = mix3(hx(0x6d5b47), hx(0x8b7960), 0.25 + 0.75 * big);
        c = mix3(c, hx(0x7d7a72), ((grey - 0.5) * 3.0).clamp(0.0, 0.6));
        c = mul(c, 0.8 + 0.3 * clod + 0.08 * g);
        let mut h = 0.42 + 0.3 * clod;
        // a pair of wheel ruts wandering across the tile each way (each a whole wave, so that
        // they join across its edges), shallow: a repeat is 10 m, and anything bold in it would
        // show as a lattice across the site from above
        for (k, (along, across)) in [(u, v), (v, u)].into_iter().enumerate() {
            let line = [0.31f32, 0.66][k] + 0.05 * (along * TAU + [0.3f32, 1.9][k]).sin();
            for side in [-0.036f32, 0.036] {
                let d = ((across - line - side + 0.5).rem_euclid(1.0) - 0.5).abs();
                if d < 0.016 {
                    let deep = 1.0 - d / 0.016;
                    // the tyre's tread pressed into it
                    let tread = ((along * 110.0 + (across - line) * 40.0).fract() - 0.5).abs() * 2.0;
                    c = mul(c, 1.0 - 0.16 * deep);
                    h -= 0.16 * deep + 0.04 * tread * deep;
                    // water in the rut where the ground is low
                    let wet = fbm(u, v, 4, 2, 825 + k as u32);
                    if wet > 0.6 && deep > 0.35 {
                        c = mix3(c, hx(0x595249), 0.6);
                        h = 0.2;
                        rough[(y as usize).min(N - 1) * N + (x as usize).min(N - 1)] = 40;
                    }
                }
            }
        }
        // a stone here and there
        if h2((x / 3.0) as i32, (y / 3.0) as i32, 827) > 0.985 {
            c = mul(hx(0x9a958a), 0.8 + 0.3 * g);
            h += 0.2;
        }
        (c, h)
    });
    let mut o = out(&im, 4.0, true, 0.92);
    o.rough_map = Some(rough);
    o
}

/// Topsoil in a heap: dark, crumbly, a few stones and roots in it.
pub(super) fn topsoil_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 831);
        let crumb = fbm(u, v, 20, 3, 832);
        let big = fbm(u, v, 4, 3, 833);
        let mut c = mul(mix3(hx(0x2c231b), hx(0x473a2c), 0.3 + 0.7 * big), 0.75 + 0.4 * crumb + 0.1 * g);
        if h2((x / 3.0) as i32, (y / 3.0) as i32, 834) > 0.988 {
            c = mul(hx(0x857f73), 0.8 + 0.3 * g);
        }
        // turf thrown in with it
        if fbm(u + 0.4, v, 9, 2, 835) > 0.72 {
            c = mix3(c, hx(0x4f5a2e), 0.5);
        }
        (c, 0.3 + 0.6 * crumb)
    });
    out(&im, 5.0, true, 0.97)
}

/// Aircrete blocks (440 by 215 mm with the joint), laid in stretcher bond: pale grey, pitted,
/// their joints thin and a little darker. One repeat is four blocks by eight courses.
pub(super) fn aircrete_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let row = (v * 8.0).floor();
        let fy = (v * 8.0).fract();
        let bx = u * 4.0 + if (row as i32) & 1 == 1 { 0.5 } else { 0.0 };
        let (ci, fx) = ((bx.floor() as i32).rem_euclid(4), bx.fract());
        let g = h2(x as i32, y as i32, 841);
        if fx < 0.025 || fy < 0.05 {
            return (mul(hx(0x8f8d86), 0.85 + 0.2 * g), 0.36);
        }
        let r = h2(ci, row as i32, 842);
        let pit = h2((x / 2.0) as i32, (y / 2.0) as i32, 843);
        let mut c = mul(mix3(hx(0xbfbdb5), hx(0xd2d0c8), r), 0.9 + 0.1 * g);
        if pit > 0.93 {
            c = mul(c, 0.86);
        }
        // a smear of mortar under some joints
        if fy < 0.12 && h2(ci, row as i32, 844) > 0.6 {
            c = mix3(c, hx(0x9a9890), 0.4);
        }
        (c, 0.5 + 0.04 * g - if pit > 0.93 { 0.08 } else { 0.0 })
    });
    out(&im, 3.5, true, 0.95)
}

/// Brown concrete interlocking roof tiles: eight to the repeat across, seven courses, each with
/// its roll down one side and the lap of the course above shading its head.
pub(super) fn interlock_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let row = (v * 7.0).floor();
        let fy = (v * 7.0).fract();
        let bx = u * 8.0 + if (row as i32) & 1 == 1 { 0.5 } else { 0.0 };
        let (ci, fx) = ((bx.floor() as i32).rem_euclid(8), bx.fract());
        let r = h2(ci, row as i32, 851);
        let g = h2(x as i32, y as i32, 852);
        // the roll: a rounded rib over the first third of the tile, flat pan beyond
        let roll = if fx < 0.36 { (fx / 0.36 * PI).sin() } else { 0.0 };
        let mut c = mul(mix3(hx(0x654433), hx(0x7b5743), r), 0.74 + 0.22 * roll + 0.12 * g);
        let lap = fy < 0.09;
        let side = fx > 0.97;
        if lap || side {
            c = mul(c, 0.58);
        }
        (c, 0.34 + 0.34 * roll + 0.14 * fy - if lap { 0.1 } else { 0.0 })
    });
    out(&im, 4.5, true, 0.9)
}

/// Oriented strand board, in sheets 2.44 by 1.22 m (one to the repeat): flakes of wood lying
/// every way, pressed flat.
pub(super) fn osb_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        // which way the flakes lie hereabouts, and the flake itself, long that way
        let way = h2((x / 9.0) as i32, (y / 9.0) as i32, 861) > 0.5;
        let (fx, fy) = if way { (x / 13.0, y / 3.0) } else { (x / 3.0, y / 13.0) };
        let r = h2(fx as i32, fy as i32, 862);
        let g = h2(x as i32, y as i32, 863);
        let mut c = mul(mix3(hx(0xa98344), hx(0xdcbd78), r), 0.86 + 0.16 * g);
        if r > 0.9 {
            c = mix3(c, hx(0x7a5a2c), 0.5);
        }
        let joint = u < 0.006 || v < 0.012;
        (mul(c, if joint { 0.45 } else { 1.0 }), if joint { 0.3 } else { 0.48 + 0.06 * r })
    });
    out(&im, 2.0, true, 0.85)
}

/// Scaffold boards, four to the repeat across (225 mm each) and 3.9 m long: grey-yellow
/// softwood, banded with galvanised strip at their ends, splashed with mortar.
pub(super) fn board_tile() -> TexOut {
    let im = tile(256, |x, y, u, v| {
        let b = (v * 4.0).floor();
        let fv = (v * 4.0).fract();
        let r = h2(b as i32, 1, 871);
        let grain = fbm(u * 0.6 + r, v * 10.0, 12, 3, 872 + b as u32);
        let g = h2(x as i32, y as i32, 873);
        let mut c = mul(mix3(hx(0x9c8a66), hx(0xbfa878), 0.5 * r + 0.5 * grain), 0.8 + 0.25 * grain + 0.06 * g);
        let mut h = 0.5 + 0.1 * grain;
        // the end bands
        if u < 0.02 || u > 0.98 {
            c = mul(hx(0xa4a8aa), 0.85 + 0.2 * g);
            h = 0.58;
        }
        // mortar splashes and muddy boot marks
        let splash = fbm(u, v, 9, 3, 874);
        if splash > 0.68 {
            c = mix3(c, hx(0xb5b2a8), ((splash - 0.68) * 6.0).min(0.7));
        } else if splash < 0.3 {
            c = mix3(c, hx(0x5c4c3a), ((0.3 - splash) * 4.0).min(0.5));
        }
        let gap = fv < 0.04;
        (mul(c, if gap { 0.3 } else { 1.0 }), if gap { 0.2 } else { h })
    });
    out(&im, 3.0, true, 0.9)
}

/// One panel of site fencing, 3.5 by 2.0 m: a galvanised tube frame round a welded mesh of
/// upright wires 10 cm apart and cross wires 25 cm apart, cut out between them (alpha).
pub(super) fn heras_tile() -> TexOut {
    const W: usize = 512;
    const H: usize = 256;
    let mut im = Img::new(W, H);
    for y in 0..H {
        for x in 0..W {
            let (u, v) = (x as f32 / W as f32, y as f32 / H as f32);
            // the frame: the tube all round it, and a rail across a little under the top
            let frame = u < 0.012 || u > 0.988 || v < 0.03 || v > 0.97 || (v - 0.2).abs() < 0.012;
            let up = (u * 35.0).fract() < 0.14;
            let across = (v * 8.0).fract() < 0.09;
            let i = y * W + x;
            let g = h2(x as i32, y as i32, 881);
            let dull = nz(x as f32, y as f32, 30.0, 882);
            im.c[i] = mul(hx(if frame { 0xa6aaad } else { 0x9a9ea2 }), 0.8 + 0.2 * dull + 0.08 * g);
            im.a[i] = if frame || up || across { 1.0 } else { 0.0 };
            im.hg[i] = if frame { 0.7 } else { 0.5 };
        }
    }
    let mut o = out(&im, 2.0, false, 0.45);
    o.alpha = true;
    o
}

// ---------------------------------------------------------------------------------------------
// The hoarding and the signs
// ---------------------------------------------------------------------------------------------

const AW: usize = 2048;
const AH: usize = 1024;

/// The developer's colours.
const PETROL: u32 = 0x12525e;
const TANGERINE: u32 = 0xee8a2a;
const CREAM: u32 = 0xf1ead6;

/// The printed panels of the hoarding, each a 2.44 m square sheet (`panel_uv`).
pub(crate) const PANEL_NAME: usize = 0;
pub(crate) const PANEL_ESTATE: usize = 1;
pub(crate) const PANEL_HOMES: usize = 2;
pub(crate) const PANEL_SHOW: usize = 3;
/// The small pictures (`sign_uv`): more hoarding panels at half the size, the boards and plaques
/// of the sales front, the council's old sign, the site's safety signs and the two flags.
pub(crate) const SIGN_PLAIN: usize = 0;
pub(crate) const SIGN_PART_EX: usize = 1;
pub(crate) const SIGN_PHASE2: usize = 2;
pub(crate) const SIGN_SELLING: usize = 3;
pub(crate) const SIGN_SOLD: usize = 4;
pub(crate) const SIGN_SHOW_HOME: usize = 5;
pub(crate) const SIGN_COUNCIL: usize = 6;
pub(crate) const SIGN_HOURS: usize = 7;
pub(crate) const SIGN_VISITORS: usize = 8;
pub(crate) const SIGN_HARD_HATS: usize = 9;
pub(crate) const SIGN_MUD: usize = 10;
pub(crate) const SIGN_TRAFFIC: usize = 11;
pub(crate) const SIGN_DOGS: usize = 12;
pub(crate) const SIGN_NO_VALUE: usize = 13;
pub(crate) const SIGN_FLAG: usize = 14;
pub(crate) const SIGN_FLAG_SHOW: usize = 15;
/// How many of each there are.
pub(crate) const PANELS: usize = 4;
pub(crate) const SIGNS: usize = 16;

/// (u0, v0, u1, v1) of printed panel `i` (the top half of the atlas, 512 px square each).
pub(crate) fn panel_uv(i: usize) -> (f32, f32, f32, f32) {
    let x = (i % PANELS) as f32 * 512.0;
    let e = 1.0;
    ((x + e) / AW as f32, e / AH as f32, (x + 512.0 - e) / AW as f32, (512.0 - e) / AH as f32)
}

/// (u0, v0, u1, v1) of small picture `i` (the bottom half, two rows of eight, 256 px square).
pub(crate) fn sign_uv(i: usize) -> (f32, f32, f32, f32) {
    let i = i % SIGNS;
    let (x, y) = ((i % 8) as f32 * 256.0, 512.0 + (i / 8) as f32 * 256.0);
    let e = 1.0;
    ((x + e) / AW as f32, (y + e) / AH as f32, (x + 256.0 - e) / AW as f32, (y + 256.0 - e) / AH as f32)
}

/// Lettering in the sign font, its ink laid over what is there: capitals `cap` pixels high, the
/// left end of the baseline at (`x`, `y`).
fn ink(im: &mut Img, text: &str, x: f32, y: f32, cap: f32, col: u32, face: Face) {
    let quads: Vec<[(f32, f32); 4]> = signfont::outline(text, face).into_iter().map(|q| q.map(|(u, v)| (x + u * cap, y - v * cap))).collect();
    if quads.is_empty() {
        return;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in quads.iter().flatten() {
        (x0, y0, x1, y1) = (x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1));
    }
    let (bx, by) = (x0.floor() as i32, y0.floor() as i32);
    let (bw, bh) = ((x1.ceil() as i32 - bx + 1).max(1) as usize, (y1.ceil() as i32 - by + 1).max(1) as usize);
    // which of each pixel's four samples the ink covers (the strokes overlap at their joints)
    let mut mask = vec![0u8; bw * bh];
    const SAMPLES: [(f32, f32); 4] = [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)];
    for q in &quads {
        let (mut qx0, mut qy0, mut qx1, mut qy1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for p in q {
            (qx0, qy0, qx1, qy1) = (qx0.min(p.0), qy0.min(p.1), qx1.max(p.0), qy1.max(p.1));
        }
        for py in qy0.floor() as i32..=qy1.ceil() as i32 {
            for px in qx0.floor() as i32..=qx1.ceil() as i32 {
                let (mx, my) = (px - bx, py - by);
                if mx < 0 || my < 0 || mx as usize >= bw || my as usize >= bh {
                    continue;
                }
                for (k, s) in SAMPLES.iter().enumerate() {
                    let (sx, sy) = (px as f32 + s.0, py as f32 + s.1);
                    // inside the quad: on the same side of every edge that has a length
                    let (mut pos, mut neg) = (false, false);
                    for e in 0..4 {
                        let (a, b) = (q[e], q[(e + 1) % 4]);
                        let cr = (b.0 - a.0) * (sy - a.1) - (b.1 - a.1) * (sx - a.0);
                        pos |= cr > 0.0;
                        neg |= cr < 0.0;
                    }
                    if !(pos && neg) {
                        mask[my as usize * bw + mx as usize] |= 1 << k;
                    }
                }
            }
        }
    }
    let c = hx(col);
    for my in 0..bh {
        for mx in 0..bw {
            let m = mask[my * bw + mx];
            if m == 0 {
                continue;
            }
            let (px, py) = (bx + mx as i32, by + my as i32);
            if px < 0 || py < 0 || px as usize >= im.w || py as usize >= im.h {
                continue;
            }
            let i = py as usize * im.w + px as usize;
            im.c[i] = mix3(im.c[i], c, m.count_ones() as f32 / 4.0);
        }
    }
}

/// One picture of the atlas being painted: its corner and its side in pixels. What is drawn in
/// it is placed in fractions of its side.
struct Pic<'a> {
    im: &'a mut Img,
    ox: f32,
    oy: f32,
    s: f32,
    seed: u32,
}

impl Pic<'_> {
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, col: u32) {
        let (c, seed, s) = (hx(col), self.seed, self.s);
        self.im.fill(self.ox + x * s, self.oy + y * s, self.ox + (x + w) * s, self.oy + (y + h) * s, |px, py| (mul(c, 0.95 + 0.08 * h2(px as i32, py as i32, seed)), 0.5));
    }

    /// A line of lettering centred on `cx`, its capitals `cap` high and their feet at `y`, drawn
    /// smaller if it would be wider than `max_w`.
    fn line(&mut self, text: &str, cx: f32, y: f32, cap: f32, max_w: f32, col: u32, face: Face) {
        let w = signfont::width(text);
        let cap = cap.min(max_w / w.max(1e-3));
        ink(self.im, text, self.ox + (cx - w * cap * 0.5) * self.s, self.oy + y * self.s, cap * self.s, col, face);
    }

    /// The developer's mark: a square of its blue with an H in cream whose bar is a roofline.
    fn mark(&mut self, cx: f32, cy: f32, side: f32) {
        let h = side * 0.5;
        self.rect(cx - h, cy - h, side, side, PETROL);
        let t = side * 0.11;
        for x in [cx - side * 0.27, cx + side * 0.27 - t] {
            self.rect(x, cy - side * 0.3, t, side * 0.6, CREAM);
        }
        // the roofline between the uprights, as a run of short steps either side of its ridge
        let steps = 14;
        for k in 0..steps {
            let f = (k as f32 + 0.5) / steps as f32;
            let x = cx - side * 0.27 + f * side * 0.54;
            let up = (1.0 - (f * 2.0 - 1.0).abs()) * side * 0.2;
            self.rect(x - side * 0.54 / steps as f32 * 0.5, cy + side * 0.08 - up - t * 0.5, side * 0.54 / steps as f32, t, TANGERINE);
        }
    }

    /// A sheet of the hoarding in the developer's colours: cream, a blue band across the head
    /// with an orange line under it, a blue skirting.
    fn sheet(&mut self) {
        self.rect(0.0, 0.0, 1.0, 1.0, CREAM);
        self.rect(0.0, 0.0, 1.0, 0.15, PETROL);
        self.rect(0.0, 0.15, 1.0, 0.022, TANGERINE);
        self.rect(0.0, 0.9, 1.0, 0.1, PETROL);
    }

    /// A season or two of weather over the whole picture.
    fn weather(&mut self, amount: f32) {
        let mut p = P { im: &mut *self.im, ox: self.ox, oy: self.oy, sx: self.s, sy: self.s, wm: 1.0, hm: 1.0, seed: self.seed };
        p.weather(amount);
    }

    /// Rust breaking through old enamel: from the edges and the fixing holes inwards.
    fn rust(&mut self, amount: f32) {
        let (ox, oy, s, seed) = (self.ox, self.oy, self.s, self.seed);
        for y in 0..s as usize {
            for x in 0..s as usize {
                let (u, v) = (x as f32 / s, y as f32 / s);
                let edge = u.min(v).min(1.0 - u).min(1.0 - v);
                let n = nz(x as f32, y as f32, 22.0, seed + 5);
                let k = ((n - 0.5) * 3.0 + (0.12 - edge) * 6.0 * amount).clamp(0.0, 1.0) * amount;
                let i = (oy as usize + y) * self.im.w + ox as usize + x;
                self.im.c[i] = mix3(self.im.c[i], mul(hx(0x7a4424), 0.7 + 0.5 * n), k.min(0.9));
            }
        }
    }
}

/// The hoarding's printed panels, the sales front's boards, the council's old sign, the site's
/// safety signs and the flags (`panel_uv`, `sign_uv`).
pub(super) fn hoarding_atlas() -> TexOut {
    use Face::Sans;
    let mut im = Img::new(AW, AH);
    let (white, black, red, blue, yellow) = (0xf4f2ea, 0x18181a, 0xc2241c, 0x1d4f9a, 0xf2c81e);
    for i in 0..PANELS {
        let mut p = Pic { im: &mut im, ox: i as f32 * 512.0, oy: 0.0, s: 512.0, seed: 8900 + i as u32 * 7 };
        p.sheet();
        p.line("HARKER PROPERTIES", 0.5, 0.105, 0.05, 0.9, CREAM, Sans);
        match i {
            PANEL_NAME => {
                p.mark(0.5, 0.36, 0.26);
                p.line("HARKER", 0.5, 0.68, 0.13, 0.84, PETROL, Sans);
                p.line("PROPERTIES", 0.5, 0.82, 0.082, 0.84, PETROL, Sans);
            }
            PANEL_ESTATE => {
                p.line("Duck Pond", 0.5, 0.42, 0.13, 0.84, PETROL, Sans);
                p.line("Meadow", 0.5, 0.63, 0.13, 0.84, PETROL, Sans);
                p.rect(0.2, 0.7, 0.6, 0.012, TANGERINE);
                p.line("WHINNEY INGS, SKELBY", 0.5, 0.82, 0.05, 0.86, PETROL, Sans);
            }
            PANEL_HOMES => {
                p.line("2, 3 & 4", 0.5, 0.42, 0.16, 0.86, PETROL, Sans);
                p.line("BEDROOM HOMES", 0.5, 0.58, 0.085, 0.86, PETROL, Sans);
                p.line("from \u{a3}39,950", 0.5, 0.8, 0.1, 0.86, TANGERINE, Sans);
            }
            _ => {
                p.line("SHOW HOME", 0.5, 0.4, 0.12, 0.86, PETROL, Sans);
                p.line("OPEN", 0.5, 0.6, 0.15, 0.86, TANGERINE, Sans);
                p.line("Thursday to Monday", 0.5, 0.74, 0.055, 0.86, PETROL, Sans);
                p.line("10 to 5", 0.5, 0.84, 0.055, 0.86, PETROL, Sans);
            }
        }
        p.weather(0.25);
    }
    for i in 0..SIGNS {
        let mut p = Pic { im: &mut im, ox: (i % 8) as f32 * 256.0, oy: 512.0 + (i / 8) as f32 * 256.0, s: 256.0, seed: 9000 + i as u32 * 7 };
        let lines = |p: &mut Pic, ls: &[(&str, f32, f32)], col: u32| {
            for (t, y, cap) in ls {
                p.line(t, 0.5, *y, *cap, 0.8, col, Sans);
            }
        };
        match i {
            SIGN_PLAIN => {
                p.sheet();
                p.mark(0.5, 0.52, 0.3);
                p.weather(0.3);
            }
            SIGN_PART_EX => {
                p.sheet();
                lines(&mut p, &[("PART", 0.4, 0.13), ("EXCHANGE", 0.6, 0.13), ("AVAILABLE", 0.8, 0.11)], PETROL);
                p.weather(0.3);
            }
            SIGN_PHASE2 => {
                p.sheet();
                lines(&mut p, &[("PHASE 2", 0.5, 0.18)], PETROL);
                lines(&mut p, &[("COMING SOON", 0.74, 0.1)], TANGERINE);
                p.weather(0.3);
            }
            SIGN_SELLING => {
                p.sheet();
                lines(&mut p, &[("NOW", 0.48, 0.2)], TANGERINE);
                lines(&mut p, &[("SELLING", 0.76, 0.16)], PETROL);
                p.weather(0.3);
            }
            SIGN_SOLD => {
                p.rect(0.0, 0.0, 1.0, 1.0, white);
                p.rect(0.0, 0.0, 1.0, 0.24, PETROL);
                lines(&mut p, &[("HARKER PROPERTIES", 0.16, 0.08)], CREAM);
                lines(&mut p, &[("SOLD", 0.72, 0.36)], red);
                p.weather(0.2);
            }
            SIGN_SHOW_HOME => {
                p.rect(0.0, 0.0, 1.0, 1.0, PETROL);
                p.rect(0.04, 0.04, 0.92, 0.92, CREAM);
                p.rect(0.06, 0.06, 0.88, 0.88, PETROL);
                lines(&mut p, &[("SHOW", 0.46, 0.22), ("HOME", 0.78, 0.22)], CREAM);
            }
            SIGN_COUNCIL => {
                // the council's, older than everything else here: black on white enamel, rusting
                p.rect(0.0, 0.0, 1.0, 1.0, 0xe4e0d2);
                for (x, y, w, h) in [(0.03, 0.03, 0.94, 0.02), (0.03, 0.95, 0.94, 0.02), (0.03, 0.03, 0.02, 0.94), (0.95, 0.03, 0.02, 0.94)] {
                    p.rect(x, y, w, h, black);
                }
                lines(&mut p, &[("NO CAMPING", 0.32, 0.13), ("NO HORSES", 0.58, 0.13), ("BY ORDER", 0.84, 0.1)], black);
                p.weather(0.9);
                p.rust(1.0);
            }
            SIGN_HOURS => {
                p.rect(0.0, 0.0, 1.0, 1.0, CREAM);
                p.rect(0.0, 0.0, 1.0, 0.3, PETROL);
                lines(&mut p, &[("SALES OFFICE", 0.2, 0.1)], CREAM);
                lines(&mut p, &[("OPEN", 0.5, 0.14)], TANGERINE);
                lines(&mut p, &[("THURSDAY TO MONDAY", 0.7, 0.07), ("10 TO 5", 0.9, 0.11)], PETROL);
            }
            SIGN_VISITORS => {
                p.rect(0.0, 0.0, 1.0, 1.0, blue);
                lines(&mut p, &[("ALL VISITORS", 0.24, 0.11), ("MUST REPORT", 0.46, 0.11), ("TO", 0.64, 0.1), ("SITE OFFICE", 0.86, 0.11)], white);
                p.weather(0.4);
            }
            SIGN_HARD_HATS => {
                p.rect(0.0, 0.0, 1.0, 1.0, white);
                // the blue disc with a hat in it
                let (cx, cy) = (p.ox + 128.0, p.oy + 88.0);
                p.im.disc(cx, cy, 70.0, hx(blue), 0.5, 0.0);
                p.im.disc(cx, cy + 6.0, 36.0, hx(white), 0.5, 0.0);
                p.rect(0.3, 0.37, 0.4, 0.13, blue);
                p.rect(0.28, 0.345, 0.5, 0.035, white);
                p.rect(0.0, 0.64, 1.0, 0.36, blue);
                lines(&mut p, &[("HARD HATS", 0.79, 0.1), ("MUST BE WORN", 0.94, 0.085)], white);
                p.weather(0.4);
            }
            SIGN_MUD => {
                p.rect(0.0, 0.0, 1.0, 1.0, yellow);
                p.rect(0.03, 0.03, 0.94, 0.94, black);
                p.rect(0.05, 0.05, 0.9, 0.9, yellow);
                lines(&mut p, &[("CAUTION", 0.36, 0.17), ("MUD", 0.62, 0.17), ("ON ROAD", 0.86, 0.14)], black);
                p.weather(0.5);
            }
            SIGN_TRAFFIC => {
                p.rect(0.0, 0.0, 1.0, 1.0, white);
                let (cx, cy) = (p.ox + 128.0, p.oy + 176.0);
                p.im.disc(cx, cy, 64.0, hx(red), 0.5, 0.0);
                p.im.disc(cx, cy, 50.0, hx(white), 0.5, 0.0);
                lines(&mut p, &[("SITE TRAFFIC", 0.19, 0.1), ("ONLY", 0.36, 0.1)], black);
                lines(&mut p, &[("5", 0.77, 0.18)], black);
                lines(&mut p, &[("MPH", 0.87, 0.05)], black);
                p.weather(0.4);
            }
            SIGN_DOGS => {
                p.rect(0.0, 0.0, 1.0, 1.0, yellow);
                p.rect(0.0, 0.0, 1.0, 0.3, black);
                lines(&mut p, &[("WARNING", 0.22, 0.14)], yellow);
                lines(&mut p, &[("GUARD DOGS", 0.58, 0.13), ("PATROLLING", 0.84, 0.13)], black);
                p.weather(0.5);
            }
            SIGN_NO_VALUE => {
                p.rect(0.0, 0.0, 1.0, 1.0, white);
                p.rect(0.0, 0.0, 1.0, 0.2, red);
                lines(&mut p, &[("NOTICE", 0.155, 0.11)], white);
                lines(&mut p, &[("NO MATERIALS", 0.36, 0.09), ("OF VALUE", 0.5, 0.09), ("ARE LEFT ON", 0.64, 0.09), ("THIS SITE", 0.78, 0.09), ("OVERNIGHT", 0.92, 0.09)], black);
                p.weather(0.4);
            }
            SIGN_FLAG => {
                p.rect(0.0, 0.0, 1.0, 1.0, PETROL);
                p.rect(0.0, 0.88, 1.0, 0.12, TANGERINE);
                p.mark(0.5, 0.3, 0.34);
                lines(&mut p, &[("HARKER", 0.68, 0.14), ("PROPERTIES", 0.82, 0.085)], CREAM);
            }
            _ => {
                p.rect(0.0, 0.0, 1.0, 1.0, TANGERINE);
                p.rect(0.0, 0.88, 1.0, 0.12, PETROL);
                lines(&mut p, &[("SHOW", 0.3, 0.2), ("HOME", 0.56, 0.2), ("OPEN", 0.8, 0.16)], white);
            }
        }
    }
    out(&im, 0.0, false, 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The atlas is whole and opaque, every panel and sign is cut from inside it and has ink on
    /// it (more than one colour), and the fence panel is cut through between its wires.
    #[test]
    fn the_hoarding_and_the_fence_panel_are_drawn() {
        let o = hoarding_atlas();
        assert_eq!((o.w as usize, o.h as usize, o.alpha), (AW, AH, false));
        let distinct = |uv: (f32, f32, f32, f32)| {
            assert!(uv.0 >= 0.0 && uv.1 >= 0.0 && uv.2 <= 1.0 && uv.3 <= 1.0 && uv.0 < uv.2 && uv.1 < uv.3);
            let (x0, y0, x1, y1) = ((uv.0 * AW as f32) as usize, (uv.1 * AH as f32) as usize, (uv.2 * AW as f32) as usize, (uv.3 * AH as f32) as usize);
            let mut seen = std::collections::BTreeSet::new();
            for y in (y0..y1).step_by(3) {
                for x in (x0..x1).step_by(3) {
                    let i = (y * AW + x) * 4;
                    seen.insert((o.rgba[i] >> 5, o.rgba[i + 1] >> 5, o.rgba[i + 2] >> 5));
                }
            }
            seen.len()
        };
        for i in 0..PANELS {
            assert!(distinct(panel_uv(i)) >= 3, "panel {i} is blank");
        }
        for i in 0..SIGNS {
            assert!(distinct(sign_uv(i)) >= 2, "sign {i} is blank");
        }
        let h = heras_tile();
        assert!(h.alpha && cuts(&h));
        let open = h.rgba.chunks_exact(4).filter(|p| p[3] < 128).count() as f32 / (h.w * h.h) as f32;
        assert!((0.6..0.9).contains(&open), "the mesh is {open} open");
    }
}
