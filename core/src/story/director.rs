//! The story director: runs the scenes of `story/` in the game. It keeps the story state (scenes
//! done, flags, words, standing, items), plays a scene's stages one after another on top of the
//! jobs machinery (a place to reach is a job target with its marker, panel and map ring), puts the
//! scene's people on their marks and moves them, plays dialogue (subtitles, choices, recorded
//! takes) and cut-scene timelines (camera shots, moves, poses, gestures, lines, sounds, fades,
//! titles), and tells the page what to show.
use super::data::*;
use super::places;
use crate::jobs::{JobKind, Mode};
use crate::sim::{gait_rate, CarKind, Driver, Fx, HKind, Input, Sim};
use crate::math::lerp_angle;
use crate::world::ground_y;
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::PI;
use std::fmt::Write as _;

/// How well a word is known: heard in someone's speech, met over the thing itself, known.
pub(crate) const HEARD: u8 = 1;
pub(crate) const MET: u8 = 2;
pub(crate) const KNOWN: u8 = 3;

/// What persists in a save.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub done: BTreeSet<String>,
    pub flags: BTreeSet<String>,
    pub words: BTreeMap<String, u8>,
    pub standing: BTreeMap<String, i32>,
    pub items: BTreeMap<String, i32>,
    /// The scene being played (it restarts from its beginning after a reload).
    pub scene: Option<String>,
}

impl State {
    pub fn known(&self, w: &str) -> bool {
        self.words.get(w).copied().unwrap_or(0) >= KNOWN
    }
    fn holds(&self, c: &Option<Cond>) -> bool {
        match c {
            None => true,
            Some(Cond::Flag(f)) => self.flags.contains(f),
            Some(Cond::Not(f)) => !self.flags.contains(f),
        }
    }
    /// `sd=..;sf=..;sw=..;ss=..;si=..;sc=..` (joined into the game's save string).
    pub fn save(&self) -> String {
        let j = |v: Vec<String>| v.join("|");
        format!(
            "sd={};sf={};sw={};ss={};si={};sc={}",
            j(self.done.iter().cloned().collect()),
            j(self.flags.iter().cloned().collect()),
            j(self.words.iter().map(|(k, v)| format!("{}:{}", k, v)).collect()),
            j(self.standing.iter().map(|(k, v)| format!("{}:{}", k, v)).collect()),
            j(self.items.iter().map(|(k, v)| format!("{}:{}", k, v)).collect()),
            self.scene.clone().unwrap_or_default()
        )
    }
    pub fn load(s: &str) -> State {
        let mut st = State::default();
        for kv in s.split(';') {
            let Some((k, v)) = kv.split_once('=') else { continue };
            let items = v.split('|').filter(|x| !x.is_empty());
            let pairs = |v: &str| v.split('|').filter_map(|x| x.split_once(':')).map(|(a, b)| (a.to_string(), b.parse().unwrap_or(0))).collect::<Vec<(String, i32)>>();
            match k {
                "sd" => st.done = items.map(String::from).collect(),
                "sf" => st.flags = items.map(String::from).collect(),
                "sw" => st.words = pairs(v).into_iter().map(|(a, b)| (a, b.clamp(0, 3) as u8)).collect(),
                "ss" => st.standing = pairs(v).into_iter().collect(),
                "si" => st.items = pairs(v).into_iter().collect(),
                "sc" if !v.is_empty() => st.scene = Some(v.to_string()),
                _ => {}
            }
        }
        st
    }
}

/// Things for the application to pass on to the page.
#[derive(Clone, Debug, PartialEq)]
pub enum Out {
    /// Play a recorded take if there is one (`voice/takes/<id>.*`).
    Voice(String),
    /// Start a music cue's file ("" stops the music).
    Music(String),
    Sound(&'static str),
    /// Set the hour of the day.
    Hour(f32),
    /// Move the clock on by hours.
    Clock(f32),
}

/// One of the scene's people in the world.
#[derive(Clone, Debug)]
struct Actor {
    cast: String,
    /// `Human::id` (0 for Ladjo, who is the player).
    id: u32,
    to: (f32, f32),
    speed: f32,
    face: Face,
    pose: Pose,
    gesture: u8,
    /// Seconds since the gesture was asked for (a nod plays once from then).
    gesture_t: f32,
    /// The gesture they go back to when a line's own gesture is done (`cast`, timeline).
    base: u8,
    /// The gesture is a line's, held while they say it.
    line_g: bool,
    /// Expression (`data::EXPRESSIONS`) and hand poses (`data::HANDS`, left and right).
    expr: u8,
    hands: [u8; 2],
    /// Whom or what they look at when the scene says (`look`); otherwise whoever is speaking.
    look: Option<String>,
}

impl Actor {
    fn new(cast: &str, id: u32, to: (f32, f32), face: Face) -> Actor {
        Actor { cast: cast.into(), id, to, speed: 1.45, face, pose: Pose::Stand, gesture: 0, gesture_t: 0.0, base: 0, line_g: false, expr: 0, hands: [0; 2], look: None }
    }
}

#[derive(Clone, Debug)]
struct Talk {
    dlg: usize,
    item: usize,
    t: f32,
    dur: f32,
    /// The line being shown: (speaker, key).
    line: Option<(String, String)>,
    choosing: Option<usize>,
    /// Takes the player's control and the camera (talk, say); narration does neither.
    control: bool,
}

#[derive(Clone, Debug)]
struct CutRun {
    cut: usize,
    t: f32,
    paused: bool,
    next: usize,
    shot: Option<(f32, Shot)>,
    /// Where everyone was when it began, to play it again from the start (`story seek`).
    start: Vec<(usize, f32, f32, f32)>,
    player0: (f32, f32, f32),
    line: Option<(String, String, f32)>,
    title: Option<(String, String, f32)>,
    fade: (f32, f32, f32, f32),
    /// Events whose effects have happened (they happen once, however often it is sought through).
    fx_done: usize,
}

#[derive(Clone, Debug)]
enum Phase {
    Enter,
    /// Waiting on a job of the jobs machinery: the story's own target, or one of the game's kinds.
    Job { kind: String, retry: f32 },
    /// Walking up to someone, then talking.
    Approach,
    Talk(Talk),
    Cut(Box<CutRun>),
    Wait(f32),
    Escape,
    /// BOXING HOOK: the scene's people who are fighting him (taken off their marks while it
    /// lasts), and how long since he was beaten (they come again).
    Fight { men: Vec<Actor>, lost: f32 },
    /// BOXING HOOK: a fair fight with one of them; a lost one is fought again.
    Bout { man: Actor, lost: f32 },
    /// GANG HOOK: Mallone's motors after him on the way to a mark.
    Chase { retry: f32 },
    /// DRIVEN HOOK: driven somewhere by one of them, with lines over the ride.
    Ride { talk: Option<Talk>, driver: Actor, look: u32 },
    Work(u32),
    Follow,
}

struct Run {
    sc: usize,
    stage: usize,
    /// Stages finished in this run of the scene.
    n: u32,
    phase: Phase,
    marks: BTreeMap<String, (f32, f32, f32)>,
    actors: Vec<Actor>,
    /// Ladjo's own performance (he is the player: only the acting fields are used).
    ladjo: Actor,
    /// Who spoke last, other than Ladjo: whom he answers.
    spoke: Option<String>,
    vehicles: Vec<(String, u32)>,
    props: Vec<u32>,
    goto: Option<usize>,
    /// BOXING HOOK: things set alight (`burn`): what, seconds left, until the next flame.
    fires: Vec<(String, f32, f32)>,
}

/// A word floated over something in the world.
struct Label {
    word: String,
    on: String,
    t: f32,
}

pub struct Director {
    pub st: State,
    run: Option<Run>,
    pub out: Vec<Out>,
    labels: Vec<Label>,
    /// The page's wordbook overlay (`story book on`).
    pub book: bool,
    /// The camera this frame: position, target, vertical field of view (radians).
    pub camera: Option<([f32; 3], [f32; 3], f32)>,
    /// Movement and weapons are taken away (a cut scene or a conversation).
    pub control: bool,
    /// Begin the first scene of a fresh game on its own.
    pub autostart: bool,
    ui_last: String,
    /// Durations the page reported for takes it is playing.
    takes: BTreeMap<String, f32>,
    /// Input this frame, read before the simulation steps.
    use_key: bool,
    skip_key: bool,
    pick: Option<usize>,
    /// `story choose <n>` and `story next` from the harness, taken on the next frame.
    pick_cmd: Option<usize>,
    next_req: bool,
    /// Problems running the story (a place that is not there ...): shown in the snapshot.
    pub errors: Vec<String>,
    time: f32,
    /// How loud the take that is playing is just now, 0..1 as the page measures it; below zero
    /// when none is playing (the mouth then follows the words of the line).
    pub voice_level: f32,
    /// A scene has set Ladjo's performance (it is cleared when the scene is over).
    acted: bool,
}

impl Default for Director {
    fn default() -> Self {
        Director { st: State::default(), run: None, out: vec![], labels: vec![], book: false, camera: None, control: false, autostart: false, ui_last: String::new(), takes: BTreeMap::new(), use_key: false, skip_key: false, pick: None, pick_cmd: None, next_req: false, errors: vec![], time: 0.0, voice_level: -1.0, acted: false }
    }
}

fn story() -> &'static Story {
    super::data::story()
}

fn wrap(a: f32) -> f32 {
    (a + PI).rem_euclid(2.0 * PI) - PI
}

fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Vertical field of view of a lens on a 35 mm frame (24 mm tall).
pub(crate) fn lens_fov(mm: f32) -> f32 {
    2.0 * (12.0 / mm.clamp(8.0, 400.0)).atan()
}

/// The game's own camera: 58 degrees.
pub const GAME_FOV: f32 = 58.0 * PI / 180.0;

fn gesture_code(g: &str) -> u8 {
    GESTURES.iter().position(|x| *x == g).unwrap_or(0) as u8
}
fn expr_code(e: &str) -> u8 {
    EXPRESSIONS.iter().position(|x| *x == e).unwrap_or(0) as u8
}
fn hand_code(h: &str) -> u8 {
    HANDS.iter().position(|x| *x == h).unwrap_or(0) as u8
}

/// How long a line stays up when there is no recording: reading speed with a floor and a ceiling.
pub fn line_secs(text: &str) -> f32 {
    (1.4 + 0.062 * text.chars().count() as f32).clamp(2.2, 9.0)
}

impl Director {
    pub fn new(save: &str) -> Director {
        let mut d = Director::default();
        d.st = State::load(save);
        d
    }

    pub fn active(&self) -> bool {
        self.run.is_some()
    }

    pub fn scene_id(&self) -> Option<&str> {
        self.run.as_ref().map(|r| story().scenes[r.sc].id.as_str())
    }

    // ------------------------------------------------------------------ input

    /// Takes what the story needs from this frame's input before the simulation sees it: in a
    /// cut scene or a conversation the player cannot walk, drive or shoot; F moves the talk on,
    /// Space skips a cut scene, 1-4 answer a choice.
    pub fn input(&mut self, inp: &mut Input, pressed: u32) {
        self.use_key = false;
        self.skip_key = false;
        self.pick = self.pick_cmd.take();
        if !self.control {
            return;
        }
        self.use_key = inp.use_pressed;
        self.skip_key = pressed & crate::js::K_SPACE != 0;
        self.pick = inp.weapon.or(self.pick);
        inp.fwd = 0.0;
        inp.strafe = 0.0;
        inp.sprint = false;
        inp.jump = false;
        inp.fire = false;
        inp.use_pressed = false;
        inp.cancel = false;
        inp.weapon = None;
        inp.wheel = 0;
        // (BOXING HOOK: and no fighting keys)
        inp.alt = false;
        inp.lock = false;
        inp.slip = false;
        inp.shove = false;
    }

    // ------------------------------------------------------------------ starting and ending

    /// Starts a scene from its beginning. `jump`: put the player on its start mark (the harness,
    /// a reload, the first scene); otherwise he is wherever the last scene left him.
    pub fn start(&mut self, sim: &mut Sim, id: &str, jump: bool) -> bool {
        let Some(si) = story().scene_index(id) else {
            self.errors.push(format!("no scene {}", id));
            return false;
        };
        self.stop(sim);
        let sc = &story().scenes[si];
        let mut marks = BTreeMap::new();
        for m in &sc.marks {
            let Some(p) = sc.place(&m.place) else { continue };
            let spot = places::find(&p.name).or_else(|| p.fallback.as_deref().and_then(places::find));
            let Some(spot) = spot else {
                self.errors.push(format!("{}: place \"{}\" not found", sc.id, p.name));
                continue;
            };
            let (x, z) = match m.frame {
                Frame::Front => spot.front(m.a, m.b),
                Frame::Centre => (spot.cx + m.a, spot.cz + m.b),
            };
            marks.insert(m.id.clone(), (x, z, spot.heading()));
        }
        if let Some(h) = sc.hour {
            self.out.push(Out::Hour(h));
        }
        let start = match &sc.start {
            Some(Start::Teleport(m)) => Some(m),
            Some(Start::At(m)) if jump => Some(m),
            _ => None,
        };
        if let Some(&(x, z, h)) = start.and_then(|m| marks.get(m)) {
            teleport(sim, x, z, h);
        }
        let mut run = Run { sc: si, stage: 0, n: 0, phase: Phase::Enter, marks, actors: vec![], ladjo: Actor::new("ladjo", 0, (0.0, 0.0), Face::Place), spoke: None, vehicles: vec![], props: vec![], goto: None, fires: vec![] };
        for v in &sc.vehicles {
            let Some(&(x, z, h)) = run.marks.get(&v.mark) else { continue };
            use CarKind::*;
            let kind = match v.kind.as_str() {
                "hatch" => Hatch,
                "mini" => Mini,
                "sedan" => Sedan,
                "sports" => Sports,
                "jeep" => Jeep,
                "van" => Van,
                "police" => Police,
                "swat" => Swat,
                _ => Trap,
            };
            sim.world.ensure(x, z, 10_000);
            sim.absorb_fresh_cells();
            // clear the kerb for it
            sim.cars.retain(|c| !(c.driver == Driver::None && c.own == 0 && !c.job && (c.x - x).abs() < 5.0 && (c.z - z).abs() < 5.0));
            let yaw = face_heading(&run, sim, &v.face, (x, z), h);
            let colour = if kind == Trap { v.colour } else { crate::sim::CAR_COLORS[(v.colour as usize) % 12] };
            let id = sim.spawn_car(kind, x, z, yaw, colour);
            if let Some(c) = sim.cars.iter_mut().find(|c| c.id == id) {
                c.pristine = false;
                c.job = true;
            }
            run.vehicles.push((v.id.clone(), id));
        }
        for pr in &sc.props {
            let Some(&(x, z, h)) = run.marks.get(&pr.mark) else { continue };
            use crate::world::PropKind as K;
            let kind = match pr.kind.as_str() {
                "bin" => K::Bin,
                "postbox" => K::Postbox,
                "cone" => K::Cone,
                "bench" => K::Bench,
                "trolley" => K::Trolley,
                "fridge" => K::Fridge,
                "washer" => K::Washer,
                "cooker" => K::Cooker,
                "stall" => K::Stall,
                _ => K::Bale,
            };
            let yaw = face_heading(&run, sim, &pr.face, (x, z), h);
            let id = sim.id();
            sim.props.push(crate::sim::Prop { id, kind, color: 0, x, y: ground_y(x, z), z, yaw, ..Default::default() });
            run.props.push(id);
        }
        for p in &sc.cast {
            let Some(&(x, z, h)) = run.marks.get(&p.mark) else { continue };
            if p.cast == "ladjo" {
                run.ladjo.pose = p.pose;
                run.ladjo.gesture = gesture_code(&p.gesture);
                run.ladjo.base = run.ladjo.gesture;
                run.ladjo.expr = expr_code(&p.expr);
                run.ladjo.hands = [hand_code(&p.hand); 2];
                if let Some(vid) = p.on.as_ref().and_then(|v| run.vehicles.iter().find(|q| &q.0 == v)).map(|q| q.1) {
                    if let Some(c) = sim.cars.iter().find(|c| c.id == vid) {
                        let (cx, cz, ph) = (c.x, c.z, sim.player.heading);
                        teleport(sim, cx + 1.0, cz, ph);
                        sim.mount_nearest();
                    }
                } else if jump {
                    let hd = face_heading(&run, sim, &p.face, (x, z), h);
                    teleport(sim, x, z, hd);
                }
                continue;
            }
            let Some(k) = story().cast(&p.cast) else { continue };
            let (kind, look) = match k.look {
                Look::Cop(l) => (HKind::Cop, l),
                Look::Ped(l) => (HKind::Ped, l),
                _ => (HKind::Ped, 0),
            };
            let i = sim.spawn_human(kind, x, z);
            let hd = face_heading(&run, sim, &p.face, (x, z), h);
            let hm = &mut sim.humans[i];
            hm.look = look;
            hm.actor = true;
            hm.heading = hd;
            hm.y = ground_y(x, z);
            hm.pose = p.pose.code();
            hm.gesture = gesture_code(&p.gesture);
            // (a held gesture is already taken up when the scene opens)
            run.actors.push(Actor { pose: p.pose, gesture: gesture_code(&p.gesture), base: gesture_code(&p.gesture), gesture_t: 10.0, expr: expr_code(&p.expr), hands: [hand_code(&p.hand); 2], ..Actor::new(&p.cast, hm.id, (x, z), p.face.clone()) });
        }
        // townspeople who happen to be stood on the scene's own marks step off them (a camera
        // close on a cast member should not find a stranger's back in front of it)
        let spots: Vec<(f32, f32)> = sc.cast.iter().filter_map(|p| run.marks.get(&p.mark).map(|m| (m.0, m.1))).collect();
        sim.humans.retain(|h| h.actor || h.kind != HKind::Ped || h.fight.is_some() || !spots.iter().any(|q| (h.x - q.0).hypot(h.z - q.1) < 5.0));
        if let Some(m) = &sc.music {
            self.music(m);
        }
        self.st.scene = Some(sc.id.clone());
        sim.jobs.dirty = true;
        self.run = Some(run);
        true
    }

    /// Ends whatever scene is running without finishing it: its people and vehicles go, its
    /// job is dropped, the camera comes back.
    pub fn stop(&mut self, sim: &mut Sim) {
        if let Some(run) = self.run.as_mut() {
            let ph = std::mem::replace(&mut run.phase, Phase::Enter);
            self.leave_phase(sim, ph);
        }
        if let Some(run) = self.run.take() {
            let ids: Vec<u32> = run.actors.iter().map(|a| a.id).filter(|i| *i != 0).collect();
            sim.humans.retain(|h| !ids.contains(&h.id));
            sim.props.retain(|p| !run.props.contains(&p.id));
            let pc = sim.player.car;
            for (_, id) in &run.vehicles {
                if Some(*id) == pc {
                    if let Some(c) = sim.cars.iter_mut().find(|c| c.id == *id) {
                        c.job = false;
                    }
                } else {
                    sim.cars.retain(|c| c.id != *id || c.driver != Driver::None);
                }
            }
            if sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story) {
                sim.job_cancel();
            }
        }
        self.camera = None;
        self.control = false;
        self.labels.clear();
        self.st.scene = None;
    }

    /// Forgets the whole story (harness `story reset`).
    pub fn reset(&mut self, sim: &mut Sim) {
        self.stop(sim);
        self.st = State::default();
        self.out.push(Out::Music(String::new()));
        sim.jobs.dirty = true;
    }

    fn finish_scene(&mut self, sim: &mut Sim) {
        let Some(run) = self.run.as_ref() else { return };
        let sc = &story().scenes[run.sc];
        let fx = sc.done.clone();
        for e in &fx {
            self.apply(sim, e);
        }
        self.st.done.insert(sc.id.clone());
        sim.fx.push(Fx::Toast(format!("{} \u{b7} DONE", sc.title.to_uppercase())));
        self.stop(sim);
        sim.jobs.dirty = true;
    }

    /// The next scene whose needs are met and that is not done yet.
    pub(crate) fn next_scene(&self) -> Option<&'static Scene> {
        story().scenes.iter().find(|s| {
            !self.st.done.contains(&s.id)
                && s.needs.iter().all(|(n, _)| match n {
                    Need::Scene(id) => self.st.done.contains(id),
                    Need::Flag(f) => self.st.flags.contains(f),
                })
        })
    }

    // ------------------------------------------------------------------ effects

    fn music(&mut self, cue: &str) {
        if cue == "stop" {
            self.out.push(Out::Music(String::new()));
        } else if let Some(c) = story().cue(cue) {
            self.out.push(Out::Music(c.file.clone()));
        }
    }

    fn learn(&mut self, sim: &mut Sim, w: &str, level: u8) {
        let had = self.st.words.get(w).copied().unwrap_or(0);
        if level > had {
            self.st.words.insert(w.to_string(), level);
            sim.jobs.dirty = true;
            if level == KNOWN {
                if let Some(word) = story().word(w) {
                    sim.fx.push(Fx::Toast(format!("A NEW WORD: {}, {}", word.spelling.to_uppercase(), word.meaning.to_uppercase())));
                    sim.fx.push(Fx::Sound { name: "discover", vol: 0.8 });
                }
            }
        }
    }

    pub fn apply(&mut self, sim: &mut Sim, e: &Effect) {
        match e {
            Effect::Flag(f) => {
                self.st.flags.insert(f.clone());
            }
            Effect::Unflag(f) => {
                self.st.flags.remove(f);
            }
            Effect::Learn(w) => self.learn(sim, w, KNOWN),
            Effect::Hear(w) => self.learn(sim, w, HEARD),
            Effect::Standing(who, n) => *self.st.standing.entry(who.clone()).or_insert(0) += n,
            Effect::Item(it, n) => *self.st.items.entry(it.clone()).or_insert(0) += n,
            Effect::Unlock(u) => {
                self.st.flags.insert(format!("unlock:{}", u));
            }
            Effect::Cash(n) => sim.player.cash += n,
            Effect::Rep(n) => sim.jobs.rep = (sim.jobs.rep + n).max(0),
            Effect::Music(c) => self.music(c),
            Effect::Goto(s) => {
                if let Some(run) = self.run.as_mut() {
                    run.goto = story().scenes[run.sc].stage_index(s);
                }
            }
            Effect::Toast(t) => {
                let t = self.render_hud(t);
                sim.fx.push(Fx::Toast(t.to_uppercase()));
            }
            Effect::Clock(h) => self.out.push(Out::Clock(*h)),
            Effect::Teleport(m) => {
                if let Some(&(x, z, h)) = self.run.as_ref().and_then(|r| r.marks.get(m)) {
                    teleport(sim, x, z, h);
                }
            }
            Effect::Put(c, m) => {
                if let Some(run) = self.run.as_mut() {
                    if let Some(&(x, z, _)) = run.marks.get(m) {
                        if let Some(a) = run.actors.iter_mut().find(|a| &a.cast == c) {
                            a.to = (x, z);
                            if let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) {
                                h.x = x;
                                h.z = z;
                            }
                        }
                    }
                }
            }
            Effect::Park(v, m, bearing) => {
                if let (Some(vid), Some((x, z, _))) = (self.vehicle(v), self.mark(m)) {
                    if let Some(c) = sim.cars.iter_mut().find(|c| c.id == vid) {
                        c.x = x;
                        c.z = z;
                        c.h = wrap(PI - bearing.to_radians());
                        c.vx = 0.0;
                        c.vz = 0.0;
                        c.hb = true;
                    }
                    if sim.player.car == Some(vid) {
                        sim.player.x = x;
                        sim.player.z = z;
                    }
                }
            }
            Effect::Label(w, on, secs) => {
                self.labels.push(Label { word: w.clone(), on: on.clone(), t: *secs });
                self.learn(sim, w, MET);
            }
            Effect::Burn(on, secs) => {
                // BOXING HOOK: a trap burnt is a trap with a wheel off; a car is a wreck
                if let Some(vid) = self.vehicle(on) {
                    if let Some(c) = sim.cars.iter_mut().find(|c| c.id == vid) {
                        if c.kind == CarKind::Trap {
                            // (charred when the fire is out: `burn`)
                            c.hp = 0.0;
                            c.pristine = false;
                        } else {
                            c.wreck = true;
                            c.hp = 0.0;
                        }
                    }
                }
                if let Some(run) = self.run.as_mut() {
                    run.fires.retain(|f| &f.0 != on);
                    run.fires.push((on.clone(), *secs, 0.0));
                }
            }
        }
        sim.jobs.dirty = true;
    }

    /// BOXING HOOK: the flames and smoke of whatever is burning.
    fn burn(&mut self, sim: &mut Sim, dt: f32) {
        let Some(run) = self.run.as_mut() else { return };
        let mut fires = std::mem::take(&mut run.fires);
        for f in fires.iter_mut() {
            f.1 -= dt;
            f.2 -= dt;
            // a trap is charred once the flames have had it a while
            if f.1 < 140.0 {
                if let Some(c) = self.vehicle(&f.0).and_then(|v| sim.cars.iter_mut().find(|c| c.id == v && c.kind == CarKind::Trap)) {
                    c.wreck = true;
                }
            }
            if f.2 > 0.0 {
                continue;
            }
            f.2 = 0.09;
            // the cart burns, not the horse: the flames are behind the shafts
            let at = self.vehicle(&f.0).and_then(|v| sim.cars.iter().find(|c| c.id == v && c.kind == CarKind::Trap)).map(|c| {
                let (x, z) = c.local(0.0, -crate::sim::TRAP_AXLE_BACK);
                (x, z, c.h, 0.0)
            });
            if let Some((x, z, _, _)) = at.or_else(|| self.subject(sim, &f.0)) {
                // tongues of flame over the body (fx.rs makes them flames, and lights them), and
                // black smoke off the top, thinning as it burns down
                let y = ground_y(x, z);
                let left = (f.1 / 60.0).clamp(0.25, 1.0);
                for n in 0..3 {
                    let a = self.time * 7.3 + n as f32 * 2.1;
                    sim.fx.push(Fx::Fire { p: crate::math::v3(x + a.sin() * 0.7, y + 0.55 + (a * 0.43).cos().abs() * 0.5 * left, z + a.cos() * 0.6) });
                }
                if (self.time * 3.0).fract() < 0.5 {
                    sim.fx.push(Fx::Smoke { p: crate::math::v3(x, y + 1.4, z), dark: true });
                }
            }
        }
        fires.retain(|f| f.1 > 0.0);
        if let Some(run) = self.run.as_mut() {
            run.fires = fires;
        }
    }

    /// Takes one of the scene's people off their mark (the director stops moving them) for the
    /// simulation to run: a fight, a ride.
    fn take_actor(&mut self, cast: &str) -> Option<Actor> {
        let run = self.run.as_mut()?;
        let k = run.actors.iter().position(|a| a.cast == cast)?;
        Some(run.actors.remove(k))
    }

    /// Gives one back: stood where they are now, the director's again.
    fn give_actor(&mut self, sim: &mut Sim, mut a: Actor) {
        if let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) {
            h.fight = None;
            h.actor = true;
            h.panic = 0.0;
            h.signal = 0;
            a.to = (h.x, h.z);
            a.speed = 0.0;
            a.face = Face::To("ladjo".into());
            if let Some(run) = self.run.as_mut() {
                run.actors.push(a);
            }
        }
    }

    /// What a stage leaves behind when it is over (done, skipped or the scene stopped).
    fn leave_phase(&mut self, sim: &mut Sim, ph: Phase) {
        match ph {
            Phase::Fight { men, .. } => {
                for a in men {
                    self.give_actor(sim, a);
                }
            }
            Phase::Bout { man, .. } => {
                sim.end_bout();
                self.give_actor(sim, man);
            }
            Phase::Chase { .. } => {
                sim.gang_call_off();
                if sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story) {
                    sim.job_cancel();
                }
            }
            Phase::Ride { mut driver, look, .. } => {
                // the driver gets down at her own door
                let car = sim.driven_car().map(|d| d.0);
                sim.driven_end();
                if let Some(c) = car.and_then(|id| sim.cars.iter().find(|c| c.id == id)) {
                    let d = crate::sim::door_local(c.kind, 1.0);
                    let (x, z) = c.local(d.0, d.1);
                    let hd = c.h;
                    let i = sim.spawn_human(HKind::Ped, x, z);
                    let h = &mut sim.humans[i];
                    h.look = look;
                    h.actor = true;
                    h.heading = hd;
                    h.y = ground_y(x, z);
                    driver.id = h.id;
                    driver.to = (x, z);
                    driver.speed = 0.0;
                    if let Some(run) = self.run.as_mut() {
                        run.actors.push(driver);
                    }
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------ text

    /// HUD text: a Romanes word in braces shows as itself once it is known, in English before.
    pub(crate) fn render_hud(&self, text: &str) -> String {
        let mut o = String::new();
        for seg in segments(text) {
            match seg {
                Seg::Text(t) => o.push_str(&t),
                Seg::Word { id, english } => match story().word(&id) {
                    Some(w) if self.st.known(&id) || english.is_none() => o.push_str(&w.spelling),
                    Some(w) => o.push_str(english.as_deref().unwrap_or(&w.meaning)),
                    None => o.push_str(&id),
                },
            }
        }
        o
    }

    /// Subtitle text for the page: Romanes words as `[[spelling|gloss]]`, the gloss empty once
    /// the word is known.
    fn render_sub(&self, text: &str) -> String {
        let mut o = String::new();
        for seg in segments(text) {
            match seg {
                Seg::Text(t) => o.push_str(&t),
                Seg::Word { id, english } => match story().word(&id) {
                    Some(w) => {
                        let gloss = if self.st.known(&id) { String::new() } else { english.unwrap_or_else(|| w.meaning.clone()) };
                        let _ = write!(o, "[[{}|{}]]", w.spelling, gloss);
                    }
                    None => o.push_str(&id),
                },
            }
        }
        o
    }

    /// The HUD's own words swapped for the Romanes ones the player knows ("Horse" becomes "Gry").
    pub fn swap_hud(&self, text: &str) -> String {
        let mut pairs: Vec<(&str, &str)> = vec![];
        for w in &story().words {
            if self.st.known(&w.id) {
                for h in &w.hud {
                    if !h.contains(' ') {
                        pairs.push((h.as_str(), w.spelling.as_str()));
                    }
                }
            }
        }
        if pairs.is_empty() {
            return text.to_string();
        }
        let mut o = String::with_capacity(text.len());
        let mut word = String::new();
        let flush = |word: &mut String, o: &mut String| {
            if word.is_empty() {
                return;
            }
            let low = word.to_lowercase();
            match pairs.iter().find(|p| p.0 == low) {
                Some((_, sp)) => {
                    let all_caps = word.chars().all(|c| !c.is_lowercase()) && word.chars().count() > 1;
                    let cap = word.chars().next().is_some_and(|c| c.is_uppercase());
                    if all_caps {
                        o.push_str(&sp.to_uppercase());
                    } else if cap {
                        let mut ch = sp.chars();
                        if let Some(f) = ch.next() {
                            o.extend(f.to_uppercase());
                            o.push_str(ch.as_str());
                        }
                    } else {
                        o.push_str(sp);
                    }
                }
                None => o.push_str(word),
            }
            word.clear();
        };
        for c in text.chars() {
            if c.is_alphabetic() {
                word.push(c);
            } else {
                flush(&mut word, &mut o);
                o.push(c);
            }
        }
        flush(&mut word, &mut o);
        o
    }

    // ------------------------------------------------------------------ the frame

    /// One frame of the story, after the simulation has stepped.
    pub fn update(&mut self, sim: &mut Sim, dt: f32) {
        self.time += dt;
        // the flag `cob.gone` keeps the cob off his tether on The Green (as the gry job does)
        sim.jobs.cob_away = self.st.flags.contains("cob.gone");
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
            self.camera = None;
            self.control = false;
            self.labels.retain_mut(|l| {
                l.t -= dt;
                l.t > 0.0
            });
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
                // the scene finished: the next one begins where the player is
                if let Some(s) = self.next_scene() {
                    let id = s.id.clone();
                    self.start(sim, &id, false);
                }
                break;
            }
        }
        self.move_actors(sim, dt);
        self.burn(sim, dt);
        // (a cut scene held at a time by the harness holds its gestures there too)
        if !matches!(self.run.as_ref().map(|r| &r.phase), Some(Phase::Cut(c)) if c.paused) {
            self.gesture_clock(dt);
        }
        self.perform(sim);
        self.labels.retain_mut(|l| {
            l.t -= dt;
            l.t > 0.0
        });
        self.next_req = false;
        self.pick = None;
    }

    /// Runs the current stage. Returns true when it ended (so the next can begin at once).
    fn step(&mut self, sim: &mut Sim, dt: f32) -> bool {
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
                for e in st.start.clone() {
                    self.apply(sim, &e);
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

    fn mark(&self, m: &str) -> Option<(f32, f32, f32)> {
        self.run.as_ref()?.marks.get(m).copied()
    }

    fn actor_pos(&self, sim: &Sim, cast: &str) -> Option<(f32, f32, f32)> {
        if cast == "ladjo" {
            return Some((sim.player.x, sim.player.z, sim.player.heading));
        }
        let a = self.run.as_ref()?.actors.iter().find(|a| a.cast == cast)?;
        sim.humans.iter().find(|h| h.id == a.id).map(|h| (h.x, h.z, h.heading))
    }

    fn vehicle(&self, id: &str) -> Option<u32> {
        self.run.as_ref()?.vehicles.iter().find(|v| v.0 == id).map(|v| v.1)
    }

    /// The scene's vehicle, fit to be ridden: one that has gone (cleared away, taken) or is a
    /// write-off is put back on its mark, so the stage that needs it is set up again once
    /// rather than failing "the motor is gone" every time it is retried.
    fn ready_vehicle(&mut self, sim: &mut Sim, id: &str) -> Option<u32> {
        let old = self.vehicle(id)?;
        if sim.cars.iter().any(|c| c.id == old && !c.wreck && c.burn < 0.0 && !c.broken()) {
            return Some(old);
        }
        let run = self.run.as_ref()?;
        let v = story().scenes[run.sc].vehicles.iter().find(|v| v.id == id)?;
        let &(x, z, h) = run.marks.get(&v.mark)?;
        use CarKind::*;
        let kind = [("hatch", Hatch), ("mini", Mini), ("sedan", Sedan), ("sports", Sports), ("jeep", Jeep), ("van", Van), ("police", Police), ("swat", Swat)].into_iter().find(|k| k.0 == v.kind).map_or(Trap, |k| k.1);
        let yaw = face_heading(run, sim, &v.face, (x, z), h);
        sim.world.ensure(x, z, 10_000);
        sim.absorb_fresh_cells();
        // (what is left of the old one is the town's to clear away; the kerb is cleared for it)
        if let Some(c) = sim.cars.iter_mut().find(|c| c.id == old) {
            c.job = false;
        }
        sim.cars.retain(|c| !(c.driver == Driver::None && c.own == 0 && !c.job && (c.x - x).abs() < 5.0 && (c.z - z).abs() < 5.0));
        let colour = if kind == Trap { v.colour } else { crate::sim::CAR_COLORS[(v.colour as usize) % 12] };
        let new = sim.spawn_car(kind, x, z, yaw, colour);
        if let Some(c) = sim.cars.iter_mut().find(|c| c.id == new) {
            c.pristine = false;
            c.job = true;
        }
        self.run.as_mut()?.vehicles.iter_mut().find(|v| v.0 == id)?.1 = new;
        Some(new)
    }

    fn story_job(&self, sim: &mut Sim, st: &StageDef, (x, z): (f32, f32), r: f32, mode: Mode, car: Option<u32>, dwell: f32) {
        let sc = &story().scenes[self.run.as_ref().unwrap().sc];
        let text = match (&st.verb, st.text.is_empty()) {
            (Verb::Talk { cast, .. }, true) => format!("Talk to {}", story().cast(cast).map_or(cast.as_str(), |k| k.name.as_str())),
            _ => self.render_hud(&st.text),
        };
        sim.job_story(&sc.title, &text, x, z, r, mode, car, dwell);
    }

    /// Sets a stage going; returns its phase.
    fn enter(&mut self, sim: &mut Sim, st: &StageDef) -> Phase {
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
                (Some((x, z, _)), car) => {
                    self.story_job(sim, st, (x, z), *r, Mode::Drive, car, 0.6);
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
                    Phase::Approach
                }
                _ => self.talk(sim, st, true),
            },
            Verb::Say { .. } => self.talk(sim, st, true),
            Verb::Narrate { .. } => self.talk(sim, st, false),
            Verb::Cut { cut } => {
                let sc = &story().scenes[self.run.as_ref().unwrap().sc];
                match sc.cuts.iter().position(|c| &c.id == cut) {
                    Some(ci) => {
                        let run = self.run.as_ref().unwrap();
                        let start = run.actors.iter().enumerate().filter_map(|(i, a)| sim.humans.iter().find(|h| h.id == a.id).map(|h| (i, h.x, h.z, h.heading))).collect();
                        Phase::Cut(Box::new(CutRun { cut: ci, t: 0.0, paused: false, next: 0, shot: None, start, player0: (sim.player.x, sim.player.z, sim.player.heading), line: None, title: None, fade: (0.0, 0.0, 0.0, 0.0), fx_done: 0 }))
                    }
                    None => Phase::Wait(0.0),
                }
            }
            Verb::Wait { secs } => Phase::Wait(*secs),
            Verb::Escape => Phase::Escape,
            Verb::Fight { who } => {
                // BOXING HOOK: the scene's men are Mallone's and come at him (fight.rs runs them)
                let mut men = vec![];
                for (cast, style) in who {
                    let Some(a) = self.take_actor(cast) else { continue };
                    let name = story().cast(cast).map_or("", |k| k.name.as_str());
                    sim.make_hostile(a.id, crate::boxing::Style::from_key(style).unwrap_or(crate::boxing::Style::Brawler), name);
                    // (a story's men are not the gang's own lot: off his ground they do not walk away)
                    if let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) {
                        h.actor = false;
                        h.perf = Default::default();
                        h.perf.face = crate::face::EXPRESSIONS.iter().position(|e| *e == "angry").unwrap_or(0) as u8;
                    }
                    men.push(a);
                }
                sim.boxing.me.downs = 0;
                sim.boxing.fists = true;
                Phase::Fight { men, lost: 0.0 }
            }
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
                    Phase::Chase { retry: 0.0 }
                }
                None => Phase::Wait(0.0),
            },
            Verb::Passenger { vehicle, driver, mark, dialogue } => {
                let look = story().cast(driver).map_or(5, |k| match k.look {
                    Look::Ped(l) => l,
                    _ => 5,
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
                                let mut t = Talk { dlg, item: 0, t: 0.0, dur: 0.0, line: None, choosing: None, control: false };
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
            Verb::Job { kind, seed } => {
                sim.jobs.last.clear();
                if let Some(k) = JobKind::from_key(kind) {
                    sim.job_start(k, *seed, None);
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

    fn talk(&mut self, sim: &mut Sim, st: &StageDef, control: bool) -> Phase {
        let sc = &story().scenes[self.run.as_ref().unwrap().sc];
        let id = match &st.verb {
            Verb::Talk { dialogue, .. } | Verb::Say { dialogue } | Verb::Narrate { dialogue } => dialogue,
            _ => return Phase::Wait(0.0),
        };
        let Some(dlg) = sc.dialogues.iter().position(|d| &d.id == id) else { return Phase::Wait(0.0) };
        if control && sim.player.car.is_none() {
            sim.player.speed = 0.0;
        }
        let mut t = Talk { dlg, item: 0, t: 0.0, dur: 0.0, line: None, choosing: None, control };
        self.talk_next(sim, sc, &mut t, false);
        Phase::Talk(t)
    }

    /// Moves a conversation on to its next line or choice that applies. Returns false at the end.
    fn talk_next(&mut self, sim: &mut Sim, sc: &Scene, t: &mut Talk, advance: bool) -> bool {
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
    fn tick(&mut self, sim: &mut Sim, st: &StageDef, phase: Phase, dt: f32) -> (Phase, bool) {
        let sc = &story().scenes[self.run.as_ref().unwrap().sc];
        match phase {
            Phase::Job { kind, mut retry } => {
                let key = if kind == "story" { "story" } else { kind.as_str() };
                let running = sim.jobs.active.as_ref().is_some_and(|j| j.kind.key() == key);
                if !running {
                    let last = sim.jobs.last.clone();
                    if last == format!("done:{}", key) {
                        return (Phase::Job { kind, retry }, true);
                    }
                    // failed or dropped: set it up again after a moment
                    retry += dt;
                    if retry > 2.0 {
                        sim.jobs.last.clear();
                        return (self.enter(sim, st), false);
                    }
                }
                (Phase::Job { kind, retry }, false)
            }
            Phase::Approach => {
                let Verb::Talk { cast, .. } = &st.verb else { return (Phase::Approach, true) };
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
                let close = pos.is_some_and(|(x, z, _)| (x - sim.player.x).hypot(z - sim.player.z) < 3.3);
                let job_done = sim.jobs.active.as_ref().map_or(true, |j| j.kind != JobKind::Story);
                if close || job_done {
                    if sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story) {
                        sim.job_cancel();
                    }
                    sim.jobs.last.clear();
                    return (self.talk(sim, st, true), false);
                }
                (Phase::Approach, false)
            }
            Phase::Talk(mut t) => {
                self.control = t.control;
                if let Some(ci) = t.choosing {
                    let DItem::Choose { options, .. } = &sc.dialogues[t.dlg].items[ci] else { return (Phase::Talk(t), true) };
                    if let Some(n) = self.pick.filter(|n| *n < options.len()) {
                        let o = &options[n];
                        self.st.flags.insert(format!("{}.{}", sc.dialogues[t.dlg].id, o.key));
                        for e in o.then.clone() {
                            self.apply(sim, &e);
                        }
                        sim.fx.push(Fx::Sound { name: "click", vol: 1.0 });
                        if !self.talk_next(sim, sc, &mut t, true) {
                            return (Phase::Talk(t), true);
                        }
                    }
                    self.talk_camera(sim, &t);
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
                self.talk_camera(sim, &t);
                (Phase::Talk(t), false)
            }
            Phase::Cut(mut c) => {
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
                self.cut_camera(sim, &c);
                let done = c.t >= cut.end && !c.paused;
                (Phase::Cut(c), done)
            }
            Phase::Wait(mut s) => {
                s -= dt;
                (Phase::Wait(s), s <= 0.0)
            }
            Phase::Escape => (Phase::Escape, sim.heat.level == 0),
            Phase::Fight { men, mut lost } => {
                // done when every one of them has had enough (on the floor for good, or run)
                let (px, pz) = (sim.player.x, sim.player.z);
                let state = |id: u32| sim.humans.iter().find(|h| h.id == id).map(|h| (h.fight.as_ref().map_or((true, false), |f| (f.out, f.leave)), (h.x - px).hypot(h.z - pz)));
                let done = men.iter().all(|a| state(a.id).map_or(true, |((out, _), d)| out || d > 45.0));
                // they left him on the floor: a little later they come again
                let beaten = !done && men.iter().all(|a| state(a.id).map_or(true, |((out, leave), _)| out || leave));
                if beaten {
                    lost += dt;
                    if lost > 5.0 && sim.player.rag.is_none() {
                        lost = 0.0;
                        for a in &men {
                            if let Some(f) = sim.humans.iter_mut().find(|h| h.id == a.id).and_then(|h| h.fight.as_mut()) {
                                if !f.out {
                                    f.leave = false;
                                    f.hostile = true;
                                    f.calm = 0.0;
                                }
                            }
                        }
                        sim.boxing.me.downs = 0;
                        sim.fx.push(Fx::Toast("THEY'RE NOT DONE WITH YOU".into()));
                    }
                }
                (Phase::Fight { men, lost }, done)
            }
            Phase::Bout { man, mut lost } => {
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
            Phase::Chase { mut retry } => {
                let running = sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story);
                if !running {
                    if sim.jobs.last == "done:story" {
                        return (Phase::Chase { retry }, true);
                    }
                    retry += dt;
                    if retry > 2.0 {
                        sim.jobs.last.clear();
                        sim.gang_call_off();
                        return (self.enter(sim, st), false);
                    }
                }
                (Phase::Chase { retry }, false)
            }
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

    // ------------------------------------------------------------------ cut scenes

    /// Plays a timeline on to time `to`: every event up to then happens (with its sound when
    /// `live`), and the people move.
    fn cut_advance(&mut self, sim: &mut Sim, sc: &Scene, c: &mut CutRun, to: f32, live: bool) {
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
                Ev::Move { cast, mark, speed } => {
                    if let (Some((x, z, _)), Some(run)) = (self.mark(mark), self.run.as_mut()) {
                        if cast == "ladjo" {
                            run.actors.retain(|a| a.cast != "ladjo");
                            run.actors.push(Actor { speed: *speed, ..Actor::new("ladjo", 0, (x, z), Face::Place) });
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
                        } else if cast == "ladjo" {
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
                Ev::Line { key } => {
                    if let Some(l) = sc.line_by_key(key) {
                        for w in words_in(&l.text) {
                            self.learn(sim, &w, HEARD);
                        }
                        if first {
                            for fx in l.then.clone() {
                                self.apply(sim, &fx);
                            }
                        }
                        c.line = Some((l.speaker.clone(), key.clone(), e.t + line_secs(&l.text)));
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
                Ev::Title { a, b, secs } => c.title = Some((a.clone(), b.clone(), e.t + secs)),
                Ev::Do(fx) => {
                    // a teleport is where people stand, so it happens again when sought through
                    for f in fx.clone() {
                        if first || matches!(f, Effect::Teleport(_) | Effect::Put(..)) {
                            self.apply(sim, &f);
                        }
                    }
                }
                Ev::End => {}
            }
        }
        if !live && to > c.t {
            self.sim_actors(sim, to - c.t);
        }
        c.t = c.t.max(to);
        // a recorded take holds the line up as long as it lasts
        if let Some((_, key, until)) = c.line.as_mut() {
            if let Some(d) = self.takes.get(&sc.take_id(key)) {
                let from = cut.events.iter().find(|e| matches!(&e.ev, Ev::Line { key: k } if k == key)).map_or(0.0, |e| e.t);
                *until = until.max(from + d);
            }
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
        run.actors.retain(|a| a.cast != "ladjo");
        if sim.player.car.is_none() {
            sim.player.x = c.player0.0;
            sim.player.z = c.player0.1;
            sim.player.heading = c.player0.2;
        }
        let keep = (c.cut, c.start.clone(), c.player0, c.fx_done);
        *c = CutRun { cut: keep.0, t: 0.0, paused: true, next: 0, shot: None, start: keep.1, player0: keep.2, line: None, title: None, fade: (0.0, 0.0, 0.0, 0.0), fx_done: keep.3 };
        self.cut_advance(sim, sc, &mut c, t.max(0.0), false);
        self.cut_camera(sim, &c);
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
    fn sim_actors(&mut self, sim: &mut Sim, secs: f32) {
        let mut left = secs;
        while left > 1e-4 {
            let d = left.min(1.0 / 30.0);
            self.move_actors(sim, d);
            left -= d;
        }
        self.gesture_clock(secs);
    }

    // ------------------------------------------------------------------ performance

    /// One of the scene's people by name, Ladjo among them, to change how they act.
    fn act_mut(&mut self, cast: &str) -> Option<&mut Actor> {
        let run = self.run.as_mut()?;
        if cast == "ladjo" {
            return Some(&mut run.ladjo);
        }
        run.actors.iter_mut().find(|a| a.cast == cast)
    }

    /// What a line of dialogue asks of its speaker (`say ... face <expression> gesture <g>`),
    /// and who it is that the others now answer.
    fn line_acts(&mut self, l: &Line) {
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
        if l.speaker != "ladjo" && l.speaker != "narrator" {
            if let Some(run) = self.run.as_mut() {
                run.spoke = Some(l.speaker.clone());
            }
        }
    }

    /// The gestures' clocks; a line's gesture lets go once the line is said (and a nod or a
    /// shrug has played out), back to the gesture the scene gave them.
    fn gesture_clock(&mut self, dt: f32) {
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
    fn speaking(&self) -> Option<(&'static Line, f32)> {
        let run = self.run.as_ref()?;
        let sc = &story().scenes[run.sc];
        match &run.phase {
            Phase::Talk(t) => {
                let (_, key) = t.line.as_ref()?;
                Some((sc.line_by_key(key)?, t.t))
            }
            Phase::Cut(c) => {
                let (_, key, until) = c.line.as_ref()?;
                if c.t >= *until {
                    return None;
                }
                let from = sc.cuts[c.cut].events.iter().find(|e| matches!(&e.ev, Ev::Line { key: k } if k == key)).map_or(0.0, |e| e.t);
                Some((sc.line_by_key(key)?, c.t - from))
            }
            _ => None,
        }
    }

    /// Where somebody's eyes are, for the others to look at.
    fn eyes(&self, sim: &Sim, cast: &str) -> Option<[f32; 3]> {
        if cast == "ladjo" {
            if let Some(i) = sim.player_car() {
                let c = &sim.cars[i];
                let s = crate::sim::seat_local(c.kind);
                let (x, z) = c.local(s.0, s.1);
                return Some([x, crate::world::road_y(c.x, c.z, c.upper) + s.2 + 0.74, z]);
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
    fn perform(&mut self, sim: &mut Sim) {
        let Some(run) = self.run.as_ref() else { return };
        let speak = self.speaking().filter(|(l, _)| l.speaker != "narrator");
        let speaker = speak.map(|(l, _)| l.speaker.as_str());
        let directed = self.control;
        let (px, pz) = (sim.player.x, sim.player.z);
        let mouth = |cast: &str| match speak {
            Some((l, t)) if l.speaker == cast => {
                if self.voice_level >= 0.0 {
                    crate::face::loudness(self.voice_level, self.time)
                } else {
                    crate::face::rhythm(&l.text, t, line_secs(&l.text))
                }
            }
            _ => (0.0, 0.0),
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
                (None, _) if a.cast != "ladjo" => "ladjo",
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
            let (talk, wide) = mouth(&a.cast);
            out.push((a.id, crate::gesture::Perform { look: look(a), face: a.expr, talk, wide, hands: a.hands, gesture: a.gesture, gesture_t: a.gesture_t, pose: a.pose.code(), shut: false }));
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
                h.perf = p;
            }
        }
    }

    fn fast_forward_actors(&mut self, sim: &mut Sim) {
        self.sim_actors(sim, 30.0);
    }

    /// Walks each of the scene's people towards where they are wanted, and stands them as they
    /// should be once they are there.
    fn move_actors(&mut self, sim: &mut Sim, dt: f32) {
        let Some(run) = self.run.as_ref() else { return };
        let snapshot: Vec<Actor> = run.actors.clone();
        for a in &snapshot {
            let player = a.cast == "ladjo";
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
                (x + dx / d * step, z + dz / d * step, lerp_angle(heading, dx.atan2(dz), (10.0 * dt).min(1.0)), a.speed)
            } else {
                let want = face_heading(self.run.as_ref().unwrap(), sim, &a.face, (x, z), heading);
                (x, z, lerp_angle(heading, want, (5.0 * dt).min(1.0)), 0.0)
            };
            if player {
                let p = &mut sim.player;
                p.x = nx;
                p.z = nz;
                p.y = ground_y(nx, nz);
                p.heading = nh;
                p.speed = speed;
                p.phase += speed * dt * gait_rate(speed);
                p.vx = 0.0;
                p.vz = 0.0;
                if speed == 0.0 && d <= 0.08 {
                    // arrived: Ladjo is the player again
                    if let Some(run) = self.run.as_mut() {
                        run.actors.retain(|q| q.cast != "ladjo");
                    }
                }
            } else if let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) {
                h.x = nx;
                h.z = nz;
                h.y = ground_y(nx, nz);
                h.heading = nh;
                h.speed = speed;
                h.phase += speed * dt * gait_rate(speed.max(0.01));
                h.pose = if speed > 0.0 { 0 } else { a.pose.code() };
                h.gesture = if speed > 0.0 { 0 } else { a.gesture };
                h.panic = 0.0;
            }
        }
    }

    /// Where a subject is: (x, z, heading, height of its middle above the ground).
    fn subject(&self, sim: &Sim, id: &str) -> Option<(f32, f32, f32, f32)> {
        if id == "ladjo" {
            if let Some(i) = sim.player_car() {
                // where he sits
                let c = &sim.cars[i];
                let s = crate::sim::seat_local(c.kind);
                let (x, z) = c.local(s.0, s.1);
                return Some((x, z, c.h, s.2 + 0.1));
            }
            return Some((sim.player.x, sim.player.z, sim.player.heading, 1.0));
        }
        if let Some((x, z, h)) = self.actor_pos(sim, id) {
            let sat = self.run.as_ref().and_then(|r| r.actors.iter().find(|a| a.cast == id)).is_some_and(|a| a.pose.sat());
            return Some((x, z, h, if sat { 0.75 } else { 1.0 }));
        }
        if let Some(vid) = self.vehicle(id) {
            if let Some(c) = sim.cars.iter().find(|c| c.id == vid) {
                return Some((c.x, c.z, c.h, 1.0));
            }
        }
        self.mark(id).map(|(x, z, h)| (x, z, h, 1.0))
    }

    fn cut_camera(&mut self, sim: &Sim, c: &CutRun) {
        let Some((t0, s)) = &c.shot else { return };
        let k = ease((c.t - t0) / s.dur.max(0.01));
        self.camera = self.shot_camera(sim, s, k);
    }

    /// The camera of a shot, `k` of the way through its move.
    pub(crate) fn shot_camera(&self, sim: &Sim, s: &Shot, k: f32) -> Option<([f32; 3], [f32; 3], f32)> {
        let subs: Vec<(f32, f32, f32, f32)> = s.on.iter().filter_map(|o| self.subject(sim, o)).collect();
        if subs.is_empty() {
            return None;
        }
        let n = subs.len() as f32;
        let (tx, tz) = (subs.iter().map(|q| q.0).sum::<f32>() / n, subs.iter().map(|q| q.1).sum::<f32>() / n);
        let mid = subs.iter().map(|q| q.3).sum::<f32>() / n;
        let size = FRAMINGS.iter().find(|f| f.0 == s.framing).map_or(2.0, |f| f.1);
        // what is framed: a face is high on the figure, a wide shot is about the place
        let look_h = match s.framing.as_str() {
            "xclose" | "close" => mid + 0.62,
            "mclose" => mid + 0.5,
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
        let gy = ground_y(tx, tz);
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
            let (px, pz) = (mx + dx / d * push + dz / d * side, mz + dz / d * push - dx / d * side);
            let h = if s.height < 0.0 { 1.6 } else { height };
            return Some(([px, ground_y(px, pz) + h, pz], target, fov));
        }
        let a = facing + angle;
        let (mut px, mut pz) = (tx + a.sin() * dist, tz + a.cos() * dist);
        // keep the camera out of buildings: come in along the line to the subject
        let dir = crate::math::v3(px - tx, 0.0, pz - tz);
        if let Some(n) = dir.try_normalize(1e-4) {
            let from = crate::math::v3(tx, gy + height.max(0.6), tz);
            if let Some(hit) = sim.world.ray_boxes(from, n, dist + 0.3) {
                let d2 = (hit - 0.35).max(0.8);
                px = tx + n.x * d2;
                pz = tz + n.z * d2;
            }
        }
        let cy = (ground_y(px, pz) + height).max(ground_y(px, pz) + 0.4);
        Some(([px, cy, pz], target, fov))
    }

    /// In a conversation the camera looks at whoever is speaking over the other one's shoulder.
    fn talk_camera(&mut self, sim: &Sim, t: &Talk) {
        if !t.control {
            return;
        }
        let Some(run) = self.run.as_ref() else { return };
        let other = run.actors.iter().find(|a| a.cast != "ladjo").map(|a| a.cast.clone());
        let speaker = t.line.as_ref().map(|l| l.0.clone()).filter(|s| s != "narrator");
        let (from, to) = match (speaker.as_deref(), other) {
            (Some("ladjo"), Some(o)) => (o, "ladjo".to_string()),
            (Some(s), _) if s != "ladjo" => ("ladjo".to_string(), s.to_string()),
            (_, Some(o)) => ("ladjo".to_string(), o),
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
        let (px, pz) = (a.0 - ux * back - uz * side, a.1 - uz * back + ux * side);
        let eye = if b.3 > 1.2 { b.3 + 0.45 } else { b.3 + 0.62 };
        let cam_h = if up { a.3 + 1.05 } else { 1.72 };
        self.camera = Some(([px, ground_y(px, pz) + cam_h, pz], [b.0, ground_y(b.0, b.1) + eye, b.1], lens_fov(40.0)));
    }

    // ------------------------------------------------------------------ the harness

    /// `story goto`: put the player (and what he is driving) at what the stage wants.
    pub fn goto(&mut self, sim: &mut Sim) {
        let Some(run) = self.run.as_ref() else { return };
        let sc = &story().scenes[run.sc];
        let Some(st) = sc.stages.get(run.stage) else { return };
        let to = match &st.verb {
            Verb::Go { mark, .. } | Verb::Drive { mark, .. } | Verb::Ride { mark, .. } | Verb::Fetch { mark, .. } | Verb::Deliver { mark, .. } | Verb::Chase { mark, .. } | Verb::Passenger { mark, .. } => self.mark(mark).map(|m| (m.0, m.1, 0.0)),
            Verb::Talk { cast, .. } => self.actor_pos(sim, cast).map(|p| (p.0, p.1, 2.2)),
            Verb::Follow { cast, .. } => self.actor_pos(sim, cast).map(|p| (p.0, p.1, 2.0)),
            Verb::Job { .. } => {
                sim.job_goto();
                None
            }
            _ => None,
        };
        let Some((x, z, off)) = to else { return };
        // stand a step short of a person, facing them
        let (px, pz) = (sim.player.x, sim.player.z);
        let (dx, dz) = (x - px, z - pz);
        let d = dx.hypot(dz).max(0.01);
        let (gx, gz) = if off > 0.0 { (x - dx / d * off, z - dz / d * off) } else { (x, z) };
        match sim.player_car() {
            Some(i) => {
                let c = &mut sim.cars[i];
                c.x = gx;
                c.z = gz;
                c.vx = 0.0;
                c.vz = 0.0;
                sim.player.x = gx;
                sim.player.z = gz;
            }
            None => teleport(sim, gx, gz, dx.atan2(dz)),
        }
        sim.world.ensure(gx, gz, 10_000);
        sim.absorb_fresh_cells();
    }

    /// `story skip`: the current stage is done (its effects apply; a cut scene plays out).
    pub fn skip(&mut self, sim: &mut Sim) {
        if matches!(self.run.as_ref().map(|r| &r.phase), Some(Phase::Cut(_))) {
            self.skip_key = true;
            let dt = 0.0;
            self.step(sim, dt);
            self.skip_key = false;
            return;
        }
        let Some(run) = self.run.as_ref() else { return };
        let sc = &story().scenes[run.sc];
        let Some(st) = sc.stages.get(run.stage) else { return };
        if sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story) {
            sim.job_cancel();
        }
        let ph = std::mem::replace(&mut self.run.as_mut().unwrap().phase, Phase::Enter);
        self.leave_phase(sim, ph);
        for e in st.then.clone() {
            self.apply(sim, &e);
        }
        let run = self.run.as_mut().unwrap();
        run.n += 1;
        run.phase = Phase::Enter;
        run.stage = run.goto.take().unwrap_or(run.stage + 1);
        self.camera = None;
        self.control = false;
    }

    /// `story mount <vehicle>`: sit the player on one of the scene's vehicles.
    pub fn mount(&mut self, sim: &mut Sim, id: &str) {
        let Some(vid) = self.vehicle(id) else { return };
        let Some((x, z)) = sim.cars.iter().find(|c| c.id == vid).map(|c| (c.x, c.z)) else { return };
        let h = sim.player.heading;
        teleport(sim, x + 1.0, z, h);
        sim.mount_nearest();
    }

    /// `story linedur <take> <secs>`: the page has loaded a take and says how long it is.
    pub fn take_length(&mut self, take: &str, secs: f32) {
        self.takes.insert(take.to_string(), secs);
    }

    /// `story choose <n>` (1-based), as the number keys do.
    pub fn choose(&mut self, n: usize) {
        self.pick_cmd = n.checked_sub(1);
    }

    /// `story next`: the conversation moves on a line, as F does.
    pub fn next(&mut self) {
        self.next_req = true;
    }

    // ------------------------------------------------------------------ out to the page

    /// Snapshot fields for the harness (a JSON fragment starting with a comma).
    pub fn snapshot(&self) -> String {
        let (scene, stage, sid, mode, cut, shot, line, n, text) = match self.run.as_ref() {
            Some(r) => {
                let sc = &story().scenes[r.sc];
                let st = sc.stages.get(r.stage);
                let (mode, cut, shot, line) = match &r.phase {
                    Phase::Cut(c) => {
                        let cut = &sc.cuts[c.cut];
                        let shots = cut.events.iter().filter(|e| matches!(e.ev, Ev::Shot(_)) && e.t <= c.t + 1e-4).count();
                        ("cut", cut.id.clone(), shots as i32 - 1, c.line.as_ref().filter(|l| l.2 > c.t).map(|l| l.1.clone()).unwrap_or_default())
                    }
                    Phase::Talk(t) if t.choosing.is_some() => ("choose", String::new(), -1, String::new()),
                    Phase::Talk(t) => (if t.control { "talk" } else { "narrate" }, String::new(), -1, t.line.as_ref().map(|l| l.1.clone()).unwrap_or_default()),
                    Phase::Approach => ("approach", String::new(), -1, String::new()),
                    Phase::Job { .. } => ("job", String::new(), -1, String::new()),
                    Phase::Fight { .. } => ("fight", String::new(), -1, String::new()),
                    Phase::Bout { .. } => ("bout", String::new(), -1, String::new()),
                    Phase::Chase { .. } => ("chase", String::new(), -1, String::new()),
                    Phase::Ride { talk, .. } => ("ride", String::new(), -1, talk.as_ref().and_then(|t| t.line.as_ref()).map(|l| l.1.clone()).unwrap_or_default()),
                    _ => ("play", String::new(), -1, String::new()),
                };
                (sc.id.clone(), r.stage as i32, st.map(|s| s.id.clone()).unwrap_or_default(), mode, cut, shot, line, r.n, st.map(|s| self.render_hud(&s.text)).unwrap_or_default())
            }
            None => (String::new(), -1, String::new(), "none", String::new(), -1, String::new(), 0, String::new()),
        };
        let join = |v: Vec<&String>| v.into_iter().cloned().collect::<Vec<_>>().join(",");
        let known: Vec<&String> = self.st.words.iter().filter(|w| *w.1 >= KNOWN).map(|w| w.0).collect();
        let esc = |s: &str| s.replace('\\', "").replace('"', "'");
        format!(
            ",\"story_scene\":\"{}\",\"story_stage\":{},\"story_stage_id\":\"{}\",\"story_n\":{},\"story_mode\":\"{}\",\"story_cut\":\"{}\",\"story_shot\":{},\"story_line\":\"{}\",\"story_text\":\"{}\",\"story_flags\":\"{}\",\"story_known\":\"{}\",\"story_words\":{},\"story_done\":\"{}\",\"story_control\":{},\"story_errors\":{}",
            scene,
            stage,
            sid,
            n,
            mode,
            cut,
            shot,
            line,
            esc(&text),
            join(self.st.flags.iter().collect()),
            join(known.clone()),
            known.len(),
            join(self.st.done.iter().collect()),
            self.control,
            self.errors.len()
        )
    }

    /// What the page shows (letterbox, fade, titles, subtitles, choices, the objective, words
    /// over things, the wordbook) as JSON, or None when nothing has changed since last time.
    pub fn ui(&mut self, sim: &Sim) -> Option<String> {
        let esc = |s: &str| s.replace('\\', "").replace('"', "'");
        let mut o = String::from("{");
        let (mut lb, mut fade, mut title, mut sub, mut choices, mut obj) = (false, 0.0f32, None, None, None, String::new());
        if let Some(run) = self.run.as_ref() {
            let sc = &story().scenes[run.sc];
            if let Some(st) = sc.stages.get(run.stage) {
                obj = self.render_hud(&st.text);
            }
            let line = |speaker: &str, key: &str| -> Option<String> {
                let l = sc.line_by_key(key)?;
                let who = story().cast(speaker);
                let narr = who.is_some_and(|k| k.look == Look::None);
                Some(format!("{{\"who\":\"{}\",\"col\":\"{}\",\"narr\":{},\"text\":\"{}\"}}", if narr { String::new() } else { esc(&who.map_or(speaker.to_string(), |k| k.name.clone())) }, who.map_or("#ffffff", |k| k.colour.as_str()), narr, esc(&self.render_sub(&l.text))))
            };
            match &run.phase {
                Phase::Cut(c) => {
                    let cut = &sc.cuts[c.cut];
                    lb = cut.letterbox;
                    fade = fade_at(&c.fade, c.t);
                    title = c.title.as_ref().filter(|q| q.2 > c.t).map(|q| (q.0.clone(), q.1.clone()));
                    sub = c.line.as_ref().filter(|l| l.2 > c.t).and_then(|l| line(&l.0, &l.1));
                    obj.clear();
                }
                Phase::Talk(t) => {
                    sub = t.line.as_ref().and_then(|l| line(&l.0, &l.1));
                    if let Some(ci) = t.choosing {
                        if let DItem::Choose { options, .. } = &sc.dialogues[t.dlg].items[ci] {
                            choices = Some(options.iter().map(|q| format!("\"{}\"", esc(&self.render_hud(&q.label)))).collect::<Vec<_>>().join(","));
                        }
                    }
                    if t.control {
                        obj.clear();
                    }
                }
                Phase::Ride { talk: Some(t), .. } => sub = t.line.as_ref().and_then(|l| line(&l.0, &l.1)),
                Phase::Job { .. } | Phase::Approach | Phase::Chase { .. } => obj.clear(),
                _ => {}
            }
        }
        let _ = write!(o, "\"on\":{},\"lb\":{},\"fade\":{:.2},\"obj\":\"{}\",\"book\":{}", self.run.is_some(), lb, fade, esc(&obj), self.book);
        if let Some((a, b)) = title {
            let _ = write!(o, ",\"title\":[\"{}\",\"{}\"]", esc(&a), esc(&b));
        }
        if let Some(s) = sub {
            let _ = write!(o, ",\"sub\":{}", s);
        }
        if let Some(c) = choices {
            let _ = write!(o, ",\"ch\":[{}]", c);
        }
        if self.control {
            o.push_str(",\"hint\":\"");
            o.push_str(match self.run.as_ref().map(|r| &r.phase) {
                Some(Phase::Cut(_)) => "SPACE SKIPS",
                Some(Phase::Talk(t)) if t.choosing.is_some() => "1-4 TO ANSWER",
                _ => "F: ON",
            });
            o.push('"');
        }
        // words over things, in camera space like the job marker
        if !self.labels.is_empty() {
            o.push_str(",\"lab\":[");
            let f = (sim.cam.target - sim.cam.pos).normalize();
            let r = f.cross(&crate::math::v3(0.0, 1.0, 0.0)).normalize();
            let u = r.cross(&f);
            let mut first = true;
            for l in &self.labels {
                let Some((x, z, _, h)) = self.subject(sim, &l.on) else { continue };
                let Some(w) = story().word(&l.word) else { continue };
                let p = crate::math::v3(x, ground_y(x, z) + h + 1.2, z) - sim.cam.pos;
                let _ = write!(o, "{}[\"{}\",\"{}\",{:.2},{:.2},{:.2}]", if first { "" } else { "," }, esc(&w.spelling), esc(&w.meaning), p.dot(&r), p.dot(&u), p.dot(&f));
                first = false;
            }
            o.push(']');
            let _ = write!(o, ",\"fov\":{:.3}", sim.cam.fov);
        }
        // the wordbook: every word met so far
        o.push_str(",\"words\":[");
        let mut first = true;
        for w in &story().words {
            let lv = self.st.words.get(&w.id).copied().unwrap_or(0);
            if lv == 0 {
                continue;
            }
            let _ = write!(o, "{}[\"{}\",\"{}\",\"{}\",\"{}\",{}]", if first { "" } else { "," }, esc(&w.spelling), esc(&w.meaning), esc(&w.respell), esc(&w.theme), lv);
            first = false;
        }
        o.push_str("]}");
        if o == self.ui_last {
            return None;
        }
        self.ui_last = o.clone();
        Some(o)
    }
}

/// Sounds a timeline may play (the page's synthesised ones).
pub(crate) const SOUNDS: [&str; 12] = ["door", "latch", "creak", "clank", "thud", "click", "pickup", "discover", "evade", "heat", "crash", "fail"];

fn fade_at(f: &(f32, f32, f32, f32), t: f32) -> f32 {
    let (from, to, t0, secs) = *f;
    if secs <= 0.0 {
        return to;
    }
    from + (to - from) * ((t - t0) / secs).clamp(0.0, 1.0)
}

fn teleport(sim: &mut Sim, x: f32, z: f32, h: f32) {
    if let Some(i) = sim.player_car() {
        sim.cars[i].driver = Driver::None;
        sim.cars[i].hb = true;
    }
    let p = &mut sim.player;
    p.car = None;
    p.rag = None;
    p.board = None;
    p.x = x;
    p.z = z;
    p.y = ground_y(x, z);
    p.heading = h;
    p.speed = 0.0;
    sim.cam.yaw = h + PI;
    sim.world.ensure(x, z, 10_000);
    sim.absorb_fresh_cells();
}

/// The heading someone at `at` has when told to face something.
fn face_heading(run: &Run, sim: &Sim, f: &Face, at: (f32, f32), place: f32) -> f32 {
    let toward = |x: f32, z: f32| if (x - at.0).hypot(z - at.1) < 0.05 { place } else { (x - at.0).atan2(z - at.1) };
    match f {
        Face::Place => place,
        Face::Away => wrap(place + PI),
        Face::Bearing(b) => wrap(PI - b.to_radians()),
        Face::To(id) => {
            if id == "ladjo" {
                return toward(sim.player.x, sim.player.z);
            }
            if let Some(a) = run.actors.iter().find(|a| &a.cast == id) {
                if let Some(h) = sim.humans.iter().find(|h| h.id == a.id) {
                    return toward(h.x, h.z);
                }
            }
            if let Some(v) = run.vehicles.iter().find(|v| &v.0 == id) {
                if let Some(c) = sim.cars.iter().find(|c| c.id == v.1) {
                    return toward(c.x, c.z);
                }
            }
            match run.marks.get(id) {
                Some(m) => toward(m.0, m.1),
                None => place,
            }
        }
    }
}

#[cfg(test)]
mod tests;
