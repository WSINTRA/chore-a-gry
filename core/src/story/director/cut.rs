//! Cut scenes and the actors' performance: a cut scene played, sought and faded, and the scene's
//! people acting their lines (gestures, faces, eyes, speech) and moving to their marks. Moved out
//! of `director.rs` as it was (AGILE.md 10.3).
use crate::footing::{self, Asker, Hint};
use super::*;

#[derive(Clone, Debug)]
pub(super) struct CutRun {
    pub(super) cut: usize,
    pub(super) t: f32,
    pub(super) paused: bool,
    pub(super) next: usize,
    pub(super) shot: Option<(f32, Shot)>,
    /// Where everyone was when it began, to play it again from the start (`story seek`).
    pub(super) start: Vec<(usize, f32, f32, f32)>,
    pub(super) player0: (f32, f32, f32),
    /// The line showing: speaker, key, until when, and when it began.
    pub(super) line: Option<(String, String, f32, f32)>,
    /// The title or front page up (`paper`), until when.
    pub(super) title: Option<(String, String, f32, bool)>,
    pub(super) fade: (f32, f32, f32, f32),
    /// Events whose effects have happened (they happen once, however often it is sought through).
    pub(super) fx_done: usize,
    /// The scene's vehicles it is driving (`drive`), one way each.
    pub(super) drives: Vec<Drive>,
    /// Doors it has swung (`door`): the vehicle, when, open or shut.
    pub(super) doors: Vec<(u32, f32, bool)>,
    /// Where the shot's camera stands to see its subject (`cut_camera`).
    pub(super) aim: Option<Aim>,
    /// Seconds it has been held at its end for its last take (the timeline stops at its end, so
    /// `t` does not count them).
    pub(super) held: f32,
}

impl CutRun {
    pub(super) fn new(cut: usize, start: Vec<(usize, f32, f32, f32)>, player0: (f32, f32, f32)) -> CutRun {
        CutRun { cut, t: 0.0, paused: false, next: 0, shot: None, start, player0, line: None, title: None, fade: (0.0, 0.0, 0.0, 0.0), fx_done: 0, drives: vec![], doors: vec![], aim: None, held: 0.0 }
    }
}

/// A vehicle a timeline drives in a straight line from one point to another.
#[derive(Clone, Debug)]
pub(super) struct Drive {
    car: u32,
    from: (f32, f32),
    to: (f32, f32),
    t0: f32,
    secs: f32,
    /// At a steady speed through the mark, rather than slowing to a stop on it.
    on: bool,
}

/// Seconds a door takes to swing.
const DOOR_SECS: f32 = 0.7;

/// Puts the vehicles a timeline drives where they are at its time now, moving as they would be
/// (their wheels turn with it), with Ladjo in his seat if he is aboard; and their doors.
pub(super) fn cut_vehicles(sim: &mut Sim, c: &CutRun) {
    for d in &c.drives {
        let Some(car) = sim.cars.iter_mut().find(|q| q.id == d.car) else { continue };
        let k = ((c.t - d.t0) / d.secs).clamp(0.0, 1.0);
        // how far along, and the speed as a share of the average: steady, or braking evenly
        let (f, v) = if d.on { (k, if k < 1.0 { 1.0 } else { 0.0 }) } else { (1.0 - (1.0 - k) * (1.0 - k), 2.0 * (1.0 - k)) };
        let (dx, dz) = (d.to.0 - d.from.0, d.to.1 - d.from.1);
        let len = dx.hypot(dz);
        if len < 1e-3 {
            continue;
        }
        let speed = v * len / d.secs;
        car.x = d.from.0 + dx * f;
        car.z = d.from.1 + dz * f;
        car.h = dx.atan2(dz);
        car.vx = dx / len * speed;
        car.vz = dz / len * speed;
        car.yaw_rate = 0.0;
        car.steer = 0.0;
        car.throttle = 0.0;
        car.hb = speed < 0.01;
        let (x, z, upper) = (car.x, car.z, car.upper);
        if sim.player.car == Some(d.car) {
            sim.player.x = x;
            sim.player.z = z;
            sim.player.y = footing::at(x, z, Asker::Wheel, Hint::on(upper.into())).y;
        }
    }
    for &(vid, t0, open) in &c.doors {
        if let Some(car) = sim.cars.iter_mut().find(|q| q.id == vid) {
            let k = ease((c.t - t0) / DOOR_SECS);
            car.door = if open { k } else { 1.0 - k };
        }
    }
}

pub(super) fn fade_at(f: &(f32, f32, f32, f32), t: f32) -> f32 {
    let (from, to, t0, secs) = *f;
    if secs <= 0.0 {
        return to;
    }
    from + (to - from) * ((t - t0) / secs).clamp(0.0, 1.0)
}

impl Director {
    /// Plays a timeline on to time `to`: every event up to then happens (with its sound when
    /// `live`), and the people move.
    pub(super) fn cut_advance(&mut self, sim: &mut Sim, sc: &Scene, c: &mut CutRun, to: f32, live: bool) {
        let cut = &sc.cuts[c.cut];
        let to = to.min(cut.end + 0.01);
        while c.next < cut.events.len() && cut.events[c.next].t <= to {
            let e = &cut.events[c.next];
            // people move up to the moment of the event
            let gap = e.t - c.t;
            if gap > 0.0 && !live {
                self.sim_actors(sim, gap);
            }
            c.t = c.t.max(e.t);
            let first = c.next >= c.fx_done;
            c.next += 1;
            c.fx_done = c.fx_done.max(c.next);
            match &e.ev {
                Ev::Shot(s) => c.shot = Some((e.t, s.clone())),
                Ev::Move { .. } | Ev::Face { .. } | Ev::Pose { .. } | Ev::Gesture { .. } | Ev::Expr { .. } | Ev::Hand { .. } | Ev::Look { .. } => self.cast_event(sim, &e.ev),
                Ev::Line { .. } | Ev::Answer { .. } => {
                    // RECORD HOOK: an answer is the line its page's template chose
                    let key = match &e.ev {
                        Ev::Line { key } => Some(key.as_str()),
                        Ev::Answer { n } => sim.record.pages().get(n.wrapping_sub(1)).map(|p| p.answer),
                        _ => None,
                    };
                    if let Some(l) = key.and_then(|key| sc.line_by_key(key)) {
                        let key = &l.key;
                        for w in words_in(&l.text) {
                            self.learn(sim, &w, HEARD);
                        }
                        if first {
                            for fx in l.then.clone() {
                                self.apply(sim, &fx);
                            }
                        }
                        c.line = Some((l.speaker.clone(), key.clone(), e.t + line_secs(&l.text), e.t));
                        self.line_acts(l);
                        if live {
                            self.out.push(Out::Voice(sc.take_id(key)));
                        }
                    }
                }
                Ev::Sound { name } => {
                    if live {
                        if let Some(n) = SOUNDS.iter().find(|s| **s == name.as_str()) {
                            self.out.push(Out::Sound(*n));
                        }
                    }
                }
                Ev::Music { cue } => {
                    if live {
                        self.music(cue);
                    }
                }
                Ev::Fade { out, secs } => {
                    let from = fade_at(&c.fade, e.t);
                    c.fade = (from, if *out { 1.0 } else { 0.0 }, e.t, *secs);
                }
                Ev::Title { a, b, secs, paper } => c.title = Some((a.clone(), b.clone(), e.t + secs, *paper)),
                // RECORD HOOK: the Gazette's page for this run
                Ev::Gazette { n, secs } => {
                    if let Some(p) = sim.record.pages().get(n.wrapping_sub(1)) {
                        c.title = Some((p.headline.clone(), p.standfirst.clone(), e.t + secs, true));
                    }
                }
                Ev::Drive { vehicle, from, to, secs, on } => {
                    if let Some((tx, tz, _)) = self.mark(to) {
                        // (from where the drives so far have it now)
                        cut_vehicles(sim, c);
                        let at = from.as_ref().and_then(|m| self.mark(m)).map(|(x, z, _)| {
                            // (a new place, maybe across town: the ground there is made)
                            sim.world.ensure(x, z, 10_000);
                            sim.absorb_fresh_cells();
                            (x, z, (tx - x).atan2(tz - z))
                        });
                        let vid = self.bring_vehicle(sim, vehicle, at);
                        let start = match at {
                            Some((x, z, _)) => Some((x, z)),
                            None => vid.and_then(|vid| sim.cars.iter().find(|q| q.id == vid)).map(|q| (q.x, q.z)),
                        };
                        if let (Some(vid), Some(from)) = (vid, start) {
                            c.drives.retain(|d| d.car != vid);
                            c.drives.push(Drive { car: vid, from, to: (tx, tz), t0: e.t, secs: *secs, on: *on });
                        }
                    }
                }
                Ev::Door { vehicle, open } => {
                    if let Some(vid) = self.vehicle(vehicle) {
                        c.doors.retain(|d| d.0 != vid);
                        c.doors.push((vid, e.t, *open));
                    }
                }
                Ev::Do(fx) => {
                    // a teleport is where people stand, so it happens again when sought through
                    self.in_cut = true;
                    for f in fx.clone() {
                        if first || matches!(f, Effect::Teleport(_) | Effect::Put(..) | Effect::Board(_)) {
                            self.apply(sim, &f);
                        }
                    }
                    self.in_cut = false;
                }
                Ev::End => {}
            }
        }
        if !live && to > c.t {
            self.sim_actors(sim, to - c.t);
        }
        c.t = c.t.max(to);
        cut_vehicles(sim, c);
        // a recorded take holds the line up as long as it lasts
        if let Some((_, key, until, from)) = c.line.as_mut() {
            if let Some(d) = self.takes.get(&sc.take_id(key)) {
                *until = until.max(*from + d);
            }
        }
    }

    /// An event of a timeline that is one of the cast's doing (`cut_advance`): where he goes,
    /// which way he faces and looks, his pose, gesture, expression and hands.
    fn cast_event(&mut self, sim: &mut Sim, ev: &Ev) {
        match ev {
            Ev::Move { cast, mark, speed } => {
                if let (Some((x, z, _)), Some(run)) = (self.mark(mark), self.run.as_mut()) {
                    if *cast == run.me {
                        run.actors.retain(|a| a.id != 0);
                        run.actors.push(Actor { speed: *speed, ..Actor::new(cast, 0, (x, z), Face::Place) });
                    } else if let Some(a) = run.actors.iter_mut().find(|a| &a.cast == cast) {
                        a.to = (x, z);
                        a.speed = *speed;
                    }
                }
            }
            Ev::Face { cast, face } => {
                if let Some(run) = self.run.as_mut() {
                    if let Some(a) = run.actors.iter_mut().find(|a| &a.cast == cast) {
                        a.face = face.clone();
                    } else if *cast == run.me {
                        let (x, z) = (sim.player.x, sim.player.z);
                        let h = face_heading(run, sim, face, (x, z), sim.player.heading);
                        sim.player.heading = h;
                    }
                }
            }
            Ev::Pose { cast, pose } => {
                if let Some(a) = self.act_mut(cast) {
                    a.pose = *pose;
                }
            }
            Ev::Gesture { cast, gesture } => {
                if let Some(a) = self.act_mut(cast) {
                    a.gesture = gesture_code(gesture);
                    a.base = a.gesture;
                    a.line_g = false;
                    a.gesture_t = 0.0;
                }
            }
            Ev::Expr { cast, expr } => {
                if let Some(a) = self.act_mut(cast) {
                    a.expr = expr_code(expr);
                }
            }
            Ev::Hand { cast, pose, side } => {
                if let (Some(a), Some(sides)) = (self.act_mut(cast), hand_sides(side)) {
                    for k in 0..2 {
                        if sides[k] {
                            a.hands[k] = hand_code(pose);
                        }
                    }
                }
            }
            Ev::Look { cast, at } => {
                if let Some(a) = self.act_mut(cast) {
                    a.look = (at != "auto").then(|| at.clone());
                }
            }
            _ => {}
        }
    }

    /// `story seek <t>`: the cut scene from its beginning to `t`, then held there.
    pub fn seek(&mut self, sim: &mut Sim, t: f32) {
        if !matches!(self.run.as_ref().map(|r| &r.phase), Some(Phase::Cut(_))) {
            return;
        }
        let Some(Phase::Cut(mut c)) = self.run.as_mut().map(|r| std::mem::replace(&mut r.phase, Phase::Enter)) else { return };
        let sc = &story().scenes[self.run.as_ref().unwrap().sc];
        // back to how things stood when it began
        let run = self.run.as_mut().unwrap();
        for (i, x, z, h) in &c.start {
            if let Some(a) = run.actors.get_mut(*i) {
                a.to = (*x, *z);
                if let Some(hm) = sim.humans.iter_mut().find(|hm| hm.id == a.id) {
                    hm.x = *x;
                    hm.z = *z;
                    hm.heading = *h;
                }
            }
        }
        run.actors.retain(|a| a.id != 0);
        if sim.player.car.is_none() {
            sim.player.x = c.player0.0;
            sim.player.z = c.player0.1;
            sim.player.heading = c.player0.2;
        }
        let fx_done = c.fx_done;
        *c = CutRun { paused: true, fx_done, ..CutRun::new(c.cut, c.start.clone(), c.player0) };
        self.cut_advance(sim, sc, &mut c, t.max(0.0), false);
        self.cut_camera(sim, &mut c);
        self.control = true;
        self.run.as_mut().unwrap().phase = Phase::Cut(c);
    }

    /// `story play`: a held cut scene runs on.
    pub fn play(&mut self) {
        if let Some(Phase::Cut(c)) = self.run.as_mut().map(|r| &mut r.phase) {
            c.paused = false;
        }
    }

    /// Moves the scene's people by `secs` in small steps (fast-forwarding a timeline).
    pub(super) fn sim_actors(&mut self, sim: &mut Sim, secs: f32) {
        let mut left = secs;
        while left > 1e-4 {
            let d = left.min(1.0 / 30.0);
            self.move_actors(sim, d);
            left -= d;
        }
        self.gesture_clock(secs);
    }

    /// One of the scene's people by name, Ladjo among them, to change how they act.
    pub(super) fn act_mut(&mut self, cast: &str) -> Option<&mut Actor> {
        let run = self.run.as_mut()?;
        if cast == run.me {
            return Some(&mut run.ladjo);
        }
        run.actors.iter_mut().find(|a| a.cast == cast)
    }

    /// What a line of dialogue asks of its speaker (`say ... face <expression> gesture <g>`),
    /// and who it is that the others now answer.
    pub(super) fn line_acts(&mut self, l: &Line) {
        let (expr, gesture) = (l.expr.as_deref().map(expr_code), l.gesture.as_deref().map(gesture_code));
        if let Some(a) = self.act_mut(&l.speaker) {
            if let Some(e) = expr {
                a.expr = e;
            }
            if let Some(g) = gesture {
                a.gesture = g;
                a.line_g = true;
                a.gesture_t = 0.0;
            }
        }
        if l.speaker != "narrator" {
            if let Some(run) = self.run.as_mut().filter(|r| r.me != l.speaker) {
                run.spoke = Some(l.speaker.clone());
            }
        }
    }

    /// The gestures' clocks; a line's gesture lets go once the line is said (and a nod or a
    /// shrug has played out), back to the gesture the scene gave them.
    pub(super) fn gesture_clock(&mut self, dt: f32) {
        let speaker = self.speaking().map(|(l, _)| l.speaker.clone());
        if let Some(run) = self.run.as_mut() {
            for a in run.actors.iter_mut().chain(std::iter::once(&mut run.ladjo)) {
                a.gesture_t += dt;
                if a.line_g && speaker.as_deref() != Some(a.cast.as_str()) && crate::gesture::once(a.gesture).is_none_or(|d| a.gesture_t > d) {
                    a.line_g = false;
                    if a.gesture != a.base {
                        a.gesture = a.base;
                        a.gesture_t = 0.0;
                    }
                }
            }
        }
    }

    /// Who is speaking: (speaker, the line, seconds into it).
    pub(super) fn speaking(&self) -> Option<(&'static Line, f32)> {
        let run = self.run.as_ref()?;
        let sc = &story().scenes[run.sc];
        match &run.phase {
            // (a conversation, or one over a ride: she talks as she drives)
            Phase::Talk(t) | Phase::Ride { talk: Some(t), .. } => {
                let (_, key) = t.line.as_ref()?;
                Some((sc.line_by_key(key)?, t.t))
            }
            Phase::Cut(c) => {
                let (_, key, until, from) = c.line.as_ref()?;
                if c.t >= *until {
                    return None;
                }
                Some((sc.line_by_key(key)?, c.t - from))
            }
            _ => None,
        }
    }

    /// The take of the line being spoken, for the page to say where it is in it (`voice`).
    pub fn speaking_take(&self) -> Option<String> {
        let (l, _) = self.speaking()?;
        Some(story().scenes[self.run.as_ref()?.sc].take_id(&l.key))
    }

    /// Where somebody's eyes are, for the others to look at.
    pub(super) fn eyes(&self, sim: &Sim, cast: &str) -> Option<[f32; 3]> {
        if cast == self.me() {
            if let Some(i) = sim.player_car() {
                let c = &sim.cars[i];
                // (at the wheel, or a passenger: beside the driver, or on a bus in the saloon)
                let s = if c.driver == crate::sim::Driver::Player { crate::sim::seat_local(c.kind) } else { crate::sim::passenger_local(c.kind) };
                let (x, z) = c.local(s.0, s.1);
                return Some([x, c.y() + s.2 + 0.74, z]);
            }
            return Some([sim.player.x, sim.player.y + 1.66, sim.player.z]);
        }
        let run = self.run.as_ref()?;
        if let Some(a) = run.actors.iter().find(|a| a.cast == cast) {
            let h = sim.humans.iter().find(|h| h.id == a.id)?;
            let up = match crate::gesture::seat(if h.speed > 0.1 { 0 } else { a.pose.code() }) {
                Some(s) => s.0 + 0.74,
                None => 1.62,
            };
            return Some([h.x, h.y + up, h.z]);
        }
        // a vehicle or a mark: something at about chest height there
        self.subject(sim, cast).map(|(x, z, _, up)| [x, ground_y(x, z) + up, z])
    }

    /// Every frame: where each of the scene's people looks, their expression, their mouth if
    /// they are speaking, their hands. (How it is drawn: `face.rs`, `gesture.rs`.)
    pub(super) fn perform(&mut self, sim: &mut Sim) {
        let Some(run) = self.run.as_ref() else { return };
        let speak = self.speaking().filter(|(l, _)| l.speaker != "narrator");
        let speaker = speak.map(|(l, _)| l.speaker.as_str());
        let directed = self.control;
        let (px, pz) = (sim.player.x, sim.player.z);
        let sc = &story().scenes[run.sc];
        let mouth = |cast: &str| match speak {
            Some((l, t)) if l.speaker == cast => {
                // a line with a take moves the mouth only while the take plays: shut before
                // it starts and after it ends; one with none follows its text
                // (by the take's own clock, a little ahead, as a mouth moves before its sound)
                use crate::story::mouth;
                let take = sc.take_id(&l.key);
                let pos = if self.voice.0 == take { self.voice.1 } else { -1.0 };
                let at = pos + mouth::LEAD;
                let none = Default::default();
                match (mouth::level(&take, at), self.takes.get(&take)) {
                    // the shapes Rhubarb heard in the take (M8), the loudness opening the jaw
                    // further on the loud syllables and less on the quiet
                    (level, _) if pos >= 0.0 && mouth::has_visemes(&take) => {
                        let mut s = mouth::viseme(&take, at).unwrap_or_default();
                        // (at rest, where Rhubarb heard no speech, it stays at rest)
                        if s != crate::face::Shape::default() {
                            s.jaw = crate::face::loud_jaw(s.jaw, s.press, level.unwrap_or(0.6));
                        }
                        (0.0, 0.0, s)
                    }
                    (Some(v), _) if pos >= 0.0 => {
                        let (o, w) = crate::face::track(v, self.time);
                        (o, w, none)
                    }
                    // a take recorded since the tracks were made: its words over its length
                    (None, Some(d)) if pos >= 0.0 => {
                        let (o, w) = crate::face::rhythm(&l.text, pos, *d);
                        (o, w, none)
                    }
                    (Some(_), _) | (_, Some(_)) => (0.0, 0.0, none),
                    (None, None) => {
                        let (o, w) = crate::face::rhythm(&l.text, t, line_secs(&l.text));
                        (o, w, none)
                    }
                }
            }
            _ => (0.0, 0.0, Default::default()),
        };
        // whom Ladjo is with: the last to speak, or whoever is nearest
        let near = run.actors.iter().filter(|a| a.id != 0).filter_map(|a| sim.humans.iter().find(|h| h.id == a.id).map(|h| ((h.x - px).hypot(h.z - pz), a.cast.as_str()))).filter(|(d, _)| *d < 8.0).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, c)| c);
        let company = run.spoke.as_deref().filter(|s| run.actors.iter().any(|a| &a.cast == s)).or(near);
        let look = |a: &Actor| -> Option<[f32; 3]> {
            let who = match (&a.look, speaker) {
                (Some(at), _) if at == "ahead" => return None,
                (Some(at), _) => at.as_str(),
                (None, Some(s)) if s != a.cast => s,
                // the speaker looks at whom he is speaking to; with nobody speaking they
                // look at Ladjo when he is by, and he at them when the scene has him
                (None, _) if a.cast != run.me => run.me.as_str(),
                (None, Some(_)) => company?,
                (None, None) if directed => company?,
                _ => return None,
            };
            let at = self.eyes(sim, who)?;
            let me = self.eyes(sim, &a.cast)?;
            ((at[0] - me[0]).hypot(at[2] - me[2]) < 12.0).then_some(at)
        };
        let mut out: Vec<(u32, crate::gesture::Perform)> = Vec::new();
        for a in run.actors.iter().filter(|a| a.id != 0).chain(std::iter::once(&run.ladjo)) {
            let (talk, wide, shape) = mouth(&a.cast);
            out.push((a.id, crate::gesture::Perform { look: look(a), face: a.expr, talk, wide, mouth: shape, hands: a.hands, gesture: a.gesture, gesture_t: a.gesture_t, pose: a.pose.code(), shut: false }));
        }
        // whoever drives him has her face at the wheel (`Driven::perf`, render/cars.rs)
        if let (Phase::Ride { driver, .. }, true) = (&run.phase, sim.driven.is_some()) {
            let (talk, wide, shape) = mouth(&driver.cast);
            sim.cue(Cue::Driver(DriverCue::Perf(crate::gesture::Perform { face: driver.expr, talk, wide, mouth: shape, ..Default::default() })));
        }
        for (id, mut p) in out {
            if id == 0 {
                // his body is the player's except while the scene has him
                if !directed {
                    p.gesture = 0;
                    p.pose = 0;
                    p.hands = [0; 2];
                }
                sim.player.perf = p;
                self.acted = true;
            } else if let Some(h) = sim.humans.iter_mut().find(|h| h.id == id) {
                if h.speed > 0.0 {
                    p.gesture = 0;
                    p.pose = 0;
                }
                sim.acting.set_perf(h.id, p);
            }
        }
    }

    pub(super) fn fast_forward_actors(&mut self, sim: &mut Sim) {
        self.sim_actors(sim, 30.0);
    }

    /// Walks each of the scene's people towards where they are wanted, and stands them as they
    /// should be once they are there.
    pub(super) fn move_actors(&mut self, sim: &mut Sim, dt: f32) {
        // nobody stands in a vehicle: a mark under one (a trap parked where they lean, the horse
        // itself) is a step clear of its side (up on a trap's box excepted)
        if let Some(run) = self.run.as_mut() {
            for a in run.actors.iter_mut().filter(|a| a.pose != Pose::SitSeat) {
                let at = if a.id == 0 { Some((sim.player.x, sim.player.z)) } else { sim.humans.iter().find(|h| h.id == a.id).map(|h| (h.x, h.z)) };
                if let Some(at) = at {
                    a.to = off_vehicles(sim, a.to, at);
                }
            }
        }
        let Some(run) = self.run.as_ref() else { return };
        let snapshot: Vec<Actor> = run.actors.clone();
        // in a conversation that has him, those who speak in it turn to him (unless the scene
        // has them turned away)
        let talkers: Vec<String> = match &run.phase {
            Phase::Talk(t) if t.control => story().scenes[run.sc].dialogues[t.dlg].items.iter().filter_map(|i| if let DItem::Line(l) = i { Some(l.speaker.clone()) } else { None }).collect(),
            _ => vec![],
        };
        for a in &snapshot {
            let player = a.id == 0;
            if player && sim.player.car.is_some() {
                continue;
            }
            let (x, z, heading) = if player {
                (sim.player.x, sim.player.z, sim.player.heading)
            } else {
                match sim.humans.iter().find(|h| h.id == a.id) {
                    Some(h) if h.rag.is_none() && !h.dead => (h.x, h.z, h.heading),
                    _ => continue,
                }
            };
            let (dx, dz) = (a.to.0 - x, a.to.1 - z);
            let d = dx.hypot(dz);
            let (nx, nz, nh, speed) = if d > 0.08 && a.speed > 0.0 {
                let step = (a.speed * dt).min(d);
                let (mut nx, mut nz) = (x + dx / d * step, z + dz / d * step);
                // somebody walking off to a far mark goes round what is in the way, not through
                // it (P58: Abraham got up off the wagon's step in 07 and walked into the wagon,
                // making for the camp 2.5 km off); the last two metres are walked straight, to a
                // mark that may be in a doorway or against a wall
                if !player && d > 2.0 && sim.world.collide_circle(&mut nx, &mut nz, 0.3).is_some() && sim.world.inside_solid(nx, nz, 0.05) {
                    (nx, nz) = (x, z);
                }
                (nx, nz, lerp_angle(heading, dx.atan2(dz), (10.0 * dt).min(1.0)), a.speed)
            } else {
                let face = if talkers.contains(&a.cast) && !matches!(a.face, Face::Away) { Face::To(self.me().to_string()) } else { a.face.clone() };
                let want = face_heading(self.run.as_ref().unwrap(), sim, &face, (x, z), heading);
                (x, z, lerp_angle(heading, want, (5.0 * dt).min(1.0)), 0.0)
            };
            if player {
                let p = &mut sim.player;
                p.x = nx;
                p.z = nz;
                p.y = footing::at(nx, nz, Asker::Walker, Hint::NONE).y;
                p.heading = nh;
                p.speed = speed;
                p.phase += speed * dt * gait_rate(speed);
                p.vx = 0.0;
                p.vz = 0.0;
                if speed == 0.0 && d <= 0.08 {
                    // arrived: Ladjo is the player again
                    if let Some(run) = self.run.as_mut() {
                        run.actors.retain(|q| q.id != 0);
                    }
                }
            } else if let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) {
                h.x = nx;
                h.z = nz;
                h.y = footing::at(nx, nz, Asker::Walker, Hint::NONE).y;
                h.heading = nh;
                h.speed = speed;
                h.phase += speed * dt * gait_rate(speed.max(0.01));
                h.pose = if speed > 0.0 { 0 } else { a.pose.code() };
                h.gesture = if speed > 0.0 { 0 } else { a.gesture };
                h.panic = 0.0;
                if speed == 0.0 && a.pose == Pose::SitBale {
                    self.seat_bale(sim, (nx, nz), nh);
                }
            }
        }
    }

    /// Somebody sat on a bale has one under them: if the scene put none there, one is put down
    /// now (while the camera is the scene's, or out of sight: it does not appear in front of him).
    fn seat_bale(&mut self, sim: &mut Sim, (x, z): (f32, f32), heading: f32) {
        if sim.props.iter().any(|p| p.kind == crate::world::PropKind::Bale && (p.x - x).hypot(p.z - z) < 0.8) {
            return;
        }
        if !self.control && sim.in_sight(x, z, 1.0) {
            return;
        }
        let id = sim.id();
        sim.props.push(crate::sim::Prop { id, kind: crate::world::PropKind::Bale, x, y: footing::at(x, z, Asker::Walker, Hint::NONE).y, z, yaw: heading + PI / 2.0, keep: true, ..Default::default() });
        if let Some(run) = self.run.as_mut() {
            run.props.push(id);
        }
    }
}
