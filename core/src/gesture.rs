//! What a figure does with its upper body and hands when it is acting: the gestures a story scene
//! can ask for (`story::data`, `cast ... gesture`, `gesture <cast> <name>`), the hand poses
//! (finger curls on the finger bones of a skinned character, `assets/hwm.py`), sitting on things
//! of different heights, and the small movement of somebody standing still. `render.rs` asks
//! here what the body should do (`body`), poses the figure, then calls `pose_hand` for the
//! fingers. `face.rs` is the face.
use crate::gfx::{Scene, H};
use crate::meshgen::Bone;
use crate::math::{V3, v3};
use crate::models::{FOOT, HIP_Y, KNEE};
use crate::math::{rot_y, rot_z, smooth};
use nalgebra::UnitQuaternion;
use std::f32::consts::PI;

/// The gestures of the story syntax, by index (`Human::gesture`). The first nine are held as
/// long as they are set; of the rest `nod shake shrug tab cap` play once and let go.
pub const GESTURES: [&str; 22] = ["none", "pockets", "fold", "point", "mug", "reach", "wave", "explain", "search", "nod", "shake", "shrug", "horse", "gate", "tab", "cap", "reins", "phone", "strum", "pint", "cheer", "groan"];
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
    /// Hand poses (left, right).
    pub(crate) hand: [u8; 2],
    /// How far each hand is turned about the forearm (palm up positive), radians.
    pub(crate) wrist: [f32; 2],
    /// Added to the head: yaw (left positive), pitch (up positive), roll.
    pub(crate) head: (f32, f32, f32),
    /// Shoulders raised, metres.
    pub(crate) shrug: f32,
    /// Chest leant forward, radians.
    pub(crate) lean: f32,
}

impl Default for Body {
    fn default() -> Self {
        Body { hands: None, hand: [H_RELAXED; 2], wrist: [0.0; 2], head: (0.0, 0.0, 0.0), shrug: 0.0, lean: 0.0 }
    }
}

/// 0 -> 1 -> 0 over `len` seconds, eased at both ends over `edge`.
fn pulse(t: f32, len: f32, edge: f32) -> f32 {
    smooth(t, 0.0, edge) * (1.0 - smooth(t, len - edge, len))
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
        // arms folded
        2 => {
            b.hands = Some(([p(-0.07, 1.16, 0.2), p(0.09, 1.13, 0.21)], [on, on]));
            b.wrist = [-0.5, -0.5];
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
        // lighting a tab: the right hand brings it to his mouth, the left cups the flame, the
        // head dips to it; then the hands come away
        14 => {
            let k = pulse(t, 3.2, 0.5);
            let cup = pulse(t - 0.3, 2.2, 0.45);
            b.hands = Some(([p(0.03, 1.50, 0.19), p(-0.045, 1.535, 0.165)], [cup, k]));
            b.hand = [H_OPEN, H_MUG];
            b.wrist = [-0.6 * cup, 0.5 * k];
            b.head.1 = -0.16 * cup;
        }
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
    b
}

/// How long a gesture that plays once lasts, seconds (`None`: it is held).
pub fn once(gesture: u8) -> Option<f32> {
    match gesture {
        9 => Some(1.3),
        10 => Some(1.5),
        11 => Some(1.6),
        14 => Some(3.2),
        15 => Some(1.5),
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
    pose: u8,
}

/// Finds a hand's bones among a skinned figure's (`side` 0 left, 1 right); `None` for a file
/// from before there were any.
pub fn hand_rig(bones: &[Bone], nodes: &[H], side: usize) -> Option<HandRig> {
    let t = ["l", "r"][side];
    let find = |n: &str| bones.iter().position(|b| b.name == format!("{n}_{t}")).map(|i| nodes[i]);
    Some(HandRig { hand: find("hand"), idx: [find("idx1")?, find("idx2")?], fng: [find("fng1")?, find("fng2")?], thumb: find("thumb")?, cur: [0.0; 3], wrist: 0.0, pose: 0 })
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
        _ => [0.10, 0.22, 0.05],
    }
}

/// Eases one hand towards a pose and a turn of the wrist. `base` is the rotation the hand's
/// node already has from the pose of the arm (the wrist squared to a gun); the wrist's turn is
/// added to it. `side` 0 left, 1 right.
pub fn pose_hand(scene: &mut Scene, rig: &mut HandRig, side: usize, pose: u8, wrist: f32, hand: Option<H>, base: UnitQuaternion<f32>, dt: f32) {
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
        let q = base * rot_y(-s * rig.wrist);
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
                    let secs = w(4).parse().unwrap_or_else(|_| crate::story::director::line_secs(w(3)));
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
            Some([h.x, h.y.max(crate::world::surface_y(h.x, h.z)) + up, h.z])
        };
        // the camera first, so that a look at it finds it where it will be drawn from
        for p in &self.list {
            if let Some((a, dist, up)) = p.cam {
                let (x, y, z) = if p.id == 0 { (sim.player.x, sim.player.y, sim.player.z) } else { sim.humans.iter().find(|h| h.id == p.id).map_or((0.0, 0.0, 0.0), |h| (h.x, h.y.max(crate::world::surface_y(h.x, h.z)), h.z)) };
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
