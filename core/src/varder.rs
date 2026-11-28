//! His varder on The Green (assets/vardo.py, placed by `town/places/camp.rs`): where its steps,
//! footboard, doorway and back window are, shared by what has him go in and come out
//! (`story/director/bed.rs`, the actions `bed` and `rise`: `gesture/varder.rs`) and what draws
//! its doors and its lamp (`render/varder.rs`).
//!
//! The baked model is an open-lot bow-top: its front is open, with curtains tied back. Its
//! doors are not in it: a pair of leaves hung in the opening, hinged at the wing boards and
//! opening outwards over the footboard, with a planted frame filling the opening either side of
//! them, are drawn by the renderer (`render/varder.rs`), so that they can swing.
//!
//! Model space is the Blender script's: x forward (towards the shafts and the steps), y to the
//! wagon's left, z up, the origin on the ground under the middle of the bed. In the town the
//! wagon is drawn up square (x east), so a point of the model is at (`ox + x`, `gy + z`,
//! `oz - y`).
use crate::math::{v3, V3};
use crate::world::ground_y;

/// Where the wagon is drawn up, from the middle of The Green (`town/places/camp.rs`: its back at
/// (-20, -16) from the green's middle; the model's origin is 1.6 m on from its back).
const AT: (f32, f32) = (-20.0, -16.0);
const BACK_TO_ORIGIN: f32 = 1.6;

/// The top of the floor inside, and of the footboard at the door.
pub const FLOOR: f32 = 1.05;
/// The front of the body (the doorway's plane), and its back.
pub const FRONT: f32 = 1.6;
pub const BACK: f32 = -1.6;
/// The top of the board across the bottom of the doorway (the sill he steps over).
pub const SILL: f32 = FLOOR + 0.33;
/// The four treads of the steps, top first: (x of the middle, height of the top).
pub const TREADS: [(f32, f32); 4] = [(2.189, 0.89), (2.336, 0.665), (2.484, 0.44), (2.632, 0.215)];
/// Where he stands on the footboard (it runs from the doorway to 2.09).
pub const ON_FOOTBOARD: f32 = 1.85;
/// Where he stands at the foot of the steps to go up them (facing them), and where he stops
/// when he has come down (facing the green).
pub const FOOT_UP: f32 = 3.0;
pub const FOOT_DOWN: f32 = 3.3;

/// The doors: each leaf hinged at the inner edge of a wing board (y = +-`HINGE_Y`), `LEAF_W`
/// wide, from just over the sill to under the crown board; shut, they meet in the middle.
pub const HINGE_X: f32 = FRONT + 0.022;
pub const HINGE_Y: f32 = 0.47;
pub const LEAF_W: f32 = 0.46;
pub const LEAF_T: f32 = 0.028;
pub const LEAF_BOTTOM: f32 = SILL + 0.01;
pub const LEAF_TOP: f32 = 2.66;
/// How far open they swing, radians (outwards, a little past square to the front).
pub const OPEN: f32 = 1.75;
/// The knob, along the leaf from its hinge, and its height.
pub const KNOB: f32 = 0.36;
pub const KNOB_Z: f32 = FLOOR + 0.62;
/// The glazed top of each leaf: its middle along the leaf, its bottom and top.
pub const PANE_AT: f32 = 0.23;
pub const PANE_W: f32 = 0.30;
pub const PANE_Z: (f32, f32) = (1.98, 2.48);

/// The back window's glass: its middle (x, z) and size (across, high).
pub const WINDOW: (f32, f32) = (BACK - 0.012, 2.22);
pub const WINDOW_SIZE: (f32, f32) = (0.40, 0.36);

/// What the town shows of the varder this frame (the story's director says: `varder_show`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Show {
    /// How far open its doors are, radians (`OPEN` wide open).
    pub door: f32,
    /// He is inside, behind its doors: he is not drawn.
    pub hidden: bool,
    /// The lamp is lit (behind the glass of its doors and its back window).
    pub lamp: bool,
    /// The small marker at the foot of its steps: where (x, z).
    pub marker: Option<(f32, f32)>,
}

/// The varder in the town.
#[derive(Clone, Copy, Debug)]
pub struct Home {
    /// The model's origin, x and z, and the ground it stands on.
    pub ox: f32,
    pub oz: f32,
    pub gy: f32,
}

impl Home {
    /// A point of the model in the world.
    pub fn at(&self, x: f32, y: f32, z: f32) -> V3 {
        v3(self.ox + x, self.gy + z, self.oz - y)
    }
    /// A point of the model on the ground plan: (x, z).
    pub fn plan(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x, self.oz - y)
    }
    /// The heading of someone facing the wagon's back from its steps (facing -x), and facing out.
    pub const UP: f32 = -std::f32::consts::FRAC_PI_2;
    pub const OUT: f32 = std::f32::consts::FRAC_PI_2;
}

/// His varder, if the town has The Green.
pub fn home() -> Option<Home> {
    static HOME: std::sync::OnceLock<Option<Home>> = std::sync::OnceLock::new();
    *HOME.get_or_init(|| {
        let g = crate::roads::named::find("The Green")?;
        let (bx, bz) = (g.cx + AT.0, g.cz + AT.1);
        Some(Home { ox: bx + BACK_TO_ORIGIN, oz: bz, gy: ground_y(bx, bz) })
    })
}

/// A door's knob, in the model, with the leaf `open` radians out: `side` +1 for the leaf on the
/// wagon's left (y > 0), -1 for the other.
pub fn knob(open: f32, side: f32) -> (f32, f32) {
    (HINGE_X + KNOB * open.sin(), side * (HINGE_Y - KNOB * open.cos()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The varder is where the story's marks say it is: 02-the-green's `doorway` on its front,
    /// the chores' `bed` at the foot of its steps.
    #[test]
    fn the_varder_is_where_the_story_marks_it() {
        let h = home().expect("no Green");
        let s = crate::story::data::story();
        let mark = |scene: &str, id: &str| {
            let sc = s.scene(scene).unwrap();
            let m = sc.mark(id).unwrap();
            let g = crate::roads::named::find(&sc.place(&m.place).unwrap().name).unwrap();
            (g.cx + m.a, g.cz + m.b)
        };
        let (dx, dz) = mark("02-the-green", "doorway");
        let front = h.plan(FRONT, 0.0);
        assert!((dx - front.0).abs() < 0.05 && (dz - front.1).abs() < 0.05, "doorway {:?}, front {:?}", (dx, dz), front);
        let (bx, bz) = mark("days-chores", "bed");
        let foot = h.plan(FOOT_UP, 0.0);
        assert!((bx - foot.0).hypot(bz - foot.1) < 0.6, "bed {:?}, foot of the steps {:?}", (bx, bz), foot);
        assert!(TREADS.windows(2).all(|w| w[0].0 < w[1].0 && w[0].1 > w[1].1) && TREADS[0].1 < FLOOR);
        assert!(knob(0.0, 1.0).1 > 0.0 && knob(OPEN, 1.0).0 > HINGE_X + KNOB * 0.9);
    }
}
