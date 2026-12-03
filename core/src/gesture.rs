//! What a figure does with its upper body and hands when it is acting: the gestures a story scene
//! can ask for (`story::data`, `cast ... gesture`, `gesture <cast> <name>`), the hand poses
//! (finger curls on the finger bones of a skinned character, `assets/hwm.py`), sitting on things
//! of different heights, and the small movement of somebody standing still. `render.rs` asks
//! here what the body should do (`body`), poses the figure, then calls `pose_hand` for the
//! fingers. `face.rs` is the face.
use crate::footing::{self, Asker, Hint};
use crate::gfx::{Scene, H};
use crate::meshgen::Bone;
use crate::math::{V3, v3};
use crate::models::{FOOT, HIP_Y, KNEE};
use crate::math::{rot_y, rot_z, smooth};
use nalgebra::UnitQuaternion;
use std::f32::consts::PI;

/// The gestures of the story syntax, by index (`Human::gesture`). The first nine are held as
/// long as they are set; of the rest `nod shake shrug tab cap` play once and let go, and so do
/// the actions (`examine peer kindle lift setdown bed rise`: the whole body, `action`).
pub const GESTURES: [&str; 29] = ["none", "pockets", "fold", "point", "mug", "reach", "wave", "explain", "search", "nod", "shake", "shrug", "horse", "gate", "tab", "cap", "reins", "phone", "strum", "pint", "cheer", "groan", "examine", "peer", "kindle", "lift", "setdown", "bed", "rise"];
/// The actions (a stage's `act`, docs/story/actions.md): the whole body, knees and all, at
/// something on the ground or in front of him. `examine`: down on one knee by it, the thing on
/// the ground taken up in his right hand (`Body::hold`), turned over, a look off, and up again.
pub const EXAMINE: u8 = 22;
/// Up the wagon's steps: a foot on the second tread and up, a hand on the door frame, a lean in
/// to look, and down again.
pub const PEER: u8 = 23;
/// Down on one knee at a hearth: sticks laid, a match struck (its flare at his fingers), cupped
/// to the kindling, which catches (`KINDLE_CATCH`); a blow to coax it, a moment, and up.
pub const KINDLE: u8 = 24;
/// Down to a bale of hay at his feet, both hands to its strings, and up with it held in front.
pub const LIFT: u8 = 25;
/// The bale he carries put down at his feet, and up again.
pub const SETDOWN: u8 = 26;
/// Up the varder's steps from their foot, the doors drawn open from the top tread, over the sill
/// and in; the doors close behind him (`gesture/varder.rs`, `crate::varder`).
pub const BED: u8 = 27;
/// Out of the varder in the morning: the doors open, over the sill, the doors pushed to behind
/// him, down the steps, and a stretch at their foot.
pub const RISE: u8 = 28;
mod varder;
const EXAMINE_LEN: f32 = 4.8;
const PEER_LEN: f32 = 3.8;
const KINDLE_LEN: f32 = 7.4;
const LIFT_LEN: f32 = 2.1;
const SETDOWN_LEN: f32 = 2.0;
/// When the kindling catches under his hands in `kindle`, seconds in.
pub const KINDLE_CATCH: f32 = 3.9;
/// When the bale leaves the ground in `lift`, and when it is let go of on it in `setdown`.
pub const LIFT_GRAB: f32 = 0.95;
pub const SETDOWN_LET: f32 = 1.05;
/// Whether a gesture is one of the actions (whole body; the head is its own, not the camera's).
pub fn action(g: u8) -> bool {
    (EXAMINE..=RISE).contains(&g)
}
/// How far open the varder's doors are (radians, `crate::varder::OPEN` wide open) `t` seconds
/// into `bed` or `rise`, which swing them; `None` for any other gesture.
pub fn varder_door(g: u8, t: f32) -> Option<f32> {
    matches!(g, BED | RISE).then(|| varder::door_at(g, t))
}
/// Whether he is inside the varder behind its doors (and is not drawn) `t` seconds into `bed` or
/// `rise`.
pub fn in_varder(g: u8, t: f32) -> bool {
    varder::inside_at(g, t)
}
/// How far ahead of his feet, metres, an action wants the thing it is done at (`examine` the
/// rope's end, `kindle` the middle of the fire, `lift` / `setdown` the middle of the bale, `peer`
/// the foot of the steps: he goes up from there).
pub fn action_reach(g: u8) -> f32 {
    match g {
        EXAMINE => 0.62,
        KINDLE => 0.98,
        LIFT | SETDOWN => 0.52,
        _ => 0.0,
    }
}
/// The bale in his hands, held in front by its two strings: the hands' targets (left, right) in
/// his own space, and how far below the hands (their palms) the bale's bottom is (assets/props.py
/// `bale`: 0.36 m high, the strings 0.22 m either side of its middle).
pub const CARRY_HANDS: [V3; 2] = [V3::new(0.22, 0.95, 0.31), V3::new(-0.22, 0.95, 0.31)];
pub const BALE_BELOW: f32 = 0.40;
/// Where the strings are, either side of its middle, and the palms' height over them on the
/// ground.
const STRING: f32 = 0.22;
const ON_STRINGS: f32 = 0.40;
/// A telephone receiver held to his right ear (Ladjo's hand has the receiver in it then).
pub const PHONE: u8 = 17;
/// Playing the guitar (the busker's, `meshgen::folk_props` part `guitar`): the left hand on the
/// neck, the right strumming over the sound hole, the head going with the beat. Its `t` (the
/// seconds since it was asked for) is used for a nod: under 1.3 s he nods to somebody.
pub const STRUM: u8 = 18;
/// The busker's tune goes at this many beats a minute (the page's loop is written to it).
pub const STRUM_BPM: f32 = 96.0;
/// A pint in the right hand at the chest, brought up to the mouth for a drink now and then (the
/// drinkers in a beer garden, `garden.rs`; the glass is `render/folk.rs`'s).
pub const PINT: u8 = 19;
/// Both arms up, the pint held high, bouncing: a goal for his side on the screen.
pub const CHEER: u8 = 20;
/// A hand to the head, the pint dropped to his side, the head down: a goal for the other side.
pub const GROAN: u8 = 21;
/// The gestures that have the pint in the hand.
pub fn holds_pint(g: u8) -> bool {
    matches!(g, PINT | CHEER | GROAN)
}
/// Where the pint is held (the right hand's target, in the figure's space) and how far it is
/// tipped to the mouth (0..1), for a gesture `t` seconds after it was asked for and `clock`.
pub fn pint_hold(gesture: u8, t: f32, clock: f32, sat: bool) -> (V3, f32) {
    let b = body(gesture, t, clock, sat);
    let at = b.hands.map_or(v3(-0.2, 0.86, 0.05), |h| h.0[1]);
    (at, if gesture == PINT { sip(clock) } else { 0.0 })
}
/// A drink from the pint: 0 -> 1 -> 0 over three seconds, every twenty or so.
fn sip(clock: f32) -> f32 {
    let p = (clock * 0.05).fract() * 20.0;
    pulse(p, 3.0, 0.8)
}
/// Hand poses of the story syntax (`hand <cast> <pose>`); `auto` is whatever the gesture wants.
pub const HANDS: [&str; 8] = ["auto", "relaxed", "fist", "point", "open", "reins", "mug", "pockets"];
/// How somebody holds themselves (`Human::pose`): standing; sat on a bench; leaning; sat on a
/// low step, on a bale, up on a trap's seat; sat on the ground.
pub(crate) const POSES: [&str; 7] = ["stand", "sit", "lean", "sit-step", "sit-bale", "sit-seat", "sit-ground"];

/// The bones of a hand besides the game's own `hand_r` (each with `_l` and `_r`).
pub const BONES: [&str; 6] = ["hand", "idx1", "idx2", "fng1", "fng2", "thumb"];

pub const H_RELAXED: u8 = 1;
pub(crate) const H_FIST: u8 = 2;
pub(crate) const H_POINT: u8 = 3;
pub(crate) const H_OPEN: u8 = 4;
pub(crate) const H_REINS: u8 = 5;
pub(crate) const H_MUG: u8 = 6;
pub(crate) const H_POCKETS: u8 = 7;
/// (not in the story syntax: the gesture `tab`'s) a cigarette between the first two fingers;
/// both hands cupped round a flame
pub(crate) const H_TAB: u8 = 8;
pub(crate) const H_CUP: u8 = 9;

/// How a story scene has the townspeople act (`Perform`), by human id: asked by person, never
/// walked. (The player's is `Player::perf`.)
#[derive(Default)]
pub(crate) struct Acting {
    perf: std::collections::BTreeMap<u32, Perform>,
}

impl Acting {
    /// How person `id` is acting: nothing in particular unless a scene says.
    pub(crate) fn perf(&self, id: u32) -> Perform {
        self.perf.get(&id).copied().unwrap_or_default()
    }

    pub(crate) fn set_perf(&mut self, id: u32, p: Perform) {
        self.perf.insert(id, p);
    }
}

/// A figure's performance this frame, set by whatever directs it (the story's director for its
/// cast and for Ladjo; `render.rs` fills in the look of passers-by).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Perform {
    /// A point in the world to look at (a speaker's face, the player).
    pub(crate) look: Option<[f32; 3]>,
    /// Expression, an index into `face::EXPRESSIONS`.
    pub(crate) face: u8,
    /// How far speech has the mouth open, 0..1, and how wide (-1 pursed .. 1 spread).
    pub(crate) talk: f32,
    pub(crate) wide: f32,
    /// The mouth's shape (`face::Viseme`, `face::Shape`): the default leaves it to `talk`.
    pub(crate) mouth: crate::face::Shape,
    /// Hand poses (left, right), indices into `HANDS`; 0 leaves it to the gesture.
    pub(crate) hands: [u8; 2],
    /// The gesture (index into `GESTURES`) and the seconds since it was asked for.
    pub(crate) gesture: u8,
    pub(crate) gesture_t: f32,
    /// How they hold themselves, an index into `POSES`.
    pub(crate) pose: u8,
    /// Eyes shut (asleep, or a harness close-up of the lids).
    pub(crate) shut: bool,
}

/// What a gesture asks of the body.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// Hand targets (left, right) in the figure's own space, feet at the origin and +z ahead,
    /// and how strongly each is wanted, 0..1.
    pub(crate) hands: Option<([V3; 2], [f32; 2])>,
    /// The hand targets are where they would be on the figure stood at rest, carried with the
    /// chest wherever it leans, hunches or turns (so a hand meant for the mouth finds it).
    pub(crate) chest: bool,
    /// Hand poses (left, right).
    pub(crate) hand: [u8; 2],
    /// How far each hand is turned about the forearm (palm up positive), radians.
    pub(crate) wrist: [f32; 2],
    /// How far each hand is bent at the wrist towards the palm (back of the hand negative).
    pub(crate) flex: [f32; 2],
    /// Added to the head: yaw (left positive), pitch (up positive), roll.
    pub(crate) head: (f32, f32, f32),
    /// Shoulders raised, metres.
    pub(crate) shrug: f32,
    /// Chest leant forward, radians.
    pub(crate) lean: f32,
    /// How far the head's idle drift is held still, 0..1 (for something done at the mouth).
    pub(crate) steady: f32,
    /// Which way each elbow goes (left, right), in the figure's space (the chest's with `chest`),
    /// instead of the usual down, out and a little back.
    pub(crate) elbows: Option<[V3; 2]>,
    /// What a figure that has them shows of a tab (`tab`): Ladjo's (`render/people.rs`).
    pub(crate) tab: Option<Tab>,
    /// (the actions) The legs as a pose of their own: (thigh forward of straight down, knee
    /// bend) of each (left, right), and how far they are taken up, 0..1. The figure is set down
    /// on whichever of its feet and knees is lowest, as ever.
    pub(crate) legs: Option<([(f32, f32); 2], f32)>,
    /// (the actions) The whole figure raised, metres (up a step), and moved on ahead of where he
    /// stands, metres.
    pub(crate) rise: f32,
    pub(crate) fwd: f32,
    /// The hand targets' heights are above the ground under him, not above his own feet (which
    /// are not on it when he kneels: they are taken up with the legs).
    pub(crate) ground: bool,
    /// How far what he has reached for is in his right hand (or, for the bale, both), 0..1: the
    /// rope's end of `examine`, the bale of `lift` and `setdown`.
    pub(crate) hold: f32,
}

impl Default for Body {
    fn default() -> Self {
        Body { hands: None, chest: false, hand: [H_RELAXED; 2], wrist: [0.0; 2], flex: [0.0; 2], head: (0.0, 0.0, 0.0), shrug: 0.0, lean: 0.0, steady: 0.0, elbows: None, tab: None, legs: None, rise: 0.0, fwd: 0.0, ground: false, hold: 0.0 }
    }
}

impl Body {
    /// The gesture taken up only so far (`k` 0..1): the hands' pull, the head, the shoulders and
    /// the lean scaled down (the hand poses, the wrists and the tab are as they are).
    pub(crate) fn scaled(mut self, k: f32) -> Body {
        if let Some((_, w)) = self.hands.as_mut() {
            w[0] *= k;
            w[1] *= k;
        }
        self.head = (self.head.0 * k, self.head.1 * k, self.head.2 * k);
        self.shrug *= k;
        self.lean *= k;
        self.steady *= k;
        if let Some((_, w)) = self.legs.as_mut() {
            *w *= k;
        }
        self.rise *= k;
        self.fwd *= k;
        self
    }
}

/// The things of a tab being lit and smoked (gesture `tab`), as they are at a moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Tab {
    /// Where the cigarette is: 0 nowhere (still in the packet), 1 in his right hand, 2 in his lips.
    pub(crate) cig: u8,
    /// The lighter in his left hand.
    pub(crate) lighter: bool,
    /// The lighter's flame, 0..~1.3 (a flare as it catches).
    pub(crate) flame: f32,
    /// How bright the lit end glows, 0 (not lit) .. 1 (drawn on).
    pub(crate) ember: f32,
    /// (`kindle`) A match in his right hand's fingers; `flame` is then its flame.
    pub(crate) stick: bool,
}

/// The gesture `tab`: lighting a cigarette and smoking it.
pub const TAB: u8 = 14;
/// How long lighting it takes; after that he holds it, lit, in his right hand, his arm his own
/// again (walking, it swings with him), for as long as the gesture is his.
pub const TAB_LEN: f32 = 5.0;

/// Whether a gesture is done as well walking as stood (the rest wait until he is still): a nod,
/// a shake of the head, a shrug, lighting a tab, tipping the cap.
pub fn walks(gesture: u8) -> bool {
    matches!(gesture, 9 | 10 | 11 | TAB | 15)
}

/// 0 -> 1 -> 0 over `len` seconds, eased at both ends over `edge`.
fn pulse(t: f32, len: f32, edge: f32) -> f32 {
    smooth(t, 0.0, edge) * (1.0 - smooth(t, len - edge, len))
}

/// A value `t` seconds in along `keys` (time, value): eased from each key to the next, held
/// before the first and after the last.
fn track<T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T> + std::ops::Mul<f32, Output = T>>(t: f32, keys: &[(f32, T)]) -> T {
    let mut v = keys[0].1;
    for w in keys.windows(2) {
        if t >= w[0].0 {
            v = w[0].1 + (w[1].1 - w[0].1) * smooth(t, w[0].0, w[1].0);
        }
    }
    v
}

/// A point `t` seconds in along a path through `keys` (time, point): a smooth curve through
/// each in turn (Catmull-Rom), at rest at the first and the last and wherever it waits (two keys
/// at the same place).
fn path(t: f32, keys: &[(f32, V3)]) -> V3 {
    let n = keys.len();
    if t <= keys[0].0 {
        return keys[0].1;
    }
    if t >= keys[n - 1].0 {
        return keys[n - 1].1;
    }
    let i = keys.windows(2).position(|w| t < w[1].0).unwrap_or(n - 2);
    let (t0, t1) = (keys[i].0, keys[i + 1].0);
    let (p0, p1) = (keys[i].1, keys[i + 1].1);
    let tangent = |j: usize| -> V3 {
        if j == 0 || j == n - 1 || keys[j - 1].1 == keys[j].1 || keys[j + 1].1 == keys[j].1 {
            return V3::zeros();
        }
        (keys[j + 1].1 - keys[j - 1].1) / (keys[j + 1].0 - keys[j - 1].0)
    };
    let h = t1 - t0;
    let (m0, m1) = (tangent(i) * h, tangent(i + 1) * h);
    let u = (t - t0) / h;
    let (u2, u3) = (u * u, u * u * u);
    p0 * (2.0 * u3 - 3.0 * u2 + 1.0) + m0 * (u3 - 2.0 * u2 + u) + p1 * (-2.0 * u3 + 3.0 * u2) + m1 * (u3 - u2)
}

/// Lighting a tab, `t` seconds in (`TAB_LEN`; how the hands, the wrists and the props were
/// placed: the shipped player's rest pose, his lips at (0, 1.588, 0.108), the right hand's pivot
/// the middle of the palm with the fingers 0.1 m on along the forearm). The right hand goes to
/// his trouser pocket and comes up with the tab between two fingers and puts it in his lips (at
/// 1.2 s); the left has gone for the lighter meanwhile and holds it under the tab's end while the
/// right cups round the flame and his head dips to it; the flame flares and the end catches as he
/// draws (1.4 to 2.2 s); the lighter goes back in the pocket, both hands down; a drag, hands
/// down; then the right hand takes the tab from his lips (4.05 s) and goes down by his side with
/// it as he lets the smoke go, chin up. (The targets at his face were set by measuring the tab
/// and the flame on the shipped player: `render::tests::ladjo_lights_a_tab_on_the_move...`.)
fn tab(t: f32) -> Body {
    let p = v3;
    let (pocket_r, lips_r, cup_r, down_r) = (p(-0.19, 0.88, 0.08), p(-0.0435, 1.57, 0.134), p(-0.04, 1.568, 0.186), p(-0.21, 0.77, 0.035));
    let (pocket_l, light_l) = (p(0.19, 0.88, 0.08), p(0.012, 1.505, 0.192));
    // (the hands go up and down in front of him, by `up_r` and `up_l`, not through his chest)
    let (up_r, down_by, up_l) = (p(-0.17, 1.22, 0.24), p(-0.18, 1.12, 0.22), p(0.15, 1.2, 0.24));
    let r = path(t, &[(0.0, pocket_r), (0.55, pocket_r), (0.82, up_r), (1.05, lips_r), (1.25, lips_r), (1.6, cup_r), (2.45, cup_r), (2.8, down_by), (3.15, down_r), (3.45, down_r), (3.7, up_r), (3.95, lips_r), (4.15, lips_r), (4.5, down_by), (4.85, down_r)]);
    let wr = track(t, &[(0.0, 0.0), (0.5, 1.0), (4.2, 1.0), (TAB_LEN, 0.0)]);
    let l = path(t, &[(0.3, pocket_l), (0.85, pocket_l), (1.1, up_l), (1.35, light_l), (2.4, light_l), (2.62, up_l), (2.85, pocket_l)]);
    let wl = track(t, &[(0.25, 0.0), (0.6, 1.0), (2.95, 1.0), (3.45, 0.0)]);
    // the wrists: (left, right) turned about the forearm, and bent back
    let twist_r = track(t, &[(0.55, 0.0), (1.05, -0.9), (1.25, -0.9), (1.6, -1.6), (2.45, -1.6), (3.15, 0.0), (3.45, 0.0), (3.95, -0.9), (4.15, -0.9), (4.85, 0.0)]);
    let flex_r = track(t, &[(0.55, 0.0), (1.05, -0.8), (2.45, -0.8), (3.15, 0.0), (3.45, 0.0), (3.95, -0.8), (4.15, -0.8), (4.85, 0.0)]);
    let twist_l = track(t, &[(0.85, 0.0), (1.35, -0.1), (2.4, -0.1), (2.85, 0.0)]);
    let flex_l = track(t, &[(0.85, 0.0), (1.35, 0.1), (2.4, 0.1), (2.85, 0.0)]);
    let hand_r = match t {
        t if t < 0.45 => H_POCKETS,
        t if t < 1.25 => H_TAB,
        t if t < 1.45 => H_RELAXED,
        t if t < 2.6 => H_CUP,
        t if t < 3.7 => H_RELAXED,
        _ => H_TAB,
    };
    let hand_l = if (0.85..2.9).contains(&t) { H_REINS } else if t > 0.3 && t < 3.1 { H_POCKETS } else { H_RELAXED };
    // the head dips to the flame, lifts a little drawing on it, and lifts as he breathes out
    let pitch = track(t, &[(1.05, 0.0), (1.45, -0.13), (2.35, -0.13), (2.8, 0.0), (3.0, 0.0), (3.5, 0.03), (3.9, 0.0), (4.2, 0.0), (4.6, 0.08), (TAB_LEN, 0.0)]);
    let flame = if (1.4..2.2).contains(&t) { pulse(t - 1.4, 0.8, 0.06) * (1.0 + 0.35 * (1.0 - smooth(t, 1.4, 1.65))) } else { 0.0 };
    let ember = if t < 1.75 { 0.0 } else { 0.45 + 0.55 * (pulse(t - 1.75, 0.5, 0.15) + pulse(t - 3.0, 0.7, 0.25)).min(1.0) };
    let cig = if t < 0.5 { 0 } else if (1.2..4.05).contains(&t) { 2 } else { 1 };
    Body {
        hands: Some(([l, r], [wl, wr])),
        chest: true,
        hand: [hand_l, hand_r],
        wrist: [twist_l, twist_r],
        flex: [flex_l, flex_r],
        head: (0.0, pitch, 0.0),
        shrug: 0.012 * pulse(t - 2.95, 0.9, 0.3),
        lean: 0.0,
        steady: pulse(t, TAB_LEN, 0.3),
        elbows: None,
        tab: Some(Tab { cig, lighter: (0.8..2.9).contains(&t), flame, ember, stick: false }),
        ..Body::default()
    }
}

/// Down on one knee: the left foot planted ahead, the thigh level; the right knee on the ground
/// under the hip, the shin back along it. (thigh, knee) of each leg, left then right.
const KNEEL: [(f32, f32); 2] = [(1.55, 1.62), (0.28, 1.92)];
/// Squatting down to something at his feet, the left foot a little ahead of the right.
const SQUAT: [(f32, f32); 2] = [(1.32, 1.98), (1.05, 2.12)];

/// The legs along `keys` (time, [left thigh, left knee, right thigh, right knee]).
fn legs_track(t: f32, keys: &[(f32, nalgebra::Vector4<f32>)]) -> [(f32, f32); 2] {
    let v = track(t, keys);
    [(v[0], v[1]), (v[2], v[3])]
}

fn legs4(l: [(f32, f32); 2]) -> nalgebra::Vector4<f32> {
    nalgebra::Vector4::new(l[0].0, l[0].1, l[1].0, l[1].1)
}

/// `examine`, `t` seconds in (`EXAMINE_LEN`): something on the ground 0.62 m ahead (the cut
/// end of a tether's rope). He goes down on one knee by it (0 to 0.85 s), his left hand to his
/// knee; bows to it and takes it in his right hand (1.3 s); brings it up before his chest and
/// turns it over, the left hand's thumb to the end, his head down to it (to 3 s); looks off
/// across the ground a moment, the hands lowering; lets it drop (3.9 s), and is up again.
fn examine(t: f32) -> Body {
    let p = v3;
    let down = smooth(t, 0.0, 0.85) * (1.0 - smooth(t, 4.0, 4.75));
    let r = path(t, &[(0.55, p(-0.17, 0.42, 0.42)), (1.05, p(-0.12, 0.08, 0.62)), (1.35, p(-0.12, 0.08, 0.62)), (1.9, p(-0.10, 0.68, 0.38)), (2.1, p(-0.07, 0.75, 0.34)), (3.15, p(-0.07, 0.74, 0.34)), (3.55, p(-0.13, 0.58, 0.38)), (3.95, p(-0.15, 0.26, 0.52)), (4.4, p(-0.2, 0.62, 0.22))]);
    let l = path(t, &[(0.45, p(0.15, 0.52, 0.40)), (1.95, p(0.15, 0.52, 0.40)), (2.3, p(0.0, 0.74, 0.33)), (3.0, p(0.0, 0.74, 0.33)), (3.35, p(0.15, 0.52, 0.40))]);
    let wr = track(t, &[(0.4, 0.0), (0.75, 1.0), (4.0, 1.0), (4.6, 0.0)]);
    let wl = track(t, &[(0.35, 0.0), (0.7, 1.0), (4.0, 1.0), (4.5, 0.0)]);
    let hold = smooth(t, 1.2, 1.36) * (1.0 - smooth(t, 3.86, 3.98));
    Body {
        hands: Some(([l, r], [wl, wr])),
        ground: true,
        hand: [if (2.2..3.1).contains(&t) { H_MUG } else { H_OPEN }, if hold > 0.5 { H_MUG } else { H_OPEN }],
        wrist: [track(t, &[(2.1, 0.0), (2.35, -0.6), (3.0, -0.6), (3.3, 0.0)]), track(t, &[(1.0, -0.4), (1.4, -0.4), (1.9, 0.0), (2.3, 1.3), (2.65, 1.3), (2.95, -0.35), (3.3, 0.0)])],
        flex: [0.0, track(t, &[(2.3, 0.0), (2.6, 0.45), (2.95, 0.0)])],
        head: (track(t, &[(2.95, 0.0), (3.35, 0.62), (3.85, 0.55), (4.3, 0.08), (EXAMINE_LEN, 0.0)]), track(t, &[(0.0, 0.0), (0.55, -0.25), (1.0, -0.38), (1.9, -0.32), (2.9, -0.34), (3.25, 0.06), (3.85, 0.04), (4.3, -0.1), (EXAMINE_LEN, 0.0)]), 0.0),
        lean: track(t, &[(0.0, 0.0), (0.7, 0.35), (1.05, 0.98), (1.35, 0.98), (1.95, 0.28), (3.3, 0.22), (3.6, 0.15), (3.95, 0.42), (4.35, 0.18), (EXAMINE_LEN, 0.0)]),
        steady: 0.6 * pulse(t - 0.5, 4.0, 0.4),
        legs: Some((KNEEL, down)),
        hold,
        ..Body::default()
    }
}

/// `peer`, `t` seconds in (`PEER_LEN`): stood at the foot of a wagon's steps facing up them, the
/// door 1.4 m ahead of him and its floor a metre up. A foot up onto the second tread, up onto
/// it, the other foot to the tread above (to 1.2 s); a hand on the door frame and the other on
/// it lower down, a lean in, a look round inside (to 2.75 s); and down the way he came.
fn peer(t: f32) -> Body {
    let p = v3;
    let stand = legs4([(0.0, 0.05), (0.0, 0.05)]);
    let lift_l = legs4([(1.35, 1.5), (-0.05, 0.08)]);
    let up_l = legs4([(0.12, 0.25), (-0.25, 0.35)]);
    let on = legs4([(0.06, 0.1), (0.92, 1.22)]);
    let keys = [(0.1, stand), (0.5, lift_l), (0.85, up_l), (1.2, on), (2.8, on), (3.05, up_l), (3.35, lift_l), (PEER_LEN, stand)];
    let legs = legs_track(t, &keys);
    let rise = track(t, &[(0.45, 0.0), (1.0, 0.40), (2.85, 0.40), (3.4, 0.0)]);
    let fwd = track(t, &[(0.15, 0.0), (0.5, 0.12), (1.0, 0.48), (2.85, 0.48), (3.35, 0.12), (PEER_LEN, 0.0)]);
    let w = track(t, &[(0.75, 0.0), (1.3, 1.0), (2.7, 1.0), (3.15, 0.0)]);
    let look = track(t, &[(1.25, 0.0), (1.6, -0.28), (2.1, 0.3), (2.5, 0.3), (2.8, 0.0)]);
    Body {
        hands: Some(([p(0.30, 1.12, 0.58), p(-0.28, 1.32, 0.60)], [0.85 * w, w])),
        hand: [H_OPEN, H_OPEN],
        wrist: [-1.0 * w, -1.1 * w],
        head: (look, track(t, &[(1.1, 0.0), (1.5, 0.08), (2.7, 0.06), (3.0, 0.0)]), 0.0),
        lean: track(t, &[(0.3, 0.0), (0.6, 0.12), (1.0, 0.18), (1.45, 0.45), (2.6, 0.45), (2.95, 0.15), (3.4, 0.1), (PEER_LEN, 0.0)]),
        legs: Some((legs, 1.0)),
        rise,
        fwd,
        ..Body::default()
    }
}

/// `kindle`, `t` seconds in (`KINDLE_LEN`): the middle of a hearth 0.98 m ahead (his front foot
/// clear of its stones, his hands on the kindling at their near side). Down on one
/// knee (to 0.9 s); a stick laid with the right hand, another with the left (to 2.2 s); the
/// matchbox from his pocket in his left hand, a match in his right, struck across it (2.85 s, the
/// flare at his fingers), both hands cupped round it and down to the kindling, which catches
/// (`KINDLE_CATCH`); the match let go in, hands back; a lower bow and a blow to coax it (4.6 to
/// 5.4 s); back on his heel to watch it take, and up.
fn kindle(t: f32) -> Body {
    let p = v3;
    let down = smooth(t, 0.0, 0.9) * (1.0 - smooth(t, 6.5, 7.3));
    let r = path(
        t,
        &[
            (0.6, p(-0.15, 0.42, 0.42)), (1.0, p(-0.08, 0.14, 0.76)), (1.3, p(-0.02, 0.14, 0.86)),
            (1.6, p(-0.12, 0.2, 0.7)), (2.2, p(-0.12, 0.2, 0.7)), (2.5, p(-0.06, 0.6, 0.36)),
            (2.75, p(-0.06, 0.6, 0.36)), (2.85, p(0.03, 0.64, 0.4)), (3.0, p(0.0, 0.64, 0.42)),
            (3.5, p(-0.02, 0.2, 0.76)), (4.1, p(-0.02, 0.18, 0.78)), (4.5, p(-0.15, 0.5, 0.42)),
            (6.2, p(-0.15, 0.5, 0.42))
        ]
    );
    let l = path(t, &[(0.55, p(0.15, 0.52, 0.4)), (1.5, p(0.15, 0.52, 0.4)), (1.8, p(0.07, 0.14, 0.82)), (2.05, p(0.07, 0.14, 0.82)), (2.45, p(0.05, 0.58, 0.36)), (2.95, p(0.05, 0.58, 0.36)), (3.5, p(0.05, 0.22, 0.75)), (4.1, p(0.05, 0.2, 0.76)), (4.5, p(0.15, 0.52, 0.4))]);
    let wr = track(t, &[(0.45, 0.0), (0.85, 1.0), (6.3, 1.0), (7.0, 0.0)]);
    let wl = track(t, &[(0.4, 0.0), (0.8, 1.0), (6.3, 1.0), (7.0, 0.0)]);
    let cup = (3.0..4.15).contains(&t);
    let flame = if (2.84..3.85).contains(&t) { pulse(t - 2.84, 1.01, 0.05) * (0.7 + 0.6 * (1.0 - smooth(t, 2.84, 3.1))) } else { 0.0 };
    Body {
        hands: Some(([l, r], [wl, wr])),
        ground: true,
        hand: [if cup { H_CUP } else if (2.4..3.0).contains(&t) { H_MUG } else { H_OPEN }, if cup { H_CUP } else if (2.4..3.0).contains(&t) { H_TAB } else { H_OPEN }],
        wrist: [track(t, &[(2.4, 0.0), (2.6, 0.5), (2.95, 0.5), (3.3, -0.9), (4.1, -0.9), (4.4, 0.0)]), track(t, &[(2.4, 0.0), (2.6, -0.5), (2.95, -0.5), (3.3, 0.9), (4.1, 0.9), (4.4, 0.0)])],
        head: (0.0, track(t, &[(0.0, 0.0), (0.6, -0.3), (1.0, -0.42), (2.35, -0.38), (2.6, -0.12), (3.0, -0.18), (3.45, -0.42), (4.4, -0.42), (4.65, -0.55), (5.45, -0.5), (5.9, -0.2), (6.4, -0.2), (KINDLE_LEN, 0.0)]), 0.0),
        lean: track(t, &[(0.0, 0.0), (0.8, 0.5), (1.1, 0.98), (2.25, 0.95), (2.6, 0.42), (3.1, 0.45), (3.5, 0.92), (4.4, 0.9), (4.65, 1.05), (5.45, 1.02), (5.85, 0.45), (6.4, 0.38), (KINDLE_LEN, 0.0)]),
        steady: 0.5 * pulse(t - 2.4, 3.2, 0.3),
        legs: Some((KINDLE_KNEEL_LEGS, down)),
        tab: Some(Tab { stick: (2.5..3.75).contains(&t), flame, ..Tab::default() }),
        ..Body::default()
    }
}
const KINDLE_KNEEL_LEGS: [(f32, f32); 2] = KNEEL;

/// `lift`, `t` seconds in (`LIFT_LEN`): a bale of hay at his feet, its middle 0.52 m ahead and
/// its length across him. Down to it (to 0.75 s), a hand to each string, and up with it (from
/// `LIFT_GRAB`), to where he carries it (`CARRY_HANDS`), leaning back against its weight.
fn lift(t: f32) -> Body {
    let p = v3;
    let down = smooth(t, 0.0, 0.75) * (1.0 - smooth(t, 1.15, 1.95));
    let at = |x: f32| path(t, &[(0.35, p(x * 1.1, 0.62, 0.36)), (0.8, p(x, ON_STRINGS, 0.52)), (1.0, p(x, ON_STRINGS, 0.52)), (1.5, p(x, 0.66, 0.42)), (1.95, p(x, 0.95, 0.31))]);
    let w = track(t, &[(0.25, 0.0), (0.65, 1.0), (LIFT_LEN, 1.0), (LIFT_LEN + 0.05, 0.0)]);
    Body {
        hands: Some(([at(STRING), at(-STRING)], [w, w])),
        ground: true,
        hand: [if t > 0.85 { H_REINS } else { H_OPEN }; 2],
        wrist: [-0.6 * w, -0.6 * w],
        head: (0.0, track(t, &[(0.0, 0.0), (0.6, -0.3), (1.0, -0.3), (1.6, -0.05), (LIFT_LEN, 0.0)]), 0.0),
        lean: track(t, &[(0.0, 0.0), (0.7, 0.66), (1.0, 0.66), (1.6, 0.08), (LIFT_LEN, -0.07), (LIFT_LEN + 0.05, 0.0)]),
        legs: Some((SQUAT, down)),
        hold: smooth(t, 0.88, 0.98),
        ..Body::default()
    }
}

/// `setdown`, `t` seconds in (`SETDOWN_LEN`): the bale he carries down at his feet (let go at
/// `SETDOWN_LET`), its middle 0.52 m ahead, and up again empty-handed.
fn setdown(t: f32) -> Body {
    let p = v3;
    let down = smooth(t, 0.1, 0.9) * (1.0 - smooth(t, 1.2, 1.95));
    let at = |x: f32| path(t, &[(0.0, p(x, 0.95, 0.31)), (0.45, p(x, 0.66, 0.42)), (0.95, p(x, ON_STRINGS, 0.52)), (1.1, p(x, ON_STRINGS, 0.52)), (1.5, p(x * 1.1, 0.62, 0.3))]);
    let w = track(t, &[(0.0, 1.0), (1.15, 1.0), (1.7, 0.0)]);
    Body {
        hands: Some(([at(STRING), at(-STRING)], [w, w])),
        ground: true,
        hand: [if t < SETDOWN_LET { H_REINS } else { H_OPEN }; 2],
        wrist: [-0.6 * w, -0.6 * w],
        head: (0.0, track(t, &[(0.0, 0.0), (0.6, -0.3), (1.1, -0.3), (1.7, 0.0)]), 0.0),
        lean: track(t, &[(0.0, -0.07), (0.6, 0.6), (1.1, 0.62), (1.7, 0.1), (SETDOWN_LEN, 0.0)]),
        legs: Some((SQUAT, down)),
        hold: 1.0 - smooth(t, SETDOWN_LET - 0.06, SETDOWN_LET + 0.02),
        ..Body::default()
    }
}

/// The body for a gesture `t` seconds after it was asked for (`clock` runs on for the small
/// movement inside a held one). `sat`: the hands rest a little further out over the thighs.
pub fn body(gesture: u8, t: f32, clock: f32, sat: bool) -> Body {
    let dz = if sat { 0.1 } else { 0.0 };
    let p = |x: f32, y: f32, z: f32| v3(x, y, z + dz);
    let sway = 0.03 * (clock * 1.7).sin();
    // a held gesture is taken up over the first third of a second
    let on = smooth(t, 0.0, 0.35);
    let side = [p(0.2, 0.86, 0.05), p(-0.2, 0.86, 0.05)];
    let mut b = Body::default();
    match gesture {
        // hands in his pockets
        1 => {
            b.hands = Some(([p(0.2, 0.84, 0.07), p(-0.2, 0.84, 0.07)], [0.85 * on, 0.85 * on]));
            b.hand = [H_POCKETS; 2];
        }
        // arms folded: the elbows forward, the right forearm over the left, the left hand tucked
        // in behind the right elbow, the right hand on the left forearm by its elbow, the palms
        // to him and the fingers curled round (placed by clearance on the shipped player: each
        // forearm 3.8 cm off his chest, 7.5 cm between them, each hand 6 cm from the other arm;
        // render::tests::every_gesture_keeps_the_hands_out_of_the_body). (They used to cross at
        // the same depth, through each other and his chest, the hands open and palms up.)
        2 => {
            b.hands = Some(([p(-0.18, 1.18, 0.14), p(0.12, 1.10, 0.26)], [on, on]));
            b.elbows = Some([v3(0.3, -1.0, 1.0), v3(-0.3, -1.0, 1.0)]);
            b.hand = [H_POCKETS; 2];
            b.wrist = [-1.3, -1.3];
        }
        // pointing ahead
        3 => {
            b.hands = Some(([side[0], p(-0.14, 1.42, 0.62)], [0.0, on]));
            b.hand = [H_RELAXED, H_POINT];
            b.wrist = [0.0, -1.2];
        }
        // a mug of tea held at the chest
        4 => {
            b.hands = Some(([p(0.05, 1.08, 0.26), p(-0.05, 1.1, 0.28)], [0.6 * on, on]));
            b.hand = [H_MUG, H_MUG];
        }
        // a hand out to something in front at waist height (a trap's rail, a gate)
        5 => {
            b.hands = Some(([side[0], p(-0.2, 1.02, 0.52)], [0.0, on]));
            b.hand = [H_RELAXED, H_OPEN];
            b.wrist = [0.0, -1.3];
        }
        // a wave
        6 => {
            b.hands = Some(([side[0], p(-0.32 + 0.05 * (clock * 6.0).sin(), 1.78, 0.12)], [0.0, on]));
            b.hand = [H_RELAXED, H_OPEN];
            b.wrist = [0.0, -1.2];
        }
        // explaining: forearms out, palms up, moving with the words
        7 => {
            b.hands = Some(([p(0.2, 1.04 + sway, 0.36), p(-0.2, 1.06 - sway, 0.36)], [0.85 * on, 0.85 * on]));
            b.hand = [H_OPEN; 2];
            b.wrist = [1.0, 1.0];
        }
        // a search: both hands out at chest height (a notebook, a pat down)
        8 => {
            b.hands = Some(([p(0.1, 1.2, 0.34), p(-0.1, 1.24 + sway, 0.36)], [on, on]));
            b.hand = [H_OPEN, H_MUG];
            b.wrist = [0.8, 0.0];
        }
        // a nod: twice, the second smaller
        9 => {
            let k = pulse(t, 1.3, 0.25);
            b.head.1 = -0.20 * k * (t * 2.0 * PI * 1.55).sin().max(-0.25);
        }
        // a shake of the head
        10 => {
            let k = pulse(t, 1.5, 0.3);
            b.head.0 = 0.30 * k * (t * 2.0 * PI * 1.35).sin();
        }
        // a shrug: shoulders up, palms turned out, head to one side
        11 => {
            let k = pulse(t, 1.6, 0.4);
            b.shrug = 0.035 * k;
            b.hands = Some(([p(0.30, 0.96, 0.20), p(-0.30, 0.96, 0.20)], [0.8 * k, 0.8 * k]));
            b.hand = [H_OPEN; 2];
            b.wrist = [1.1 * k, 1.1 * k];
            b.head.2 = 0.10 * k;
        }
        // a hand on a horse's neck in front of him, stroking down it
        12 => {
            let stroke = 0.5 + 0.5 * (clock * 1.1).sin();
            b.hands = Some(([side[0], p(-0.10, 1.40 - 0.10 * stroke, 0.50 + 0.03 * stroke)], [0.0, on]));
            b.hand = [H_RELAXED, H_OPEN];
            b.wrist = [0.0, -1.3];
            b.head.1 = 0.05 * on;
        }
        // leaning on a gate: forearms along the top rail, weight forward
        13 => {
            b.hands = Some(([p(0.10, 1.10, 0.40), p(-0.13, 1.10, 0.38)], [on, on]));
            b.wrist = [-1.2, -1.2];
            b.lean = 0.24 * on;
            b.head.1 = 0.12 * on;
        }
        // lighting a tab (`tab`)
        TAB => b = tab(t),
        // the actions (a stage's `act`)
        EXAMINE => b = examine(t),
        PEER => b = peer(t),
        KINDLE => b = kindle(t),
        LIFT => b = lift(t),
        SETDOWN => b = setdown(t),
        BED => b = varder::bed(t),
        RISE => b = varder::rise(t),
        // tipping the cap: fingers to the peak, a small nod
        15 => {
            let k = pulse(t, 1.5, 0.35);
            // (the target is the palm: the fingers reach on to the peak)
            b.hands = Some(([side[0], p(-0.08, 1.64, 0.19)], [0.0, k]));
            b.hand = [H_RELAXED, H_MUG];
            b.wrist = [0.0, -0.9 * k];
            b.head.1 = -0.12 * pulse(t - 0.45, 0.8, 0.3);
        }
        // reins in both hands in front of him
        16 => {
            let give = 0.012 * (clock * 2.1).sin();
            b.hands = Some(([p(0.085, HIP_Y + 0.30 + give, 0.33), p(-0.085, HIP_Y + 0.31 - give, 0.34)], [on, on]));
            b.hand = [H_REINS; 2];
        }
        // playing the guitar held across him (the hands where the guitar's neck and sound hole
        // are, `meshgen::folk_props`): the left hand under the neck, the right strumming down and
        // up over the hole on the beat, the head going with it; and a nod to somebody
        18 => {
            let beat = clock * STRUM_BPM / 60.0 * 2.0 * PI;
            // down on the beat, up on the half (a little lighter)
            let strum = 0.045 * beat.cos() + 0.012 * (2.0 * beat).cos();
            b.hands = Some(([p(0.40, 1.20 + 0.004 * (beat * 0.25).sin(), 0.22), p(-0.03, 1.10 + strum, 0.26)], [1.0, 1.0]));
            b.hand = [H_REINS, H_MUG];
            b.wrist = [-0.9, 0.3];
            let nod = pulse(t, 1.3, 0.25) * (t * 2.0 * PI * 1.55).sin().max(-0.25);
            b.head = (0.06, -0.045 * (0.5 + 0.5 * beat.cos()) - 0.08 - 0.20 * nod, 0.03 * (beat * 0.5).sin());
            b.lean = 0.05;
        }
        // a pint held at the chest, and now and then a drink from it, the head going back
        PINT => {
            let k = sip(clock);
            let rest = p(-0.17, 1.06 + 0.01 * (clock * 0.7).sin(), 0.24);
            let mouth = p(-0.07, 1.5, 0.17);
            b.hands = Some(([side[0], rest + (mouth - rest) * k], [0.0, 1.0]));
            b.hand = [H_RELAXED, H_MUG];
            b.head.1 = 0.16 * k;
        }
        // a goal: both arms up, the pint held high, bouncing on his toes
        CHEER => {
            let k = smooth(t, 0.0, 0.25);
            let up = 0.05 * (clock * 9.0).sin().abs();
            b.hands = Some(([p(0.3, 1.86 + up, 0.12), p(-0.3, 1.9 + up, 0.12)], [k, 1.0]));
            b.hand = [H_FIST, H_MUG];
            b.head.1 = 0.22 * k;
        }
        // a goal for the other lot: a hand to the head, the pint down at his side
        GROAN => {
            let k = smooth(t, 0.0, 0.3);
            b.hands = Some(([p(0.1, 1.74, 0.06), p(-0.21, 0.92, 0.1)], [k, 1.0]));
            b.hand = [H_OPEN, H_MUG];
            b.head.1 = -0.25 * k;
            b.shrug = 0.02 * k;
        }
        // a telephone receiver to the right ear, the head leaning a little into it
        17 => {
            b.hands = Some(([side[0], p(-0.1, 1.56, 0.13)], [0.0, on]));
            b.hand = [H_RELAXED, H_MUG];
            b.wrist = [0.0, 0.4];
            b.head.2 = -0.08 * on;
        }
        _ => {}
    }
    // the gestures of the arms against his body, his face or the air before him go with his
    // chest as it hunches and leans (skeleton v2 carries the chest and head several centimetres
    // forward of where they stand at rest: a hand placed in the figure's own space at his face
    // ends up in it); those at things in the world (a pocket, a rail, a horse, a gate, reins, a
    // guitar) stay where the things are
    if matches!(gesture, 2 | 3 | 4 | 6 | 7 | 8 | 11 | 15 | PHONE) {
        b.chest = true;
    }
    b
}

/// How long a gesture that plays once lasts, seconds (`None`: it is held).
pub fn once(gesture: u8) -> Option<f32> {
    match gesture {
        9 => Some(1.3),
        10 => Some(1.5),
        11 => Some(1.6),
        TAB => Some(TAB_LEN),
        15 => Some(1.5),
        EXAMINE => Some(EXAMINE_LEN),
        PEER => Some(PEER_LEN),
        KINDLE => Some(KINDLE_LEN),
        LIFT => Some(LIFT_LEN),
        SETDOWN => Some(SETDOWN_LEN),
        BED => Some(varder::BED_LEN),
        RISE => Some(varder::RISE_LEN),
        _ => None,
    }
}

/// Thigh angle forward of straight down and knee bend for someone sat with their hips `hip`
/// above the ground their feet are on, the feet `fwd` in front of the hips.
pub fn sit_legs(hip: f32, fwd: f32) -> (f32, f32) {
    let d = (hip * hip + fwd * fwd).sqrt().clamp(0.2, KNEE + FOOT - 0.01);
    let knee = ((KNEE * KNEE + FOOT * FOOT - d * d) / (2.0 * KNEE * FOOT)).clamp(-1.0, 1.0).acos();
    let a = ((KNEE * KNEE + d * d - FOOT * FOOT) / (2.0 * KNEE * d)).clamp(-1.0, 1.0).acos();
    (fwd.atan2(hip) + a, PI - knee)
}

/// How a pose sits: hips above the ground, (thigh, knee) angles, forward lean and where the
/// hands rest, if it is a sitting pose.
pub fn seat(pose: u8) -> Option<(f32, (f32, f32), f32, [V3; 2])> {
    let knees = |hip: f32, th: f32, lean: f32| {
        // the hands rest on the thighs just short of the knees
        let (y, z) = (hip - KNEE * 0.72 * th.cos() + 0.07, KNEE * 0.72 * th.sin());
        // (hand targets are in the figure's space, whose origin is HIP_Y below the hips)
        [v3(0.13, HIP_Y - hip + y + 0.02 * lean, z), v3(-0.13, HIP_Y - hip + y + 0.02 * lean, z)]
    };
    match pose {
        // a bench or a chair
        1 => Some((0.47, (1.36, 1.28), 0.0, knees(0.47, 1.36, 0.0))),
        // a low step: knees up, forearms on them
        3 => {
            let l = sit_legs(0.30, 0.50);
            Some((0.30, l, 0.30, knees(0.30, l.0, 1.0)))
        }
        // a bale of hay (0.42 m): a little higher than a chair, feet out
        4 => {
            let l = sit_legs(0.52, 0.44);
            Some((0.52, l, 0.08, knees(0.52, l.0, 0.3)))
        }
        // up on the box of a trap, feet on the footboard
        5 => Some((1.36, sit_legs(0.50, 0.40), 0.06, knees(0.50, sit_legs(0.50, 0.40).0, 0.2))),
        // on the ground itself: knees up, leaning on them, as a man sits up where he went down
        6 => {
            let l = sit_legs(0.13, 0.52);
            Some((0.13, l, 0.34, knees(0.13, l.0, 1.0)))
        }
        _ => None,
    }
}

/// The small movement of somebody standing still: a roll of the trunk as the weight shifts from
/// foot to foot now and then, and breath (shoulders, metres; chest, radians).
pub fn idle(t: f32) -> (f32, f32, f32) {
    // the weight goes over and stays a while: a slow wave pushed towards a square one
    let w = (t * 0.23).sin() + 0.35 * (t * 0.61 + 1.3).sin();
    let roll = 0.022 * (w * 2.2).clamp(-1.0, 1.0);
    let breath = (t * 1.55).sin();
    (roll, 0.0035 * (0.5 + 0.5 * breath), 0.007 * breath)
}

/// The finger bones of one hand of a skinned figure.
pub struct HandRig {
    /// The hand itself, when it is not one of the game's parts (the left).
    pub(crate) hand: Option<H>,
    idx: [H; 2],
    fng: [H; 2],
    thumb: H,
    /// index curl, the other fingers' curl, the thumb's, as they are now
    cur: [f32; 3],
    wrist: f32,
    flex: f32,
    pose: u8,
}

/// Finds a hand's bones among a skinned figure's (`side` 0 left, 1 right); `None` for a file
/// from before there were any.
pub fn hand_rig(bones: &[Bone], nodes: &[H], side: usize) -> Option<HandRig> {
    let t = ["l", "r"][side];
    let find = |n: &str| bones.iter().position(|b| b.name == format!("{n}_{t}")).map(|i| nodes[i]);
    Some(HandRig { hand: find("hand"), idx: [find("idx1")?, find("idx2")?], fng: [find("fng1")?, find("fng2")?], thumb: find("thumb")?, cur: [0.0; 3], wrist: 0.0, flex: 0.0, pose: 0 })
}

/// Curls (index, other fingers, thumb) of a hand pose, radians at the first joint.
fn curls(pose: u8) -> [f32; 3] {
    match pose {
        H_FIST => [1.35, 1.40, 0.75],
        H_POINT => [-0.14, 1.40, 0.75],
        H_OPEN => [-0.12, -0.10, -0.25],
        H_REINS => [1.05, 1.15, 0.45],
        H_MUG => [0.80, 0.90, 0.20],
        H_POCKETS => [0.45, 0.55, 0.25],
        H_TAB => [0.18, 0.42, 0.30],
        H_CUP => [0.30, 0.38, 0.10],
        _ => [0.10, 0.22, 0.05],
    }
}

/// Eases one hand towards a pose, a turn of the wrist and a bend of it (`flex`, towards the
/// palm). `base` is the rotation the hand's node already has from the pose of the arm (the wrist
/// squared to a gun); the wrist's turn and bend are added to it. `side` 0 left, 1 right.
#[allow(clippy::too_many_arguments)]
pub fn pose_hand(scene: &mut Scene, rig: &mut HandRig, side: usize, pose: u8, wrist: f32, flex: f32, hand: Option<H>, base: UnitQuaternion<f32>, dt: f32) {
    let want = curls(pose);
    let k = (dt * 9.0).min(1.0);
    let mut moved = rig.pose != pose;
    for i in 0..3 {
        let d = want[i] - rig.cur[i];
        if d.abs() > 1e-3 {
            rig.cur[i] += d * k;
            moved = true;
        }
    }
    let dw = wrist - rig.wrist;
    if dw.abs() > 1e-3 {
        rig.wrist += dw * k;
        moved = true;
    }
    let df = flex - rig.flex;
    if df.abs() > 1e-3 {
        rig.flex += df * k;
    } else {
        rig.flex = flex;
    }
    rig.pose = pose;
    // the fingers of his left hand curl towards -x (the palm faces his thigh), of his right
    // towards +x
    let s = if side == 0 { -1.0 } else { 1.0 };
    if moved {
        let [i, f, t] = rig.cur;
        scene.node(rig.idx[0]).set_rotation(rot_z(s * i));
        scene.node(rig.idx[1]).set_rotation(rot_z(s * i.max(0.0) * 1.1));
        scene.node(rig.fng[0]).set_rotation(rot_z(s * f));
        scene.node(rig.fng[1]).set_rotation(rot_z(s * f.max(0.0) * 1.1));
        scene.node(rig.thumb).set_rotation(rot_y(s * t) * rot_z(s * t * 0.6));
    }
    if let Some(h) = hand.or(rig.hand) {
        let q = if rig.flex == 0.0 { base * rot_y(-s * rig.wrist) } else { base * rot_y(-s * rig.wrist) * rot_z(s * rig.flex) };
        if scene.get(h).is_some_and(|n| n.rot != q) {
            scene.node(h).set_rotation(q);
        }
    }
}

// ------------------------------------------------------------------ the harness's `act` command

/// Somebody the harness is making act (`act ...`, harness/README.md): the face, gestures and
/// hands of any figure, for close-ups without a story scene.
#[derive(Clone, Debug, Default)]
pub(crate) struct Puppet {
    /// Whom: 0 the player, otherwise a `Human::id`.
    pub(crate) id: u32,
    pub(crate) perf: Perform,
    /// What they look at: `player`, `cam`, `ped` (the newest of the others), `left`, `right`,
    /// `up`, `down`, `ahead`; empty for whatever the game does.
    pub(crate) look: String,
    /// A line being spoken (text, seconds into it, seconds it takes), or a held mouth opening.
    pub(crate) say: Option<(String, f32, f32)>,
    pub(crate) open: Option<f32>,
    /// A mouth shape held (`viseme <name>`).
    pub(crate) viseme: Option<crate::face::Viseme>,
    /// A camera on them: its bearing from them (radians), metres off, and the height above
    /// their feet it looks at and from.
    pub(crate) cam: Option<(f32, f32, f32)>,
    /// What the camera looks at, from their feet in their own frame (x their left, z ahead).
    pub(crate) cam_at: (f32, f32, f32),
}

/// Everybody the harness has made act.
#[derive(Clone, Debug, Default)]
pub struct Puppets {
    pub(crate) list: Vec<Puppet>,
}

fn index<const N: usize>(names: &[&str; N], w: &str) -> Option<u8> {
    names.iter().position(|n| *n == w).map(|i| i as u8)
}

impl Puppets {
    /// `act <who> <what> ...`: `who` is `player`, `ped` (the townsperson nearest the player),
    /// `all` (every puppet so far) or `off` (let everybody go). `what`: `face <expression>`,
    /// `gesture <g>` (played again from its start), `hand <pose> [left|right]`, `pose <pose>`,
    /// `look <player|cam|ped|left|right|up|down|ahead|off>`, `say "<text>" [secs]`,
    /// `open <0..1>` (the mouth held open), `viseme <rest|mbp|ee|ah|oo|fv|l|off>` (a mouth shape
    /// held, `face::Viseme`), `shut` (stop talking), `eyes shut|open`, `cam <deg> <dist> [height]`
    /// (a camera on them, 0 in front, 90 their left; `cam off`).
    pub fn command(&mut self, sim: &mut crate::sim::Sim, line: &str) {
        let words: Vec<String> = {
            // words, and "a quoted string" as one
            let mut out = vec![];
            let mut cur = String::new();
            let mut quoted = false;
            for ch in line.chars() {
                match ch {
                    '"' => {
                        if quoted {
                            out.push(std::mem::take(&mut cur));
                        }
                        quoted = !quoted;
                    }
                    c if c.is_whitespace() && !quoted => {
                        if !cur.is_empty() {
                            out.push(std::mem::take(&mut cur));
                        }
                    }
                    c => cur.push(c),
                }
            }
            if !cur.is_empty() {
                out.push(cur);
            }
            out
        };
        let w = |i: usize| words.get(i).map_or("", |s| s.as_str());
        let ids: Vec<u32> = match w(1) {
            "off" => {
                for p in self.list.drain(..) {
                    if p.id == 0 {
                        sim.player.perf = Perform::default();
                    } else if let Some(h) = sim.humans.iter_mut().find(|h| h.id == p.id) {
                        sim.acting.set_perf(h.id, Perform::default());
                        h.actor = false;
                        h.pose = 0;
                    }
                }
                return;
            }
            "player" => vec![0],
            "all" => self.list.iter().map(|p| p.id).collect(),
            "ped" => {
                let (x, z) = (sim.player.x, sim.player.z);
                sim.humans.iter().filter(|h| !h.dead).min_by(|a, b| (a.x - x).hypot(a.z - z).total_cmp(&(b.x - x).hypot(b.z - z))).map(|h| h.id).into_iter().collect()
            }
            _ => vec![],
        };
        for id in ids {
            if !self.list.iter().any(|p| p.id == id) {
                self.list.push(Puppet { id, ..Default::default() });
            }
            let p = self.list.iter_mut().find(|p| p.id == id).unwrap();
            match w(2) {
                "face" => p.perf.face = index(&crate::face::EXPRESSIONS, w(3)).unwrap_or(0),
                "gesture" => {
                    p.perf.gesture = index(&GESTURES, w(3)).unwrap_or(0);
                    p.perf.gesture_t = 0.0;
                }
                "hand" => {
                    let pose = index(&HANDS, w(3)).unwrap_or(0);
                    for k in 0..2 {
                        if w(4).is_empty() || (w(4) == "left") == (k == 0) {
                            p.perf.hands[k] = pose;
                        }
                    }
                }
                "pose" => p.perf.pose = index(&POSES, w(3)).unwrap_or(0),
                "look" => p.look = if w(3) == "off" { String::new() } else { w(3).to_string() },
                "say" => {
                    let secs = w(4).parse().unwrap_or_else(|_| crate::face::line_secs(w(3)));
                    p.say = Some((w(3).to_string(), 0.0, secs));
                    p.open = None;
                    p.viseme = None;
                }
                "open" => p.open = w(3).parse().ok(),
                "viseme" => p.viseme = crate::face::Viseme::from_name(w(3)),
                "eyes" => p.perf.shut = w(3) == "shut",
                "cam" => {
                    // (the bearing is fixed now, from the way they face: it does not swing round
                    // after them if they turn)
                    let facing = if id == 0 { sim.player.heading } else { sim.humans.iter().find(|h| h.id == id).map_or(0.0, |h| h.heading) };
                    p.cam = (w(3) != "off").then(|| (facing + w(3).parse::<f32>().unwrap_or(0.0).to_radians(), w(4).parse().unwrap_or(0.8), w(5).parse().unwrap_or(1.62)));
                    // `cam <deg> <dist> <height> <x> <z>`: looking at a point beside them (a hand)
                    let (s, c) = facing.sin_cos();
                    let (ox, oz): (f32, f32) = (w(6).parse().unwrap_or(0.0), w(7).parse().unwrap_or(0.0));
                    p.cam_at = (ox * c + oz * s, 0.0, -ox * s + oz * c);
                }
                "shut" => {
                    p.say = None;
                    p.open = None;
                    p.viseme = None;
                }
                _ => {}
            }
            if let Some(h) = sim.humans.iter_mut().find(|h| h.id == id) {
                // the game leaves them where they are
                h.actor = true;
                h.speed = 0.0;
                h.pose = p.perf.pose;
                h.gesture = p.perf.gesture;
            }
        }
    }

    /// Every frame: the clocks, the mouths, where they look.
    pub fn update(&mut self, sim: &mut crate::sim::Sim, dt: f32) {
        let newest = self.list.iter().rev().find(|p| p.id != 0).map(|p| p.id);
        let eyes = |sim: &crate::sim::Sim, id: u32| -> Option<[f32; 3]> {
            if id == 0 {
                return Some([sim.player.x, sim.player.y + 1.66, sim.player.z]);
            }
            let h = sim.humans.iter().find(|h| h.id == id)?;
            let up = seat(h.pose).map_or(1.62, |s| s.0 + 0.74);
            Some([h.x, h.y.max(footing::at(h.x, h.z, Asker::Feet, Hint::at(h.y)).y) + up, h.z])
        };
        // the camera first, so that a look at it finds it where it will be drawn from
        for p in &self.list {
            if let Some((a, dist, up)) = p.cam {
                let (x, y, z) = if p.id == 0 { (sim.player.x, sim.player.y, sim.player.z) } else { sim.humans.iter().find(|h| h.id == p.id).map_or((0.0, 0.0, 0.0), |h| (h.x, h.y.max(footing::at(h.x, h.z, Asker::Feet, Hint::at(h.y)).y), h.z)) };
                let (x, z) = (x + p.cam_at.0, z + p.cam_at.2);
                sim.cam.target = crate::math::v3(x, y + up, z);
                sim.cam.pos = crate::math::v3(x + a.sin() * dist, y + up, z + a.cos() * dist);
            }
        }
        let mut out = vec![];
        for p in &mut self.list {
            p.perf.gesture_t += dt;
            let (talk, wide) = match (&mut p.say, p.open) {
                (_, Some(o)) => (o, 0.0),
                (Some((text, t, dur)), _) => {
                    *t += dt;
                    crate::face::rhythm(text, *t, *dur)
                }
                _ => (0.0, 0.0),
            };
            p.perf.talk = talk;
            p.perf.wide = wide;
            p.perf.mouth = p.viseme.map_or_else(Default::default, |v| v.shape());
            let Some(me) = eyes(sim, p.id) else { continue };
            let heading = if p.id == 0 { sim.player.heading } else { sim.humans.iter().find(|h| h.id == p.id).map_or(0.0, |h| h.heading) };
            let ahead = |yaw: f32, pitch: f32| Some([me[0] + (heading + yaw).sin() * 3.0, me[1] + pitch * 3.0, me[2] + (heading + yaw).cos() * 3.0]);
            p.perf.look = match p.look.as_str() {
                "player" => eyes(sim, 0),
                "ped" => newest.filter(|n| *n != p.id).and_then(|n| eyes(sim, n)),
                "cam" => Some([sim.cam.pos.x, sim.cam.pos.y, sim.cam.pos.z]),
                "left" => ahead(0.9, 0.0),
                "right" => ahead(-0.9, 0.0),
                "up" => ahead(0.0, 0.5),
                "down" => ahead(0.0, -0.6),
                "ahead" => ahead(0.0, 0.0),
                _ => None,
            };
            out.push((p.id, p.perf));
        }
        for (id, perf) in out {
            if id == 0 {
                sim.player.perf = perf;
            } else if let Some(h) = sim.humans.iter_mut().find(|h| h.id == id) {
                sim.acting.set_perf(h.id, perf);
                h.speed = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Converts nothing: checks each shipped character file that is skinned ("HWM3") against what
    /// the game assumes of it (here, beside the bones the game drives: `gesture`'s and `face`'s).
    /// With no such file yet it passes without looking at anything.
    #[test]
    fn shipped_skinned_characters_fit_the_games_skeleton() {
        let joints = crate::models::rest_joints();
        for (name, f) in crate::meshgen::shipped_skinned() {
            let skins: Vec<&crate::meshgen::Model> = f.models.iter().filter(|m| !m.geo.w.is_empty()).collect();
            assert!(skins.len() == 1 && skins[0].name == "skin" && skins[0].pivot.norm() < 1e-6, "{name}: one skinned mesh called skin with no pivot");
            // (Bevy skins with up to 256 bone matrices: room to spare)
            assert!(f.bones.len() <= 96, "{name}: {} bones", f.bones.len());
            for (j, p) in joints {
                let b = f.bones.iter().find(|b| b.name == j).unwrap_or_else(|| panic!("{name} has no bone {j}"));
                assert!(b.kind == 0 && (b.pivot - crate::math::v3(p[0], p[1], p[2])).norm() < 1e-3, "{name}: bone {j} at {:?}, the game's joint is at {p:?}", b.pivot);
            }
            for b in &f.bones {
                assert!(b.kind <= 1, "{name}: bone {} of kind {}", b.name, b.kind);
                // (the face's and the fingers' bones are driven by `face.rs` and `gesture.rs`)
                // (skeleton v2's trunk and feet, `assets/hwm.py` `HumanSkeleton`: until the game
                // drives them each hangs from its parent, and the figure moves as before)
                const V2: [&str; 7] = ["spine", "spine2", "chest", "chest2", "clav", "foot", "toe"];
                let acted = crate::face::BONES.iter().chain(BONES.iter()).chain(V2.iter()).any(|n| b.name == *n || b.name.strip_suffix("_l").or(b.name.strip_suffix("_r")) == Some(*n));
                assert!(b.kind == 1 || acted || joints.iter().any(|j| j.0 == b.name), "{name}: the game drives no part called {}", b.name);
                if b.kind == 1 {
                    let part = |i: i32| usize::try_from(i).ok().and_then(|i| f.bones.get(i)).filter(|p| p.kind == 0);
                    let (Some(_), Some(at)) = (part(b.a), part(b.b)) else { panic!("{name}: helper {} must go between two of the game's parts", b.name) };
                    assert!((b.pivot - at.pivot).norm() < 1e-3, "{name}: helper {} is not at the joint of {}", b.name, at.name);
                    assert!(b.bulge.norm() < 0.2, "{name}: helper {} bulges {:?} m", b.name, b.bulge);
                }
            }
            let g = &skins[0].geo;
            assert_eq!(g.w.len(), g.v.len());
            // which side of the figure each limb's own vertices are on
            let mut side = vec![(0.0f32, 0.0f32); f.bones.len()];
            for (k, (v, w)) in g.v.iter().zip(&g.w).enumerate() {
                assert_eq!(w.weight.iter().map(|x| *x as u32).sum::<u32>(), 255, "{name}: weights of vertex {k}");
                for (b, wt) in w.bone.iter().zip(w.weight) {
                    assert!((*b as usize) < f.bones.len() && (wt > 0 || *b == 0), "{name}: vertex {k} bone {b} weight {wt}");
                    if wt > 200 {
                        side[*b as usize].0 += v.position.x;
                        side[*b as usize].1 += 1.0;
                    }
                }
                let t = crate::math::v3(v.tangent.x, v.tangent.y, v.tangent.z);
                assert!((v.normal.norm() - 1.0).abs() < 1e-2, "{name}: normal of vertex {k}");
                assert!((t.norm() - 1.0).abs() < 1e-3 && t.dot(&v.normal).abs() < 2e-2 && v.tangent.w.abs() == 1.0, "{name}: tangent of vertex {k}");
            }
            for (b, (x, n)) in f.bones.iter().zip(side) {
                let want = if b.name.ends_with("_l") { 1.0 } else if b.name.ends_with("_r") { -1.0 } else { continue };
                // (a face bone may own no vertex outright: the corner of a mouth is shared with the head)
                let game = joints.iter().any(|j| j.0 == b.name);
                assert!(b.kind != 0 || (!game && n == 0.0) || (n > 0.0 && x / n * want > 0.015), "{name}: the vertices of {} are at x {} (+x is the figure's left)", b.name, x / n.max(1.0));
            }
            for t in &g.t {
                assert!(t.0.iter().all(|i| (*i as usize) < g.v.len()), "{name}: triangle index");
            }
            println!("{name}: {} bones, {} vertices, {} triangles", f.bones.len(), g.v.len(), g.t.len());
        }
    }

    #[test]
    fn a_seat_puts_the_feet_on_the_ground() {
        for (hip, fwd) in [(0.30, 0.50), (0.52, 0.44), (0.47, 0.40)] {
            let (th, kn) = sit_legs(hip, fwd);
            // knee, then foot, from the hip (y up, z ahead)
            let knee = (-KNEE * th.cos(), KNEE * th.sin());
            let shin = th - kn;
            let foot = (knee.0 - FOOT * shin.cos(), knee.1 + FOOT * shin.sin());
            assert!((foot.0 + hip).abs() < 0.01 && (foot.1 - fwd).abs() < 0.01, "hip {hip} fwd {fwd}: foot {foot:?}");
        }
    }

    #[test]
    fn gestures_that_play_once_let_go() {
        for g in 0..GESTURES.len() as u8 {
            if let Some(len) = once(g) {
                let b = body(g, len + 0.1, 0.0, false);
                assert!(b.hands.is_none_or(|h| h.1[0].abs() < 1e-3 && h.1[1].abs() < 1e-3), "{} holds on", GESTURES[g as usize]);
                assert!(b.head.0.abs() + b.head.1.abs() + b.shrug < 1e-3);
            }
        }
    }
}
