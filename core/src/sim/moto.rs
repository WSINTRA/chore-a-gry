//! The scrambler (`CarKind::Moto`, assets/moto.py): how a light two-stroke motocross bike goes.
//! It is quick off the mark and quick to stop, turns tight at walking pace on the bars and at
//! speed by leaning into the turn (as far over as the turn asks at that speed, up to `LEAN_MAX`),
//! lifts its front when it is opened up hard from slow (a little by itself, right up with Shift),
//! slides its back round on the rear brake (Space), and grass, fields and the moor barely slow it
//! where a car bogs down (`soft_ground`, `soft_car`). A hard enough knock throws its rider off
//! (`THROW`: `scramblers.rs`); then it goes down on its side and slides to a stop (`Car::down`),
//! and is picked up when somebody gets on it. Stood with nobody on it, it leans on its side
//! stand. Everything else (where it is, what it hits, damage, fire) is a vehicle's as ever
//! (`sim/cars.rs`).
use super::*;

/// Top speed, m/s (about 68 mph), and the pull off the line, m/s^2.
pub(crate) const MOTO_MAX: f32 = 30.5;
pub(crate) const MOTO_ACC: f32 = 13.0;
/// As far over as it leans, radians (about 49 degrees).
pub const LEAN_MAX: f32 = 0.85;
/// How far up its front comes on purpose (Shift), radians, and by itself opened up from slow.
pub const WHEELIE_MAX: f32 = 0.55;
const WHEELIE_SELF: f32 = 0.13;
/// Leaning on its side stand, radians to its left.
pub const STAND_LEAN: f32 = 0.2;
/// A knock harder than this (m/s into a wall or another vehicle) throws the rider off.
pub const THROW: f32 = 7.0;
/// The tightest it turns on the bars at walking pace (metres of radius), and the most it asks of
/// its tyres sideways at speed, m/s^2 (on tarmac; grass gives less).
const TURN_R: f32 = 1.8;
const GRIP: f32 = 8.6;
/// What grass, fields and the moor leave a bike (of its top speed) and take off it (a drag).
pub const SOFT_MOTO: f32 = 0.92;
const SOFT_MOTO_DRAG: f32 = 0.10;
/// The drag on a car in the grass (a share of its speed a second).
pub(crate) const SOFT_DRAG: f32 = 0.6;

/// How much of its top speed a car keeps on grass, a field or the moor: a 4x4 most of it.
pub fn soft_car(kind: CarKind) -> f32 {
    match kind {
        CarKind::Jeep => 0.85,
        CarKind::Moto => SOFT_MOTO,
        _ => 0.55,
    }
}

/// Is a point off the hard road, on grass, a field or the moor (`town::hard_ground`)?
pub fn soft_ground(x: f32, z: f32) -> bool {
    !crate::town::hard_ground(x, z)
}

/// One step of a bike's riding (inside `Sim::car_physics`): its speed ahead and across (`vf`,
/// `vl`, in its own frame) after the throttle `th`, the brakes, the turn and the grip; its turn,
/// lean and wheelie are set on it.
pub(crate) fn ride(c: &mut Car, th: f32, mut vf: f32, mut vl: f32, sand: bool, dt: f32) -> (f32, f32) {
    let sp = c.kind.spec();
    // down on its side: it slides to a stop, going round a little as it goes
    if c.down > 0.0 || c.wreck {
        c.down = (c.down + dt * 2.2).min(1.0);
        let k = (-2.6 * dt).exp();
        vf *= k;
        vl *= k;
        c.yaw_rate *= k;
        c.h += c.yaw_rate * dt;
        c.pitch = (c.pitch - dt * 3.0).max(0.0);
        c.lean += (if c.lean < 0.0 { -1.0 } else { 1.0 } * 1.45 - c.lean) * (dt * 6.0).min(1.0);
        return (vf, vl);
    }
    let ridden = c.driver != Driver::None;
    let th = if ridden { th } else { 0.0 };
    let grip: f32 = if sand { 0.6 } else if c.soft { 0.8 } else { 1.0 };
    let max = sp.max * (1.0 + c.boost) * if c.hp < 15.0 { 0.6 } else { 1.0 } * if c.soft { SOFT_MOTO } else { 1.0 } * if sand { 0.7 } else { 1.0 };
    if th > 0.0 {
        if vf < 0.0 {
            vf += th * 14.0 * dt;
        } else if vf < max {
            // the pull falls off towards the top of the gears
            vf += th * sp.acc * (1.0 - 0.6 * (vf / max).powi(2)) * grip.max(0.85) * dt;
        }
    } else if th < 0.0 {
        if vf > 0.5 {
            vf += th * 12.0 * grip * dt;
        } else if vf > -1.4 {
            // paddled back with the feet
            vf += th * 2.0 * dt;
        }
    }
    // the air and the engine holding it back; a little more in the grass
    vf -= vf * (if th == 0.0 { 0.42 } else { 0.05 } + if c.soft { SOFT_MOTO_DRAG } else { 0.0 }) * dt;
    if c.hb {
        // the back wheel locked
        vf -= vf.signum() * vf.abs().min(8.5 * dt);
    }
    // it turns on the bars at walking pace and by leaning at speed: no tighter than the bars
    // allow, no harder than the tyres hold; up on its back wheel it hardly steers
    let v = vf.abs();
    let most = (v / TURN_R).min(GRIP * grip / v.max(0.1));
    let up = 1.0 - (c.pitch / WHEELIE_MAX).clamp(0.0, 1.0) * 0.7;
    let mut want = c.steer * most * if vf < 0.0 { -1.0 } else { 1.0 } * up;
    if c.hb && v > 4.0 {
        // the back stepping out round a turn on the rear brake
        want *= 1.4;
    }
    c.yaw_rate += (want - c.yaw_rate) * (7.0 * dt).min(1.0);
    c.h += c.yaw_rate * dt;
    // it holds its line across unless the back is locked or the ground is loose
    vl *= (-(if c.hb { 2.4 } else if sand { 4.0 } else if c.soft { 7.0 } else { 14.0 }) * dt).exp();
    // leaned as far over as the turn asks at this speed (a stood bike on its stand)
    let lean = if !ridden && v < 0.3 { STAND_LEAN } else { (v * c.yaw_rate / 9.81).atan().clamp(-LEAN_MAX, LEAN_MAX) };
    c.lean += (lean - c.lean) * (6.0 * dt).min(1.0);
    // its front up: opened up hard from slow it lifts a little by itself; Shift holds it up
    let lift = if ridden && th > 0.85 && v > 0.8 && v < max * 0.75 {
        if c.push {
            WHEELIE_MAX
        } else {
            WHEELIE_SELF * (1.0 - v / (max * 0.75))
        }
    } else {
        0.0
    };
    let rate = if lift > c.pitch { 2.2 } else { 4.0 };
    c.pitch += (lift - c.pitch).clamp(-rate * dt, rate * dt);
    (vf, vl)
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// A bike stood still with somebody on it, on tarmac or (`soft`) grass.
    fn bike(soft: bool) -> Car {
        let sp = CarKind::Moto.spec();
        Car { kind: CarKind::Moto, hp: sp.hp, driver: Driver::Player, soft, burn: -1.0, ..Default::default() }
    }

    /// Runs `ride` for `secs` with the controls given, on flat ground with nothing in the way;
    /// returns its speed ahead.
    fn run(c: &mut Car, th: f32, steer: f32, secs: f32) -> f32 {
        c.throttle = th;
        c.steer = steer;
        let (mut vf, mut vl) = (c.fwd(), 0.0);
        for _ in 0..(secs / DT) as usize {
            (vf, vl) = ride(c, th, vf, vl, false, DT);
            let (sh, ch) = (c.h.sin(), c.h.cos());
            c.vx = sh * vf - ch * vl;
            c.vz = ch * vf + sh * vl;
        }
        vf
    }

    /// Light and quick: flat out it is past 60 km/h in three seconds and tops out near 110; the
    /// brakes have it stopped from there in under four seconds; grass takes little off it, where
    /// a car bogs down.
    #[test]
    fn a_bike_is_quick_off_the_mark_and_grass_barely_slows_it() {
        let mut c = bike(false);
        let v3s = run(&mut c, 1.0, 0.0, 3.0);
        let top = run(&mut c, 1.0, 0.0, 12.0);
        assert!(v3s > 17.0, "{:.1} m/s after 3 s flat out", v3s);
        assert!(top > 27.0 && top <= MOTO_MAX + 0.3, "top speed {:.1} m/s", top);
        let mut t = 0.0;
        let (mut vf, mut vl) = (top, 0.0);
        while vf > 0.5 && t < 10.0 {
            (vf, vl) = ride(&mut c, -1.0, vf, vl, false, DT);
            t += DT;
        }
        assert!(t < 4.0, "{:.1} s to stop from {:.1} m/s", t, top);
        let mut g = bike(true);
        let soft_top = run(&mut g, 1.0, 0.0, 15.0);
        assert!(soft_top > top * 0.82, "on grass {:.1} m/s against {:.1} on the road", soft_top, top);
        assert!(soft_car(CarKind::Hatch) < 0.7 && soft_car(CarKind::Hatch) < SOFT_MOTO, "a car bogs down in the grass more than a bike");
    }

    /// Into a turn it leans the way it turns, more the faster it goes, never past `LEAN_MAX`;
    /// at walking pace it turns tight on the bars, hardly leaned; nobody on it, it stands on its
    /// side stand.
    #[test]
    fn it_leans_into_its_turns() {
        let mut fast = bike(false);
        fast.vz = 15.0;
        run(&mut fast, 0.3, 1.0, 1.5);
        assert!(fast.yaw_rate > 0.2 && fast.lean > 0.35 && fast.lean <= LEAN_MAX + 1e-3, "left at 15 m/s: turn {:.2} rad/s, lean {:.2}", fast.yaw_rate, fast.lean);
        let mut right = bike(false);
        right.vz = 15.0;
        run(&mut right, 0.3, -1.0, 1.5);
        assert!(right.lean < -0.35, "right at 15 m/s: lean {:.2}", right.lean);
        let mut slow = bike(false);
        slow.vz = 2.0;
        run(&mut slow, 0.0, 1.0, 1.0);
        assert!(slow.lean.abs() < 0.3 && slow.yaw_rate > 0.6, "at walking pace: turn {:.2} rad/s, lean {:.2}", slow.yaw_rate, slow.lean);
        let mut stood = bike(false);
        stood.driver = Driver::None;
        run(&mut stood, 0.0, 0.0, 2.0);
        assert!((stood.lean - STAND_LEAN).abs() < 0.02, "on its stand: lean {:.2}", stood.lean);
    }

    /// Opened up hard from slow its front comes up a little by itself and right up with Shift,
    /// and comes down when he shuts off.
    #[test]
    fn opened_up_hard_it_wheelies() {
        let mut c = bike(false);
        c.vz = 3.0;
        run(&mut c, 1.0, 0.0, 0.4);
        assert!(c.pitch > 0.03 && c.pitch < WHEELIE_SELF + 1e-3, "by itself: {:.2}", c.pitch);
        let mut w = bike(false);
        w.vz = 3.0;
        w.push = true;
        run(&mut w, 1.0, 0.0, 0.6);
        assert!(w.pitch > 0.4, "with Shift: {:.2}", w.pitch);
        w.push = false;
        run(&mut w, 0.0, 0.0, 0.6);
        assert!(w.pitch < 0.01, "shut off: {:.2}", w.pitch);
    }

    /// Down on its side it slides to a stop; got on, it is picked up.
    #[test]
    fn dropped_it_slides_to_a_stop_on_its_side() {
        let mut c = bike(false);
        c.vz = 12.0;
        c.down = 0.01;
        c.driver = Driver::None;
        let v = run(&mut c, 0.0, 0.0, 3.0);
        assert!(v.abs() < 0.1 && c.down >= 1.0 && c.lean.abs() > 1.3, "down: {:.2} m/s, down {:.2}, lean {:.2}", v, c.down, c.lean);
    }

    /// Off the road is soft (The Green's grass, Hare Ings' pasture); the road is not.
    #[test]
    fn grass_is_soft_and_the_road_is_not() {
        assert!(soft_ground(-1000.0, 205.0), "Hare Ings");
        assert!(soft_ground(-40.0, -45.0), "The Green");
        assert!(!soft_ground(-75.6, 30.0), "Garth Road");
    }
}
