//! Faces: the bones a skinned character's file carries for its eyes, eyelids, brows, jaw, the
//! corners and the middles of its lips and its tongue (`assets/hwm.py`, HumanSkeleton), and what
//! moves them: where the eyes look (the lids follow), blinking, an expression blended over time,
//! and speech (the jaw and mouth from how loud the voice is, or from the rhythm of the line's
//! words when there is no recording, and the mouth's shape from a `Viseme`). A file without the
//! bones (the first skinned files, rigid figures) has no rig and nothing here runs for it; one
//! without the lips' middles and the tongue (before skeleton v3) opens and shuts as a hinge.
//!
//! Beyond `NEAR` metres from the camera a face is left at rest and costs nothing.
use crate::gfx::{Scene, H};
use crate::meshgen::Bone;
use crate::math::{V3, v3};
use crate::math::{rot_x, rot_y, rot_z, smooth};

/// The expressions of the story syntax (`face <cast> <name>`), by index (`Perform::face`).
pub const EXPRESSIONS: [&str; 7] = ["neutral", "wary", "warm", "amused", "angry", "afraid", "grief"];
/// The bones of a face (each of `eye lidu lidd brow lip` has a `_l` and an `_r`; `lip_u` and
/// `lip_d` are the middles of the upper and lower lip, the lower and the tongue hang from the jaw).
pub const BONES: [&str; 9] = ["eye", "lidu", "lidd", "brow", "lip", "jaw", "lip_u", "lip_d", "tongue"];
/// The jaw's turn (radians) at the full opening of speech (`Want::talk` 1, `Shape::jaw` 1).
pub const TALK_JAW: f32 = 0.24;

// How far the lips go at 1 of each `Shape` channel (metres, the figure's own space).
/// each lip towards the other when the mouth is shut (the bake parts them by 0.8 mm)
const SEAL: f32 = 0.00048;
/// how far apart the bake leaves the middles of the lips at rest (`assets/person_kit.py` `mouth`)
const PARTING: f32 = 0.0008;
const LIP_UP: f32 = 0.0018;
const LIP_DOWN: f32 = 0.0022;
const ROUND: f32 = 0.0028;
const TUCK: f32 = 0.0032;
/// the tongue's tip up (radians)
const TONGUE_UP: f32 = 0.42;

/// What the jaw, the lips and the tongue are asked to do, beside an expression: a target that
/// speech blends to (`Viseme::shape`). Each channel is 0 at rest.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shape {
    /// the jaw, 0..1 of the full opening of speech (`TALK_JAW`)
    pub jaw: f32,
    /// the middle of the upper lip up (showing the upper teeth) -1..1
    pub lip_u: f32,
    /// the middle of the lower lip up (+) or down showing the lower teeth (-), -1..1
    pub lip_d: f32,
    /// the lips pressed together whatever the jaw is doing (m, b, p), 0..1
    pub press: f32,
    /// the lower lip drawn up and in under the upper teeth (f, v), 0..1
    pub tuck: f32,
    /// the lips pushed forward (oo, w), 0..1
    pub round: f32,
    /// the corners out (spread, +) or in (narrowed, -), -1..1
    pub wide: f32,
    /// the tongue's tip up behind the upper teeth (l, th), 0..1
    pub tongue: f32,
}

impl Shape {
    /// `t` of the way from `a` to `b`.
    pub fn mix(a: Shape, b: Shape, t: f32) -> Shape {
        let m = |x: f32, y: f32| x + (y - x) * t;
        Shape { jaw: m(a.jaw, b.jaw), lip_u: m(a.lip_u, b.lip_u), lip_d: m(a.lip_d, b.lip_d), press: m(a.press, b.press), tuck: m(a.tuck, b.tuck), round: m(a.round, b.round), wide: m(a.wide, b.wide), tongue: m(a.tongue, b.tongue) }
    }
}

/// The mouth shapes speech is made of (after Preston Blair's, as Rhubarb Lip Sync names them),
/// each a `Shape` for the jaw, the lips' middles, their corners and the tongue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Viseme {
    /// the mouth at rest: lips together, jaw shut
    #[default]
    Rest,
    /// m, b, p: the lips pressed together with the jaw a little open
    Closed,
    /// ee, s, and most consonants: teeth just apart, lips spread and drawn back off them
    Teeth,
    /// ah: open, the upper teeth showing
    Open,
    /// oo, w: the lips pushed out and drawn in round a small opening
    Round,
    /// f, v: the lower lip up under the upper teeth
    Fv,
    /// l, th: the mouth part open and the tongue's tip up
    Tongue,
}

impl Viseme {
    pub const ALL: [Viseme; 7] = [Viseme::Rest, Viseme::Closed, Viseme::Teeth, Viseme::Open, Viseme::Round, Viseme::Fv, Viseme::Tongue];

    /// Its name in the harness (`act <who> viseme <name>`).
    pub fn name(self) -> &'static str {
        match self {
            Viseme::Rest => "rest",
            Viseme::Closed => "mbp",
            Viseme::Teeth => "ee",
            Viseme::Open => "ah",
            Viseme::Round => "oo",
            Viseme::Fv => "fv",
            Viseme::Tongue => "l",
        }
    }

    pub fn from_name(n: &str) -> Option<Viseme> {
        Viseme::ALL.into_iter().find(|v| v.name() == n)
    }

    /// From a Rhubarb Lip Sync shape letter: A (m, b, p), B (teeth, most consonants), C and D
    /// (open), E (rounded), F (oo, w), G (f, v), H (l), X (rest); `amount` says how far.
    pub fn from_rhubarb(c: char) -> Option<Viseme> {
        Some(match c.to_ascii_uppercase() {
            'A' => Viseme::Closed,
            'B' => Viseme::Teeth,
            'C' | 'D' => Viseme::Open,
            'E' | 'F' => Viseme::Round,
            'G' => Viseme::Fv,
            'H' => Viseme::Tongue,
            'X' => Viseme::Rest,
            _ => return None,
        })
    }

    /// How far toward its viseme's `shape` a Rhubarb letter goes (C is a smaller "ah" than D,
    /// E a rounded vowel short of F's pursed oo).
    pub fn amount(c: char) -> f32 {
        match c.to_ascii_uppercase() {
            'C' => 0.6,
            'E' => 0.55,
            _ => 1.0,
        }
    }

    /// The shape it asks of the face.
    pub fn shape(self) -> Shape {
        let z = Shape::default();
        match self {
            Viseme::Rest => z,
            // the jaw at 3 degrees and the lips still together
            Viseme::Closed => Shape { jaw: 0.22, press: 1.0, ..z },
            Viseme::Teeth => Shape { jaw: 0.16, lip_u: 0.8, lip_d: -0.7, wide: 0.8, ..z },
            Viseme::Open => Shape { jaw: 0.75, lip_u: 1.0, lip_d: -0.2, wide: 0.15, ..z },
            Viseme::Round => Shape { jaw: 0.28, lip_u: 0.3, lip_d: -0.3, round: 1.0, wide: -1.0, ..z },
            Viseme::Fv => Shape { jaw: 0.15, tuck: 1.0, lip_u: 1.0, wide: 0.2, ..z },
            Viseme::Tongue => Shape { jaw: 0.35, tongue: 1.0, lip_u: 0.4, wide: 0.2, ..z },
        }
    }
}
/// Faces further than this from the camera are not animated.
pub const NEAR: f32 = 25.0;

// What an expression is made of.
const BROW_UP: usize = 0; // brows raised
const BROW_IN: usize = 1; // inner ends drawn down and together (a frown); negative: drawn up (grief, fear)
const LID: usize = 2; // upper lids lowered; negative: eyes wide
const LID_LO: usize = 3; // lower lids raised (a smile reaches the eyes; a hard stare)
const SMILE: usize = 4; // corners of the mouth up and out
const TIGHT: usize = 5; // corners drawn in (lips pressed)
const DOWN: usize = 6; // corners down
const JAW: usize = 7; // mouth open
const N: usize = 8;

fn shape(expr: u8) -> [f32; N] {
    match expr {
        // wary: brows a little down, eyes narrowed, mouth shut tight
        1 => [0.0, 0.55, 0.30, 0.60, 0.0, 0.7, 0.15, 0.0],
        // warm: a small smile that reaches the eyes
        2 => [0.25, 0.0, 0.10, 0.45, 0.55, 0.0, 0.0, 0.0],
        // amused: a broad one, mouth a little open
        3 => [0.45, 0.0, 0.15, 0.85, 1.0, 0.0, 0.0, 0.16],
        // angry: a hard frown, lids down on the eyes, mouth pressed and turned down
        4 => [0.0, 1.0, 0.12, 0.75, 0.0, 0.9, 0.6, 0.0],
        // afraid: brows up and drawn together at the middle, eyes wide, mouth open
        5 => [0.9, -0.6, -0.9, 0.0, 0.0, 0.3, 0.45, 0.42],
        // grief: inner brows up, lids heavy, mouth down
        6 => [0.15, -1.0, 0.55, 0.25, 0.0, 0.2, 1.0, 0.05],
        _ => [0.0; N],
    }
}

/// A character's face bones, and where the face has got to.
pub struct Rig {
    /// [left, right]
    eye: [H; 2],
    lidu: [H; 2],
    lidd: [H; 2],
    brow: [H; 2],
    lip: [H; 2],
    jaw: H,
    /// the middles of the lips and the tongue (skeleton v3: not in older files)
    mid: Option<Mid>,
    /// where the brows and mouth corners sit at rest, under the head
    brow0: [V3; 2],
    lip0: [V3; 2],
    /// each mouth corner from the jaw's hinge
    from_jaw: [V3; 2],
    cur: [f32; N],
    /// the mouth's shape as it has got to (`Want::shape`)
    shape: Shape,
    /// the eyes' turn in the head: yaw (left positive), pitch (up positive)
    gaze: (f32, f32),
    want: (f32, f32),
    /// a small dart of the eyes on top, and when the next is due
    dart: (f32, f32),
    dart_t: f32,
    /// seconds to the next blink, and how far through one it is (0 = not blinking)
    blink_t: f32,
    blink: f32,
    open: f32,
    wide: f32,
    rng: u32,
    resting: bool,
    /// the jaw's turn this frame in radians (0 at rest): read by the harness (`mouth`)
    pub(crate) jaw_now: f32,
    /// Acting with the voice (`Beat`): the stress of the syllable now, the head's nod and the
    /// brows' lift that follow it, and the phrase being spoken.
    beat: Beat,
    /// how far apart the middles of the lips are this frame, metres (0 when they meet): read by
    /// the harness (`lips`)
    pub(crate) gap_now: f32,
    /// seconds since speech last moved this mouth (a talk or a shape asked for), for the
    /// harness to know the speaker (`lips_other`)
    pub(crate) quiet_for: f32,
}

/// The small acting that goes with speech (harness/tasks/mouth.md M11): on a stressed syllable
/// (the mouth opening well past where it has been running) a nod of the head and a lift of the
/// brows, each a few hundredths of a radian or a couple of millimetres and gone in a third of a
/// second; at the end of a phrase (speech for a while, then a pause) a blink.
#[derive(Clone, Copy, Default)]
struct Beat {
    /// the opening, followed slowly: what the speech has been running at
    slow: f32,
    /// the stress now, 0..1
    stress: f32,
    /// the nod (radians, head down) and the brows' lift (0..1), eased
    nod: f32,
    lift: f32,
    /// seconds of the phrase spoken so far, and of quiet since
    said: f32,
    quiet: f32,
}

impl Beat {
    /// One frame, from how far speech has the mouth open (`say`): returns whether a phrase has
    /// just ended (time for a blink).
    fn step(&mut self, say: f32, dt: f32) -> bool {
        self.slow += (say - self.slow) * (dt * 2.5).min(1.0);
        let want = smooth(say - self.slow, 0.10, 0.32) * smooth(say, 0.35, 0.6);
        // (the stress comes on fast and goes slowly: a beat, not a twitch)
        let k = if want > self.stress { 14.0 } else { 3.5 };
        self.stress += (want - self.stress) * (dt * k).min(1.0);
        self.nod += (NOD * self.stress - self.nod) * (dt * 9.0).min(1.0);
        self.lift += (self.stress - self.lift) * (dt * 7.0).min(1.0);
        if say > 0.12 {
            self.said += dt;
            self.quiet = 0.0;
            false
        } else {
            self.quiet += dt;
            let end = self.said > 0.9 && self.quiet > 0.16;
            if end || self.quiet > 0.6 {
                self.said = 0.0;
            }
            end
        }
    }
}

/// The nod on a stressed syllable, radians of the head down (about 2.6 degrees).
const NOD: f32 = 0.045;
/// The brows' lift on one, metres.
const BROW_BEAT: f32 = 0.0026;

/// The middle of the upper lip (on the head) and of the lower (on the jaw), and the tongue (on
/// the jaw), with where each sits at rest under its parent.
struct Mid {
    up: H,
    down: H,
    tongue: H,
    up0: V3,
    down0: V3,
    tongue0: V3,
}

/// What a face is asked to do this frame.
#[derive(Clone, Copy, Default)]
pub struct Want {
    pub(crate) expr: u8,
    /// Where the eyes should point in the head's own space: yaw (left positive) and pitch.
    pub(crate) gaze: (f32, f32),
    /// Speech: mouth open 0..1 and spread -1..1.
    pub(crate) talk: f32,
    pub(crate) wide: f32,
    /// The mouth's shape (a `Viseme`'s, or a blend of them): the jaw opens to the larger of
    /// `talk` and `shape.jaw`, the lips do as the shape says.
    pub(crate) shape: Shape,
    /// Eyes shut (the dead, the knocked out).
    pub(crate) shut: bool,
}

/// Finds the face bones among a skinned figure's bones (`nodes` are their scene nodes, in the
/// same order); `None` when the file has none.
pub fn rig(scene: &Scene, bones: &[Bone], nodes: &[H], seed: u32) -> Option<Rig> {
    let find = |n: &str| bones.iter().position(|b| b.name == n).map(|i| nodes[i]);
    let pair = |n: &str| Some([find(&format!("{n}_l"))?, find(&format!("{n}_r"))?]);
    let (eye, lidu, lidd, brow, lip, jaw) = (pair("eye")?, pair("lidu")?, pair("lidd")?, pair("brow")?, pair("lip")?, find("jaw")?);
    let at = |h: H| scene.get(h).map_or(V3::zeros(), |n| n.pos);
    let (brow0, lip0) = ([at(brow[0]), at(brow[1])], [at(lip[0]), at(lip[1])]);
    let from_jaw = [lip0[0] - at(jaw), lip0[1] - at(jaw)];
    let mid = match (find("lip_u"), find("lip_d"), find("tongue")) {
        (Some(up), Some(down), Some(tongue)) => Some(Mid { up, down, tongue, up0: at(up), down0: at(down), tongue0: at(tongue) }),
        _ => None,
    };
    let rng = seed.wrapping_mul(747796405).wrapping_add(2891336453) | 1;
    Some(Rig {
        eye, lidu, lidd, brow, lip, jaw, mid, brow0, lip0, from_jaw, cur: [0.0; N], shape: Shape::default(),
        gaze: (0.0, 0.0), want: (0.0, 0.0), dart: (0.0, 0.0), dart_t: 0.5,
        blink_t: 1.0 + (rng % 400) as f32 / 100.0, blink: 0.0, open: 0.0, wide: 0.0, rng, resting: true,
        jaw_now: 0.0, gap_now: 0.0, quiet_for: 99.0, beat: Beat::default()
    })
}

impl Rig {
    /// 0..1
    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng >> 8) as f32 / 16_777_216.0
    }

    /// Puts every bone back where the file has it (a face too far off to read).
    pub fn rest(&mut self, scene: &mut Scene) {
        if self.resting {
            return;
        }
        self.resting = true;
        let id = nalgebra::UnitQuaternion::identity();
        for k in 0..2 {
            for h in [self.eye[k], self.lidu[k], self.lidd[k]] {
                scene.node(h).set_rotation(id);
            }
            scene.node(self.brow[k]).set_position(self.brow0[k]).set_rotation(id);
            scene.node(self.lip[k]).set_position(self.lip0[k]).set_rotation(id);
        }
        scene.node(self.jaw).set_rotation(id);
        if let Some(m) = &self.mid {
            scene.node(m.up).set_position(m.up0);
            scene.node(m.down).set_position(m.down0).set_rotation(id);
            scene.node(m.tongue).set_position(m.tongue0).set_rotation(id);
        }
        self.cur = [0.0; N];
        self.shape = Shape::default();
        self.gaze = (0.0, 0.0);
        self.blink = 0.0;
        self.open = 0.0;
        self.jaw_now = 0.0;
        self.gap_now = 0.0;
        self.quiet_for = 99.0;
        self.beat = Beat::default();
    }

    /// How far the head nods with the speech now (radians, down): `render/people.rs` adds it
    /// to the head's tip.
    pub fn nod(&self) -> f32 {
        self.beat.nod
    }

    /// One frame of the face.
    pub fn pose(&mut self, scene: &mut Scene, w: &Want, dt: f32) {
        self.resting = false;
        // the expression comes on over a third of a second or so
        let target = shape(w.expr);
        let k = (dt * 5.0).min(1.0);
        for i in 0..N {
            self.cur[i] += (target[i] - self.cur[i]) * k;
        }
        let c = self.cur;

        // eyes: they jump to where they are wanted (a blink covers a big jump), hold, and dart
        // a little now and then so that they are never fixed
        let jump = (w.gaze.0 - self.want.0).abs() + (w.gaze.1 - self.want.1).abs();
        if jump > 0.45 && self.blink == 0.0 && self.blink_t > 0.15 {
            self.blink_t = 0.0;
        }
        self.want = w.gaze;
        self.dart_t -= dt;
        if self.dart_t <= 0.0 {
            self.dart = ((self.rand() - 0.5) * 0.07, (self.rand() - 0.5) * 0.04);
            self.dart_t = 0.5 + self.rand() * 1.8;
        }
        let ke = (dt * 28.0).min(1.0);
        let gy = (w.gaze.0 + self.dart.0).clamp(-0.62, 0.62);
        let gp = (w.gaze.1 + self.dart.1).clamp(-0.42, 0.34);
        self.gaze.0 += (gy - self.gaze.0) * ke;
        self.gaze.1 += (gp - self.gaze.1) * ke;

        // blinking: every few seconds, shut in a twentieth of a second and open in a tenth
        self.blink_t -= dt;
        if self.blink_t <= 0.0 && self.blink == 0.0 {
            self.blink = 1e-4;
            self.blink_t = if self.rand() < 0.15 { 0.3 } else { 2.2 + self.rand() * 4.0 };
        }
        let mut shut = 0.0;
        if self.blink > 0.0 {
            self.blink += dt;
            shut = if self.blink < 0.055 { self.blink / 0.055 } else { 1.0 - (self.blink - 0.075) / 0.11 }.clamp(0.0, 1.0);
            if self.blink > 0.19 {
                self.blink = 0.0;
            }
        }
        if w.shut {
            shut = 1.0;
        }

        // speech
        let ks = (dt * 22.0).min(1.0);
        self.open += (w.talk.clamp(0.0, 1.0) - self.open) * ks;
        self.wide += (w.wide.clamp(-1.0, 1.0) - self.wide) * (dt * 10.0).min(1.0);
        let press = self.shape.press;
        self.shape = Shape::mix(self.shape, w.shape, ks);
        // the lips press together quickly (an m, b or p is over in 60-100 ms) and part as the rest
        if w.shape.press > press {
            self.shape.press = press + (w.shape.press - press) * (dt * 45.0).min(1.0);
        }
        let sp = self.shape;
        let say = self.open.max(sp.jaw.clamp(0.0, 1.0));
        // a pressed-lip expression (wary, angry) talks through its teeth: it narrows the jaw,
        // not the corners
        let jaw = (c[JAW] * 0.30).max(say * TALK_JAW * (1.0 - 0.35 * c[TIGHT]) + c[JAW] * 0.08);
        // speaking takes the corners' in and out from the expression (a tight-lipped one would
        // squeeze the open mouth into a small round hole, a smile pull it into a grin); the
        // expression keeps their up and down, the brows and the lids
        let speak = smooth(say, 0.04, 0.3);
        let tight = c[TIGHT] * (1.0 - 0.85 * speak);
        // the acting with the voice: a nod and a lift of the brows on a stressed syllable, a
        // blink at the end of a phrase
        if self.beat.step(say, dt) && self.blink == 0.0 && self.blink_t > 0.35 {
            self.blink_t = 0.0;
        }
        let lift = self.beat.lift;

        let (yaw, pitch) = self.gaze;
        // the upper lid rides the eye: up with a look up, well down with a look down
        let lid = (c[LID] * 0.26 - pitch * 0.75).clamp(-0.22, 0.45);
        let up = lid + (0.72 - lid) * shut;
        let lo = c[LID_LO] * 0.13 + 0.10 * shut - pitch.min(0.0) * 0.25;
        let half = rot_x(jaw * 0.5);
        for k in 0..2 {
            let s = if k == 0 { 1.0 } else { -1.0 };
            scene.node(self.eye[k]).set_rotation(rot_y(yaw) * rot_x(-pitch));
            scene.node(self.lidu[k]).set_rotation(rot_x(up));
            scene.node(self.lidd[k]).set_rotation(rot_x(-lo));
            let frown = c[BROW_IN];
            let b = v3(-s * 0.0032 * frown.abs(), 0.0105 * c[BROW_UP] - 0.0060 * frown.max(0.0) + 0.0030 * (-frown).max(0.0) + BROW_BEAT * lift, 0.0);
            scene.node(self.brow[k]).set_position(self.brow0[k] + b).set_rotation(rot_z(s * 0.36 * frown));
            // a corner of the mouth goes half way with the jaw, so the mouth opens as a mouth
            // and not as a hinge; a smile takes it up and out, speech spreads or purses it
            let drop = half * self.from_jaw[k] - self.from_jaw[k];
            let spread = self.wide * self.open.min(0.6) / 0.6 + sp.wide;
            // (rounded lips draw the corners well in: an oo is about two thirds the width of rest)
            let mood_out = 0.0060 * c[SMILE] * (1.0 - 0.55 * speak) - 0.0035 * tight;
            let out = (mood_out + 0.0030 * spread - 0.0050 * sp.round).clamp(-0.0085, 0.0075);
            // (the corners' up and down hold against the jaw's pull while talking: a warm line
            // still smiles, a grieving one still turns down)
            let up_down = 0.0065 * c[SMILE] * (1.0 + 0.35 * speak) - 0.0055 * c[DOWN] * (1.0 + 0.45 * speak);
            let m = v3(s * out, up_down, -0.0030 * c[SMILE] - 0.002 * out.max(0.0) / 0.0060 + 0.0015 * sp.round);
            scene.node(self.lip[k]).set_position(self.lip0[k] + drop + m).set_rotation(half * rot_z(s * (0.22 * c[SMILE] - 0.2 * c[DOWN])));
        }
        scene.node(self.jaw).set_rotation(rot_x(jaw));
        self.quiet_for = if w.talk > 0.0 || w.shape != Shape::default() { 0.0 } else { self.quiet_for + dt };
        self.gap_now = 0.0;
        if let Some(m) = &self.mid {
            // (talking angry lifts the upper lip off the teeth; a smile shows them; grief draws
            // the lower lip down)
            let mut sp2 = sp;
            sp2.lip_u += speak * (0.6 * c[TIGHT] * c[BROW_IN].max(0.0) + 0.35 * c[SMILE]);
            sp2.lip_d -= speak * 0.35 * c[DOWN] * (-c[BROW_IN]).max(0.0);
            let (l_up, l_down) = lips(&sp2, jaw, self.open, tight * (1.0 - speak), m.down0);
            // (the bake parts the middles by `PARTING`; the lower lip also drops with the jaw)
            self.gap_now = (PARTING + l_up.y - (rot_x(jaw) * m.down0 - m.down0).y - l_down.y).max(0.0);
            scene.node(m.up).set_position(m.up0 + l_up);
            // (the lower lip's bone hangs from the jaw: its move, in the jaw's frame)
            scene.node(m.down).set_position(m.down0 + rot_x(jaw).inverse() * l_down).set_rotation(rot_x(-0.35 * sp.tuck));
            scene.node(m.tongue).set_position(m.tongue0 + v3(0.0, 0.0, 0.002 * sp.tongue)).set_rotation(rot_x(-TONGUE_UP * sp.tongue));
        }
        self.jaw_now = jaw;
    }
}

/// How far the middles of the upper and the lower lip move from where the head and the jaw
/// (turned `jaw`) would put them, in the head's frame, for shape `sp` with speech open `open`
/// and the lips held together by an expression `pressed` 0..1. `down0` is the lower lip's rest
/// place from the jaw's hinge. Shut (at rest, pressed, or tight-lipped) the lips close over the
/// bake's parting; pressed they meet half way however far the jaw has dropped them apart, and
/// tucked the lower one comes all the way up and in, under the upper teeth.
fn lips(sp: &Shape, jaw: f32, open: f32, pressed: f32, down0: V3) -> (V3, V3) {
    let drop = rot_x(jaw) * down0 - down0;
    let shut = (1.0 - smooth(jaw, 0.0, 0.035)).max(sp.press).max(pressed);
    let (cu, cd) = (0.5 * sp.press, (0.5 * sp.press).max(sp.tuck));
    let (up, fwd) = (v3(0.0, 1.0, 0.0), v3(0.0, 0.0, 1.0));
    let u = drop * cu + up * (LIP_UP * (sp.lip_u + 0.4 * open) - SEAL * shut) + fwd * (ROUND * sp.round);
    let d = -drop * cd + up * (LIP_DOWN * sp.lip_d + SEAL * shut + 0.0008 * sp.tuck) + fwd * (ROUND * sp.round - TUCK * sp.tuck);
    (u, d)
}

impl Rig {
    /// The shape the mouth has got to (for the harness).
    pub fn shape(&self) -> Shape {
        self.shape
    }
}

/// How the mouth moves through a line when there is no recording to listen to: `text` spoken
/// over `dur` seconds, `t` seconds in. Returns (open 0..1, spread -1..1). Each syllable (a run
/// of vowels) opens and shuts the mouth once, wider for an open vowel, pursed for a round one;
/// commas and full stops are pauses.
pub fn rhythm(text: &str, t: f32, dur: f32) -> (f32, f32) {
    // (length in beats, open, spread) per syllable; open 0 is a pause
    let mut beats: Vec<(f32, f32, f32)> = Vec::new();
    let mut in_vowel = false;
    let mut markup = false;
    for ch in text.chars() {
        let c = ch.to_ascii_lowercase();
        match c {
            // Romanes markup: {id} and {word|english}: the braces are not spoken
            '{' | '}' => {
                markup = c == '{';
                in_vowel = false;
            }
            '|' if markup => in_vowel = false,
            'a' | 'e' | 'i' | 'o' | 'u' | 'y' => {
                let (open, wide) = match c {
                    'a' => (1.0, 0.2),
                    'o' => (0.8, -0.8),
                    'u' => (0.5, -1.0),
                    'e' => (0.6, 0.6),
                    _ => (0.45, 0.9),
                };
                if in_vowel {
                    // a second vowel of the same run lengthens the syllable
                    if let Some(b) = beats.last_mut() {
                        b.0 += 0.25;
                    }
                } else {
                    beats.push((1.0, open, wide));
                }
                in_vowel = true;
            }
            ',' | ';' | ':' | '-' => {
                beats.push((0.9, 0.0, 0.0));
                in_vowel = false;
            }
            '.' | '?' | '!' => {
                beats.push((1.6, 0.0, 0.0));
                in_vowel = false;
            }
            ' ' => {
                // a short gap between words
                beats.push((0.22, 0.0, 0.0));
                in_vowel = false;
            }
            _ => {
                if in_vowel {
                    if let Some(b) = beats.last_mut() {
                        b.0 += 0.15;
                    }
                }
                in_vowel = false;
            }
        }
    }
    // (the last pause is the line ending: he is done before the subtitle goes)
    while beats.last().is_some_and(|b| b.1 == 0.0) {
        beats.pop();
    }
    let total: f32 = beats.iter().map(|b| b.0).sum();
    if total <= 0.0 || dur <= 0.0 || t < 0.0 {
        return (0.0, 0.0);
    }
    // people talk at five or six syllables a second at most; a short line does not fill its time
    let per = (dur * 0.9 / total).min(0.20);
    let mut at = t / per;
    for (i, (len, open, wide)) in beats.iter().enumerate() {
        if at < *len {
            let u = at / len;
            // stressed and unstressed syllables alternate, roughly
            let stress = if i % 3 == 0 { 1.0 } else { 0.72 };
            return (open * stress * (u * std::f32::consts::PI).sin().powf(0.7), *wide);
        }
        at -= len;
    }
    (0.0, 0.0)
}

/// The same from a recording's loudness track (`story/mouth.rs`: 0..1 of the take's own range,
/// read at the take's clock): the quiet of a closure or a breath leaves the mouth shut, ordinary
/// talk opens it a third to a half (4-8 degrees), only the loudest syllables all the way; it
/// spreads and purses on a slow wander since the loudness does not say which.
pub fn track(level: f32, clock: f32) -> (f32, f32) {
    let x = ((level - 0.3) / 0.7).clamp(0.0, 1.0);
    (x * x, 0.6 * (clock * 5.3).sin() * (clock * 2.1 + 1.0).cos())
}

/// A viseme's jaw (`Shape::jaw`) for the take's loudness there (`story/mouth.rs`, 0..1 of the
/// take's own range): the shape's own opening for ordinary talk (about 0.6), a little less for
/// the quiet syllables and a third more for the loudest, so a shout opens wider than a mutter;
/// and, unless the lips are pressed (`press`, an m, b or p), a little more on each loud
/// syllable, as `track` would open it, so a long shape still moves with the syllables in it.
pub fn loud_jaw(jaw: f32, press: f32, level: f32) -> f32 {
    let l = level.clamp(0.0, 1.0);
    jaw * (0.55 + 0.75 * l) + 0.35 * (1.0 - press.clamp(0.0, 1.0)) * track(l, 0.0).0
}

/// How long a line stays up when there is no recording: reading speed with a floor and a ceiling.
pub fn line_secs(text: &str) -> f32 {
    (1.4 + 0.062 * text.chars().count() as f32).clamp(2.2, 9.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_moves_the_mouth_once_a_syllable_and_shuts_it_at_the_stops() {
        let line = "Good luck, is it? You say that to a man who's going.";
        let dur = 4.0;
        let mut opens = 0;
        let mut was = false;
        let mut peak = 0.0f32;
        for i in 0..400 {
            let (o, w) = rhythm(line, i as f32 * 0.01, dur);
            assert!((0.0..=1.0).contains(&o) && (-1.0..=1.0).contains(&w));
            peak = peak.max(o);
            let is = o > 0.25;
            if is && !was {
                opens += 1;
            }
            was = is;
        }
        assert!((9..=15).contains(&opens), "{opens} syllables seen in a line of about 13");
        assert!(peak > 0.7);
        assert_eq!(rhythm(line, dur + 1.0, dur).0, 0.0, "shut after the line");
        assert_eq!(rhythm("", 0.5, 2.0), (0.0, 0.0));
        // Romanes markup is not spoken as braces, and the English gloss is part of the run
        assert!((0..100).any(|i| rhythm("{kushti-bak}, old man.", i as f32 * 0.02, 2.0).0 > 0.5));
    }

    #[test]
    fn the_visemes_are_different_mouths_and_the_lips_meet_on_m_b_p() {
        for (i, a) in Viseme::ALL.iter().enumerate() {
            assert_eq!(Viseme::from_name(a.name()), Some(*a));
            for b in &Viseme::ALL[i + 1..] {
                assert_ne!(a.shape(), b.shape(), "{a:?} and {b:?}");
            }
        }
        assert_eq!(Viseme::Rest.shape(), Shape::default());
        for c in "ABCDEFGHX".chars() {
            assert!(Viseme::from_rhubarb(c).is_some(), "{c}");
        }
        // the lower lip from the jaw's hinge, about as Ladjo's (game space: y up, z forward)
        let down0 = v3(0.0, -0.057, 0.115);
        let gap = |sp: &Shape, open: f32| {
            let jaw = sp.jaw.max(open) * TALK_JAW;
            let (u, d) = lips(sp, jaw, open, 0.0, down0);
            // the lower lip's place (from the jaw) less the upper's, against the rest pose
            (rot_x(jaw) * down0 - down0 + d - u).y
        };
        let rest = gap(&Shape::default(), 0.0);
        assert!((rest - 2.0 * SEAL).abs() < 1e-5, "shut at rest: {rest}");
        let mbp = Viseme::Closed.shape();
        assert!((mbp.jaw * TALK_JAW).to_degrees() > 2.9, "the jaw is open on an m");
        let m = gap(&mbp, 0.0);
        assert!((m - rest).abs() < 2e-4, "the lips meet on an m: {m} against {rest} at rest");
        assert!(gap(&Viseme::Open.shape(), 0.0) < -0.012, "ah opens");
        assert!(gap(&Viseme::Teeth.shape(), 0.0) < -0.004, "ee parts the lips");
        // speech by loudness alone still opens the mouth as before
        assert!(gap(&Shape::default(), 1.0) < -0.015);
        let (_, fv) = lips(&Viseme::Fv.shape(), 0.15 * TALK_JAW, 0.0, 0.0, down0);
        let fv = rot_x(0.15 * TALK_JAW) * down0 - down0 + fv;
        assert!(fv.z < -0.002 && fv.y > 0.0, "the lower lip comes up and in on an f: {fv:?}");
        let (u, d) = lips(&Viseme::Round.shape(), 0.28 * TALK_JAW, 0.0, 0.0, down0);
        assert!(u.z > 0.002 && d.z > 0.002, "oo pushes the lips out");
    }

    #[test]
    fn every_expression_is_a_face_and_neutral_is_rest() {
        assert_eq!(shape(0), [0.0; N]);
        for e in 1..EXPRESSIONS.len() as u8 {
            assert!(shape(e).iter().any(|v| v.abs() > 0.3), "{} is no different from neutral", EXPRESSIONS[e as usize]);
        }
    }
}
