//! What the simulation is handed to run: the systems of its step, by whoever makes it.
//!
//! The simulation names no feature. The shell lists the systems (`app/systems.rs`: the
//! simulation's own first, then each feature's, in the order that is the game's behaviour)
//! and makes the simulation with the list (`Sim::with`); the step runs what it was given.
//! Plain data and function pointers: the step costs what a call by name did and keeps
//! nothing of its own for them.
use super::{Phase, Prompt, Step};

/// The systems a simulation runs (`Sim::with`).
pub(crate) struct Systems {
    /// The systems of the step (`Sim::step`), each file's own list: the phases run in order
    /// (`Phase::ALL`) and, within a phase, these lists one after another, each from its first
    /// entry.
    pub(crate) steps: &'static [&'static [(Phase, Step)]],
    /// The prompts for the use key (`Sim::prompt`), each file's own list: the first that has
    /// one wins, over the vehicle's.
    pub(crate) prompts: &'static [&'static [Prompt]],
}
