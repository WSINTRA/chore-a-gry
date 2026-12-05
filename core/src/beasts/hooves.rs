//! Hooves on the ground: the cob's legs through a stride so that a hoof that is down stays where
//! it came down, on the ground that is drawn there, until it lifts (harness/tasks/animation.md,
//! AN16). `animate_horse` gives the stride (`Stride`) and where the horse stands, and gets each
//! leg's pose and the body's height back (`plant`); what is kept from frame to frame is `Hooves`,
//! with the horse.
//!
//! How:
//! - **The sweep is the travel.** The stride's phase runs on distance (`sim::horse_stride` metres
//!   a stride), so a hoof down for `duty` of a stride has the body pass `len * duty` over it. The
//!   leg reaches `reach` ahead of and behind its pivot and the pivot itself slides `slide` (the
//!   shoulder's and the hip's own travel), so the stance is cut to the share of the stride that
//!   reach covers and the swing takes the rest.
//! - **A hoof down is a point in the world.** Where it comes down is kept, and the leg, straight
//!   as it stands, is turned to it from a pivot that gives up and down a little; the body's
//!   height comes from what its legs need.
//! - **Let go as an event.** A hoof leaves the ground straight up: as the leg folds it still
//!   goes to the point until the body is a hand past it, and that is let go into the swing as
//!   the stride has it over the next hand's breadth. Nothing is damped while it stands.
//! - **Clear of the ground in the air, and down onto the spot.** Through the swing the sole is
//!   kept a little over the ground (the pivot gives upward: a leg reaching forward with its
//!   lower piece upright is at its longest, and skimmed the ground). For the last hand's breadth
//!   the body goes before a hoof comes down, the leg reaches for the spot it will come down on
//!   and is drawn back over it as the body comes on, the sole coming straight down.
//! - **Out of reach, a step.** A change of pace or a turn can leave a hoof further off than the
//!   leg reaches: it is then lifted and set down where the stride has it, in a sixth of a second
//!   (a horse grazing its way along steps like this, a leg at a time). A horse that stops stands
//!   on the hooves that were down, where they were; under a walk's pace (`Stride::mv` below 1)
//!   the legs in the air come back to rest under it as they always did.
//!
//! The switch is `compare::Rule::Plant` (the command `rule plant 0`, the page's `?plant=0`): off,
//! `animate_horse` swings the legs as it did before, to compare in play.
use crate::footing::{self, Asker, Hint};
use crate::math::{rot_x, rot_z, smooth, v3, V3};
use nalgebra::UnitQuaternion;
use std::f32::consts::PI;

type Q = UnitQuaternion<f32>;

/// A leg of the cob's model: its top pivot (x ahead, y up, z to the off side), the offset from
/// it to the knee or hock and from there to the sole (x ahead, y up).
#[derive(Clone, Copy)]
pub(super) struct Leg {
    pub(super) name: &'static str,
    pub(super) fore: bool,
    pub(super) at: V3,
    pub(super) knee: (f32, f32),
    pub(super) foot: (f32, f32),
}

/// Near hind, near fore, off hind, off fore: the order of `HorsePoints::hooves`.
pub(super) const LEGS: [Leg; 4] = [
    Leg { name: "hl", fore: false, at: V3::new(-0.64, 0.88, -0.20), knee: (-0.12, -0.33), foot: (0.085, -0.55) },
    Leg { name: "fl", fore: true, at: V3::new(0.56, 0.90, -0.18), knee: (0.0, -0.40), foot: (0.035, -0.50) },
    Leg { name: "hr", fore: false, at: V3::new(-0.64, 0.88, 0.20), knee: (-0.12, -0.33), foot: (0.085, -0.55) },
    Leg { name: "fr", fore: true, at: V3::new(0.56, 0.90, 0.18), knee: (0.0, -0.40), foot: (0.035, -0.50) },
];

impl Leg {
    /// The sole from the pivot (x ahead, y up) with the upper piece swung `th` and the lower
    /// bent `fl` against it.
    pub(super) fn sole(&self, th: f32, fl: f32) -> (f32, f32) {
        let (s1, c1) = th.sin_cos();
        let (s2, c2) = (th + fl).sin_cos();
        (self.knee.0 * c1 - self.knee.1 * s1 + self.foot.0 * c2 - self.foot.1 * s2, self.knee.0 * s1 + self.knee.1 * c1 + self.foot.0 * s2 + self.foot.1 * c2)
    }
}

/// A leg as posed: where its top pivot is in the body and how the upper piece is turned there,
/// the lower piece's bend against it, and the sole in the body's space.
#[derive(Clone, Copy)]
pub(super) struct LegPose {
    pub(super) at: V3,
    pub(super) turn: Q,
    pub(super) bend: f32,
    pub(super) sole: V3,
}

impl LegPose {
    /// A leg swung `th` and bent `fl`, its pivot moved by `shift`, tipped `out` to the side.
    pub(super) fn of(leg: &Leg, th: f32, fl: f32, shift: (f32, f32), out: f32) -> LegPose {
        let at = leg.at + v3(shift.0, shift.1, 0.0);
        let (x, y) = leg.sole(th, fl);
        let tip = rot_x(out);
        LegPose { at, turn: tip * rot_z(th), bend: fl, sole: at + tip * v3(x, y, 0.0) }
    }
}

/// The stride this frame, as `animate_horse` has it.
pub(super) struct Stride {
    /// where in the stride (0..1), and when in it each hoof comes down
    pub(super) ph: f32,
    pub(super) td: [f32; 4],
    /// the share of the stride a hoof is down for, if reach allows
    pub(super) duty: f32,
    /// into its going, 0..1 (under a walk's pace the legs go back to rest)
    pub(super) mv: f32,
    /// how far the knee and hock fold in the swing, and the fore knee's lift
    pub(super) flex: f32,
    pub(super) knee_up: f32,
    /// how far a hoof reaches ahead of and behind its pivot, and the pivot's own slide
    pub(super) reach: f32,
    pub(super) slide: f32,
    /// the model's metres a stride
    pub(super) len: f32,
    /// the body's turn about its middle (the canter's rock, a hip dropped at rest), and its lift
    /// in the moment of suspension
    pub(super) body: Q,
    pub(super) lift: f32,
    /// what standing still adds to each leg's swing and bend (a step grazing, a leg rested)
    pub(super) habit: [(f32, f32); 4],
    /// the frame's length, seconds
    pub(super) dt: f32,
    /// on the ground or up on a bridge's deck (`HorseAnim::level`): what a hoof stands on
    pub(super) level: crate::footing::Level,
}

/// One hoof from frame to frame.
#[derive(Clone, Copy, Default)]
struct Hoof {
    /// down, or just lifting: where it came down, in the world
    at: Option<V3>,
    /// how far the leg was tipped to the side to reach it when it was last down
    tip: f32,
    /// out of reach of its point, stepping to where the stride has it: how far from there it
    /// started (in the horse's own space), and the seconds since
    step: Option<(V3, f32)>,
}

/// What is kept with a horse (`HorseGfx`).
#[derive(Clone, Copy, Default)]
pub(crate) struct Hooves {
    hoof: [Hoof; 4],
    /// how far the hind end and the fore are let down to a hoof (`Rule::Haunch`), radians
    haunch: (f32, f32),
    /// which hooves are down this frame, held to their points (not swung or stepping)
    pub(crate) down: [bool; 4],
}

/// The pivots give this far down and up to keep a hoof where it is, metres.
const GIVE: (f32, f32) = (-0.08, 0.05);
/// A kept point further than this ahead of or behind the pivot, or this far to its side, is out
/// of reach (the pivots give no further): the hoof steps to where the stride has it, over
/// `STEP_T` seconds, lifted `STEP_UP` on the way. One further off than `FAR` is not stepped to:
/// the horse was put somewhere else.
const LOST: (f32, f32) = (0.43, 0.22);
const STEP_T: f32 = 0.16;
const STEP_UP: f32 = 0.05;
const FAR: f32 = 0.9;
/// Lifting, the leg goes to the kept point until the body is this far past where the stance
/// ends (metres), and has let go of it by this.
const LIFT: (f32, f32) = (0.03, 0.15);
/// How far over the ground the sole is kept through the swing, metres, and the share of the
/// swing it rises to that over.
const CLEAR: f32 = 0.04;
const CLEAR_RISE: f32 = 0.1;
/// Coming down, the leg is over the spot it will stand on once the body has this far to go
/// before it does (metres: the sole comes down over that), and begins to go to it from this.
const LAND: (f32, f32) = (0.10, 0.22);

/// A leg as the stride alone has it: its swing and bend, its pivot's slide, how far through the
/// swing it is (`None`: down), and the point its sole is held to (down) or would stand on with
/// the leg straight (in the air), in the horse's own space on the ground drawn there.
struct Base {
    th: f32,
    fl: f32,
    sx: f32,
    swing: Option<f32>,
    sole: V3,
}

/// Each leg's pose, and where the body is (above where it stands) and how it is turned, for this
/// frame of the stride, hooves planted. `root`: where the horse stands, how it is turned and its
/// size (the model's +x is ahead).
pub(super) fn plant(st: &mut Hooves, s: &Stride, root: (V3, Q, f32)) -> ([LegPose; 4], V3, Q) {
    let (base, root_q, size) = root;
    let to_world = |p: V3| base + root_q * (p * size);
    let to_root = |w: V3| root_q.inverse() * (w - base) / size;
    // the ground that is drawn under a point of the horse's own space, as a height in that space
    // (no further off his own plane than a leg goes: further with `Rule::Haunch`, a hoof put on
    // the foot of a horsebox's ramp)
    let haunch_on = crate::compare::on(crate::compare::Rule::Haunch);
    let most = if haunch_on { HAUNCH_GROUND } else { 0.2 };
    let ground = |p: V3| {
        let w = to_world(p);
        (p.y + (footing::at(w.x, w.z, Asker::Feet, Hint::on(s.level)).y - w.y) / size).clamp(-most, most)
    };
    let duty = s.duty.min(2.0 * (s.reach + s.slide) / s.len.max(0.5));
    let (reach, slide) = (s.reach * s.mv, s.slide * s.mv);

    // each leg as the stride alone has it (`Base`)
    let mut legs: Vec<Base> = Vec::with_capacity(4);
    for (i, leg) in LEGS.iter().enumerate() {
        let f = (s.ph - s.td[i]).rem_euclid(1.0);
        let rest = leg.sole(0.0, 0.0);
        let (long, hang) = (rest.0.hypot(rest.1), rest.1.atan2(rest.0));
        // (the swing that puts the sole `x` ahead of where it rests, the leg as it stands)
        let swing_to = |x: f32| -((rest.0 + x) / long).clamp(-1.0, 1.0).acos() - hang;
        let b = if f < duty {
            let u = f / duty;
            let x = reach * (1.0 - 2.0 * u);
            Base { th: swing_to(x), fl: if leg.fore { 0.0 } else { -0.05 * s.mv * (u * PI).sin() }, sx: slide * (1.0 - 2.0 * u), swing: None, sole: v3(rest.0 + x, 0.0, 0.0) }
        } else {
            let sw = (f - duty) / (1.0 - duty);
            let e = sw * sw * (3.0 - 2.0 * sw);
            let plain = swing_to(-reach) + (swing_to(reach) - swing_to(-reach)) * e;
            let mut fl = -s.flex * (sw.powf(0.72) * PI).sin();
            let mut th = plain;
            if leg.fore {
                th += s.knee_up * (sw * PI).sin();
            } else {
                th += 0.12 * s.mv * (sw * PI).sin();
                fl *= 0.8;
            }
            Base { th, fl, sx: -slide + 2.0 * slide * e, swing: Some(sw), sole: v3(long * (hang + plain).cos(), 0.0, 0.0) }
        };
        let mut sole = v3(leg.at.x + b.sx + b.sole.x, 0.0, leg.at.z);
        sole.y = ground(sole);
        // (with `Rule::Haunch`, the ground again where the sole is at that height: the body
        // pitched, that is a centimetre or two along, and at the edge of a step, the foot of a
        // horsebox's ramp, on the other side of it; the higher of the two)
        if haunch_on {
            sole.y = sole.y.max(ground(sole));
        }
        legs.push(Base { sole, ..b });
    }

    // a hoof that is down is held to the point kept for it (new down: where the stride has it);
    // out of its reach, it steps to where the stride has it
    for (i, leg) in LEGS.iter().enumerate() {
        let h = &mut st.hoof[i];
        if legs[i].swing.is_some() {
            h.step = None;
            continue;
        }
        let want = legs[i].sole;
        if let Some((from, t)) = h.step {
            let u = (t + s.dt) / STEP_T;
            if u >= 1.0 {
                h.step = None;
                h.at = Some(to_world(want));
            } else {
                h.step = Some((from, t + s.dt));
                legs[i].sole = want + from * (1.0 - smooth(u, 0.0, 1.0)) + v3(0.0, STEP_UP * (u * PI).sin(), 0.0);
            }
            continue;
        }
        let pivot_x = leg.at.x + legs[i].sx;
        match h.at.map(to_root) {
            Some(k) if (k.x - pivot_x).abs() < LOST.0 && (k.z - leg.at.z).abs() < LOST.1 => legs[i].sole = k,
            Some(k) if (k - want).norm() < FAR => {
                h.at = None;
                h.step = Some((k - want, 0.0));
                legs[i].sole = k;
            }
            _ => h.at = Some(to_world(want)),
        }
    }
    // the height a leg, straight as it stands, needs its pivot at over its point; the body's
    // height from its legs: the ground under them, and most of what they need on average (at
    // the trot the pairs need the same, and it rises and falls; at the walk they take turns,
    // and it rides level)
    let need = |leg: &Leg, b: &Base, p: V3| {
        let rest = leg.sole(0.0, if b.swing.is_some() { 0.0 } else { b.fl });
        let (dx, dz) = (p.x - (leg.at.x + b.sx), p.z - leg.at.z);
        p.y + (rest.0 * rest.0 + rest.1 * rest.1 - dx * dx - dz * dz).max(0.0).sqrt() - leg.at.y
    };
    let fore = LEGS[1].sole(0.0, 0.0);
    let drop = fore.1.abs() - (fore.1 * fore.1 - reach * reach).max(0.0).sqrt();
    let floor: f32 = legs.iter().map(|b| b.sole.y).sum::<f32>() / 4.0;
    // (a leg asked past its reach, in a turn or a change of pace, does not pull the body down)
    let mean: f32 = LEGS.iter().zip(&legs).map(|(l, b)| (need(l, b, b.sole) - b.sole.y).max(-drop - 0.03)).sum::<f32>() / 4.0;
    let dy = floor + 0.6 * mean - 0.2 * drop + s.lift;

    for (d, (b, h)) in st.down.iter_mut().zip(legs.iter().zip(&st.hoof)) {
        *d = b.swing.is_none() && h.step.is_none();
    }
    let kept = *st;
    let (out, off) = legs_posed(st, s, &legs, (s.body, v3(0.0, dy, 0.0)), &ground, &to_root, reach, duty);
    // (`compare::Rule::Haunch`: a hoof down on ground that falls away from his own plane at one
    // end of him (the top of a ramp), or rises to it, further than its leg reaches or folds, has
    // that end let down or lifted to it, the body turned about the other end's pivots; eased back
    // as it is no longer needed)
    let rule = crate::compare::on(crate::compare::Rule::Haunch);
    let want = |off: f32| if rule { (off / HAUNCH_SPAN).clamp(-HAUNCH_MOST, HAUNCH_MOST).asin() } else { 0.0 };
    let ease = |was: f32, want: f32| was + (want - was).clamp(-HAUNCH_RATE * s.dt, HAUNCH_RATE * s.dt) * if want.abs() < was.abs() { HAUNCH_EASE } else { 1.0 };
    let (haunch, withers) = (ease(kept.haunch.0, want(off[0])), ease(kept.haunch.1, want(off[1])));
    if haunch.abs() <= 1e-5 && withers.abs() <= 1e-5 {
        st.haunch = (0.0, 0.0);
        return (out, v3(0.0, dy, 0.0), s.body);
    }
    *st = kept;
    st.haunch = (haunch, withers);
    // (the hind end turned down about the fore pivots, then the fore end about the hind ones)
    let pivot = |a: usize, b: usize| v3(LEGS[a].at.x + (legs[a].sx + legs[b].sx) / 2.0, LEGS[a].at.y, 0.0);
    let (fore, hind) = (pivot(1, 3), pivot(0, 2));
    let (r1, r2) = (rot_z(haunch), rot_z(-withers));
    let turn = r2 * r1;
    let shift = r2 * (fore - r1 * fore - hind) + hind;
    let (body, at) = (s.body * turn, v3(0.0, dy, 0.0) + s.body * shift);
    let (out, _) = legs_posed(st, s, &legs, (body, at), &ground, &to_root, reach, duty);
    (out, at, body)
}

/// An end of the horse let down (or lifted) to a hoof (`Rule::Haunch`), turned about the other
/// end's pivots this far away (metres in the model's space), no further than this share of that
/// (a sine), no faster than this, radians a second, and let back this share of that as it is no
/// longer needed (a leg just lifted off the ramp is not snatched up).
const HAUNCH_SPAN: f32 = 1.2;
const HAUNCH_MOST: f32 = 0.25;
const HAUNCH_RATE: f32 = 2.5;
const HAUNCH_EASE: f32 = 0.3;
/// How far off his own plane the ground under a hoof is taken to be with `Rule::Haunch` (a hoof
/// on the foot of a horsebox's ramp); 0.2 without.
const HAUNCH_GROUND: f32 = 0.32;

/// Each leg's pose with the body turned `body.0` and lifted `body.1` (in the horse's own space):
/// and, for the hind end and the fore, how far the furthest hoof that is down on ground lower
/// than the horse stands is held off its point by what its leg reaches, or (under 0) the furthest
/// one down on ground higher is pushed under it (metres in the model's space).
#[allow(clippy::too_many_arguments)]
fn legs_posed(st: &mut Hooves, s: &Stride, legs: &[Base], body: (Q, V3), ground: &dyn Fn(V3) -> f32, to_root: &dyn Fn(V3) -> V3, reach: f32, duty: f32) -> ([LegPose; 4], [f32; 2]) {
    let need = |leg: &Leg, b: &Base, p: V3| {
        let rest = leg.sole(0.0, if b.swing.is_some() { 0.0 } else { b.fl });
        let (dx, dz) = (p.x - (leg.at.x + b.sx), p.z - leg.at.z);
        p.y + (rest.0 * rest.0 + rest.1 * rest.1 - dx * dx - dz * dz).max(0.0).sqrt() - leg.at.y
    };
    let mut out = [LegPose::of(&LEGS[0], 0.0, 0.0, (0.0, 0.0), 0.0); 4];
    let mut off = [0.0f32; 2];
    // (the body's own space: lifted and turned about the horse's middle)
    let in_body = |p: V3| body.0.inverse() * (p - body.1);
    let from_body = |p: V3| body.0 * p + body.1;
    for (i, leg) in LEGS.iter().enumerate() {
        let b = &legs[i];
        let (habit_th, habit_fl) = s.habit[i];
        let t = in_body(b.sole);
        let give = need(leg, b, t).clamp(GIVE.0, GIVE.1);
        out[i] = match b.swing {
            None => {
                // down: the leg as it stands, turned and tipped to the point
                let rest = leg.sole(0.0, b.fl);
                let (dx, dz) = (t.x - (leg.at.x + b.sx), (t.z - leg.at.z).clamp(-0.3, 0.3));
                let down = (t.y - (leg.at.y + give)).hypot(dz).max(1e-3);
                let th = (-down).atan2(dx) - rest.1.atan2(rest.0);
                let tip = (-dz / down).clamp(-0.3, 0.3).asin();
                st.hoof[i].tip = tip;
                let p = LegPose::of(leg, th + habit_th, b.fl + habit_fl, (b.sx, give), tip);
                // (a leg stepped or rested as it stands, or one the body sits too low over: not
                // into the ground)
                let short = if (habit_th, habit_fl) == (0.0, 0.0) {
                    t.y - p.sole.y
                } else {
                    // (stepped forward as it stands: over the ground where the sole is now)
                    let sole = from_body(p.sole);
                    ground(sole).max(b.sole.y) - sole.y
                };
                let p = if short > 1e-4 { LegPose::of(leg, th + habit_th, b.fl + habit_fl, (b.sx, give + short.min(0.12)), tip) } else { p };
                // (a hoof down on ground lower than he stands, held off it; or higher, under it)
                if b.sole.y.abs() > 0.02 {
                    let (o, by) = (&mut off[leg.fore as usize], p.sole.y - t.y);
                    if b.sole.y < 0.0 && by > o.max(0.0) || b.sole.y > 0.0 && *o <= 0.0 && by < *o {
                        *o = by;
                    }
                }
                p
            }
            Some(sw) => {
                // in the air: as the stride swings it. Lifting, the folding leg still goes to the
                // point it stood on (so the hoof comes straight up off it) until the body is
                // past it, and that is let go as it goes on
                let held = st.hoof[i].at.map(|w| in_body(to_root(w))).map(|k| k.x - (leg.at.x + b.sx)).filter(|dx| dx.abs() < 1.2);
                let rest = leg.sole(0.0, 0.0);
                let w = held.map_or(0.0, |dx| (1.0 - smooth(rest.0 - reach - dx, LIFT.0, LIFT.1)) * s.mv);
                let (th, tip) = match held {
                    Some(dx) if w > 0.0 => {
                        let bent = leg.sole(0.0, b.fl);
                        let over = -(dx / bent.0.hypot(bent.1)).clamp(-1.0, 1.0).acos() - bent.1.atan2(bent.0);
                        (b.th + (over - b.th) * w, st.hoof[i].tip * w)
                    }
                    _ => {
                        st.hoof[i].at = None;
                        (b.th, 0.0)
                    }
                };
                // coming down, it reaches for the spot it will stand on (ahead of where the stance
                // begins by as far as the body has still to go), so the sole comes straight down
                let togo = (1.0 - sw) * (1.0 - duty) * s.len;
                let w_land = (1.0 - smooth(togo, LAND.0, LAND.1)) * s.mv;
                let th = if w_land > 0.0 {
                    let bent = leg.sole(0.0, b.fl);
                    let over = -((rest.0 + reach + togo) / bent.0.hypot(bent.1)).clamp(-1.0, 1.0).acos() - bent.1.atan2(bent.0);
                    th + (over - th) * w_land
                } else {
                    th
                };
                // and kept clear of the ground until it comes down onto it (stopping, until the
                // leg is back under him: it is set down there, not slid there)
                let clear = CLEAR * (s.mv / 0.05).min(1.0) * (sw / CLEAR_RISE).min(togo / LAND.0).min(1.0);
                let p = LegPose::of(leg, th + habit_th, b.fl + habit_fl, (b.sx, give), tip);
                // (over the ground where the sole is now: a step up a kerb is under it before
                // it is under where the leg would stand)
                let sole = from_body(p.sole);
                let short = ground(sole).max(b.sole.y) + clear - sole.y;
                if short > 0.0 {
                    LegPose::of(leg, th + habit_th, b.fl + habit_fl, (b.sx, give + short.min(0.12)), tip)
                } else {
                    p
                }
            }
        };
    }
    (out, off)
}
