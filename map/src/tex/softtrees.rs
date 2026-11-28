//! The clock trees' atlas (`T_SOFTTREES`; the mushroom's egg, `core/src/eggs/mushroom.rs`): the
//! trees' own atlas (`trees.png`, assets/trees.py) with the soft hour come over it, in the same
//! layout so that a tree's mesh is drawn with either. Top row, one tile a species: where a spray
//! of leaves was, a spray of soft watches, the faces of the clearing's (`dial::face`) hung from
//! bare twigs and run down as far as they have melted, cut out by alpha. Bottom row: the bark
//! gone silver, as the dead oak's in the clearing.
use super::*;

/// One tile, and the atlas: four across, two down (half the size of the trees' own).
const TILE: usize = 256;
const W: usize = TILE * 4;
const H: usize = TILE * 2;
/// The twigs and the bark: weathered silver.
const TWIG: u32 = 0x8d897f;
const BARK: (u32, u32) = (0x7d7971, 0xa9a498);

/// A watch in a tile (the tile is 1 across, v down): where its middle hangs, its radius, how far
/// it has run (in radii) and where across it the drip is (-1..1).
struct Watch {
    c: (f32, f32),
    r: f32,
    run: f32,
    drip: f32,
    turn: f32,
}

/// The watches of a species' tile, by hash: six to eight, the bigger ones in the middle.
fn watches(tile: usize) -> Vec<Watch> {
    let n = 6 + (crate::math::hash(tile as i32, 0, 991) % 3) as usize;
    (0..n)
        .map(|k| {
            let h = crate::math::hash(tile as i32, k as i32 + 1, 992);
            let f = |s: u32| ((h >> s) % 1000) as f32 / 1000.0;
            // round the middle of the tile, on a lopsided ring, the first in the middle
            let ang = k as f32 / n as f32 * std::f32::consts::TAU + f(0) * 0.8;
            let ring = if k == 0 { 0.0 } else { 0.2 + 0.12 * f(10) };
            let r = if k == 0 { 0.16 } else { 0.085 + 0.045 * f(20) };
            Watch { c: (0.5 + ring * ang.cos(), 0.4 + 0.8 * ring * ang.sin()), r, run: 0.5 + 1.1 * f(4), drip: f(14) * 1.2 - 0.6, turn: (f(24) - 0.5) * 0.9 }
        })
        .collect()
}

/// The face's point (a, b) of the unit disc under the tile's point `p` (x across, y down from
/// the watch's middle, in radii), if the watch is there: round above its middle, drawn out below
/// it into a drip, narrower the lower it has run.
fn melted(w: &Watch, x: f32, y: f32) -> Option<(f32, f32)> {
    let (a, b) = if y <= 0.0 {
        (x, -y)
    } else {
        // how far this column has run: most under the drip
        let run = 1.0 + w.run * (-(x - w.drip) * (x - w.drip) / 0.18).exp();
        let b = y / run;
        (x * (1.0 + 0.35 * b * b), -b)
    };
    (a * a + b * b <= 1.0).then(|| {
        let (s, c) = w.turn.sin_cos();
        (a * c - b * s, a * s + b * c)
    })
}

/// Distance from (x, y) to the segment p-q.
fn seg(x: f32, y: f32, p: (f32, f32), q: (f32, f32)) -> f32 {
    let (dx, dy) = (q.0 - p.0, q.1 - p.1);
    let t = (((x - p.0) * dx + (y - p.1) * dy) / (dx * dx + dy * dy).max(1e-9)).clamp(0.0, 1.0);
    (x - p.0 - dx * t).hypot(y - p.1 - dy * t)
}

/// The clock trees' atlas.
pub(super) fn atlas() -> TexOut {
    let mut im = Img::new(W, H);
    im.rg = vec![0; W * H];
    for tile in 0..4 {
        let ws = watches(tile);
        // the twig each watch hangs from: from the tile's middle out to over its top
        let root = (0.5, 0.42);
        for y in 0..TILE {
            for x in 0..TILE {
                let (u, v) = ((x as f32 + 0.5) / TILE as f32, (y as f32 + 0.5) / TILE as f32);
                let i = y * W + tile * TILE + x;
                // (what shows through the cut-out's edge when it is filtered: twig grey, not black)
                im.c[i] = hx(TWIG);
                im.a[i] = 0.0;
                im.hg[i] = 0.5;
                let twig = ws.iter().map(|w| seg(u, v, root, (w.c.0, w.c.1 - w.r * 0.9))).fold(f32::MAX, f32::min);
                if twig < 0.011 {
                    let k = 1.0 - twig / 0.011;
                    im.c[i] = mul(hx(TWIG), 0.75 + 0.3 * k);
                    im.a[i] = 1.0;
                    im.hg[i] = 0.5 + 0.2 * k;
                    im.rg[i] = 230;
                }
                for w in &ws {
                    let Some((a, b)) = melted(w, (u - w.c.0) / w.r, (v - w.c.1) / w.r) else { continue };
                    let (c, h, rg) = dial::face(a, b, 2.0 / (w.r * TILE as f32));
                    // (darker where it has run, as if in its own shade)
                    let low = ((v - w.c.1) / w.r - 1.0).max(0.0);
                    im.c[i] = mul(c, 1.0 - (0.12 * low).min(0.3));
                    im.a[i] = 1.0;
                    im.hg[i] = h;
                    im.rg[i] = (rg * 255.0) as u8;
                }
            }
        }
        // the bark under it: silver, ridged down its length as the trees' own is
        for y in 0..TILE {
            for x in 0..TILE {
                let (u, v) = ((x as f32 + 0.5) / TILE as f32, (y as f32 + 0.5) / TILE as f32);
                let i = (TILE + y) * W + tile * TILE + x;
                let wave = 0.035 * (v * 21.0 + tile as f32).sin() + 0.02 * (v * 47.0 + 1.3).sin();
                let ridge = 0.5 + 0.5 * ((u + wave) * std::f32::consts::TAU * 14.0 + 3.0 * fbm(u, v * 0.3, 5, 2, 990)).sin();
                let n = fbm(u, v, 12, 3, 993 + tile as u32);
                let k = (0.25 + 0.4 * ridge + 0.7 * (n - 0.5)).clamp(0.0, 1.0);
                im.c[i] = mix3(hx(BARK.0), hx(BARK.1), k);
                im.hg[i] = 0.25 + 0.6 * ridge;
                im.rg[i] = 235;
            }
        }
    }
    let mut o = out(&im, 2.5, false, 0.7);
    o.alpha = true;
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The atlas is laid out as the trees' own: every spray tile has watches cut out of clear
    /// margins (pale enamel and brass, never leaf green), and the bark under it is whole and grey.
    #[test]
    fn the_sprays_are_watches_and_the_bark_is_silver() {
        let o = atlas();
        assert_eq!((o.w as usize, o.h as usize), (W, H));
        assert!(o.alpha);
        let px = |x: usize, y: usize| {
            let i = (y * W + x) * 4;
            [o.rgba[i], o.rgba[i + 1], o.rgba[i + 2], o.rgba[i + 3]]
        };
        for tile in 0..4 {
            let x0 = tile * TILE;
            // clear at the corners, as a spray's margins are
            for (x, y) in [(2, 2), (TILE - 3, 2), (2, TILE - 3)] {
                assert_eq!(px(x0 + x, y)[3], 0, "tile {tile}: margin at {x},{y}");
            }
            let (mut cut, mut pale, mut green) = (0, 0, 0);
            for y in 0..TILE {
                for x in 0..TILE {
                    let [r, g, b, a] = px(x0 + x, y);
                    if a > 127 {
                        cut += 1;
                        pale += (r > 170 && g > 150) as usize;
                        green += (g as i32 > r as i32 + 12 && g > b) as usize;
                    }
                }
            }
            let share = cut as f32 / (TILE * TILE) as f32;
            assert!(share > 0.12 && share < 0.6, "tile {tile}: {share:.2} of it cut out");
            assert!(pale * 3 > cut, "tile {tile}: enamel");
            assert_eq!(green, 0, "tile {tile}: no leaf left");
            for (x, y) in [(10, 10), (TILE / 2, TILE / 2), (TILE - 5, TILE - 5)] {
                let [r, g, b, a] = px(x0 + x, TILE + y);
                assert!(a == 255 && (r as i32 - b as i32).abs() < 30 && (r as i32 - g as i32).abs() < 20, "tile {tile}: bark {r},{g},{b}");
            }
        }
    }
}
