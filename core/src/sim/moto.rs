//! The scrambler (`CarKind::Moto`, assets/moto.py): how a light two-stroke motocross bike goes.
//! It is quick off the mark and quick to stop, turns tight at walking pace on the bars and at
//! speed by leaning into the turn: the lean goes briskly (rate-limited, settling with a little
//! give) to what the turn asks at that speed, up to `LEAN_MAX`, and the turn follows from the
//! lean; the bars (`Car::lock`) are as far round as the turn takes, well over at walking pace and
//! a few degrees at speed. It
//! lifts its front when it is opened up hard from slow (a little by itself, right up with Shift),
//! slides its back round on the rear brake (Space), and grass, fields and the moor barely slow it
//! where a car bogs down (`soft_ground`, `soft_car`). A hard enough knock throws its rider off
//! (`THROW`: `scramblers.rs`); then it goes down on its side and slides to a stop (`Car::down`),
//! and is picked up when somebody gets on it. Stood with nobody on it, it leans on its side
//! stand. Everything else (where it is, what it hits, damage, fire) is a vehicle's as ever
//! (`sim/cars.rs`). Getting on and off it: `moto/mount.rs`.
use super::*;

mod mount;
pub use mount::*;
mod thrown;
pub(crate) use thrown::Unseated;

/// How fast the player's bars follow the keys (a share of full lock a second; a car's wheel 5;
/// 9 before the rule `motosteer`).
pub(crate) const STEER_RATE: f32 = 12.0;
/// Top speed, m/s (about 68 mph), and the pull off the line, m/s^2.
pub(crate) const MOTO_MAX: f32 = 30.5;
pub(crate) const MOTO_ACC: f32 = 13.0;
/// As far over as the player leans it, radians (about 53 degrees; 49, 0.85, before the rule
/// `motosteer`, and still the lads').
pub const LEAN_MAX: f32 = 0.93;
/// How far up its front comes on purpose (Shift), radians, and by itself opened up from slow.
pub const WHEELIE_MAX: f32 = 0.55;
const WHEELIE_SELF: f32 = 0.13;
/// Leaning on its side stand, radians to its left.
pub const STAND_LEAN: f32 = 0.2;
/// Down on its side, radians over (about 83 degrees: on its bars and a peg).
pub const DOWN_LEAN: f32 = 1.45;
/// A bike that burns out: its small tank goes up, not a car's (the blast's radius in metres and
/// what it does at its middle, against a car's 9 and 140; and what it does to whoever is on it,
/// a car's 250).
pub(crate) const BLAST: (f32, f32, f32) = (3.5, 45.0, 60.0);
/// A knock harder than this (m/s into a wall or another vehicle) throws the rider off.
pub const THROW: f32 = 7.0;
/// The tightest it turns on the bars at walking pace (metres of radius), and the most it asks of
/// its tyres sideways at speed, m/s^2 (on tarmac; grass gives less).
const TURN_R: f32 = 1.8;
const GRIP: f32 = 10.5;
/// The player's bike asks more of them at low and middling speeds (`GRIP_SLOW` up to `GRIP_V0`
/// m/s, about 27 mph, easing to `GRIP` by `GRIP_V1`, about 49 mph): a tighter turn about town,
/// the same at speed. (Before the rule `motosteer`, and still the lads', `GRIP` throughout.)
const GRIP_SLOW: f32 = 13.0;
const GRIP_V0: f32 = 12.0;
const GRIP_V1: f32 = 22.0;
/// The lean: how briskly it goes over (its natural frequency, rad/s, and damping: a little give
/// as it settles) and the fastest it rolls, rad/s (the player's; 16 and 6 before the rule
/// `motosteer`, and still the lads').
const LEAN_W: f32 = 19.0;
const LEAN_Z: f32 = 0.72;
const ROLL_RATE: f32 = 7.5;
/// The bars at full lock, radians (about 33 degrees), and the wheelbase, metres.
pub const LOCK_MAX: f32 = 0.58;
const WHEELBASE: f32 = 1.476;
/// What grass, fields and the moor leave a bike (of its top speed) and take off it (a drag).
pub const SOFT_MOTO: f32 = 0.92;
const SOFT_MOTO_DRAG: f32 = 0.10;
/// The drag on a car in the grass (a share of its speed a second).
pub(crate) const SOFT_DRAG: f32 = 0.6;

/// What the rule `motosteer` (`compare::Rule::Motosteer`) changes in how the player's bike
/// answers the bars: the most asked of the tyres at low speed, m/s^2, the most it leans and how
/// briskly, as above.
#[derive(Clone, Copy)]
struct Handling {
    grip_slow: f32,
    lean_max: f32,
    lean_w: f32,
    roll_rate: f32,
}

/// The player's, quicker into a turn and tighter at low and middling speeds.
const QUICK: Handling = Handling { grip_slow: GRIP_SLOW, lean_max: LEAN_MAX, lean_w: LEAN_W, roll_rate: ROLL_RATE };
/// As it was before `motosteer`: the lads' always, the player's with it off.
const WAS: Handling = Handling { grip_slow: GRIP, lean_max: 0.85, lean_w: 16.0, roll_rate: 6.0 };

impl Handling {
    /// The bike's: the player's by the rule, anybody else's as it was.
    fn of(c: &Car) -> Handling {
        if c.driver == Driver::Player && crate::compare::on(crate::compare::Rule::Motosteer) { QUICK } else { WAS }
    }
    /// The most asked of the tyres sideways at `v` m/s, on tarmac.
    fn grip(self, v: f32) -> f32 {
        self.grip_slow + (GRIP - self.grip_slow) * smooth01((v - GRIP_V0) / (GRIP_V1 - GRIP_V0))
    }
}

/// How fast the player's bars follow the keys: `STEER_RATE`, or 9 with `motosteer` off.
pub(crate) fn steer_rate() -> f32 {
    if crate::compare::on(crate::compare::Rule::Motosteer) { STEER_RATE } else { 9.0 }
}

/// How much of its top speed a car keeps on grass, a field or the moor: a 4x4 most of it.
pub fn soft_car(kind: CarKind) -> f32 {
    match kind {
        CarKind::Jeep => 0.85,
        CarKind::Moto => SOFT_MOTO,
        CarKind::Tractor => super::tractor::SOFT,
        CarKind::Quad => super::quad::SOFT,
        CarKind::Pickup => super::pickup::SOFT,
        CarKind::Dumper => super::dumper::SOFT,
        CarKind::Horsebox => super::horsebox::SOFT,
        CarKind::Scooter => super::scooter::SOFT,
        _ => 0.55,
    }
}

/// The drag on a car in the grass (a share of its speed a second): the pickup's tall tyres
/// take less of it.
pub fn soft_drag(kind: CarKind) -> f32 {
    match kind {
        CarKind::Pickup => super::pickup::SOFT_DRAG,
        _ => SOFT_DRAG,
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
        c.lean += (if c.lean < 0.0 { -1.0 } else { 1.0 } * DOWN_LEAN - c.lean) * (dt * 6.0).min(1.0);
        c.lean_v = 0.0;
        return (vf, vl);
    }
    let ridden = c.driver != Driver::None;
    let hd = Handling::of(c);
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
    // the turn asked for: on the bars at walking pace (no tighter than they allow), by leaning at
    // speed (no harder than the tyres hold); up on its back wheel it hardly steers
    let v = vf.abs();
    let dir = if vf < 0.0 { -1.0 } else { 1.0 };
    let most = (v / TURN_R).min(hd.grip(v) * grip / v.max(0.1));
    let up = 1.0 - (c.pitch / WHEELIE_MAX).clamp(0.0, 1.0) * 0.7;
    let want = c.steer * most * dir * up;
    // the back stepping out: round a turn on the rear brake, or (the player) opened up on loose
    // ground
    let slide = if c.hb && v > 4.0 {
        1.4
    } else if (c.soft || sand) && th > 0.7 && v > 4.0 && c.driver == Driver::Player {
        1.15
    } else {
        1.0
    };
    // the lean: briskly over to what that turn needs at this speed, with a little give as it
    // settles (stood with nobody on it, on its side stand, unless somebody holds it up)
    if !ridden && v < 0.3 {
        c.lean += (STAND_LEAN * (1.0 - c.held_up) - c.lean) * (8.0 * dt).min(1.0);
        c.lean_v = 0.0;
    } else {
        let lean = (v * want / 9.81).atan().clamp(-hd.lean_max, hd.lean_max);
        let acc = hd.lean_w * hd.lean_w * (lean - c.lean) - 2.0 * LEAN_Z * hd.lean_w * c.lean_v;
        c.lean_v = (c.lean_v + acc * dt).clamp(-hd.roll_rate, hd.roll_rate);
        c.lean = (c.lean + c.lean_v * dt).clamp(-hd.lean_max, hd.lean_max);
    }
    c.held_up = (c.held_up - dt * 3.0).max(0.0);
    // the turn: as the bars ask at walking pace, from the lean at speed (a lean of `a` at `v`
    // carries it round at g tan a / v)
    let w = if vf > 0.0 { smooth01((v - 3.0) / 8.0) } else { 0.0 };
    let yaw = (want * (1.0 - w) + 9.81 * c.lean.tan() / v.max(0.5) * w) * slide;
    // (a lad's steering is all or nothing, `scramblers.rs`: his turn follows a little softer, or
    // he weaves into the goalposts)
    c.yaw_rate += (yaw - c.yaw_rate) * (if c.driver == Driver::Ai { 7.0 } else { 20.0 } * dt).min(1.0);
    c.h += c.yaw_rate * dt;
    // it holds its line across unless the back is locked or the ground is loose
    vl *= (-(if c.hb { 2.4 } else if sand { 4.0 } else if slide > 1.0 { 5.0 } else if c.soft { 7.0 } else { 14.0 }) * dt).exp();
    // the bars: as far round as the turn takes at this speed (the wheelbase over its radius);
    // stood, where they are held
    let turn = (WHEELBASE * c.yaw_rate / slide / if vf < 0.0 { -v.max(0.3) } else { v.max(0.3) }).atan() * 0.85;
    let held = c.steer * LOCK_MAX;
    let k = smooth01(v / 0.8);
    let lock = (held * (1.0 - k) + turn * k).clamp(-LOCK_MAX, LOCK_MAX);
    c.lock += (lock - c.lock) * (14.0 * dt).min(1.0);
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

    /// Rides at `v0` m/s held by the throttle with the stick put hard over (`steer`, reached at
    /// the player's rate), for `secs`; calls `each` every step with the time and the bike.
    fn hold(v0: f32, steer: f32, rate: f32, secs: f32, mut each: impl FnMut(f32, &Car) -> bool) -> Car {
        let mut c = bike(false);
        c.vz = v0;
        let (mut vf, mut vl) = (v0, 0.0);
        let mut t = 0.0;
        while t < secs {
            let th = ((v0 - vf) * 2.0).clamp(-0.3, 1.0);
            c.steer += (steer - c.steer).clamp(-rate * DT, rate * DT);
            (vf, vl) = ride(&mut c, th, vf, vl, false, DT);
            let (sh, ch) = (c.h.sin(), c.h.cos());
            c.vx = sh * vf - ch * vl;
            c.vz = ch * vf + sh * vl;
            t += DT;
            if !each(t, &c) {
                break;
            }
        }
        c
    }

    /// The bars turn well over at walking pace and when stood (where they are held), a few
    /// degrees at speed (it leans instead), the way it turns.
    #[test]
    fn the_bars_turn_well_over_slow_and_hardly_at_speed() {
        let mut stood = bike(false);
        run(&mut stood, 0.0, 1.0, 0.6);
        assert!(stood.lock > 0.5 && stood.lock <= LOCK_MAX + 1e-3, "stood: {:.1} deg", stood.lock.to_degrees());
        let slow = hold(1.4, -1.0, STEER_RATE, 2.0, |_, _| true);
        assert!(slow.lock < -0.45, "walking pace, right: {:.1} deg", slow.lock.to_degrees());
        let fast = hold(60.0 / 3.6, 1.0, STEER_RATE, 2.0, |_, _| true);
        assert!(fast.lock > 0.005 && fast.lock < 0.09, "60 km/h: {:.1} deg", fast.lock.to_degrees());
    }

    /// At speed the lean goes over quickly (most of the way in a quarter of a second or so, with
    /// the bars put over at the player's rate), settles with little overshoot, and comes back up
    /// as quickly when the bars are let go; the turn follows it.
    #[test]
    fn the_lean_follows_quickly_and_settles() {
        let v = 60.0 / 3.6;
        let settled = hold(v, 1.0, STEER_RATE, 3.0, |_, _| true);
        let (mut t90, mut most) = (f32::NAN, 0.0f32);
        hold(v, 1.0, STEER_RATE, 1.5, |t, c| {
            if t90.is_nan() && c.lean >= settled.lean * 0.9 {
                t90 = t;
            }
            most = most.max(c.lean);
            true
        });
        assert!(t90 < 0.35, "90% of the lean in {t90:.2} s");
        assert!(most < settled.lean * 1.1, "overshoot: {:.1} against {:.1} deg", most.to_degrees(), settled.lean.to_degrees());
        assert!((settled.yaw_rate - 9.81 * settled.lean.tan() / settled.speed()).abs() < 0.05, "the turn is the lean's");
        let lean = settled.lean;
        let mut c = settled;
        run(&mut c, 0.2, 0.0, 0.4);
        assert!(c.lean.abs() < lean * 0.15, "let go: {:.1} deg after 0.4 s", c.lean.to_degrees());
    }

    /// The handling measured (harness/docs/moto.md): the time to a 45-degree change of heading
    /// at 20 and 60 km/h, the tightest circle at walking pace and at 30 km/h, and how long the
    /// lean takes to reach 90% of where it settles at 60 km/h. `cargo test -p chore_core
    /// --release handling_numbers -- --ignored --nocapture` prints them.
    #[test]
    #[ignore]
    fn handling_numbers() {
        let rate = STEER_RATE;
        for kmh in [20.0f32, 60.0] {
            let mut at = f32::NAN;
            hold(kmh / 3.6, 1.0, rate, 6.0, |t, c| {
                if c.h.abs() >= std::f32::consts::FRAC_PI_4 {
                    at = t;
                    return false;
                }
                true
            });
            println!("45 degrees at {kmh} km/h: {at:.2} s");
        }
        for kmh in [5.0f32, 30.0] {
            let c = hold(kmh / 3.6, 1.0, rate, 8.0, |_, _| true);
            println!("circle at {kmh} km/h: {:.1} m across (lean {:.0} deg)", 2.0 * c.speed() / c.yaw_rate.abs().max(1e-3), c.lean.to_degrees());
        }
        let settled = hold(60.0 / 3.6, 1.0, rate, 4.0, |_, _| true).lean;
        let mut at = f32::NAN;
        hold(60.0 / 3.6, 1.0, rate, 4.0, |t, c| {
            if c.lean >= settled * 0.9 {
                at = t;
                return false;
            }
            true
        });
        println!("lean to 90% of {:.0} deg at 60 km/h: {at:.2} s", settled.to_degrees());
    }

    /// How a vehicle answers the stick at a held speed (`v` m/s, kept by hand each step), on the
    /// road, ridden or driven by the player: full over from straight (the bars or wheel coming
    /// round at its own rate), held for 4 s, then let go for 2 s. Returns (the turn it settles
    /// to, rad/s; the time to 63% and to 90% of it; the time after letting go for the turn to
    /// fall to a tenth of it; the most the turn overshoots, a share), from `Sim::car_physics`.
    fn answer(kind: CarKind, v: f32) -> (f32, f32, f32, f32, f32) {
        let mut s = Sim::new(5);
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        s.stand(ROAD.0, ROAD.1, 0.0);
        s.cars.clear();
        s.humans.clear();
        let id = s.spawn_car(kind, ROAD.0, ROAD.1, 0.0, 0);
        let i = s.car_index(id).unwrap();
        (s.cars[i].driver, s.cars[i].hb, s.cars[i].pristine) = (Driver::Player, false, false);
        let mut trace = Vec::new();
        for n in 0..360 {
            let c = &mut s.cars[i];
            let target = if n < 240 { 1.0 } else { 0.0 };
            let rate = c.kind.steer_rate();
            c.steer += (target - c.steer).clamp(-rate * DT, rate * DT);
            c.throttle = 0.3;
            (c.vx, c.vz) = (c.h.sin() * v, c.h.cos() * v);
            s.car_physics(i, DT);
            let c = &mut s.cars[i];
            (c.x, c.z) = ROAD;
            trace.push(c.yaw_rate);
        }
        let ss = trace[239];
        let at = |k: f32| (trace.iter().position(|w| *w >= ss * k).unwrap_or(999) + 1) as f32 * DT;
        let back = (trace[240..].iter().position(|w| w.abs() <= ss.abs() * 0.1).unwrap_or(999) + 1) as f32 * DT;
        let over = trace[..240].iter().fold(0.0f32, |a, w| a.max(*w)) / ss - 1.0;
        (ss, at(0.63), at(0.9), back, over)
    }

    /// The rule `motosteer`: the player's bike answers the bars at least 10% sooner (to 63% and
    /// to 90% of its turn) at 15, 30 and 50 mph, straightens no slower, and turns at least
    /// 15% tighter at 15 and 30 mph; at 50 mph its turn is as it was (within 2%), with no
    /// overshoot at any speed. Off, it answers as before (the numbers `steer_numbers` printed
    /// before the change).
    #[test]
    fn motosteer_answers_quicker_and_tighter() {
        use crate::compare::{set, Rule};
        for mph in [15.0f32, 30.0, 50.0] {
            let v = mph * 0.44704;
            set(Rule::Motosteer, false);
            let was = answer(CarKind::Moto, v);
            set(Rule::Motosteer, true);
            let now = answer(CarKind::Moto, v);
            let msg = format!("{mph} mph: (turn, 63%, 90%, straight, overshoot) now {now:?}, was {was:?}");
            assert!(now.1 <= was.1 * 0.9 && now.2 <= was.2 * 0.9 && now.3 <= was.3 + 1e-3, "slow to answer: {msg}");
            assert!(now.4 < 0.03, "overshoots: {msg}");
            if mph < 40.0 {
                assert!(now.0 >= was.0 * 1.15, "not tighter: {msg}");
            } else {
                assert!((now.0 / was.0 - 1.0).abs() < 0.02, "at speed it turns as it did: {msg}");
            }
        }
        set(Rule::Motosteer, false);
        let was = answer(CarKind::Moto, 30.0 * 0.44704);
        set(Rule::Motosteer, true);
        assert!((was.0 - 0.78).abs() < 0.01 && (was.1 - 0.20).abs() < 0.02, "off, at 30 mph as before (0.78 rad/s, 63% in 0.20 s): {was:?}");
    }

    /// At 50 mph, weaved hard left and right (the keys, 0.6 s each way) and then let go, the
    /// player's bike leans no further than its steady turn asks, its turn stays the lean's, and
    /// it comes upright without rocking back past it: quick, not twitchy.
    #[test]
    fn at_speed_it_weaves_and_settles_without_wobble() {
        let v = 50.0 * 0.44704;
        let settled = hold(v, 1.0, STEER_RATE, 3.0, |_, _| true).lean;
        let mut c = bike(false);
        c.vz = v;
        let (mut vf, mut vl) = (v, 0.0);
        let (mut most, mut crossings, mut last) = (0.0f32, 0, 0.0f32);
        for n in 0..300 {
            let t = n as f32 * DT;
            let target = if t < 2.4 { if ((t / 0.6) as i32) % 2 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
            c.steer += (target - c.steer).clamp(-STEER_RATE * DT, STEER_RATE * DT);
            (vf, vl) = ride(&mut c, ((v - vf) * 2.0).clamp(-0.3, 1.0), vf, vl, false, DT);
            let (sh, ch) = (c.h.sin(), c.h.cos());
            (c.vx, c.vz) = (sh * vf - ch * vl, ch * vf + sh * vl);
            most = most.max(c.lean.abs());
            if t > 2.4 + 0.1 {
                if c.lean != 0.0 && last != 0.0 && c.lean.signum() != last.signum() && c.lean.abs() > 0.01 {
                    crossings += 1;
                }
                last = c.lean;
            } else {
                last = c.lean;
            }
        }
        assert!(most <= settled * 1.05, "leaned {:.1} deg weaving against {:.1} steady", most.to_degrees(), settled.to_degrees());
        assert!(crossings == 0 && c.lean.abs() < 0.01 && c.yaw_rate.abs() < 0.01, "let go: lean {:.3}, turn {:.3}, rocked past upright {crossings} times", c.lean, c.yaw_rate);
    }

    /// The answer to the stick measured, the bike against a hatchback, at 15, 30 and 50 mph:
    /// the turn it settles to at full over and its radius, the time to 63% and 90% of that
    /// turn, the time to straighten after letting go, and the overshoot. `cargo test -p
    /// chore_core --release steer_numbers -- --ignored --nocapture` prints them.
    #[test]
    #[ignore]
    fn steer_numbers() {
        use crate::compare::{set, Rule};
        for (kind, rule) in [(CarKind::Moto, false), (CarKind::Moto, true), (CarKind::Hatch, true)] {
            set(Rule::Motosteer, rule);
            for mph in [15.0f32, 30.0, 50.0] {
                let v = mph * 0.44704;
                let (ss, t63, t90, back, over) = answer(kind, v);
                println!("{kind:?} (motosteer {}) {mph} mph: turn {ss:.2} rad/s, radius {:.1} m, 63% {t63:.2} s, 90% {t90:.2} s, straight {back:.2} s, overshoot {:.0}%", rule as u8, v / ss, over * 100.0);
            }
        }
    }

    /// Off the road is soft (The Green's grass, Hare Ings' pasture); the road is not.
    #[test]
    fn grass_is_soft_and_the_road_is_not() {
        assert!(soft_ground(-1000.0, 205.0), "Hare Ings");
        assert!(soft_ground(-40.0, -45.0), "The Green");
        assert!(!soft_ground(-75.6, 30.0), "Garth Road");
    }

    const ROAD: (f32, f32) = (-75.6, 30.0);
    const GRASS: (f32, f32) = (-40.0, -45.0);

    /// A vehicle of a kind flat out for 25 s at a point, held there (only its speed is wanted),
    /// the player's or driven by the traffic's AI (`chase`: one of the police after him): its
    /// speed, m/s.
    fn flat_out_at(kind: CarKind, at: (f32, f32), driver: Driver, chase: bool) -> f32 {
        let mut s = Sim::new(5);
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        s.stand(at.0, at.1, 0.0);
        s.cars.clear();
        s.humans.clear();
        let id = s.spawn_car(kind, at.0, at.1, 0.0, 0);
        let i = s.car_index(id).unwrap();
        let c = &mut s.cars[i];
        (c.driver, c.hb, c.pristine) = (driver, false, false);
        if driver == Driver::Ai {
            c.ai = Some(Ai { chase, ..Default::default() });
        }
        for _ in 0..1500 {
            let c = &mut s.cars[i];
            (c.throttle, c.steer) = (1.0, 0.0);
            s.car_physics(i, DT);
            let c = &mut s.cars[i];
            (c.x, c.z, c.h) = (at.0, at.1, 0.0);
        }
        s.cars[i].speed()
    }

    /// A bike that burns out goes up as its small tank would, not as a car does: stood 5 m off
    /// he is hurt by a car's blast and not touched by a bike's; on it when it goes he is hurt
    /// and put off it, where a car's kills him. It is a wreck either way.
    #[test]
    fn a_bike_burning_out_is_a_small_blast() {
        // (what it costs him stood 5 m off, the blast's size as drawn, and what is left of him
        // if he was on it)
        let burn_out = |kind: CarKind| {
            let mut s = Sim::new(5);
            s.spawn_t = 1.0e9;
            s.dispatch_t = 1.0e9;
            s.stand(GRASS.0, GRASS.1, 0.0);
            s.cars.clear();
            s.humans.clear();
            let id = s.spawn_car(kind, GRASS.0 + 5.0, GRASS.1, 0.0, 0);
            let hp = s.player.hp;
            s.fx.clear();
            s.explode_car(s.car_index(id).unwrap());
            let size = s.fx.iter().find_map(|f| if let Fx::Explosion { size, .. } = f { Some(*size) } else { None }).expect("no blast");
            assert!(s.cars[s.car_index(id).unwrap()].wreck, "{kind:?}: not a wreck");
            let off = hp - s.player.hp;
            let mut s = Sim::new(5);
            s.spawn_t = 1.0e9;
            s.dispatch_t = 1.0e9;
            s.stand(GRASS.0, GRASS.1, 0.0);
            s.cars.clear();
            s.humans.clear();
            let id = s.spawn_car(kind, GRASS.0, GRASS.1, 0.0, 0);
            let i = s.car_index(id).unwrap();
            s.seat_player(i);
            s.explode_car(i);
            assert!(s.player.car.is_none(), "{kind:?}: still on it");
            (off, size, s.player.hp)
        };
        let (car, bike) = (burn_out(CarKind::Hatch), burn_out(CarKind::Moto));
        eprintln!("burning out: a car (hurt at 5 m, size, his hp if on it) {car:?}, a bike {bike:?}");
        assert!(car.0 > 10.0 && car.2 <= 0.0, "a car's blast: {car:?}");
        assert!(bike.0 == 0.0 && bike.1 < car.1 * 0.5, "a bike's blast: {bike:?}");
        assert!(bike.2 > 0.0 && bike.2 < 60.0, "on the bike when it went: {} hp left", bike.2);
    }

    /// The police after him bog down in the grass exactly as the same car does with him in
    /// it; on the road, and when they are not after him (the traffic keeps to the road and is
    /// not asked what it is on), they go as they did.
    #[test]
    fn the_police_after_him_bog_down_in_the_grass_as_he_does() {
        for kind in [CarKind::Police, CarKind::Swat] {
            let road = flat_out_at(kind, ROAD, Driver::Ai, true);
            let grass = flat_out_at(kind, GRASS, Driver::Ai, true);
            let his = flat_out_at(kind, GRASS, Driver::Player, false);
            assert!((grass - his).abs() < 0.05, "{kind:?} on grass: {grass:.2} m/s after him, {his:.2} with him in it");
            assert!(grass < road * 0.6 && grass > road * 0.3, "{kind:?}: {grass:.2} m/s on grass, {road:.2} on the road");
            let patrol = flat_out_at(kind, GRASS, Driver::Ai, false);
            assert!((patrol - road).abs() < 0.05, "{kind:?} not after him: {patrol:.2} m/s on grass, {road:.2} on the road");
        }
        let (road, grass) = (flat_out_at(CarKind::Hatch, ROAD, Driver::Ai, false), flat_out_at(CarKind::Hatch, GRASS, Driver::Ai, false));
        assert!((road - grass).abs() < 0.05, "the traffic: {grass:.2} m/s on grass, {road:.2} on the road");
    }

    /// What he drives goes as fast as it did, on the road and on grass (m/s flat out, measured
    /// by `soft_ground_numbers` before the police were made to bog down): a car still keeps a
    /// little over half its pace on grass, a 4x4 and the farm's vehicles more, the bike nearly
    /// all of it. To re-bless after a change meant to alter them: `soft_ground_numbers`.
    #[test]
    fn what_he_drives_is_as_fast_as_it_was_on_the_road_and_on_grass() {
        const WAS: [(f32, f32); 11] = [(31.06, 16.24), (44.93, 24.62), (25.96, 12.76), (41.15, 22.35), (29.92, 16.41), (25.92, 13.92), (32.92, 17.40), (28.89, 23.03), (30.51, 28.01), (21.51, 20.41), (10.48, 10.48)];
        for (kind, was) in DRIVEN.into_iter().zip(WAS) {
            let now = (flat_out_at(kind, ROAD, Driver::Player, false), flat_out_at(kind, GRASS, Driver::Player, false));
            assert!((now.0 - was.0).abs() < 0.01 && (now.1 - was.1).abs() < 0.01, "{kind:?}: {now:?} m/s on the road and on grass, was {was:?}");
        }
    }

    const DRIVEN: [CarKind; 11] = [CarKind::Sedan, CarKind::Sports, CarKind::Van, CarKind::Police, CarKind::Hatch, CarKind::Mini, CarKind::Jeep, CarKind::Pickup, CarKind::Moto, CarKind::Quad, CarKind::Tractor];

    /// The steady speeds measured (harness/tasks/vehicles.md): each kind flat out on the road
    /// and on grass with the player driving, and a police car and a traffic car on grass driven
    /// by the AI. `cargo test -p chore_core --release soft_ground_numbers -- --ignored
    /// --nocapture` prints them.
    #[test]
    #[ignore]
    fn soft_ground_numbers() {
        for kind in DRIVEN {
            println!("{kind:?} (player): road {:.2} m/s, grass {:.2} m/s", flat_out_at(kind, ROAD, Driver::Player, false), flat_out_at(kind, GRASS, Driver::Player, false));
        }
        println!("Police (AI, after him): road {:.2} m/s, grass {:.2} m/s", flat_out_at(CarKind::Police, ROAD, Driver::Ai, true), flat_out_at(CarKind::Police, GRASS, Driver::Ai, true));
        println!("Swat (AI, after him): grass {:.2} m/s", flat_out_at(CarKind::Swat, GRASS, Driver::Ai, true));
        println!("Police (AI, not after him): grass {:.2} m/s", flat_out_at(CarKind::Police, GRASS, Driver::Ai, false));
        println!("Hatch (AI): grass {:.2} m/s", flat_out_at(CarKind::Hatch, GRASS, Driver::Ai, false));
    }
}
