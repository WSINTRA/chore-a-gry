//! STEALTH: getting out of Mallone's warehouse without being seen (`docs/STORY.md` 6.8, beat 10).
//! No drawing here: `docks.rs` is the place (rooms, light, the guards' paths), this is what
//! happens in it.
//!
//! - **Sight.** A guard sees in a cone ahead of him (50 degrees either side, 75 once he is on
//!   to somebody; a narrow fringe beyond at a third of the rate). How far depends on the light
//!   on the man he is looking at (`docks::light_at`), on whether that man is crouched, and on
//!   whether he is running; a pallet he is crouched behind hides him, standing he shows over it
//!   (a ray to his head and one to his chest, against everything solid). `sight_rate`.
//! - **Suspicion.** Each guard has a meter, 0..1, that what he sees fills and that drains when
//!   he sees nothing: unaware on his round; suspicious from 0.3 (he stops and looks); from 0.55
//!   he goes to look where he saw something (investigating); at 1 he is alert: he comes for the
//!   man, and once he loses him searches round the last place he saw him before going back.
//! - **Noise.** Running, landing, fighting, breaking things, gunfire, a thrown bolt, the dogs, a
//!   fire, an engine: each a radius (`NoiseKind::radius`, less through a wall) within which a
//!   guard hears it and goes to see (gunfire and fighting put him straight on alert).
//! - **Hiding.** Crouched (C) he is slower and quieter and harder to see; in the dark crouched
//!   he can be passed close by.
//! - **Distractions.** T throws a bolt where he is looking: the guards near where it lands go to
//!   look. F at the kennel lets the dogs out (they roam the yard barking and the guards go to
//!   them), at the heap at the back sets it alight (with the lighter from the office desk:
//!   `fx.rs` flames and smoke, a light, and the guards go to put it out), at the rack pulls a
//!   pallet down, at the office's fuse board puts the floor's lights out.
//! - **Caught.** An alert guard who reaches him when he has nothing in his hands squares up to
//!   him and it is a fight (`fight.rs`); beaten, they put him back in the store room. Seen by two
//!   at once (or one for long), they raise the alarm: Mallone's threat goes to the top
//!   (`gang.rs`), and once he is off the docks his motors come after him.
//! - **The way out.** Held in the store room with the door locked, he is given something later
//!   (`give`: a key by default; what it is, how long it takes and how much noise it makes are
//!   the `ITEMS` table, since the story has not settled what Sophi leaves him). Out of the
//!   building, by the van at the loading bays (`escape` = "vehicle") or into the harbour and
//!   away (`escape` = "water").
//!
//! The harness drives it with `stealth ...` (`Stealth::command`, harness/docs/stealth.md), the
//! snapshot carries `Stealth::snapshot`, and the HUD a small mark for each guard near him.
use crate::footing::{self, Asker, Hint};
use crate::docks::{self, Lighting, Spot};
use crate::math::v3;
use crate::sim::{CarKind, Driver, Event, Fx, HKind, Input, Known, Phase, Prompt, Sim, Step, Use};
use crate::math::lerp_angle;
use crate::world::*;
use crate::math::{hash, wrap_angle};

/// How far a guard sees a man standing in full light (metres), and his cone.
pub(crate) const SIGHT: f32 = 18.0;
pub(crate) const CONE: f32 = 50.0 * std::f32::consts::PI / 180.0;
pub(crate) const CONE_ALERT: f32 = 75.0 * std::f32::consts::PI / 180.0;
/// Beyond the cone, this much more either side at a third of the rate.
pub(crate) const FRINGE: f32 = 25.0 * std::f32::consts::PI / 180.0;
/// Closer than this he is noticed whatever the light or the way the guard faces.
pub(crate) const TOUCH: f32 = 1.3;
/// The meter's marks.
pub(crate) const SUSPICIOUS: f32 = 0.3;
pub(crate) const INVESTIGATE: f32 = 0.55;
/// Speeds, m/s: on his round, going to look, coming for him.
pub(crate) const PATROL_V: f32 = 1.35;
pub(crate) const LOOK_V: f32 = 2.1;
pub(crate) const CHASE_V: f32 = 5.0;

/// What a guard is about.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aware {
    Unaware,
    Suspicious,
    Investigating,
    Alert,
    Searching,
    /// Squared up to him (`fight.rs` has him).
    Fighting,
    /// On the floor and staying there.
    Down,
}

impl Aware {
    pub fn name(self) -> &'static str {
        match self {
            Aware::Unaware => "patrol",
            Aware::Suspicious => "suspicious",
            Aware::Investigating => "investigating",
            Aware::Alert => "alert",
            Aware::Searching => "searching",
            Aware::Fighting => "fighting",
            Aware::Down => "down",
        }
    }
}

/// What a guard has of the man he might be looking at.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub(crate) dist: f32,
    /// Angle between where the guard faces and the man, radians.
    pub(crate) off: f32,
    /// Light on the man, 0..1 (`docks::light_at`).
    pub(crate) light: f32,
    pub(crate) crouch: bool,
    /// Running (faster than a walk).
    pub(crate) fast: bool,
    /// Nothing solid between the guard's eyes and some part of him.
    pub(crate) clear: bool,
}

/// How far a guard can make a man out in this light, crouched or not, running or not.
pub(crate) fn sight_range(light: f32, crouch: bool, fast: bool, alert: bool) -> f32 {
    SIGHT * (0.18 + 0.82 * light.clamp(0.0, 1.0)) * if crouch { 0.55 } else { 1.0 } * if fast { 1.25 } else { 1.0 } * if alert { 1.35 } else { 1.0 }
}

/// How fast what a guard sees fills his meter, per second (0: he sees nothing).
pub(crate) fn sight_rate(s: &Seen, alert: bool) -> f32 {
    if !s.clear {
        return 0.0;
    }
    if s.dist < TOUCH {
        return 3.0;
    }
    let cone = if alert { CONE_ALERT } else { CONE };
    let side = if s.off <= cone {
        1.0
    } else if s.off <= cone + FRINGE {
        0.33
    } else {
        return 0.0;
    };
    let range = sight_range(s.light, s.crouch, s.fast, alert);
    if s.dist >= range {
        return 0.0;
    }
    let near = 1.0 - s.dist / range;
    side * (0.25 + 1.6 * near.powf(0.8))
}

/// A sound that guards may hear.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NoiseKind {
    Step,
    Run,
    Land,
    Throw,
    Break,
    Fight,
    Gun,
    Dogs,
    Fire,
    Engine,
    Door,
}

impl NoiseKind {
    /// How far it carries in the open, metres (through a wall, `WALL` of that).
    pub fn radius(self) -> f32 {
        match self {
            NoiseKind::Step => 3.0,
            NoiseKind::Run => 11.0,
            NoiseKind::Land => 7.0,
            NoiseKind::Throw => 11.0,
            NoiseKind::Break => 20.0,
            NoiseKind::Fight => 16.0,
            NoiseKind::Gun => 70.0,
            NoiseKind::Dogs => 30.0,
            NoiseKind::Fire => 22.0,
            NoiseKind::Engine => 26.0,
            NoiseKind::Door => 6.0,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            NoiseKind::Step => "step",
            NoiseKind::Run => "run",
            NoiseKind::Land => "land",
            NoiseKind::Throw => "throw",
            NoiseKind::Break => "break",
            NoiseKind::Fight => "fight",
            NoiseKind::Gun => "gun",
            NoiseKind::Dogs => "dogs",
            NoiseKind::Fire => "fire",
            NoiseKind::Engine => "engine",
            NoiseKind::Door => "door",
        }
    }
    pub(crate) fn from_name(s: &str) -> Option<NoiseKind> {
        [NoiseKind::Step, NoiseKind::Run, NoiseKind::Land, NoiseKind::Throw, NoiseKind::Break, NoiseKind::Fight, NoiseKind::Gun, NoiseKind::Dogs, NoiseKind::Fire, NoiseKind::Engine, NoiseKind::Door].into_iter().find(|k| k.name() == s)
    }
    /// Does it put a guard who hears it straight on alert?
    pub(crate) fn alarming(self) -> bool {
        matches!(self, NoiseKind::Gun | NoiseKind::Fight)
    }
}

/// Through a wall a noise carries this fraction as far.
pub(crate) const WALL: f32 = 0.55;

/// Does a guard `dist` away hear a noise of this kind (`walled`: a wall between)?
pub(crate) fn hears(kind: NoiseKind, dist: f32, walled: bool) -> bool {
    dist <= kind.radius() * if walled { WALL } else { 1.0 }
}

/// The new value of a guard's meter after a noise he heard.
pub(crate) fn heard(sus: f32, kind: NoiseKind) -> f32 {
    if kind.alarming() {
        1.0
    } else {
        sus.max(INVESTIGATE + 0.1)
    }
}

/// What a guard's meter says he should be doing, from what he was doing.
pub(crate) fn next_state(was: Aware, sus: f32) -> Aware {
    match was {
        Aware::Fighting | Aware::Down => was,
        _ if sus >= 1.0 => Aware::Alert,
        Aware::Alert if sus > 0.5 => Aware::Alert,
        Aware::Alert | Aware::Searching if sus > 0.2 => Aware::Searching,
        _ if sus >= INVESTIGATE => Aware::Investigating,
        _ if sus >= SUSPICIOUS => Aware::Suspicious,
        _ => Aware::Unaware,
    }
}

/// How fast the meter drains when he sees nothing, per second.
pub fn drain(state: Aware) -> f32 {
    match state {
        Aware::Alert => 0.05,
        Aware::Searching => 0.04,
        Aware::Investigating => 0.06,
        _ => 0.12,
    }
}

/// What the store room's door is opened with, and how: (item, seconds at the door, noise radius,
/// prompt). The story has not decided what Sophi leaves him; `key` is the default.
pub(crate) const ITEMS: [(&str, f32, f32, &str); 3] = [("key", 1.2, 0.0, "Unlock the door"), ("knife", 3.0, 5.0, "Work the lock with the knife"), ("word", 2.2, 3.0, "Lift the door on its hinges and shove")];

pub(crate) fn item_spec(name: &str) -> (f32, f32, &'static str) {
    ITEMS.iter().find(|i| i.0 == name).map_or((2.0, 3.0, "Open the door"), |i| (i.1, i.2, i.3))
}

/// One of the guards.
#[derive(Clone, Debug)]
pub(crate) struct Guard {
    /// `Human::id` of the man.
    pub(crate) id: u32,
    /// Which of `docks::ROUNDS` he walks (`usize::MAX`: he stands at `post`), where he is in it,
    /// and how long he stops there.
    pub(crate) round: usize,
    pub(crate) leg: usize,
    pub(crate) wait: f32,
    pub(crate) post: (f32, f32, f32),
    pub(crate) state: Aware,
    pub(crate) sus: f32,
    /// Where he last saw or heard something, and what.
    pub(crate) last: (f32, f32),
    pub(crate) cause: &'static str,
    /// The way he is walking (points of the map), and when it was last worked out.
    pub(crate) path: Vec<(f32, f32)>,
    pub(crate) path_t: f32,
    /// Seconds since he last saw him; time spent looking round where he got to.
    pub(crate) unseen: f32,
    pub(crate) look: f32,
    /// What his eyes did this step: the rate (0 = nothing) and whether he sees him now.
    pub(crate) rate: f32,
    pub(crate) sees: bool,
    /// Seconds he has had him in sight while alert, all told.
    pub(crate) seen_alert: f32,
    pub(crate) style: crate::boxing::Style,
}

/// A guard dog: penned in the kennel until it is let out, then loose in the yard.
#[derive(Clone, Debug)]
pub(crate) struct Dog {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) h: f32,
    pub(crate) speed: f32,
    pub(crate) stride: f32,
    pub(crate) free: bool,
    pub(crate) to: (f32, f32),
    pub(crate) t: f32,
    pub(crate) bark: f32,
    /// On to the player (smelt him).
    pub(crate) on: bool,
}

/// A fire he has started: where, and seconds left.
#[derive(Clone, Copy, Debug)]
pub struct Fire {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) left: f32,
    pub(crate) puff: f32,
}

#[derive(Default)]
pub struct Stealth {
    pub(crate) guards: Vec<Guard>,
    pub(crate) dogs: Vec<Dog>,
    /// Noises this step (cleared once the guards have heard them).
    pub(crate) noises: Vec<(NoiseKind, f32, f32)>,
    /// The last noise: what, and how many guards heard it.
    pub(crate) last_noise: &'static str,
    pub(crate) heard_by: u32,
    /// Held in the store room (the captivity start).
    pub(crate) captive: bool,
    /// The store room's door: locked, and how far open (0..1: the client swings it).
    pub(crate) locked: bool,
    pub(crate) door: f32,
    /// What he has been given to get out with, and when it comes (game seconds).
    pub(crate) item: Option<String>,
    pub(crate) item_at: f32,
    pub(crate) given: Option<String>,
    /// At the door with it: seconds of work done.
    pub(crate) opening: f32,
    pub(crate) lighter: bool,
    pub(crate) lights_off: bool,
    pub(crate) fires: Vec<Fire>,
    pub(crate) dropped: bool,
    pub(crate) alarm: bool,
    pub(crate) chased: bool,
    pub(crate) caught: u32,
    pub(crate) recaught: u32,
    pub(crate) swum: bool,
    pub(crate) escape: &'static str,
    /// The van at the bays (`Car::id`).
    pub(crate) van: Option<u32>,
    /// The light on him, the most any guard has on him, how many see him now.
    pub(crate) light: f32,
    pub(crate) detect: f32,
    pub(crate) seen_by: u32,
    step_t: f32,
    throw_cd: f32,
    was_air: bool,
    landed: u32,
    down_t: f32,
}

impl Stealth {
    /// Shut in the store room for the start of the captivity.
    fn lock_in(&mut self) {
        self.captive = true;
        self.locked = true;
        self.door = 0.0;
    }

    /// Back in the store room: the door shut and locked, the alarm and the chase over, and every
    /// guard still on his feet back on his rounds knowing nothing.
    fn put_back(&mut self) {
        self.locked = true;
        self.door = 0.0;
        self.opening = 0.0;
        self.alarm = false;
        self.chased = false;
        for g in self.guards.iter_mut() {
            if g.state != Aware::Down {
                g.state = Aware::Unaware;
                g.sus = 0.0;
                g.path.clear();
            }
        }
    }

    /// What he was given comes, once its time (`item_at`) is here at `time`: it is his now.
    fn item_arrives(&mut self, time: f32) -> Option<String> {
        if let (Some(g), true) = (self.given.clone(), time >= self.item_at) {
            self.item = Some(g.clone());
            self.given = None;
            return Some(g);
        }
        None
    }

    /// Working at the door (`at_door`: there and still) with something that takes `secs`. Says
    /// whether it has just come open.
    fn work_door(&mut self, at_door: bool, secs: f32, dt: f32) -> bool {
        if !at_door {
            self.opening = 0.0;
            return false;
        }
        self.opening += dt;
        if self.opening >= secs {
            self.locked = false;
            self.opening = 0.0;
            return true;
        }
        false
    }

    /// The door swings towards shut or open.
    fn swing_door(&mut self, dt: f32) {
        let want = if self.locked { 0.0 } else { 1.0 };
        self.door += (want - self.door).clamp(-dt * 1.5, dt * 0.8);
    }

    /// Beaten by the guards (`beaten`): after a while on the floor he is dragged back. Says
    /// whether that is now.
    fn dragged_back(&mut self, beaten: bool, dt: f32) -> bool {
        if !beaten {
            self.down_t = 0.0;
            return false;
        }
        self.down_t += dt;
        if self.down_t > 2.5 {
            self.down_t = 0.0;
            self.recaught += 1;
            return true;
        }
        false
    }

    /// An engine's noise every half second while it runs.
    fn engine(&mut self, x: f32, z: f32, dt: f32) {
        self.step_t -= dt;
        if self.step_t <= 0.0 {
            self.step_t = 0.5;
            self.noise(NoiseKind::Engine, x, z);
        }
    }

    /// His feet: a landing after being in the air (`air` now, landing as hard as `impact`), and
    /// steps of `kind` every 0.35 s.
    fn feet(&mut self, air: bool, impact: f32, kind: Option<NoiseKind>, x: f32, z: f32, dt: f32) {
        if self.was_air && !air && impact > 0.3 {
            self.noise(NoiseKind::Land, x, z);
        }
        self.was_air = air;
        self.step_t -= dt;
        if let Some(k) = kind {
            if self.step_t <= 0.0 {
                self.step_t = 0.35;
                self.noise(k, x, z);
            }
        }
    }

    /// A punch landing or taken in a fight (`blows`, the count of both so far) is heard.
    fn blows(&mut self, blows: u32, x: f32, z: f32) {
        if blows != self.landed {
            self.landed = blows;
            self.noise(NoiseKind::Fight, x, z);
        }
    }

    /// What the guards made of this step: the noise heard (and by how many), how near he is
    /// to being seen, and by how many.
    fn heard(&mut self, heard_any: Option<(&'static str, u32)>, last: Option<NoiseKind>, detect: f32, seen_by: u32) {
        if let Some((what, n)) = heard_any {
            self.last_noise = what;
            self.heard_by = n;
        } else if let Some(k) = last {
            self.last_noise = k.name();
            self.heard_by = 0;
        }
        self.detect = detect;
        self.seen_by = seen_by;
    }

    pub fn noise(&mut self, kind: NoiseKind, x: f32, z: f32) {
        self.noises.push((kind, x, z));
    }
    pub fn active(&self) -> bool {
        !self.guards.is_empty() || self.captive
    }
}

/// The point at which a line from `a` to `b` first meets something solid at knee height, or `b`.
fn first_hit(w: &World, a: (f32, f32), b: (f32, f32)) -> (f32, f32) {
    let n = ((b.0 - a.0).hypot(b.1 - a.1) / 0.5).ceil().max(1.0) as usize;
    let mut last = a;
    for k in 1..=n {
        let t = k as f32 / n as f32;
        let p = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        if w.los_blocked(last.0, last.1, p.0, p.1) {
            return last;
        }
        last = p;
    }
    b
}

fn nearest_node(w: &World, x: f32, z: f32) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for k in 0..docks::NODES.len() {
        let (nx, nz) = docks::node(k);
        let d = (nx - x).hypot(nz - z);
        if d < 60.0 && !w.los_blocked(x, z, nx, nz) && best.is_none_or(|b| d < b.0) {
            best = Some((d, k));
        }
    }
    best.map(|b| b.1)
}

/// Deep enough water at a point that a man would have to swim.
pub(crate) fn deep(x: f32, z: f32) -> bool {
    crate::roads::ground::water_y(x, z).is_some_and(|w| w - ground_y(x, z) > 0.9)
}

/// STEALTH's system in the step (`app::systems::STEPS`): guards, dogs, noises, the store room's door.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, inp, dt| with(s, |st, s| st.update(s, inp, dt)))];
/// STEALTH's prompt (`app::systems::PROMPTS`).
pub(crate) const PROMPTS: &[Prompt] = &[|s| of(s).prompt(s)];
/// STEALTH's use of the key (`app::systems::USES`): F at one of the warehouse's things.
pub(crate) const USES: &[Use] = &[|s| with(s, |st, s| st.use_key(s))];

/// All this is this file's own: the simulation keeps it with the world (`sim::Parts`) and
/// has no field or method for it. To read (nothing has happened yet: an empty one).
pub(crate) fn of(s: &dyn Known) -> &Stealth {
    static EMPTY: std::sync::OnceLock<Stealth> = std::sync::OnceLock::new();
    s.parts().get::<Stealth>().unwrap_or_else(|| EMPTY.get_or_init(Stealth::default))
}

/// To write what no one else is told of (a noise; a test's set-up): whether he is held here
/// changes only inside `with`.
fn mine(s: &mut Sim) -> &mut Stealth {
    s.parts.own()
}

/// Taken out for as long as `f` works on it beside the simulation, and put back. Every
/// change to whether he is held here, and whether the alarm is up, is made in here, and
/// Mallone's lot are told how it stands after each (GANG HOOK: while he is held it is the
/// guards who watch for him, and the threat is theirs to raise).
fn with<R>(s: &mut Sim, f: impl FnOnce(&mut Stealth, &mut Sim) -> R) -> R {
    let mut st = s.parts.lend::<Stealth>();
    let r = f(&mut st, s);
    crate::gang::watched_elsewhere(s, st.active().then_some(st.alarm));
    s.parts.back(st);
    r
}

/// What the simulation says that is heard here (`app::systems::HEARS`): everybody in the
/// warehouse hears a shot.
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    if let Event::Shot { x, z } = ev {
        mine(s).noise(NoiseKind::Gun, *x, *z);
    }
}

/// The store room's door shut: nobody walks through it (`app::systems::SOLID`: the
/// simulation asks this for him).
pub(crate) fn doors(s: &Sim, x: &mut f32, z: &mut f32, r: f32) {
    let st = of(s);
    if st.locked && st.active() {
        push_out(x, z, docks::store_door(), r);
    }
}

impl Stealth {
    fn guard_index(&self, sim: &Sim, id: u32) -> Option<usize> {
        sim.humans.iter().position(|h| h.id == id)
    }

    /// His hands are up (squared up, a punch just thrown, somebody coming for him): then C is the
    /// fight's slip, not a crouch.
    pub(crate) fn hands_up(&self, sim: &Sim) -> bool {
        let (px, pz) = (sim.player.x, sim.player.z);
        crate::fight::of(sim).lock || crate::fight::of(sim).me.up || sim.humans.iter().any(|h| h.rag.is_none() && crate::fight::of(sim).fighter(h.id).is_some_and(|f| f.hostile && !f.out && !f.leave) && (h.x - px).hypot(h.z - pz) < 9.0)
    }

    /// Puts one guard on the floor at a point of the warehouse's frame, walking a round or
    /// standing at a post facing `heading`.
    pub(crate) fn post_guard(&mut self, sim: &mut Sim, lx: f32, lz: f32, heading: f32, round: usize) -> usize {
        use crate::boxing::Style;
        let (x, z) = docks::world(lx, lz);
        let style = [Style::BigLad, Style::Brawler, Style::Boxer, Style::Brawler][self.guards.len() % 4];
        let i = sim.spawn_human(HKind::Ped, x, z);
        let h = &mut sim.humans[i];
        h.look = style.spec().look.taller(h.id % 7);
        h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        h.node = None;
        h.heading = heading;
        h.posted = true;
        let id = h.id;
        self.guards.push(Guard { id, round, leg: 0, wait: 1.0, post: (x, z, heading), state: Aware::Unaware, sus: 0.0, last: (x, z), cause: "", path: vec![], path_t: 0.0, unseen: 99.0, look: 0.0, rate: 0.0, sees: false, seen_alert: 0.0, style });
        self.guards.len() - 1
    }

    /// The four guards on their rounds and the dogs in the kennel.
    pub(crate) fn patrols(&mut self, sim: &mut Sim) {
        self.clear(sim);
        for r in 0..docks::ROUNDS.len() {
            let (n, _) = docks::ROUNDS[r][0];
            let (lx, lz) = docks::NODES[n as usize];
            self.post_guard(sim, lx, lz, 0.0, r);
        }
        self.dogs.clear();
        for k in 0..2 {
            let (x, z) = docks::world(docks::KENNEL.0 + 1.5 + k as f32 * 2.0, docks::KENNEL.1 + 2.5 + k as f32);
            self.dogs.push(Dog { x, z, h: k as f32 * 2.0, speed: 0.0, stride: 0.0, free: false, to: (x, z), t: 0.0, bark: 0.0, on: false });
        }
    }

    /// Takes the guards away and forgets everything. Its own guards only: somebody posted by
    /// another (`Human::posted`: the building site's watchman) is not the warehouse's to take.
    pub(crate) fn clear(&mut self, sim: &mut Sim) {
        let ids: Vec<u32> = self.guards.iter().map(|g| g.id).collect();
        for h in sim.humans.iter_mut() {
            if ids.contains(&h.id) {
                h.remove = true;
            }
        }
        sim.humans.retain(|h| !h.remove);
        let van = self.van;
        *self = Stealth { van, ..Default::default() };
        crate::fight::mine(sim).lock = false;
    }

    /// The captivity start: in the store room with nothing on him, the door locked, the guards
    /// on their rounds, the dogs penned, the van at the bays.
    pub(crate) fn hold_him(&mut self, sim: &mut Sim) {
        self.patrols(sim);
        self.lock_in();
        crate::gang::call_off(sim);
        self.back_in_store(sim);
        // the van at the bays, keys in it
        let have_van = self.van.is_some_and(|id| sim.cars.iter().any(|c| c.id == id && !c.wreck));
        if !have_van {
            let (lx, lz, h) = docks::VAN;
            let (x, z) = docks::world(lx, lz);
            let id = sim.spawn_car(CarKind::Van, x, z, h, 0xe8e6e0);
            if let Some(c) = sim.cars.iter_mut().find(|c| c.id == id) {
                c.pristine = true;
                c.hb = true;
            }
            self.van = Some(id);
        }
        sim.player.hp = 100.0;
        crate::fight::mine(sim).fists = true;
        crate::fight::mine(sim).has_gun = false;
        sim.player.ammo = [0; 4];
    }

    /// Back in the store room (the start, or beaten and dragged back), the door locked.
    fn back_in_store(&mut self, sim: &mut Sim) {
        let (lx, lz, h) = docks::CAPTIVE;
        let (x, z) = docks::world(lx, lz);
        if let Some(i) = sim.player_car() {
            sim.cars[i].driver = Driver::None;
        }
        sim.player.car = None;
        sim.player.rag = None;
        sim.player.board = None;
        sim.player.x = x;
        sim.player.z = z;
        sim.player.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        sim.player.heading = h;
        sim.cam.yaw = h;
        sim.player.moves.crouch = false;
        crate::fight::mine(sim).lock = false;
        self.put_back();
        sim.world.ensure(x, z, 10_000);
        sim.absorb_fresh_cells();
    }

    /// F: the things of the warehouse he can use (the door, the kennel, the heap, the rack, the
    /// desk, the fuse board). True when F was his.
    pub(crate) fn use_key(&mut self, sim: &mut Sim) -> bool {
        if !self.active() {
            return false;
        }
        let (px, pz) = (sim.player.x, sim.player.z);
        // the store room's door, from inside, with something to open it
        if self.locked && self.item.is_some() && self.near_store_door(px, pz) {
            self.opening = self.opening.max(0.001);
            return true;
        }
        let Some((spot, x, z)) = docks::spots().filter(|s| (s.1 - px).hypot(s.2 - pz) < docks::SPOT_REACH).min_by(|a, b| (a.1 - px).hypot(a.2 - pz).total_cmp(&(b.1 - px).hypot(b.2 - pz))) else { return false };
        match spot {
            Spot::Kennel => {
                if self.dogs.iter().all(|d| d.free) {
                    return false;
                }
                for d in self.dogs.iter_mut() {
                    d.free = true;
                    d.t = 0.0;
                }
                self.noise(NoiseKind::Dogs, x, z);
                sim.show(Fx::Sound { name: "latch", vol: 0.8 });
                sim.show(Fx::Toast("THE DOGS ARE OUT".into()));
            }
            Spot::Heap => {
                if !self.lighter || !self.fires.is_empty() {
                    return false;
                }
                self.light_fire(sim, x, z);
            }
            Spot::Drop => {
                if self.dropped {
                    return false;
                }
                self.dropped = true;
                self.noise(NoiseKind::Break, x, z);
                sim.show(Fx::Sound { name: "crash", vol: 1.0 });
                for k in 0..4 {
                    sim.show(Fx::Spark { p: v3(x + k as f32 * 0.3, ground_y(x, z) + 0.3, z - 0.8) });
                }
            }
            Spot::Desk => {
                if self.lighter {
                    return false;
                }
                self.lighter = true;
                sim.show(Fx::Sound { name: "pickup", vol: 0.6 });
                sim.show(Fx::Toast("A LIGHTER".into()));
            }
            Spot::Fuse => {
                self.lights_off = !self.lights_off;
                self.noise(NoiseKind::Door, x, z);
                sim.show(Fx::Sound { name: "clank", vol: 0.5 });
            }
        }
        true
    }

    /// The heap at the back alight (or anything at a point).
    pub(crate) fn light_fire(&mut self, sim: &mut Sim, x: f32, z: f32) {
        self.fires.push(Fire { x, z, left: 70.0, puff: 0.0 });
        self.noise(NoiseKind::Fire, x, z);
        sim.show(Fx::Sound { name: "boom", vol: 0.25 });
    }

    fn near_store_door(&self, x: f32, z: f32) -> bool {
        let r = docks::store_door();
        let (cx, cz) = ((r.0 + r.2) * 0.5, (r.1 + r.3) * 0.5);
        (x - cx).hypot(z - cz) < 1.7
    }

    /// What F would do here (the prompt), if it is the stealth's.
    pub(crate) fn prompt(&self, sim: &Sim) -> Option<&'static str> {
        if !self.active() || sim.player.car.is_some() {
            return None;
        }
        let (px, pz) = (sim.player.x, sim.player.z);
        if self.locked && self.near_store_door(px, pz) {
            return Some(match self.item.as_deref() {
                Some(i) => item_spec(i).2,
                None => "Locked",
            });
        }
        let (spot, _, _) = docks::spots().filter(|s| (s.1 - px).hypot(s.2 - pz) < docks::SPOT_REACH).min_by(|a, b| (a.1 - px).hypot(a.2 - pz).total_cmp(&(b.1 - px).hypot(b.2 - pz)))?;
        Some(match spot {
            Spot::Kennel if self.dogs.iter().any(|d| !d.free) => "Let the dogs out",
            Spot::Heap if self.lighter && self.fires.is_empty() => "Set the heap alight",
            Spot::Heap if !self.lighter => "Nothing to light it with",
            Spot::Drop if !self.dropped => "Pull the pallet down",
            Spot::Desk if !self.lighter => "Take the lighter",
            Spot::Fuse => {
                if self.lights_off {
                    "Lights on"
                } else {
                    "Lights off"
                }
            }
            _ => return None,
        })
    }

    /// T: a bolt thrown where the camera looks, up to 14 m or the first thing it meets.
    pub(crate) fn throw(&mut self, sim: &mut Sim) {
        if self.throw_cd > 0.0 || sim.player.car.is_some() || sim.player.rag.is_some() {
            return;
        }
        self.throw_cd = 1.2;
        let (px, pz) = (sim.player.x, sim.player.z);
        let (dx, dz) = (sim.cam.yaw.sin(), sim.cam.yaw.cos());
        let (x, z) = first_hit(&sim.world, (px + dx * 0.6, pz + dz * 0.6), (px + dx * 14.0, pz + dz * 14.0));
        self.noise(NoiseKind::Throw, x, z);
        sim.player.heading = dx.atan2(dz);
        sim.show(Fx::Sound { name: "clank", vol: 0.7 });
        sim.show(Fx::Spark { p: v3(x, ground_y(x, z) + 0.1, z) });
    }

    /// One step of it all (after the player has moved).
    pub(crate) fn update(&mut self, sim: &mut Sim, inp: &Input, dt: f32) {
        // C crouches (when his hands are down), Shift or a jump stands him up
        {
            let up = self.hands_up(sim);
            let m = &mut sim.player.moves;
            if inp.slip && !up && sim.player.car.is_none() {
                m.crouch = !m.crouch;
            }
            if inp.jump || inp.sprint && inp.fwd > 0.0 || sim.player.car.is_some() || m.swim {
                m.crouch = false;
            }
        }
        if inp.throw {
            self.throw(sim);
        }
        self.throw_cd -= dt;
        if !self.active() {
            self.noises.clear();
            return;
        }
        let (px, pz) = (sim.player.x, sim.player.z);
        // the thing to get out with arrives
        if let Some(g) = self.item_arrives(sim.time) {
            sim.show(Fx::Sound { name: "pickup", vol: 0.8 });
            sim.show(Fx::Toast(format!("SHE LEFT YOU SOMETHING: {}", g.to_uppercase())));
        }
        // working at the door
        if self.opening > 0.0 && self.locked {
            let (secs, noise, _) = item_spec(self.item.as_deref().unwrap_or("key"));
            let at_door = self.near_store_door(px, pz) && !(sim.player.speed > 0.6);
            if self.work_door(at_door, secs, dt) {
                sim.show(Fx::Sound { name: "latch", vol: 1.0 });
                if noise > 0.0 {
                    let r = docks::store_door();
                    self.noise(NoiseKind::Door, (r.0 + r.2) * 0.5, (r.1 + r.3) * 0.5);
                }
            }
        }
        self.swing_door(dt);
        // the noises he makes
        self.player_noise(sim, dt);
        // fires: flames and smoke (`fx.rs`), a crackle the guards hear
        for k in 0..self.fires.len() {
            let f = &mut self.fires[k];
            f.left -= dt;
            f.puff -= dt;
            if f.puff > 0.0 {
                continue;
            }
            f.puff = 0.08;
            let (x, z, left) = (f.x, f.z, f.left);
            let k2 = (left / 70.0).clamp(0.3, 1.0);
            let y = ground_y(x, z);
            for n in 0..3 {
                let a = sim.time * 7.3 + n as f32 * 2.1;
                sim.show(Fx::Fire { p: v3(x + a.sin() * 0.6 * k2, y + 0.3 + (a * 0.43).cos().abs() * 0.6 * k2, z + a.cos() * 0.5 * k2) });
            }
            if (sim.time * 3.0).fract() < 0.4 {
                sim.show(Fx::Smoke { p: v3(x, y + 1.3, z), dark: true });
            }
            if (sim.time % 6.0) < 0.09 {
                self.noise(NoiseKind::Fire, x, z);
            }
        }
        self.fires.retain(|f| f.left > 0.0);
        self.update_dogs(sim, dt);
        // the light on him and what each guard makes of it
        let fires: Vec<(f32, f32)> = self.fires.iter().map(|f| (f.x, f.z)).collect();
        let light = docks::light_at(px, pz, &Lighting { hour: sim.hour, lights_off: self.lights_off, fires: &fires });
        self.light = light;
        self.update_guards(sim, dt, light);
        self.noises.clear();
        // the way out
        if self.captive && self.escape.is_empty() {
            if let Some((ox, oz, _)) = docks::origin() {
                let d = (px - ox).hypot(pz - oz);
                if sim.player.car.is_some() && d > docks::ESCAPE_ROAD {
                    self.escape = "vehicle";
                    sim.show(Fx::Toast("OUT OF THE STAITHE".into()));
                } else if self.swum && d > docks::ESCAPE_WATER && sim.player.car.is_none() {
                    self.escape = "water";
                    sim.show(Fx::Toast("OUT OVER THE WATER".into()));
                }
                // with the alarm up, Mallone's motors come once he is off the docks
                if self.alarm && !self.chased && d > 95.0 {
                    self.chased = true;
                    crate::gang::chase(sim, 2);
                }
            }
        }
        if sim.player.moves.swim {
            self.swum = true;
        }
        // beaten by them: dragged back to the store room
        if self.captive {
            let beaten = sim.player.rag.is_some() && self.guards.iter().any(|g| g.state == Aware::Fighting);
            if self.dragged_back(beaten, dt) {
                for g in self.guards.clone() {
                    if let Some(i) = self.guard_index(sim, g.id) {
                        let man = sim.humans[i].id;
                        crate::fight::mine(sim).set_fighter(man, None);
                    }
                }
                crate::fight::mine(sim).lock = false;
                self.back_in_store(sim);
                sim.show(Fx::Toast("THEY PUT YOU BACK IN THE STORE ROOM".into()));
            }
        }
    }

    fn player_noise(&mut self, sim: &mut Sim, dt: f32) {
        let p = &sim.player;
        let (px, pz) = (p.x, p.z);
        if let Some(i) = sim.player_car() {
            let c = &sim.cars[i];
            if c.throttle.abs() > 0.1 || c.speed() > 2.0 {
                self.engine(px, pz, dt);
            }
            return;
        }
        let m = &p.moves;
        let air = m.state == crate::sim::moves::Move::Air;
        let impact = m.impact;
        let kind = if m.crouch || m.swim || p.speed < 0.5 {
            None
        } else if p.speed > crate::sim::moves::WALK + 0.8 {
            Some(NoiseKind::Run)
        } else {
            Some(NoiseKind::Step)
        };
        self.feet(air, impact, kind, px, pz, dt);
        // a punch landing or taken in a fight
        let blows = crate::fight::of(sim).landed + crate::fight::of(sim).taken;
        self.blows(blows, px, pz);
    }

    fn update_dogs(&mut self, sim: &mut Sim, dt: f32) {
        let (px, pz) = (sim.player.x, sim.player.z);
        let in_car = sim.player.car.is_some();
        let mut barks = vec![];
        for k in 0..self.dogs.len() {
            let mut d = self.dogs[k].clone();
            d.t += dt;
            d.bark -= dt;
            let (tx, tz, v) = if !d.free {
                // pacing in the run
                let (kx0, kz0) = docks::world(docks::KENNEL.0 + 1.0, docks::KENNEL.1 + 1.0);
                let (kx1, kz1) = docks::world(docks::KENNEL.2 - 1.0, docks::KENNEL.3 - 1.0);
                if (d.to.0 - d.x).hypot(d.to.1 - d.z) < 0.4 || d.t > 6.0 {
                    let h = hash((sim.time * 3.0) as i32, k as i32, 917);
                    d.to = (kx0 + (kx1 - kx0) * (h % 100) as f32 / 100.0, kz0 + (kz1 - kz0) * ((h >> 8) % 100) as f32 / 100.0);
                    d.t = 0.0;
                }
                (d.to.0, d.to.1, 1.0)
            } else {
                let dp = (px - d.x).hypot(pz - d.z);
                // a dog smells him close by whatever the light, and goes for him barking
                d.on = !in_car && !sim.player.moves.swim && (dp < 7.0 || d.on && dp < 16.0);
                if d.on {
                    (px, pz, 6.5)
                } else {
                    if (d.to.0 - d.x).hypot(d.to.1 - d.z) < 1.0 || d.t > 5.0 {
                        let h = hash((sim.time * 2.0) as i32, k as i32 + 5, 918);
                        let y = docks::DOG_YARD;
                        // out in the yard, not in the shed
                        let (lx, lz) = (y.0 + (y.2 - y.0) * (h % 100) as f32 / 100.0, y.1 + (y.3 - y.1) * ((h >> 8) % 100) as f32 / 100.0);
                        let (lx, lz) = if lx.abs() < docks::HALF_X + 2.0 && lz.abs() < docks::HALF_Z + 2.0 { (lx, -docks::HALF_Z - 5.0) } else { (lx, lz) };
                        d.to = docks::world(lx, lz.min(docks::QUAY_Z - 3.0));
                        d.t = 0.0;
                    }
                    (d.to.0, d.to.1, 3.6)
                }
            };
            let (dx, dz) = (tx - d.x, tz - d.z);
            let l = dx.hypot(dz);
            let (vx, vz) = if l > 0.3 { (dx / l * v, dz / l * v) } else { (0.0, 0.0) };
            let (ox, oz) = (d.x, d.z);
            d.x += vx * dt;
            d.z += vz * dt;
            sim.world.collide_circle(&mut d.x, &mut d.z, 0.35);
            if !d.free {
                // the run's gate is shut
                let (kx0, kz0) = docks::world(docks::KENNEL.0 + 0.4, docks::KENNEL.1 + 0.4);
                let (kx1, kz1) = docks::world(docks::KENNEL.2 - 0.4, docks::KENNEL.3 - 0.4);
                d.x = d.x.clamp(kx0, kx1);
                d.z = d.z.clamp(kz0, kz1);
            }
            if deep(d.x, d.z) {
                d.x = ox;
                d.z = oz;
            }
            d.speed = (d.x - ox).hypot(d.z - oz) / dt.max(1e-4);
            if d.speed > 0.2 {
                d.h = lerp_angle(d.h, vx.atan2(vz), 8.0 * dt);
            }
            d.stride += d.speed * dt / if d.speed > 4.0 { crate::animals::DOG_STRIDE } else { 1.3 };
            if d.free && (d.on || d.t < 30.0 || d.speed > 3.0) && d.bark <= 0.0 {
                d.bark = if d.on { 0.7 } else { 1.6 };
                barks.push((d.x, d.z, d.on));
            }
            self.dogs[k] = d;
        }
        for (x, z, on) in barks {
            // a dog on to him gives him away where he is
            self.noise(NoiseKind::Dogs, x, z);
            if on {
                self.noise(NoiseKind::Dogs, px, pz);
            }
            let d = (x - px).hypot(z - pz);
            sim.show(Fx::Sound { name: "bark", vol: (1.0 - d / 60.0).clamp(0.15, 1.0) });
        }
    }

    fn update_guards(&mut self, sim: &mut Sim, dt: f32, light: f32) {
        let p = &sim.player;
        let (px, pz) = (p.x, p.z);
        let crouch = p.moves.crouch;
        let fast = p.speed > crate::sim::moves::WALK + 0.8;
        let in_car = p.car.is_some();
        let hidden_car = in_car;
        let head = p.y + if crouch { 1.0 } else { 1.55 };
        let chest = p.y + if crouch { 0.65 } else { 1.1 };
        let store = docks::room_at(px, pz) == Some(docks::Room::Store);
        let locked = self.locked;
        let noises = std::mem::take(&mut self.noises);
        let mut detect = 0.0f32;
        let mut seen_by = 0u32;
        let mut alerted_seeing = 0u32;
        let mut catch: Vec<u32> = vec![];
        let mut heard_any: Option<(&'static str, u32)> = None;
        let mut gone = vec![];
        for gi in 0..self.guards.len() {
            let mut g = self.guards[gi].clone();
            let Some(hi) = self.guard_index(sim, g.id) else {
                gone.push(gi);
                continue;
            };
            // in a fight, or on the floor
            {
                let h = &sim.humans[hi];
                if h.dead || crate::fight::of(sim).fighter(h.id).is_some_and(|f| f.out) {
                    g.state = Aware::Down;
                } else if crate::fight::of(sim).fighter(h.id).is_some_and(|f| f.hostile && !f.leave) {
                    g.state = Aware::Fighting;
                } else if g.state == Aware::Fighting {
                    // the fight is over and he is still up: back to looking for him
                    g.state = Aware::Alert;
                    g.sus = 1.0;
                }
            }
            if matches!(g.state, Aware::Down | Aware::Fighting) {
                g.sees = false;
                g.rate = 0.0;
                self.guards[gi] = g;
                continue;
            }
            let (gx, gz, gh, gy) = {
                let h = &sim.humans[hi];
                (h.x, h.z, h.heading, h.y)
            };
            self.guard_hears(sim, &mut g, (gx, gy, gz), &noises, &mut heard_any);
            // what he sees
            let d = (px - gx).hypot(pz - gz);
            let to = (px - gx).atan2(pz - gz);
            let off = wrap_angle(to - gh).abs();
            let alert = g.state == Aware::Alert;
            let clear = d < SIGHT * 1.7 && !hidden_car && !(locked && (store != (docks::room_at(gx, gz) == Some(docks::Room::Store)))) && self.guard_clear_sight(sim, (gx, gy, gz), (px, pz), [head, chest]);
            let rate = sight_rate(&Seen { dist: d, off, light, crouch, fast, clear }, alert);
            g.rate = rate;
            g.sees = rate > 0.0;
            if g.sees {
                g.sus = (g.sus + rate * dt).min(1.0);
                g.last = (px, pz);
                g.cause = "saw";
                g.unseen = 0.0;
                if g.state == Aware::Alert {
                    g.seen_alert += dt;
                }
            } else {
                g.unseen += dt;
                // (on his way to look he keeps his mind on it until he gets there, or gives up)
                let going = g.state == Aware::Investigating && g.look == 0.0 && g.unseen < 25.0;
                if !going {
                    g.sus = (g.sus - drain(g.state) * dt).max(0.0);
                }
            }
            let was = g.state;
            g.state = next_state(was, g.sus);
            if g.state != was {
                g.path.clear();
                g.look = 0.0;
                if g.state == Aware::Alert && was != Aware::Searching {
                    sim.show(Fx::Sound { name: "heat", vol: 0.5 });
                }
            }
            if g.sees {
                seen_by += 1;
                if g.state == Aware::Alert {
                    alerted_seeing += 1;
                }
            }
            detect = detect.max(g.sus);
            let (mut vx, mut vz, face) = self.guard_steer(sim, &mut g, (gx, gz, gh), (px, pz), in_car, locked, dt);
            // never into the water, never through the store room's locked door
            if deep(gx + vx * 0.5, gz + vz * 0.5) {
                vx = 0.0;
                vz = 0.0;
            }
            {
                let h = &mut sim.humans[hi];
                Sim::move_human(&sim.world, h, vx, vz, dt);
                if locked {
                    let r = docks::store_door();
                    push_out(&mut h.x, &mut h.z, r, 0.35);
                }
                if let Some(f) = face {
                    h.heading = lerp_angle(h.heading, f, 4.0 * dt);
                }
                h.panic = 0.0;
            }
            // caught: an alert guard who reaches him when he is on foot
            if g.state == Aware::Alert && !in_car && d < 1.7 && sim.player.rag.is_none() && !sim.player.moves.swim {
                catch.push(g.id);
            }
            self.guards[gi] = g;
        }
        for gi in gone.into_iter().rev() {
            self.guards.remove(gi);
        }
        self.heard(heard_any, noises.last().map(|n| n.0), detect, seen_by);
        // the alarm: two of them on to him at once, or one who has had him in sight a good while
        if !self.alarm && (alerted_seeing >= 2 || self.guards.iter().any(|g| g.seen_alert > 7.0)) {
            self.alarm = true;
            let turf = crate::gang::turfs().iter().position(|t| t.key == "docks");
            crate::gang::alert(sim, 5.0, turf);
            sim.show(Fx::Toast("THEY'VE RAISED THE ALARM".into()));
            sim.show(Fx::Sound { name: "heat", vol: 1.0 });
            for g in self.guards.iter_mut().filter(|g| !matches!(g.state, Aware::Down | Aware::Fighting)) {
                g.sus = 1.0;
                g.state = Aware::Alert;
                g.last = (px, pz);
                g.path.clear();
            }
        }
        // caught with nothing in his hands: it is a fight with whoever has him
        if !catch.is_empty() && crate::fight::of(sim).fists {
            for id in catch {
                if let Some(g) = self.guards.iter_mut().find(|g| g.id == id) {
                    g.state = Aware::Fighting;
                    let style = g.style;
                    crate::fight::with(sim, |b, s| b.make_hostile(s, id, style, "Mallone's lad"));
                    if sim.humans.iter().any(|h| h.id == id) {
                        if let Some(f) = crate::fight::mine(sim).fighter_mut(id) {
                            crate::gang::mark_gang(f);
                        }
                    }
                    self.caught += 1;
                }
            }
        }
    }

    /// What a guard at `(gx, gy, gz)` hears of this step's noises (through a wall only the loud
    /// ones): his suspicion goes up and he goes to look where it was. Counts each heard noise in
    /// `heard_any`.
    fn guard_hears(&self, sim: &Sim, g: &mut Guard, (gx, gy, gz): (f32, f32, f32), noises: &[(NoiseKind, f32, f32)], heard_any: &mut Option<(&'static str, u32)>) {
        for (kind, nx, nz) in noises {
            let d = (nx - gx).hypot(nz - gz);
            // a wall (or the racking) between: something solid at head height, not a pallet
            let walled = {
                let (a, b) = (v3(gx, gy + 2.0, gz), v3(*nx, ground_y(*nx, *nz) + 2.0, *nz));
                let t = b - a;
                let l = t.norm();
                l > 0.5 && sim.world.ray_boxes(a, t / l, l).is_some_and(|hit| hit < l - 0.5)
            };
            if hears(*kind, d, walled) {
                g.sus = heard(g.sus, *kind);
                g.last = (*nx, *nz);
                g.cause = kind.name();
                g.path.clear();
                g.look = 0.0;
                g.unseen = 0.0;
                let e = heard_any.get_or_insert((kind.name(), 0));
                e.1 += 1;
            }
        }
    }

    /// Can a guard at `(gx, gy, gz)` see the player at `(px, pz)`: his head or his chest (the
    /// heights `ys`) with nothing solid in the way from the guard's eyes.
    fn guard_clear_sight(&self, sim: &Sim, (gx, gy, gz): (f32, f32, f32), (px, pz): (f32, f32), ys: [f32; 2]) -> bool {
        let eye = v3(gx, gy + 1.62, gz);
        for y in ys {
            let t = v3(px, y, pz) - eye;
            let l = t.norm();
            if l < 0.01 || sim.world.ray_boxes(eye, t / l, l).is_none_or(|hit| hit > l - 0.35) {
                return true;
            }
        }
        false
    }

    /// Where a guard at `(gx, gz)` facing `gh` goes, by how aware he is: after the player at
    /// `(px, pz)`, to where he last had him, round it, to look, or his round or his post. Returns
    /// his velocity and the heading he turns to, if any.
    #[allow(clippy::too_many_arguments)]
    fn guard_steer(&self, sim: &Sim, g: &mut Guard, (gx, gz, gh): (f32, f32, f32), (px, pz): (f32, f32), in_car: bool, locked: bool, dt: f32) -> (f32, f32, Option<f32>) {
        let (target, speed) = match g.state {
            Aware::Alert if g.sees && !in_car => (Some((px, pz)), CHASE_V),
            Aware::Alert => (Some(g.last), CHASE_V * 0.8),
            Aware::Investigating => (Some(g.last), LOOK_V),
            Aware::Searching => {
                // round where he last had him
                let a = (g.id as f32 * 1.7 + sim.time * 0.35).sin() * 3.0;
                (Some((g.last.0 + a.cos() * 4.0, g.last.1 + a.sin() * 4.0)), LOOK_V)
            }
            Aware::Suspicious => (None, 0.0),
            _ => (None, PATROL_V),
        };
        let (mut vx, mut vz, mut face) = (0.0, 0.0, None);
        match (g.state, target) {
            (Aware::Suspicious, _) => face = Some((g.last.0 - gx).atan2(g.last.1 - gz)),
            (_, Some(t)) => {
                let close = (t.0 - gx).hypot(t.1 - gz);
                let direct = !sim.world.los_blocked(gx, gz, t.0, t.1) && !(locked && (docks::room_at(t.0, t.1) == Some(docks::Room::Store)) != (docks::room_at(gx, gz) == Some(docks::Room::Store)));
                if g.state == Aware::Alert && g.sees && direct {
                    g.path = vec![t];
                } else if g.path.is_empty() || sim.time - g.path_t > 1.5 {
                    g.path_t = sim.time;
                    g.path = if direct { vec![t] } else { self.guard_route(sim, gx, gz, t) };
                }
                if close < 1.2 && g.state != Aware::Alert {
                    // got there: look round a while, then the meter drains back to his round
                    g.look += dt;
                    face = Some(gh + (g.look * 1.3).sin() * 0.03 * 60.0 * dt);
                    if g.cause == "fire" {
                        g.sus = g.sus.max(INVESTIGATE + 0.05).min(0.8);
                        if g.look > 20.0 {
                            g.cause = "";
                        }
                    }
                } else if let Some(&(wx, wz)) = g.path.first() {
                    let (dx, dz) = (wx - gx, wz - gz);
                    let l = dx.hypot(dz);
                    if l < 0.6 && g.path.len() > 1 {
                        g.path.remove(0);
                    } else if l > 0.05 {
                        vx = dx / l * speed;
                        vz = dz / l * speed;
                    }
                }
            }
            (_, None) => {
                // his round, or his post
                if g.round == usize::MAX {
                    let (hx, hz, hh) = g.post;
                    let l = (hx - gx).hypot(hz - gz);
                    if l > 0.6 {
                        if g.path.is_empty() || sim.time - g.path_t > 3.0 {
                            g.path_t = sim.time;
                            g.path = if sim.world.los_blocked(gx, gz, hx, hz) { self.guard_route(sim, gx, gz, (hx, hz)) } else { vec![(hx, hz)] };
                        }
                    } else {
                        g.path.clear();
                        face = Some(hh);
                    }
                } else if g.path.is_empty() {
                    g.wait -= dt;
                    if g.wait <= 0.0 {
                        let round = docks::ROUNDS[g.round];
                        let next = (g.leg + 1) % round.len();
                        let here = nearest_node(&sim.world, gx, gz).unwrap_or(round[g.leg].0 as usize);
                        let (to, wait) = round[next];
                        g.path = docks::route(here, to as usize, !locked).map_or(vec![], |r| r.into_iter().map(docks::node).collect());
                        if g.path.is_empty() {
                            g.path = vec![docks::node(to as usize)];
                        }
                        g.leg = next;
                        g.wait = wait;
                    }
                }
                if let Some(&(wx, wz)) = g.path.first() {
                    let (dx, dz) = (wx - gx, wz - gz);
                    let l = dx.hypot(dz);
                    if l < 0.5 {
                        g.path.remove(0);
                    } else {
                        vx = dx / l * speed;
                        vz = dz / l * speed;
                    }
                }
            }
        }
        (vx, vz, face)
    }

    /// The way along the guards' paths from a point to a point (the points of the map to walk to).
    fn guard_route(&self, sim: &Sim, x: f32, z: f32, to: (f32, f32)) -> Vec<(f32, f32)> {
        let (Some(a), Some(b)) = (nearest_node(&sim.world, x, z), nearest_node(&sim.world, to.0, to.1)) else { return vec![to] };
        let mut out = vec![docks::node(a)];
        if let Some(r) = docks::route(a, b, !self.locked) {
            out.extend(r.into_iter().map(docks::node));
        }
        out.push(to);
        out
    }

    /// The HUD's marks: for each guard within 45 m, the bearing to him from the camera's view
    /// (radians, 0 ahead, clockwise), his meter and his state's first letter; and the light on him.
    pub fn json(&self, sim: &Sim) -> String {
        if !self.active() {
            return "null".into();
        }
        let (px, pz) = (sim.player.x, sim.player.z);
        let mut o = String::from("{\"g\":[");
        let mut first = true;
        for g in &self.guards {
            let Some(h) = sim.humans.iter().find(|h| h.id == g.id) else { continue };
            let d = (h.x - px).hypot(h.z - pz);
            if d > 45.0 || matches!(g.state, Aware::Down) {
                continue;
            }
            // the camera looks along (sin yaw, cos yaw)
            let a = wrap_angle((h.x - px).atan2(h.z - pz) - sim.cam.yaw);
            if !first {
                o.push(',');
            }
            first = false;
            o.push_str(&format!("[{:.2},{:.2},\"{}\",{:.0}]", -a, g.sus, &g.state.name()[..1], d));
        }
        o.push_str(&format!("],\"light\":{:.2},\"crouch\":{},\"alarm\":{},\"open\":{:.2}}}", self.light, sim.player.moves.crouch, self.alarm, (self.opening / item_spec(self.item.as_deref().unwrap_or("key")).0).min(1.0)));
        o
    }

    /// Snapshot fields (harness/docs/stealth.md).
    pub fn snapshot(&self, sim: &Sim) -> String {
        let s = &self;
        let states: Vec<&str> = s.guards.iter().map(|g| g.state.name()).collect();
        let sus: Vec<String> = s.guards.iter().map(|g| format!("{:.2}", g.sus)).collect();
        let (px, pz) = (sim.player.x, sim.player.z);
        let mut o = format!(
            ",\"stealth\":{},\"guards\":{},\"guard_states\":\"{}\",\"guard_sus\":\"{}\",\"detect\":{:.2},\
                \"seen_by\":{},\"light\":{:.2},\"crouch\":{},\"swim\":{},\"room\":\"{}\",\"indoor\":{:.2},\
                \"door_locked\":{},\"door_open\":{:.2},\"item\":\"{}\",\"lighter\":{},\"lights_off\":{},\
                \"fires\":{},\"dogs_free\":{},\"dogs_on\":{},\"alarm\":{},\"caught\":{},\"recaught\":{},\
                \"escape\":\"{}\",\"swum\":{},\"noise\":\"{}\",\"heard_by\":{},\"alerted\":{},\"suspicious\":{}",
            s.active(),
            s.guards.iter().filter(|g| g.state != Aware::Down).count(),
            states.join(","),
            sus.join(","),
            s.detect,
            s.seen_by,
            s.light,
            sim.player.moves.crouch,
            sim.player.moves.swim,
            docks::room_at(px, pz).map_or("", |r| r.name()),
            docks::indoor(px, pz),
            s.locked,
            s.door,
            s.item.as_deref().unwrap_or(""),
            s.lighter,
            s.lights_off,
            s.fires.len(),
            s.dogs.iter().filter(|d| d.free).count(),
            s.dogs.iter().filter(|d| d.on).count(),
            s.alarm,
            s.caught,
            s.recaught,
            s.escape,
            s.swum,
            s.last_noise,
            s.heard_by,
            s.guards.iter().filter(|g| g.state == Aware::Alert).count(),
            s.guards.iter().filter(|g| matches!(g.state, Aware::Suspicious | Aware::Investigating | Aware::Searching)).count(),
        );
        // the first four guards one by one: state, meter, metres to him, metres off his round's
        // next point (how far a distraction has pulled him)
        for (k, g) in s.guards.iter().take(4).enumerate() {
            let (gx, gz) = sim.humans.iter().find(|h| h.id == g.id).map_or((0.0, 0.0), |h| (h.x, h.z));
            let (lx, lz) = docks::local(gx, gz).unwrap_or((0.0, 0.0));
            o.push_str(&format!(",\"g{k}_state\":\"{}\",\"g{k}_sus\":{:.2},\"g{k}_dist\":{:.1},\"g{k}_lx\":{:.1},\"g{k}_lz\":{:.1},\"g{k}_cause\":\"{}\"", g.state.name(), g.sus, (gx - px).hypot(gz - pz), lx, lz, g.cause));
        }
        o
    }

    /// Harness: `stealth captive | patrols | off | guard <lx> <lz> <heading> [round] | at <lx> <lz>
    /// [heading] | give <item> [delay] | noise <kind> [lx lz] | throw | dogs | fire | drop |
    /// lighter | lights on|off | crouch on|off | unlock | alert` (harness/docs/stealth.md).
    pub fn command(&mut self, sim: &mut Sim, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let num = |i: usize, d: f32| a(i).parse::<f32>().unwrap_or(d);
        match a(0) {
            "captive" => self.hold_him(sim),
            "patrols" => self.patrols(sim),
            "off" | "reset" => self.clear(sim),
            "guard" => {
                let round = a(4).parse::<usize>().ok().filter(|r| *r < docks::ROUNDS.len()).unwrap_or(usize::MAX);
                self.post_guard(sim, num(1, 0.0), num(2, 0.0), num(3, 0.0), round);
            }
            "at" => {
                let (x, z) = docks::world(num(1, 0.0), num(2, 0.0));
                let h = num(3, sim.player.heading);
                if let Some(i) = sim.player_car() {
                    sim.cars[i].driver = Driver::None;
                }
                sim.player.car = None;
                sim.player.rag = None;
                sim.player.board = None;
                sim.player.x = x;
                sim.player.z = z;
                sim.player.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                sim.player.heading = h;
                sim.cam.yaw = h;
                sim.world.ensure(x, z, 10_000);
                sim.absorb_fresh_cells();
            }
            "give" => {
                let item = if a(1).is_empty() { "key" } else { a(1) };
                self.given = Some(item.to_string());
                self.item_at = sim.time + num(2, 0.0);
            }
            "noise" => {
                let kind = NoiseKind::from_name(a(1)).unwrap_or(NoiseKind::Throw);
                let (x, z) = if args.len() >= 4 { docks::world(num(2, 0.0), num(3, 0.0)) } else { (sim.player.x, sim.player.z) };
                self.noise(kind, x, z);
            }
            "throw" => {
                self.throw_cd = 0.0;
                self.throw(sim);
            }
            "dogs" => {
                for d in self.dogs.iter_mut() {
                    d.free = true;
                    d.t = 0.0;
                }
                let (x, z) = docks::world(docks::KENNEL.0, docks::KENNEL.1);
                self.noise(NoiseKind::Dogs, x, z);
            }
            "fire" => {
                let (_, x, z) = docks::SPOTS.iter().copied().find(|s| s.0 == Spot::Heap).unwrap();
                let (x, z) = docks::world(x, z);
                self.light_fire(sim, x, z);
            }
            "drop" => {
                self.dropped = false;
                let (_, x, z) = docks::SPOTS.iter().copied().find(|s| s.0 == Spot::Drop).unwrap();
                let (x, z) = docks::world(x, z);
                self.noise(NoiseKind::Break, x, z);
                self.dropped = true;
            }
            "lighter" => self.lighter = true,
            "lights" => self.lights_off = a(1) == "off",
            "crouch" => sim.player.moves.crouch = a(1) != "off",
            "unlock" => self.locked = false,
            "lock" => self.locked = true,
            "alert" => {
                let (px, pz) = (sim.player.x, sim.player.z);
                for g in self.guards.iter_mut() {
                    g.sus = 1.0;
                    g.state = Aware::Alert;
                    g.last = (px, pz);
                }
            }
            _ => {}
        }
    }
}

/// Pushes a circle of radius `r` at (x, z) out of a rectangle (x0, z0, x1, z1).
fn push_out(x: &mut f32, z: &mut f32, rect: docks::Rect, r: f32) {
    let (qx, qz) = (x.clamp(rect.0, rect.2), z.clamp(rect.1, rect.3));
    let (dx, dz) = (*x - qx, *z - qz);
    let d = dx.hypot(dz);
    if d >= r {
        return;
    }
    if d > 1e-4 {
        *x = qx + dx / d * r;
        *z = qz + dz / d * r;
    } else {
        // inside: out of the nearest side
        let pens = [(*x - rect.0, 0), (rect.2 - *x, 1), (*z - rect.1, 2), (rect.3 - *z, 3)];
        match pens.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1 {
            0 => *x = rect.0 - r,
            1 => *x = rect.2 + r,
            2 => *z = rect.1 - r,
            _ => *z = rect.3 + r,
        }
    }
}

/// The warehouse in the app shell (`feature::Feature`): the `stealth` commands, its snapshot
/// fields, the guards' marks and the light on him in the fight panel (its `fight` panel, `hw.panel`).
pub(crate) struct Warehouse;

/// The snapshot fields of `Stealth::snapshot`, the guards' for the first four
/// (harness/docs/stealth.md).
const SNAPSHOT_KEYS: &[&str] = &[
    "stealth", "guards", "guard_states", "guard_sus", "detect", "seen_by", "light", "crouch", "swim", "room",
    "indoor", "door_locked", "door_open", "item", "lighter", "lights_off", "fires", "dogs_free", "dogs_on", "alarm",
    "caught", "recaught", "escape", "swum", "noise", "heard_by", "alerted", "suspicious",
    "g0_state", "g0_sus", "g0_dist", "g0_lx", "g0_lz", "g0_cause", "g1_state", "g1_sus", "g1_dist", "g1_lx", "g1_lz", "g1_cause",
    "g2_state", "g2_sus", "g2_dist", "g2_lx", "g2_lz", "g2_cause", "g3_state", "g3_sus", "g3_dist", "g3_lx", "g3_lz", "g3_cause",
];

impl crate::feature::Feature for Warehouse {
    fn name(&self) -> &'static str {
        "stealth"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["stealth"]
    }

    /// `stealth cam <lx> <ly> <lz> <tx> <ty> <tz>`: a fixed camera in the warehouse's frame
    /// (heights above the ground); the rest is `Stealth::command`.
    fn command(&mut self, cx: &mut crate::feature::Cx, _line: &str, args: &[&str]) {
        let a: Vec<f32> = args.iter().filter_map(|v| v.parse().ok()).collect();
        if args.first() == Some(&"cam") && a.len() >= 6 {
            let (px, pz) = crate::docks::world(a[0], a[2]);
            let (tx, tz) = crate::docks::world(a[3], a[5]);
            cx.camera = Some(([px, a[1], pz], [tx, a[4], tz]));
        } else {
            with(cx.sim, |st, sim| st.command(sim, args));
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        of(sim).snapshot(sim)
    }

    fn hud(&mut self, cx: &mut crate::feature::Cx, page: &mut crate::feature::Page) {
        page.panel("fight").raw("stealth", &of(cx.sim).json(cx.sim));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The warehouse reset takes its own guards out of the world and nobody else's: somebody
    /// another feature has posted (the building site's watchman is marked the same way) stays
    /// where he is, still posted.
    #[test]
    fn a_reset_takes_the_warehouses_guards_and_leaves_the_others_posted() {
        let mut s = Sim::new(5);
        s.humans.clear();
        let (x, z) = docks::world(-30.0, 0.0);
        let w = s.spawn_human(HKind::Ped, x, z);
        s.humans[w].posted = true;
        let watchman = s.humans[w].id;
        let g = with(&mut s, |st, s| st.post_guard(s, -19.0, -6.0, 0.0, usize::MAX));
        let guard = of(&s).guards[g].id;
        assert!(s.humans.iter().any(|h| h.id == guard && h.posted), "the guard is not posted");
        with(&mut s, |st, s| st.clear(s));
        assert!(of(&s).guards.is_empty());
        assert!(s.humans.iter().all(|h| h.id != guard), "the warehouse's guard is still about");
        assert!(s.humans.iter().any(|h| h.id == watchman && h.posted), "the reset took somebody who was not the warehouse's");
        // and its patrols set out again, which reset first, leave him too
        with(&mut s, |st, s| st.patrols(s));
        assert!(!of(&s).guards.is_empty());
        assert!(s.humans.iter().any(|h| h.id == watchman && h.posted), "setting the patrols out took him");
    }

    fn seen(dist: f32, light: f32, crouch: bool) -> Seen {
        Seen { dist, off: 0.1, light, crouch, fast: false, clear: true }
    }

    #[test]
    fn seen_in_the_light_not_crouched_in_the_dark() {
        // nine metres off, straight ahead
        assert!(sight_rate(&seen(9.0, 0.9, false), false) > 0.5, "stood in the light he is seen");
        assert_eq!(sight_rate(&seen(9.0, 0.1, true), false), 0.0, "crouched in the dark he is not");
        // crouching in the light at the same distance still shows him, more slowly than standing
        let (stand, crouch) = (sight_rate(&seen(7.0, 0.9, false), false), sight_rate(&seen(7.0, 0.9, true), false));
        assert!(crouch > 0.0 && crouch < stand);
        // standing in the dark he is seen close to
        assert!(sight_rate(&seen(2.5, 0.1, false), false) > 0.0);
        // nothing behind the guard, nothing through a wall, everything at arm's length
        assert_eq!(sight_rate(&Seen { off: 2.5, ..seen(5.0, 1.0, false) }, false), 0.0);
        assert_eq!(sight_rate(&Seen { clear: false, ..seen(5.0, 1.0, false) }, false), 0.0);
        assert!(sight_rate(&Seen { off: 3.0, ..seen(1.0, 0.0, true) }, false) > 1.0);
        // the fringe of the cone sees less than its middle; an alert guard's cone is wider
        let fringe = Seen { off: CONE + 0.1, ..seen(6.0, 0.9, false) };
        assert!(sight_rate(&fringe, false) > 0.0 && sight_rate(&fringe, false) < sight_rate(&seen(6.0, 0.9, false), false));
        assert!(sight_rate(&fringe, true) > sight_rate(&fringe, false));
        // running carries further
        assert!(sight_range(0.5, false, true, false) > sight_range(0.5, false, false, false));
    }

    #[test]
    fn the_meter_climbs_through_the_states_and_drains_back() {
        let mut s = 0.0;
        let mut st = Aware::Unaware;
        let mut seen_states = vec![];
        let r = sight_rate(&seen(8.0, 0.9, false), false);
        for _ in 0..400 {
            s = (s + r * 0.01f32).min(1.0);
            st = next_state(st, s);
            if seen_states.last() != Some(&st) {
                seen_states.push(st);
            }
        }
        assert_eq!(seen_states, vec![Aware::Unaware, Aware::Suspicious, Aware::Investigating, Aware::Alert]);
        // alert, he loses him: searching, then his round
        for _ in 0..3000 {
            s = (s - drain(st) * 0.01).max(0.0);
            st = next_state(st, s);
        }
        assert_eq!(st, Aware::Unaware);
        // a fight or a man on the floor is not the meter's business
        assert_eq!(next_state(Aware::Down, 1.0), Aware::Down);
    }

    #[test]
    fn noises_carry_by_kind_and_less_through_walls() {
        assert!(hears(NoiseKind::Run, 9.0, false));
        assert!(!hears(NoiseKind::Run, 9.0, true));
        assert!(!hears(NoiseKind::Step, 5.0, false));
        assert!(hears(NoiseKind::Gun, 60.0, false));
        assert!(hears(NoiseKind::Throw, 8.0, false));
        // a bolt that clatters sends him to look; a shot puts him on alert
        assert!(heard(0.0, NoiseKind::Throw) >= INVESTIGATE && heard(0.0, NoiseKind::Throw) < 1.0);
        assert_eq!(heard(0.2, NoiseKind::Gun), 1.0);
        assert_eq!(next_state(Aware::Unaware, heard(0.0, NoiseKind::Throw)), Aware::Investigating);
        // every kind has a name it is known by
        for k in ["step", "run", "land", "throw", "break", "fight", "gun", "dogs", "fire", "engine", "door"] {
            assert_eq!(NoiseKind::from_name(k).unwrap().name(), k);
        }
    }

    #[test]
    fn the_way_out_is_pluggable() {
        assert_eq!(item_spec("key").2, "Unlock the door");
        assert!(item_spec("knife").0 > item_spec("key").0);
        assert!(item_spec("something else").0 > 0.0);
    }

    fn sim_at_docks() -> Sim {
        let mut s = Sim::new(5);
        let (x, z) = docks::world(-10.0, -6.0);
        s.player.x = x;
        s.player.z = z;
        s.player.y = ground_y(x, z);
        s.world.ensure(x, z, 10_000);
        s.absorb_fresh_cells();
        s
    }

    fn run(s: &mut Sim, secs: f32) {
        let inp = Input::default();
        let n = (secs * 60.0) as usize;
        for _ in 0..n {
            s.step(&inp, 1.0 / 60.0);
        }
    }

    #[test]
    fn a_guard_sees_him_in_the_light_but_not_crouched_in_the_dark() {
        // night, the lights on: the middle aisle is lit, the north aisle dark
        let mut s = sim_at_docks();
        s.hour = 23.0;
        // a guard at the west end of the middle aisle looking east along it; the player 9 m off
        with(&mut s, |st, s| st.post_guard(s, -19.0, -6.0, std::f32::consts::FRAC_PI_2, usize::MAX));
        with(&mut s, |st, s| st.command(s, &["at", "-10", "-6", "-1.57"]));
        run(&mut s, 2.0);
        assert!(of(&s).guards[0].sus > SUSPICIOUS, "in the light: {:?}", of(&s).guards[0].state);
        // the same in the dark aisle, crouched
        let mut s = sim_at_docks();
        s.hour = 23.0;
        with(&mut s, |st, s| st.post_guard(s, -19.0, -11.2, std::f32::consts::FRAC_PI_2, usize::MAX));
        with(&mut s, |st, s| st.command(s, &["at", "-10", "-11.2", "-1.57"]));
        s.player.moves.crouch = true;
        run(&mut s, 2.0);
        assert!(of(&s).light < 0.35, "the north aisle is lit {}", of(&s).light);
        assert!(of(&s).guards[0].sus < 0.05, "crouched in the dark he was seen: {}", of(&s).guards[0].sus);
    }

    #[test]
    fn a_thrown_bolt_pulls_a_guard_off_his_round() {
        let mut s = sim_at_docks();
        s.hour = 23.0;
        with(&mut s, |st, s| st.post_guard(s, -10.0, 0.0, 0.0, usize::MAX));
        let (x, z) = docks::world(-1.0, 0.0);
        mine(&mut s).noise(NoiseKind::Throw, x, z);
        // (the player out of the way, round the back)
        with(&mut s, |st, s| st.command(s, &["at", "17", "1", "0"]));
        run(&mut s, 0.5);
        assert_eq!(of(&s).guards[0].state, Aware::Investigating);
        run(&mut s, 5.0);
        let h = s.humans.iter().find(|h| h.id == of(&s).guards[0].id).unwrap();
        assert!((h.x - x).hypot(h.z - z) < 3.0, "the guard did not go to the noise");
    }

    #[test]
    fn captive_key_door_and_out() {
        let mut s = sim_at_docks();
        with(&mut s, |st, s| st.hold_him(s));
        assert!(of(&s).locked && of(&s).captive);
        assert_eq!(docks::room_at(s.player.x, s.player.z), Some(docks::Room::Store));
        // the locked door holds him
        let r = docks::store_door();
        let (mut x, mut z) = ((r.0 + r.2) * 0.5, (r.1 + r.3) * 0.5);
        doors(&s, &mut x, &mut z, 0.38);
        assert!((x - (r.0 + r.2) * 0.5).abs() > 0.1);
        // the key, at the door
        with(&mut s, |st, s| st.command(s, &["give", "key"]));
        run(&mut s, 0.2);
        assert_eq!(of(&s).item.as_deref(), Some("key"));
        let (dx, dz) = docks::world(docks::EAST_X + 0.9, (docks::STORE_DOOR.0 + docks::STORE_DOOR.1) * 0.5);
        s.player.x = dx;
        s.player.z = dz;
        assert!(with(&mut s, |st, s| st.use_key(s)));
        run(&mut s, 2.0);
        assert!(!of(&s).locked, "the key did not open the door");
    }
}
