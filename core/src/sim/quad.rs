//! The farm quad (`CarKind::Quad`, assets/quad.py): how a late-90s utility quad goes. Quick off
//! the mark and nimble, flat out at about 48 mph, and nearly as quick over grass and mud on its
//! fat tyres as on the road (`SOFT`). It turns tight on the bars at low speed and as hard as its
//! tyres hold at speed (less on grass); the back steps out on the brake (Space). It is ridden
//! astride, as the scrambler is, and got on from either side. It does not tip: a quad going over
//! on a sharp turn would be a ragdoll and a hurt for a turn of the bars, on the one machine
//! meant for crossing fields in a hurry, so it stays on its wheels (and leans as a car does).
//! Everything else (where it is, what it hits, damage, fire) is a vehicle's as ever
//! (`sim/cars.rs`).
use super::*;

/// Top speed, m/s (21.5 is 48 mph), and the pull off the line, m/s^2.
pub const MAX: f32 = 21.5;
pub const ACC: f32 = 11.0;
/// Backwards, m/s.
pub const REVERSE: f32 = 4.0;
/// What grass, fields and the moor leave it of its top speed, and take off it (a drag).
pub const SOFT: f32 = 0.95;
const SOFT_DRAG: f32 = 0.06;
/// The tightest it turns on the bars (metres of radius), and the most it asks of its tyres
/// sideways at speed, m/s^2 (on tarmac; grass and sand give less).
pub const TURN_R: f32 = 2.4;
const GRIP: f32 = 8.5;
/// How fast the bars follow the keys (a share of full lock a second; a car's wheel 5).
pub(crate) const STEER_RATE: f32 = 7.0;
/// Where he stands to get on: beside the footwell (metres out to the side, metres ahead of its
/// middle).
pub(crate) const STEP: (f32, f32) = (0.88, -0.05);

pub(crate) const SPEC: Spec = Spec { len: 2.0, w: 1.1, h: 0.3, max: MAX, acc: ACC, hp: 70.0, mass: 0.3 };

/// One step of a quad's riding (inside `Sim::car_physics`): its speed ahead and across (`vf`,
/// `vl`, in its own frame) after the throttle `th`, the brakes, the turn and the grip; its turn
/// is set on it.
pub(crate) fn ride(c: &mut Car, th: f32, mut vf: f32, mut vl: f32, sand: bool, dt: f32) -> (f32, f32) {
    let grip: f32 = if sand { 0.65 } else if c.soft { 0.85 } else { 1.0 };
    let max = MAX * (1.0 + c.boost) * if c.hp < 20.0 { 0.6 } else { 1.0 } * if c.soft { SOFT } else { 1.0 } * if sand { 0.8 } else { 1.0 };
    if th > 0.0 {
        if vf < 0.0 {
            vf += th * 14.0 * dt;
        } else if vf < max {
            // the pull falls off towards the top of its gears
            vf += th * ACC * (1.0 - 0.55 * (vf / max).powi(2)) * dt;
        }
    } else if th < 0.0 {
        if vf > 0.5 {
            vf += th * 13.0 * grip * dt;
        } else if vf > -REVERSE {
            vf += th * ACC * 0.5 * dt;
        }
    }
    vf -= vf * (if th == 0.0 { 0.55 } else { 0.06 } + if c.soft { SOFT_DRAG } else { 0.0 }) * dt;
    if c.hb {
        vf -= vf.signum() * vf.abs().min(9.0 * dt);
    }
    // the turn: on the bars at low speed, as hard as the tyres hold at speed; the back comes
    // round on the brake
    let v = vf.abs();
    let dir = if vf < 0.0 { -1.0 } else { 1.0 };
    let most = (v / TURN_R).min(GRIP * grip / v.max(0.1));
    let slide = if c.hb && v > 4.0 { 1.35 } else { 1.0 };
    let yaw = c.steer * most * dir * slide;
    c.yaw_rate += (yaw - c.yaw_rate) * (14.0 * dt).min(1.0);
    c.h += c.yaw_rate * dt;
    vl *= (-(if c.hb { 2.6 } else if sand { 4.0 } else if c.soft { 7.0 } else { 11.0 }) * dt).exp();
    (vf, vl)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad(soft: bool) -> Car {
        Car { kind: CarKind::Quad, hp: SPEC.hp, driver: Driver::Player, soft, burn: -1.0, ..Default::default() }
    }

    fn run(c: &mut Car, th: f32, steer: f32, t: f32) -> f32 {
        let dt = 1.0 / 60.0;
        let mut vf = c.vx;
        c.steer = steer;
        for _ in 0..(t / dt) as usize {
            vf = ride(c, th, vf, 0.0, false, dt).0;
        }
        c.vx = vf;
        vf
    }

    /// The basics: quick off the mark, flat out at 45 to 50 mph, nearly that in a field (more
    /// than a 4x4 keeps), and a good deal quicker than the tractor.
    #[test]
    fn it_is_quick_on_the_road_and_nearly_as_quick_off_it() {
        let (mut road, mut field) = (quad(false), quad(true));
        let v2 = run(&mut road, 1.0, 0.0, 2.0);
        assert!(v2 > 12.0, "{v2} m/s after two seconds");
        let top = run(&mut road, 1.0, 0.0, 14.0);
        let mph = top * 2.23694;
        assert!((45.0..50.0).contains(&mph), "flat out at {mph} mph");
        let soft = run(&mut field, 1.0, 0.0, 16.0);
        assert!(soft > top * 0.9 && soft < top, "{soft} m/s in a field against {top} on the road");
        assert!(moto::soft_car(CarKind::Quad) > moto::soft_car(CarKind::Jeep));
        assert!(top > tractor::MAX * 1.8);
        let stop = run(&mut road, -1.0, 0.0, 1.8);
        assert!(stop < 1.0, "still doing {stop} m/s after 1.8 s on the brakes");
    }

    /// Nimble: a tight circle on the bars at low speed, no more sideways than its tyres hold at
    /// speed, and less of that on grass.
    #[test]
    fn it_turns_tight_and_within_its_grip() {
        let mut c = quad(false);
        let v = run(&mut c, 0.25, 1.0, 1.5);
        assert!(v < 6.0);
        let r = v / c.yaw_rate;
        assert!(r < 4.5, "a circle of {r} m at {v} m/s");
        let mut fast = quad(false);
        run(&mut fast, 1.0, 0.0, 8.0);
        let v = run(&mut fast, 1.0, 1.0, 2.0);
        assert!(v * fast.yaw_rate <= GRIP * 1.02, "{} m/s^2 across at {v} m/s", v * fast.yaw_rate);
        let mut grass = quad(true);
        run(&mut grass, 1.0, 0.0, 8.0);
        let vg = run(&mut grass, 1.0, 1.0, 2.0);
        assert!(vg * grass.yaw_rate < v * fast.yaw_rate, "grass gives less");
        assert!(TURN_R < tractor::TURN_R / 2.0);
    }
}
