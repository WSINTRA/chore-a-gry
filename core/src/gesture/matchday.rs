//! A trotting match's moments (harness/docs/trot.md, "Gestures"): the cap dropped to start
//! them, the stakes handed to the third man and paid out to the winner, the hands shaken on it,
//! the winner's arm up at the line and the loser's nod. Each plays once, a few seconds long.
//!
//! The ones between two men are made for two stood facing each other `APART` apart, cued at the
//! same moment: each one's right hand comes to the same place in the world between them (`MEET`
//! in his own space), and what passes (the notes) leaves one hand as it comes into the other at
//! the same second (`PASS`, `COUNTS`).
use super::{path, pulse, track, Body, H_FIST, H_MUG, H_OPEN, H_POCKETS, H_RELAXED};
use crate::math::{smooth, v3, V3};

/// How far apart, metres, two men stand facing each other for `stakein` and `staketake`,
/// `stakepay` and `paytake`, `shakeon` and `shakeon`.
pub const APART: f32 = 0.8;
/// Where a right hand goes to meet the other man's (his own space: a little across him, at the
/// waist, halfway to the other man).
const MEET: V3 = V3::new(-0.03, 1.08, APART * 0.5);
/// The other man's right hand under it, from his own side: the same place in the world, a few
/// centimetres lower (a palm up under the notes).
const UNDER: V3 = V3::new(0.03, 1.035, APART * 0.5);

const SIDE_R: V3 = V3::new(-0.2, 0.86, 0.05);
const SIDE_L: V3 = V3::new(0.2, 0.86, 0.05);
/// His trouser pockets, as `tab`'s.
const POCKET_R: V3 = V3::new(-0.19, 0.9, 0.09);
const POCKET_L: V3 = V3::new(0.19, 0.9, 0.09);

pub const STARTCAP_LEN: f32 = 3.4;
/// When the cap comes down in `startcap`, seconds in: they are off.
pub const STARTCAP_DROP: f32 = 2.2;
pub const STAKEIN_LEN: f32 = 3.2;
pub const STAKETAKE_LEN: f32 = 3.6;
/// When the notes go from the hand of the man putting up his stake to the third man's, seconds
/// into `stakein` and `staketake`.
pub const PASS: f32 = 1.65;
pub const STAKEPAY_LEN: f32 = 4.6;
pub const PAYTAKE_LEN: f32 = 4.6;
/// When each note is laid in the winner's hand in `stakepay` (and is in it in `paytake`).
pub const COUNTS: [f32; 4] = [1.3, 2.0, 2.7, 3.4];
pub const SHAKEON_LEN: f32 = 2.8;
pub const WINARM_LEN: f32 = 3.0;
pub const LOSENOD_LEN: f32 = 2.4;

/// A right hand's weight: up over the first quarter second, down over the last half.
fn weight(t: f32, len: f32) -> f32 {
    track(t, &[(0.0, 0.0), (0.3, 1.0), (len - 0.5, 1.0), (len, 0.0)])
}

/// `startcap`: his cap held up high in his right hand (by 0.35 s) for them to see, and swept down
/// at `STARTCAP_DROP` (in a fifth of a second, out in front of him at the waist): they are off.
/// His eyes on the road.
pub(super) fn startcap(t: f32) -> Body {
    let up = v3(-0.23, 1.97, 0.14);
    let down = v3(-0.24, 1.0, 0.46);
    let r = path(t, &[(0.0, SIDE_R), (0.4, up), (STARTCAP_DROP - 0.12, up), (STARTCAP_DROP + 0.08, down), (2.6, down), (3.2, SIDE_R)]);
    // (held up, it is shaken a little to catch their eye)
    let r = r + v3(0.012 * (t * 7.0).sin(), 0.0, 0.0) * pulse(t - 0.5, 1.4, 0.3);
    Body {
        hands: Some(([SIDE_L, r], [0.0, track(t, &[(0.0, 0.0), (0.25, 1.0), (2.75, 1.0), (STARTCAP_LEN, 0.0)])])),
        hand: [H_RELAXED, H_MUG],
        wrist: [0.0, track(t, &[(0.2, 0.0), (0.4, -0.6), (STARTCAP_DROP, -0.6), (STARTCAP_DROP + 0.1, 0.0)])],
        head: (0.0, track(t, &[(0.0, 0.0), (0.4, 0.06), (STARTCAP_DROP, 0.06), (STARTCAP_DROP + 0.2, -0.05), (3.0, 0.0)]), 0.0),
        lean: 0.12 * pulse(t - (STARTCAP_DROP - 0.05), 0.9, 0.2),
        cap: t < STARTCAP_LEN - 0.2,
        ..Body::default()
    }
}

/// `stakein`: his stake from his right trouser pocket (0.6 s), held out to the third man in front
/// of him (`APART`), let go into his hand at `PASS`, and his hand back.
pub(super) fn stakein(t: f32) -> Body {
    let r = path(t, &[(0.0, SIDE_R), (0.35, POCKET_R), (0.6, POCKET_R), (1.0, v3(-0.13, 1.0, 0.3)), (1.3, MEET), (1.9, MEET), (2.35, v3(-0.15, 0.97, 0.25)), (2.8, SIDE_R)]);
    let hand = if (0.3..0.6).contains(&t) { H_POCKETS } else if (0.6..PASS).contains(&t) { H_MUG } else if t < 2.3 { H_OPEN } else { H_RELAXED };
    Body {
        hands: Some(([SIDE_L, r], [0.0, weight(t, STAKEIN_LEN)])),
        hand: [H_RELAXED, hand],
        wrist: [0.0, track(t, &[(0.9, 0.0), (1.3, -0.45), (1.9, -0.45), (2.3, 0.0)])],
        head: (0.0, track(t, &[(0.9, 0.0), (1.3, -0.12), (1.9, -0.12), (2.4, 0.0)]), 0.0),
        lean: 0.07 * pulse(t - 0.9, 1.3, 0.3),
        notes: [false, (0.5..PASS).contains(&t)],
        ..Body::default()
    }
}

/// `staketake`: the third man's right hand out palm up under the notes held out to him (by
/// 1.25 s), closed on them at `PASS`, brought in for a look at them, and into his pocket.
pub(super) fn staketake(t: f32) -> Body {
    let look = v3(-0.1, 1.05, 0.33);
    let r = path(t, &[(0.0, SIDE_R), (0.6, v3(-0.12, 0.98, 0.27)), (1.25, UNDER), (1.8, UNDER), (2.25, look), (2.7, look), (3.05, POCKET_R), (3.25, POCKET_R), (3.55, SIDE_R)]);
    let hand = if t < PASS { H_OPEN } else if t < 3.0 { H_MUG } else if t < 3.3 { H_POCKETS } else { H_RELAXED };
    Body {
        hands: Some(([SIDE_L, r], [0.0, weight(t, STAKETAKE_LEN)])),
        hand: [H_RELAXED, hand],
        wrist: [0.0, track(t, &[(0.6, 0.0), (1.2, 1.0), (1.75, 1.0), (2.25, 0.2), (2.8, 0.2), (3.1, 0.0)])],
        head: (0.0, track(t, &[(0.8, 0.0), (1.2, -0.12), (1.9, -0.12), (2.25, -0.26), (2.7, -0.26), (3.1, 0.0)]), 0.0),
        notes: [false, (PASS..3.2).contains(&t)],
        ..Body::default()
    }
}

/// `stakepay`: the third man's wad from his left pocket, held before him (0.9 s), and counted
/// note by note into the winner's hand held out palm up in front of him (`COUNTS`): his right
/// hand takes each off the wad and lays it there, his eyes on it; the rest back in his pocket.
pub(super) fn stakepay(t: f32) -> Body {
    let wad = v3(0.13, 1.1, 0.31);
    let pick = v3(0.07, 1.11, 0.33);
    let lay = v3(0.03, 1.07, APART * 0.5);
    let l = path(t, &[(0.0, SIDE_L), (0.3, POCKET_L), (0.5, POCKET_L), (0.9, wad), (3.6, wad), (4.0, POCKET_L), (4.2, POCKET_L), (4.5, SIDE_L)]);
    let mut keys = vec![(0.0, SIDE_R), (0.7, v3(-0.08, 1.02, 0.3))];
    for c in COUNTS {
        keys.push((c - 0.3, pick));
        keys.push((c, lay));
    }
    keys.push((3.9, v3(-0.12, 0.98, 0.27)));
    keys.push((4.4, SIDE_R));
    let r = path(t, &keys);
    let carrying = COUNTS.iter().any(|c| (c - 0.27..*c).contains(&t));
    Body {
        hands: Some(([l, r], [track(t, &[(0.0, 0.0), (0.25, 1.0), (4.1, 1.0), (STAKEPAY_LEN, 0.0)]), weight(t, STAKEPAY_LEN)])),
        hand: [if (0.3..0.5).contains(&t) || (4.0..4.2).contains(&t) { H_POCKETS } else if (0.5..4.0).contains(&t) { H_MUG } else { H_RELAXED }, if carrying { H_MUG } else if (0.6..3.6).contains(&t) { H_OPEN } else { H_RELAXED }],
        wrist: [track(t, &[(0.5, 0.0), (0.9, 0.5), (3.6, 0.5), (4.0, 0.0)]), track(t, &[(0.7, 0.0), (1.0, -0.4), (3.5, -0.4), (3.9, 0.0)])],
        head: (0.0, track(t, &[(0.6, 0.0), (1.0, -0.24), (3.5, -0.24), (3.9, 0.0)]), 0.0),
        lean: 0.06 * pulse(t - 0.8, 2.9, 0.3),
        notes: [(0.45..4.05).contains(&t), carrying],
        ..Body::default()
    }
}

/// `paytake`: the winner's right hand held out palm up before the third man (by 0.9 s), the notes
/// counted into it (`COUNTS`: in it from the first), closed on them and into his pocket.
pub(super) fn paytake(t: f32) -> Body {
    let under = v3(-0.03, 1.02, APART * 0.5);
    let r = path(t, &[(0.0, SIDE_R), (0.5, v3(-0.12, 0.98, 0.28)), (0.9, under), (3.7, under), (4.05, POCKET_R), (4.2, POCKET_R), (4.55, SIDE_R)]);
    let hand = if t < 3.6 { H_OPEN } else if t < 4.0 { H_MUG } else if t < 4.25 { H_POCKETS } else { H_RELAXED };
    Body {
        hands: Some(([SIDE_L, r], [0.0, weight(t, PAYTAKE_LEN)])),
        hand: [H_RELAXED, hand],
        wrist: [0.0, track(t, &[(0.4, 0.0), (0.9, 1.0), (3.6, 1.0), (4.0, 0.0)])],
        head: (0.0, track(t, &[(0.6, 0.0), (1.0, -0.18), (3.5, -0.18), (3.9, 0.0)]), 0.0),
        notes: [false, (COUNTS[0]..4.15).contains(&t)],
        ..Body::default()
    }
}

/// `shakeon`: right hands out to each other (`APART`), met by 0.7 s, shaken three times, a nod,
/// and let go.
pub(super) fn shakeon(t: f32) -> Body {
    let at = v3(-0.03, 1.04, APART * 0.5);
    let r = path(t, &[(0.0, SIDE_R), (0.4, v3(-0.13, 1.0, 0.28)), (0.7, at), (2.0, at), (2.6, SIDE_R)]);
    let pump = 0.035 * (std::f32::consts::TAU * 2.6 * (t - 0.8)).sin() * smooth(t, 0.75, 0.9) * (1.0 - smooth(t, 1.8, 1.95));
    Body {
        hands: Some(([SIDE_L, r + v3(0.0, pump, 0.0)], [0.0, weight(t, SHAKEON_LEN)])),
        hand: [H_RELAXED, if (0.6..2.05).contains(&t) { H_MUG } else if t < 0.6 { H_OPEN } else { H_RELAXED }],
        head: (0.0, -0.12 * pulse(t - 0.9, 0.8, 0.25), 0.0),
        lean: 0.06 * pulse(t - 0.2, 2.2, 0.4),
        ..Body::default()
    }
}

/// `winarm`: at the line, his right arm punched up, the fist high (by 0.3 s), shaken, his head
/// up; and down. Done stood or up on the box (the left hand keeps the reins: `on_box`).
pub(super) fn winarm(t: f32) -> Body {
    let up = v3(-0.21, 1.98, 0.1);
    let shake = 0.025 * (t * 9.0).sin() * pulse(t - 0.4, 1.9, 0.3);
    let r = path(t, &[(0.0, SIDE_R), (0.3, up), (2.4, up), (2.95, SIDE_R)]) + v3(0.0, shake, 0.0);
    Body {
        hands: Some(([SIDE_L, r], [0.0, weight(t, WINARM_LEN)])),
        chest: true,
        hand: [H_RELAXED, H_FIST],
        head: (0.0, 0.16 * pulse(t, 2.7, 0.3), 0.0),
        ..Body::default()
    }
}

/// `losenod`: a nod to the winner, and his right hand up open, palm out, a moment at the
/// shoulder (a small wave: fair enough); and down. Stood or up on the box (`on_box`).
pub(super) fn losenod(t: f32) -> Body {
    let up = v3(-0.24, 1.52, 0.26);
    let wave = 0.02 * (t * 6.0).sin() * pulse(t - 0.7, 1.1, 0.25);
    let r = path(t, &[(0.0, SIDE_R), (0.35, SIDE_R), (0.75, up), (1.75, up), (2.3, SIDE_R)]) + v3(wave, 0.0, 0.0);
    Body {
        hands: Some(([SIDE_L, r], [0.0, track(t, &[(0.3, 0.0), (0.6, 1.0), (1.8, 1.0), (LOSENOD_LEN, 0.0)])])),
        chest: true,
        hand: [H_RELAXED, H_OPEN],
        wrist: [0.0, -1.1 * pulse(t - 0.5, 1.5, 0.3)],
        head: (0.0, -0.17 * pulse(t, 1.0, 0.2) * (t * std::f32::consts::TAU * 1.5).sin().max(-0.25), 0.0),
        ..Body::default()
    }
}
