//! Dressing that the cell builders in `town.rs` call into: where light comes from after dark
//! (`front_light`: shop fronts and house windows; street lamps add theirs in `Gen::lamp0`), the
//! trees at three levels of detail (`tree_lods`), and the leaf sprays that give a hedge its
//! ragged depth (`Gen::hedge_fringe`).
//!
//! Nothing here draws from the cell's random stream (`Gen::rng`): what it needs to vary it
//! derives from the place itself, so adding dressing never moves anything else on the map.
use super::{Gen, F};
use crate::gfx::{Light, LightKind};
use crate::math::hash_xz;
use crate::meshgen::{Geo, Parts};
use crate::math::{V3, v3};
use crate::tex::*;
use nalgebra::Matrix4;


/// The light a facade bay throws on the pavement in front of it after dark: `a` and `b` are the
/// foot of the bay (the front is seen with `a` on the left), `h` its height.
pub(super) fn front_light(p: &mut Parts, slot: usize, a: V3, b: V3, h: f32) {
    let mid = (a + b) * 0.5;
    let pick = hash_xz(mid.x, mid.z, slot as u32);
    // colour, strength, and how many bays in ten are lit
    let (color, power, share): (u32, f32, f32) = match slot {
        F_SHOP_CHIPPY => (0xfff0c8, 1.3, 1.0),
        F_SHOP_OFFY => (0xffe2a8, 1.0, 1.0),
        F_SHOP_BOOKIES => (0xe4ffd8, 0.8, 1.0),
        F_SHOP_NEWS => (0xfff4dc, 0.9, 1.0),
        F_KEBAB => (0xffa060, 1.2, 1.0),
        F_TAXI => (0xffe070, 0.9, 1.0),
        // (the old bookies and the charity shop are shut after dark: no light)
        F_BARBER => (0xfff2dc, 1.0, 1.0),
        F_BOOKIES_C => (0xe8f0ff, 0.6, 1.0),
        F_CRYSTALS => (0xe0a8ff, 0.8, 1.0),
        F_BOOKS => (0xffd8a0, 0.8, 1.0),
        F_LAUNDERETTE => (0xeaf6ff, 1.3, 1.0),
        F_VIDEO => (0xc0c8ff, 1.0, 1.0),
        F_PARMOS => (0xffe4b0, 1.3, 1.0),
        F_SHAWARMA => (0xffc890, 1.2, 1.0),
        F_CHEGGS => (0xffe4b0, 0.9, 1.0),
        F_PUB => (0xffc070, 1.1, 1.0),
        // (a supermarket's front is lit by its windows and its lobby too: `town/superstore.rs`)
        F_SUPER => (0xe6f2ff, 1.3, 1.0),
        F_SUPER_WIN_A | F_SUPER_WIN_B => (0xeef4ff, 0.5, 1.0),
        F_SUPER_LOBBY => (0xf2f4ff, 0.6, 1.0),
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
    let Some(out) = v3(-along.z, 0.0, along.x).try_normalize(1e-6) else { return };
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

/// A two-sided leaf card with one soft normal, so both faces take the light alike: the
/// hawthorn spray of the hedges' atlas (`tex/hedge.rs`), matt. (It was the thorn's spray in the
/// trees' atlas, whose glossy leaves lit with a normal straight up mirrored the sky: the bluish
/// grey tufts along a hedge's top.)
fn card(g: &mut Geo, c: V3, right: V3, up: V3, n: V3, flip: bool) {
    let (u0, v0, u1, v1) = crate::tex::hedge::cell_uv(crate::tex::hedge::HAWTHORN);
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
            let r = |salt: u32| hash_xz(x, z, salt);
            let y = crate::world::ground_y(x, z) - l;
            let size = (if big { 0.5 } else { 0.36 }) * (0.8 + 0.5 * r(1));
            // on top: an upright spray across the hedge and one along it, leaning as they like
            let top = v3(x, y + h + size * (0.1 + 0.35 * r(2)), z) + side * (r(3) - 0.5) * w;
            let yaw = (r(4) - 0.5) * 1.2;
            let across = side * yaw.cos() + along * yaw.sin();
            let lean = (up + along * (r(5) - 0.5) * 0.7 + side * (r(6) - 0.5) * 0.7).normalize();
            let n = (up + side * (r(3) - 0.5)).normalize();
            card(self.p.veg(0, T_HEDGEROW), top, across * size, lean * size, n, r(7) > 0.5);
            if k % 2 == 0 {
                card(self.p.veg(0, T_HEDGEROW), top + along * step * 0.5, (along * yaw.cos() - side * yaw.sin()) * size, lean * size * 0.9, n, r(8) > 0.5);
                // the middle distance keeps every other top spray, larger, for the outline
                card(self.p.veg(1, T_HEDGEROW), top, across * size * 1.5, lean * size * 1.2, n, r(7) > 0.5);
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
                card(self.p.veg(0, T_HEDGEROW), c, along * size * 1.1, rise * size * 0.8, (out + up * 0.6).normalize(), r(salt + 4) > 0.5);
            }
        }
    }
}
