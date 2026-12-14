//! Hand-to-hand fighting in the simulation: the player's fists (the default: a gun is something
//! he has to have found and drawn), squaring up to a man with a camera that holds the two of
//! them, punches that land, are blocked, slipped or miss, opponents who read his guard, tire
//! and take turns when there are several, knockdowns into the ragdoll and getting up, street
//! fights that draw a crowd and then the police, and fair fights for a purse in a ring of
//! onlookers with a referee's count. `boxing.rs` has the fighter's state, the moves and the
//! poses. Hooks in `sim.rs` are marked `BOXING HOOK`.
use crate::footing::{self, Asker, Hint};
use crate::boxing::aim::{Aim, Stood};
use crate::boxing::bottle;
use crate::boxing::buffer::Ask;
use crate::boxing::contact::{self, land_at, Landed, Quality, Side};
use crate::boxing::footwork::{self, Lunge};
use crate::compare::{self, Rule};
pub(crate) use crate::boxing::contact::Outcome;
#[cfg(test)]
use crate::boxing::contact::resolve;
use crate::boxing::mind::{self, Geom};
use crate::boxing::ring;
use crate::boxing::tells;
use crate::boxing::wear::{self, Worn};
use crate::boxing::weight;
use crate::boxing::tune::TUNE;
use crate::boxing::{Fighter, Hit, Move, Style, RISE};
use crate::ragdoll::fall;
use crate::sim::crowd::{Act, Spot, Stay};
use crate::math::{V3, v3};
use crate::sim::{Event, FightCue, Fighting, Floored, Fx, HKind, Human, Input, Kept, Known, Look, Mine, Phase, Prompt, Reply, Sim, Step, Use, Whom};
use crate::math::lerp_angle;
use crate::world::*;
use std::f32::consts::PI;
use std::fmt::Write as _;
use crate::grid::cell_of;
use crate::math::wrap_angle;

/// Somewhere a fair fight can be had: the Fair Field, the yard behind a pub.
pub struct Venue {
    pub(crate) name: String,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub fair: bool,
}

/// Radius of the ring the onlookers make.
pub const RING: f32 = 4.4;

/// How far from the man who put him down a man's hips end up at the least, metres.
const FALL_CLEAR: f32 = 1.45;
/// The fight camera in a crowd (the rule `crowdcam`): a man is in its way where its line passes
/// lower than this over the ground (the top of a tall man's head, and the lens's reach), and with
/// no heading clear it goes up by the least of these, metres, that clears one.
const CROWD_OVER: f32 = 2.2;
const CROWD_UP: [f32; 5] = [0.4, 0.8, 1.2, 1.6, 2.0];
/// ... and it is never nearer the middle of his head than this, metres, where going up by one of
/// those gives it the room (`Sim::head`).
const HEAD_ROOM: f32 = 1.4;

/// One frame of the hit-pause (at 60 a second, the fixed step's).
pub(crate) const HITSTOP_FRAME: f32 = 1.0 / 60.0;

/// Seconds of play without a fight after which the key strip is shown again (twenty minutes).
pub(crate) const KEYS_GAP: f32 = 1200.0;

/// The fair-fight venues: the Fair Field and the back of every pub, from the road network's
/// named places (nominal points: `Boxing::venue_spot` finds clear ground near each when it is
/// loaded).
pub fn venues() -> &'static Vec<Venue> {
    static V: std::sync::OnceLock<Vec<Venue>> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let n = crate::roads::net();
        let mut v = vec![];
        for (k, p) in n.layout.places.iter().enumerate() {
            match p.kind.as_str() {
                "fair" => v.push(Venue { name: p.name.clone(), x: p.x - 16.0, z: p.z + 14.0, fair: true }),
                "pub" => {
                    // out the back: away from the road its front looks at
                    let (_, face) = n.place_front(k);
                    v.push(Venue { name: format!("Behind {}", p.name), x: p.x - face[0] * 17.0, z: p.z - face[1] * 17.0, fair: false });
                }
                _ => {}
            }
        }
        v
    })
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BoutStage {
    /// The crowd comes round, the two men face each other.
    Gather,
    Round,
    /// A man is down and the referee is counting.
    Count,
    Won,
    Lost,
}

impl BoutStage {
    pub fn key(self) -> &'static str {
        match self {
            BoutStage::Gather => "gather",
            BoutStage::Round => "round",
            BoutStage::Count => "count",
            BoutStage::Won => "won",
            BoutStage::Lost => "lost",
        }
    }
}

pub struct Bout {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) place: String,
    pub(crate) stage: BoutStage,
    pub(crate) t: f32,
    pub(crate) opp: u32,
    pub(crate) referee: Mine<Human>,
    pub(crate) purse: i64,
    pub style: Style,
    pub(crate) name: &'static str,
    /// The count so far, in seconds, and whether it is the player on the floor.
    pub(crate) count: f32,
    pub(crate) player_down: bool,
    /// Seconds the player has been out of the ring.
    pub(crate) away: f32,
    /// Set up by a story scene: no purse of its own, and the scene reads the result.
    pub(crate) story: bool,
}

/// Somebody stood round a fight to watch it: the fight's own while he does (one drawn from the
/// street is taken on, one it sent for is brought in), with what he was doing before.
struct Watcher {
    man: Mine<Human>,
    old: Option<Stay>,
}

/// The fighting state: this file's own, kept with the world for it (`sim::Parts`; `of`, `with`).
pub struct Boxing {
    /// The player as a fighter.
    pub(crate) me: Fighter,
    /// Nothing in his hands: the fire button punches. False once he has drawn a gun.
    pub(crate) fists: bool,
    /// He has a gun on him (found one, or the harness gave it).
    pub(crate) has_gun: bool,
    /// Squared up to somebody, and to whom (`Human::id`).
    pub(crate) lock: bool,
    pub(crate) target: u32,
    lock_lost: f32,
    nolock: f32,
    /// Seconds his hands stay up after a punch thrown at nobody in particular.
    up_t: f32,
    /// The player's nudge of the fight camera round the pair, radians.
    pub(crate) orbit: f32,
    cam_k: f32,
    /// The fight camera's own heading (eased, so that it never jumps when the men change
    /// places), and the nudge a heavy blow gives it (metres, dying away).
    cam_yaw: f32,
    nudge: V3,
    /// The fight camera's own shake, which a blow adds to (`boxing/weight.rs`; the rule
    /// `weight`), and how the picture's hold on a clean blow is chosen (`box tune pause`).
    shake: weight::Shake,
    pub(crate) pause: weight::Pause,
    /// A story fight's set piece (`backdrop <mark>` in a scene): where the camera looks, so
    /// that what is there (the viaduct's lit town) is behind the far man.
    pub(crate) backdrop: Option<(f32, f32)>,
    /// The side of the two men the ring-side camera keeps to (`boxing/ring.rs`; the rule
    /// `ringcam`).
    ring_side: ring::Side,
    /// The most either man's place jumped in a step of this bout (`ring::Jumps`; the
    /// snapshot's `box_ring_jump`).
    pub(crate) ring_jumps: ring::Jumps,
    /// The last man whose punch landed clean on the player, and the seconds since (`mind.rs`:
    /// nobody else starts one on its heels).
    taken_by: (u32, f32),
    /// The hit-pause: seconds the picture holds on a blow that landed clean (2 to 4 frames;
    /// `App::frame` does not step the world while it lasts, in fixed-step mode a frame each).
    pub(crate) hitstop: f32,
    /// The key strip: the fights it has been shown in (saved), the seconds since his last
    /// fight (saved), whether this fight shows it, and the fight itself (squared up or in a
    /// fair fight) with how long since it ended.
    pub(crate) keys_shown: u32,
    pub(crate) gap: f32,
    keys_now: bool,
    fighting: bool,
    off_t: f32,
    bout_was: bool,
    /// Harness and tests: the player fights by himself (advances, jabs and crosses, blocks).
    pub(crate) auto: bool,
    auto_n: u32,
    auto_t: f32,
    /// The harness's fighter has punched himself out: he stands off with his guard up until he
    /// has his wind back.
    auto_rest: bool,
    /// Harness: what the player's punches are worth, as a factor.
    pub(crate) edge: f32,
    /// Opponents' punches whose moment came this step: (who, what).
    pub(crate) pending: Vec<(u32, Move)>,
    pub(crate) bout: Option<Bout>,
    /// How the last fair fight went: "won", "lost", "" (a story scene reads it).
    pub(crate) result: &'static str,
    pub(crate) wins: u32,
    pub(crate) losses: u32,
    /// Men the player has put on the floor, and punches landed and taken.
    pub(crate) kos: u32,
    pub(crate) landed: u32,
    pub(crate) taken: u32,
    /// Of those landed, how many glanced (the rule `glance`).
    pub(crate) glanced: u32,
    /// What last happened, for the harness: "jab:clean", "cross:blocked", "hook:slipped", "ko".
    pub(crate) last: String,
    /// A street fight: how long it has gone on, and whether somebody has rung the police.
    pub(crate) street_t: f32,
    pub(crate) called: bool,
    /// A street fight nobody comes to stand round and watch (`unwatched`).
    unwatched: bool,
    quiet: f32,
    action: f32,
    melted: bool,
    watchers: Vec<Watcher>,
    was_down: bool,
    fire_was: bool,
    alt_was: bool,
    toast_cd: f32,
    /// Clear ground found for each venue, once its cells are there.
    spots: std::collections::HashMap<usize, (f32, f32)>,
    /// Friends of a coward who have gone down: he sees it and loses heart.
    pub(crate) fallen: u32,
    /// Who is squared up, been hit, or fighting the player, by human id (`fighter`): asked by
    /// person, never walked.
    fighters: std::collections::BTreeMap<u32, Box<Fighter>>,
}

impl Boxing {
    /// Person `id` as a fighter, if they are one.
    pub(crate) fn fighter(&self, id: u32) -> Option<&Fighter> {
        self.fighters.get(&id).map(|f| &**f)
    }

    pub(crate) fn fighter_mut(&mut self, id: u32) -> Option<&mut Fighter> {
        self.fighters.get_mut(&id).map(|f| &mut **f)
    }

    /// Squared up to person `id`.
    fn lock_on(&mut self, id: u32) {
        self.lock = true;
        self.target = id;
    }

    /// Stands down, and does not square up again by himself for a few seconds.
    fn stand_down(&mut self) {
        self.lock = false;
        self.nolock = 3.0;
    }

    /// The fire and alt keys pressed this step (not held): the keys are `fire` and `alt` now.
    fn presses(&mut self, fire: bool, alt: bool) -> (bool, bool) {
        let p = (fire && !self.fire_was, alt && !self.alt_was);
        self.fire_was = fire;
        self.alt_was = alt;
        p
    }

    /// What he presses for while the picture is held on a blow (`Fists::input`): his fists'
    /// keys as `box_input` reads them, kept for the first step after.
    fn held_presses(&mut self, inp: &Input) {
        let (fire, alt) = self.presses(inp.fire, inp.alt);
        if !self.fists {
            return;
        }
        if let Some(mv) = punch_asked(inp, fire, alt, self.lock || self.me.up) {
            self.me.buf.press(Ask::Move(mv));
        }
        if let Some(kind) = slip_asked(inp, self.lock) {
            self.me.buf.press(Ask::Slip(kind));
        }
    }

    /// The harness's fighter has pressed for him: the keys count as let go.
    fn auto_pressed(&mut self) {
        self.fire_was = false;
        self.alt_was = false;
        self.auto_n += 1;
    }

    /// Somebody put down for good (`hostile`: one who was fighting him).
    fn ko(&mut self, hostile: bool) {
        self.kos += 1;
        self.last = "ko".into();
        if hostile {
            self.fallen += 1;
        }
    }

    /// The clocks run.
    fn clocks(&mut self, dt: f32) {
        self.toast_cd -= dt;
        self.nolock -= dt;
        self.up_t -= dt;
        self.action += dt;
        self.taken_by.1 = (self.taken_by.1 + dt).min(99.0);
    }

    /// The man he is squared up to is out of reach and nobody near to turn to: after a moment
    /// he stands down.
    fn losing_lock(&mut self, dt: f32) {
        self.lock_lost += dt;
        if self.lock_lost > 0.9 {
            self.lock = false;
            self.lock_lost = 0.0;
        }
    }

    /// A street fight going on: how long, and quiet no more. Says whether somebody has just rung
    /// the police (11 s in).
    fn street_on(&mut self, dt: f32) -> bool {
        self.street_t += dt;
        self.quiet = 0.0;
        if self.street_t > 11.0 && !self.called {
            self.called = true;
            return true;
        }
        false
    }

    /// A street fight nobody rings the police about, as if they had been rung already (the
    /// arcade egg's set piece, `eggs/arcade.rs`, says so every frame it is on).
    pub(crate) fn unreported(&mut self) {
        self.called = true;
    }

    /// A street fight nobody comes to stand round and watch, and those who have go back to what
    /// they were doing (the arcade egg's set piece, whose stage is kept clear, says so from the
    /// strike on). Until the street fight is over.
    pub(crate) fn unwatched(&mut self, sim: &mut Sim) {
        self.unwatched = true;
        self.watchers_release(sim);
    }

    /// The street fight over: nothing kept of it.
    fn street_over(&mut self) {
        self.street_t = 0.0;
        self.called = false;
        self.unwatched = false;
        self.melted = false;
        self.me.downs = 0;
        self.fallen = 0;
        // (and what it wore off him is his again: `boxing/wear.rs`)
        wear::rested(&mut self.me);
    }

    /// Quiet after a street fight: after 4 s it is over. Says whether it is now.
    fn street_quiet(&mut self, dt: f32) -> bool {
        self.quiet += dt;
        if self.quiet > 4.0 {
            self.street_over();
            return true;
        }
        false
    }

    /// The lads walk off as the police come: whether that is news.
    fn melt(&mut self) -> bool {
        if self.melted {
            return false;
        }
        self.melted = true;
        true
    }

    /// A fair fight begins, him fresh.
    fn begin_bout(&mut self, b: Bout) {
        self.me.downs = 0;
        self.me.daze = 0.0;
        wear::rested(&mut self.me);
        self.me.stamina = 1.0;
        self.me.guard = 1.0;
        self.result = "";
        self.fists = true;
        self.ring_jumps.clear();
        self.bout = Some(b);
    }

    /// A blow reached a man, going along (`dx`, `dz`), and came to `outcome`: the picture holds
    /// on a clean one for a frame or two (a jab two, a heavy three, one that puts a man down
    /// four; with the rule `weight`, `boxing/weight.rs`, as long as it was hard, and a frame on
    /// a guard), and a heavy one, or one that puts him down, knocks the fight camera a few
    /// centimetres along its way. Gives the frames held (0: none).
    fn impact(&mut self, mv: Move, outcome: Outcome, dx: f32, dz: f32) -> f32 {
        let t = &TUNE.pause;
        let (clean, down) = match outcome {
            Outcome::Clean { down, .. } => (true, down),
            _ => (false, false),
        };
        let frames = if compare::on(Rule::Weight) {
            weight::pause(outcome, mv, self.pause)
        } else if !clean {
            0.0
        } else if down {
            t.frames.2
        } else if mv.heavy() {
            t.frames.1
        } else {
            t.frames.0
        };
        if frames > 0.0 {
            let was = self.hitstop;
            self.hitstop = self.hitstop.max(frames * HITSTOP_FRAME);
            if compare::on(Rule::Weight) {
                // (the hold puts off the moment his hand is back, as he sees it: a press of his
                // is kept as much longer, `boxing/buffer.rs`)
                self.me.buf.hold(self.hitstop - was);
            }
        }
        if clean && (mv.heavy() || down) {
            let k = if down { t.nudge.1 } else { t.nudge.0 };
            self.nudge = v3(dx * k, t.nudge_y, dz * k);
        }
        frames
    }

    /// The key strip: shown through his first fight, and again after a long gap
    /// (`KEYS_GAP` of play without one), not every bout. A fight is from squaring up (or a
    /// fair fight's start) until six seconds after. Says whether a new fight showing it began
    /// (the save then has it).
    fn keys_clock(&mut self, dt: f32) -> bool {
        let now = self.lock || self.bout.is_some();
        // (a fair fight is a fight of its own, however soon after the last)
        let new_bout = self.bout.is_some() && !self.bout_was;
        self.bout_was = self.bout.is_some();
        let mut news = false;
        if now {
            if !self.fighting || new_bout {
                self.fighting = true;
                if self.off_t > 6.0 || new_bout {
                    self.keys_now = self.keys_shown == 0 || self.gap > KEYS_GAP;
                    if self.keys_now {
                        self.keys_shown += 1;
                        news = true;
                    }
                }
            }
            self.off_t = 0.0;
            self.gap = 0.0;
        } else {
            self.fighting = false;
            self.off_t += dt;
            self.gap = (self.gap + dt).min(1.0e7);
            if self.off_t > 6.0 {
                self.keys_now = false;
            }
        }
        news
    }

    /// Takes person `id`'s fighting state away, to be put back with `set_fighter`.
    pub(crate) fn take_fighter(&mut self, id: u32) -> Option<Box<Fighter>> {
        self.fighters.remove(&id)
    }

    pub(crate) fn set_fighter(&mut self, id: u32, f: Option<Box<Fighter>>) {
        match f {
            Some(f) => {
                self.fighters.insert(id, f);
            }
            None => {
                self.fighters.remove(&id);
            }
        }
    }
}

impl Default for Boxing {
    fn default() -> Self {
        Boxing {
            me: Fighter::new(Style::Ladjo),
            fists: true,
            has_gun: false,
            lock: false,
            target: 0,
            lock_lost: 0.0,
            nolock: 0.0,
            up_t: 0.0,
            orbit: 0.0,
            cam_k: 0.0,
            cam_yaw: 0.0,
            nudge: v3(0.0, 0.0, 0.0),
            shake: weight::Shake::default(),
            pause: weight::Pause::default(),
            backdrop: None,
            ring_side: ring::Side::default(),
            ring_jumps: ring::Jumps::default(),
            taken_by: (0, 99.0),
            hitstop: 0.0,
            keys_shown: 0,
            gap: 0.0,
            keys_now: false,
            fighting: false,
            off_t: 9.0,
            bout_was: false,
            auto: false,
            auto_n: 0,
            auto_t: 0.0,
            auto_rest: false,
            edge: 1.0,
            pending: vec![],
            bout: None,
            result: "",
            wins: 0,
            losses: 0,
            kos: 0,
            landed: 0,
            taken: 0,
            glanced: 0,
            last: String::new(),
            street_t: 0.0,
            called: false,
            unwatched: false,
            quiet: 0.0,
            action: 9.0,
            melted: false,
            watchers: vec![],
            was_down: false,
            fire_was: false,
            alt_was: false,
            toast_cd: 0.0,
            spots: Default::default(),
            fallen: 0,
            fighters: Default::default(),
        }
    }
}

/// The men on the bill at a fair fight, easiest first: style, name, purse.
const BILL: [(Style, &str, i64); 4] = [(Style::Coward, "Dobber", 15), (Style::Brawler, "Micky Raw", 30), (Style::Boxer, "The Clerk", 50), (Style::BigLad, "Big Eck", 80)];

/// What a scene asks of the fights (`sim::FightCue`: the simulation hands it on,
/// `app::systems`).
pub(crate) fn cue(s: &mut Sim, c: FightCue) -> Reply {
    with(s, |b, s| match c {
        FightCue::Bout { man, at, place, style, name, again } => {
            if again {
                b.me.daze = 0.0;
            }
            b.bout_with(s, man, at.0, at.1, place, style, name);
        }
        FightCue::EndBout => b.end_bout(s),
        FightCue::Hostile { man, style, name } => {
            let his = b.make_hostile(s, man, style, name);
            if let Some(f) = b.fighter_mut(man) {
                f.story = true;
            }
            if let Some(his) = his {
                if let Some(h) = s.mine(his) {
                    h.actor = false;
                }
                let mut perf = crate::gesture::Perform::default();
                perf.face = crate::face::EXPRESSIONS.iter().position(|e| *e == "angry").unwrap_or(0) as u8;
                s.acting.set_perf(man, perf);
            }
        }
        FightCue::Fists { backdrop } => {
            b.me.downs = 0;
            b.fists = true;
            b.backdrop = backdrop;
        }
        FightCue::NoBackdrop => b.backdrop = None,
        FightCue::Again(men) => {
            for &id in men {
                if let Some(f) = s.people().iter().find(|h| h.id == id).and_then(|h| b.fighter_mut(h.id)) {
                    if !f.out {
                        f.leave = false;
                        f.hostile = true;
                        f.calm = 0.0;
                    }
                }
            }
            b.me.downs = 0;
        }
        FightCue::Release(id) => b.boxing_release(id),
    });
    Reply::Done
}

/// BOXING's systems in the step (`app::systems::STEPS`): punches landing, turns, fair fights; the
/// camera holding the two of them when squared up.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| with(s, |b, s| b.update_boxing(s, dt))), (Phase::Camera, |s, inp, dt| with(s, |b, s| b.box_camera(s, inp, dt)))];
/// BOXING's prompt (`app::systems::PROMPTS`): a fight to be had.
pub(crate) const PROMPTS: &[Prompt] = &[|s| with(s, |b, s| b.box_prompt(s))];
/// BOXING's use of the key (`app::systems::USES`): F at a fair-fight venue.
pub(crate) const USES: &[Use] = &[|s| with(s, |b, s| b.box_use(s))];
/// What a save keeps of the fights (`app::systems::KEPT`): his fair fights won and lost, the
/// fights he has been shown the key strip in, and how long since his last fight.
pub(crate) const KEPT_WON: Kept = Kept { key: "bw", save: |s| Some(of(s).wins.to_string()), load: |s, v| mine(s).wins = v.parse().unwrap_or(0) };
pub(crate) const KEPT_LOST: Kept = Kept { key: "bl", save: |s| Some(of(s).losses.to_string()), load: |s, v| mine(s).losses = v.parse().unwrap_or(0) };
pub(crate) const KEPT_KEYS: Kept = Kept { key: "bk", save: |s| Some(of(s).keys_shown.to_string()), load: |s, v| mine(s).keys_shown = v.parse().unwrap_or(0) };
pub(crate) const KEPT_GAP: Kept = Kept { key: "bg", save: |s| Some(format!("{:.0}", of(s).gap)), load: |s, v| mine(s).gap = v.parse().unwrap_or(0.0) };

/// The fights, to read (nothing has happened yet: as a game starts).
pub(crate) fn of(s: &dyn Known) -> &Boxing {
    static EMPTY: std::sync::OnceLock<Boxing> = std::sync::OnceLock::new();
    s.parts().get::<Boxing>().unwrap_or_else(|| EMPTY.get_or_init(Boxing::default))
}

/// To write what is a plain fact of them (a fighter's mark, his hands empty, the picture's
/// hold): this file's, other features' and the tests'.
pub(crate) fn mine(s: &mut Sim) -> &mut Boxing {
    s.parts.own()
}

/// Bare hands only: nothing to shoot with on him, in his hands or to be drawn, and his fists
/// his to use (a job that starts him with nothing: the warehouse).
pub(crate) fn bare_hands(s: &mut Sim) {
    let b = mine(s);
    b.fists = true;
    b.has_gun = false;
    s.disarm();
}

/// Taken out for as long as `f` works on them beside the simulation, and put back: how
/// anything of the fights that moves people is done (`with(s, |b, s| b.make_hostile(s, ..))`).
pub(crate) fn with<R>(s: &mut Sim, f: impl FnOnce(&mut Boxing, &mut Sim) -> R) -> R {
    let mut b = s.parts.lend::<Boxing>();
    let r = f(&mut b, s);
    s.parts.back(b);
    r
}

/// What the simulation says that the fights go by (`app::systems::HEARS`): a scene has
/// taken somebody back (he is no fighter now), and squared up he rolled or ducked (a slip).
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    match *ev {
        Event::CastTaken(id) => mine(s).set_fighter(id, None),
        Event::Slipped(kind) => {
            mine(s).me.evade(kind);
        }
        _ => {}
    }
}

/// The fights as the step asks for them in its middle (`sim::Fighting`, `app::systems`).
pub(crate) struct Hands;

/// His keys pressed for him while the harness or a test lets him fight by himself (`box
/// auto`; `app::systems::KEYS`).
pub(crate) fn keys(s: &mut Sim, inp: &Input) -> Input {
    with(s, |b, s| b.box_auto(s, inp))
}

impl Fighting for Hands {
    fn hands(&self, s: &mut Sim, inp: &Input, dt: f32) -> bool {
        with(s, |b, s| {
            b.box_weapon_keys(s, inp);
            let fists = b.box_input(s, inp, dt);
            b.lunge_his(s, dt);
            fists
        })
    }
    fn frame(&self, s: &Sim) -> Option<f32> {
        of(s).box_frame(s)
    }
    fn top(&self, s: &Sim, sp: f32, sprint: bool) -> f32 {
        of(s).box_speed(sp, sprint)
    }
    fn edge(&self, s: &Sim, v: (f32, f32)) -> (f32, f32) {
        of(s).box_edge(s, v)
    }
    fn gun(&self, s: &mut Sim) -> bool {
        !std::mem::replace(&mut mine(s).has_gun, true)
    }
    fn moves(&self, s: &mut Sim, h: &mut Human, dt: f32) -> bool {
        of(s).fighter(h.id).is_some() && with(s, |b, s| b.fighter_update(s, h, dt))
    }
}

impl Boxing {
    /// Says something from in here to whoever the simulation tells (`Sim::tell`), with the
    /// fights put back for as long as they hear it and taken out again after: Mallone's lot,
    /// told one of theirs is down, count who of them is still standing.
    fn tell(&mut self, sim: &mut Sim, ev: Event) {
        sim.parts.back(Box::new(std::mem::take(self)));
        sim.tell(ev);
        *self = *sim.parts.lend::<Boxing>();
    }

    // ------------------------------------------------------------------ the player's hands

    fn on_foot(&self, sim: &Sim) -> bool {
        sim.him().car.is_none() && !sim.him().down && !sim.him().dead && !sim.him().boarding
    }

    fn human_index(&self, sim: &Sim, id: u32) -> Option<usize> {
        if id == 0 {
            return None;
        }
        sim.people().iter().position(|h| h.id == id)
    }

    /// The man he is squared up to, if that still means anything: (index, x, z).
    fn box_target(&self, sim: &Sim) -> Option<(usize, f32, f32)> {
        if !self.lock {
            return None;
        }
        let i = self.human_index(sim, self.target)?;
        let h = &sim.people()[i];
        Some((i, h.x, h.z))
    }

    /// BOXING HOOK (`update_player`): squared up, he moves in the frame of the man in front of
    /// him (forward is towards him), not the camera's.
    pub(crate) fn box_frame(&self, sim: &Sim) -> Option<f32> {
        let (_, x, z) = self.box_target(sim)?;
        if !self.on_foot(sim) {
            return None;
        }
        Some((x - sim.him().x).atan2(z - sim.him().z))
    }

    /// BOXING HOOK: how fast he moves with his hands up (rocked or getting up: not at all).
    pub(crate) fn box_speed(&self, sp: f32, sprint: bool) -> f32 {
        let me = &self.me;
        if me.stagger > 0.0 || me.stumble > 0.0 || me.rise > 0.3 {
            return 0.0;
        }
        if me.mv.is_some() {
            return sp.min(1.1);
        }
        if self.lock {
            return if me.block { 1.5 } else if sprint { 3.3 } else { 2.5 };
        }
        sp
    }

    /// BOXING HOOK: in a fair fight's round the ring's edge holds him: of his velocity `v`, what
    /// he may have where he stands (`ring::edge`; the rule `ring`).
    pub(crate) fn box_edge(&self, sim: &Sim, v: (f32, f32)) -> (f32, f32) {
        match self.bout.as_ref().filter(|b| b.stage == BoutStage::Round && compare::on(Rule::Ring)) {
            Some(b) => ring::edge((sim.him().x, sim.him().z), (b.x, b.z), ring::LINE, v),
            None => v,
        }
    }

    /// BOXING HOOK: the number keys and the wheel draw a gun only if he has one; G puts it away.
    pub(crate) fn box_weapon_keys(&mut self, sim: &mut Sim, inp: &Input) {
        if inp.holster {
            self.fists = true;
        }
        if inp.weapon.is_some() || inp.wheel != 0 {
            if self.has_gun {
                self.fists = false;
            } else if self.toast_cd <= 0.0 {
                self.toast_cd = 4.0;
                sim.show(Fx::Toast("NO GUN ON YOU. FISTS".into()));
            }
        }
    }

    /// BOXING HOOK: tests and the harness let the player fight by himself. He walks in on the
    /// nearest man who is after him, throws jab, cross, jab, hook, body, and gets his guard up
    /// for most of what he sees coming; punched out, he stands off until he has his wind back.
    pub(crate) fn box_auto(&mut self, sim: &mut Sim, inp: &Input) -> Input {
        let mut o = *inp;
        if !self.auto || !self.on_foot(sim) {
            return o;
        }
        let (px, pz) = (sim.him().x, sim.him().z);
        // (the men a story scene set on him first: the fight it waits on; then the nearest)
        let story = |id: u32| self.fighter(id).is_some_and(|f| f.story);
        let near = sim.people().iter().filter(|h| h.rag.is_none() && !h.dead && self.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave))
            .map(|h| (h.id, (h.x - px).hypot(h.z - pz), self.fighter(h.id).map(|f| (f.mv.is_some() && !f.mv_done, f.token)).unwrap()))
            .filter(|q| q.1 < 12.0).min_by(|a, b| (a.1 - if story(a.0) { 8.0 } else { 0.0 }).total_cmp(&(b.1 - if story(b.0) { 8.0 } else { 0.0 })));
        let Some((id, d, (coming, _))) = near else { return o };
        if !self.lock || self.target != id {
            self.lock_on(id);
        }
        let hold = self.bout.as_ref().is_some_and(|b| b.stage != BoutStage::Round);
        // punched out, he gets his wind back before he goes in again, as a man would: throwing
        // whenever he had a breath left kept him tired, every blow at six tenths, and a brawler
        // who had been down once was never put down again (story-05's fight running on for good)
        let wind = self.me.stamina;
        if wind < crate::boxing::TIRED {
            self.auto_rest = true;
        } else if wind > 0.6 {
            self.auto_rest = false;
        }
        let rest = self.auto_rest;
        o.fwd = if rest {
            if d < 2.2 { -1.0 } else if d > 3.0 { 1.0 } else { 0.0 }
        } else if d > 1.18 {
            1.0
        } else if d < 0.9 {
            -1.0
        } else {
            0.0
        };
        o.strafe = 0.0;
        // (knocked through the ring's line, back in toward the middle first: the rule `ring`)
        if let Some(way) = self.auto_back_in(sim, id) {
            (o.fwd, o.strafe) = way;
        }
        o.sprint = false;
        o.jump = false;
        o.fire = false;
        o.alt = false;
        if hold {
            o.fwd = 0.0;
            return o;
        }
        self.auto_t += 1.0;
        let guard = coming && d < 1.5 && (sim.time * 7.0) as i32 % 4 != 0;
        if guard {
            o.jump = true;
        } else if d < 1.3 && !rest && self.me.free() {
            // a press is an edge: the latch in `box_input` sees it come and go
            match self.auto_n % 5 {
                0 | 2 => o.fire = true,
                1 => o.alt = true,
                3 => {
                    o.fire = true;
                    o.sprint = true;
                }
                _ => {
                    o.alt = true;
                    o.sprint = true;
                }
            }
            self.auto_pressed();
        }
        o
    }

    /// `box auto` in a fair fight's round with the rule `ring`, the player past the ring's line:
    /// the keys (forward, strafe) that walk him to the middle, squared up to the man `id`.
    fn auto_back_in(&self, sim: &Sim, id: u32) -> Option<(f32, f32)> {
        let b = self.bout.as_ref().filter(|b| b.stage == BoutStage::Round && compare::on(Rule::Ring))?;
        let (p, h) = (sim.him(), sim.person(id)?);
        let (mx, mz) = (b.x - p.x, b.z - p.z);
        let m = mx.hypot(mz);
        if m <= ring::LINE {
            return None;
        }
        // (his keys' frame: forward toward the man, strafe to his right, as `sim/moves.rs` reads them)
        let fy = (h.x - p.x).atan2(h.z - p.z);
        let (sy, cy) = (fy.sin(), fy.cos());
        Some(((mx * sy + mz * cy) / m, (-mx * cy + mz * sy) / m))
    }

    /// BOXING HOOK (`update_player`, on foot or not): what the keys ask of his hands. Returns
    /// true when the fire button is his fists' and not a gun's.
    pub(crate) fn box_input(&mut self, sim: &mut Sim, inp: &Input, dt: f32) -> bool {
        let fists = self.fists;
        let (fire, alt) = self.presses(inp.fire, inp.alt);
        if !self.on_foot(sim) {
            self.me.buf.clear();
            return fists;
        }
        // The fight keys are only the fight's while his hands are up (squared up, just thrown a
        // punch, or somebody is coming for him): otherwise Q, V and Space are the moveset's.
        let (px, pz) = (sim.him().x, sim.him().z);
        let threatened = sim.people().iter().any(|h| h.rag.is_none() && self.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave) && (h.x - px).hypot(h.z - pz) < 9.0);
        let hands_up = self.lock || self.me.up || threatened;
        // Q: square up to the nearest man in front, or stand down
        if inp.lock && hands_up {
            if self.lock {
                self.stand_down();
            } else if let Some(id) = self.box_pick(sim, 9.0) {
                self.lock_on(id);
                self.fists = true;
                self.orbit = 0.0;
            }
        }
        if !self.fists {
            self.me.buf.clear();
            return false;
        }
        let me = &mut self.me;
        me.block = inp.jump && self.lock && me.mv.is_none() && me.stagger <= 0.0 && me.stumble <= 0.0 && me.broken <= 0.0;
        let want = punch_asked(inp, fire, alt, hands_up);
        if compare::on(Rule::Buffer) {
            // a press is remembered (`boxing/buffer.rs`): the last of this step's is what he
            // wants, and it is done on the first step he is free (this one, if he is)
            if let Some(mv) = want {
                me.buf.press(Ask::Move(mv));
            }
            if let Some(kind) = slip_asked(inp, self.lock) {
                me.buf.press(Ask::Slip(kind));
            }
            let free = me.free();
            match me.buf.take(free, dt) {
                Some(Ask::Slip(kind)) => {
                    me.evade(kind);
                }
                Some(Ask::Move(mv)) => {
                    if me.throw(mv) {
                        self.punch_begun(sim, mv);
                    }
                }
                None => {}
            }
            return true;
        }
        if let Some(kind) = slip_asked(inp, self.lock) {
            me.evade(kind);
        }
        if let Some(mv) = want {
            if !me.throw(mv) {
                // asked for while the last hand was still coming back: it follows on
                if me.mv.is_some_and(|m| me.mv_t > m.spec().hit) {
                    me.queue = Some(mv);
                }
            } else {
                self.punch_begun(sim, mv);
            }
        }
        true
    }

    /// He has started a punch or a shove at a press: his hands stay up after it, and he
    /// steps in behind a punch.
    fn punch_begun(&mut self, sim: &mut Sim, mv: Move) {
        self.up_t = 2.2;
        // a step in behind the punch (with the rule `lunge` one to the man: `lunge_his`)
        if mv != Move::Shove && !compare::on(Rule::Lunge) {
            let h = sim.him().heading;
            sim.shove(Whom::Him, h.sin() * 1.3, h.cos() * 1.3);
        }
    }

    /// His step in behind the punch in hand (the rule `lunge`, `boxing/footwork.rs`): worked out
    /// once for a punch just started, at the man it is thrown at, and spent a step at a time as
    /// a knock along the way he faces.
    fn lunge_his(&mut self, sim: &mut Sim, dt: f32) {
        if !compare::on(Rule::Lunge) || !self.on_foot(sim) {
            self.me.lunge = Lunge::default();
            return;
        }
        // (the man it is thrown at: in front of him and in reach of a step, or not far past it)
        let p = sim.him();
        let d = self.me.mv.and_then(|mv| man_in_front(self, sim, footwork::reach(mv) - TUNE.reach.slack + TUNE.lunge.most + TUNE.lunge.past)).map(|i| (sim.people()[i].x - p.x).hypot(sim.people()[i].z - p.z));
        if Lunge::due(&self.me) {
            Lunge::begin(&mut self.me, d);
        }
        let v = Lunge::speed(&mut self.me, d, dt);
        let k = self.me.lunge.knock(v, dt);
        if k != 0.0 {
            let h = sim.him().heading;
            sim.shove(Whom::Him, h.sin() * k, h.cos() * k);
        }
    }

    /// The man to square up to: the nearest who is after him, else the nearest in front.
    fn box_pick(&self, sim: &Sim, r: f32) -> Option<u32> {
        let (px, pz, ph) = (sim.him().x, sim.him().z, sim.him().heading);
        let mut best: Option<(u32, f32)> = None;
        for h in sim.people() {
            if h.dead || h.rag.is_some() {
                continue;
            }
            let d = (h.x - px).hypot(h.z - pz);
            if d > r {
                continue;
            }
            let hostile = self.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave);
            let off = wrap_angle((h.x - px).atan2(h.z - pz) - ph).abs();
            if !hostile && (off > 0.9 || d > 4.0) {
                continue;
            }
            let score = d + off * 1.5 - if hostile { 6.0 } else { 0.0 };
            if best.map_or(true, |b| score < b.1) {
                best = Some((h.id, score));
            }
        }
        best.map(|b| b.0)
    }

    // ------------------------------------------------------------------ punches landing
    // (`punch_lands`, below the simulation's part)

    /// Puts a man on the floor: the ragdoll takes him, he stays there a while, and whether he
    /// gets up to fight on depends on who he is and how often he has been down. He is not hurt
    /// in his health: fists never kill.
    pub(crate) fn knock_down(&mut self, sim: &mut Sim, i: usize, dx: f32, dz: f32) {
        let Some(mut f) = self.take_fighter(sim.people()[i].id) else { return };
        // in a fair fight a man gets up to box on as often as he has it in him (and once more);
        // a story's man, who came for him on purpose, once if he has it in him at all; in the
        // street most stay down the first time
        let ups = if f.bout { f.style.spec().ups + 1 } else if f.story { f.style.spec().ups.min(1) } else { f.style.spec().ups.saturating_sub(1) };
        f.downs += 1;
        f.daze = 0.5;
        wear::wear(&mut f, Worn::Down);
        f.mv = None;
        // (the fall sets his knock afresh: his step's part of it is gone)
        f.lunge = Lunge::default();
        f.queue = None;
        f.buf.clear();
        f.token = false;
        f.block = false;
        f.stagger = 0.0;
        f.stumble = 0.0;
        f.cower = 0.0;
        f.step_t = 9.0;
        let fell = fall_kind(&f);
        f.fell = Some(fell);
        let stays = f.downs > ups;
        let secs = if stays { sim.rngs.fight.range(14.0, 22.0) } else { sim.rngs.fight.range(5.2, 7.2) };
        if stays {
            f.out = true;
        }
        let (gang, hostile) = (f.gang, f.hostile);
        self.set_fighter(sim.people()[i].id, Some(f));
        // (down the way the blow sent him, as a pose: `ragdoll/fall.rs`)
        let (id, x, z) = (sim.people()[i].id, sim.people()[i].x, sim.people()[i].z);
        let (px, pz) = (sim.him().x, sim.him().z);
        sim.floor(Whom::Man(id), Floored { way: (dx, dz), secs, fell, clear: FALL_CLEAR - (x - px).hypot(z - pz) });
        sim.snd("thud", x, z, 1.0);
        self.ko(hostile);
        if gang && stays {
            self.tell(sim, Event::ManDown(i));
        }
        if let Some(b) = self.bout.as_mut() {
            if b.opp == sim.people()[i].id && b.stage == BoutStage::Round {
                b.stage = BoutStage::Count;
                b.count = 0.0;
                b.player_down = false;
            }
        }
    }

    /// The player goes down. In a fair fight he is counted over; in the street the lads have
    /// their say and, the second time, leave him there and go through his pockets. He gets up.
    fn player_down(&mut self, sim: &mut Sim, dx: f32, dz: f32, from: f32) {
        let b = &mut *self;
        b.me.downs += 1;
        b.me.daze = 0.45;
        wear::wear(&mut b.me, Worn::Down);
        b.me.mv = None;
        b.me.lunge = Lunge::default();
        b.me.queue = None;
        b.me.buf.clear();
        b.me.block = false;
        b.me.stagger = 0.0;
        b.me.stumble = 0.0;
        b.me.step_t = 9.0;
        b.me.react_dir = local_dir(dx, dz, sim.him().heading);
        let fell = fall_kind(&b.me);
        b.me.fell = Some(fell);
        let downs = b.me.downs;
        let mut secs = 3.8;
        let mut robbed = false;
        let mut nicked = false;
        match b.bout.as_mut().filter(|q| q.stage == BoutStage::Round) {
            Some(q) => {
                q.stage = BoutStage::Count;
                q.count = 0.0;
                q.player_down = true;
                secs = if downs >= 3 { 12.5 } else { 4.4 };
            }
            // (the police do not go through his pockets: put down by an officer, he is nicked)
            None => {
                nicked = self.fighter(self.taken_by.0).is_some_and(|f| f.law);
                robbed = downs >= 2 && !nicked;
            }
        }
        sim.floor(Whom::Him, Floored { way: (dx, dz), secs, fell, clear: FALL_CLEAR - from });
        if nicked {
            sim.floored_by_the_police();
        }
        sim.show(Fx::Sound { name: "thud", vol: 1.0 });
        if robbed {
            let took = (sim.him().cash / 10).clamp(0, 60);
            sim.pay(-took);
            self.me.downs = 0;
            for h in sim.people().iter() {
                if let Some(f) = self.fighter_mut(h.id).filter(|f| f.hostile && !f.bout) {
                    f.leave = true;
                }
            }
            sim.show(Fx::Toast(if took > 0 { format!("THEY LEFT YOU ON THE FLOOR AND WENT THROUGH YOUR POCKETS: -\u{a3}{}", took) } else { "THEY LEFT YOU ON THE FLOOR".into() }));
            self.tell(sim, Event::LeftOnFloor);
        }
    }

    // ------------------------------------------------------------------ an opponent's head

    /// BOXING HOOK (`step`, in place of a person's usual behaviour): one step of somebody with
    /// a fighter's state. Returns false when he is not in a fight just now (hit and running,
    /// beaten, the police): his ordinary behaviour carries on.
    pub(crate) fn fighter_update(&mut self, sim: &mut Sim, h: &mut Human, dt: f32) -> bool {
        let Some(mut f) = self.take_fighter(h.id) else { return false };
        let stepped = f.step_t;
        if let Some(mv) = f.tick(dt) {
            if f.hostile {
                self.pending.push((h.id, mv));
            }
        }
        // (a foot stepped back from a blow is heard: the rule `tells`)
        if let Some(v) = tells::scuff(&f, stepped) {
            sim.snd("scuff", h.x, h.z, v);
        }
        let (px, pz) = (sim.him().x, sim.him().z);
        let (dx, dz) = (px - h.x, pz - h.z);
        let d = dx.hypot(dz).max(0.01);
        if !f.hostile || f.out || f.leave {
            return self.fighter_stood_down(sim, h, f, (dx, dz, d), dt);
        }
        h.panic = 0.0;
        let face = dx.atan2(dz);
        let st = f.style.spec();
        let me = &self.me;
        if me.block {
            f.saw_block = 2.0;
        }
        if me.slip != 0 {
            f.saw_slip = 3.0;
        }
        let bout = self.bout.as_ref().filter(|_| f.bout).map(|b| (b.x, b.z, b.stage));
        let hold = sim.him().down || sim.him().dead || sim.him().car.is_some() || bout.is_some_and(|b| b.2 != BoutStage::Round);
        f.up = d < 14.0;
        f.block_t = (f.block_t - dt).max(0.0);
        f.held = (f.held - dt).max(0.0);
        let (mut vx, mut vz) = (0.0f32, 0.0f32);
        let (ux, uz) = (dx / d, dz / d);
        // the punch coming at him, taken in as a man takes it in (the rule `react`,
        // `boxing/mind.rs`): he sees it whatever he is doing, rocked on his heels by the last
        // one too, and answers it when he can
        if f.token && !hold && compare::on(Rule::React) {
            let geom = self.geom(sim, h, d);
            mind::watch(&mut f, &self.me, &mut sim.rngs.fight, &geom, dt);
        }
        if f.stagger > 0.0 || f.stumble > 0.0 || f.rise > 0.25 {
            f.block = false;
        } else if f.held > 0.0 {
            // the harness has him stand where it put him (`box foe near <s> <d>`)
            f.block = f.block_t > 0.0;
        } else if hold {
            // he waits: a step back from a man on the floor
            f.block = false;
            f.mv = None;
            let want = 3.0;
            if d < want - 0.4 {
                (vx, vz) = (-ux * 1.4, -uz * 1.4);
            } else if d > want + 1.2 && bout.is_none() && (sim.him().car.is_none() || f.gang) {
                // (Mallone's lads walk up to the car he is sat in: they mean to have him out)
                let (wx, wz) = Sim::steer_clear(sim.world(), h, ux, uz, dt);
                (vx, vz) = (wx * 1.6, wz * 1.6);
            }
        } else if !f.token {
            // not his turn: he keeps his place in the circle, guard up when the player is near
            f.block = d < 1.9;
            f.angle += f.drift * dt;
            let r = 3.1;
            let (tx, tz) = (px + f.angle.sin() * r, pz + f.angle.cos() * r);
            let (ex, ez) = (tx - h.x, tz - h.z);
            let e = ex.hypot(ez);
            if e > 0.3 {
                let sp = if e > 5.0 { 3.7 } else { (st.speed * 0.85).min(e * 2.0) };
                // (round whatever stands between him and his place, not into it)
                let (wx, wz) = if e > 1.0 { Sim::steer_clear(sim.world(), h, ex / e, ez / e, dt) } else { (ex / e, ez / e) };
                (vx, vz) = (wx * sp, wz * sp);
            }
        } else {
            (vx, vz) = self.fighter_turn(sim, h, &mut f, (dx, dz, d), dt);
            // (the breath out as he starts a heavy one: the rule `tells`)
            if let Some(v) = tells::effort(&f, h.look.size()) {
                sim.snd("effort", h.x, h.z, v);
            }
        }
        // the step in behind his punch, a knock along the way he faces (the rule `lunge`)
        if compare::on(Rule::Lunge) {
            if Lunge::due(&f) {
                Lunge::begin(&mut f, self.on_foot(sim).then_some(d));
            }
            let v = Lunge::speed(&mut f, Some(d), dt);
            let k = f.lunge.knock(v, dt);
            (h.kx, h.kz) = (h.kx + h.heading.sin() * k, h.kz + h.heading.cos() * k);
        }
        let was = h.heading;
        // the ring's edge holds him by how he may move, not where he is put (the rule `ring`)
        let soft = compare::on(Rule::Ring);
        if let (Some((bx, bz, _)), true) = (bout, soft) {
            (vx, vz) = ring::edge((h.x, h.z), (bx, bz), ring::LINE, (vx, vz));
        }
        Sim::move_human(sim.world(), h, vx, vz, dt);
        h.heading = lerp_angle(was, face, (12.0 * dt).min(1.0));
        if let (Some((bx, bz, _)), false) = (bout, soft) {
            // the ring holds him
            let (rx, rz) = (h.x - bx, h.z - bz);
            let r = rx.hypot(rz);
            if r > RING - 0.9 {
                h.x = bx + rx / r * (RING - 0.9);
                h.z = bz + rz / r * (RING - 0.9);
            }
        }
        self.set_fighter(h.id, Some(f));
        true
    }

    /// A fighter who is not fighting just now (never hostile, beaten, or leaving it): covering
    /// up, walking off, and in the end somebody in the street again. `to` is the way to the
    /// player and how far. Returns what `fighter_update` does.
    fn fighter_stood_down(&mut self, sim: &mut Sim, h: &mut Human, mut f: Box<Fighter>, to: (f32, f32, f32), dt: f32) -> bool {
        let (dx, dz, d) = to;
        f.up = false;
        f.block = false;
        f.token = false;
        if f.cower > 0.0 && !f.cower_run && h.rag.is_none() {
            // covering up where he stands (the blow still carries him), then he runs
            Sim::move_human(sim.world(), h, 0.0, 0.0, dt);
            self.set_fighter(h.id, Some(f));
            return true;
        }
        f.calm += dt;
        let walk_off = f.leave && !f.out && f.hostile;
        if walk_off {
            // away from him, not running: it is over for now
            h.panic = 0.0;
            Sim::move_human(sim.world(), h, -dx / d * 2.3, -dz / d * 2.3, dt);
        }
        if (f.calm > 25.0 && f.daze < 0.05) || d > 70.0 || (walk_off && d > 32.0) {
            // back to being somebody in the street
            h.node = None;
            return walk_off;
        }
        self.set_fighter(h.id, Some(f));
        return walk_off;
    }

    /// A fighter whose turn it is: his footwork about the player (the speed he moves at is
    /// returned), what he thinks to do every so often (`mind::think`), and a coward's way
    /// out. `to` is the way to the player and how far.
    fn fighter_turn(&mut self, sim: &mut Sim, h: &mut Human, f: &mut Fighter, to: (f32, f32, f32), dt: f32) -> (f32, f32) {
        let (dx, dz, d) = to;
        let (px, pz) = (sim.him().x, sim.him().z);
        let (ux, uz) = (dx / d, dz / d);
        let st = f.style.spec();
        let (mut vx, mut vz);
        f.turn_t += dt;
        if f.tired() {
            f.resting = true;
        } else if f.resting && f.stamina > 0.55 {
            f.resting = false;
        }
        let want = if f.resting { 2.5 } else { st.range };
        f.strafe_t -= dt;
        if f.strafe_t <= 0.0 {
            f.strafe = sim.rngs.fight.sign();
            f.strafe_t = sim.rngs.fight.range(1.2, 2.8);
        }
        // in a bout he uses the ring: cuts it off, and circles out from its edge (the rule
        // `ring`, `boxing/mind.rs`), his drift no longer the dice's there
        let in_ring = self.bout.as_ref().filter(|_| f.bout && compare::on(Rule::Ring)).map(|b| mind::Ring { mid: (b.x, b.z), line: ring::LINE });
        if let Some(r) = &in_ring {
            mind::corner(f, (h.x, h.z), (px, pz), r, dt);
        }
        let fwd = if d > want + 0.1 {
            if d > 4.5 { 3.7 } else { st.speed }
        } else if d < want - 0.22 {
            -st.speed * 0.8
        } else {
            0.0
        };
        let lat = if (d < 2.3 || (in_ring.is_some() && d < 4.0)) && f.mv.is_none() { f.strafe * 0.7 } else { 0.0 };
        // coming in on him, he goes round what stands between them (a bench, a wall's end):
        // straight at him, the two of them stood either side of it for good, neither able to
        // reach the other, and the fight never ended (story-05)
        let (ax, az) = if fwd > 0.0 && d > 1.6 { Sim::steer_clear(sim.world(), h, ux, uz, dt) } else { (ux, uz) };
        (vx, vz) = (ax * fwd + uz * lat, az * fwd - ux * lat);
        // (knocked through the ring's line, he steps back in: the rule `ring`)
        if let Some(r) = &in_ring {
            let (bx, bz) = mind::back_in((h.x, h.z), r, st.speed);
            (vx, vz) = (vx + bx, vz + bz);
        }
        if f.mv.is_some() {
            vx *= 0.35;
            vz *= 0.35;
        }
        f.block = f.block_t > 0.0 || (f.resting && d < 2.2);
        // his head (`boxing/mind.rs`): what he does when he has thought
        let react = compare::on(Rule::React);
        let geom = self.geom(sim, h, d);
        f.think -= dt;
        if f.think <= 0.0 {
            f.think = st.think * sim.rngs.fight.range(0.8, 1.3) * if f.tired() { 1.4 } else { 1.0 };
            mind::think(f, &self.me, &mut sim.rngs.fight, &geom, react);
        }
        // a coward who sees the others go down, or has been caught, wants out (a story's
        // coward, egged on, only once he has been caught himself: he has his go first)
        if f.style == Style::Coward && !f.bout && (f.daze > 0.3 || (self.fallen > 0 && !f.story)) {
            f.out = true;
            h.panic = 9.0;
            h.threat = (px, pz);
        }
        (vx, vz)
    }

    /// What the man `h`, `d` metres from the player, is given of the moment to think with
    /// (`mind::Geom`): whether the player is in front of him, whether the camera sees him (and
    /// the way round the player into its view), and whether another man's punch has just landed.
    fn geom(&self, sim: &Sim, h: &Human, d: f32) -> Geom {
        let t = &TUNE.react;
        let p = sim.him();
        let in_front = wrap_angle((p.x - h.x).atan2(p.z - h.z) - h.heading).abs() <= TUNE.reach.arc;
        // the way the camera looks, level, and how far off it he and the player are
        let cam = sim.shot();
        let looks = (cam.target.x - cam.pos.x).atan2(cam.target.z - cam.pos.z);
        let off = |x: f32, z: f32| wrap_angle((x - cam.pos.x).atan2(z - cam.pos.z) - looks);
        let mine = off(h.x, h.z);
        // (round the player the way that takes him toward the middle of the picture: his
        // strafe is across the way to the player, to his own right when it is 1)
        let to_right = (p.z - h.z, -(p.x - h.x));
        let nearer = off(h.x + to_right.0 * 0.1, h.z + to_right.1 * 0.1).abs() < mine.abs();
        Geom {
            d,
            in_front,
            // (a camera not yet set looks nowhere: he is not held back for it)
            in_view: mine.abs() <= t.view || (cam.target - cam.pos).norm() < 1e-3,
            round: if nearer { 1.0 } else { -1.0 },
            quiet: self.taken_by.0 == h.id || self.taken_by.1 >= t.after_landed,
        }
    }

    // ------------------------------------------------------------------ the step

    /// BOXING HOOK (`step`, after everybody has moved): the player's own clocks, the punches
    /// that land this step, who he is squared up to, whose turn it is among several, the street
    /// fight's crowd and the police, and the fair fight.
    pub(crate) fn update_boxing(&mut self, sim: &mut Sim, dt: f32) {
        self.clocks(dt);
        let on_foot = self.on_foot(sim);
        // a hand that was asked for while the last was coming back
        if self.me.mv.is_none() {
            if let Some(q) = self.me.queue.take() {
                if on_foot {
                    self.me.throw(q);
                }
            }
        }
        let stepped = self.me.step_t;
        let land = self.me.tick(dt);
        if let Some(v) = tells::scuff(&self.me, stepped) {
            sim.show(Fx::Sound { name: "scuff", vol: v });
        }
        if !on_foot {
            let me = &mut self.me;
            me.mv = None;
            me.block = false;
            me.slip = 0;
        }
        if let (Some(mv), true) = (land, on_foot) {
            punch_lands(self, sim, Thrower::Him, mv);
        }
        for (id, mv) in std::mem::take(&mut self.pending) {
            punch_lands(self, sim, Thrower::Man(id), mv);
        }
        // up off the floor
        let down = sim.him().down;
        if self.was_down && !down && !sim.him().dead {
            self.me.rise = RISE;
        }
        self.was_down = down;
        for h in sim.people().iter() {
            if let Some(f) = self.fighter_mut(h.id) {
                let d = h.rag.is_some();
                if f.was_down && !d && !h.dead {
                    f.rise = RISE;
                }
                f.was_down = d;
            }
        }
        self.box_lock(sim, dt);
        self.box_turns(sim, dt);
        self.box_street(sim, dt);
        self.update_bout(sim, dt);
        let b = &mut *self;
        b.me.up = on_foot && b.fists && (b.lock || b.up_t > 0.0 || b.me.mv.is_some());
        // (in a fight his wind is kept: `boxing/bottle.rs`)
        let fighting = b.bout.is_some() || b.street_t > 0.0 || b.lock;
        bottle::keep(&mut b.me, fighting);
        if b.keys_clock(dt) {
            // (the save remembers that he has been shown the keys)
            sim.progress.stale();
        }
    }

    /// Keeps the lock on a man who is still there to be fought, moves it to the next when he
    /// goes down, and puts it on by itself when somebody comes for him.
    fn box_lock(&mut self, sim: &mut Sim, dt: f32) {
        let (px, pz) = (sim.him().x, sim.him().z);
        if !self.on_foot(sim) {
            self.lock = false;
            return;
        }
        let live = |h: &Human| !h.dead && h.rag.is_none();
        let after = |h: &Human| live(h) && self.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave);
        let nearest = sim.people().iter().filter(|h| after(h)).map(|h| (h.id, (h.x - px).hypot(h.z - pz))).min_by(|a, b| a.1.total_cmp(&b.1));
        if self.lock {
            // (one a story scene has back, whose fight is over, lets him go too)
            let ok = self.human_index(sim, self.target).map(|i| &sim.people()[i]).is_some_and(|h| live(h) && !h.actor && (h.x - px).hypot(h.z - pz) < 15.0 && !self.fighter(h.id).is_some_and(|f| f.out || f.leave));
            if ok {
                self.lock_lost = 0.0;
            } else if let Some((id, _)) = nearest.filter(|n| n.1 < 10.0) {
                self.target = id;
            } else {
                self.losing_lock(dt);
            }
        } else if self.nolock <= 0.0 && self.fists {
            if let Some((id, _)) = nearest.filter(|n| n.1 < 4.5) {
                self.lock_on(id);
                self.orbit = 0.0;
            }
        }
    }

    /// Several men on one: they do not all come at once. One (two when there are four or more)
    /// has the turn and comes in; the rest keep a circle, spread round it, and wait.
    fn box_turns(&mut self, sim: &mut Sim, dt: f32) {
        let (px, pz) = (sim.him().x, sim.him().z);
        let mut ring: Vec<(usize, f32, f32)> = vec![];
        for (i, h) in sim.people().iter().enumerate() {
            if h.dead || h.rag.is_some() {
                continue;
            }
            let Some(f) = self.fighter(h.id) else { continue };
            if !f.hostile || f.out || f.leave {
                continue;
            }
            let d = (h.x - px).hypot(h.z - pz);
            if d < 16.0 {
                ring.push((i, d, (h.x - px).atan2(h.z - pz)));
            }
        }
        let n = ring.len();
        let max = if n >= 4 { 2 } else { 1 };
        let mut holders = 0;
        for &(i, _, a) in &ring {
            let f = self.fighter_mut(sim.people()[i].id).unwrap();
            f.turn_cd = (f.turn_cd - dt).max(0.0);
            if f.bout || n == 1 {
                f.token = true;
            } else if f.token && (f.turn_t > f.turn_len || (f.resting && f.turn_t > 1.5) || f.stagger > 0.5) {
                f.token = false;
                f.turn_cd = 2.5;
                f.angle = a;
            }
            if f.token {
                holders += 1;
            }
        }
        while holders < max {
            let next = ring.iter().filter(|q| self.fighter(sim.people()[q.0].id).is_some_and(|f| !f.token && f.turn_cd <= 0.0 && f.stagger <= 0.0)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0);
            let Some(i) = next else { break };
            let len = sim.rngs.fight.range(3.5, 6.5);
            let f = self.fighter_mut(sim.people()[i].id).unwrap();
            f.token = true;
            f.turn_t = 0.0;
            f.turn_len = len;
            holders += 1;
        }
        // the waiting men spread themselves round him
        for k in 0..n {
            let (i, _, a) = ring[k];
            if self.fighter(sim.people()[i].id).is_some_and(|f| f.token) {
                continue;
            }
            let mut near = (PI, 0.0f32);
            for (j, q) in ring.iter().enumerate() {
                if j != k {
                    let da = wrap_angle(a - q.2);
                    if da.abs() < near.0 {
                        near = (da.abs(), da);
                    }
                }
            }
            let f = self.fighter_mut(sim.people()[i].id).unwrap();
            if !f.placed {
                f.placed = true;
                f.angle = a;
            }
            f.drift = if near.0 < 1.1 { 0.7 * if near.1 >= 0.0 { 1.0 } else { -1.0 } } else { 0.12 * if f.drift >= 0.0 { 1.0 } else { -1.0 } };
        }
    }

    /// A fight in the street: people near scatter or stop to watch, after a while somebody
    /// rings the police, and when the police come the lads walk and it is the player they want.
    fn box_street(&mut self, sim: &mut Sim, dt: f32) {
        let (px, pz) = (sim.him().x, sim.him().z);
        if self.bout.is_some() {
            self.street_t = 0.0;
            return;
        }
        // (an officer with his truncheon is no street fight: `Fighter::law`)
        let foes = sim.people().iter().filter(|h| !h.dead && h.rag.is_none() && (h.x - px).hypot(h.z - pz) < 12.0 && self.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave && !f.law)).count();
        if foes > 0 && self.action < 5.0 {
            if self.street_t == 0.0 {
                sim.scare(px, pz, 5.5);
                if !self.unwatched {
                    self.watchers_gather(sim, px, pz, 7.5, 6, 0);
                }
            }
            if self.street_on(dt) {
                if sim.heat.level == 0 {
                    sim.show(Fx::Toast("SOMEBODY'S RUNG THE POLICE. IT'LL BE YOU THEY WANT".into()));
                    sim.crime(4.0, 1);
                }
            }
        } else if self.street_t > 0.0 {
            if self.street_quiet(dt) {
                self.watchers_release(sim);
            }
        }
        // the police are here: whoever was fighting him walks away from it, unremarked
        if sim.heat.level > 0 && foes > 0 {
            let law = sim.cars().iter().any(|c| c.kind.is_cop() && c.driver != crate::sim::Driver::None && (c.x - px).hypot(c.z - pz) < 45.0) || sim.people().iter().any(|h| h.kind != HKind::Ped && !h.dead && (h.x - px).hypot(h.z - pz) < 45.0);
            if law {
                for h in sim.people().iter() {
                    if let Some(f) = self.fighter_mut(h.id).filter(|f| f.hostile && !f.bout && !f.law) {
                        f.leave = true;
                    }
                }
                if self.melt() {
                    sim.show(Fx::Toast("THE LADS WALK OFF. NOBODY STOPS THEM. THE POLICE WANT YOU".into()));
                }
            }
        }
    }

    // ------------------------------------------------------------------ onlookers

    /// People near come and stand round: those within 40 m are drawn from the street and the
    /// places (the crowd system keeps them: they carry a `Stay` at their place on the ring, and
    /// get their own back afterwards); if there are fewer than `least`, more walk up.
    fn watchers_gather(&mut self, sim: &mut Sim, cx: f32, cz: f32, r: f32, most: usize, least: usize) {
        let mut near: Vec<(usize, f32)> = sim.people().iter().enumerate()
            .filter(|(_, h)| h.kind == HKind::Ped && !h.actor && !h.dead && h.rag.is_none() && self.fighter(h.id).is_none() && h.panic <= 0.0 && !self.watchers.iter().any(|w| w.man.id() == h.id))
            .map(|(i, h)| (i, (h.x - cx).hypot(h.z - cz))).filter(|q| q.1 < 40.0 && q.1 > 1.5)
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        near.truncate(most);
        let cell = cell_of(cx, cz);
        let mut k = self.watchers.len();
        let place = |k: usize, total: usize| {
            let a = k as f32 / total.max(1) as f32 * 2.0 * PI + 0.4;
            let rr = r + (k % 2) as f32 * 0.75;
            (cx + a.sin() * rr, cz + a.cos() * rr, a + PI)
        };
        let total = near.len().max(least).max(most.min(8));
        for (i, _) in near {
            let (x, z, face) = place(k, total);
            let id = sim.people()[i].id;
            let Some(man) = sim.take_on::<Human>(id) else { continue };
            let old = sim.crowd.take_stay(id);
            sim.crowd.set_stay(id, Some(Stay { cell, idx: u16::MAX, spot: Spot { x, z, face, act: Act::Stand, r: 1.5, when: 15, kit: crate::sim::crowd::Kit::Plain }, to: (x, z), t: 3.0, dodge: 0.0, dodge_dir: (0.0, 0.0) }));
            self.watchers.push(Watcher { man, old });
            k += 1;
        }
        while k < least {
            let (x, z, face) = place(k, total);
            let a = sim.rngs.fight.range(0.0, 2.0 * PI);
            let (sx, sz) = (cx + a.sin() * 15.0, cz + a.cos() * 15.0);
            let man = sim.bring_person(HKind::Ped, sx, sz);
            if let Some(h) = sim.mine(man) {
                h.y = footing::at(sx, sz, Asker::Walker, Hint::NONE).y;
            }
            sim.crowd.set_stay(man.id(), Some(Stay { cell, idx: u16::MAX, spot: Spot { x, z, face, act: Act::Stand, r: 1.5, when: 15, kit: crate::sim::crowd::Kit::Plain }, to: (x, z), t: 3.0, dodge: 0.0, dodge_dir: (0.0, 0.0) }));
            self.watchers.push(Watcher { man, old: None });
            k += 1;
        }
    }

    /// The crowd breaks up: everybody back to what they were doing.
    fn watchers_release(&mut self, sim: &mut Sim) {
        for w in std::mem::take(&mut self.watchers) {
            if let Some(h) = sim.mine(w.man) {
                h.node = None;
                h.pose = 0;
                sim.crowd.set_stay(w.man.id(), w.old);
            }
        }
    }

    pub fn watchers(&self) -> usize {
        self.watchers.len()
    }

    // ------------------------------------------------------------------ fair fights

    /// Clear ground for a venue's ring, near its nominal point (found once its cells exist).
    pub(crate) fn venue_spot(&mut self, sim: &mut Sim, k: usize) -> (f32, f32) {
        if let Some(p) = self.spots.get(&k) {
            return *p;
        }
        let v = &venues()[k];
        if !sim.world().cells.contains_key(&cell_of(v.x, v.z)) {
            return (v.x, v.z);
        }
        let best = self.clear_ring(sim, v.x, v.z);
        self.spots.insert(k, best);
        best
    }

    /// Clear ground for a ring near a point: nothing that stops a man, no road.
    pub(crate) fn clear_ring(&self, sim: &Sim, x0: f32, z0: f32) -> (f32, f32) {
        let v = Venue { name: String::new(), x: x0, z: z0, fair: false };
        let mut best = (v.x, v.z);
        'search: for ring in 0..9 {
            let n = if ring == 0 { 1 } else { 8 };
            for j in 0..n {
                let a = j as f32 / n as f32 * 2.0 * PI + ring as f32 * 0.4;
                let (x, z) = (v.x + a.sin() * ring as f32 * 3.0, v.z + a.cos() * ring as f32 * 3.0);
                // clear if nothing pushes a ring-sized circle, or a man at its middle, anywhere
                let (mut qx, mut qz) = (x, z);
                sim.world().collide_circle(&mut qx, &mut qz, RING + 0.4);
                let on_road = crate::roads::net().nearest_where(x, z, RING + 6.0, |_, e| e.class.traffic()).is_some_and(|h| h.off.abs() < RING + e_half(h.edge));
                if (qx - x).hypot(qz - z) < 0.05 && !on_road && x < SHORE - 8.0 {
                    best = (x, z);
                    break 'search;
                }
            }
        }
        best
    }

    /// The venue the player is standing at, if a fight can be had there now.
    pub(crate) fn bout_offer(&mut self, sim: &mut Sim) -> Option<usize> {
        if self.bout.is_some() || !self.on_foot(sim) || sim.heat.level > 0 || self.street_t > 0.0 || crate::jobs::on(sim).is_some() {
            return None;
        }
        let (px, pz) = (sim.him().x, sim.him().z);
        let k = venues().iter().position(|v| (v.x - px).abs() < 40.0 && (v.z - pz).abs() < 40.0)?;
        let (x, z) = self.venue_spot(sim, k);
        ((x - px).hypot(z - pz) < RING + 1.5).then_some(k)
    }

    /// Who is next on the bill, and for how much.
    pub(crate) fn bill(&self) -> (Style, &'static str, i64) {
        let (s, n, p) = BILL[(self.wins % 4) as usize];
        (s, n, p + 10 * (self.wins / 4) as i64)
    }

    /// BOXING HOOK (`update_player`): F at a venue takes the fight on offer.
    pub(crate) fn box_use(&mut self, sim: &mut Sim) -> bool {
        let Some(k) = self.bout_offer(sim) else { return false };
        let (x, z) = self.venue_spot(sim, k);
        let (style, name, purse) = self.bill();
        self.start_bout(sim, x, z, &venues()[k].name.clone(), style, name, purse, false);
        true
    }

    /// Makes a fair fight at a point: the other man steps out, a referee, the ring comes round.
    pub(crate) fn start_bout(&mut self, sim: &mut Sim, x: f32, z: f32, place: &str, style: Style, name: &'static str, purse: i64, story: bool) {
        self.end_bout(sim);
        let (px, pz) = (sim.him().x, sim.him().z);
        // he stands across the middle of the ring from the player
        let (mut ux, mut uz) = (x - px, z - pz);
        let l = ux.hypot(uz);
        if l < 0.5 {
            (ux, uz) = (0.0, 1.0);
        } else {
            (ux, uz) = (ux / l, uz / l);
        }
        let (ox, oz) = (x + ux * 1.4, z + uz * 1.4);
        let man = sim.bring_person(HKind::Ped, ox, oz);
        let mut f = Fighter::hostile(style);
        f.bout = true;
        f.token = true;
        f.name = name;
        if let Some(h) = sim.mine(man) {
            h.look = style.spec().look;
            h.y = footing::at(ox, oz, Asker::Walker, Hint::NONE).y;
            h.heading = (-ux).atan2(-uz);
        }
        self.set_fighter(man.id(), Some(Box::new(f)));
        let opp = man.id();
        let (rx, rz) = (x - uz * (RING - 1.0), z + ux * (RING - 1.0));
        let referee = sim.bring_person(HKind::Ped, rx, rz);
        if let Some(h) = sim.mine(referee) {
            h.look = Look::town(7, 2);
            h.actor = true;
            h.y = footing::at(rx, rz, Asker::Walker, Hint::NONE).y;
            h.heading = (x - rx).atan2(z - rz);
        }
        self.watchers_release(sim);
        self.watchers_gather(sim, x, z, RING, 10, 8);
        self.begin_bout(Bout { x, z, place: place.to_string(), stage: BoutStage::Gather, t: 0.0, opp, referee, purse, style, name, count: 0.0, player_down: false, away: 0.0, story });
        if story {
            // (a story's fight: the scene has said who he is)
            sim.show(Fx::Toast(format!("A FAIR FIGHT: {}", name.to_uppercase())));
        } else {
            sim.show(Fx::Big(name.to_uppercase(), format!("A fair fight. Purse \u{a3}{}", purse)));
        }
    }

    /// A fair fight with somebody already in the world (a story scene's man): he walks into the
    /// ring at (x, z) and squares up; the story reads `boxing.result`. No purse of its own.
    pub fn bout_with(&mut self, sim: &mut Sim, id: u32, x: f32, z: f32, place: &str, style: Style, name: &'static str) {
        // (the scene's man is the fight's from here)
        let Some(man) = sim.take_on::<Human>(id) else { return };
        let (px, pz) = (sim.him().x, sim.him().z);
        let (x, z) = self.clear_ring(sim, x, z);
        // he steps into the ring from the side he came
        let (mut vx, mut vz) = (x - px, z - pz);
        let l = vx.hypot(vz);
        (vx, vz) = if l < 0.5 { (0.0, 1.0) } else { (vx / l, vz / l) };
        if sim.him().car.is_none() {
            sim.on_his_mark(x - vx * 1.4, z - vz * 1.4, vx.atan2(vz));
        }
        let (px, pz) = (sim.him().x, sim.him().z);
        self.start_bout(sim, x, z, place, style, name, 0, true);
        // the man the bout made steps aside for the scene's own
        let Some(b) = self.bout.as_mut() else { return };
        let made = b.opp;
        b.opp = id;
        sim.clear_people(&[made]);
        let Some(h) = sim.mine(man) else { return };
        let (mut ux, mut uz) = (x - px, z - pz);
        let l = ux.hypot(uz);
        (ux, uz) = if l < 0.5 { (0.0, 1.0) } else { (ux / l, uz / l) };
        let mut f = Fighter::hostile(style);
        f.bout = true;
        f.token = true;
        f.name = name;
        h.actor = false;
        h.gesture = 0;
        h.pose = 0;
        h.rag = None;
        h.x = x + ux * 1.4;
        h.z = z + uz * 1.4;
        h.y = footing::at(h.x, h.z, Asker::Walker, Hint::NONE).y;
        h.heading = (-ux).atan2(-uz);
        sim.acting.set_perf(id, Default::default());
        self.set_fighter(id, Some(Box::new(f)));
    }

    /// Clears a fair fight away: the referee and the other man go back to being people.
    pub fn end_bout(&mut self, sim: &mut Sim) {
        let Some(b) = self.bout.take() else { return };
        // (the fight is over: what it wore off him is his again, `boxing/wear.rs`)
        wear::rested(&mut self.me);
        if let Some(h) = sim.mine(b.referee) {
            h.actor = false;
            h.gesture = 0;
            h.node = None;
        }
        if sim.person(b.opp).is_some() {
            if let Some(f) = self.fighter_mut(b.opp) {
                f.bout = false;
                f.out = true;
            }
        }
        self.watchers_release(sim);
        sim.show(Fx::ClearBig);
    }

    fn update_bout(&mut self, sim: &mut Sim, dt: f32) {
        let Some(mut b) = self.bout.take() else { return };
        b.t += dt;
        let (px, pz) = (sim.him().x, sim.him().z);
        let opp = self.human_index(sim, b.opp);
        let Some(oi) = opp else {
            // the other man has gone (tidied away): no fight
            self.bout = Some(b);
            self.end_bout(sim);
            return;
        };
        let (ox, oz, o_down) = (sim.people()[oi].x, sim.people()[oi].z, sim.people()[oi].rag.is_some());
        let p_down = sim.him().down;
        if matches!(b.stage, BoutStage::Round | BoutStage::Count) {
            // (his own step's way over the ground, knock and all; the other man's speed and knock)
            let (p, o) = (sim.him(), &sim.people()[oi]);
            self.ring_jumps.see(0, (px, pz), p.vx.hypot(p.vz), p_down, dt);
            self.ring_jumps.see(1, (ox, oz), o.speed + o.kx.hypot(o.kz) * 1.1, o_down, dt);
        }
        // the referee keeps to the edge, looking at the men, and points when he counts
        if let Some(r) = sim.mine(b.referee) {
            let (mx, mz) = if b.stage == BoutStage::Count { if b.player_down { (px, pz) } else { (ox, oz) } } else { ((px + ox) * 0.5, (pz + oz) * 0.5) };
            r.heading = lerp_angle(r.heading, (mx - r.x).atan2(mz - r.z), (5.0 * dt).min(1.0));
            r.gesture = if matches!(b.stage, BoutStage::Count | BoutStage::Won | BoutStage::Lost) { 3 } else { 0 };
            r.speed = 0.0;
        }
        match b.stage {
            BoutStage::Gather => {
                if b.t > 3.5 {
                    b.stage = BoutStage::Round;
                    b.t = 0.0;
                    sim.show(Fx::ClearBig);
                    sim.show(Fx::Toast("FIGHT".into()));
                    sim.show(Fx::Sound { name: "click", vol: 1.0 });
                }
            }
            BoutStage::Round => {
                // walking out of the ring is giving it up
                // (held by the edge, only a roll or a blow takes him out: past the onlookers'
                // line is out, the rule `ring`)
                let out = if compare::on(Rule::Ring) { RING } else { RING + 2.5 };
                if (px - b.x).hypot(pz - b.z) > out {
                    b.away += dt;
                    if b.away > 3.0 {
                        b.stage = BoutStage::Lost;
                        b.t = 0.0;
                        sim.show(Fx::Toast("YOU WALKED OUT OF THE RING. NO PURSE".into()));
                    }
                } else {
                    b.away = 0.0;
                }
            }
            BoutStage::Count => {
                b.count += dt;
                let down = if b.player_down { p_down } else { o_down };
                if !down && b.count > 0.5 {
                    // up before ten: box on
                    b.stage = BoutStage::Round;
                    sim.show(Fx::Toast("BOX ON".into()));
                } else if b.count >= 10.0 {
                    b.stage = if b.player_down { BoutStage::Lost } else { BoutStage::Won };
                    b.t = 0.0;
                    if b.stage == BoutStage::Won {
                        self.wins += 1;
                        self.result = "won";
                        if !b.story {
                            sim.pay(b.purse);
                            sim.progress.rep += 3;
                            sim.progress.stale();
                            self.tell(sim, Event::FairWon);
                            sim.show(Fx::Big("OUT".into(), format!("The purse is yours: \u{a3}{}. Your name goes round", b.purse)));
                            sim.show(Fx::Sound { name: "discover", vol: 1.0 });
                        }
                    } else {
                        self.losses += 1;
                        self.result = "lost";
                        if !b.story {
                            sim.show(Fx::Big("COUNTED OUT".into(), "No purse. He'll fight you again".into()));
                        }
                    }
                }
            }
            BoutStage::Won | BoutStage::Lost => {
                if self.result.is_empty() {
                    self.result = if b.stage == BoutStage::Won { "won" } else { "lost" };
                    if b.stage == BoutStage::Lost {
                        self.losses += 1;
                    }
                }
                if b.t > 5.0 {
                    // (settled: whoever keeps count of his fights is told, a scene's aside)
                    if !b.story {
                        let yard = venues().iter().any(|v| !v.fair && v.name == b.place);
                        self.tell(sim, Event::BoutSettled { won: b.stage == BoutStage::Won, yard });
                    }
                    self.bout = Some(b);
                    self.end_bout(sim);
                    self.me.downs = 0;
                    return;
                }
            }
        }
        self.bout = Some(b);
    }

    // ------------------------------------------------------------------ camera, prompt, page

    /// BOXING HOOK (`step`, after the usual camera): squared up, the camera stands off the
    /// player's right shoulder, close, and holds both men; the mouse swings it round them. In
    /// a story fight with a backdrop (the viaduct) it is the set piece: lower and tighter,
    /// looking towards the backdrop past the nearer man, so that what is there (the lit town)
    /// stands behind the far one, whichever of them that is. Either way it keeps out of walls
    /// and posts as the follow camera does (a ball the size of its near reach sent back from
    /// what it looks at), never jumps when the men change places, and a heavy blow knocks it a
    /// few centimetres and shakes it a little.
    pub(crate) fn box_camera(&mut self, sim: &mut Sim, inp: &Input, dt: f32) {
        let target = self.box_target(sim).filter(|_| self.on_foot(sim));
        let was = self.cam_k;
        let k = &mut self.cam_k;
        *k = (*k + if target.is_some() { 3.5 } else { -3.5 } * dt).clamp(0.0, 1.0);
        self.nudge *= (-12.0 * dt).exp();
        self.shake.fall(dt);
        let Some((ti, tx, tz)) = target else { return };
        let k = *k;
        self.orbit = (self.orbit - inp.mdx * 0.0024).clamp(-1.5, 1.5);
        let (px, pz) = (sim.him().x, sim.him().z);
        let sep = (tx - px).hypot(tz - pz);
        let base = (tx - px).atan2(tz - pz);
        let crowd = sim.people().iter().filter(|h| self.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave) && (h.x - px).hypot(h.z - pz) < 8.0).count();
        let story = self.fighter(sim.people()[ti].id).is_some_and(|f| f.story);
        let (mx, mz) = (px + (tx - px) * 0.5, pz + (tz - pz) * 0.5);
        let set = self.backdrop.filter(|_| story && crowd <= 1);
        // a fair fight with one man and no set piece: the ring-side camera (`boxing/ring.rs`;
        // the rule `ringcam`), side-on to the two of them; the street keeps the shoulder view
        let ringside = set.is_none() && crowd <= 1 && compare::on(Rule::Ringcam) && self.bout.as_ref().is_some_and(|b| !b.story && b.opp == sim.people()[ti].id);
        if !ringside {
            self.ring_side.clear();
        }
        let side = if ringside { self.ring_side.on(if was <= 0.0 { sim.looks().yaw } else { self.cam_yaw - self.orbit }, base) } else { 0.0 };
        let (want, dist, high) = match set {
            _ if ringside => ring::ring_view(sep, base, side, self.orbit),
            Some((bx, bz)) => {
                // along the line from the man further from the backdrop to the nearer, a little
                // off it so that the near man does not hide the far one, kept within 0.6 rad of
                // looking straight at the backdrop
                let toward = (bx - mx).atan2(bz - mz);
                let p_far = (px - bx).hypot(pz - bz) > (tx - bx).hypot(tz - bz);
                let line = if p_far { base } else { base + PI };
                let off = wrap_angle(line + 0.4 - toward).clamp(-0.6, 0.6);
                (toward + off + self.orbit * 0.5, 2.0 + sep.min(4.0) * 0.5, 1.52)
            }
            None => (base + 0.75 + self.orbit, 2.45 + sep.min(4.0) * 0.55 + if crowd > 1 { 1.3 } else { 0.0 }, 1.62 + if crowd > 1 { 0.6 } else { 0.0 }),
        };
        let gy = ground_y(mx, mz);
        let look = v3(mx, gy + 1.22, mz);
        // nobody standing in the lens (a fair fight's ring of onlookers): of the headings round
        // the one wanted, the clear one nearest where the camera already is; if none is clear,
        // the wanted one, come in short of whoever is in the way
        let tid = sim.people()[ti].id;
        // (with the rule `crowdcam` a man is in the way only where the line from what it looks
        // at to a camera `high` up passes lower than the top of his head)
        let crowded = compare::on(Rule::Crowdcam);
        let blocker_at = |yaw: f32, high: f32| -> Option<f32> {
            let (dx, dz) = (-yaw.sin(), -yaw.cos());
            sim.people()
                .iter()
                .filter(|h| h.id != tid && !h.dead && h.rag.is_none())
                .filter_map(|h| {
                    let (rx, rz) = (h.x - mx, h.z - mz);
                    let along = rx * dx + rz * dz;
                    let across = (rx * dz - rz * dx).abs();
                    let under = !crowded || 1.22 + (high - 1.22) * along / dist < CROWD_OVER;
                    (along > 0.4 && along < dist + 0.5 && across < 0.5 && under).then_some(along)
                })
                .min_by(|a, b| a.total_cmp(b))
        };
        let cur = if was <= 0.0 { want } else { self.cam_yaw };
        // (where the camera is at a heading and height, `dist` off what it looks at, short of
        // anything solid)
        let place = |yaw: f32, high: f32, dist: f32| {
            let off = v3(-yaw.sin() * dist, high - 1.22, -yaw.cos() * dist);
            let len = off.norm();
            let dir = off / len;
            let d = sim.world().cast_sphere(look, dir, len, 0.3).map_or(len, |t| (t - 0.05).max(0.7));
            let mut pos = look + dir * d;
            pos.y = pos.y.max(ground_y(pos.x, pos.z) + 0.35);
            pos
        };
        let head = sim.head().filter(|_| crowded);
        // (the clear heading nearest where it is, at a height; with `walls`, also one that
        // nothing solid brings in to within `HEAD_ROOM` of his head)
        let headings = |high: f32, walls: bool| {
            [0.0f32, 0.45, -0.45, 0.9, -0.9, 1.35, -1.35]
                .iter().map(|o| want + o * if set.is_some() { 0.6 } else { 1.0 })
                .filter(|y| blocker_at(*y, high).is_none())
                .filter(|y| !walls || head.is_none_or(|h| (place(*y, high, dist) - h).norm() >= HEAD_ROOM))
                .min_by(|a, b| {
                    // (the ring-side camera: the clear one nearest the side-on heading, so that it
                    // is not held end on by the camera's own place)
                    let w = |y: f32| if ringside { wrap_angle(y - want).abs() } else { wrap_angle(y - cur).abs() + 0.3 * wrap_angle(y - want).abs() };
                    w(*a).total_cmp(&w(*b))
                })
        };
        // nowhere clear round them at its height: with the rule `crowdcam` it goes up over the
        // heads of the crowd (`CROWD_UP`), the least that clears a heading (of people and walls
        // both, else of people), rather than in to his head; else (or if no height clears one,
        // from the highest) it comes in short of whoever is in the way
        let mut high = high;
        let mut pick = headings(high, false);
        if crowded {
            let ups = || std::iter::once(0.0).chain(CROWD_UP).map(|u| high + u);
            match ups().find_map(|h| headings(h, true).map(|y| (h, y))).or_else(|| ups().find_map(|h| headings(h, false).map(|y| (h, y)))) {
                Some((h, y)) => (high, pick) = (h, Some(y)),
                None => (high, pick) = (high + CROWD_UP[CROWD_UP.len() - 1], None),
            }
        }
        let blocker = |yaw: f32| blocker_at(yaw, high);
        let short = if pick.is_none() { blocker(want).map(|a| (a - 0.45).max(1.1)) } else { None };
        if ringside {
            // (its side given up only when the heading it wants has been blocked a second and
            // the other side's is clear)
            let other = ring::ring_view(sep, base, -side, self.orbit).0;
            self.ring_side.blocked(blocker(want).is_some() && blocker(other).is_none(), dt);
        }
        let want = pick.unwrap_or(want);
        // (eased, from where it is when the fight begins; the ring-side camera never faster
        // than a quarter turn a second)
        let b = &mut *self;
        b.cam_yaw = if was <= 0.0 {
            want
        } else if ringside {
            ring::turn(b.cam_yaw, want, 5.0, dt)
        } else {
            lerp_angle(b.cam_yaw, want, (5.0 * dt).min(1.0))
        };
        let yaw = b.cam_yaw;
        let dist = short.map_or(dist, |s| s.min(dist));
        let mut pos = place(yaw, high, dist);
        // (with the rule `crowdcam`, brought in by something solid to within `HEAD_ROOM` of his
        // head, as on its way round to the heading it has picked, it goes up over him, the least
        // that gives it the room, instead)
        if let Some(head) = head {
            for u in CROWD_UP {
                if (pos - head).norm() >= HEAD_ROOM {
                    break;
                }
                pos = place(yaw, high + u, dist);
            }
        }
        // the blow: the nudge, and a small shake
        let shake = sim.looks().shake * 0.12;
        let t = sim.time * 47.0;
        let own = self.shake.offset(sim.time);
        pos += self.nudge + v3(t.sin(), (t * 1.7).cos(), (t * 1.3).sin()) * shake + own;
        // (the follow camera is turned and tilted the fight's way, so that it is there when
        // the fight lets go; the picture is eased from where it was to the fight's own)
        let l = sim.looks();
        sim.look_along(lerp_angle(l.yaw, yaw, (6.0 * dt).min(1.0)));
        sim.tilt(l.pitch + (0.2 - l.pitch) * (4.0 * dt).min(1.0));
        let e = k * k * (3.0 - 2.0 * k);
        let cam = sim.shot();
        // (with the rule `crowdcam` the eased picture goes round him, not through him: from the
        // follow camera's side of him to the fight's the way straight between them passed
        // through his head)
        let eased = match head {
            Some(head) => {
                let (a, b) = (cam.pos - head, pos - head);
                let (ra, rb) = (a.x.hypot(a.z), b.x.hypot(b.z));
                let h = lerp_angle(a.x.atan2(a.z), b.x.atan2(b.z), e);
                let r = ra + (rb - ra) * e;
                head + v3(h.sin() * r, a.y + (b.y - a.y) * e, h.cos() * r)
            }
            None => cam.pos + (pos - cam.pos) * e,
        };
        sim.frame(cam.aimed(eased, cam.target + (look + self.nudge * 0.5 + own * 0.5 - cam.target) * e));
    }

    /// BOXING HOOK (`step`): the prompt at a venue.
    pub(crate) fn box_prompt(&mut self, sim: &mut Sim) -> Option<&'static str> {
        self.bout_offer(sim).map(|_| "Take the fight")
    }

    /// Where the ring is drawn on the ground, when one is near: the venue the player is at
    /// or the fight going on.
    pub fn ring_at(&mut self, sim: &mut Sim) -> Option<(f32, f32)> {
        if let Some(b) = self.bout.as_ref() {
            return Some((b.x, b.z));
        }
        let (px, pz) = (sim.him().x, sim.him().z);
        let k = venues().iter().position(|v| (v.x - px).abs() < 90.0 && (v.z - pz).abs() < 90.0)?;
        if !sim.world().cells.contains_key(&cell_of(venues()[k].x, venues()[k].z)) {
            return None;
        }
        Some(self.venue_spot(sim, k))
    }

    /// The man the HUD shows opposite the player: (name, wind, guard, daze).
    fn foe_view(&self, sim: &Sim) -> Option<(String, f32, f32, f32, f32, bool, &'static str)> {
        let i = self.human_index(sim, self.target).filter(|_| self.lock)?;
        let h = &sim.people()[i];
        let f = self.fighter(h.id)?;
        let name = if !f.name.is_empty() { f.name.to_string() } else if f.gang { "Mallone's lad".to_string() } else { f.style.spec().name.to_string() };
        Some((name, f.stamina, f.guard, f.daze, (h.x - sim.him().x).hypot(h.z - sim.him().z), h.rag.is_some(), f.style.spec().name))
    }

    /// A story's fight is on: a man a story scene set on him is still in it and near, or the
    /// fair fight is a story's (the page leaves the map and the rest of the HUD out of it).
    pub(crate) fn story_fight(&self, sim: &Sim) -> bool {
        let (px, pz) = (sim.him().x, sim.him().z);
        self.bout.as_ref().is_some_and(|b| b.story) || sim.people().iter().any(|h| !h.dead && (h.x - px).hypot(h.z - pz) < 20.0 && self.fighter(h.id).is_some_and(|f| f.story && f.hostile && !f.out && !f.leave))
    }

    /// What the page shows of the fight (its `fight` panel, `hw.panel`): the player's wind (and
    /// guard and head, which the page leaves to the bodies but for the head with the rule
    /// `hurt`, the panel's `hurt`), the man in front of him, the fair
    /// fight's stage and count, whether to show the key strip (`keys`: his first fight, or
    /// after a long gap), and whether it is a story's fight (`story`: no map, the HUD cut to
    /// the bars) and its set piece (`set`). A JSON fragment (no braces).
    pub fn fight_json(&mut self, sim: &mut Sim) -> String {
        let mut o = String::new();
        let story = self.story_fight(sim);
        let b = &*self;
        let on = b.me.up || b.bout.is_some() || b.me.daze > 0.02;
        // (the top of his wind, which his bar's length shows, with the rule `wear`)
        if compare::on(Rule::Wear) {
            let _ = write!(o, "\"top\":{:.2},", b.me.wind_top);
        }
        // (with the rule `hurt` the page shows how hurt each man is, his `dz`, under his name)
        let hurt = compare::on(Rule::Hurt);
        if hurt {
            o.push_str("\"hurt\":true,");
        }
        let _ = write!(o, "\"on\":{},\"lock\":{},\"fists\":{},\"st\":{:.2},\"gd\":{:.2},\"dz\":{:.2},\"block\":{},\"keys\":{},\"story\":{},\"set\":{}", on, b.lock, b.fists, b.me.stamina, b.me.guard, b.me.daze.min(1.0), b.me.block, b.keys_now, story, story && b.backdrop.is_some());
        if let Some((name, st, gd, dz, _, down, _)) = self.foe_view(sim) {
            // (in a fair fight with the rule `wear`, and in any with the rule `hurt`, his body
            // tells his wind, not a bar: a bar of his wind is read as how near he is to beaten)
            let body = (b.bout.as_ref().is_some_and(|q| !q.story) && compare::on(Rule::Wear)) || hurt;
            let st = if body { String::new() } else { format!("\"st\":{:.2},", st) };
            let _ = write!(o, ",\"foe\":{{\"name\":\"{}\",{}\"gd\":{:.2},\"dz\":{:.2},\"down\":{}}}", name, st, gd, dz.min(1.0), down);
        }
        if let Some(q) = b.bout.as_ref() {
            let count = if q.stage == BoutStage::Count { q.count.floor() as i32 + 1 } else { 0 };
            let _ = write!(o, ",\"bout\":{{\"stage\":\"{}\",\"count\":{},\"purse\":{},\"name\":\"{}\",\"place\":\"{}\",\"you\":{}}}", q.stage.key(), count.min(10), q.purse, q.name, q.place.replace('"', "'"), q.player_down);
        }
        if let Some((x, z)) = self.ring_at(sim) {
            let (_, name, purse) = self.bill();
            let _ = write!(o, ",\"venue\":[{:.0},{:.0},\"{}\",{}]", x, z, name, purse);
        }
        o
    }

    /// Snapshot fields for the harness (a JSON fragment starting with a comma).
    pub fn boxing_snapshot(&self, sim: &Sim) -> String {
        let b = &*self;
        let foes = sim.people().iter().filter(|h| !h.dead && h.rag.is_none() && self.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave)).count();
        let turns = sim.people().iter().filter(|h| h.rag.is_none() && self.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave && f.token)).count();
        let foe = self.foe_view(sim);
        let (fs, fg, fd, fdist, fdown, fstyle) = foe.as_ref().map_or((0.0, 0.0, 0.0, -1.0, false, ""), |f| (f.1, f.2, f.3, f.4, f.5, f.6));
        let ff = self.fighter(self.target).filter(|_| b.lock);
        format!(
            ",\"box_foe_move\":\"{}\",\"box_foe_wind\":{:.2},\"box_hitstop\":{},\"box_keys\":{},\"box_keys_shown\":{},\"box_story\":{},\"box_set\":{},\"box_glanced\":{}",
            ff.and_then(|f| f.mv).map_or("", |m| m.spec().name),
            ff.map_or(0.0, |f| f.winding()),
            (b.hitstop / HITSTOP_FRAME - 0.01).ceil().max(0.0) as i32,
            b.keys_now,
            b.keys_shown,
            self.story_fight(sim),
            self.story_fight(sim) && b.backdrop.is_some(),
            b.glanced,
        ) + &format!(
            ",\"fists\":{},\"box_lock\":{},\"box_stance\":{:.2},\"box_stamina\":{:.2},\"box_guard\":{:.2},\
                \"box_daze\":{:.2},\"box_move\":\"{}\",\"box_block\":{},\"box_last\":\"{}\",\"box_foes\":{},\
                \"box_turns\":{},\"box_foe\":\"{}\",\"box_foe_stamina\":{:.2},\"box_foe_guard\":{:.2},\
                \"box_foe_daze\":{:.2},\"box_foe_dist\":{:.1},\"box_foe_down\":{},\"box_kos\":{},\"box_landed\":{},\
                \"box_taken\":{},\"box_wins\":{},\"box_losses\":{},\"box_street\":{:.1},\"bout\":\"{}\",\
                \"bout_count\":{},\"bout_result\":\"{}\",\"onlookers\":{}",
            b.fists,
            b.lock,
            b.me.stance,
            b.me.stamina,
            b.me.guard,
            b.me.daze,
            b.me.mv.map_or("", |m| m.spec().name),
            b.me.block,
            b.last,
            foes,
            turns,
            fstyle,
            fs,
            fg,
            fd,
            fdist,
            fdown,
            b.kos,
            b.landed,
            b.taken,
            b.wins,
            b.losses,
            b.street_t,
            b.bout.as_ref().map_or("", |q| q.stage.key()),
            b.bout.as_ref().filter(|q| q.stage == BoutStage::Count).map_or(0, |q| q.count.floor() as i32 + 1),
            b.result,
            b.watchers.len(),
        ) + &format!(",\"box_ring_jump\":{:.1}", b.ring_jumps.most * 100.0)
    }

    // ------------------------------------------------------------------ making fights

    /// Puts a man in front of the player who is after him: the caller's own from there (a
    /// lad of Mallone's is dressed and named by `gang.rs`).
    pub(crate) fn spawn_fighter(&mut self, sim: &mut Sim, style: Style, x: f32, z: f32) -> Mine<Human> {
        let man = sim.bring_person(HKind::Ped, x, z);
        let (px, pz) = (sim.him().x, sim.him().z);
        if let Some(h) = sim.mine(man) {
            h.look = style.spec().look.taller(h.id % 7);
            h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
            h.node = None;
            h.heading = (px - x).atan2(pz - z);
        }
        self.set_fighter(man.id(), Some(Box::new(Fighter::hostile(style))));
        man
    }

    /// The police came and whoever was fighting him walked off (`box_street`): the fight is over.
    pub fn police_broke_it_up(&self) -> bool {
        self.melted
    }

    /// Somebody is out of the fight for good (a story scene has him back): not squared up to
    /// any more, and the fight camera and the fists' HUD let go of him.
    pub fn boxing_release(&mut self, id: u32) {
        self.set_fighter(id, None);
        if self.lock && self.target == id {
            self.stand_down();
        }
    }

    /// Turns somebody already in the world (a story scene's man, a lad off his bike) into an
    /// opponent: handed over, he is the fight's own from here (the handle is the answer, if he
    /// is still about).
    pub(crate) fn make_hostile(&mut self, sim: &mut Sim, id: u32, style: Style, name: &'static str) -> Option<Mine<Human>> {
        let man = sim.take_on::<Human>(id)?;
        let h = sim.mine(man)?;
        h.pose = 0;
        h.gesture = 0;
        let mut f = Fighter::hostile(style);
        f.name = name;
        self.set_fighter(id, Some(Box::new(f)));
        Some(man)
    }

    /// The harness's `weapon <n>`: he is handed gun `n` (`sim::WEAPONS`) and draws it.
    pub(crate) fn hand_gun(&mut self, sim: &mut Sim, n: usize) {
        sim.rig().him.weapon = n.min(3);
        self.has_gun = true;
        self.fists = false;
    }

    /// Harness: `box spar <style> [n]`, `box bout [style]`, `box venue [name]`, `box auto on|off`,
    /// `box edge <f>`, `box lock`, `box ko`, `box gun 0|1`, `box wind <f>`, `box foe wind|daze|guard <f>`.
    pub fn box_command(&mut self, sim: &mut Sim, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let num = |i: usize, d: f32| a(i).parse::<f32>().unwrap_or(d);
        match a(0) {
            "spar" => {
                let style = Style::from_key(a(1)).unwrap_or(Style::Brawler);
                let n = (num(2, 1.0) as usize).clamp(1, 6);
                let (h, x, z) = (sim.him().heading, sim.him().x, sim.him().z);
                for k in 0..n {
                    let across = (k as f32 - (n - 1) as f32 * 0.5) * 1.5;
                    let (sx, sz) = (x + h.sin() * 4.0 + h.cos() * across, z + h.cos() * 4.0 - h.sin() * across);
                    let st = if a(1) == "mixed" { [Style::Brawler, Style::Boxer, Style::BigLad, Style::Coward][k % 4] } else { style };
                    self.spawn_fighter(sim, st, sx, sz);
                }
            }
            "venue" | "bout" => self.box_venue(sim, args),
            // a passer-by a step in front of him, facing him, and him squared up to them (for
            // looking at somebody hit who was never in it)
            "ped" => {
                // (in front of him, or if that is in a wall behind him or to a side; he turns to them)
                let (x, z) = (sim.him().x, sim.him().z);
                let h = [0.0, PI, PI / 2.0, -PI / 2.0].iter().map(|o| sim.him().heading + o).find(|h| {
                    let (mut cx, mut cz) = (x + h.sin() * 1.1, z + h.cos() * 1.1);
                    sim.world().collide_circle(&mut cx, &mut cz, 0.45).is_none()
                }).unwrap_or(sim.him().heading);
                sim.face_him(h);
                let man = sim.bring_person(HKind::Ped, x + h.sin() * 1.1, z + h.cos() * 1.1);
                if let Some(m) = sim.mine(man) {
                    m.look = HKind::Ped.wear(num(1, 4.0) as u32);
                    m.heading = h + PI;
                }
                self.lock_on(man.id());
                self.fists = true;
            }
            "auto" => self.auto = a(1) != "off",
            "edge" => self.edge = num(1, 1.0),
            // (`box tune pause scaled|a|b`: how the picture's hold on a clean blow is chosen,
            // with the rule `weight`: `boxing/weight.rs`)
            "tune" if a(1) == "pause" => {
                if let Some(p) = weight::Pause::named(a(2)) {
                    self.pause = p;
                }
            }
            "lock" => {
                // (the man in front, or else the nearest on his feet: the harness's `ped` puts
                // people down to the side as well)
                let (px, pz) = (sim.him().x, sim.him().z);
                let near = || sim.people().iter().filter(|h| !h.dead && h.rag.is_none() && !h.actor).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz))).filter(|h| (h.x - px).hypot(h.z - pz) < 12.0).map(|h| h.id);
                if let Some(id) = self.box_pick(sim, 12.0).or_else(near) {
                    self.lock = true;
                    self.target = id;
                    self.fists = true;
                }
            }
            "ko" => {
                if let Some(i) = self.human_index(sim, self.target) {
                    if self.fighter(sim.people()[i].id).is_none() {
                        self.set_fighter(sim.people()[i].id, Some(Box::new(Fighter::new(Style::Bystander))));
                    }
                    // (which way he goes: as the blow that would send him so)
                    if let Some(f) = self.fighter_mut(sim.people()[i].id) {
                        let (kind, dir) = match a(1) {
                            "front" => (Hit::Body, (0.0, -1.0)),
                            "left" => (Hit::Hook, (1.0, -0.3)),
                            "right" => (Hit::Cross, (-1.0, -0.3)),
                            _ => (Hit::Cross, (0.0, -1.0)),
                        };
                        f.react_kind = kind;
                        f.react_dir = dir;
                    }
                    let (dx, dz) = (sim.people()[i].x - sim.him().x, sim.people()[i].z - sim.him().z);
                    let d = dx.hypot(dz).max(0.01);
                    self.knock_down(sim, i, dx / d, dz / d);
                }
            }
            "gun" => {
                self.has_gun = a(1) != "0";
                if !self.has_gun {
                    self.fists = true;
                }
            }
            "wind" => self.me.stamina = num(1, 1.0),
            "daze" => self.me.daze = num(1, 0.0),
            "foe" => self.box_foe(sim, args),
            // everybody who was fighting goes back to being somebody in the street, and the police forget it
            "clear" => {
                let rig = sim.rig();
                for h in rig.people.iter_mut() {
                    if self.fighter(h.id).is_some_and(|f| f.hostile) {
                        h.remove = true;
                    }
                }
                rig.people.retain(|h| !h.remove);
                self.street_over();
                self.me.daze = 0.0;
                self.lock = false;
                self.watchers_release(sim);
                sim.heat = Default::default();
                for c in sim.rig().vehicles.iter_mut() {
                    if let Some(ai) = c.ai.as_mut() {
                        ai.chase = false;
                    }
                }
            }
            _ => {}
        }
    }

    /// `box venue [name]`, `box bout [style]`: the player put at a venue's ring (the one named,
    /// or the nearest), and for `bout` a fair fight begun there.
    fn box_venue(&mut self, sim: &mut Sim, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let want = args[1..].iter().filter(|s| Style::from_key(s).is_none()).cloned().collect::<Vec<_>>().join(" ").to_lowercase();
        let (px, pz) = (sim.him().x, sim.him().z);
        let k = if want.is_empty() { (0..venues().len()).min_by(|a, b| (venues()[*a].x - px).hypot(venues()[*a].z - pz).total_cmp(&(venues()[*b].x - px).hypot(venues()[*b].z - pz))) } else { venues().iter().position(|v| v.name.to_lowercase().contains(&want)) };
        let Some(k) = k else { return };
        let v = &venues()[k];
        sim.make_town_at(v.x, v.z);
        let (x, z) = self.venue_spot(sim, k);
        if let Some(i) = sim.player_car() {
            let rig = sim.rig();
            rig.vehicles[i].driver = crate::sim::Driver::None;
            rig.vehicles[i].hb = true;
        }
        let p = sim.rig().him;
        p.car = None;
        p.rag = None;
        p.board = None;
        p.x = x;
        p.z = z + 1.6;
        p.y = footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y;
        p.heading = PI;
        sim.look_along(PI);
        if a(0) == "bout" {
            let (mut style, mut name, purse) = self.bill();
            if let Some(s) = args[1..].iter().find_map(|s| Style::from_key(s)) {
                style = s;
                name = BILL.iter().find(|b| b.0 == s).map_or("A lad", |b| b.1);
            }
            self.start_bout(sim, x, z, &v.name.clone(), style, name, purse, false);
        }
    }

    /// `box foe wind|daze|guard|near|block|up <f>`, `box foe throw <move>`: the man the player
    /// is squared up to. `near <s> <d>`, with a distance, stands him `d` metres in front of the
    /// player and holds him there for the `s` seconds (without one: a step in front, his feet
    /// his own); `throw jab|cross|hook|body|shove` has him throw that now, if he can.
    fn box_foe(&mut self, sim: &mut Sim, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let num = |i: usize, d: f32| a(i).parse::<f32>().unwrap_or(d);
        if let Some(f) = self.human_index(sim, self.target).and_then(|i| self.fighter_mut(sim.people()[i].id)) {
            match a(1) {
                "wind" => f.stamina = num(2, 1.0),
                "daze" => f.daze = num(2, 0.0),
                "guard" => f.guard = num(2, 1.0),
                // he waits a moment, a step in front of the player (for looking at the moves)
                "near" => {
                    f.think = num(2, 2.0);
                    // (and nothing already on its way)
                    f.mv = None;
                    f.queue = None;
                    f.follow = None;
                    f.held = if a(3).is_empty() { 0.0 } else { num(2, 2.0) };
                }
                // that punch, now (for looking at one taken: which he throws is else his dice's)
                "throw" => {
                    if let Some(mv) = [Move::Jab, Move::Cross, Move::Hook, Move::Body, Move::Shove].into_iter().find(|m| m.spec().name == a(2)) {
                        f.throw(mv);
                    }
                }
                // his guard held up for a while (for looking at a blocked punch)
                "block" => {
                    f.block_t = num(2, 2.0);
                    f.block = true;
                }
                _ => {}
            }
        }
        // he gets up off the floor in this many seconds (for looking at it)
        if a(1) == "up" {
            if let Some(i) = self.human_index(sim, self.target) {
                if let Some(rd) = sim.rig().people[i].rag.as_mut() {
                    rd.t = num(2, 1.5);
                }
            }
        }
        if a(1) == "near" {
            if let Some(i) = self.human_index(sim, self.target) {
                let (px, pz, ph) = (sim.him().x, sim.him().z, sim.him().heading);
                let d = num(3, 1.15);
                let rig = sim.rig();
                let h = &mut rig.people[i];
                h.x = px + ph.sin() * d;
                h.z = pz + ph.cos() * d;
                h.heading = ph + PI;
                h.kx = 0.0;
                h.kz = 0.0;
            }
        }
    }
}

/// The punch or shove the keys ask for this step (`fire`, `alt`: pressed this step, not held):
/// the lead hand, the rear, with the run key the hook and the body shot; the shove only while
/// his hands are up.
fn punch_asked(inp: &Input, fire: bool, alt: bool, hands_up: bool) -> Option<Move> {
    let mut want = None;
    if fire {
        want = Some(if inp.sprint { Move::Hook } else { Move::Jab });
    }
    if alt {
        want = Some(if inp.sprint { Move::Body } else { Move::Cross });
    }
    if inp.shove && hands_up {
        want = Some(Move::Shove);
    }
    want
}

/// The slip the keys ask for this step, squared up (`lock`): to the side he is moving, else a
/// duck (`Fighter::evade`'s kinds).
fn slip_asked(inp: &Input, lock: bool) -> Option<u8> {
    (inp.slip && lock).then(|| if inp.strafe < -0.5 { 1 } else if inp.strafe > 0.5 { 2 } else { 3 })
}

fn e_half(e: u32) -> f32 {
    crate::roads::net().edges[e as usize].class.half()
}

/// Who throws a punch: the player, or one of the men (by his id).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Thrower {
    Him,
    Man(u32),
}

/// A punch has reached its moment: whoever is in front of it takes it. The one place a blow
/// lands, whoever threw it: who it reaches is found here, what it does to the two fighters is
/// `boxing::contact::land`'s to say (`Landed`), and this puts that into the world (the
/// sounds, the picture held and the camera shaken: `blow_shows`) with what only one side does
/// (`on_a_man`, `on_him`).
pub(crate) fn punch_lands(b: &mut Boxing, s: &mut Sim, by: Thrower, mv: Move) {
    let t = &TUNE.reach;
    let sp = mv.spec();
    let (px, pz) = (s.him().x, s.him().z);
    let his = by == Thrower::Him;
    let side = if his { Side::His } else { Side::Theirs };
    // the man: the one in front of the player's punch, or the one whose punch it is
    let i = match by {
        Thrower::Him => {
            let Some(i) = man_in_front(b, s, reach_of(mv)) else {
                b.me.whiff = side.miss_open();
                // (only in a fight: punching the air with nobody about wears nothing, since
                // nothing would make it whole again)
                if b.bout.is_some() || b.street_t > 0.0 {
                    let c = wear::cost(&b.me, mv);
                    wear::wear(&mut b.me, Worn::Missed(c));
                }
                if let Some(v) = tells::swish() {
                    s.show(Fx::Sound { name: "swish", vol: v });
                }
                b.last = format!("{}:miss", sp.name);
                return;
            };
            i
        }
        Thrower::Man(id) => {
            let Some(i) = b.human_index(s, id) else { return };
            i
        }
    };
    let (hx, hz, hh, kind, id) = (s.people()[i].x, s.people()[i].z, s.people()[i].heading, s.people()[i].kind, s.people()[i].id);
    // the blow by the rules, on his fighter and the player's; it goes along (`dx`, `dz`).
    // (`vf`: the man it reached, when it is the player's; a man who threw it has his fighter
    // back at once)
    let (d, dx, dz, hit, vf) = match by {
        Thrower::Him => {
            let mut vf = b.take_fighter(id).unwrap_or_else(|| {
                let mut f = Fighter::new(if kind == HKind::Ped { Style::Bystander } else { Style::Brawler });
                f.calm = 0.0;
                Box::new(f)
            });
            let innocent = !vf.hostile;
            let d = (hx - px).hypot(hz - pz);
            let off = wrap_angle((hx - px).atan2(hz - pz) - s.him().heading).abs();
            let hit = land_at(&mut b.me, &mut vf, mv, b.edge, side, met(mv, d, off));
            (d, (hx - px) / d.max(0.01), (hz - pz) / d.max(0.01), hit, Some((vf, innocent)))
        }
        Thrower::Man(_) => {
            let d = (px - hx).hypot(pz - hz);
            let off = wrap_angle((px - hx).atan2(pz - hz) - hh).abs();
            let Some(mut af) = b.take_fighter(id) else { return };
            // (an officer's truncheon reaches further than a fist, and meets him as a fist
            // would from that much nearer: `Style::reach_more`)
            let stick = af.style.reach_more();
            if !b.on_foot(s) || d > reach_of(mv) + t.slack + stick || off > t.arc {
                af.whiff = side.miss_open();
                let c = wear::cost(&af, mv);
                wear::wear(&mut af, Worn::Missed(c));
                b.set_fighter(id, Some(af));
                if let Some(v) = tells::swish() {
                    s.snd("swish", hx, hz, v);
                }
                return;
            }
            let hit = land_at(&mut af, &mut b.me, mv, 1.0, side, met(mv, (d - stick).max(0.0), off));
            b.set_fighter(id, Some(af));
            if hit.clean.is_some() {
                b.taken_by = (id, 0.0);
            }
            (d, (px - hx) / d.max(0.01), (pz - hz) / d.max(0.01), hit, None)
        }
    };
    blow_shows(b, s, his, mv, &hit, (hx, hz), (dx, dz));
    match vf {
        Some((vf, innocent)) => on_a_man(b, s, i, vf, innocent, &hit, (dx, dz)),
        None => on_him(b, s, &hit, d, (dx, dz)),
    }
}

/// How a punch of `mv` met a man `d` off and `off` radians off its thrower's front: as
/// `contact::quality` says with the rule `glance`, else always square and full worth.
fn met(mv: Move, d: f32, off: f32) -> Quality {
    if compare::on(Rule::Glance) {
        contact::quality(d, off, mv, reach_of(mv) + TUNE.reach.slack)
    } else {
        Quality::FULL
    }
}

/// How far off a punch of `mv` lands, middle to middle, less `Reach::slack`: the book's reach,
/// or with the rule `lunge` a little past the punch's best distance (`footwork::reach`).
fn reach_of(mv: Move) -> f32 {
    if compare::on(Rule::Lunge) {
        footwork::reach(mv) - TUNE.reach.slack
    } else {
        mv.spec().reach
    }
}

/// The man in front of the player's punch, if it reaches anybody: the nearest within its
/// reach and the arc in front of him, the man he is squared up to before another.
fn man_in_front(b: &Boxing, s: &Sim, reach: f32) -> Option<usize> {
    let t = &TUNE.reach;
    let (px, pz, ph) = (s.him().x, s.him().z, s.him().heading);
    let mut best: Option<(usize, f32)> = None;
    for (i, h) in s.people().iter().enumerate() {
        if h.dead || h.rag.is_some() {
            continue;
        }
        let d = (h.x - px).hypot(h.z - pz);
        let off = wrap_angle((h.x - px).atan2(h.z - pz) - ph).abs();
        if d > reach + t.slack || off > t.arc {
            continue;
        }
        let score = d + if b.lock && h.id == b.target { t.squared_up } else { 0.0 };
        if best.map_or(true, |b| score < b.1) {
            best = Some((i, score));
        }
    }
    best.map(|b| b.0)
}

/// What a blow that reached a man does in the world, whoever's it is (`his`: the player's):
/// what is heard where the man stands at (`hx`, `hz`), what the harness is told, and for a
/// clean one the count, the picture held and the camera shaken. It goes along (`dx`, `dz`).
fn blow_shows(b: &mut Boxing, s: &mut Sim, his: bool, mv: Move, hit: &Landed, (hx, hz): (f32, f32), (dx, dz): (f32, f32)) {
    b.action = 0.0;
    for &(name, vol) in &hit.sounds {
        if his {
            s.snd(name, hx, hz, vol);
        } else {
            s.show(Fx::Sound { name, vol });
        }
    }
    if !his && hit.clean.is_some() {
        s.show(Fx::Hurt);
    }
    b.last = format!("{}:{}", mv.spec().name, hit.say);
    if hit.clean.is_some() {
        if his {
            b.landed += 1;
            b.glanced += matches!(hit.outcome, Outcome::Glanced { .. }) as u32;
        } else {
            b.taken += 1;
        }
    }
    let held = b.impact(mv, hit.outcome, dx, dz);
    let weight = compare::on(Rule::Weight);
    if weight && held > 0.0 {
        // (a pad rumbles as long as the picture holds: `gamepad.js`)
        s.show(Fx::Sound { name: "hold", vol: held / 10.0 });
    }
    if let Some(k) = hit.clean.and_then(|c| c.shake) {
        // (the fight camera's own shake while it has the picture; the follow camera's else)
        if weight && b.cam_k > 0.0 {
            b.shake.add(k);
        } else {
            s.shake(k);
        }
    }
}

/// What only a man's blow on the player does: the toast for a guard broken, the player put
/// down, or knocked along the blow's way (`dx`, `dz`) from `d` metres off.
fn on_him(b: &mut Boxing, s: &mut Sim, hit: &Landed, d: f32, (dx, dz): (f32, f32)) {
    let mut knock = hit.knock;
    if hit.outcome == (Outcome::Blocked { broke: true }) {
        s.show(Fx::Toast("GUARD BROKEN".into()));
    }
    if hit.clean.is_some_and(|c| c.down) {
        b.player_down(s, dx, dz, d);
        knock = 0.0;
    }
    if knock > 0.0 {
        s.shove(Whom::Him, dx * knock, dz * knock);
        hit.rock(&mut b.me, local_dir(dx, dz, s.him().heading));
    }
}

/// What only the player's blow on man `i` does (`vf`: his fighter, out of the fight's keeping
/// while the blow was worked out, put back here): a coward or a bystander has had enough,
/// he is knocked along the blow's way (`dx`, `dz`), hitting somebody who was doing nothing
/// to him (`innocent`) is a crime, and a man with no more in him goes down.
fn on_a_man(b: &mut Boxing, s: &mut Sim, i: usize, mut vf: Box<Fighter>, innocent: bool, hit: &Landed, (dx, dz): (f32, f32)) {
    let (px, pz) = (s.him().x, s.him().z);
    let (kind, id) = (s.people()[i].kind, s.people()[i].id);
    if hit.clean.is_some() {
        // a coward has had enough the first time he is properly hit; anybody who was
        // never in it runs
        if matches!(vf.style, Style::Coward) && vf.daze > 0.3 && !vf.bout || vf.style == Style::Bystander {
            vf.out = true;
            s.bolt(id, (px, pz));
        }
        if vf.style == Style::Bystander {
            // somebody who was never in it covers up where he stands a moment before
            // he runs, or runs with an arm up over his head (one in three)
            vf.cower_run = id % 3 == 0;
            vf.cower_len = if vf.cower_run { 0.9 } else { 0.8 + 0.12 * (id % 4) as f32 };
            vf.cower = vf.cower_len;
        }
    }
    if hit.knock > 0.0 {
        s.shove(Whom::Man(id), dx * hit.knock, dz * hit.knock);
        hit.rock(&mut vf, local_dir(dx, dz, s.people()[i].heading));
    }
    if vf.law && hit.clean.is_some() {
        // an officer hit is a crime whatever he was doing (`truncheons.rs`)
        s.crime(18.0, 2);
    }
    if innocent {
        // hitting somebody who was doing nothing to him is a crime, and the town hears of it
        match kind {
            HKind::Ped => s.crime(6.0, 1),
            _ => s.crime(18.0, 2),
        }
        b.tell(s, Event::Mayhem);
        // (somebody who had done nothing to him, hurt with his fists: whoever keeps count is told)
        b.tell(s, Event::Harmed { id, police: kind != HKind::Ped, how: crate::sim::Harm::Fists, dead: false });
        s.scare(px, pz, 9.0);
    }
    b.set_fighter(id, Some(vf));
    if hit.clean.is_some_and(|c| c.down) {
        b.knock_down(s, i, dx, dz);
    }
}

/// A direction on the ground (`dx`, `dz`) in the frame of somebody facing `heading`: x his
/// left, z ahead.
pub(crate) fn local_dir(dx: f32, dz: f32, heading: f32) -> (f32, f32) {
    let (s, c) = (heading.sin(), heading.cos());
    (dx * c - dz * s, dx * s + dz * c)
}

/// How a man goes down from the blow he took last (`Fighter::react_kind`, `react_dir`).
fn fall_kind(f: &Fighter) -> fall::FallKind {
    let (lx, lz) = f.react_dir;
    // (a cross lands on his left and a hook on his right: each carries him a little across)
    let lx = lx + match f.react_kind {
        Hit::Hook => 0.5,
        Hit::Cross => -0.3,
        _ => 0.0,
    };
    fall::kind_for(lx, lz, f.react_kind == Hit::Body, f.react_kind == Hit::Hook)
}

/// What the renderer needs to pose somebody who is fighting, or a lookout on his phone:
/// `boxing::pose` of their state. BOXING HOOK (`render.rs`).
pub fn human_pose(h: &Human, fighter: Option<&Fighter>, signal: u8, t: f32, aim: Option<Aim>) -> Option<crate::boxing::BoxPose> {
    if let Some(f) = fighter {
        if let Some(p) = crate::boxing::pose_aimed(f, t, aim.as_ref()) {
            return Some(p);
        }
    }
    (signal == 1 && h.speed < 0.1).then(|| crate::boxing::phone_pose(t))
}

/// How far past a punch's reach, metres, and past the arc it lands in, radians, the hand stops
/// going to the man it will miss and keeps the book's line (`aim`).
const AIM_FADE: (f32, f32) = (0.25, 0.4);

/// A fighter as he would stand had he not slipped.
fn unslipped(f: &Fighter) -> Fighter {
    Fighter { slip: 0, ..f.clone() }
}

/// The man a punch is on its way to, as he stood when last looked at, how much of the punch
/// goes to him (`Aim::w`), and whether that was at the punch's moment or after (he is not
/// looked at again): what the renderer keeps of a punch from frame to frame (`aim_of_him`,
/// `aim_of_man`).
pub(crate) type Aimed = Option<(Stood, f32, bool)>;

/// The player as a punch has him (`boxing::aim`), posed at the clock `t`: where he stands, as
/// tall as he is, and as his fighting pose holds him. A slip is left out: a punch thrown at a
/// man who slips goes where he was.
pub(crate) fn stood_him(s: &Sim, t: f32) -> Stood {
    let b = of(s);
    let p = s.him();
    let pose = Some(&b.me).filter(|_| b.fists).and_then(|f| crate::boxing::pose(&unslipped(f), t));
    let y = p.y.max(footing::at(p.x, p.z, Asker::Feet, Hint::at(p.y)).y);
    // (he is drawn at full size, with the whole of the hunch: `render::people`)
    Stood::new(v3(p.x, y, p.z), p.heading, 1.0, 1.0, pose.as_ref())
}

/// A man the same way, posed at the clock `t` (his own: `render::people` gives each man a clock
/// of his own).
pub(crate) fn stood_man(s: &Sim, h: &Human, t: f32) -> Stood {
    let pose = of(s).fighter(h.id).and_then(|f| crate::boxing::pose(&unslipped(f), t));
    let y = h.y.max(footing::at(h.x, h.z, Asker::Feet, Hint::at(h.y)).y);
    Stood::new(v3(h.x, y, h.z), h.heading, h.look.size(), h.look.hunch(), pose.as_ref())
}

/// How much of a punch of reach `reach` goes to a man `d` off and `off` radians off the way
/// its thrower faces: all of it where it will land (`punch_lands`' test), none well past that.
fn aim_w(reach: f32, d: f32, off: f32) -> f32 {
    let t = &TUNE.reach;
    let past = |x: f32, over: f32| 1.0 - crate::math::smooth01((x / over).clamp(0.0, 1.0));
    past(d - reach - t.slack, AIM_FADE.0) * past(off - t.arc, AIM_FADE.1)
}

/// Where the player's punch is thrown (the rule `aim`): at the man in front of it, the one it
/// will land on (`man_in_front`), as he is drawn at the render's clock `t`, up to the punch's
/// moment; from then where he was at it (`kept`: the fist stays where it met him, and does not
/// go after a man it has knocked back). None when he throws nothing, at nobody, or with the
/// rule off: the punch goes where the book has it.
pub(crate) fn aim_of_him(s: &Sim, t: f32, kept: &mut Aimed) -> Option<Aim> {
    let b = of(s);
    let Some(mv) = b.me.mv.filter(|_| compare::on(Rule::Aim) && b.fists) else {
        *kept = None;
        return None;
    };
    let done = b.me.mv_done;
    if !done || kept.is_some_and(|k| !k.2) {
        let reach = reach_of(mv);
        let p = s.him();
        let now = man_in_front(b, s, reach + AIM_FADE.0).map(|i| {
            let h = &s.people()[i];
            let (d, off) = ((h.x - p.x).hypot(h.z - p.z), wrap_angle((h.x - p.x).atan2(h.z - p.z) - p.heading).abs());
            (stood_man(s, h, t + h.id as f32), aim_w(reach, d, off), done)
        });
        // (at its moment he is looked at once more, as the blow has him: his head and his
        // shoulders go with it at once, his knees are eased to where it puts them
        // (`render::people::settle_figure`) and are still where they were; how much of it was
        // going to him is as it was)
        *kept = match (now, *kept) {
            (Some(n), Some(k)) if done => Some((n.0.on_the_knees_of(&k.0), k.1, true)),
            (None, Some(k)) if done => Some((k.0, k.1, true)),
            _ => now,
        };
    }
    let (him, w, _) = (*kept)?;
    let me = stood_him(s, t);
    let aim = Aim::of(&me, &him, w);
    // (his body as he stands now, to keep out of: the rule `apart`)
    let now = man_in_front(b, s, reach_of(mv) + AIM_FADE.0).map(|i| stood_man(s, &s.people()[i], t + s.people()[i].id as f32));
    Some(now.map_or(aim, |n| aim.now(&me, &n)))
}

/// Where the punch of the man `h` is thrown: at the player, if he is on his feet in front of
/// it. `kept` and None as `aim_of_him`.
pub(crate) fn aim_of_man(s: &Sim, h: &Human, t: f32, kept: &mut Aimed) -> Option<Aim> {
    let b = of(s);
    let Some((mv, done)) = b.fighter(h.id).and_then(|f| f.mv.map(|mv| (mv, f.mv_done))).filter(|_| compare::on(Rule::Aim)) else {
        *kept = None;
        return None;
    };
    if !done {
        let p = s.him();
        let (d, off) = ((p.x - h.x).hypot(p.z - h.z), wrap_angle((p.x - h.x).atan2(p.z - h.z) - h.heading).abs());
        let w = if b.on_foot(s) { aim_w(reach_of(mv), d, off) } else { 0.0 };
        *kept = (w > 0.0).then(|| (stood_him(s, t), w, false));
    } else if let Some(k) = kept.as_mut().filter(|k| !k.2) {
        *k = (stood_him(s, t).on_the_knees_of(&k.0), k.1, true);
    }
    let (him, w, _) = (*kept)?;
    let me = stood_man(s, h, t + h.id as f32);
    // (the player as he stands now, to keep out of: the rule `apart`)
    Some(Aim::of(&me, &him, w).now(&me, &stood_him(s, t)))
}

pub fn v3z() -> V3 {
    v3(0.0, 0.0, 0.0)
}

/// The fists in the app shell (`feature::Feature`): the `box` commands, the `box_*` snapshot
/// fields, the fight panel (its `fight` panel, `hw.panel`).
pub(crate) struct Fists;

/// The snapshot fields of `Boxing::boxing_snapshot` (harness/docs/fight.md).
const SNAPSHOT_KEYS: &[&str] = &[
    "fists", "box_lock", "box_stance", "box_stamina", "box_guard", "box_daze", "box_move", "box_block", "box_last",
    "box_foes", "box_turns", "box_foe", "box_foe_stamina", "box_foe_guard", "box_foe_daze", "box_foe_dist",
    "box_foe_down", "box_kos", "box_landed", "box_taken", "box_wins", "box_losses", "box_street", "bout",
    "bout_count", "bout_result", "onlookers",
    "box_foe_move", "box_foe_wind", "box_hitstop", "box_keys", "box_keys_shown", "box_story", "box_set",
    "box_ring_jump",
    "box_glanced",
];

impl crate::feature::Feature for Fists {
    fn name(&self) -> &'static str {
        "fight"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["box", "weapon"]
    }

    fn command(&mut self, cx: &mut crate::feature::Cx, line: &str, args: &[&str]) {
        if line.split_whitespace().next() == Some("weapon") {
            // `weapon <0-3>`: he is handed a gun and draws it
            let n = args.iter().find_map(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
            with(cx.sim, |b, s| b.hand_gun(s, n as usize));
            return;
        }
        with(cx.sim, |b, s| b.box_command(s, args));
    }

    /// While the picture is held on a blow the world is not stepped and his keys would go
    /// unread: a press made then is kept (`boxing/buffer.rs`; its clock does not run while no
    /// step is taken) and is done when the picture lets go.
    fn input(&mut self, cx: &mut crate::feature::Cx, inp: &mut Input) {
        if of(&*cx.sim).hitstop > 0.0 && compare::on(Rule::Buffer) {
            mine(cx.sim).held_presses(inp);
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        of(sim).boxing_snapshot(sim)
    }

    fn hud(&mut self, cx: &mut crate::feature::Cx, page: &mut crate::feature::Page) {
        page.panel("fight").fields(&with(cx.sim, |b, s| b.fight_json(s)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxing::TIRED;

    fn sim() -> Sim {
        let mut s = Sim::new(7);
        // an open bit of The Green, nobody else about
        s.rig().people.clear();
        s.rig().vehicles.clear();
        s.rig().him.x = -30.0;
        s.rig().him.z = -45.0;
        s.rig().him.y = ground_y(-30.0, -45.0);
        s.rig().him.heading = 0.0;
        // (one step, so that the new patch's bonus is paid before anything is counted)
        s.step(&Input::default(), 1.0 / 60.0);
        s.rig().people.clear();
        s.rig().vehicles.clear();
        s
    }

    fn run(s: &mut Sim, secs: f32, mut inp: impl FnMut(&Sim, u32) -> Input) {
        for k in 0..(secs * 60.0) as u32 {
            let i = inp(s, k);
            s.step(&i, 1.0 / 60.0);
            // (the population comes back by itself: keep the test to the men in it)
            // (people at places are let go: only a fair fight's ring of onlookers stays)
            let keep: Vec<u32> = s.people().iter().filter(|h| of(&*s).fighter(h.id).is_some() || h.actor || s.crowd.stay(h.id).as_ref().is_some_and(|st| st.idx == u16::MAX)).map(|h| h.id).collect();
            s.rig().people.retain(|h| keep.contains(&h.id));
        }
    }

    /// The key strip: through his first fight; not the next, nor a fair fight soon after, nor
    /// when he squares up again a moment after standing down; again after a long gap; and the
    /// save keeps it.
    #[test]
    fn the_key_strip_shows_in_his_first_fight_and_after_a_long_gap() {
        let mut b = Boxing::default();
        let fight = |b: &mut Boxing, secs: f32, lock: bool| -> bool {
            b.lock = lock;
            let mut seen = false;
            for _ in 0..(secs * 10.0) as u32 {
                b.keys_clock(0.1);
                seen |= b.keys_now;
            }
            seen
        };
        assert!(fight(&mut b, 5.0, true), "his first fight shows the keys");
        assert!(b.keys_now);
        // standing down a moment and squaring up again is the same fight
        fight(&mut b, 2.0, false);
        assert!(fight(&mut b, 3.0, true));
        fight(&mut b, 10.0, false);
        assert!(!b.keys_now);
        assert!(!fight(&mut b, 5.0, true), "the second fight does not");
        fight(&mut b, 2.0, false);
        // (a referee who is nobody's: a handle is only had of the simulation)
        let referee = Sim::new(3).bring_person(HKind::Ped, 0.0, 0.0);
        b.bout = Some(Bout { x: 0.0, z: 0.0, place: String::new(), stage: BoutStage::Round, t: 0.0, opp: 0, referee, purse: 0, style: Style::Brawler, name: "", count: 0.0, player_down: false, away: 0.0, story: false });
        assert!(!fight(&mut b, 5.0, false), "nor a fair fight straight after");
        b.bout = None;
        fight(&mut b, KEYS_GAP + 10.0, false);
        assert!(fight(&mut b, 3.0, true), "twenty minutes on, the keys again");
        assert_eq!(b.keys_shown, 2);
        let mut s = Sim::new(3);
        mine(&mut s).keys_shown = 2;
        mine(&mut s).gap = 300.0;
        let saved = s.extra_save();
        let mut t = Sim::new(3);
        t.extra_load(&saved);
        assert_eq!((of(&t).keys_shown, of(&t).gap), (2, 300.0));
    }

    #[test]
    fn fists_never_kill() {
        let mut s = sim();
        let i = s.spawn_human(HKind::Ped, -30.0, -44.0);
        let (id, hp) = (s.people()[i].id, s.people()[i].hp);
        mine(&mut s).edge = 3.0;
        // five hundred punches of every kind into a man who never asked for it
        let mut thrown = 0;
        // twenty seconds of jabs, crosses, hooks and body shots at him as he runs
        for k in 0..(20 * 60) {
            let mut i = Input::default();
            i.fire = k % 30 < 3;
            i.alt = k % 30 >= 15 && k % 30 < 18;
            i.sprint = k % 60 < 30;
            s.step(&i, 1.0 / 60.0);
            // (keep the test to him and his fists: no police, nobody else)
            s.heat = Default::default();
            s.rig().vehicles.clear();
            s.rig().people.retain(|h| h.id == id);
        }
        // and to be sure of it: straight on to him, a few hundred times, wherever he is
        for n in 0..4000 {
            let Some(i) = s.people().iter().position(|h| h.id == id) else { break };
            if s.people()[i].rag.is_none() {
                s.rig().him.x = s.people()[i].x;
                s.rig().him.z = s.people()[i].z - 1.0;
                s.rig().him.heading = 0.0;
                mine(&mut s).me.stamina = 1.0;
                mine(&mut s).me.mv = None;
                mine(&mut s).me.whiff = 0.0;
                with(&mut s, |b, s| punch_lands(b, s, Thrower::Him, [Move::Jab, Move::Cross, Move::Hook, Move::Body][n % 4]));
                thrown += 1;
            }
            s.step(&Input::default(), 1.0 / 60.0);
            s.heat = Default::default();
            s.rig().vehicles.clear();
            s.rig().people.retain(|h| h.id == id);
        }
        assert!(thrown >= 5, "he was hit {thrown} times");
        let h = s.people().iter().find(|h| h.id == id).expect("he is still in the world");
        assert!(!h.dead, "a man hit with fists is never dead");
        assert_eq!(h.hp, hp, "fists do not touch his health");
        assert!(of(&s).kos >= 2, "he was put on the floor again and again: {}", of(&s).kos);
        assert!(!s.him().dead);
    }

    #[test]
    fn a_man_knocked_out_stays_down_and_gets_up_later() {
        let mut s = sim();
        let id = with(&mut s, |b, s| b.spawn_fighter(s, Style::Brawler, -30.0, -43.9)).id();
        mine(&mut s).fighter_mut(id).unwrap().daze = 0.99;
        mine(&mut s).lock = true;
        mine(&mut s).target = id;
        with(&mut s, |b, s| punch_lands(b, s, Thrower::Him, Move::Cross));
        assert!(s.person(id).unwrap().rag.is_some(), "the cross puts him down");
        assert!(of(&s).fighter(id).unwrap().out, "a brawler in the street does not get up to fight on");
        run(&mut s, 8.0, |_, _| Input::default());
        let h = s.people().iter().find(|h| h.id == id).unwrap();
        assert!(h.rag.is_some() && !h.dead, "eight seconds on he is still down, and alive");
        run(&mut s, 22.0, |_, _| Input::default());
        let h = s.people().iter().find(|h| h.id == id);
        assert!(h.map_or(true, |h| h.rag.is_none() && !h.dead), "half a minute on he is up and away");
    }

    #[test]
    fn a_guard_stops_punches_and_breaks_and_a_slip_makes_them_miss() {
        let mut a = Fighter::hostile(Style::Boxer);
        let mut v = Fighter::hostile(Style::Boxer);
        v.block = true;
        let d0 = v.daze;
        let mut broke = false;
        for _ in 0..12 {
            match resolve(&mut a, &mut v, Move::Cross, 1.0) {
                Outcome::Blocked { broke: b } => broke |= b,
                Outcome::Clean { .. } => break,
                o => panic!("a blocked cross came out as {o:?}"),
            }
            if broke {
                break;
            }
        }
        assert!(broke, "enough crosses on a guard break it");
        assert!(v.stagger > 0.5 && v.broken > 0.0 && v.guard == 0.0);
        assert!(v.daze - d0 < 0.15, "what gets through a guard is little: {}", v.daze - d0);
        // the body shot goes under a guard that is up
        let mut v = Fighter::hostile(Style::Boxer);
        v.block = true;
        let wind = v.stamina;
        assert!(matches!(resolve(&mut a, &mut v, Move::Body, 1.0), Outcome::Clean { .. }));
        assert!(v.stamina < wind, "and takes his wind");
        // slips
        let mut v = Fighter::hostile(Style::Boxer);
        v.evade(1);
        v.slip_t = 0.2;
        assert_eq!(resolve(&mut a, &mut v, Move::Jab, 1.0), Outcome::Slipped);
        assert!(a.whiff > 0.0, "the man who missed is open");
        a.whiff = 0.0;
        assert!(matches!(resolve(&mut a, &mut v, Move::Hook, 1.0), Outcome::Clean { .. }), "a hook finds a man who slips sideways");
        v.slip = 3;
        assert_eq!(resolve(&mut a, &mut v, Move::Hook, 1.0), Outcome::Slipped, "and goes over one who ducks");
        // a counter counts for more
        let (mut v1, mut v2) = (Fighter::hostile(Style::Boxer), Fighter::hostile(Style::Boxer));
        v2.whiff = 0.3;
        resolve(&mut a, &mut v1, Move::Cross, 1.0);
        resolve(&mut a, &mut v2, Move::Cross, 1.0);
        assert!(v2.daze > v1.daze * 1.3);
    }

    #[test]
    fn stamina_and_guard_run_down_in_a_fight_and_come_back() {
        let mut s = sim();
        with(&mut s, |b, s| b.spawn_fighter(s, Style::BigLad, -30.0, -41.0));
        // he holds his guard up and lets the big lad hit it
        run(&mut s, 14.0, |s, _| {
            let mut i = Input::default();
            i.jump = of(s).lock;
            i
        });
        assert!(of(&s).lock, "a man coming for him squares him up without being asked");
        assert!(of(&s).me.guard < 0.95 || of(&s).me.broken > 0.0 || of(&s).taken > 0, "the guard has been worked on: {} (taken {})", of(&s).me.guard, of(&s).taken);
        // now he throws everything he has (at the air: nobody to put him on the floor meanwhile;
        // his wind as it runs down without the rule `bottle`, which keeps it full in a fight)
        compare::set(Rule::Bottle, false);
        s.rig().people.clear();
        s.rig().him.rag = None;
        mine(&mut s).me.stamina = 1.0;
        run(&mut s, 12.0, |_, k| {
            let mut i = Input::default();
            i.fire = k % 8 < 2;
            i.sprint = true;
            i
        });
        assert!(of(&s).me.stamina < 0.5, "twelve seconds of hooks: {} of his wind left", of(&s).me.stamina);
        s.rig().people.clear();
        run(&mut s, 12.0, |_, _| Input::default());
        assert!(of(&s).me.stamina > 0.9 && of(&s).me.guard > 0.9, "left alone he gets it back");
        compare::set(Rule::Bottle, true);
    }

    #[test]
    fn opponents_tire() {
        let mut s = sim();
        let id = with(&mut s, |b, s| b.spawn_fighter(s, Style::Brawler, -30.0, -42.0)).id();
        let mut low = 1.0f32;
        let mut rested = false;
        // the player only covers up; the brawler punches himself out, backs off, comes again
        run(&mut s, 40.0, |s, _| {
            let mut i = Input::default();
            i.jump = true;
            i
        });
        let _ = (&mut low, &mut rested);
        let mut s2 = sim();
        let id2 = with(&mut s2, |b, s| b.spawn_fighter(s, Style::Brawler, -30.0, -42.0)).id();
        for _ in 0..(40 * 60) {
            let mut inp = Input::default();
            inp.jump = true;
            s2.step(&inp, 1.0 / 60.0);
            mine(&mut s2).me.daze = 0.0;
            mine(&mut s2).me.guard = 1.0;
            mine(&mut s2).me.broken = 0.0;
            mine(&mut s2).me.stagger = 0.0;
            with(&mut s2, |b, s| s.rig().people.retain(|h| b.fighter(h.id).is_some()));
            if let Some(f) = s2.people().iter().find(|h| h.id == id2).and_then(|h| of(&s2).fighter(h.id)) {
                low = low.min(f.stamina);
                rested |= f.resting;
            }
        }
        let _ = id;
        assert!(low < TIRED, "forty seconds of swinging at a guard and his wind got down to {low}");
        assert!(rested, "tired, he backs off to get it back");
    }

    #[test]
    fn several_men_take_turns() {
        let mut s = sim();
        for k in 0..3 {
            with(&mut s, |b, s| b.spawn_fighter(s, Style::Brawler, -32.0 + k as f32 * 2.0, -40.0));
        }
        let mut most = 0;
        let mut turns = std::collections::HashSet::new();
        let mut waiting: Vec<f32> = vec![];
        // (the frame each man last had the turn: one stepping back from it is not yet waiting)
        let mut held = std::collections::HashMap::new();
        for f in 0..(30 * 60) {
            let mut inp = Input::default();
            inp.jump = true;
            s.step(&inp, 1.0 / 60.0);
            mine(&mut s).me.daze = 0.0;
            mine(&mut s).me.guard = 1.0;
            mine(&mut s).me.broken = 0.0;
            with(&mut s, |b, s| s.rig().people.retain(|h| b.fighter(h.id).is_some()));
            let holders: Vec<u32> = s.people().iter().filter(|h| of(&s).fighter(h.id).is_some_and(|f| f.token && f.hostile && !f.out)).map(|h| h.id).collect();
            most = most.max(holders.len());
            for id in &holders {
                held.insert(*id, f);
            }
            turns.extend(holders);
            // the others stand off: how far the men waiting their turn are, over the last 3 s
            if f >= 27 * 60 {
                let (px, pz) = (s.him().x, s.him().z);
                let stepping_back = |id: u32| held.get(&id).is_some_and(|t| f - t < 15);
                for h in s.people().iter().filter(|h| of(&s).fighter(h.id).is_some_and(|f| !f.token) && !stepping_back(h.id)) {
                    waiting.push((h.x - px).hypot(h.z - pz));
                }
            }
        }
        assert_eq!(most, 1, "three men: one comes in at a time");
        assert!(turns.len() >= 2, "and the turn goes round: {} of them had it", turns.len());
        // (one whose turn has just ended may still be stepping back: over three seconds, not at
        // one instant, which put a man stepping back at 1.9 m as the traffic about drew otherwise;
        // and the nearest leaves out a man's first quarter second after his turn)
        let mean = waiting.iter().sum::<f32>() / waiting.len().max(1) as f32;
        let near = waiting.iter().fold(f32::MAX, |a, b| a.min(*b));
        assert!(mean > 2.2 && near > 1.0, "the waiting men keep their distance: {mean} on average, {near} at the nearest");
    }

    #[test]
    fn a_fair_fight_is_counted_and_pays_a_purse() {
        let mut s = sim();
        s.hour = 14.0;
        let (cash, rep) = (s.him().cash, s.progress.rep);
        with(&mut s, |b, s| b.start_bout(s, -30.0, -43.0, "The Green", Style::Coward, "Dobber", 15, false));
        assert!(of(&s).watchers() >= 8, "a ring of onlookers: {}", of(&s).watchers());
        mine(&mut s).auto = true;
        mine(&mut s).edge = 2.5;
        let mut counted = 0;
        for _ in 0..(90 * 60) {
            s.step(&Input::default(), 1.0 / 60.0);
            if let Some(b) = of(&s).bout.as_ref() {
                if b.stage == BoutStage::Count {
                    counted = counted.max(b.count as i32);
                }
            }
            if of(&s).result == "won" {
                break;
            }
        }
        assert_eq!(of(&s).result, "won", "the player's corner beats the first man on the bill (last: {})", of(&s).last);
        assert!(counted >= 9, "he was counted out: the count reached {counted}");
        assert_eq!(s.him().cash, cash + 15);
        assert!(s.progress.rep > rep, "standing gained");
        assert!(!s.people().iter().any(|h| h.dead), "nobody died of it");
        assert_eq!(s.heat.level, 0, "a fair fight is nobody's business but theirs");
        // the ring breaks up
        for _ in 0..(8 * 60) {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert!(of(&s).bout.is_none() && of(&s).watchers() == 0);
    }

    #[test]
    fn a_street_fight_brings_the_police_and_the_lads_walk() {
        let mut s = sim();
        with(&mut s, |b, s| b.spawn_fighter(s, Style::BigLad, -30.0, -42.0));
        with(&mut s, |b, s| b.spawn_fighter(s, Style::BigLad, -28.5, -42.0));
        mine(&mut s).auto = true;
        let mut called = false;
        for _ in 0..(30 * 60) {
            s.step(&Input::default(), 1.0 / 60.0);
            mine(&mut s).me.daze = 0.0;
            called |= of(&s).called;
            if called {
                break;
            }
        }
        assert!(called && s.heat.level >= 1, "a fight in the street that goes on gets the police rung");
        // a policeman turns up
        s.spawn_human(HKind::Cop, -30.0, -30.0);
        for _ in 0..120 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        // (the officer, up to him, squares up to him with his truncheon by the rule `arms`,
        // `truncheons.rs`: he is no lad to walk off)
        let lads = |h: &&Human| of(&s).fighter(h.id).is_some_and(|f| !f.law);
        assert!(s.people().iter().filter(lads).all(|h| of(&s).fighter(h.id).unwrap().leave || of(&s).fighter(h.id).unwrap().out || h.rag.is_some()), "the lads back off when the police arrive");
        assert!(s.people().iter().filter(|h| h.kind == HKind::Cop).all(|h| of(&s).fighter(h.id).is_none_or(|f| f.law && !f.leave)), "and the officer does not");
    }

    /// Somebody in the street who was never in it, hit: he takes it (the reaction, the steps),
    /// covers up where he stands a moment, and then runs.
    #[test]
    fn a_passer_by_hit_covers_up_and_then_runs() {
        let mut s = sim();
        with(&mut s, |b, s| b.box_command(s, &["ped", "4"]));
        let id = of(&s).target;
        let at = |s: &Sim| s.people().iter().find(|h| h.id == id).map(|h| (h.x, h.z)).expect("he is there");
        let (px, pz) = (s.him().x, s.him().z);
        let d0 = (at(&s).0 - px).hypot(at(&s).1 - pz);
        assert!((d0 - 1.1).abs() < 0.05, "a step in front of him: {d0:.2}");
        let mut held = false;
        let mut landed = None;
        for k in 0..60 {
            let mut i = Input::default();
            i.fire = k < 2;
            s.step(&i, 1.0 / 60.0);
            if landed.is_none() && of(&s).landed > 0 {
                landed = Some(at(&s));
                let f = of(&s).fighter(id).unwrap();
                assert!(f.react > 0.0 && f.cower > 0.0, "it shows and he covers up");
            }
            held |= of(&s).fighter(id).is_some_and(|f| f.cower > 0.0 && !f.cower_run);
        }
        let hit = landed.unwrap_or_else(|| panic!("the jab missed him: {}", of(&s).last));
        let (x, z) = at(&s);
        if held {
            assert!((x - hit.0).hypot(z - hit.1) < 0.9, "he stands covering up (moved {:.2})", (x - hit.0).hypot(z - hit.1));
        }
        for _ in 0..240 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        let (x, z) = at(&s);
        assert!((x - px).hypot(z - pz) > d0 + 3.0, "and then he runs");
    }

    #[test]
    fn every_venue_is_a_place() {
        let v = venues();
        assert!(v.iter().any(|v| v.fair), "the Fair Field");
        assert!(v.iter().filter(|v| !v.fair).count() >= 3, "behind the pubs");
    }
}
