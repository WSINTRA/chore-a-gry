//! The story's camera: a lens as a field of view, the subject of a shot, and where the camera is
//! for a cut scene's shot and for a talk. Moved out of `director.rs` as it was (AGILE.md 10.3).
use crate::footing::{self, Asker, Hint};
use super::*;

/// Vertical field of view of a lens on a 35 mm frame (24 mm tall).
pub(crate) fn lens_fov(mm: f32) -> f32 {
    2.0 * (12.0 / mm.clamp(8.0, 400.0)).atan()
}

/// Where a point is in the picture of a camera at `eye` looking at `at` with vertical field of
/// view `fov`, on a 16:9 frame: (across, up), each -1 to 1 from edge to edge; None behind it.
pub(crate) fn in_picture((eye, at, fov): ([f32; 3], [f32; 3], f32), p: [f32; 3]) -> Option<(f32, f32)> {
    let v3 = |a: [f32; 3]| crate::math::v3(a[0], a[1], a[2]);
    let f = (v3(at) - v3(eye)).try_normalize(1e-6)?;
    let r = f.cross(&crate::math::v3(0.0, 1.0, 0.0)).try_normalize(1e-6)?;
    let u = r.cross(&f);
    let v = v3(p) - v3(eye);
    let z = v.dot(&f);
    if z < 0.05 {
        return None;
    }
    let t = (fov / 2.0).tan();
    Some((v.dot(&r) / z / (t * 16.0 / 9.0), v.dot(&u) / z / t))
}

/// How much of the picture's height the letterbox leaves, as the `in_picture` range (-PIC_Y to
/// PIC_Y): the bars take a little over a tenth of it each.
pub(crate) const PIC_Y: f32 = 0.78;

/// The game's own camera: 58 degrees.
pub const GAME_FOV: f32 = 58.0 * PI / 180.0;

/// Where a shot's camera stands, moved from where the shot puts it so that it sees its subject:
/// `turn` further round the subject (radians), or from a mark `side` metres to its right; and
/// `lift` metres higher. Chosen when the shot begins (`t0`) and kept for the shot.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Aim {
    pub(super) t0: f32,
    turn: f32,
    side: f32,
    lift: f32,
}

/// How high something in the road stands, for the camera to see over it or not.
fn car_top(kind: CarKind) -> f32 {
    match kind {
        CarKind::Bus => 3.0,
        CarKind::Horsebox => 3.3,
        CarKind::Van | CarKind::Swat => 2.1,
        CarKind::Jeep => 1.8,
        CarKind::Trap => 1.7,
        _ => 1.45,
    }
}

/// Whether the camera at `eye` sees `at`: no wall or anything built, no vehicle, nobody and no
/// horse in between. `people` (`Human::id`, 0 for him) and `cars` are the subjects themselves,
/// which do not count; nor does anything within a few centimetres of either end.
pub(crate) fn clear_view(sim: &dyn Known, eye: [f32; 3], at: [f32; 3], people: &[u32], cars: &[u32]) -> bool {
    let o = crate::math::v3(eye[0], eye[1], eye[2]);
    let d = crate::math::v3(at[0] - eye[0], at[1] - eye[1], at[2] - eye[2]);
    let len = d.norm();
    if len < 0.2 {
        return true;
    }
    let n = d / len;
    // (the end at the subject: its own vehicle or body is not in the way)
    let far = len - 0.35;
    if sim.world().ray_boxes(o, n, far).is_some() {
        return false;
    }
    // the point of the line `t` along it, and how far along the line a point (x, z) is nearest
    let at_t = |t: f32| (eye[0] + n.x * t, eye[1] + n.y * t, eye[2] + n.z * t);
    let nearest = |x: f32, z: f32| {
        let h2 = n.x * n.x + n.z * n.z;
        if h2 < 1e-6 {
            0.0
        } else {
            (((x - eye[0]) * n.x + (z - eye[2]) * n.z) / h2).clamp(0.0, far)
        }
    };
    // somebody standing (or sat) in between: a post 0.28 m round from the feet to the head
    let body = |x: f32, z: f32, y0: f32, top: f32, r: f32| {
        let t = nearest(x, z);
        if t < 0.15 {
            return false;
        }
        let (px, py, pz) = at_t(t);
        (px - x).hypot(pz - z) < r && py > y0 && py < y0 + top
    };
    if !people.contains(&0) {
        match sim.his_car() {
            None if body(sim.him().x, sim.him().z, sim.him().y, 1.8, 0.28) => return false,
            // (sat up on a trap he stands over it: his body is in the way where it is not)
            Some(c) => {
                let s = if c.driver == crate::sim::Driver::Player { crate::sim::seat_local(c.kind) } else { crate::sim::passenger_local(c.kind) };
                let (x, z) = c.local(s.0, s.1);
                if body(x, z, c.y() + s.2 - 0.1, 1.05, 0.3) {
                    return false;
                }
            }
            _ => {}
        }
    }
    let reach = len + 6.0;
    for h in sim.people().iter().filter(|h| !h.dead && !people.contains(&h.id)) {
        if (h.x - eye[0]).abs() > reach || (h.z - eye[2]).abs() > reach {
            continue;
        }
        let top = if crate::gesture::seat(h.pose).is_some() { 1.35 } else { 1.8 };
        if body(h.x, h.z, h.y, top, 0.28) {
            return false;
        }
    }
    for hs in crate::animals::of(sim).horses.iter().filter(|h| !h.away) {
        if (hs.x - eye[0]).abs() > reach || (hs.z - eye[2]).abs() > reach {
            continue;
        }
        let gy = footing::at(hs.x, hs.z, Asker::Walker, Hint::NONE).y;
        // the body and the head and neck ahead of it
        for f in [-0.6f32, 0.3, 1.1] {
            let (x, z) = (hs.x + hs.h.sin() * f * hs.spot.scale, hs.z + hs.h.cos() * f * hs.spot.scale);
            if body(x, z, gy + 0.5, 1.5 * hs.spot.scale, 0.45) {
                return false;
            }
        }
    }
    // a vehicle: its box in its own frame, as high as it stands
    for c in sim.cars().iter().filter(|c| !cars.contains(&c.id)) {
        if (c.x - eye[0]).abs() > reach || (c.z - eye[2]).abs() > reach {
            continue;
        }
        let sp = c.kind.spec();
        let (hl, hw) = (sp.len * 0.5, sp.w * 0.5);
        let (lx, lz) = c.to_local(eye[0], eye[2]);
        let (ex, ez) = c.to_local(eye[0] + n.x * far, eye[2] + n.z * far);
        let (dx, dz) = (ex - lx, ez - lz);
        let (mut t0, mut t1) = (0.0f32, 1.0f32);
        let mut miss = false;
        for (o, d, lim) in [(lx, dx, hw), (lz, dz, hl)] {
            if d.abs() < 1e-6 {
                if o.abs() > lim {
                    miss = true;
                }
            } else {
                let (mut a, mut b) = ((-lim - o) / d, (lim - o) / d);
                if a > b {
                    std::mem::swap(&mut a, &mut b);
                }
                t0 = t0.max(a);
                t1 = t1.min(b);
            }
        }
        if miss || t0 > t1 {
            continue;
        }
        // (in its box from above: the line's lowest point over it is under its roof)
        let gy = c.y();
        let y = eye[1] + n.y * far * t0.min(t1).max(0.0);
        let y2 = eye[1] + n.y * far * t1;
        if y.min(y2) < gy + car_top(c.kind) && t1 * far > 0.15 {
            return false;
        }
    }
    true
}

/// Seconds the picture takes to go back from an action's camera to play's own.
const RETURN: f32 = 0.6;

/// The picture on its way back to play's camera: from where the story's camera had it (eye,
/// what it looked at, field of view), `t` seconds ago. It begins when the story lets go of the
/// camera and is over `RETURN` seconds later, or as soon as the story takes the camera again.
#[derive(Clone, Copy, Debug)]
pub(super) struct Back {
    from: ([f32; 3], [f32; 3], f32),
    t: f32,
}

impl Director {
    /// The story hands the picture back to play's camera. Play's camera is put to its own
    /// framing where he now is, at once (`Sim::camera_hand_back`: he may have been turned,
    /// walked or put somewhere while the story had the picture, and play's camera left looking
    /// into a wall). `eased`: the picture goes over to it from the story's camera in `RETURN`
    /// seconds (an action's camera is play's own drawn in: no cut); otherwise at once (a cut
    /// scene ends on a cut).
    pub(super) fn hand_back(&mut self, sim: &mut Cued, eased: bool) {
        sim.cue(Cue::CameraBack);
        self.back = match (eased, self.camera) {
            (true, Some(from)) => Some(Back { from, t: 0.0 }),
            _ => None,
        };
    }

    /// The picture is being handed back (a cut scene over, a scene jumped to or begun under a
    /// dip): if the scene's next stage from `from` (past any `wait`s and stages passed over)
    /// is a place he is to reach on foot, play's camera looks along the way to it, so that W
    /// walks him towards it (first-ten.md FT6, the rule `facegoal`). The camera is framed
    /// afresh from there (`Cue::CameraBack` looks round for room if it has none). Nothing in a
    /// vehicle, nor when the next stage is anything else.
    pub(super) fn face_ahead(&mut self, sim: &mut Cued, from: usize) {
        if !crate::compare::on(crate::compare::Rule::Facegoal) || sim.him().car.is_some() {
            return;
        }
        let Some(run) = self.run.as_ref() else { return };
        let sc = &story().scenes[run.sc];
        let Some(st) = sc.stages.iter().skip(from).find(|s| self.st.holds(&s.cond) && !matches!(s.verb, Verb::Wait { .. })) else { return };
        let to = match &st.verb {
            Verb::Go { mark, .. } | Verb::Fetch { mark, .. } | Verb::Deliver { mark, .. } => self.mark(mark).map(|m| (m.0, m.1)),
            Verb::Talk { cast, .. } => self.actor_pos(&**sim, cast).map(|p| (p.0, p.1)),
            _ => None,
        };
        let Some((x, z)) = to else { return };
        let (dx, dz) = (x - sim.him().x, z - sim.him().z);
        if dx.hypot(dz) < 1.0 {
            return;
        }
        sim.cue(Cue::CameraYaw(dx.atan2(dz)));
        sim.cue(Cue::CameraBack);
    }

    /// Each frame, before the stages: the camera a hand-back had last frame is not the story's.
    pub(super) fn back_begin(&mut self) {
        if self.back.is_some() {
            self.camera = None;
        }
    }

    /// Each frame, after the stages: the picture on its way back to play's camera (`Back`).
    pub(super) fn back_tick(&mut self, sim: &dyn Known, dt: f32) {
        let Some(mut b) = self.back.take() else { return };
        b.t += dt;
        // (over; or the story has the camera or the controls again: a cut scene, a
        // conversation, an action)
        if b.t >= RETURN || self.camera.is_some() || self.control {
            return;
        }
        let k = ease(b.t / RETURN);
        let mix = |p: [f32; 3], q: crate::math::V3| [p[0] + (q.x - p[0]) * k, p[1] + (q.y - p[1]) * k, p[2] + (q.z - p[2]) * k];
        let fov = GAME_FOV * sim.fov_scale();
        self.camera = Some((mix(b.from.0, sim.shot().pos), mix(b.from.1, sim.shot().target), b.from.2 + (fov - b.from.2) * k));
        self.back = Some(b);
    }

    /// Where a subject is: (x, z, heading, height of its middle above the ground).
    pub(super) fn subject(&self, sim: &dyn Known, id: &str) -> Option<(f32, f32, f32, f32)> {
        if id == self.me() {
            if let Some(c) = sim.his_car() {
                // where he sits
                // (at the wheel, or a passenger: beside the driver, or on a bus in the saloon)
                let s = if c.driver == crate::sim::Driver::Player { crate::sim::seat_local(c.kind) } else { crate::sim::passenger_local(c.kind) };
                let (x, z) = c.local(s.0, s.1);
                return Some((x, z, c.h, s.2 + 0.1));
            }
            return Some((sim.him().x, sim.him().z, sim.him().heading, 1.0));
        }
        if let Some((x, z, h)) = self.actor_pos(sim, id) {
            let pose = self.run.as_ref().and_then(|r| r.actors.iter().find(|a| a.cast == id)).map(|a| a.pose);
            // (sat on the ground his middle is lower still than on a seat)
            let mid = match pose {
                Some(Pose::SitGround) => 0.42,
                Some(p) if p.sat() => 0.75,
                _ => 1.0,
            };
            return Some((x, z, h, mid));
        }
        if let Some(vid) = self.vehicle(id) {
            if let Some(c) = sim.car(vid) {
                return Some((c.x, c.z, c.h, 1.0));
            }
        }
        self.mark(id).map(|(x, z, h)| (x, z, h, 1.0))
    }

    /// The camera of the cut scene's shot now. Where the shot first wants it is checked when the
    /// shot begins: if a wall, a vehicle or somebody else stands between it and the subject, it
    /// goes round the subject (or, on a mark, steps aside and up) to where it sees it, and keeps
    /// there for the shot (`Aim`).
    pub(super) fn cut_camera(&mut self, sim: &dyn Known, c: &mut CutRun) {
        let Some((t0, s)) = &c.shot else { return };
        if c.aim.is_none_or(|a| a.t0 != *t0) {
            c.aim = Some(self.aim_shot(sim, s, *t0));
        }
        let k = ease((c.t - t0) / s.dur.max(0.01));
        self.camera = self.shot_camera_aimed(sim, s, k, c.aim.unwrap_or_default());
    }

    /// The subjects of a shot (their humans, his vehicle or the vehicle itself), which do not
    /// block their own view, and the points the camera must see: their faces, or the middle of a
    /// vehicle or a mark.
    fn shot_sees(&self, sim: &dyn Known, s: &Shot) -> (Vec<u32>, Vec<u32>, Vec<[f32; 3]>) {
        let (mut people, mut cars, mut pts) = (vec![], vec![], vec![]);
        for o in &s.on {
            if o == self.me() {
                people.push(0);
                cars.extend(sim.him().car);
            } else if let Some(a) = self.run.as_ref().and_then(|r| r.actors.iter().find(|a| &a.cast == o)) {
                people.push(a.id);
            } else if let Some(v) = self.vehicle(o) {
                cars.push(v);
            }
            let close = matches!(s.framing.as_str(), "xclose" | "close" | "mclose" | "medium");
            match self.eyes(sim, o) {
                Some(e) if close || self.vehicle(o).is_none() => pts.push(if close { e } else { [e[0], e[1] - 0.5, e[2]] }),
                _ => {
                    if let Some((x, z, _, up)) = self.subject(sim, o) {
                        pts.push([x, footing::at(x, z, Asker::Walker, Hint::NONE).y + up, z]);
                    }
                }
            }
        }
        (people, cars, pts)
    }

    /// Where a shot's camera sees its subjects from: the shot as written if it can, else the
    /// nearest way round (or aside) that can.
    fn aim_shot(&self, sim: &dyn Known, s: &Shot, t0: f32) -> Aim {
        let (people, cars, pts) = self.shot_sees(sim, s);
        let sees = |aim: Aim| -> bool {
            [0.0f32, 1.0].iter().all(|&k| match self.shot_camera_aimed(sim, s, k, aim) {
                Some((eye, _, _)) => pts.iter().all(|p| clear_view(sim, eye, *p, &people, &cars)),
                None => true,
            })
        };
        let tries: Vec<Aim> = if s.from.is_some() {
            let mut v = vec![];
            for lift in [0.0f32, 0.6, 1.3] {
                for side in [0.0f32, 0.8, -0.8, 1.6, -1.6, 2.6, -2.6] {
                    v.push(Aim { t0, turn: 0.0, side, lift });
                }
            }
            v
        } else {
            // round the subject at the height the shot wants first, then a little higher, and
            // only then well above: lifted 0.9 m at the 2.2 m of an 85 mm close-up it looked 22
            // degrees down, over the face at the ground behind (03's offer, the author's report)
            const ROUND: [f32; 7] = [0.0, 20.0, -20.0, 40.0, -40.0, 60.0, -60.0];
            const FAR: [f32; 4] = [90.0, -90.0, 125.0, -125.0];
            let ways = ROUND.iter().map(|d| (*d, 0.0)).chain(ROUND.iter().map(|d| (*d, 0.35))).chain(FAR.iter().map(|d| (*d, 0.0))).chain(FAR.iter().map(|d| (*d, 0.35))).chain(ROUND.iter().chain(FAR.iter()).map(|d| (*d, 0.9)));
            ways.map(|(d, lift)| Aim { t0, turn: d.to_radians(), side: 0.0, lift }).collect()
        };
        tries.into_iter().find(|a| sees(*a)).unwrap_or(Aim { t0, ..Aim::default() })
    }

    /// The camera of a shot, `k` of the way through its move, turned round the subject or
    /// stepped aside from its mark (`Aim`).
    fn shot_camera_aimed(&self, sim: &dyn Known, s: &Shot, k: f32, aim: Aim) -> Option<([f32; 3], [f32; 3], f32)> {
        let subs: Vec<(f32, f32, f32, f32)> = s.on.iter().filter_map(|o| self.subject(sim, o)).collect();
        if subs.is_empty() {
            return None;
        }
        let n = subs.len() as f32;
        let (tx, tz) = (subs.iter().map(|q| q.0).sum::<f32>() / n, subs.iter().map(|q| q.1).sum::<f32>() / n);
        let mid = subs.iter().map(|q| q.3).sum::<f32>() / n;
        let size = FRAMINGS.iter().find(|f| f.0 == s.framing).map_or(2.0, |f| f.1);
        // what is framed: a face is high on the figure, a wide shot is about the place
        // (a little above the middle of the frame: the letterbox takes its top and bottom)
        let look_h = match s.framing.as_str() {
            "xclose" | "close" => mid + 0.64,
            "mclose" => mid + 0.56,
            "medium" => mid + 0.35,
            "full" => mid,
            "wide" => 1.3,
            _ => 2.0,
        };
        let fov = lens_fov(s.lens);
        let mut h = size;
        let mut facing = subs[0].2;
        if subs.len() > 1 {
            // a two-shot: from the side of the line between them that the first faces
            let (dx, dz) = (subs[1].0 - subs[0].0, subs[1].1 - subs[0].1);
            let sep = dx.hypot(dz);
            h = h.max((sep + 1.4) / 1.6);
            let mut perp = (dz, -dx);
            if perp.0 * subs[0].2.sin() + perp.1 * subs[0].2.cos() < 0.0 {
                perp = (-perp.0, -perp.1);
            }
            facing = perp.0.atan2(perp.1);
        }
        let gy = footing::at(tx, tz, Asker::Walker, Hint::NONE).y;
        let target = [tx, gy + look_h, tz];
        let (mut dist, mut angle, mut height) = (h / (2.0 * (fov / 2.0).tan()), s.angle.to_radians(), s.height);
        match s.mv {
            CamMove::Push(m) => dist -= m * k,
            CamMove::Pull(m) => dist += m * k,
            CamMove::Pan(deg) => angle += deg.to_radians() * k,
            CamMove::Rise(m) => height = if height < 0.0 { look_h } else { height } + m * k,
            CamMove::Still => {}
        }
        if height < 0.0 {
            height = match s.framing.as_str() {
                "wide" => 2.2,
                "xwide" => 9.0,
                "full" => 1.5,
                _ => look_h,
            };
        }
        if let Some(m) = &s.from {
            let (mx, mz, _) = self.mark(m)?;
            let (dx, dz) = (tx - mx, tz - mz);
            let d = dx.hypot(dz).max(0.01);
            let (push, side) = match s.mv {
                CamMove::Push(v) => (v * k, 0.0),
                CamMove::Pull(v) => (-v * k, 0.0),
                CamMove::Pan(deg) => (0.0, deg * k * 0.05),
                _ => (0.0, 0.0),
            };
            let side = side + aim.side;
            let (px, pz) = (mx + dx / d * push + dz / d * side, mz + dz / d * push - dx / d * side);
            let h = if s.height < 0.0 { 1.6 } else { height } + aim.lift;
            return Some(([px, footing::at(px, pz, Asker::Walker, Hint::NONE).y + h, pz], target, fov));
        }
        let height = height + aim.lift;
        let a = facing + angle + aim.turn;
        let (mut px, mut pz) = (tx + a.sin() * dist, tz + a.cos() * dist);
        // keep the camera out of buildings: come in along the line to the subject
        let dir = crate::math::v3(px - tx, 0.0, pz - tz);
        if let Some(n) = dir.try_normalize(1e-4) {
            let from = crate::math::v3(tx, gy + height.max(0.6), tz);
            if let Some(hit) = sim.world().ray_boxes(from, n, dist + 0.3) {
                let d2 = (hit - 0.35).max(0.8);
                px = tx + n.x * d2;
                pz = tz + n.z * d2;
            }
        }
        let cy = (footing::at(px, pz, Asker::Walker, Hint::NONE).y + height).max(footing::at(px, pz, Asker::Walker, Hint::NONE).y + 0.4);
        Some(([px, cy, pz], target, fov))
    }

    /// One of the scene's people as `Human::id` (0 for him).
    pub(super) fn person_id(&self, cast: &str) -> Option<u32> {
        if cast == self.me() {
            return Some(0);
        }
        self.run.as_ref()?.actors.iter().find(|a| a.cast == cast).map(|a| a.id)
    }

    /// Whom he is talking with in a conversation: one of those who speak in it (the last of
    /// them to speak, else the nearest), not just anybody in the scene (a constable up the road).
    pub(super) fn talk_partner(&self, sim: &dyn Known, t: &Talk) -> Option<String> {
        let run = self.run.as_ref()?;
        let sc = &story().scenes[run.sc];
        let speaks = |cast: &str| sc.dialogues[t.dlg].items.iter().any(|i| matches!(i, DItem::Line(l) if l.speaker == cast));
        let (px, pz) = (sim.him().x, sim.him().z);
        let dist = |cast: &str| self.actor_pos(sim, cast).map_or(f32::MAX, |p| (p.0 - px).hypot(p.1 - pz));
        let nearest = |want: &dyn Fn(&str) -> bool| run.actors.iter().filter(|a| a.id != 0 && want(&a.cast)).map(|a| (dist(&a.cast), a.cast.clone())).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1);
        run.spoke.clone().filter(|s| speaks(s) && run.actors.iter().any(|a| &a.cast == s)).or_else(|| nearest(&|c| speaks(c))).or_else(|| nearest(&|_| true))
    }

    /// In a conversation the camera looks at whoever is speaking over the other one's shoulder:
    /// from the side of him that sees the speaker's face clear (not through a vehicle, a wall or
    /// somebody else), else from closer in or higher, else from the side of the two of them.
    /// The way it is chosen is kept while the same one speaks to the same one (`Talk::aim`).
    /// While a line is being said the lens is long enough for a medium close-up of the speaker
    /// (`TALK_FRAME` tall at their face: the mouth reads, `talk_lens`); between the exchanges (the
    /// opening of a talk, a pause after a take that has ended, a choice) it is the wider 40 mm
    /// from the same place.
    pub(super) fn talk_camera(&mut self, sim: &dyn Known, t: &mut Talk) {
        if !t.control || self.run.is_none() {
            return;
        }
        let other = self.talk_partner(sim, t);
        let speaker = t.line.as_ref().map(|l| l.0.clone()).filter(|s| s != "narrator");
        let me = self.me().to_string();
        let (from, to) = match (speaker.as_deref(), other) {
            (Some(s), Some(o)) if s == me => (o, me),
            (Some(s), _) if s != me => (me, s.to_string()),
            (_, Some(o)) => (me, o),
            _ => return,
        };
        let (Some(a), Some(b)) = (self.subject(sim, &from), self.subject(sim, &to)) else { return };
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let d = dx.hypot(dz).max(0.3);
        let (ux, uz) = (dx / d, dz / d);
        // behind the listener's shoulder, a little to the side (further back and higher when he
        // is sat up on a trap, so that he does not fill the frame)
        let up = a.3 > 1.2;
        let (back, side) = if up { (2.3, 1.0) } else { (1.5, 0.55) };
        let cam_h = if up { a.3 + 1.05 } else { 1.72 };
        let eye_h = if b.3 > 1.2 { b.3 + 0.45 } else { b.3 + 0.62 };
        let target = [b.0, footing::at(b.0, b.1, Asker::Walker, Hint::NONE).y + eye_h, b.1];
        // (not inside a house behind the listener, stood at a door: in along the line to him)
        let shoulder = |back: f32, side: f32, h: f32| -> [f32; 3] {
            let (qx, qz) = (-ux * back - uz * side, -uz * back + ux * side);
            let l = qx.hypot(qz);
            let dir = crate::math::v3(qx / l, 0.0, qz / l);
            let from = crate::math::v3(a.0, footing::at(a.0, a.1, Asker::Walker, Hint::NONE).y + h, a.1);
            let k = sim.world().ray_boxes(from, dir, l + 0.35).map_or(1.0, |hit| ((hit - 0.35) / l).clamp(0.3, 1.0));
            let (px, pz) = (a.0 + qx * k, a.1 + qz * k);
            [px, footing::at(px, pz, Asker::Walker, Hint::NONE).y + h, pz]
        };
        // from the side of the two of them, looking at the speaker
        let profile = |s: f32| -> [f32; 3] {
            let (mx, mz) = ((a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5);
            let off = (d * 0.9 + 1.6).min(4.5);
            let (px, pz) = (mx - uz * s * off - ux * 0.4, mz + ux * s * off - uz * 0.4);
            [px, footing::at(px, pz, Asker::Walker, Hint::NONE).y + 1.6, pz]
        };
        let tries = [
            shoulder(back, side, cam_h),
            shoulder(back, -side, cam_h),
            shoulder(back * 0.6, side * 0.6, cam_h),
            shoulder(back * 0.6, -side * 0.6, cam_h),
            shoulder(back, side, cam_h + 0.8),
            shoulder(back, -side, cam_h + 0.8),
            profile(1.0),
            profile(-1.0),
        ];
        let pick = match &t.aim {
            Some((f, g, i)) if f == &from && g == &to => *i,
            _ => {
                let people: Vec<u32> = [&from, &to].iter().filter_map(|c| self.person_id(c)).collect();
                let cars: Vec<u32> = sim.him().car.into_iter().collect();
                // (the speaker's face, not the back of the head)
                let facing = |eye: [f32; 3]| {
                    let (cx, cz) = (eye[0] - b.0, eye[2] - b.1);
                    (cx * b.2.sin() + cz * b.2.cos()) / cx.hypot(cz).max(0.01) > -0.2
                };
                let ok = |eye: [f32; 3]| clear_view(sim, eye, target, &people, &cars);
                (0..tries.len()).find(|&i| ok(tries[i]) && facing(tries[i])).or_else(|| (0..tries.len()).find(|&i| ok(tries[i]))).unwrap_or(0)
            }
        };
        t.aim = Some((from, to, pick));
        let eye = tries[pick];
        if speaker.is_some() && !self.talk_wide(t) {
            // closer on the line: the face a little above the middle of the frame
            let at = [target[0], target[1] - 0.1, target[2]];
            let d = ((eye[0] - at[0]).powi(2) + (eye[1] - at[1]).powi(2) + (eye[2] - at[2]).powi(2)).sqrt();
            self.camera = Some((eye, at, lens_fov(talk_lens(d))));
        } else if b.3 < 0.9 {
            // a speaker who is sat: the wider shot takes in what they sit on (aimed at their eyes
            // it cut them off at the waist, and they read as stood: P17)
            self.camera = Some((eye, [target[0], footing::at(b.0, b.1, Asker::Walker, Hint::NONE).y + b.3 + 0.25, target[2]], lens_fov(40.0)));
        } else {
            self.camera = Some((eye, target, lens_fov(40.0)));
        }
    }

    /// The wider shot of a conversation, between its exchanges: its first line opening (all of
    /// it when short), the quiet after a take has ended when the line holds on a while after
    /// it, and a choice.
    fn talk_wide(&self, t: &Talk) -> bool {
        let Some(run) = self.run.as_ref() else { return true };
        if t.choosing.is_some() {
            return true;
        }
        let sc = &story().scenes[run.sc];
        let d = &sc.dialogues[t.dlg];
        let first = !d.items[..t.item.min(d.items.len())].iter().any(|i| matches!(i, DItem::Line(l) if self.st.holds(&l.cond)));
        if first && (t.t < TALK_OPEN || t.dur < 2.0 * TALK_OPEN) {
            return true;
        }
        // (judged on the whole pause, not on what is left of it: the shot does not flick back)
        let take = t.line.as_ref().and_then(|l| self.takes.get(&sc.take_id(&l.1)).copied());
        take.is_some_and(|len| t.t > len + 0.25 && t.dur - (len + 0.25) >= TALK_PAUSE)
    }

    /// How tall the speaker's full speech opening is on a 720-line picture through the story's
    /// camera this frame, in pixels (`story_mouth_px`): 0 with nobody speaking or no story
    /// camera.
    pub(super) fn note_mouth(&mut self, sim: &dyn Known) {
        let speaker = self.speaking().map(|(l, _)| l.speaker.clone()).filter(|s| s != "narrator");
        self.mouth_px = match (self.camera, speaker.and_then(|s| self.eyes(sim, &s))) {
            (Some((eye, _, fov)), Some(f)) => {
                // (the mouth is about 8 cm under the eyes)
                let d = ((eye[0] - f[0]).powi(2) + (eye[1] - f[1] + 0.08).powi(2) + (eye[2] - f[2]).powi(2)).sqrt().max(0.1);
                MOUTH_OPEN * 720.0 / (2.0 * d * (fov / 2.0).tan())
            }
            _ => 0.0,
        };
    }
}

/// How tall a conversation's close shot is at the speaker's face, metres: a medium close-up
/// (head and shoulders, the top of the chest), which makes a full speech opening about 22 px of a
/// 720-line picture.
pub(super) const TALK_FRAME: f32 = 0.92;
/// A full speech opening, metres (`face::TALK_JAW` at Ladjo's jaw).
const MOUTH_OPEN: f32 = 0.028;
/// Seconds a conversation opens on its wider shot before it goes in on the first speaker.
const TALK_OPEN: f32 = 1.6;
/// The quiet after a take, seconds, worth going wide for (a shorter one stays close: no flicker).
const TALK_PAUSE: f32 = 1.2;

/// The lens (mm) that frames `TALK_FRAME` at `dist` metres: from 40 mm (close in) to 110.
pub(super) fn talk_lens(dist: f32) -> f32 {
    (dist * 24.0 / TALK_FRAME).clamp(40.0, 110.0)
}
