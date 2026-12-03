//! A stage's action (`act <action> <mark>`, docs/story/actions.md): when he has got where the
//! stage wanted him, the controls are the scene's while he walks the last step to where the
//! thing is done from, turns to it and does it (a gesture of the whole body, `gesture.rs`), the
//! camera drawing in a little; Space skips it. What it leaves (a fire lit, a bale carried or put
//! down) is done at its moment, or at once when it is skipped. And the fires lit so kept going
//! from then on, over the scene's end and a reload (`kept_fires`).
use super::*;
use crate::gesture::{action_reach, BED, EXAMINE, KINDLE, KINDLE_CATCH, LIFT, LIFT_GRAB, PEER, RISE, SETDOWN, SETDOWN_LET};
use crate::math::V3;
use crate::world::PropKind;

/// An action under way.
#[derive(Clone, Debug)]
pub(super) struct ActRun {
    /// The gesture (`gesture::EXAMINE` ...), and the mark it is done at.
    pub(super) g: u8,
    mark: String,
    /// The point it is done at (a rope's end, a fire's middle, a bale's), where he stands to do
    /// it and the way he faces.
    at: (f32, f32),
    stand: (f32, f32),
    heading: f32,
    /// Seconds into the gesture; below zero while he walks the last step and turns.
    pub(super) t: f32,
    walked: f32,
    /// Where he is on the way there: kept here, not taken back from the simulation, which would
    /// push him off the thing (a bale, the wagon's side) every frame.
    pos: Option<(f32, f32)>,
    /// His speed on the way, m/s (likewise his own: the simulation stops him every frame).
    v: f32,
    /// What it leaves has been done (the fire lit, the bale taken up or put down).
    left: bool,
    /// The camera as play had it when the action began (its eye and what it looked at), eased
    /// from.
    cam0: Option<([f32; 3], [f32; 3])>,
    cam_k: f32,
    /// The side of him the action's camera is on (a unit bearing from where he stands to do
    /// it): play's own if there is room for a camera there, else the nearest that has.
    bear: (f32, f32),
    /// The picture has been handed back to play's camera (once: `act_finish` may be asked twice).
    handed: bool,
}

/// How far from him the action's camera stands, metres, and the least it makes do with before
/// it looks for another side of him.
const ACT_CAM: f32 = 2.9;
const ACT_CAM_LEAST: f32 = 2.2;

/// How fast he walks the last step, m/s.
const STEP_V: f32 = 1.2;

/// Flags of the fires lit by `kindle`, kept going: `lit:<scene>:<mark>`.
const LIT: &str = "lit:";

impl Director {
    /// He has got where the stage wanted him: the action begins (`Phase::Act`).
    pub(super) fn act_begin(&mut self, sim: &mut Cued, st: &StageDef) -> Option<Phase> {
        let (action, mark, _) = st.act.as_ref()?;
        let g = gesture_code(action);
        let (tx, tz, _) = self.mark(mark)?;
        // where it is done from: along a tether's rope, square on to a bale's side, or from the
        // side the stage brought him to it (its own mark), else from where he is
        let prop = sim.props().iter().filter(|p| (p.x - tx).hypot(p.z - tz) < 0.8).min_by(|a, b| (a.x - tx).hypot(a.z - tz).total_cmp(&(b.x - tx).hypot(b.z - tz)));
        let (px, pz) = (sim.him().x, sim.him().z);
        let unit = |x: f32, z: f32| {
            let l = x.hypot(z);
            if l > 1e-3 { Some((x / l, z / l)) } else { None }
        };
        let (at, u) = match prop.map(|p| (p.kind, p.x, p.z, p.yaw)) {
            Some((PropKind::Tether, x, z, yaw)) if g == EXAMINE => (crate::act::tether_end(x, z, yaw), crate::act::rope_dir(yaw)),
            Some((PropKind::Bale, x, z, yaw)) if g == LIFT => {
                // (its length is across him: he comes at it from the side he is on)
                let n = (yaw.sin(), yaw.cos());
                let s = if (px - x) * n.0 + (pz - z) * n.1 >= 0.0 { 1.0 } else { -1.0 };
                ((x, z), (n.0 * s, n.1 * s))
            }
            _ => {
                let own = match &st.verb {
                    Verb::Go { mark, .. } | Verb::Fetch { mark, .. } | Verb::Deliver { mark, .. } => self.mark(mark).map(|m| (m.0, m.1)),
                    _ => None,
                };
                let u = own.and_then(|(mx, mz)| unit(mx - tx, mz - tz).filter(|_| (mx - tx).hypot(mz - tz) > 0.5)).or_else(|| unit(px - tx, pz - tz)).unwrap_or((0.0, 1.0));
                ((tx, tz), u)
            }
        };
        // (`rise`: he comes out of the doorway at the mark, facing away from it)
        let heading = if g == RISE { u.0.atan2(u.1) } else { (-u.0).atan2(-u.1) };
        // the thing is this far ahead of his feet, and (`examine`'s rope end, in his right hand)
        // a little to his right; the varder's doorway from the foot of its steps (`crate::varder`)
        let (ox, oz) = match g {
            EXAMINE => (-0.12, action_reach(g)),
            PEER => (0.0, 1.40),
            BED => (0.0, crate::varder::FOOT_UP - crate::varder::FRONT),
            RISE => (0.0, crate::varder::FRONT - crate::varder::FOOT_DOWN),
            _ => (0.0, action_reach(g)),
        };
        let (f, left) = ((heading.sin(), heading.cos()), (heading.cos(), -heading.sin()));
        let stand = (at.0 - f.0 * oz - left.0 * ox, at.1 - f.1 * oz - left.1 * ox);
        let cam0 = Some(([sim.shot().pos.x, sim.shot().pos.y, sim.shot().pos.z], [sim.shot().target.x, sim.shot().target.y, sim.shot().target.z]));
        let bear = act_bearing(&**sim, g, stand, (sim.shot().pos.x - stand.0, sim.shot().pos.z - stand.1));
        // (not walking off anywhere now)
        if sim.him().car.is_none() {
            sim.cue(Cue::Him(HimCue::Halt));
        }
        // (`rise`: he is in the varder, at the foot of its steps as far as the town knows, and
        // comes out: no walk up to it)
        let t = if g == RISE {
            teleport(sim, stand.0, stand.1, heading);
            self.bed.inside = false;
            0.0
        } else {
            -1.0
        };
        Some(Phase::Act(Box::new(ActRun { g, mark: mark.clone(), at, stand, heading, t, walked: 0.0, pos: None, v: sim.him().speed.min(4.5), left: false, cam0, cam_k: 0.0, bear, handed: false })))
    }

    /// One frame of an action: the last step, the turn, the gesture, what it leaves; skipped,
    /// all of it at once.
    pub(super) fn tick_act(&mut self, sim: &mut Cued, mut a: Box<ActRun>, dt: f32) -> (Phase, bool) {
        self.control = true;
        if self.skip_key {
            self.act_finish(sim, &mut a);
            return (Phase::Act(a), true);
        }
        // (on a trap or in a motor: down first)
        if sim.him().car.is_some() {
            sim.cue(Cue::Him(HimCue::GetDown));
            return (Phase::Act(a), false);
        }
        if sim.him().boarding || sim.him().down || sim.him().dead {
            return (Phase::Act(a), false);
        }
        let len = crate::gesture::once(a.g).unwrap_or(3.0);
        let (px, pz, ph) = (sim.him().x, sim.him().z, sim.him().heading);
        if a.t < 0.0 {
            // the last step: slowing into it, and turning to it
            a.walked += dt;
            let (mut x, mut z) = *a.pos.get_or_insert((px, pz));
            let (dx, dz) = (a.stand.0 - x, a.stand.1 - z);
            let d = dx.hypot(dz);
            // (facing, at what pace, his legs moved over how long)
            let (heading, speed, stride);
            if d > 0.03 && a.walked < 8.0 {
                let want = (STEP_V).min(0.3 + d * 1.8);
                let v = a.v + (want - a.v).clamp(-4.0 * dt, 3.0 * dt);
                a.v = v;
                let step = (v * dt).min(d);
                x += dx / d * step;
                z += dz / d * step;
                a.pos = Some((x, z));
                // (facing where he walks, and the thing as he comes up to it)
                let walk_h = dx.atan2(dz);
                let k = smooth(d, 0.15, 0.6);
                let face = lerp_angle(a.heading, walk_h, k);
                heading = lerp_angle(ph, face, (7.0 * dt).min(1.0));
                (speed, stride) = (v, dt);
            } else {
                if a.walked >= 8.0 || d <= 0.03 {
                    (x, z) = a.stand;
                    a.pos = Some(a.stand);
                }
                let err = wrap(a.heading - ph);
                let mut hd = lerp_angle(ph, a.heading, (6.0 * dt).min(1.0));
                if err.abs() < 0.07 {
                    hd = a.heading;
                    a.t = 0.0;
                    self.act_gesture(Some(a.g), 0.0);
                }
                heading = hd;
                (speed, stride) = (0.0, 0.0);
            }
            sim.cue(Cue::Him(HimCue::Step { x, z, heading, speed, dt: stride, still: Still::Moves }));
        } else {
            a.t += dt;
            sim.cue(Cue::Him(HimCue::Step { x: a.stand.0, z: a.stand.1, heading: a.heading, speed: 0.0, dt: 0.0, still: Still::Moves }));
            self.act_gesture(Some(a.g), a.t);
            self.act_moments(sim, &mut a, dt);
        }
        self.act_camera(&**sim, &mut a, dt);
        if a.t >= len {
            self.act_finish(sim, &mut a);
            return (Phase::Act(a), true);
        }
        (Phase::Act(a), false)
    }

    /// Ladjo's gesture is the action's (or, `None`, his own again).
    fn act_gesture(&mut self, g: Option<u8>, t: f32) {
        let Some(run) = self.run.as_mut() else { return };
        match g {
            Some(g) => {
                run.ladjo.gesture = g;
                run.ladjo.gesture_t = t;
                run.ladjo.line_g = false;
                // (his head is the action's: he looks at what he is doing)
                run.ladjo.look = Some("ahead".into());
            }
            None => {
                run.ladjo.gesture = run.ladjo.base;
                run.ladjo.gesture_t = 10.0;
                run.ladjo.look = None;
            }
        }
    }

    /// The moments of an action: the match struck and the fire catching, the bale off the
    /// ground and on it, and their sounds.
    fn act_moments(&mut self, sim: &mut Cued, a: &mut ActRun, dt: f32) {
        let (t0, t) = (a.t - dt, a.t);
        let at = |m: f32| t0 < m && t >= m;
        match a.g {
            KINDLE => {
                if at(2.84) {
                    sim.cue(Cue::Show(Fx::Sound { name: "strike", vol: 0.7 }));
                }
                if at(4.62) {
                    sim.cue(Cue::Show(Fx::Sound { name: "blow", vol: 0.5 }));
                }
                // a wisp off the match as it goes in
                if at(3.55) {
                    let y = ground_y(a.at.0, a.at.1);
                    sim.cue(Cue::Show(Fx::Smoke { p: crate::math::v3(a.at.0, y + 0.25, a.at.1), dark: false }));
                }
                if t >= KINDLE_CATCH && !a.left {
                    self.act_leave(sim, a);
                }
            }
            LIFT if t >= LIFT_GRAB && !a.left => self.act_leave(sim, a),
            SETDOWN if t >= SETDOWN_LET && !a.left => self.act_leave(sim, a),
            _ => {}
        }
    }

    /// What the action leaves: the fire lit (and kept going), the bale in his arms, the bale on
    /// the ground (a tethered horse by it goes to it and eats).
    fn act_leave(&mut self, sim: &mut Cued, a: &mut ActRun) {
        a.left = true;
        match a.g {
            KINDLE => {
                let flag = lit_flag(self.scene_id().unwrap_or_default(), &a.mark);
                self.st.flags.insert(flag.clone());
                self.lit.retain(|f| f.0 != flag);
                self.lit.push((flag, a.at.0, a.at.1, self.time));
            }
            LIFT => {
                // the bale on the mark goes up in his arms
                let (x, z) = a.at;
                if let Some(id) = sim.props().iter().find(|p| p.kind == PropKind::Bale && (p.x - x).hypot(p.z - z) < 1.2).map(|p| p.id) {
                    sim.cue(Cue::Prop(PropCue::Take(id)));
                    if let Some(run) = self.run.as_mut() {
                        run.props.retain(|p| *p != id);
                    }
                }
                sim.cue(Cue::Him(HimCue::Carry(true)));
                sim.cue(Cue::Show(Fx::Sound { name: "step", vol: 0.6 }));
            }
            SETDOWN => {
                sim.cue(Cue::Him(HimCue::Carry(false)));
                let (x, z) = a.at;
                let id = sim.cue(Cue::Prop(PropCue::Put { kind: PropKind::Bale, at: (x, z), yaw: a.heading })).id();
                if let Some(run) = self.run.as_mut() {
                    run.props.push(id);
                }
                sim.cue(Cue::Horse(HorseCue::Feed(x, z)));
                sim.cue(Cue::Show(Fx::Sound { name: "step", vol: 0.8 }));
            }
            _ => {}
        }
    }

    /// The action done, or skipped: whatever it leaves is left, he is where it left him and his
    /// gesture is his own again.
    pub(super) fn act_finish(&mut self, sim: &mut Cued, a: &mut ActRun) {
        if !a.left && matches!(a.g, KINDLE | LIFT | SETDOWN) {
            self.act_leave(sim, a);
        }
        if a.t < 0.0 && sim.him().car.is_none() {
            teleport(sim, a.stand.0, a.stand.1, a.heading);
        }
        // (`bed` leaves him in the varder, not drawn, until `rise`, the scene's end or a dip)
        if a.g == BED {
            self.bed.inside = true;
        }
        self.act_gesture(None, 0.0);
        if let Some(run) = self.run.as_mut() {
            run.ladjo.gesture_t = 10.0;
        }
        sim.cue(Cue::Him(HimCue::NoGesture));
        // the picture goes back to play's camera, on the side of him the action's was, eased
        // (`camera.rs` `hand_back`)
        if !std::mem::replace(&mut a.handed, true) {
            if sim.him().car.is_none() {
                sim.cue(Cue::CameraYaw((-a.bear.0).atan2(-a.bear.1)));
            }
            self.hand_back(sim, true);
        }
    }

    /// A stage with an action passed over (`story skip`): what it leaves is left all the same.
    pub(super) fn act_skipped(&mut self, sim: &mut Cued, st: &StageDef) {
        if let Some(Phase::Act(mut a)) = self.act_begin(sim, st) {
            a.t = 0.0;
            self.act_finish(sim, &mut a);
        }
    }

    /// The camera while he does it: play's own, drawn in a little closer and lower and turned
    /// onto the thing he is at, eased into from where it was; from the side of him play's was
    /// on, or where there is no room for it there (the wagon's own side, at its door: it stood
    /// in his head) from the nearest side that has (`act_bearing`). When the action is over the
    /// picture is eased back to play's own (`act_finish`).
    fn act_camera(&mut self, sim: &dyn Known, a: &mut ActRun, dt: f32) {
        let Some((eye0, at0)) = a.cam0 else { return };
        a.cam_k = (a.cam_k + dt / 1.1).min(1.0);
        let k = smooth(a.cam_k, 0.0, 1.0);
        let (sx, sz) = a.stand;
        let gy = ground_y(sx, sz);
        // what it looks at: between him and the thing, low (for `peer`, up at the door)
        let (lx, lz) = (sx * 0.55 + a.at.0 * 0.45, sz * 0.55 + a.at.1 * 0.45);
        let look_h = if matches!(a.g, PEER | BED | RISE) { 1.6 } else { 0.85 };
        let target = crate::math::v3(lx, gy + look_h, lz);
        // from its side of him, nearer than play's: about 3 m off him, a little over his head
        // (not through the wagon or a wall: tried from where he stands, outside the thing)
        let (ux, uz) = a.bear;
        let h = act_cam_height(a.g);
        let reach = act_reach(sim, (sx, sz), h, (ux, uz));
        let ex = sx + ux * reach;
        let ez = sz + uz * reach;
        let eye = crate::math::v3(ex, (ground_y(ex, ez) + h).max(gy + h), ez);
        let mix = |p: [f32; 3], q: V3| [p[0] + (q.x - p[0]) * k, p[1] + (q.y - p[1]) * k, p[2] + (q.z - p[2]) * k];
        self.camera = Some((mix(eye0, eye), mix(at0, target), GAME_FOV));
    }

    /// Every frame: the fires `kindle` lit, kept going wherever the story is (each a flag in the
    /// save, so they are alight again after a reload): small flames growing into a fire over
    /// the first seconds, wood smoke, the crackle of it near.
    pub(super) fn kept_fires(&mut self, sim: &mut Cued, dt: f32) {
        // (each flag found where its scene's mark is, once)
        let flags: Vec<String> = self.st.flags.iter().filter(|f| f.starts_with(LIT)).cloned().collect();
        self.lit.retain(|f| flags.contains(&f.0));
        for f in flags {
            if self.lit.iter().any(|l| l.0 == f) {
                continue;
            }
            let mut it = f[LIT.len()..].splitn(2, ':');
            let (Some(scene), Some(mark)) = (it.next(), it.next()) else { continue };
            if let Some((x, z)) = mark_in(scene, mark) {
                self.lit.push((f.clone(), x, z, f32::MIN));
            }
        }
        if self.lit.is_empty() {
            return;
        }
        let tick = (self.time / 0.12).floor() != ((self.time - dt) / 0.12).floor();
        if !tick {
            return;
        }
        let (px, pz) = (sim.him().x, sim.him().z);
        let (cp, ct) = (sim.shot().pos, sim.shot().target);
        for &(_, x, z, since) in &self.lit {
            let d = (x - px).hypot(z - pz);
            if d > 90.0 {
                continue;
            }
            let age = if since == f32::MIN { 100.0 } else { self.time - since };
            // catching: a flicker in the kindling, then taking hold over five seconds or so
            let k = 0.12 + 0.88 * smooth(age, 0.4, 6.5);
            let y = ground_y(x, z);
            let a = self.time * 5.1;
            let r = 0.06 + 0.19 * k;
            sim.cue(Cue::Show(Fx::Hearth { p: crate::math::v3(x + a.sin() * r, y + 0.1, z + a.cos() * r * 0.9), k }));
            // (smoke first and thicker while it catches: then a thread of it)
            let every = if k < 0.6 { 1.1 } else { 2.2 };
            if (self.time / every).fract() < 0.12 / every {
                sim.cue(Cue::Show(Fx::Smoke { p: crate::math::v3(x, y + 0.6 + 0.4 * k, z), dark: false }));
            }
            // a crackle near it, from its side of him
            if d < 16.0 && (self.time * 7.3 + x).sin() > 0.55 - 0.35 * k {
                let vol = (1.0 - d / 16.0).powi(2) * (0.25 + 0.5 * k);
                let (fx_, fz_) = (ct.x - cp.x, ct.z - cp.z);
                let fl = fx_.hypot(fz_).max(1e-3);
                let (dx, dz) = (x - cp.x, z - cp.z);
                let dl = dx.hypot(dz).max(1e-3);
                let pan = -((dx * -fz_ + dz * fx_) / (dl * fl)).clamp(-1.0, 1.0);
                sim.cue(Cue::Show(Fx::SoundAt { name: "crackle", vol, pan }));
            }
        }
    }
}

/// How high over the ground where he stands an action's camera is.
fn act_cam_height(g: u8) -> f32 {
    if matches!(g, PEER | BED | RISE) { 1.9 } else { 1.75 }
}

/// How far out from where he stands an action's camera can be on a side of him (a unit
/// bearing): `ACT_CAM`, or as far as there is before anything built.
fn act_reach(sim: &dyn Known, stand: (f32, f32), h: f32, u: (f32, f32)) -> f32 {
    let from = crate::math::v3(stand.0, ground_y(stand.0, stand.1) + h, stand.1);
    sim.world().ray_boxes(from, crate::math::v3(u.0, 0.0, u.1), ACT_CAM + 0.3).map_or(ACT_CAM, |hit| (hit - 0.3).clamp(0.9, ACT_CAM))
}

/// The side of him an action's camera is on: `play` (where play's camera is from where he
/// will stand) if it can stand `ACT_CAM_LEAST` off him there, else the least turn round him,
/// either way, to where it can; with nowhere to, where it has most room.
fn act_bearing(sim: &dyn Known, g: u8, stand: (f32, f32), play: (f32, f32)) -> (f32, f32) {
    let b0 = if play.0.hypot(play.1) > 0.01 { play.0.atan2(play.1) } else { 0.0 };
    let h = act_cam_height(g);
    let mut best = (b0, -1.0f32);
    for k in std::iter::once(0.0f32).chain((1..=12).flat_map(|k| [k as f32, -(k as f32)])) {
        let b = b0 + k * PI / 12.0;
        let room = act_reach(sim, stand, h, (b.sin(), b.cos()));
        if room >= ACT_CAM_LEAST {
            return (b.sin(), b.cos());
        }
        if room > best.1 {
            best = (b, room);
        }
    }
    (best.0.sin(), best.0.cos())
}

/// The flag that keeps the fire `kindle` lit at a scene's mark alight.
pub(super) fn lit_flag(scene: &str, mark: &str) -> String {
    format!("{LIT}{scene}:{mark}")
}

/// Where a scene's mark is in the town (as the scene would find it when it began), for a fire
/// a finished scene lit.
fn mark_in(scene: &str, mark: &str) -> Option<(f32, f32)> {
    let sc = story().scene(scene)?;
    let m = sc.marks.iter().find(|m| m.id == mark)?;
    let p = sc.place(&m.place)?;
    let spot = places::find(&p.name).or_else(|| p.fallback.as_deref().and_then(places::find))?;
    Some(match m.frame {
        Frame::Front => spot.front(m.a, m.b),
        Frame::Centre => (spot.cx + m.a, spot.cz + m.b),
    })
}

fn smooth(t: f32, a: f32, b: f32) -> f32 {
    crate::math::smooth(t, a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gesture::once;

    /// The scene whose stages have the actions.
    const SCENE: &str = "02-the-green";
    const DT: f32 = 1.0 / 60.0;

    /// The scene begun, its stage that has `action`, and him a couple of paces from where it
    /// is done (as the stage would have brought him).
    fn stage_with(action: &str) -> (Director, Sim, StageDef) {
        let mut sim = Sim::new(20281);
        let mut d = Director::default();
        assert!(d.start(&mut sim.cued(), SCENE, true), "{:?}", d.errors);
        d.update(&mut sim.cued(), DT);
        let st = story().scene(SCENE).unwrap().stages.iter().find(|s| s.act.as_ref().is_some_and(|a| a.0 == action)).unwrap_or_else(|| panic!("no stage of {SCENE} has `act {action}`")).clone();
        let (x, z, _) = d.mark(&st.act.as_ref().unwrap().1).expect("the action's mark");
        teleport(&mut sim.cued(), x + 1.6, z + 0.9, 0.3);
        (d, sim, st)
    }

    /// The action played from its beginning to its end, `each` frame looked at; as it ended,
    /// and how long it took.
    fn play(d: &mut Director, sim: &mut Sim, st: &StageDef, mut each: impl FnMut(&Director, &Sim, &ActRun)) -> (Box<ActRun>, f32) {
        let Some(Phase::Act(mut a)) = d.act_begin(&mut sim.cued(), st) else { panic!("{:?} does not begin", st.act) };
        let len = once(a.g).expect("an action is a gesture played once");
        for f in 1..=((9.0 + len) / DT) as usize {
            d.time += DT;
            let (ph, done) = d.tick_act(&mut sim.cued(), a, DT);
            let Phase::Act(b) = ph else { panic!("{:?} left its phase", st.act) };
            a = b;
            let p = &sim.posing().him;
            assert!(d.control, "the controls are the scene's while he does it");
            assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite() && p.heading.is_finite(), "{:?}: he is nowhere", st.act);
            assert!((p.x - a.stand.0).hypot(p.z - a.stand.1) < 4.0, "{:?}: he walks off from it", st.act);
            each(d, sim, &a);
            if done {
                return (a, f as f32 * DT);
            }
        }
        panic!("{:?} never ends", st.act);
    }

    fn bale_at(sim: &Sim, at: (f32, f32)) -> bool {
        sim.props.iter().any(|p| p.kind == PropKind::Bale && (p.x - at.0).hypot(p.z - at.1) < 1.2)
    }

    /// What an action leaves behind it, to compare one way of doing it with another.
    fn left(d: &Director, sim: &Sim, a: &ActRun) -> (Vec<String>, bool, bool, usize) {
        (d.st.flags.iter().cloned().collect(), sim.him().carry, bale_at(sim, a.at), d.lit.len())
    }

    /// Each action a stage can have: he walks the last step, turns to the thing and does it,
    /// the whole gesture long; he ends stood where it is done from, facing it, the thing as far
    /// ahead of his feet as the gesture reaches, and his gesture is his own again.
    #[test]
    fn every_action_of_a_stage_is_walked_up_to_done_and_ended() {
        for action in ["peer", "examine", "kindle", "lift", "setdown"] {
            let (mut d, mut sim, st) = stage_with(action);
            let (a, took) = play(&mut d, &mut sim, &st, |_, _, _| {});
            let len = once(a.g).unwrap();
            assert_eq!(a.g, gesture_code(action), "{action}");
            assert!(took >= len && took < len + 8.5, "{action}: {took} s for a gesture of {len} s");
            let p = &sim.posing().him;
            assert!((p.x, p.z) == a.stand && p.heading == a.heading && p.speed == 0.0, "{action}: he ends at {:?} facing {}, not {:?} facing {}", (p.x, p.z), p.heading, a.stand, a.heading);
            // the thing is ahead of him, as far as his hands go to it
            let (fx, fz) = (a.heading.sin(), a.heading.cos());
            let ahead = (a.at.0 - a.stand.0) * fx + (a.at.1 - a.stand.1) * fz;
            let reach = if action == "peer" { 1.40 } else { action_reach(a.g) };
            assert!((ahead - reach).abs() < 1e-3, "{action}: the thing {ahead} m ahead of him, his reach {reach}");
            assert_eq!(p.perf.gesture, 0, "{action}: the gesture is over");
            let ladjo = &d.run.as_ref().unwrap().ladjo;
            assert!(ladjo.gesture == ladjo.base && ladjo.look.is_none(), "{action}: his gesture and his look are his own again");
        }
    }

    /// What each leaves, at its moment and not before: `kindle` a fire that is kept going,
    /// `lift` the bale in his arms and off the ground, `setdown` a bale on the ground and his
    /// arms empty; `peer` and `examine` nothing.
    #[test]
    fn an_action_leaves_what_it_does_at_its_moment() {
        for action in ["peer", "examine"] {
            let (mut d, mut sim, st) = stage_with(action);
            let (flags, props) = (d.st.flags.clone(), sim.props.len());
            play(&mut d, &mut sim, &st, |_, _, _| {});
            assert!(d.st.flags == flags && sim.props.len() == props && !sim.him().carry && d.lit.is_empty(), "{action} leaves something");
        }

        let (mut d, mut sim, st) = stage_with("kindle");
        let flag = lit_flag(SCENE, &st.act.as_ref().unwrap().1);
        let (a, _) = play(&mut d, &mut sim, &st, |d, _, a| assert_eq!(d.st.flags.contains(&flag), a.t >= KINDLE_CATCH, "the fire and the match, {} s in", a.t));
        assert!(d.lit.iter().any(|l| l.0 == flag && (l.1, l.2) == a.at), "the fire is kept where it was lit: {:?}", d.lit);
        // (and it burns from then on)
        sim.take_shown();
        for _ in 0..60 {
            d.time += DT;
            d.kept_fires(&mut sim.cued(), DT);
        }
        let hearth = |f: &Fx| matches!(f, Fx::Hearth { p, k } if (p.x - a.at.0).hypot(p.z - a.at.1) < 0.4 && (0.0..=1.0).contains(k));
        assert!(sim.shown().iter().any(hearth), "no flames at the hearth");

        let (mut d, mut sim, st) = stage_with("lift");
        let hay = d.mark(&st.act.as_ref().unwrap().1).map(|m| (m.0, m.1)).unwrap();
        assert!(bale_at(&sim, hay) && !sim.him().carry, "the scene puts a bale out to lift");
        let (a, _) = play(&mut d, &mut sim, &st, |_, sim, a| assert_eq!((sim.him().carry, bale_at(sim, a.at)), (a.t >= LIFT_GRAB, a.t < LIFT_GRAB), "the bale, {} s in", a.t));
        assert!(sim.him().carry && !bale_at(&sim, a.at));

        let (mut d, mut sim, st) = stage_with("setdown");
        sim.rig().him.carry = true;
        let (a, _) = play(&mut d, &mut sim, &st, |_, sim, a| assert_eq!((sim.him().carry, bale_at(sim, a.at)), (a.t < SETDOWN_LET, a.t >= SETDOWN_LET), "the bale, {} s in", a.t));
        let bale = sim.props.iter().find(|p| p.kind == PropKind::Bale && (p.x, p.z) == a.at).expect("the bale where he set it down");
        assert!(bale.keep && bale.y.is_finite() && d.run.as_ref().unwrap().props.contains(&bale.id), "the bale is the scene's, and stays");
    }

    /// Skipped, with Space as he does it or with the whole stage passed over, an action leaves
    /// what it leaves played through, and him where it is done from.
    #[test]
    fn a_skipped_action_leaves_the_same() {
        for action in ["kindle", "lift", "setdown"] {
            let carrying = action == "setdown";
            let (mut d, mut sim, st) = stage_with(action);
            sim.rig().him.carry = carrying;
            let (a, _) = play(&mut d, &mut sim, &st, |_, _, _| {});
            let played = left(&d, &sim, &a);

            // Space, on the way up to it
            let (mut d, mut sim, st) = stage_with(action);
            sim.rig().him.carry = carrying;
            let Some(Phase::Act(b)) = d.act_begin(&mut sim.cued(), &st) else { panic!() };
            let (ph, _) = d.tick_act(&mut sim.cued(), b, DT);
            d.skip_key = true;
            let Phase::Act(b) = ph else { panic!() };
            let (ph, done) = d.tick_act(&mut sim.cued(), b, DT);
            let Phase::Act(b) = ph else { panic!() };
            assert!(done, "{action}: Space ends it");
            assert_eq!(left(&d, &sim, &b), played, "{action}, skipped with Space");
            assert!((sim.him().x, sim.him().z) == b.stand && sim.posing().him.perf.gesture == 0, "{action}: skipped, he is where it is done from");

            // the stage passed over
            let (mut d, mut sim, st) = stage_with(action);
            sim.rig().him.carry = carrying;
            d.act_skipped(&mut sim.cued(), &st);
            assert_eq!(left(&d, &sim, &a), played, "{action}, its stage passed over");
        }
    }

    /// `bed` and `rise` as a stage's actions: up into the varder, where he stays (not drawn)
    /// until `rise` brings him out, which begins at once, with no walk up to it.
    #[test]
    fn bed_leaves_him_in_the_varder_and_rise_brings_him_out() {
        let (mut d, mut sim, mut st) = stage_with("peer");
        let mark = st.act.as_ref().unwrap().1.clone();
        st.act = Some(("bed".into(), mark.clone(), 0));
        assert!(!d.bed.inside);
        let (a, _) = play(&mut d, &mut sim, &st, |_, _, _| {});
        assert!(a.g == BED && d.bed.inside, "bed leaves him inside");
        st.act = Some(("rise".into(), mark, 0));
        let Some(Phase::Act(b)) = d.act_begin(&mut sim.cued(), &st) else { panic!("rise does not begin") };
        assert!(b.g == RISE && b.t == 0.0 && !d.bed.inside && (sim.him().x, sim.him().z) == b.stand, "rise begins where he comes out, at once");
        let (b, took) = play(&mut d, &mut sim, &st, |_, _, _| {});
        assert!(!d.bed.inside && (took - once(RISE).unwrap()).abs() < 2.0 * DT, "rise is its gesture long: {took} s");
        assert_eq!(sim.him().heading, b.heading);
    }
}
