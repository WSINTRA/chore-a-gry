//! Places by name, at run time: the same lookup the harness's `place <name>` command uses
//! (`App::command` calls `find` too), so story files never hold coordinates and keep working when
//! the town is redrawn.

/// Where a named place is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// The middle of the place.
    pub cx: f32,
    pub cz: f32,
    /// The pavement in front of it, where `place <name>` stands the player.
    pub x: f32,
    pub z: f32,
    /// Unit vector from that spot towards the place (the way someone stood there looks).
    pub fx: f32,
    pub fz: f32,
}

impl Spot {
    /// Heading (0 = +z) of someone looking at the place from in front of it.
    pub fn heading(&self) -> f32 {
        self.fx.atan2(self.fz)
    }
    /// A point `right` metres to the right of and `fwd` metres towards the place from the spot.
    pub fn front(&self, right: f32, fwd: f32) -> (f32, f32) {
        // facing (fx, fz), the right hand is (-fz, fx)
        (self.x + self.fx * fwd - self.fz * right, self.z + self.fz * fwd + self.fx * right)
    }
}

/// Finds a place by any part of its name (any case), in whichever town is being played.
pub fn find(name: &str) -> Option<Spot> {
    let want = name.trim().to_lowercase();
    if want.is_empty() {
        return None;
    }
    // (middle, the way its front looks, how far out the pavement in front of it is)
    let found: Option<((f32, f32), (f32, f32), f32)> = if crate::roads::on() {
        crate::roads::net().layout.place(&want).map(|l| ((l.x, l.z), (l.face[0], l.face[1]), l.half.max(8.0) + 2.0))
    } else {
        crate::plan::plan().landmarks.iter().find(|l| l.name.to_lowercase().contains(&want)).map(|l| (l.pos(), [(0.0, -1.0), (0.0, 1.0), (-1.0, 0.0), (1.0, 0.0)][l.rot as usize], 31.0))
    };
    let ((cx, cz), (dx, dz), out) = found?;
    Some(Spot { cx, cz, x: cx + dx * out, z: cz + dz * out, fx: -dx, fz: -dz })
}
