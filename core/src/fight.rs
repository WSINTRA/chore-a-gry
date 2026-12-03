//! Hand-to-hand fighting in the simulation: the player's fists (the default: a gun is something
//! he has to have found and drawn), squaring up to a man with a camera that holds the two of
//! them, punches that land, are blocked, slipped or miss, opponents who read his guard, tire
//! and take turns when there are several, knockdowns into the ragdoll and getting up, street
//! fights that draw a crowd and then the police, and fair fights for a purse in a ring of
//! onlookers with a referee's count. `boxing.rs` has the fighter's state, the moves and the
//! poses. Hooks in `sim.rs` are marked `BOXING HOOK`.
use crate::footing::{self, Asker, Hint};
use crate::boxing::{Fighter, Hit, Move, Style, RISE};
use crate::ragdoll::fall::{self, Fall};
use crate::crowd::{Act, Spot, Stay};
use crate::math::{V3, v3};
use crate::sim::{Fx, HKind, Human, Input, Look, Phase, Prompt, Sim, Step};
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

/// One frame of the hit-pause (at 60 a second, the fixed step's).
pub(crate) const HITSTOP_FRAME: f32 = 1.0 / 60.0;

/// Seconds of play without a fight after which the key strip is shown again (twenty minutes).
pub(crate) const KEYS_GAP: f32 = 1200.0;

/// The fair-fight venues: the Fair Field and the back of every pub, from the road network's
/// named places (nominal points: `Sim::venue_spot` finds clear ground near each when it is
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
    pub(crate) referee: u32,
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

struct Watcher {
    id: u32,
    old: Option<Stay>,
}

/// The fighting state of the simulation (`Sim::boxing`).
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
    /// A story fight's set piece (`backdrop <mark>` in a scene): where the camera looks, so
    /// that what is there (the viaduct's lit town) is behind the far man.
    pub(crate) backdrop: Option<(f32, f32)>,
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
    /// What last happened, for the harness: "jab:clean", "cross:blocked", "hook:slipped", "ko".
    pub(crate) last: String,
    /// A street fight: how long it has gone on, and whether somebody has rung the police.
    pub(crate) street_t: f32,
    pub(crate) called: bool,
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

    /// The street fight over: nothing kept of it.
    fn street_over(&mut self) {
        self.street_t = 0.0;
        self.called = false;
        self.melted = false;
        self.me.downs = 0;
        self.fallen = 0;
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
        self.me.stamina = 1.0;
        self.me.guard = 1.0;
        self.result = "";
        self.fists = true;
        self.bout = Some(b);
    }

    /// A blow landed clean, going along (`dx`, `dz`): the picture holds on it for a frame or
    /// two (a jab two, a heavy three, one that puts a man down four), and a heavy one, or one
    /// that puts him down, knocks the fight camera a few centimetres along its way.
    fn impact(&mut self, mv: Move, down: bool, dx: f32, dz: f32) {
        let frames = if down { 4.0 } else if mv.heavy() { 3.0 } else { 2.0 };
        self.hitstop = self.hitstop.max(frames * HITSTOP_FRAME);
        if mv.heavy() || down {
            let k = if down { 0.12 } else { 0.07 };
            self.nudge = v3(dx * k, -0.02, dz * k);
        }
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
            backdrop: None,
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
            last: String::new(),
            street_t: 0.0,
            called: false,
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

/// What became of a punch.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Outcome {
    Slipped,
    Blocked { broke: bool },
    Clean { counter: bool, down: bool, daze: f32 },
    Shoved,
}

/// One punch, thrown by `att`, arriving on `vic` (already known to be in reach): the rules of
/// the fight in one place. A guard stops punches to the head and is worn down by them; a slip
/// takes the head out of the way of a straight punch and a duck goes under a hook; the body
/// shot goes under a high guard and takes the wind; a punch that catches a man mid-swing or
/// just after he has missed counts for more.
pub(crate) fn resolve(att: &mut Fighter, vic: &mut Fighter, mv: Move, extra: f32) -> Outcome {
    let sp = mv.spec();
    let power = att.power() * extra;
    if mv == Move::Shove {
        vic.guard = (vic.guard - sp.guard).max(0.0);
        let hard = (vic.mv.is_some() && !vic.mv_done) || vic.tired();
        vic.mv = None;
        vic.queue = None;
        vic.follow = None;
        vic.stagger = vic.stagger.max(if hard { 0.7 } else { 0.3 });
        vic.take(Hit::Shove, if hard { 1.3 } else { 0.8 });
        if hard {
            vic.stumble = vic.stumble.max(0.5);
            vic.stumble_len = vic.stumble;
        }
        att.landed = 1;
        return Outcome::Shoved;
    }
    if vic.slipping() {
        let evades = matches!((mv, vic.slip), (Move::Jab, _) | (Move::Cross, 1 | 2) | (Move::Hook, 3));
        if evades {
            att.whiff = 0.42;
            att.landed = 0;
            return Outcome::Slipped;
        }
    }
    let hurt = vic.style.spec().hurt;
    if vic.block && vic.guard > 0.0 && vic.stagger <= 0.0 && sp.high {
        vic.guard -= sp.guard * power;
        vic.daze = (vic.daze + sp.daze * power * hurt * 0.1).min(0.95);
        vic.take(Hit::Block, sp.guard * power / 0.24);
        att.landed = 2;
        if vic.guard <= 0.0 {
            vic.guard = 0.0;
            vic.broken = 1.5;
            vic.stagger = 0.9;
            vic.block = false;
            // (the guard gone: he is knocked about by it, arms out)
            vic.stumble = 0.55;
            vic.stumble_len = 0.55;
            return Outcome::Blocked { broke: true };
        }
        return Outcome::Blocked { broke: false };
    }
    let counter = vic.whiff > 0.0 || (vic.mv.is_some() && !vic.mv_done);
    let mut d = sp.daze * power * hurt;
    if counter {
        d *= 1.45;
    }
    if !sp.high && vic.block {
        d *= 0.7;
    }
    if !sp.high && vic.slip == 3 {
        d *= 1.4;
    }
    if vic.stagger > 0.0 {
        d *= 1.2;
    }
    vic.daze += d;
    // two clean ones close together take his feet from under him as one heavy one does
    let quick = vic.since_hit < 0.55 && d >= 0.06;
    vic.since_hit = 0.0;
    if !sp.high {
        vic.stamina = (vic.stamina - 0.12 * power).max(0.0);
    }
    vic.take_punch(mv, d);
    att.landed = 1;
    if d >= 0.18 || quick {
        // a stumble (a hook, a counter, the big lad's cross, or two quick ones): he is off
        // balance for a moment and can do nothing about it (`free`), the harder the blow the
        // longer; it counts for nothing else in the fight
        let len = (0.42 + (d - 0.1).max(0.0) * 1.2).min(0.65);
        if vic.stumble < len * 0.5 {
            vic.stumble = len;
            vic.stumble_len = len;
        }
    }
    if d >= 0.09 || counter {
        if vic.mv.is_some() && !vic.mv_done {
            vic.mv = None;
        }
        vic.queue = None;
        vic.follow = None;
    }
    if d >= 0.14 {
        vic.stagger = vic.stagger.max(0.28);
    }
    Outcome::Clean { counter, down: vic.daze >= 1.0, daze: d }
}

/// The men on the bill at a fair fight, easiest first: style, name, purse.
const BILL: [(Style, &str, i64); 4] = [(Style::Coward, "Dobber", 15), (Style::Brawler, "Micky Raw", 30), (Style::Boxer, "The Clerk", 50), (Style::BigLad, "Big Eck", 80)];

/// BOXING's systems in the step (`feature::STEPS`): punches landing, turns, fair fights; the
/// camera holding the two of them when squared up.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| s.update_boxing(dt)), (Phase::Camera, |s, inp, dt| s.box_camera(inp, dt))];
/// BOXING's prompt (`feature::PROMPTS`): a fight to be had.
pub(crate) const PROMPTS: &[Prompt] = &[|s| s.box_prompt()];

impl Sim {
    // ------------------------------------------------------------------ the player's hands

    fn on_foot(&self) -> bool {
        self.player.car.is_none() && self.player.rag.is_none() && !self.player.dead && self.player.board.is_none()
    }

    fn human_index(&self, id: u32) -> Option<usize> {
        if id == 0 {
            return None;
        }
        self.humans.iter().position(|h| h.id == id)
    }

    /// The man he is squared up to, if that still means anything: (index, x, z).
    fn box_target(&self) -> Option<(usize, f32, f32)> {
        if !self.boxing.lock {
            return None;
        }
        let i = self.human_index(self.boxing.target)?;
        let h = &self.humans[i];
        Some((i, h.x, h.z))
    }

    /// BOXING HOOK (`update_player`): squared up, he moves in the frame of the man in front of
    /// him (forward is towards him), not the camera's.
    pub(crate) fn box_frame(&self) -> Option<f32> {
        let (_, x, z) = self.box_target()?;
        if !self.on_foot() {
            return None;
        }
        Some((x - self.player.x).atan2(z - self.player.z))
    }

    /// BOXING HOOK: how fast he moves with his hands up (rocked or getting up: not at all).
    pub(crate) fn box_speed(&self, sp: f32, sprint: bool) -> f32 {
        let me = &self.boxing.me;
        if me.stagger > 0.0 || me.stumble > 0.0 || me.rise > 0.3 {
            return 0.0;
        }
        if me.mv.is_some() {
            return sp.min(1.1);
        }
        if self.boxing.lock {
            return if me.block { 1.5 } else if sprint { 3.3 } else { 2.5 };
        }
        sp
    }

    /// BOXING HOOK: the number keys and the wheel draw a gun only if he has one; G puts it away.
    pub(crate) fn box_weapon_keys(&mut self, inp: &Input) {
        if inp.holster {
            self.boxing.fists = true;
        }
        if inp.weapon.is_some() || inp.wheel != 0 {
            if self.boxing.has_gun {
                self.boxing.fists = false;
            } else if self.boxing.toast_cd <= 0.0 {
                self.boxing.toast_cd = 4.0;
                self.fx.push(Fx::Toast("NO GUN ON YOU. FISTS".into()));
            }
        }
    }

    /// BOXING HOOK: tests and the harness let the player fight by himself. He walks in on the
    /// nearest man who is after him, throws jab, cross, jab, hook, body, and gets his guard up
    /// for most of what he sees coming; punched out, he stands off until he has his wind back.
    pub(crate) fn box_auto(&mut self, inp: &Input) -> Input {
        let mut o = *inp;
        if !self.boxing.auto || !self.on_foot() {
            return o;
        }
        let (px, pz) = (self.player.x, self.player.z);
        // (the men a story scene set on him first: the fight it waits on; then the nearest)
        let story = |id: u32| self.boxing.fighter(id).is_some_and(|f| f.story);
        let near = self.humans.iter().filter(|h| h.rag.is_none() && !h.dead && self.boxing.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave))
            .map(|h| (h.id, (h.x - px).hypot(h.z - pz), self.boxing.fighter(h.id).map(|f| (f.mv.is_some() && !f.mv_done, f.token)).unwrap()))
            .filter(|q| q.1 < 12.0).min_by(|a, b| (a.1 - if story(a.0) { 8.0 } else { 0.0 }).total_cmp(&(b.1 - if story(b.0) { 8.0 } else { 0.0 })));
        let Some((id, d, (coming, _))) = near else { return o };
        if !self.boxing.lock || self.boxing.target != id {
            self.boxing.lock_on(id);
        }
        let hold = self.boxing.bout.as_ref().is_some_and(|b| b.stage != BoutStage::Round);
        // punched out, he gets his wind back before he goes in again, as a man would: throwing
        // whenever he had a breath left kept him tired, every blow at six tenths, and a brawler
        // who had been down once was never put down again (story-05's fight running on for good)
        let wind = self.boxing.me.stamina;
        if wind < crate::boxing::TIRED {
            self.boxing.auto_rest = true;
        } else if wind > 0.6 {
            self.boxing.auto_rest = false;
        }
        let rest = self.boxing.auto_rest;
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
        o.sprint = false;
        o.jump = false;
        o.fire = false;
        o.alt = false;
        if hold {
            o.fwd = 0.0;
            return o;
        }
        self.boxing.auto_t += 1.0;
        let guard = coming && d < 1.5 && (self.time * 7.0) as i32 % 4 != 0;
        if guard {
            o.jump = true;
        } else if d < 1.3 && !rest && self.boxing.me.free() {
            // a press is an edge: the latch in `box_input` sees it come and go
            match self.boxing.auto_n % 5 {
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
            self.boxing.auto_pressed();
        }
        o
    }

    /// BOXING HOOK (`update_player`, on foot or not): what the keys ask of his hands. Returns
    /// true when the fire button is his fists' and not a gun's.
    pub(crate) fn box_input(&mut self, inp: &Input, _dt: f32) -> bool {
        let fists = self.boxing.fists;
        let (fire, alt) = self.boxing.presses(inp.fire, inp.alt);
        if !self.on_foot() {
            return fists;
        }
        // The fight keys are only the fight's while his hands are up (squared up, just thrown a
        // punch, or somebody is coming for him): otherwise Q, V and Space are the moveset's.
        let (px, pz) = (self.player.x, self.player.z);
        let threatened = self.humans.iter().any(|h| h.rag.is_none() && self.boxing.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave) && (h.x - px).hypot(h.z - pz) < 9.0);
        let hands_up = self.boxing.lock || self.boxing.me.up || threatened;
        // Q: square up to the nearest man in front, or stand down
        if inp.lock && hands_up {
            if self.boxing.lock {
                self.boxing.stand_down();
            } else if let Some(id) = self.box_pick(9.0) {
                self.boxing.lock_on(id);
                self.boxing.fists = true;
                self.boxing.orbit = 0.0;
            }
        }
        if !self.boxing.fists {
            return false;
        }
        let me = &mut self.boxing.me;
        me.block = inp.jump && self.boxing.lock && me.mv.is_none() && me.stagger <= 0.0 && me.stumble <= 0.0 && me.broken <= 0.0;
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
        if inp.slip && self.boxing.lock {
            let kind = if inp.strafe < -0.5 { 1 } else if inp.strafe > 0.5 { 2 } else { 3 };
            me.evade(kind);
        }
        if let Some(mv) = want {
            if !me.throw(mv) {
                // asked for while the last hand was still coming back: it follows on
                if me.mv.is_some_and(|m| me.mv_t > m.spec().hit) {
                    me.queue = Some(mv);
                }
            } else {
                self.boxing.up_t = 2.2;
                // a step in behind the punch
                if mv != Move::Shove {
                    let h = self.player.heading;
                    self.player.kx += h.sin() * 1.3;
                    self.player.kz += h.cos() * 1.3;
                }
            }
        }
        true
    }

    /// The man to square up to: the nearest who is after him, else the nearest in front.
    fn box_pick(&self, r: f32) -> Option<u32> {
        let (px, pz, ph) = (self.player.x, self.player.z, self.player.heading);
        let mut best: Option<(u32, f32)> = None;
        for h in &self.humans {
            if h.dead || h.rag.is_some() {
                continue;
            }
            let d = (h.x - px).hypot(h.z - pz);
            if d > r {
                continue;
            }
            let hostile = self.boxing.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave);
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

    fn box_say(&mut self, mv: Move, what: &str) {
        self.boxing.last = format!("{}:{}", mv.spec().name, what);
    }

    /// The player's punch has reached its moment: whoever is in front of it takes it.
    fn player_punch_lands(&mut self, mv: Move) {
        let sp = mv.spec();
        let (px, pz, ph) = (self.player.x, self.player.z, self.player.heading);
        let mut best: Option<(usize, f32)> = None;
        for (i, h) in self.humans.iter().enumerate() {
            if h.dead || h.rag.is_some() {
                continue;
            }
            let d = (h.x - px).hypot(h.z - pz);
            let off = wrap_angle((h.x - px).atan2(h.z - pz) - ph).abs();
            if d > sp.reach + 0.05 || off > 1.0 {
                continue;
            }
            let score = d + if self.boxing.lock && h.id == self.boxing.target { -2.0 } else { 0.0 };
            if best.map_or(true, |b| score < b.1) {
                best = Some((i, score));
            }
        }
        let Some((i, _)) = best else {
            self.boxing.me.whiff = 0.22;
            self.box_say(mv, "miss");
            return;
        };
        let (hx, hz, kind, id) = (self.humans[i].x, self.humans[i].z, self.humans[i].kind, self.humans[i].id);
        let mut vf = self.boxing.take_fighter(self.humans[i].id).unwrap_or_else(|| {
            let mut f = Fighter::new(if kind == HKind::Ped { Style::Bystander } else { Style::Brawler });
            f.calm = 0.0;
            Box::new(f)
        });
        let innocent = !vf.hostile;
        let out = resolve(&mut self.boxing.me, &mut vf, mv, self.boxing.edge);
        let (dx, dz) = ((hx - px) / (hx - px).hypot(hz - pz).max(0.01), (hz - pz) / (hx - px).hypot(hz - pz).max(0.01));
        self.boxing.action = 0.0;
        let mut down = false;
        // how hard he is knocked along the blow's way (the simulation carries him a third of it)
        let mut knock = 0.0;
        match out {
            Outcome::Slipped => self.box_say(mv, "slipped"),
            Outcome::Blocked { broke } => {
                // (duller: knuckles on forearms, no crack, nothing held, the camera left alone)
                self.snd("block", hx, hz, if broke { 1.0 } else { 0.75 });
                self.box_say(mv, if broke { "guard-broken" } else { "blocked" });
                knock = 0.8;
            }
            Outcome::Shoved => {
                self.snd("step", hx, hz, 1.0);
                self.box_say(mv, "shoved");
                knock = 4.2;
            }
            Outcome::Clean { counter, down: d, daze } => {
                // the crack of the knuckles over the thud of it going in (to the body, the
                // breath knocked out of him with it)
                self.snd("punch", hx, hz, (0.45 + daze * 2.0).min(1.0));
                self.snd("thud", hx, hz, 0.5 + daze * 2.5);
                if mv == Move::Body {
                    self.snd("oof", hx, hz, (0.5 + daze * 3.0).min(1.0));
                }
                self.box_say(mv, if d { "down" } else if counter { "counter" } else { "clean" });
                self.boxing.landed += 1;
                knock = 0.6 + daze * 9.0;
                self.boxing.impact(mv, d, dx, dz);
                if mv.heavy() || d {
                    self.cam.shake = self.cam.shake.max(0.1 + daze * 0.5);
                }
                down = d;
                // a coward has had enough the first time he is properly hit; anybody who was
                // never in it runs
                if matches!(vf.style, Style::Coward) && vf.daze > 0.3 && !vf.bout || vf.style == Style::Bystander {
                    vf.out = true;
                    self.humans[i].panic = 9.0;
                    self.humans[i].threat = (px, pz);
                }
                if vf.style == Style::Bystander {
                    // somebody who was never in it covers up where he stands a moment before
                    // he runs, or runs with an arm up over his head (one in three)
                    vf.cower_run = id % 3 == 0;
                    vf.cower_len = if vf.cower_run { 0.9 } else { 0.8 + 0.12 * (id % 4) as f32 };
                    vf.cower = vf.cower_len;
                }
            }
        }
        if knock > 0.0 {
            self.humans[i].kx += dx * knock;
            self.humans[i].kz += dz * knock;
            let dir = local_dir(dx, dz, self.humans[i].heading);
            vf.react_dir = dir;
            vf.shuffle(knock / 3.0, dir, if vf.stumble > 0.0 { 3 } else { 2 });
        }
        if innocent {
            // hitting somebody who was doing nothing to him is a crime, and the town hears of it
            match kind {
                HKind::Ped => self.crime(6.0, 1),
                _ => self.crime(18.0, 2),
            }
            self.prej.mayhem += 1;
            // RECORD HOOK: somebody who had done nothing to him, hurt with his fists
            let hid = self.humans[i].id;
            self.record.harm(hid, kind != HKind::Ped, crate::record::Harm::Fists, false);
            self.scare(px, pz, 9.0);
        }
        self.boxing.set_fighter(self.humans[i].id, Some(vf));
        if down {
            self.knock_down(i, dx, dz);
        }
    }

    /// An opponent's punch has reached its moment: it lands on the player if he is there.
    fn npc_punch_lands(&mut self, id: u32, mv: Move) {
        let Some(i) = self.human_index(id) else { return };
        let sp = mv.spec();
        let (hx, hz, hh) = (self.humans[i].x, self.humans[i].z, self.humans[i].heading);
        let (px, pz) = (self.player.x, self.player.z);
        let d = (px - hx).hypot(pz - hz);
        let off = wrap_angle((px - hx).atan2(pz - hz) - hh).abs();
        let Some(mut af) = self.boxing.take_fighter(self.humans[i].id) else { return };
        if !self.on_foot() || d > sp.reach + 0.05 || off > 1.0 {
            af.whiff = 0.3;
            self.boxing.set_fighter(self.humans[i].id, Some(af));
            return;
        }
        let out = resolve(&mut af, &mut self.boxing.me, mv, 1.0);
        self.boxing.set_fighter(self.humans[i].id, Some(af));
        let (dx, dz) = ((px - hx) / d.max(0.01), (pz - hz) / d.max(0.01));
        self.boxing.action = 0.0;
        let mut knock = 0.0;
        match out {
            Outcome::Slipped => self.box_say(mv, "you-slipped"),
            Outcome::Blocked { broke } => {
                self.fx.push(Fx::Sound { name: "block", vol: if broke { 1.0 } else { 0.8 } });
                self.box_say(mv, if broke { "your-guard-broken" } else { "you-blocked" });
                knock = 0.8;
                if broke {
                    self.fx.push(Fx::Toast("GUARD BROKEN".into()));
                }
            }
            Outcome::Shoved => {
                self.fx.push(Fx::Sound { name: "step", vol: 1.0 });
                self.box_say(mv, "you-shoved");
                knock = 4.2;
            }
            Outcome::Clean { down, daze, .. } => {
                self.fx.push(Fx::Sound { name: "punch", vol: (0.5 + daze * 2.0).min(1.0) });
                self.fx.push(Fx::Sound { name: "thud", vol: (0.5 + daze * 2.5).min(1.0) });
                if mv == Move::Body {
                    self.fx.push(Fx::Sound { name: "oof", vol: (0.5 + daze * 3.0).min(1.0) });
                }
                self.fx.push(Fx::Hurt);
                self.box_say(mv, if down { "you-down" } else { "you-hit" });
                self.boxing.taken += 1;
                knock = 0.6 + daze * 9.0;
                self.boxing.impact(mv, down, dx, dz);
                if mv.heavy() || down {
                    self.cam.shake = self.cam.shake.max(0.15 + daze * 0.8);
                }
                if down {
                    self.player_down(dx, dz, d);
                    knock = 0.0;
                }
            }
        }
        if knock > 0.0 {
            self.player.kx += dx * knock;
            self.player.kz += dz * knock;
            let me = &mut self.boxing.me;
            let dir = local_dir(dx, dz, self.player.heading);
            me.react_dir = dir;
            me.shuffle(knock / 3.0, dir, if me.stumble > 0.0 { 3 } else { 2 });
        }
    }

    /// Puts a man on the floor: the ragdoll takes him, he stays there a while, and whether he
    /// gets up to fight on depends on who he is and how often he has been down. He is not hurt
    /// in his health: fists never kill.
    pub(crate) fn knock_down(&mut self, i: usize, dx: f32, dz: f32) {
        let Some(mut f) = self.boxing.take_fighter(self.humans[i].id) else { return };
        // in a fair fight a man gets up to box on as often as he has it in him (and once more);
        // a story's man, who came for him on purpose, once if he has it in him at all; in the
        // street most stay down the first time
        let ups = if f.bout { f.style.spec().ups + 1 } else if f.story { f.style.spec().ups.min(1) } else { f.style.spec().ups.saturating_sub(1) };
        f.downs += 1;
        f.daze = 0.5;
        f.mv = None;
        f.queue = None;
        f.token = false;
        f.block = false;
        f.stagger = 0.0;
        f.stumble = 0.0;
        f.cower = 0.0;
        f.step_t = 9.0;
        let fell = fall_kind(&f);
        f.fell = Some(fell);
        let stays = f.downs > ups;
        let secs = if stays { self.rngs.fight.range(14.0, 22.0) } else { self.rngs.fight.range(5.2, 7.2) };
        if stays {
            f.out = true;
        }
        let (gang, hostile) = (f.gang, f.hostile);
        self.boxing.set_fighter(self.humans[i].id, Some(f));
        // backwards off his feet, not up into the air
        let h = &mut self.humans[i];
        h.kx = dx * 2.2;
        h.kz = dz * 2.2;
        h.vy = 0.35;
        let (x, z, heading) = (h.x, h.z, h.heading);
        let (px, pz) = (self.player.x, self.player.z);
        self.knock_human(i, secs);
        // (down the way the blow sent him, as a pose: `ragdoll/fall.rs`)
        if let Some(rd) = self.humans[i].rag.as_mut() {
            rd.script = Some(Fall::new(fell, x, z, heading, dx, dz, FALL_CLEAR - (x - px).hypot(z - pz)));
        }
        self.snd("thud", x, z, 1.0);
        self.boxing.ko(hostile);
        if gang && stays {
            self.gang_lad_beaten(i);
        }
        if let Some(b) = self.boxing.bout.as_mut() {
            if b.opp == self.humans[i].id && b.stage == BoutStage::Round {
                b.stage = BoutStage::Count;
                b.count = 0.0;
                b.player_down = false;
            }
        }
    }

    /// The player goes down. In a fair fight he is counted over; in the street the lads have
    /// their say and, the second time, leave him there and go through his pockets. He gets up.
    fn player_down(&mut self, dx: f32, dz: f32, from: f32) {
        let b = &mut self.boxing;
        b.me.downs += 1;
        b.me.daze = 0.45;
        b.me.mv = None;
        b.me.queue = None;
        b.me.block = false;
        b.me.stagger = 0.0;
        b.me.stumble = 0.0;
        b.me.step_t = 9.0;
        b.me.react_dir = local_dir(dx, dz, self.player.heading);
        let fell = fall_kind(&b.me);
        b.me.fell = Some(fell);
        let downs = b.me.downs;
        let mut secs = 3.8;
        let mut robbed = false;
        match b.bout.as_mut().filter(|q| q.stage == BoutStage::Round) {
            Some(q) => {
                q.stage = BoutStage::Count;
                q.count = 0.0;
                q.player_down = true;
                secs = if downs >= 3 { 12.5 } else { 4.4 };
            }
            None => robbed = downs >= 2,
        }
        self.player.kx = dx * 2.2;
        self.player.kz = dz * 2.2;
        self.player.vy = 0.35;
        let (x, z, heading) = (self.player.x, self.player.z, self.player.heading);
        self.knock_player(secs);
        if let Some(rd) = self.player.rag.as_mut() {
            rd.script = Some(Fall::new(fell, x, z, heading, dx, dz, FALL_CLEAR - from));
        }
        self.fx.push(Fx::Sound { name: "thud", vol: 1.0 });
        if robbed {
            let took = (self.player.cash / 10).clamp(0, 60);
            self.player.cash -= took;
            self.boxing.me.downs = 0;
            for h in self.humans.iter_mut() {
                if let Some(f) = self.boxing.fighter_mut(h.id).filter(|f| f.hostile && !f.bout) {
                    f.leave = true;
                }
            }
            self.fx.push(Fx::Toast(if took > 0 { format!("THEY LEFT YOU ON THE FLOOR AND WENT THROUGH YOUR POCKETS: -\u{a3}{}", took) } else { "THEY LEFT YOU ON THE FLOOR".into() }));
            self.gang.threat = (self.gang.threat - 2.0).max(0.0);
        }
    }

    // ------------------------------------------------------------------ an opponent's head

    /// BOXING HOOK (`step`, in place of a person's usual behaviour): one step of somebody with
    /// a fighter's state. Returns false when he is not in a fight just now (hit and running,
    /// beaten, the police): his ordinary behaviour carries on.
    pub(crate) fn fighter_update(&mut self, h: &mut Human, dt: f32) -> bool {
        let Some(mut f) = self.boxing.take_fighter(h.id) else { return false };
        if let Some(mv) = f.tick(dt) {
            if f.hostile {
                self.boxing.pending.push((h.id, mv));
            }
        }
        let (px, pz) = (self.player.x, self.player.z);
        let (dx, dz) = (px - h.x, pz - h.z);
        let d = dx.hypot(dz).max(0.01);
        if !f.hostile || f.out || f.leave {
            return self.fighter_stood_down(h, f, (dx, dz, d), dt);
        }
        h.panic = 0.0;
        let face = dx.atan2(dz);
        let st = f.style.spec();
        let me = &self.boxing.me;
        if me.block {
            f.saw_block = 2.0;
        }
        if me.slip != 0 {
            f.saw_slip = 3.0;
        }
        let bout = self.boxing.bout.as_ref().filter(|_| f.bout).map(|b| (b.x, b.z, b.stage));
        let hold = self.player.rag.is_some() || self.player.dead || self.player.car.is_some() || bout.is_some_and(|b| b.2 != BoutStage::Round);
        f.up = d < 14.0;
        f.block_t = (f.block_t - dt).max(0.0);
        let (mut vx, mut vz) = (0.0f32, 0.0f32);
        let (ux, uz) = (dx / d, dz / d);
        if f.stagger > 0.0 || f.stumble > 0.0 || f.rise > 0.25 {
            f.block = false;
        } else if hold {
            // he waits: a step back from a man on the floor
            f.block = false;
            f.mv = None;
            let want = 3.0;
            if d < want - 0.4 {
                (vx, vz) = (-ux * 1.4, -uz * 1.4);
            } else if d > want + 1.2 && bout.is_none() && (self.player.car.is_none() || f.gang) {
                // (Mallone's lads walk up to the car he is sat in: they mean to have him out)
                let (wx, wz) = Sim::steer_clear(&self.world, h, ux, uz, dt);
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
                let (wx, wz) = if e > 1.0 { Sim::steer_clear(&self.world, h, ex / e, ez / e, dt) } else { (ex / e, ez / e) };
                (vx, vz) = (wx * sp, wz * sp);
            }
        } else {
            (vx, vz) = self.fighter_turn(h, &mut f, (dx, dz, d), dt);
        }
        let was = h.heading;
        Sim::move_human(&self.world, h, vx, vz, dt);
        h.heading = lerp_angle(was, face, (12.0 * dt).min(1.0));
        if let Some((bx, bz, _)) = bout {
            // the ring holds him
            let (rx, rz) = (h.x - bx, h.z - bz);
            let r = rx.hypot(rz);
            if r > RING - 0.9 {
                h.x = bx + rx / r * (RING - 0.9);
                h.z = bz + rz / r * (RING - 0.9);
            }
        }
        self.boxing.set_fighter(h.id, Some(f));
        true
    }

    /// A fighter who is not fighting just now (never hostile, beaten, or leaving it): covering
    /// up, walking off, and in the end somebody in the street again. `to` is the way to the
    /// player and how far. Returns what `fighter_update` does.
    fn fighter_stood_down(&mut self, h: &mut Human, mut f: Box<Fighter>, to: (f32, f32, f32), dt: f32) -> bool {
        let (dx, dz, d) = to;
        f.up = false;
        f.block = false;
        f.token = false;
        if f.cower > 0.0 && !f.cower_run && h.rag.is_none() {
            // covering up where he stands (the blow still carries him), then he runs
            Sim::move_human(&self.world, h, 0.0, 0.0, dt);
            self.boxing.set_fighter(h.id, Some(f));
            return true;
        }
        f.calm += dt;
        let walk_off = f.leave && !f.out && f.hostile;
        if walk_off {
            // away from him, not running: it is over for now
            h.panic = 0.0;
            Sim::move_human(&self.world, h, -dx / d * 2.3, -dz / d * 2.3, dt);
        }
        if (f.calm > 25.0 && f.daze < 0.05) || d > 70.0 || (walk_off && d > 32.0) {
            // back to being somebody in the street
            h.node = None;
            return walk_off;
        }
        self.boxing.set_fighter(h.id, Some(f));
        return walk_off;
    }

    /// A fighter whose turn it is: his footwork about the player (the speed he moves at is
    /// returned), what he thinks to do every so often (`fighter_decide`), and a coward's way
    /// out. `to` is the way to the player and how far.
    fn fighter_turn(&mut self, h: &mut Human, f: &mut Fighter, to: (f32, f32, f32), dt: f32) -> (f32, f32) {
        let (dx, dz, d) = to;
        let (px, pz) = (self.player.x, self.player.z);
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
            f.strafe = self.rngs.fight.sign();
            f.strafe_t = self.rngs.fight.range(1.2, 2.8);
        }
        let fwd = if d > want + 0.1 {
            if d > 4.5 { 3.7 } else { st.speed }
        } else if d < want - 0.22 {
            -st.speed * 0.8
        } else {
            0.0
        };
        let lat = if d < 2.3 && f.mv.is_none() { f.strafe * 0.7 } else { 0.0 };
        // coming in on him, he goes round what stands between them (a bench, a wall's end):
        // straight at him, the two of them stood either side of it for good, neither able to
        // reach the other, and the fight never ended (story-05)
        let (ax, az) = if fwd > 0.0 && d > 1.6 { Sim::steer_clear(&self.world, h, ux, uz, dt) } else { (ux, uz) };
        (vx, vz) = (ax * fwd + uz * lat, az * fwd - ux * lat);
        if f.mv.is_some() {
            vx *= 0.35;
            vz *= 0.35;
        }
        f.block = f.block_t > 0.0 || (f.resting && d < 2.2);
        f.think -= dt;
        if f.think <= 0.0 {
            f.think = st.think * self.rngs.fight.range(0.8, 1.3) * if f.tired() { 1.4 } else { 1.0 };
            fighter_decide(f, &self.boxing.me, &mut self.rngs.fight, d);
        }
        // a coward who sees the others go down, or has been caught, wants out (a story's
        // coward, egged on, only once he has been caught himself: he has his go first)
        if f.style == Style::Coward && !f.bout && (f.daze > 0.3 || (self.boxing.fallen > 0 && !f.story)) {
            f.out = true;
            h.panic = 9.0;
            h.threat = (px, pz);
        }
        (vx, vz)
    }

    // ------------------------------------------------------------------ the step

    /// BOXING HOOK (`step`, after everybody has moved): the player's own clocks, the punches
    /// that land this step, who he is squared up to, whose turn it is among several, the street
    /// fight's crowd and the police, and the fair fight.
    pub(crate) fn update_boxing(&mut self, dt: f32) {
        self.boxing.clocks(dt);
        let on_foot = self.on_foot();
        // a hand that was asked for while the last was coming back
        if self.boxing.me.mv.is_none() {
            if let Some(q) = self.boxing.me.queue.take() {
                if on_foot {
                    self.boxing.me.throw(q);
                }
            }
        }
        let land = self.boxing.me.tick(dt);
        if !on_foot {
            let me = &mut self.boxing.me;
            me.mv = None;
            me.block = false;
            me.slip = 0;
        }
        if let (Some(mv), true) = (land, on_foot) {
            self.player_punch_lands(mv);
        }
        for (id, mv) in std::mem::take(&mut self.boxing.pending) {
            self.npc_punch_lands(id, mv);
        }
        // up off the floor
        let down = self.player.rag.is_some();
        if self.boxing.was_down && !down && !self.player.dead {
            self.boxing.me.rise = RISE;
        }
        self.boxing.was_down = down;
        for h in self.humans.iter_mut() {
            if let Some(f) = self.boxing.fighter_mut(h.id) {
                let d = h.rag.is_some();
                if f.was_down && !d && !h.dead {
                    f.rise = RISE;
                }
                f.was_down = d;
            }
        }
        self.box_lock(dt);
        self.box_turns(dt);
        self.box_street(dt);
        self.update_bout(dt);
        let b = &mut self.boxing;
        b.me.up = on_foot && b.fists && (b.lock || b.up_t > 0.0 || b.me.mv.is_some());
        if b.keys_clock(dt) {
            // (the save remembers that he has been shown the keys)
            self.jobs.dirty = true;
        }
    }

    /// Keeps the lock on a man who is still there to be fought, moves it to the next when he
    /// goes down, and puts it on by itself when somebody comes for him.
    fn box_lock(&mut self, dt: f32) {
        let (px, pz) = (self.player.x, self.player.z);
        if !self.on_foot() {
            self.boxing.lock = false;
            return;
        }
        let live = |h: &Human| !h.dead && h.rag.is_none();
        let after = |h: &Human| live(h) && self.boxing.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave);
        let nearest = self.humans.iter().filter(|h| after(h)).map(|h| (h.id, (h.x - px).hypot(h.z - pz))).min_by(|a, b| a.1.total_cmp(&b.1));
        if self.boxing.lock {
            // (one a story scene has back, whose fight is over, lets him go too)
            let ok = self.human_index(self.boxing.target).map(|i| &self.humans[i]).is_some_and(|h| live(h) && !h.actor && (h.x - px).hypot(h.z - pz) < 15.0 && !self.boxing.fighter(h.id).is_some_and(|f| f.out || f.leave));
            if ok {
                self.boxing.lock_lost = 0.0;
            } else if let Some((id, _)) = nearest.filter(|n| n.1 < 10.0) {
                self.boxing.target = id;
            } else {
                self.boxing.losing_lock(dt);
            }
        } else if self.boxing.nolock <= 0.0 && self.boxing.fists {
            if let Some((id, _)) = nearest.filter(|n| n.1 < 4.5) {
                self.boxing.lock_on(id);
                self.boxing.orbit = 0.0;
            }
        }
    }

    /// Several men on one: they do not all come at once. One (two when there are four or more)
    /// has the turn and comes in; the rest keep a circle, spread round it, and wait.
    fn box_turns(&mut self, dt: f32) {
        let (px, pz) = (self.player.x, self.player.z);
        let mut ring: Vec<(usize, f32, f32)> = vec![];
        for (i, h) in self.humans.iter().enumerate() {
            if h.dead || h.rag.is_some() {
                continue;
            }
            let Some(f) = self.boxing.fighter(h.id) else { continue };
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
            let f = self.boxing.fighter_mut(self.humans[i].id).unwrap();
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
            let next = ring.iter().filter(|q| self.boxing.fighter(self.humans[q.0].id).is_some_and(|f| !f.token && f.turn_cd <= 0.0 && f.stagger <= 0.0)).min_by(|a, b| a.1.total_cmp(&b.1)).map(|q| q.0);
            let Some(i) = next else { break };
            let len = self.rngs.fight.range(3.5, 6.5);
            let f = self.boxing.fighter_mut(self.humans[i].id).unwrap();
            f.token = true;
            f.turn_t = 0.0;
            f.turn_len = len;
            holders += 1;
        }
        // the waiting men spread themselves round him
        for k in 0..n {
            let (i, _, a) = ring[k];
            if self.boxing.fighter(self.humans[i].id).is_some_and(|f| f.token) {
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
            let f = self.boxing.fighter_mut(self.humans[i].id).unwrap();
            if !f.placed {
                f.placed = true;
                f.angle = a;
            }
            f.drift = if near.0 < 1.1 { 0.7 * if near.1 >= 0.0 { 1.0 } else { -1.0 } } else { 0.12 * if f.drift >= 0.0 { 1.0 } else { -1.0 } };
        }
    }

    /// A fight in the street: people near scatter or stop to watch, after a while somebody
    /// rings the police, and when the police come the lads walk and it is the player they want.
    fn box_street(&mut self, dt: f32) {
        let (px, pz) = (self.player.x, self.player.z);
        if self.boxing.bout.is_some() {
            self.boxing.street_t = 0.0;
            return;
        }
        let foes = self.humans.iter().filter(|h| !h.dead && h.rag.is_none() && (h.x - px).hypot(h.z - pz) < 12.0 && self.boxing.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave)).count();
        if foes > 0 && self.boxing.action < 5.0 {
            if self.boxing.street_t == 0.0 {
                self.scare(px, pz, 5.5);
                self.watchers_gather(px, pz, 7.5, 6, 0);
            }
            if self.boxing.street_on(dt) {
                if self.heat.level == 0 {
                    self.fx.push(Fx::Toast("SOMEBODY'S RUNG THE POLICE. IT'LL BE YOU THEY WANT".into()));
                    self.crime(4.0, 1);
                }
            }
        } else if self.boxing.street_t > 0.0 {
            if self.boxing.street_quiet(dt) {
                self.watchers_release();
            }
        }
        // the police are here: whoever was fighting him walks away from it, unremarked
        if self.heat.level > 0 && foes > 0 {
            let law = self.cars.iter().any(|c| c.kind.is_cop() && c.driver != crate::sim::Driver::None && (c.x - px).hypot(c.z - pz) < 45.0) || self.humans.iter().any(|h| h.kind != HKind::Ped && !h.dead && (h.x - px).hypot(h.z - pz) < 45.0);
            if law {
                for h in self.humans.iter_mut() {
                    if let Some(f) = self.boxing.fighter_mut(h.id).filter(|f| f.hostile && !f.bout) {
                        f.leave = true;
                    }
                }
                if self.boxing.melt() {
                    self.fx.push(Fx::Toast("THE LADS WALK OFF. NOBODY STOPS THEM. THE POLICE WANT YOU".into()));
                }
            }
        }
    }

    // ------------------------------------------------------------------ onlookers

    /// People near come and stand round: those within 40 m are drawn from the street and the
    /// places (the crowd system keeps them: they carry a `Stay` at their place on the ring, and
    /// get their own back afterwards); if there are fewer than `least`, more walk up.
    fn watchers_gather(&mut self, cx: f32, cz: f32, r: f32, most: usize, least: usize) {
        let mut near: Vec<(usize, f32)> = self.humans.iter().enumerate()
            .filter(|(_, h)| h.kind == HKind::Ped && !h.actor && !h.dead && h.rag.is_none() && self.boxing.fighter(h.id).is_none() && h.panic <= 0.0 && !self.boxing.watchers.iter().any(|w| w.id == h.id))
            .map(|(i, h)| (i, (h.x - cx).hypot(h.z - cz))).filter(|q| q.1 < 40.0 && q.1 > 1.5)
            .collect();
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        near.truncate(most);
        let cell = cell_of(cx, cz);
        let mut k = self.boxing.watchers.len();
        let place = |k: usize, total: usize| {
            let a = k as f32 / total.max(1) as f32 * 2.0 * PI + 0.4;
            let rr = r + (k % 2) as f32 * 0.75;
            (cx + a.sin() * rr, cz + a.cos() * rr, a + PI)
        };
        let total = near.len().max(least).max(most.min(8));
        for (i, _) in near {
            let (x, z, face) = place(k, total);
            let h = &mut self.humans[i];
            let old = self.crowd.take_stay(h.id);
            self.crowd.set_stay(h.id, Some(Stay { cell, idx: u16::MAX, spot: Spot { x, z, face, act: Act::Stand, r: 1.5, when: 15, kit: crate::crowd::Kit::Plain }, to: (x, z), t: 3.0, dodge: 0.0, dodge_dir: (0.0, 0.0) }));
            self.boxing.watchers.push(Watcher { id: h.id, old });
            k += 1;
        }
        while k < least {
            let (x, z, face) = place(k, total);
            let a = self.rngs.fight.range(0.0, 2.0 * PI);
            let (sx, sz) = (cx + a.sin() * 15.0, cz + a.cos() * 15.0);
            let i = self.spawn_human(HKind::Ped, sx, sz);
            let h = &mut self.humans[i];
            h.y = footing::at(sx, sz, Asker::Walker, Hint::NONE).y;
            self.crowd.set_stay(h.id, Some(Stay { cell, idx: u16::MAX, spot: Spot { x, z, face, act: Act::Stand, r: 1.5, when: 15, kit: crate::crowd::Kit::Plain }, to: (x, z), t: 3.0, dodge: 0.0, dodge_dir: (0.0, 0.0) }));
            self.boxing.watchers.push(Watcher { id: h.id, old: None });
            k += 1;
        }
    }

    /// The crowd breaks up: everybody back to what they were doing.
    fn watchers_release(&mut self) {
        for w in std::mem::take(&mut self.boxing.watchers) {
            if let Some(h) = self.humans.iter_mut().find(|h| h.id == w.id) {
                self.crowd.set_stay(h.id, w.old);
                h.node = None;
                h.pose = 0;
            }
        }
    }

    pub fn watchers(&self) -> usize {
        self.boxing.watchers.len()
    }

    // ------------------------------------------------------------------ fair fights

    /// Clear ground for a venue's ring, near its nominal point (found once its cells exist).
    pub(crate) fn venue_spot(&mut self, k: usize) -> (f32, f32) {
        if let Some(p) = self.boxing.spots.get(&k) {
            return *p;
        }
        let v = &venues()[k];
        if !self.world.cells.contains_key(&cell_of(v.x, v.z)) {
            return (v.x, v.z);
        }
        let best = self.clear_ring(v.x, v.z);
        self.boxing.spots.insert(k, best);
        best
    }

    /// Clear ground for a ring near a point: nothing that stops a man, no road.
    pub(crate) fn clear_ring(&self, x0: f32, z0: f32) -> (f32, f32) {
        let v = Venue { name: String::new(), x: x0, z: z0, fair: false };
        let mut best = (v.x, v.z);
        'search: for ring in 0..9 {
            let n = if ring == 0 { 1 } else { 8 };
            for j in 0..n {
                let a = j as f32 / n as f32 * 2.0 * PI + ring as f32 * 0.4;
                let (x, z) = (v.x + a.sin() * ring as f32 * 3.0, v.z + a.cos() * ring as f32 * 3.0);
                // clear if nothing pushes a ring-sized circle, or a man at its middle, anywhere
                let (mut qx, mut qz) = (x, z);
                self.world.collide_circle(&mut qx, &mut qz, RING + 0.4);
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
    pub(crate) fn bout_offer(&mut self) -> Option<usize> {
        if self.boxing.bout.is_some() || !self.on_foot() || self.heat.level > 0 || self.boxing.street_t > 0.0 || self.jobs.active.is_some() {
            return None;
        }
        let (px, pz) = (self.player.x, self.player.z);
        let k = venues().iter().position(|v| (v.x - px).abs() < 40.0 && (v.z - pz).abs() < 40.0)?;
        let (x, z) = self.venue_spot(k);
        ((x - px).hypot(z - pz) < RING + 1.5).then_some(k)
    }

    /// Who is next on the bill, and for how much.
    pub(crate) fn bill(&self) -> (Style, &'static str, i64) {
        let (s, n, p) = BILL[(self.boxing.wins % 4) as usize];
        (s, n, p + 10 * (self.boxing.wins / 4) as i64)
    }

    /// BOXING HOOK (`update_player`): F at a venue takes the fight on offer.
    pub(crate) fn box_use(&mut self) -> bool {
        let Some(k) = self.bout_offer() else { return false };
        let (x, z) = self.venue_spot(k);
        let (style, name, purse) = self.bill();
        self.start_bout(x, z, &venues()[k].name.clone(), style, name, purse, false);
        true
    }

    /// Makes a fair fight at a point: the other man steps out, a referee, the ring comes round.
    pub(crate) fn start_bout(&mut self, x: f32, z: f32, place: &str, style: Style, name: &'static str, purse: i64, story: bool) {
        self.end_bout();
        let (px, pz) = (self.player.x, self.player.z);
        // he stands across the middle of the ring from the player
        let (mut ux, mut uz) = (x - px, z - pz);
        let l = ux.hypot(uz);
        if l < 0.5 {
            (ux, uz) = (0.0, 1.0);
        } else {
            (ux, uz) = (ux / l, uz / l);
        }
        let (ox, oz) = (x + ux * 1.4, z + uz * 1.4);
        let i = self.spawn_human(HKind::Ped, ox, oz);
        let mut f = Fighter::hostile(style);
        f.bout = true;
        f.token = true;
        f.name = name;
        let h = &mut self.humans[i];
        h.look = style.spec().look;
        h.y = footing::at(ox, oz, Asker::Walker, Hint::NONE).y;
        h.heading = (-ux).atan2(-uz);
        self.boxing.set_fighter(h.id, Some(Box::new(f)));
        let opp = h.id;
        let (rx, rz) = (x - uz * (RING - 1.0), z + ux * (RING - 1.0));
        let j = self.spawn_human(HKind::Ped, rx, rz);
        let h = &mut self.humans[j];
        h.look = Look::town(7, 2);
        h.actor = true;
        h.y = footing::at(rx, rz, Asker::Walker, Hint::NONE).y;
        h.heading = (x - rx).atan2(z - rz);
        let referee = h.id;
        self.watchers_release();
        self.watchers_gather(x, z, RING, 10, 8);
        self.boxing.begin_bout(Bout { x, z, place: place.to_string(), stage: BoutStage::Gather, t: 0.0, opp, referee, purse, style, name, count: 0.0, player_down: false, away: 0.0, story });
        if story {
            // (a story's fight: the scene has said who he is)
            self.fx.push(Fx::Toast(format!("A FAIR FIGHT: {}", name.to_uppercase())));
        } else {
            self.fx.push(Fx::Big(name.to_uppercase(), format!("A fair fight. Purse \u{a3}{}", purse)));
        }
    }

    /// A fair fight with somebody already in the world (a story scene's man): he walks into the
    /// ring at (x, z) and squares up; the story reads `boxing.result`. No purse of its own.
    pub fn bout_with(&mut self, id: u32, x: f32, z: f32, place: &str, style: Style, name: &'static str) {
        if self.human_index(id).is_none() {
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        let (x, z) = self.clear_ring(x, z);
        // he steps into the ring from the side he came
        let (mut vx, mut vz) = (x - px, z - pz);
        let l = vx.hypot(vz);
        (vx, vz) = if l < 0.5 { (0.0, 1.0) } else { (vx / l, vz / l) };
        if self.player.car.is_none() {
            let p = &mut self.player;
            p.x = x - vx * 1.4;
            p.z = z - vz * 1.4;
            p.y = footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y;
            p.heading = vx.atan2(vz);
            p.rag = None;
        }
        let (px, pz) = (self.player.x, self.player.z);
        self.start_bout(x, z, place, style, name, 0, true);
        // the man the bout made steps aside for the scene's own
        let Some(b) = self.boxing.bout.as_mut() else { return };
        let made = b.opp;
        b.opp = id;
        self.humans.retain(|h| h.id != made);
        let Some(i) = self.human_index(id) else { return };
        let (mut ux, mut uz) = (x - px, z - pz);
        let l = ux.hypot(uz);
        (ux, uz) = if l < 0.5 { (0.0, 1.0) } else { (ux / l, uz / l) };
        let mut f = Fighter::hostile(style);
        f.bout = true;
        f.token = true;
        f.name = name;
        let h = &mut self.humans[i];
        h.actor = false;
        h.gesture = 0;
        h.pose = 0;
        self.acting.set_perf(h.id, Default::default());
        h.rag = None;
        h.x = x + ux * 1.4;
        h.z = z + uz * 1.4;
        h.y = footing::at(h.x, h.z, Asker::Walker, Hint::NONE).y;
        h.heading = (-ux).atan2(-uz);
        self.boxing.set_fighter(h.id, Some(Box::new(f)));
    }

    /// Clears a fair fight away: the referee and the other man go back to being people.
    pub fn end_bout(&mut self) {
        let Some(b) = self.boxing.bout.take() else { return };
        for h in self.humans.iter_mut() {
            if h.id == b.referee {
                h.actor = false;
                h.gesture = 0;
                h.node = None;
            }
            if h.id == b.opp {
                if let Some(f) = self.boxing.fighter_mut(h.id) {
                    f.bout = false;
                    f.out = true;
                }
            }
        }
        self.watchers_release();
        self.fx.push(Fx::ClearBig);
    }

    fn update_bout(&mut self, dt: f32) {
        let Some(mut b) = self.boxing.bout.take() else { return };
        b.t += dt;
        let (px, pz) = (self.player.x, self.player.z);
        let opp = self.human_index(b.opp);
        let Some(oi) = opp else {
            // the other man has gone (tidied away): no fight
            self.boxing.bout = Some(b);
            self.end_bout();
            return;
        };
        let (ox, oz, o_down) = (self.humans[oi].x, self.humans[oi].z, self.humans[oi].rag.is_some());
        let p_down = self.player.rag.is_some();
        // the referee keeps to the edge, looking at the men, and points when he counts
        if let Some(ri) = self.human_index(b.referee) {
            let r = &mut self.humans[ri];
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
                    self.fx.push(Fx::ClearBig);
                    self.fx.push(Fx::Toast("FIGHT".into()));
                    self.fx.push(Fx::Sound { name: "click", vol: 1.0 });
                }
            }
            BoutStage::Round => {
                // walking out of the ring is giving it up
                if (px - b.x).hypot(pz - b.z) > RING + 2.5 {
                    b.away += dt;
                    if b.away > 3.0 {
                        b.stage = BoutStage::Lost;
                        b.t = 0.0;
                        self.fx.push(Fx::Toast("YOU WALKED OUT OF THE RING. NO PURSE".into()));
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
                    self.fx.push(Fx::Toast("BOX ON".into()));
                } else if b.count >= 10.0 {
                    b.stage = if b.player_down { BoutStage::Lost } else { BoutStage::Won };
                    b.t = 0.0;
                    if b.stage == BoutStage::Won {
                        self.boxing.wins += 1;
                        self.boxing.result = "won";
                        if !b.story {
                            self.player.cash += b.purse;
                            self.jobs.rep += 3;
                            self.jobs.dirty = true;
                            self.prej.fair_wins += 1;
                            self.fx.push(Fx::Big("OUT".into(), format!("The purse is yours: \u{a3}{}. Your name goes round", b.purse)));
                            self.fx.push(Fx::Sound { name: "discover", vol: 1.0 });
                        }
                    } else {
                        self.boxing.losses += 1;
                        self.boxing.result = "lost";
                        if !b.story {
                            self.fx.push(Fx::Big("COUNTED OUT".into(), "No purse. He'll fight you again".into()));
                        }
                    }
                }
            }
            BoutStage::Won | BoutStage::Lost => {
                if self.boxing.result.is_empty() {
                    self.boxing.result = if b.stage == BoutStage::Won { "won" } else { "lost" };
                    if b.stage == BoutStage::Lost {
                        self.boxing.losses += 1;
                    }
                }
                if b.t > 5.0 {
                    self.boxing.bout = Some(b);
                    self.end_bout();
                    self.boxing.me.downs = 0;
                    return;
                }
            }
        }
        self.boxing.bout = Some(b);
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
    pub(crate) fn box_camera(&mut self, inp: &Input, dt: f32) {
        let target = self.box_target().filter(|_| self.on_foot());
        let was = self.boxing.cam_k;
        let k = &mut self.boxing.cam_k;
        *k = (*k + if target.is_some() { 3.5 } else { -3.5 } * dt).clamp(0.0, 1.0);
        self.boxing.nudge *= (-12.0 * dt).exp();
        let Some((ti, tx, tz)) = target else { return };
        let k = *k;
        self.boxing.orbit = (self.boxing.orbit - inp.mdx * 0.0024).clamp(-1.5, 1.5);
        let (px, pz) = (self.player.x, self.player.z);
        let sep = (tx - px).hypot(tz - pz);
        let base = (tx - px).atan2(tz - pz);
        let crowd = self.humans.iter().filter(|h| self.boxing.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave) && (h.x - px).hypot(h.z - pz) < 8.0).count();
        let story = self.boxing.fighter(self.humans[ti].id).is_some_and(|f| f.story);
        let (mx, mz) = (px + (tx - px) * 0.5, pz + (tz - pz) * 0.5);
        let set = self.boxing.backdrop.filter(|_| story && crowd <= 1);
        let (want, dist, high) = match set {
            Some((bx, bz)) => {
                // along the line from the man further from the backdrop to the nearer, a little
                // off it so that the near man does not hide the far one, kept within 0.6 rad of
                // looking straight at the backdrop
                let toward = (bx - mx).atan2(bz - mz);
                let p_far = (px - bx).hypot(pz - bz) > (tx - bx).hypot(tz - bz);
                let line = if p_far { base } else { base + PI };
                let off = wrap_angle(line + 0.4 - toward).clamp(-0.6, 0.6);
                (toward + off + self.boxing.orbit * 0.5, 2.0 + sep.min(4.0) * 0.5, 1.52)
            }
            None => (base + 0.75 + self.boxing.orbit, 2.45 + sep.min(4.0) * 0.55 + if crowd > 1 { 1.3 } else { 0.0 }, 1.62 + if crowd > 1 { 0.6 } else { 0.0 }),
        };
        let gy = ground_y(mx, mz);
        let look = v3(mx, gy + 1.22, mz);
        // nobody standing in the lens (a fair fight's ring of onlookers): of the headings round
        // the one wanted, the clear one nearest where the camera already is; if none is clear,
        // the wanted one, come in short of whoever is in the way
        let tid = self.humans[ti].id;
        let blocker = |yaw: f32| -> Option<f32> {
            let (dx, dz) = (-yaw.sin(), -yaw.cos());
            self.humans
                .iter()
                .filter(|h| h.id != tid && !h.dead && h.rag.is_none())
                .filter_map(|h| {
                    let (rx, rz) = (h.x - mx, h.z - mz);
                    let along = rx * dx + rz * dz;
                    let across = (rx * dz - rz * dx).abs();
                    (along > 0.4 && along < dist + 0.5 && across < 0.5).then_some(along)
                })
                .min_by(|a, b| a.total_cmp(b))
        };
        let cur = if was <= 0.0 { want } else { self.boxing.cam_yaw };
        let pick = [0.0f32, 0.45, -0.45, 0.9, -0.9, 1.35, -1.35]
            .iter().map(|o| want + o * if set.is_some() { 0.6 } else { 1.0 })
            .filter(|y| blocker(*y).is_none()).min_by(|a, b| (wrap_angle(a - cur).abs() + 0.3 * wrap_angle(a - want).abs()).total_cmp(&(wrap_angle(b - cur).abs() + 0.3 * wrap_angle(b - want).abs())));
        let short = if pick.is_none() { blocker(want).map(|a| (a - 0.45).max(1.1)) } else { None };
        let want = pick.unwrap_or(want);
        // (eased, from where it is when the fight begins)
        let b = &mut self.boxing;
        b.cam_yaw = if was <= 0.0 { want } else { lerp_angle(b.cam_yaw, want, (5.0 * dt).min(1.0)) };
        let yaw = b.cam_yaw;
        let dist = short.map_or(dist, |s| s.min(dist));
        let off = v3(-yaw.sin() * dist, high - 1.22, -yaw.cos() * dist);
        let len = off.norm();
        let dir = off / len;
        let d = self.world.cast_sphere(look, dir, len, 0.3).map_or(len, |t| (t - 0.05).max(0.7));
        let mut pos = look + dir * d;
        pos.y = pos.y.max(ground_y(pos.x, pos.z) + 0.35);
        // the blow: the nudge, and a small shake
        let shake = self.cam.shake * 0.12;
        let t = self.time * 47.0;
        pos += self.boxing.nudge + v3(t.sin(), (t * 1.7).cos(), (t * 1.3).sin()) * shake;
        let cam = &mut self.cam;
        cam.yaw = lerp_angle(cam.yaw, yaw, (6.0 * dt).min(1.0));
        cam.pitch += (0.2 - cam.pitch) * (4.0 * dt).min(1.0);
        let e = k * k * (3.0 - 2.0 * k);
        cam.pos += (pos - cam.pos) * e;
        cam.target += (look + self.boxing.nudge * 0.5 - cam.target) * e;
    }

    /// BOXING HOOK (`step`): the prompt at a venue.
    pub(crate) fn box_prompt(&mut self) -> Option<&'static str> {
        self.bout_offer().map(|_| "Take the fight")
    }

    /// Where the ring is drawn on the ground, when one is near: the venue the player is at
    /// or the fight going on.
    pub fn ring_at(&mut self) -> Option<(f32, f32)> {
        if let Some(b) = self.boxing.bout.as_ref() {
            return Some((b.x, b.z));
        }
        let (px, pz) = (self.player.x, self.player.z);
        let k = venues().iter().position(|v| (v.x - px).abs() < 90.0 && (v.z - pz).abs() < 90.0)?;
        if !self.world.cells.contains_key(&cell_of(venues()[k].x, venues()[k].z)) {
            return None;
        }
        Some(self.venue_spot(k))
    }

    /// The man the HUD shows opposite the player: (name, wind, guard, daze).
    fn foe_view(&self) -> Option<(String, f32, f32, f32, f32, bool, &'static str)> {
        let i = self.human_index(self.boxing.target).filter(|_| self.boxing.lock)?;
        let h = &self.humans[i];
        let f = self.boxing.fighter(h.id)?;
        let name = if !f.name.is_empty() { f.name.to_string() } else if f.gang { "Mallone's lad".to_string() } else { f.style.spec().name.to_string() };
        Some((name, f.stamina, f.guard, f.daze, (h.x - self.player.x).hypot(h.z - self.player.z), h.rag.is_some(), f.style.spec().name))
    }

    /// A story's fight is on: a man a story scene set on him is still in it and near, or the
    /// fair fight is a story's (the page leaves the map and the rest of the HUD out of it).
    pub(crate) fn story_fight(&self) -> bool {
        let (px, pz) = (self.player.x, self.player.z);
        self.boxing.bout.as_ref().is_some_and(|b| b.story) || self.humans.iter().any(|h| !h.dead && (h.x - px).hypot(h.z - pz) < 20.0 && self.boxing.fighter(h.id).is_some_and(|f| f.story && f.hostile && !f.out && !f.leave))
    }

    /// What the page shows of the fight (its `fight` panel, `hw.panel`): the player's wind (and
    /// guard and head, which the page leaves to the bodies), the man in front of him, the fair
    /// fight's stage and count, whether to show the key strip (`keys`: his first fight, or
    /// after a long gap), and whether it is a story's fight (`story`: no map, the HUD cut to
    /// the bars) and its set piece (`set`). A JSON fragment (no braces).
    pub fn fight_json(&mut self) -> String {
        let mut o = String::new();
        let story = self.story_fight();
        let b = &self.boxing;
        let on = b.me.up || b.bout.is_some() || b.me.daze > 0.02;
        let _ = write!(o, "\"on\":{},\"lock\":{},\"fists\":{},\"st\":{:.2},\"gd\":{:.2},\"dz\":{:.2},\"block\":{},\"keys\":{},\"story\":{},\"set\":{}", on, b.lock, b.fists, b.me.stamina, b.me.guard, b.me.daze.min(1.0), b.me.block, b.keys_now, story, story && b.backdrop.is_some());
        if let Some((name, st, gd, dz, _, down, _)) = self.foe_view() {
            let _ = write!(o, ",\"foe\":{{\"name\":\"{}\",\"st\":{:.2},\"gd\":{:.2},\"dz\":{:.2},\"down\":{}}}", name, st, gd, dz.min(1.0), down);
        }
        if let Some(q) = b.bout.as_ref() {
            let count = if q.stage == BoutStage::Count { q.count.floor() as i32 + 1 } else { 0 };
            let _ = write!(o, ",\"bout\":{{\"stage\":\"{}\",\"count\":{},\"purse\":{},\"name\":\"{}\",\"place\":\"{}\",\"you\":{}}}", q.stage.key(), count.min(10), q.purse, q.name, q.place.replace('"', "'"), q.player_down);
        }
        if let Some((x, z)) = self.ring_at() {
            let (_, name, purse) = self.bill();
            let _ = write!(o, ",\"venue\":[{:.0},{:.0},\"{}\",{}]", x, z, name, purse);
        }
        o
    }

    /// Snapshot fields for the harness (a JSON fragment starting with a comma).
    pub fn boxing_snapshot(&self) -> String {
        let b = &self.boxing;
        let foes = self.humans.iter().filter(|h| !h.dead && h.rag.is_none() && self.boxing.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave)).count();
        let turns = self.humans.iter().filter(|h| h.rag.is_none() && self.boxing.fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave && f.token)).count();
        let foe = self.foe_view();
        let (fs, fg, fd, fdist, fdown, fstyle) = foe.as_ref().map_or((0.0, 0.0, 0.0, -1.0, false, ""), |f| (f.1, f.2, f.3, f.4, f.5, f.6));
        let ff = self.boxing.fighter(self.boxing.target).filter(|_| b.lock);
        format!(
            ",\"box_foe_move\":\"{}\",\"box_foe_wind\":{:.2},\"box_hitstop\":{},\"box_keys\":{},\"box_keys_shown\":{},\"box_story\":{},\"box_set\":{}",
            ff.and_then(|f| f.mv).map_or("", |m| m.spec().name),
            ff.map_or(0.0, |f| f.winding()),
            (b.hitstop / HITSTOP_FRAME - 0.01).ceil().max(0.0) as i32,
            b.keys_now,
            b.keys_shown,
            self.story_fight(),
            self.story_fight() && b.backdrop.is_some(),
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
        )
    }

    // ------------------------------------------------------------------ making fights

    /// Puts a man in front of the player who is after him. Returns his index.
    pub fn spawn_fighter(&mut self, style: Style, x: f32, z: f32) -> usize {
        let i = self.spawn_human(HKind::Ped, x, z);
        let h = &mut self.humans[i];
        h.look = style.spec().look.taller(h.id % 7);
        h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        h.node = None;
        h.heading = (self.player.x - x).atan2(self.player.z - z);
        self.boxing.set_fighter(h.id, Some(Box::new(Fighter::hostile(style))));
        i
    }

    /// The police came and whoever was fighting him walked off (`box_street`): the fight is over.
    pub fn police_broke_it_up(&self) -> bool {
        self.boxing.melted
    }

    /// Somebody is out of the fight for good (a story scene has him back): not squared up to
    /// any more, and the fight camera and the fists' HUD let go of him.
    pub fn boxing_release(&mut self, id: u32) {
        self.boxing.set_fighter(id, None);
        if self.boxing.lock && self.boxing.target == id {
            self.boxing.stand_down();
        }
    }

    /// Turns somebody already in the world (a story scene's man) into an opponent.
    pub fn make_hostile(&mut self, id: u32, style: Style, name: &'static str) {
        if let Some(h) = self.humans.iter_mut().find(|h| h.id == id) {
            let mut f = Fighter::hostile(style);
            f.name = name;
            self.boxing.set_fighter(h.id, Some(Box::new(f)));
            h.pose = 0;
            h.gesture = 0;
        }
    }

    /// The harness's `weapon <n>`: he is handed gun `n` (`sim::WEAPONS`) and draws it.
    pub(crate) fn hand_gun(&mut self, n: usize) {
        self.player.weapon = n.min(3);
        self.boxing.has_gun = true;
        self.boxing.fists = false;
    }

    /// What he has in his hands, for the HUD: its name and the rounds left (-1 for his fists).
    pub(crate) fn in_hand(&self) -> (&'static str, i32) {
        let p = &self.player;
        if self.boxing.fists {
            ("Fists", -1)
        } else {
            (crate::sim::WEAPONS[p.weapon].name, p.ammo[p.weapon])
        }
    }

    /// Harness: `box spar <style> [n]`, `box bout [style]`, `box venue [name]`, `box auto on|off`,
    /// `box edge <f>`, `box lock`, `box ko`, `box gun 0|1`, `box wind <f>`, `box foe wind|daze|guard <f>`.
    pub fn box_command(&mut self, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let num = |i: usize, d: f32| a(i).parse::<f32>().unwrap_or(d);
        match a(0) {
            "spar" => {
                let style = Style::from_key(a(1)).unwrap_or(Style::Brawler);
                let n = (num(2, 1.0) as usize).clamp(1, 6);
                let (h, x, z) = (self.player.heading, self.player.x, self.player.z);
                for k in 0..n {
                    let across = (k as f32 - (n - 1) as f32 * 0.5) * 1.5;
                    let (sx, sz) = (x + h.sin() * 4.0 + h.cos() * across, z + h.cos() * 4.0 - h.sin() * across);
                    let st = if a(1) == "mixed" { [Style::Brawler, Style::Boxer, Style::BigLad, Style::Coward][k % 4] } else { style };
                    self.spawn_fighter(st, sx, sz);
                }
            }
            "venue" | "bout" => self.box_venue(args),
            // a passer-by a step in front of him, facing him, and him squared up to them (for
            // looking at somebody hit who was never in it)
            "ped" => {
                // (in front of him, or if that is in a wall behind him or to a side; he turns to them)
                let (x, z) = (self.player.x, self.player.z);
                let h = [0.0, PI, PI / 2.0, -PI / 2.0].iter().map(|o| self.player.heading + o).find(|h| {
                    let (mut cx, mut cz) = (x + h.sin() * 1.1, z + h.cos() * 1.1);
                    self.world.collide_circle(&mut cx, &mut cz, 0.45).is_none()
                }).unwrap_or(self.player.heading);
                self.player.heading = h;
                let i = self.spawn_human(HKind::Ped, x + h.sin() * 1.1, z + h.cos() * 1.1);
                self.humans[i].look = HKind::Ped.wear(num(1, 4.0) as u32);
                self.humans[i].heading = h + PI;
                let id = self.humans[i].id;
                self.boxing.lock_on(id);
                self.boxing.fists = true;
            }
            "auto" => self.boxing.auto = a(1) != "off",
            "edge" => self.boxing.edge = num(1, 1.0),
            "lock" => {
                // (the man in front, or else the nearest on his feet: the harness's `ped` puts
                // people down to the side as well)
                let (px, pz) = (self.player.x, self.player.z);
                let near = || self.humans.iter().filter(|h| !h.dead && h.rag.is_none() && !h.actor).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz))).filter(|h| (h.x - px).hypot(h.z - pz) < 12.0).map(|h| h.id);
                if let Some(id) = self.box_pick(12.0).or_else(near) {
                    self.boxing.lock = true;
                    self.boxing.target = id;
                    self.boxing.fists = true;
                }
            }
            "ko" => {
                if let Some(i) = self.human_index(self.boxing.target) {
                    if self.boxing.fighter(self.humans[i].id).is_none() {
                        self.boxing.set_fighter(self.humans[i].id, Some(Box::new(Fighter::new(Style::Bystander))));
                    }
                    // (which way he goes: as the blow that would send him so)
                    if let Some(f) = self.boxing.fighter_mut(self.humans[i].id) {
                        let (kind, dir) = match a(1) {
                            "front" => (Hit::Body, (0.0, -1.0)),
                            "left" => (Hit::Hook, (1.0, -0.3)),
                            "right" => (Hit::Cross, (-1.0, -0.3)),
                            _ => (Hit::Cross, (0.0, -1.0)),
                        };
                        f.react_kind = kind;
                        f.react_dir = dir;
                    }
                    let (dx, dz) = (self.humans[i].x - self.player.x, self.humans[i].z - self.player.z);
                    let d = dx.hypot(dz).max(0.01);
                    self.knock_down(i, dx / d, dz / d);
                }
            }
            "gun" => {
                self.boxing.has_gun = a(1) != "0";
                if !self.boxing.has_gun {
                    self.boxing.fists = true;
                }
            }
            "wind" => self.boxing.me.stamina = num(1, 1.0),
            "daze" => self.boxing.me.daze = num(1, 0.0),
            "foe" => self.box_foe(args),
            // everybody who was fighting goes back to being somebody in the street, and the police forget it
            "clear" => {
                for h in self.humans.iter_mut() {
                    if self.boxing.fighter(h.id).is_some_and(|f| f.hostile) {
                        h.remove = true;
                    }
                }
                self.humans.retain(|h| !h.remove);
                self.boxing.street_over();
                self.boxing.me.daze = 0.0;
                self.boxing.lock = false;
                self.watchers_release();
                self.heat = Default::default();
                for c in self.cars.iter_mut() {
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
    fn box_venue(&mut self, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let want = args[1..].iter().filter(|s| Style::from_key(s).is_none()).cloned().collect::<Vec<_>>().join(" ").to_lowercase();
        let (px, pz) = (self.player.x, self.player.z);
        let k = if want.is_empty() { (0..venues().len()).min_by(|a, b| (venues()[*a].x - px).hypot(venues()[*a].z - pz).total_cmp(&(venues()[*b].x - px).hypot(venues()[*b].z - pz))) } else { venues().iter().position(|v| v.name.to_lowercase().contains(&want)) };
        let Some(k) = k else { return };
        let v = &venues()[k];
        self.world.ensure(v.x, v.z, 10_000);
        self.absorb_fresh_cells();
        let (x, z) = self.venue_spot(k);
        if let Some(i) = self.player_car() {
            self.cars[i].driver = crate::sim::Driver::None;
            self.cars[i].hb = true;
        }
        let p = &mut self.player;
        p.car = None;
        p.rag = None;
        p.board = None;
        p.x = x;
        p.z = z + 1.6;
        p.y = footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y;
        p.heading = PI;
        self.cam.yaw = PI;
        if a(0) == "bout" {
            let (mut style, mut name, purse) = self.bill();
            if let Some(s) = args[1..].iter().find_map(|s| Style::from_key(s)) {
                style = s;
                name = BILL.iter().find(|b| b.0 == s).map_or("A lad", |b| b.1);
            }
            self.start_bout(x, z, &v.name.clone(), style, name, purse, false);
        }
    }

    /// `box foe wind|daze|guard|near|block|up <f>`: the man the player is squared up to.
    fn box_foe(&mut self, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let num = |i: usize, d: f32| a(i).parse::<f32>().unwrap_or(d);
        if let Some(f) = self.human_index(self.boxing.target).and_then(|i| self.boxing.fighter_mut(self.humans[i].id)) {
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
            if let Some(rd) = self.human_index(self.boxing.target).and_then(|i| self.humans[i].rag.as_mut()) {
                rd.t = num(2, 1.5);
            }
        }
        if a(1) == "near" {
            if let Some(i) = self.human_index(self.boxing.target) {
                let (px, pz, ph) = (self.player.x, self.player.z, self.player.heading);
                let h = &mut self.humans[i];
                h.x = px + ph.sin() * 1.15;
                h.z = pz + ph.cos() * 1.15;
                h.heading = ph + PI;
                h.kx = 0.0;
                h.kz = 0.0;
            }
        }
    }
}

/// What a fighter whose turn it is does when he has thought (`Sim::fighter_turn`): out of the
/// way of a blow of the player's (`me`) he sees coming, or his guard up; else a punch of his
/// own, by what he has seen of the player and his style, thrown if the player `d` off is in
/// its reach.
fn fighter_decide(f: &mut Fighter, me: &Fighter, rng: &mut crate::math::Rng, d: f32) {
    let st = f.style.spec();
let coming = me.mv.filter(|m| !me.mv_done && d < m.spec().reach + 0.15);
let r = rng.f();
if let (Some(mv), true) = (coming, f.free()) {
    // he sees it coming: out of the way of it if he is that sort, or his hands up
    if r < st.slip && !f.tired() {
        let kind = match mv {
            Move::Hook => 3,
            Move::Body | Move::Shove => 0,
            _ => {
                if rng.chance(0.5) { 1 } else { 2 }
            }
        };
        if kind == 0 {
            f.block_t = 0.5;
        } else {
            f.evade(kind);
        }
    } else if r < st.slip + st.block {
        f.block_t = 0.6;
    }
} else if f.free() && !f.resting && f.block_t <= 0.0 {
    let open = me.whiff > 0.0 || me.stagger > 0.0 || me.broken > 0.0;
    let pick = if let Some(m) = f.follow.take() {
        m
    } else if open {
        if r < 0.6 { Move::Cross } else { Move::Hook }
    } else if me.block || f.saw_block > 1.2 {
        // he reads a high guard: under it, or push it about, or round the side
        if r < 0.5 { Move::Body } else if r < 0.75 { Move::Shove } else { Move::Hook }
    } else if f.saw_slip > 0.0 {
        if r < 0.5 { Move::Hook } else { Move::Body }
    } else {
        match f.style {
            Style::Boxer | Style::Ladjo => {
                if r < 0.55 {
                    if rng.chance(0.5) {
                        f.follow = Some(Move::Cross);
                    }
                    Move::Jab
                } else if r < 0.8 {
                    Move::Cross
                } else {
                    Move::Body
                }
            }
            Style::Brawler => {
                if r < 0.45 { Move::Hook } else if r < 0.8 { Move::Cross } else if r < 0.9 { Move::Jab } else { Move::Shove }
            }
            Style::BigLad => {
                if r < 0.4 { Move::Cross } else if r < 0.65 { Move::Hook } else if r < 0.9 { Move::Shove } else { Move::Body }
            }
            _ => {
                if r < 0.7 { Move::Jab } else { Move::Shove }
            }
        }
    };
    // the brawler swings from a shade too far off; the others wait for the range
    let slack = if f.style == Style::Brawler { 0.1 } else { -0.04 };
    if d <= pick.spec().reach + slack {
        f.throw(pick);
    } else if d <= Move::Jab.spec().reach - 0.04 && f.style != Style::BigLad {
        f.throw(Move::Jab);
    }
}
}

fn e_half(e: u32) -> f32 {
    crate::roads::net().edges[e as usize].class.half()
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
pub fn human_pose(h: &Human, fighter: Option<&Fighter>, signal: u8, t: f32) -> Option<crate::boxing::BoxPose> {
    if let Some(f) = fighter {
        if let Some(p) = crate::boxing::pose(f, t) {
            return Some(p);
        }
    }
    (signal == 1 && h.speed < 0.1).then(|| crate::boxing::phone_pose(t))
}

pub fn v3z() -> V3 {
    v3(0.0, 0.0, 0.0)
}

/// The fists in the app shell (`feature::Feature`): the `box` commands, the `box_*` snapshot
/// fields, the fight panel (its `fight` panel, `hw.panel`).
pub(crate) struct Fists;

/// The snapshot fields of `Sim::boxing_snapshot` (harness/docs/fight.md).
const SNAPSHOT_KEYS: &[&str] = &[
    "fists", "box_lock", "box_stance", "box_stamina", "box_guard", "box_daze", "box_move", "box_block", "box_last",
    "box_foes", "box_turns", "box_foe", "box_foe_stamina", "box_foe_guard", "box_foe_daze", "box_foe_dist",
    "box_foe_down", "box_kos", "box_landed", "box_taken", "box_wins", "box_losses", "box_street", "bout",
    "bout_count", "bout_result", "onlookers",
    "box_foe_move", "box_foe_wind", "box_hitstop", "box_keys", "box_keys_shown", "box_story", "box_set",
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
            cx.sim.hand_gun(n as usize);
            return;
        }
        cx.sim.box_command(args);
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        sim.boxing_snapshot()
    }

    fn hud(&mut self, cx: &mut crate::feature::Cx, page: &mut crate::feature::Page) {
        page.panel("fight").fields(&cx.sim.fight_json());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxing::TIRED;

    fn sim() -> Sim {
        let mut s = Sim::new(7);
        // an open bit of The Green, nobody else about
        s.humans.clear();
        s.cars.clear();
        s.player.x = -30.0;
        s.player.z = -45.0;
        s.player.y = ground_y(-30.0, -45.0);
        s.player.heading = 0.0;
        // (one step, so that the new patch's bonus is paid before anything is counted)
        s.step(&Input::default(), 1.0 / 60.0);
        s.humans.clear();
        s.cars.clear();
        s
    }

    fn run(s: &mut Sim, secs: f32, mut inp: impl FnMut(&Sim, u32) -> Input) {
        for k in 0..(secs * 60.0) as u32 {
            let i = inp(s, k);
            s.step(&i, 1.0 / 60.0);
            // (the population comes back by itself: keep the test to the men in it)
            // (people at places are let go: only a fair fight's ring of onlookers stays)
            s.humans.retain(|h| s.boxing.fighter(h.id).is_some() || h.actor || s.crowd.stay(h.id).as_ref().is_some_and(|st| st.idx == u16::MAX));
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
        b.bout = Some(Bout { x: 0.0, z: 0.0, place: String::new(), stage: BoutStage::Round, t: 0.0, opp: 0, referee: 0, purse: 0, style: Style::Brawler, name: "", count: 0.0, player_down: false, away: 0.0, story: false });
        assert!(!fight(&mut b, 5.0, false), "nor a fair fight straight after");
        b.bout = None;
        fight(&mut b, KEYS_GAP + 10.0, false);
        assert!(fight(&mut b, 3.0, true), "twenty minutes on, the keys again");
        assert_eq!(b.keys_shown, 2);
        let mut s = Sim::new(3);
        s.boxing.keys_shown = 2;
        s.boxing.gap = 300.0;
        let saved = s.extra_save();
        let mut t = Sim::new(3);
        t.extra_load(&saved);
        assert_eq!((t.boxing.keys_shown, t.boxing.gap), (2, 300.0));
    }

    #[test]
    fn fists_never_kill() {
        let mut s = sim();
        let i = s.spawn_human(HKind::Ped, -30.0, -44.0);
        let (id, hp) = (s.humans[i].id, s.humans[i].hp);
        s.boxing.edge = 3.0;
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
            s.cars.clear();
            s.humans.retain(|h| h.id == id);
        }
        // and to be sure of it: straight on to him, a few hundred times, wherever he is
        for n in 0..4000 {
            let Some(i) = s.humans.iter().position(|h| h.id == id) else { break };
            if s.humans[i].rag.is_none() {
                s.player.x = s.humans[i].x;
                s.player.z = s.humans[i].z - 1.0;
                s.player.heading = 0.0;
                s.boxing.me.stamina = 1.0;
                s.boxing.me.mv = None;
                s.boxing.me.whiff = 0.0;
                s.player_punch_lands([Move::Jab, Move::Cross, Move::Hook, Move::Body][n % 4]);
                thrown += 1;
            }
            s.step(&Input::default(), 1.0 / 60.0);
            s.heat = Default::default();
            s.cars.clear();
            s.humans.retain(|h| h.id == id);
        }
        assert!(thrown >= 5, "he was hit {thrown} times");
        let h = s.humans.iter().find(|h| h.id == id).expect("he is still in the world");
        assert!(!h.dead, "a man hit with fists is never dead");
        assert_eq!(h.hp, hp, "fists do not touch his health");
        assert!(s.boxing.kos >= 2, "he was put on the floor again and again: {}", s.boxing.kos);
        assert!(!s.player.dead);
    }

    #[test]
    fn a_man_knocked_out_stays_down_and_gets_up_later() {
        let mut s = sim();
        let i = s.spawn_fighter(Style::Brawler, -30.0, -43.9);
        let id = s.humans[i].id;
        s.boxing.fighter_mut(s.humans[i].id).unwrap().daze = 0.99;
        s.boxing.lock = true;
        s.boxing.target = id;
        s.player_punch_lands(Move::Cross);
        assert!(s.humans[i].rag.is_some(), "the cross puts him down");
        assert!(s.boxing.fighter(s.humans[i].id).unwrap().out, "a brawler in the street does not get up to fight on");
        run(&mut s, 8.0, |_, _| Input::default());
        let h = s.humans.iter().find(|h| h.id == id).unwrap();
        assert!(h.rag.is_some() && !h.dead, "eight seconds on he is still down, and alive");
        run(&mut s, 22.0, |_, _| Input::default());
        let h = s.humans.iter().find(|h| h.id == id);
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
        s.spawn_fighter(Style::BigLad, -30.0, -41.0);
        // he holds his guard up and lets the big lad hit it
        run(&mut s, 14.0, |s, _| {
            let mut i = Input::default();
            i.jump = s.boxing.lock;
            i
        });
        assert!(s.boxing.lock, "a man coming for him squares him up without being asked");
        assert!(s.boxing.me.guard < 0.95 || s.boxing.me.broken > 0.0 || s.boxing.taken > 0, "the guard has been worked on: {} (taken {})", s.boxing.me.guard, s.boxing.taken);
        // now he throws everything he has (at the air: nobody to put him on the floor meanwhile)
        s.humans.clear();
        s.player.rag = None;
        s.boxing.me.stamina = 1.0;
        run(&mut s, 12.0, |_, k| {
            let mut i = Input::default();
            i.fire = k % 8 < 2;
            i.sprint = true;
            i
        });
        assert!(s.boxing.me.stamina < 0.5, "twelve seconds of hooks: {} of his wind left", s.boxing.me.stamina);
        s.humans.clear();
        run(&mut s, 12.0, |_, _| Input::default());
        assert!(s.boxing.me.stamina > 0.9 && s.boxing.me.guard > 0.9, "left alone he gets it back");
    }

    #[test]
    fn opponents_tire() {
        let mut s = sim();
        let i = s.spawn_fighter(Style::Brawler, -30.0, -42.0);
        let id = s.humans[i].id;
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
        let i = s2.spawn_fighter(Style::Brawler, -30.0, -42.0);
        let id2 = s2.humans[i].id;
        for _ in 0..(40 * 60) {
            let mut inp = Input::default();
            inp.jump = true;
            s2.step(&inp, 1.0 / 60.0);
            s2.boxing.me.daze = 0.0;
            s2.boxing.me.guard = 1.0;
            s2.boxing.me.broken = 0.0;
            s2.boxing.me.stagger = 0.0;
            s2.humans.retain(|h| s2.boxing.fighter(h.id).is_some());
            if let Some(f) = s2.humans.iter().find(|h| h.id == id2).and_then(|h| s2.boxing.fighter(h.id)) {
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
            s.spawn_fighter(Style::Brawler, -32.0 + k as f32 * 2.0, -40.0);
        }
        let mut most = 0;
        let mut turns = std::collections::HashSet::new();
        let mut waiting: Vec<f32> = vec![];
        for f in 0..(30 * 60) {
            let mut inp = Input::default();
            inp.jump = true;
            s.step(&inp, 1.0 / 60.0);
            s.boxing.me.daze = 0.0;
            s.boxing.me.guard = 1.0;
            s.boxing.me.broken = 0.0;
            s.humans.retain(|h| s.boxing.fighter(h.id).is_some());
            let holders: Vec<u32> = s.humans.iter().filter(|h| s.boxing.fighter(h.id).is_some_and(|f| f.token && f.hostile && !f.out)).map(|h| h.id).collect();
            most = most.max(holders.len());
            turns.extend(holders);
            // the others stand off: how far the men waiting their turn are, over the last 3 s
            if f >= 27 * 60 {
                let (px, pz) = (s.player.x, s.player.z);
                for h in s.humans.iter().filter(|h| s.boxing.fighter(h.id).is_some_and(|f| !f.token)) {
                    waiting.push((h.x - px).hypot(h.z - pz));
                }
            }
        }
        assert_eq!(most, 1, "three men: one comes in at a time");
        assert!(turns.len() >= 2, "and the turn goes round: {} of them had it", turns.len());
        // (one whose turn has just ended may still be stepping back: over three seconds, not at
        // one instant, which put a man stepping back at 1.9 m as the traffic about drew otherwise)
        let mean = waiting.iter().sum::<f32>() / waiting.len().max(1) as f32;
        let near = waiting.iter().fold(f32::MAX, |a, b| a.min(*b));
        assert!(mean > 2.2 && near > 1.0, "the waiting men keep their distance: {mean} on average, {near} at the nearest");
    }

    #[test]
    fn a_fair_fight_is_counted_and_pays_a_purse() {
        let mut s = sim();
        s.hour = 14.0;
        let (cash, rep) = (s.player.cash, s.jobs.rep);
        s.start_bout(-30.0, -43.0, "The Green", Style::Coward, "Dobber", 15, false);
        assert!(s.watchers() >= 8, "a ring of onlookers: {}", s.watchers());
        s.boxing.auto = true;
        s.boxing.edge = 2.5;
        let mut counted = 0;
        for _ in 0..(90 * 60) {
            s.step(&Input::default(), 1.0 / 60.0);
            if let Some(b) = s.boxing.bout.as_ref() {
                if b.stage == BoutStage::Count {
                    counted = counted.max(b.count as i32);
                }
            }
            if s.boxing.result == "won" {
                break;
            }
        }
        assert_eq!(s.boxing.result, "won", "the player's corner beats the first man on the bill (last: {})", s.boxing.last);
        assert!(counted >= 9, "he was counted out: the count reached {counted}");
        assert_eq!(s.player.cash, cash + 15);
        assert!(s.jobs.rep > rep, "standing gained");
        assert!(!s.humans.iter().any(|h| h.dead), "nobody died of it");
        assert_eq!(s.heat.level, 0, "a fair fight is nobody's business but theirs");
        // the ring breaks up
        for _ in 0..(8 * 60) {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert!(s.boxing.bout.is_none() && s.watchers() == 0);
    }

    #[test]
    fn a_street_fight_brings_the_police_and_the_lads_walk() {
        let mut s = sim();
        s.spawn_fighter(Style::BigLad, -30.0, -42.0);
        s.spawn_fighter(Style::BigLad, -28.5, -42.0);
        s.boxing.auto = true;
        let mut called = false;
        for _ in 0..(30 * 60) {
            s.step(&Input::default(), 1.0 / 60.0);
            s.boxing.me.daze = 0.0;
            called |= s.boxing.called;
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
        assert!(s.humans.iter().filter(|h| s.boxing.fighter(h.id).is_some()).all(|h| s.boxing.fighter(h.id).unwrap().leave || s.boxing.fighter(h.id).unwrap().out || h.rag.is_some()), "the lads back off when the police arrive");
    }

    /// Somebody in the street who was never in it, hit: he takes it (the reaction, the steps),
    /// covers up where he stands a moment, and then runs.
    #[test]
    fn a_passer_by_hit_covers_up_and_then_runs() {
        let mut s = sim();
        s.box_command(&["ped", "4"]);
        let id = s.boxing.target;
        let at = |s: &Sim| s.humans.iter().find(|h| h.id == id).map(|h| (h.x, h.z)).expect("he is there");
        let (px, pz) = (s.player.x, s.player.z);
        let d0 = (at(&s).0 - px).hypot(at(&s).1 - pz);
        assert!((d0 - 1.1).abs() < 0.05, "a step in front of him: {d0:.2}");
        let mut held = false;
        let mut landed = None;
        for k in 0..60 {
            let mut i = Input::default();
            i.fire = k < 2;
            s.step(&i, 1.0 / 60.0);
            if landed.is_none() && s.boxing.landed > 0 {
                landed = Some(at(&s));
                let f = s.boxing.fighter(id).unwrap();
                assert!(f.react > 0.0 && f.cower > 0.0, "it shows and he covers up");
            }
            held |= s.boxing.fighter(id).is_some_and(|f| f.cower > 0.0 && !f.cower_run);
        }
        let hit = landed.unwrap_or_else(|| panic!("the jab missed him: {}", s.boxing.last));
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
