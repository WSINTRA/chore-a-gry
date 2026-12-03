//! The frame of a scene: each frame's update and step, entering a stage of the scene (setting up its
//! people, vehicles, job and talk), the talk, and the stage's tick until it is done. Moved out of
//! `director.rs` as it was (AGILE.md 10.3).
use super::*;

#[derive(Clone, Debug)]
pub(super) struct Talk {
    pub(super) dlg: usize,
    pub(super) item: usize,
    pub(super) t: f32,
    pub(super) dur: f32,
    /// The line being shown: (speaker, key).
    pub(super) line: Option<(String, String)>,
    pub(super) choosing: Option<usize>,
    /// Takes the player's control and the camera (talk, say); narration does neither.
    pub(super) control: bool,
    /// The way the camera looks at the one speaking (`talk_camera`): listener, speaker, which.
    pub(super) aim: Option<(String, String, usize)>,
}

/// How near, in metres, he pulls up to someone to talk or to a place to do something on foot
/// before he gets down of his own accord.
pub(super) const GET_DOWN: f32 = 9.0;

#[derive(Clone, Debug)]
pub(super) enum Phase {
    Enter,
    /// Waiting on a job of the jobs machinery: the story's own target, or one of the game's kinds.
    Job { kind: String, retry: f32 },
    /// Walking up to someone, then talking. `down`: he has got down off what he came in to
    /// talk to them, so the talk begins where he stands.
    Approach { down: bool },
    Talk(Talk),
    Cut(Box<CutRun>),
    Wait(f32),
    Escape,
    /// BOXING HOOK: the scene's people who are fighting him (taken off their marks while it
    /// lasts), and how long since he was beaten (they come again).
    Fight { men: Vec<Actor>, lost: f32 },
    /// BOXING HOOK: a fair fight with one of them; a lost one is fought again.
    Bout { man: Actor, lost: f32 },
    /// GANG HOOK: Mallone's motors after him on the way to a mark; `from` is where he was when
    /// it began (and what he was driving), where a failed chase is set up again.
    Chase { retry: f32, from: (f32, f32, f32, Option<CarKind>) },
    /// DRIVEN HOOK: driven somewhere by one of them, with lines over the ride.
    Ride { talk: Option<Talk>, driver: Actor, look: crate::look::Look },
    Work(u32),
    Follow,
    /// He does something where the stage brought him (`act`, `act.rs`).
    Act(Box<ActRun>),
}

/// The longest a cut scene's last picture is held for a take still playing at its end.
const TAKE_HOLD: f32 = 4.0;

impl Director {
    /// One frame of the story, after the simulation has stepped.
    pub fn update(&mut self, sim: &mut Sim, dt: f32) {
        self.time += dt;
        self.veil = (self.veil - dt).max(0.0);
        // the flag `cob.gone` keeps the cob off his tether on The Green (as the gry job does),
        // and `mare.gone` Maureen's mare off hers
        sim.cue(Cue::Horse(HorseCue::Away { cob: self.st.flags.contains("cob.gone"), mare: self.st.flags.contains("mare.gone") }));
        self.unseen(sim);
        // (the calendar turns at five whatever the story is doing: `days.rs`)
        self.calendar(sim);
        self.back_begin();
        self.dip_tick(sim, dt);
        if self.run.is_none() {
            if self.autostart {
                self.autostart = false;
                if let Some(s) = self.next_scene() {
                    let id = s.id.clone();
                    self.start(sim, &id, true);
                }
            }
            // (once, when a scene has ended: the harness's `act` may set it otherwise)
            if std::mem::take(&mut self.acted) {
                sim.player.perf = Default::default();
            }
            if std::mem::take(&mut self.settle) {
                sim.cue(Cue::Horse(HorseCue::Settle));
            }
            self.camera = None;
            self.control = false;
            self.mouth_px = 0.0;
            self.labels.retain_mut(|l| {
                l.t -= dt;
                l.t > 0.0
            });
            self.back_tick(sim, dt);
            self.score_clock(dt);
            // the fires he has lit, kept going (`act.rs`)
            self.kept_fires(sim, dt);
            // the week before the fair: the calendar, what is offered, the regulars (`days.rs`);
            // while he goes to bed or gets up, that instead (`bed.rs`)
            if self.in_bed() {
                self.bed_tick(sim, dt);
            } else {
                self.days_tick(sim, dt);
            }
            self.hold(sim);
            self.keep_varder_show(sim);
            return;
        }
        let mut guard = 0;
        // stages that finish at once (a goto, a flag, a wait of nothing) run on in the same frame
        while guard < 16 {
            guard += 1;
            if !self.step(sim, dt) {
                break;
            }
            if self.run.is_none() {
                // the scene finished: the next one begins where the player is (under a dip to
                // black if the hour or the place changes: `dip.rs`)
                if let Some(s) = self.next_scene() {
                    let id = s.id.clone();
                    self.follow_on(sim, &id);
                } else {
                    // (PLAY-AS HOOK: with no scene to follow, the player is Ladjo again)
                    sim.play_as(None);
                }
                break;
            }
        }
        // (a flag set by a stage that has just begun counts from this frame; and on a jump or a
        // cut, when the picture changes anyway, the cob is put where the story says at once)
        sim.cue(Cue::Horse(HorseCue::Away { cob: self.st.flags.contains("cob.gone"), mare: self.st.flags.contains("mare.gone") }));
        if std::mem::take(&mut self.settle) {
            sim.cue(Cue::Horse(HorseCue::Settle));
        }
        self.move_actors(sim, dt);
        self.burn(sim, dt);
        self.kept_fires(sim, dt);
        // (a cut scene held at a time by the harness holds its gestures there too)
        if !matches!(self.run.as_ref().map(|r| &r.phase), Some(Phase::Cut(c)) if c.paused) {
            self.gesture_clock(dt);
        }
        self.perform(sim);
        self.note_mouth(sim);
        self.back_tick(sim, dt);
        self.labels.retain_mut(|l| {
            l.t -= dt;
            l.t > 0.0
        });
        self.next_req = false;
        self.pick = None;
        self.score_clock(dt);
        self.hold(sim);
        self.keep_varder_show(sim);
    }

    /// What the scene asks of the town's answer to him (`StoryHold`): while a scene runs the
    /// police and Mallone's lookouts are stood down, except in a stage built on them (`escape`);
    /// a cut scene or a conversation shields him (no hurt, no arrest, no hospital); and going
    /// down he is put back where the stage began. Outside a scene, nothing: the town as ever.
    pub(super) fn hold(&self, sim: &mut Sim) {
        // (the scene's three; what else is asked of the town is not the story's to change)
        let (stand_down, shield, retry) = match self.run.as_ref() {
            Some(run) => (!matches!(run.phase, Phase::Escape), self.control, run.retry),
            None => (false, false, None),
        };
        sim.cue(Cue::Town(TownCue::Hold { stand_down, shield, retry }));
        // the loose horses keep out of the way of the scene's people, him, and the camera that
        // a cut scene or a conversation has (`animals.rs`)
        let mut spots = vec![];
        if let Some(run) = self.run.as_ref() {
            for a in run.actors.iter().filter(|a| a.id != 0) {
                if let Some(h) = sim.humans.iter().find(|h| h.id == a.id) {
                    spots.push((h.x, h.z, 1.3));
                }
            }
            spots.push((sim.player.x, sim.player.z, 1.3));
            if let Some((eye, _, _)) = self.camera {
                spots.push((eye[0], eye[2], 1.6));
            }
        }
        sim.cue(Cue::Town(TownCue::KeepClear(spots)));
    }

    /// Runs the current stage. Returns true when it ended (so the next can begin at once).
    pub(super) fn step(&mut self, sim: &mut Sim, dt: f32) -> bool {
        let Some(run) = self.run.as_mut() else { return false };
        let sc = &story().scenes[run.sc];
        if run.stage >= sc.stages.len() {
            self.finish_scene(sim);
            return true;
        }
        let st = &sc.stages[run.stage];
        let phase = std::mem::replace(&mut run.phase, Phase::Enter);
        let (phase, done) = match phase {
            Phase::Enter => {
                if !self.st.holds(&st.cond) {
                    // a stage whose condition does not hold is passed over
                    let run = self.run.as_mut().unwrap();
                    run.stage += 1;
                    return true;
                }
                // (where he goes back to if he goes down on this stage)
                self.run.as_mut().unwrap().retry = Some((sim.player.x, sim.player.z, sim.player.heading));
                for e in st.start.clone() {
                    self.apply(sim, &e);
                }
                // a cut scene takes the camera: what waited for him to look away goes out now;
                // anyone else the stage needs who is still waiting walks in (`sight.rs`)
                if let Verb::Cut { cut } = &st.verb {
                    self.flush(sim);
                    // (and a `clock` waiting for a cut or a dip moves the day on now: `dip.rs`)
                    let clock = std::mem::take(&mut self.clock);
                    if clock != 0.0 {
                        self.out.push(Out::Clock(clock));
                    }
                    // (and its set is the scene's while it plays: nobody else on it)
                    if let Some(c) = sc.cuts.iter().find(|c| &c.id == cut) {
                        self.clear_cut_set(sim, c);
                    }
                } else {
                    self.call_in_for(sim, st);
                }
                (self.enter(sim, st), false)
            }
            other => self.tick(sim, st, other, dt),
        };
        let Some(run) = self.run.as_mut() else { return true };
        run.phase = phase;
        if done {
            let ph = std::mem::replace(&mut self.run.as_mut().unwrap().phase, Phase::Enter);
            self.leave_phase(sim, ph);
            for e in st.then.clone() {
                self.apply(sim, &e);
            }
            let run = self.run.as_mut().unwrap();
            run.n += 1;
            run.phase = Phase::Enter;
            let jump = match &st.verb {
                Verb::Goto { stage } => sc.stage_index(stage),
                Verb::End => Some(sc.stages.len()),
                _ => None,
            };
            run.stage = run.goto.take().or(jump).unwrap_or(run.stage + 1);
            self.camera = None;
            self.control = false;
            return true;
        }
        false
    }

    pub(super) fn mark(&self, m: &str) -> Option<(f32, f32, f32)> {
        self.run.as_ref()?.marks.get(m).copied()
    }

    pub(super) fn actor_pos(&self, sim: &Sim, cast: &str) -> Option<(f32, f32, f32)> {
        if cast == self.me() {
            return Some((sim.player.x, sim.player.z, sim.player.heading));
        }
        let a = self.run.as_ref()?.actors.iter().find(|a| a.cast == cast)?;
        sim.humans.iter().find(|h| h.id == a.id).map(|h| (h.x, h.z, h.heading))
    }

    pub(super) fn vehicle(&self, id: &str) -> Option<u32> {
        self.run.as_ref()?.vehicles.iter().find(|v| v.0 == id).map(|v| v.1)
    }

    /// The picture is black (going down, a stage set up again, a dip): what is put out now
    /// is put out unseen.
    pub(super) fn black(&self, sim: &Sim) -> bool {
        sim.down_fade() >= 0.99 || self.veil >= VEIL - 0.05 || self.dip_fade() >= 0.99
    }

    /// The scene's vehicle, fit to be ridden: one that has gone (cleared away, taken) or is a
    /// write-off is put back on its mark, so the stage that needs it is set up again once
    /// rather than failing "the motor is gone" every time it is retried. Not in front of him:
    /// while he can see the mark (or the wreck on it) it is `Err`, and the stage waits.
    /// (`Ok(None)`: the scene has no such vehicle, and any will do.)
    pub(super) fn ready_vehicle(&mut self, sim: &mut Sim, id: &str) -> Result<Option<u32>, ()> {
        let Some(old) = self.vehicle(id) else { return Ok(None) };
        if sim.cars.iter().any(|c| c.id == old && !c.wreck && c.burn < 0.0 && !c.broken()) {
            return Ok(Some(old));
        }
        let Some(run) = self.run.as_ref() else { return Ok(None) };
        let Some(v) = story().scenes[run.sc].vehicles.iter().find(|v| v.id == id) else { return Ok(None) };
        let Some(&(x, z, h)) = run.marks.get(&v.mark) else { return Ok(None) };
        let wreck = sim.cars.iter().find(|c| c.id == old).map(|c| (c.x, c.z));
        // (behind black, going down or under a dip, nothing is in sight)
        if !self.black(sim) && (sim.in_sight(x, z, 3.0) || wreck.is_some_and(|w| sim.in_sight(w.0, w.1, 3.0))) {
            return Err(());
        }
        use CarKind::*;
        let kind = [("hatch", Hatch), ("mini", Mini), ("sedan", Sedan), ("sports", Sports), ("jeep", Jeep), ("van", Van), ("police", Police), ("swat", Swat)].into_iter().find(|k| k.0 == v.kind).map_or(Trap, |k| k.1);
        let yaw = face_heading(run, sim, &v.face, (x, z), h);
        sim.world.ensure(x, z, 10_000);
        sim.absorb_fresh_cells();
        // (what is left of the old one is the town's to clear away; the kerb is cleared for it)
        if let Some(c) = sim.cars.iter_mut().find(|c| c.id == old) {
            c.job = false;
        }
        sim.cars.retain(|c| !(c.driver == Driver::None && sim.jobs.own_of(c.id) == 0 && !c.job && (c.x - x).abs() < 5.0 && (c.z - z).abs() < 5.0));
        let colour = if kind == Trap { v.colour } else { crate::sim::CAR_COLORS[(v.colour as usize) % 12] };
        let new = sim.spawn_car(kind, x, z, yaw, colour);
        if let Some(c) = sim.cars.iter_mut().find(|c| c.id == new) {
            c.pristine = false;
            c.job = true;
            c.unhitched = v.unhitched;
        }
        if let Some(q) = self.run.as_mut().and_then(|r| r.vehicles.iter_mut().find(|v| v.0 == id)) {
            q.1 = new;
        }
        Ok(Some(new))
    }

    /// GANG HOOK: a chase lost (flogged, nicked) is set up again as it began, behind a fade: his
    /// motors and lads that are left go, he is put back where it started (`chase_spot`), in a
    /// motor of the kind he had then or on foot if he was, and the chase is called again
    /// (`enter`). Gone down, he has already been put there by `Sim::respawn` (the stage's retry
    /// point is the chase's spot) and the wake from black covers it: no second move, no second
    /// fade.
    pub(super) fn chase_again(&mut self, sim: &mut Sim, from: (f32, f32, f32, Option<CarKind>)) {
        sim.gang_call_off();
        let gone: Vec<u32> = sim.cars.iter().filter(|c| sim.gang.motor(c.id) != 0 && c.driver != Driver::Player).map(|c| c.id).collect();
        sim.cars.retain(|c| !gone.contains(&c.id));
        let lads: Vec<u32> = sim.humans.iter().filter(|hm| !hm.actor && sim.boxing.fighter(hm.id).is_some_and(|f| f.gang)).map(|hm| hm.id).collect();
        for id in &lads {
            sim.boxing.set_fighter(*id, None);
        }
        sim.humans.retain(|hm| !lads.contains(&hm.id));
        let (x, z, h) = chase_spot(from);
        let woke = sim.down_fade() > 0.0;
        if sim.player.car.is_some() || (sim.player.x - x).hypot(sim.player.z - z) > 0.5 {
            teleport(sim, x, z, h);
        }
        if let Some(kind) = from.3 {
            let col = crate::sim::CAR_COLORS[(sim.cars.len() * 5 + 3) % 12];
            let id = sim.spawn_car(kind, x, z, h, col);
            if let Some(c) = sim.cars.iter_mut().find(|c| c.id == id) {
                c.pristine = false;
            }
            sim.mount_nearest();
        }
        sim.cue(Cue::Show(Fx::ClearBig));
        // (a new picture: whatever was waiting for him to look away goes out; the screen comes
        // up out of black, unless it is already coming up from his going down)
        self.flush(sim);
        if !woke {
            self.veil = VEIL;
        }
    }

    pub(super) fn story_job(&self, sim: &mut Sim, st: &StageDef, (x, z): (f32, f32), r: f32, mode: Mode, car: Option<u32>, dwell: f32) {
        let sc = &story().scenes[self.run.as_ref().unwrap().sc];
        let text = match (&st.verb, st.text.is_empty()) {
            (Verb::Talk { cast, .. }, true) => format!("Talk to {}", story().cast(cast).map_or(cast.as_str(), |k| k.name.as_str())),
            _ => self.render_hud(&st.text),
        };
        sim.cue(Cue::Job(JobCue::Story { title: &sc.title, text: &text, at: (x, z), r, mode, car, dwell }));
    }

    /// Sets a stage going; returns its phase.
    pub(super) fn enter(&mut self, sim: &mut Sim, st: &StageDef) -> Phase {
        let job = |kind: &str| Phase::Job { kind: kind.to_string(), retry: 0.0 };
        match &st.verb {
            Verb::Go { mark, r } => match self.mark(mark) {
                Some((x, z, _)) => {
                    self.story_job(sim, st, (x, z), *r, Mode::Any, None, 0.0);
                    job("story")
                }
                None => Phase::Wait(0.0),
            },
            Verb::Drive { mark, r } => match self.mark(mark) {
                Some((x, z, _)) => {
                    self.story_job(sim, st, (x, z), *r, Mode::Drive, None, 0.6);
                    job("story")
                }
                None => Phase::Wait(0.0),
            },
            Verb::Ride { vehicle, mark, r } => match (self.mark(mark), self.ready_vehicle(sim, vehicle)) {
                (Some((x, z, _)), Ok(car)) => {
                    self.story_job(sim, st, (x, z), *r, Mode::Drive, car, 0.6);
                    job("story")
                }
                // the vehicle is to be put back where he can see: the stage is set up again
                // in a moment, once he cannot (`Phase::Job` retries)
                (Some(_), Err(())) => {
                    // (with no job of its own running, the last one's result must not count)
                    sim.cue(Cue::Job(JobCue::Forget));
                    job("story")
                }
                _ => Phase::Wait(0.0),
            },
            Verb::Fetch { mark, .. } | Verb::Deliver { mark, .. } => match self.mark(mark) {
                Some((x, z, _)) => {
                    self.story_job(sim, st, (x, z), 2.5, Mode::Foot, None, 1.0);
                    job("story")
                }
                None => Phase::Wait(0.0),
            },
            Verb::Talk { cast, .. } => match self.actor_pos(sim, cast) {
                Some((x, z, _)) if (x - sim.player.x).hypot(z - sim.player.z) > 3.2 => {
                    self.story_job(sim, st, (x, z), 2.8, Mode::Foot, None, 0.0);
                    Phase::Approach { down: false }
                }
                _ => self.talk(sim, st, true),
            },
            Verb::Say { .. } => self.talk(sim, st, true),
            Verb::Narrate { .. } => self.talk(sim, st, false),
            Verb::Cut { cut } => self.enter_cut(sim, cut),
            Verb::Wait { secs } => Phase::Wait(*secs),
            Verb::Escape => Phase::Escape,
            Verb::Fight { who } => self.enter_fight(sim, who),
            Verb::Bout { cast, style, mark } => match (self.mark(mark), self.take_actor(cast)) {
                (Some((x, z, _)), Some(man)) => {
                    let name = story().cast(cast).map_or("", |k| k.name.as_str());
                    let place = story().scenes[self.run.as_ref().unwrap().sc].place(mark).map_or(String::new(), |p| p.name.clone());
                    sim.bout_with(man.id, x, z, &place, crate::boxing::Style::from_key(style).unwrap_or(crate::boxing::Style::Boxer), name);
                    Phase::Bout { man, lost: 0.0 }
                }
                (_, man) => {
                    if let Some(a) = man {
                        self.give_actor(sim, a);
                    }
                    Phase::Wait(0.0)
                }
            },
            Verb::Chase { cars, mark, r } => match self.mark(mark) {
                Some((x, z, _)) => {
                    sim.gang_chase(*cars);
                    self.story_job(sim, st, (x, z), *r, Mode::Drive, None, 0.6);
                    let car = sim.player_car().map(|i| sim.cars[i].kind);
                    Phase::Chase { retry: 0.0, from: (sim.player.x, sim.player.z, sim.player.heading, car) }
                }
                None => Phase::Wait(0.0),
            },
            Verb::Passenger { vehicle, driver, mark, dialogue } => self.enter_passenger(sim, vehicle, driver, mark, dialogue),
            Verb::Job { kind, seed } => {
                sim.cue(Cue::Job(JobCue::Forget));
                if let Some(k) = JobKind::from_key(kind) {
                    sim.cue(Cue::Job(JobCue::Start(k, *seed)));
                }
                job(kind)
            }
            Verb::Work { .. } => Phase::Work(sim.jobs.done),
            Verb::Follow { cast, mark } => {
                if let (Some((x, z, _)), Some(run)) = (self.mark(mark), self.run.as_mut()) {
                    if let Some(a) = run.actors.iter_mut().find(|a| &a.cast == cast) {
                        a.to = (x, z);
                        a.speed = 1.3;
                    }
                }
                Phase::Follow
            }
            Verb::Goto { .. } | Verb::End => Phase::Wait(0.0),
        }
    }

    /// Sets the cut scene `cut` going (`enter`).
    fn enter_cut(&mut self, sim: &mut Sim, cut: &str) -> Phase {
        let sc = &story().scenes[self.run.as_ref().unwrap().sc];
        match sc.cuts.iter().position(|c| &c.id == cut) {
            Some(ci) => {
                // a cut scene that walks him somewhere has him on foot: if he came on a
                // trap or in a motor he is stood down beside it (the cut frames it)
                let me = self.me();
                let walks = sc.cuts[ci].events.iter().any(|e| matches!(&e.ev, Ev::Move { cast, .. } if cast == me));
                if let Some(i) = sim.player_car().filter(|_| walks) {
                    let c = &sim.cars[i];
                    let d = crate::sim::door_local(c.kind, 1.0);
                    let (mut x, mut z) = c.local(d.0 + 0.4, d.1);
                    sim.world.collide_circle(&mut x, &mut z, 0.4);
                    let h = c.h;
                    teleport(sim, x, z, h);
                }
                let run = self.run.as_ref().unwrap();
                let start = run.actors.iter().enumerate().filter_map(|(i, a)| sim.humans.iter().find(|h| h.id == a.id).map(|h| (i, h.x, h.z, h.heading))).collect();
                Phase::Cut(Box::new(CutRun::new(ci, start, (sim.player.x, sim.player.z, sim.player.heading))))
            }
            None => Phase::Wait(0.0),
        }
    }

    /// Sets a fight going with the scene's men `who` (each with his style) (`enter`).
    fn enter_fight(&mut self, sim: &mut Sim, who: &[(String, String)]) -> Phase {
        // BOXING HOOK: the scene's men are Mallone's and come at him (fight.rs runs them)
        let mut men = vec![];
        for (cast, style) in who {
            let Some(a) = self.take_actor(cast) else { continue };
            let name = story().cast(cast).map_or("", |k| k.name.as_str());
            sim.make_hostile(a.id, crate::boxing::Style::from_key(style).unwrap_or(crate::boxing::Style::Brawler), name);
            if let Some(f) = sim.boxing.fighter_mut(a.id) {
                f.story = true;
            }
            // (a story's men are not the gang's own lot: off his ground they do not walk away)
            if let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) {
                h.actor = false;
                let mut perf = crate::gesture::Perform::default();
                perf.face = crate::face::EXPRESSIONS.iter().position(|e| *e == "angry").unwrap_or(0) as u8;
                sim.acting.set_perf(h.id, perf);
            }
            men.push(a);
        }
        sim.boxing.me.downs = 0;
        sim.boxing.fists = true;
        // (the scene's set piece: the fight camera looks towards its backdrop)
        let backdrop = story().scenes[self.run.as_ref().unwrap().sc].backdrop.as_ref().map(|b| b.0.clone());
        sim.boxing.backdrop = backdrop.and_then(|m| self.mark(&m)).map(|(x, z, _)| (x, z));
        Phase::Fight { men, lost: 0.0 }
    }

    /// Sets a ride going as a passenger in `vehicle`, driven by `driver` to `mark`, with a
    /// `dialogue` on the way if there is one (`enter`).
    fn enter_passenger(&mut self, sim: &mut Sim, vehicle: &str, driver: &str, mark: &str, dialogue: &Option<String>) -> Phase {
        // (a townsperson, not the police, at the wheel)
        let look = story().cast(driver).map_or(crate::look::Look::Town(5), |k| match k.look {
            Look::Wears(l) if !matches!(l, crate::look::Look::Bobby(_) | crate::look::Look::Armed(_)) => l,
            _ => crate::look::Look::Town(5),
        });
        match (self.mark(mark), self.vehicle(vehicle), self.take_actor(driver)) {
            (Some((x, z, _)), Some(vid), Some(a)) => {
                // she gets in at her door; he is sat beside her
                sim.humans.retain(|h| h.id != a.id);
                if let Some(i) = sim.player_car() {
                    sim.cars[i].driver = Driver::None;
                    sim.cars[i].hb = true;
                }
                sim.player.board = None;
                sim.player.rag = None;
                if let Some(c) = sim.cars.iter_mut().find(|c| c.id == vid) {
                    c.driver = Driver::None;
                    sim.player.x = c.x;
                    sim.player.z = c.z;
                }
                sim.player.car = Some(vid);
                if !sim.driven_start(vid, (x, z), look) {
                    self.errors.push(format!("passenger: no way by road to {}", mark));
                }
                let mut talk = None;
                if let Some(d) = dialogue {
                    let sc = &story().scenes[self.run.as_ref().unwrap().sc];
                    if let Some(dlg) = sc.dialogues.iter().position(|q| &q.id == d) {
                        let mut t = Talk { dlg, item: 0, t: 0.0, dur: 0.0, line: None, choosing: None, control: false, aim: None };
                        self.talk_next(sim, sc, &mut t, false);
                        talk = Some(t);
                    }
                }
                Phase::Ride { talk, driver: a, look }
            }
            (_, _, a) => {
                if let Some(a) = a {
                    self.give_actor(sim, a);
                }
                Phase::Wait(0.0)
            }
        }
    }

    pub(super) fn talk(&mut self, sim: &mut Sim, st: &StageDef, control: bool) -> Phase {
        let sc = &story().scenes[self.run.as_ref().unwrap().sc];
        let id = match &st.verb {
            Verb::Talk { dialogue, .. } | Verb::Say { dialogue } | Verb::Narrate { dialogue } => dialogue,
            _ => return Phase::Wait(0.0),
        };
        let Some(dlg) = sc.dialogues.iter().position(|d| &d.id == id) else { return Phase::Wait(0.0) };
        if control && sim.player.car.is_none() {
            sim.player.speed = 0.0;
        }
        let mut t = Talk { dlg, item: 0, t: 0.0, dur: 0.0, line: None, choosing: None, control, aim: None };
        self.talk_next(sim, sc, &mut t, false);
        Phase::Talk(t)
    }

    /// Moves a conversation on to its next line or choice that applies. Returns false at the end.
    pub(super) fn talk_next(&mut self, sim: &mut Sim, sc: &Scene, t: &mut Talk, advance: bool) -> bool {
        let d = &sc.dialogues[t.dlg];
        if advance {
            t.item += 1;
        }
        while t.item < d.items.len() {
            match &d.items[t.item] {
                DItem::Line(l) if !self.st.holds(&l.cond) => t.item += 1,
                DItem::Line(l) => {
                    for w in words_in(&l.text) {
                        self.learn(sim, &w, HEARD);
                    }
                    for e in l.then.clone() {
                        self.apply(sim, &e);
                    }
                    t.t = 0.0;
                    t.dur = line_secs(&l.text);
                    t.line = Some((l.speaker.clone(), l.key.clone()));
                    self.line_acts(l);
                    t.choosing = None;
                    self.out.push(Out::Voice(sc.take_id(&l.key)));
                    return true;
                }
                DItem::Choose { .. } => {
                    t.choosing = Some(t.item);
                    t.line = None;
                    t.t = 0.0;
                    return true;
                }
            }
        }
        t.line = None;
        t.choosing = None;
        false
    }

    /// One frame of a stage under way. Returns the phase and whether the stage is done.
    pub(super) fn tick(&mut self, sim: &mut Sim, st: &StageDef, phase: Phase, dt: f32) -> (Phase, bool) {
        match phase {
            Phase::Job { kind, retry } => match self.tick_job(sim, st, kind, retry, dt) {
                // there: and now what he does there, if the stage has him do something
                (ph, true) => match self.act_begin(sim, st) {
                    Some(act) => (act, false),
                    None => (ph, true),
                },
                other => other,
            },
            Phase::Act(a) => self.tick_act(sim, a, dt),
            Phase::Approach { down } => self.tick_approach(sim, st, down),
            Phase::Talk(t) => self.tick_talk(sim, t, dt),
            Phase::Cut(c) => self.tick_cut(sim, c, dt),
            Phase::Wait(mut s) => {
                s -= dt;
                (Phase::Wait(s), s <= 0.0)
            }
            Phase::Escape => (Phase::Escape, sim.heat.level == 0),
            Phase::Fight { men, lost } => self.tick_fight(sim, men, lost, dt),
            Phase::Bout { man, lost } => self.tick_bout(sim, st, man, lost, dt),
            Phase::Chase { retry, from } => self.tick_chase(sim, st, retry, from, dt),
            Phase::Ride { talk, driver, look } => {
                // the lines over the ride play as narration does: no control taken
                let talk = match talk {
                    Some(mut t) if t.t < 0.0 => {
                        t.t += dt;
                        Some(t)
                    }
                    Some(t) => match self.tick(sim, st, Phase::Talk(t), dt) {
                        (Phase::Talk(t), false) => Some(t),
                        _ => None,
                    },
                    None => None,
                };
                let done = sim.driven_done() && talk.is_none();
                (Phase::Ride { talk, driver, look }, done || sim.driven.is_none())
            }
            Phase::Work(base) => {
                let Verb::Work { n } = &st.verb else { return (Phase::Work(base), true) };
                (Phase::Work(base), sim.jobs.done >= base + n)
            }
            Phase::Follow => {
                let Verb::Follow { cast, .. } = &st.verb else { return (Phase::Follow, true) };
                let Some((x, z, _)) = self.actor_pos(sim, cast) else { return (Phase::Follow, true) };
                let d = (x - sim.player.x).hypot(z - sim.player.z);
                let run = self.run.as_mut().unwrap();
                let a = run.actors.iter_mut().find(|a| &a.cast == cast).unwrap();
                // they wait for him when he falls behind
                a.speed = if d > 14.0 { 0.0 } else { 1.3 };
                let arrived = (x - a.to.0).hypot(z - a.to.1) < 0.6;
                (Phase::Follow, arrived && d < 7.0)
            }
            Phase::Enter => (Phase::Enter, false),
        }
    }

    /// A stage waiting on a job (`Phase::Job`): he gets down at a stage done on foot; a job failed
    /// or dropped is set up again.
    fn tick_job(&mut self, sim: &mut Sim, st: &StageDef, kind: String, mut retry: f32, dt: f32) -> (Phase, bool) {
        // a stage done on foot (fetch, deliver), and he has pulled up at it on a trap or
        // in a motor: he gets down
        let foot = match &st.verb {
            Verb::Fetch { mark, .. } | Verb::Deliver { mark, .. } => self.mark(mark),
            _ => None,
        };
        if let Some((x, z, _)) = foot {
            if sim.player.car.is_some() && (x - sim.player.x).hypot(z - sim.player.z) < GET_DOWN && sim.player.speed.abs() < 2.5 {
                sim.exit_car();
            }
        }
        let key = if kind == "story" { "story" } else { kind.as_str() };
        let running = sim.jobs.active.as_ref().is_some_and(|j| j.kind.key() == key);
        if !running {
            let last = sim.jobs.last.clone();
            if last == format!("done:{}", key) {
                return (Phase::Job { kind, retry }, true);
            }
            // failed or dropped: set it up again after a moment (or as soon as the
            // picture is black: he went down, and his vehicle is put back unseen)
            retry += dt;
            if retry > 2.0 || (retry > 0.5 && self.black(sim)) {
                sim.cue(Cue::Job(JobCue::Forget));
                return (self.enter(sim, st), false);
            }
        }
        (Phase::Job { kind, retry }, false)
    }

    /// Walking up to someone to talk (`Phase::Approach`): the marker follows them, and the talk
    /// begins when he is close (and down off whatever he came in).
    fn tick_approach(&mut self, sim: &mut Sim, st: &StageDef, mut down: bool) -> (Phase, bool) {
        let Verb::Talk { cast, .. } = &st.verb else { return (Phase::Approach { down }, true) };
        let pos = self.actor_pos(sim, cast);
        // the marker follows them if they move
        if let (Some((x, z, _)), Some(j)) = (pos, sim.jobs.active.as_mut()) {
            if j.kind == JobKind::Story {
                if let Some(t) = j.stages.get_mut(0).and_then(|s| s.targets.get_mut(0)) {
                    t.x = x;
                    t.z = z;
                }
            }
        }
        let d = pos.map_or(f32::MAX, |(x, z, _)| (x - sim.player.x).hypot(z - sim.player.z));
        // pulled up by them on a trap or in a motor: he gets down to talk, and the talk
        // begins once he is down (nobody talks to a man through a windscreen)
        if sim.player.car.is_some() && d < GET_DOWN && sim.player.speed.abs() < 2.5 {
            sim.exit_car();
            down = true;
        }
        let getting_down = sim.player.car.is_some() || sim.player.board.is_some();
        let close = !getting_down && d < if down { GET_DOWN + 2.0 } else { 3.3 };
        let job_done = sim.jobs.active.as_ref().map_or(true, |j| j.kind != JobKind::Story);
        if close || (job_done && !getting_down) {
            if sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story) {
                sim.cue(Cue::Job(JobCue::Cancel));
            }
            sim.cue(Cue::Job(JobCue::Forget));
            return (self.talk(sim, st, true), false);
        }
        (Phase::Approach { down }, false)
    }

    /// A dialogue under way (`Phase::Talk`): a choice made, the next line on its time or on a key,
    /// the camera, and he turns to whom he is talking with.
    fn tick_talk(&mut self, sim: &mut Sim, mut t: Talk, dt: f32) -> (Phase, bool) {
        let sc = &story().scenes[self.run.as_ref().unwrap().sc];
        self.control = t.control;
        if let Some(ci) = t.choosing {
            let DItem::Choose { options, .. } = &sc.dialogues[t.dlg].items[ci] else { return (Phase::Talk(t), true) };
            if let Some(n) = self.pick.filter(|n| *n < options.len()) {
                let o = &options[n];
                self.st.flags.insert(format!("{}.{}", sc.dialogues[t.dlg].id, o.key));
                for e in o.then.clone() {
                    self.apply(sim, &e);
                }
                sim.cue(Cue::Show(Fx::Sound { name: "click", vol: 1.0 }));
                if !self.talk_next(sim, sc, &mut t, true) {
                    return (Phase::Talk(t), true);
                }
            }
            self.talk_camera(sim, &mut t);
            return (Phase::Talk(t), false);
        }
        t.t += dt;
        if let Some((_, key)) = &t.line {
            if let Some(d) = self.takes.get(&sc.take_id(key)) {
                t.dur = t.dur.max(*d + 0.35);
            }
        }
        let next = t.t >= t.dur || ((t.control && self.use_key) || self.next_req) && t.t > 0.25;
        if next {
            self.next_req = false;
        }
        if next && !self.talk_next(sim, sc, &mut t, true) {
            return (Phase::Talk(t), true);
        }
        self.talk_camera(sim, &mut t);
        // (and he turns to whom he is talking with, on foot)
        if t.control && sim.player.car.is_none() && sim.player.rag.is_none() {
            if let Some((x, z, _)) = self.talk_partner(sim, &t).and_then(|o| self.actor_pos(sim, &o)) {
                let (dx, dz) = (x - sim.player.x, z - sim.player.z);
                if dx.hypot(dz) > 0.3 {
                    sim.player.heading = lerp_angle(sim.player.heading, dx.atan2(dz), (4.0 * dt).min(1.0));
                }
            }
        }
        (Phase::Talk(t), false)
    }

    /// A cut scene under way (`Phase::Cut`): skipped, or on along its timeline, and held at its end
    /// for a take still playing.
    fn tick_cut(&mut self, sim: &mut Sim, mut c: Box<CutRun>, dt: f32) -> (Phase, bool) {
        let sc = &story().scenes[self.run.as_ref().unwrap().sc];
        self.control = true;
        let cut = &sc.cuts[c.cut];
        if self.skip_key {
            // skipped: everything still to happen happens now, without the sound
            self.cut_advance(sim, sc, &mut c, cut.end + 0.01, false);
            self.fast_forward_actors(sim);
            return (Phase::Cut(c), true);
        }
        if !c.paused {
            let to = c.t + dt;
            self.cut_advance(sim, sc, &mut c, to, true);
        }
        // (held where the timeline has them while it is held)
        super::cut::cut_vehicles(sim, &c);
        self.cut_camera(sim, &mut c);
        // a recorded take still playing at the end holds the last picture until it is
        // done (never more than a few seconds): the next stage does not talk over it
        // (the timeline stops at its end, so the time held is counted apart: `t` alone
        // never reaches the end plus TAKE_HOLD, and a take running on past it held the
        // cut for good)
        let at_end = c.t >= cut.end && !c.paused;
        if at_end {
            c.held += dt;
        }
        let take_left = c.line.as_ref().and_then(|(_, key, _, from)| self.takes.get(&sc.take_id(key)).map(|d| from + d - c.t.max(cut.end) - c.held));
        let held = take_left.is_some_and(|l| l > 0.0) && c.held < TAKE_HOLD;
        let done = at_end && !held;
        (Phase::Cut(c), done)
    }

    /// A fight with the scene's people (`Phase::Fight`): done when every one of them has had
    /// enough; if they left him on the floor they come again.
    fn tick_fight(&mut self, sim: &mut Sim, men: Vec<Actor>, mut lost: f32, dt: f32) -> (Phase, bool) {
        // done when every one of them has had enough (on the floor for good, or run)
        let (px, pz) = (sim.player.x, sim.player.z);
        let state = |id: u32| sim.humans.iter().find(|h| h.id == id).map(|h| (sim.boxing.fighter(h.id).map_or((true, false), |f| (f.out, f.leave)), (h.x - px).hypot(h.z - pz)));
        // (or the police came and they walked off from it: that is the end of it too)
        let melted = sim.police_broke_it_up();
        let gone = men.iter().all(|a| state(a.id).map_or(true, |((out, leave), _)| out || leave));
        let done = men.iter().all(|a| state(a.id).map_or(true, |((out, _), d)| out || d > 45.0)) || (melted && gone);
        // they left him on the floor: a little later they come again
        let beaten = !done && gone;
        if beaten {
            lost += dt;
            if lost > 5.0 && sim.player.rag.is_none() {
                lost = 0.0;
                for a in &men {
                    if let Some(f) = sim.humans.iter_mut().find(|h| h.id == a.id).and_then(|h| sim.boxing.fighter_mut(h.id)) {
                        if !f.out {
                            f.leave = false;
                            f.hostile = true;
                            f.calm = 0.0;
                        }
                    }
                }
                sim.boxing.me.downs = 0;
                sim.cue(Cue::Show(Fx::Toast("THEY'RE NOT DONE WITH YOU".into())));
            }
        }
        (Phase::Fight { men, lost }, done)
    }

    /// A fair fight (`Phase::Bout`): won, or lost and taken again when he has his breath back.
    fn tick_bout(&mut self, sim: &mut Sim, st: &StageDef, man: Actor, mut lost: f32, dt: f32) -> (Phase, bool) {
        let r = sim.boxing.result;
        let over = sim.boxing.bout.is_none();
        if r == "lost" && over {
            // counted out: he takes it again when he has his breath back
            lost += dt;
            if lost > 3.0 {
                let Verb::Bout { cast, style, mark } = &st.verb else { return (Phase::Bout { man, lost }, true) };
                if let Some((x, z, _)) = self.mark(mark) {
                    let name = story().cast(cast).map_or("", |k| k.name.as_str());
                    sim.boxing.me.daze = 0.0;
                    sim.bout_with(man.id, x, z, "", crate::boxing::Style::from_key(style).unwrap_or(crate::boxing::Style::Boxer), name);
                }
                lost = 0.0;
            }
        }
        (Phase::Bout { man, lost }, r == "won" && over)
    }

    /// Mallone's motors after him (`Phase::Chase`): a lost chase is called off and set up again
    /// from where it began.
    fn tick_chase(&mut self, sim: &mut Sim, st: &StageDef, mut retry: f32, from: (f32, f32, f32, Option<CarKind>), dt: f32) -> (Phase, bool) {
        let running = sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story);
        if !running {
            if sim.jobs.last == "done:story" {
                return (Phase::Chase { retry, from }, true);
            }
            // lost (flogged, nicked): his motors are called off at once, not left to
            // stand about while he is down; once he is on his feet again the chase is set
            // up again from its start, with fresh motors after him
            if retry == 0.0 {
                sim.gang_call_off();
            }
            // gone down, he wakes where the chase is set up again (`Sim::respawn` reads
            // the stage's retry point), so `chase_again` has nothing to move
            if sim.player.dead {
                self.run.as_mut().unwrap().retry = Some(chase_spot(from));
            }
            retry += dt;
            if retry > 2.0 && !sim.player.dead && sim.player.rag.is_none() {
                sim.cue(Cue::Job(JobCue::Forget));
                self.chase_again(sim, from);
                let mut ph = self.enter(sim, st);
                if let Phase::Chase { from: f, .. } = &mut ph {
                    *f = from;
                }
                return (ph, false);
            }
        }
        (Phase::Chase { retry, from }, false)
    }
}

/// Where a lost chase is set up again: where it began, or, if he was in a motor, the kerb of the
/// nearest road to it, facing along the lane (where his fresh motor is put).
pub(super) fn chase_spot((x, z, h, car): (f32, f32, f32, Option<CarKind>)) -> (f32, f32, f32) {
    if car.is_none() {
        return (x, z, h);
    }
    let n = crate::roads::net();
    match n.spot_near([x, z], 120.0) {
        Some(sp) => {
            let p = n.kerb(sp);
            let d = n.lane_dir(sp);
            (p[0], p[1], d[0].atan2(d[1]))
        }
        None => (x, z, h),
    }
}
