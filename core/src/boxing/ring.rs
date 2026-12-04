//! A ring-side camera for the fair fight (task F10 of `harness/tasks/fight.md`; the rule
//! `ringcam`): in a bout with one man the fight camera stands side-on to the two of them, near,
//! so that the gap between them runs across the picture, where it can be judged, and not into
//! it (`ring_view`); it keeps to the side it is on as the men circle, changing only when that
//! side has been blocked for more than a second (`Side`), and never turns faster than a quarter
//! turn a second (`turn`). The street fight keeps its view over his shoulder. Functions of plain
//! values: `fight::Boxing::box_camera` gathers them and frames the picture.

use crate::math::wrap_angle;

/// How far round from the line between the men the camera stands, radians; how far off it is
/// (and more for each metre between them: at 1.2 m apart 3.0 m, where the gap between them is a
/// fifth of the picture's width; the task's 3.2 m + 0.6 a metre gives under a seventh); how
/// high; the fastest it turns, radians a second; how long the side it is on may be blocked
/// before it goes round to the other, seconds.
pub(crate) const ROUND: f32 = 1.25;
pub(crate) const DIST: (f32, f32) = (2.3, 0.6);
pub(crate) const HIGH: f32 = 1.45;
pub(crate) const TURN: f32 = std::f32::consts::FRAC_PI_2;
pub(crate) const BLOCKED: f32 = 1.0;

/// Where the camera wants to be: its heading (the way it looks, as the fight camera's `yaw`),
/// how far from the middle of the two men it stands and how high. `sep`: the men's distance
/// apart; `base`: the heading from the player to the other man; `side`: 1 or -1, the side of
/// the line it is on; `orbit`: the mouse's swing round them.
pub(crate) fn ring_view(sep: f32, base: f32, side: f32, orbit: f32) -> (f32, f32, f32) {
    (base + side * ROUND + orbit, DIST.0 + DIST.1 * sep.min(4.0), HIGH)
}

/// The side of the line between the men the camera keeps to, and how long that side has been
/// blocked (an onlooker in the lens).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Side {
    /// 1 or -1; 0 until the ring camera first frames them.
    on: f32,
    blocked: f32,
}

impl Side {
    /// The side to stand on: the one it is on, or at first the side the camera `cur` already
    /// is on (round from `base`, the heading from the player to the other man).
    pub(crate) fn on(&mut self, cur: f32, base: f32) -> f32 {
        if self.on == 0.0 {
            self.on = if wrap_angle(cur - base) < 0.0 { -1.0 } else { 1.0 };
            self.blocked = 0.0;
        }
        self.on
    }

    /// Whether the heading it wants on its side had someone in the lens this step of `dt`:
    /// blocked for more than `BLOCKED` together, it goes to the other side.
    pub(crate) fn blocked(&mut self, blocked: bool, dt: f32) {
        self.blocked = if blocked { self.blocked + dt } else { 0.0 };
        if self.blocked > BLOCKED {
            self.on = -self.on;
            self.blocked = 0.0;
        }
    }

    /// The ring camera has let go (the bout is over, or it is another fight's camera).
    pub(crate) fn clear(&mut self) {
        *self = Side::default();
    }
}

/// The camera's heading `cur` turned toward `want` over `dt`: eased (`ease` a second) and
/// never faster than `TURN`.
pub(crate) fn turn(cur: f32, want: f32, ease: f32, dt: f32) -> f32 {
    let d = wrap_angle(want - cur);
    let step = (d * (ease * dt).min(1.0)).clamp(-TURN * dt, TURN * dt);
    wrap_angle(cur + step)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_on_near_and_low_and_the_gap_across_the_picture() {
        let (yaw, dist, high) = ring_view(1.2, 0.3, 1.0, 0.0);
        assert!((yaw - (0.3 + ROUND)).abs() < 1e-6);
        assert!((dist - 3.02).abs() < 1e-5 && high == HIGH);
        // the camera looks along `yaw`: the line between the men is 1.25 rad off it, so the
        // gap shows across the picture by sin(1.25) of itself, nine tenths
        assert!(ROUND.sin() > 0.9);
        let (yaw, _, _) = ring_view(1.2, 0.3, -1.0, 0.5);
        assert!((yaw - (0.3 - ROUND + 0.5)).abs() < 1e-6);
    }

    #[test]
    fn it_keeps_its_side_as_the_men_circle_and_goes_round_only_when_blocked_a_second() {
        let mut s = Side::default();
        assert_eq!(s.on(0.5, 0.0), 1.0);
        // the men go round a full turn: the side stays
        for k in 0..400 {
            let base = k as f32 * 0.02;
            s.blocked(false, 0.016);
            assert_eq!(s.on(base + 3.0, base), 1.0);
        }
        // blocked under a second: stays
        for _ in 0..55 {
            s.blocked(true, 1.0 / 60.0);
        }
        assert_eq!(s.on(0.0, 0.0), 1.0);
        s.blocked(false, 1.0 / 60.0);
        // blocked over a second: goes round
        for _ in 0..62 {
            s.blocked(true, 1.0 / 60.0);
        }
        assert_eq!(s.on(0.0, 0.0), -1.0);
        s.clear();
        assert_eq!(s.on(-0.4, 0.0), -1.0, "first on the side it already is");
    }

    #[test]
    fn it_never_turns_faster_than_a_quarter_turn_a_second() {
        let mut yaw = 0.0f32;
        let dt = 1.0 / 60.0;
        for _ in 0..60 {
            let was = yaw;
            yaw = turn(yaw, 3.0, 5.0, dt);
            assert!(wrap_angle(yaw - was).abs() <= TURN * dt + 1e-6);
        }
        assert!((yaw - TURN).abs() < 0.05, "a second at the most turns a quarter: {yaw}");
        // and eases into a near one
        let y = turn(0.0, 0.01, 5.0, dt);
        assert!(y > 0.0 && y < 0.01);
    }
}
