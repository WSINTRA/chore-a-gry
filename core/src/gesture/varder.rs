//! The actions at his varder (`bed`, `rise`: docs/story/actions.md): up its steps and in at its
//! doors for the night, and out and down them in the morning, a stretch at the foot. The whole
//! body moves (`Body::fwd`, `Body::rise`) from where he stands at the foot of the steps, over
//! the treads, the footboard and the sill as `crate::varder` has them; the doors swing as these
//! say (`door`), and inside he is not drawn (`hidden`).
use super::*;
use crate::varder::{knob, FLOOR, FOOT_DOWN, FOOT_UP, KNOB_Z, ON_FOOTBOARD, OPEN, TREADS};
use nalgebra::Vector4;

/// How long each takes, seconds.
pub(super) const BED_LEN: f32 = 3.4;
pub(super) const RISE_LEN: f32 = 4.75;

/// A step up or down, seconds.
const UP_STEP: f32 = 0.27;
const DOWN_STEP: f32 = 0.24;

/// Legs (thigh, knee): straight under him; the foot up on the tread above; trailing on the
/// tread below; high over the sill; reaching down to the tread below; the knee giving as he
/// lowers onto it.
const STRAIGHT: (f32, f32) = (0.02, 0.06);
const LIFT: (f32, f32) = (0.95, 1.40);
const TRAIL: (f32, f32) = (-0.22, 0.45);
const HIGH: (f32, f32) = (1.28, 1.95);
const REACH: (f32, f32) = (0.52, 0.18);
const GIVE: (f32, f32) = (0.30, 0.78);
const PACE: [(f32, f32); 2] = [(0.34, 0.42), (-0.2, 0.3)];

fn l4(l: (f32, f32), r: (f32, f32)) -> Vector4<f32> {
    Vector4::new(l.0, l.1, r.0, r.1)
}

/// Where he is on the way up (x in the model, the height his lowest foot is on).
fn bed_way(t: f32) -> (f32, f32) {
    let mut xs = vec![(0.0, FOOT_UP), (0.1, FOOT_UP)];
    let mut hs = vec![(0.0, 0.0), (0.1, 0.0)];
    for (k, (x, h)) in TREADS.iter().rev().enumerate() {
        let t0 = k as f32 * UP_STEP;
        xs.push((t0 + UP_STEP, *x));
        hs.push((t0 + UP_STEP, *h));
        if k < 3 {
            xs.push((t0 + UP_STEP + 0.1, *x));
            hs.push((t0 + UP_STEP + 0.1, *h));
        }
    }
    // the doors opened from the top tread; onto the footboard, over the sill, and in
    xs.extend([(1.65, TREADS[0].0), (1.9, ON_FOOTBOARD), (2.05, ON_FOOTBOARD), (2.3, 1.58), (2.42, 1.58), (2.6, 1.32), (3.0, 0.8)]);
    hs.extend([(1.65, TREADS[0].1), (1.9, FLOOR)]);
    (track(t, &xs), track(t, &hs))
}

/// The legs on the way up.
fn bed_legs(t: f32) -> [(f32, f32); 2] {
    let mut keys = vec![(0.0, l4(STRAIGHT, STRAIGHT))];
    // a tread a step, the left foot first
    let mut lead_left = true;
    let mut trail_other = STRAIGHT;
    for k in 0..4 {
        let t0 = k as f32 * UP_STEP;
        let (up, other) = (LIFT, trail_other);
        keys.push((t0 + 0.45 * UP_STEP, if lead_left { l4(up, other) } else { l4(other, up) }));
        keys.push((t0 + UP_STEP, if lead_left { l4(STRAIGHT, TRAIL) } else { l4(TRAIL, STRAIGHT) }));
        trail_other = TRAIL;
        lead_left = !lead_left;
    }
    // (the last up was the right: the left comes up beside it)
    keys.push((1.3, l4(STRAIGHT, STRAIGHT)));
    keys.push((1.65, l4(STRAIGHT, STRAIGHT)));
    // onto the footboard
    keys.push((1.77, l4((0.7, 1.05), STRAIGHT)));
    keys.push((1.9, l4(STRAIGHT, TRAIL)));
    keys.push((2.0, l4(STRAIGHT, STRAIGHT)));
    // over the sill, one leg and the other
    keys.push((2.15, l4(HIGH, STRAIGHT)));
    keys.push((2.3, l4(STRAIGHT, TRAIL)));
    keys.push((2.42, l4(STRAIGHT, HIGH)));
    keys.push((2.58, l4(STRAIGHT, STRAIGHT)));
    // a pace or two in
    keys.push((2.72, l4(PACE[0], PACE[1])));
    keys.push((2.86, l4(PACE[1], PACE[0])));
    keys.push((3.0, l4(STRAIGHT, STRAIGHT)));
    legs_track(t, &keys)
}

/// `bed`, `t` seconds in (`BED_LEN`): at the foot of the varder's steps facing them. Up the four
/// treads a foot to each (to 1.1 s); from the top one he takes the two knobs and draws the doors
/// open, letting them swing on (to 1.95 s); a step onto the footboard, a leg over the sill and the
/// other, a pace or two in; the doors close behind him and he is not seen (from 3.15 s).
pub(super) fn bed(t: f32) -> Body {
    let (x, h) = bed_way(t);
    // the knobs as the doors come open, in his own space (he faces -x: his left is -y)
    let a = door_at(BED, t);
    let hand = |side: f32| {
        let (kx, ky) = knob(a, side);
        v3(-ky, KNOB_Z - h, x - kx)
    };
    let w = track(t, &[(0.82, 0.0), (1.12, 1.0), (1.5, 1.0), (1.75, 0.0)]);
    Body {
        hands: Some(([hand(-1.0), hand(1.0)], [w, w])),
        hand: [if (1.05..1.6).contains(&t) { H_MUG } else { H_OPEN }; 2],
        wrist: [-0.9 * w, -0.9 * w],
        head: (0.0, track(t, &[(0.0, 0.0), (0.3, -0.18), (1.0, -0.08), (1.3, -0.12), (1.7, 0.0), (2.1, -0.15), (2.6, 0.0)]), 0.0),
        lean: track(t, &[(0.0, 0.0), (0.25, 0.22), (1.0, 0.22), (1.15, 0.28), (1.55, 0.04), (1.8, 0.18), (2.2, 0.32), (2.6, 0.1), (BED_LEN, 0.05)]),
        legs: Some((bed_legs(t), 1.0)),
        rise: h,
        fwd: FOOT_UP - x,
        steady: 0.5,
        ..Body::default()
    }
}

/// Where he is on the way out (x in the model, the height his lowest foot is on).
fn rise_way(t: f32) -> (f32, f32) {
    let mut xs = vec![(1.1, 0.85), (1.35, 1.2), (1.6, 1.55), (1.85, ON_FOOTBOARD), (1.92, ON_FOOTBOARD), (2.2, TREADS[0].0)];
    let mut hs = vec![(1.85, FLOOR), (1.92, FLOOR), (2.2, TREADS[0].1)];
    let below: Vec<(f32, f32)> = TREADS[1..].iter().copied().chain([(2.95, 0.0)]).collect();
    for (k, (x, h)) in below.iter().enumerate() {
        let t0 = 2.2 + k as f32 * DOWN_STEP;
        xs.push((t0 + DOWN_STEP, *x));
        hs.push((t0 + 0.3 * DOWN_STEP, below.get(k.wrapping_sub(1)).map_or(TREADS[0].1, |p| p.1)));
        hs.push((t0 + 0.8 * DOWN_STEP, *h));
    }
    xs.push((3.45, FOOT_DOWN));
    (track(t, &xs), track(t, &hs))
}

/// The legs on the way out.
fn rise_legs(t: f32) -> [(f32, f32); 2] {
    let mut keys = vec![(1.1, l4(STRAIGHT, STRAIGHT)), (1.22, l4(PACE[0], PACE[1])), (1.35, l4(STRAIGHT, STRAIGHT))];
    // over the sill and onto the footboard
    keys.extend([(1.48, l4(HIGH, STRAIGHT)), (1.62, l4(STRAIGHT, TRAIL)), (1.75, l4(STRAIGHT, HIGH)), (1.88, l4(STRAIGHT, STRAIGHT))]);
    // down onto the top tread, then a tread a step, the feet taking turns
    keys.extend([(2.05, l4(REACH, GIVE)), (2.2, l4(STRAIGHT, TRAIL))]);
    let mut lead_left = false;
    for k in 0..4 {
        let t0 = 2.2 + k as f32 * DOWN_STEP;
        keys.push((t0 + 0.5 * DOWN_STEP, if lead_left { l4(REACH, GIVE) } else { l4(GIVE, REACH) }));
        keys.push((t0 + DOWN_STEP, if lead_left { l4(STRAIGHT, TRAIL) } else { l4(TRAIL, STRAIGHT) }));
        lead_left = !lead_left;
    }
    keys.extend([(3.3, l4(PACE[1], PACE[0])), (3.45, l4(STRAIGHT, STRAIGHT))]);
    legs_track(t, &keys)
}

/// `rise`, `t` seconds in (`RISE_LEN`): stood at the foot of the varder's steps facing out, he
/// comes from inside. Nothing to see at first (under a dip, the picture black); the doors swing
/// open (0.9 s) and he is in the doorway (1.12 s); over the sill onto the footboard, down onto
/// the top tread pushing the doors to behind him with the backs of his hands (they swing shut),
/// down the steps and a pace on (3.45 s); a stretch, the arms up over his head and back, a roll
/// of the shoulders as they come down, and a look up at the sky.
pub(super) fn rise(t: f32) -> Body {
    let p = v3;
    let (x, h) = rise_way(t);
    // pushing the doors to: the knobs behind him (he faces +x: his left is +y)
    let a = door_at(RISE, t);
    let knob_at = |side: f32| {
        let (kx, ky) = knob(a, side);
        v3(ky, KNOB_Z - h, kx - x)
    };
    let push = track(t, &[(1.85, 0.0), (1.98, 1.0), (2.14, 1.0), (2.32, 0.0)]);
    let up = track(t, &[(3.45, 0.0), (3.62, 1.0), (4.3, 1.0), (4.55, 0.0)]);
    let stretch = |s: f32| path(t, &[(3.45, p(s * 0.22, 0.95, 0.12)), (3.78, p(s * 0.17, 1.98, 0.04)), (4.0, p(s * 0.2, 2.0, -0.02)), (4.3, p(s * 0.34, 1.2, -0.06)), (4.55, p(s * 0.2, 0.86, 0.04))]);
    let hands = if t < 3.0 { [knob_at(1.0), knob_at(-1.0)] } else { [stretch(1.0), stretch(-1.0)] };
    let w = if t < 3.0 { push } else { up };
    // (the shoulders rolled as the arms come down; a look up at the sky)
    let roll = pulse(t - 4.0, 0.45, 0.15);
    Body {
        hands: Some((hands, [w, w])),
        hand: [H_OPEN; 2],
        wrist: if t < 3.0 { [0.6 * w, 0.6 * w] } else { [1.2 * w, 1.2 * w] },
        flex: if t < 3.0 { [-0.7 * w, -0.7 * w] } else { [0.0; 2] },
        head: (
            track(t, &[(4.1, 0.0), (4.35, 0.22), (4.6, 0.18), (RISE_LEN, 0.0)]),
            track(t, &[(1.1, -0.05), (1.6, -0.2), (1.9, -0.05), (2.3, -0.22), (3.2, -0.15), (3.45, 0.0), (3.8, 0.22), (4.0, 0.22), (4.2, 0.05), (4.4, 0.36), (4.6, 0.34), (RISE_LEN, 0.0)]),
            0.06 * roll,
        ),
        shrug: 0.03 * up * smooth(t, 3.6, 3.85) + 0.035 * roll,
        lean: track(t, &[(1.1, 0.05), (1.5, 0.2), (1.9, 0.08), (2.3, 0.12), (3.2, 0.1), (3.45, 0.0), (3.85, -0.13), (4.05, -0.13), (4.35, 0.06), (4.6, 0.0)]),
        legs: Some((rise_legs(t), smooth(t, 1.0, 1.1))),
        rise: if t < 1.1 { FLOOR } else { h },
        fwd: (if t < 1.1 { 0.85 } else { x }) - FOOT_DOWN,
        steady: 0.4,
        ..Body::default()
    }
}

/// How far open the doors are (radians) `t` seconds into `bed` or `rise`.
pub(super) fn door_at(g: u8, t: f32) -> f32 {
    match g {
        BED => track(t, &[(1.12, 0.0), (1.95, OPEN), (2.75, OPEN), (3.25, 0.0)]),
        RISE => track(t, &[(0.9, 0.0), (1.4, OPEN), (1.98, OPEN), (2.75, 0.0)]),
        _ => 0.0,
    }
}

/// Whether he is in the varder behind its doors (not drawn) `t` seconds into `bed` or `rise`.
pub(super) fn inside_at(g: u8, t: f32) -> bool {
    match g {
        BED => t >= 3.15,
        RISE => t < 1.12,
        _ => false,
    }
}
