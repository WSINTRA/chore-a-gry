//! The Quarry's rock (`T_LIMESTONE`, `town/rock.rs`): pale cream-grey weathered limestone, as the
//! author calls it. Laid on the rock in world metres (`tile_m`: 4 m a repeat, v running down), so
//! its thin beds lie level on every face whatever way the face looks.
//!
//! Over a repeat: seven beds of uneven thickness whose partings wander and break off; joints
//! across each bed at uneven spacing, a little out of upright and not carried from bed to bed;
//! dark rain-wash streaks running down from each parting; lichen in yellow and grey-green
//! patches and white crusts; damp, dark staining in the partings and joints; solution pits. The
//! height field (the normal map) has the beds bulging between their partings, the cracks deep;
//! the roughness map has the damp cracks glossier and the lichen matt.
//!
//! Its tops (`T_LIMESTONE_TOP`: what looks up, laid on in plan) have no beds to show: the stone
//! weathered flat and rounded, split by hairline cracks, fretted by runnels and pits, and more
//! lichen than the faces.
use super::*;

/// Value noise stretched across (`fu` cells across a repeat by `fv` down), tiling.
fn streaky(u: f32, v: f32, fu: i32, fv: i32, s: u32) -> f32 {
    vnoise(u * fu as f32, v * fv as f32, fu, fv, s)
}

/// The partings of the seven beds down a repeat (0 and 1 the same parting).
fn partings() -> [f32; 8] {
    let t: Vec<f32> = (0..7).map(|k| 0.55 + h2(k, 0, 711) * 1.1).collect();
    let sum: f32 = t.iter().sum();
    let mut b = [0.0; 8];
    for k in 0..7 {
        b[k + 1] = b[k] + t[k] / sum;
    }
    b[7] = 1.0;
    b
}

pub(super) fn limestone_tile() -> TexOut {
    const N: usize = 512;
    let beds = partings();
    let mut rough = vec![0u8; N * N];
    let mut im = tile(N, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 701);
        let grain = h2((x / 3.0) as i32, (y / 3.0) as i32, 702);
        // the partings wander up and down a little along the face
        let vw = (v + (fbm(u, v, 3, 2, 703) - 0.5) * 0.035 + (fbm(u, v, 9, 2, 704) - 0.5) * 0.008).rem_euclid(1.0);
        let k = (0..7).find(|&k| vw < beds[k + 1]).unwrap_or(6);
        let (top, bot) = (beds[k], beds[k + 1]);
        let above = vw - top; // down from the parting over the bed
        let below = bot - vw; // up from the parting under it
        let d_bed = above.min(below);
        // a parting is a crack only where it has opened; elsewhere a faint line, or nothing
        let open = streaky(u, top * 7.0, 7, 7, 705 + k as u32) * 0.7 + streaky(u, top * 7.0, 19, 7, 719) * 0.3;
        let s_bed = crate::math::smooth(open, 0.42, 0.72);
        let w_bed = 0.002 + 0.005 * s_bed;
        // the joints across this bed: one to three, at uneven spacing, leaning a little, each
        // open in stretches
        let nj = 1 + (h2(k as i32, 1, 706) * 3.0) as i32;
        let (mut d_joint, mut s_joint) = (1.0f32, 0.0f32);
        let mid = (top + bot) * 0.5;
        for j in 0..nj {
            let at = h2(k as i32, j + 2, 706);
            let lean = (h2(k as i32, j + 7, 706) - 0.5) * 0.25;
            let wob = (streaky(u, v, 2, 12, 707 + j as u32) - 0.5) * 0.012;
            let du = (u - at - (vw - mid) * lean - wob + 0.5).rem_euclid(1.0) - 0.5;
            // some joints stop short of the bed's far parting
            let reach = 0.5 + h2(k as i32, j + 13, 706) * 0.7;
            if (vw - top) / (bot - top) <= reach && du.abs() < d_joint {
                d_joint = du.abs();
                s_joint = crate::math::smooth(streaky(at, v, 1, 16, 720 + j as u32), 0.35, 0.65);
            }
        }
        let w_joint = 0.002 + 0.004 * h2(k as i32, 31, 706);
        // the bed's own stone: cream to grey, one bed lighter than the next, mottled
        let tone = h2(k as i32, 40, 708);
        let mottle = fbm(u, v, 5, 4, 709);
        let mut c = mix3(hx(0xcdc6b2), hx(0xaba596), 0.25 + 0.5 * tone + 0.35 * (mottle - 0.5));
        // weathered grey in broad patches
        let patch = fbm(u + 0.2, v + 0.7, 3, 3, 721);
        c = mix3(c, hx(0x8e8a80), 0.45 * crate::math::smooth(patch, 0.5, 0.7));
        c = mul(c, 0.9 + 0.12 * grain + 0.06 * g);
        let mut h = 0.55 + 0.18 * (mottle - 0.5) + 0.04 * grain;
        let mut r = 0.86f32;
        // the beds bulge: weathered round towards their partings
        h -= (0.06 + 0.16 * s_bed) * (1.0 - crate::math::smooth(d_bed, 0.0, 0.03));
        h -= 0.14 * s_joint * (1.0 - crate::math::smooth(d_joint, 0.0, 0.018));
        // rain-wash streaks running down from each parting, fading as they go
        let streak = streaky(u, v, 48, 3, 710) * 0.7 + streaky(u, v, 17, 2, 711) * 0.3;
        let fall = (-above / (0.05 + 0.1 * streaky(u, 0.0, 9, 1, 712))).exp();
        let wash = ((streak - 0.45) * 2.6).clamp(0.0, 1.0) * fall;
        c = mix3(c, hx(0x5c5a52), 0.5 * wash);
        // and a fainter rust-brown wash in places
        let rust = ((streaky(u, v, 23, 2, 713) - 0.62) * 4.0).clamp(0.0, 1.0) * fall;
        c = mix3(c, hx(0x9a7a56), 0.3 * rust);
        // solution pits
        let pit = fbm(u, v, 40, 2, 714);
        if pit > 0.71 {
            let t = ((pit - 0.71) * 12.0).min(1.0);
            c = mix3(c, hx(0x6a665c), 0.5 * t);
            h -= 0.12 * t;
        }
        // damp dark staining along the open cracks, the cracks themselves dark; a closed
        // parting only a faint grey line
        let damp = ((1.0 - d_bed / (w_bed * 5.0)).clamp(0.0, 1.0) * s_bed).max((1.0 - d_joint / (w_joint * 5.0)).clamp(0.0, 1.0) * s_joint);
        c = mix3(c, hx(0x4e4a3c), 0.5 * damp * damp);
        if damp > 0.0 {
            r = r.min(0.86 - 0.3 * damp);
        }
        let crack = if d_bed < w_bed { s_bed } else { 0.0 }.max(if d_joint < w_joint { s_joint } else { 0.0 });
        if d_bed < 0.0025 {
            c = mix3(c, hx(0x77736a), 0.35);
        }
        if crack > 0.0 {
            c = mix3(c, mul(hx(0x2e2b22), 0.8 + 0.4 * g), 0.85 * crack);
            h = h.min(0.05 + 0.5 * (1.0 - crack));
            r = 0.55 + 0.3 * (1.0 - crack);
        }
        // lichen: yellow patches, grey-green ones, white crusts, keeping off the cracks
        let ly = fbm(u + 0.31, v, 8, 4, 715);
        let lg = fbm(u, v + 0.57, 6, 4, 716);
        let lw = fbm(u + 0.13, v + 0.29, 14, 3, 717);
        let speck = h2((x / 2.0) as i32, (y / 2.0) as i32, 718);
        if damp < 0.5 {
            if lg > 0.64 && speck > 0.15 {
                let t = ((lg - 0.64) * 9.0).min(1.0);
                c = mix3(c, mul(hx(0x8c9a78), 0.9 + 0.2 * speck), 0.8 * t);
                h += 0.04 * t;
                r = 0.95;
            }
            if ly > 0.67 && speck > 0.25 {
                let t = ((ly - 0.67) * 10.0).min(1.0);
                c = mix3(c, mul(hx(0xc8b048), 0.85 + 0.25 * speck), 0.85 * t);
                h += 0.05 * t;
                r = 0.95;
            }
            if lw > 0.72 {
                c = mix3(c, hx(0xe4e0d4), 0.6 * ((lw - 0.72) * 10.0).min(1.0));
                h += 0.02;
            }
        }
        rough[y as usize * N + x as usize] = (r * 255.0) as u8;
        (c, h.clamp(0.0, 1.0))
    });
    im.rg = rough;
    out(&im, 4.0, true, 0.86)
}

pub(super) fn limestone_top_tile() -> TexOut {
    const N: usize = 512;
    let mut rough = vec![0u8; N * N];
    let mut im = tile(N, |x, y, u, v| {
        let g = h2(x as i32, y as i32, 721);
        let grain = h2((x / 3.0) as i32, (y / 3.0) as i32, 722);
        let mottle = fbm(u, v, 4, 4, 723);
        let mut c = mul(mix3(hx(0xd0c9b5), hx(0xa29c8c), 0.3 + 0.9 * (mottle - 0.5) + 0.3 * fbm(u, v, 11, 2, 724)), 0.9 + 0.12 * grain + 0.06 * g);
        // weathered grey in broad patches
        let patch = fbm(u + 0.6, v + 0.1, 3, 3, 733);
        c = mix3(c, hx(0x8a867c), 0.5 * crate::math::smooth(patch, 0.48, 0.68));
        let mut h = 0.6 + 0.2 * (mottle - 0.5) + 0.04 * grain;
        let mut r = 0.88f32;
        // hairline cracks wandering across, opening here and there
        let ca = (fbm(u, v, 3, 4, 725) - 0.5).abs();
        let cb = (fbm(u + 0.4, v + 0.1, 5, 3, 726) - 0.5).abs();
        let open = fbm(u, v, 6, 2, 727);
        let w = 0.004 + 0.01 * ((open - 0.45) * 3.0).clamp(0.0, 1.0);
        let d = ca.min(cb * 1.4);
        h -= 0.3 * (1.0 - crate::math::smooth(d, 0.0, w * 3.0));
        let damp = (1.0 - d / (w * 4.0)).clamp(0.0, 1.0);
        c = mix3(c, hx(0x4c4838), 0.5 * damp * damp);
        if damp > 0.0 {
            r = r.min(0.88 - 0.3 * damp);
        }
        if d < w {
            c = mul(hx(0x2c2920), 0.8 + 0.4 * g);
            h = 0.05;
            r = 0.55;
        }
        // runnels and pits, darker in their bottoms
        let run = fbm(u, v, 18, 2, 728);
        if run > 0.66 {
            let t = ((run - 0.66) * 8.0).min(1.0);
            c = mix3(c, hx(0x7a766a), 0.45 * t);
            h -= 0.15 * t;
        }
        // lichen: grey-green and yellow patches, white crusts
        let lg = fbm(u, v + 0.57, 7, 4, 729);
        let ly = fbm(u + 0.31, v, 9, 4, 730);
        let lw = fbm(u + 0.13, v + 0.29, 15, 3, 731);
        let speck = h2((x / 2.0) as i32, (y / 2.0) as i32, 732);
        if damp < 0.5 {
            if lg > 0.56 && speck > 0.12 {
                let t = ((lg - 0.56) * 8.0).min(1.0);
                c = mix3(c, mul(hx(0x8c9a78), 0.9 + 0.2 * speck), 0.8 * t);
                h += 0.04 * t;
                r = 0.95;
            }
            if ly > 0.66 && speck > 0.22 {
                let t = ((ly - 0.66) * 9.0).min(1.0);
                c = mix3(c, mul(hx(0xc8b048), 0.85 + 0.25 * speck), 0.85 * t);
                h += 0.05 * t;
                r = 0.95;
            }
            if lw > 0.7 {
                c = mix3(c, hx(0xe4e0d4), 0.6 * ((lw - 0.7) * 10.0).min(1.0));
                h += 0.02;
            }
        }
        rough[y as usize * N + x as usize] = (r * 255.0) as u8;
        (c, h.clamp(0.0, 1.0))
    });
    im.rg = rough;
    out(&im, 4.0, true, 0.88)
}

#[cfg(test)]
mod tests {
    use super::super::probe::*;
    use super::*;

    /// Both the rock's faces and its tops repeat without a seam (but the faces' down: a parting
    /// is on the edge); the faces' beds lie level (rows alike along, unlike down), the partings
    /// run the repeat end to end, and the damp in the cracks is glossier than the stone.
    #[test]
    fn the_limestone_tiles_and_its_beds_lie_level() {
        let (face, top) = (limestone_tile(), limestone_top_tile());
        for (n, o) in [("face", &face), ("top", &top)] {
            let (a, b) = seams(o);
            assert!(a < 1.6 && (b < 1.6 || n == "face"), "{n}: seams {a:.2} across, {b:.2} down");
            let r = o.rough_map.as_ref().unwrap();
            assert!(r.iter().any(|x| *x < 200) && r.iter().any(|x| *x > 215), "{n}: one roughness all over");
        }
        // the faces' rows (along the beds) vary more from one to the next down than the columns
        // do from one to the next across
        let rows: Vec<f32> = (0..64).map(|k| mean(&face, (0.0, k as f32 / 64.0, 1.0, (k + 1) as f32 / 64.0)).iter().sum()).collect();
        let cols: Vec<f32> = (0..64).map(|k| mean(&face, (k as f32 / 64.0, 0.0, (k + 1) as f32 / 64.0, 1.0)).iter().sum()).collect();
        let swing = |v: &[f32]| v.iter().cloned().fold(f32::MIN, f32::max) - v.iter().cloned().fold(f32::MAX, f32::min);
        assert!(swing(&rows) > 1.5 * swing(&cols), "beds not level: rows swing {:.2}, columns {:.2}",swing(&rows), swing(&cols));
        assert_eq!(partings()[0], 0.0);
        assert_eq!(partings()[7], 1.0);
        assert!(partings().windows(2).all(|w| w[1] > w[0] + 0.05));
    }
}
