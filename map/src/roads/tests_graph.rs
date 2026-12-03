//! Tests of the town built on the graph:
//! `cargo test -p chore_map --release graph_ -- --nocapture`
use crate::footing::{self, Asker, Hint};
use super::*;
use std::collections::HashMap;

#[test]
fn graph_tiles_build() {
    let n = net();
    let t = std::time::Instant::now();
    let (mut tiles, mut tris, mut solid, mut worst) = (0, 0usize, 0usize, 0.0f32);
    for cj in -22..14 {
        for ci in -24..7 {
            let t1 = std::time::Instant::now();
            ground::cache(ci, cj);
            let (cell, parts) = crate::town::gen_cell(ci, cj);
            worst = worst.max(t1.elapsed().as_secs_f32() * 1000.0);
            tiles += 1;
            tris += parts.tex.iter().map(|g| g.1.t.len()).sum::<usize>() + parts.solid.t.len();
            solid += cell.colliders.len() + cell.obbs.len();
            let (x0, z0) = (crate::grid::road_x(ci), crate::grid::road_z(cj));
            for c in &cell.obbs {
                assert!(c.cx >= x0 && c.cx < x0 + 80.0 && c.cz >= z0 && c.cz < z0 + 80.0);
            }
            if x0 + 80.0 < n.layout.shore(z0 + 40.0) {
                assert!(!parts.is_empty(), "tile {ci},{cj} is empty");
            }
            ground::uncache(ci, cj);
        }
    }
    let ms = t.elapsed().as_secs_f32() * 1000.0;
    println!("{tiles} tiles in {:.0} ms ({:.2} ms each, the slowest {:.1}), {} triangles and {} solid things a tile", ms, ms / tiles as f32, worst, tris / tiles, solid / tiles);
    assert!(solid > 20_000);
}

#[test]
fn graph_roads_are_level_across_and_not_too_steep() {
    let (n, g) = (net(), ground::ground());
    let mut steepest: HashMap<Class, (f32, P)> = HashMap::new();
    for (i, e) in n.edges.iter().enumerate() {
        let ys = &g.ys[i];
        for k in 1..ys.len() {
            let slope = (ys[k] - ys[k - 1]).abs() / (e.cum[k] - e.cum[k - 1]).max(0.5);
            let w = steepest.entry(e.class).or_insert((0.0, e.pts[k]));
            if slope > w.0 {
                *w = (slope, e.pts[k]);
            }
        }
        // camber-free: the ground at either kerb is at the centre line's height
        let s = e.ta + (e.len - e.ta - e.tb) * 0.5;
        // (not on a deck or where the road eases onto one: the ground there is the land under it)
        let decked = g.decks.iter().any(|d| d.e == i as u32 && (s - d.s).abs() < d.half + 60.0);
        if e.len - e.ta - e.tb > 30.0 && i % 7 == 0 && !decked {
            let (p, d) = e.at(s);
            let y = g.profile(n, i as u32, s);
            for side in [-1.0f32, 1.0] {
                let q = add(p, mul(left(d), side * e.class.half()));
                let h = crate::world::ground_y(q[0], q[1]);
                assert!((h - y).abs() < 0.12, "{} at {:.0},{:.0}: the kerb is {:.2} m off the centre line", n.name(i as u32), q[0], q[1], h - y);
            }
        }
    }
    for c in Class::ALL {
        if let Some((s, p)) = steepest.get(&c) {
            println!("{:8} steepest {:4.1}% at {:.0},{:.0}", c.key(), s * 100.0, p[0], p[1]);
        }
    }
    for c in [Class::Dual, Class::A, Class::Main, Class::Street, Class::Estate, Class::Terrace] {
        assert!(steepest.get(&c).map_or(true, |s| s.0 < 0.16), "{:?} is steeper than 16%", c);
    }
    // the same height whether or not the tile's lattice has been worked out
    let (x, z) = (-83.3, 17.7);
    let a = crate::world::ground_y(x, z);
    ground::cache(1, 3);
    let b = crate::world::ground_y(x, z);
    ground::uncache(1, 3);
    assert!((a - b).abs() < 1e-4);
    // walking surfaces: the carriageway's skin of tarmac, 4 cm over the road's line, and the
    // pavement a kerb above it (as the tile lays them)
    let h = n.nearest(-80.0, 30.0, 10.0).unwrap();
    let (p, d) = n.edges[h.edge as usize].at(h.s);
    let q = add(p, mul(left(d), Class::Street.half() + 1.0));
    let (road, pave) = (footing::at(p[0], p[1], Asker::Feet, Hint::NONE).y, footing::at(q[0], q[1], Asker::Feet, Hint::NONE).y);
    assert!((road - g.profile(n, h.edge, h.s) - 0.04).abs() < 2e-3, "the carriageway stood on {:.3} over the road's line", road - g.profile(n, h.edge, h.s));
    assert!((pave - road - crate::world::PAVE_Y).abs() < 2e-3, "the pavement stood on {:.3} over the carriageway", pave - road);
}

#[test]
fn graph_the_bypass_goes_over_langrigg_road_on_a_bridge() {
    let (n, g) = (net(), ground::ground());
    for d in &g.decks {
        println!("deck on {} at {:.0},{:.0}: span {:.0} m, {:.1} m over {:.1}", n.name(d.e), d.at[0], d.at[1], d.half * 2.0, g.profile(n, d.e, d.s), d.under_y);
    }
    let d = g.decks.iter().find(|d| dist(d.at, [-905.0, 545.0]) < 40.0).expect("no bridge where the bypass crosses Langrigg Road");
    assert_eq!(n.edges[d.e as usize].class, Class::Dual);
    let deck = g.profile(n, d.e, d.s);
    for ds in [-170.0f32, -60.0, 0.0, 170.0] {
        for fwd in [true, false] {
            let (p, h) = n.lane(d.e, d.s + ds, fwd);
            println!("bypass lane {fwd} at {ds}: {:.1},{:.1} heading {:.3}", p[0], p[1], h);
        }
    }
    // the deck clears the road under it, which runs on at its own level
    let below = crate::world::ground_y(d.at[0], d.at[1]);
    assert!(deck - below > ground::DECK_CLEAR - 0.8, "deck {deck:.1} over road {below:.1}");
    assert!((below - d.under_y).abs() < 1.0, "the road under is at {below:.1}, its profile {:.1}", d.under_y);
    // and runs on at its own level right through and out from under it, to the back of its
    // pavements: the embankments stop at the abutments and do not come out over it
    for t in [-40.0f32, -25.0, -14.0, -6.0, 0.0, 6.0, 14.0, 25.0, 40.0] {
        let p = add(d.at, mul(d.under_dir, t));
        let h = n.nearest_where(p[0], p[1], 8.0, |k, _| k != d.e).expect("no road under the bridge");
        let (q, dir) = n.edges[h.edge as usize].at(h.s);
        let c = n.edges[h.edge as usize].class;
        for o in [-c.corridor(), 0.0, c.corridor()] {
            let r = add(q, mul(left(dir), o));
            let (y, want) = (crate::world::ground_y(r[0], r[1]), g.profile(n, h.edge, h.s));
            assert!((y - want).abs() < 0.3, "the ground {t} m along the road under the bridge, {o:.1} m across, is {:.2} off the road", y - want);
        }
    }
    // a car on the deck is held to it; one under it stays on the road; the embankment either
    // side leads up to the deck's height
    assert!((footing::at(d.at[0], d.at[1], Asker::Wheel, Hint::on(footing::Level::Upper)).y - deck).abs() < 0.3);
    // (on the road below as it is drawn: a skin over the ground)
    assert!((footing::at(d.at[0], d.at[1], Asker::Wheel, Hint::NONE).y - below).abs() < 0.06);
    let (p, _) = n.edges[d.e as usize].at(d.s + d.half + 10.0);
    assert!((crate::world::ground_y(p[0], p[1]) - g.profile(n, d.e, d.s + d.half + 10.0)).abs() < 0.8, "the embankment is not at the road's height");
    use crate::footing::Level;
    assert_eq!(footing::at(d.at[0], d.at[1], Asker::Wheel, Hint::was(Level::Ground, deck - 0.2)).level, Level::Upper);
    assert_eq!(footing::at(d.at[0], d.at[1], Asker::Wheel, Hint::was(Level::Ground, below + 0.1)).level, Level::Ground);
    // and the bypass goes over the railway too
    assert!(g.decks.iter().any(|d| n.layout.rail.iter().any(|r| r.pts.iter().any(|q| dist(*q, d.at) < 6.0))));
}

/// Houses to the hectare in each district of houses, how deep their plots are and how much of
/// the frontage is built on (`cargo test -p chore_map --release estate_density -- --nocapture`
/// prints the table). The area is the district's own land: its outline less the open spaces and
/// the sites of named places inside it (a school and its field are not housing land), roads
/// included. A council estate between the wars was built at about 30 to the hectare; ours must
/// reach 24.
#[test]
fn estate_density() {
    use super::layout::{Land, Pattern, PlotKind};
    let n = net();
    let mut thin = String::new();
    for (di, d) in n.layout.districts.iter().enumerate() {
        let (mut houses, mut plots, mut depth) = (0usize, 0usize, 0.0f32);
        for p in n.plots.iter().filter(|p| p.district as usize == di) {
            let h = match p.kind {
                PlotKind::Semi => 2,
                PlotKind::Row => (p.w / 6.0).round() as usize,
                PlotKind::Detached | PlotKind::Cottage | PlotKind::Terrace => 1,
                _ => 0,
            };
            if h > 0 {
                houses += h;
                plots += 1;
                depth += p.d;
            }
        }
        let gross = poly_area(&d.poly).abs() / 10_000.0;
        // the district's own land, on a 4 m lattice
        let mut cells = 0usize;
        let (mut x, step) = (d.bb.0, 4.0f32);
        while x < d.bb.2 {
            let mut z = d.bb.1;
            while z < d.bb.3 {
                let p = [x + 2.0, z + 2.0];
                if n.layout.land(p) == Land::District(di as u16) && !n.layout.places.iter().any(|pl| pl.half > 0.0 && poly_contains(&layout::site_corners(pl), p)) {
                    cells += 1;
                }
                z += step;
            }
            x += step;
        }
        let ha = cells as f32 * step * step / 10_000.0;
        // how much road the district has, and how much of its two frontages is built on
        let (mut road, mut front) = (0.0f32, 0.0f32);
        for e in n.edges.iter().filter(|e| !matches!(e.class, Class::Alley | Class::Path | Class::Track | Class::Dual)) {
            for w in e.pts.windows(2) {
                if d.contains(lerp(w[0], w[1], 0.5)) {
                    road += dist(w[0], w[1]);
                }
            }
        }
        for p in n.plots.iter().filter(|p| p.district as usize == di) {
            front += p.w;
        }
        let per = houses as f32 / ha.max(0.01);
        println!(
            "{:24} {:9?} {:5.1} ha ({:5.1} gross) {:5} houses {:5.1} to the hectare ({:4.1} gross), plots {:4.1} m deep; {:5.0} m of road ({:3.0} m/ha), {:2.0}% of its frontage built on",
            d.name, d.pattern, ha, gross, houses, per, houses as f32 / gross, depth / plots.max(1) as f32, road,
            road / ha.max(0.01), 100.0 * front / (2.0 * road).max(1.0)
        );
        if matches!(d.pattern, Pattern::Estate | Pattern::Avenues) && per < 24.0 {
            thin += &format!("{} ({:?}, {:.1} ha) has {:.1} houses to the hectare; ", d.name, d.pattern, ha, per);
        }
    }
    assert!(thin.is_empty(), "council estates under 24 houses to the hectare: {thin}");
}
