//! Tests of the town built on the graph. Which town is built is chosen for the whole process,
//! so these do nothing unless run with `CAG_ROADS=new`:
//! `CAG_ROADS=new cargo test -p chore_core --release graph_ -- --nocapture`
use super::*;
use std::collections::HashMap;

#[test]
fn graph_tiles_build() {
    if !on() {
        return;
    }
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
            let (x0, z0) = (crate::world::road_x(ci), crate::world::road_z(cj));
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
    if !on() {
        return;
    }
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
        if e.len - e.ta - e.tb > 30.0 && i % 7 == 0 {
            let s = e.ta + (e.len - e.ta - e.tb) * 0.5;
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
    // walking surfaces: the carriageway, the pavement a kerb above it
    let h = n.nearest(-80.0, 30.0, 10.0).unwrap();
    let (p, d) = n.edges[h.edge as usize].at(h.s);
    let q = add(p, mul(left(d), Class::Street.half() + 1.0));
    assert!((crate::world::surface_y(q[0], q[1]) - crate::world::ground_y(q[0], q[1]) - crate::world::PAVE_Y).abs() < 1e-3);
    assert_eq!(crate::world::surface_y(p[0], p[1]), crate::world::ground_y(p[0], p[1]));
}
