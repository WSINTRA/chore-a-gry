//! A trap's driver by pace and effort (the rule `drive`): any driver on the box, his own and
//! anyone else's (a match's rival is posed the same). Read from the trap alone (`sim::Car`): its
//! pace, Shift's ask for more (`push`), the reins held in (`hb`), and a match's break into a
//! canter (`trot_broke`, `sim::TrapHeld`); nothing of a match is named here.
//!
//! - stood and at a walk: sat up, loose, the hands low and easy;
//! - at a working trot: forward, the hands out, the reins shortened;
//! - asked for more (Shift; a match's lengthened trot, or a canter): further forward, the hands
//!   working the reins in time with the stride, a rock with it, and the mouth calling him on;
//! - pulled back (Space): sat back, the hands drawn in to him;
//! - the moment he breaks: a jolt, thrown back and forward again.
//!
//! Off, he sits as he always has (`rein_hands`, a lean of 0.06) whatever the trap does.
use super::people::Gait;
use crate::math::{v3, V3};
use crate::models::HIP_Y;
use crate::sim::{Car, Driver, TRAP_TROT, TRAP_WALK};
use std::f32::consts::TAU;

/// What a driver is doing, by what his trap says (`effort`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Effort {
    /// Stood or at a walk.
    Walk,
    /// A working trot.
    Trot,
    /// Asking for more: Shift held (a match's lengthened trot, a canter out of one).
    Push,
    /// The reins held in with the trap still going: pulling him back.
    Pull,
    /// Broken into a canter in a match and not asked on: the moment of the break and after.
    Break,
}

impl Effort {
    /// Its name for the snapshot and the docs.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Effort::Walk => "walk",
            Effort::Trot => "trot",
            Effort::Push => "push",
            Effort::Pull => "pull",
            Effort::Break => "break",
        }
    }
}

/// What a trap's driver is doing, from the trap alone. The reins held in (Space) or pulling up
/// (S) are a pull while he still goes faster than a walk: held in at a walk is how a walk is
/// driven. (Somebody else's trap broken and not pushed is being pulled back: a match's rival
/// pulls by easing off, not with the brake.)
pub(crate) fn effort(c: &Car) -> Effort {
    let v = c.fwd();
    if (c.hb || c.throttle < 0.0) && v > TRAP_WALK + 0.6 {
        Effort::Pull
    } else if c.trot_broke && !c.push && c.driver != Driver::Player {
        Effort::Pull
    } else if c.trot_broke && !c.push {
        Effort::Break
    } else if c.push && v > TRAP_TROT * 0.8 {
        Effort::Push
    } else if v > (TRAP_WALK + TRAP_TROT) * 0.5 {
        Effort::Trot
    } else {
        Effort::Walk
    }
}

/// How far forward he sits (the chest's lean, radians; back is negative) and where his hands
/// are (left, right: his own space, as `rein_hands`), for each.
fn target(e: Effort) -> (f32, [V3; 2]) {
    let at = |x: f32, y: f32, z: f32| [v3(x, HIP_Y + y, z), v3(-x, HIP_Y + y + 0.01, z + 0.01)];
    match e {
        Effort::Walk => (0.0, at(0.105, 0.24, 0.29)),
        Effort::Trot => (0.20, at(0.085, 0.33, 0.43)),
        Effort::Push | Effort::Break => (0.27, at(0.08, 0.36, 0.47)),
        Effort::Pull => (-0.22, at(0.095, 0.42, 0.19)),
    }
}

/// How fast he goes from one way of sitting to the next (of the way, a second), and how long the
/// jolt of a break lasts, seconds.
const EASE: f32 = 4.0;
const JOLT: f32 = 1.1;

/// One driver's body as it is now: eased from one effort to the next.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drive {
    lean: f32,
    hands: [V3; 2],
    /// How much of the rein work, the rock and the call is on, 0..1.
    work: f32,
    /// Seconds since the trap broke into a canter (the jolt), and whether it was broken last frame.
    jolt: f32,
    broke: bool,
    /// The last effort read (for the snapshot and the scenario).
    pub(super) effort: Effort,
    /// What the driver does on the box this frame (`sim::BoxActs`: a gesture and its seconds;
    /// 0 none), for somebody else's trap.
    pub(super) cued: (u8, f32),
}

impl Default for Drive {
    fn default() -> Self {
        let (lean, hands) = target(Effort::Walk);
        Drive { lean, hands, work: 0.0, jolt: JOLT, broke: false, effort: Effort::Walk, cued: (0, 0.0) }
    }
}

impl Drive {
    /// One frame on the trap `c`.
    pub(super) fn step(&mut self, c: &Car, dt: f32) {
        let e = effort(c);
        self.effort = e;
        let (lean, hands) = target(e);
        let k = 1.0 - (-EASE * dt).exp();
        self.lean += (lean - self.lean) * k;
        for (h, t) in self.hands.iter_mut().zip(hands) {
            *h += (t - *h) * k;
        }
        let work = if matches!(e, Effort::Push) { 1.0 } else { 0.0 };
        self.work += (work - self.work) * (1.0 - (-6.0 * dt).exp());
        if c.trot_broke && !self.broke {
            self.jolt = 0.0;
        }
        self.broke = c.trot_broke;
        self.jolt = (self.jolt + dt).min(JOLT);
    }

    /// Sets the driver's lean, his hands on the reins and his head, and (if nothing else is
    /// moving his mouth) his call; `stride` is the trap's (`Car::stride`), `t` the clock.
    /// Returns the hands it set (for the reins).
    pub(super) fn pose(&self, gait: &mut Gait, stride: f32, t: f32) -> ([V3; 2], [f32; 2]) {
        let ph = stride.fract() * TAU;
        // the rock: forward on each stride's push, back as it lands
        let rock = 0.06 * self.work * ph.sin();
        // the jolt: thrown back as the cob surges, then forward against the reins, settling
        let j = self.jolt;
        let jolt = if j < JOLT { -0.32 * (-4.5 * j).exp() * (j * 11.0).sin() } else { 0.0 };
        let yank = if j < JOLT { 0.09 * (-5.0 * j).exp() * (j * 11.0).sin().max(0.0) } else { 0.0 };
        gait.duck = self.lean + rock + jolt;
        // rein work: the hands take and give in turn, in time with the stride
        let give = 0.045 * self.work * ph.sin();
        let mut hands = self.hands;
        hands[0].z += give + yank + 0.5 * rock;
        hands[1].z += -give + yank + 0.5 * rock;
        hands[0].y += 0.015 * self.work * (ph * 2.0).cos();
        hands[1].y += 0.015 * self.work * (ph * 2.0 + 1.0).cos();
        // the reins' own give at an easy pace, as ever
        let easy = 0.012 * (1.0 - self.work) * (t * 2.1).sin();
        hands[0].y += easy;
        hands[1].y -= easy;
        // the head: up and on at him when he asks, down a little hauling him in
        gait.look.1 += 0.07 * self.work + 0.25 * jolt + if self.effort == Effort::Pull { -0.04 } else { 0.0 };
        // calling him on: a word every second and a half or so, the mouth open on it
        if gait.perf.talk == 0.0 && self.work > 0.05 {
            let c = (t * 0.7).fract();
            let open = if c < 0.35 { (c / 0.35 * std::f32::consts::PI).sin() } else { 0.0 };
            gait.perf.talk = 0.75 * self.work * open;
            gait.perf.wide = 0.3;
        }
        (hands, [1.0, 1.0])
    }
}

/// A gesture made up on the box (`gesture::on_box`: `winarm`, `losenod`, as `gait.perf` has it):
/// the right hand taken off the reins to it as far as it wants, the left kept on them. Any other
/// gesture, or none, leaves the hands as they are. (Not behind the rule `drive`: nothing moves
/// until a match cues one.)
pub(super) fn on_box(gait: &mut Gait, hands: ([V3; 2], [f32; 2])) -> ([V3; 2], [f32; 2]) {
    let g = gait.perf.gesture;
    if !crate::gesture::on_box(g) {
        return hands;
    }
    let b = crate::gesture::body(g, gait.perf.gesture_t, gait.t, true);
    let Some((at, w)) = b.hands else { return hands };
    let (mut h, k) = hands;
    h[1] += (at[1] - h[1]) * w[1];
    if w[1] > 0.5 {
        gait.grip[1] = b.hand[1];
    }
    (h, k)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::CarKind;

    fn trap(v: f32) -> Car {
        Car { kind: CarKind::Trap, driver: Driver::Ai, vz: v, h: 0.0, ..Default::default() }
    }

    /// The effort is read from the trap: its pace, Shift, the reins, a match's break.
    #[test]
    fn the_effort_is_what_the_trap_says() {
        assert_eq!(effort(&trap(0.0)), Effort::Walk);
        assert_eq!(effort(&trap(TRAP_WALK)), Effort::Walk);
        assert_eq!(effort(&trap(TRAP_TROT)), Effort::Trot);
        assert_eq!(effort(&Car { push: true, ..trap(7.0) }), Effort::Push);
        assert_eq!(effort(&Car { hb: true, ..trap(4.0) }), Effort::Pull);
        assert_eq!(effort(&Car { trot_broke: true, push: true, ..trap(9.7) }), Effort::Push);
        assert_eq!(effort(&Car { trot_broke: true, ..trap(9.7) }), Effort::Pull);
        assert_eq!(effort(&Car { trot_broke: true, driver: Driver::Player, ..trap(9.7) }), Effort::Break);
    }

    /// He leans forward at a trot, further pushing, back pulling; the break jolts him back first.
    #[test]
    fn he_leans_by_his_effort_and_jolts_at_a_break() {
        let settle = |c: &Car| {
            let mut d = Drive::default();
            for _ in 0..240 {
                d.step(c, 1.0 / 60.0);
            }
            d
        };
        let (walk, trot, push, pull) = (settle(&trap(1.0)), settle(&trap(TRAP_TROT)), settle(&Car { push: true, ..trap(7.5) }), settle(&Car { hb: true, ..trap(3.0) }));
        assert!(walk.lean.abs() < 0.02 && trot.lean > 0.15 && push.lean > trot.lean && pull.lean < -0.15);
        assert!(trot.hands[1].z > walk.hands[1].z + 0.1 && pull.hands[1].z < walk.hands[1].z - 0.05);
        let mut d = trot;
        let broke = Car { trot_broke: true, push: true, ..trap(8.0) };
        let mut g = Gait::on_foot(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
        let mut least = f32::MAX;
        for _ in 0..12 {
            d.step(&broke, 1.0 / 60.0);
            d.pose(&mut g, 0.0, 0.0);
            least = least.min(g.duck - d.lean);
        }
        assert!(least < -0.15, "thrown back {least}");
    }
}
