use super::*;
use std::collections::HashMap;

fn out_dir() -> std::path::PathBuf {
    let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../harness/out/roads");
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Writes the pictures of the network to `harness/out/roads/`:
/// `cargo test -p chore_map --release network_picture -- --ignored --nocapture`
#[test]
#[ignore]
fn network_picture() {
    let t = std::time::Instant::now();
    let n = net();
    println!("built in {:?}: {} nodes, {} edges, {} plots, {} blocks", t.elapsed(), n.nodes.len(), n.edges.len(), n.plots.len(), n.blocks.len());
    let mut by: HashMap<Class, (usize, f32)> = HashMap::new();
    for e in &n.edges {
        let v = by.entry(e.class).or_default();
        v.0 += 1;
        v.1 += e.len;
    }
    for c in Class::ALL {
        if let Some(v) = by.get(&c) {
            println!("  {:8} {:5} edges {:7.1} km", c.key(), v.0, v.1 / 1000.0);
        }
    }
    let d = out_dir();
    let save = |name: &str, im: picture::Image| std::fs::write(d.join(name), im.png()).unwrap();
    // everything, the town, and close views at 2 px to the metre
    let b = n.bounds();
    save("overview.png", picture::render(n, b.0, b.1, b.2.min(700.0), b.3, 0.25, 1));
    save("town.png", picture::render(n, -1700.0, -1600.0, 400.0, 800.0, 0.7, 1));
    save("town-2px.png", picture::render(n, -1700.0, -1600.0, 400.0, 800.0, 2.0, 2));
    for (name, x, z) in [
        ("centre", -620.0, -620.0), ("staithe", -150.0, -620.0), ("home", -150.0, -40.0),
        ("langrigg", -1060.0, -150.0), ("carr", -640.0, 60.0), ("works", -350.0, -1100.0),
        ("ground", -760.0, -1020.0), ("howe", -720.0, -1340.0), ("junction", -900.0, 520.0),
        ("docks", 60.0, -950.0), ("south", -450.0, 430.0), ("gillhead", -2390.0, -610.0), ("quarry", -1950.0, 250.0)
    ] {
        save(&format!("close-{name}.png"), picture::render(n, x - 380.0, z - 380.0, x + 380.0, z + 380.0, 2.0, 2));
    }
}

#[test]
fn the_network_is_one_piece() {
    let n = net();
    assert!(n.nodes.len() > 500 && n.edges.len() > 700, "{} nodes, {} edges", n.nodes.len(), n.edges.len());
    let mut seen = vec![false; n.nodes.len()];
    let mut stack = vec![0u32];
    seen[0] = true;
    while let Some(u) = stack.pop() {
        for &(e, _) in &n.nodes[u as usize].out {
            let v = n.edges[e as usize].other(u);
            if !seen[v as usize] {
                seen[v as usize] = true;
                stack.push(v);
            }
        }
    }
    assert!(seen.iter().all(|s| *s), "{} nodes cannot be reached", seen.iter().filter(|s| !**s).count());
    // every edge is in its nodes' lists, and no two edges join the same pair
    let mut pairs = std::collections::HashSet::new();
    for (i, e) in n.edges.iter().enumerate() {
        assert!(e.a != e.b, "edge {} is a loop", i);
        assert!(pairs.insert((e.a.min(e.b), e.a.max(e.b))), "two edges between nodes {} and {}", e.a, e.b);
        assert!(n.nodes[e.a as usize].out.contains(&(i as u32, false)) && n.nodes[e.b as usize].out.contains(&(i as u32, true)));
        assert!(e.len > 3.0 && e.ta + e.tb <= e.len, "edge {} is {} long with {} + {} in its junctions", i, e.len, e.ta, e.tb);
        assert!(dist(e.pts[0], [n.nodes[e.a as usize].x, n.nodes[e.a as usize].z]) < 0.01);
    }
}

#[test]
fn roads_only_cross_at_junctions() {
    let n = net();
    let b = n.bounds();
    let mut bad = vec![];
    let (mut x, step) = (b.0, 256.0);
    while x < b.2 {
        let mut z = b.1;
        while z < b.3 {
            let ids = n.edges_in(x, z, x + step, z + step);
            for (k, &i) in ids.iter().enumerate() {
                for &j in &ids[k + 1..] {
                    let (a, c) = (&n.edges[i as usize], &n.edges[j as usize]);
                    let shared: Vec<u32> = [a.a, a.b].into_iter().filter(|q| *q == c.a || *q == c.b).collect();
                    for wa in a.pts.windows(2) {
                        for wc in c.pts.windows(2) {
                            if let Some((t, _)) = seg_x(wa[0], wa[1], wc[0], wc[1]) {
                                let p = lerp(wa[0], wa[1], t);
                                let at_node = shared.iter().any(|q| dist(p, [n.nodes[*q as usize].x, n.nodes[*q as usize].z]) < 16.0);
                                let bridge = n.layout.bridges.iter().any(|q| dist(*q, p) < 30.0);
                                if !at_node && !bridge && p[0] >= x && p[0] < x + step && p[1] >= z && p[1] < z + step {
                                    bad.push((p, n.name(i).to_string(), n.name(j).to_string()));
                                }
                            }
                        }
                    }
                }
            }
            z += step;
        }
        x += step;
    }
    assert!(bad.is_empty(), "{} crossings without a junction, the first: {:?}", bad.len(), &bad[..bad.len().min(5)]);
}

#[test]
fn junctions_keep_their_distance() {
    let n = net();
    let mut worst = (f32::MAX, 0, 0);
    for (i, a) in n.nodes.iter().enumerate() {
        for j in n.nodes_in(a.x - 12.0, a.z - 12.0, a.x + 12.0, a.z + 12.0) {
            if j as usize > i {
                let d = (a.x - n.nodes[j as usize].x).hypot(a.z - n.nodes[j as usize].z);
                if d < worst.0 {
                    worst = (d, i, j as usize);
                }
            }
        }
    }
    assert!(worst.0 >= 9.0, "junctions {:.1} m apart at {:.0}, {:.0}", worst.0, n.nodes[worst.1].x, n.nodes[worst.1].z);
}

#[test]
fn bends_are_no_tighter_than_the_class_allows() {
    let n = net();
    let mut worst: HashMap<Class, (f32, P, String)> = HashMap::new();
    for (i, e) in n.edges.iter().enumerate() {
        // radius through points 8 m either side, away from the junction mouths
        for k in 2..e.pts.len().saturating_sub(2) {
            if e.cum[k] < e.ta + 6.0 || e.cum[k] > e.len - e.tb - 6.0 {
                continue;
            }
            let (a, b, c) = (e.pts[k - 2], e.pts[k], e.pts[k + 2]);
            let area = cross(sub(b, a), sub(c, a)).abs() * 0.5;
            let r = if area < 1e-3 { f32::MAX } else { dist(a, b) * dist(b, c) * dist(c, a) / (4.0 * area) };
            let w = worst.entry(e.class).or_insert((f32::MAX, b, String::new()));
            if r < w.0 {
                *w = (r, b, n.name(i as u32).to_string());
            }
        }
    }
    let mut msg = String::new();
    for c in Class::ALL {
        if let Some((r, p, name)) = worst.get(&c) {
            println!("{:8} tightest bend {:6.1} m at {:.0},{:.0} ({})", c.key(), r, p[0], p[1], name);
            if *r < c.min_radius() {
                msg += &format!("{} bends to {:.1} m (limit {}) at {:.0},{:.0} on {}; ", c.key(), r, c.min_radius(), p[0], p[1], name);
            }
        }
    }
    assert!(msg.is_empty(), "{}", msg);
}

#[test]
fn every_named_place_can_be_reached() {
    let n = net();
    let home = n.nearest_node(-80.0, 14.0, 80.0).expect("no junction near the start");
    for p in &n.layout.places {
        let max = if matches!(p.kind.as_str(), "trig" | "pier" | "viaduct" | "hide" | "coursing" | "horses" | "green" | "camp" | "place" | "amusements" | "fair" | "prison") { 260.0 } else { 110.0 };
        let h = n.nearest_where(p.x, p.z, max, |_, e| e.class != Class::Dual).unwrap_or_else(|| panic!("no road within {} m of {} at {:.0},{:.0}", max, p.name, p.x, p.z));
        let e = &n.edges[h.edge as usize];
        // from home to the place and back, obeying the one-way slip roads
        if e.class.traffic() {
            assert!(n.route(home, e.a).is_some() && n.route(e.a, home).is_some(), "no way between home and {}", p.name);
        }
    }
    // and the districts all got streets
    for d in &n.layout.districts {
        let c = poly_centroid(&d.poly);
        let k = n.edges_in(d.bb.0, d.bb.1, d.bb.2, d.bb.3).iter().filter(|e| n.edges[**e as usize].gen && d.contains(n.edges[**e as usize].at(n.edges[**e as usize].len * 0.5).0)).count();
        println!("{:24} {:3} streets of its own", d.name, k);
        let _ = c;
    }
}

#[test]
fn traffic_keeps_left_and_turns_join_up() {
    let n = net();
    for (i, e) in n.edges.iter().enumerate().filter(|e| e.1.class.traffic()) {
        let i = i as u32;
        let s = e.len * 0.5;
        let (c, d) = e.at(s);
        for fwd in [true, false] {
            let (p, h) = n.lane(i, s, fwd);
            let dir = [h.sin(), h.cos()];
            assert!(dot(dir, if fwd { d } else { mul(d, -1.0) }) > 0.99);
            // the centre line is on the driver's right
            let right = mul(left(dir), -1.0);
            assert!((dot(sub(c, p), right) - e.class.lane()).abs() < 0.05, "edge {} lane is not on the left", i);
        }
    }
    // a turn starts at the end of the arriving lane and ends at the start of the leaving one
    let mut turns = 0;
    for (ni, node) in n.nodes.iter().enumerate() {
        for &(a, _) in &node.out {
            for &(b, _) in &node.out {
                if a == b || !n.edges[a as usize].class.traffic() || !n.edges[b as usize].class.traffic() {
                    continue;
                }
                let path = n.turn(ni as u32, a, b);
                assert!(path.len() >= 2);
                let (ea, eb) = (&n.edges[a as usize], &n.edges[b as usize]);
                let sa = if ea.b == ni as u32 { ea.len - ea.tb } else { ea.ta };
                let sb = if eb.b == ni as u32 { eb.len - eb.tb } else { eb.ta };
                let pa = n.lane(a, sa, ea.b == ni as u32).0;
                let pb = n.lane(b, sb, eb.a == ni as u32).0;
                assert!(dist(path[0], pa) < 0.01 && dist(path[path.len() - 1], pb) < 0.01, "turn at node {} does not join its lanes", ni);
                let l: f32 = path.windows(2).map(|w| dist(w[0], w[1])).sum();
                assert!(l < 260.0 && path.windows(2).all(|w| dist(w[0], w[1]) < 9.0), "turn at node {} ({:.0},{:.0}) is {:.0} m long", ni, node.x, node.z, l);
                turns += 1;
            }
        }
    }
    assert!(turns > 2000, "{} turns", turns);
}

#[test]
fn the_network_is_the_same_every_time() {
    let text = include_str!("../../data/network.txt");
    let (a, b) = (layout::build(text).unwrap(), layout::build(text).unwrap());
    assert_eq!(a.nodes.len(), b.nodes.len());
    assert_eq!(a.edges.len(), b.edges.len());
    assert_eq!(a.plots.len(), b.plots.len());
    for (x, y) in a.edges.iter().zip(&b.edges) {
        assert!(x.a == y.a && x.b == y.b && x.pts.len() == y.pts.len() && x.pts.iter().zip(&y.pts).all(|(p, q)| p == q));
    }
    for (x, y) in a.plots.iter().zip(&b.plots) {
        assert!(x.x == y.x && x.z == y.z && x.kind == y.kind);
    }
    assert_eq!(a.names, b.names);
}

#[test]
fn queries_find_the_roads() {
    let n = net();
    // Garth Road runs past the start, where the old town had it
    let h = n.nearest(-80.0, 14.0, 20.0).expect("no road at the start");
    assert_eq!(n.name(h.edge), "Garth Road");
    assert!(h.d < 2.0);
    assert_eq!(n.surface(-80.0, 14.0).0, Surface::Carriageway);
    assert_eq!(n.surface(-80.0 + Class::Street.half() + 1.0, 14.0).0, Surface::Pavement);
    assert_eq!(n.surface(-40.0, -40.0).0, Surface::Off);
    // the offset is signed: left of travel from a to b is positive
    let e = &n.edges[h.edge as usize];
    let (p, d) = e.at(h.s);
    let q = add(p, mul(left(d), 3.0));
    assert!((n.nearest(q[0], q[1], 20.0).unwrap().off - 3.0).abs() < 0.2);
    assert!(n.edges_in(-90.0, 0.0, -70.0, 30.0).contains(&h.edge));
    // plots line the streets and none stands in a road
    assert!(n.plots.len() > 3000, "{} plots", n.plots.len());
    for p in n.plots.iter().filter(|p| p.kind != layout::PlotKind::Place) {
        let c = p.centre();
        let h = n.nearest(c[0], c[1], 40.0).expect("a plot with no road");
        assert!(h.d >= n.edges[h.edge as usize].class.corridor(), "a plot at {:.0},{:.0} is in {}", c[0], c[1], n.name(h.edge));
    }
    // blocks are of all sizes and few are square
    assert!(n.blocks.len() > 110, "{} blocks", n.blocks.len());
    let mut areas: Vec<f32> = n.blocks.iter().map(|b| poly_area(b)).collect();
    areas.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(areas[areas.len() * 9 / 10] > 6.0 * areas[areas.len() / 10], "blocks are all one size");
    // a bad file is refused with its line
    let e = layout::build("road motorway \"M1\" : 0,0 10,10").err().unwrap();
    assert!(e.contains("line 1") && e.contains("class"), "{e}");
}
