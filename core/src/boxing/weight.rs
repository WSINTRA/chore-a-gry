//! The weight of a blow (task F7 of `harness/tasks/fight.md`; the rule `weight`): the picture
//! held on a blow for as long as it was hard (`pause`: a clean one 2 to 7 frames by the daze it
//! did, a knockdown 8, a punch on a guard 1, a guard broken 2), and the fight camera shaken by
//! a number of the fight's own (`Shake`: added to by a blow, falling away, drawn as its square
//! through smooth noise, a channel an axis) and not by the follow camera's, which the rest of
//! the game writes to. Functions of what became of a punch and plain values: `fight.rs` holds
//! the picture and draws the shake. The author picks the numbers by playing (`Pause`, the
//! presets `box tune pause scaled|a|b`).
use super::contact::Outcome;
use super::Move;
use crate::math::{V3, v3};

/// How the frames of a clean blow are chosen: by the daze it did (the default), or one of the
/// two fixed sets to try against it (a jab, a heavy punch, a knockdown: 3 / 5 / 7, 4 / 6 / 8).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Pause {
    #[default]
    Scaled,
    A,
    B,
}

impl Pause {
    /// The preset called `name` (`box tune pause <name>`).
    pub(crate) fn named(name: &str) -> Option<Pause> {
        Some(match name {
            "scaled" => Pause::Scaled,
            "a" => Pause::A,
            "b" => Pause::B,
            _ => return None,
        })
    }

    pub(crate) fn name(self) -> &'static str {
        match self {
            Pause::Scaled => "scaled",
            Pause::A => "a",
            Pause::B => "b",
        }
    }
}

/// The frames (at 60 a second) the picture holds on a punch of `mv` that came to `outcome`
/// (none: it is not held).
pub(crate) fn pause(outcome: Outcome, mv: Move, preset: Pause) -> f32 {
    match outcome {
        Outcome::Blocked { broke: false } => 1.0,
        Outcome::Blocked { broke: true } => 2.0,
        Outcome::Clean { down, daze, .. } => {
            let set = |f: (f32, f32, f32)| if down { f.2 } else if mv.heavy() { f.1 } else { f.0 };
            match preset {
                Pause::Scaled if down => 8.0,
                Pause::Scaled => (2.0 + daze * 22.0).round().clamp(2.0, 7.0),
                Pause::A => set((3.0, 5.0, 7.0)),
                Pause::B => set((4.0, 6.0, 8.0)),
            }
        }
        Outcome::Slipped | Outcome::Shoved | Outcome::Glanced { .. } => 0.0,
    }
}

/// The fight camera's own shake: 0 to 1, added to by a blow, falling away.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Shake {
    k: f32,
}

/// How fast the shake falls, a second; how far the camera goes at the most (the square of a
/// shake of 1), metres; and how quickly the noise it is drawn with wanders, a second.
const FALL: f32 = 0.8;
const MOST: f32 = 0.3;
const WANDER: f32 = 9.0;

impl Shake {
    /// A blow, as hard as `k` (`Blow::shake`'s: about 0.15 to 0.5).
    pub(crate) fn add(&mut self, k: f32) {
        self.k = (self.k + k).min(1.0);
    }

    /// One step of `dt` seconds.
    pub(crate) fn fall(&mut self, dt: f32) {
        self.k = (self.k - FALL * dt).max(0.0);
    }

    pub(crate) fn now(&self) -> f32 {
        self.k
    }

    /// Where the camera is put off its place by it at the clock `t`, metres: as the square of
    /// the shake, along each axis by a noise of its own.
    pub(crate) fn offset(&self, t: f32) -> V3 {
        let a = self.k * self.k * MOST;
        if a <= 0.0 {
            return v3(0.0, 0.0, 0.0);
        }
        let u = t * WANDER;
        v3(noise(u, 0.0), noise(u, 31.7) * 0.7, noise(u, 67.3)) * a
    }
}

/// Smooth noise, -1 to 1, at `u` on the channel `seed`: values at whole steps, eased between.
fn noise(u: f32, seed: f32) -> f32 {
    let at = |i: f32| {
        let s = ((i + seed) * 12.9898).sin() * 43758.547;
        (s - s.floor()) * 2.0 - 1.0
    };
    let i = u.floor();
    let f = u - i;
    let e = f * f * (3.0 - 2.0 * f);
    at(i) + (at(i + 1.0) - at(i)) * e
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clean(daze: f32, down: bool) -> Outcome {
        Outcome::Clean { counter: false, down, daze }
    }

    #[test]
    fn the_picture_holds_as_long_as_the_blow_was_hard() {
        let p = Pause::Scaled;
        assert_eq!(pause(clean(0.07, false), Move::Jab, p), 4.0, "a jab");
        assert_eq!(pause(clean(0.165, false), Move::Cross, p), 6.0, "a cross");
        assert_eq!(pause(clean(0.3, false), Move::Hook, p), 7.0, "a counter hook");
        assert_eq!(pause(clean(0.01, false), Move::Jab, p), 2.0, "never under two");
        assert_eq!(pause(clean(0.4, true), Move::Hook, p), 8.0, "a knockdown");
        assert_eq!(pause(Outcome::Blocked { broke: false }, Move::Cross, p), 1.0, "on a guard");
        assert_eq!(pause(Outcome::Blocked { broke: true }, Move::Cross, p), 2.0, "a guard broken");
        assert_eq!(pause(Outcome::Slipped, Move::Cross, p), 0.0);
        assert_eq!(pause(clean(0.07, false), Move::Jab, Pause::A), 3.0);
        assert_eq!(pause(clean(0.2, false), Move::Hook, Pause::B), 6.0);
        assert_eq!(pause(clean(0.2, true), Move::Hook, Pause::A), 7.0);
        assert_eq!(Pause::named("b"), Some(Pause::B));
    }

    #[test]
    fn the_shake_falls_away_and_its_noise_is_smooth() {
        let mut s = Shake::default();
        s.add(0.4);
        s.add(0.9);
        assert_eq!(s.now(), 1.0);
        for _ in 0..60 {
            s.fall(1.0 / 60.0);
        }
        assert!((s.now() - 0.2).abs() < 1e-3, "{}", s.now());
        // smooth: a frame moves it a little, never a jump
        s.add(0.8);
        let mut last = s.offset(0.0);
        for k in 1..600 {
            let o = s.offset(k as f32 / 600.0);
            assert!((o - last).norm() < 0.03, "a jump at {k}");
            assert!(o.norm() <= MOST * 1.8);
            last = o;
        }
        assert_eq!(Shake::default().offset(1.0).norm(), 0.0);
    }
}
