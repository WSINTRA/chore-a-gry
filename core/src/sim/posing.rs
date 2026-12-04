//! The simulation as the renderer and the shell's snapshot read it: everything, to look at.
//!
//! Posing reads all of every person and vehicle every frame, and all of him (his moves, his
//! fall, his boarding, his gesture); the snapshot, the HUD and the photo mode tell the page the
//! same things. A question each (`sim::Known`) would be the records again, slower, so this one
//! view is left open on purpose and says so: read-only, the three lists whole. It is not one
//! of `Known`'s questions: the story's director cannot reach it, and a feature that asks who is
//! where asks `Known`.
use super::*;

/// Him, everybody and every vehicle, to pose and to describe. See the module.
pub struct Posing<'a> {
    /// The player, workings and all.
    pub(crate) him: &'a Player,
    /// Everybody about, in the order they came.
    pub(crate) people: &'a [Human],
    /// Every vehicle about, in the order they came.
    pub(crate) vehicles: &'a [Car],
}

/// The map's tiles made and dropped since they were last taken: each made tile with its parts
/// to draw, each dropped one by its place.
pub struct Tiles {
    pub(crate) made: Vec<((i32, i32), crate::meshgen::Parts)>,
    pub(crate) dropped: Vec<(i32, i32)>,
}

impl Sim {
    /// The tiles made and dropped since this was last asked, handed over once to whoever
    /// draws the map (`Render::sync`): the simulation keeps none of them after.
    pub(crate) fn take_tiles(&mut self) -> Tiles {
        Tiles { made: std::mem::take(&mut self.world.new_geo), dropped: std::mem::take(&mut self.world.dropped) }
    }

    /// The town to pose and to describe to the page: for `render/` and the shell.
    pub fn posing(&self) -> Posing<'_> {
        Posing { him: &self.player, people: &self.humans, vehicles: &self.cars }
    }
}
