//! MANTLE: getting up onto a wall or a car's roof, drawn as a climb. The simulation puts him on
//! top in one step (`sim/moves.rs`, `foot_vertical`: in the air against something whose top is
//! within `MANTLE` of his feet); this draws the body getting there over `CLIMB_T`: his hands go
//! to the edge and plant on it, he presses himself up with his chest over it, a foot comes up
//! onto the top, and he stands. The figure is drawn from where he was, catching up with where
//! the simulation has him by the end. The rule `mantle` turns it off (`compare::Rule::Mantle`):
//! drawn on top at once, as before.
use super::blend::smoother;
use super::smooth;
use crate::compare::{on, Rule};
use crate::math::{v3, V3};
use crate::sim::moves::Move;
use crate::sim::Player;

/// How long the climb takes to draw, seconds.
pub(crate) const CLIMB_T: f32 = 0.5;

/// A climb under way.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Climb {
    /// Seconds into it (a frame's on the frame it starts: that frame he is already climbing).
    pub(crate) t: f32,
    /// The frame it starts.
    pub(crate) fresh: bool,
    /// Where the simulation had his feet the frame before (in the air against the face), and
    /// where it put them (on top).
    from: V3,
    to: V3,
    /// How fast he was going up then, m/s.
    vy: f32,
    /// The way he climbs, level and of unit length.
    dir: V3,
}

/// What is kept from frame to frame: the simulation's last word on him, and a climb.
#[derive(Default)]
pub(crate) struct Watch {
    was: Option<(V3, Move, f32)>,
    climb: Option<Climb>,
}

/// Notices the simulation's step up onto a top (in the air one frame, landed the next higher
/// than he was: a landing proper is never above where he fell from) and runs the climb's clock.
/// Returns the climb under way. Called every frame he is posed on foot.
pub(crate) fn watch(w: &mut Watch, p: &Player, dt: f32) -> Option<Climb> {
    let now = v3(p.x, p.y, p.z);
    let state = p.moves.state;
    if let Some(c) = w.climb.as_mut() {
        c.t += dt;
        c.fresh = false;
        // done, or something else took him: a roll, the water, a jump off again, or put elsewhere
        let gone = (now - c.to).norm() > 1.5;
        if c.t >= CLIMB_T || gone || p.moves.swim || matches!(state, Move::Roll | Move::RollOut | Move::Air) {
            w.climb = None;
        }
    }
    if let Some((was, Move::Air, vy)) = w.was {
        let d = now - was;
        let level = v3(d.x, 0.0, d.z);
        if state != Move::Air && !p.moves.swim && d.y > 0.1 && level.norm() > 0.15 && level.norm() < 1.2 && on(Rule::Mantle) {
            w.climb = Some(Climb { t: dt, fresh: true, from: was, to: now, vy, dir: level.normalize() });
        }
    }
    w.was = Some((now, state, p.vy));
    w.climb
}

impl Climb {
    /// How far through, 0..1.
    pub(crate) fn u(&self) -> f32 {
        (self.t / CLIMB_T).clamp(0.0, 1.0)
    }

    /// How much of the figure is the climb's, 0..1: all of it from the start (his pose when it
    /// started handed over to the climb's by `onto`), let go as he stands.
    pub(crate) fn hold(&self) -> f32 {
        1.0 - smooth(self.u(), 0.7, 1.0)
    }

    /// How far into the climb's own shape from the pose he was in when it started.
    pub(crate) fn onto(&self) -> f32 {
        smoother(self.u() / 0.3)
    }

    /// Where his feet are drawn against where the simulation has them (`to`): from where he
    /// was to on top. Carried on up by the speed he came with to where his hips are a third of
    /// a metre over the top (or where he is, if higher) while his hands go onto it and press,
    /// then up from there as he stands, and over onto it only once his feet are up to the top.
    pub(crate) fn offset(&self) -> V3 {
        const PRESS: f32 = 0.35;
        let u = self.u();
        let rise = self.from.y - self.to.y;
        let press = (rise + 0.2).max(-0.5).min(0.0);
        // (a cubic stays one way while its rates are under three times its average one)
        let (s1, s2) = ((press - rise) / PRESS, -press / (1.0 - PRESS));
        let m1 = s2.min(3.0 * s1);
        let y = if u < PRESS {
            let m0 = (self.vy * CLIMB_T).clamp(-0.5, 3.0 * s1);
            hermite(rise, m0, press, m1, u / PRESS, PRESS)
        } else {
            hermite(press, m1, 0.0, 0.0, (u - PRESS) / (1.0 - PRESS), 1.0 - PRESS)
        };
        let level = v3(self.from.x - self.to.x, 0.0, self.from.z - self.to.z) * (1.0 - smoother((u - 0.35) / 0.65));
        level + v3(0.0, y, 0.0)
    }

    /// How high the leading foot is brought up, 0..1, for how far under the top he is.
    pub(crate) fn step(&self) -> f32 {
        ((self.to.y - self.from.y) / 0.5).clamp(0.3, 1.0)
    }

    /// Where his hands go on the top, in the world (left, right; `heading` the way he faces),
    /// and how much they are on it, 0..1: reached for, planted, let go as he comes up.
    pub(crate) fn hands(&self, heading: f32) -> ([V3; 2], f32) {
        let u = self.u();
        // the face is 12 cm short of where it put him (`sim/moves.rs`: his radius and that
        // past it); the hands on its edge, a shoulder's width apart
        let edge = self.to - self.dir * 0.1 + v3(0.0, 0.03, 0.0);
        let side = v3(heading.cos(), 0.0, -heading.sin());
        let w = smoother(u / 0.15) * (1.0 - smooth(u, 0.4, 0.75));
        ([edge + side * 0.21, edge - side * 0.21], w)
    }
}

/// A cubic from `a` to `b` with the rates `ma`, `mb` (per unit of the whole climb), over a
/// segment `len` of it, at `s` 0..1 through the segment.
fn hermite(a: f32, ma: f32, b: f32, mb: f32, s: f32, len: f32) -> f32 {
    let s = s.clamp(0.0, 1.0);
    let (s2, s3) = (s * s, s * s * s);
    (2.0 * s3 - 3.0 * s2 + 1.0) * a + (s3 - 2.0 * s2 + s) * ma * len + (-2.0 * s3 + 3.0 * s2) * b + (s3 - s2) * mb * len
}

#[cfg(test)]
mod tests {
    use super::*;

    fn climb(rise: f32, vy: f32) -> Climb {
        Climb { t: 0.0, fresh: true, from: v3(0.0, 0.0, 0.0), to: v3(0.0, rise, 0.5), vy, dir: v3(0.0, 0.0, 1.0) }
    }

    #[test]
    fn the_climb_starts_where_he_was_and_ends_on_top_with_no_jump() {
        for (rise, vy) in [(0.6, 2.0), (0.3, -2.0), (0.15, 0.0), (0.7, 9.7)] {
            let mut c = climb(rise, vy);
            let mut last = c.to + c.offset();
            assert!((last - c.from).norm() < 1e-4, "starts where he was");
            let mut steps = Vec::new();
            while c.t < CLIMB_T {
                c.t += 1.0 / 60.0;
                let at = c.to + c.offset();
                steps.push(at - last);
                last = at;
            }
            assert!((last - c.to).norm() < 1e-4, "ends on top");
            // no frame moves him more than a hand's breadth, his speed changes by no more than
            // two centimetres a frame, and he never goes up past the top and back
            assert!(steps.iter().all(|s| s.norm() < 0.1 && s.y >= -1e-5 || vy < 0.0), "{steps:?}");
            assert!(steps.windows(2).all(|p| (p[1] - p[0]).norm() < 0.02), "{steps:?}");
        }
    }
}
