//! MANTLE: the body for the climb up onto a wall or a car's roof (`sim/mantle.rs`, which
//! carries him up over `CLIMB_T`; this poses him to the same clock): his hands go to the edge
//! and plant on it, he presses himself up with his chest over it, a foot comes up onto the top,
//! and he stands. With the rule `mantle` off (`compare::Rule::Mantle`) there is no climb: he is
//! on top in one step, as before.
use super::blend::smoother;
use super::smooth;
use crate::math::{v3, V3};
use crate::sim::mantle::{Mantle, CLIMB_T};
use crate::sim::moves::Move;
use crate::sim::Player;

/// A climb under way, as posed: the simulation's, and how far through.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Climb {
    m: Mantle,
    u: f32,
}

/// The climb he is in, if he is in one.
pub(crate) fn of(p: &Player) -> Option<Climb> {
    let m = &p.moves;
    m.climb.filter(|_| m.state == Move::Climb).map(|c| Climb { m: c, u: (m.t / CLIMB_T).clamp(0.0, 1.0) })
}

impl Climb {
    /// How far through, 0..1.
    pub(crate) fn u(&self) -> f32 {
        self.u
    }

    /// How much of the figure is the climb's, 0..1: all of it from the start (his pose when it
    /// started handed over to the climb's by `onto`), let go as he stands.
    pub(crate) fn hold(&self) -> f32 {
        1.0 - smooth(self.u, 0.7, 1.0)
    }

    /// How far into the climb's own shape from the pose he was in when it started.
    pub(crate) fn onto(&self) -> f32 {
        smoother(self.u / 0.3)
    }

    /// How high the leading foot is brought up, 0..1, for how far under the top he caught it.
    pub(crate) fn step(&self) -> f32 {
        ((self.m.to.y - self.m.from.y) / 0.5).clamp(0.3, 1.0)
    }

    /// Where his hands go on the top, in the world (left, right; `heading` the way he faces),
    /// and how much they are on it, 0..1: reached for, planted, let go as he comes up.
    pub(crate) fn hands(&self, heading: f32) -> ([V3; 2], f32) {
        let u = self.u;
        // the face is 12 cm short of where he ends (`sim/moves.rs`: his radius and that past
        // it); the hands on its edge, a shoulder's width apart
        let edge = self.m.to - self.m.dir * 0.1 + v3(0.0, 0.03, 0.0);
        let side = v3(heading.cos(), 0.0, -heading.sin());
        let w = smoother(u / 0.15) * (1.0 - smooth(u, 0.4, 0.75));
        ([edge + side * 0.21, edge - side * 0.21], w)
    }
}
