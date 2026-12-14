//! The measures: plain functions of the frames kept (`rec::Frame`), each one number with where its
//! worst was. What each reads and why is in harness/docs/anim.md ("The measures").
use super::rec::*;
use super::super::*;

/// Which way is better for a measure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Better {
    Lower,
    Higher,
    /// neither: a change either way is reported (a timing, a ratio that should be near 1)
    Near(f32),
}

/// One measure of one check.
#[derive(Clone, Debug)]
pub(crate) struct M {
    pub(crate) name: String,
    pub(crate) value: f32,
    pub(crate) unit: &'static str,
    pub(crate) better: Better,
    /// where the worst of it was: the frame and what (a joint, a hand)
    pub(crate) at: String,
}

pub(crate) fn m(name: impl Into<String>, value: f32, unit: &'static str, better: Better, at: impl Into<String>) -> M {
    M { name: name.into(), value: if value.is_finite() { value } else { -1.0 }, unit, better, at: at.into() }
}

const HZ: f32 = 60.0;
const G: f32 = 9.81;

/// The frames of a window (from mark `a` to mark `b`, or to the end), each with a figure.
pub(crate) fn window<'a>(p: &'a Played, a: &str, b: Option<&str>) -> &'a [Frame] {
    let s = p.mark(a).unwrap_or(0).min(p.frames.len());
    let e = b.and_then(|b| p.mark(b)).unwrap_or(p.frames.len()).clamp(s, p.frames.len());
    &p.frames[s..e]
}

fn figs(f: &[Frame]) -> Vec<(usize, &Fig)> {
    f.iter().filter_map(|x| x.fig.as_ref().map(|g| (x.k, g))).collect()
}

/// A figure drawn in the world's own frame (the ragdoll's: its root at the origin, unturned).
/// Its points in "its own space" are then the world's, so the pops in its own space and the
/// root's are not measured across the frame it goes to or from that (the world jerk is).
fn worldly(g: &Fig) -> bool {
    g.root == V3::zeros()
}

/// The three frames' figures all in one kind of frame (`worldly`).
fn one_frame(w: &[(usize, &Fig)]) -> bool {
    w.iter().all(|x| worldly(x.1) == worldly(w[0].1))
}

fn local(g: &Fig, p: V3) -> V3 {
    g.rot.inverse() * (p - g.root) / g.scale.max(0.01)
}

/// Pops: the most any point of the pose (in the figure's own space, so his going along is not
/// counted) changes its velocity from one frame to the next, cm a frame per frame (the second
/// difference); and the root's in the world. A smooth movement at 60 frames a second changes
/// by well under a centimetre a frame; a snap moves the whole jump in one.
pub(crate) fn pops(f: &[Frame], out: &mut Vec<M>) {
    let g = figs(f);
    let (mut worst, mut at) = (0.0f32, String::new());
    let (mut root, mut rat) = (0.0f32, String::new());
    for w in g.windows(3) {
        if w[2].0 - w[0].0 != 2 || !(w[0].1.shown && w[1].1.shown && w[2].1.shown) || !one_frame(w) {
            continue;
        }
        for (i, name) in POINTS.iter().enumerate() {
            let d = local(w[2].1, w[2].1.p[i]) - 2.0 * local(w[1].1, w[1].1.p[i]) + local(w[0].1, w[0].1.p[i]);
            let cm = d.norm() * 100.0;
            if cm > worst {
                (worst, at) = (cm, format!("f{} {name}", w[1].0));
            }
        }
        let d = if worldly(w[0].1) { 0.0 } else { (w[2].1.root - 2.0 * w[1].1.root + w[0].1.root).norm() * 100.0 };
        if d > root {
            (root, rat) = (d, format!("f{}", w[1].0));
        }
    }
    out.push(m("pose_pop_cm", worst, "cm", Better::Lower, at));
    out.push(m("root_pop_cm", root, "cm", Better::Lower, rat));
}

/// The same for the joints' turns: the most a joint's turn in its parent changes its angular
/// velocity from one frame to the next, degrees a frame per frame.
pub(crate) fn rot_pops(f: &[Frame], out: &mut Vec<M>) {
    let g = figs(f);
    let (mut worst, mut at) = (0.0f32, String::new());
    for w in g.windows(3) {
        if w[2].0 - w[0].0 != 2 || w[0].1.joints.len() != w[2].1.joints.len() || w[1].1.joints.len() != w[2].1.joints.len() || !one_frame(w) {
            continue;
        }
        for j in 0..w[2].1.joints.len() {
            let (q0, q1, q2) = (w[0].1.joints[j].1, w[1].1.joints[j].1, w[2].1.joints[j].1);
            let v1 = (q0.inverse() * q1).scaled_axis();
            let v2 = (q1.inverse() * q2).scaled_axis();
            let d = (v2 - v1).norm().to_degrees();
            if d > worst {
                (worst, at) = (d, format!("f{} {}", w[1].0, w[1].1.joints[j].0));
            }
        }
    }
    out.push(m("rot_pop_deg", worst, "deg", Better::Lower, at));
}

/// Smoothness: the jerk (third derivative of place) of the head, the hands, the feet and the
/// pelvis in the world, m/s^3: the root mean square over the window and the peak.
pub(crate) fn jerk(f: &[Frame], out: &mut Vec<M>) {
    let g = figs(f);
    let pts = [("pelvis", PELVIS), ("head", HEAD), ("hand_l", WRIST[0]), ("hand_r", WRIST[1]), ("foot_l", ANKLE[0]), ("foot_r", ANKLE[1])];
    let (mut sum, mut n, mut peak, mut at) = (0.0f64, 0usize, 0.0f32, String::new());
    for w in g.windows(4) {
        if w[3].0 - w[0].0 != 3 {
            continue;
        }
        for (name, i) in pts {
            let j = (w[3].1.p[i] - 3.0 * w[2].1.p[i] + 3.0 * w[1].1.p[i] - w[0].1.p[i]) * HZ * HZ * HZ;
            let v = j.norm();
            sum += (v * v) as f64;
            n += 1;
            if v > peak {
                (peak, at) = (v, format!("f{} {name}", w[1].0));
            }
        }
    }
    let rms = if n > 0 { (sum / n as f64).sqrt() as f32 } else { 0.0 };
    out.push(m("jerk_rms", rms, "m/s3", Better::Lower, ""));
    out.push(m("jerk_peak", peak, "m/s3", Better::Lower, at));
}

/// Head stability: the head's acceleration in the world, root mean square (m/s^2), less what the
/// root's own acceleration accounts for (the vehicle or the gait's going along): how much the
/// head is shaken about over what carries it.
pub(crate) fn head_shake(f: &[Frame], out: &mut Vec<M>) {
    let g = figs(f);
    let (mut sum, mut n) = (0.0f64, 0usize);
    for w in g.windows(3) {
        if w[2].0 - w[0].0 != 2 {
            continue;
        }
        let a = (w[2].1.p[HEAD] - 2.0 * w[1].1.p[HEAD] + w[0].1.p[HEAD]) * HZ * HZ;
        let r = (w[2].1.p[PELVIS] - 2.0 * w[1].1.p[PELVIS] + w[0].1.p[PELVIS]) * HZ * HZ;
        let v = (a - r).norm();
        sum += (v * v) as f64;
        n += 1;
    }
    out.push(m("head_shake_rms", if n > 0 { (sum / n as f64).sqrt() as f32 } else { 0.0 }, "m/s2", Better::Lower, ""));
}

/// Secondary motion (how alive he looks): how far the chest and the head turn about their own
/// average over the window, degrees root mean square, and how far the head moves about its
/// average place in his own space, cm root mean square. Too little reads as wooden; there is no
/// "better" in general, so it is reported both ways (`Near` today's value).
pub(crate) fn liveliness(f: &[Frame], out: &mut Vec<M>) {
    let g = figs(f);
    if g.len() < 10 {
        return;
    }
    let names = ["chest", "head"];
    let mut angs = 0.0f64;
    let mut n = 0usize;
    for name in names {
        let qs: Vec<UnitQuaternion<f32>> = g.iter().filter_map(|(_, x)| x.joints.iter().find(|j| j.0 == name || (name == "chest" && j.0 == "chest2")).map(|j| j.1)).collect();
        if qs.is_empty() {
            continue;
        }
        // (the mean turn: the first, moved by the mean of the others' differences from it)
        let base = qs[0];
        let mean_v = qs.iter().map(|q| (base.inverse() * q).scaled_axis()).sum::<V3>() / qs.len() as f32;
        let mean = base * UnitQuaternion::from_scaled_axis(mean_v);
        for q in &qs {
            let d = mean.angle_to(q).to_degrees();
            angs += (d * d) as f64;
            n += 1;
        }
    }
    let heads: Vec<V3> = g.iter().map(|(_, x)| local(x, x.p[HEAD])).collect();
    let mean = heads.iter().sum::<V3>() / heads.len() as f32;
    let cm = (heads.iter().map(|h| (h - mean).norm_squared()).sum::<f32>() / heads.len() as f32).sqrt() * 100.0;
    let deg = if n > 0 { (angs / n as f64).sqrt() as f32 } else { 0.0 };
    out.push(m("life_turn_deg", deg, "deg", Better::Near(0.0), ""));
    out.push(m("life_head_cm", cm, "cm", Better::Near(0.0), ""));
}

/// Where he is drawn against where the simulation has him (the player on foot): the most the
/// drawn root is off it across the ground, cm, and the mean.
pub(crate) fn drawn_off(f: &[Frame], out: &mut Vec<M>) {
    let (mut worst, mut at, mut sum, mut n) = (0.0f32, String::new(), 0.0, 0);
    for x in f {
        let Some(g) = &x.fig else { continue };
        if x.seated || x.rag {
            continue;
        }
        let d = (g.root.x - x.sim_at.x).hypot(g.root.z - x.sim_at.z) * 100.0;
        sum += d;
        n += 1;
        if d > worst {
            (worst, at) = (d, format!("f{}", x.k));
        }
    }
    out.push(m("drawn_off_max_cm", worst, "cm", Better::Lower, at));
    out.push(m("drawn_off_mean_cm", if n > 0 { sum / n as f32 } else { 0.0 }, "cm", Better::Lower, ""));
}

/// The way the drawn figure faces against the way it goes (moving faster than 1 m/s): degrees,
/// mean and most. A figure that slides sideways or turns late reads here.
pub(crate) fn facing(f: &[Frame], out: &mut Vec<M>) {
    let g = figs(f);
    let (mut worst, mut at, mut sum, mut n) = (0.0f32, String::new(), 0.0, 0);
    for w in g.windows(2) {
        if w[1].0 - w[0].0 != 1 {
            continue;
        }
        let v = (w[1].1.root - w[0].1.root) * HZ;
        let sp = v.x.hypot(v.z);
        if sp < 1.0 {
            continue;
        }
        let fw = w[1].1.rot * V3::z();
        let d = crate::math::wrap_angle(fw.x.atan2(fw.z) - v.x.atan2(v.z)).abs().to_degrees();
        sum += d;
        n += 1;
        if d > worst {
            (worst, at) = (d, format!("f{}", w[1].0));
        }
    }
    if n > 0 {
        out.push(m("facing_lag_mean_deg", sum / n as f32, "deg", Better::Lower, ""));
        out.push(m("facing_lag_max_deg", worst, "deg", Better::Lower, at));
    }
}

/// Feet on the ground (on foot): a sole is down when it is within 3 cm of the surface under it.
/// `foot_slide_cm_s`: how far a planted foot's sole point drifts across the ground, cm for every
/// second it is planted (the heel or the ball, whichever is down); `sink_cm`: the deepest a sole
/// point goes into the ground; `float_cm`: the most the lower foot stays off the ground over any
/// half second (a figure that never touches down floats).
pub(crate) fn feet(f: &[Frame], out: &mut Vec<M>) {
    let g: Vec<(usize, &Fig)> = figs(f).into_iter().filter(|(_, x)| x.shown).collect();
    let (mut slide, mut planted, mut sink, mut sat) = (0.0f32, 0.0f32, 0.0f32, String::new());
    let (mut worst_slide, mut wat) = (0.0f32, String::new());
    for w in g.windows(2) {
        if w[1].0 - w[0].0 != 1 {
            continue;
        }
        for k in 0..2 {
            for (j, idx) in [HEEL[k], BALL[k]].into_iter().enumerate() {
                let h0 = w[0].1.p[idx].y - w[0].1.ground[k * 3 + j];
                let h1 = w[1].1.p[idx].y - w[1].1.ground[k * 3 + j];
                if -h1 * 100.0 > sink {
                    (sink, sat) = (-h1 * 100.0, format!("f{} {}", w[1].0, POINTS[idx]));
                }
                // (down, and not swinging through: a foot going forward against the hips is
                // in its swing however low it skims)
                let rel = (w[1].1.p[idx] - w[0].1.p[idx]) - (w[1].1.p[PELVIS] - w[0].1.p[PELVIS]);
                let swing = rel.xz().dot(&(w[1].1.rot * V3::z()).xz()) * HZ > 0.3;
                if h0 < 0.03 && h1 < 0.03 && !swing {
                    let d = (w[1].1.p[idx] - w[0].1.p[idx]).xz().norm() * 100.0;
                    slide += d / 2.0;
                    planted += 1.0 / HZ / 2.0;
                    if d * HZ > worst_slide {
                        (worst_slide, wat) = (d * HZ, format!("f{} {}", w[1].0, POINTS[idx]));
                    }
                }
            }
        }
    }
    let low: Vec<f32> = g.iter().map(|(_, x)| (0..2).flat_map(|k| [x.p[HEEL[k]].y - x.ground[k * 3], x.p[BALL[k]].y - x.ground[k * 3 + 1], x.p[TOE[k]].y - x.ground[k * 3 + 2]]).fold(f32::MAX, f32::min)).collect();
    let (mut float, mut fat) = (0.0f32, String::new());
    for (i, w) in low.windows(30).enumerate() {
        let least = w.iter().copied().fold(f32::MAX, f32::min) * 100.0;
        if least > float {
            (float, fat) = (least, format!("f{}", g[i].0));
        }
    }
    out.push(m("foot_slide_cm_s", if planted > 0.05 { slide / planted } else { 0.0 }, "cm/s", Better::Lower, ""));
    out.push(m("foot_slide_peak_cm_s", worst_slide, "cm/s", Better::Lower, wat));
    out.push(m("sink_cm", sink.max(0.0), "cm", Better::Lower, sat));
    out.push(m("float_cm", float.max(0.0), "cm", Better::Lower, fat));
}

/// The body's sanity: knees bent the wrong way (degrees, the most), a bone stretched or squashed
/// against its length at the window's first frame (percent, the most), a wrist inside his own
/// trunk (cm, the deepest, the trunk a rod from the pelvis to the neck 13 cm thick), and the
/// shins through each other (cm).
pub(crate) fn sanity(f: &[Frame], out: &mut Vec<M>) {
    let g = figs(f);
    let Some(first) = g.first() else { return };
    let bones: [(&str, usize, usize); 8] = [
        ("thigh_l", HIP[0], KNEE_P[0]), ("shin_l", KNEE_P[0], ANKLE[0]), ("upper_l", SHOULDER[0], ELBOW_P[0]), ("fore_l", ELBOW_P[0], WRIST[0]),
        ("thigh_r", HIP[1], KNEE_P[1]), ("shin_r", KNEE_P[1], ANKLE[1]), ("upper_r", SHOULDER[1], ELBOW_P[1]), ("fore_r", ELBOW_P[1], WRIST[1]),
    ];
    let rest: Vec<f32> = bones.iter().map(|b| (first.1.p[b.1] - first.1.p[b.2]).norm() / first.1.scale).collect();
    let (mut knee, mut kat, mut stretch, mut sat, mut inside, mut iat, mut shins, mut shat) = (0.0f32, String::new(), 0.0f32, String::new(), 0.0f32, String::new(), 0.0f32, String::new());
    for (k, x) in &g {
        // a knee: the shin swings back from the thigh's line; bent the wrong way, its foot goes
        // forward of that line (in the figure's own forward)
        let fwd = x.rot * V3::z();
        for s in 0..2 {
            let (h, kn, a) = (x.p[HIP[s]], x.p[KNEE_P[s]], x.p[ANKLE[s]]);
            let thigh = (kn - h).normalize();
            let shin = (a - kn).normalize();
            let bend = thigh.angle(&shin).to_degrees();
            // (the bend's side: a knee bends so the shin goes back of the thigh's line, that is
            // the knee forward of the line hip to ankle)
            let mid = h + (a - h) * ((kn - h).dot(&(a - h)) / (a - h).norm_squared().max(1e-6));
            let side = (kn - mid).dot(&fwd);
            if side < -0.005 && bend > knee {
                (knee, kat) = (bend, format!("f{k} knee_{}", ["l", "r"][s]));
            }
        }
        for (b, r) in bones.iter().zip(&rest) {
            let l = (x.p[b.1] - x.p[b.2]).norm() / x.scale;
            let pc = ((l - r) / r.max(1e-3)).abs() * 100.0;
            if pc > stretch {
                (stretch, sat) = (pc, format!("f{k} {}", b.0));
            }
        }
        let (a, b) = (x.p[PELVIS], x.p[NECK_P]);
        for s in 0..2 {
            let w = x.p[WRIST[s]];
            let t = ((w - a).dot(&(b - a)) / (b - a).norm_squared().max(1e-6)).clamp(0.0, 1.0);
            let depth = (0.13 * x.scale - (w - (a + (b - a) * t)).norm()) * 100.0;
            if depth > inside {
                (inside, iat) = (depth, format!("f{k} wrist_{}", ["l", "r"][s]));
            }
        }
        let d = seg_dist(x.p[KNEE_P[0]], x.p[ANKLE[0]], x.p[KNEE_P[1]], x.p[ANKLE[1]]);
        let depth = (0.09 * x.scale - d) * 100.0;
        if depth > shins {
            (shins, shat) = (depth, format!("f{k}"));
        }
    }
    out.push(m("knee_backward_deg", knee, "deg", Better::Lower, kat));
    out.push(m("bone_stretch_pct", stretch, "%", Better::Lower, sat));
    out.push(m("wrist_in_trunk_cm", inside, "cm", Better::Lower, iat));
    out.push(m("shins_cross_cm", shins, "cm", Better::Lower, shat));
}

/// The least distance between two segments.
pub(crate) fn seg_dist(p1: V3, q1: V3, p2: V3, q2: V3) -> f32 {
    let (d1, d2, r) = (q1 - p1, q2 - p2, p1 - p2);
    let (a, e, f) = (d1.dot(&d1), d2.dot(&d2), d2.dot(&r));
    let (s, t);
    if a <= 1e-9 && e <= 1e-9 {
        return r.norm();
    }
    if a <= 1e-9 {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(&r);
        if e <= 1e-9 {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(&d2);
            let den = a * e - b * b;
            let s0 = if den > 1e-9 { ((b * f - c * e) / den).clamp(0.0, 1.0) } else { 0.0 };
            let t0 = (b * s0 + f) / e;
            if t0 < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t0 > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            } else {
                t = t0;
                s = s0;
            }
        }
    }
    ((p1 + d1 * s) - (p2 + d2 * t)).norm()
}

/// The radius of a truncheon's shaft, of the head with its helmet about `Fig::crown`, of the
/// trunk about the pelvis-to-neck rod (as `wrist_in_trunk_cm`), of a thigh, a shin and an arm,
/// metres at the figure's own size.
const STICK_R: f32 = 0.018;
const CROWN_R: f32 = 0.125;
const TRUNK_R: f32 = 0.13;
const THIGH_R: f32 = 0.075;
const SHIN_R: f32 = 0.055;
const ARM_R: f32 = 0.05;

/// A police truncheon held by the figure (`Fig::stick`): how deep its shaft goes into his own
/// head and helmet, his trunk, his legs and his other arm (cm, the deepest frame), the least
/// room it leaves his head (cm, negative inside), and the share of the frames it was drawn in.
pub(crate) fn stick(f: &[Frame], out: &mut Vec<M>) {
    let g = figs(f);
    if !g.iter().any(|x| x.1.stick.is_some()) {
        return;
    }
    let (mut head, mut hat) = (0.0f32, String::new());
    let (mut clear, mut cat) = (f32::MAX, String::new());
    let (mut trunk, mut tat) = (0.0f32, String::new());
    let (mut legs, mut lat) = (0.0f32, String::new());
    let (mut arm, mut aat) = (0.0f32, String::new());
    let mut shown = 0usize;
    for (k, x) in &g {
        let Some([a, b]) = x.stick else { continue };
        shown += 1;
        let s = x.scale;
        let room = (seg_dist(a, b, x.crown[0], x.crown[1]) - (CROWN_R + STICK_R) * s) * 100.0;
        if room < clear {
            (clear, cat) = (room, format!("f{k}"));
        }
        if -room > head {
            (head, hat) = (-room, format!("f{k}"));
        }
        let d = ((TRUNK_R + STICK_R) * s - seg_dist(a, b, x.p[PELVIS], x.p[NECK_P])) * 100.0;
        if d > trunk {
            (trunk, tat) = (d, format!("f{k}"));
        }
        for sd in 0..2 {
            let side = ["l", "r"][sd];
            for (name, p, q, r) in [("thigh", HIP[sd], KNEE_P[sd], THIGH_R), ("shin", KNEE_P[sd], ANKLE[sd], SHIN_R)] {
                let d = ((r + STICK_R) * s - seg_dist(a, b, x.p[p], x.p[q])) * 100.0;
                if d > legs {
                    (legs, lat) = (d, format!("f{k} {name}_{side}"));
                }
            }
        }
        // (his other arm: the left; the truncheon is in his right hand)
        for (name, p, q) in [("upper_l", SHOULDER[0], ELBOW_P[0]), ("fore_l", ELBOW_P[0], WRIST[0])] {
            let d = ((ARM_R + STICK_R) * s - seg_dist(a, b, x.p[p], x.p[q])) * 100.0;
            if d > arm {
                (arm, aat) = (d, format!("f{k} {name}"));
            }
        }
    }
    out.push(m("stick_shown_pct", shown as f32 / g.len().max(1) as f32 * 100.0, "%", Better::Near(1.0), ""));
    out.push(m("stick_in_head_cm", head, "cm", Better::Lower, hat));
    out.push(m("stick_head_room_cm", if clear == f32::MAX { 0.0 } else { clear }, "cm", Better::Higher, cat));
    out.push(m("stick_in_trunk_cm", trunk, "cm", Better::Lower, tat));
    out.push(m("stick_in_legs_cm", legs, "cm", Better::Lower, lat));
    out.push(m("stick_in_arm_cm", arm, "cm", Better::Lower, aat));
}

/// The hands where posing meant them (`HandsAt`: the reins, the bars, a door's handle, a
/// gesture's hands), while it meant them altogether (weight 0.9 or more): the wrist's middle of
/// the hand against its goal, cm, the most and the mean.
pub(crate) fn hand_goals(f: &[Frame], out: &mut Vec<M>) {
    let (mut worst, mut at, mut sum, mut n) = (0.0f32, String::new(), 0.0, 0);
    for x in f {
        let Some(g) = &x.fig else { continue };
        for s in 0..2 {
            if g.goal[s].1 < 0.9 {
                continue;
            }
            let d = (g.p[WRIST[s]] - g.goal[s].0).norm() * 100.0;
            sum += d;
            n += 1;
            if d > worst {
                (worst, at) = (d, format!("f{} hand_{}", x.k, ["l", "r"][s]));
            }
        }
    }
    if n > 0 {
        out.push(m("hand_goal_max_cm", worst, "cm", Better::Lower, at));
        out.push(m("hand_goal_mean_cm", sum / n as f32, "cm", Better::Lower, ""));
    }
}

/// Contacts held with what he rides (the prop's named points): each of `pairs` is a point of
/// the figure and a point of the prop, measured on every frame of the window; cm, the most and
/// the mean.
pub(crate) fn contacts(f: &[Frame], pairs: &[(&str, usize, &str)], out: &mut Vec<M>) {
    for (name, idx, pt) in pairs {
        let (mut worst, mut at, mut sum, mut n) = (0.0f32, String::new(), 0.0, 0);
        for x in f {
            let (Some(g), Some(p)) = (&x.fig, &x.prop) else { continue };
            let Some(q) = p.pt(pt) else { continue };
            let d = (g.p[*idx] - q).norm() * 100.0;
            sum += d;
            n += 1;
            if d > worst {
                (worst, at) = (d, format!("f{}", x.k));
            }
        }
        if n > 0 {
            out.push(m(format!("{name}_max_cm"), worst, "cm", Better::Lower, at));
            out.push(m(format!("{name}_mean_cm"), sum / n as f32, "cm", Better::Lower, ""));
        }
    }
}

/// The prop's own feet or wheels on the ground: the deepest any is into it and the most any is
/// off it while it should be down (cm). `lift_ok`: points allowed off the ground (a wheelie's
/// front, a hoof in its swing) are left out by measuring the lowest of each pair only.
pub(crate) fn prop_ground(f: &[Frame], out: &mut Vec<M>, prefix: &str) {
    let (mut sink, mut sat, mut float, mut fat) = (0.0f32, String::new(), 0.0f32, String::new());
    let mut lows: Vec<(usize, f32)> = vec![];
    for x in f {
        let Some(p) = &x.prop else { continue };
        let mut low = f32::MAX;
        for (name, gy) in &p.ground {
            let Some(q) = p.pt(name) else { continue };
            let h = (q.y - gy) * 100.0;
            low = low.min(h);
            if -h > sink {
                (sink, sat) = (-h, format!("f{} {name}", x.k));
            }
        }
        if low < f32::MAX {
            lows.push((x.k, low));
        }
    }
    for w in lows.windows(20) {
        let least = w.iter().map(|x| x.1).fold(f32::MAX, f32::min);
        if least > float {
            (float, fat) = (least, format!("f{}", w[0].0));
        }
    }
    if !lows.is_empty() {
        out.push(m(format!("{prefix}_sink_cm"), sink, "cm", Better::Lower, sat));
        out.push(m(format!("{prefix}_float_cm"), float.max(0.0), "cm", Better::Lower, fat));
    }
}

/// Lean against the turn (a two-wheeler, a rider): over frames going faster than 2 m/s and
/// turning, the lean drawn (the prop's roll, or the figure's chest across its hips) over the
/// lean a turn of that speed and rate needs (atan(v w / g)); 1 is a balanced lean, under it
/// leans too little (stiff), over it too much. Also the most drawn, degrees.
pub(crate) fn lean(f: &[Frame], out: &mut Vec<M>, of_prop: bool) {
    lean_named(f, out, of_prop, "")
}

/// `lean`, its measures' names prefixed (`body_`: the figure's own lean, of a rider on a machine
/// that does not lean itself).
pub(crate) fn lean_named(f: &[Frame], out: &mut Vec<M>, of_prop: bool, pre: &str) {
    let (mut drawn, mut need, mut most) = (0.0f32, 0.0f32, 0.0f32);
    let frames: Vec<&Frame> = f.iter().filter(|x| x.prop.is_some() || !of_prop).collect();
    for w in frames.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (yaw, sp, roll) = if of_prop {
            let (p0, p1) = (a.prop.as_ref().unwrap(), b.prop.as_ref().unwrap());
            (crate::math::wrap_angle(p1.yaw - p0.yaw) * HZ, p1.speed, p1.roll)
        } else {
            let (Some(g0), Some(g1)) = (&a.fig, &b.fig) else { continue };
            let f0 = g0.rot * V3::z();
            let f1 = g1.rot * V3::z();
            // (his left, level: the figure's +x turned by its heading alone)
            let side = rot_y(f1.x.atan2(f1.z)) * V3::x();
            let up = (g1.p[NECK_P] - g1.p[PELVIS]).normalize();
            (crate::math::wrap_angle(f1.x.atan2(f1.z) - f0.x.atan2(f0.z)) * HZ, (g1.root - g0.root).xz().norm() * HZ, up.dot(&side).clamp(-1.0, 1.0).asin())
        };
        if sp < 2.0 || yaw.abs() < 0.15 {
            continue;
        }
        // (the lean a turn needs, signed the way the turn goes: a left turn (yaw up) leans left)
        let want = (sp * yaw / G).atan();
        drawn += roll * want.signum();
        need += want.abs();
        most = most.max(roll.abs().to_degrees());
    }
    if need > 0.0 {
        out.push(m(format!("{pre}lean_ratio"), drawn / need, "x", Better::Near(1.0), ""));
        out.push(m(format!("{pre}lean_max_deg"), most, "deg", Better::Near(0.0), ""));
    }
}

/// How long the pose takes to come to rest after a mark: the first frame after which every
/// point of the pose (in his own space) moves under 3 mm a frame for a fifth of a second,
/// seconds from the mark.
pub(crate) fn settle(p: &Played, from: &str, to: Option<&str>, name: &str, out: &mut Vec<M>) {
    let f = window(p, from, to);
    let g = figs(f);
    let mut still = 0;
    for (i, w) in g.windows(2).enumerate() {
        let most = (0..POINTS.len()).map(|j| (local(w[1].1, w[1].1.p[j]) - local(w[0].1, w[0].1.p[j])).norm()).fold(0.0f32, f32::max);
        still = if most < 0.003 { still + 1 } else { 0 };
        if still >= 12 {
            out.push(m(format!("{name}_settle_s"), (i + 1 - 12) as f32 / HZ, "s", Better::Near(0.0), ""));
            return;
        }
    }
    out.push(m(format!("{name}_settle_s"), g.len() as f32 / HZ, "s", Better::Near(0.0), "never settled"));
}

/// How long between two marks, seconds (a mount, a get-up).
pub(crate) fn span(p: &Played, a: &str, b: &str, name: &str, out: &mut Vec<M>) {
    if let (Some(x), Some(y)) = (p.mark(a), p.mark(b)) {
        out.push(m(format!("{name}_s"), (y as f32 - x as f32) / HZ, "s", Better::Near(0.0), ""));
    }
}

/// On the screen at the gameplay camera (a 1920 by 1080 picture): how far the pose moves
/// across the picture over its root's own movement, pixels a frame root mean square (how much
/// of the movement reads), and the share of frames his head or hips are off the picture.
pub(crate) fn screen(f: &[Frame], out: &mut Vec<M>) {
    let px = |c: &crate::gfx::Camera, p: V3| -> Option<(f32, f32)> {
        let fwd = (c.target - c.pos).normalize();
        let right = fwd.cross(&V3::y()).normalize();
        let up = right.cross(&fwd);
        let d = p - c.pos;
        let z = d.dot(&fwd);
        if z < 0.05 {
            return None;
        }
        let t = (c.fov * 0.5).tan();
        Some((960.0 + 540.0 * d.dot(&right) / (z * t), 540.0 - 540.0 * d.dot(&up) / (z * t)))
    };
    let (mut sum, mut n, mut off, mut all) = (0.0f64, 0usize, 0usize, 0usize);
    let pts = [HEAD, WRIST[0], WRIST[1], ANKLE[0], ANKLE[1], KNEE_P[0], KNEE_P[1], ELBOW_P[0], ELBOW_P[1], CHEST];
    for w in f.windows(2) {
        let (Some(a), Some(b)) = (&w[0].fig, &w[1].fig) else { continue };
        let (Some(ra), Some(rb)) = (px(&w[0].cam, a.p[PELVIS]), px(&w[1].cam, b.p[PELVIS])) else { continue };
        all += 1;
        let on = |p: (f32, f32)| (0.0..1920.0).contains(&p.0) && (0.0..1080.0).contains(&p.1);
        let hb = px(&w[1].cam, b.p[HEAD]);
        if !on(rb) || hb.is_none_or(|h| !on(h)) {
            off += 1;
        }
        for i in pts {
            let (Some(pa), Some(pb)) = (px(&w[0].cam, a.p[i]), px(&w[1].cam, b.p[i])) else { continue };
            let d = ((pb.0 - rb.0) - (pa.0 - ra.0)).hypot((pb.1 - rb.1) - (pa.1 - ra.1));
            sum += (d * d) as f64;
            n += 1;
        }
    }
    if all > 0 {
        out.push(m("screen_pose_px", if n > 0 { (sum / n as f64).sqrt() as f32 } else { 0.0 }, "px", Better::Near(0.0), ""));
        out.push(m("screen_off_pct", off as f32 * 100.0 / all as f32, "%", Better::Lower, ""));
    }
}

/// The figure's lean across the prop it sits on, degrees: how far his neck is to one side of
/// his hips in the prop's frame, root mean square and most (the rider's own movement on it).
pub(crate) fn rider_sway(f: &[Frame], out: &mut Vec<M>) {
    let (mut sum, mut n, mut most) = (0.0f32, 0, 0.0f32);
    for x in f {
        let (Some(g), Some(p)) = (&x.fig, &x.prop) else { continue };
        let up = p.rot.inverse() * (g.p[NECK_P] - g.p[PELVIS]);
        let a = up.x.atan2(up.y).to_degrees();
        sum += a * a;
        n += 1;
        most = most.max(a.abs());
    }
    if n > 0 {
        out.push(m("rider_sway_rms_deg", (sum / n as f32).sqrt(), "deg", Better::Near(0.0), ""));
        out.push(m("rider_sway_max_deg", most, "deg", Better::Near(0.0), ""));
    }
}

/// An animal's or a machine's own parts (`part:*`): the most any changes its velocity from one
/// frame to the next in the prop's own frame, cm a frame per frame (as `pops`), and its root's
/// in the world.
pub(crate) fn prop_pops(f: &[Frame], out: &mut Vec<M>) {
    let fr: Vec<(usize, &PropFig)> = f.iter().filter_map(|x| x.prop.as_ref().map(|p| (x.k, p))).collect();
    let (mut worst, mut at, mut root, mut rat) = (0.0f32, String::new(), 0.0f32, String::new());
    let loc = |p: &PropFig, q: V3| p.rot.inverse() * (q - p.at);
    for w in fr.windows(3) {
        if w[2].0 - w[0].0 != 2 {
            continue;
        }
        for (name, q2) in &w[2].1.pts {
            if !name.starts_with("part:") {
                continue;
            }
            let (Some(q1), Some(q0)) = (w[1].1.pt(name), w[0].1.pt(name)) else { continue };
            let d = (loc(w[2].1, *q2) - 2.0 * loc(w[1].1, q1) + loc(w[0].1, q0)).norm() * 100.0;
            if d > worst {
                (worst, at) = (d, format!("f{} {}", w[1].0, &name[5..]));
            }
        }
        let d = (w[2].1.at - 2.0 * w[1].1.at + w[0].1.at).norm() * 100.0;
        if d > root {
            (root, rat) = (d, format!("f{}", w[1].0));
        }
    }
    if fr.len() > 2 {
        out.push(m("parts_pop_cm", worst, "cm", Better::Lower, at));
        out.push(m("body_pop_cm", root, "cm", Better::Lower, rat));
    }
}

/// An animal's feet (`foot*`): a hoof or paw within 3 cm of the ground is planted; how far a
/// planted one drifts across it, cm for every second planted, and the fastest.
pub(crate) fn prop_feet(f: &[Frame], out: &mut Vec<M>) {
    let fr: Vec<(usize, &PropFig)> = f.iter().filter_map(|x| x.prop.as_ref().map(|p| (x.k, p))).collect();
    let (mut slide, mut planted, mut peak, mut at) = (0.0f32, 0.0f32, 0.0f32, String::new());
    for w in fr.windows(2) {
        if w[1].0 - w[0].0 != 1 {
            continue;
        }
        for (name, gy) in &w[1].1.ground {
            if !name.starts_with("foot") {
                continue;
            }
            let (Some(a), Some(b)) = (w[0].1.pt(name), w[1].1.pt(name)) else { continue };
            let g0 = w[0].1.ground.iter().find(|g| g.0 == *name).map_or(*gy, |g| g.1);
            // (not swinging through: a foot going forward against the body)
            let rel = (b - a) - (w[1].1.at - w[0].1.at);
            let swing = rel.xz().dot(&(w[1].1.rot * V3::z()).xz()) * HZ > 0.3;
            if a.y - g0 < 0.03 && b.y - gy < 0.03 && !swing {
                let d = (b - a).xz().norm() * 100.0;
                slide += d;
                planted += 1.0 / HZ;
                if d * HZ > peak {
                    (peak, at) = (d * HZ, format!("f{} {name}", w[1].0));
                }
            }
        }
    }
    if planted > 0.0 {
        out.push(m("hoof_slide_cm_s", slide / planted, "cm/s", Better::Lower, ""));
        out.push(m("hoof_slide_peak_cm_s", peak, "cm/s", Better::Lower, at));
    }
}

/// The pops (`pops`, `rot_pops`) in the frames about a mark (6 before, 12 after), named for it:
/// the snap where the pose changes state.
pub(crate) fn edge(p: &Played, mark: &str, out: &mut Vec<M>) {
    let Some(i) = p.mark(mark) else { return };
    let (s, e) = (i.saturating_sub(6), (i + 12).min(p.frames.len()));
    let mut o = vec![];
    pops(&p.frames[s..e], &mut o);
    rot_pops(&p.frames[s..e], &mut o);
    for x in o {
        if x.name == "pose_pop_cm" || x.name == "rot_pop_deg" || x.name == "root_pop_cm" {
            out.push(m(format!("{mark}.{}", x.name), x.value, x.unit, x.better, x.at));
        }
    }
}

/// Two men of a fight through each other (`Frame::other`, two-figure): the head (a ball of
/// `aim::HEAD_R` about its middle) and each fist (a ball of `aim::FIST_R` about the forearm's
/// end, `wrist_*`: where a punch's goal is, `aim::ARM`, and the probe's fist) of either man against the other's trunk (a rod from the pelvis to the neck,
/// `aim::TRUNK_R` thick, its round top at the foot of his neck) and head: how deep the deepest went, cm, and the share of the frames
/// with the two together that have any of it past 2 cm (a fist on a man is at his surface).
pub(crate) fn clip(f: &[Frame], out: &mut Vec<M>) {
    use crate::boxing::aim::{FIST_R, HEAD_R, TRUNK_R};
    let (mut worst, mut at, mut n, mut deep) = (0.0f32, String::new(), 0usize, 0usize);
    for x in f {
        let (Some(a), Some(b)) = (&x.fig, &x.other) else { continue };
        if !a.shown || !b.shown {
            continue;
        }
        n += 1;
        let mut most = 0.0f32;
        for (me, him, who) in [(a, b, "his"), (b, a, "other's")] {
            // (the rod's round top comes to the foot of his neck, not round his chin)
            let (p, q) = (him.p[PELVIS], him.p[NECK_P]);
            let q = q - (q - p).normalize() * TRUNK_R * him.scale;
            for (i, r, part) in [(HEAD, HEAD_R, "head"), (WRIST[0], FIST_R, "fist_l"), (WRIST[1], FIST_R, "fist_r")] {
                let c = me.p[i];
                let in_trunk = TRUNK_R * him.scale + r * me.scale - seg_dist(c, c, p, q);
                let in_head = HEAD_R * him.scale + r * me.scale - (c - him.p[HEAD]).norm();
                let d = in_trunk.max(in_head) * 100.0;
                most = most.max(d);
                if d > worst {
                    (worst, at) = (d, format!("f{} {who} {part} in {}", x.k, if in_trunk >= in_head { "trunk" } else { "head" }));
                }
            }
        }
        deep += (most > 2.0) as usize;
    }
    if n == 0 {
        return;
    }
    out.push(m("clip_max_cm", worst.max(0.0), "cm", Better::Lower, at));
    out.push(m("clip_frames_pct", deep as f32 / n as f32 * 100.0, "%", Better::Lower, ""));
}

/// A man bowed over on his feet (not on the floor): the trunk's lean off
/// the upright (pelvis to neck), the most, degrees; the longest stretch it stays past 25°,
/// seconds; and the most his hips come down from their height at the window's first frame, cm.
/// A blow taken is a short stagger that comes back to the guard; a bow held is the fault.
pub(crate) fn bow(f: &[Frame], out: &mut Vec<M>) {
    let (mut worst, mut at, mut run, mut longest, mut lat, mut drop, mut dat) = (0.0f32, String::new(), 0usize, 0usize, String::new(), 0.0f32, String::new());
    let mut hip0: Option<f32> = None;
    for x in f {
        let Some(g) = x.fig.as_ref().filter(|g| g.shown && !worldly(g)) else { continue };
        if x.rag || x.seated {
            run = 0;
            continue;
        }
        let up = g.p[NECK_P] - g.p[PELVIS];
        let lean = (up.y / up.norm().max(1e-4)).clamp(-1.0, 1.0).acos().to_degrees();
        if lean > worst {
            (worst, at) = (lean, format!("f{}", x.k));
        }
        run = if lean > 25.0 { run + 1 } else { 0 };
        if run > longest {
            (longest, lat) = (run, format!("to f{}", x.k));
        }
        let ground = g.ground.iter().cloned().fold(f32::MIN, f32::max);
        let hip = g.p[PELVIS].y - ground;
        let h0 = *hip0.get_or_insert(hip);
        if (h0 - hip) * 100.0 > drop {
            (drop, dat) = ((h0 - hip) * 100.0, format!("f{}", x.k));
        }
    }
    out.push(m("bow_max_deg", worst, "deg", Better::Lower, at));
    out.push(m("bow_held_s", longest as f32 / HZ, "s", Better::Lower, lat));
    out.push(m("hip_drop_cm", drop, "cm", Better::Lower, dat));
}

/// A man carried along the ground with both feet on it (knocked back, or put down by a blow
/// and carried off his feet with it; not a ragdoll's physics): the frames in which he goes at
/// 1 m/s and more and both his feet (heel or ball within 3 cm of the ground) glide over it
/// with him (each at 0.7 of his speed or more), as a board slides, seconds in all; and the fastest such glide, cm/s. A man knocked back steps, and one
/// knocked down goes over his planted feet before the blow carries him off them.
pub(crate) fn carried(f: &[Frame], out: &mut Vec<M>) {
    let (mut glide, mut fastest, mut at, mut seen) = (0usize, 0.0f32, String::new(), false);
    for w in f.windows(2) {
        let (Some(a), Some(b)) = (&w[0].fig, &w[1].fig) else { continue };
        if w[1].seated || worldly(b) || worldly(a) || !a.shown || !b.shown {
            continue;
        }
        seen = true;
        let foot = |s: usize| {
            let down = [HEEL[s], BALL[s]].iter().zip([b.ground[3 * s], b.ground[3 * s + 1]]).any(|(&i, g)| b.p[i].y - g < 0.03);
            let v = [HEEL[s], BALL[s]].iter().map(|&i| (b.p[i] - a.p[i]).xz().norm() * HZ).fold(f32::MAX, f32::min);
            (down, v)
        };
        let ((d0, v0), (d1, v1)) = (foot(0), foot(1));
        // (carried: going over 1 m/s, and both feet down going with him, not one planted under
        // a step or a run)
        let go = (b.root - a.root).xz().norm() * HZ;
        if go > 1.0 && d0 && d1 && v0.min(v1) > 0.7 * go {
            glide += 1;
            if v0.min(v1) > fastest {
                (fastest, at) = (v0.min(v1), format!("f{}", w[1].k));
            }
        }
    }
    if !seen {
        return;
    }
    out.push(m("carried_glide_s", glide as f32 / HZ, "s", Better::Lower, ""));
    out.push(m("carried_glide_peak_cm_s", fastest * 100.0, "cm/s", Better::Lower, at));
}
