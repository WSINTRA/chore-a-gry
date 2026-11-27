//! The town bus: a 9 m midibus in the livery of Arrayva (`CarKind::Bus`, assets/bus.py) that
//! runs the 12 Circular round the main roads and pulls up at its stops. It is ordinary traffic in
//! every other way: it can be hit, held up and taken.
//!
//! The route is a named sequence of roads (`ROUTE`) joined into a list of junctions of the road
//! graph, with a stop on the approach to some of them (`route`); the stops stand where `STOPS`
//! names them, each with a shelter and its flag beside the bus's lane (`town::graph` builds
//! them, `crowd` puts a queue at them). A driver on the route carries its place in the list
//! (`Ai::bus`) and is sent to the next junction on it instead of choosing a turning.
use crate::roads::{self, spots::Spot, P};
use crate::sim::{Ai, CarKind, Driver, Sim};
use std::sync::OnceLock;
use crate::grid::cell_of;

/// The 12's livery green: the colour its cars carry (the model's livery is baked in, not tinted).
pub(crate) const BUS_COLOR: u32 = 0x2a8a5a;
/// Seconds it stands at a stop.
pub const BUS_WAIT: f32 = 7.0;

/// The 12 Circular: along the High Street and down Staithe Bank to the roundabout by the pier,
/// up the Coast Road to the Coble Landing, along Beckfoot Road past Hartwell's and the football
/// ground, and up Beck Lane to the High Street again. Each leg is (road, the point it runs to).
const ROUTE: [(&str, P); 5] = [("High Street", [-320.0, -552.0]), ("Staithe Bank", [95.0, -560.0]), ("Coast Road", [47.0, -1050.0]), ("Beckfoot Road", [-868.0, -1065.0]), ("Beck Lane", [-850.0, -554.0])];

/// Its stops, in order round the route: the name on the flag and about where it stands.
const STOPS: [(&str, P); 7] = [("Bus Station", [-700.0, -552.0]), ("High Street", [-500.0, -560.0]), ("Bank Top", [-200.0, -560.0]), ("The Pier", [90.0, -640.0]), ("Coble Landing", [55.0, -960.0]), ("Hartwell's Yard", [-300.0, -1045.0]), ("Beck Lane Ground", [-700.0, -1080.0])];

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

impl Sim {
    /// The bus, if it is about.
    pub fn bus(&self) -> Option<&crate::sim::Car> {
        self.cars.iter().find(|c| c.driver == Driver::Ai && c.ai.as_ref().is_some_and(|a| a.bus.is_some()))
    }

    /// Puts the bus on its route somewhere near the player (but not on top of them) if it is
    /// not about. Called with the rest of the traffic spawning.
    pub(crate) fn bus_manage(&mut self) {
        if self.bus().is_some() {
            return;
        }
        let r = route();
        let (px, pz) = (self.player.x, self.player.z);
        let start = self.rngs.bus.idx(r.len());
        for o in 0..r.len() {
            let k = (start + o) % r.len();
            let (a, b, c) = (r[k].at, r[(k + 1) % r.len()].at, r[(k + 2) % r.len()].at);
            let (p, hd) = crate::sim::graph::leave(a.0 as u32, b.0 as u32, 20.0);
            let (x, z) = (p[0], p[1]);
            let d = (x - px).hypot(z - pz);
            if !(90.0..=220.0).contains(&d) || !self.world.cells.contains_key(&cell_of(x, z)) {
                continue;
            }
            // (cars asleep at the kerb are out of the lane)
            if self.cars.iter().any(|c| !c.asleep && (c.x - x).abs() < 12.0 && (c.z - z).abs() < 12.0) {
                continue;
            }
            let id = self.spawn_car(CarKind::Bus, x, z, hd, BUS_COLOR);
            let car = self.cars.iter_mut().find(|c| c.id == id).unwrap();
            car.driver = Driver::Ai;
            car.hb = false;
            car.pristine = false;
            car.vx = hd.sin() * 6.0;
            car.vz = hd.cos() * 6.0;
            car.ai = Some(Ai { fi: a.0, fj: a.1, ti: b.0, tj: b.1, ni: c.0, nj: c.1, bus: Some(((k + 1) % r.len()) as u8), ..Default::default() });
            return;
        }
    }
}

impl Sim {
    /// Puts the bus (taking away any other) on its route a leg or so before the stop nearest a
    /// point, heading for it (the harness's `spawn bus`).
    pub fn bus_before_stop(&mut self, x: f32, z: f32) {
        let n = roads::net();
        let r = route();
        let m = r.len();
        let Some(k) = (0..m).filter(|k| r[*k].stop.is_some()).min_by(|a, b| {
            let (p, q) = (n.out(r[*a].stop.as_ref().unwrap().spot, 0.0), n.out(r[*b].stop.as_ref().unwrap().spot, 0.0));
            (p[0] - x).hypot(p[1] - z).total_cmp(&(q[0] - x).hypot(q[1] - z))
        }) else {
            return;
        };
        self.cars.retain(|c| !(c.driver == Driver::Ai && c.ai.as_ref().is_some_and(|a| a.bus.is_some())));
        // start a leg further back when the stop is near the start of its own
        let back = if r[k].stop.as_ref().unwrap().s < 60.0 { 2 } else { 1 };
        let k0 = (k + m - back) % m;
        let (a, b, c) = (r[k0].at, r[(k0 + 1) % m].at, r[(k0 + 2) % m].at);
        let (p, hd) = crate::sim::graph::leave(a.0 as u32, b.0 as u32, 6.0);
        let id = self.spawn_car(CarKind::Bus, p[0], p[1], hd, BUS_COLOR);
        let car = self.cars.iter_mut().find(|c| c.id == id).unwrap();
        car.driver = Driver::Ai;
        car.hb = false;
        car.pristine = false;
        car.ai = Some(Ai { fi: a.0, fj: a.1, ti: b.0, tj: b.1, ni: c.0, nj: c.1, bus: Some(((k0 + 1) % m) as u8), ..Default::default() });
    }
}

/// The junction after the one a bus is heading for, and its new place on the route, when it
/// reaches the junction at `k`.
pub fn bus_next(k: u8) -> (u8, (i32, i32)) {
    let r = route();
    let k2 = (k as usize + 1) % r.len();
    (k2 as u8, r[(k2 + 1) % r.len()].at)
}

/// The stop on the approach to the junction at place `k` of the route, if there is one.
pub(crate) fn bus_stop_at(k: u8) -> Option<&'static BusStop> {
    route()[k as usize % route().len()].stop.as_ref()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;

    #[test]
    fn the_route_is_a_loop_of_roads() {
        let r = route();
        let n = roads::net();
        assert!(r.len() >= 12 && r.len() < 250, "{} junctions", r.len());
        assert_eq!(stops().count(), STOPS.len());
        for k in 0..r.len() {
            let (a, b) = (r[k].at, r[(k + 1) % r.len()].at);
            let e = n.edge_between(a.0 as u32, b.0 as u32).unwrap_or_else(|| panic!("the bus route jumps from {a:?} to {b:?}"));
            let ed = &n.edges[e as usize];
            assert!(ed.class.traffic() && !(ed.oneway && ed.a != a.0 as u32), "the bus route uses {}, which it cannot", n.name(e));
        }
        // each stop is where it says, beside a main road
        for (s, (name, p)) in stops().zip(STOPS) {
            assert_eq!(s.name, name);
            let q = n.kerb(s.spot);
            assert!((q[0] - p[0]).hypot(q[1] - p[1]) < 90.0, "{name} is at {q:?}");
        }
    }

    #[test]
    fn the_bus_runs_its_route_and_stops() {
        // stood by the High Street for three minutes: a bus comes, keeps to its route, and
        // stands at a stop for a few seconds on the way
        let mut s = Sim::new(61);
        s.player.x = -470.0;
        s.player.z = -548.0;
        let inp = Input::default();
        let on_route = |n: (i32, i32)| route().iter().any(|q| q.at == n);
        let (mut seen, mut stood, mut still, mut moved) = (0, 0.0f32, 0.0f32, 0.0f32);
        let mut last: Option<(u32, f32, f32)> = None;
        for _ in 0..(180 * 30) {
            s.step(&inp, 1.0 / 30.0);
            let Some(b) = s.bus() else { continue };
            let ai = b.ai.as_ref().unwrap();
            seen += 1;
            assert_eq!(b.kind, CarKind::Bus);
            assert!(on_route((ai.ti, ai.tj)) && on_route((ai.ni, ai.nj)), "the bus has left its route for {},{}", ai.ti, ai.tj);
            if let Some((id, x, z)) = last {
                if id == b.id {
                    moved += (b.x - x).hypot(b.z - z);
                }
            }
            last = Some((b.id, b.x, b.z));
            if ai.wait > 0.0 && b.speed() < 0.6 {
                still += 1.0 / 30.0;
                stood = stood.max(still);
            } else {
                still = 0.0;
            }
        }
        assert!(seen > 30 * 60, "the bus was about for {} s of 180", seen / 30);
        assert!(moved > 300.0, "the bus went {moved:.0} m");
        assert!(stood > 3.0, "the bus never stood at a stop (longest {stood:.1} s)");
    }
}
