//! Dressing that the cell builders in `town.rs` call into: where light comes from after dark
//! (`front_light`: shop fronts and house windows; street lamps add theirs in `Gen::lamp0`), the
//! trees at three levels of detail (`tree_lods`), and the leaf sprays that give a hedge its
//! ragged depth (`Gen::hedge_fringe`).
//!
//! Nothing here draws from the cell's random stream (`Gen::rng`): what it needs to vary it
//! derives from the place itself, so adding dressing never moves anything else on the map.
use super::{Gen, F};
use crate::gfx::{Light, LightKind};
use crate::meshgen::{v3, Geo, Parts, V3};
use crate::tex::*;
use nalgebra::Matrix4;

/// A number in 0..1 from a place and a salt, the same every time.
fn hash(x: f32, z: f32, salt: u32) -> f32 {
    let mut h = ((x * 16.0).round() as i32 as u32).wrapping_mul(0x9e37_79b1) ^ ((z * 16.0).round() as i32 as u32).wrapping_mul(0x85eb_ca6b) ^ salt.wrapping_mul(0xc2b2_ae35);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.0
}

/// The light a facade bay throws on the pavement in front of it after dark: `a` and `b` are the
/// foot of the bay (the front is seen with `a` on the left), `h` its height.
pub(super) fn front_light(p: &mut Parts, slot: usize, a: V3, b: V3, h: f32) {
    let mid = (a + b) * 0.5;
    let pick = hash(mid.x, mid.z, slot as u32);
    // colour, strength, and how many bays in ten are lit
    let (color, power, share): (u32, f32, f32) = match slot {
        F_SHOP_CHIPPY => (0xfff0c8, 1.3, 1.0),
        F_SHOP_OFFY => (0xffe2a8, 1.0, 1.0),
        F_SHOP_BOOKIES => (0xe4ffd8, 0.8, 1.0),
        F_SHOP_NEWS => (0xfff4dc, 0.9, 1.0),
        F_KEBAB => (0xffa060, 1.2, 1.0),
        F_TAXI => (0xffe070, 0.9, 1.0),
        F_PUB => (0xffc070, 1.1, 1.0),
        F_SUPER => (0xe6f2ff, 1.8, 1.0),
        F_BINGO => (0xff78b0, 1.6, 1.0),
        // the amusements: every bay its own colour of bulb
        F_ARCADE => ([0xff50c8, 0x50d8ff, 0xffd848, 0xff7038][(pick * 3.999) as usize], 2.2, 1.0),
        F_TOWER_BASE => (0xdfeaff, 0.7, 1.0),
        // houses: a front room with the light on behind the curtains, here and there
        F_TERR_A | F_TERR_B | F_TERR_C | F_SEMI_A | F_SEMI_B | F_GUEST_A | F_GUEST_B => (0xffc888, 0.35, 0.55),
        F_TERR_BACK | F_SEMI_BACK => (0xffd8a0, 0.3, 0.3),
        _ => return,
    };
    if pick > share {
        return;
    }
    let along = b - a;
    // out of the wall: the bay is wound anticlockwise seen from the front
    let Some(out) = v3(-along.z, 0.0, along.x).try_normalize(1e-6).map(|n| -n) else { return };
    let pos = mid + out * 0.9 + v3(0.0, h.min(3.0) * 0.6, 0.0);
    p.lights.push(Light { kind: LightKind::Spill, pos, dir: (out + v3(0.0, -0.35, 0.0)).normalize(), color, power });
}

/// Adds tree model `i` (an index into the first eight of `meshgen::tree_models`), placed by
/// `m`, to the cell at each level of detail. A bake without the lower levels (eight models)
/// uses the one mesh for all three.
pub(super) fn tree_lods(p: &mut Parts, i: usize, m: &Matrix4<f32>) {
    let models = crate::meshgen::tree_models();
    let per = TREE_KINDS * 2;
    for (l, g) in p.trees.iter_mut().enumerate() {
        let k = if models.len() >= per * 3 { i + per * l } else { i };
        g.append(&models[k.min(models.len() - 1)].geo, m);
    }
}

/// Oak, ash, thorn, pine.
const TREE_KINDS: usize = 4;

/// The thorn's leaf spray in the tree atlas (`assets/trees.py`: the top row of tiles is the
/// sprays, one per species).
const SPRAY: (f32, f32, f32, f32) = (0.5, 0.0, 0.75, 0.5);

/// A two-sided leaf card with one soft normal, so both faces take the light alike.
fn card(g: &mut Geo, c: V3, right: V3, up: V3, n: V3, flip: bool) {
    let (u0, v0, u1, v1) = SPRAY;
    let (ua, ub) = if flip { (u1, u0) } else { (u0, u1) };
    let p = [c - right - up, c + right - up, c + right + up, c - right + up];
    let uv = [(ua, v1), (ub, v1), (ub, v0), (ua, v0)];
    g.quad_n(p, uv, [n; 4]);
    g.quad_n([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]], [n; 4]);
}

impl Gen {
    /// Leaf sprays breaking out of a hedge's faces and top, so that it has a ragged outline and
    /// something in front of its flat sides. The hedge runs from (x0, z0) to (x1, z1) in `f`,
    /// `w` to each side of that line and `h` high.
    pub(super) fn hedge_fringe(&mut self, f: &F, x0: f32, z0: f32, x1: f32, z1: f32, w: f32, h: f32) {
        let (ax, az) = f.p(x0, z0);
        let (bx, bz) = f.p(x1, z1);
        let len = (bx - ax).hypot(bz - az);
        if len < 0.5 {
            return;
        }
        let (dx, dz) = ((bx - ax) / len, (bz - az) / len);
        let (along, side, up) = (v3(dx, 0.0, dz), v3(-dz, 0.0, dx), v3(0.0, 1.0, 0.0));
        let l = self.lift;
        let big = h > 1.6;
        let step = if big { 0.62 } else { 0.5 };
        let n = (len / step) as usize;
        for k in 0..n {
            let s = (k as f32 + 0.5) * step;
            let (x, z) = (ax + dx * s, az + dz * s);
            let r = |salt: u32| hash(x, z, salt);
            let y = crate::world::ground_y(x, z) - l;
            let size = (if big { 0.5 } else { 0.36 }) * (0.8 + 0.5 * r(1));
            // on top: an upright spray across the hedge and one along it, leaning as they like
            let top = v3(x, y + h + size * (0.1 + 0.35 * r(2)), z) + side * (r(3) - 0.5) * w;
            let yaw = (r(4) - 0.5) * 1.2;
            let across = side * yaw.cos() + along * yaw.sin();
            let lean = (up + along * (r(5) - 0.5) * 0.7 + side * (r(6) - 0.5) * 0.7).normalize();
            card(&mut self.p.trees[0], top, across * size, lean * size, up, r(7) > 0.5);
            if k % 2 == 0 {
                card(&mut self.p.trees[0], top + along * step * 0.5, (along * yaw.cos() - side * yaw.sin()) * size, lean * size * 0.9, up, r(8) > 0.5);
                // the middle distance keeps every other top spray, larger, for the outline
                card(&mut self.p.trees[1], top, across * size * 1.5, lean * size * 1.2, up, r(7) > 0.5);
            }
            // on each face: a spray hanging out of it, its foot inside the hedge
            for (sgn, salt) in [(-1.0f32, 20u32), (1.0, 40)] {
                if r(salt) < 0.25 {
                    continue;
                }
                let out = side * sgn;
                let tilt = 0.35 + 0.6 * r(salt + 1);
                let rise = (up * tilt.cos() + out * tilt.sin()).normalize();
                let c = v3(x, y + h * (0.3 + 0.6 * r(salt + 2)), z) + out * (w + size * 0.3 * tilt.sin()) + along * (r(salt + 3) - 0.5) * step;
                card(&mut self.p.trees[0], c, along * size * 1.1, rise * size * 0.8, (out + up * 0.6).normalize(), r(salt + 4) > 0.5);
            }
        }
    }
}
