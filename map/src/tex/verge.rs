//! The country lanes' atlas (`T_VERGE`): what grows along an upland lane in a hot August, and the
//! worn edges of the lane itself (`town/graph/roadside.rs`; `docs/lanes/report.html` for what is
//! there and when). Painted with the hedges' brushes (`hedge::Paint`), cut out by alpha.
//!
//! 1024 px square. The top three quarters are a grid of 4 by 3 cells of 256 px, one plant a
//! cell, each card's foot at the bottom middle of its cell (`plant_uv`): bracken at its full
//! height, a foxglove going to seed, rosebay willowherb in flower, cow parsley's brown skeletons,
//! a clump of soft rush, a tussock of bleached moor grass, ling in flower, gorse; knapweed in
//! flower, grasses in seed, a spear thistle and meadowsweet gone creamy. The bottom quarter is
//! two strips that repeat across the whole width (`strip_uv`): the frayed edge of a lane's
//! tarmac, where the verge has grown in over it and the chippings have drifted (the verge's side
//! at the top of the strip, bare road, cut away, at the bottom), and the grass crown down the
//! middle of a track between its two ruts (cut away either side).
use super::hedge::{rnd, Paint};
use super::*;

const SIZE: usize = 1024;

pub(crate) const BRACKEN: (u8, u8) = (0, 0);
pub(crate) const FOXGLOVE: (u8, u8) = (1, 0);
pub(crate) const ROSEBAY: (u8, u8) = (2, 0);
pub(crate) const PARSLEY: (u8, u8) = (3, 0);
pub(crate) const RUSH: (u8, u8) = (0, 1);
pub(crate) const TUSSOCK: (u8, u8) = (1, 1);
pub(crate) const LING: (u8, u8) = (2, 1);
pub(crate) const GORSE: (u8, u8) = (3, 1);
pub(crate) const KNAPWEED: (u8, u8) = (0, 2);
pub(crate) const GRASSES: (u8, u8) = (1, 2);
pub(crate) const THISTLE: (u8, u8) = (2, 2);
pub(crate) const MEADOWSWEET: (u8, u8) = (3, 2);

/// The strips: the lane's frayed edge, the track's grass crown.
pub(crate) const EDGE: u8 = 0;
pub(crate) const CROWN: u8 = 1;
/// Metres of road one repeat of a strip covers.
pub(crate) const STRIP_M: f32 = 9.0;

/// The texture coordinates of a plant's cell: (u0, v0, u1, v1), v down the image (the foot at v1).
pub(crate) fn plant_uv(c: (u8, u8)) -> (f32, f32, f32, f32) {
    let (k, e) = (1.0 / 4.0, 1.5 / SIZE as f32);
    (c.0 as f32 * k + e, c.1 as f32 * k + e, (c.0 + 1) as f32 * k - e, (c.1 + 1) as f32 * k - e)
}

/// The v of a strip's two long edges (u runs along the road, one repeat every `STRIP_M`).
pub(crate) fn strip_uv(strip: u8) -> (f32, f32) {
    let e = 3.0 / SIZE as f32;
    (0.75 + strip as f32 * 0.125 + e, 0.875 + strip as f32 * 0.125 - e)
}

/// Bracken: fronds arching out from the foot, each a stem with pairs of pinnae that shorten to
/// its tip, the pinnae toothed.
fn bracken(p: &mut Paint, seed: u32) {
    p.clear(0x3f6b2a, 0.0, false);
    for f in 0..7u32 {
        let x0 = 96.0 + rnd(f, seed) * 64.0;
        let lean = (f as f32 - 3.0) * 30.0 + (rnd(f, seed + 1) - 0.5) * 24.0;
        let top = 14.0 + rnd(f, seed + 2) * 50.0 + lean.abs() * 0.45;
        let (a, m, b) = ((x0, 256.0), (x0 + lean * 0.25, 130.0), (x0 + lean, top));
        let col = [0x3f6b2a, 0x4a7830, 0x35602a, 0x587f34][(rnd(f, seed + 3) * 3.999) as usize];
        p.strap(a, m, b, 3.6, 1.2, 0x5a6a30, 0.3, seed + f);
        for k in 1..15u32 {
            let t = 0.2 + 0.8 * k as f32 / 15.0;
            let s = 1.0 - t;
            let q = (s * s * a.0 + 2.0 * s * t * m.0 + t * t * b.0, s * s * a.1 + 2.0 * s * t * m.1 + t * t * b.1);
            let l = 46.0 * (1.0 - t).powf(0.7) + 5.0;
            for side in [-1.0f32, 1.0] {
                let tip = (q.0 + side * l * 0.93, q.1 - l * 0.28 + (rnd(f * 20 + k, seed + 4) - 0.5) * 6.0);
                p.leaf(q, tip, l * 0.36, col, 0.25, 7.0, 0.55, 0.0, 0.85 + 0.25 * rnd(f * 20 + k, seed + 5), 0.35 + 0.04 * f as f32, seed + f * 40 + k);
            }
        }
    }
}

/// A plant of one tall stem or a few: leaves up it, then what `head` paints from `from` (0..1 up
/// the stem) to its tip.
#[allow(clippy::too_many_arguments)]
fn spires(p: &mut Paint, n: u32, stem: u32, leaf: u32, leaf_len: f32, leaf_w: f32, from: f32, seed: u32, mut head: impl FnMut(&mut Paint, (f32, f32), f32, u32)) {
    for s in 0..n {
        let x = 128.0 + (s as f32 - (n as f32 - 1.0) * 0.5) * (150.0 / n as f32) + (rnd(s, seed) - 0.5) * 22.0;
        let top = 10.0 + rnd(s, seed + 1) * 46.0;
        let lean = (rnd(s, seed + 2) - 0.5) * 34.0;
        let at = |t: f32| (x + lean * t * t, 256.0 + (top - 256.0) * t);
        p.strap(at(0.0), at(0.5), at(1.0), 3.4, 1.6, stem, 0.4, seed + s);
        let m = 22;
        for k in 0..m {
            let t = 0.04 + 0.96 * k as f32 / m as f32;
            let q = at(t);
            if t < from {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let l = leaf_len * (1.0 - 0.6 * t / from) * (0.8 + 0.4 * rnd(s * 30 + k, seed + 3));
                p.leaf(q, (q.0 + side * l * 0.85, q.1 - l * 0.4), l * leaf_w, leaf, 0.4, 0.0, 0.0, 0.05, 0.85 + 0.2 * rnd(s * 30 + k, seed + 4), 0.5, seed + s * 30 + k);
            } else {
                head(p, q, (t - from) / (1.0 - from), s * 30 + k);
            }
        }
    }
}

/// A clump of blades from the foot: `n` of them, to `h` px, in `cols`, `w` px wide at the foot.
fn blades(p: &mut Paint, n: u32, h: f32, spread: f32, w: f32, cols: [u32; 4], seed: u32) {
    for i in 0..n {
        let x = 128.0 + (rnd(i, seed) - 0.5) * 70.0;
        let a = (rnd(i, seed + 1) - 0.5) * spread;
        let l = h * (0.55 + 0.45 * rnd(i, seed + 2));
        let tip = (x + a.sin() * l, 256.0 - a.cos() * l);
        let mid = (x + a.sin() * l * 0.35, 256.0 - a.cos() * l * 0.6);
        p.strap((x, 256.0), mid, tip, w, 0.8, cols[(rnd(i, seed + 3) * 3.999) as usize], 0.3 + 0.3 * rnd(i, seed + 4), seed + i);
    }
}

/// A low bush filling the lower part of the cell: twigs fanning from the foot with `dot`s of
/// colour along them.
fn bush(p: &mut Paint, h: f32, twig: u32, leaf: u32, flower: u32, flowers: f32, seed: u32) {
    for i in 0..60u32 {
        let a = (rnd(i, seed) - 0.5) * 2.5;
        let l = h * (0.45 + 0.55 * rnd(i, seed + 1)) * (1.0 - 0.25 * a.abs() / 1.25);
        let x = 128.0 + (rnd(i, seed + 2) - 0.5) * 60.0;
        let tip = (x + a.sin() * l, 256.0 - a.cos() * l);
        p.stalk((x, 256.0), tip, 2.6, 1.2, twig, 0.3, seed + i);
        for k in 0..12u32 {
            let t = 0.3 + 0.7 * rnd(i * 12 + k, seed + 3);
            let q = (x + (tip.0 - x) * t + (rnd(i * 12 + k, seed + 4) - 0.5) * 7.0, 256.0 + (tip.1 - 256.0) * t + (rnd(i * 12 + k, seed + 5) - 0.5) * 7.0);
            let fl = rnd(i * 12 + k, seed + 6) < flowers * t;
            p.blob(q, if fl { 2.8 } else { 3.2 }, if fl { flower } else { leaf }, 0.5 + 0.3 * t, seed + i * 12 + k);
        }
    }
}

/// One of the strips: `cover(u, v)` says how much of the texel is grown over (cut away under a
/// half), v from 0 at the strip's top to 1 at its foot.
fn strip(im: &mut Img, strip: u8, seed: u32, cover: impl Fn(f32, f32) -> f32) {
    let y0 = SIZE * 3 / 4 + strip as usize * SIZE / 8;
    for y in 0..SIZE / 8 {
        for x in 0..SIZE {
            let (u, v) = (x as f32 / SIZE as f32, y as f32 / (SIZE / 8) as f32);
            let i = (y0 + y) * SIZE + x;
            let k = cover(u, v);
            let g = h2(x as i32, y as i32 * 2, seed);
            let blade = h2(x as i32 / 2, (y * 2 / 5) as i32, seed + 1);
            // grass as the verge's is, bleached in patches, with the soil and the drifted
            // chippings showing where it thins towards the road
            let straw = fbm(u * 4.0, v, 6, 3, seed + 2);
            let mut c = mix3(mix3(hx(0x3e5a26), hx(0x6f8a3a), 0.35 + 0.65 * blade), hx(0x8a8650), ((straw - 0.5) * 3.0).clamp(0.0, 0.4));
            let thin = ((k - 0.5) * 5.0).clamp(0.0, 1.0);
            if thin < 0.55 {
                let grit = h2(x as i32 / 3, y as i32 * 2 / 3, seed + 3);
                let ground = if grit > 0.55 { mix3(hx(0x6e6a62), hx(0x97928a), grit) } else { hx(0x4a3f30) };
                c = mix3(ground, c, thin / 0.55 * blade);
            }
            im.c[i] = mul(c, 0.72 + 0.27 * g);
            im.hg[i] = 0.4 + 0.3 * thin * blade;
            im.a[i] = if k > 0.5 && y > 2 && y < SIZE / 8 - 3 { 1.0 } else { 0.0 };
        }
    }
}

/// The atlas.
pub(crate) fn verge_atlas() -> TexOut {
    let mut p = Paint { im: Img::new(SIZE, SIZE), ox: 0.0, oy: 0.0, wrap: false };
    p.at(BRACKEN, false);
    bracken(&mut p, 1);
    p.at(FOXGLOVE, false);
    p.clear(0x4c6a30, 0.0, false);
    // a rosette of big soft leaves at the foot, a tall stem, the seed pods up most of it and
    // the last of the bells at the tip, all down one side
    for k in 0..7u32 {
        let a = -1.3 + 2.6 * k as f32 / 6.0;
        p.leaf((128.0, 254.0), (128.0 + a.sin() * 80.0, 254.0 - a.cos() * 50.0 - 10.0), 34.0, 0x55733a, 0.5, 0.0, 0.0, 0.1, 0.9, 0.4, 20 + k);
    }
    spires(&mut p, 2, 0x5c6e3a, 0x55733a, 30.0, 0.5, 0.3, 30, |p, q, t, i| {
        let side = if rnd(i, 31) < 0.8 { 1.0 } else { -1.0 };
        if t > 0.72 {
            p.leaf((q.0, q.1), (q.0 + side * 15.0, q.1 + 9.0), 9.0, 0xa8588f, 0.7, 0.0, 0.0, 0.0, 1.0, 0.7, 40 + i);
        } else {
            p.blob((q.0 + side * 5.0, q.1 + 2.0), 3.6, 0x6a7040, 0.6, 50 + i);
        }
    });
    p.at(ROSEBAY, false);
    p.clear(0x4a6a30, 0.0, false);
    // narrow willow leaves all up the stem, and a spire of magenta flowers opening from the foot
    // of it, buds above
    spires(&mut p, 4, 0x7a4a44, 0x4a6e30, 44.0, 0.2, 0.55, 60, |p, q, t, i| {
        for side in [-1.0f32, 1.0] {
            let c = (q.0 + side * (9.0 - 6.0 * t), q.1 + (rnd(i, 61) - 0.5) * 4.0);
            if t < 0.75 {
                p.flower(c, 6.5 - 2.5 * t, 0xc0508a, 0.8, 70 + i);
            } else {
                p.blob(c, 2.2, 0x9a3a6a, 0.8, 80 + i);
            }
        }
    });
    p.at(PARSLEY, false);
    p.clear(0x8a7a52, 0.0, false);
    // gone over: straw stems and the bare brown rays of the heads, seed at their tips
    for s in 0..7u32 {
        let x = 26.0 + rnd(s, 90) * 204.0;
        let top = 22.0 + rnd(s, 91) * 70.0;
        let lean = (rnd(s, 92) - 0.5) * 36.0;
        p.strap((x, 256.0), (x + lean * 0.4, (256.0 + top) * 0.5), (x + lean, top + 14.0), 2.6, 1.5, 0x9a8a62, 0.5, 93 + s);
        for k in 0..2u32 {
            let c = (x + lean + (k as f32 - 0.5) * 30.0 * rnd(s, 94), top + 12.0 + k as f32 * 16.0);
            p.umbel(c, 17.0 + rnd(s * 2 + k, 95) * 8.0, 0x6e5a3c, 0x8a7850, 0.7, 96 + s * 2 + k);
        }
    }
    blades(&mut p, 40, 90.0, 1.3, 3.0, [0xa89c62, 0x8f8a52, 0x6f8a3a, 0xb8ac74], 99);
    p.at(RUSH, false);
    p.clear(0x3c5a30, 0.0, false);
    // soft rush: stiff dark green stems in a dense clump, a brown tuft of flower near each tip
    blades(&mut p, 110, 236.0, 1.0, 3.0, [0x3c5a30, 0x34502a, 0x466636, 0x4e6a34], 110);
    for i in 0..40u32 {
        p.blob((128.0 + (rnd(i, 111) - 0.5) * 150.0, 40.0 + rnd(i, 112) * 110.0), 3.0, 0x6a5234, 0.9, 113 + i);
    }
    p.at(TUSSOCK, false);
    p.clear(0xc9bd8a, 0.0, false);
    // mat grass and moor grass in a heatwave: a tussock bleached to straw, a little green low in it
    blades(&mut p, 60, 110.0, 2.2, 3.4, [0x6f8a3a, 0x7a8a3e, 0x9a965a, 0x5e7432], 120);
    blades(&mut p, 150, 170.0, 2.4, 2.6, [0xc9bd8a, 0xb8ac74, 0xd6cc9c, 0xa89c62], 121);
    p.at(LING, false);
    p.clear(0x6a5a4a, 0.0, false);
    bush(&mut p, 150.0, 0x4a3c30, 0x4a5a36, 0x9a6aa8, 1.25, 130);
    p.at(GORSE, false);
    p.clear(0x2f4a26, 0.0, false);
    bush(&mut p, 236.0, 0x3a4028, 0x2f4a26, 0xe0c02a, 0.12, 140);
    p.at(KNAPWEED, false);
    p.clear(0x4a6030, 0.0, false);
    // common knapweed: wiry branching stems, narrow leaves low down, a hard dark knob at each
    // tip crowned with a purple brush
    spires(&mut p, 6, 0x56683a, 0x4e6634, 24.0, 0.28, 0.45, 170, |p, q, t, i| {
        if t > 0.93 {
            p.blob((q.0, q.1 + 3.0), 6.0, 0x4a3a2a, 0.7, 171 + i);
            for k in 0..9u32 {
                let a = -2.6 + 2.0 * k as f32 / 8.0;
                p.stalk((q.0, q.1), (q.0 + a.cos() * 9.0, q.1 + a.sin() * 8.0), 2.4, 1.2, if k % 3 == 0 { 0x8a3a8a } else { 0xa04aa0 }, 0.9, 172 + i * 9 + k);
            }
        } else if rnd(i, 173) < 0.18 {
            // (a side branch with its own bud)
            let side = if rnd(i, 174) < 0.5 { -1.0 } else { 1.0 };
            let tip = (q.0 + side * 24.0, q.1 - 30.0);
            p.stalk(q, tip, 1.8, 1.2, 0x56683a, 0.4, 175 + i);
            p.blob(tip, 4.6, 0x5a3c4a, 0.7, 176 + i);
            p.blob((tip.0, tip.1 - 3.0), 3.0, 0x9a4a9a, 0.8, 177 + i);
        }
    });
    p.at(GRASSES, false);
    p.clear(0xb0a070, 0.0, false);
    // grasses gone to seed: fine stems, cocksfoot's one-sided clusters and Yorkshire fog's soft
    // pinkish plumes, straw and green leaves at the foot
    blades(&mut p, 70, 90.0, 1.6, 2.6, [0x7a8a40, 0x9a965a, 0x6f8a3a, 0xa89c62], 180);
    for s in 0..18u32 {
        let x = 30.0 + rnd(s, 181) * 196.0;
        let top = 18.0 + rnd(s, 182) * 90.0;
        let lean = (rnd(s, 183) - 0.5) * 60.0;
        let tip = (x + lean, top);
        p.strap((x, 256.0), (x + lean * 0.3, (256.0 + top) * 0.5), tip, 1.6, 1.0, [0xb8ac74, 0x9a965a, 0xc9bd8a][(s % 3) as usize], 0.4, 184 + s);
        let fog = rnd(s, 185) < 0.5;
        for k in 0..14u32 {
            let t = k as f32 / 13.0;
            let q = (tip.0 + (rnd(s * 20 + k, 186) - 0.5) * if fog { 12.0 } else { 18.0 }, tip.1 + t * if fog { 38.0 } else { 30.0 });
            if fog {
                p.blob(q, 3.4 - 1.4 * t, if k % 2 == 0 { 0xc8a8a0 } else { 0xb89890 }, 0.7, 187 + s * 20 + k);
            } else if k % 3 == 0 {
                p.blob(q, 3.8, 0x8a8a50, 0.7, 188 + s * 20 + k);
            }
        }
    }
    p.at(THISTLE, false);
    p.clear(0x4c6232, 0.0, false);
    // spear thistle: a stout winged stem, spiny lobed leaves up it, a few purple brushes on
    // their spiny bulbs, one gone to white down
    for k in 0..6u32 {
        let a = -1.25 + 2.5 * k as f32 / 5.0;
        p.leaf((128.0, 250.0), (128.0 + a.sin() * 92.0, 250.0 - a.cos() * 40.0 - 8.0), 22.0, 0x4e6a34, 0.15, 6.0, 0.6, 0.35, 0.85, 0.4, 190 + k);
    }
    spires(&mut p, 3, 0x5a6a3a, 0x52703a, 34.0, 0.34, 0.6, 191, |p, q, t, i| {
        if t > 0.9 {
            p.blob((q.0, q.1 + 6.0), 7.0, 0x5a6a3a, 0.7, 192 + i);
            if rnd(i, 193) < 0.3 {
                p.blob((q.0, q.1 - 2.0), 9.0, 0xe8e2d4, 0.9, 194 + i);
            } else {
                for k in 0..11u32 {
                    let a = -2.8 + 2.6 * k as f32 / 10.0;
                    p.stalk((q.0, q.1 + 2.0), (q.0 + a.cos() * 10.0, q.1 + a.sin() * 11.0), 2.4, 1.4, if k % 2 == 0 { 0xb04a90 } else { 0x9a3a80 }, 0.9, 195 + i * 11 + k);
                }
            }
        } else if (i % 3) == 0 {
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            p.leaf(q, (q.0 + side * 26.0, q.1 - 8.0), 9.0, 0x4e6a34, 0.15, 4.0, 0.6, 0.35, 0.9, 0.5, 196 + i);
        }
    });
    p.at(MEADOWSWEET, false);
    p.clear(0x4a6232, 0.0, false);
    // meadowsweet in a damp verge: dark pinnate leaves, red-tinged stems and frothy cream heads
    spires(&mut p, 5, 0x7a4a3a, 0x3e5a2c, 28.0, 0.34, 0.75, 200, |p, q, t, i| {
        for k in 0..3u32 {
            let c = (q.0 + (rnd(i * 3 + k, 201) - 0.5) * (26.0 - 14.0 * t), q.1 + (rnd(i * 3 + k, 202) - 0.5) * 8.0);
            p.blob(c, 4.2 - 1.4 * t, if k == 0 { 0xd8d0b0 } else { 0xe6dfc2 }, 0.8, 203 + i * 3 + k);
        }
    });
    // (the cards stand in full sun with the sky's light on both faces: painted as dark as the
    // hedges' leaves look beside them)
    // and darker low down, in their own shade and the grass's, so that a card stands in the
    // verge and not on it
    for (i, c) in p.im.c[..SIZE * SIZE * 3 / 4].iter_mut().enumerate() {
        let v = ((i / SIZE) % (SIZE / 4)) as f32 / (SIZE / 4) as f32;
        let low = ((v - 0.5) / 0.5).clamp(0.0, 1.0).powf(1.4);
        *c = mul(*c, 0.6 * (1.0 - 0.42 * low));
    }
    // the strips. The lane's edge: grown right over at the top, in tongues and tufts out over
    // the tarmac, a few chippings and tufts beyond them
    strip(&mut p.im, EDGE, 150, |u, v| {
        let tongue = fbm(u * 2.0, 0.3, 14, 4, 151);
        let fine = fbm(u * 4.0, v, 40, 2, 152);
        let reach = 0.3 + 0.45 * tongue + 0.16 * (fine - 0.5);
        let tuft = fbm(u * 4.0, v, 34, 2, 153);
        let far = (tuft - 0.7).max(0.0) * 4.0 * (1.0 - ((v - reach - 0.12) * 5.0).clamp(0.0, 1.0));
        ((reach - v) * 5.0 + 0.5).clamp(0.0, 1.0).max(far.min(0.8))
    });
    // the track's crown: grass down the middle, ragged either side, worn through here and there
    strip(&mut p.im, CROWN, 160, |u, v| {
        let w = 0.26 + 0.2 * fbm(u * 2.0, 0.7, 12, 3, 161) + 0.1 * (fbm(u * 4.0, v, 40, 2, 162) - 0.5);
        let worn = fbm(u * 4.0, v, 18, 3, 163);
        let k = ((w - (v - 0.5).abs()) * 6.0 + 0.5).clamp(0.0, 1.0);
        if worn > 0.7 { k * 0.6 } else { k }
    });
    let mut o = out(&p.im, 2.0, false, 0.9);
    o.alpha = true;
    o
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// Each plant's card is cut out round it with its foot at the bottom and is not one flat
    /// colour; each strip is grown over on the side it should be and bare on the other; the
    /// heather is purple and the bracken green.
    #[test]
    fn every_cell_of_the_verge_atlas_is_painted_as_it_is_used() {
        let o = verge_atlas();
        assert_eq!((o.w, o.h, o.alpha), (SIZE as u32, SIZE as u32, true));
        for c in [BRACKEN, FOXGLOVE, ROSEBAY, PARSLEY, RUSH, TUSSOCK, LING, GORSE, KNAPWEED, GRASSES, THISTLE, MEADOWSWEET] {
            let r = plant_uv(c);
            let k = opaque(&o, r);
            assert!((0.04..0.9).contains(&k), "card {:?}: {:.2} of it solid", c, k);
            assert!(spread(&o, r) > 0.03, "card {:?} is one flat colour", c);
            let (low, top) = (opaque(&o, (r.0, (r.1 + r.3) / 2.0, r.2, r.3)), opaque(&o, (r.0, r.1, r.2, r.1 + 0.01)));
            assert!(low > top, "card {:?} stands on its head ({:.2} below, {:.2} along the top)", c, low, top);
        }
        let (e0, e1) = strip_uv(EDGE);
        let band = |a: f32, b: f32, f0: f32, f1: f32| opaque(&o, (0.0, a + (b - a) * f0, 1.0, a + (b - a) * f1));
        assert!(band(e0, e1, 0.0, 0.2) > 0.9 && band(e0, e1, 0.85, 1.0) < 0.2, "the lane's edge: {:.2} grown over by the verge, {:.2} on the road", band(e0, e1, 0.0, 0.2), band(e0, e1, 0.85, 1.0));
        let (c0, c1) = strip_uv(CROWN);
        assert!(band(c0, c1, 0.4, 0.6) > 0.7 && band(c0, c1, 0.0, 0.08) < 0.1 && band(c0, c1, 0.92, 1.0) < 0.1, "the track's crown: {:.2} in the middle", band(c0, c1, 0.4, 0.6));
        let m = |c: (u8, u8)| mean(&o, plant_uv(c));
        assert!(m(BRACKEN)[1] > m(BRACKEN)[0] && m(BRACKEN)[1] > m(BRACKEN)[2], "bracken is not green: {:?}", m(BRACKEN));
        // (and no plant cell runs into a strip)
        assert!(plant_uv(MEADOWSWEET).3 < strip_uv(EDGE).0);
    }
}
