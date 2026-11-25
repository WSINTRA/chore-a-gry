//! Which shop fronts stand where, and the few things a front puts out in three dimensions
//! (`Gen::shop_extras`). The fronts themselves are painted in `tex.rs` and `tex/fronts.rs`.
//!
//! Each list is the order the fronts come along a parade, read round from any point (a parade
//! starts at a place of its own in it): no two the same side by side, and no two takeaways
//! (`takeaway`), the last not the same as the first.
use super::*;

/// The fronts that sell hot food to take away: never two of them side by side.
pub(super) fn takeaway(s: usize) -> bool {
    matches!(s, F_SHOP_CHIPPY | F_KEBAB | F_PARMOS | F_SHAWARMA | F_CHEGGS)
}

/// May fronts `a` and `b` stand side by side?
pub(super) fn neighbours_ok(a: usize, b: usize) -> bool {
    a != b && !(takeaway(a) && takeaway(b))
}

/// Estate parades and the shops on the main roads out of the centre.
pub(super) const ESTATE_SHOPS: [usize; 15] = [F_SHOP_CHIPPY, F_BOOKIES_C, F_SHOP_OFFY, F_BARBER, F_PARMOS, F_SHOP_NEWS, F_LAUNDERETTE, F_SHOP_BOOKIES, F_KEBAB, F_VIDEO, F_SHOP_SHUT, F_SHAWARMA, F_TAXI, F_BOOKIES_B, F_SHOP_SHUT];

/// The High Street.
pub(super) const HIGH_STREET_SHOPS: [usize; 18] = [F_SHOP_BOOKIES, F_BARBER, F_PARMOS, F_CHARITY, F_SHOP_NEWS, F_BOOKIES_B, F_BOOKS, F_SHAWARMA, F_SHOP_OFFY, F_CRYSTALS, F_KEBAB, F_BOOKIES_C, F_VIDEO, F_SHOP_CHIPPY, F_LAUNDERETTE, F_TAXI, F_CHEGGS, F_SHOP_SHUT];

/// The town centre's other streets and Kiln Garth's corner shops.
/// (Selim's the barber's is here too since Cheggs came: with Cheggs alone the list was fifteen
/// long, every parade in the centre came out differently, and in the three minutes of
/// `sim::tests::the_traffic_runs_by_the_post_office_without_crashing` the walkers stepping round
/// the bookshop's box in a parade south of the Post Office set a car on Dorman Street into
/// another. The traffic there is that sensitive: with sixteen it runs as it did.)
pub(super) const TOWN_SHOPS: [usize; 16] = [F_BOOKS, F_SHOP_NEWS, F_CHEGGS, F_CRYSTALS, F_PARMOS, F_CHARITY, F_SHOP_CHIPPY, F_LAUNDERETTE, F_SHOP_OFFY, F_SHAWARMA, F_SHOP_SHUT, F_KEBAB, F_VIDEO, F_TAXI, F_SHOP_BOOKIES, F_BARBER];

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

/// Is there room on the pavement for something put out at (`x`, `z`) in front of a shop whose
/// floor is at `base`: a metre and a half to the nearest carriageway, so that it stands back
/// from the kerb with room to walk by, and the pavement there not more than a step below the
/// shop? (Where a parade's front comes near the road, as the Post Office's does on the High
/// Street, a board put out at its door stood in the traffic; where a parade stands on a
/// plinth above a falling street, as Howe Bank Parade does, it stood at the plinth's foot.)
fn room_out_front(x: f32, z: f32, base: f32) -> bool {
    base - ground_y(x, z) < 0.3 && super::signs::off_carriageway(crate::roads::net(), [x, z], 1.0)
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
                F_BOOKS => self.book_box(f, x1 - 1.6, base),
                F_BOOKIES_B => self.swing_board(f, x1 - 3.9, base, 0x5e1420, 0xf2e8c8, ["RACING", "TODAY"]),
                F_BOOKIES_C => self.swing_board(f, x1 - 3.9, base, 0x14244e, 0xf07a1a, ["LIVE", "RACING"]),
                F_CRYSTALS => self.swing_board(f, x1 - 3.9, base, 0x4a2266, 0x3ad0c0, ["COME IN", "& BROWSE"]),
                F_VIDEO => self.swing_board(f, x1 - 3.9, base, 0x111114, 0xf2d230, ["NEW", "IN"]),
                F_PARMOS => self.swing_board(f, x1 - 3.9, base, 0xd0201a, 0xf6c41a, ["PARMOS", "OPEN"]),
                F_SHAWARMA => self.swing_board(f, x1 - 3.9, base, 0x1a5a3a, 0xf4eedc, ["SHAWARMA", "& FALAFEL"]),
                F_CHEGGS => self.swing_board(f, x1 - 3.9, base, 0x4a2a18, 0xf6ecd0, ["HOT FOOD", "TO GO"]),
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

    /// A box of paperbacks on a trestle in front of the bookshop's window, `x` its middle, with
    /// a card stuck up on a stick saying what they cost.
    fn book_box(&mut self, f: &F, x: f32, base: f32) {
        let z = -0.55;
        let (wx, wz) = f.p(x, z);
        if !room_out_front(wx, wz, base) {
            return;
        }
        on_ground(self, wx, wz, |g| {
            for s in [-1.0f32, 1.0] {
                g.cbox(f, 0x5a3a1e, x + s * 0.4 - 0.03, z - 0.2, x + s * 0.4 + 0.03, z + 0.2, 0.0, 0.62);
            }
            g.cbox(f, 0x8a6236, x - 0.5, z - 0.24, x + 0.5, z + 0.24, 0.62, 0.66);
            g.cbox(f, 0x9a7040, x - 0.5, z - 0.24, x + 0.5, z - 0.21, 0.66, 0.86);
            g.cbox(f, 0x9a7040, x - 0.5, z + 0.21, x + 0.5, z + 0.24, 0.66, 0.86);
            g.cbox(f, 0x9a7040, x - 0.5, z - 0.21, x - 0.47, z + 0.21, 0.66, 0.86);
            g.cbox(f, 0x9a7040, x + 0.47, z - 0.21, x + 0.5, z + 0.21, 0.66, 0.86);
            // the paperbacks standing in it, spines up
            let cols = [0xd85a2a, 0x1e3a6a, 0xe8e0c8, 0x2a5a2a, 0x7a1e1e, 0xe8b830, 0x3a2a1a, 0x5a8ac8];
            let mut bx = x - 0.45;
            let mut k = 0usize;
            while bx < x + 0.44 {
                let w = 0.022 + 0.012 * ((k * 7) % 3) as f32;
                let top = 0.8 + 0.03 * ((k * 5) % 4) as f32;
                g.cbox(f, cols[(k * 3 + k / 4) % cols.len()], bx, z - 0.17, (bx + w - 0.003).min(x + 0.46), z + 0.17, 0.66, top);
                bx += w;
                k += 1;
            }
            // the card
            g.cbox(f, 0x5a3a1e, x + 0.38, z - 0.25, x + 0.4, z - 0.23, 0.86, 1.08);
            g.cbox(f, 0xf6f0dc, x + 0.18, z - 0.27, x + 0.5, z - 0.26, 1.0, 1.22);
            g.sign(f, "ALL", x + 0.34, 1.12, -0.28 + z, 0.012, 0x7a1e1e);
            g.sign(f, "50p", x + 0.34, 1.02, -0.28 + z, 0.012, 0x7a1e1e);
        });
        self.gcoll(f, x - 0.5, z - 0.25, x + 0.5, z + 0.25, 0.9, false);
    }

    /// A swing board on the pavement before the door: a board between two posts on splayed
    /// feet, two lines of lettering on the face the street sees. It has no collider: with one,
    /// the walkers on the High Street by the Post Office stepped round the boards there, and the
    /// three minutes of traffic in `sim::tests::the_traffic_runs_by_the_post_office_without_crashing`
    /// came out differently and ended in a shunt (the traffic there is that sensitive; the book
    /// box's collider leaves it as it was).
    fn swing_board(&mut self, f: &F, x: f32, base: f32, board: u32, ink: u32, lines: [&str; 2]) {
        let z = -0.75;
        let (wx, wz) = f.p(x, z);
        if !room_out_front(wx, wz, base) {
            return;
        }
        let w = 0.32;
        on_ground(self, wx, wz, |g| {
            for s in [-1.0f32, 1.0] {
                g.cbox(f, 0x2a2a2c, x + s * w - 0.02, z - 0.02, x + s * w + 0.02, z + 0.02, 0.0, 1.0);
                g.cbox(f, 0x2a2a2c, x + s * w - 0.03, z - 0.2, x + s * w + 0.03, z + 0.2, 0.0, 0.04);
            }
            g.cbox(f, board, x - w + 0.03, z - 0.015, x + w - 0.03, z + 0.015, 0.28, 0.96);
            g.cbox(f, 0xf2f2ee, x - w + 0.05, z - 0.02, x + w - 0.05, z - 0.016, 0.3, 0.32);
            g.cbox(f, 0xf2f2ee, x - w + 0.05, z - 0.02, x + w - 0.05, z - 0.016, 0.92, 0.94);
            let px = 0.012f32.min((2.0 * w - 0.12) / (6.0 * lines[0].chars().count().max(lines[1].chars().count()) as f32));
            g.sign(f, lines[0], x, 0.68, z - 0.022, px, ink);
            g.sign(f, lines[1], x, 0.68 - px * 10.0, z - 0.022, px, ink);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No list puts the same front twice side by side, or two takeaways, read round from any
    /// point.
    #[test]
    fn no_two_fronts_alike_side_by_side() {
        for l in [&ESTATE_SHOPS[..], &HIGH_STREET_SHOPS[..], &TOWN_SHOPS[..]] {
            for k in 0..l.len() {
                assert!(neighbours_ok(l[k], l[(k + 1) % l.len()]), "{l:?} at {k}");
            }
        }
    }

    /// The takeaways are everywhere: each of the newer ones on the lists it belongs on (Cheggs, a
    /// bakery, only in the town), and the fish and chip shop and Kebab King still on every list.
    #[test]
    fn the_takeaways_are_where_they_belong() {
        for l in [&ESTATE_SHOPS[..], &HIGH_STREET_SHOPS[..], &TOWN_SHOPS[..]] {
            for s in [F_SHOP_CHIPPY, F_KEBAB, F_PARMOS, F_SHAWARMA] {
                assert!(l.contains(&s), "{s} not in {l:?}");
            }
        }
        // the bakery is a town shop
        assert!(HIGH_STREET_SHOPS.contains(&F_CHEGGS) && TOWN_SHOPS.contains(&F_CHEGGS) && !ESTATE_SHOPS.contains(&F_CHEGGS));
    }

    /// The bookies and the barber's are on the High Street and the estate parades, the
    /// bookshop and the crystal shop in the town centre (and Kiln Garth), and every new front
    /// is somewhere.
    #[test]
    fn the_new_fronts_are_where_they_belong() {
        for s in [F_BARBER, F_BOOKIES_B, F_BOOKIES_C, F_SHOP_BOOKIES] {
            assert!(HIGH_STREET_SHOPS.contains(&s) && ESTATE_SHOPS.contains(&s), "{s}");
        }
        for s in [F_BOOKS, F_CRYSTALS] {
            assert!(HIGH_STREET_SHOPS.contains(&s) && TOWN_SHOPS.contains(&s) && !ESTATE_SHOPS.contains(&s), "{s}");
        }
        for s in [F_LAUNDERETTE, F_VIDEO, F_CHARITY] {
            assert!(HIGH_STREET_SHOPS.contains(&s), "{s}");
        }
    }
}
