//! The race routes can be ridden on a scooter, from the first checkpoint to the last: what the
//! map lays under them, half a metre at a time, with the tiles along them built for their walls.
use super::*;
use crate::footing::{self, Asker, Hint, Kind as Foot};
use crate::grid::cell_of;
use crate::roads::{poly_contains, poly_dist};
use crate::world::World;
use std::collections::BTreeSet;
use std::sync::OnceLock;

/// The scooter's half width and a hand's breadth: how far its line keeps off anything solid.
const CLEAR: f32 = 0.35;
/// The most the ground may change between two points half a metre apart (a kerb at a crossing:
/// a step any higher is a step, a wall's foot, a bank).
const STEP: f32 = 0.2;
/// The steepest it may be over `SLOPE_OVER` metres (rise over run).
const SLOPE: f32 = 0.16;
const SLOPE_OVER: f32 = 4.0;
/// How far round a junction's rim a crossing of a carriageway may be (the mouth's dropped kerbs).
const CROSS_RIM: f32 = 3.0;
/// The open spaces and sites a route keeps out of: water, private ground, places with a gate.
const NO_GO_AREAS: &[&str] = &["basin", "docks", "quay", "prison", "newbuild", "pitch", "paddock", "pasture", "allotments", "carpark"];
const NO_GO_PLACES: &[&str] = &["scrapyard", "power", "gasworks", "warehouse", "docks", "prison", "farm", "football", "allotments", "school", "cemetery", "hide", "camp"];
/// The step between the points looked at.
const EVERY: f32 = 0.5;

/// The tiles along every route and round them, built once.
fn world() -> &'static World {
    static W: OnceLock<World> = OnceLock::new();
    W.get_or_init(|| {
        let mut tiles: BTreeSet<(i32, i32)> = BTreeSet::new();
        for k in 0..all().len() {
            for p in &laid(k).line {
                let (i, j) = cell_of(p[0], p[1]);
                for dj in -1..=1 {
                    for di in -1..=1 {
                        tiles.insert((i + di, j + dj));
                    }
                }
            }
        }
        let tiles: Vec<(i32, i32)> = tiles.into_iter().collect();
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
        let chunk = tiles.len().div_ceil(threads).max(1);
        let built: Vec<((i32, i32), crate::world::Cell)> = std::thread::scope(|s| {
            let hs: Vec<_> = tiles.chunks(chunk).map(|ch| s.spawn(move || ch.iter().map(|&(i, j)| ((i, j), crate::town::gen_cell(i, j).0)).collect::<Vec<_>>())).collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        let mut w = World::default();
        for (k, c) in built {
            w.cells.insert(k, c);
        }
        w
    })
}

/// Is this point of a carriageway one a route may cross it at: inside a junction or on its rim
/// (where the kerbs drop at the mouths), and not a dual carriageway's or a roundabout's?
fn crossing_ok(n: &Net, p: P) -> bool {
    let mut ok = false;
    n.nodes_near(p[0], p[1], 40.0, |ni| {
        let nd = &n.nodes[ni as usize];
        if ok || nd.out.len() < 3 || nd.kind == roads::NodeKind::Roundabout || nd.out.iter().any(|o| n.edges[o.0 as usize].class == Class::Dual) {
            return;
        }
        let rim = n.junction_rim(ni);
        if rim.len() >= 3 && (poly_contains(&rim, p) || poly_dist(&rim, p) < CROSS_RIM) {
            ok = true;
        }
    });
    ok
}

/// What is wrong with the ground at a point of a route, if anything.
fn fault(n: &Net, w: &World, p: P) -> Option<String> {
    let (x, z) = (p[0], p[1]);
    let wheel = footing::at(x, z, Asker::Wheel, Hint::NONE);
    let feet = footing::at(x, z, Asker::Feet, Hint::NONE);
    // (what the band is: a wheel is told only that it is on a road, feet which band)
    if matches!(feet.kind, Foot::Carriageway | Foot::Median) && !crossing_ok(n, p) {
        return Some(format!("on the carriageway of {}, not at a junction", n.nearest(x, z, 20.0).map_or("?", |h| n.name(h.edge))));
    }
    if feet.kind == Foot::Sand || wheel.kind == Foot::Sand {
        return Some("on the sands".into());
    }
    if crate::roads::ground::water_y(x, z).is_some() {
        return Some("in water".into());
    }
    if w.inside_solid(x, z, -CLEAR) {
        return Some(format!("against something solid: {}", w.solids_near(x, z, CLEAR).join("; ")));
    }
    let lay = &n.layout;
    if let Some(a) = lay.area_at(p).filter(|a| NO_GO_AREAS.contains(&lay.areas[*a].kind.as_str())) {
        return Some(format!("in {} ({})", lay.areas[a].name, lay.areas[a].kind));
    }
    for pl in lay.places.iter().filter(|pl| pl.half > 0.0 && NO_GO_PLACES.contains(&pl.kind.as_str())) {
        let (dx, dz) = (x - pl.x, z - pl.z);
        let (along, into) = (dx * -pl.face[1] + dz * pl.face[0], dx * pl.face[0] + dz * pl.face[1]);
        if along.abs() < pl.half - 1.0 && into.abs() < pl.half - 1.0 {
            return Some(format!("on the site of {}", pl.name));
        }
    }
    for k in n.plots_in(x - 40.0, z - 40.0, x + 40.0, z + 40.0) {
        if poly_contains(&n.plots[k as usize].corners(), p) {
            return Some(format!("in a private plot ({:?})", n.plots[k as usize].kind));
        }
    }
    None
}

/// A fault's kind, for running one over a stretch: its first words.
fn tag(why: &str) -> &str {
    why.split([':', '(']).next().unwrap_or(why).trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ' || c == '-')
}

/// Every route: its line unbroken, its ground rideable all along it, its checkpoints in order on
/// it. A fault is listed as the stretch it runs over (metres along) and the first thing found.
#[test]
fn every_route_can_be_ridden() {
    let n = net();
    let w = world();
    let mut bad: Vec<String> = vec![];
    for (k, c) in all().iter().enumerate() {
        let l = laid(k);
        // unbroken, and a loop closed
        for (i, s) in l.line.windows(2).enumerate() {
            if dist(s[0], s[1]) > 1.5 {
                bad.push(format!("{}: a gap of {:.1} m at {:.0} m along", c.key, dist(s[0], s[1]), l.cum[i]));
            }
        }
        if matches!(c.shape, Shape::Laps(_)) && dist(l.line[0], *l.line.last().unwrap()) > 0.01 {
            bad.push(format!("{}: the loop is not closed", c.key));
        }
        // the ground under it, in stretches of one fault
        let mut run: Option<(f32, f32, String, P)> = None;
        let mut flush = |run: &mut Option<(f32, f32, String, P)>, bad: &mut Vec<String>| {
            if let Some((a, b, why, p)) = run.take() {
                bad.push(format!("{}: {:.0}..{:.0} m along (at {:.1},{:.1}): {why}", c.key, a, b, p[0], p[1]));
            }
        };
        let mut prev_y: Option<f32> = None;
        let mut s = 0.0;
        while s <= l.len {
            let (p, _) = l.at(s);
            let y = footing::at(p[0], p[1], Asker::Wheel, Hint::NONE).y;
            let mut f = fault(n, w, p);
            if f.is_none() {
                if let Some(py) = prev_y.filter(|py| (y - py).abs() > STEP) {
                    f = Some(format!("a step of {:.2} m", y - py));
                } else if s + SLOPE_OVER <= l.len {
                    let (q, _) = l.at(s + SLOPE_OVER);
                    let y2 = footing::at(q[0], q[1], Asker::Wheel, Hint::NONE).y;
                    if ((y2 - y) / SLOPE_OVER).abs() > SLOPE {
                        f = Some(format!("a slope of 1 in {:.1}", SLOPE_OVER / (y2 - y).abs()));
                    }
                }
            }
            prev_y = Some(y);
            match (f, &mut run) {
                (Some(why), Some(r)) if tag(&r.2) == tag(&why) && s - r.1 <= EVERY * 1.5 => r.1 = s,
                (Some(why), _) => {
                    flush(&mut run, &mut bad);
                    run = Some((s, s, why, p));
                }
                (None, _) => flush(&mut run, &mut bad),
            }
            s += EVERY;
        }
        flush(&mut run, &mut bad);
        // checkpoints in order along it, on it, none on a carriageway
        assert!(l.cps.len() >= 3, "{}: {} checkpoints", c.key, l.cps.len());
        for (i, cp) in l.cps.iter().enumerate() {
            if i > 0 && cp.s <= l.cps[i - 1].s + 10.0 {
                bad.push(format!("{}: checkpoint {i} is not after {} along the line", c.key, i - 1));
            }
            if l.progress(cp.at, cp.s - 5.0, 10.0).1 > 0.01 {
                bad.push(format!("{}: checkpoint {i} is off the line", c.key));
            }
            if matches!(footing::at(cp.at[0], cp.at[1], Asker::Feet, Hint::NONE).kind, Foot::Carriageway | Foot::Median) {
                bad.push(format!("{}: checkpoint {i} is in the road", c.key));
            }
        }
    }
    assert!(bad.is_empty(), "{} faults:\n  {}", bad.len(), bad.join("\n  "));
}

/// The keys and names are all different, and there are five or six.
#[test]
fn routes_are_named_and_counted() {
    let keys: BTreeSet<&str> = all().iter().map(|c| c.key).collect();
    let names: BTreeSet<&str> = all().iter().map(|c| c.name).collect();
    assert_eq!(keys.len(), all().len());
    assert_eq!(names.len(), all().len());
    assert!((5..=6).contains(&all().len()), "{} routes", all().len());
}

/// Prints every route (its length, corners, checkpoints and the time it takes at 20 mph and at
/// 8 mph) and draws them on the town's map, `harness/out/roads/races.png` and a close picture of
/// each (`races-<key>.png`): `cargo test -p chore_map --release race_pictures -- --ignored --nocapture`
#[test]
#[ignore]
fn race_pictures() {
    let n = net();
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../harness/out/roads");
    std::fs::create_dir_all(&d).unwrap();
    let colours = [0xd01c8b, 0x1f78b4, 0xe66101, 0x33a02c, 0x6a3d9a, 0xb15928];
    let mut town = roads::picture::render(n, -1000.0, -900.0, 300.0, 600.0, 0.9, 1);
    for (k, c) in all().iter().enumerate() {
        let l = laid(k);
        println!(
            "{:10} {:30} {:6.0} m {:2} corners {:2} cps  {:5.0} s at 20 mph, {:5.0} s at 8 mph  {:?} {:?}",
            c.key,
            c.name,
            l.len,
            l.sharp,
            l.cps.len(),
            expected_secs(c, l, 8.94),
            expected_secs(c, l, 3.6),
            c.shape,
            c.difficulty
        );
        let col = colours[k % colours.len()];
        town.line(&l.line, 3.0, col);
        for cp in &l.cps {
            town.line(&[cp.at, add(cp.at, [0.1, 0.1])], 7.0, 0x111111);
        }
        let (x0, z0, x1, z1) = roads::bbox(&l.line);
        let m = 40.0;
        let mut im = roads::picture::render(n, x0 - m, z0 - m, x1 + m, z1 + m, 2.0, 2);
        im.line(&l.line, 1.2, col);
        for (i, cp) in l.cps.iter().enumerate() {
            let a = add(cp.at, mul([cp.heading.cos(), -cp.heading.sin()], cp.r));
            let b = add(cp.at, mul([cp.heading.cos(), -cp.heading.sin()], -cp.r));
            im.line(&[a, b], 0.8, 0x111111);
            im.text(add(cp.at, [0.0, -6.0]), &format!("{i}"), 2, 0xffffff, 0x111111);
        }
        std::fs::write(d.join(format!("races-{}.png", c.key)), im.png()).unwrap();
    }
    std::fs::write(d.join("races.png"), town.png()).unwrap();
}


/// The checks bite: the middle of the High Street between its junctions, the terraces behind
/// its pavement, the sands and the gill's mouth on the Front are all faults.
#[test]
fn the_checks_find_what_cannot_be_ridden() {
    let n = net();
    let w = world();
    // the High Street's centre line beside the Dash's pavement, away from its junctions
    let k = find("highstreet").unwrap();
    let l = laid(k);
    let mut road = 0;
    let mut beside = 0;
    let mut s = 20.0;
    while s < l.len - 20.0 {
        let (p, d) = l.at(s);
        let mid = add(p, mul(left(d), -pavement_off(Class::Main)));
        if !crossing_ok(n, mid) {
            beside += 1;
            road += fault(n, w, mid).is_some_and(|f| f.contains("carriageway")) as usize;
        }
        s += 5.0;
    }
    assert!(beside > 40 && road == beside, "{road} of {beside} points of the High Street's carriageway found faults");
    // the houses behind the north pavement
    let houses = (0..80).filter(|i| {
        let (p, d) = l.at(40.0 + *i as f32 * 5.0);
        fault(n, w, add(p, mul(left(d), 9.0))).is_some()
    });
    assert!(houses.count() > 60, "the terraces behind the pavement are mostly faults");
    assert!(fault(n, w, [230.0, 0.0]).is_some_and(|f| f.contains("sands")));
    assert!(fault(n, w, [182.0, 146.0]).is_some_and(|f| f.contains("water")));
}
