//! The story director: runs the scenes of `story/` in the game. It keeps the story state (scenes
//! done, flags, words, standing, items), plays a scene's stages one after another on top of the
//! jobs machinery (a place to reach is a job target with its marker, panel and map ring), puts the
//! scene's people on their marks and moves them, plays dialogue (subtitles, choices, recorded
//! takes) and cut-scene timelines (camera shots, moves, poses, gestures, lines, sounds, fades,
//! titles), and tells the page what to show.
use super::data::*;
use super::places;
use crate::jobs::JobKind;
use crate::sim::{CarCue, CarKind, CarRole, CastCue, Cue, Cued, Driver, DriverCue, FightCue, Fx, GangCue, HKind, HimCue, HorseCue, Input, JobCue, Known, Mode, PropCue, Put, Sim, Still, TownCue};
use crate::math::lerp_angle;
use crate::world::ground_y;
use std::collections::{BTreeMap, BTreeSet};
use std::f32::consts::PI;
use std::fmt::Write as _;

mod stage;
use stage::*;
mod cut;
use cut::*;
mod camera;
pub use camera::*;
mod sight;
use sight::*;
mod dip;
use dip::*;
mod days;
use days::*;
mod act;
use act::*;
// going to bed in the varder and getting up, as seen
mod bed;
// the developer's jumps to a scene or a stage (the page's dev menu)
mod jump;
// a reload resumes the scene at the stage it was on (first-ten.md FT3)
mod resume;
pub(crate) use days::calendar_flags;

/// How well a word is known: heard in someone's speech, met over the thing itself, known.
pub(crate) const HEARD: u8 = 1;
pub(crate) const MET: u8 = 2;
pub(crate) const KNOWN: u8 = 3;

/// What persists in a save.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct State {
    pub(crate) done: BTreeSet<String>,
    pub(crate) flags: BTreeSet<String>,
    pub(crate) words: BTreeMap<String, u8>,
    pub(crate) standing: BTreeMap<String, i32>,
    pub(crate) items: BTreeMap<String, i32>,
    /// The scene being played (it restarts from its beginning after a reload, unless `at`).
    pub(crate) scene: Option<String>,
    /// The last stage of it begun that a reload can begin again cold (`resume.rs`), and where
    /// he stood when it began (its retry point): a reload resumes the scene there.
    pub(crate) at: Option<(usize, (f32, f32, f32))>,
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
    /// A word heard, met or learnt: known to `level` at least. Says whether that is news.
    fn hear(&mut self, w: &str, level: u8) -> bool {
        let news = level > self.words.get(w).copied().unwrap_or(0);
        if news {
            self.words.insert(w.to_string(), level);
        }
        news
    }
    /// What an effect does to the story's state: the one set of rules, for the story played
    /// (`Director::apply`) and for the story as a playthrough would have left it (`jump::before`).
    /// `pages`: the Gazette's front pages this run has. Says whether the effect also does
    /// something outside this state, which the caller has then to see to. Every effect is
    /// named: a new one does not compile until it is said here which it is.
    fn apply(&mut self, e: &Effect, pages: impl FnOnce() -> usize) -> bool {
        match e {
            Effect::Flag(f) => {
                self.flags.insert(f.clone());
                false
            }
            Effect::Unflag(f) => {
                self.flags.remove(f);
                false
            }
            Effect::Unlock(u) => {
                self.flags.insert(format!("unlock:{}", u));
                false
            }
            Effect::Standing(who, n) => {
                *self.standing.entry(who.clone()).or_insert(0) += n;
                false
            }
            Effect::Item(it, n) => {
                *self.items.entry(it.clone()).or_insert(0) += n;
                false
            }
            Effect::Hear(w) => {
                self.hear(w, HEARD);
                false
            }
            // RECORD HOOK: as many `gazette.<n>` flags as the run has front pages
            Effect::Gazette => {
                let n = pages();
                for k in 1..=crate::record::MAX_PAGES {
                    let f = format!("gazette.{k}");
                    if k <= n {
                        self.flags.insert(f);
                    } else {
                        self.flags.remove(&f);
                    }
                }
                false
            }
            // a word learnt is also told him; a word met is also shown over the thing
            Effect::Learn(w) => {
                self.hear(w, KNOWN);
                true
            }
            Effect::Label(w, _, _) => {
                self.hear(w, MET);
                true
            }
            // his money and his name (the simulation's), where the scene goes next (the run's)
            Effect::Cash(_) | Effect::Rep(_) | Effect::Goto(_) => true,
            // the world's alone
            Effect::Music(_) | Effect::Toast(_) | Effect::Clock(_) | Effect::Teleport(_) | Effect::Put(..) | Effect::Park(..) | Effect::Board(_) | Effect::Burn(..) | Effect::Play(_) | Effect::Lead(..) => true,
        }
    }
    /// `sd=..;sf=..;sw=..;ss=..;si=..;sc=..` (joined into the game's save string), and
    /// `;sn=<stage>,<x>,<z>,<heading>` while a scene is on with a stage to resume at (`at`).
    pub fn save(&self) -> String {
        let j = |v: Vec<String>| v.join("|");
        let at = match (&self.scene, self.at) {
            (Some(_), Some((k, (x, z, h)))) => format!(";sn={k},{x:.2},{z:.2},{h:.3}"),
            _ => String::new(),
        };
        format!(
            "sd={};sf={};sw={};ss={};si={};sc={}{}",
            j(self.done.iter().cloned().collect()),
            j(self.flags.iter().cloned().collect()),
            j(self.words.iter().map(|(k, v)| format!("{}:{}", k, v)).collect()),
            j(self.standing.iter().map(|(k, v)| format!("{}:{}", k, v)).collect()),
            j(self.items.iter().map(|(k, v)| format!("{}:{}", k, v)).collect()),
            self.scene.clone().unwrap_or_default(),
            at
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
                // (a save from before it has none: its scene starts again from the beginning)
                "sn" => {
                    let n: Vec<f32> = v.split(',').filter_map(|x| x.parse().ok()).collect();
                    if let [k, x, z, h] = n[..] {
                        st.at = (k >= 0.0).then_some((k as usize, (x, z, h)));
                    }
                }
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

struct Run {
    sc: usize,
    stage: usize,
    /// Stages finished in this run of the scene.
    n: u32,
    phase: Phase,
    marks: BTreeMap<String, (f32, f32, f32)>,
    actors: Vec<Actor>,
    /// Ladjo's own performance (he is the player: only the acting fields are used). PLAY-AS
    /// HOOK: the player's, whoever the scene has him play (its `cast` is `me`).
    ladjo: Actor,
    /// PLAY-AS HOOK: the cast member the player is (`ladjo`, or the scene's `play`): the
    /// scene's lines, moves and shots of that id are the player's.
    me: String,
    /// Who spoke last, other than Ladjo: whom he answers.
    spoke: Option<String>,
    vehicles: Vec<(String, u32)>,
    props: Vec<u32>,
    goto: Option<usize>,
    /// BOXING HOOK: things set alight (`burn`): what, seconds left, until the next flame, and
    /// whether it is a camp fire (`low`).
    fires: Vec<(String, f32, f32, bool)>,
    /// The scene's people, props and vehicles not put out yet: their marks were in view when it
    /// began (`sight.rs`).
    waiting: Vec<Waiting>,
    /// `put`s of people who were in view: (cast, mark), done once out of sight.
    puts: Vec<(String, f32, f32)>,
    /// Where he stood when the stage he is on began: he is put back there if he goes down
    /// (`Sim::respawn`), as its job is set up again.
    retry: Option<(f32, f32, f32)>,
    /// How many of `Sim::closed` (the last ones) are the set of the cut scene playing
    /// (`clear_cut_set`), closed only while it plays.
    cut_set: usize,
}

/// A word floated over something in the world.
struct Label {
    word: String,
    on: String,
    t: f32,
}

pub struct Director {
    pub(crate) st: State,
    run: Option<Run>,
    pub(crate) out: Vec<Out>,
    labels: Vec<Label>,
    /// The page's wordbook overlay (`story book on`).
    pub(crate) book: bool,
    /// The camera this frame: position, target, vertical field of view (radians).
    pub(crate) camera: Option<([f32; 3], [f32; 3], f32)>,
    /// The picture on its way back to play's camera after an action (`camera.rs` `hand_back`).
    back: Option<camera::Back>,
    /// Movement and weapons are taken away (a cut scene or a conversation).
    pub(crate) control: bool,
    /// Begin the first scene of a fresh game on its own.
    pub(crate) autostart: bool,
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
    pub(crate) errors: Vec<String>,
    time: f32,
    /// Where the page is in a take (its id, seconds into it, below zero when it is not playing):
    /// the take of the line being spoken (`speaking_take`), asked for every frame. The speaker's
    /// mouth follows the take's track at that point (`story/mouth.rs`).
    pub(crate) voice: (String, f32),
    /// A scene has set Ladjo's performance (it is cleared when the scene is over).
    acted: bool,
    /// The picture has jumped (a fresh start, a jump to a scene, a cut): the cob is put where the
    /// story says at once, not when nobody is looking.
    settle: bool,
    /// What finished scenes left in view: cleared once out of sight (`sight.rs`).
    leftovers: Vec<(Left, u32, String)>,
    /// A cut scene's own effects are running: a `put` is done at once (the cut frames it).
    in_cut: bool,
    /// Seconds of the fade up from black left after a stage was set up again (`chase_again`).
    veil: f32,
    /// The game's hour as the shell last told it (below zero: not known, as in tests).
    pub(crate) hour: f32,
    /// A dip to black under which the hour changes, a scene following on begins, and what the
    /// last one left about goes (`dip.rs`).
    dip: Option<Dip>,
    /// Hours a stage's `clock` moves the day on by, waiting for the next dip.
    clock: f32,
    /// How black the page was last told the picture is (a dip after a cut that faded out starts
    /// there).
    fade_shown: f32,
    /// The score a scene started, while it plays (`Score`).
    score: Option<Score>,
    /// How tall the speaker's full speech opening is on a 720-line picture through the story's
    /// camera this frame, in pixels (0: nobody speaking, or not the story's camera): snapshot
    /// `story_mouth_px` (`camera.rs` `note_mouth`).
    mouth_px: f32,
    /// The week before the fair: what is offered where he stands, the regulars' greetings
    /// (`days.rs`).
    days: Days,
    /// The fires `act kindle` lit, kept going (`act.rs`): their flag, where, and when lit (the
    /// least f32 for one found alight).
    lit: Vec<(String, f32, f32, f32)>,
    /// Going to bed in the varder and getting up, its doors and its lamp (`bed.rs`).
    bed: bed::Bed,
}

/// The score is for staged moments (docs/STORY.md section 7): a cue a scene starts plays over its
/// cut scenes, conversations and narration, and fades `SCORE_TAIL` seconds after play comes back
/// (he has the controls and nothing is being said: a `go`, a `job`, a chase, a `wait`, the
/// walk up to someone, the end of the scene), unless it was started with `hold`, when it plays
/// on until a `music stop` or the next cue. From then on music is the car radio's.
#[derive(Clone, Copy, Debug)]
struct Score {
    hold: bool,
    /// Seconds of play since the last staged moment.
    play: f32,
    /// The scene that started it has ended: it fades whatever comes next.
    ended: bool,
}

/// How a new word's toast begins (the app shows it as it is, its meaning in English).
pub(crate) const NEW_WORD: &str = "A NEW WORD: ";

/// Seconds the score plays on into play before it fades.
pub(crate) const SCORE_TAIL: f32 = 2.0;

/// How long the screen takes to come up from black when a stage is set up again.
const VEIL: f32 = 1.2;

impl Default for Director {
    fn default() -> Self {
        Director {
            st: State::default(), run: None, out: vec![], labels: vec![], book: false, camera: None, control: false,
            autostart: false, ui_last: String::new(), takes: BTreeMap::new(), use_key: false, skip_key: false,
            pick: None, pick_cmd: None, next_req: false, errors: vec![], time: 0.0, voice: (String::new(), -1.0),
            acted: false, settle: true, leftovers: vec![], in_cut: false, veil: 0.0, hour: -1.0, dip: None,
            clock: 0.0, fade_shown: 0.0, score: None, mouth_px: 0.0, days: Days::default(), lit: vec![],
            bed: bed::Bed::default(), back: None
        }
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

fn gesture_code(g: &str) -> u8 {
    GESTURES.iter().position(|x| *x == g).unwrap_or(0) as u8
}
fn expr_code(e: &str) -> u8 {
    EXPRESSIONS.iter().position(|x| *x == e).unwrap_or(0) as u8
}
fn hand_code(h: &str) -> u8 {
    HANDS.iter().position(|x| *x == h).unwrap_or(0) as u8
}

/// How long a line stays up when there is no recording (`face::line_secs`).
pub use crate::face::line_secs;

impl Director {
    pub fn new(save: &str) -> Director {
        let mut d = Director::default();
        d.st = State::load(save);
        d
    }

    pub fn active(&self) -> bool {
        self.run.is_some()
    }

    /// A cut scene plays, or somebody is saying a line or a choice is up (in a conversation,
    /// narration, or on a ride): `StoryView::speaking`.
    pub(crate) fn holds_the_floor(&self) -> bool {
        match self.run.as_ref().map(|r| &r.phase) {
            Some(Phase::Cut(_)) => true,
            Some(Phase::Talk(t)) => t.line.is_some() || t.choosing.is_some(),
            Some(Phase::Ride { talk: Some(t), .. }) => t.line.is_some(),
            _ => false,
        }
    }

    /// The mark and radius of the stage under way if it is a `go` he walks to with the
    /// controls (`StoryView::walk_to`).
    pub(crate) fn walk_to(&self) -> Option<(f32, f32, f32)> {
        let run = self.run.as_ref().filter(|_| !self.control)?;
        let st = story().scenes[run.sc].stages.get(run.stage)?;
        let Verb::Go { mark, r } = &st.verb else { return None };
        self.mark(mark).map(|m| (m.0, m.1, *r))
    }

    /// PLAY-AS HOOK: the cast member the player is in the scene under way (Ladjo outside one).
    pub(crate) fn me(&self) -> &str {
        self.run.as_ref().map_or("ladjo", |r| r.me.as_str())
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
        // (F at an errand's place or the bed, in the week before the fair: `days.rs`)
        self.days_input(inp);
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
    pub fn start(&mut self, sim: &mut Cued, id: &str, jump: bool) -> bool {
        self.start_at(sim, id, jump, false)
    }

    /// `blind`: the picture is black (`dip.rs`): the scene follows on with Ladjo where he is,
    /// but everything is put out at once, as on a jump.
    pub(super) fn start_at(&mut self, sim: &mut Cued, id: &str, jump: bool, blind: bool) -> bool {
        let Some(si) = story().scene_index(id) else {
            self.errors.push(format!("no scene {}", id));
            return false;
        };
        if jump {
            self.dip = None;
            self.clock = 0.0;
        }
        self.end_run(sim, false);
        if jump {
            // a new picture: whatever the last scene or a job left about goes with the old one
            self.clear_left(sim);
        }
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
        // (following on in view, the hour is left as it is: it differs by little, or the scene
        // would have begun under a dip)
        if let Some(h) = sc.hour.filter(|_| jump || blind || self.hour < 0.0) {
            self.out.push(Out::Hour(h));
        }
        // the road the scene keeps clear: no traffic or passers-by are sent through it, and those
        // on it go once out of sight (or at the first cut: `sight.rs`)
        sim.cue(Cue::Town(TownCue::Shut(sc.clear.iter().filter_map(|(m, r, traps, _)| marks.get(m).map(|p| (p.0, p.1, *r, *traps))).collect())));
        let start = match &sc.start {
            Some(Start::Teleport(m)) => Some(m),
            Some(Start::At(m)) if jump => Some(m),
            _ => None,
        };
        // PLAY-AS HOOK: whom the scene is played as (Ladjo unless it says `play`), before he is
        // moved: Ladjo is kept where he was while somebody else is played
        sim.cue(Cue::Him(HimCue::PlayAs(look_of(sc.me()))));
        if let Some(&(x, z, h)) = start.and_then(|m| marks.get(m)) {
            teleport(sim, x, z, h);
        }
        let me = sc.me().to_string();
        let mut run = Run { sc: si, stage: 0, n: 0, phase: Phase::Enter, marks, actors: vec![], ladjo: Actor::new(&me, 0, (0.0, 0.0), Face::Place), me, spoke: None, vehicles: vec![], props: vec![], goto: None, fires: vec![], waiting: vec![], puts: vec![], retry: None, cut_set: 0 };
        // following on from the last scene he is where it left him and the picture does not
        // change: what he could see going out waits until he cannot (`sight.rs`)
        let seen = |sim: &dyn Known, run: &Run, mark: &str, r: f32| !jump && !blind && run.marks.get(mark).is_some_and(|m| sim.in_sight(m.0, m.1, r));
        for (k, v) in sc.vehicles.iter().enumerate() {
            if !run.marks.contains_key(&v.mark) {
                continue;
            }
            if v.kind == "bus" {
                // (the bus comes on when a cut scene first drives it: `bring_vehicle`)
                run.vehicles.push((v.id.clone(), 0));
                continue;
            }
            if !jump && adopt_vehicle(&mut run, sim, k) {
                continue;
            }
            if seen(&**sim, &run, &v.mark, 3.0) {
                run.vehicles.push((v.id.clone(), 0));
                run.waiting.push(Waiting::Vehicle(k));
            } else {
                put_vehicle(&mut run, sim, k);
            }
        }
        for (k, pr) in sc.props.iter().enumerate() {
            if !run.marks.contains_key(&pr.mark) {
                continue;
            }
            if seen(&**sim, &run, &pr.mark, 1.5) {
                run.waiting.push(Waiting::Prop(k));
            } else {
                put_prop(&mut run, sim, k);
            }
        }
        for (k, p) in sc.cast.iter().enumerate() {
            let Some(&(x, z, h)) = run.marks.get(&p.mark) else { continue };
            if p.cast == run.me {
                run.ladjo.pose = p.pose;
                run.ladjo.gesture = gesture_code(&p.gesture);
                run.ladjo.base = run.ladjo.gesture;
                run.ladjo.expr = expr_code(&p.expr);
                run.ladjo.hands = [hand_code(&p.hand); 2];
                if let Some(vid) = p.on.as_ref().and_then(|v| run.vehicles.iter().find(|q| &q.0 == v)).map(|q| q.1) {
                    if let Some(c) = sim.car(vid) {
                        let (cx, cz, ph) = (c.x, c.z, sim.him().heading);
                        teleport(sim, cx + 1.0, cz, ph);
                        sim.cue(Cue::Him(HimCue::Mount));
                    }
                } else if jump {
                    let hd = face_heading(&run, &**sim, &p.face, (x, z), h);
                    teleport(sim, x, z, hd);
                }
                continue;
            }
            if story().cast(&p.cast).is_none() {
                continue;
            }
            // someone the last scene left standing in view walks over to their new mark
            let left = if jump || blind { None } else { self.leftovers.iter().position(|l| l.0 == Left::Human && l.2 == p.cast) };
            if let Some(i) = left {
                let (_, id, _) = self.leftovers.remove(i);
                put_cast(&mut run, sim, k, Some(id), None);
            } else if seen(&**sim, &run, &p.mark, 1.0) {
                run.waiting.push(Waiting::Cast(k));
            } else {
                put_cast(&mut run, sim, k, None, None);
            }
        }
        // townspeople who happen to be stood on the scene's own marks step off them (a camera
        // close on a cast member should not find a stranger's back in front of it)
        // (only those out of sight: nobody vanishes in front of him)
        let spots: Vec<(f32, f32)> = sc.cast.iter().filter_map(|p| run.marks.get(&p.mark).map(|m| (m.0, m.1))).collect();
        // no car left at the kerb on any of the scene's marks while it runs (`sim/parking.rs`)
        sim.cue(Cue::Town(TownCue::Kerbs(run.marks.values().map(|m| (m.0, m.1)).collect())));
        let off: Vec<u32> = sim.people().iter().filter(|h| !(h.actor || h.kind != HKind::Ped || crate::fight::of(&**sim).fighter(h.id).is_some()) && spots.iter().any(|q| (h.x - q.0).hypot(h.z - q.1) < 5.0) && (jump || blind || !sim.in_sight(h.x, h.z, 1.0))).map(|h| h.id).collect();
        sim.cue(Cue::Town(TownCue::PeopleGone(&off)));
        if jump || blind {
            self.settle = true;
        }
        if let Some(m) = &sc.music {
            self.music(m);
        }
        self.st.scene = Some(sc.id.clone());
        sim.cue(Cue::StoryMoved);
        self.run = Some(run);
        // (a new picture: play's camera looks the way he is to go first, if on foot: FT6)
        if jump || blind {
            self.face_ahead(sim, 0);
        }
        // (the town knows a scene is on from this frame: no free-play toasts as it begins)
        self.hold(sim);
        true
    }

    /// Ends whatever scene is running without finishing it: its people and vehicles go, its
    /// job is dropped, the camera comes back.
    pub fn stop(&mut self, sim: &mut Cued) {
        self.dip = None;
        self.back = None;
        self.end_run(sim, false);
        // (PLAY-AS HOOK: and the player is Ladjo again, where he was)
        sim.cue(Cue::Him(HimCue::PlayAs(None)));
    }

    /// Ends the scene; `linger`: what is in view of its people, props and vehicles stays until
    /// it is not (a scene that has played out, not one stopped or jumped from).
    fn end_run(&mut self, sim: &mut Cued, linger: bool) {
        if let Some(run) = self.run.as_mut() {
            let ph = std::mem::replace(&mut run.phase, Phase::Enter);
            self.leave_phase(sim, ph);
        }
        if let Some(run) = self.run.take() {
            sim.cue(Cue::Town(TownCue::Kerbs(vec![])));
            sim.cue(Cue::Town(TownCue::Shut(vec![])));
            sim.cue(Cue::Fight(FightCue::NoBackdrop));
            self.leave_behind(sim, &run, linger);
            if crate::jobs::on(&**sim).is_some_and(|j| j.kind == JobKind::Story) {
                sim.cue(Cue::Job(JobCue::Cancel));
            }
        }
        // (and going to bed or getting up stops, or a scene's `act bed` let go of: he is drawn)
        self.bed_clear(sim);
        self.camera = None;
        self.control = false;
        self.labels.clear();
        self.st.scene = None;
        self.st.at = None;
        if let Some(s) = self.score.as_mut().filter(|s| !s.hold) {
            s.ended = true;
        }
    }

    /// Forgets the whole story (harness `story reset`).
    pub fn reset(&mut self, sim: &mut Cued) {
        self.stop(sim);
        for (k, id, _) in std::mem::take(&mut self.leftovers) {
            clear(sim, k, id);
        }
        self.st = State::default();
        self.clock = 0.0;
        self.out.push(Out::Music(String::new()));
        self.score = None;
        sim.cue(Cue::StoryMoved);
    }

    fn finish_scene(&mut self, sim: &mut Cued) {
        let Some(run) = self.run.as_ref() else { return };
        let sc = &story().scenes[run.sc];
        let fx = sc.done.clone();
        for e in &fx {
            self.apply(sim, e);
        }
        self.st.done.insert(sc.id.clone());
        sim.cue(Cue::Show(Fx::Toast(format!("{} \u{b7} DONE", sc.title.to_uppercase()))));
        self.end_run(sim, true);
        sim.cue(Cue::StoryMoved);
    }

    /// The next scene whose needs are met and that is not done yet.
    pub(crate) fn next_scene(&self) -> Option<&'static Scene> {
        // (an errand begins only when he chooses it, and barks are never played: `days.rs`)
        story().scenes.iter().find(|s| !s.errand && !s.barks && !self.st.done.contains(&s.id) && self.needs_met(s))
    }

    // ------------------------------------------------------------------ effects

    fn music(&mut self, cue: &str) {
        let (id, hold) = split_cue(cue);
        if id == "stop" {
            self.out.push(Out::Music(String::new()));
            self.score = None;
        } else if let Some(c) = story().cue(id) {
            self.out.push(Out::Music(c.file.clone()));
            self.score = Some(Score { hold, play: 0.0, ended: false });
        }
    }

    /// Once a frame: the score fades `SCORE_TAIL` seconds into play (`Score`).
    pub(super) fn score_clock(&mut self, dt: f32) {
        let staged = match self.run.as_ref().map(|r| &r.phase) {
            Some(Phase::Cut(_) | Phase::Talk(_) | Phase::Ride { .. }) => true,
            _ => false,
        };
        let Some(s) = self.score.as_mut() else { return };
        if s.hold {
            return;
        }
        if staged && !s.ended {
            s.play = 0.0;
            return;
        }
        s.play += dt;
        if s.play >= SCORE_TAIL {
            self.score = None;
            self.out.push(Out::Music(String::new()));
        }
    }

    fn learn(&mut self, sim: &mut Cued, w: &str, level: u8) {
        if self.st.hear(w, level) {
            sim.cue(Cue::StoryMoved);
            if level == KNOWN {
                self.new_word(sim, w);
            }
        }
    }

    /// A word he has just learnt is told him.
    fn new_word(&self, sim: &mut Cued, w: &str) {
        if let Some(word) = story().word(w) {
            sim.cue(Cue::Show(Fx::Toast(format!("{}{}, {}", NEW_WORD, word.spelling.to_uppercase(), word.meaning.to_uppercase()))));
            sim.cue(Cue::Show(Fx::Sound { name: "discover", vol: 0.8 }));
        }
    }

    /// An effect: what it does to the story's state (`State::apply`, the rules) and, here, what
    /// it does besides to the world and the scene being played.
    pub fn apply(&mut self, sim: &mut Cued, e: &Effect) {
        let news = matches!(e, Effect::Learn(w) if !self.st.known(w));
        if self.st.apply(e, || crate::record::of(&**sim).pages().len()) {
            self.apply_outside(sim, e, news);
        }
        sim.cue(Cue::StoryMoved);
    }

    /// The part of an effect that is not the story's state (`news`: a word it taught was not
    /// known before).
    fn apply_outside(&mut self, sim: &mut Cued, e: &Effect, news: bool) {
        match e {
            // (the story's state alone: `State::apply` has done them, and does not send them here)
            Effect::Flag(_) | Effect::Unflag(_) | Effect::Unlock(_) | Effect::Standing(..) | Effect::Item(..) | Effect::Hear(_) | Effect::Gazette => {}
            Effect::Learn(w) if news => self.new_word(sim, w),
            Effect::Learn(_) => {}
            Effect::Cash(n) => {
                sim.cue(Cue::Pay(*n));
            }
            Effect::Rep(n) => {
                sim.cue(Cue::Rep(*n));
            }
            Effect::Music(c) => self.music(c),
            Effect::Goto(s) => {
                if let Some(run) = self.run.as_mut() {
                    run.goto = story().scenes[run.sc].stage_index(s);
                }
            }
            Effect::Toast(t) => {
                let t = self.render_hud(t);
                sim.cue(Cue::Show(Fx::Toast(t.to_uppercase())));
            }
            // (in a cut scene the cut frames it; otherwise it waits for a dip to black)
            Effect::Clock(h) if self.in_cut || self.hour < 0.0 => self.out.push(Out::Clock(*h)),
            Effect::Clock(h) => self.clock += h,
            Effect::Teleport(m) => {
                if let Some(&(x, z, h)) = self.run.as_ref().and_then(|r| r.marks.get(m)) {
                    teleport(sim, x, z, h);
                    // (a new picture: whatever was waiting for him to look away can go out)
                    self.flush(sim);
                }
            }
            Effect::Put(c, m) => {
                self.call_in(sim, c);
                let cut = self.in_cut;
                if let Some(run) = self.run.as_mut() {
                    if let Some(&(x, z, _)) = run.marks.get(m) {
                        if let Some(a) = run.actors.iter_mut().find(|a| &a.cast == c) {
                            a.to = (x, z);
                            if let Some((hx, hz)) = sim.person(a.id).map(|h| (h.x, h.z)) {
                                // someone in view walks there, and is put there once out of
                                // sight (`sight.rs`); a cut scene frames its own puts
                                if !cut && (sim.in_sight(hx, hz, 1.0) || sim.in_sight(x, z, 1.0)) {
                                    run.puts.retain(|p| &p.0 != c);
                                    run.puts.push((c.clone(), x, z));
                                } else {
                                    // (the cut frames it: someone knocked down is up off
                                    // the floor, on the mark, for the scene to pose)
                                    sim.cue(Cue::Cast(a.id, CastCue::Put { x, z, h: None, on: if cut { Put::Up } else { Put::Slid } }));
                                }
                            }
                        }
                    }
                }
            }
            Effect::Park(v, m, bearing) => {
                if let (Some(vid), Some((x, z, _))) = (self.vehicle(v), self.mark(m)) {
                    sim.cue(Cue::Car(vid, CarCue::Park { x, z, h: wrap(PI - bearing.to_radians()) }));
                }
            }
            Effect::Board(v) => {
                if let Some(vid) = self.vehicle(v).filter(|vid| sim.car(*vid).is_some()) {
                    sim.cue(Cue::Him(HimCue::Aboard(vid)));
                    // (not walking anywhere now)
                    if let Some(run) = self.run.as_mut() {
                        run.actors.retain(|a| a.id != 0);
                    }
                }
            }
            Effect::Play(who) => {
                // PLAY-AS HOOK: the player is somebody else from now (or Ladjo again): best under
                // a fade or a dip, as Ladjo comes back where he was
                sim.cue(Cue::Him(HimCue::PlayAs(look_of(who))));
                if let Some(run) = self.run.as_mut() {
                    run.me = who.clone();
                    run.ladjo.cast = who.clone();
                    run.actors.retain(|a| a.id != 0);
                }
            }
            Effect::Lead(horse, m) => match self.mark(m) {
                Some((x, z, _)) if sim.cue(Cue::Horse(HorseCue::Lead { horse, to: (x, z) })).yes() => {}
                _ => self.errors.push(format!("lead: no {} to lead to {}", horse, m)),
            },
            Effect::Label(w, on, secs) => self.labels.push(Label { word: w.clone(), on: on.clone(), t: *secs }),
            Effect::Burn(on, secs, low) => {
                // BOXING HOOK: a trap burnt is a trap with a wheel off; a car is a wreck
                // (a trap is charred when the fire is out: `burn`)
                if let Some(vid) = self.vehicle(on).filter(|_| !*low) {
                    sim.cue(Cue::Car(vid, CarCue::Burnt));
                }
                if let Some(run) = self.run.as_mut() {
                    run.fires.retain(|f| &f.0 != on);
                    run.fires.push((on.clone(), *secs, 0.0, *low));
                }
            }
        }
    }

    /// BOXING HOOK: the flames and smoke of whatever is burning.
    fn burn(&mut self, sim: &mut Cued, dt: f32) {
        // a scene's camp fire and brazier are alight: small flames and pale smoke off them
        if let Some(run) = self.run.as_ref() {
            let tick = (self.time / 0.11).floor() != ((self.time - dt) / 0.11).floor();
            let (px, pz) = (sim.him().x, sim.him().z);
            let lit: Vec<(f32, f32, f32, bool)> = sim.props().iter().filter(|p| run.props.contains(&p.id) && (p.x - px).hypot(p.z - pz) < 80.0).filter_map(|p| match p.kind {
                crate::world::PropKind::Campfire => Some((p.x, p.z, 0.15, true)),
                crate::world::PropKind::Brazier => Some((p.x, p.z, 0.66, false)),
                _ => None,
            }).collect();
            if tick {
                for (x, z, up, big) in lit {
                    let y = ground_y(x, z) + up;
                    let a = self.time * 9.1;
                    // (a brazier's coals glow and smoke: a flame would stand a metre over it)
                    if big {
                        sim.cue(Cue::Show(Fx::Fire { p: crate::math::v3(x + a.sin() * 0.22, y, z + a.cos() * 0.22) }));
                    }
                    // (a thin smoke, now and then: a brazier's less than a fire's)
                    if (self.time / if big { 0.7 } else { 1.8 }).fract() < 0.1 {
                        sim.cue(Cue::Show(Fx::Smoke { p: crate::math::v3(x, y + if big { 1.0 } else { 0.5 }, z), dark: false }));
                    }
                }
            }
        }
        let Some(run) = self.run.as_mut() else { return };
        let mut fires = std::mem::take(&mut run.fires);
        for f in fires.iter_mut() {
            f.1 -= dt;
            f.2 -= dt;
            // a trap is charred once the flames have had it a while
            if f.1 < 140.0 {
                if let Some(v) = self.vehicle(&f.0) {
                    sim.cue(Cue::Car(v, CarCue::Charred));
                }
            }
            if f.2 > 0.0 {
                continue;
            }
            if f.3 {
                // a camp fire: small flames low in the hearth and a thread of pale wood smoke
                f.2 = 0.12;
                if let Some((x, z, _, _)) = self.subject(&**sim, &f.0) {
                    let y = ground_y(x, z);
                    let a = self.time * 5.1;
                    sim.cue(Cue::Show(Fx::Hearth { p: crate::math::v3(x + a.sin() * 0.25, y + 0.12, z + a.cos() * 0.22), k: 1.0 }));
                    if (self.time * 1.3).fract() < 0.16 {
                        sim.cue(Cue::Show(Fx::Smoke { p: crate::math::v3(x, y + 0.9, z), dark: false }));
                    }
                }
                continue;
            }
            f.2 = 0.09;
            // the cart burns, not the horse: the flames are behind the shafts
            let at = self.vehicle(&f.0).and_then(|v| sim.cars().iter().find(|c| c.id == v && c.kind == CarKind::Trap)).map(|c| {
                let (x, z) = c.local(0.0, -crate::sim::TRAP_AXLE_BACK);
                (x, z, c.h, 0.0)
            });
            if let Some((x, z, _, _)) = at.or_else(|| self.subject(&**sim, &f.0)) {
                // tongues of flame over the body (fx.rs makes them flames, and lights them), and
                // black smoke off the top, thinning as it burns down
                let y = ground_y(x, z);
                let left = (f.1 / 60.0).clamp(0.25, 1.0);
                for n in 0..3 {
                    let a = self.time * 7.3 + n as f32 * 2.1;
                    sim.cue(Cue::Show(Fx::Fire { p: crate::math::v3(x + a.sin() * 0.7, y + 0.55 + (a * 0.43).cos().abs() * 0.5 * left, z + a.cos() * 0.6) }));
                }
                if (self.time * 3.0).fract() < 0.5 {
                    sim.cue(Cue::Show(Fx::Smoke { p: crate::math::v3(x, y + 1.4, z), dark: true }));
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
    fn give_actor(&mut self, sim: &mut Cued, mut a: Actor) {
        if let Some(at) = sim.person(a.id).map(|h| (h.x, h.z)) {
            sim.cue(Cue::Cast(a.id, CastCue::Mine));
            a.to = at;
            a.speed = 0.0;
            if let Some(run) = self.run.as_mut() {
                a.face = Face::To(run.me.clone());
                run.actors.push(a);
            }
        }
    }

    /// A man a street fight is over for, back to the director, and done with Ladjo: one on the
    /// floor stays down a good while (whatever the scene says next is said over him), then gets
    /// up; and he, or one still on his feet, walks off from Ladjo the way that is clear, slowly,
    /// as a man who has had enough does. Not squared up to any more, and not facing up to him.
    fn send_off(&mut self, sim: &mut Cued, a: Actor) {
        let id = a.id;
        self.give_actor(sim, a);
        sim.cue(Cue::Fight(FightCue::Release(id)));
        let (px, pz) = (sim.him().x, sim.him().z);
        let Some((hx, hz)) = sim.person(id).map(|h| (h.x, h.z)) else { return };
        sim.cue(Cue::Cast(id, CastCue::StayDown(25.0)));
        let away = (hx - px).atan2(hz - pz);
        let world = sim.world();
        let clear = |ang: f32| {
            let mut d = 0.0;
            while d < 20.0 {
                let s = d + 1.0;
                if world.blocked(hx + ang.sin() * s, hz + ang.cos() * s, 0.35) {
                    break;
                }
                d = s;
            }
            d
        };
        let best = [0.0f32, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6].iter().map(|o| (away + o, clear(away + o))).fold((away, 0.0f32), |b, q| if q.1 > b.1 + 2.0 { q } else { b });
        if best.1 < 4.0 {
            return;
        }
        if let Some(a) = self.run.as_mut().and_then(|r| r.actors.iter_mut().find(|a| a.id == id)) {
            a.to = (hx + best.0.sin() * best.1, hz + best.0.cos() * best.1);
            a.speed = 1.1;
            a.face = Face::Bearing((PI - best.0).to_degrees());
        }
    }

    /// What a stage leaves behind when it is over (done, skipped or the scene stopped).
    fn leave_phase(&mut self, sim: &mut Cued, ph: Phase) {
        match ph {
            // (an action left half done, by `story skip`: what it leaves is left)
            Phase::Act(mut a) => self.act_finish(sim, &mut a),
            Phase::Fight { men, .. } => {
                for a in men {
                    self.send_off(sim, a);
                }
            }
            Phase::Bout { man, .. } => {
                sim.cue(Cue::Fight(FightCue::EndBout));
                sim.cue(Cue::Fight(FightCue::Release(man.id)));
                self.give_actor(sim, man);
            }
            Phase::Cut(_) => self.open_cut_set(sim),
            Phase::Chase { .. } => {
                sim.cue(Cue::Gang(GangCue::CallOff));
                if crate::jobs::on(&**sim).is_some_and(|j| j.kind == JobKind::Story) {
                    sim.cue(Cue::Job(JobCue::Cancel));
                }
            }
            Phase::Ride { mut driver, look, .. } => {
                // the driver gets down at her own door
                let car = crate::driven::car(&**sim).map(|d| d.0);
                sim.cue(Cue::Driver(DriverCue::End));
                if let Some(c) = car.and_then(|id| sim.car(id)) {
                    let d = crate::sim::door_local(c.kind, 1.0);
                    let (x, z) = c.local(d.0, d.1);
                    let hd = c.h;
                    driver.id = sim.cue(Cue::NewCast { kind: HKind::Ped, look, at: (x, z), heading: hd }).id();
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
    /// An ending written on after the braces (`{gry}s`) goes inside, on the word and its gloss
    /// alike: "grys (horses)", not "gry (horse)s".
    pub(crate) fn render_sub(&self, text: &str) -> String {
        let mut o = String::new();
        let segs = segments(text);
        let mut i = 0;
        while i < segs.len() {
            match &segs[i] {
                Seg::Text(t) => o.push_str(t),
                Seg::Word { id, english } => match story().word(id) {
                    Some(w) => {
                        let tail: String = match segs.get(i + 1) {
                            Some(Seg::Text(t)) => t.chars().take_while(|c| c.is_alphabetic()).collect(),
                            _ => String::new(),
                        };
                        let gloss = if self.st.known(id) { String::new() } else { english.clone().unwrap_or_else(|| w.meaning.clone()) };
                        let gloss = if gloss.is_empty() { gloss } else { format!("{}{}", gloss, tail) };
                        let _ = write!(o, "[[{}{}|{}]]", w.spelling, tail, gloss);
                        if let Some(Seg::Text(t)) = segs.get(i + 1) {
                            o.push_str(&t[tail.len()..]);
                            i += 1;
                        }
                    }
                    None => o.push_str(id),
                },
            }
            i += 1;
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

    // ------------------------------------------------------------------ the harness

    /// `story goto`: put the player (and what he is driving) at what the stage wants.
    pub fn goto(&mut self, sim: &mut Cued) {
        if self.run.is_none() {
            // (no scene on: where `story want` points, in the week before the fair)
            if let Some((x, z)) = self.days.want_at {
                let h = (x - sim.him().x).atan2(z - sim.him().z);
                teleport(sim, x, z, h);
            }
            return;
        }
        let Some(run) = self.run.as_ref() else { return };
        let sc = &story().scenes[run.sc];
        let Some(st) = sc.stages.get(run.stage) else { return };
        let to = match &st.verb {
            Verb::Go { mark, .. } | Verb::Drive { mark, .. } | Verb::Ride { mark, .. } | Verb::Fetch { mark, .. } | Verb::Deliver { mark, .. } | Verb::Chase { mark, .. } | Verb::Passenger { mark, .. } => self.mark(mark).map(|m| (m.0, m.1, 0.0)),
            Verb::Talk { cast, .. } => self.actor_pos(&**sim, cast).map(|p| (p.0, p.1, 2.2)),
            Verb::Follow { cast, .. } => self.actor_pos(&**sim, cast).map(|p| (p.0, p.1, 2.0)),
            Verb::Job { .. } => {
                sim.cue(Cue::Job(JobCue::Goto));
                None
            }
            _ => None,
        };
        let Some((x, z, off)) = to else { return };
        // stand a step short of a person, facing them
        let (px, pz) = (sim.him().x, sim.him().z);
        let (dx, dz) = (x - px, z - pz);
        let d = dx.hypot(dz).max(0.01);
        let (gx, gz) = if off > 0.0 { (x - dx / d * off, z - dz / d * off) } else { (x, z) };
        match sim.his_car().map(|c| c.id) {
            Some(id) => {
                sim.cue(Cue::Car(id, CarCue::Move { x: gx, z: gz }));
            }
            None => teleport(sim, gx, gz, dx.atan2(dz)),
        }
        sim.cue(Cue::Ground(gx, gz));
    }

    /// `story skip`: the current stage is done (its effects apply; a cut scene plays out).
    pub fn skip(&mut self, sim: &mut Cued) {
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
        if crate::jobs::on(&**sim).is_some_and(|j| j.kind == JobKind::Story) {
            sim.cue(Cue::Job(JobCue::Cancel));
        }
        let ph = std::mem::replace(&mut self.run.as_mut().unwrap().phase, Phase::Enter);
        let acting = matches!(ph, Phase::Act(_));
        self.leave_phase(sim, ph);
        // (its action never begun: what it leaves is left all the same)
        if !acting && st.act.is_some() {
            self.act_skipped(sim, st);
        }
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
    pub fn mount(&mut self, sim: &mut Cued, id: &str) {
        let Some(vid) = self.vehicle(id) else { return };
        let Some((x, z)) = sim.car(vid).map(|c| (c.x, c.z)) else { return };
        let h = sim.him().heading;
        teleport(sim, x + 1.0, z, h);
        sim.cue(Cue::Him(HimCue::Mount));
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
                    Phase::Approach { .. } => ("approach", String::new(), -1, String::new()),
                    Phase::Act(_) => ("act", String::new(), -1, String::new()),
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
        let days = self.days_snapshot() + &self.bed_snapshot();
        format!(
            ",\"story_scene\":\"{}\",\"story_stage\":{},\"story_stage_id\":\"{}\",\"story_n\":{},\
                \"story_mode\":\"{}\",\"story_cut\":\"{}\",\"story_shot\":{},\"story_line\":\"{}\",\
                \"story_text\":\"{}\",\"story_flags\":\"{}\",\"story_known\":\"{}\",\"story_words\":{},\
                \"story_done\":\"{}\",\"story_control\":{},\"story_errors\":{},\"story_mouth_px\":{:.1}{}",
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
            self.errors.len(),
            self.mouth_px,
            days
        )
    }

    /// Where the game is in the story, in words, for the title screen (first-ten.md FT4):
    /// `;sx=<scene title>|<the stage's objective>` in the save while a scene is on ("Out|Walk
    /// home to Whinney Garth"; the objective empty if the stage has none). Not read back by
    /// the game.
    pub fn save_note(&self) -> String {
        let Some(run) = self.run.as_ref() else { return String::new() };
        let sc = &story().scenes[run.sc];
        let clean = |s: &str| s.chars().filter(|c| !matches!(c, ';' | '=' | '|') && !c.is_control()).collect::<String>();
        // (the stage a reload begins again at, or the last before it with an objective: a cut
        // has none)
        let k = self.st.at.map_or(run.stage, |(k, _)| k).min(run.stage);
        let obj = sc.stages[..=k.min(sc.stages.len().saturating_sub(1))].iter().rev().map(|s| self.render_hud(&s.text)).find(|t| !t.is_empty()).unwrap_or_default();
        format!(";sx={}|{}", clean(&sc.title), clean(&obj))
    }

    /// What the page shows (letterbox, fade, titles, subtitles, choices, the objective, words
    /// over things, the wordbook) as JSON, or None when nothing has changed since last time.
    pub fn ui(&mut self, sim: &dyn Known) -> Option<String> {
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
                    title = c.title.as_ref().filter(|q| q.2 > c.t).map(|q| (q.0.clone(), q.1.clone(), q.3));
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
                // (the job's panel says it; a stage waiting to set its job up again says it here)
                Phase::Job { .. } | Phase::Approach { .. } | Phase::Chase { .. } if crate::jobs::on(sim).is_some() => obj.clear(),
                _ => {}
            }
        }
        // a regular's greeting at a board, said in passing (`days.rs`)
        let mut bark = false;
        if sub.is_none() && self.run.is_none() {
            if let Some(l) = self.bark_line() {
                let who = story().cast(&l.speaker);
                sub = Some(format!("{{\"who\":\"{}\",\"col\":\"{}\",\"narr\":false,\"text\":\"{}\"}}", esc(&who.map_or(l.speaker.clone(), |k| k.name.clone())), who.map_or("#ffffff", |k| k.colour.as_str()), esc(&self.render_sub(&l.text))));
                bark = true;
            }
        }
        // going down (in a scene or not) is behind a fade too (`Sim::down_fade`), and so is a
        // stage set up again (`chase_again`) and a dip to black (`dip.rs`)
        let fade = fade.max(sim.down_fade()).max(self.veil / VEIL).max(self.dip_fade());
        self.fade_shown = fade;
        let _ = write!(o, "\"on\":{},\"lb\":{},\"fade\":{:.2},\"obj\":\"{}\",\"book\":{}", self.run.is_some() || self.dip.is_some() || bark, lb, fade, esc(&obj), self.book);
        // the calendar of the week before the fair (`days.rs`)
        let _ = write!(o, ",\"day\":\"{}\"", esc(&self.day_text().unwrap_or_default()));
        if let Some((a, b, paper)) = title {
            let _ = write!(o, ",\"title\":[\"{}\",\"{}\"]", esc(&a), esc(&b));
            if paper {
                o.push_str(",\"paper\":1");
            }
        }
        if let Some(s) = sub {
            let _ = write!(o, ",\"sub\":{}", s);
        }
        if let Some(c) = choices {
            let _ = write!(o, ",\"ch\":[{}]", c);
        }
        // the story has the floor (a cut, a conversation or narration, talk on a ride), between
        // its lines as well: the page keeps the car radio quiet and its caption down
        if matches!(self.run.as_ref().map(|r| &r.phase), Some(Phase::Cut(_) | Phase::Talk(_) | Phase::Ride { talk: Some(_), .. })) {
            o.push_str(",\"staged\":1");
        }
        if self.control {
            o.push_str(",\"hint\":\"");
            o.push_str(match self.run.as_ref().map(|r| &r.phase) {
                Some(Phase::Cut(_) | Phase::Act(_)) => "SPACE SKIPS",
                Some(Phase::Talk(t)) if t.choosing.is_some() => "1-4 TO ANSWER",
                None if self.in_bed() => "SPACE SKIPS",
                _ => "F: NEXT",
            });
            o.push('"');
        }
        // words over things, in camera space like the job marker
        if !self.labels.is_empty() {
            o.push_str(",\"lab\":[");
            let f = (sim.shot().target - sim.shot().pos).normalize();
            let r = f.cross(&crate::math::v3(0.0, 1.0, 0.0)).normalize();
            let u = r.cross(&f);
            let mut first = true;
            for l in &self.labels {
                let Some((x, z, _, h)) = self.subject(sim, &l.on) else { continue };
                let Some(w) = story().word(&l.word) else { continue };
                let p = crate::math::v3(x, ground_y(x, z) + h + 1.2, z) - sim.shot().pos;
                let _ = write!(o, "{}[\"{}\",\"{}\",{:.2},{:.2},{:.2}]", if first { "" } else { "," }, esc(&w.spelling), esc(&w.meaning), p.dot(&r), p.dot(&u), p.dot(&f));
                first = false;
            }
            o.push(']');
            let _ = write!(o, ",\"fov\":{:.3}", sim.shot().fov);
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

/// PLAY-AS HOOK: the look the player has as a cast member (`None` for Ladjo, or anyone without
/// a model of their own: the checker allows only those who have one).
pub(crate) fn look_of(who: &str) -> Option<crate::look::CastId> {
    match story().cast(who).map(|k| &k.look) {
        Some(Look::Wears(l)) => l.cast(),
        _ => None,
    }
}

fn teleport(sim: &mut Cued, x: f32, z: f32, h: f32) {
    sim.cue(Cue::Him(HimCue::Teleport { x, z, h }));
}

/// The heading someone at `at` has when told to face something.
fn face_heading(run: &Run, sim: &dyn Known, f: &Face, at: (f32, f32), place: f32) -> f32 {
    let toward = |x: f32, z: f32| if (x - at.0).hypot(z - at.1) < 0.05 { place } else { (x - at.0).atan2(z - at.1) };
    match f {
        Face::Place => place,
        Face::Away => wrap(place + PI),
        Face::Bearing(b) => wrap(PI - b.to_radians()),
        Face::To(id) => {
            if *id == run.me {
                return toward(sim.him().x, sim.him().z);
            }
            if let Some(a) = run.actors.iter().find(|a| &a.cast == id) {
                if let Some(h) = sim.person(a.id) {
                    return toward(h.x, h.z);
                }
            }
            if let Some(v) = run.vehicles.iter().find(|v| &v.0 == id) {
                if let Some(c) = sim.car(v.1) {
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
// every staged walk looked at on the town as built (tests, and the story pipeline)
#[cfg(test)]
pub(crate) mod walks;
