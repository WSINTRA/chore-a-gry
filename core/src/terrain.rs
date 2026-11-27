//! The land before anything is built on it: the plan's heights and moor inside the heartland,
//! the procedural hills and rugged country outside it, and the blend of the two
//! (`terrain_base`, what `roads::ground` starts from; `ruggedness`). Below the roads and the
//! world, which both read it.
use crate::grid::{road_x, road_z};
use crate::math::hash;
use crate::plan::{self, plan};

/// Where the land meets the sea, x.
pub(crate) const SHORE: f32 = 262.0;

fn lattice(x: i32, z: i32, s: u32) -> f32 {
    (hash(x, z, s) & 0xffff) as f32 / 65535.0
}

/// Smooth value noise in 0..1 with one lattice cell every `scale` metres.
pub(crate) fn vnoise(x: f32, z: f32, scale: f32, s: u32) -> f32 {
    let (u, v) = (x / scale, z / scale);
    let (xi, zi) = (u.floor(), v.floor());
    let (fx, fz) = (u - xi, v - zi);
    // quintic fade: continuous slope, so cars do not feel creases
    let (sx, sz) = (fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0), fz * fz * fz * (fz * (fz * 6.0 - 15.0) + 10.0));
    let (xi, zi) = (xi as i32, zi as i32);
    let a = lattice(xi, zi, s) + (lattice(xi + 1, zi, s) - lattice(xi, zi, s)) * sx;
    let b = lattice(xi, zi + 1, s) + (lattice(xi + 1, zi + 1, s) - lattice(xi, zi + 1, s)) * sx;
    a + (b - a) * sz
}

/// Procedural ruggedness, as used everywhere outside the planned heartland.
fn rugged_proc(x: f32, z: f32) -> f32 {
    let r = vnoise(x, z, 1500.0, 71) * 0.7 + vnoise(x, z, 640.0, 72) * 0.3;
    // the coast strip is always gentle
    let coast = ((150.0 - x) / 500.0).clamp(0.0, 1.0);
    (((r - 0.38) * 2.6).clamp(0.0, 1.0)) * coast
}

/// How rugged the land is around a point, 0..1. Towns sit where this is low; high values are
/// open hill country. Inside the plan it is where the plan says moor.
pub fn ruggedness(x: f32, z: f32) -> f32 {
    let w = plan::weight(x, z);
    let p = if w > 0.0 { plan().moor(x, z) * 0.8 } else { 0.0 };
    let r = if w < 1.0 { rugged_proc(x, z) } else { 0.0 };
    p * w + r * (1.0 - w)
}

/// Procedural height of the land. Flat at the seafront, rolling inland, proper hills in rugged country.
fn terrain_proc(x: f32, z: f32) -> f32 {
    let coast = ((150.0 - x) / 380.0).clamp(0.0, 1.0);
    let coast = coast * coast * (3.0 - 2.0 * coast);
    let r = rugged_proc(x, z);
    let roll = (vnoise(x, z, 820.0, 73) - 0.5) * 18.0 + (vnoise(x, z, 310.0, 74) - 0.5) * 6.0 + (vnoise(x, z, 115.0, 75) - 0.5) * 1.3;
    let hills = r * r * 95.0 + r * (vnoise(x, z, 420.0, 76) - 0.3) * 30.0 + r * (vnoise(x, z, 140.0, 77) - 0.5) * 8.0;
    // the hills round the planned heartland are held down, and grow to their full height
    // over the first mile from its edge, so the plan does not sit in a pit
    let out = (road_x(plan::I0) - x).max(road_z(plan::J0) - z).max(z - road_z(plan::J0 + plan::H)).max(0.0);
    let t = (out / CALM).min(1.0);
    let calm = 0.3 + 0.7 * t * t * (3.0 - 2.0 * t);
    coast * (roll * (0.45 + 1.1 * r) + hills * calm + 6.0)
}
/// Distance from the plan's edge over which the procedural hills reach their full height, metres.
pub(crate) const CALM: f32 = 1600.0;

/// The plan's height: the surface through `height.txt`, a little small-scale roll so that it is
/// not glass-smooth (more on the moor), and level ground at the front.
fn terrain_plan(x: f32, z: f32) -> f32 {
    let p = plan();
    let coast = ((150.0 - x) / 120.0).clamp(0.0, 1.0);
    let coast = coast * coast * (3.0 - 2.0 * coast);
    let moor = p.moor(x, z);
    let roll = (vnoise(x, z, 310.0, 74) - 0.5) * 2.4 + (vnoise(x, z, 115.0, 75) - 0.5) * 1.0 + moor * (vnoise(x, z, 140.0, 77) - 0.5) * 7.0;
    coast * (p.height(x, z).max(0.0) + roll)
}

/// The land without the beck's channel or anything roads do to it: what `roads::ground` starts from.
pub(crate) fn terrain_base(x: f32, z: f32) -> f32 {
    if x >= 150.0 {
        return 0.0;
    }
    let w = plan::weight(x, z);
    if w <= 0.0 {
        terrain_proc(x, z)
    } else if w >= 1.0 {
        terrain_plan(x, z)
    } else {
        terrain_plan(x, z) * w + terrain_proc(x, z) * (1.0 - w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The noise is in 0..1 and smooth; the land is sea level at and past the shore, never
    /// steeper than a hill can be anywhere (across the seam of the plan and the hills round it
    /// as well), the coast strip gentle, the ruggedness in 0..1.
    #[test]
    fn the_land_is_smooth_and_level_at_the_sea() {
        for k in 0..2000 {
            let (x, z) = (k as f32 * 13.7 - 9000.0, k as f32 * -7.3 + 3000.0);
            let v = vnoise(x, z, 115.0, 3);
            assert!((0.0..=1.0).contains(&v));
            assert!((vnoise(x + 0.5, z, 115.0, 3) - v).abs() < 0.02, "noise jumps at ({x}, {z})");
        }
        assert_eq!(terrain_base(SHORE, 100.0), 0.0);
        assert_eq!(terrain_base(150.0, -500.0), 0.0);
        let mut steepest: (f32, f32, f32) = (0.0, 0.0, 0.0);
        for i in 0..240 {
            for j in 0..240 {
                let (x, z) = (-6000.0 + i as f32 * 25.0, -6000.0 + j as f32 * 25.0);
                let h = terrain_base(x, z);
                assert!(h.is_finite() && h > -1.0 && h < 200.0, "{h} m at ({x}, {z})");
                let slope = (terrain_base(x + 2.0, z) - h).abs().max((terrain_base(x, z + 2.0) - h).abs()) / 2.0;
                if slope > steepest.0 {
                    steepest = (slope, x, z);
                }
                let r = ruggedness(x, z);
                assert!((0.0..=1.0).contains(&r));
                if x > 150.0 {
                    assert_eq!(rugged_proc(x, z), 0.0);
                }
            }
        }
        assert!(steepest.0 < 1.2, "a slope of {:.2} at ({}, {})", steepest.0, steepest.1, steepest.2);
    }
}
