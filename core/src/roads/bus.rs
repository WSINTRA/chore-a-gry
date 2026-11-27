//! The 12 Circular on the road graph: the roads it runs along, the junctions it passes and the
//! stops beside its lane (`route`), and the stops off it (`out_stops`). The bus that runs it is
//! `bus.rs`; the stops' shelters are built by `town::graph`, their queues stood by `crowd`.
use super::{self as roads, spots::Spot, P};
use std::sync::OnceLock;

/// The 12 Circular: along the High Street and down Staithe Bank to the roundabout by the pier,
/// up the Coast Road to the Coble Landing, along Beckfoot Road past Hartwell's and the football
/// ground, and up Beck Lane to the High Street again. Each leg is (road, the point it runs to).
const ROUTE: [(&str, P); 5] = [("High Street", [-320.0, -552.0]), ("Staithe Bank", [95.0, -560.0]), ("Coast Road", [47.0, -1050.0]), ("Beckfoot Road", [-868.0, -1065.0]), ("Beck Lane", [-850.0, -554.0])];

/// Its stops, in order round the route: the name on the flag and about where it stands.
pub(crate) const STOPS: [(&str, P); 7] = [("Bus Station", [-700.0, -552.0]), ("High Street", [-500.0, -560.0]), ("Bank Top", [-200.0, -560.0]), ("The Pier", [90.0, -640.0]), ("Coble Landing", [55.0, -960.0]), ("Hartwell's Yard", [-300.0, -1045.0]), ("Beck Lane Ground", [-700.0, -1080.0])];

/// Stops off the route that the 12 runs out to now and then (the long way round, docs/STORY.md
/// beat 1): the routes on the flag and about where the stop stands, on the side of the road
/// nearest the point. The bus in the game never calls there; the story's does.
const OUT_STOPS: [(&str, P); 1] = [("12", [116.0, -2099.0])];

/// The stops off the route: (edge of the road graph, metres along it, side, routes).
pub(crate) fn out_stops() -> &'static Vec<(u32, f32, f32, &'static str)> {
    static S: OnceLock<Vec<(u32, f32, f32, &'static str)>> = OnceLock::new();
    S.get_or_init(|| {
        let n = roads::net();
        OUT_STOPS.iter().filter_map(|(routes, p)| n.nearest_where(p[0], p[1], 60.0, |_, e| e.class.traffic()).map(|h| (h.edge, h.s, if h.off > 0.0 { 1.0 } else { -1.0 }, *routes))).collect()
    })
}

pub(crate) struct Stop {
    /// The junction (node of the road graph) the route goes to next.
    pub(crate) at: (i32, i32),
    /// The stop on the approach to this junction, if there is one.
    pub(crate) stop: Option<BusStop>,
}

/// A stop beside the bus's lane on the way in to a junction of the route.
#[derive(Clone, Debug)]
pub(crate) struct BusStop {
    pub(crate) name: &'static str,
    /// Where it is: on the bus's near side of its edge.
    pub(crate) spot: Spot,
    /// Metres along the edge from the junction the bus comes from (the way it travels).
    pub(crate) s: f32,
}

/// The 12 Circular as a loop of junctions: every junction on the way, in order; the last leads
/// back to the first.
pub(crate) fn route() -> &'static Vec<Stop> {
    static R: OnceLock<Vec<Stop>> = OnceLock::new();
    R.get_or_init(|| {
        let n = roads::net();
        let mut nodes: Vec<u32> = vec![];
        let start = ROUTE[ROUTE.len() - 1].1;
        let mut at = n.nearest_junction(start[0], start[1]);
        for (name, to) in ROUTE {
            let goal = n.nearest_junction(to[0], to[1]);
            // the way along the named road (and through the junctions at its ends)
            let leg = n.route_where(at, goal, |e| n.name(e) == name || n.edges[e as usize].len < 30.0).or_else(|| n.route(at, goal)).unwrap_or_else(|| panic!("the 12 Circular cannot get along {name}"));
            nodes.extend(&leg[1..]);
            at = goal;
        }
        let m = nodes.len();
        let mut v: Vec<Stop> = nodes.iter().map(|k| Stop { at: (*k as i32, 0), stop: None }).collect();
        for (name, p) in STOPS {
            // the leg of the route nearest the point, and a place on it clear of the junctions
            let mut best: Option<(f32, usize, u32, f32)> = None;
            for k in 0..m {
                let (a, b) = (nodes[(k + m - 1) % m], nodes[k]);
                let Some(e) = n.edge_between(a, b) else { continue };
                let ed = &n.edges[e as usize];
                if let Some(h) = n.nearest_where(p[0], p[1], 400.0, |q, _| q == e) {
                    let room = ed.len - ed.ta - ed.tb;
                    if room > 40.0 && best.map_or(true, |q| h.d < q.0) {
                        best = Some((h.d, k, e, h.s));
                    }
                }
            }
            let Some((_, k, e, s)) = best else { continue };
            let ed = &n.edges[e as usize];
            let s = s.clamp(ed.ta + 14.0, ed.len - ed.tb - 22.0);
            let fwd = ed.a == nodes[(k + m - 1) % m];
            let spot = Spot { e, s, side: if fwd { 1.0 } else { -1.0 } };
            v[k].stop = Some(BusStop { name, spot, s: if fwd { s } else { ed.len - s } });
        }
        v
    })
}

/// Every stop of the route, for the builders and the crowds.
pub(crate) fn stops() -> impl Iterator<Item = &'static BusStop> {
    route().iter().filter_map(|s| s.stop.as_ref())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The 12 Circular is a loop of joined junctions that runs along each road of its route;
    /// every stop is on it, in order round it, near where it is meant to be, clear of the
    /// junctions at the ends of its road, on the bus's near side; and the stop off the route is
    /// found on a road.
    #[test]
    fn the_circular_is_a_closed_loop_with_its_stops_in_order() {
        let n = roads::net();
        let r = route();
        let m = r.len();
        assert!(m > 10, "{m} junctions");
        let mut names = std::collections::BTreeSet::new();
        for k in 0..m {
            let (a, b) = (r[(k + m - 1) % m].at.0 as u32, r[k].at.0 as u32);
            let e = n.edge_between(a, b).unwrap_or_else(|| panic!("junctions {a} and {b} of the route are not joined"));
            names.insert(n.name(e).to_string());
        }
        for (road, _) in ROUTE {
            assert!(names.contains(road), "the route does not run along {road}");
        }
        let at: Vec<(usize, &BusStop)> = r.iter().enumerate().filter_map(|(k, s)| s.stop.as_ref().map(|b| (k, b))).collect();
        assert_eq!(at.iter().map(|(_, b)| b.name).collect::<Vec<_>>(), STOPS.iter().map(|s| s.0).collect::<Vec<_>>(), "stops missing or out of order");
        for (k, b) in &at {
            let want = STOPS.iter().find(|s| s.0 == b.name).unwrap().1;
            let ed = &n.edges[b.spot.e as usize];
            let p = ed.at(b.spot.s).0;
            assert!(roads::dist(p, want) < 80.0, "{} is {} m from where it should be", b.name, roads::dist(p, want));
            assert!(b.spot.s >= ed.ta + 13.9 && b.spot.s <= ed.len - ed.tb - 21.9, "{} is in a junction", b.name);
            let fwd = ed.a == r[(k + m - 1) % m].at.0 as u32;
            assert_eq!(b.spot.side, if fwd { 1.0 } else { -1.0 }, "{} is on the far side", b.name);
            assert!((b.s - if fwd { b.spot.s } else { ed.len - b.spot.s }).abs() < 1e-3);
        }
        assert_eq!(stops().count(), STOPS.len());
        let out = out_stops();
        assert_eq!(out.len(), OUT_STOPS.len());
        let ed = &n.edges[out[0].0 as usize];
        assert!(ed.class.traffic() && roads::dist(ed.at(out[0].1).0, OUT_STOPS[0].1) < 60.0 && out[0].3 == "12");
    }
}
