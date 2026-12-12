//! The footing's guard: every asker's answer, sampled over the whole map, against the answer
//! written out the long way (`was`: how each was composed from the map's surfaces before there
//! were providers, one function per asker). The surfaces themselves are held to what is drawn by
//! their own guards (`town::graph::tests::feet_stand_on_the_roads_as_they_are_drawn`,
//! `wheels::wheels_stand_on_the_roads_as_they_are_drawn`, the pier's, the spire's, the sites');
//! this one holds the stacks: which surface counts for whom, in what order, and that the kept
//! answers are the answers.
use super::*;
use crate::grid::{cell_of, road_x, road_z, CELL};
use crate::math::hash;
use std::time::Instant;

/// Each asker's answer the long way.
mod was {
    use super::super::site_rise;
    use crate::roads::{ground, Surface};
    use crate::town;
    use crate::world::{self, World, PAVE_Y};
    use nalgebra::Vector3;

    pub fn ground_y(x: f32, z: f32) -> f32 {
        ground::height(x, z)
    }

    /// The pier's deck, for one who was at `was_y` (minus infinity: not known): not for one
    /// well under it, where there is room under it.
    pub fn pier(x: f32, z: f32, was_y: f32) -> Option<f32> {
        town::pier_deck(x, z).filter(|deck| was_y == f32::NEG_INFINITY || was_y >= deck - 1.5 || ground_y(x, z) >= deck - 1.5)
    }

    pub fn floor_y(x: f32, z: f32) -> f32 {
        floor_from(x, z, f32::NEG_INFINITY)
    }

    pub fn floor_from(x: f32, z: f32, was_y: f32) -> f32 {
        pier(x, z, was_y).or_else(|| under(x, z, was_y)).unwrap_or_else(|| ground_y(x, z))
    }

    /// The land under a viaduct's deck, for one who was under it.
    pub fn under(x: f32, z: f32, was_y: f32) -> Option<f32> {
        let deck = ground::viaduct_y(x, z)?;
        let land = ground::land(x, z);
        (was_y != f32::NEG_INFINITY && was_y < deck - 0.5 && land < deck - 0.5).then_some(land)
    }

    pub fn road_y(x: f32, z: f32, upper: bool, was_y: f32) -> f32 {
        if upper {
            if let Some(y) = ground::deck_y(x, z) {
                return y + town::ROAD_SKIN;
            }
        }
        if let Some(deck) = pier(x, z, was_y) {
            return deck;
        }
        let gy = drawn(x, z);
        town::wheel_top(x, z).map_or(gy, |top| top.0.max(gy))
    }

    /// What is drawn under what the roads lay at ground level, for a wheel: under a road's
    /// own bands the land; elsewhere the Front (its promenade, its sands), a site's paving or
    /// raised surface, the land.
    pub fn drawn(x: f32, z: f32) -> f32 {
        if town::wheel_top(x, z).is_some() && crate::roads::net().surface(x, z).0 != Surface::Off {
            return ground_y(x, z);
        }
        let (a, b) = world::front_range();
        if x >= 168.0 && z > a && z < b {
            return if x >= 196.0 { ground_y(x, z) } else { PAVE_Y };
        }
        let rise = site_rise(x, z);
        ground_y(x, z) + rise
    }

    /// The kerb under a wheel at ground level: what the roads draw over the carriageway's
    /// level there (and over the land, where that is the higher).
    pub fn kerb(x: f32, z: f32, was_y: f32) -> f32 {
        if pier(x, z, was_y).is_some() {
            return 0.0;
        }
        let gy = drawn(x, z);
        town::wheel_top(x, z).map_or(0.0, |(top, kerb)| (top + kerb - top.max(gy)).max(0.0))
    }

    pub fn level(x: f32, z: f32, upper: bool, was_y: f32) -> bool {
        match ground::deck_y(x, z) {
            Some(deck) => upper || was_y > deck - 2.0,
            None => false,
        }
    }

    pub fn road_normal(x: f32, z: f32, upper: bool) -> Vector3<f32> {
        const E: f32 = 1.5;
        const STEP: f32 = 0.5;
        let y = |x: f32, z: f32| road_y(x, z, upper, f32::NEG_INFINITY);
        let y0 = y(x, z);
        let slope = |lo: f32, hi: f32| {
            let (a, b) = (y0 - lo, hi - y0);
            if (a - b).abs() > STEP {
                if a.abs() < b.abs() { a / E } else { b / E }
            } else {
                (a + b) / (2.0 * E)
            }
        };
        let dx = slope(y(x - E, z), y(x + E, z));
        let dz = slope(y(x, z - E), y(x, z + E));
        Vector3::new(-dx, 1.0, -dz).normalize()
    }

    pub fn surface_y(x: f32, z: f32, was_y: f32) -> f32 {
        if let Some(deck) = pier(x, z, was_y) {
            return deck;
        }
        if let Some(land) = under(x, z, was_y) {
            return land;
        }
        let (a, b) = world::front_range();
        if x >= 168.0 && z > a && z < b {
            if x >= 196.0 {
                return ground_y(x, z);
            }
            return PAVE_Y;
        }
        let gy = ground_y(x, z);
        match town::road_top(x, z) {
            // (off every site, the slab of a house going up on the building site)
            (Surface::Off, top) => (if site_rise(x, z) > 0.0 { gy + site_rise(x, z) } else { gy.max(town::site_floor(x, z).unwrap_or(f32::MIN)) }).max(top.unwrap_or(f32::MIN)),
            (_, Some(top)) => top,
            (_, None) => gy,
        }
    }

    /// The player's footing less the vehicles and the bridges' decks: (height, 0 the floor, 1
    /// something built).
    pub fn climber(w: &World, x: f32, z: f32, reach: f32) -> (f32, u8) {
        let mut best = (floor_from(x, z, reach), 0u8);
        if let Some(t) = w.top_under(x, z, super::FOOT, reach) {
            if t > best.0 {
                best = (t, 1);
            }
        }
        for t in [town::spire_level(x, z, reach), town::site_level(x, z, reach)].into_iter().flatten() {
            if t > best.0 {
                best = (t, 1);
            }
        }
        best
    }
}

/// The worst an answer was off, and where.
#[derive(Clone, Copy, Default)]
struct Worst {
    asked: usize,
    off: f32,
    at: (f32, f32),
}

impl Worst {
    fn see(&mut self, new: f32, old: f32, x: f32, z: f32) {
        self.asked += 1;
        let d = (new - old).abs();
        if d > self.off || d.is_nan() {
            (self.off, self.at) = (if d.is_nan() { f32::INFINITY } else { d }, (x, z));
        }
    }
    fn add(&mut self, o: &Worst) {
        self.asked += o.asked;
        if o.off > self.off {
            (self.off, self.at) = (o.off, o.at);
        }
    }
}

const ASKED: [&str; 9] = ["walker", "walker up on a deck", "walker at a height", "feet", "wheel", "wheel up on a deck", "wheel's level", "wheel's normal", "wheel's kerb"];
const CLIMBER: usize = ASKED.len();
const ALL: usize = CLIMBER + 1;

#[derive(Clone, Default)]
struct Tally {
    points: usize,
    worst: [Worst; ALL],
    /// Points where the climber is now stood on a bridge's deck he can reach (he was dropped
    /// through it to the road below).
    on_decks: usize,
    /// Points on a pavement, a verge or a reservation where a kerb is under a wheel, and those
    /// of them where the wheel is not at the height feet are.
    kerbs: usize,
    kerbs_off: usize,
    kinds: std::collections::BTreeMap<String, usize>,
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        self.points += o.points;
        self.on_decks += o.on_decks;
        self.kerbs += o.kerbs;
        self.kerbs_off += o.kerbs_off;
        for (a, b) in self.worst.iter_mut().zip(&o.worst) {
            a.add(b);
        }
        for (k, n) in &o.kinds {
            *self.kinds.entry(k.clone()).or_default() += n;
        }
    }
}

/// No kerb for a wheel up on a deck.
fn deck_kerb(up: &Footing) -> bool {
    up.level == Level::Ground || up.kerb == 0.0
}

/// Every asker at a point against the long way. `w`: the tile's own solid things, for the
/// climber. `k`: the point's number (the dearer askers are asked at some points only).
fn check(t: &mut Tally, w: Option<&World>, x: f32, z: f32, k: usize) {
    t.points += 1;
    let gy = was::ground_y(x, z);
    // the floor: the land, or the pier's deck
    let floor = was::floor_y(x, z);
    t.worst[0].see(at(x, z, Asker::Walker, Hint::NONE).y, floor, x, z);
    // (a walker said to be on the upper level: on a deck where there is one, as a wheel is)
    t.worst[1].see(at(x, z, Asker::Walker, Hint::on(Level::Upper)).y, ground::deck_y(x, z).filter(|_| ground::viaduct_y(x, z).is_none()).map_or(floor, |d| d + town::ROAD_SKIN), x, z);
    // (at a known height: on the turn of the stair under it, `tp` with a height; well under
    // the pier's deck, on the sands)
    for reach in [floor + 0.25, floor + 9.0, floor + 40.0, gy + 0.1, floor - 1.4, floor - 1.6] {
        let under = was::floor_from(x, z, reach);
        let f = at(x, z, Asker::Walker, Hint::reach(reach));
        t.worst[2].see(f.y, [town::spire_level(x, z, reach), town::site_level(x, z, reach)].into_iter().flatten().fold(under, f32::max), x, z);
        assert_eq!(f.kind == Kind::Pier, was::pier(x, z, reach).is_some() && f.level == Level::Ground, "the pier at {x}, {z} from {reach}");
        t.worst[3].see(at(x, z, Asker::Feet, Hint::reach(reach)).y, was::surface_y(x, z, reach), x, z);
    }
    // (asked twice: the second answer is the kept one)
    let feet = at(x, z, Asker::Feet, Hint::NONE);
    for f in [feet, at(x, z, Asker::Feet, Hint::NONE)] {
        t.worst[3].see(f.y, was::surface_y(x, z, f32::NEG_INFINITY), x, z);
        assert_eq!(f.kind, feet.kind);
    }
    *t.kinds.entry(format!("{:?}", feet.kind)).or_default() += 1;
    assert_eq!(feet.level, Level::Ground);
    // (feet said to be on the upper level: on a deck where there is one, as a walker is)
    let up = at(x, z, Asker::Feet, Hint::on(Level::Upper));
    let deck = ground::deck_y(x, z).filter(|_| ground::viaduct_y(x, z).is_none());
    t.worst[3].see(up.y, deck.map_or(feet.y, |d| d + town::ROAD_SKIN), x, z);
    assert_eq!((up.level == Level::Upper, up.kind == Kind::Deck), (deck.is_some(), deck.is_some()));
    // a wheel: at ground level, asked twice (the second answer is the kept one): the
    // carriageway's level, and the kerb drawn on it
    let low = was::road_y(x, z, false, f32::NEG_INFINITY);
    let kerb = was::kerb(x, z, f32::NEG_INFINITY);
    for _ in 0..2 {
        let f = at(x, z, Asker::Wheel, Hint::NONE);
        t.worst[4].see(f.road(), low, x, z);
        t.worst[8].see(f.kerb, kerb, x, z);
        assert!((f.y - (low + kerb)).abs() < 1e-4, "a wheel at {x}, {z}");
        assert_eq!(f.level, Level::Ground);
    }
    // (a kerb is no higher than a kerb, and the wheel on it is on what feet are on there: the
    // top as it is drawn; but one road's pavement may run on over the edge of another's
    // carriageway, where the wheel is on the carriageway)
    assert!(kerb >= 0.0 && kerb < 0.5, "a kerb of {kerb} m at {x}, {z}");
    if kerb > 0.0 && matches!(feet.kind, Kind::Carriageway | Kind::Pavement | Kind::Verge | Kind::Median) {
        t.kerbs += 1;
        t.kerbs_off += usize::from((low + kerb - feet.y).abs() > 2e-3);
    }
    let up = at(x, z, Asker::Wheel, Hint::on(Level::Upper));
    t.worst[5].see(up.road(), was::road_y(x, z, true, f32::NEG_INFINITY), x, z);
    assert!(deck_kerb(&up), "a kerb on a deck at {x}, {z}");
    let deck = ground::deck_y(x, z);
    assert_eq!(up.level == Level::Upper, deck.is_some(), "a wheel's level at {x}, {z}");
    assert_eq!(up.kind == Kind::Deck, deck.is_some());
    // the level a vehicle is on as it comes: from under, from the embankment, from over
    for (upper, was_y) in [(false, low), (false, low + 1.0), (false, deck.unwrap_or(low) - 2.5), (false, deck.unwrap_or(low) - 1.5), (false, deck.unwrap_or(low) + 3.0), (true, low)] {
        let f = at(x, z, Asker::Wheel, Hint::was(upper.into(), was_y));
        let l = was::level(x, z, upper, was_y);
        assert_eq!(f.level == Level::Upper, l, "a wheel's level at {x}, {z} from {was_y} (upper {upper})");
        t.worst[6].see(f.road(), was::road_y(x, z, l, was_y), x, z);
        t.worst[8].see(f.kerb, if l { 0.0 } else { was::kerb(x, z, was_y) }, x, z);
    }
    if k % 8 == 0 {
        for upper in [false, true] {
            let (a, b) = (at(x, z, Asker::Wheel, Hint::on(upper.into())).normal(), was::road_normal(x, z, upper));
            t.worst[7].see((a - b).norm(), 0.0, x, z);
        }
    }
    if let Some(w) = w {
        for reach in [floor + 0.25, floor + 1.3, floor + 4.0, floor + 40.0, f32::INFINITY] {
            let f = at(x, z, Asker::Climber(w), Hint::reach(reach));
            let (mut y, mut built) = was::climber(w, x, z, reach);
            if let Some(d) = deck.map(|d| d + town::ROAD_SKIN).filter(|d| *d <= reach && *d > y && ground::viaduct_y(x, z).is_none()) {
                (y, built) = (d, 1);
                t.on_decks += 1;
                assert_eq!(f.kind, Kind::Deck);
            }
            t.worst[CLIMBER].see(f.y, y, x, z);
            assert_eq!(f.level == Level::Upper, built == 1, "the climber's level at {x}, {z} under {reach}");
        }
    }
}

/// Samples every tile the road network reaches (its junctions' bounds and a tile more): the
/// tiles with a road in them at points `town` metres apart, the open country's `country` apart,
/// each point moved about its square by a hash; and closely the places where surfaces stack or
/// stand off the land: the pier, the spire, every bridge's deck, every site that lays a raised
/// surface. `solids`: the climber is asked too, in a world of each tile's own solid things, in
/// every `solids`th tile with a road in it.
fn sample(town: f32, country: f32, solids: usize) -> Tally {
    let mut total = Tally::default();
    for t in sweep(town, country, solids, check) {
        total.add(&t);
    }
    total
}

/// `sample`'s points, each shown to `visit` with what it has gathered for the tile (or the
/// close places) the point is in: what was gathered, in the order of the tiles and then the
/// close places together, the same from run to run.
fn sweep<T: Default + Send>(town: f32, country: f32, solids: usize, visit: fn(&mut T, Option<&World>, f32, f32, usize)) -> Vec<T> {
    let n = crate::roads::net();
    let (x0, z0, x1, z1) = n.nodes.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, nd| (b.0.min(nd.x), b.1.min(nd.z), b.2.max(nd.x), b.3.max(nd.z)));
    let (c0, c1) = (cell_of(x0 - CELL, z0 - CELL), cell_of(x1.max(crate::town::PIER_END) + CELL, z1 + CELL));
    let tiles: Vec<(i32, i32)> = (c0.1..=c1.1).flat_map(|cj| (c0.0..=c1.0).map(move |ci| (ci, cj))).collect();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut total: Vec<T> = vec![];
    // (the network, the ground and the junctions' tops are made once, here)
    let _ = at(0.0, 0.0, Asker::Feet, Hint::NONE);
    std::thread::scope(|s| {
        let hs: Vec<_> = (0..threads)
            .map(|_| {
                s.spawn(|| {
                    let mut done: Vec<(usize, T)> = vec![];
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(&(ci, cj)) = tiles.get(i) else { break };
                        let mut t = T::default();
                        let (tx, tz) = (road_x(ci), road_z(cj));
                        ground::cache(ci, cj);
                        let roads = !n.edges_in(tx, tz, tx + CELL, tz + CELL).is_empty();
                        let world = (roads && solids > 0 && hash(ci, cj, 77) as usize % solids == 0).then(|| {
                            let mut w = World::default();
                            w.cells.insert((ci, cj), crate::town::gen_cell(ci, cj).0);
                            w
                        });
                        let step = if roads { town } else { country };
                        let m = (CELL / step).round() as i32;
                        for b in 0..m {
                            for a in 0..m {
                                let j = |s: u32| (hash(ci * 131 + a, cj * 137 + b, s) % 1000) as f32 / 1000.0;
                                visit(&mut t, world.as_ref(), tx + (a as f32 + j(1)) * step, tz + (b as f32 + j(2)) * step, (b * m + a) as usize);
                            }
                        }
                        ground::uncache(ci, cj);
                        done.push((i, t));
                    }
                    done
                })
            })
            .collect();
        let mut all: Vec<(usize, T)> = hs.into_iter().flat_map(|h| h.join().unwrap()).collect();
        all.sort_by_key(|d| d.0);
        total.extend(all.into_iter().map(|d| d.1));
    });
    // closely, where surfaces stack or stand off the land
    let close = |t: &mut T, cx: f32, cz: f32, hx: f32, hz: f32, step: f32, solid: bool| {
        let (a, b) = (cell_of(cx - hx, cz - hz), cell_of(cx + hx, cz + hz));
        let mut w = World::default();
        for cj in a.1..=b.1 {
            for ci in a.0..=b.0 {
                ground::cache(ci, cj);
                if solid {
                    w.cells.insert((ci, cj), crate::town::gen_cell(ci, cj).0);
                }
            }
        }
        let (mut z, mut k) = (cz - hz, 0);
        while z <= cz + hz {
            let mut x = cx - hx;
            while x <= cx + hx {
                visit(t, solid.then_some(&w), x, z, k);
                k += 1;
                x += step;
            }
            z += step;
        }
        for cj in a.1..=b.1 {
            for ci in a.0..=b.0 {
                ground::uncache(ci, cj);
            }
        }
    };
    let mut t = T::default();
    if let Some(pz) = crate::town::pier_z() {
        let mid = (150.0 + crate::town::PIER_END + 6.0) * 0.5;
        close(&mut t, mid, pz, mid - 150.0, 16.0, 0.37, true);
    }
    for p in n.layout.places.iter() {
        if p.kind == "spire" {
            close(&mut t, p.x, p.z, 7.0, 7.0, 0.11, true);
        } else if p.half > 0.0 && !crate::roads::sites::site(&p.kind).raised.is_empty() {
            close(&mut t, p.x, p.z, p.half * 1.5, p.half * 1.5, 0.53, false);
        }
    }
    for d in &ground::ground().decks {
        close(&mut t, d.at[0], d.at[1], 45.0, 45.0, 0.61, false);
    }
    total.push(t);
    total
}

fn report(t: &Tally) -> String {
    let mut s = format!("{} points\n", t.points);
    for (i, w) in t.worst.iter().enumerate() {
        s += &format!("  {:<20} {:>10} answers, worst {:.6} m off at ({:.2}, {:.2})\n", ASKED.get(i).copied().unwrap_or("climber"), w.asked, w.off, w.at.0, w.at.1);
    }
    s += &format!("  the climber stood on a bridge's deck he could reach: {} answers\n  what feet were on: {:?}\n", t.on_decks, t.kinds);
    s += &format!("  a kerb under a wheel on a pavement, a verge or a reservation: {} points, the wheel off where feet are at {}\n", t.kerbs, t.kerbs_off);
    s
}

fn hold(t: &Tally) {
    println!("{}", report(t));
    for (i, w) in t.worst.iter().enumerate() {
        assert!(w.off < 1e-3, "{}: {:.4} m off at ({:.2}, {:.2})\n{}", ASKED.get(i).copied().unwrap_or("climber"), w.off, w.at.0, w.at.1, report(t));
    }
    // every kind of surface was met
    for k in ["Ground", "Sand", "Carriageway", "Median", "Verge", "Pavement", "Paving", "Raised", "Promenade", "Pier"] {
        assert!(t.kinds.get(k).copied().unwrap_or(0) > 0, "no point on {k}\n{}", report(t));
    }
    assert!(t.on_decks > 0, "nowhere was the climber on a bridge's deck");
    // a wheel up a kerb is where feet are, but at a few places where two roads lie far apart
    assert!(t.kerbs > 1000 && t.kerbs_off * 50 < t.kerbs, "a wheel on a kerb is off what is drawn at {} of {} points", t.kerbs_off, t.kerbs);
}

/// Everyone stands where the surfaces put him: over every tile the roads reach, every asker's
/// answer is the long way's to a millimetre, the levels and the wheel's normal with it.
#[test]
fn every_asker_stands_where_the_surfaces_put_him() {
    hold(&sample(5.3, 21.0, 24));
}

/// The same, a metre apart on every tile with a road in it and 4 m apart on the rest, the
/// climber on every tile: some minutes.
#[test]
#[ignore]
fn every_asker_stands_where_the_surfaces_put_him_densely() {
    hold(&sample(1.0, 4.0, 1));
}

/// A wheel on the Front's promenade stands on its flags, where feet are, not on the land 10 cm
/// under them (the mobility scooter's race along it was drawn half sunk); where The Front's
/// pavement is drawn over the promenade's edge it is on the pavement; on the
/// sands it is on the sands. And on a named place's paving it is on the paving, as feet are.
#[test]
fn a_wheel_stands_on_the_promenade_and_a_sites_paving() {
    // (the Prom to the Pier's open stretch, its slalom, out towards the railings)
    for (x, z) in [(172.75, 125.0), (172.75, 45.0), (181.75, 30.0), (181.75, 12.0), (185.0, -200.0), (190.0, 60.0)] {
        let (w, f) = (at(x, z, Asker::Wheel, Hint::NONE), at(x, z, Asker::Feet, Hint::NONE));
        assert_eq!(f.kind, Kind::Promenade, "{x}, {z}");
        assert!((w.y - PAVE_Y).abs() < 1e-4 && w.kerb == 0.0 && w.road() == w.y && w.kind == Kind::Promenade, "a wheel at {x}, {z}: {} ({:?}), the flags {}", w.y, w.kind, f.y);
        // (within 1.5 m of The Front's pavement, its carriageway's level 6 cm under the flags tips it a degree)
        assert!(w.normal().y > 0.999, "the flags tip a wheel at {x}, {z}: {:?}", w.normal());
    }
    // (the landward side further up, where The Front's pavement is drawn over the flags' edge:
    // on the pavement, as a kerb over its carriageway's level)
    let (x, z) = (172.75, -200.0);
    let (w, top) = (at(x, z, Asker::Wheel, Hint::NONE), town::road_top(x, z).1.expect("The Front's pavement"));
    assert!(top > PAVE_Y && (w.y - top).abs() < 1e-4 && w.kerb > 0.0, "a wheel at {x}, {z}: {} on {}, the pavement {top}", w.road(), w.y);
    let (x, z) = (230.0, 60.0);
    assert_eq!(at(x, z, Asker::Wheel, Hint::NONE).kind, Kind::Sand);
    assert_eq!(at(x, z, Asker::Wheel, Hint::NONE).y, at(x, z, Asker::Feet, Hint::NONE).y);
    // a paved site, off the roads
    let n = crate::roads::net();
    let mut paved = 0;
    for p in n.layout.places.iter().filter(|p| p.half > 2.0 && !crate::roads::sites::site(&p.kind).unpaved) {
        let (x, z) = (p.x, p.z);
        let f = at(x, z, Asker::Feet, Hint::NONE);
        if f.kind != Kind::Paving || town::road_top(x, z).1.is_some() || town::wheel_top(x, z).is_some() {
            continue;
        }
        paved += 1;
        let w = at(x, z, Asker::Wheel, Hint::NONE);
        assert!((w.y - f.y).abs() < 1e-4 && w.kind == Kind::Paving, "a wheel on {}'s paving at {x}, {z}: {} against {}", p.kind, w.y, f.y);
    }
    assert!(paved > 5, "only {paved} paved sites to stand on");
}

/// The stacks end on the land, and name what they are: a new provider is added to the stacks
/// of whoever may stand on it.
#[test]
fn every_stack_ends_on_the_land() {
    let w = World::default();
    for who in [Asker::Walker, Asker::Feet, Asker::Climber(&w), Asker::Wheel] {
        let s = stack(who);
        assert!(matches!(s.last().map(|p| p.name), Some("land" | "wheels at ground level" | "feet")));
        assert!(s.iter().all(|p| !p.name.is_empty()));
    }
}

/// On foot on a bridge: the player on the deck of the bypass's bridge stands on the deck, with
/// the road he crosses under him; under it he stands on that road.
#[test]
fn the_climber_stands_on_a_bridges_deck() {
    let w = World::default();
    let decks = &ground::ground().decks;
    let mut bridges = 0;
    for d in decks {
        let (x, z) = (d.at[0], d.at[1]);
        let deck = ground::deck_y(x, z).expect("a deck at its own middle") + town::ROAD_SKIN;
        let under = at(x, z, Asker::Walker, Hint::NONE).y;
        if ground::viaduct_y(x, z).is_some() {
            // (a viaduct's deck is the ground there: he stands on it as on any road)
            let on = at(x, z, Asker::Climber(&w), Hint::reach(deck + 0.25));
            assert_eq!((on.y, on.level), (under, Level::Ground));
            continue;
        }
        bridges += 1;
        assert!(deck - under > 4.0, "the deck at {x:.1}, {z:.1} is {:.2} over what is under it", deck - under);
        let on = at(x, z, Asker::Climber(&w), Hint::reach(deck + 0.25));
        assert_eq!((on.y, on.kind, on.level), (deck, Kind::Deck, Level::Upper));
        let below = at(x, z, Asker::Climber(&w), Hint::reach(under + 0.25));
        assert_eq!((below.y, below.level), (under, Level::Ground));
        // and a wheel on the same deck is at the same height
        assert_eq!(at(x, z, Asker::Wheel, Hint::on(Level::Upper)).y, deck);
    }
    assert!(bridges >= 2, "the bypass's bridges over Langrigg Road and the railway");
}

/// Where the askers part: over the tiles with a road in them, how often and how far two askers
/// stand at different heights at the same point, by what feet are on there. Prints only
/// (`-- --ignored --nocapture`): these are the differences the simulation lives with (people
/// simulated on the land and drawn on the roads' tops), to look at before making two askers
/// one.
#[test]
#[ignore]
fn how_the_askers_differ() {
    let n = crate::roads::net();
    let (x0, z0, x1, z1) = n.nodes.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, nd| (b.0.min(nd.x), b.1.min(nd.z), b.2.max(nd.x), b.3.max(nd.z)));
    let (c0, c1) = (cell_of(x0 - CELL, z0 - CELL), cell_of(x1.max(crate::town::PIER_END) + CELL, z1 + CELL));
    const PAIRS: [&str; 4] = ["feet over walker", "wheel over walker", "wheel over feet", "wheel's kerb"];
    // by (pair, kind): points, points more than a centimetre apart, the most below, the most above, where
    let mut seen: std::collections::BTreeMap<(usize, String), (usize, usize, f32, f32, (f32, f32))> = Default::default();
    for cj in c0.1..=c1.1 {
        for ci in c0.0..=c1.0 {
            let (tx, tz) = (road_x(ci), road_z(cj));
            if n.edges_in(tx, tz, tx + CELL, tz + CELL).is_empty() {
                continue;
            }
            ground::cache(ci, cj);
            for b in 0..27 {
                for a in 0..27 {
                    let j = |s: u32| (hash(ci * 131 + a, cj * 137 + b, s) % 1000) as f32 / 1000.0;
                    let (x, z) = (tx + (a as f32 + j(1)) * 2.96, tz + (b as f32 + j(2)) * 2.96);
                    let y = |who: Asker<'static>| at(x, z, who, Hint::NONE);
                    let (walker, feet, wheel, kerb) = (y(Asker::Walker).y, y(Asker::Feet), y(Asker::Wheel).y, y(Asker::Wheel).kerb);
                    for (k, d) in [feet.y - walker, wheel - walker, wheel - feet.y, kerb].into_iter().enumerate() {
                        let e = seen.entry((k, format!("{:?}", feet.kind))).or_insert((0, 0, 0.0, 0.0, (x, z)));
                        e.0 += 1;
                        e.1 += usize::from(d.abs() > 0.01);
                        if d < e.2 || d > e.3 {
                            e.4 = (x, z);
                        }
                        (e.2, e.3) = (e.2.min(d), e.3.max(d));
                    }
                }
            }
            ground::uncache(ci, cj);
        }
    }
    for ((k, kind), (points, apart, lo, hi, at)) in &seen {
        if *apart > 0 {
            println!("  {:<18} on {:<12} {:>8} of {:>8} points apart, from {:+.3} to {:+.3} m (the furthest at {:.1}, {:.1})", PAIRS[*k], kind, apart, points, lo, hi, at.0, at.1);
        }
    }
}

/// What a query costs, per asker, and what a frame's worth costs:
/// `cargo test -p chore_map --release footing::tests::what_a_footing_costs -- --ignored --nocapture`.
/// Each row's columns are timed turn about, and the least of twelve turns is given.
#[test]
#[ignore]
fn what_a_footing_costs() {
    let n = crate::roads::net();
    // points on and beside the town's roads: along every edge, across it
    let mut pts: Vec<(f32, f32)> = vec![];
    for (e, ed) in n.edges.iter().enumerate() {
        for (k, p) in ed.pts.iter().enumerate() {
            if p[0].abs() < 900.0 && p[1].abs() < 900.0 && hash(e as i32, k as i32, 9) % 4 == 0 {
                let o = (hash(e as i32, k as i32, 5) % 1400) as f32 / 100.0 - 7.0;
                pts.push((p[0] + o, p[1] + o * 0.3));
            }
        }
    }
    pts.truncate(4000);
    for p in &pts {
        let (ci, cj) = cell_of(p.0, p.1);
        ground::cache(ci, cj);
    }
    let w = World::default();
    type F<'a> = &'a dyn Fn(f32, f32) -> f32;
    let rows = |name: &str, pts: &[(f32, f32)], cols: &[(&str, F)]| {
        let mut best = vec![f64::MAX; cols.len()];
        let mut sum = 0.0f32;
        for _ in 0..12 {
            for (k, (_, f)) in cols.iter().enumerate() {
                let t = Instant::now();
                for p in pts {
                    sum += f(p.0, p.1);
                }
                best[k] = best[k].min(t.elapsed().as_secs_f64());
            }
        }
        let cells: Vec<String> = cols.iter().zip(&best).map(|((c, _), b)| format!("{c} {:>9.1} ns", b * 1e9 / pts.len() as f64)).collect();
        println!("  {name:<34} {}   ({sum:e})", cells.join("   "));
    };
    println!("{} points", pts.len());
    rows("walker (the floor)", &pts, &[("footing", &|x, z| at(x, z, Asker::Walker, Hint::NONE).y), ("long way", &|x, z| was::floor_y(x, z))]);
    rows("walker at a height", &pts, &[("footing", &|x, z| at(x, z, Asker::Walker, Hint::reach(50.0)).y)]);
    rows("feet", &pts, &[("footing", &|x, z| at(x, z, Asker::Feet, Hint::NONE).y), ("long way", &|x, z| was::surface_y(x, z, f32::NEG_INFINITY))]);
    rows("wheel, 240 points kept", &pts[..240], &[("footing", &|x, z| at(x, z, Asker::Wheel, Hint::NONE).y)]);
    rows("wheel, 4000 points (some kept)", &pts, &[("footing", &|x, z| at(x, z, Asker::Wheel, Hint::NONE).y), ("long way", &|x, z| was::road_y(x, z, false, f32::NEG_INFINITY))]);
    rows("wheel up on a deck, 240 points", &pts[..240], &[("footing", &|x, z| at(x, z, Asker::Wheel, Hint::on(Level::Upper)).y)]);
    rows("wheel's normal, 240 points", &pts[..240], &[("footing", &|x, z| at(x, z, Asker::Wheel, Hint::NONE).normal().y)]);
    rows("climber (no tiles made)", &pts, &[("footing", &|x, z| at(x, z, Asker::Climber(&w), Hint::reach(1e9)).y), ("long way", &|x, z| was::climber(&w, x, z, 1e9).0)]);
    // a frame's worth: 40 vehicles stood and 20 moving (each its height three times and its
    // normal, and the kerbs under its four tyres twice), 100 people stood and 50 walking drawn
    // (their feet twice), 10 bodies of 8 points, the player's footing twice
    let frame = |f: usize, mode: u8| -> f32 {
        let new = mode == 0;
        let mut sum = 0.0;
        let p = |i: usize| pts[(i * 37) % pts.len()];
        for c in 0..60 {
            let (mut x, z) = p(c);
            if c >= 40 {
                x += f as f32 * 0.21;
            }
            for _ in 0..3 {
                sum += if new { at(x, z, Asker::Wheel, Hint::NONE).y } else { was::road_y(x, z, false, f32::NEG_INFINITY) };
            }
            sum += if new { at(x, z, Asker::Wheel, Hint::NONE).normal().y } else { was::road_normal(x, z, false).y };
            for _ in 0..2 {
                for (dx, dz) in [(1.3f32, 0.7f32), (1.3, -0.7), (-1.3, 0.7), (-1.3, -0.7)] {
                    sum += if new { at(x + dx, z + dz, Asker::Wheel, Hint::NONE).kerb } else { was::kerb(x + dx, z + dz, f32::NEG_INFINITY) };
                }
            }
        }
        for h in 0..150 {
            let (mut x, z) = p(100 + h);
            if h >= 100 {
                x += f as f32 * 0.02;
            }
            for _ in 0..2 {
                sum += if new { at(x, z, Asker::Feet, Hint::NONE).y } else { was::surface_y(x, z, f32::NEG_INFINITY) };
            }
        }
        for b in 0..80 {
            let (x, z) = p(400 + b);
            sum += if new { at(x, z, Asker::Walker, Hint::NONE).y } else { was::floor_y(x, z) };
        }
        for _ in 0..2 {
            let (x, z) = p(500);
            sum += if new { at(x, z, Asker::Climber(&w), Hint::reach(1e9)).y } else { was::climber(&w, x, z, 1e9).0 };
        }
        sum
    };
    let modes = [("footing::at", 0u8), ("the long way (nothing kept)", 1)];
    let mut best = [f64::MAX; 2];
    let mut sum = 0.0;
    for round in 0..12 {
        for (k, (_, mode)) in modes.iter().enumerate() {
            let t = Instant::now();
            for f in 0..100 {
                sum += frame(round * 100 + f, *mode);
            }
            best[k] = best[k].min(t.elapsed().as_secs_f64() / 100.0);
        }
    }
    for ((name, _), b) in modes.iter().zip(best) {
        println!("  a frame's worth, {name:<30} {:>8.1} us", b * 1e6);
    }
    println!("  ({sum:e})");
}

/// What every asker is told at a point, as numbers in a fixed order (`TOLD`), for comparing one
/// commit's answers with another's over the whole map (`the_whole_map_against_another_commit`).
const TOLD: [&str; 43] = [
    "x", "z", "walker", "walker up on a deck", "camera", "body", "body under 0.25", "body under 9", "body under 40", "feet", "feet's kind", "wheel", "wheel up", "wheel up: level",
    "wheel from the road", "wheel from 1 m up", "wheel from 2.5 m under the deck", "wheel from 1.5 m under the deck", "wheel from over the deck", "wheel kept up",
    "level from the road", "level from 1 m up", "level from 2.5 m under", "level from 1.5 m under", "level from over", "level kept up",
    "wheel's normal x", "wheel's normal y", "wheel's normal z", "wheel's normal up x", "wheel's normal up y", "wheel's normal up z", "parked tyre",
    "climber under 0.25", "climber under 1.3", "climber under 4", "climber under 40", "climber", "climber's level under 0.25", "climber's level under 1.3", "climber's level under 4", "climber's level under 40", "climber's level",
];

fn tell(o: &mut Vec<f32>, w: Option<&World>, x: f32, z: f32, _k: usize) {
    let lv = |l: Level| if l == Level::Upper { 1.0 } else { 0.0 };
    let n0 = o.len();
    // (the camera and a body were askers of their own: they ask as a walker does)
    o.extend([x, z, at(x, z, Asker::Walker, Hint::NONE).y, at(x, z, Asker::Walker, Hint::on(Level::Upper)).y, at(x, z, Asker::Walker, Hint::NONE).y]);
    let floor = town::pier_deck(x, z).unwrap_or_else(|| ground::height(x, z));
    o.push(at(x, z, Asker::Walker, Hint::NONE).y);
    for reach in [floor + 0.25, floor + 9.0, floor + 40.0] {
        o.push(at(x, z, Asker::Walker, Hint::reach(reach)).y);
    }
    let feet = at(x, z, Asker::Feet, Hint::NONE);
    o.extend([feet.y, feet.kind as u8 as f32]);
    // (a wheel's answers are the carriageway's level, `road`, which is what a wheel was told
    // while every kerb was pressed flat; with its kerb it is what the parked tyre was told)
    o.push(at(x, z, Asker::Wheel, Hint::NONE).road());
    let up = at(x, z, Asker::Wheel, Hint::on(Level::Upper));
    o.extend([up.road(), lv(up.level)]);
    let low = town::wheel_top(x, z).map_or(floor, |top| top.0.max(floor));
    let deck = ground::deck_y(x, z).unwrap_or(low);
    let from = [(false, low), (false, low + 1.0), (false, deck - 2.5), (false, deck - 1.5), (false, deck + 3.0), (true, low)].map(|(upper, was_y)| at(x, z, Asker::Wheel, Hint::was(upper.into(), was_y)));
    o.extend(from.iter().map(|f| f.road()));
    o.extend(from.iter().map(|f| lv(f.level)));
    for upper in [false, true] {
        let n = at(x, z, Asker::Wheel, Hint::on(upper.into())).normal();
        o.extend([n.x, n.y, n.z]);
    }
    o.push(at(x, z, Asker::Wheel, Hint::NONE).y);
    let climbs = [floor + 0.25, floor + 1.3, floor + 4.0, floor + 40.0, f32::INFINITY].map(|reach| w.map(|w| at(x, z, Asker::Climber(w), Hint::reach(reach))));
    o.extend(climbs.iter().map(|f| f.map_or(f32::NAN, |f| f.y)));
    o.extend(climbs.iter().map(|f| f.map_or(f32::NAN, |f| lv(f.level))));
    assert_eq!(o.len() - n0, TOLD.len());
}

/// Every asker's answers over the whole map against another commit's, bit for bit: with
/// `FOOTING_DUMP=<file>` it writes this commit's (`tell`, at `sweep`'s points 2 m apart on the
/// tiles with a road, 8 m on the rest, the climber on every third, and closely on the pier, the
/// spire, the bridges and the raised sites); with `FOOTING_BASE=<file>` it reads the other's and
/// holds every answer to it but those `meant` says were meant to change, which it counts.
/// `cargo test -p chore_map --release footing::tests::the_whole_map_against_another_commit -- --ignored --nocapture`
#[test]
#[ignore]
fn the_whole_map_against_another_commit() {
    let now: Vec<f32> = sweep(2.0, 8.0, 3, tell).into_iter().flatten().collect();
    println!("{} points, {} answers", now.len() / TOLD.len(), now.len());
    if let Ok(path) = std::env::var("FOOTING_DUMP") {
        std::fs::write(&path, now.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
        println!("written to {path}");
    }
    let Ok(path) = std::env::var("FOOTING_BASE") else { return };
    let base: Vec<f32> = std::fs::read(&path).unwrap().chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    assert_eq!(base.len(), now.len(), "another sweep's points");
    // by channel: answers the same, answers meant to change (and how many did, and the most by)
    let mut seen = vec![(0usize, 0usize, 0usize, 0.0f32); TOLD.len()];
    let mut wrong: Vec<String> = vec![];
    for (a, b) in now.chunks_exact(TOLD.len()).zip(base.chunks_exact(TOLD.len())) {
        for (c, name) in TOLD.iter().enumerate() {
            if a[c].to_bits() == b[c].to_bits() || (a[c].is_nan() && b[c].is_nan()) {
                seen[c].0 += 1;
            } else if c >= 2 && meant(c, a, b) {
                seen[c].1 += 1;
                seen[c].2 += 1;
                seen[c].3 = seen[c].3.max((a[c] - b[c]).abs());
            } else {
                if wrong.len() < 40 {
                    wrong.push(format!("{name} at ({}, {}): {} was {}", b[0], b[1], a[c], b[c]));
                }
                seen[c].2 += 1;
            }
        }
    }
    for (c, name) in TOLD.iter().enumerate() {
        println!("  {name:<34} {:>9} the same, {:>8} meant to change (the most by {:.3} m), {:>6} not", seen[c].0, seen[c].1, seen[c].3, seen[c].2 - seen[c].1);
    }
    println!("  where a parked tyre and a driven wheel were told different heights, the one wheel now against the parked tyre then:");
    for (kind, (points, same, under, over)) in parted(&now, &base) {
        println!("    on {kind:<12} {points:>8} points, {same:>8} within a millimetre, the rest from {under:+.3} to {over:+.3} m");
    }
    assert!(wrong.is_empty(), "answers changed that were not meant to:\n  {}", wrong.join("\n  "));
}

/// Whether channel `c`'s answer at a point (`now`, `base`: all its answers) was meant to change
/// from the commit compared with.
fn meant(c: usize, now: &[f32], base: &[f32]) -> bool {
    let (x, z) = (now[0], now[1]);
    let told = |name: &str| TOLD.iter().position(|t| *t == name).unwrap();
    // people on the pier are on its deck, where a body was (and the camera is over it); a vehicle
    // that was well under its deck stays under it
    if town::pier_deck(x, z).is_some() {
        if ["walker", "walker up on a deck", "camera"].contains(&TOLD[c]) {
            return now[c] == base[told("body")];
        }
        if TOLD[c] == "wheel from 2.5 m under the deck" {
            return now[c] < base[c] - 1.5;
        }
        // a car left on the pier rests on its deck
        if TOLD[c] == "parked tyre" {
            return now[c] == base[told("body")];
        }
    }
    // the climber stands on the tops of solid boxes, and those of the bridges moved: a
    // viaduct's parapets are in shorter lengths that follow its bends, and each tile keeps
    // what of its neighbours' bridges stands in it (a parapet, an abutment, a wing wall)
    if TOLD[c].starts_with("climber") {
        return by_a_bridges_solids(x, z);
    }
    // a tyre left at the kerb and a wheel driven are one: where the two were told different
    // heights (a kerb the one stood on and the other pressed flat, mostly), the one wheel there
    // is now is told its own (`parted` counts how it lies to what the parked tyre was told)
    if TOLD[c] == "parked tyre" {
        return base[c] != base[told("wheel")];
    }
    false
}

/// Within a foot's reach of where the solid boxes of a bridge stand: a viaduct's or a small
/// bridge's parapets, the abutments and wing walls of a bridge over a road or the railway.
fn by_a_bridges_solids(x: f32, z: f32) -> bool {
    use crate::roads::{dot, left, sub};
    let (gr, n) = (ground::ground(), crate::roads::net());
    let off = |e: u32, max: f32| n.nearest_where(x, z, max, |k, _| k == e);
    gr.decks.iter().any(|d| {
        let c = n.edges[d.e as usize].class;
        if d.viaduct {
            return off(d.e, 14.0).is_some_and(|h| (h.s - d.s).abs() < d.half + 3.0 && h.off.abs() > c.corridor() - 1.0 && h.off.abs() < ground::viaduct_half(c) + 1.0);
        }
        // (along the line its abutments and wing walls stand on, either side of the way below)
        let p = sub([x, z], d.at);
        (dot(p, left(d.under_dir)).abs() - d.clear - 0.5).abs() < 2.0 && dot(p, d.under_dir).abs() < c.half() + c.verge() + 45.0
    }) || gr.spans.iter().any(|b| {
        let c = n.edges[b.e as usize].class;
        off(b.e, 16.0).is_some_and(|h| h.s > b.s0 - 2.0 && h.s < b.s1 + 2.0 && h.off.abs() > c.corridor() - 1.0 && h.off.abs() < ground::beck_span_half(c) + 1.0)
    })
}

/// Where a parked tyre and a driven wheel were told different heights: how the one wheel's
/// answer now lies to the parked tyre's then, by what feet are on there: (points, of them
/// within a millimetre of it, the most it is under it, the most it is over it).
fn parted(now: &[f32], base: &[f32]) -> std::collections::BTreeMap<&'static str, (usize, usize, f32, f32)> {
    const KINDS: [&str; 14] = ["Ground", "Sand", "Road", "Carriageway", "Median", "Verge", "Pavement", "Paving", "Raised", "Promenade", "Pier", "Deck", "Stair", "Top"];
    let told = |name: &str| TOLD.iter().position(|t| *t == name).unwrap();
    let (parked, wheel, kind) = (told("parked tyre"), told("wheel"), told("feet's kind"));
    let mut seen: std::collections::BTreeMap<&'static str, (usize, usize, f32, f32)> = Default::default();
    for (a, b) in now.chunks_exact(TOLD.len()).zip(base.chunks_exact(TOLD.len())) {
        if b[parked] != b[wheel] && crate::town::pier_deck(a[0], a[1]).is_none() {
            let (e, d) = (seen.entry(KINDS[b[kind] as usize]).or_default(), a[parked] - b[parked]);
            *e = (e.0 + 1, e.1 + usize::from(d.abs() < 1e-3), e.2.min(d), e.3.max(d));
        }
    }
    seen
}
