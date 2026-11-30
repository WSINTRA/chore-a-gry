//! Pose blending: how one pose becomes the next without jumping. Everything here works on the
//! nodes of a posed figure (`HumanGfx`'s joints) or on plain numbers, so it serves any of the
//! posing code (`people.rs`, `moves.rs`):
//!
//! - **Easing** (`Ease`, `ease`): ease-in-out, ease-out, and a settle that overshoots a little and
//!   comes back, for a body arriving in a pose.
//! - **`Tween`**: a weight (or any number) taken from where it is to where it is wanted over a
//!   time, eased; a new aim part way starts a new blend from where it has got to, over the time
//!   the distance left needs. `lag` gives the same blend started a little later, so one part of
//!   the body can lead and another follow (the legs before the trunk before the arms).
//! - **`spring`**: a critically damped spring, for a number that follows a target that moves
//!   (speed, aim): it starts and stops without a kink in its rate.
//! - **`Mask`**: groups of joints (root, lower body, upper body, head), so a blend can take only
//!   some of the figure: the arms gesturing while the legs walk.
//! - **`PoseBuf`** and **`Crossfade`**: a pose captured from the figure and faded out over what is
//!   posed now, on a mask.
//! - **`Inertia`**: inertialization. After all the posing of a frame, each joint is compared with
//!   where its motion was heading; where one jumps (a pose switched in one frame, an
//!   interrupted move) the figure goes on from where it was and the difference dies away over a
//!   short time, eased, every joint together. Joints doing a deliberately fast move (a punch, a
//!   roll) are left sharp. A blend is an event: it starts at a jump and is over in at most 0.42 s
//!   (0.75 s out of a ragdoll); between blends the figure is drawn exactly as posed. A figure
//!   plainly standing, walking or running is not watched for jumps at all (`Settle::watch`): its
//!   gait is drawn as it is. On foot the root's place is taken from where the simulation has him
//!   (`Settle::at`), so that his travel is never blended: he is drawn where he is. (Set down
//!   somewhere else within reach while he is watched, into a seat from a door, that is a jump
//!   of his root like any other.)
//! - **The switch** (`on`, `set_on`): off, there is no blending at all: tweens arrive at once
//!   and nothing is inertialized (`?blend=0`, the command `blend`).
//! - **`SnapMeter`**: the measure of what is left: each major joint's turn in one frame (scaled
//!   to 60 frames a second), the worst, and the frames over the threshold.
//! - **`Drift`**: the measure of what the blending must never do: how far the player on foot is
//!   drawn from where the simulation has him, how far off its heading, and how near the edge of
//!   the screen he has been.
use crate::gfx::{Scene, H};
use crate::math::V3;
use nalgebra::UnitQuaternion;

type Q = UnitQuaternion<f32>;

thread_local! {
    /// The switch (the module's notes): the blending is on unless it has been turned off.
    static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether the blending is on (it is, unless `set_on(false)`).
pub(crate) fn on() -> bool {
    !OFF.with(|o| o.get())
}

/// Turns all of the blending on or off: off, every pose is drawn as it is posed.
pub(crate) fn set_on(on: bool) {
    OFF.with(|o| o.set(!on));
}

/// Easing curves over 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Ease {
    Linear,
    /// Smootherstep: no kink in the rate or its change at either end.
    InOut,
    /// Quick away, eased in at the end.
    Out,
    /// Eased away from the start, quick at the end.
    In,
    /// Eased in and out to `1 + overshoot` at 70 % of the time, then settling back to 1.
    Settle(f32),
}

/// Smootherstep of `u` over 0..1.
pub(crate) fn smoother(u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    u * u * u * (u * (u * 6.0 - 15.0) + 10.0)
}

/// Where an easing curve is at `u` (clamped to 0..1).
pub(crate) fn ease(e: Ease, u: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    match e {
        Ease::Linear => u,
        Ease::InOut => smoother(u),
        Ease::Out => 1.0 - (1.0 - u).powi(3),
        Ease::In => u * u * u,
        Ease::Settle(o) => {
            const PEAK: f32 = 0.7;
            if u < PEAK {
                (1.0 + o) * smoother(u / PEAK)
            } else {
                1.0 + o * (1.0 - smoother((u - PEAK) / (1.0 - PEAK)))
            }
        }
    }
}

/// A number blended to where it is wanted over a time, eased (see the module's notes).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tween {
    from: f32,
    to: f32,
    /// seconds into the present blend, and how long it is
    t: f32,
    dur: f32,
    ease: Ease,
}

impl Tween {
    /// Resting at `v`.
    pub(crate) const fn at(v: f32) -> Tween {
        Tween { from: v, to: v, t: 0.0, dur: 0.0, ease: Ease::InOut }
    }

    /// Where it is now.
    pub(crate) fn value(&self) -> f32 {
        self.from + (self.to - self.from) * ease(self.ease, self.progress())
    }

    /// How far through the present blend, 0..1 (1 at rest).
    pub(crate) fn progress(&self) -> f32 {
        if self.dur <= 0.0 {
            1.0
        } else {
            (self.t / self.dur).clamp(0.0, 1.0)
        }
    }

    /// Where it is going.
    pub(crate) fn target(&self) -> f32 {
        self.to
    }

    /// Where it came from at the start of this blend.
    pub(crate) fn source(&self) -> f32 {
        self.from
    }

    /// Still moving.
    pub(crate) fn busy(&self) -> bool {
        self.progress() < 1.0
    }

    /// The blend as it would be started `delay` (a share of its time, 0..1) later and over the
    /// rest of the time: a part that follows the one that leads.
    pub(crate) fn lag(&self, delay: f32) -> f32 {
        let u = ((self.progress() - delay) / (1.0 - delay).max(1e-3)).clamp(0.0, 1.0);
        self.from + (self.to - self.from) * ease(self.ease, u)
    }

    /// Heads for `to`: `dur` is the time for a whole `span` (a turn from 0 to 1 for a weight); a
    /// new aim starts a new blend from where it is, over the share of `dur` the distance needs
    /// (at least a third of it). Steps the clock by `dt` and returns where it is.
    pub(crate) fn go(&mut self, to: f32, dur: f32, span: f32, e: Ease, dt: f32) -> f32 {
        if !on() {
            // (the blending is off: there at once)
            *self = Tween::at(to);
            return to;
        }
        if (to - self.to).abs() > 1e-5 {
            let now = self.value();
            let part = ((to - now).abs() / span.max(1e-5)).clamp(0.34, 1.0);
            *self = Tween { from: now, to, t: 0.0, dur: dur * part, ease: e };
        }
        self.t = (self.t + dt).min(self.dur.max(0.0) + 1.0);
        self.value()
    }
}

impl Default for Tween {
    fn default() -> Self {
        Tween::at(0.0)
    }
}

/// One step of a critically damped spring taking `x` (moving at `v`) to `target`; `omega` is
/// its stiffness (it is most of the way there in about `4 / omega` seconds, and never
/// overshoots). Exact for a target that holds still over the step.
pub(crate) fn spring(x: &mut f32, v: &mut f32, target: f32, omega: f32, dt: f32) {
    let y = *x - target;
    let j = *v + omega * y;
    let e = (-omega * dt).exp();
    *x = target + (y + j * dt) * e;
    *v = (*v - omega * j * dt) * e;
}

/// Groups of joints a blend may be kept to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) struct Mask(pub(crate) u8);

impl Mask {
    pub(crate) const NONE: Mask = Mask(0);
    /// The figure's root: where it stands and which way it faces.
    pub(crate) const ROOT: Mask = Mask(1);
    /// The pelvis and the legs.
    pub(crate) const LOWER: Mask = Mask(2);
    /// The back, collarbones, arms and hands.
    pub(crate) const UPPER: Mask = Mask(4);
    pub(crate) const HEAD: Mask = Mask(8);
    pub(crate) const ALL: Mask = Mask(15);

    pub(crate) fn has(self, m: Mask) -> bool {
        self.0 & m.0 != 0
    }
}

impl std::ops::BitOr for Mask {
    type Output = Mask;
    fn bitor(self, o: Mask) -> Mask {
        Mask(self.0 | o.0)
    }
}

/// A joint of a figure as the blending sees it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Joint {
    pub(crate) h: H,
    pub(crate) group: Mask,
    pub(crate) name: &'static str,
    /// Counted by the snap measure (the feet, toes, collarbones and the hand are not).
    pub(crate) major: bool,
    /// Hangs from the figure's root (its place is in the root's space).
    pub(crate) on_root: bool,
}

/// A figure's pose: each joint's turn and place in its parent, as the scene has them.
#[derive(Clone, Debug, Default)]
pub(crate) struct PoseBuf {
    pub(crate) rot: Vec<Q>,
    pub(crate) pos: Vec<V3>,
}

impl PoseBuf {
    pub(crate) fn capture(scene: &Scene, joints: &[Joint]) -> PoseBuf {
        let mut b = PoseBuf { rot: Vec::with_capacity(joints.len()), pos: Vec::with_capacity(joints.len()) };
        for j in joints {
            let (p, q) = scene.get(j.h).map_or((V3::zeros(), Q::identity()), |n| (n.pos, n.rot));
            b.rot.push(q);
            b.pos.push(p);
        }
        b
    }

    /// Lays this pose over what the scene has by `w` (1: all this), on the joints in `mask`.
    pub(crate) fn lay(&self, scene: &mut Scene, joints: &[Joint], w: f32, mask: Mask) {
        if w <= 1e-4 {
            return;
        }
        for (i, j) in joints.iter().enumerate().filter(|(_, j)| mask.has(j.group)) {
            let Some(n) = scene.get(j.h) else { continue };
            let (p, q) = (n.pos + (self.pos[i] - n.pos) * w, slerp(n.rot, self.rot[i], w));
            scene.node(j.h).set_position(p).set_rotation(q);
        }
    }
}

/// The short way from `a` to `b` by `t`.
pub(crate) fn slerp(a: Q, b: Q, t: f32) -> Q {
    if t <= 1e-4 {
        a
    } else if t >= 1.0 - 1e-4 {
        b
    } else {
        a.try_slerp(&b, t, 1e-6).unwrap_or(b)
    }
}

/// A pose captured when something was cut short, faded out over what is posed after it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Crossfade {
    from: PoseBuf,
    mask: Mask,
    fade: Option<Tween>,
}

impl Crossfade {
    /// Takes the figure's pose as it is now, to fade from over `dur` seconds on `mask`.
    pub(crate) fn start(&mut self, scene: &Scene, joints: &[Joint], dur: f32, mask: Mask) {
        self.from = PoseBuf::capture(scene, joints);
        self.mask = mask;
        let mut t = Tween::at(1.0);
        t.go(0.0, dur, 1.0, Ease::InOut, 0.0);
        self.fade = Some(t);
    }

    /// Lays what is left of the captured pose over the pose of this frame (call after posing).
    pub(crate) fn apply(&mut self, scene: &mut Scene, joints: &[Joint], dt: f32) {
        let Some(f) = self.fade.as_mut() else { return };
        let w = f.go(0.0, 0.0, 1.0, Ease::InOut, dt);
        if !f.busy() || self.from.rot.len() != joints.len() {
            self.fade = None;
            return;
        }
        self.from.lay(scene, joints, w, self.mask);
    }

    pub(crate) fn active(&self) -> bool {
        self.fade.is_some()
    }
}

/// A turn as a vector: its axis times its angle.
fn log(q: Q) -> V3 {
    q.scaled_axis()
}

fn exp(v: V3) -> Q {
    Q::from_scaled_axis(v)
}

/// The turn `b` is from `a` (`b = d * a`) the short way round.
fn delta(a: Q, b: Q) -> Q {
    let d = b * a.inverse();
    if d.w < 0.0 {
        Q::new_unchecked(-d.into_inner())
    } else {
        d
    }
}

/// What a joint is doing, frame to frame, for `Inertia`.
#[derive(Clone, Copy, Debug)]
struct Chan {
    /// the pose asked for last frame, and how it turned (and moved) from the frame before
    tgt: Q,
    tgt_v: Q,
    tgt_p: V3,
    tgt_pv: V3,
    /// what was drawn last frame, and how it turned from the frame before
    out: Q,
    out_v: Q,
    out_p: V3,
    /// the difference being taken out: from what is asked, at the start of it
    off: V3,
    off_p: V3,
    /// it jumped last frame: its motion then was the jump itself, so this frame only measures
    /// its motion again
    jumped: bool,
}

impl Chan {
    fn new(q: Q, p: V3) -> Chan {
        Chan { tgt: q, tgt_v: Q::identity(), tgt_p: p, tgt_pv: V3::zeros(), out: q, out_v: Q::identity(), out_p: p, off: V3::zeros(), off_p: V3::zeros(), jumped: false }
    }
}

/// A turn that jumps this far (radians) off where its motion was going in one frame starts an
/// inertial blend; a root that jumps this far (metres), likewise.
pub(crate) const JUMP: f32 = 0.12;
pub(crate) const JUMP_M: f32 = 0.03;
/// Further than this in a frame is a move to somewhere else (`tp`, a new seat): no blend.
const TELEPORT: f32 = 1.2;
/// The blend's time: the biggest difference to take out at this rate (radians and metres a
/// second), within these bounds.
const RATE: f32 = 5.0;
const RATE_M: f32 = 1.4;
const DUR: (f32, f32) = (0.12, 0.42);
/// The most a joint not moving fast on purpose turns in a frame at 60 frames a second while a
/// blend is under way, radians (22 degrees): the guard against a blend's difference and the pose
/// under it adding up to a turn quicker than a body makes. Outside a blend nothing is held.
const MAX_TURN: f32 = 0.384;

/// How a figure was framed: its root in a vehicle's frame (`Gait::frame`), or in the world.
pub(crate) type Frame = Option<(V3, Q)>;

/// Inertialization of a figure (see the module's notes). Kept with the figure; `settle` is
/// called once a frame after all its posing.
#[derive(Clone, Debug, Default)]
pub(crate) struct Inertia {
    chans: Vec<Chan>,
    /// seconds into the present blend, and its length (0: none)
    t: f32,
    dur: f32,
    /// the clock at the last `settle`, the step it took, and the frame the root was in
    last: f32,
    step: f32,
    frame: Frame,
    /// where the simulation had the figure then (`Settle::at`), and how far it had gone in that
    /// step (`None`: not known yet)
    at: Option<V3>,
    at_v: Option<V3>,
    /// the figure was last drawn as a ragdoll: blend out of that pose (`after_ragdoll`), from
    /// where it lay (the frame its body made on the ground, in the world)
    from_rag: bool,
    lying: Option<(V3, Q)>,
    /// blends started so far (for the tests and the harness)
    pub(crate) blends: u32,
    /// the joint that started the last blend
    pub(crate) cause: &'static str,
    /// joint-frames held to `MAX_TURN` so far
    pub(crate) held: u32,
}

/// What `settle` is told about this frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Settle {
    /// the renderer's clock now, and the frame's step
    pub(crate) now: f32,
    pub(crate) dt: f32,
    /// the joints moving fast on purpose: they start no blend and are left sharp
    pub(crate) fast: Mask,
    /// start a blend now whatever the joints do (an interrupt the caller knows of)
    pub(crate) force: bool,
    /// the root's frame (a vehicle's) this frame
    pub(crate) frame: Frame,
    /// where the simulation has the figure (its feet): out of a vehicle the root's place is
    /// taken from here, so that the figure's own travel is nothing to blend
    pub(crate) at: V3,
    /// look for jumps this frame (not while it plainly stands, walks or runs: a gait's own quick
    /// joints are not jumps, and a blend may only start at something that happened)
    pub(crate) watch: bool,
}

/// A turn `q` made over one step, as it would be over `r` steps.
fn scaled(q: Q, r: f32) -> Q {
    if (r - 1.0).abs() < 1e-3 {
        q
    } else {
        exp(log(q) * r)
    }
}

impl Inertia {
    /// Forget everything: the next frame is drawn as posed.
    pub(crate) fn reset(&mut self) {
        self.chans.clear();
        self.dur = 0.0;
        self.from_rag = false;
        self.lying = None;
        self.at = None;
        self.at_v = None;
    }

    /// A blend is under way.
    pub(crate) fn blending(&self) -> bool {
        self.dur > 0.0 && self.t < self.dur
    }

    /// The figure has just been drawn as a ragdoll (root at the world's origin, the parts on it
    /// in the world): keep that pose, so that the first frame drawn standing again blends out of
    /// it rather than jumping. `lying`: where a root would be that had the body as it lies (in
    /// the world: under its feet, turned as its trunk is). The blend out begins with the root
    /// there and brings it upright, so that the figure comes up as one piece, each limb keeping
    /// its turn against the trunk (blended one by one about a root already upright the parts
    /// went through poses no body has: the hips up before the legs were under them).
    pub(crate) fn after_ragdoll(&mut self, scene: &Scene, joints: &[Joint], now: f32, lying: (V3, Q)) {
        let b = PoseBuf::capture(scene, joints);
        self.chans = b.rot.iter().zip(&b.pos).map(|(q, p)| Chan::new(*q, *p)).collect();
        self.from_rag = true;
        self.lying = Some(lying);
        self.frame = None;
        self.at = None;
        self.last = now;
        self.dur = 0.0;
    }

    /// After all of this frame's posing: takes out what jumped, and writes the joints back.
    pub(crate) fn settle(&mut self, scene: &mut Scene, joints: &[Joint], root: H, s: Settle) {
        let dt = s.dt.max(1e-4);
        let gap = s.now - self.last > dt * 2.5 + 1e-3 || s.now < self.last;
        self.last = s.now;
        // (frames are not all as long: what a joint did over the last step is what it would do
        // over this one in proportion, and a longer step may take it further off that)
        let r_step = if self.step > 0.0 { (dt / self.step).clamp(0.25, 4.0) } else { 1.0 };
        let slack = (dt * 60.0).max(1.0);
        self.step = dt;
        // the root in its frame's space: in a vehicle that is the vehicle, else from where the
        // simulation has him (`at`: the world's axes)
        let (at_was, at) = (self.at.unwrap_or(s.at), s.at);
        self.at = Some(at);
        let local = |f: Frame, at: V3, p: V3, q: Q| match f {
            Some((o, fq)) => (fq.inverse() * (p - o), fq.inverse() * q),
            None => (p - at, q),
        };
        let world = |f: Frame, at: V3, p: V3, q: Q| match f {
            Some((o, fq)) => (o + fq * p, fq * q),
            None => (p + at, q),
        };
        let frame = s.frame;
        let out = move |p: V3, q: Q| world(frame, at, p, q);
        let now: Vec<(V3, Q)> = joints
            .iter()
            .map(|j| {
                let (p, q) = scene.get(j.h).map_or((V3::zeros(), Q::identity()), |n| (n.pos, n.rot));
                if j.h == root {
                    local(s.frame, at, p, q)
                } else {
                    (p, q)
                }
            })
            .collect();
        let rooted = joints.iter().position(|j| j.h == root);
        if self.from_rag && self.chans.len() == joints.len() {
            // out of a ragdoll: the root from where the body lay (`after_ragdoll`), and what hung
            // from the ragdoll's root (at the origin, unscaled) carried into that root's space
            self.from_rag = false;
            if let Some(r) = rooted.and_then(|r| scene.get(joints[r].h)) {
                let rs = r.scale.x.max(1e-3);
                let (lp, lq) = self.lying.take().unwrap_or((r.pos, r.rot));
                for (i, j) in joints.iter().enumerate() {
                    let c = &mut self.chans[i];
                    if j.h == root {
                        *c = Chan::new(now[i].1, now[i].0);
                        (c.out_p, c.out) = local(s.frame, at, lp, lq);
                    } else if j.on_root {
                        c.out = lq.inverse() * c.out;
                        c.out_p = lq.inverse() * (c.out_p - lp) / rs;
                    }
                    c.out_v = Q::identity();
                    c.tgt = now[i].1;
                    c.tgt_p = now[i].0;
                    c.tgt_v = Q::identity();
                    c.tgt_pv = V3::zeros();
                }
                self.start(&now, joints, s.fast, 0.75, 1.0);
                self.frame = s.frame;
                self.at_v = None;
                self.write(scene, joints, root, &now, &s, &out);
                return;
            }
        }
        if gap || self.chans.len() != joints.len() {
            self.chans = now.iter().map(|(p, q)| Chan::new(*q, *p)).collect();
            self.frame = s.frame;
            self.dur = 0.0;
            self.step = 0.0;
            self.at_v = None;
            return;
        }
        // the root's frame came or went (into a seat, out of one): carry what is kept of the
        // root into the new space, through the world
        if self.frame.is_some() != s.frame.is_some() {
            if let Some(r) = rooted {
                let (was, is) = (self.frame, s.frame);
                let c = &mut self.chans[r];
                let conv = |p: V3, q: Q| {
                    let (p, q) = world(was, at_was, p, q);
                    local(is, at, p, q)
                };
                (c.out_p, c.out) = conv(c.out_p, c.out);
                (c.tgt_p, c.tgt) = conv(c.tgt_p, c.tgt);
                c.tgt_v = Q::identity();
                c.out_v = Q::identity();
                c.tgt_pv = V3::zeros();
            }
            self.at_v = None;
        } else if s.frame.is_none() {
            // on his feet: how far the simulation has moved him is his travel, nothing to blend,
            // unless he is watched and it has set him down off the way he was going (into a seat
            // from beside it): then that is a jump of his root, from where he was drawn
            let travel = at - at_was;
            let hop = self.at_v.map_or(V3::zeros(), |v| travel - v * r_step);
            if s.watch && hop.norm() > JUMP_M * slack {
                if let Some(r) = rooted {
                    self.chans[r].tgt_p -= hop;
                    self.chans[r].out_p -= hop;
                }
                self.at_v = Some(travel - hop);
            } else {
                self.at_v = Some(travel);
            }
        } else {
            self.at_v = None;
        }
        self.frame = s.frame;
        // somewhere else altogether: start again there
        if let Some(r) = rooted {
            if (now[r].0 - (self.chans[r].tgt_p + self.chans[r].tgt_pv * r_step)).norm() > TELEPORT {
                self.chans = now.iter().map(|(p, q)| Chan::new(*q, *p)).collect();
                self.dur = 0.0;
                return;
            }
        }
        // did anything jump off the way it was going? (a joint that jumped last frame is only
        // measured this one; a figure not watched is not looked at)
        let mut jump = s.force;
        let mut jumped = vec![false; joints.len()];
        for (i, j) in joints.iter().enumerate().filter(|_| s.watch) {
            let c = &self.chans[i];
            if s.fast.has(j.group) || c.jumped {
                continue;
            }
            let want = scaled(c.tgt_v, r_step) * c.tgt;
            let off = if want.angle_to(&now[i].1) > JUMP * slack {
                Some(j.name)
            } else if j.h == root && (now[i].0 - (c.tgt_p + c.tgt_pv * r_step)).norm() > JUMP_M * slack {
                Some("root_at")
            } else {
                None
            };
            if let Some(name) = off {
                if !jump {
                    self.cause = name;
                }
                jump = true;
                jumped[i] = true;
            }
        }
        if jump {
            self.start(&now, joints, s.fast, 0.0, r_step);
        }
        // how the motion asked for is going now (not the jump itself: that is taken as no motion
        // until the next frame measures it)
        for (i, c) in self.chans.iter_mut().enumerate() {
            c.jumped = jumped[i];
            if jumped[i] {
                c.tgt_v = Q::identity();
                c.tgt_pv = V3::zeros();
            } else {
                c.tgt_v = delta(c.tgt, now[i].1);
                c.tgt_pv = now[i].0 - c.tgt_p;
            }
        }
        for (i, c) in self.chans.iter_mut().enumerate() {
            c.tgt = now[i].1;
            c.tgt_p = now[i].0;
        }
        self.t += dt;
        self.write(scene, joints, root, &now, &s, &out);
    }

    /// Starts a blend: each joint's difference from what is asked, taken from where it would
    /// have gone on to over this step, `r` of the last one (its turn) or where it was (its
    /// place); `min` is the shortest it may be.
    fn start(&mut self, now: &[(V3, Q)], joints: &[Joint], fast: Mask, min: f32, r: f32) {
        let mut big = 0.0f32;
        let mut far = 0.0f32;
        for (i, j) in joints.iter().enumerate() {
            let c = &mut self.chans[i];
            if fast.has(j.group) {
                c.off = V3::zeros();
                c.off_p = V3::zeros();
                continue;
            }
            // (not more than a frame's worth of a fast turn carried on)
            let v = log(c.out_v) * r;
            let v = if v.norm() > 0.3 { v * (0.3 / v.norm()) } else { v };
            let goes = exp(v) * c.out;
            c.off = log(delta(now[i].1, goes));
            c.off_p = c.out_p - now[i].0;
            if j.major {
                big = big.max(c.off.norm());
            }
            if j.on_root || j.group == Mask::ROOT {
                far = far.max(c.off_p.norm());
            }
        }
        self.t = 0.0;
        self.dur = (big / RATE).max(far / RATE_M).clamp(DUR.0.max(min), DUR.1.max(min));
        self.blends += 1;
    }

    /// Writes this frame's joints: what is asked plus what is left of the difference, no joint
    /// (but those moving fast on purpose) turning more than `MAX_TURN` in a frame meanwhile.
    /// With no blend under way nothing is written: the figure is as it was posed.
    fn write(&mut self, scene: &mut Scene, joints: &[Joint], root: H, now: &[(V3, Q)], s: &Settle, world: &dyn Fn(V3, Q) -> (V3, Q)) {
        let most = MAX_TURN * s.dt.max(1e-4) * 60.0;
        let left = if self.dur > 0.0 && self.t < self.dur { 1.0 - smoother(self.t / self.dur) } else { 0.0 };
        if left <= 0.0 {
            self.dur = 0.0;
        }
        let mut held_n = 0;
        for (i, j) in joints.iter().enumerate() {
            let c = &mut self.chans[i];
            let (p, mut q) = if left > 0.0 { (now[i].0 + c.off_p * left, exp(c.off * left) * now[i].1) } else { now[i] };
            // (a turn quicker than a body makes, where nothing jumped: what is left over is
            // made up over the next frames)
            let turn = c.out.angle_to(&q);
            let held = left > 0.0 && !s.fast.has(j.group) && turn > most;
            if held {
                q = slerp(c.out, q, most / turn);
                held_n += 1;
            }
            c.out_v = delta(c.out, q);
            c.out = q;
            c.out_p = p;
            if left > 0.0 {
                let (wp, wq) = if j.h == root { world(p, q) } else { (p, q) };
                scene.node(j.h).set_position(wp).set_rotation(wq);
            }
        }
        self.held += held_n;
    }
}

/// A frame's turn per joint is this many degrees or more (at 60 frames a second): a snap.
pub(crate) const SNAP_DEG: f32 = 25.0;

/// The snap measure of one figure: what each major joint turned in the last frame.
#[derive(Clone, Debug, Default)]
pub(crate) struct SnapMeter {
    last: Vec<Q>,
    at: f32,
    /// the last pose measured was a ragdoll's (`ragdoll`)
    rag: bool,
}

/// The worst of the snap measure since it was last reset.
#[derive(Clone, Debug, Default)]
pub(crate) struct SnapStats {
    /// the worst turn of a joint in a frame, degrees at 60 frames a second, and which joint
    pub(crate) worst: f32,
    pub(crate) joint: &'static str,
    /// frames with a turn over `SNAP_DEG`
    pub(crate) over: u32,
    /// frames measured
    pub(crate) frames: u32,
    /// the worst this frame
    pub(crate) now: f32,
}

impl SnapStats {
    pub(crate) fn reset(&mut self) {
        *self = SnapStats::default();
    }
}

impl SnapMeter {
    /// Measures this frame's pose against the last (call after `settle`); joints in `fast`, or
    /// a frame after a gap, are not counted. Returns the worst turn and its joint.
    pub(crate) fn measure(&mut self, scene: &Scene, joints: &[Joint], now: f32, dt: f32, fast: Mask) -> (f32, &'static str) {
        let rots: Vec<Q> = joints.iter().map(|j| scene.get(j.h).map_or(Q::identity(), |n| n.rot)).collect();
        let gap = now - self.at > dt * 2.5 + 1e-3 || now < self.at || self.last.len() != rots.len() || dt <= 0.0;
        self.at = now;
        if std::mem::take(&mut self.rag) && !gap {
            // out of a ragdoll (its root at the world's origin, unturned): what hung from the root
            // is measured in the space of the root as it is now, and the root is not
            if let Some(r) = joints.iter().position(|j| j.group == Mask::ROOT) {
                let rq = rots[r];
                for (i, j) in joints.iter().enumerate() {
                    if j.on_root {
                        self.last[i] = rq.inverse() * self.last[i];
                    }
                }
                self.last[r] = rq;
            }
        }
        let mut worst = (0.0f32, "");
        if !gap {
            let per = (1.0 / 60.0) / dt;
            for (i, j) in joints.iter().enumerate() {
                if !j.major || fast.has(j.group) {
                    continue;
                }
                let d = self.last[i].angle_to(&rots[i]).to_degrees() * per;
                if d > worst.0 {
                    worst = (d, j.name);
                }
            }
        }
        self.last = rots;
        worst
    }

    /// Forget the last pose (the next frame is not measured).
    pub(crate) fn reset(&mut self) {
        self.last.clear();
    }

    /// Takes the figure as drawn by a ragdoll this frame, without counting it: the first frame
    /// drawn standing again is measured against it.
    pub(crate) fn ragdoll(&mut self, scene: &Scene, joints: &[Joint], now: f32) {
        self.last = joints.iter().map(|j| scene.get(j.h).map_or(Q::identity(), |n| n.rot)).collect();
        self.at = now;
        self.rag = true;
    }
}

impl SnapStats {
    /// Adds a figure's frame (`SnapMeter::measure`).
    pub(crate) fn add(&mut self, (d, joint): (f32, &'static str)) {
        self.frames += 1;
        self.now = d;
        if d > SNAP_DEG {
            self.over += 1;
        }
        if d > self.worst {
            self.worst = d;
            self.joint = joint;
        }
    }
}

/// How far the player on foot has been drawn from where the simulation has him since it was
/// last reset, and how near the edge of the screen.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Drift {
    /// the furthest his root was drawn from where he is, over the ground, metres
    pub(crate) off: f32,
    /// the most his drawn heading was off the simulation's, degrees
    pub(crate) turn: f32,
    /// the furthest his head has been from the middle of the screen, as a share of the way to
    /// its edge across or up (1: at the edge; a 16:9 screen), 9 behind the camera
    pub(crate) edge: f32,
}

impl Drift {
    pub(crate) fn reset(&mut self) {
        *self = Drift::default();
    }

    /// Adds a frame: his root as drawn, where the simulation has him and which way, his head as
    /// drawn, and the camera (where it is, what it looks at, its field of view).
    pub(crate) fn add(&mut self, drawn: (V3, Q), sim: (V3, f32), head: V3, view: Option<(V3, V3, f32)>) {
        self.off = self.off.max((drawn.0.x - sim.0.x).hypot(drawn.0.z - sim.0.z));
        let f = drawn.1 * V3::z();
        self.turn = self.turn.max(crate::math::wrap_angle_euclid(f.x.atan2(f.z) - sim.1).abs().to_degrees());
        if let Some((eye, target, fov)) = view {
            let fwd = (target - eye).try_normalize(1e-6).unwrap_or(V3::z());
            let right = fwd.cross(&V3::y()).try_normalize(1e-6).unwrap_or(V3::x());
            let up = right.cross(&fwd);
            let d = head - eye;
            let (z, t) = (d.dot(&fwd), (fov * 0.5).tan());
            let e = if z > 0.05 { (d.dot(&right) / (z * t * 16.0 / 9.0)).abs().max((d.dot(&up) / (z * t)).abs()) } else { 9.0 };
            self.edge = self.edge.max(e.min(9.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::{rot_x, rot_y, v3};

    #[test]
    fn the_curves_start_at_0_end_at_1_and_settle_overshoots_then_comes_back() {
        for e in [Ease::Linear, Ease::InOut, Ease::Out, Ease::In, Ease::Settle(0.08)] {
            assert!(ease(e, 0.0).abs() < 1e-6, "{e:?}");
            assert!((ease(e, 1.0) - 1.0).abs() < 1e-6, "{e:?}");
        }
        assert!((ease(Ease::Settle(0.08), 0.7) - 1.08).abs() < 1e-5);
        // no kink at the ends of ease-in-out: the rate there is nearly nothing
        assert!(ease(Ease::InOut, 0.01) < 1e-4 && 1.0 - ease(Ease::InOut, 0.99) < 1e-4);
        // it rises all the way to its peak, and only falls after it
        let mut was = 0.0;
        for k in 1..=70 {
            let v = ease(Ease::Settle(0.08), k as f32 / 100.0);
            assert!(v >= was);
            was = v;
        }
    }

    #[test]
    fn a_tween_eases_over_its_time_and_turns_back_from_where_it_got_to() {
        let mut t = Tween::at(0.0);
        let dt = 1.0 / 60.0;
        let mut v = 0.0;
        let mut steps = vec![];
        for _ in 0..18 {
            let n = t.go(1.0, 0.3, 1.0, Ease::InOut, dt);
            steps.push(n - v);
            v = n;
        }
        assert!((v - 1.0).abs() < 1e-5, "there in 0.3 s: {v}");
        // eased: slow at the start and the end, quickest in the middle
        assert!(steps[0] < steps[8] && steps[17] < steps[8]);
        // turned back half way, it goes back from where it was over about half the time
        let mut t = Tween::at(0.0);
        for _ in 0..9 {
            t.go(1.0, 0.3, 1.0, Ease::InOut, dt);
        }
        let mid = t.value();
        let first = t.go(0.0, 0.3, 1.0, Ease::InOut, dt);
        assert!((first - mid).abs() < 0.02, "no jump on turning back: {mid} -> {first}");
        let mut n = 1;
        while t.value() > 1e-4 {
            t.go(0.0, 0.3, 1.0, Ease::InOut, dt);
            n += 1;
        }
        assert!((7..=12).contains(&n), "back in about half the time: {n} frames");
        // a follower starts later and ends at the same time
        let mut t = Tween::at(0.0);
        t.go(1.0, 0.3, 1.0, Ease::InOut, 0.06);
        assert!(t.lag(0.3) < t.value());
        t.go(1.0, 0.3, 1.0, Ease::InOut, 0.3);
        assert!((t.lag(0.3) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_spring_gets_there_without_overshooting_or_a_kick() {
        let (mut x, mut v) = (0.0f32, 0.0f32);
        let dt = 1.0 / 60.0;
        let mut first = 0.0;
        for k in 0..60 {
            let was = x;
            spring(&mut x, &mut v, 1.0, 18.0, dt);
            assert!(x <= 1.0 + 1e-5, "overshot: {x}");
            if k == 0 {
                first = x - was;
            }
        }
        assert!((x - 1.0).abs() < 0.01, "there within a second: {x}");
        assert!(first < 0.05, "it starts gently: {first}");
    }

    #[test]
    fn masks_take_only_their_groups() {
        let m = Mask::UPPER | Mask::HEAD;
        assert!(m.has(Mask::UPPER) && m.has(Mask::HEAD) && !m.has(Mask::LOWER) && !m.has(Mask::ROOT));
        assert!(Mask::ALL.has(Mask::ROOT) && !Mask::NONE.has(Mask::ALL));
    }

    /// A little figure: a root, a lower and an upper joint.
    fn figure(scene: &mut Scene) -> (H, Vec<Joint>) {
        let root = scene.pivot();
        let leg = scene.pivot();
        let arm = scene.pivot();
        scene.link(leg, root);
        scene.link(arm, root);
        let j = |h: H, group: Mask, name: &'static str, on_root: bool| Joint { h, group, name, major: true, on_root };
        (root, vec![j(root, Mask::ROOT, "root", false), j(leg, Mask::LOWER, "leg", true), j(arm, Mask::UPPER, "arm", true)])
    }

    fn settle(i: &mut Inertia, scene: &mut Scene, joints: &[Joint], root: H, k: usize, fast: Mask) {
        i.settle(scene, joints, root, Settle { now: k as f32 / 60.0, dt: 1.0 / 60.0, fast, force: false, frame: None, at: V3::zeros(), watch: true });
    }

    #[test]
    fn a_crossfade_on_a_mask_fades_only_those_joints() {
        let mut scene = Scene::new();
        let (_, joints) = figure(&mut scene);
        scene.node(joints[1].h).set_rotation(rot_x(1.0));
        scene.node(joints[2].h).set_rotation(rot_x(1.0));
        let mut c = Crossfade::default();
        c.start(&scene, &joints, 0.3, Mask::UPPER);
        let mut was = 1.0;
        for _ in 0..24 {
            scene.node(joints[1].h).set_rotation(rot_x(0.0));
            scene.node(joints[2].h).set_rotation(rot_x(0.0));
            c.apply(&mut scene, &joints, 1.0 / 60.0);
            let leg = scene.get(joints[1].h).unwrap().rot.angle();
            let arm = scene.get(joints[2].h).unwrap().rot.angle();
            assert!(leg < 1e-6, "the legs are not in the mask");
            assert!(arm <= was + 1e-6);
            was = arm;
        }
        assert!(was < 1e-4 && !c.active());
    }

    #[test]
    fn inertia_takes_a_snap_out_over_a_few_frames_and_leaves_smooth_motion_alone() {
        let mut scene = Scene::new();
        let (root, joints) = figure(&mut scene);
        let (mut inert, mut meter, mut stats) = (Inertia::default(), SnapMeter::default(), SnapStats::default());
        // the leg swings smoothly for half a second (well under the jump): nothing is blended
        for k in 0..30 {
            scene.node(joints[1].h).set_rotation(rot_x(0.5 * (k as f32 * 0.2).sin()));
            settle(&mut inert, &mut scene, &joints, root, k, Mask::NONE);
            stats.add(meter.measure(&scene, &joints, k as f32 / 60.0, 1.0 / 60.0, Mask::NONE));
        }
        assert_eq!(inert.blends, 0);
        let before = scene.get(joints[1].h).unwrap().rot;
        // then the arm is asked to be 90 degrees round at once, and stays there
        for k in 30..90 {
            scene.node(joints[1].h).set_rotation(rot_x(0.5 * (k as f32 * 0.2).sin()));
            scene.node(joints[2].h).set_rotation(rot_y(1.57));
            settle(&mut inert, &mut scene, &joints, root, k, Mask::NONE);
            stats.add(meter.measure(&scene, &joints, k as f32 / 60.0, 1.0 / 60.0, Mask::NONE));
        }
        assert_eq!(inert.blends, 1, "one blend for the one jump");
        assert!(stats.worst < 15.0, "turned at most {} degrees in a frame", stats.worst);
        let arm = scene.get(joints[2].h).unwrap().rot;
        assert!(arm.angle_to(&rot_y(1.57)) < 1e-3, "it gets there");
        assert!(before.angle() > 0.0);
        // the same on a joint moving fast on purpose: left sharp
        let mut scene = Scene::new();
        let (root, joints) = figure(&mut scene);
        let mut inert = Inertia::default();
        for k in 0..10 {
            scene.node(joints[2].h).set_rotation(rot_y(if k < 5 { 0.0 } else { 1.57 }));
            settle(&mut inert, &mut scene, &joints, root, k, Mask::UPPER);
        }
        assert_eq!(inert.blends, 0);
        assert!(scene.get(joints[2].h).unwrap().rot.angle_to(&rot_y(1.57)) < 1e-4);
    }

    #[test]
    fn inertia_blends_a_root_that_drops_and_not_one_that_is_moved_away() {
        let mut scene = Scene::new();
        let (root, joints) = figure(&mut scene);
        let mut inert = Inertia::default();
        for k in 0..40 {
            // walking at 1.5 m/s, and dropped 0.3 m at frame 10 (sat down in one frame)
            let y = if k < 10 { 1.0 } else { 0.7 };
            scene.node(root).set_position(v3(1.5 * k as f32 / 60.0, y, 0.0));
            let was = scene.get(root).unwrap().pos.y;
            settle(&mut inert, &mut scene, &joints, root, k, Mask::NONE);
            if k == 10 {
                assert!(scene.get(root).unwrap().pos.y > 0.95, "it starts down from where it was");
                let _ = was;
            }
        }
        assert!((scene.get(root).unwrap().pos.y - 0.7).abs() < 1e-4);
        assert_eq!(inert.blends, 1);
        // a teleport is not blended
        scene.node(root).set_position(v3(50.0, 0.7, 0.0));
        settle(&mut inert, &mut scene, &joints, root, 40, Mask::NONE);
        assert_eq!(scene.get(root).unwrap().pos.x, 50.0);
        assert_eq!(inert.blends, 1);
    }

    #[test]
    fn out_of_a_ragdoll_the_figure_comes_up_as_one_piece_from_where_it_lay() {
        let mut scene = Scene::new();
        let (root, joints) = figure(&mut scene);
        let mut inert = Inertia::default();
        // lying on its back: the ragdoll's root at the origin, the parts in the world as a root
        // lying there would have them (the leg a little bent against it)
        let lying = (v3(3.0, 0.1, 1.0), rot_x(-1.5));
        let (leg, arm) = (rot_x(0.2), rot_y(0.3));
        for k in 0..3 {
            scene.node(root).set_position(V3::zeros()).set_rotation(Q::identity());
            scene.node(joints[1].h).set_position(lying.0 + lying.1 * v3(0.1, 0.9, 0.0)).set_rotation(lying.1 * leg);
            scene.node(joints[2].h).set_position(lying.0 + lying.1 * v3(0.2, 1.4, 0.0)).set_rotation(lying.1 * arm);
            inert.after_ragdoll(&scene, &joints, k as f32 / 60.0, lying);
        }
        // then stood up at (3, 0, 2), the limbs straight
        let at = v3(3.0, 0.0, 2.0);
        let (mut k, mut tipped) = (3, 0.0f32);
        loop {
            scene.node(root).set_position(at).set_rotation(Q::identity());
            scene.node(joints[1].h).set_position(v3(0.1, 0.9, 0.0)).set_rotation(Q::identity());
            scene.node(joints[2].h).set_position(v3(0.2, 1.4, 0.0)).set_rotation(Q::identity());
            inert.settle(&mut scene, &joints, root, Settle { now: k as f32 / 60.0, dt: 1.0 / 60.0, fast: Mask::NONE, force: false, frame: None, at, watch: true });
            let (r, l, a) = (scene.get(root).unwrap(), scene.get(joints[1].h).unwrap(), scene.get(joints[2].h).unwrap());
            if k == 3 {
                // the first frame: as it lay
                assert!((r.pos - lying.0).norm() < 1e-3 && r.rot.angle_to(&lying.1) < 1e-3, "the root begins where the body lay: {:?}", r.pos);
                assert!(l.rot.angle_to(&leg) < 1e-3 && a.rot.angle_to(&arm) < 1e-3);
            }
            // every frame: the limbs no further from the trunk than they lay, where they hang
            assert!(l.rot.angle() <= 0.2 + 1e-3 && a.rot.angle() <= 0.3 + 1e-3, "frame {k}: the leg {} and the arm {} against the root", l.rot.angle(), a.rot.angle());
            assert!((l.pos - v3(0.1, 0.9, 0.0)).norm() < 1e-3);
            tipped = tipped.max(r.rot.angle());
            if !inert.blending() {
                break;
            }
            k += 1;
            assert!(k < 70, "the blend ends");
        }
        assert!(tipped > 1.4, "the root itself came upright");
        assert_eq!(inert.blends, 1);
        // (0.75 s: 45 frames)
        assert!((40..=50).contains(&(k - 3)), "{} frames", k - 3);
        let (r, l) = (scene.get(root).unwrap(), scene.get(joints[1].h).unwrap());
        assert!((r.pos - at).norm() < 1e-4 && r.rot.angle() < 1e-4 && l.rot.angle() < 1e-4, "as posed once it is over");
    }

    #[test]
    fn a_joint_turning_quicker_than_a_body_is_held_back_only_while_a_blend_is_under_way() {
        // the arm spun at 60 degrees a frame with no blend under way (the figure is not watched):
        // nothing held, drawn as posed
        let mut scene = Scene::new();
        let (root, joints) = figure(&mut scene);
        let mut inert = Inertia::default();
        for k in 0..20 {
            let asked = rot_y((60.0f32 * k as f32).to_radians());
            scene.node(joints[2].h).set_rotation(asked);
            inert.settle(&mut scene, &joints, root, Settle { now: k as f32 / 60.0, dt: 1.0 / 60.0, fast: Mask::NONE, force: false, frame: None, at: V3::zeros(), watch: false });
            assert!(scene.get(joints[2].h).unwrap().rot.angle_to(&asked) < 1e-4);
        }
        assert_eq!((inert.blends, inert.held), (0, 0));
        // the same while a blend is under way (the leg jumped): held to 22 degrees a frame until
        // the blend is over, unless it is fast on purpose; then as posed again
        for (fast, most) in [(Mask::NONE, 22.1), (Mask::UPPER, 60.1)] {
            let mut scene = Scene::new();
            let (root, joints) = figure(&mut scene);
            let (mut inert, mut meter, mut stats) = (Inertia::default(), SnapMeter::default(), SnapStats::default());
            let mut k = 0;
            while k < 4 || inert.blending() {
                scene.node(joints[1].h).set_rotation(rot_x(if k < 3 { 0.0 } else { 1.0 }));
                scene.node(joints[2].h).set_rotation(rot_y((60.0f32 * k as f32).to_radians()));
                // (watched once the arm is turning steadily: only the leg's jump starts a blend)
                inert.settle(&mut scene, &joints, root, Settle { now: k as f32 / 60.0, dt: 1.0 / 60.0, fast, force: false, frame: None, at: V3::zeros(), watch: k >= 3 });
                if inert.blending() {
                    stats.add(meter.measure(&scene, &joints, k as f32 / 60.0, 1.0 / 60.0, Mask::LOWER));
                }
                k += 1;
                assert!(k < 60, "the blend ends");
            }
            assert_eq!(inert.blends, 1);
            assert!(stats.worst < most, "{fast:?}: {} degrees in a frame", stats.worst);
            assert_eq!(inert.held > 0, fast == Mask::NONE);
            let asked = scene.get(joints[2].h).unwrap().rot;
            assert!(asked.angle_to(&rot_y((60.0f32 * (k - 1) as f32).to_radians())) < 1e-4, "as posed once the blend is over");
        }
    }

    /// Frames as a browser gives them: about 1/60 s, ragged, now and then two or three in one.
    fn ragged(k: usize) -> f32 {
        let r = crate::math::hash(k as i32, 7, 0x51f1) as f32 / u32::MAX as f32;
        (1.0 / 60.0) * (0.8 + 0.4 * r) * if k % 37 == 5 { 3.0 } else if k % 11 == 3 { 2.0 } else { 1.0 }
    }

    #[test]
    fn steady_motion_starts_no_blend_however_the_frames_fall() {
        let mut scene = Scene::new();
        let (root, joints) = figure(&mut scene);
        let mut inert = Inertia::default();
        let mut t = 0.0f32;
        for k in 0..600 {
            let dt = ragged(k);
            t += dt;
            // running at 8.6 m/s and turning at 1 rad/s, the arm swinging through 100 degrees
            // three times a second
            let at = v3(8.6 * t, 0.0, 0.0);
            scene.node(root).set_position(at + v3(0.0, 0.9, 0.0)).set_rotation(rot_y(t));
            let arm = rot_x(0.87 * (t * 3.0 * std::f32::consts::TAU).sin());
            scene.node(joints[2].h).set_rotation(arm);
            inert.settle(&mut scene, &joints, root, Settle { now: t, dt, fast: Mask::NONE, force: false, frame: None, at, watch: true });
            // drawn where he is, as posed
            assert!((scene.get(root).unwrap().pos - (at + v3(0.0, 0.9, 0.0))).norm() < 1e-4);
        }
        // (the root never; the arm's own quick swing may, on a long frame: that is what
        // `Settle::watch` is for)
        assert_ne!(inert.cause, "root");
        assert_ne!(inert.cause, "root_at");
        // not watched (plainly walking or running), nothing starts a blend, not even a jump
        let mut inert = Inertia::default();
        for k in 0..60 {
            scene.node(joints[2].h).set_rotation(rot_x(if k % 7 < 3 { 0.0 } else { 1.5 }));
            let asked = scene.get(joints[2].h).unwrap().rot;
            inert.settle(&mut scene, &joints, root, Settle { now: k as f32 / 60.0, dt: 1.0 / 60.0, fast: Mask::NONE, force: false, frame: None, at: V3::zeros(), watch: false });
            assert_eq!(scene.get(joints[2].h).unwrap().rot, asked);
        }
        assert_eq!((inert.blends, inert.held), (0, 0));
    }

    #[test]
    fn set_down_somewhere_else_within_reach_he_is_blended_there_only_if_watched() {
        for watch in [true, false] {
            let mut scene = Scene::new();
            let (root, joints) = figure(&mut scene);
            let mut inert = Inertia::default();
            for k in 0..40 {
                // walking at 1.5 m/s, and at frame 10 set down 0.6 m to his side (a seat)
                let at = v3(1.5 * k as f32 / 60.0, 0.0, if k < 10 { 0.0 } else { 0.6 });
                scene.node(root).set_position(at + v3(0.0, 0.9, 0.0));
                inert.settle(&mut scene, &joints, root, Settle { now: k as f32 / 60.0, dt: 1.0 / 60.0, fast: Mask::NONE, force: false, frame: None, at, watch });
                let off = (scene.get(root).unwrap().pos - (at + v3(0.0, 0.9, 0.0))).norm();
                if k == 10 {
                    assert_eq!(off > 0.5, watch, "watched, he starts across from where he was: {off}");
                } else if k < 10 || !watch {
                    assert!(off < 1e-4, "frame {k}: drawn {off} m from where he is");
                }
            }
            assert!((scene.get(root).unwrap().pos.z - 0.6).abs() < 1e-4);
            assert_eq!(inert.blends, watch as u32);
        }
    }

    #[test]
    fn a_blend_is_over_in_its_time_and_the_figure_is_as_posed_again() {
        let mut scene = Scene::new();
        let (root, joints) = figure(&mut scene);
        let mut inert = Inertia::default();
        let mut over = None;
        for k in 0..60 {
            scene.node(joints[2].h).set_rotation(rot_y(if k < 5 { 0.0 } else { 1.57 }));
            settle(&mut inert, &mut scene, &joints, root, k, Mask::NONE);
            if k >= 5 && !inert.blending() && over.is_none() {
                over = Some(k - 5);
            }
            if over.is_some() {
                assert_eq!(scene.get(joints[2].h).unwrap().rot, rot_y(1.57));
            }
        }
        // (0.42 s at most: 26 frames)
        assert!(over.is_some_and(|n| n <= 26), "{over:?}");
    }

    #[test]
    fn off_a_tween_is_there_at_once() {
        let mut t = Tween::at(0.0);
        set_on(false);
        assert_eq!(t.go(1.0, 0.3, 1.0, Ease::InOut, 1.0 / 60.0), 1.0);
        assert!(!t.busy() && !on());
        set_on(true);
        assert!(t.go(0.0, 0.3, 1.0, Ease::InOut, 1.0 / 60.0) > 0.9);
    }

    #[test]
    fn the_snap_meter_counts_a_jump_scaled_to_sixty_frames() {
        let mut scene = Scene::new();
        let (_, joints) = figure(&mut scene);
        let (mut m, mut s) = (SnapMeter::default(), SnapStats::default());
        s.add(m.measure(&scene, &joints, 0.0, 1.0 / 60.0, Mask::NONE));
        scene.node(joints[2].h).set_rotation(rot_x(0.6));
        s.add(m.measure(&scene, &joints, 1.0 / 60.0, 1.0 / 60.0, Mask::NONE));
        assert!((s.worst - 0.6f32.to_degrees()).abs() < 0.01 && s.joint == "arm" && s.over == 1);
        // half as long a frame: twice the rate
        scene.node(joints[2].h).set_rotation(rot_x(0.7));
        let (d, _) = m.measure(&scene, &joints, 1.0 / 60.0 + 1.0 / 120.0, 1.0 / 120.0, Mask::NONE);
        assert!((d - 0.2f32.to_degrees()).abs() < 0.01);
    }
}
