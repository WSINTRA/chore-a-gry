//! Verbs: what a feature asks of the people, the vehicles and him that are not its own.
//!
//! The rule (docs/MAINTENANCE_REVIEW.md, M34 (j)): a feature reads the town by a question
//! (`sim::Known`), holds what it brought in itself by its `sim::Mine`, and changes anything
//! else by one of these. A verb is in the caller's terms (he is paid, he is kept out of a
//! horse) and hides which fields of which record it takes; a cue of the story's that means the
//! same thing calls the same verb (`sim/cue.rs`). A new one goes here when a feature needs to
//! change what is not its own, and only then: the harness has `sim::Rig`.
use super::*;

impl Sim {
    // ---- him
    /// Money into his pocket, or out of it (`n` below nothing).
    pub(crate) fn pay(&mut self, n: i64) {
        self.player.cash += n;
    }

    /// His health made whole.
    pub(crate) fn mend(&mut self) {
        self.player.hp = 100.0;
    }

    /// Whom he is drawn as from now, and nothing else of him changed (the Genie's bag; a scene
    /// that changes who is played, with his things put by, is `play_as`).
    pub(crate) fn played_as(&mut self, look: Option<CastId>) {
        self.player.look = look;
    }

    /// He is kept out of something solid that is a feature's and no wall of the map's (a horse,
    /// a sheep): stood at this point, on the ground he was on.
    pub(crate) fn nudge_him(&mut self, x: f32, z: f32) {
        self.player.x = x;
        self.player.z = z;
    }

    /// He is sat in a vehicle that somebody else drives, where he is: nothing else of him moves.
    pub(crate) fn ride_in(&mut self, car: u32) {
        self.player.car = Some(car);
    }

    /// He is out of what he was sat in and on his feet at a point, stood still.
    pub(crate) fn alight(&mut self, x: f32, z: f32) {
        let p = &mut self.player;
        p.car = None;
        p.x = x;
        p.z = z;
        p.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        p.speed = 0.0;
    }

    // ---- a vehicle
    /// A vehicle is made as good as it ever was, if still about.
    pub(crate) fn mend_car(&mut self, id: u32) {
        if let Some(c) = self.car_mut(id) {
            c.hp = c.kind.spec().hp;
        }
    }
}
