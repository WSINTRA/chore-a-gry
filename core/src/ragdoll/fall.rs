//! A man put down by fists, played as a pose rather than left to the ragdoll's eight points:
//! the way the blow sent him (back onto his seat and then his back, sideways down to a knee, or
//! folded forward onto his hands and knees), lying there, and getting up (to a knee, a hand on
//! it, up). The ragdoll still stands for him in the simulation (`Ragdoll::script`): its points
//! are put where this pose has his hips, shoulders, hands and feet, so everything that asks
//! where a man on the floor is (the fight, the count, the camera) is told the same thing that is
//! drawn. A car or a blow to a man lying there hands him back to the physics.
//!
//! A `Body` is the whole figure as a handful of numbers (`render::pose_human` draws it): how
//! the trunk is tipped about the hips, where the hips have gone, the legs as thigh and knee
//! angles, the chest over the pelvis, the hands, the head. Its hips are always set on the
//! ground by the lowest of its feet, knees, seat, back and head (`hip_height`), so it never
//! floats or sinks whatever it is doing. The last of getting up, from one knee to his feet, is
//! the fighter's `rise` (`boxing::pose`, `rise_body`), after the ragdoll has let him go.
use crate::math::{mix, rot_x, rot_y, rot_z, smooth01, v3, V3};
use crate::models::{FOOT, HIP_X, HIP_Y, KNEE};
use nalgebra::UnitQuaternion;

/// Which way a blow sends a man down.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FallKind {
    /// Straight to the head: back onto his seat, then his back.
    Back,
    /// Round the side: down to the knee on that side (`true`: his left), a hand to the ground.
    Side(bool),
    /// To the body (or from behind): folded forward onto his hands and knees.
    Front,
}

/// Seconds of getting up that are still on the floor (the ragdoll's last): onto a knee, a hand
/// on it. The rest is the fighter's `rise` (`boxing::RISE`), from the knee to his feet.
pub const GET_UP: f32 = 1.2;
/// How far the blow carries his hips along its way as he goes down, metres (a man going back
/// off his feet is carried furthest; one folding over drops nearly where he stood).
fn slide_for(kind: FallKind) -> f32 {
    match kind {
        FallKind::Back => 0.6,
        FallKind::Side(_) => 0.5,
        FallKind::Front => 0.35,
    }
}
/// How long the fall itself takes.
pub const FALL: f32 = 0.85;
/// When the blow begins to carry his hips off his feet as he goes down, and when it has
/// carried them all the way (the rule `planted`), seconds.
const CARRY: (f32, f32) = (0.1, 0.9);

/// The whole figure. Angles in radians; hands are in the level frame of where he lies (x his
/// left, y up from the ground, z ahead, from the ground under his hips); everything else as
/// `boxing::BoxPose` has it.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    /// The trunk tipped forward about the hips, and over to his left.
    pub pitch: f32,
    pub tip: f32,
    /// The hips moved ahead and to his left of where they were, metres.
    pub fwd: f32,
    pub lat: f32,
    /// Each leg (left, right): thigh forward of the body's line, knee bend, thigh out to its side.
    pub legs: [(f32, f32, f32); 2],
    pub lean: f32,
    pub twist: f32,
    pub side: f32,
    pub hands: [V3; 2],
    pub hw: f32,
    /// Head turned (left positive), tipped (up positive).
    pub head: (f32, f32),
}

/// How a key is reached from the one before: eased in and out, or falling (it speeds up and
/// stops on arrival, the weight of a man landing).
#[derive(Clone, Copy, PartialEq)]
enum Ease {
    Smooth,
    Drop,
}

impl Body {
    fn mix(&self, b: &Body, t: f32) -> Body {
        let m = |x: f32, y: f32| x + (y - x) * t;
        let leg = |k: usize| (m(self.legs[k].0, b.legs[k].0), m(self.legs[k].1, b.legs[k].1), m(self.legs[k].2, b.legs[k].2));
        Body {
            pitch: m(self.pitch, b.pitch),
            tip: m(self.tip, b.tip),
            fwd: m(self.fwd, b.fwd),
            lat: m(self.lat, b.lat),
            legs: [leg(0), leg(1)],
            lean: m(self.lean, b.lean),
            twist: m(self.twist, b.twist),
            side: m(self.side, b.side),
            hands: [mix(self.hands[0], b.hands[0], t), mix(self.hands[1], b.hands[1], t)],
            hw: m(self.hw, b.hw),
            head: (m(self.head.0, b.head.0), m(self.head.1, b.head.1)),
        }
    }

    /// The same, the other way about (a fall to his right from one to his left).
    fn mirror(&self) -> Body {
        let leg = |k: usize| (self.legs[k].0, self.legs[k].1, -self.legs[k].2);
        let hand = |k: usize| v3(-self.hands[k].x, self.hands[k].y, self.hands[k].z);
        Body { tip: -self.tip, lat: -self.lat, legs: [leg(1), leg(0)], twist: -self.twist, side: -self.side, hands: [hand(1), hand(0)], head: (-self.head.0, self.head.1), ..*self }
    }

    /// The trunk's turn about the hips (pitch, then tip), in his own frame.
    pub fn tilt(&self) -> UnitQuaternion<f32> {
        rot_x(self.pitch) * rot_z(-self.tip)
    }

    /// The chest over the pelvis (as `render::pose_human` turns it).
    fn chest(&self) -> UnitQuaternion<f32> {
        rot_x(self.lean) * rot_y(self.twist) * rot_z(-self.side)
    }

    /// The knee and the ankle of leg `k`, and the turn of its foot, from the hip joint.
    fn leg(&self, k: usize) -> (V3, V3, f32) {
        let (th, kn, out) = self.legs[k];
        let sx = if k == 0 { 1.0 } else { -1.0 };
        let splay = rot_z(out);
        let knee = v3(sx * HIP_X, 0.0, 0.0) + splay * v3(0.0, -th.cos(), th.sin()) * KNEE;
        let a = kn - th;
        let ankle = knee + splay * v3(0.0, -a.cos(), -a.sin()) * (FOOT - 0.08);
        // (the foot follows the shin some of the way: `render::pose_human`'s skeleton v2)
        (knee, ankle, a + (-a).clamp(-0.6, 0.9))
    }

    /// The points of him that can rest on the ground, from the hips, in his frame before the
    /// trunk is tipped: soles, knees, seat, back, shoulders, chest, head.
    fn contacts(&self) -> Vec<V3> {
        let mut pts = vec![];
        for k in 0..2 {
            let (knee, ankle, fa) = self.leg(k);
            pts.push(knee - v3(0.0, 0.05, 0.0));
            let foot = rot_x(fa);
            pts.push(ankle + foot * v3(0.0, -0.08, -0.06));
            pts.push(ankle + foot * v3(0.0, -0.08, 0.19));
        }
        pts.extend([v3(0.0, -0.1, -0.04), v3(0.0, -0.02, -0.14), v3(0.16, -0.02, 0.0), v3(-0.16, -0.02, 0.0), v3(0.0, -0.06, 0.12)]);
        let c = self.chest();
        for q in [v3(0.0, 0.3, -0.14), v3(0.0, 0.55, -0.13), v3(0.21, 0.56, -0.04), v3(-0.21, 0.56, -0.04), v3(0.0, 0.35, 0.14), v3(0.0, 0.82, -0.11), v3(0.0, 0.84, 0.12), v3(0.1, 0.8, 0.0), v3(-0.1, 0.8, 0.0)] {
            pts.push(c * q);
        }
        pts
    }

    /// How high his hips are off the ground, his lowest point on it.
    pub fn hip_height(&self) -> f32 {
        let q = self.tilt();
        self.contacts().iter().map(|p| -(q * p).y).fold(0.0f32, f32::max)
    }

    /// Hand `k`'s target in the figure's own space (feet at the origin, before he is tipped),
    /// as `render::Gait::hands` wants it, with his hips `hip` off the ground.
    pub fn hand_local(&self, k: usize, hip: f32) -> V3 {
        self.tilt().inverse() * (self.hands[k] - v3(0.0, hip, 0.0)) + v3(0.0, HIP_Y, 0.0)
    }

    /// How much of where his hips are is better left to the feet as `pose_human` stands a man
    /// (1 when he is upright on his feet or a knee: no tip of the trunk).
    pub fn upright(&self) -> f32 {
        (1.0 - (self.pitch.abs() + self.tip.abs()) * 7.0).clamp(0.0, 1.0)
    }
}

/// Stood in his guard, as `boxing::pose` has a fighter at rest (the knees given a little, the
/// left foot leading, the hands up), with his hips `hip` off the ground.
pub fn stand() -> Body {
    let crouch = (1.0f32 - 0.035 / 0.9).acos();
    let mut b = Body {
        pitch: 0.0,
        tip: 0.0,
        fwd: 0.0,
        lat: 0.0,
        legs: [(crouch + 0.2, crouch * 2.0 + 0.08, 0.0), (crouch - 0.16, crouch * 2.0 + 0.08, 0.0)],
        lean: 0.07,
        twist: -0.26,
        side: 0.0,
        hands: [v3(0.13, 1.34, 0.40), v3(-0.11, 1.41, 0.24)],
        hw: 1.0,
        head: (0.2, -0.04),
    };
    // (the guard's hands are in the standing figure's space: lower them by how far the knees have dropped him)
    let drop = HIP_Y - b.hip_height();
    for h in b.hands.iter_mut() {
        h.y -= drop;
    }
    b
}

/// `stand`, the hands in a guard of his own (`hands` in the standing figure's space, as
/// `boxing::pose` has them; lowered as `stand` lowers its own).
pub fn stand_with(hands: [V3; 2]) -> Body {
    let mut b = stand();
    let drop = HIP_Y - b.hip_height();
    b.hands = hands.map(|h| h - v3(0.0, drop, 0.0));
    b
}

/// On one knee (the right), the left foot planted in front, his left hand on that knee: the
/// moment between the floor and his feet.
pub fn kneel() -> Body {
    Body {
        pitch: 0.0,
        tip: 0.0,
        fwd: 0.0,
        lat: 0.0,
        legs: [(1.42, 1.52, 0.05), (-0.12, 1.5, -0.05)],
        lean: 0.32,
        twist: -0.08,
        side: 0.0,
        hands: [v3(0.14, 0.52, 0.38), v3(-0.24, 0.46, 0.08)],
        hw: 0.9,
        head: (0.0, 0.12),
    }
}

/// Halfway up: the right foot under him, pushing off the hand on his knee.
fn half_up() -> Body {
    Body { legs: [(0.95, 1.15, 0.03), (0.42, 1.25, -0.03)], lean: 0.38, twist: -0.18, hands: [v3(0.14, 0.72, 0.30), v3(-0.18, 0.88, 0.2)], hw: 0.9, head: (0.1, 0.05), ..kneel() }
}

fn b(pitch: f32, tip: f32, fwd: f32, lat: f32, legs: [(f32, f32, f32); 2], lean: f32, twist: f32, side: f32, hands: [V3; 2], hw: f32, head: (f32, f32)) -> Body {
    Body { pitch, tip, fwd, lat, legs, lean, twist, side, hands, hw, head }
}

/// The fall, key by key (seconds from the blow), ending lying where he stays.
fn down_keys(kind: FallKind) -> Vec<(f32, Ease, Body)> {
    match kind {
        FallKind::Back => vec![
            (0.0, Ease::Smooth, stand()),
            // the legs go: the knees buckle, the head is back from the blow, the hands come apart
            (0.16, Ease::Smooth, b(-0.12, 0.0, -0.08, 0.0, [(0.78, 1.35, 0.06), (0.55, 1.3, -0.06)], -0.05, -0.1, 0.0, [v3(0.3, 1.02, 0.2), v3(-0.3, 0.98, 0.1)], 0.85, (0.1, 0.35))),
            // down on his seat, the hands back to save himself
            (0.4, Ease::Drop, b(-0.5, 0.0, -0.32, 0.0, [(1.25, 1.25, 0.1), (1.05, 1.0, -0.1)], 0.22, 0.0, 0.0, [v3(0.32, 0.06, -0.34), v3(-0.32, 0.06, -0.36)], 0.9, (0.0, 0.05))),
            // and over onto his back, one knee up, arms out, the head rolled aside
            (0.82, Ease::Smooth, b(-1.42, 0.0, -0.5, 0.0, [(0.6, 1.0, 0.12), (0.22, 0.3, -0.14)], 0.0, 0.08, 0.0, [v3(0.62, 0.05, -0.42), v3(-0.6, 0.05, -0.2)], 0.7, (0.55, 0.0))),
        ],
        FallKind::Front => vec![
            (0.0, Ease::Smooth, stand()),
            // folded over it, both hands to the belly, the knees going
            (0.2, Ease::Smooth, b(0.06, 0.0, 0.0, 0.0, [(0.8, 1.35, 0.06), (0.52, 1.28, -0.06)], 0.62, 0.05, 0.0, [v3(0.08, 0.82, 0.26), v3(-0.06, 0.78, 0.24)], 1.0, (0.0, -0.35))),
            // down on both knees, a hand out to the ground
            (0.48, Ease::Drop, b(0.04, 0.0, -0.04, 0.0, [(0.04, 1.58, 0.08), (0.0, 1.58, -0.08)], 0.85, 0.05, 0.0, [v3(0.22, 0.05, 0.48), v3(-0.06, 0.5, 0.24)], 1.0, (0.0, -0.3))),
            // onto his hands, the head hanging
            (0.85, Ease::Smooth, b(0.06, 0.0, -0.05, 0.0, [(0.22, 1.8, 0.1), (0.18, 1.82, -0.1)], 1.18, 0.0, 0.0, [v3(0.22, 0.04, 0.5), v3(-0.2, 0.04, 0.46)], 1.0, (0.0, -0.5))),
        ],
        FallKind::Side(left) => {
            // (made for a fall to his left)
            let keys = vec![
                (0.0, Ease::Smooth, stand()),
                // the legs go under him and he goes over with the blow, a hand out
                (0.16, Ease::Smooth, b(0.0, 0.12, 0.0, 0.1, [(0.6, 1.2, 0.12), (0.42, 1.05, -0.04)], 0.12, -0.25, 0.15, [v3(0.45, 0.85, 0.2), v3(-0.14, 1.05, 0.26)], 0.9, (0.5, -0.1))),
                // down on that knee, the hand on the ground, the other on his knee
                (0.42, Ease::Drop, b(0.0, 0.14, 0.0, 0.22, [(-0.05, 1.52, 0.1), (1.3, 1.4, -0.05)], 0.38, -0.15, 0.2, [v3(0.46, 0.05, 0.14), v3(-0.12, 0.5, 0.42)], 1.0, (0.2, -0.4))),
                // and down onto his hip, propped on the hand, the head down
                (1.0, Ease::Smooth, b(-0.12, 0.42, 0.0, 0.32, [(0.95, 1.7, 0.28), (1.15, 1.8, -0.1)], 0.25, -0.1, 0.32, [v3(0.5, 0.04, 0.02), v3(-0.08, 0.38, 0.4)], 1.0, (0.1, -0.45))),
            ];
            if left {
                keys
            } else {
                keys.into_iter().map(|(t, e, b)| (t, e, b.mirror())).collect()
            }
        }
    }
}

/// Getting up from where he lies (progress 0..1 over `GET_UP`), ending on one knee.
fn up_keys(kind: FallKind) -> Vec<(f32, Ease, Body)> {
    match kind {
        FallKind::Back => vec![
            // sat up, a hand behind him, the left foot drawn in
            (0.42, Ease::Smooth, b(-0.42, 0.0, -0.45, 0.0, [(1.45, 2.1, 0.12), (0.95, 0.85, -0.1)], 0.55, 0.0, 0.0, [v3(0.16, 0.48, 0.28), v3(-0.3, 0.05, -0.3)], 0.9, (0.0, 0.0))),
            // forward over his feet, the right knee under him, a hand on the ground
            (0.75, Ease::Smooth, b(0.08, 0.0, -0.25, 0.0, [(1.4, 1.7, 0.05), (0.35, 1.9, -0.08)], 0.6, -0.05, 0.0, [v3(0.14, 0.5, 0.4), v3(-0.3, 0.05, 0.18)], 0.9, (0.0, -0.05))),
            (1.0, Ease::Smooth, Body { fwd: -0.18, ..kneel() }),
        ],
        FallKind::Front => vec![
            // back off his hands onto his knees
            (0.38, Ease::Smooth, b(0.03, 0.0, -0.05, 0.0, [(0.02, 1.6, 0.08), (0.0, 1.6, -0.08)], 0.55, 0.0, 0.0, [v3(0.22, 0.05, 0.45), v3(-0.1, 0.5, 0.2)], 1.0, (0.0, -0.1))),
            // the left foot comes up in front
            (0.7, Ease::Smooth, b(0.0, 0.0, -0.05, 0.0, [(1.0, 1.9, 0.05), (-0.05, 1.55, -0.06)], 0.45, -0.04, 0.0, [v3(0.16, 0.45, 0.42), v3(-0.2, 0.45, 0.1)], 0.95, (0.0, 0.0))),
            (1.0, Ease::Smooth, Body { fwd: -0.05, ..kneel() }),
        ],
        FallKind::Side(left) => {
            // (the knee he went down on is the one he kneels on: for a fall to his left, the left)
            let keys = vec![
                // up off his hip onto the knee, still on the hand
                (0.45, Ease::Smooth, b(0.0, 0.12, 0.0, 0.24, [(-0.05, 1.52, 0.1), (1.3, 1.45, -0.05)], 0.4, -0.12, 0.15, [v3(0.46, 0.05, 0.16), v3(-0.12, 0.5, 0.42)], 1.0, (0.1, -0.2))),
                (1.0, Ease::Smooth, Body { lat: 0.18, ..kneel().mirror() }),
            ];
            if left {
                keys
            } else {
                keys.into_iter().map(|(t, e, b)| (t, e, b.mirror())).collect()
            }
        }
    }
}

/// Getting from one knee to his feet (`boxing::RISE`, progress 0..1), for a fall `kind` (which
/// knee he is on).
pub fn rise_body(kind: Option<FallKind>, r: f32) -> Body {
    let flip = matches!(kind, Some(FallKind::Side(true)));
    let keys = [(0.0, Ease::Smooth, kneel()), (0.55, Ease::Smooth, half_up()), (1.0, Ease::Smooth, stand())];
    let b = sample(&keys, r);
    if flip {
        // he knelt on his left knee: the right foot is the one in front, and comes back as he rises
        let m = b.mirror();
        let w = smooth01((r - 0.45) / 0.55);
        m.mix(&b, w)
    } else {
        b
    }
}

fn sample(keys: &[(f32, Ease, Body)], t: f32) -> Body {
    if t <= keys[0].0 {
        return keys[0].2;
    }
    for w in keys.windows(2) {
        let (t0, _, a) = &w[0];
        let (t1, e, b) = &w[1];
        if t <= *t1 {
            let u = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
            let u = match e {
                Ease::Smooth => smooth01(u),
                Ease::Drop => u * u,
            };
            return a.mix(b, u);
        }
    }
    keys[keys.len() - 1].2
}

/// A knockdown being played (`Ragdoll::script`).
#[derive(Clone, Copy, Debug)]
pub struct Fall {
    pub kind: FallKind,
    /// Where his hips were over the ground when the blow landed, which way he faced, and the
    /// way the blow sent him (a unit vector on the ground).
    pub x: f32,
    pub z: f32,
    pub heading: f32,
    pub dir: (f32, f32),
    /// Seconds since he was hit.
    pub age: f32,
    /// What walls have pushed his hips back by.
    pub push: (f32, f32),
    /// How far the blow carries his hips, all told.
    pub slide: f32,
}

impl Fall {
    /// A fall of `kind` from where he stands, the blow going along `(dx, dz)`; his hips are
    /// carried at least `clear` metres (off the man who hit him, so as not to land on him).
    pub fn new(kind: FallKind, x: f32, z: f32, heading: f32, dx: f32, dz: f32, clear: f32) -> Fall {
        let d = dx.hypot(dz);
        let dir = if d > 1e-4 { (dx / d, dz / d) } else { (-heading.sin(), -heading.cos()) };
        // (the front fall's hips sit back a little on his heels: that is towards the blow)
        let slide = slide_for(kind).max(clear + if kind == FallKind::Front { 0.05 } else { 0.0 }).min(1.2);
        Fall { kind, x, z, heading, dir, age: 0.0, push: (0.0, 0.0), slide }
    }

    /// The figure, `left` seconds before he may be up off the floor.
    pub fn body(&self, left: f32) -> Body {
        self.body_from(left, None)
    }

    /// `body`, going down from `from` (his guard as he stood when the blow came: an officer's
    /// with his truncheon, `truncheons::floored_from`) rather than the boxer's (`stand`).
    pub fn body_from(&self, left: f32, from: Option<&Body>) -> Body {
        let mut keys = down_keys(self.kind);
        if let Some(b) = from {
            keys[0].2 = *b;
        }
        let mut d = sample(&keys, self.age);
        // lying there: he breathes, hard
        let lying = smooth01((self.age - FALL) / 0.4);
        d.lean += 0.025 * lying * (self.age * 2.6).sin();
        d.head.1 += 0.03 * lying * (self.age * 2.6 + 0.6).sin();
        let g = 1.0 - (left / GET_UP).clamp(0.0, 1.0);
        if g <= 0.0 {
            return d;
        }
        let mut keys = vec![(0.0, Ease::Smooth, d)];
        keys.extend(up_keys(self.kind));
        sample(&keys, g)
    }

    /// How far along the blow's way his hips have gone: with the rule `planted` he goes over
    /// his planted feet first and is carried off them as they go (eased in from `CARRY.0`
    /// seconds, all of it by `CARRY.1`); off, fastest at the blow's own frame, the whole of
    /// him sliding off upright before his knees had gone.
    fn slide(&self) -> f32 {
        if crate::compare::on(crate::compare::Rule::Planted) {
            return self.slide * smooth01(((self.age - CARRY.0) / (CARRY.1 - CARRY.0)).clamp(0.0, 1.0));
        }
        self.slide * (1.0 - (-(self.age / FALL) * 3.2).exp())
    }

    /// Where his hips are over the ground (`body` given), not yet lifted off it.
    pub fn hips_at(&self, body: &Body) -> (f32, f32) {
        let (s, c) = (self.heading.sin(), self.heading.cos());
        let k = self.slide();
        // (his own frame: +x his left is (cos, -sin), +z ahead is (sin, cos))
        (self.x + self.dir.0 * k + body.lat * c + body.fwd * s + self.push.0, self.z + self.dir.1 * k - body.lat * s + body.fwd * c + self.push.1)
    }

    /// His whole turn in the world: the heading, then the trunk's tip.
    pub fn turn(&self, body: &Body) -> UnitQuaternion<f32> {
        rot_y(self.heading) * body.tilt()
    }

    /// The ragdoll's eight points (shoulders, hips, hands, feet) where the pose has them, on
    /// ground at height `gy` under his hips.
    pub fn points(&self, body: &Body, gy: f32) -> [V3; 8] {
        let (hx, hz) = self.hips_at(body);
        let hip_h = body.hip_height();
        let at = v3(hx, gy + hip_h, hz);
        let q = self.turn(body);
        // (the shoulders without the chest's twist or sideways lean: the ragdoll's heading is the
        // way he faces, so that when he is let go he stands facing the way he knelt)
        let c = rot_x(body.lean);
        let root = at - q * v3(0.0, HIP_Y, 0.0);
        let hand = |k: usize| root + q * body.hand_local(k, hip_h);
        let foot = |k: usize| at + q * body.leg(k).1;
        [at + q * (c * v3(0.30, 0.63, 0.0)), at + q * (c * v3(-0.30, 0.63, 0.0)), at + q * v3(0.13, 0.0, 0.0), at + q * v3(-0.13, 0.0, 0.0), hand(0), hand(1), foot(0), foot(1)]
    }
}

/// Which way a blow travelling `(lx, lz)` in his own frame (x his left, z ahead) sends a man
/// down, for the kind of blow it was (`body`: to the body; `round`: round the side, a hook).
pub fn kind_for(lx: f32, lz: f32, body: bool, round: bool) -> FallKind {
    if lz > 0.45 || body {
        FallKind::Front
    } else if round || lx.abs() > (-lz).max(0.0) * 1.2 {
        FallKind::Side(lx >= 0.0)
    } else {
        FallKind::Back
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all() -> [FallKind; 4] {
        [FallKind::Back, FallKind::Front, FallKind::Side(true), FallKind::Side(false)]
    }

    /// He starts from his guard as `boxing::pose` has it and ends each fall low on the ground,
    /// never under it, never jumping from one frame to the next.
    #[test]
    fn every_fall_starts_stood_and_ends_on_the_floor_without_a_jump() {
        for kind in all() {
            let f = Fall::new(kind, 0.0, 0.0, 0.7, 0.0, -1.0, 0.0);
            let first = f.body(9.0);
            assert!((first.hip_height() - stand().hip_height()).abs() < 1e-4);
            let mut last = f.points(&first, 0.0);
            let mut g = f;
            let mut low: f32 = 9.0;
            for i in 1..=180 {
                g.age = i as f32 / 60.0;
                let b = g.body(9.0);
                let p = g.points(&b, 0.0);
                for k in 0..8 {
                    let step = (p[k] - last[k]).norm();
                    // (a hand thrown out to save himself may go quicker than the body)
                    assert!(step < if k == 4 || k == 5 { 0.25 } else { 0.16 }, "{kind:?} at {:.2}s: point {k} jumped {step:.3} m", g.age);
                    assert!(p[k].y > -0.08, "{kind:?} at {:.2}s: point {k} under the ground at {:.2}", g.age, p[k].y);
                }
                low = low.min(b.hip_height());
                last = p;
            }
            assert!(low < 0.62, "{kind:?}: his hips are still {low:.2} m up");
        }
    }

    /// Getting up runs on from where he lies to one knee, and the rise from there to his guard,
    /// with no jump between: the floor's last pose is the rise's first.
    #[test]
    fn getting_up_runs_from_the_floor_to_a_knee_to_his_feet() {
        for kind in all() {
            let mut f = Fall::new(kind, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0);
            f.age = 4.0;
            let mut last = f.body(GET_UP + 0.1);
            for i in 0..=60 {
                let b = f.body(GET_UP * (1.0 - i as f32 / 60.0));
                assert!((b.hip_height() - last.hip_height()).abs() < 0.06, "{kind:?}: the hips jump getting up");
                last = b;
            }
            let k = rise_body(Some(kind), 0.0);
            assert!((k.hip_height() - last.hip_height()).abs() < 0.01 && (k.lean - last.lean).abs() < 0.01, "{kind:?}: the rise starts where the floor ended");
            for k in 0..2 {
                assert!((rise_body(Some(kind), 0.0).hands[k] - last.hands[k]).norm() < 0.01, "{kind:?}: hand {k}");
            }
            let up = rise_body(Some(kind), 1.0);
            assert!((up.hip_height() - stand().hip_height()).abs() < 1e-4);
            // and he faces the way he knelt: the ragdoll's points give it
            let p = f.points(&last, 0.0);
            let left = p[0] - p[1];
            assert!(left.y.abs() < 0.05, "{kind:?}: the shoulders are level as he is let go");
        }
    }

    #[test]
    fn the_blow_decides_the_fall() {
        assert_eq!(kind_for(0.0, -1.0, false, false), FallKind::Back);
        assert_eq!(kind_for(0.0, -1.0, true, false), FallKind::Front);
        assert_eq!(kind_for(0.9, -0.3, false, true), FallKind::Side(true));
        assert_eq!(kind_for(-0.9, -0.3, false, false), FallKind::Side(false));
        assert_eq!(kind_for(0.0, 1.0, false, false), FallKind::Front);
    }
}
