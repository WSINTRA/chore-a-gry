//! What the simulation is handed to run: the systems of its step, by whoever makes it.
//!
//! The simulation names no feature. The shell lists the systems (`app/systems.rs`: the
//! simulation's own first, then each feature's, in the order that is the game's behaviour)
//! and makes the simulation with the list (`Sim::with`); the step runs what it was given.
//! Plain data and function pointers: the step costs what a call by name did and keeps
//! nothing of its own for them.
use super::{DriverCue, Phase, Prompt, Reply, Sim, Step};

/// The systems a simulation runs (`Sim::with`).
pub(crate) struct Systems {
    /// The systems of the step (`Sim::step`), each file's own list: the phases run in order
    /// (`Phase::ALL`) and, within a phase, these lists one after another, each from its first
    /// entry.
    pub(crate) steps: &'static [&'static [(Phase, Step)]],
    /// The prompts for the use key (`Sim::prompt`), each file's own list: the first that has
    /// one wins, over the vehicle's.
    pub(crate) prompts: &'static [&'static [Prompt]],
    /// Who is told what happens in the middle of a step (`Sim::tell`): each, at once, in this
    /// order.
    pub(crate) hears: &'static [Hear],
    /// Who answers the story's cue for a driver beside him (`DriverCue`): one of the cues is
    /// not the simulation's own to do.
    pub(crate) driver: fn(&mut Sim, DriverCue) -> Reply,
}

/// What happens to him or a vehicle in the middle of a step (or of a cue, or a harness
/// command) that is not the simulation's to settle: it says so (`Sim::tell`) in its own terms,
/// and whoever was listed to hear it (`Systems::hears`) acts on it there and then, before the
/// simulation goes on. A new one goes at the end.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Event {
    /// He has climbed up and sat down beside the driver of the vehicle at this index (the end
    /// of getting on `How::Beside`).
    SatBeside(usize),
    /// The use key, sat beside a driver (`Mount::Riding`).
    GuestUse,
    /// The rider of the bike at this index (`Car::rider`: one of somebody's people, not the
    /// traffic's) comes off it: knocked off by a hit (`thrown`), or pulled off it; and whether
    /// it was his doing.
    RiderOff { car: usize, thrown: bool, by_player: bool },
}

/// Somebody told of an `Event`.
pub(crate) type Hear = fn(&mut Sim, &Event);

impl Sim {
    /// Tells whoever listens what has just happened (`Systems::hears`), at once and in order.
    pub(crate) fn tell(&mut self, ev: Event) {
        for hear in self.systems.hears {
            hear(self, &ev);
        }
    }
}
