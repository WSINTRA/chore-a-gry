//! The horsebox (`CarKind::Horsebox`, assets/horsebox.py): a late-90s rigid horsebox of seven and
//! a half tonnes, 7.9 m long and 3.3 m high, driven as a heavy lorry is. It pulls slowly, tops
//! out under 50 mph, brakes long, and turns a wide circle (`TURN_R`: no tighter at a crawl, wider
//! as it goes faster, `GRIP`); on grass it keeps about half its pace, as a car does. Its ramp at
//! the back lets down to the ground and comes up again (`Car::tip`, 0 up to 1 down: a cut
//! scene's `ramp`, or `RAMP_DOWN` in `Car::trim` for anyone else, at `RAMP_SECS`), and while it
//! stands the box's floor and the ramp let down are laid for feet to walk on
//! (`footing::lay`): a horse led to it walks up the ramp into one of its two stalls
//! (`animals.rs`, `load_way`), and back down it (`unload_way`). Everything else (where it is,
//! what it hits, damage, fire, its doors and seat) is a vehicle's as ever (`sim/cars.rs`).
//!
//! Never in the traffic or at a kerb: those pick their kinds from lists it is not in. Only a
//! story scene brings one (`vehicle box horsebox ...`), or the harness (`spawn horsebox`).
use super::*;
use crate::footing::Laid;
use crate::math::{rot_y, rot_z};
use nalgebra::{UnitQuaternion, Vector3};

/// Top speed, m/s (21 is 47 mph: a horsebox with horses in it is driven gently), and the pull,
/// m/s^2 (a car's 14, the van's 11, the bus's 6.5).
pub const MAX: f32 = 21.0;
pub const ACC: f32 = 4.2;
/// Backwards, m/s.
pub const REVERSE: f32 = 3.5;
/// The brakes, m/s^2 (a car's 30), and the handbrake's.
pub const BRAKE: f32 = 7.5;
const HANDBRAKE: f32 = 7.0;
/// The tightest circle it turns, metres of radius at its middle (a car: about 3.4, the dumper
/// 4.2, the tractor 6.5): 4.4 m between its axles and a lorry's lock.
pub const TURN_R: f32 = 8.0;
/// The most it will be turned across the road at speed, m/s^2: the circle widens as the square
/// of the speed beyond it (`turn_r`), so it is never thrown round a bend.
pub const GRIP: f32 = 5.0;
/// How fast the wheel follows the keys (a share of full lock a second; a car's 5).
pub(crate) const STEER_RATE: f32 = 2.2;
/// What it keeps of its top speed on grass, a field or the moor (a car's 0.55).
pub const SOFT: f32 = 0.5;
/// The drag off and on the throttle (a share of its speed a second; a car's 0.7 and 0.25).
const DRAG_OFF: f32 = 0.35;
const DRAG_ON: f32 = 0.08;

pub(crate) const SPEC: Spec = Spec { len: 7.9, w: 2.40, h: 2.4, max: MAX, acc: ACC, hp: 520.0, mass: 4.5 };

// ---- the model's numbers (`car_horsebox.json`; the model frame: +x ahead, +y up, +z its right)

/// The top of the box's floor, and of the ramp's hinge.
pub const FLOOR: f32 = 0.95;
/// The hinge: how far ahead of its middle the ramp's walking face stands when it is up.
pub const HINGE_X: f32 = -3.875;
/// The ramp: its length down the walking face, its width, its thickness, how far its battens
/// stand proud, and how far it turns let down on level ground (the model's `ramp_deg`, 113.18:
/// its end on the ground), radians. On ground that falls or rises behind the box it turns as far
/// as its end needs to rest on it (`open_angle`), within `RAMP_TURNS`.
pub const RAMP_LEN: f32 = 2.25;
pub const RAMP_W: f32 = 2.20;
const RAMP_T: f32 = 0.07;
pub const BATTEN: f32 = 0.03;
pub const RAMP_ANGLE: f32 = 1.97536;
const RAMP_TURNS: (f32, f32) = (1.65, 2.45);
/// The box inside: its front wall, and half its width between the kick boards.
pub const BOX_FRONT: f32 = 2.08;
pub const BOX_HALF: f32 = 1.12;
/// Seconds the ramp takes to come down, or up.
pub const RAMP_SECS: f32 = 3.5;
/// `Car::trim`: the ramp is wanted down (it comes down, and goes up, at `RAMP_SECS`).
pub const RAMP_DOWN: u8 = 1;
/// The two stalls: where a horse's middle stands in each, metres ahead of the box's middle and
/// to its right (the nearside first).
pub const STALLS: [(f32, f32); 2] = [(0.10, -0.56), (0.10, 0.56)];
/// How fast a horse is led on the grass, to the ramp's foot, and up or down the ramp, m/s.
const LEAD: f32 = 1.5;
const TO_RAMP: f32 = 1.1;
const ON_RAMP: f32 = 0.9;

/// One step of a horsebox's going (inside `Sim::car_physics`): its speed ahead and across (`vf`,
/// `vl`, in its own frame) after the throttle `th`, the brakes and the turn; its turn is set on it.
pub(crate) fn drive(c: &mut Car, th: f32, mut vf: f32, mut vl: f32, sand: bool, dt: f32) -> (f32, f32) {
    let max = MAX * (1.0 + c.boost) * if c.hp < 60.0 { 0.6 } else { 1.0 } * if c.soft { SOFT } else { 1.0 } * if sand { 0.75 } else { 1.0 };
    if th > 0.0 {
        if vf < 0.0 {
            vf += th * BRAKE * dt;
        } else if vf < max {
            // (it pulls less as it gathers speed)
            vf += th * ACC * (1.0 - 0.45 * vf / MAX) * dt;
        }
    } else if th < 0.0 {
        if vf > 0.5 {
            vf += th * BRAKE * dt;
        } else if vf > -REVERSE {
            vf += th * ACC * 0.6 * dt;
        }
    }
    vf -= vf * if th == 0.0 { DRAG_OFF } else { DRAG_ON } * dt;
    // (bogged down on grass: past its share of its pace there it is dragged back)
    if c.soft && vf.abs() > max {
        vf -= (vf.abs() - max).min(3.0 * dt) * vf.signum();
    }
    if c.hb {
        vf -= vf.signum() * vf.abs().min(HANDBRAKE * dt);
    }
    // heavy and on twin wheels: it does not slide
    vl *= (-10.0 * dt).exp();
    c.yaw_rate = c.steer * vf / turn_r(vf);
    c.h += c.yaw_rate * dt;
    (vf, vl)
}

/// The circle it turns at full lock at a speed, metres of radius: `TURN_R`, wider once the turn
/// would put more than `GRIP` across it.
pub fn turn_r(v: f32) -> f32 {
    TURN_R.max(v * v / GRIP)
}

/// One step of a horsebox's ramp: down while it is wanted down (`RAMP_DOWN`), else up; driven
/// off with it down, it comes up (and is not wanted down again till it is asked for).
pub(crate) fn work_ramp(c: &mut Car, dt: f32) {
    if c.speed() > 1.0 {
        c.trim &= !RAMP_DOWN;
    }
    let k = dt / RAMP_SECS;
    c.tip = if c.trim & RAMP_DOWN != 0 && !c.wreck { (c.tip + k).min(1.0) } else { (c.tip - k).max(0.0) };
}

/// Its ramp is down on the ground, to be walked on.
pub fn ramp_down(c: &Car) -> bool {
    c.kind == CarKind::Horsebox && c.tip > 0.97
}

/// Its ramp is up: the box is shut.
pub fn shut(c: &Car) -> bool {
    c.tip < 0.03
}

/// Where it stands and how it is turned, as it is drawn (`render::car_frame`): on the road's
/// plane under its middle, lifted and tipped by the kerbs under its tyres. (A horsebox is never
/// left at the kerb, but it is drawn by the one rule.)
pub(crate) fn frame(c: &Car) -> (V3, UnitQuaternion<f32>) {
    let f = c.footing();
    let tilt = UnitQuaternion::rotation_between(&Vector3::y(), &f.normal()).unwrap_or_else(UnitQuaternion::identity);
    let lift = c.lift();
    let q = tilt * rot_y(c.h) * rot_z(c.roll + lift.roll) * crate::math::rot_x(-lift.pitch);
    (v3(c.x, f.road() + lift.up, c.z), q)
}

/// A point of the model (+x ahead, +y up, +z its right) in the world, as it stands (`frame`),
/// and a direction.
fn world(fr: &(V3, UnitQuaternion<f32>), p: V3) -> V3 {
    fr.0 + fr.1 * (rot_y(-std::f32::consts::FRAC_PI_2) * p)
}

fn dir(fr: &(V3, UnitQuaternion<f32>), d: V3) -> V3 {
    fr.1 * (rot_y(-std::f32::consts::FRAC_PI_2) * d)
}

fn laid(fr: &(V3, UnitQuaternion<f32>), o: V3, u: V3, v: V3) -> Laid {
    let (o, u, v) = (world(fr, o), dir(fr, u), dir(fr, v));
    Laid { o: [o.x, o.y, o.z], u: [u.x, u.y, u.z], v: [v.x, v.y, v.z] }
}

/// The way down the ramp from its hinge, and the walking face's normal, in the model's frame, the
/// ramp turned `a` from shut.
fn ramp_axes(a: f32) -> (V3, V3) {
    (v3(-a.sin(), a.cos(), 0.0), v3(a.cos(), a.sin(), 0.0))
}

/// How far the ramp turns let down where the box stands: until the bottom edge of its end rests
/// on the ground under it (`RAMP_ANGLE` on the level).
pub fn open_angle(c: &Car) -> f32 {
    let fr = frame(c);
    let gap = |a: f32| {
        let (down, n) = ramp_axes(a);
        let p = world(&fr, v3(HINGE_X, FLOOR, 0.0) + down * RAMP_LEN - n * RAMP_T);
        p.y - footing::at(p.x, p.z, Asker::Wheel, Hint::on(c.upper.into())).y
    };
    // (the end comes down as it turns: the turn that puts it on the ground, halved for)
    let (mut lo, mut hi) = RAMP_TURNS;
    if gap(hi) > 0.0 {
        return hi;
    }
    if gap(lo) < 0.0 {
        return lo;
    }
    for _ in 0..12 {
        let mid = (lo + hi) / 2.0;
        if gap(mid) > 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    (lo + hi) / 2.0
}

/// How far its ramp is turned from shut now (`Car::tip` of the way to `open_angle`), radians:
/// the model's `ramp` part is drawn turned so (`render/farmgfx.rs`).
pub fn ramp_angle(c: &Car) -> f32 {
    if c.tip <= 0.0 {
        0.0
    } else {
        c.tip * open_angle(c)
    }
}

/// How far ahead of its middle the ramp's end is as it stands now (behind it: under 0), let down
/// or on its way, metres; up, the hinge's.
pub(crate) fn ramp_back(c: &Car) -> f32 {
    HINGE_X - ramp_angle(c).sin().max(0.0) * RAMP_LEN
}

/// What it lays for feet as it stands: the box's floor, and the ramp while it is down (the
/// tops of its battens, which a hoof stands on).
pub(crate) fn lays(c: &Car) -> Vec<Laid> {
    let fr = frame(c);
    let mut out = vec![laid(&fr, v3(HINGE_X, FLOOR, -BOX_HALF), v3(BOX_FRONT - HINGE_X, 0.0, 0.0), v3(0.0, 0.0, 2.0 * BOX_HALF))];
    if ramp_down(c) {
        let (down, n) = ramp_axes(ramp_angle(c));
        let o = v3(HINGE_X, FLOOR, -RAMP_W / 2.0) + n * BATTEN;
        // (drawn back up its slope to the floor's edge: lifted off the hinge by its battens, it
        // would start a little behind the floor, and a foot between the two would find the road)
        let back = if down.x < -0.1 { (o.x - HINGE_X) / down.x } else { 0.0 };
        out.push(laid(&fr, o - down * back, down * (RAMP_LEN + back), v3(0.0, 0.0, RAMP_W)));
    }
    out
}

/// The height of the ramp's walking face (its battens' tops) under a point of the world, if the
/// ramp is down over it: what a hoof on it should stand on.
pub fn ramp_y(c: &Car, x: f32, z: f32) -> Option<f32> {
    if !ramp_down(c) {
        return None;
    }
    lays(c).get(1).and_then(|l| l.y_at(x, z))
}

/// Whether a point of the world is on its ramp (let down) or in its box, with a margin.
pub fn on_ramp(c: &Car, x: f32, z: f32) -> bool {
    ramp_y(c, x, z).is_some()
}

/// How far the foot of the ramp (let down) reaches behind its middle, metres.
fn ramp_end(c: &Car) -> f32 {
    let (down, _) = ramp_axes(open_angle(c));
    HINGE_X + down.x * RAMP_LEN
}

/// A point of the model's floor plan (metres ahead of its middle, metres to its right) in the
/// world's.
fn at(c: &Car, fwd: f32, right: f32) -> (f32, f32) {
    c.local(right, fwd)
}

/// Where a horse stands in stall `k` (`STALLS`), facing ahead: (x, z, heading).
pub fn stall(c: &Car, k: usize) -> (f32, f32, f32) {
    let (f, r) = STALLS[k.min(1)];
    let (x, z) = at(c, f, r);
    (x, z, c.h)
}

/// The way a horse is led into stall `k` from where it stands (`from`): round the box if it is
/// beside it or ahead of its back, to a point on the stall's line a couple of metres behind the
/// ramp's foot, up the ramp on that line and in. Points with the pace to go to each at, m/s.
pub fn load_way(c: &Car, k: usize, from: (f32, f32)) -> Vec<(f32, f32, f32)> {
    let (sf, sr) = STALLS[k.min(1)];
    let end = ramp_end(c);
    let (lr, lf) = c.to_local(from.0, from.1);
    let mut way = vec![];
    // (beside it, or past its back: round its back corner first, well clear of the ramp)
    if lf > end - 1.0 {
        let side = if lr >= 0.0 { 1.0 } else { -1.0 };
        let out = SPEC.w / 2.0 + 1.6;
        if lf > -SPEC.len / 2.0 + 0.5 {
            let (x, z) = at(c, (lf.min(SPEC.len / 2.0 + 1.0)).max(-SPEC.len / 2.0), side * out);
            if (lr.abs() - out).abs() > 0.5 || lr.abs() < out {
                way.push((x, z, LEAD));
            }
        }
        let (x, z) = at(c, end - 1.0, side * out);
        way.push((x, z, LEAD));
    }
    for (f, pace) in [(end - 2.4, LEAD), (end + 0.25, TO_RAMP), (HINGE_X + 0.8, ON_RAMP), (sf, ON_RAMP)] {
        let (x, z) = at(c, f, sr);
        way.push((x, z, pace));
    }
    way
}

/// Where a horse stands in stall `k` to be led out, facing the ramp: (x, z, heading); and the way
/// down the ramp on the stall's line, out a couple of metres onto the ground and on to `to`.
pub fn unload_way(c: &Car, k: usize, to: (f32, f32)) -> ((f32, f32, f32), Vec<(f32, f32, f32)>) {
    let (sf, sr) = STALLS[k.min(1)];
    let end = ramp_end(c);
    let (x, z) = at(c, sf, sr);
    let mut way = vec![];
    for (f, pace) in [(HINGE_X + 0.8, ON_RAMP), (end + 0.25, ON_RAMP), (end - 2.6, LEAD)] {
        let (x, z) = at(c, f, sr);
        way.push((x, z, pace));
    }
    way.push((to.0, to.1, LEAD));
    ((x, z, c.h + std::f32::consts::PI), way)
}

/// The horsebox nearest a point that it is for: a point in its box, on its ramp or within a few
/// metres of the ramp's foot (a scene's mark it leads a horse to).
pub fn serving(cars: &[Car], x: f32, z: f32) -> Option<&Car> {
    cars.iter()
        .filter(|c| c.kind == CarKind::Horsebox && !c.wreck)
        .map(|c| {
            let (r, f) = c.to_local(x, z);
            let off_box = (f - (HINGE_X + BOX_FRONT) / 2.0).abs() - (BOX_FRONT - HINGE_X) / 2.0;
            let off_ramp = (f - ramp_end(c)).abs() - 3.0;
            (c, off_box.min(off_ramp).max(r.abs() - SPEC.w / 2.0 - 1.0))
        })
        .filter(|(_, d)| *d < 6.0)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(c, _)| c)
}

/// The horsebox's own system of the step (`app::systems::STEPS`): each ramp moved, and what the
/// horseboxes lay for feet handed to the footing (nothing, where there are none).
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Cars, |s, _, dt| s.work_ramps(dt))];

impl Sim {
    /// One step of every horsebox's ramp (`work_ramp`), and what they lay for feet now.
    pub(crate) fn work_ramps(&mut self, dt: f32) {
        let mut laid = vec![];
        for c in self.cars.iter_mut().filter(|c| c.kind == CarKind::Horsebox) {
            work_ramp(c, dt);
            laid.extend(lays(c));
        }
        crate::footing::lay(laid);
    }
}

#[cfg(test)]
mod tests;
