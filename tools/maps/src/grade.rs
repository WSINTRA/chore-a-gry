//! The WebGPU client's colour grades (`webgpu/src/grade.rs`): 32 x 32 x 32 tables written as a
//! strip of 32 tiles, 1024 x 32 (red across a tile, green down it, blue from tile to tile), the
//! layout a photo editor's LUT workflow uses. To make a new look, paste `grade_neutral.png` into a
//! screenshot of the game, grade the screenshot, and cut the strip back out.
//!
//! - `grade_neutral.png`: changes nothing.
//! - `grade_print.png`: a late-90s colour print, as the town's photographs of the time look:
//!   blacks lifted a little and cooled (the paper's base), shadows towards cyan-green,
//!   highlights warm and rolled off before white, a touch more contrast through the middle,
//!   greens muted and moved towards olive; skin and sodium orange keep their colour.
use std::path::Path;

pub const N: usize = 32;

fn smooth(x: f32, a: f32, b: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Hue of an sRGB colour in degrees, and its saturation (0 grey .. 1 pure).
fn hue_sat(c: [f32; 3]) -> (f32, f32) {
    let (hi, lo) = (c[0].max(c[1]).max(c[2]), c[0].min(c[1]).min(c[2]));
    let d = hi - lo;
    if d < 1e-5 {
        return (0.0, 0.0);
    }
    let h = if hi == c[0] {
        60.0 * (((c[1] - c[2]) / d).rem_euclid(6.0))
    } else if hi == c[1] {
        60.0 * ((c[2] - c[0]) / d + 2.0)
    } else {
        60.0 * ((c[0] - c[1]) / d + 4.0)
    };
    (h, d / hi.max(1e-5))
}

/// How near a hue is to `centre` (degrees), 1 there falling to 0 at `width` away.
fn near_hue(h: f32, centre: f32, width: f32) -> f32 {
    let d = ((h - centre + 540.0).rem_euclid(360.0) - 180.0).abs();
    1.0 - smooth(d, width * 0.4, width)
}

/// The print look, on sRGB-encoded colour in 0..1.
pub fn print(c: [f32; 3]) -> [f32; 3] {
    let luma = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let (h, s) = hue_sat(c);
    let mut c = c;
    // greens: less saturated, and a little towards yellow (olive)
    let green = near_hue(h, 110.0, 60.0) * smooth(s, 0.05, 0.3);
    if green > 0.0 {
        let y = luma(c);
        let k = 1.0 - 0.28 * green;
        c = [y + (c[0] - y) * k, y + (c[1] - y) * k, y + (c[2] - y) * k];
        c[0] += 0.025 * green * s;
    }
    // everything else a touch less saturated, but not skin and sodium orange
    let warm = near_hue(h, 30.0, 35.0);
    let k = 1.0 - 0.06 * (1.0 - warm) * (1.0 - green);
    let y = luma(c);
    c = [y + (c[0] - y) * k, y + (c[1] - y) * k, y + (c[2] - y) * k];
    // contrast through the middle: a little of a smoothstep's S on each channel
    for v in c.iter_mut() {
        let x = v.clamp(0.0, 1.0);
        *v = x + 0.24 * (x * x * (3.0 - 2.0 * x) - x);
    }
    // split tone: shadows cyan-green, highlights warm
    let y = luma(c).clamp(0.0, 1.0);
    let shadow = 1.0 - smooth(y, 0.04, 0.42);
    let light = smooth(y, 0.55, 1.0);
    let tone_s = [-0.018, 0.006, 0.012];
    let tone_h = [0.020, 0.006, -0.022];
    for i in 0..3 {
        c[i] += tone_s[i] * shadow + tone_h[i] * light;
    }
    // the paper: blacks lifted to a cool dark grey, whites rolled off just short of white
    let base = [0.014, 0.017, 0.022];
    for i in 0..3 {
        let x = c[i].clamp(0.0, 1.0);
        let rolled = if x > 0.8 { 0.8 + (x - 0.8) * (1.0 - 0.2 * smooth(x, 0.8, 1.0)) } else { x };
        c[i] = base[i] + rolled * (1.0 - base[i] - 0.01);
    }
    c.map(|v| v.clamp(0.0, 1.0))
}

fn strip(f: impl Fn([f32; 3]) -> [f32; 3]) -> Vec<u8> {
    let mut px = vec![0u8; N * N * N * 3];
    for g in 0..N {
        for b in 0..N {
            for r in 0..N {
                let c = f([r as f32 / (N - 1) as f32, g as f32 / (N - 1) as f32, b as f32 / (N - 1) as f32]);
                let i = (g * N * N + b * N + r) * 3;
                for k in 0..3 {
                    px[i + k] = (c[k] * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
                }
            }
        }
    }
    px
}

/// Writes both tables into `dst`. Returns their sizes in bytes.
pub fn run(dst: &Path) -> u64 {
    let mut bytes = 0;
    for (name, px) in [("grade_neutral.png", strip(|c| c)), ("grade_print.png", strip(print))] {
        bytes += crate::save(&dst.join(name), (N * N) as u32, N as u32, &px);
    }
    bytes
}
