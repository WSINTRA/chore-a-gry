//! Keeping his cob (`crate::cob`, the rule `tend`): the four things at the tether done with
//! their own tools (`render/tack.rs` puts the tools in his hands; `beasts/tended.rs` has the cob
//! answer them). Each is done from a stand by the cob that `cob.rs` walks him to first
//! (`STANDS`), so that what his hands reach for is where the cob is:
//!
//! - `water`: a bucket carried up in his right hand by its bail and set down by the cob's head
//!   (`BUCKET_AT`, let go at `BUCKET_LET`); the cob drinks from it while it is there.
//! - `peg`: his cob's tether pin pulled from the grass ahead of him with his left hand, a step on
//!   (`PEG_STEP`), the pin pushed in there and knocked home with the mallet in his right.
//! - `brush`: the body brush in his right hand over the near side of the cob, a stroke along the
//!   neck, the shoulder and the back, his left hand on the cob's neck, and the brush put away.
//! - `feet`: stood at the near shoulder facing the tail, his left hand run down the foreleg; the
//!   cob gives him the hoof (`hoof`), he holds it and picks it out with the hoof pick from his
//!   back pocket, and sets it down.
//!
//! Hand targets are in the figure's space (`Body`), heights over the ground under him.
use super::*;

/// The gestures, after the story's (`GESTURES`' last four).
pub const WATER: u8 = 29;
pub const PEG: u8 = 30;
pub const BRUSH: u8 = 31;
pub const FEET: u8 = 32;

pub(super) const WATER_LEN: f32 = 2.3;
pub(super) const PEG_LEN: f32 = 6.4;
pub(super) const BRUSH_LEN: f32 = 4.4;
pub(super) const FEET_LEN: f32 = 5.0;

/// Whether a gesture is one of these.
pub fn is(g: u8) -> bool {
    (WATER..=FEET).contains(&g)
}

/// How long it takes, seconds.
pub(super) fn len(g: u8) -> f32 {
    match g {
        WATER => WATER_LEN,
        PEG => PEG_LEN,
        BRUSH => BRUSH_LEN,
        _ => FEET_LEN,
    }
}

pub(super) fn body(g: u8, t: f32) -> Body {
    match g {
        WATER => water(t),
        PEG => peg(t),
        BRUSH => brush(t),
        _ => feet(t),
    }
}

/// Where he stands to each, in the cob's own space (x ahead of its middle, z to its off side, as
/// `beasts.rs` has it; the near side is -z), and which way he faces there (radians from the
/// cob's heading): water by its head facing across it, the brush at its shoulder facing it, his
/// feet at the shoulder facing its tail, the peg out ahead of it to the near side.
pub fn stand(g: u8) -> (f32, f32, f32) {
    match g {
        WATER => (1.27, -0.73, -PI / 2.0),
        PEG => (1.6, -1.1, 0.0),
        BRUSH => (0.30, -0.75, -PI / 2.0),
        _ => (0.95, -0.50, PI),
    }
}

/// A point of the figure's space in the world, for a figure stood at `at` (on the ground) facing
/// `heading`.
pub fn world(at: V3, heading: f32, p: V3) -> V3 {
    let (s, c) = heading.sin_cos();
    at + v3(p.x * c + p.z * s, p.y, -p.x * s + p.z * c)
}

// ---- water

/// The bucket's bail is gripped this high over its bottom (assets/props.py `tack`, `bucket`).
pub const BAIL: f32 = 0.40;
/// Where the bucket is set down (its bottom's middle), and when it is let go of.
pub const BUCKET_AT: V3 = V3::new(-0.12, 0.0, 0.48);
pub const BUCKET_LET: f32 = 1.05;
/// The palm's middle over the bail it grips.
const OVER_GRIP: f32 = 0.035;
/// His right hand at his side with a bucket (or the mallet) hanging from it.
const CARRY_R: V3 = V3::new(-0.22, 0.82, 0.05);

/// Whether the bucket is in his hand `t` seconds into `water` (after, it is on the ground).
pub fn bucket_held(t: f32) -> bool {
    t < BUCKET_LET
}

fn water(t: f32) -> Body {
    let p = v3;
    let set = p(BUCKET_AT.x, BAIL + OVER_GRIP, BUCKET_AT.z);
    let r = path(t, &[(0.0, CARRY_R), (0.2, CARRY_R), (0.6, p(-0.16, 0.62, 0.32)), (0.95, set), (1.12, set), (1.45, p(-0.16, 0.64, 0.30)), (1.9, p(-0.2, 0.86, 0.05))]);
    let wr = track(t, &[(0.0, 1.0), (1.45, 1.0), (1.95, 0.0)]);
    let wl = 0.9 * pulse(t - 0.25, 1.45, 0.3);
    let down = smooth(t, 0.15, 0.85) * (1.0 - smooth(t, 1.25, 1.95));
    Body {
        hands: Some(([p(0.15, 0.52, 0.40), r], [wl, wr])),
        ground: true,
        hand: [H_OPEN, if bucket_held(t) { H_MUG } else { H_OPEN }],
        head: (0.0, track(t, &[(0.0, 0.0), (0.5, -0.32), (1.15, -0.3), (1.7, -0.05), (WATER_LEN, 0.0)]), 0.0),
        lean: track(t, &[(0.0, 0.0), (0.6, 0.55), (1.1, 0.58), (1.7, 0.08), (WATER_LEN, 0.0)]),
        legs: Some((SQUAT, down)),
        ..Body::default()
    }
}

// ---- the peg

/// How far on he steps with the pin (`cob.rs` moves him on as far when it is done).
pub const PEG_STEP: f32 = 0.6;
/// The pin in the grass ahead of him (the stake's origin, `PropModel::Tether` part `stake`),
/// and where on it his hand grips it, over its origin.
pub const PIN_AT: V3 = V3::new(0.07, 0.0, 0.56);
const PIN_GRIP: f32 = 0.20;
/// The mallet's head is this far from his grip (assets/props.py `tack`, `mallet`).
pub const MALLET_REACH: f32 = 0.26;
const MALLET_HEAD_R: f32 = 0.042;
/// The pin's top over its origin (the eye's).
const PIN_TOP: f32 = 0.28;
/// When each blow lands.
const BLOWS: [f32; 3] = [4.35, 4.95, 5.55];

/// Where the pin is `t` seconds into `peg`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pin {
    /// In the ground: its origin, in the space of the figure as he stood when he began (the step
    /// on is in it), and how far it stands out of the ground.
    Ground(V3),
    /// In his left hand.
    Held,
}

/// How far out of the ground the pin he drives in stands after the blows so far.
fn driven(t: f32) -> f32 {
    let pushed = 0.16 - 0.04 * smooth(t, 3.45, 3.75);
    let fell = BLOWS.iter().map(|b| smooth(t, b - 0.03, b + 0.04)).sum::<f32>();
    (pushed - fell * pushed / 3.0).max(0.0)
}

pub fn pin(t: f32) -> Pin {
    if t < 1.62 {
        // pulled: worked back and forth, then up and out
        let rock = 0.025 * (t * 17.0).sin() * pulse(t - 0.9, 0.45, 0.1);
        let up = 0.34 * smooth(t, 1.1, 1.6);
        Pin::Ground(PIN_AT + v3(rock, up, 0.0))
    } else if t < 3.4 {
        Pin::Held
    } else {
        Pin::Ground(PIN_AT + v3(0.0, driven(t), PEG_STEP))
    }
}

/// Where the mallet's head is aimed `t` seconds into `peg` (in the figure's space as he is
/// drawn, the step on included), or `None` while it hangs from his hand.
pub fn mallet_head(t: f32) -> Option<V3> {
    if t < 3.55 {
        return None;
    }
    let top = |t: f32| v3(PIN_AT.x, driven(t) + PIN_TOP + MALLET_HEAD_R, PIN_AT.z);
    let raised = |t: f32| top(t) + v3(-0.03, 0.30, -0.12);
    let mut keys = vec![(3.55, CARRY_R + v3(0.0, -0.2, 0.06)), (3.95, raised(3.95))];
    for b in BLOWS {
        keys.extend([(b - 0.25, raised(b)), (b, top(b)), (b + 0.12, top(b) + v3(0.0, 0.03, 0.0))]);
    }
    keys.extend([(5.95, raised(5.95)), (6.3, CARRY_R + v3(0.0, -0.2, 0.06))]);
    Some(path(t, &keys))
}

fn peg(t: f32) -> Body {
    let p = v3;
    let grip = p(PIN_AT.x, PIN_GRIP, PIN_AT.z);
    let pulled = grip + p(0.0, 0.34, 0.0);
    let carry_l = p(0.2, 0.80, 0.14);
    let knee_l = p(0.16, 0.55, 0.40);
    let l = path(t, &[(0.0, p(0.2, 0.86, 0.05)), (0.3, knee_l), (0.8, grip), (0.95, grip), (1.15, grip + p(0.02, 0.03, 0.0)), (1.3, grip + p(-0.02, 0.06, 0.0)), (1.6, pulled), (2.1, carry_l), (3.0, carry_l), (3.35, grip + p(0.0, 0.16, 0.0)), (3.75, grip + p(0.0, 0.12, 0.0)), (4.35, grip + p(0.0, 0.12, 0.0)), (4.65, knee_l), (5.7, knee_l), (6.2, p(0.2, 0.86, 0.05))]);
    let wl = track(t, &[(0.0, 0.0), (0.3, 1.0), (5.8, 1.0), (6.3, 0.0)]);
    // (the right hand on the mallet, its head where `mallet_head` aims it: at a blow the shaft
    // runs back to his hand from the head on the pin)
    let r = match mallet_head(t) {
        None => CARRY_R,
        Some(h) => {
            let back = v3(-0.235, 0.06, -0.09).normalize() * MALLET_REACH;
            let raise = smooth(t, 3.55, 3.95) * (1.0 - smooth(t, 5.95, 6.3));
            let at = h + back;
            CARRY_R + (at - CARRY_R) * raise
        }
    };
    let stand = legs4([(0.0, 0.05), (0.0, 0.05)]);
    let kneel = legs4(KNEEL);
    let step_l = legs4([(0.55, 0.75), (-0.12, 0.10)]);
    let apart = legs4([(0.28, 0.08), (-0.28, 0.08)]);
    let legs = legs_track(t, &[(0.0, stand), (0.8, kneel), (1.55, kneel), (2.15, stand), (2.35, step_l), (2.65, apart), (2.95, stand), (3.0, stand), (3.45, kneel), (5.75, kneel), (6.3, stand)]);
    Body {
        hands: Some(([l, r], [wl, 1.0 - smooth(t, 6.25, PEG_LEN)])),
        ground: true,
        hand: [if (0.85..4.4).contains(&t) { H_MUG } else { H_OPEN }, H_REINS],
        head: (0.0, track(t, &[(0.0, 0.0), (0.6, -0.3), (1.6, -0.3), (2.1, 0.0), (3.0, 0.0), (3.4, -0.35), (5.7, -0.35), (6.2, 0.0)]), 0.0),
        lean: track(t, &[(0.0, 0.0), (0.6, 0.4), (0.9, 0.85), (1.0, 0.9), (1.55, 0.6), (2.1, 0.05), (3.0, 0.05), (3.4, 0.7), (3.7, 0.85), (4.0, 0.6), (5.6, 0.6), (6.0, 0.2), (PEG_LEN, 0.0)]),
        steady: 0.5 * pulse(t - 0.5, 5.4, 0.4),
        legs: Some((legs, smooth(t, 0.0, 0.3) * (1.0 - smooth(t, 6.0, PEG_LEN)))),
        fwd: PEG_STEP * smooth(t, 2.15, 2.95),
        ..Body::default()
    }
}

// ---- the brush

/// When the brush goes into his coat pocket (it is in his hand until then).
pub const BRUSH_AWAY: f32 = 4.05;
/// The strokes: where each starts and ends on the cob's near side (the right hand on the back of
/// the brush), and when.
const STROKES: [(f32, V3, V3); 3] = [
    (0.5, V3::new(0.44, 1.40, 0.45), V3::new(0.26, 1.30, 0.42)),
    (1.6, V3::new(0.16, 1.24, 0.36), V3::new(-0.06, 1.04, 0.35)),
    (2.7, V3::new(-0.24, 1.22, 0.35), V3::new(-0.54, 1.16, 0.35)),
];
const STROKE: f32 = 0.7;
const OFF: V3 = V3::new(0.0, 0.03, -0.09);
const POCKET_R: V3 = V3::new(-0.19, 0.88, 0.08);

/// How far the brush is down on the coat, 0..1, `t` seconds into `brush`.
pub fn brushing(t: f32) -> f32 {
    STROKES.iter().map(|(s, ..)| pulse(t - s + 0.06, STROKE + 0.12, 0.08)).fold(0.0, f32::max)
}

fn brush(t: f32) -> Body {
    let mut keys = vec![(0.0, CARRY_R), (0.15, CARRY_R)];
    for (s, a, b) in STROKES {
        keys.extend([(s - 0.22, a + OFF), (s, a), (s + STROKE, b), (s + STROKE + 0.12, b + OFF)]);
    }
    keys.extend([(3.6, v3(-0.24, 1.0, 0.2)), (BRUSH_AWAY - 0.05, POCKET_R), (BRUSH_AWAY + 0.1, POCKET_R)]);
    let r = path(t, &keys);
    let wr = track(t, &[(0.0, 1.0), (BRUSH_AWAY + 0.1, 1.0), (BRUSH_LEN, 0.0)]);
    let l = v3(0.36, 1.34, 0.46);
    let wl = track(t, &[(1.3, 0.0), (1.6, 1.0), (3.4, 1.0), (3.8, 0.0)]);
    let on = smooth(t, 0.2, 0.45) * (1.0 - smooth(t, 3.45, 3.8));
    Body {
        hands: Some(([l, r], [wl, wr])),
        hand: [H_OPEN, if t < BRUSH_AWAY { H_REINS } else { H_POCKETS }],
        wrist: [-1.2 * wl, -1.3 * on],
        head: (track(t, &[(0.3, 0.0), (0.6, 0.45), (1.3, 0.3), (1.7, 0.05), (2.4, -0.05), (2.8, -0.4), (3.5, -0.5), (3.9, 0.0)]), -0.08 * on, 0.0),
        lean: 0.08 * on,
        ..Body::default()
    }
}

// ---- his feet

/// The hoof he holds, in his left hand: when the cob gives it him and when it is down again.
const HOOF_UP: (f32, f32) = (1.2, 1.85);
const HOOF_DOWN: (f32, f32) = (3.9, 4.35);
/// Where he holds it.
const HOLD: V3 = V3::new(0.30, 0.46, 0.50);
/// When the hoof pick is out of his back pocket.
pub const PICK_OUT: (f32, f32) = (1.45, 3.95);
const HIP_POCKET: V3 = V3::new(-0.17, 0.95, -0.05);

/// His left hand `t` seconds into `feet`: down the foreleg's front, under the fetlock, up with
/// the hoof, held, and down with it.
fn feet_left(t: f32) -> V3 {
    let p = v3;
    let wob = p(0.0, 0.012 * (t * 7.0).sin() * pulse(t - 2.0, 1.8, 0.3), 0.0);
    path(t, &[(0.0, p(0.2, 0.86, 0.05)), (0.4, p(0.26, 1.0, 0.30)), (0.8, p(0.27, 0.62, 0.32)), (1.15, p(0.27, 0.28, 0.35)), (HOOF_UP.0, p(0.27, 0.28, 0.35)), (HOOF_UP.1, HOLD), (HOOF_DOWN.0, HOLD + wob), (HOOF_DOWN.1, p(0.27, 0.22, 0.40)), (4.45, p(0.27, 0.24, 0.40)), (FEET_LEN, p(0.2, 0.86, 0.05))])
}

/// The hoof in his hand `t` seconds into `feet`: where the cob's near fore is to be (the middle
/// of the hoof, in the figure's space) and how far it is his, 0..1 (`beasts/tended.rs` lifts it
/// there).
pub fn hoof(t: f32) -> Option<(V3, f32)> {
    let w = smooth(t, HOOF_UP.0 - 0.05, HOOF_UP.0 + 0.3) * (1.0 - smooth(t, HOOF_DOWN.1 - 0.1, HOOF_DOWN.1 + 0.05));
    (w > 0.0).then(|| (feet_left(t) + v3(0.0, 0.0, 0.02), w))
}

fn feet(t: f32) -> Body {
    let p = v3;
    let l = feet_left(t);
    let wl = track(t, &[(0.0, 0.0), (0.35, 1.0), (4.45, 1.0), (FEET_LEN, 0.0)]);
    let pick = |s: f32| HOLD + p(-0.12, 0.08 + 0.04 * s, -0.04 + 0.06 * s);
    let r = path(t, &[(0.0, p(-0.2, 0.86, 0.05)), (1.25, p(-0.2, 0.86, 0.05)), (1.45, HIP_POCKET), (1.6, HIP_POCKET), (2.0, pick(0.0)), (2.4, pick(1.0)), (2.55, pick(0.0)), (2.95, pick(1.0)), (3.1, pick(0.0)), (3.5, pick(1.0)), (3.75, p(-0.2, 0.9, 0.1)), (3.9, HIP_POCKET), (4.0, HIP_POCKET)]);
    let wr = track(t, &[(1.2, 0.0), (1.45, 1.0), (3.95, 1.0), (4.3, 0.0)]);
    let bend = legs4([(0.5, 0.9), (0.4, 0.8)]);
    let deep = legs4([(1.0, 1.6), (0.8, 1.5)]);
    let stand = legs4([(0.0, 0.05), (0.0, 0.05)]);
    let legs = legs_track(t, &[(0.0, stand), (0.6, bend), (1.2, deep), (1.9, bend), (3.9, bend), (4.35, deep), (FEET_LEN, stand)]);
    let pick_out = (PICK_OUT.0..PICK_OUT.1).contains(&t);
    Body {
        hands: Some(([l, r], [wl, wr])),
        ground: true,
        hand: [if (1.1..4.4).contains(&t) { H_MUG } else { H_OPEN }, if pick_out { H_REINS } else { H_RELAXED }],
        wrist: [-0.8 * wl, 0.0],
        head: (0.25 * wl, track(t, &[(0.0, 0.0), (0.6, -0.3), (1.2, -0.45), (4.4, -0.45), (FEET_LEN, 0.0)]), 0.0),
        lean: track(t, &[(0.0, 0.0), (0.5, 0.35), (1.15, 0.95), (1.6, 0.7), (3.9, 0.7), (4.3, 0.9), (4.6, 0.4), (FEET_LEN, 0.0)]),
        steady: 0.5 * pulse(t - 0.4, 4.2, 0.4),
        legs: Some((legs, smooth(t, 0.0, 0.3) * (1.0 - smooth(t, 4.6, FEET_LEN)))),
        ..Body::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pin is pulled from where it stood and driven home a step on, flush at the last blow;
    /// the mallet's head is on the pin's top at each blow; the hoof is his only in the middle of
    /// `feet`.
    #[test]
    fn the_pin_moves_a_step_on_and_the_mallet_meets_it() {
        assert_eq!(pin(0.2), Pin::Ground(PIN_AT));
        assert_eq!(pin(2.5), Pin::Held);
        let Pin::Ground(end) = pin(PEG_LEN) else { panic!() };
        assert!((end - (PIN_AT + v3(0.0, 0.0, PEG_STEP))).norm() < 1e-4, "{end:?}");
        for b in BLOWS {
            let h = mallet_head(b).unwrap();
            let Pin::Ground(at) = pin(b) else { panic!() };
            let top = at.y + PIN_TOP;
            assert!((h.x - PIN_AT.x).abs() < 0.01 && (h.z - PIN_AT.z).abs() < 0.01 && (h.y - MALLET_HEAD_R - top).abs() < 0.03, "blow at {b}: head {h:?}, top {top}");
        }
        assert!(hoof(0.5).is_none() && hoof(3.0).is_some_and(|h| h.1 > 0.99) && hoof(FEET_LEN).is_none());
    }

    /// Every moment of each is a pose (no key out of its order along a path).
    #[test]
    fn every_moment_is_a_pose() {
        for g in WATER..=FEET {
            for i in 0..=(len(g) * 100.0) as i32 {
                let b = body(g, i as f32 * 0.01);
                let (h, w) = b.hands.unwrap();
                assert!(h.iter().all(|p| p.iter().all(|v| v.is_finite())) && w.iter().all(|v| v.is_finite()) && b.lean.is_finite(), "{} at {}", GESTURES[g as usize], i as f32 * 0.01);
            }
        }
    }
}
