//! A bike's rider sits to what his bike does (the rule `motolife`): the scooter's rider's body
//! (`render/scooters.rs`, `Life`) with the bike's own numbers (`RIDE`), and what only a bike
//! does to him: tucked in and his head kept nearer level than the bike as it leans into a turn,
//! his shoulders going with the bars. The player and the lads from the recs alike, the lads
//! gentler (`LAD`). Stood still nothing of it moves him; with the rule off he sits as before.
use super::scooters::{sway, Life, Tune};
use super::*;

// Tune these: each is one movement, and none moves him while the bike stands.
/// What his body does for what the bike does (each as the scooter's constant of the same name):
/// into a turn a touch more than the bike leans (about 6 degrees at its hardest, some 8 m/s^2
/// across it), braced back by the pull, thrown forward by the brake, his head into the turn and
/// cruising straight a look about now and then, and the road under the wheels (longer waves than
/// the flags under a scooter's small wheels, by the ground covered: no draw from the game's random
/// numbers).
pub(super) const RIDE: Tune = Tune {
    lean: 0.012,
    lean_most: 0.10,
    brace: 0.006,
    brace_most: 0.05,
    pitch: 0.010,
    pitch_most: 0.14,
    head_into: 0.30,
    head_most: 0.35,
    glance: 0.25,
    bump: 0.004,
    bump_nod: 2.0,
    bump_k: (0.6, 1.3),
};
/// Tucked in over the tank into a turn, radians of the chest forward for each radian the bike
/// leans, and at most.
pub(super) const TUCK: f32 = 0.15;
pub(super) const TUCK_MOST: f32 = 0.10;
/// How much of the lean (the bike's and his own on it) his head takes back, to keep nearer level.
pub(super) const HEAD_LEVEL: f32 = 0.4;
/// His shoulders and head going round with the bars: the turn of his heading his figure is given
/// (`Gait::turning`, radians a second) at full steer, and how quickly that follows the steer.
pub(super) const WEAVE: f32 = 0.5;
pub(super) const WEAVE_RATE: f32 = 6.0;
/// A lad from the recs: all of it, this much of it.
pub(super) const LAD: f32 = 0.6;
/// Not posed for longer than this (seconds: off the bike, or out of sight), he starts afresh.
const GAP: f32 = 0.25;

/// One rider's body as it goes.
#[derive(Clone, Copy, Debug, Default)]
struct Ride {
    body: Life,
    steer: f32,
    /// The tuck and the head kept level, on springs as the body (the bike's own roll snaps over
    /// as it changes sides: copied straight, his head and chest would snap with it).
    tuck: (f32, f32),
    level: (f32, f32),
    /// The clock when he was last posed.
    at: f32,
}

/// The riders' bodies: the player's on his bike (by its id) and each lad's (by his bike's).
#[derive(Default)]
pub(super) struct MotoLife {
    his: Option<(u32, Ride)>,
    lads: HashMap<u32, Ride>,
}

impl Ride {
    /// One frame of the bike `c` under him: what it does to `g`, all of it times `gain`.
    fn step(&mut self, g: &mut Gait, c: &Car, gain: f32, t: f32, dt: f32) {
        if t - self.at > GAP || t < self.at {
            *self = Ride::default();
        }
        self.at = t;
        let mut s = self.body.step_by(&RIDE, c.fwd(), c.yaw_rate, c.odo, t, dt);
        self.steer += (c.steer - self.steer) * (WEAVE_RATE * dt).min(1.0);
        blend::spring(&mut self.tuck.0, &mut self.tuck.1, (TUCK * c.lean.abs()).min(TUCK_MOST), super::scooters::BODY_OMEGA, dt);
        blend::spring(&mut self.level.0, &mut self.level.1, -HEAD_LEVEL * (c.lean + s.tilt), super::scooters::BODY_OMEGA, dt);
        s.duck += self.tuck.0;
        let head = self.level.0;
        (s.tilt, s.duck, s.look.0, s.look.1, s.bob) = (s.tilt * gain, s.duck * gain, s.look.0 * gain, s.look.1 * gain, s.bob * gain);
        sway(g, &s);
        g.head_roll += head * gain;
        g.turning += WEAVE * self.steer * gain;
    }
}

impl MotoLife {
    /// The player on his bike (`car`), at the clock `t`; nothing with the rule `motolife` off.
    pub(super) fn ride_his(&mut self, g: &mut Gait, car: Option<&Car>, t: f32, dt: f32) {
        let Some(c) = car.filter(|c| c.is_moto() && crate::compare::on(crate::compare::Rule::Motolife)) else {
            self.his = None;
            return;
        };
        if self.his.is_none_or(|h| h.0 != c.id) {
            self.his = Some((c.id, Ride::default()));
        }
        self.his.as_mut().unwrap().1.step(g, c, 1.0, t, dt);
    }

    /// A lad from the recs on his bike `c` (his own clock `t`), gentler.
    pub(super) fn lad(&mut self, g: &mut Gait, c: &Car, t: f32, dt: f32) {
        if !crate::compare::on(crate::compare::Rule::Motolife) {
            self.lads.clear();
            return;
        }
        self.lads.entry(c.id).or_default().step(g, c, LAD, t, dt);
    }

    /// Forgets the lads whose bikes are gone.
    pub(super) fn keep(&mut self, seen: &HashSet<u32>) {
        self.lads.retain(|k, _| seen.contains(k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bike run by its own drive (`sim::moto`), throttle and steer held for `secs` each in
    /// turn, and the rider's figure given what it does to him at each frame, with its speed.
    fn ride(legs: &[(f32, f32, f32)], gain: f32) -> Vec<(Gait, f32)> {
        let dt = 1.0 / 60.0;
        let mut c = Car { kind: CarKind::Moto, hp: CarKind::Moto.spec().hp, driver: Driver::Player, burn: -1.0, ..Default::default() };
        let (mut r, mut t, mut out, mut vl) = (Ride::default(), 0.0f32, vec![], 0.0f32);
        for &(th, steer, secs) in legs {
            for _ in 0..(secs / dt) as usize {
                (c.throttle, c.steer) = (th, steer);
                let vf;
                let was = c.fwd();
                (vf, vl) = crate::sim::moto::ride(&mut c, th, was, vl, false, dt);
                (c.vx, c.vz) = (c.h.sin() * vf - c.h.cos() * vl, c.h.cos() * vf + c.h.sin() * vl);
                c.odo += vf * dt;
                t += dt;
                let mut g = Gait::on_foot(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
                r.step(&mut g, &c, gain, t, dt);
                out.push((g, c.fwd()));
            }
        }
        out
    }

    /// Stood still on it, and stood all along, nothing moves him (whatever the clock says).
    #[test]
    fn stood_still_nothing_moves_him() {
        for (g, _) in ride(&[(0.0, 0.0, 12.0)], 1.0) {
            assert_eq!((g.tilt, g.duck, g.look, g.seat, g.head_roll, g.turning), (0.0, 0.0, (0.0, 0.0), 0.0, 0.0, 0.0));
        }
    }

    /// Into a turn at speed he leans further in than the bike (a touch: no more than
    /// `lean_most`), tucks in, looks into it and keeps his head nearer level; each way.
    #[test]
    fn into_a_turn_he_leans_in_tucks_and_keeps_his_head_level() {
        for side in [1.0f32, -1.0] {
            let run = ride(&[(1.0, 0.0, 2.5), (0.6, side, 1.2)], 1.0);
            let (g, v) = run.last().unwrap();
            assert!(*v > 10.0, "{v} m/s");
            assert!(g.tilt * side > 0.04 && g.tilt.abs() <= RIDE.lean_most + 1e-4, "side {side}: leaned {:.3}", g.tilt);
            assert!(g.look.0 * side > 0.1, "side {side}: head {:.3}", g.look.0);
            assert!(g.head_roll * side < -0.1, "side {side}: head roll {:.3}", g.head_roll);
            assert!(g.turning * side > 0.2, "side {side}: weave {:.3}", g.turning);
            assert!(g.duck > 0.03, "tucked {:.3}", g.duck);
        }
    }

    /// Pulling hard away he is braced back; on the brake thrown forward, no more than
    /// `pitch_most` (and the road's nod).
    #[test]
    fn the_pull_braces_him_and_the_brake_pitches_him() {
        let run = ride(&[(1.0, 0.0, 3.0), (-1.0, 0.0, 1.0)], 1.0);
        let pull = run[..60].iter().map(|r| r.0.duck).fold(f32::MAX, f32::min);
        let stop = run[180..].iter().map(|r| r.0.duck).fold(f32::MIN, f32::max);
        let nod = RIDE.bump * RIDE.bump_nod + 1e-4;
        assert!(pull < -0.025 && pull >= -RIDE.brace_most - nod, "braced back {pull:.3}");
        assert!(stop > 0.05 && stop <= RIDE.pitch_most + nod, "thrown forward {stop:.3}");
    }

    /// Cruising straight the road jogs him, by the ground covered (the same ride is the same
    /// jog), and he looks about now and then; a lad the same, gentler.
    #[test]
    fn cruising_he_is_jogged_and_looks_about_and_a_lad_less() {
        let run = ride(&[(0.5, 0.0, 16.0)], 1.0);
        let again = ride(&[(0.5, 0.0, 16.0)], 1.0);
        assert!(run.iter().zip(&again).all(|(a, b)| a.0.seat == b.0.seat && a.0.look == b.0.look));
        let most = |r: &[(Gait, f32)], f: fn(&Gait) -> f32| r[300..].iter().map(|x| f(&x.0).abs()).fold(0.0f32, f32::max);
        let (bob, look) = (most(&run, |g| g.seat), most(&run, |g| g.look.0));
        assert!(bob > RIDE.bump * 0.5 && bob <= RIDE.bump + 1e-5, "jogged {bob}");
        assert!(look > RIDE.glance * 0.5 && look <= RIDE.glance + 1e-3, "looked about {look}");
        let lad = ride(&[(0.5, 0.0, 16.0)], LAD);
        assert!((most(&lad, |g| g.seat) - bob * LAD).abs() < 1e-4 && (most(&lad, |g| g.look.0) - look * LAD).abs() < 1e-3);
    }
}
