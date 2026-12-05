//! His own cob while he sees to it (the rule `tended`; `gesture/tend.rs` is what Ladjo does,
//! `render/tack.rs` says what of it the cob sees): the head turned to him as he comes up, a hind
//! leg rested and a swish of the tail now and then while he is by, the near forefoot lifted into
//! his hand for the feet, and the muzzle down in the bucket he leaves.
use super::hooves::{Leg, LegPose};
use crate::math::{rot_y, rot_z, smooth, v3, V3};
use crate::render::blend;
use nalgebra::UnitQuaternion;

type Q = UnitQuaternion<f32>;

/// What the cob is answering this frame, in the world.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Tended {
    /// He is by (on foot, near): where his head is.
    pub(crate) look: Option<V3>,
    /// How far the cob may rest a hind leg, 0..1 (not while a forefoot is up).
    pub(crate) rest: f32,
    /// The near forefoot in his hand: where the middle of the hoof is to be, and how far, 0..1.
    pub(crate) hoof: Option<(V3, f32)>,
    /// The bucket he left: the water's middle, and the seconds since it was set down.
    pub(crate) bucket: Option<(V3, f32)>,
}

/// What of it is eased from frame to frame (`HorseGfx`).
#[derive(Default)]
pub(crate) struct Eased {
    /// He is by, 0..1, and the turn of the head to him (radians, the neck's and the head's).
    by: f32,
    yaw: f32,
}

/// How long he drinks from a bucket set down by him, seconds.
const DRINK: f32 = 7.0;
/// The cob's neck and head (in the model, `beasts.rs` `NECK_P` to `POLL_P`) and his mouth from
/// the poll (assets/horse.py: the muzzle's front at (1.64, 1.555) with the head's shift).
const NECK: V3 = V3::new(0.70, 1.30, 0.0);
const TO_POLL: (f32, f32) = (0.48, 0.54);
const MOUTH: (f32, f32) = (0.45, -0.32);
/// The middle of a hoof from the lower leg's pivot (the sole is at its `foot`).
const HOOF_MID: f32 = 0.89;
/// The near fore (`hooves::LEGS`).
pub(super) const NEAR_FORE: usize = 1;

/// The frame's presence, eased: how far he is by (0..1).
pub(super) fn by(e: &mut Eased, t: Option<&Tended>, dt: f32) -> f32 {
    let want = if t.is_some_and(|t| t.look.is_some()) { 1.0 } else { 0.0 };
    e.by += (want - e.by) * (dt * 1.5).min(1.0);
    e.by
}

/// Into the body's space from the world, for a horse drawn at `root` (`base`, `root_q`, scale)
/// with its body at `at` turned `body_q`.
pub(super) fn to_body(w: V3, root: (V3, Q, f32), at: V3, body_q: Q) -> V3 {
    body_q.inverse() * ((root.1.inverse() * (w - root.0)) / root.2 - at)
}

/// Two links from the origin, `a` and `b` long, reaching for `v` (x ahead, y up): the
/// directions of each, the joint between them turned off the line to `v` the way +x turns to +y
/// (`up` +1: the poll above a neck stretched down, a fore knee ahead of a hoof folded back) or
/// the other way (-1), as far as they reach.
fn two_links(a: f32, b: f32, v: (f32, f32), up: f32) -> (f32, f32) {
    let d = v.0.hypot(v.1).clamp((a - b).abs() + 1e-3, a + b - 1e-3);
    let phi = v.1.atan2(v.0);
    let alpha = ((a * a + d * d - b * b) / (2.0 * a * d)).clamp(-1.0, 1.0).acos();
    let a1 = phi + up * alpha;
    let (kx, ky) = (a * a1.cos(), a * a1.sin());
    (a1, (v.1 - ky).atan2(v.0 - kx))
}

/// The neck and head turned to the point `p` (in the body's space) and stretched down to it:
/// (neck, head).
fn reach_neck(p: V3) -> (Q, Q) {
    let v = p - NECK;
    let yaw = (-v.z).atan2(v.x).clamp(-1.0, 1.0);
    let (a, b) = (TO_POLL.0.hypot(TO_POLL.1), MOUTH.0.hypot(MOUTH.1));
    let (a1, a2) = two_links(a, b, (v.x.hypot(v.z), v.y), 1.0);
    let neck = a1 - TO_POLL.1.atan2(TO_POLL.0);
    let head = a2 - MOUTH.1.atan2(MOUTH.0) - neck;
    (rot_y(yaw) * rot_z(neck), rot_z(head))
}

/// The neck and head this frame: as `animate_horse` had them, turned to him while he is by
/// (`by`), and down in the bucket while he drinks, a lift of the head now and then to swallow.
#[allow(clippy::too_many_arguments)]
pub(super) fn neck(e: &mut Eased, t: &Tended, by: f32, held: f32, still: f32, t_now: f32, to_body: impl Fn(V3) -> V3, q: (Q, Q), dt: f32) -> (Q, Q) {
    let (mut qn, mut qh) = q;
    if let Some(l) = t.look {
        let v = to_body(l) - NECK;
        let want = (-v.z).atan2(v.x).clamp(-1.1, 1.1);
        e.yaw += (want - e.yaw) * (dt * 3.0).min(1.0);
    }
    let w = by * still;
    if w > 1e-3 {
        let n = rot_y(0.65 * e.yaw) * rot_z(0.12 + held);
        let h = rot_y(0.35 * e.yaw) * rot_z(-0.14);
        (qn, qh) = (blend(qn, n, w), blend(qh, h, w));
    }
    if let Some((water, since)) = t.bucket {
        let k = smooth(since, 0.3, 1.3) * (1.0 - smooth(since, DRINK - 0.8, DRINK)) * still;
        if k > 1e-3 {
            // (a swallow every few seconds: the muzzle up out of it a little)
            let sip = 0.07 * smooth((t_now * 0.45).sin(), 0.6, 1.0);
            let (n, h) = reach_neck(to_body(water) + v3(0.0, sip, 0.0));
            (qn, qh) = (blend(qn, n, k), blend(qh, h, k));
        }
    }
    (qn, qh)
}

/// The near fore lifted to his hand (`hoof`, in the body's space), blended over the planted
/// pose by how far it is his.
pub(super) fn lift(leg: &Leg, planted: LegPose, hoof: V3, w: f32) -> LegPose {
    let shift = planted.at - leg.at;
    let v = hoof - planted.at;
    let (fx, fy) = (leg.foot.0 * HOOF_MID, leg.foot.1 * HOOF_MID);
    let (a, b) = (leg.knee.0.hypot(leg.knee.1), fx.hypot(fy));
    // (the knee to the front: the cannon folds back under it)
    let (a1, a2) = two_links(a, b, (v.x, v.y), 1.0);
    let th = a1 - leg.knee.1.atan2(leg.knee.0);
    let fl = a2 - fy.atan2(fx) - th;
    let up = LegPose::of(leg, th, fl.min(0.0), (shift.x, shift.y), 0.0);
    LegPose { at: planted.at, turn: blend(planted.turn, up.turn, w), bend: planted.bend + (up.bend - planted.bend) * w, sole: planted.sole + (up.sole - planted.sole) * w }
}

/// A swish of the tail now and then (every six or seven seconds, a quick flick to one side and
/// back), the lazy swishing between quieter: radians about the tail's root, side to side.
pub(super) fn swish(t: f32) -> f32 {
    let c = t % 6.7;
    let side = if ((t / 6.7) as i32) % 2 == 0 { 1.0 } else { -1.0 };
    side * 0.75 * smooth(c, 0.0, 0.18) * (1.0 - smooth(c, 0.25, 0.7))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The neck stretched down to a point reaches it with the mouth, turned towards it.
    #[test]
    fn the_mouth_reaches_the_water() {
        for p in [v3(1.15, 0.30, -0.25), v3(1.10, 0.25, 0.20), v3(1.25, 0.45, 0.0)] {
            let (n, h) = reach_neck(p);
            let mouth = NECK + n * (v3(TO_POLL.0, TO_POLL.1, 0.0) + h * v3(MOUTH.0, MOUTH.1, 0.0));
            assert!((mouth - p).norm() < 0.01, "{p:?}: the mouth at {mouth:?}");
        }
    }
}
