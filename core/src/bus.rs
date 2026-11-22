//! The town bus: a minibus (the panel van in the corporation's green) that runs the 12 Circular
//! round the main roads and pulls up at its stops. It is ordinary traffic in every other way: it
//! can be hit, held up and taken.
//!
//! The route is a list of junctions with a stop at some of them (`route`); that list is the
//! only thing here that knows the street layout. A driver on the route carries its place in the
//! list (`Ai::bus`) and is sent to the next junction on it instead of choosing a turning.
use crate::sim::{Ai, CarKind, Driver, Sim};
use crate::world::*;
use std::sync::OnceLock;

/// The bus's livery.
pub const BUS_COLOR: u32 = 0x2a8a5a;
/// Seconds it stands at a stop.
pub const BUS_WAIT: f32 = 7.0;

pub struct Stop {
    pub at: (i32, i32),
    /// The stop on the approach to this junction, if there is one.
    pub name: Option<&'static str>,
}

/// The 12 Circular: High Street and Staithe Bank down to the front, Coast Road to the Coble
/// Landing, Beck Lane past the works and the football ground, Langrigg Road back to the top of
/// the High Street. Every junction on the way, in order; the last leads back to the first.
pub fn route() -> &'static Vec<Stop> {
    static R: OnceLock<Vec<Stop>> = OnceLock::new();
    R.get_or_init(|| {
        let corners: [(i32, i32); 4] = [(-8, -4), (4, -4), (4, -9), (-8, -9)];
        let stops: [((i32, i32), &str); 7] = [((-6, -4), "Bus Station"), ((-3, -4), "High Street"), ((0, -4), "Bank Top"), ((4, -4), "The Pier"), ((4, -9), "Coble Landing"), ((-1, -9), "Hartwell's Yard"), ((-7, -9), "Beck Lane Ground")];
        let mut v = vec![];
        for k in 0..corners.len() {
            let (a, b) = (corners[k], corners[(k + 1) % corners.len()]);
            let (di, dj) = ((b.0 - a.0).signum(), (b.1 - a.1).signum());
            let mut n = a;
            while n != b {
                v.push(Stop { at: n, name: stops.iter().find(|s| s.0 == n).map(|s| s.1) });
                n = (n.0 + di, n.1 + dj);
            }
        }
        v
    })
}

impl Sim {
    /// The bus, if it is about.
    pub fn bus(&self) -> Option<&crate::sim::Car> {
        self.cars.iter().find(|c| c.driver == Driver::Ai && c.ai.as_ref().is_some_and(|a| a.bus.is_some()))
    }

    /// Puts the bus on its route somewhere near the player (but not on top of them) if it is
    /// not about. Called with the rest of the traffic spawning.
    pub(crate) fn bus_manage(&mut self) {
        // (the route is a list of lattice junctions: on the road graph there is no bus yet)
        if self.bus().is_some() || crate::roads::on() {
            return;
        }
        let r = route();
        let (px, pz) = (self.player.x, self.player.z);
        let start = self.rng.idx(r.len());
        for o in 0..r.len() {
            let k = (start + o) % r.len();
            let (a, b, c) = (r[k].at, r[(k + 1) % r.len()].at, r[(k + 2) % r.len()].at);
            let ((ax, az), (bx, bz)) = (node_pos(a.0, a.1), node_pos(b.0, b.1));
            let (dx, dz) = ((bx - ax) / CELL, (bz - az) / CELL);
            let lane = road_between(a.0, a.1, b.0, b.1).lane();
            let (x, z) = (ax + dx * 30.0 + dz * lane, az + dz * 30.0 - dx * lane);
            let d = (x - px).hypot(z - pz);
            if !(90.0..=220.0).contains(&d) || !self.world.cells.contains_key(&cell_of(x, z)) {
                continue;
            }
            if self.cars.iter().any(|c| (c.x - x).abs() < 12.0 && (c.z - z).abs() < 12.0) {
                continue;
            }
            let id = self.spawn_car(CarKind::Van, x, z, dx.atan2(dz), BUS_COLOR);
            let car = self.cars.iter_mut().find(|c| c.id == id).unwrap();
            car.driver = Driver::Ai;
            car.hb = false;
            car.pristine = false;
            car.vx = dx * 6.0;
            car.vz = dz * 6.0;
            car.ai = Some(Ai { fi: a.0, fj: a.1, ti: b.0, tj: b.1, ni: c.0, nj: c.1, bus: Some(((k + 1) % r.len()) as u8), ..Default::default() });
            return;
        }
    }
}

/// The junction after the one a bus is heading for, and its new place on the route, when it
/// reaches the junction at `k`.
pub fn bus_next(k: u8) -> (u8, (i32, i32)) {
    let r = route();
    let k2 = (k as usize + 1) % r.len();
    (k2 as u8, r[(k2 + 1) % r.len()].at)
}

/// Is there a stop on the approach to the junction at place `k` of the route?
pub fn bus_stop_at(k: u8) -> Option<&'static str> {
    route()[k as usize % route().len()].name
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;

    #[test]
    fn the_route_is_a_loop_of_roads() {
        let r = route();
        assert!(r.len() >= 30 && r.iter().filter(|s| s.name.is_some()).count() == 7);
        for k in 0..r.len() {
            let (a, b) = (r[k].at, r[(k + 1) % r.len()].at);
            assert_eq!((a.0 - b.0).abs() + (a.1 - b.1).abs(), 1, "{a:?} to {b:?}");
            assert!(drivable(a.0, a.1, b.0, b.1), "the bus route uses {a:?} to {b:?}, which is not a road");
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
            assert_eq!((b.kind, b.color), (CarKind::Van, BUS_COLOR));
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
