//! Jobs and progression: honest graft round Skelby.
//!
//! A job is a list of stages; a stage is a set of targets that may be done in any order. Targets
//! are places (or the job's vehicle) and say how they are satisfied: on foot, pulled up in a
//! vehicle, or simply passed through. Destinations are picked deterministically from the generated
//! map (`build_job`), so the same board offers the same work to everybody, anywhere on the endless
//! map, and every target sits on a road edge or pavement that can always be reached.
//!
//! Work is found at boards: the wagon on the green, and a noticeboard on roughly one block in
//! eight. Money buys vehicles and upgrades at the wagon; a good name unlocks better work.
//!
//! The work's state (`Jobs`: the job he is on, the board in front of him and its list, the
//! banner, what a finished job left standing about) is this file's own, kept with the world
//! (`sim::Parts`): read with `of` and `on`, worked on with `with`, its methods handed the
//! simulation. His name, what he owns and what he has bought are the simulation's
//! (`sim/progress.rs`): the work reads and changes them there.
use crate::footing::{self, Asker, Hint};
use crate::sim::{door_local, gait_rate, seat_local, CarKind, Driver, Event, Fx, Input, JobCue, Known, Mode, Phase, PickKind, Pickup, Prop, Reply, Sim, Step, KIT_COB, KIT_FEED, KIT_HARNESS, KIT_PAINT, KIT_WHEEL, UP_SPRINGS};
use crate::math::lerp_angle;
use std::f32::consts::PI;
use crate::world::*;
use chore_map::plan;
use crate::roads::{self, layout::PlotKind, spots, spots::Spot, Net};
use std::fmt::Write as _;
use crate::grid::cell_of;
use crate::math::hash;

mod catalog;
pub use catalog::*;
mod labour;
mod run;
use run::{job_nearest, target_pos};

/// Where you stand to look for work at the wagon.
pub const CAMP_BOARD: (f32, f32) = (-57.5, -51.5);
/// Where a vehicle pulls up beside the green.
pub(crate) const CAMP_KERB: (f32, f32) = (-75.0, -44.0);
pub(crate) const TIERS: [(&str, i32); 5] = [("New face", 0), ("Known face", 15), ("Grafter", 45), ("Trusted hand", 100), ("Good name", 200)];

pub(crate) fn tier_of(rep: i32) -> usize {
    TIERS.iter().rposition(|t| rep >= t.1).unwrap_or(0)
}

/// The regulars who post work at the boards (G8): the wagon's is Maureen next door; the town's
/// boards share three more. (cast id, name). They greet him from `story/scenes/days-neighbours.txt`.
pub(crate) const REGULARS: [(&str, &str); 4] = [("maureen", "Maureen"), ("tommy", "Auld Tommy"), ("akhtar", "Mrs Akhtar"), ("bill", "Geordie Bill")];

/// The regular at board `k` (its index in `boards()`): their cast id.
pub(crate) fn regular(k: usize) -> Option<&'static str> {
    // (the building site's board is the builder's: none of the regulars posts there)
    let b = boards().get(k).filter(|b| !b.site)?;
    Some(if b.camp { REGULARS[0].0 } else { REGULARS[1 + k % 3].0 })
}

/// The regular whose board is at `origin` (where a board's jobs start): their name.
pub(crate) fn regular_at(origin: (f32, f32)) -> Option<&'static str> {
    let k = boards().iter().position(|b| (b.x - origin.0).hypot(b.z - origin.1) < 1.0)?;
    let id = regular(k)?;
    REGULARS.iter().find(|r| r.0 == id).map(|r| r.1)
}

/// Where the cob is brought home to: the kerb beside the wagon.
pub(crate) const GRY_HOME: (f32, f32) = (-75.0, -46.0);

/// Somebody who is given a lift: they wait where the job was taken, walk round to the nearside
/// front door when the motor pulls up, get in and sit.
#[derive(Clone, Debug)]
pub(crate) struct Rider {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) heading: f32,
    pub(crate) phase: f32,
    pub(crate) speed: f32,
    /// which townsperson (as `Human::look`)
    pub(crate) look: crate::look::Look,
    pub(crate) state: RiderState,
    /// seconds into `Reach` or `In`
    pub(crate) t: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RiderState {
    Wait,
    Walk,
    Reach,
    In,
    Seated,
}

const RIDER_REACH: f32 = 0.4;
const RIDER_IN: f32 = 0.75;

/// What the renderer needs to draw the passenger.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RiderView {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) heading: f32,
    pub(crate) phase: f32,
    pub(crate) speed: f32,
    pub(crate) look: crate::look::Look,
    /// the vehicle they are getting into or sat in
    pub(crate) car: Option<u32>,
    pub(crate) state: RiderState,
    /// how far through `Reach` or `In`, 0..1
    pub(crate) k: f32,
}

/// What the job has put on a vehicle, and what the player has in his arms.
#[derive(Clone, Debug, Default)]
pub struct LoadView {
    pub(crate) car: Option<u32>,
    pub(crate) load: Vec<PropKind>,
    pub(crate) carrying: bool,
}

pub(crate) struct Offer {
    pub(crate) job: Job,
    pub(crate) locked: bool,
}

/// One line of the list shown at a board.
pub struct Row {
    pub(crate) title: String,
    pub(crate) desc: String,
    pub(crate) pay: String,
    pub(crate) lock: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Yard {
    Repair(u32, i64),
    Recall,
    Feed,
    Harness,
    Wheel,
    Paint,
    Cob,
}

pub struct Jobs {
    pub(crate) active: Option<Job>,
    /// Board the player is standing at.
    pub(crate) at_board: Option<usize>,
    pub(crate) offers: Vec<Offer>,
    offers_key: (i32, i32, u32, usize),
    pub(crate) page: u8,
    pub(crate) rows: Vec<Row>,
    pub(crate) menu_title: String,
    pub(crate) menu_note: String,
    yard: Vec<Yard>,
    /// Result of the last job: "done:scrap", "failed:lift".
    pub(crate) last: String,
    pub(crate) last_pay: i64,
    pub(crate) banner: (String, String, bool),
    pub(crate) banner_t: f32,
    track: (u32, f32),
    cancel_t: f32,
    sync_t: f32,
    pub(crate) boards: Vec<(f32, f32, bool)>,
    boards_cell: (i32, i32),
    hint_t: f32,
    /// Vehicles a finished job has given back (the cob and trap brought home, the cob sold at
    /// the fair): each stands where it was left until nobody can see it, then goes
    /// (`Jobs::job_leave`). `true`: it is the player's cob, who is not on his tether meanwhile.
    pub(crate) left: Vec<(u32, bool)>,
}

impl Default for Jobs {
    fn default() -> Self {
        Jobs {
            active: None,
            at_board: None,
            offers: vec![],
            offers_key: (i32::MAX, 0, 0, 0),
            page: 0,
            rows: vec![],
            menu_title: String::new(),
            menu_note: String::new(),
            yard: vec![],
            last: String::new(),
            last_pay: 0,
            banner: (String::new(), String::new(), true),
            banner_t: 0.0,
            track: (0, 0.0),
            cancel_t: 0.0,
            sync_t: 0.0,
            boards: vec![],
            boards_cell: (i32::MAX, 0),
            hint_t: 6.0,
            left: vec![],
        }
    }
}

impl Jobs {
    /// A job set up and taken on: nothing tracked, no banner, no second press to cancel yet.
    fn fresh_start(&mut self) {
        self.track = (0, 0.0);
        self.banner_t = 0.0;
        self.cancel_t = 0.0;
    }

    /// The job under way, its markers due at once.
    fn take_on(&mut self, job: Job) {
        self.active = Some(job);
        self.sync_t = 0.0;
    }

    /// The banner across the screen for `secs`.
    fn banner(&mut self, title: String, sub: String, good: bool, secs: f32) {
        self.banner = (title, sub, good);
        self.banner_t = secs;
    }

    /// A job of kind `key` lost, having earned `earned` on the way.
    fn lost(&mut self, key: &str, earned: i64) {
        self.last = format!("failed:{}", key);
        self.last_pay = earned;
    }

    /// A job of kind `key` done for `pay` all told.
    fn paid(&mut self, key: &str, pay: i64) {
        self.last = format!("done:{}", key);
        self.last_pay = pay;
    }

    /// The clocks run.
    fn clocks(&mut self, dt: f32) {
        self.banner_t -= dt;
        self.cancel_t -= dt;
    }

    /// The boards the map is told of, when he has come into another cell: every one within a
    /// kilometre of (`px`, `pz`), and the wagon's.
    fn boards_near(&mut self, cell: (i32, i32), px: f32, pz: f32) {
        if cell != self.boards_cell {
            self.boards_cell = cell;
            // boards are few and far between: tell the map about every one within a kilometre, and the wagon's
            self.boards = boards().iter().filter(|b| b.camp || (b.x - px).hypot(b.z - pz) < 1000.0).map(|b| (b.x, b.z, b.camp)).collect();
        }
    }

    /// A new hand (`new`: no job done yet) with nothing on and no board in front of him:
    /// whether it is time for the hint.
    fn hint_due(&mut self, new: bool, dt: f32) -> bool {
        if self.hint_t > 0.0 && new && self.active.is_none() && self.at_board.is_none() {
            self.hint_t -= dt;
            return self.hint_t <= 0.0;
        }
        false
    }

    /// Whether the job's markers are due to be brought up to date (5 a second).
    fn sync_due(&mut self, dt: f32) -> bool {
        self.sync_t -= dt;
        let sync = self.sync_t <= 0.0;
        if sync {
            self.sync_t = 0.2;
        }
        sync
    }

    /// Away from the board: its menu shut.
    fn close_board(&mut self) {
        self.at_board = None;
        self.rows.clear();
    }}

/// What a thing at the wagon's yard costs.
fn yard_price(item: Yard) -> i64 {
    match item {
        Yard::Repair(_, p) => p,
        Yard::Recall => 15,
        Yard::Feed => 20,
        Yard::Harness => 90,
        Yard::Wheel => 60,
        Yard::Paint => 240,
        Yard::Cob => 900,
    }
}

// ---------------------------------------------------------------------------------------------
// Places
// ---------------------------------------------------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('\\', "").replace('"', "'")
}

fn money(v: i64) -> String {
    format!("\u{a3}{}", v)
}

// ---------------------------------------------------------------------------------------------
// Simulation side
// ---------------------------------------------------------------------------------------------

/// What a scene asks about the jobs (`sim::JobCue`: the simulation hands it on,
/// `app::systems`).
pub(crate) fn cue(s: &mut Sim, c: JobCue) -> Reply {
    with(s, |jobs, s| match c {
        JobCue::Start(kind, seed) => {
            if let Some(kind) = JobKind::from_key(kind) {
                jobs.job_start(s, kind, seed, None);
            }
        }
        JobCue::Story { title, text, at, r, mode, car, dwell } => jobs.job_story(s, title, text, at.0, at.1, r, mode, car, dwell),
        JobCue::Cancel => jobs.job_cancel(s),
        JobCue::Forget => jobs.last.clear(),
        JobCue::Goto => jobs.job_goto(s),
        JobCue::Marker(x, z) => {
            if let Some(j) = jobs.active.as_mut() {
                if j.kind == JobKind::Story {
                    if let Some(t) = j.stages.get_mut(0).and_then(|s| s.targets.get_mut(0)) {
                        t.x = x;
                        t.z = z;
                    }
                }
            }
        }
        JobCue::Clear => jobs.job_leave_now(s),
    });
    Reply::Done
}

/// The jobs' system in the step (`app::systems::STEPS`).
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Jobs, |s, inp, dt| with(s, |j, s| j.update_jobs(s, inp, dt)))];

/// To read: the job he is on, the board he is at and its list, how the last job ended.
pub(crate) fn of(s: &dyn Known) -> &Jobs {
    static NONE: std::sync::OnceLock<Jobs> = std::sync::OnceLock::new();
    s.parts().get::<Jobs>().unwrap_or_else(|| NONE.get_or_init(Jobs::default))
}

/// The job he is on.
pub(crate) fn on(s: &dyn Known) -> Option<&Job> {
    of(s).active.as_ref()
}

/// To change a plain fact of the work where it stands (the tests: a job's clock).
#[cfg(test)]
pub(crate) fn mine(s: &mut Sim) -> &mut Jobs {
    s.parts.own()
}

/// Taken out for as long as `f` works on them beside the simulation, and put back.
pub(crate) fn with<R>(s: &mut Sim, f: impl FnOnce(&mut Jobs, &mut Sim) -> R) -> R {
    let mut j = s.parts.lend::<Jobs>();
    let r = f(&mut j, s);
    s.parts.back(j);
    r
}

/// What the simulation says that the jobs go by (`app::systems::HEARS`): a tile of the map
/// has come in, with its noticeboard; he is out of the game for a while, and whatever job he
/// was on is lost.
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    match *ev {
        Event::Fresh(k) => board_spawn(s, k),
        Event::Out { nicked } => with(s, |j, s| j.job_fail(s, if nicked { "Nicked, and the muskra's kept the lot" } else { "You were in no state to finish it" })),
        _ => {}
    }
}

/// His keys while he stands at a board with no job on (`app::systems::KEYS`): the number keys
/// pick from its list instead of changing weapon.
pub(crate) fn keys(s: &mut Sim, inp: &Input) -> Input {
    let mut pin = *inp;
    if of(s).board_open() {
        pin.weapon = None;
        pin.wheel = 0;
    }
    pin
}

/// The vehicle the job he is on wants him in (`Systems::sought`).
pub(crate) fn sought(s: &Sim) -> Option<u32> {
    on(s).and_then(|j| j.car)
}

/// Where the job he is on wants him next, if anywhere: the nearest place of its stage still to
/// get to, and how far off it is, metres (a story stage's place too).
pub(crate) fn heading_to(s: &Sim) -> Option<(f32, f32, f32)> {
    job_nearest(s, on(s)?).map(|(_, x, z, d)| (x, z, d))
}

/// What going down or being nicked takes off him of the work (`Systems::lost`): the job he is
/// on, and the stock he put money into for it. Not a story stage: that is set up again.
pub(crate) fn lost(s: &Sim, _nicked: bool) -> Option<String> {
    let j = on(s).filter(|j| j.kind != JobKind::Story)?;
    Some(if j.stake > 0 { format!("the job and \u{a3}{} of stock", j.stake) } else { "the job".to_string() })
}

impl Jobs {
    /// True while the player's own cob has been made off with (the Gry job): it is not on its
    /// tether by the wagon.
    pub(crate) fn gry_chored(&self) -> bool {
        // (and while the trap he came home in still stands about: he is in its shafts)
        self.active.as_ref().map_or(false, |j| j.kind == JobKind::Gry) || self.left.iter().any(|l| l.1)
    }

    // ---------------- boards ----------------

    fn refresh_offers(&mut self, sim: &mut Sim, k: usize, b: &Board) {
        let tier = tier(sim);
        let key = (k as i32, 0, sim.progress.done, tier);
        if self.offers_key == key {
            return;
        }
        self.offers_key = key;
        self.offers.clear();
        for (slot, kind) in board_kinds(k, sim.progress.done).into_iter().enumerate() {
            let seed = (hash(k as i32, 0, 300 + slot as u32) ^ sim.progress.done.wrapping_mul(2654435761)) % 100_000;
            if let Some(job) = build_job(kind, seed, (b.x, b.z), tier) {
                self.offers.push(Offer { locked: tier < kind.min_tier(), job });
            }
        }
    }

    fn board_tick(&mut self, sim: &mut Sim, inp: &Input) {
        let (px, pz) = (sim.him().x, sim.him().z);
        let in_car = sim.him().car.is_some();
        let mut found = None;
        if !sim.him().dead && !sim.him().down {
            for (k, b) in boards().iter().enumerate() {
                let d = (b.x - px).hypot(b.z - pz);
                let reach = if b.camp && in_car { 0.0 } else if in_car { 10.0 } else { 4.5 };
                if d < reach && (!in_car || sim.him().speed < 1.5) {
                    found = Some((k, b));
                    break;
                }
            }
        }
        let Some((k, b)) = found else {
            self.close_board();
            self.page = 0;
            return;
        };
        if self.at_board != Some(k) {
            self.at_board = Some(k);
            self.page = 0;
            sim.show(Fx::Sound { name: "click", vol: 0.7 });
        }
        self.refresh_offers(sim, k, b);
        let hot = sim.heat.level > 0;
        let tier = tier(sim);
        let mut rows = vec![];
        self.menu_note = if hot { "Nobody is hiring with the muskra's about".to_string() } else { String::new() };
        if self.page == 0 {
            // (and whose work it is: the board's regular, G8)
            let who = regular_at((b.x, b.z)).map(|w| format!(" \u{b7} {}", w.to_uppercase())).unwrap_or_default();
            self.menu_title = if b.camp { format!("THE WAGON \u{b7} WORK{}", who) } else { format!("WORK \u{b7} {}{}", b.name.to_uppercase(), who) };
            for o in &self.offers {
                let j = &o.job;
                let km = format!("{:.1} km", j.dist / 1000.0);
                let desc = match j.kind {
                    JobKind::Chippy => format!("{} suppers round {}, any order, on foot or by motor", j.stages[0].targets.len(), j.place),
                    JobKind::Scrap => format!("{} lots off the pavements, weigh in at {} \u{b7} {}", j.stages[1].targets.len(), j.place, km),
                    JobKind::Lift => format!("{} wants taking to {} \u{b7} {}", j.giver, j.place, km),
                    JobKind::Hay => format!("Bales from the farm on {} for the cob \u{b7} {}", j.place, km),
                    JobKind::Tarmac => format!("Tarmac for a drive on {} before it goes off \u{b7} {}", j.place, km),
                    JobKind::Boot => format!("Buy \u{a3}{} of stock here, sell at {} \u{b7} {}", j.stake, j.place, km),
                    JobKind::Moor => format!("The vet's parcel over {} against the clock", j.place),
                    JobKind::Fetch => format!("{}'s {} was chored and dumped round {}", j.giver, car_word(j.fetch.0), j.place),
                    JobKind::Gry => format!("The cob's gone off his tether, trap and all. Seen round {} \u{b7} {}", j.place, km),
                    JobKind::Stall => format!("A pitch on {} for the day: {} sales against the clock, on foot", j.place, j.stages.len() / 2),
                    JobKind::Match => format!("{} has to be at {} for kick-off \u{b7} {}", j.giver, j.place, km),
                    JobKind::Fair => format!("{} wants a cob driven to {} and shown \u{b7} {}", j.giver, j.place, km),
                    JobKind::Story => j.label.clone(),
                    JobKind::Labour => format!("Blocks by dumper from the compound to three plots on {}, against the clock", j.place),
                };
                let pay = if j.kind == JobKind::Boot { format!("{} \u{2192} {}", money(j.stake), money(j.estimate())) } else { format!("~{}", money(j.estimate())) };
                let lock = if o.locked { format!("For a {}", TIERS[j.kind.min_tier()].0.to_lowercase()) } else { String::new() };
                rows.push(Row { title: j.kind.title().to_string(), desc, pay, lock });
            }
            if b.camp {
                while rows.len() < 3 {
                    rows.push(Row { title: String::new(), desc: String::new(), pay: String::new(), lock: String::new() });
                }
                rows.push(Row { title: "The yard \u{203a}".into(), desc: "Feed, harness, the trap, the varder: and one day a second cob".into(), pay: "shop".into(), lock: String::new() });
            }
        } else {
            self.menu_title = "THE WAGON \u{b7} YARD".to_string();
            // (what he has on him, so that the prices mean something)
            self.menu_note = format!("You've {} in your pocket", money(sim.him().cash));
            self.yard = yard_items(sim);
            for y in &self.yard {
                let (title, desc) = match *y {
                    Yard::Repair(..) => ("Fix it up", "Knock the dents out of the worst one stood here, trap or motor"),
                    Yard::Recall => ("Have my motors brought round", "Whatever you own, back by the green"),
                    Yard::Feed => ("A sack of feed", "For the cob: his wind lasts longer at a canter"),
                    Yard::Harness => ("New harness", "Brass on the browband: his wind comes back quicker"),
                    Yard::Wheel => ("A better trap wheel", "Mends the trap, and it takes a knock without going lame"),
                    Yard::Paint => ("Paint and brass for the varder", "Red and green and gold, the way it was"),
                    Yard::Cob => ("A second cob", "A young one off the fair's dealers, for breeding: the start of it"),
                };
                rows.push(Row { title: title.into(), desc: desc.into(), pay: money(yard_price(*y)), lock: String::new() });
            }
            while rows.len() < 3 {
                rows.push(Row { title: String::new(), desc: String::new(), pay: String::new(), lock: String::new() });
            }
            rows.push(Row { title: "\u{2039} Back to the work".into(), desc: String::new(), pay: String::new(), lock: String::new() });
        }
        self.rows = rows;

        // choose with the number keys; F takes the first job going when no vehicle is in reach
        let mut pick = inp.weapon;
        if pick.is_none() && inp.use_pressed && !in_car && self.page == 0 && !sim.cars().iter().any(|c| !c.wreck && (c.x - px).hypot(c.z - pz) < 4.4) {
            pick = self.offers.iter().position(|o| !o.locked);
        }
        let Some(n) = pick else { return };
        if b.camp && n == 3 {
            self.page = 1 - self.page;
            sim.show(Fx::Sound { name: "click", vol: 1.0 });
            return;
        }
        if self.page == 1 {
            if let Some(item) = self.yard.get(n).copied() {
                yard_buy(sim, item);
            }
            return;
        }
        if n >= self.offers.len() {
            return;
        }
        if hot {
            toast(sim, "LOSE THE MUSKRA'S FIRST");
            return;
        }
        if self.offers[n].locked {
            let need = TIERS[self.offers[n].job.kind.min_tier()].0;
            toast(sim, format!("THEY WANT A {} FOR THAT (YOU: {})", need.to_uppercase(), TIERS[tier].0.to_uppercase()));
            sim.show(Fx::Sound { name: "click", vol: 1.0 });
            return;
        }
        if sim.him().cash < self.offers[n].job.stake {
            toast(sim, format!("YOU NEED \u{a3}{} TO BUY THE STOCK", self.offers[n].job.stake));
            return;
        }
        let job = self.offers[n].job.clone();
        self.close_board();
        self.job_begin(sim, job, Some(b));
    }

    /// True while the number keys belong to a board's list rather than the weapons.
    pub(crate) fn board_open(&self) -> bool {
        self.active.is_none() && self.at_board.is_some()
    }

    // ---------------- harness helpers ----------------

    /// Moves the player (and the vehicle they are in) onto the nearest target still to do.
    pub(crate) fn job_goto(&mut self, sim: &mut Sim) {
        let Some(job) = self.active.take() else { return };
        if let Some((ti, x, z, _)) = job_nearest(sim, &job) {
            let mode = job.stages[job.stage].targets[ti].mode;
            // beside rather than on top of things that are solid or that the player must walk to
            let (x, z) = match (mode, sim.him().car.is_some()) {
                (Mode::Enter, _) | (Mode::Foot, true) => (x + 3.0, z),
                _ => (x, z),
            };
            match sim.player_car() {
                Some(i) => {
                    let c = &mut sim.rig().vehicles[i];
                    c.x = x;
                    c.z = z;
                    c.vx = 0.0;
                    c.vz = 0.0;
                }
                None => {
                    // (he may be half way out of a vehicle: that is cut short)
                    let p = sim.rig().him;
                    p.board = None;
                    p.x = x;
                    p.z = z;
                    p.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                }
            }
            sim.make_town_at(x, z);
        }
        self.active = Some(job);
    }

    /// Puts the vehicle the player is in on the road `back` metres short of the nearest target,
    /// in the lane that leads to it, stopped (the harness's `job approach`).
    pub(crate) fn job_approach(&mut self, sim: &mut Sim, back: f32) {
        let Some(job) = self.active.as_ref() else { return };
        let Some((_, x, z, _)) = job_nearest(sim, job) else { return };
        let n = net();
        let Some(hit) = n.nearest_where(x, z, 40.0, |_, e| e.class.traffic() && !e.oneway) else { return };
        let ed = &n.edges[hit.edge as usize];
        let (lo, hi) = (ed.ta + 6.0, ed.len - ed.tb - 6.0);
        let fwd = hit.off >= 0.0;
        let s0 = if fwd { (hit.s - back).max(lo) } else { (hit.s + back).min(hi) };
        let (p, h) = n.lane(hit.edge, s0, fwd);
        if let Some(i) = sim.player_car() {
            let c = &mut sim.rig().vehicles[i];
            (c.x, c.z, c.h, c.vx, c.vz) = (p[0], p[1], h, 0.0, 0.0);
            sim.look_along(h);
        }
    }

    // ---------------- output ----------------

    /// Everything the page needs to draw the job panel, the board list and the map markers.
    pub(crate) fn jobs_json(&self, sim: &Sim) -> String {
        let j = self;
        let tier = tier(sim);
        let mut o = String::with_capacity(700);
        let next = TIERS.get(tier + 1).map_or(0, |t| t.1);
        let _ = write!(o, "{{\"rep\":{},\"tier\":\"{}\",\"tn\":{},\"prev\":{},\"next\":{}", sim.progress.rep, TIERS[tier].0, tier, TIERS[tier].1, next);
        if j.banner_t > 0.0 {
            let _ = write!(o, ",\"banner\":[\"{}\",\"{}\",{}]", esc(&j.banner.0), esc(&j.banner.1), j.banner.2);
        }
        o.push_str(",\"boards\":[");
        for (k, b) in j.boards.iter().enumerate() {
            let _ = write!(o, "{}[{:.0},{:.0},{}]", if k > 0 { "," } else { "" }, b.0, b.1, b.2 as u8);
        }
        o.push(']');
        if let Some(job) = &j.active {
            let st = &job.stages[job.stage.min(job.stages.len() - 1)];
            let near = job_nearest(sim, job);
            let n = st.targets.iter().filter(|t| t.act != Act::Stow).count();
            let mut text = st.text.clone();
            if job.blocked {
                text = "Lose the muskra's first: nobody deals with them about".into();
            } else if job.carrying {
                text = "Carry the bale to your motor".into();
            } else if job.kind.needs_van() && job.stage > 0 && sim.him().car != job.car {
                text = "Get back in the van".into();
            }
            let sub = if n > 1 { format!("{}/{}", job.items.min(n as u32), n) } else { String::new() };
            let _ = write!(o, ",\"job\":{{\"kind\":\"{}\",\"title\":\"{}\",\"text\":\"{}\",\"sub\":\"{}\",\"stage\":{},\"stages\":{}", job.kind.key(), esc(job.title()), esc(&text), sub, job.stage, job.stages.len());
            if let Some(t) = job.timer {
                let _ = write!(o, ",\"timer\":{:.1},\"tt\":{:.1}", t.max(0.0), job.timer_total);
            }
            if let (Some(c), true) = (job.cond, job.stage >= job.cond_from) {
                let _ = write!(o, ",\"cond\":{:.0},\"cl\":\"{}\"", c.max(0.0), job.cond_label);
            }
            if job.kind == JobKind::Scrap && job.stage == 2 {
                let _ = write!(o, ",\"load\":\"{} lots aboard\"", job.items);
            }
            if job.dwell_i != usize::MAX {
                let d = st.targets.get(job.dwell_i).map_or(0.0, |t| t.dwell);
                if d > 0.3 {
                    let _ = write!(o, ",\"dw\":{:.2}", (job.dwell_t / d).min(1.0));
                }
            }
            o.push_str(",\"tg\":[");
            let mut first = true;
            let mut area = None;
            let (px, pz) = (sim.him().x, sim.him().z);
            for t in st.targets.iter().filter(|t| !t.done && !(t.act == Act::Bale && job.carrying)) {
                let (x, z) = target_pos(sim, job, t);
                if let Some(a) = t.hid {
                    if (x - px).hypot(z - pz) > 45.0 {
                        area = Some(a);
                        continue;
                    }
                }
                let _ = write!(o, "{}[{:.0},{:.0}]", if first { "" } else { "," }, x, z);
                first = false;
            }
            o.push(']');
            if let Some(a) = area {
                let _ = write!(o, ",\"area\":[{:.0},{:.0},{:.0}]", a.0, a.1, a.2);
            }
            // nearest target in camera space (right, up, forward) for the on-screen marker
            if let Some((ti, x, z, d)) = near {
                let (mut mx, mut mz, mut dist) = (x, z, d);
                if let Some(a) = st.targets[ti].hid {
                    if d > 45.0 {
                        mx = a.0;
                        mz = a.1;
                        dist = ((mx - px).hypot(mz - pz) - a.2).max(0.0);
                    }
                }
                let inside = sim.him().car.is_some() && sim.him().car == job.car && (st.targets[ti].mode == Mode::Enter || st.targets[ti].follow_car);
                // (STORY HOOK: not over a cut scene or a conversation, which hold the camera)
                if !inside && !sim.asked.shield {
                    let f = (sim.shot().target - sim.shot().pos).normalize();
                    let r = f.cross(&crate::math::v3(0.0, 1.0, 0.0)).normalize();
                    let u = r.cross(&f);
                    let p = crate::math::v3(mx, footing::at(mx, mz, Asker::Feet, Hint::NONE).y + 2.2, mz) - sim.shot().pos;
                    let _ = write!(o, ",\"mk\":[{:.2},{:.2},{:.2}],\"dist\":{:.0}", p.dot(&r), p.dot(&u), p.dot(&f), dist);
                }
            }
            o.push('}');
        } else if !j.rows.is_empty() {
            // (`yard`: the wagon's shop page, which the page draws in its own colour)
            let _ = write!(o, ",\"menu\":{{\"title\":\"{}\",\"note\":\"{}\",\"yard\":{},\"rows\":[", esc(&j.menu_title), esc(&j.menu_note), j.page == 1);
            for (k, r) in j.rows.iter().enumerate() {
                let _ = write!(o, "{}[\"{}\",\"{}\",\"{}\",\"{}\"]", if k > 0 { "," } else { "" }, esc(&r.title), esc(&r.desc), esc(&r.pay), esc(&r.lock));
            }
            o.push_str("]}");
        }
        o.push('}');
        o
    }

    /// Job fields for the harness snapshot (a JSON fragment starting with a comma).
    pub(crate) fn jobs_snapshot(&self, sim: &Sim) -> String {
        let j = self;
        let mut o = String::with_capacity(300);
        let offers: Vec<String> = j.offers.iter().map(|f| if f.locked { format!("{}*", f.job.kind.key()) } else { f.job.kind.key().to_string() }).collect();
        let _ = write!(
            o,
            ",\"rep\":{},\"tier\":{},\"jobs_done\":{},\"owned\":{},\"upgrades\":{},\"kit\":{},\"at_board\":{},\"offers\":\"{}\",\"job_last\":\"{}\",\"job_last_pay\":{}",
            sim.progress.rep, tier(sim), sim.progress.done, sim.progress.owned, sim.progress.upgrades, sim.progress.kit, self.board_open(),
            if self.board_open() { offers.join(",") } else { String::new() }, j.last, j.last_pay
        );
        match &j.active {
            Some(job) => {
                let near = job_nearest(sim, job);
                let (tx, tz, d) = near.map_or((0.0, 0.0, 0.0), |n| (n.1, n.2, n.3));
                let left = job.cur().map_or(0, |s| s.targets.iter().filter(|t| !t.done).count());
                let _ = write!(
                    o,
                    ",\"job\":\"{}\",\"job_stage\":{},\"job_stages\":{},\"job_text\":\"{}\",\"job_tx\":{:.1},\"job_tz\":{:.1},\"job_dist\":{:.1},\"job_left\":{},\"job_timer\":{:.1},\"job_cond\":{:.0},\"job_items\":{},\"job_blocked\":{},\"job_lent\":{},\"job_in_car\":{},\"job_place\":\"{}\"",
                    job.kind.key(),
                    job.stage,
                    job.stages.len(),
                    esc(job.cur().map_or("", |s| s.text.as_str())),
                    tx,
                    tz,
                    d,
                    left,
                    job.timer.unwrap_or(-1.0),
                    job.cond.unwrap_or(-1.0),
                    job.items,
                    job.blocked,
                    job.lent,
                    job.car.is_some() && job.car == sim.him().car,
                    esc(&job.place),
                );
            }
            None => o.push_str(",\"job\":\"\",\"job_stage\":-1"),
        }
        o
    }

    /// The harness's `job ...`, `rep <n>`, `own <thing>` and `progress save|reset`
    /// (harness/docs/jobs.md): `name` the first word of `line`, `args` the rest.
    pub(crate) fn jobs_command(&mut self, sim: &mut Sim, name: &str, line: &str, args: &[&str]) {
        let a: Vec<f32> = args.iter().filter_map(|v| v.parse().ok()).collect();
        let g = |i: usize, d: f32| a.get(i).copied().unwrap_or(d);
        let (word, arg) = (args.first().copied().unwrap_or(""), args.get(1).copied().unwrap_or(""));
        match name {
            "job" => match word {
                "start" => {
                    if let Some(kind) = JobKind::from_key(arg) {
                        self.job_start(sim, kind, g(0, 1.0) as u32, None);
                    }
                }
                "goto" => self.job_goto(sim),
                "approach" => self.job_approach(sim, g(0, 130.0)),
                "cancel" => self.job_cancel(sim),
                // `job board`: the nearest board; `job board camp`: the wagon's; `job board
                // <name>`: the board of the named place (any part of its name)
                "board" => {
                    let rest = line.splitn(3, ' ').nth(2).unwrap_or("").trim().to_lowercase();
                    let named = (!rest.is_empty() && rest != "camp").then(|| boards().iter().find(|b| !b.camp && b.name.to_lowercase().contains(&rest))).flatten();
                    let (x, z, f) = match named {
                        Some(b) => (b.stand().0, b.stand().1, b.face),
                        None if arg == "camp" => (CAMP_BOARD.0, CAMP_BOARD.1 - 1.5, (0.0, 1.0)),
                        None => {
                            let (x, z) = nearest_board(sim);
                            let b = boards().iter().find(|b| (b.stand().0 - x).abs() < 0.01 && (b.stand().1 - z).abs() < 0.01);
                            (x, z, b.map_or((0.0, 1.0), |b| b.face))
                        }
                    };
                    sim.stand(x, z, f.0.atan2(f.1));
                }
                "timer" => {
                    if let Some(j) = self.active.as_mut() {
                        j.timer = Some(g(0, 5.0));
                    }
                }
                _ => {}
            },
            "rep" => sim.progress.rep = g(0, 0.0) as i32,
            "own" => sim.grant(word),
            "progress" => match word {
                "reset" => {
                    self.job_cancel(sim);
                    sim.reset_progress();
                    self.offers_key.0 = i32::MAX;
                }
                "save" => sim.progress.stale(),
                _ => {}
            },
            _ => {}
        }
    }
}

fn toast(sim: &mut Sim, s: impl Into<String>) {
    sim.show(Fx::Toast(s.into()));
}

pub(crate) fn tier(sim: &Sim) -> usize {
    tier_of(sim.progress.rep)
}

/// Puts the cell's noticeboard into the world (called when a cell is generated).
fn board_spawn(sim: &mut Sim, k: (i32, i32)) {
    for (_, b) in boards_in(k.0, k.1) {
        board_put(sim, b);
    }
}

fn board_put(sim: &mut Sim, b: &Board) {
    // (the building site's board has two ids of its own, beside the site's people's
    // (`site.rs`): it takes none of the simulation's, so that the town is the same with
    // it as it was without)
    let id = if b.site { labour::BOARD_IDS.0 } else { sim.id() };
    sim.pickups.push(Pickup { id, kind: PickKind::Ammo, x: b.x, z: b.z, ttl: -1.0, amount: 0, tag: 2 });
    if !b.camp {
        let id = if b.site { labour::BOARD_IDS.1 } else { sim.id() };
        // it faces the pavement, where whoever reads it stands
        let (x, z) = (b.x + b.face.0 * 0.9, b.z + b.face.1 * 0.9);
        sim.props.push(Prop { id, kind: PropKind::Board, color: 0, x, y: footing::at(x, z, Asker::Walker, Hint::NONE).y, z, yaw: (-b.face.0).atan2(-b.face.1), ..Default::default() });
    }
}

fn yard_items(sim: &Sim) -> Vec<Yard> {
    let mut v = vec![];
    let near = |c: &&crate::sim::Car| (c.x - CAMP_KERB.0).hypot(c.z - CAMP_KERB.1) < 90.0;
    if let Some(c) = sim.cars().iter().filter(|c| !c.wreck && (c.own > 0 || Some(c.id) == sim.him().car)).filter(near).filter(|c| c.hp < c.kind.spec().hp - 1.0).min_by(|a, b| a.hp.total_cmp(&b.hp)) {
        v.push(Yard::Repair(c.id, (((c.kind.spec().hp - c.hp) * 0.8) as i64).max(5)));
    }
    let owned = sim.progress.owned;
    let away = (1..=3u8).any(|s| owned & (1 << (s - 1)) != 0 && !sim.cars().iter().any(|c| c.own == s && !c.wreck && near(&c)));
    if away {
        v.push(Yard::Recall);
    }
    // the dream, cheapest first: the second cob last of all
    for (bit, y) in [(KIT_FEED, Yard::Feed), (KIT_HARNESS, Yard::Harness), (KIT_WHEEL, Yard::Wheel), (KIT_PAINT, Yard::Paint), (KIT_COB, Yard::Cob)] {
        if sim.progress.kit & bit == 0 {
            v.push(y);
        }
    }
    v.truncate(3);
    v
}

fn yard_buy(sim: &mut Sim, item: Yard) {
    let price = yard_price(item);
    if sim.him().cash < price {
        toast(sim, format!("NOT ENOUGH: THAT IS \u{a3}{}", price));
        sim.show(Fx::Sound { name: "click", vol: 1.0 });
        return;
    }
    sim.pay(-price);
    match item {
        Yard::Repair(id, _) => {
            sim.mend_car(id);
            toast(sim, "GOOD AS IT EVER WAS");
        }
        Yard::Recall => {
            for s in 1..=3u8 {
                if sim.progress.owned & (1 << (s - 1)) != 0 {
                    sim.park_owned(s);
                }
            }
            toast(sim, "YOUR MOTORS ARE BACK BY THE GREEN");
        }
        Yard::Feed => {
            sim.progress.kit |= KIT_FEED;
            toast(sim, "A SACK OF FEED IN THE VARDER: THE COB'S WIND LASTS LONGER");
        }
        Yard::Harness => {
            sim.progress.kit |= KIT_HARNESS;
            toast(sim, "NEW HARNESS ON THE COB, BRASS ON THE BROWBAND");
        }
        Yard::Wheel => {
            sim.progress.kit |= KIT_WHEEL;
            // (and the trap he has by him is mended)
            let by: Vec<u32> = sim.cars().iter().filter(|c| c.kind == CarKind::Trap && !c.wreck && (c.x - CAMP_KERB.0).hypot(c.z - CAMP_KERB.1) < 90.0).map(|c| c.id).collect();
            for id in by {
                sim.mend_car(id);
            }
            toast(sim, "A NEW WHEEL ON THE TRAP: IT'LL TAKE A KNOCK NOW");
        }
        Yard::Paint => {
            sim.progress.kit |= KIT_PAINT;
            toast(sim, "PAINT AND BRASS FOR THE VARDER: A DAY'S WORK, AND IT SHINES");
        }
        Yard::Cob => {
            sim.progress.kit |= KIT_COB;
            toast(sim, "A SECOND COB: ON THE TETHER BY YOURS BY THE MORNING");
        }
    }
    sim.show(Fx::Sound { name: "pickup", vol: 1.0 });
    sim.progress.stale();
}

/// Where to stand at the nearest board to the player: (x, z).
pub(crate) fn nearest_board(sim: &dyn Known) -> (f32, f32) {
    let (px, pz) = (sim.him().x, sim.him().z);
    boards().iter().map(|b| b.stand()).min_by(|a, b| (a.0 - px).hypot(a.1 - pz).total_cmp(&(b.0 - px).hypot(b.1 - pz))).unwrap_or(CAMP_BOARD)
}

/// Jobs and progression in the app shell (`feature::Feature`): the `job`, `rep`, `own` and
/// `progress` commands, the job fields of the snapshot, the job panel (`hw.panel`).
pub(crate) struct Work;

/// The snapshot fields of `Jobs::jobs_snapshot` (harness/docs/jobs.md).
const SNAPSHOT_KEYS: &[&str] = &[
    "rep", "tier", "jobs_done", "owned", "upgrades", "kit", "at_board", "offers", "job_last", "job_last_pay", "job", "job_stage", "job_stages", "job_text", "job_tx", "job_tz", "job_dist", "job_left", "job_timer", "job_cond", "job_items", "job_blocked", "job_lent", "job_in_car", "job_place",
];

impl crate::feature::Feature for Work {
    fn name(&self) -> &'static str {
        "job"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["job", "rep", "own", "progress"]
    }

    fn command(&mut self, cx: &mut crate::feature::Cx, line: &str, args: &[&str]) {
        let name = line.split_whitespace().next().unwrap_or("");
        with(cx.sim, |j, s| j.jobs_command(s, name, line, args));
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        of(sim).jobs_snapshot(sim)
    }

    /// The job panel, the board's list and the map's markers; the Romanes words he knows take
    /// the place of the English ones (STORY HOOK).
    fn hud(&mut self, cx: &mut crate::feature::Cx, page: &mut crate::feature::Page) {
        let json = cx.story().swap_hud(&of(cx.sim).jobs_json(cx.sim));
        page.panel("job").fields(json.strip_prefix('{').and_then(|j| j.strip_suffix('}')).unwrap_or(&json));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::progress::{OWN_HATCH, OWN_VAN, UP_TUNE};

    fn run(s: &mut Sim, secs: f32) {
        let inp = Input::default();
        for _ in 0..(secs * 60.0) as usize {
            s.step(&inp, 1.0 / 60.0);
        }
    }

    /// Puts the player in a fresh vehicle of the given kind, away from traffic.
    fn seat(s: &mut Sim, kind: CarKind) -> u32 {
        let id = s.spawn_car(kind, s.him().x, s.him().z, 0.0, 0xffffff);
        let c = s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap();
        c.driver = Driver::Player;
        c.hb = false;
        s.rig().him.car = Some(id);
        id
    }

    /// Plays the current job by teleporting onto each target in turn. Returns the last result.
    fn play(s: &mut Sim, max_secs: f32) -> String {
        let mut t = 0.0;
        while of(s).active.is_some() && t < max_secs {
            // quiet streets: tests are about the job logic, not traffic
            s.rig().vehicles.retain(|c| c.driver != Driver::Ai);
            let job = on(s).unwrap();
            let st = &job.stages[job.stage];
            let near = job_nearest(s, job).unwrap();
            let mode = st.targets[near.0].mode;
            let jcar = job.car;
            match mode {
                Mode::Enter | Mode::Drive if jcar.is_some() && s.him().car != jcar => {
                    if let Some(i) = s.player_car() {
                        s.rig().vehicles[i].driver = Driver::None;
                    }
                    let c = s.rig().vehicles.iter_mut().find(|c| Some(c.id) == jcar).unwrap();
                    c.driver = Driver::Player;
                    c.hb = false;
                    s.rig().him.car = jcar;
                }
                Mode::Foot => {
                    if let Some(i) = s.player_car() {
                        s.rig().vehicles[i].driver = Driver::None;
                        s.rig().vehicles[i].hb = true;
                        s.rig().him.car = None;
                    }
                    with(s, |j, s| j.job_goto(s));
                }
                _ => with(s, |j, s| j.job_goto(s)),
            }
            run(s, 0.5);
            t += 0.5;
        }
        of(s).last.clone()
    }

    #[test]
    fn the_jobs_at_places_are_at_their_places() {
        use plan::Kind as K;
        let n = net();
        let at = |k: K| &n.layout.places[place_of(k).unwrap()];
        let (market, ground, fair) = (at(K::Market), at(K::Football), at(K::Fair));
        // market day: every target is on the market place, on foot, and each sale pays
        let j = build_job(JobKind::Stall, 1, CAMP_BOARD, 0).unwrap();
        assert_eq!(j.place, market.name);
        for t in j.stages.iter().flat_map(|s| s.targets.iter()) {
            assert!((t.x - market.x).hypot(t.z - market.z) < 45.0 && t.mode == Mode::Foot);
        }
        assert_eq!(j.stages.iter().filter(|s| s.targets[0].act == Act::Drop).count(), 3);
        assert!(j.estimate() >= 30 && j.stages[1].timer.is_some());
        // match day: the fare is for the ground, on a clock that a steady drive beats
        let j = build_job(JobKind::Match, 2, (-565.0, -150.0), 0).unwrap();
        let t = &j.stages[1].targets[0];
        assert_eq!(j.place, ground.name);
        // (in the road in front of the ground's site, whose middle is the stands' middle)
        assert!((t.x - ground.x).hypot(t.z - ground.z) < ground.half + 20.0, "{} {}", t.x, t.z);
        assert!(j.stages[1].timer.unwrap() > j.dist / 11.0 + 15.0, "{} s for {} m", j.stages[1].timer.unwrap(), j.dist);
        assert!(j.rider.is_some());
        // the fair: a trap from where the cobs are turned out to the Fair Field
        let j = build_job(JobKind::Fair, 1, CAMP_BOARD, 1).unwrap();
        let (a, b) = (&j.stages[0].targets[0], &j.stages[1].targets[0]);
        assert_eq!((j.fetch.0, a.mode, b.mode), (CarKind::Trap, Mode::Enter, Mode::Drive));
        assert!((b.x - fair.x).hypot(b.z - fair.z) < 90.0, "{} {}", b.x, b.z);
        assert!(n.layout.places.iter().any(|l| l.kind == "horses" && (a.x - l.x).hypot(a.z - l.z) < 90.0));
        // and they are offered where they belong
        let board = |kind: K| boards().iter().position(|b| b.kind == Some(kind)).unwrap();
        assert_eq!(board_kinds(board(K::Market), 0)[0], JobKind::Stall);
        assert_eq!(board_kinds(board(K::Fair), 0)[1], JobKind::Fair);
        assert!((0..boards().len()).filter(|b| boards()[*b].kind == Some(K::Pub)).all(|b| board_kinds(b, 0)[0] == JobKind::Match));
        // the player's own cob stays on his tether while somebody else's is driven to the fair
        let mut s = Sim::new(31);
        s.progress.rep = 100;
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Fair, 1, None)));
        assert!(!of(&s).gry_chored());
    }

    #[test]
    fn every_kind_builds_from_home_and_from_far_away() {
        let n = net();
        for origin in [CAMP_BOARD, (-70.0, 14.0), (-600.0, 300.0), (100.0, 900.0), (-1500.0, -200.0)] {
            for kind in KINDS {
                for seed in [1u32, 2, 3] {
                    let Some(j) = build_job(kind, seed, origin, 2) else {
                        // only allowed where the map really has nothing of the sort in reach
                        assert!(origin != CAMP_BOARD, "{:?} does not build from the camp", kind);
                        continue;
                    };
                    assert!(!j.stages.is_empty());
                    for st in &j.stages {
                        assert!(!st.targets.is_empty());
                        for t in &st.targets {
                            assert!(t.x < n.layout.shore(t.z) - 60.0, "{:?} target in the sea: {}, {}", kind, t.x, t.z);
                            assert!((t.x - origin.0).abs() + (t.z - origin.1).abs() < 8000.0, "{:?} target too far", kind);
                        }
                    }
                    assert!(j.estimate() > 0);
                    // same inputs, same job
                    let k = build_job(kind, seed, origin, 2).unwrap();
                    assert_eq!((j.stages[0].targets[0].x, j.stages.len(), j.pay), (k.stages[0].targets[0].x, k.stages.len(), k.pay));
                }
            }
        }
    }

    #[test]
    fn targets_are_clear_of_buildings() {
        // every place a job sends you can be stood or parked on in the generated tiles, and is
        // on a road, a pavement or a verge
        for kind in KINDS {
            for seed in 0..6u32 {
                let Some(j) = build_job(kind, seed, CAMP_BOARD, 3) else { continue };
                for t in j.stages.iter().flat_map(|s| s.targets.iter()) {
                    let k = cell_of(t.x, t.z);
                    let mut w = World::default();
                    for dj in -1..=1 {
                        for di in -1..=1 {
                            w.cells.insert((k.0 + di, k.1 + dj), crate::town::gen_cell(k.0 + di, k.1 + dj).0);
                        }
                    }
                    let (mut x, mut z) = (t.x, t.z);
                    w.collide_circle(&mut x, &mut z, 0.4);
                    let push = (x - t.x).hypot(z - t.z);
                    assert!(push < t.r.max(4.0) - 1.0, "{:?} target at {:.0},{:.0} is buried {:.1} m", kind, t.x, t.z, push);
                    if t.mode == Mode::Drive && (t.x, t.z) != CAMP_BOARD && (t.x, t.z) != CAMP_KERB && (t.x, t.z) != GRY_HOME {
                        let h = net().nearest(t.x, t.z, 30.0).expect("a drive target off the roads");
                        assert!(h.d < net().edges[h.edge as usize].class.half(), "{:?} drive target at {:.0},{:.0} is off the carriageway", kind, t.x, t.z);
                    }
                }
            }
        }
    }

    #[test]
    fn farms_are_where_the_town_builder_puts_them() {
        // the hay comes from a farm the town builds: its yard has the farmer's car in it
        let n = net();
        let mut seen = 0;
        for p in n.layout.places.iter().filter(|p| p.kind == "farm") {
            let k = cell_of(p.x, p.z);
            let cell = crate::town::gen_cell(k.0, k.1).0;
            // (in the yard, which looks along the farm's face: `town::graph` `build_spot`)
            let (f0, f1) = (p.face[0], p.face[1]);
            let car = (p.x + 6.0 * f1 + 2.0 * f0, p.z - 6.0 * f0 + 2.0 * f1);
            assert!(cell.parked.iter().any(|q| (q.0 - car.0).abs() < 0.1 && (q.1 - car.1).abs() < 0.1), "no farmyard at {}", p.name);
            seen += 1;
        }
        assert!(seen > 3);
    }

    #[test]
    fn boards_are_at_the_places_the_network_names() {
        assert!(boards()[0].camp);
        let n = net();
        // every place that posts work has a board, clear of anything solid, and the nearest to
        // the start is a short walk
        let mut count = 0;
        for (k, pl) in n.layout.places.iter().enumerate() {
            if !plan::kind_of(&pl.kind).is_some_and(|k| k.has_board()) {
                continue;
            }
            let b = boards().iter().find(|b| b.name == pl.name).unwrap_or_else(|| panic!("{} has no board", pl.name));
            let _ = k;
            assert!((b.x - pl.x).hypot(b.z - pl.z) < 90.0, "{}: the board is {:.0} m off", pl.name, (b.x - pl.x).hypot(b.z - pl.z));
            let c = cell_of(b.x, b.z);
            let mut w = World::default();
            for dj in -1..=1 {
                for di in -1..=1 {
                    w.cells.insert((c.0 + di, c.1 + dj), crate::town::gen_cell(c.0 + di, c.1 + dj).0);
                }
            }
            for (x0, z0) in [(b.x, b.z), b.stand(), (b.x + b.face.0 * 0.9, b.z + b.face.1 * 0.9)] {
                let (mut x, mut z) = (x0, z0);
                w.collide_circle(&mut x, &mut z, 0.4);
                assert!((x - x0).hypot(z - z0) < 0.05, "{}: the board at {:.1}, {:.1} is in something", pl.name, x0, z0);
            }
            count += 1;
        }
        assert!(count >= 9, "only {} boards in the town", count);
        // (and the wagon's, and the building site's: `labour.rs`)
        assert_eq!(boards().len(), count + 2);
        let near = boards().iter().filter(|b| !b.camp).map(|b| (b.x + 70.4).hypot(b.z - 14.5)).fold(f32::MAX, f32::min);
        assert!(near < 200.0, "nearest board to the start is {} m off", near);
    }

    #[test]
    fn jobs_name_real_places() {
        let n = net();
        let j = build_job(JobKind::Scrap, 1, CAMP_BOARD, 0).unwrap();
        assert_eq!(j.place, "Hartwell's Yard");
        assert!(j.stages[2].text.contains("Hartwell's Yard"), "{}", j.stages[2].text);
        let yard = n.layout.place("Hartwell").unwrap();
        let t = &j.stages[2].targets[0];
        assert!((t.x - yard.x).hypot(t.z - yard.z) < 60.0);
        // car boot stock goes to the market or the fair field; most lifts are to somewhere with a name
        let named = |s: &str| n.layout.places.iter().any(|l| l.name == s);
        for seed in 0..8 {
            assert!(named(&build_job(JobKind::Boot, seed, CAMP_BOARD, 1).unwrap().place));
        }
        assert!((0..9).filter(|s| named(&build_job(JobKind::Lift, *s, CAMP_BOARD, 1).unwrap().place)).count() >= 5);
        // the hay comes from a farm with a name; houses are on named streets
        assert!(build_job(JobKind::Hay, 1, CAMP_BOARD, 0).unwrap().place.contains("Farm"));
        assert!(!build_job(JobKind::Tarmac, 1, CAMP_BOARD, 0).unwrap().place.is_empty());
    }

    #[test]
    fn chippy_run_pays_on_each_door_and_finishes() {
        let mut s = Sim::new(21);
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Chippy, 4, None)));
        let cash = s.him().cash;
        assert_eq!(play(&mut s, 60.0), "done:chippy");
        assert!(s.him().cash >= cash + 27, "cash {} -> {}", cash, s.him().cash);
        assert_eq!(s.progress.rep, 4);
        assert_eq!(s.progress.done, 1);
        assert!(s.pickups.iter().all(|p| p.tag != 1), "markers left behind");
    }

    #[test]
    fn timer_runs_out() {
        let mut s = Sim::new(22);
        s.progress.rep = 10;
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Chippy, 4, None)));
        mine(&mut s).active.as_mut().unwrap().timer = Some(1.0);
        run(&mut s, 2.0);
        assert!(of(&s).active.is_none());
        assert_eq!(of(&s).last, "failed:chippy");
        assert_eq!(s.progress.rep, 8);
    }

    #[test]
    fn scrap_round_with_a_lent_van_takes_the_hire_off() {
        let mut s = Sim::new(23);
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Scrap, 2, None)));
        let (lent, n, each) = {
            let j = on(&s).unwrap();
            (j.lent, j.stages[1].targets.len() as i64, j.pay)
        };
        assert!(lent);
        let cash = s.him().cash;
        assert_eq!(play(&mut s, 120.0), "done:scrap");
        let got = s.him().cash - cash;
        // the walk to the yard may cross a new district (discovery bonus), so compare the job's own figure
        assert_eq!(of(&s).last_pay, n * each - n * each * 3 / 10, "got {}", got);
        assert!(s.cars().iter().all(|c| !c.job));
    }

    #[test]
    fn a_story_place_is_reached_pulled_up_by_it_on_a_trap() {
        // 07's sign in a gateway: 3 m on foot, but a trap's middle stops 4 to 5 m off at the road
        let mut s = Sim::new(31);
        let (x, z) = (s.him().x, s.him().z);
        seat(&mut s, CarKind::Trap);
        s.rig().vehicles.retain(|c| c.driver != Driver::Ai);
        with(&mut s, |j, s| j.job_story(s, "A", "The sign", x + 5.0, z, 3.0, Mode::Any, None, 0.0));
        run(&mut s, 0.5);
        assert_eq!(of(&s).last, "done:story", "pulled up 5 m from it on the trap does not count");
        // on foot it is still 3 m
        let mut s = Sim::new(31);
        let (x, z) = (s.him().x, s.him().z);
        with(&mut s, |j, s| j.job_story(s, "A", "The sign", x + 5.0, z, 3.0, Mode::Any, None, 0.0));
        run(&mut s, 0.5);
        assert!(of(&s).active.is_some(), "5 m off on foot counted");
    }

    #[test]
    fn a_scrap_round_can_be_done_off_a_trap_and_the_gry_comes_home() {
        // rag and bone: sat on a trap, the round uses it and nobody lends a van
        let mut s = Sim::new(31);
        let id = seat(&mut s, CarKind::Trap);
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Scrap, 2, None)));
        let job = on(&s).unwrap();
        assert_eq!(job.car, Some(id));
        assert!(!job.lent);
        assert_eq!(play(&mut s, 200.0), "done:scrap");
        // the tarmac will not go on one
        let mut s = Sim::new(31);
        let id = seat(&mut s, CarKind::Trap);
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Tarmac, 1, None)));
        assert_ne!(on(&s).unwrap().car, Some(id));
        // someone's chored the gry: the cob is off its tether until it is driven home
        let mut s = Sim::new(32);
        assert!(crate::animals::of(&s).horses.iter().any(|h| h.spot.home && !h.away));
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Gry, 1, Some(CAMP_BOARD))));
        run(&mut s, 0.2);
        assert!(crate::animals::of(&s).horses.iter().any(|h| h.spot.home && h.away), "the cob is still on the green");
        with(&mut s, |j, s| j.job_goto(s));
        run(&mut s, 0.5);
        let car = on(&s).unwrap().car.expect("the trap has been put out");
        assert!(s.cars().iter().any(|c| c.id == car && c.is_trap()));
        assert_eq!(play(&mut s, 200.0), "done:gry");
        // he gets down; the cob and trap stand where he pulled up while he can see them, and
        // the cob is not on his tether as well meanwhile
        let (tx, tz) = s.cars().iter().find(|c| c.id == car).map(|c| (c.x, c.z)).expect("the trap vanished as the job ended");
        s.frame(s.shot().aimed(crate::math::v3(tx + 6.0, ground_y(tx, tz) + 1.7, tz + 6.0), crate::math::v3(tx, ground_y(tx, tz) + 1.0, tz)));
        with(&mut s, |j, s| j.job_leave(s));
        assert!(s.cars().iter().any(|c| c.id == car), "the trap vanished in view");
        assert!(s.him().car.is_none() || s.posing().him.board.is_some(), "he is still sat on the trap");
        assert!(of(&s).gry_chored(), "the cob is on his tether and in the trap at once");
        // he is down; he looks away: the trap goes, and the cob is home
        run(&mut s, 3.0);
        assert!(s.him().car.is_none() && s.posing().him.board.is_none());
        s.frame(s.shot().aimed(crate::math::v3(tx + 400.0, 0.0, tz + 400.0), crate::math::v3(tx + 800.0, 0.0, tz + 800.0)));
        with(&mut s, |j, s| j.job_leave(s));
        assert!(s.cars().iter().all(|c| c.id != car), "the trap is still about");
        assert!(!of(&s).gry_chored());
        crate::animals::with(&mut s, |a, s| a.settle_cob(s));
        assert!(crate::animals::of(&s).horses.iter().any(|h| h.spot.home && !h.away), "the cob is not back on its tether");
        // the wagon hands it out every third job
        assert_eq!(board_kinds(0, 2)[2], JobKind::Gry);
        assert_eq!(board_kinds(0, 0)[2], JobKind::Moor);
    }

    #[test]
    fn own_van_keeps_the_lot() {
        let mut s = Sim::new(24);
        s.grant("van");
        s.rig().him.x = CAMP_KERB.0 + 4.0;
        s.rig().him.z = CAMP_KERB.1;
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Scrap, 2, None)));
        let j = on(&s).unwrap();
        assert!(!j.lent);
        let (n, each) = (j.stages[1].targets.len() as i64, j.pay);
        assert_eq!(play(&mut s, 120.0), "done:scrap");
        assert_eq!(of(&s).last_pay, n * each);
    }

    #[test]
    fn police_stop_a_weigh_in_until_lost() {
        let mut s = Sim::new(25);
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Scrap, 2, None)));
        // through the round, then turn up at the yard with the police about
        let mut guard = 0;
        while on(&s).unwrap().stage < 2 && guard < 200 {
            guard += 1;
            s.rig().vehicles.retain(|c| c.driver != Driver::Ai);
            let job = on(&s).unwrap();
            if job.stage == 0 {
                let id = job.car.unwrap();
                let c = s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap();
                c.driver = Driver::Player;
                c.hb = false;
                s.rig().him.car = Some(id);
            } else {
                with(&mut s, |j, s| j.job_goto(s));
            }
            run(&mut s, 0.5);
        }
        s.crime(1.0, 1);
        with(&mut s, |j, s| j.job_goto(s));
        for _ in 0..60 {
            s.heat.unseen = 0.0;
            s.step(&Input::default(), 1.0 / 60.0);
        }
        let j = on(&s).expect("job should still be on");
        assert_eq!(j.stage, 2);
        assert!(j.blocked);
        s.heat = Default::default();
        s.rig().vehicles.retain(|c| !c.kind.is_cop());
        s.rig().people.clear();
        run(&mut s, 3.0);
        assert_eq!(of(&s).last, "done:scrap");
    }

    #[test]
    fn knocks_cost_a_passenger_their_patience() {
        let mut s = Sim::new(26);
        seat(&mut s, CarKind::Sedan);
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Lift, 3, None)));
        run(&mut s, 8.0);
        assert_eq!(on(&s).unwrap().stage, 1, "passenger should be aboard");
        let i = s.player_car().unwrap();
        s.rig().vehicles[i].hp -= 10.0;
        run(&mut s, 0.1);
        let c = on(&s).unwrap().cond.unwrap();
        assert!((c - 70.0).abs() < 1.0, "patience {}", c);
        // springs halve it
        s.progress.upgrades |= UP_SPRINGS;
        let i = s.player_car().unwrap();
        s.rig().vehicles[i].hp -= 10.0;
        run(&mut s, 0.1);
        let c = on(&s).unwrap().cond.unwrap();
        assert!((c - 55.0).abs() < 1.0, "patience with springs {}", c);
        // and the police finish it off
        s.crime(1.0, 1);
        for _ in 0..(60 * 9) {
            s.heat.unseen = 0.0;
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert_eq!(of(&s).last, "failed:lift");
    }

    #[test]
    fn the_other_kinds_play_through() {
        for (kind, seed) in [(JobKind::Lift, 1u32), (JobKind::Hay, 1), (JobKind::Tarmac, 1), (JobKind::Boot, 1), (JobKind::Moor, 1), (JobKind::Fetch, 1), (JobKind::Gry, 1), (JobKind::Stall, 1), (JobKind::Match, 1), (JobKind::Fair, 1)] {
            let mut s = Sim::new(30 + seed);
            s.progress.rep = 100;
            s.rig().him.cash = 500;
            if !kind.needs_van() && !matches!(kind, JobKind::Fetch | JobKind::Gry | JobKind::Stall | JobKind::Fair) {
                seat(&mut s, CarKind::Sedan);
            }
            assert!(with(&mut s, |j, s| j.job_start(s, kind, seed, None)), "{:?} did not start", kind);
            let cash = s.him().cash;
            assert_eq!(play(&mut s, 240.0), format!("done:{}", kind.key()), "{:?}", kind);
            assert!(of(&s).last_pay > 0);
            if kind == JobKind::Boot {
                assert!(s.him().cash > 500, "trade should clear a profit: {} then {}", cash, s.him().cash);
            }
        }
    }

    #[test]
    fn wrecking_the_job_vehicle_or_dying_loses_the_job() {
        let mut s = Sim::new(27);
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Tarmac, 1, None)));
        let id = on(&s).unwrap().car.unwrap();
        s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().wreck = true;
        run(&mut s, 0.2);
        assert_eq!(of(&s).last, "failed:tarmac");

        let mut s = Sim::new(28);
        s.rig().him.cash = 100;
        seat(&mut s, CarKind::Sedan);
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Boot, 1, None)));
        let stake = on(&s).unwrap().stake;
        assert_eq!(s.him().cash, 100 - stake);
        s.rig().him.hp = 1.0;
        s.crime(1.0, 1);
        s.heat.busting = true;
        s.heat.bust_t = 5.0;
        with(&mut s, |j, s| j.job_fail(s, "Nicked"));
        assert_eq!(of(&s).last, "failed:boot");
        assert_eq!(s.him().cash, 100 - stake);
    }

    /// FT7 (first-ten.md): nicked on a job with stock bought, the message names the cash taken,
    /// the job and the stock; a story stage is not a job lost.
    #[test]
    fn nicked_on_a_job_the_message_names_the_job_and_the_stock() {
        let mut s = Sim::new(28);
        s.rig().him.cash = 100;
        seat(&mut s, CarKind::Sedan);
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Boot, 1, None)));
        let stake = on(&s).unwrap().stake;
        assert!(stake > 0);
        s.end_run(true);
        let says = s.shown().iter().rev().find_map(|f| if let Fx::Big(a, b) = f { Some(format!("{a} {b}")) } else { None }).unwrap();
        let fine = (100 - stake) / 10;
        assert_eq!(says, format!("NICKED Let go with a caution \u{b7} \u{2212}\u{a3}{fine}, the job and \u{a3}{stake} of stock"));
        assert_eq!(of(&s).last, "failed:boot");
        assert_eq!(lost(&s, true), None, "the job is gone once he is out");
    }

    #[test]
    fn boards_gate_work_by_name_and_take_number_keys() {
        let mut s = Sim::new(29);
        s.rig().him.x = CAMP_BOARD.0;
        s.rig().him.z = CAMP_BOARD.1;
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(of(&s).board_open());
        assert_eq!(of(&s).offers.len(), 3);
        assert!(of(&s).offers[2].locked, "moor run needs a name");
        // locked: nothing starts, and the pistol stays in hand
        s.rig().him.weapon = 0;
        s.step(&Input { weapon: Some(2), ..Default::default() }, 1.0 / 60.0);
        assert!(of(&s).active.is_none());
        assert_eq!(s.posing().him.weapon, 0);
        // the yard (G7): no motors, things for the cob, the trap and the varder; buy the feed
        s.rig().him.cash = 800;
        s.step(&Input { weapon: Some(3), ..Default::default() }, 1.0 / 60.0);
        assert_eq!(of(&s).page, 1);
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(of(&s).rows.iter().all(|r| !r.title.contains("van") && !r.title.contains("4x4") && !r.title.contains("tune")), "a motor for sale at the yard");
        let n = of(&s).yard.iter().position(|y| *y == Yard::Feed).unwrap();
        s.step(&Input { weapon: Some(n), ..Default::default() }, 1.0 / 60.0);
        assert_eq!(s.him().cash, 780);
        assert!(s.progress.kit & KIT_FEED != 0);
        // the second cob comes last, once the rest is bought, and dear
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(!of(&s).yard.contains(&Yard::Cob) && !of(&s).yard.contains(&Yard::Feed));
        s.progress.kit |= KIT_HARNESS | KIT_WHEEL;
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(of(&s).yard.contains(&Yard::Cob) && yard_price(Yard::Cob) > yard_price(Yard::Paint));
        assert_eq!(s.progress.owned & OWN_VAN, 0);
        // the wagon's board is Maureen's
        assert!(of(&s).menu_title.contains("MAUREEN") || of(&s).page == 1);
        // back, and take the first job
        s.step(&Input { weapon: Some(3), ..Default::default() }, 1.0 / 60.0);
        s.step(&Input { weapon: Some(0), ..Default::default() }, 1.0 / 60.0);
        assert_eq!(on(&s).map(|j| j.kind), Some(JobKind::Hay));
        // with a name, the moor run opens up
        with(&mut s, |j, s| j.job_cancel(s));
        s.progress.rep = 60;
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(!of(&s).offers[2].locked);
    }

    #[test]
    fn progress_survives_a_save_and_load() {
        let mut s = Sim::new(31);
        s.rig().him.cash = 1234;
        s.progress.rep = 50;
        s.progress.done = 9;
        s.grant("van");
        s.grant("tune");
        s.grant("paint");
        let saved = s.save_string();
        let mut t = Sim::new(32);
        t.load_progress(&saved);
        assert_eq!((t.him().cash, t.progress.rep, t.progress.done, t.progress.owned, t.progress.upgrades), (1234, 50, 9, OWN_HATCH | OWN_VAN, UP_TUNE));
        assert!(t.cars().iter().any(|c| c.own == 2 && c.boost > 0.0));
        assert_eq!(t.progress.kit, KIT_PAINT);
        assert_eq!(tier(&t), 2);
        t.load_progress("rubbish");
        assert_eq!(t.him().cash, 1234);
        t.reset_progress();
        assert_eq!((t.him().cash, t.progress.rep, t.progress.owned), (0, 0, OWN_HATCH));
    }

    #[test]
    fn owned_and_job_vehicles_are_not_tidied_away() {
        let mut s = Sim::new(33);
        s.grant("van");
        assert!(with(&mut s, |j, s| j.job_start(s, JobKind::Tarmac, 1, None)));
        seat(&mut s, CarKind::Sedan);
        let i = s.player_car().unwrap();
        s.rig().vehicles[i].x = -900.0;
        s.rig().vehicles[i].z = 600.0;
        run(&mut s, 3.0);
        assert!(s.cars().iter().any(|c| c.own == 2), "own van was removed");
        assert!(s.cars().iter().any(|c| c.own == 1), "own hatch was removed");
        assert!(of(&s).active.is_some(), "job van was removed");
    }
}

#[cfg(test)]
mod overview {
    use super::*;
    /// `cargo test -p chore_core --release jobs_overview -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn jobs_overview() {
        for (k, b) in boards().iter().enumerate() {
            println!("board {:2} {:28} stand {:6.1},{:6.1} {:?}", k, b.name, b.stand().0, b.stand().1, board_kinds(k, 0).iter().map(|k| k.key()).collect::<Vec<_>>());
        }
        for origin in [CAMP_BOARD, (-166.0, 351.0)] {
            for kind in KINDS {
                for seed in [1u32, 2] {
                    if let Some(j) = build_job(kind, seed, origin, 0) {
                        let t: Vec<String> = j.stages.iter().map(|s| format!("[{}]", s.targets.iter().map(|t| format!("{:.0},{:.0}", t.x, t.z)).collect::<Vec<_>>().join(" "))).collect();
                        println!("{:7} seed {} dist {:5.0} est {:4} stake {:3} timer {:?} {} :: {}", kind.key(), seed, j.dist, j.estimate(), j.stake, j.stages.iter().find_map(|s| s.timer).map(|t| t as i32), j.place, t.join(" "));
                    }
                }
            }
        }
    }

    #[test]
    fn the_chored_gry_is_tied_up_on_a_garage_court_on_the_garth() {
        // 02-the-green: "Tied up behind the garages on the Garth": off the road, on the apron of
        // one of Whinney Garth's garage courts, along the row
        let n = roads::net();
        for seed in [1u32, 2, 3, 4] {
            let j = build_job(JobKind::Gry, seed, CAMP_BOARD, 0).unwrap();
            let t = &j.stages[0].targets[0];
            let near = |i: &usize| (n.plots[*i].x - t.x).hypot(n.plots[*i].z - t.z);
            let k = (0..n.plots.len()).filter(|i| n.plots[*i].kind == PlotKind::Garages).min_by(|a, b| near(a).total_cmp(&near(b))).unwrap();
            let p = &n.plots[k];
            let (dx, dz) = (t.x - p.x, t.z - p.z);
            let back = dx * p.nx + dz * p.nz;
            let along = dx * p.nz - dz * p.nx;
            assert!(back > 3.5 && back < 7.5 && along.abs() < p.w * 0.5, "seed {}: not on the court's apron ({:.1} back, {:.1} along)", seed, back, along);
            assert_eq!(n.layout.districts[p.district as usize].name, "Whinney Garth Estate");
            assert!(j.place.starts_with("the garages on "), "{}", j.place);
            let h = j.fetch_h.expect("stood along the row");
            assert!((h.sin() * p.nx + h.cos() * p.nz).abs() < 0.05, "not along the row");
        }
    }
}
