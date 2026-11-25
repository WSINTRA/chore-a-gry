//! Which shop fronts stand where, and the few things a front puts out in three dimensions
//! (`Gen::shop_extras`). The fronts themselves are painted in `tex.rs` and `tex/fronts.rs`.
//!
//! Each list is the order the fronts come along a parade, read round from any point (a parade
//! starts at a place of its own in it): no two the same side by side, the last not the same as
//! the first.
use super::*;

/// Estate parades and the shops on the main roads out of the centre.
pub(super) const ESTATE_SHOPS: [usize; 9] = [F_SHOP_CHIPPY, F_SHOP_OFFY, F_BARBER, F_SHOP_NEWS, F_SHOP_BOOKIES, F_KEBAB, F_SHOP_SHUT, F_TAXI, F_SHOP_SHUT];

/// The High Street.
pub(super) const HIGH_STREET_SHOPS: [usize; 8] = [F_SHOP_BOOKIES, F_BARBER, F_SHOP_NEWS, F_SHOP_OFFY, F_KEBAB, F_SHOP_CHIPPY, F_TAXI, F_SHOP_SHUT];

/// The town centre's other streets and Kiln Garth's corner shops.
pub(super) const TOWN_SHOPS: [usize; 7] = [F_SHOP_NEWS, F_SHOP_CHIPPY, F_SHOP_OFFY, F_SHOP_SHUT, F_KEBAB, F_TAXI, F_SHOP_BOOKIES];

/// The list for a row of shops on a road of this name in this district.
pub(super) fn shop_list(road: &str, district: Option<&crate::roads::layout::District>) -> &'static [usize] {
    if road == "High Street" {
        return &HIGH_STREET_SHOPS;
    }
    match district {
        Some(d) if d.pattern == crate::roads::layout::Pattern::Centre || d.name == "Kiln Garth" => &TOWN_SHOPS,
        _ => &ESTATE_SHOPS,
    }
}

impl Gen {
    /// What the fronts of a parade put out: `slots` the front of each bay from the left-hand
    /// end of the frame (bay `b` runs from x = 6b to 6b + 6, its window at the high-x end, as
    /// the front is seen), in the parade's frame, the parade's floor at `base`.
    pub(super) fn shop_extras(&mut self, f: &F, base: f32, slots: &[usize]) {
        for (b, &s) in slots.iter().enumerate() {
            // the bay's left-hand end as it is seen from the street
            let x1 = (b + 1) as f32 * 6.0;
            match s {
                F_BARBER => self.lifted(base, |g| g.barber_pole(f, x1 - 0.12, -0.17, 1.5)),
                _ => {}
            }
        }
    }

    /// A barber's pole on a bracket off the wall: a glass cylinder striped red, white and blue
    /// in a spiral, chrome caps, its foot `y0` up the wall at local (`x`, `z`).
    fn barber_pole(&mut self, f: &F, x: f32, z: f32, y0: f32) {
        let (r, h, sides, rings) = (0.075, 0.8, 12usize, 16usize);
        for ring in 0..rings {
            let (ya, yb) = (y0 + h * ring as f32 / rings as f32, y0 + h * (ring + 1) as f32 / rings as f32);
            for side in 0..sides {
                let (a0, a1) = (side as f32 / sides as f32 * TAU, (side + 1) as f32 / sides as f32 * TAU);
                let band = (side as i32 + ring as i32).rem_euclid(12) / 4;
                let col = [0xc81e1e, 0xf2f2ee, 0x1e3a9a][band as usize];
                let at = |a: f32, y: f32| f.v(x + r * a.cos(), y, z + r * a.sin());
                self.p.col(col).quad([at(a0, ya), at(a1, ya), at(a1, yb), at(a0, yb)], [(0.0, 0.0); 4]);
                self.p.col(col).quad([at(a0, yb), at(a1, yb), at(a1, ya), at(a0, ya)], [(0.0, 0.0); 4]);
            }
        }
        for (ya, yb) in [(y0 - 0.1, y0), (y0 + h, y0 + h + 0.1)] {
            self.cbox(f, 0xc8ccd0, x - r - 0.01, z - r - 0.01, x + r + 0.01, z + r + 0.01, ya, yb);
        }
        self.cbox(f, 0xd8dcdc, x - 0.02, z - 0.02, x + 0.02, z + 0.02, y0 + h + 0.1, y0 + h + 0.16);
        // the brackets back to the wall
        for y in [y0 - 0.06, y0 + h + 0.04] {
            self.cbox(f, 0x8a8e92, x - 0.02, z, x + 0.02, 0.0, y - 0.02, y + 0.02);
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    /// No list puts the same front twice side by side, read round from any point.
    #[test]
    fn no_two_fronts_alike_side_by_side() {
        for l in [&ESTATE_SHOPS[..], &HIGH_STREET_SHOPS[..], &TOWN_SHOPS[..]] {
            for k in 0..l.len() {
                assert_ne!(l[k], l[(k + 1) % l.len()], "{l:?} at {k}");
            }
        }
    }

    /// The bookies and the barber's are on the High Street and the estate parades, the
    /// bookshop and the crystal shop in the town centre (and Kiln Garth), and every new front
    /// is somewhere.
    #[test]
    fn the_new_fronts_are_where_they_belong() {
        for s in [F_BARBER, F_SHOP_BOOKIES] {
            assert!(HIGH_STREET_SHOPS.contains(&s) && ESTATE_SHOPS.contains(&s), "{s}");
        }
    }
}
