//! The building site's dumper (`CarKind::Dumper`, assets/plant.py): how a forward-tip site
//! dumper goes. It is slow (flat out at about 15 mph) and heavy, geared to carry a tonne of wet
//! concrete over a rutted site: it pulls to its pace at once and holds it across mud, grass or a
//! field as on the road (`SOFT`). It steers with its back wheels, so it turns tightly and does
//! not slide; off the throttle the engine holds it back. Its skip tips forward on a ram
//! (`Car::tip`, 0 down to 1 right over), worked with the tip key (T: `plant.rs`, which also
//! stands the site's dumpers where the map has them). Everything else (where it is, what it
//! hits, damage, fire) is a vehicle's as ever (`sim/cars.rs`).
use super::*;

/// Top speed, m/s (6.8 is 15.2 mph), and the pull, m/s^2.
pub const MAX: f32 = 6.8;
pub const ACC: f32 = 3.6;
/// Backwards, m/s.
pub const REVERSE: f32 = 3.0;
/// What it keeps of its top speed on grass, a field or a site's mud: all of it.
pub const SOFT: f32 = 1.0;
/// The tightest circle it turns, metres of radius (a car: about 3; the tractor 6.5).
pub const TURN_R: f32 = 4.2;
/// How fast the wheel follows the keys (a share of full lock a second; a car's 5).
pub(crate) const STEER_RATE: f32 = 3.0;
/// The engine holding it back off the throttle (a share of its speed a second), and on it.
const ENGINE_BRAKE: f32 = 1.8;
const ROLLING: f32 = 0.12;
/// `Car::trim`: the skip is wanted up (it goes up, and comes down, at the ram's pace).
pub const TIPPED: u8 = 1;
/// The skip goes right over in this long, seconds, and comes back down in this.
pub const TIP_UP: f32 = 1.6;
pub const TIP_DOWN: f32 = 1.2;
/// How far over the skip goes, radians (the model's `tip_deg`, 62).
pub const TIP_ANGLE: f32 = 1.082;
/// Where he stands to climb up: beside the footplate, between the wheels (metres out to the
/// side, metres ahead of its middle).
pub(crate) const STEP: (f32, f32) = (1.02, -0.22);

pub(crate) const SPEC: Spec = Spec { len: 3.6, w: 1.56, h: 0.8, max: MAX, acc: ACC, hp: 240.0, mass: 2.4 };

/// One step of a dumper's going (inside `Sim::car_physics`): its speed ahead and across (`vf`,
/// `vl`, in its own frame) after the throttle `th`, the brakes and the turn; its turn is set on it.
pub(crate) fn drive(c: &mut Car, th: f32, mut vf: f32, mut vl: f32, sand: bool, dt: f32) -> (f32, f32) {
    let max = MAX * (1.0 + c.boost) * if c.hp < 35.0 { 0.6 } else { 1.0 } * if c.soft { SOFT } else { 1.0 } * if sand { 0.9 } else { 1.0 };
    if th > 0.0 {
        if vf < 0.0 {
            vf += th * 8.0 * dt;
        } else if vf < max {
            // (the governor: the pull holds right up to its pace)
            vf = (vf + th * ACC * dt).min(max.max(vf));
        }
    } else if th < 0.0 {
        if vf > 0.5 {
            vf += th * 8.0 * dt;
        } else if vf > -REVERSE {
            vf += th * ACC * 0.6 * dt;
        }
    }
    vf -= vf * if th == 0.0 { ENGINE_BRAKE } else { ROLLING } * dt;
    if c.hb {
        vf -= vf.signum() * vf.abs().min(10.0 * dt);
    }
    // no sliding: the lugs bite
    vl *= (-14.0 * dt).exp();
    // the turn: the same tight circle at any pace
    c.yaw_rate = c.steer * vf / TURN_R;
    c.h += c.yaw_rate * dt;
    (vf, vl)
}

/// One step of a dumper's skip: up while it is wanted up (`TIPPED`), else down.
pub(crate) fn tip(c: &mut Car, dt: f32) {
    c.tip = if c.trim & TIPPED != 0 && !c.wreck { (c.tip + dt / TIP_UP).min(1.0) } else { (c.tip - dt / TIP_DOWN).max(0.0) };
}

impl Sim {
    /// The tip lever of the dumper he is on is worked: the skip wanted over, or back. False if
    /// he is not on one that still goes.
    pub(crate) fn tip_lever(&mut self) -> bool {
        let Some(i) = self.player_car().filter(|i| self.cars[*i].kind == CarKind::Dumper && !self.cars[*i].wreck) else { return false };
        self.cars[i].trim ^= TIPPED;
        true
    }

    /// One step of every dumper's skip (`tip`).
    pub(crate) fn work_skips(&mut self, dt: f32) {
        for c in self.cars.iter_mut().filter(|c| c.kind == CarKind::Dumper) {
            tip(c, dt);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dumper(soft: bool) -> Car {
        Car { kind: CarKind::Dumper, hp: SPEC.hp, driver: Driver::Player, soft, burn: -1.0, ..Default::default() }
    }

    /// Runs it for `t` seconds with the throttle and steering held; returns its speed ahead.
    fn run(c: &mut Car, th: f32, steer: f32, t: f32) -> f32 {
        let dt = 1.0 / 60.0;
        let mut vf = c.vx;
        c.steer = steer;
        for _ in 0..(t / dt) as usize {
            vf = drive(c, th, vf, 0.0, false, dt).0;
        }
        c.vx = vf;
        vf
    }

    /// The basics: flat out at about 15 mph within a few seconds, the same on a site's mud as on
    /// the road, slower than the tractor, stopped by its engine alone in a length or two, and
    /// heavy.
    #[test]
    fn it_is_slow_heavy_and_the_same_in_the_mud() {
        let (mut road, mut mud) = (dumper(false), dumper(true));
        let v3s = run(&mut road, 1.0, 0.0, 3.0);
        assert!(v3s > MAX * 0.85, "{v3s} m/s after three seconds: no pull");
        let top = run(&mut road, 1.0, 0.0, 10.0);
        let mph = top * 2.23694;
        assert!((13.5..16.0).contains(&mph), "flat out at {mph} mph");
        assert!(top < tractor::MAX * 0.75);
        let soft = run(&mut mud, 1.0, 0.0, 13.0);
        assert!(soft > top * 0.97, "{soft} m/s in the mud against {top} on the road");
        assert!(moto::soft_car(CarKind::Dumper) > moto::soft_car(CarKind::Jeep));
        let after = run(&mut road, 0.0, 0.0, 2.0);
        assert!(after < 0.4, "still doing {after} m/s 2 s off the throttle");
        let back = run(&mut road, -1.0, 0.0, 4.0);
        assert!(back < -1.8 && back > -REVERSE - 0.1, "backwards at {back} m/s");
        assert!(SPEC.mass > CarKind::Swat.spec().mass && SPEC.mass < CarKind::Bus.spec().mass);
    }

    /// It turns a tight circle on its back wheels: `TURN_R` at a crawl and flat out, tighter
    /// than the tractor's.
    #[test]
    fn it_turns_a_tight_circle() {
        for (th, t) in [(0.3f32, 2.0f32), (1.0, 8.0)] {
            let mut c = dumper(false);
            let v = run(&mut c, th, 1.0, t);
            let r = v / c.yaw_rate;
            assert!((r - TURN_R).abs() < 0.05, "a circle of {r} m at {v} m/s");
        }
        assert!(TURN_R < tractor::TURN_R);
    }

    /// The skip goes over in `TIP_UP` seconds when it is wanted up and comes back down in
    /// `TIP_DOWN`; a wreck's comes down.
    #[test]
    fn the_skip_tips_and_comes_down() {
        let mut c = dumper(false);
        let dt = 1.0 / 60.0;
        tip(&mut c, dt);
        assert_eq!(c.tip, 0.0);
        c.trim |= TIPPED;
        for _ in 0..(TIP_UP * 30.0) as usize {
            tip(&mut c, dt);
        }
        assert!((c.tip - 0.5).abs() < 0.03, "half way over at half time: {}", c.tip);
        for _ in 0..(TIP_UP * 40.0) as usize {
            tip(&mut c, dt);
        }
        assert_eq!(c.tip, 1.0);
        c.trim &= !TIPPED;
        for _ in 0..(TIP_DOWN * 61.0) as usize {
            tip(&mut c, dt);
        }
        assert_eq!(c.tip, 0.0);
        c.trim |= TIPPED;
        c.tip = 0.6;
        c.wreck = true;
        tip(&mut c, dt);
        assert!(c.tip < 0.6);
    }
}

/// Stands a dumper at (`x`, `z`) on the map, heading `h`, parked: the handbrake on, nobody
/// on it, not in the traffic. The ground there must be made (a spot of
/// `town::dumper_spots` is stood when it is, by `plant::Plant`). Returns the vehicle's number.
pub(crate) fn park(sim: &mut super::Sim, x: f32, z: f32, h: f32) -> u32 {
    // (its paint is baked into its model: no colour is the vehicle's own)
    sim.spawn_car(super::CarKind::Dumper, x, z, h, 0xffffff)
}
