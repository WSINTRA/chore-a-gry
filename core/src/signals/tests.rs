use super::*;

/// Every signalled junction has a head on each arm, and every head runs red, red and amber,
/// green, amber, red, one aspect at a time; the two groups of a junction are never let go at
/// once, each gets its green in every cycle, and the arms that run straight through one another
/// show the same.
#[test]
fn signals_run_the_uk_cycle_and_the_crossing_roads_take_turns() {
    let n = roads::net();
    let junctions: Vec<u32> = (0..n.nodes.len() as u32).filter(|&k| n.nodes[k as usize].kind == NodeKind::Signals).collect();
    assert!(junctions.len() >= 3, "the town centre's three signalled junctions at least: {}", junctions.len());
    let order = [Aspect::Red, Aspect::RedAmber, Aspect::Green, Aspect::Amber];
    for &j in &junctions {
        let nd = &n.nodes[j as usize];
        let hs: Vec<&Head> = heads().iter().filter(|h| h.node == j).collect();
        assert_eq!(hs.len(), nd.out.len(), "a head on every arm of the signals at {:.0}, {:.0}", nd.x, nd.z);
        assert!(hs.iter().any(|h| h.group == 0) && hs.iter().any(|h| h.group == 1), "two groups at {:.0}, {:.0}", nd.x, nd.z);
        let mut last: Vec<Aspect> = hs.iter().map(|h| arm_aspect(j, h.edge, 0.0).unwrap()).collect();
        let mut greens = [0.0f32; 2];
        let mut t = 0.0;
        while t < CYCLE * 2.0 {
            let now: Vec<Aspect> = hs.iter().map(|h| arm_aspect(j, h.edge, t).unwrap()).collect();
            for (k, h) in hs.iter().enumerate() {
                // one step on round the cycle at most, and only forwards
                let (a, b) = (order.iter().position(|o| *o == last[k]).unwrap(), order.iter().position(|o| *o == now[k]).unwrap());
                assert!(b == a || b == (a + 1) % 4, "{:?} to {:?} at {:.0}, {:.0}", last[k], now[k], nd.x, nd.z);
                // the same group shows the same
                for (m, o) in hs.iter().enumerate() {
                    if o.group == h.group {
                        assert_eq!(now[m], now[k]);
                    }
                }
            }
            let go = |g: u8| hs.iter().zip(&now).any(|(h, a)| h.group == g && matches!(a, Aspect::Green | Aspect::Amber | Aspect::RedAmber));
            assert!(!(go(0) && go(1)), "both ways let go at once at {:.0}, {:.0}, t {t}", nd.x, nd.z);
            for g in 0..2u8 {
                if hs.iter().zip(&now).any(|(h, a)| h.group == g && *a == Aspect::Green) {
                    greens[g as usize] += 0.25;
                }
            }
            last = now;
            t += 0.25;
        }
        for g in greens {
            assert!((g - 2.0 * GREEN).abs() < 1.0, "each way its green every cycle ({g} s in two cycles)");
        }
    }
    // neighbouring junctions are not in step
    let offs: Vec<f32> = junctions.iter().map(|&j| offset(n, j)).collect();
    assert!(offs.windows(2).any(|w| (w[0] - w[1]).abs() > 1.0), "{offs:?}");
}

/// At a T the two arms of the road that runs on go together and the stem on its own.
#[test]
fn the_through_road_is_one_group() {
    let g = groups(&[[0.0, -1.0], [1.0, 0.0], [0.0, 1.0]]);
    assert_eq!(g, vec![0, 1, 0]);
    let g = groups(&[[0.0, -1.0], [1.0, 0.0], [0.0, 1.0], [-1.0, 0.0]]);
    assert_eq!(g, vec![0, 1, 0, 1]);
}

/// A closing runs amber, the reds in turn, the booms down and held and up, and is over.
#[test]
fn a_closing_runs_amber_reds_booms_down_and_up() {
    let hold = 20.0;
    assert!(!phase(-0.1, hold).closed && !phase(100.0, hold).closed);
    let p = phase(1.0, hold);
    assert!(p.closed && p.amber && p.reds.is_none() && p.boom == 0.0);
    let (a, b) = (phase(4.0, hold).reds.unwrap(), phase(4.0 + WIGWAG, hold).reds.unwrap());
    assert!(a.0 != a.1 && a != b, "the reds flash in turn");
    let mut last = 0.0;
    let mut t = 0.0;
    let mut down = 0.0;
    while t < LX_LOWER_AT + LX_MOVE + hold {
        let p = phase(t, hold);
        assert!(p.boom >= last - 1e-6, "the booms only come down until they are down");
        assert!(p.boom == 0.0 || p.reds.is_some(), "never a boom moving without the reds");
        if p.boom >= 1.0 {
            down += 0.1;
        }
        last = p.boom;
        t += 0.1;
    }
    assert!((down - hold).abs() < 0.5, "held down {down} s");
    let end = LX_LOWER_AT + 2.0 * LX_MOVE + hold;
    assert!(phase(end - 0.1, hold).boom < 0.05 && phase(end - 0.1, hold).closed && !phase(end + 0.05, hold).closed);
    let mut c = Closings::default();
    c.close(0, 10.0, hold);
    assert_eq!(c.phase(0, 9.0).key(), "open");
    assert_eq!(c.phase(0, 11.0).key(), "amber");
    assert_eq!(c.phase(0, 10.0 + LX_LOWER_AT + LX_MOVE + 1.0).key(), "down");
    c.tidy(10.0 + end + 1.0);
    assert!(c.runs.is_empty());
}

/// The three level crossings: Beck Lane over the Beckfoot Branch, Howe Lane, Mine Road over the
/// Skelby and Moors Line, each with its barriers clear of the rails and in its own road.
#[test]
fn the_level_crossings_are_where_the_lanes_cross_the_lines() {
    let n = roads::net();
    let cs = crossings();
    for c in cs {
        println!("crossing on {} ({:?}) at {:.1}, {:.1}, {:.0} deg to the rails", n.name(c.e), c.class, c.at[0], c.at[1], c.sin().asin().to_degrees());
    }
    for (name, x, z) in [("Beck Lane", -900.0, -1200.0), ("Howe Lane", -1064.0, -1630.0), ("Mine Road", -1253.0, 914.0)] {
        let c = cs.iter().find(|c| n.name(c.e) == name && dist(c.at, [x, z]) < 60.0);
        assert!(c.is_some(), "a level crossing on {name} near {x}, {z}");
    }
    for c in cs {
        let ed = &n.edges[c.e as usize];
        for a in c.approaches() {
            assert!(a.stop_s > ed.ta && a.stop_s < ed.len - ed.tb, "the stop line of the crossing on {} lies in its own road", n.name(c.e));
            // the boom, its tip and the posts are clear of the rails
            let tip = add(a.hinge, mul(a.boom_dir, a.boom_len));
            for p in [a.hinge, tip, a.posts[0], a.posts[1]] {
                assert!(rail_dist(n, p, 10.0) > 2.6, "on {}: a barrier or a post {:.1} m from the rails", n.name(c.e), rail_dist(n, p, 10.0));
            }
            assert!(rail_dist(n, ed.at(a.stop_s).0, 10.0) > rail_dist(n, ed.at(a.barrier_s).0, 10.0), "the stop line before the barrier");
        }
    }
}
