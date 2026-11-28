//! The farm tractor (`CarKind::Tractor`, assets/tractor.py): how an old two-wheel-drive tractor
//! goes. It is slow (flat out at about 23 mph) and heavy, with all the pull in the world: it
//! gets to its pace at once and holds it up a bank, across a field or through mud as on the road
//! (`SOFT`: grass takes nothing off it, where a car keeps 55%). It turns a wide circle on a
//! heavy wheel and does not slide; off the throttle the engine holds it back hard, so it
//! hardly needs its brakes. Everything else (where it is, what it hits, damage, fire) is a
//! vehicle's as ever (`sim/cars.rs`); it tows a trailer backed up to (`sim/trailer.rs`,
//! `farmyard.rs`).
use super::*;

/// Top speed, m/s (10.5 is 23.5 mph), and the pull, m/s^2.
pub const MAX: f32 = 10.5;
pub const ACC: f32 = 5.0;
/// Backwards, m/s.
pub const REVERSE: f32 = 3.5;
/// What it keeps of its top speed on grass, a field or the moor: all of it.
pub const SOFT: f32 = 1.0;
/// The tightest circle it turns, metres of radius at the back axle (a car: about 3).
pub const TURN_R: f32 = 6.5;
/// How fast the wheel follows the keys (a share of full lock a second; a car's 5).
pub(crate) const STEER_RATE: f32 = 2.6;
/// The engine holding it back off the throttle (a share of its speed a second), and on it.
const ENGINE_BRAKE: f32 = 1.6;
const ROLLING: f32 = 0.12;
/// Its optional part (`Car::trim`): a safety cab in place of the roll bar.
pub const CAB: u8 = 1;
/// Where he stands to climb up: beside the footplate, between the wheels (metres out to the
/// side, metres ahead of its middle).
pub(crate) const STEP: (f32, f32) = (1.0, 0.28);

pub(crate) const SPEC: Spec = Spec { len: 3.3, w: 1.82, h: 0.8, max: MAX, acc: ACC, hp: 260.0, mass: 2.6 };

/// One step of a tractor's going (inside `Sim::car_physics`): its speed ahead and across (`vf`,
/// `vl`, in its own frame) after the throttle `th`, the brakes and the turn; its turn is set on it.
pub(crate) fn drive(c: &mut Car, th: f32, mut vf: f32, mut vl: f32, sand: bool, dt: f32) -> (f32, f32) {
    let max = MAX * (1.0 + c.boost) * if c.hp < 35.0 { 0.6 } else { 1.0 } * if c.soft { SOFT } else { 1.0 } * if sand { 0.9 } else { 1.0 };
    if th > 0.0 {
        if vf < 0.0 {
            vf += th * 9.0 * dt;
        } else if vf < max {
            // (the governor: the pull holds right up to its pace)
            vf = (vf + th * ACC * dt).min(max.max(vf));
        }
    } else if th < 0.0 {
        if vf > 0.5 {
            vf += th * 9.0 * dt;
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
    // the turn: the same wide circle at any pace
    c.yaw_rate = c.steer * vf / TURN_R;
    c.h += c.yaw_rate * dt;
    (vf, vl)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tractor(soft: bool) -> Car {
        Car { kind: CarKind::Tractor, hp: SPEC.hp, driver: Driver::Player, soft, burn: -1.0, ..Default::default() }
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

    /// The basics: flat out at 20 to 25 mph within a few seconds, the same in a field as on the
    /// road, and stopped by its engine alone in a few lengths.
    #[test]
    fn it_is_slow_strong_and_the_same_in_a_field() {
        let (mut road, mut field) = (tractor(false), tractor(true));
        let v3s = run(&mut road, 1.0, 0.0, 3.0);
        assert!(v3s > MAX * 0.85, "{v3s} m/s after three seconds: no pull");
        let top = run(&mut road, 1.0, 0.0, 10.0);
        let mph = top * 2.23694;
        assert!((20.0..25.0).contains(&mph), "flat out at {mph} mph");
        let soft = run(&mut field, 1.0, 0.0, 13.0);
        assert!(soft > top * 0.97, "{soft} m/s in a field against {top} on the road");
        assert!(moto::soft_car(CarKind::Tractor) > moto::soft_car(CarKind::Jeep) && moto::soft_car(CarKind::Jeep) > moto::soft_car(CarKind::Hatch));
        let after = run(&mut road, 0.0, 0.0, 2.5);
        assert!(after < 0.6, "still doing {after} m/s 2.5 s off the throttle");
        let back = run(&mut road, -1.0, 0.0, 4.0);
        assert!(back < -2.0 && back > -REVERSE - 0.1, "backwards at {back} m/s");
    }

    /// It turns a wide circle: at full lock the circle is `TURN_R` at a crawl and flat out, and
    /// wider than twice a car's.
    #[test]
    fn it_turns_a_wide_circle() {
        for (th, t) in [(0.3f32, 2.0f32), (1.0, 8.0)] {
            let mut c = tractor(false);
            let v = run(&mut c, th, 1.0, t);
            let r = v / c.yaw_rate;
            assert!((r - TURN_R).abs() < 0.05, "a circle of {r} m at {v} m/s");
        }
        assert!(TURN_R > 6.0);
        assert!(SPEC.mass > CarKind::Swat.spec().mass, "heavier than anything but the bus");
    }
}
