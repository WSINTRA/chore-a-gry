//! MANTLE: getting up onto a wall or a car's roof takes time (`sim/moves.rs`, `foot_vertical`:
//! in the air against something whose top is within `MANTLE` of his feet). Over `CLIMB_T` he
//! is carried from where he caught it to on top along `Mantle::at`: on up by the speed he came
//! with to a press, his hips about a third of a metre over the top, then up as he stands, and
//! over onto it only once his feet are up to it. The keys do not move him meanwhile; hurt or
//! knocked, or the top gone from under his hands (a car driven off), he drops. The body is
//! posed to the same clock (`render/mantle.rs`). The rule `mantle` (`compare::Rule::Mantle`)
//! turns it off: on top in the one step, as before.
use crate::math::{v3, V3};

/// How long the climb takes, seconds.
pub const CLIMB_T: f32 = 0.5;
/// The share of it to the press.
const PRESS: f32 = 0.35;

/// A climb under way (`Moves::climb`, while `Move::Climb`).
#[derive(Clone, Copy, Debug)]
pub struct Mantle {
    /// Where his feet were when he caught the top, and where they end on it.
    pub(crate) from: V3,
    pub(crate) to: V3,
    /// How fast he was going up then, m/s.
    pub(crate) vy: f32,
    /// The way he climbs, level and of unit length.
    pub(crate) dir: V3,
    /// What the top is (`Sim::footing`: 1 built, 2 a vehicle, and which).
    pub(crate) on: (u8, Option<u32>),
    /// His health the last step, and how fast a knock was carrying him (`Player::kx`, `kz`):
    /// less health or a harder knock, and he was hit.
    pub(crate) hp: f32,
    pub(crate) knock: f32,
}

impl Mantle {
    pub(crate) fn new(from: V3, to: V3, vy: f32, on: (u8, Option<u32>), hp: f32, knock: f32) -> Mantle {
        let d = v3(to.x - from.x, 0.0, to.z - from.z);
        let dir = d.try_normalize(1e-5).unwrap_or_else(|| v3(0.0, 0.0, 1.0));
        Mantle { from, to, vy, dir, on, hp, knock }
    }

    /// Where his feet are `u` (0..1) of the way through.
    pub(crate) fn at(&self, u: f32) -> V3 {
        let u = u.clamp(0.0, 1.0);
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
        self.to + level + v3(0.0, y, 0.0)
    }
}

/// Smootherstep of `u` over 0..1.
fn smoother(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * u * (u * (u * 6.0 - 15.0) + 10.0)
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

    /// The way up starts where he caught the top and ends on it, smooth throughout: no step
    /// moves him more than a hand's breadth, his speed changes by no more than two centimetres
    /// a frame, and going up he never rises past the top and back.
    #[test]
    fn the_climb_starts_where_he_was_and_ends_on_top_with_no_jump() {
        for (rise, vy) in [(0.6, 2.0), (0.3, -2.0), (0.15, 0.0), (0.7, 9.7)] {
            let c = Mantle::new(v3(0.0, 0.0, 0.0), v3(0.0, rise, 0.5), vy, (1, None), 100.0, 0.0);
            assert!((c.at(0.0) - c.from).norm() < 1e-4, "starts where he was");
            assert!((c.at(1.0) - c.to).norm() < 1e-4, "ends on top");
            let n = (CLIMB_T * 60.0) as usize;
            let steps: Vec<V3> = (0..n).map(|k| c.at((k + 1) as f32 / n as f32) - c.at(k as f32 / n as f32)).collect();
            assert!(steps.iter().all(|s| s.norm() < 0.1 && (s.y >= -1e-5 || vy < 0.0)), "{steps:?}");
            assert!(steps.windows(2).all(|p| (p[1] - p[0]).norm() < 0.02), "{steps:?}");
        }
    }
}
