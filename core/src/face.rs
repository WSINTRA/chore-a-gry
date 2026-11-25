//! Faces: the bones a skinned character's file carries for its eyes, eyelids, brows, jaw and the
//! corners of its mouth (`assets/hwm.py`, HumanSkeleton), and what moves them: where the eyes
//! look (the lids follow), blinking, an expression blended over time, and speech (the jaw and
//! mouth from how loud the voice is, or from the rhythm of the line's words when there is no
//! recording). A file without the bones (the first skinned files, rigid figures) has no rig
//! and nothing here runs for it.
//!
//! Beyond `NEAR` metres from the camera a face is left at rest and costs nothing.
use crate::gfx::{Scene, H};
use crate::meshgen::Bone;
use crate::math::{V3, v3};
use crate::math::{rot_x, rot_y, rot_z};

/// The expressions of the story syntax (`face <cast> <name>`), by index (`Perform::face`).
pub const EXPRESSIONS: [&str; 7] = ["neutral", "wary", "warm", "amused", "angry", "afraid", "grief"];
/// The bones of a face (each of `eye lidu lidd brow lip` has a `_l` and an `_r`).
pub const BONES: [&str; 6] = ["eye", "lidu", "lidd", "brow", "lip", "jaw"];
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
    /// where the brows and mouth corners sit at rest, under the head
    brow0: [V3; 2],
    lip0: [V3; 2],
    /// each mouth corner from the jaw's hinge
    from_jaw: [V3; 2],
    cur: [f32; N],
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
    let rng = seed.wrapping_mul(747796405).wrapping_add(2891336453) | 1;
    Some(Rig { eye, lidu, lidd, brow, lip, jaw, brow0, lip0, from_jaw, cur: [0.0; N], gaze: (0.0, 0.0), want: (0.0, 0.0), dart: (0.0, 0.0), dart_t: 0.5, blink_t: 1.0 + (rng % 400) as f32 / 100.0, blink: 0.0, open: 0.0, wide: 0.0, rng, resting: true, jaw_now: 0.0 })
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
        self.cur = [0.0; N];
        self.gaze = (0.0, 0.0);
        self.blink = 0.0;
        self.open = 0.0;
        self.jaw_now = 0.0;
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
        let jaw = (c[JAW] * 0.30).max(self.open * 0.24 + c[JAW] * 0.08);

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
            let b = v3(-s * 0.0032 * frown.abs(), 0.0105 * c[BROW_UP] - 0.0060 * frown.max(0.0) + 0.0030 * (-frown).max(0.0), 0.0);
            scene.node(self.brow[k]).set_position(self.brow0[k] + b).set_rotation(rot_z(s * 0.36 * frown));
            // a corner of the mouth goes half way with the jaw, so the mouth opens as a mouth
            // and not as a hinge; a smile takes it up and out, speech spreads or purses it
            let drop = half * self.from_jaw[k] - self.from_jaw[k];
            let out = 0.0060 * c[SMILE] - 0.0035 * c[TIGHT] + 0.0030 * self.wide * self.open.min(0.6) / 0.6;
            let m = v3(s * out, 0.0065 * c[SMILE] - 0.0055 * c[DOWN], -0.0030 * c[SMILE] - 0.002 * out.max(0.0) / 0.0060);
            scene.node(self.lip[k]).set_position(self.lip0[k] + drop + m).set_rotation(half * rot_z(s * (0.22 * c[SMILE] - 0.2 * c[DOWN])));
        }
        scene.node(self.jaw).set_rotation(rot_x(jaw));
        self.jaw_now = jaw;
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
    fn every_expression_is_a_face_and_neutral_is_rest() {
        assert_eq!(shape(0), [0.0; N]);
        for e in 1..EXPRESSIONS.len() as u8 {
            assert!(shape(e).iter().any(|v| v.abs() > 0.3), "{} is no different from neutral", EXPRESSIONS[e as usize]);
        }
    }
}
