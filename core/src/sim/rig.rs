//! The back door: the simulation's people, vehicles and player, open to change as one likes.
//!
//! For the harness's commands (`app/commands.rs` and the commands the features answer
//! themselves), the tools that puppet people for it (`puppets.rs`, `carrying.rs`, `dev.rs`),
//! the start position the page asks for, and tests outside `sim/` setting a scene. Nothing in
//! play goes through it: a feature reads by `sim::Known`, changes by a verb (`sim/verbs.rs`)
//! or a cue, and holds what it brought in itself by its `sim::Mine`. One word to look for.
use super::*;

/// All three, to change. See the module.
pub(crate) struct Rig<'a> {
    /// The player, workings and all.
    pub(crate) him: &'a mut Player,
    /// Everybody about.
    pub(crate) people: &'a mut Vec<Human>,
    /// Every vehicle about.
    pub(crate) vehicles: &'a mut Vec<Car>,
    /// The map as built so far (a test's wall, a tile made and not let in): the tests' only.
    #[cfg(test)]
    pub(crate) town: &'a mut World,
}

impl Sim {
    /// The harness's and the tests' way in. See the module.
    pub(crate) fn rig(&mut self) -> Rig<'_> {
        Rig {
            him: &mut self.player,
            people: &mut self.humans,
            vehicles: &mut self.cars,
            #[cfg(test)]
            town: &mut self.world,
        }
    }
}
