//! The material ID of a skinned character, and the skin's scattering table (assets/MAPS.md,
//! "The ID pass"; webgpu/src/character.wesl reads both).
//!
//! `pack`: a model whose bake wrote `game/assets/<name>_id.png` (`hwm.Kit.finish(ids=True)`:
//! R = class x 32, G = the way up the island as a turn 0..255, B = woven-detail density or the
//! skin's translucency) gets them in its shipped roughness map, which becomes RGBA:
//!
//! - R = class << 5 | the way up in 32nds of a turn (the occlusion that was there is not read by
//!   the client, see main.rs);
//! - A = B of the ID pass.
//!
//! The ID pass is brought to the size of the roughness map by keeping, in each 2 x 2 block, the
//! texel of the class most of the block has (classes must not be averaged into other classes).
//!
//! `skin_lut`: `game/assets-webgpu/skin_lut.png`, 64 x 64, sRGB: how much sunlight skin of a given
//! curvature (rows: 0 flat .. 1 a radius of 2 mm) gives back at a given angle to the light
//! (columns: N.L from -1 to 1), with the light that scatters under the skin from the lit side
//! round into the shadow (Penner's pre-integrated skin, with d'Eon and Luebke's six-Gaussian fit
//! of the diffusion profile). Flat skin gives back max(N.L, 0); a tight curve is softer and
//! redder at the terminator.

/// Halves an ID pass (RGB, 3 bytes a texel) keeping whole texels: the one of the block's most
/// common class.
pub fn halve_ids(w: u32, h: u32, px: &[u8]) -> (u32, u32, Vec<u8>) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = Vec::with_capacity((nw * nh * 3) as usize);
    for y in 0..nh {
        for x in 0..nw {
            let at = |dx: u32, dy: u32| (((y * 2 + dy).min(h - 1) * w + (x * 2 + dx).min(w - 1)) * 3) as usize;
            let q = [at(0, 0), at(1, 0), at(0, 1), at(1, 1)];
            let cls = |i: usize| (px[i] as u32 + 16) / 32;
            let best = q.iter().copied().max_by_key(|&i| q.iter().filter(|&&j| cls(j) == cls(i)).count()).unwrap_or(q[0]);
            out.extend_from_slice(&px[best..best + 3]);
        }
    }
    (nw, nh, out)
}

/// Puts an ID pass (RGB, the same size) into a roughness map (RGB), giving RGBA.
pub fn pack(orm: &[u8], ids: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(orm.len() / 3 * 4);
    for (o, i) in orm.chunks_exact(3).zip(ids.chunks_exact(3)) {
        let class = ((i[0] as u32 + 16) / 32).min(7);
        let turn = ((i[1] as u32 + 4) / 8) % 32;
        out.extend_from_slice(&[(class << 5 | turn) as u8, o[1], o[2], i[2]]);
    }
    out
}

/// Side of the table.
pub const LUT: usize = 64;
/// Curvature (1/mm) of the last row.
pub const LUT_CURV: f32 = 0.5;

pub fn skin_lut() -> Vec<u8> {
    // variance (mm^2) and weight (r, g, b) of each Gaussian
    const G: [(f32, [f32; 3]); 6] = [
        (0.0064, [0.233, 0.455, 0.649]),
        (0.0484, [0.100, 0.336, 0.344]),
        (0.187, [0.118, 0.198, 0.0]),
        (0.567, [0.113, 0.007, 0.007]),
        (1.99, [0.358, 0.004, 0.0]),
        (7.41, [0.078, 0.0, 0.0]),
    ];
    let profile = |r: f32| -> [f32; 3] {
        let mut c = [0.0f32; 3];
        for (v, w) in G {
            let g = (-r * r / (2.0 * v)).exp() / (2.0 * std::f32::consts::PI * v);
            for k in 0..3 {
                c[k] += w[k] * g;
            }
        }
        c
    };
    let mut out = Vec::with_capacity(LUT * LUT * 3);
    // row 0 of the PNG is curvature 0 (the shader's v = curvature / LUT_CURV)
    for y in 0..LUT {
        let curv = y as f32 / (LUT - 1) as f32 * LUT_CURV;
        let radius = 1.0 / curv.max(1e-4);
        for x in 0..LUT {
            let n_dot_l = x as f32 / (LUT - 1) as f32 * 2.0 - 1.0;
            let theta = n_dot_l.clamp(-1.0, 1.0).acos();
            let (mut num, mut den) = ([0.0f32; 3], [0.0f32; 3]);
            let steps = 720;
            for i in 0..steps {
                let a = -std::f32::consts::PI + (i as f32 + 0.5) / steps as f32 * 2.0 * std::f32::consts::PI;
                let p = profile((2.0 * radius * (a * 0.5).sin()).abs());
                let lit = (theta + a).cos().max(0.0);
                for k in 0..3 {
                    num[k] += lit * p[k];
                    den[k] += p[k];
                }
            }
            for k in 0..3 {
                let v = if den[k] > 0.0 { num[k] / den[k] } else { n_dot_l.max(0.0) };
                let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
                out.push((s.clamp(0.0, 1.0) * 255.0 + 0.5) as u8);
            }
        }
    }
    out
}
