//! The simulation's use of the road graph (`crate::roads`), for when the town is built on it:
//! where traffic and people appear and how they find their way. A child of `sim` so that it can
//! reach the simulation's private state; `sim.rs` calls in here from the few places that used
//! to do arithmetic on the 80 m lattice.
use super::*;

impl Sim {
    pub(super) fn spawn_traffic_graph(&mut self, _initial: bool) -> bool {
        false
    }

    pub(super) fn spawn_ped_graph(&mut self, _initial: bool) -> bool {
        false
    }
}
