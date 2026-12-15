//! The player at the wheel of a car sits to what it does (the rule `drivelife`): as the scooter's
//! rider's body (`render/scooters.rs`, `Life`: what it feels of the pull and the brake eased, the
//! chest on a spring to it) with a driver's numbers, strapped into a seat with his
//! hands on the wheel. Pulling away pushes him back into the seat, the brake and
//! a knock throw him forward and he comes back, and a turn sways him out of it; his head comes a
//! little after his chest. His hands stay on the wheel (they are posed to it in the car's frame,
//! whatever his chest does). Stood still nothing of it moves him; with the rule off he sits as
//! before, fixed in the car.
use super::scooters::{BODY_OMEGA, FEEL_RATE};
use super::*;

// Tune these: each is one movement, and none moves him while the car stands. Each is as the
// scooter's rider's constant of the same name.
/// Swayed out of a turn: the chest leaned to the outside, radians for each m/s^2 the turn puts
/// across him (its speed times its turn), and at most (some 2 degrees: more and his arms, at
/// full stretch to the wheel in a hard turn, fall short of it).
pub(super) const LEAN: f32 = 0.005;
pub(super) const LEAN_MOST: f32 = 0.035;
/// Pulling away: pushed back, radians for each m/s^2 of its pull, and at most (not far: the
/// seat's back is there).
pub(super) const BRACE: f32 = 0.004;
pub(super) const BRACE_MOST: f32 = 0.03;
/// Braking or a knock: thrown forward, radians for each m/s^2 it slows, and at most (some 6
/// degrees: the belt; further and quicker, his forearms turn over on the wheel in a frame or
/// two as his shoulders come forward).
pub(super) const PITCH: f32 = 0.004;
pub(super) const PITCH_MOST: f32 = 0.10;
/// His head comes after his chest: tipped by this much of the chest's sway, on a softer spring
/// (radians of the head for each of the chest, and the spring's stiffness).
pub(super) const HEAD_LAG: f32 = 0.5;
pub(super) const HEAD_OMEGA: f32 = 6.0;
/// Not posed for longer than this (seconds: out of the car), he starts afresh.
const GAP: f32 = 0.25;

/// The driver's body as it goes.
#[derive(Clone, Copy, Debug, Default)]
struct Sat {
    /// The speed ahead last frame (`None` before the first).
    was: Option<f32>,
    /// The pull (+) or brake (-) he feels, m/s^2, eased.
    feel: f32,
    /// His chest to his left and forward, radians, on their springs.
    tilt: (f32, f32),
    duck: (f32, f32),
    /// The head's own tip across (to his left) and nod (down), on their springs.
    roll: (f32, f32),
    nod: (f32, f32),
    /// The clock when he was last posed.
    at: f32,
}

impl Sat {
    /// One frame of the car `c` under him: what it does to `g`.
    fn step(&mut self, g: &mut Gait, c: &Car, t: f32, dt: f32) {
        if t - self.at > GAP || t < self.at {
            *self = Sat::default();
        }
        self.at = t;
        if dt <= 0.0 {
            return;
        }
        // (`Life::step_by`, but by the way it was going: a knock that stops it dead and puts it
        // back a little is a brake, not a pull the other way)
        let fwd = c.fwd();
        let was = self.was.unwrap_or(fwd);
        let acc = (fwd - was) / dt * if was != 0.0 { was.signum() } else { fwd.signum() };
        self.was = Some(fwd);
        self.feel += (acc - self.feel) * (FEEL_RATE * dt).min(1.0);
        let lean = (-LEAN * fwd * c.yaw_rate).clamp(-LEAN_MOST, LEAN_MOST);
        let pitch = if self.feel >= 0.0 { -(BRACE * self.feel).min(BRACE_MOST) } else { (-PITCH * self.feel).min(PITCH_MOST) };
        blend::spring(&mut self.tilt.0, &mut self.tilt.1, lean, BODY_OMEGA, dt);
        blend::spring(&mut self.duck.0, &mut self.duck.1, pitch, BODY_OMEGA, dt);
        blend::spring(&mut self.roll.0, &mut self.roll.1, HEAD_LAG * self.tilt.0, HEAD_OMEGA, dt);
        blend::spring(&mut self.nod.0, &mut self.nod.1, HEAD_LAG * self.duck.0, HEAD_OMEGA, dt);
        g.tilt += self.tilt.0;
        g.duck += self.duck.0;
        g.head_roll += self.roll.0;
        g.look.1 -= self.nod.0;
    }
}

/// The player's body at the wheel, by his car's id.
#[derive(Default)]
pub(super) struct DriveLife {
    his: Option<(u32, Sat)>,
}

impl DriveLife {
    /// The player at the wheel of his car (`car`), at the clock `t`; nothing with the rule
    /// `drivelife` off.
    pub(super) fn drive_his(&mut self, g: &mut Gait, car: Option<&Car>, t: f32, dt: f32) {
        let Some(c) = car.filter(|_| crate::compare::on(crate::compare::Rule::Drivelife)) else {
            self.his = None;
            return;
        };
        if self.his.is_none_or(|h| h.0 != c.id) {
            self.his = Some((c.id, Sat::default()));
        }
        self.his.as_mut().unwrap().1.step(g, c, t, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A car going ahead at each of `speeds` (m/s) a frame in turn, turning `turn` radians a
    /// second, and the driver's figure given what it does to him at each frame.
    fn drive(speeds: &[f32], turn: f32) -> Vec<Gait> {
        let dt = 1.0 / 60.0;
        let mut c = Car { kind: CarKind::Hatch, driver: Driver::Player, burn: -1.0, ..Default::default() };
        let (mut s, mut t, mut out) = (Sat::default(), 0.0f32, vec![]);
        for &v in speeds {
            (c.vx, c.vz, c.yaw_rate) = (0.0, v, turn);
            c.odo += v * dt;
            t += dt;
            let mut g = Gait::on_foot(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
            s.step(&mut g, &c, t, dt);
            out.push(g);
        }
        out
    }

    /// Stood still, and stood all along, nothing moves him.
    #[test]
    fn still_is_still() {
        for g in drive(&[0.0; 120], 0.0) {
            assert_eq!((g.duck, g.tilt, g.head_roll, g.look.1), (0.0, 0.0, 0.0, 0.0));
        }
    }

    /// Pulling away pushes him back a little, the brake throws him forward no further than
    /// `PITCH_MOST` and he comes back once it stands; a turn sways him out of it.
    #[test]
    fn pull_brake_turn() {
        let mut v: Vec<f32> = (0..120).map(|k| k as f32 * 0.1).collect();
        v.extend((0..24).map(|k| (11.9 - k as f32 * 0.5).max(0.0)));
        v.extend([0.0; 90]);
        let g = drive(&v, 0.0);
        let back = g[..120].iter().map(|g| g.duck).fold(0.0f32, f32::min);
        let fwd = g[120..150].iter().map(|g| g.duck).fold(0.0f32, f32::max);
        assert!(back < -0.01 && back >= -BRACE_MOST - 1e-3, "pushed back {back:.3}");
        assert!(fwd > 0.05 && fwd <= PITCH_MOST + 1e-3, "thrown forward {fwd:.3}");
        assert!(g.last().unwrap().duck.abs() < 0.01, "back upright {:.3}", g.last().unwrap().duck);
        let left = drive(&[8.0; 90], 0.5);
        assert!(left.last().unwrap().tilt < -0.015, "swayed out of a left turn {:.3}", left.last().unwrap().tilt);
    }

    /// A knock that stops the car dead in a frame throws him forward over several frames, not
    /// in one: no frame moves his chest more than a fortieth of a radian.
    #[test]
    fn a_knock_is_not_a_pop() {
        let mut v = vec![17.0f32; 60];
        v.extend([-1.0, -0.5, 0.0]);
        v.extend([0.0; 60]);
        let g = drive(&v, 0.0);
        let most = g.windows(2).map(|w| (w[1].duck - w[0].duck).abs()).fold(0.0f32, f32::max);
        let fwd = g.iter().map(|g| g.duck).fold(0.0f32, f32::max);
        assert!(fwd > 0.5 * PITCH_MOST && fwd <= PITCH_MOST + 1e-3, "thrown forward {fwd:.3}");
        assert!(most < 0.025, "a frame's change {most:.3}");
    }
}
