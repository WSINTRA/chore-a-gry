//! MOVES: how the player's body moves for the moveset of `sim/moves.rs`, laid over what
//! `pose_human` has just done for the walk and run: the sprint (deeper lean, knees driven up,
//! arms pumping bent at the elbow), the crouch before a jump, the take-off with the arms flung
//! up, the tuck at the top, legs reaching for the ground, a landing that gives at the knees, and
//! the rolls (tucked into a ball and turned once round over the shoulder or head first).
//!
//! The figure is the same skeleton as ever (thighs, shins, upper arms, forearms, body, head on
//! the root); this only turns those parts and moves the root, then places the skin's helper
//! bones again.
use super::blend::on as blend_on;
use super::{blend, pose_helpers, rot_x, rot_y, rot_z, set, smooth, HumanGfx};
use crate::compare::{self, on as rule_on, Rule};
use crate::gfx::Scene;
use crate::math::{v3, V3};
use crate::models::{ELBOW, FOOT, HAND, HIP_Y, KNEE, SHOULDER_X, SHOULDER_Y};
use crate::sim::moves::{Move, CROUCH_T, ROLLOUT_T, ROLL_T};
use crate::sim::Player;
use nalgebra::UnitQuaternion;
use std::f32::consts::{PI, TAU};

/// A body shape: angles in the conventions of `pose_human` ([0] the left side, [1] the right).
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Pose {
    /// How much of this goes over the walk, 0..1.
    w: f32,
    /// Chest forward of upright; the shoulders turned against the hips.
    lean: f32,
    twist: f32,
    /// Thigh forward of straight down, knee bend, thigh out to the side.
    th: [f32; 2],
    kn: [f32; 2],
    splay: [f32; 2],
    /// Upper arm forward of hanging, elbow bend, arm out from the side.
    sh: [f32; 2],
    el: [f32; 2],
    abd: [f32; 2],
    /// Chin down.
    nod: f32,
    /// 0 = stood on his feet (the lowest foot on the ground), 1 = carried at the hips (in the air).
    air: f32,
}

impl Pose {
    fn mix(&self, b: &Pose, t: f32) -> Pose {
        let l = |x: f32, y: f32| x + (y - x) * t;
        let l2 = |x: [f32; 2], y: [f32; 2]| [l(x[0], y[0]), l(x[1], y[1])];
        Pose {
            w: l(self.w, b.w),
            lean: l(self.lean, b.lean),
            twist: l(self.twist, b.twist),
            th: l2(self.th, b.th),
            kn: l2(self.kn, b.kn),
            splay: l2(self.splay, b.splay),
            sh: l2(self.sh, b.sh),
            el: l2(self.el, b.el),
            abd: l2(self.abd, b.abd),
            nod: l(self.nod, b.nod),
            air: l(self.air, b.air),
        }
    }
    fn sum(parts: &[(f32, Pose)]) -> Pose {
        let mut out = Pose::default();
        let mut acc = 0.0;
        for (k, p) in parts {
            acc += k;
            out = out.mix(p, if acc > 0.0 { k / acc } else { 0.0 });
        }
        out
    }
}

/// What is carried from frame to frame: the pose eased towards (so states never snap).
#[derive(Default)]
pub(crate) struct MovesGfx {
    pose: Pose,
    /// the arms as drawn last frame and how fast they went, the state they were drawn for, and
    /// the swing under way (`Swing`)
    arms: Arms,
    arms_v: Arms,
    state: Move,
    swing: Option<Swing>,
    /// MANTLE: a climb onto a top under way, and the pose he was in when it started.
    mantle: super::mantle::Watch,
    climb_from: Pose,
    /// ROLLRISE: how long since the ball began to open at the end of a roll, while he comes up
    /// out of it (`OPEN_T`).
    open: Option<f32>,
    /// ROLLRISE: from the opening until this layer has faded out on his feet: the trunk's and
    /// the arms' places are taken over by the layer's weight, as their turns are, so that they
    /// do not jump to the walk's own as the layer lets go.
    rising: bool,
    /// ROLLRISE: the shape he was in as the roll (or the roll out of a landing) began, carried
    /// into the ball over `ENTER_T`.
    from: Option<Pose>,
}

/// The arms of a `Pose` (shoulders, elbows, out from the side, both sides) and its weight over
/// the walk.
#[derive(Clone, Copy, Default, Debug)]
struct Arms([f32; 7]);

impl Arms {
    fn of(p: &Pose) -> Arms {
        Arms([p.sh[0], p.sh[1], p.el[0], p.el[1], p.abd[0], p.abd[1], p.w])
    }
    fn put(&self, p: &mut Pose) {
        let a = self.0;
        (p.sh, p.el, p.abd, p.w) = ([a[0], a[1]], [a[2], a[3]], [a[4], a[5]], a[6]);
    }
}

/// How long the arms take to swing up at take-off, or down at the landing.
const SWING_T: f32 = 0.22;

/// The arms at a take-off or a landing (rule `jumparms`): the shape eased towards changes all at
/// once there (from the crouch, arms back, to flung up; from reaching down for the ground to
/// taking the landing), and eased at once they whipped round in a frame. Instead they go, over
/// `SWING_T`, from where they were and as fast as they went to where the ease has them, on a
/// curve that starts at their speed and arrives at the ease's with no kick at either end. An
/// event: it starts at the change and is over in `SWING_T` (or ends sooner at a roll).
#[derive(Clone, Copy, Debug)]
struct Swing {
    t: f32,
    from: Arms,
    vel: Arms,
}

impl Swing {
    /// The arms `t` into the swing, towards `to` (quintic Hermite: from `from` at `vel`, to `to`
    /// at no speed of its own and no acceleration at either end).
    fn at(&self, to: &Arms) -> Arms {
        let u = (self.t / SWING_T).clamp(0.0, 1.0);
        let (u3, u4, u5) = (u * u * u, u * u * u * u, u * u * u * u * u);
        let h0 = 1.0 - 10.0 * u3 + 15.0 * u4 - 6.0 * u5;
        let h1 = u - 6.0 * u3 + 8.0 * u4 - 3.0 * u5;
        let h5 = 10.0 * u3 - 15.0 * u4 + 6.0 * u5;
        let mut out = Arms::default();
        for i in 0..7 {
            out.0[i] = self.from.0[i] * h0 + self.vel.0[i] * SWING_T * h1 + to.0[i] * h5;
        }
        out
    }
}

/// ROLLRISE (the rule `rollrise`): the end of a roll, from the spin's end (`OPEN_U` of it) into
/// whatever he does on his feet, is one eased opening this long: out of the ball through a
/// rising crouch, the head last, so that he comes up over a fifth of a second and more into the
/// run rather than springing to his full height in the roll's last five frames.
const OPEN_U: f32 = 0.86;
const OPEN_T: f32 = 0.36;
/// ROLLRISE: and the start of one (a dodge roll, or the roll out of a hard landing), from the
/// shape he was in into the ball, on one eased curve this long: the ball's weight on the same
/// curve, so that he goes down into it rather than being dropped into it in two frames. (A
/// dodge roll gathers its speed over the same time, `sim/moves.rs` `ROLL_LAUNCH_T`, so that his
/// feet, down a little longer, do not skid.)
const ENTER_T: f32 = 0.16;

/// ROLLRISE: half way up out of a roll: hips coming up over the feet, chest still forward,
/// chin still down, arms coming off the shins.
fn rising() -> Pose {
    Pose { w: 1.0, lean: 0.7, twist: 0.0, th: [1.25, 1.15], kn: [1.85, 1.75], splay: [0.1, 0.1], sh: [0.55, 0.5], el: [0.9, 0.9], abd: [0.22, 0.22], nod: 0.35, air: 0.0 }
}

/// ROLLRISE: the opening `o` seconds in, from the ball to `end` (what he does on his feet):
/// a curve through `rising`, eased at both ends, so his pose neither starts nor stops with a kick.
fn opening(o: f32, end: &Pose) -> Pose {
    let a = super::blend::smoother(o / OPEN_T);
    let mid = rising();
    tuck().mix(&mid, a).mix(&mid.mix(end, a), a)
}

/// The shape wanted on his feet: the walk and run as `pose_human` has them, or the sprint.
fn on_feet(m: &crate::sim::moves::Moves, p: &Player) -> Pose {
    let mut t = Pose::default();
    if m.sprint_k > 0.01 {
        t = sprint(p.phase);
        t.w = 0.9 * m.sprint_k;
    }
    t
}

/// Knees to the chest, arms round the shins, head down: the ball he rolls in.
fn tuck() -> Pose {
    Pose { w: 1.0, lean: 1.05, twist: 0.0, th: [2.0, 1.95], kn: [2.45, 2.4], splay: [0.12, 0.12], sh: [0.8, 0.75], el: [1.15, 1.2], abd: [0.28, 0.28], nod: 0.55, air: 0.0 }
}

/// A sprint stride at a phase of the walk cycle: knees driven high, a long reach, arms pumping
/// hard, bent near square at the elbow.
fn sprint(ph: f32) -> Pose {
    let mut p = Pose { w: 1.0, lean: 0.36, twist: 0.13 * ph.sin(), nod: -0.12, ..Default::default() };
    for k in 0..2 {
        let f = ph + if k == 1 { PI } else { 0.0 };
        p.th[k] = 0.86 * f.sin() + 0.26;
        p.kn[k] = 0.14 + 2.0 * (f + 0.5).cos().max(0.0).powf(1.2) + 0.3 * (f - 0.9).sin().max(0.0);
        let sw = -f.sin();
        p.sh[k] = 1.0 * sw - 0.08;
        p.el[k] = 1.45 + 0.3 * sw;
        p.abd[k] = 0.07;
    }
    p
}

/// The crouch before the spring: knees bent, chest down, arms swung back.
fn crouch(run: f32) -> Pose {
    Pose { w: 1.0, lean: 0.5 + 0.1 * run, twist: 0.0, th: [0.78, 0.55 - 0.3 * run], kn: [1.35, 1.2], splay: [0.05, 0.05], sh: [-0.75, -0.8], el: [0.35, 0.35], abd: [0.12, 0.12], nod: -0.15, air: 0.0 }
}

/// In the air by how fast he is going up (+) or down (-): springing off with the arms flung up
/// (one knee driven up from a run), tucked at the top, then reaching down for the ground with
/// the arms out for balance.
fn air(vy: f32, run: f32) -> Pose {
    let rise = (vy / 6.5).clamp(0.0, 1.0);
    let fall = (-vy / 6.5).clamp(0.0, 1.0);
    let top = 1.0 - rise.max(fall);
    let up = Pose {
        w: 1.0,
        lean: 0.05 + 0.1 * run,
        th: [0.25 + 0.95 * run, 0.1 - 0.4 * run],
        kn: [0.35 + 1.25 * run, 0.25 + 0.35 * run],
        sh: [2.6 - 0.4 * run, 2.5 - 0.5 * run],
        el: [0.3, 0.35],
        abd: [0.25, 0.25],
        nod: -0.2,
        air: 1.0,
        ..Default::default()
    };
    let tucked = Pose { w: 1.0, lean: 0.5, th: [1.6, 1.5], kn: [2.2, 2.15], splay: [0.15, 0.15], sh: [0.95, 0.9], el: [1.35, 1.35], abd: [0.3, 0.3], nod: 0.25, air: 1.0, ..Default::default() };
    let down = Pose { w: 1.0, lean: 0.18, th: [0.5, 0.22], kn: [0.7, 0.4], splay: [0.1, 0.1], sh: [0.55, 0.4], el: [0.45, 0.5], abd: [1.05, 1.0], nod: 0.1, air: 1.0, ..Default::default() };
    Pose::sum(&[(rise, up), (top * 1.4, tucked), (fall, down)])
}

/// MANTLE: the climb's shape `u` of the way through (`render/mantle.rs`): chest down over the
/// edge, the leading knee brought up (by `step`, how far under the top he is) to put the foot on
/// top, the other leg hanging, looking down at where he puts it. The arms are the hands' reach.
fn climb(u: f32, step: f32) -> Pose {
    let knee = step * smooth(u, 0.15, 0.5) * (1.0 - 0.5 * smooth(u, 0.6, 0.95));
    let lean = 1.0 - 0.65 * smooth(u, 0.45, 0.95);
    Pose { w: 1.0, lean, twist: 0.0, th: [0.2 + 1.3 * knee, 0.15 + 0.2 * knee], kn: [0.4 + 1.8 * knee, 0.35 + 0.3 * knee], splay: [0.08, 0.08], sh: [0.9, 0.9], el: [0.3, 0.3], abd: [0.15, 0.15], nod: 0.3, air: 1.0 }
}

/// Taking a landing: knees and hips give, arms forward, by how hard it was.
fn land(impact: f32) -> Pose {
    let d = 0.35 + 0.65 * impact;
    Pose { w: 1.0, lean: 0.6 * d, th: [1.05 * d, 0.95 * d], kn: [2.0 * d, 1.9 * d], splay: [0.1, 0.1], sh: [0.7 * d, 0.6 * d], el: [0.8 * d, 0.8 * d], abd: [0.35 * d, 0.35 * d], nod: -0.1, air: 0.0, ..Default::default() }
}

/// MANTLE: his hands to the edge of the top and planted on it, the arms reaching from where the
/// shoulders are drawn (`root`: the figure's root as set), the elbows back.
fn climb_hands(scene: &mut Scene, g: &mut HumanGfx, c: &super::mantle::Climb, root: (V3, UnitQuaternion<f32>), heading: f32) {
    let (at, hw) = c.hands(heading);
    if hw < 0.001 {
        return;
    }
    let size = g.scale.max(1e-3);
    for kx in 0..2 {
        let sx = if kx == 0 { 1.0 } else { -1.0 };
        let target = root.1.inverse() * (at[kx] - root.0) / size;
        let sh = scene.get(g.arm[kx]).map_or(v3(sx * SHOULDER_X, SHOULDER_Y, 0.0), |n| n.pos);
        let (qu, qf) = super::reach(sh, target, ELBOW, HAND, v3(sx * 0.5, 0.2, -1.0), v3(0.0, 0.3, 1.0));
        let cur = scene.get(g.arm[kx]).map_or(qu, |n| n.rot);
        scene.node(g.arm[kx]).set_rotation(blend(cur, qu, hw));
        let mine = qu.inverse() * qf;
        let cur = scene.get(g.fore[kx]).map_or(mine, |n| n.rot);
        scene.node(g.fore[kx]).set_rotation(blend(cur, mine, hw));
        g.hands_at.goal[kx] = (target, hw);
    }
}

/// Where a figure's feet would be with these leg angles, as the root's height above the lowest
/// foot (as `pose_human` stands people).
fn stand_lift(p: &Pose) -> f32 {
    let mut low = f32::MAX;
    for k in 0..2 {
        let (a, b) = (-p.th[k], -p.th[k] + p.kn[k]);
        for (fy, fz) in [(-FOOT, -0.08f32), (-FOOT, 0.19)] {
            low = low.min(-KNEE * a.cos() + fy * b.cos() - fz * b.sin());
        }
    }
    -(HIP_Y + low)
}

/// The pose to draw this frame: the eased one, with the arms on their swing at a take-off or a
/// landing (`Swing`); and what the next frame needs to know of the arms.
fn swing(st: &mut MovesGfx, state: Move, dt: f32) -> Pose {
    let mut s = st.pose;
    let was = std::mem::replace(&mut st.state, state);
    if !compare::on(Rule::Jumparms) {
        st.swing = None;
    } else {
        // (a landing while the take-off's swing is still going, as up onto a wall: that swing
        // carries on to the landing's shape, rather than flinging the arms on at its speed)
        let going = st.swing.is_some() && state == Move::Land;
        if was != state && matches!(state, Move::Air | Move::Land) && !going {
            st.swing = Some(Swing { t: 0.0, from: st.arms, vel: st.arms_v });
        } else if !matches!(state, Move::Air | Move::Land | Move::Ground) {
            st.swing = None;
        }
        if let Some(sw) = &mut st.swing {
            sw.t += dt;
            if sw.t >= SWING_T {
                st.swing = None;
            } else {
                sw.at(&Arms::of(&s)).put(&mut s);
            }
        }
    }
    let now = Arms::of(&s);
    if dt > 1e-4 {
        for i in 0..7 {
            st.arms_v.0[i] = (now.0[i] - st.arms.0[i]) / dt;
        }
    }
    st.arms = now;
    s
}

/// Poses the player for the moves (MOVES HOOK from `Render::sync`, after `pose_human`). `at`:
/// where his feet are and his heading, as `pose_human` was given them.
pub(crate) fn pose(scene: &mut Scene, g: &mut HumanGfx, st: &mut MovesGfx, p: &Player, at: (f32, f32, f32, f32), dt: f32) {
    let m = &p.moves;
    let climbing = super::mantle::watch(&mut st.mantle, p, dt);
    let run = ((m.vx.hypot(m.vz) - 2.0) / 5.0).clamp(0.0, 1.0);
    // the ball of a roll: how far into it, which way it turns, how far round
    let (mut ball, mut spin, mut axis) = (0.0f32, 0.0f32, 0.0f32);
    // ROLLRISE: still coming up out of a roll on his feet (anything else ends it)
    let rise = rule_on(Rule::Rollrise);
    st.open = st.open.filter(|_| rise && m.state == Move::Ground).map(|o| o + dt).filter(|o| *o < OPEN_T);
    st.from = if rise && matches!(m.state, Move::Roll | Move::RollOut) { Some(st.from.unwrap_or(st.pose)) } else { None };
    let entering = st.from.filter(|_| m.t < ENTER_T);
    let target = match m.state {
        Move::Ground if st.open.is_some() => opening(st.open.unwrap_or(0.0), &on_feet(m, p)),
        Move::Ground | Move::Land => {
            let mut t = on_feet(m, p);
            if m.state == Move::Land {
                let dur = 0.10 + 0.22 * m.impact;
                let u = (m.t / dur).clamp(0.0, 1.0);
                // straight down into it, then up out of it
                let e = if u < 0.22 { smooth(u, 0.0, 0.22) } else { 1.0 - smooth(u, 0.22, 1.0) };
                let mut l = land(m.impact);
                l.w = 1.0;
                t = t.mix(&l, e);
            }
            t
        }
        Move::Crouch => {
            let mut c = crouch(run);
            c.w = smooth(m.t / CROUCH_T, 0.0, 0.7);
            c
        }
        Move::Air => air(p.vy, run),
        Move::Roll | Move::RollOut => {
            let dur = if m.state == Move::Roll { ROLL_T } else { ROLLOUT_T };
            let u = (m.t / dur).clamp(0.0, 1.0);
            ball = smooth(u, 0.0, 0.14) * (1.0 - smooth(u, 0.8, 1.0));
            spin = TAU * smooth(u, 0.05, 0.86);
            axis = m.side;
            if let Some(from) = entering {
                let e = super::blend::smoother(m.t / ENTER_T);
                ball = e;
                from.mix(&tuck(), e)
            } else if rise && u >= OPEN_U {
                let o = (u - OPEN_U) * dur;
                st.open = Some(o);
                opening(o, &on_feet(m, p))
            } else {
                let mut t = tuck();
                t.w = ball.max(smooth(u, 0.0, 0.06) * (1.0 - smooth(u, 0.86, 1.0)));
                t
            }
        }
    };
    // ease towards the shape wanted (fast: these are quick movements); a roll's ball is not
    // eased, nor the opening out of it
    let k = (dt * 22.0).min(1.0);
    let was = st.pose;
    // (ROLLRISE: going into the ball the curve is the ease)
    let ease = if entering.is_some() { 1.0 } else if matches!(m.state, Move::Roll | Move::RollOut) || st.open.is_some() { k.max(0.6) } else { k };
    st.pose = st.pose.mix(&target, ease);
    // (the arms as drawn last frame: a climb starts from them, not from the ease's own, which a
    // jump's swing had not reached)
    let drawn_arms = st.arms;
    let mut s = swing(st, m.state, dt);
    st.rising = st.open.is_some() || st.rising && m.state == Move::Ground;
    if let Some(c) = climbing {
        // MANTLE: from the pose he was in (the last frame's: this one's target is a landing's),
        // into the climb's, and let go into the moves' own
        if c.fresh {
            let mut from = was;
            drawn_arms.put(&mut from);
            st.climb_from = from;
        }
        s = st.climb_from.mix(&climb(c.u(), c.step()), c.onto()).mix(&s, 1.0 - c.hold());
        // (and what is drawn is what a swing after it starts from)
        st.arms = Arms::of(&s);
    }
    if s.w < 0.002 && ball < 0.002 && climbing.is_none() {
        st.rising = false;
        return;
    }
    let w = s.w.clamp(0.0, 1.0);
    // these shapes are made for a trunk of one piece: skeleton v2's back, collarbones and feet
    // go back to rest as far as the move takes over
    super::relax_trunk(scene, g, w);
    let size = g.scale;
    let (x, y, z, heading) = at;

    // legs
    for kx in 0..2 {
        let sx = if kx == 0 { 1.0 } else { -1.0 };
        let mine = rot_z(sx * s.splay[kx]) * rot_x(-s.th[kx]);
        let cur = scene.get(g.leg[kx]).map_or(mine, |n| n.rot);
        scene.node(g.leg[kx]).set_rotation(blend(cur, mine, w));
        let mine = rot_x(s.kn[kx]);
        let cur = scene.get(g.shin[kx]).map_or(mine, |n| n.rot);
        scene.node(g.shin[kx]).set_rotation(blend(cur, mine, w));
    }
    // torso about the hips
    let hip = v3(0.0, HIP_Y, 0.0);
    let mine = rot_x(s.lean) * rot_y(s.twist);
    let qb = blend(scene.get(g.body).map_or(mine, |n| n.rot), mine, w);
    // (ROLLRISE: rising, the trunk's and the arms' places as well as their turns are the
    // layer's by its weight, so that nothing jumps to the walk's own as the layer lets go)
    let by_w = |scene: &Scene, h, at: crate::math::V3| if st.rising { scene.get(h).map_or(at, |n| n.pos + (at - n.pos) * w) } else { at };
    let at = by_w(scene, g.body, hip - qb * hip);
    set(scene, g.body, at, qb);
    // arms, hung from the shoulders where the torso now has them
    for kx in 0..2 {
        let sx = if kx == 0 { 1.0 } else { -1.0 };
        let sh = by_w(scene, g.arm[kx], hip + qb * v3(sx * SHOULDER_X, SHOULDER_Y - HIP_Y, 0.0));
        let mine = rot_y(s.twist) * rot_z(sx * s.abd[kx]) * rot_x(-s.sh[kx]);
        let cur = scene.get(g.arm[kx]).map_or(mine, |n| n.rot);
        scene.node(g.arm[kx]).set_position(sh).set_rotation(blend(cur, mine, w));
        let mine = rot_x(-s.el[kx]);
        let cur = scene.get(g.fore[kx]).map_or(mine, |n| n.rot);
        scene.node(g.fore[kx]).set_rotation(blend(cur, mine, w));
    }
    if let Some(h) = g.head {
        let cur = scene.get(h).map_or(UnitQuaternion::identity(), |n| n.rot);
        scene.node(h).set_rotation(cur * rot_x(s.nod * w));
    }
    // (for the probe: his arms are this move's now, by that much, not on what they were meant for)
    for k in 0..2 {
        g.hands_at.goal[k].1 *= 1.0 - w;
    }

    // the root: on his feet, carried at the hips in the air, or turned round the middle of the ball
    let (cur_p, cur_q) = scene.get(g.root).map_or((v3(x, y, z), rot_y(heading)), |n| (n.pos, n.rot));
    // (MANTLE: drawn where the climb has got to, not on top where the simulation put him)
    let off = climbing.map_or(V3::zeros(), |c| c.offset());
    let (cur_p, (x, y, z)) = (cur_p + off, (x + off.x, y + off.y, z + off.z));
    let lift = stand_lift(&s) * (1.0 - s.air) + 0.04 * s.air;
    let plain = v3(x, y + lift * size, z);
    let face = rot_y(heading);
    let (mut pos, mut rot) = (cur_p + (plain - cur_p) * w, blend(cur_q, face, w));
    if ball > 0.001 {
        // the middle of the ball, in the figure's own space, and where it rolls along the ground
        // (as high above his feet as the ball is round, so that tucked and upright he is on them)
        const BALL_R: f32 = 0.42;
        let centre = v3(0.0, BALL_R - stand_lift(&tuck()), 0.16);
        let turn = if axis > 0.5 {
            rot_z(spin)
        } else if axis < -0.5 {
            rot_z(-spin)
        } else {
            rot_x(spin)
        };
        let q = face * turn;
        let c = v3(x, y + BALL_R * size, z);
        let rolled = c - q * (centre * size);
        pos += (rolled - pos) * ball;
        rot = blend(rot, q, ball);
    }
    set(scene, g.root, pos, rot);
    if let Some(c) = climbing {
        climb_hands(scene, g, &c, (pos, rot), heading);
    }
    // opening out of the ball onto his feet: his soles are kept out of the ground as his hips
    // come up (they went 13 cm under it), here and through the blend out of the roll
    if (matches!(m.state, Move::Roll | Move::RollOut) || st.open.is_some()) && blend_on() {
        g.keep_up = true;
        if ball < 1.0 && (spin > PI || st.open.is_some() || entering.is_some()) {
            super::feet_up(scene, g, y);
        }
    }
    pose_helpers(scene, g);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Plays the moves' ease and swing through a stand jump (crouch, take-off, air, landing, back
    /// on his feet) at 60 frames a second; the left shoulder as drawn each frame.
    fn shoulder(rule: bool) -> Vec<f32> {
        compare::set(Rule::Jumparms, rule);
        let mut st = MovesGfx::default();
        let dt = 1.0 / 60.0;
        let mut out = vec![];
        for f in 0..120 {
            let (state, target) = match f {
                0..10 => (Move::Ground, Pose::default()),
                10..17 => (Move::Crouch, crouch(0.0)),
                17..60 => (Move::Air, air(6.5 - 9.8 * (f - 17) as f32 * dt, 0.0)),
                60..75 => (Move::Land, land(0.5)),
                _ => (Move::Ground, Pose::default()),
            };
            st.pose = st.pose.mix(&target, (dt * 22.0).min(1.0));
            out.push(swing(&mut st, state, dt).sh[0]);
        }
        compare::set(Rule::Jumparms, true);
        out
    }

    /// The largest change of the shoulder's turn in one frame over the last (rad a frame a frame).
    fn kick(a: &[f32]) -> f32 {
        a.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0, f32::max)
    }

    #[test]
    fn the_arms_swing_up_at_take_off_rather_than_whip_round() {
        let (old, new) = (shoulder(false), shoulder(true));
        // as it was: flung from the crouch to over his head in a frame or two
        assert!(kick(&old) > 0.8, "the old take-off kicks {}", kick(&old));
        assert!(kick(&new) < 0.3, "the swing kicks {} rad a frame a frame", kick(&new));
        // and they do get up over his head, nearly as high as they were flung
        let top = |a: &[f32]| a[17..60].iter().copied().fold(f32::MIN, f32::max);
        assert!(top(&new) > 0.9 * top(&old), "arms up to {} (were flung to {})", top(&new), top(&old));
        // before the jump and once it is over, nothing changes
        assert_eq!(old[..17], new[..17]);
        assert_eq!(old[100..], new[100..]);
    }
}
