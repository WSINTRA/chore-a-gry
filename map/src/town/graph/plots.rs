//! The plots' buildings: the houses, rows of shops, guest houses, flats, sheds and garages on
//! their plots along the roads.
use super::*;

/// A seafront guest house, one bay of a row.
pub(super) fn guest_house(g: &mut Gen, f: &F, flip: bool, arcade: Option<usize>) {
    let (w, d, h) = (6.0, 10.0, 8.4);
    let base = g.level(f, 0.0, 0.0, w, d);
    g.lifted(base, |g| {
        match arcade {
            Some(k) => {
                let (slot, gh) = [(F_ARCADE, 4.2), (F_BINGO, 4.2), (F_SHOP_CHIPPY, 3.6), (F_KEBAB, 3.6)][k % 4];
                g.fac(f, slot, (w, 0.0), (0.0, 0.0), 0.0, gh, false);
                g.fac(f, F_SHOP_UP_A, (w, 0.0), (0.0, 0.0), gh, h, false);
            }
            None => g.fac(f, if flip { F_GUEST_A } else { F_GUEST_B }, (w, 0.0), (0.0, 0.0), 0.0, h, flip),
        }
        g.fac(f, F_SHOP_UP_B, (0.0, d), (w, d), 5.4, h, false);
        g.wall(f, T_BRICK, (0.0, d), (w, d), 0.0, 5.4);
        g.wall(f, T_BRICK, (0.0, 0.0), (0.0, d), 0.0, h);
        g.wall(f, T_BRICK, (w, d), (w, 0.0), 0.0, h);
        g.gable_roof(f, T_SLATE, T_BRICK, 0.0, 0.0, w, d, h, 3.0, 0.3);
        if flip {
            g.chimney(f, 0.8, 4.0, h + 2.0, h + 4.2, T_BRICK);
        }
        g.coll(f, 0.0, 0.0, w, d, h + 3.0, true);
    });
}

/// How far back (local z, from the front) the walled yard behind a plot's building runs, if it
/// has one: a terraced house's or cottage's (the back wall at 14 m, `terrace_row`), or a shop's
/// with room for one.
pub(super) fn yard_back(p: &roads::Plot) -> Option<f32> {
    match p.kind {
        PlotKind::Terrace | PlotKind::Cottage => Some(14.0),
        PlotKind::Shop if p.d > 13.0 => Some(p.d - 0.2),
        _ => None,
    }
}

/// The plots on either side of plot `i` in its row, standing square with it: the one whose
/// front corner meets its left end (local x = 0) and the one at its right end (local x = w).
/// Back yards use them to share one wall between two neighbours, and to close the end of a row.
pub(super) fn row_neighbours(n: &Net, i: u32) -> (Option<&roads::Plot>, Option<&roads::Plot>) {
    let p = &n.plots[i as usize];
    let c = p.corners();
    // (corners 1 and 0 are the front ends at local x = 0 and x = w)
    let (l, r) = (c[1], c[0]);
    let (mut left, mut right) = (None, None);
    for k in n.plots_in(p.x - 50.0, p.z - 50.0, p.x + 50.0, p.z + 50.0) {
        let o = &n.plots[k as usize];
        if k == i || o.nx * p.nx + o.nz * p.nz < 0.995 {
            continue;
        }
        let oc = o.corners();
        if dist(oc[0], l) < 0.3 {
            left = Some(o);
        }
        if dist(oc[1], r) < 0.3 {
            right = Some(o);
        }
    }
    (left, right)
}

/// What `terrace_row` and the shop yard need from the neighbours: how far back this plot's
/// left yard wall must run (to the back of the deeper of the two yards it divides), and
/// whether the plot must close its own right side (no yard beside it to do so).
pub(super) fn yard_ends(n: &Net, i: u32, back: f32) -> (f32, bool) {
    let (l, r) = row_neighbours(n, i);
    (l.and_then(yard_back).map_or(back, |b| b.max(back)), r.and_then(yard_back).is_none())
}

/// The shop front of a one-bay shop plot: the next of its row's list (`shopfronts::shop_list`:
/// the High Street's, the town centre's and Kiln Garth's, or the estates') after its left-hand
/// neighbour's, counted from the first shop of its row (`row_neighbours`), where the list starts
/// at a point of the row's own, so that a High Street of single shops never puts the same front
/// twice side by side (each drew its own at random, and the bus station parade read KEBAB KING,
/// KEBAB KING).
/// (A shop's left-hand neighbour is any shop plot facing the same way whose front's right-hand
/// end is within a couple of metres of this one's left-hand end: rows where the plots' corners
/// do not quite meet, at a bend or a short gap, were counted as two rows, each started at a
/// point of its own, and could put the same front twice side by side, V43.)
pub(super) fn row_shop(n: &Net, i: u32) -> usize {
    let left_shop = |i: u32| -> Option<u32> {
        let p = &n.plots[i as usize];
        let l = p.corners()[1];
        n.plots_in(p.x - 50.0, p.z - 50.0, p.x + 50.0, p.z + 50.0)
            .into_iter()
            .filter(|&k| k != i && n.plots[k as usize].kind == PlotKind::Shop && n.plots[k as usize].nx * p.nx + n.plots[k as usize].nz * p.nz > 0.95)
            .map(|k| (k, dist(n.plots[k as usize].corners()[0], l)))
            .filter(|(_, d)| *d < 2.5)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    };
    let (mut first, mut along) = (i, 0usize);
    while along < 64 {
        let Some(l) = left_shop(first) else { break };
        first = l;
        along += 1;
    }
    let p = &n.plots[first as usize];
    let road = n.names.get(n.edges[p.edge as usize].name as usize).map_or("", |s| s.as_str());
    let list = super::shopfronts::shop_list(road, n.layout.districts.get(p.district as usize));
    list[(along + hash(n.plot_key(first), 41, 6) as usize) % list.len()]
}

pub(super) fn build_plot(g: &mut Gen, n: &Net, i: u32) {
    let p = &n.plots[i as usize];
    g.rng = Rng(hash(n.plot_key(i), 77, 5));
    let (ez, ex) = ((p.nx, p.nz), (p.nz, -p.nx));
    // the frame's origin at the left end of the frontage, `inset` metres back from the pavement
    let frame = |inset: f32| F::free(p.x - ex.0 * p.w * 0.5 + ez.0 * inset, p.z - ex.1 * p.w * 0.5 + ez.1 * inset, ex.0, ex.1);
    let he = hash(n.ekey(p.edge), 3, 78);
    match p.kind {
        PlotKind::Terrace | PlotKind::Cottage => {
            let garden = terrace_garden(n, i);
            if garden > 0.0 {
                // a little front garden to the path: a low wall with a gap for the gate, the
                // wall between it and the next, grass and a flagged path to the door
                let f = frame(0.0);
                let gate = if n.plot_key(i) % 2 == 0 { (3.3, 4.3) } else { (0.5, 1.5) };
                g.boundary(&f, 0, 0.0, 0.15, gate.0, 0.15, true);
                g.boundary(&f, 0, gate.1, 0.15, 4.8, 0.15, true);
                g.boundary(&f, 0, 0.11, 0.15, 0.11, garden, true);
                g.top(&f, T_GRASS, 0.25, 0.3, 4.8, garden, 0.04);
                g.top(&f, T_PAVE, gate.0, 0.25, gate.1, garden, 0.06);
            }
            // (yard_ends measures from the plot's front; the row's frame starts behind the garden)
            let (left_to, close) = yard_ends(n, i, 14.0);
            g.terrace_row(&frame(garden), 1, 6.0 - garden, (left_to - garden, close))
        }
        PlotKind::Semi | PlotKind::Detached | PlotKind::Row => {
            let f = frame(5.3);
            let houses = if p.kind == PlotKind::Row { (p.w / 6.0).round() as usize } else { 2 };
            g.council_block(&f, 0.0, p.d - 5.3 - 7.5 - 0.6, houses);
            // a drive beside it, and as often as not a car on it
            if p.kind == PlotKind::Semi {
                g.top(&f, T_CONCRETE, 12.1, -5.3, 14.2, 7.4, 0.13);
                if g.rng.chance(0.3) {
                    let (px, pz) = f.p(13.15, 2.0);
                    g.c.parked.push((px, pz, f.heading()));
                }
            }
        }
        PlotKind::Garages => g.garages(&frame(0.5), 6),
        PlotKind::Shop => {
            // in the town centre two or three floors of flats over the shop, elsewhere one or
            // two; behind it a yard walled in brick with a coal house at the bottom
            let centre = n.layout.districts.get(p.district as usize).is_some_and(|d| d.pattern == Pattern::Centre);
            let uppers = if centre { 2 + (hash(n.plot_key(i), 5, 88) % 3 == 0) as usize } else { 1 + (he % 2) as usize };
            let f = frame(0.0);
            g.parade(&f, 1, uppers, Some(row_shop(n, i)), &super::shopfronts::ESTATE_SHOPS);
            if let Some(zb) = yard_back(p) {
                // the yard: its own wall on the left (to the back of the deeper of it and the
                // yard beside it), the right one the neighbour's unless it ends the row, the back
                // wall butting into both; the coal house built into the back corner against the
                // walls, under a concrete lid with felt on it, and solid
                let (left_to, right) = yard_ends(n, i, zb);
                let w = 6.0;
                let t = 0.11;
                g.top(&f, T_CONCRETE, t, 10.0, w - t, zb - t, 0.12);
                g.yard_wall(&f, (0.0, 10.0), (0.0, left_to + t), 1.9);
                if right {
                    g.yard_wall(&f, (w, 10.0), (w, zb + t), 1.9);
                }
                g.yard_wall(&f, (t, zb), (w - t, zb), 1.9);
                let (cx0, cz0, cx1, cz1) = (3.6, zb - t - 2.2, w - t, zb - t);
                let b = g.level(&f, cx0, cz0, cx1, cz1);
                g.lifted(b, |g| {
                    g.boxw(&f, T_BRICK, cx0, cz0, cx1, cz1, 0.0, 2.1);
                    g.cbox(&f, 0x8d8a82, cx0 - 0.08, cz0 - 0.08, cx1 + t, cz1 + t, 2.1, 2.2);
                    g.slab(&f, T_FELT, cx0 - 0.06, cz0 - 0.06, cx1 + t - 0.02, cz1 + t - 0.02, 2.205);
                    // its door on the yard
                    g.cbox(&f, 0x3a3530, cx0 + 0.3, cz0 - 0.02, cx0 + 1.1, cz0, 0.0, 1.85);
                    g.coll(&f, cx0, cz0, cx1, cz1, 2.2, true);
                });
            }
        }
        PlotKind::Guest => {
            let arcade = n.layout.place("Amusements").filter(|a| (a.x - p.x).hypot(a.z - p.z) < 70.0).map(|_| n.plot_key(i).rem_euclid(4) as usize);
            guest_house(g, &frame(0.0), p.run % 2 == 0, arcade);
        }
        PlotKind::Shed => g.shed(&frame(6.0), 2, 20.0, true),
        PlotKind::Flats => match flats_on(n, i) {
            Flats::Tower(floors) => g.tower(&frame(FLATS_TOWER.0).shift(FLATS_TOWER.1), floors),
            Flats::Deck(floors) => g.deck_flats(&frame(FLATS_DECK.0).shift(FLATS_DECK.1), 4, floors),
        },
        PlotKind::Place => build_site(g, n, p.place as usize),
    }
}

/// How far a terraced house stands back from its plot's front: on a footpath behind a little
/// front garden, on a street at the back of the pavement.
pub(in crate::town) fn terrace_garden(n: &Net, i: u32) -> f32 {
    let p = &n.plots[i as usize];
    if n.edges.get(p.edge as usize).is_some_and(|e| e.class == Class::Path) { 2.2 } else { 0.0 }
}

/// What stands on a plot of flats: a point block of so many floors, or a deck-access slab.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(in crate::town) enum Flats {
    Tower(usize),
    Deck(usize),
}

/// (set back from the pavement, moved along the frontage) of a point block and of a deck-access
/// slab on their plot, as `build_plot` places them and `far_tile` stands in for them.
pub(in crate::town) const FLATS_TOWER: (f32, f32) = (8.0, 3.0);
pub(in crate::town) const FLATS_DECK: (f32, f32) = (10.0, 1.0);

/// Which flats a plot of flats has (by hash, so the tile and its far stand-in agree).
pub(in crate::town) fn flats_on(n: &Net, i: u32) -> Flats {
    let he = hash(n.ekey(n.plots[i as usize].edge), 3, 78);
    if he % 5 < 3 {
        Flats::Tower(9 + (hash(n.plot_key(i), 1, 79) % 8) as usize)
    } else {
        Flats::Deck(3 + (he % 2) as usize)
    }
}

impl F {
    /// The same frame moved `dx` along its front.
    pub(in crate::town) fn shift(&self, dx: f32) -> F {
        let (ox, oz) = self.p(dx, 0.0);
        F { ox, oz, ..*self }
    }
}
