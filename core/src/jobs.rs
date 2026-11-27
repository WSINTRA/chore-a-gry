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
use crate::sim::{door_local, gait_rate, seat_local, CarKind, Driver, Fx, Input, Phase, PickKind, Pickup, Prop, Sim, Step};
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
mod run;

/// Where you stand to look for work at the wagon.
pub const CAMP_BOARD: (f32, f32) = (-57.5, -51.5);
/// Where a vehicle pulls up beside the green.
pub(crate) const CAMP_KERB: (f32, f32) = (-75.0, -44.0);
/// Kerb slots beside the green for the vehicles you own: scrambler, van, 4x4 (the middle of a
/// car parked there; the bike stands `BIKE_IN` nearer the kerb).
const CAMP_SLOTS: [(f32, f32); 3] = [(-75.0, -22.0), (-75.0, -34.0), (-75.0, -52.0)];
/// How much nearer the kerb than a car's middle his bike stands, on its stand, leaning toward
/// the pavement: it is 0.8 m wide, not 1.7.
const BIKE_IN: f32 = 1.0;
/// Where his own scrambler stands at the start: at the kerb of Garth Road beside him (a car's
/// place there is x = -75), facing south.
pub(crate) const START_BIKE: (f32, f32) = (-75.0 + BIKE_IN, 16.0);
/// His bike's plastics: the scramblers' loud red (`scramblers::MOTO_COLORS`).
pub(crate) const OWN_BIKE_COLOR: u32 = crate::scramblers::MOTO_COLORS[1];

pub(crate) const TIERS: [(&str, i32); 5] = [("New face", 0), ("Known face", 15), ("Grafter", 45), ("Trusted hand", 100), ("Good name", 200)];

pub(crate) fn tier_of(rep: i32) -> usize {
    TIERS.iter().rposition(|t| rep >= t.1).unwrap_or(0)
}

pub(crate) const OWN_BIKE: u8 = 1;
pub(crate) const OWN_VAN: u8 = 2;
pub(crate) const OWN_JEEP: u8 = 4;
pub(crate) const UP_SPRINGS: u8 = 1;
pub(crate) const UP_TUNE: u8 = 2;

/// What the wagon's yard sells (G7): things for the cob, the trap and the varder, Ladjo's dream,
/// not motors. Bits of `Jobs::kit`, kept in the save.
/// A sack of feed: the cob's wind lasts longer at a canter.
pub(crate) const KIT_FEED: u8 = 1;
/// A new harness, brass on the browband: his wind comes back quicker.
pub(crate) const KIT_HARNESS: u8 = 2;
/// A better wheel for the trap: knocked about, it does not go lame (and it is mended now).
pub(crate) const KIT_WHEEL: u8 = 4;
/// Paint and brass for the varder (a flag for now: the wagon is baked into the town).
pub(crate) const KIT_PAINT: u8 = 8;
/// A second cob, on a tether beside his own.
pub(crate) const KIT_COB: u8 = 16;

/// The regulars who post work at the boards (G8): the wagon's is Maureen next door; the town's
/// boards share three more. (cast id, name). They greet him from `story/scenes/days-neighbours.txt`.
pub(crate) const REGULARS: [(&str, &str); 4] = [("maureen", "Maureen"), ("tommy", "Auld Tommy"), ("akhtar", "Mrs Akhtar"), ("bill", "Geordie Bill")];

/// The regular at board `k` (its index in `boards()`): their cast id.
pub(crate) fn regular(k: usize) -> Option<&'static str> {
    let b = boards().get(k)?;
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
    pub(crate) rep: i32,
    pub(crate) done: u32,
    pub(crate) owned: u8,
    pub(crate) upgrades: u8,
    /// What he has bought at the wagon's yard (`KIT_*`).
    pub(crate) kit: u8,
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
    /// Progress changed and wants saving (the page keeps it in localStorage).
    pub(crate) dirty: bool,
    save_t: f32,
    saved: (i64, usize),
    track: (u32, f32),
    cancel_t: f32,
    sync_t: f32,
    pub(crate) boards: Vec<(f32, f32, bool)>,
    boards_cell: (i32, i32),
    hint_t: f32,
    /// STORY HOOK: the story has the cob away from his tether (`story::Director`, flag `cob.gone`).
    pub(crate) cob_away: bool,
    /// STORY HOOK: the story has Maureen's mare away from her tether on The Green (`mare.gone`).
    pub(crate) mare_away: bool,
    /// Vehicles a finished job has given back (the cob and trap brought home, the cob sold at
    /// the fair): each stands where it was left until nobody can see it, then goes
    /// (`Sim::job_leave`). `true`: it is the player's cob, who is not on his tether meanwhile.
    pub(crate) left: Vec<(u32, bool)>,
    /// The player's own vehicles, by car id: the slot each fills (1 scrambler, 2 van, 3 4x4).
    /// They are never tidied away. Asked by car (`own_of`), never walked.
    own: std::collections::BTreeMap<u32, u8>,
}

impl Default for Jobs {
    fn default() -> Self {
        Jobs {
            active: None,
            rep: 0,
            done: 0,
            owned: OWN_BIKE,
            upgrades: 0,
            kit: 0,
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
            dirty: false,
            save_t: 5.0,
            saved: (0, 0),
            track: (0, 0.0),
            cancel_t: 0.0,
            sync_t: 0.0,
            boards: vec![],
            boards_cell: (i32::MAX, 0),
            hint_t: 6.0,
            cob_away: false,
            mare_away: false,
            left: vec![],
            own: Default::default(),
        }
    }
}

impl Jobs {
    /// Which of the player's own vehicles car `id` is (`OWN_*` slot 1, 2 or 3), or 0.
    pub(crate) fn own_of(&self, id: u32) -> u8 {
        self.own.get(&id).copied().unwrap_or(0)
    }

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

    /// A job of kind `key` lost, having earned `earned` on the way: his name suffers.
    fn lost(&mut self, key: &str, earned: i64) {
        self.rep = (self.rep - 2).max(0);
        self.last = format!("failed:{}", key);
        self.last_pay = earned;
    }

    /// A job of kind `key` done for `pay` all told: his name grows by `rep`.
    fn paid(&mut self, key: &str, rep: i32, pay: i64) {
        self.rep += rep;
        self.done += 1;
        self.last = format!("done:{}", key);
        self.last_pay = pay;
    }

    /// The clocks run; every 4 s, his cash and places found (`now`) changed want saving.
    fn clocks(&mut self, now: (i64, usize), dt: f32) {
        self.banner_t -= dt;
        self.cancel_t -= dt;
        self.save_t -= dt;
        if self.save_t <= 0.0 {
            self.save_t = 4.0;
            if now != self.saved {
                self.saved = now;
                self.dirty = true;
            }
        }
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

    /// A new hand with nothing on and no board in front of him: whether it is time for the hint.
    fn hint_due(&mut self, dt: f32) -> bool {
        if self.hint_t > 0.0 && self.done == 0 && self.active.is_none() && self.at_board.is_none() {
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
    }

    /// Car `id` is the player's own vehicle in `slot`.
    pub(crate) fn set_own(&mut self, id: u32, slot: u8) {
        self.own.insert(id, slot);
    }
}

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

/// The jobs' system in the step (`feature::STEPS`).
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Jobs, |s, inp, dt| s.update_jobs(inp, dt))];

impl Sim {
    /// True while the player's own cob has been made off with (the Gry job): it is not on its
    /// tether by the wagon.
    pub fn gry_chored(&self) -> bool {
        // (and while the trap he came home in still stands about: he is in its shafts)
        self.jobs.cob_away || self.jobs.active.as_ref().map_or(false, |j| j.kind == JobKind::Gry) || self.jobs.left.iter().any(|l| l.1)
    }

    fn toast(&mut self, s: impl Into<String>) {
        self.fx.push(Fx::Toast(s.into()));
    }

    pub(crate) fn tier(&self) -> usize {
        tier_of(self.jobs.rep)
    }

    /// Puts the cell's noticeboard into the world (called when a cell is generated).
    pub(crate) fn board_spawn(&mut self, k: (i32, i32)) {
        for (_, b) in boards_in(k.0, k.1) {
            self.board_put(b);
        }
    }

    fn board_put(&mut self, b: &Board) {
        let id = self.id();
        self.pickups.push(Pickup { id, kind: PickKind::Ammo, x: b.x, z: b.z, ttl: -1.0, amount: 0, tag: 2 });
        if !b.camp {
            let id = self.id();
            // it faces the pavement, where whoever reads it stands
            let (x, z) = (b.x + b.face.0 * 0.9, b.z + b.face.1 * 0.9);
            self.props.push(Prop { id, kind: PropKind::Board, color: 0, x, y: ground_y(x, z), z, yaw: (-b.face.0).atan2(-b.face.1), ..Default::default() });
        }
    }

    // ---------------- vehicles you own ----------------

    fn own_kind(slot: u8) -> CarKind {
        match slot {
            1 => CarKind::Moto,
            2 => CarKind::Van,
            _ => CarKind::Jeep,
        }
    }

    /// Parks an owned vehicle in its slot beside the green (replacing a lost or wrecked one);
    /// the bike nearer the kerb, on its stand.
    fn park_owned(&mut self, slot: u8) {
        let kind = Self::own_kind(slot);
        let (x, z) = CAMP_SLOTS[slot as usize - 1];
        let x = if kind == CarKind::Moto { x + BIKE_IN } else { x };
        let pid = self.player.car;
        if let Some(c) = self.cars.iter_mut().find(|c| self.jobs.own_of(c.id) == slot && !c.wreck && c.burn < 0.0) {
            if Some(c.id) == pid {
                return;
            }
            c.dead = true;
        }
        for c in self.cars.iter_mut() {
            if self.jobs.own_of(c.id) == slot || (c.driver == Driver::None && Some(c.id) != pid && (c.x - x).abs() < 4.0 && (c.z - z).abs() < 6.5) {
                c.dead = true;
            }
        }
        self.cars.retain(|c| !c.dead);
        let color = [OWN_BIKE_COLOR, 0xe8e6de, 0x1f4a34][slot as usize - 1];
        let id = self.spawn_car(kind, x, z, 0.0, color);
        let tune = self.jobs.upgrades & UP_TUNE != 0;
        let c = self.cars.iter_mut().find(|c| c.id == id).unwrap();
        self.jobs.set_own(c.id, slot);
        c.pristine = false;
        c.boost = if tune { 0.12 } else { 0.0 };
    }

    fn apply_tune(&mut self) {
        let tune = self.jobs.upgrades & UP_TUNE != 0;
        for c in self.cars.iter_mut().filter(|c| self.jobs.own_of(c.id) > 0) {
            c.boost = if tune { 0.12 } else { 0.0 };
        }
    }

    // ---------------- progress ----------------

    pub fn save_string(&self) -> String {
        let mut disc: Vec<&str> = self.discovered.iter().map(|s| s.as_str()).collect();
        disc.sort();
        // (PLAY-AS HOOK: the money saved is Ladjo's, also while somebody else is played)
        let cash = self.kept.as_ref().map_or(self.player.cash, |k| k.cash);
        format!("v1;cash={};rep={};done={};own={};up={};kit={};disc={}", cash, self.jobs.rep, self.jobs.done, self.jobs.owned, self.jobs.upgrades, self.jobs.kit, disc.join(","))
    }

    /// Restores saved progress (a string from `save_string`). Unknown or broken input is ignored.
    pub fn load_progress(&mut self, s: &str) {
        if !s.starts_with("v1;") {
            return;
        }
        for kv in s.split(';').skip(1) {
            let Some((k, v)) = kv.split_once('=') else { continue };
            match k {
                "cash" => self.player.cash = v.parse().unwrap_or(0),
                "rep" => self.jobs.rep = v.parse().unwrap_or(0),
                "done" => self.jobs.done = v.parse().unwrap_or(0),
                "own" => self.jobs.owned = v.parse::<u8>().unwrap_or(0) | OWN_BIKE,
                "up" => self.jobs.upgrades = v.parse().unwrap_or(0),
                "kit" => self.jobs.kit = v.parse().unwrap_or(0),
                "disc" => {
                    for d in v.split(',').filter(|d| !d.is_empty()) {
                        self.discovered.insert(d.to_string());
                    }
                }
                _ => {}
            }
        }
        for slot in [2u8, 3] {
            if self.jobs.owned & (1 << (slot - 1)) != 0 && !self.cars.iter().any(|c| self.jobs.own_of(c.id) == slot) {
                self.park_owned(slot);
            }
        }
        self.apply_tune();
        self.jobs.saved = (self.player.cash, self.discovered.len());
        self.jobs.offers_key.0 = i32::MAX;
    }

    pub fn reset_progress(&mut self) {
        self.job_cancel();
        self.player.cash = 0;
        let j = &mut self.jobs;
        j.rep = 0;
        j.done = 0;
        j.owned = OWN_BIKE;
        j.upgrades = 0;
        j.kit = 0;
        j.offers_key.0 = i32::MAX;
        j.dirty = true;
        for c in self.cars.iter_mut() {
            if self.jobs.own_of(c.id) > 1 {
                c.dead = true;
            }
        }
        self.apply_tune();
    }

    // ---------------- boards ----------------

    fn refresh_offers(&mut self, k: usize, b: &Board) {
        let tier = self.tier();
        let key = (k as i32, 0, self.jobs.done, tier);
        if self.jobs.offers_key == key {
            return;
        }
        self.jobs.offers_key = key;
        self.jobs.offers.clear();
        for (slot, kind) in board_kinds(k, self.jobs.done).into_iter().enumerate() {
            let seed = (hash(k as i32, 0, 300 + slot as u32) ^ self.jobs.done.wrapping_mul(2654435761)) % 100_000;
            if let Some(job) = build_job(kind, seed, (b.x, b.z), tier) {
                self.jobs.offers.push(Offer { locked: tier < kind.min_tier(), job });
            }
        }
    }

    fn yard_items(&self) -> Vec<Yard> {
        let mut v = vec![];
        let near = |c: &&crate::sim::Car| (c.x - CAMP_KERB.0).hypot(c.z - CAMP_KERB.1) < 90.0;
        if let Some(c) = self.cars.iter().filter(|c| !c.wreck && (self.jobs.own_of(c.id) > 0 || Some(c.id) == self.player.car)).filter(near).filter(|c| c.hp < c.kind.spec().hp - 1.0).min_by(|a, b| a.hp.total_cmp(&b.hp)) {
            v.push(Yard::Repair(c.id, (((c.kind.spec().hp - c.hp) * 0.8) as i64).max(5)));
        }
        let owned = self.jobs.owned;
        let away = (1..=3u8).any(|s| owned & (1 << (s - 1)) != 0 && !self.cars.iter().any(|c| self.jobs.own_of(c.id) == s && !c.wreck && near(&c)));
        if away {
            v.push(Yard::Recall);
        }
        // the dream, cheapest first: the second cob last of all
        for (bit, y) in [(KIT_FEED, Yard::Feed), (KIT_HARNESS, Yard::Harness), (KIT_WHEEL, Yard::Wheel), (KIT_PAINT, Yard::Paint), (KIT_COB, Yard::Cob)] {
            if self.jobs.kit & bit == 0 {
                v.push(y);
            }
        }
        v.truncate(3);
        v
    }

    fn yard_buy(&mut self, item: Yard) {
        let price = yard_price(item);
        if self.player.cash < price {
            self.toast(format!("NOT ENOUGH: THAT IS \u{a3}{}", price));
            self.fx.push(Fx::Sound { name: "click", vol: 1.0 });
            return;
        }
        self.player.cash -= price;
        match item {
            Yard::Repair(id, _) => {
                if let Some(c) = self.cars.iter_mut().find(|c| c.id == id) {
                    c.hp = c.kind.spec().hp;
                }
                self.toast("GOOD AS IT EVER WAS");
            }
            Yard::Recall => {
                for s in 1..=3u8 {
                    if self.jobs.owned & (1 << (s - 1)) != 0 {
                        self.park_owned(s);
                    }
                }
                self.toast("YOUR MOTORS ARE BACK BY THE GREEN");
            }
            Yard::Feed => {
                self.jobs.kit |= KIT_FEED;
                self.toast("A SACK OF FEED IN THE VARDER: THE COB'S WIND LASTS LONGER");
            }
            Yard::Harness => {
                self.jobs.kit |= KIT_HARNESS;
                self.toast("NEW HARNESS ON THE COB, BRASS ON THE BROWBAND");
            }
            Yard::Wheel => {
                self.jobs.kit |= KIT_WHEEL;
                // (and the trap he has by him is mended)
                for c in self.cars.iter_mut().filter(|c| c.kind == CarKind::Trap && !c.wreck && (c.x - CAMP_KERB.0).hypot(c.z - CAMP_KERB.1) < 90.0) {
                    c.hp = c.kind.spec().hp;
                }
                self.toast("A NEW WHEEL ON THE TRAP: IT'LL TAKE A KNOCK NOW");
            }
            Yard::Paint => {
                self.jobs.kit |= KIT_PAINT;
                self.toast("PAINT AND BRASS FOR THE VARDER: A DAY'S WORK, AND IT SHINES");
            }
            Yard::Cob => {
                self.jobs.kit |= KIT_COB;
                self.toast("A SECOND COB: ON THE TETHER BY YOURS BY THE MORNING");
            }
        }
        self.fx.push(Fx::Sound { name: "pickup", vol: 1.0 });
        self.jobs.dirty = true;
    }

    fn board_tick(&mut self, inp: &Input) {
        let (px, pz) = (self.player.x, self.player.z);
        let in_car = self.player.car.is_some();
        let mut found = None;
        if !self.player.dead && self.player.rag.is_none() {
            for (k, b) in boards().iter().enumerate() {
                let d = (b.x - px).hypot(b.z - pz);
                let reach = if b.camp && in_car { 0.0 } else if in_car { 10.0 } else { 4.5 };
                if d < reach && (!in_car || self.player.speed < 1.5) {
                    found = Some((k, b));
                    break;
                }
            }
        }
        let Some((k, b)) = found else {
            self.jobs.close_board();
            self.jobs.page = 0;
            return;
        };
        if self.jobs.at_board != Some(k) {
            self.jobs.at_board = Some(k);
            self.jobs.page = 0;
            self.fx.push(Fx::Sound { name: "click", vol: 0.7 });
        }
        self.refresh_offers(k, b);
        let hot = self.heat.level > 0;
        let tier = self.tier();
        let mut rows = vec![];
        self.jobs.menu_note = if hot { "Nobody is hiring with the muskra's about".to_string() } else { String::new() };
        if self.jobs.page == 0 {
            // (and whose work it is: the board's regular, G8)
            let who = regular_at((b.x, b.z)).map(|w| format!(" \u{b7} {}", w.to_uppercase())).unwrap_or_default();
            self.jobs.menu_title = if b.camp { format!("THE WAGON \u{b7} WORK{}", who) } else { format!("WORK \u{b7} {}{}", b.name.to_uppercase(), who) };
            for o in &self.jobs.offers {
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
            self.jobs.menu_title = "THE WAGON \u{b7} YARD".to_string();
            // (what he has on him, so that the prices mean something)
            self.jobs.menu_note = format!("You've {} in your pocket", money(self.player.cash));
            self.jobs.yard = self.yard_items();
            for y in &self.jobs.yard {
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
        self.jobs.rows = rows;

        // choose with the number keys; F takes the first job going when no vehicle is in reach
        let mut pick = inp.weapon;
        if pick.is_none() && inp.use_pressed && !in_car && self.jobs.page == 0 && !self.cars.iter().any(|c| !c.wreck && (c.x - px).hypot(c.z - pz) < 4.4) {
            pick = self.jobs.offers.iter().position(|o| !o.locked);
        }
        let Some(n) = pick else { return };
        if b.camp && n == 3 {
            self.jobs.page = 1 - self.jobs.page;
            self.fx.push(Fx::Sound { name: "click", vol: 1.0 });
            return;
        }
        if self.jobs.page == 1 {
            if let Some(item) = self.jobs.yard.get(n).copied() {
                self.yard_buy(item);
            }
            return;
        }
        if n >= self.jobs.offers.len() {
            return;
        }
        if hot {
            self.toast("LOSE THE MUSKRA'S FIRST");
            return;
        }
        if self.jobs.offers[n].locked {
            let need = TIERS[self.jobs.offers[n].job.kind.min_tier()].0;
            self.toast(format!("THEY WANT A {} FOR THAT (YOU: {})", need.to_uppercase(), TIERS[tier].0.to_uppercase()));
            self.fx.push(Fx::Sound { name: "click", vol: 1.0 });
            return;
        }
        if self.player.cash < self.jobs.offers[n].job.stake {
            self.toast(format!("YOU NEED \u{a3}{} TO BUY THE STOCK", self.jobs.offers[n].job.stake));
            return;
        }
        let job = self.jobs.offers[n].job.clone();
        self.jobs.close_board();
        self.job_begin(job, Some(b));
    }

    /// True while the number keys belong to a board's list rather than the weapons.
    pub fn board_open(&self) -> bool {
        self.jobs.active.is_none() && self.jobs.at_board.is_some()
    }

    // ---------------- harness helpers ----------------

    /// Moves the player (and the vehicle they are in) onto the nearest target still to do.
    pub fn job_goto(&mut self) {
        let Some(job) = self.jobs.active.take() else { return };
        if let Some((ti, x, z, _)) = self.job_nearest(&job) {
            let mode = job.stages[job.stage].targets[ti].mode;
            // beside rather than on top of things that are solid or that the player must walk to
            let (x, z) = match (mode, self.player.car.is_some()) {
                (Mode::Enter, _) | (Mode::Foot, true) => (x + 3.0, z),
                _ => (x, z),
            };
            match self.player_car() {
                Some(i) => {
                    let c = &mut self.cars[i];
                    c.x = x;
                    c.z = z;
                    c.vx = 0.0;
                    c.vz = 0.0;
                }
                None => {
                    // (he may be half way out of a vehicle: that is cut short)
                    self.player.board = None;
                    self.player.x = x;
                    self.player.z = z;
                    self.player.y = ground_y(x, z);
                }
            }
            self.world.ensure(x, z, 10_000);
            self.absorb_fresh_cells();
        }
        self.jobs.active = Some(job);
    }

    /// Puts the vehicle the player is in on the road `back` metres short of the nearest target,
    /// in the lane that leads to it, stopped (the harness's `job approach`).
    pub fn job_approach(&mut self, back: f32) {
        let Some(job) = self.jobs.active.as_ref() else { return };
        let Some((_, x, z, _)) = self.job_nearest(job) else { return };
        let n = net();
        let Some(hit) = n.nearest_where(x, z, 40.0, |_, e| e.class.traffic() && !e.oneway) else { return };
        let ed = &n.edges[hit.edge as usize];
        let (lo, hi) = (ed.ta + 6.0, ed.len - ed.tb - 6.0);
        let fwd = hit.off >= 0.0;
        let s0 = if fwd { (hit.s - back).max(lo) } else { (hit.s + back).min(hi) };
        let (p, h) = n.lane(hit.edge, s0, fwd);
        if let Some(i) = self.player_car() {
            let c = &mut self.cars[i];
            (c.x, c.z, c.h, c.vx, c.vz) = (p[0], p[1], h, 0.0, 0.0);
            self.cam.yaw = h;
        }
    }

    /// Where to stand at the nearest board to the player: (x, z).
    pub fn nearest_board(&self) -> (f32, f32) {
        let (px, pz) = (self.player.x, self.player.z);
        boards().iter().map(|b| b.stand()).min_by(|a, b| (a.0 - px).hypot(a.1 - pz).total_cmp(&(b.0 - px).hypot(b.1 - pz))).unwrap_or(CAMP_BOARD)
    }

    pub fn grant(&mut self, what: &str) {
        match what {
            "van" => {
                self.jobs.owned |= OWN_VAN;
                self.park_owned(2);
            }
            "jeep" => {
                self.jobs.owned |= OWN_JEEP;
                self.park_owned(3);
            }
            "springs" => self.jobs.upgrades |= UP_SPRINGS,
            "feed" => self.jobs.kit |= KIT_FEED,
            "harness" => self.jobs.kit |= KIT_HARNESS,
            "wheel" => self.jobs.kit |= KIT_WHEEL,
            "paint" => self.jobs.kit |= KIT_PAINT,
            "cob" => self.jobs.kit |= KIT_COB,
            "tune" => {
                self.jobs.upgrades |= UP_TUNE;
                self.apply_tune();
            }
            _ => {}
        }
        self.jobs.dirty = true;
    }

    // ---------------- output ----------------

    /// Everything the page needs to draw the job panel, the board list and the map markers.
    pub fn jobs_json(&self) -> String {
        let j = &self.jobs;
        let tier = self.tier();
        let mut o = String::with_capacity(700);
        let next = TIERS.get(tier + 1).map_or(0, |t| t.1);
        let _ = write!(o, "{{\"rep\":{},\"tier\":\"{}\",\"tn\":{},\"prev\":{},\"next\":{}", j.rep, TIERS[tier].0, tier, TIERS[tier].1, next);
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
            let near = self.job_nearest(job);
            let n = st.targets.iter().filter(|t| t.act != Act::Stow).count();
            let mut text = st.text.clone();
            if job.blocked {
                text = "Lose the muskra's first: nobody deals with them about".into();
            } else if job.carrying {
                text = "Carry the bale to your motor".into();
            } else if job.kind.needs_van() && job.stage > 0 && self.player.car != job.car {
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
            let (px, pz) = (self.player.x, self.player.z);
            for t in st.targets.iter().filter(|t| !t.done && !(t.act == Act::Bale && job.carrying)) {
                let (x, z) = self.target_pos(job, t);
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
                let inside = self.player.car.is_some() && self.player.car == job.car && (st.targets[ti].mode == Mode::Enter || st.targets[ti].follow_car);
                // (STORY HOOK: not over a cut scene or a conversation, which hold the camera)
                if !inside && !self.story.shield {
                    let f = (self.cam.target - self.cam.pos).normalize();
                    let r = f.cross(&crate::math::v3(0.0, 1.0, 0.0)).normalize();
                    let u = r.cross(&f);
                    let p = crate::math::v3(mx, surface_y(mx, mz) + 2.2, mz) - self.cam.pos;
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
    pub fn jobs_snapshot(&self) -> String {
        let j = &self.jobs;
        let mut o = String::with_capacity(300);
        let offers: Vec<String> = j.offers.iter().map(|f| if f.locked { format!("{}*", f.job.kind.key()) } else { f.job.kind.key().to_string() }).collect();
        let _ = write!(o, ",\"rep\":{},\"tier\":{},\"jobs_done\":{},\"owned\":{},\"upgrades\":{},\"kit\":{},\"at_board\":{},\"offers\":\"{}\",\"job_last\":\"{}\",\"job_last_pay\":{}", j.rep, self.tier(), j.done, j.owned, j.upgrades, j.kit, self.board_open(), if self.board_open() { offers.join(",") } else { String::new() }, j.last, j.last_pay);
        match &j.active {
            Some(job) => {
                let near = self.job_nearest(job);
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
                    job.car.is_some() && job.car == self.player.car,
                    esc(&job.place),
                );
            }
            None => o.push_str(",\"job\":\"\",\"job_stage\":-1"),
        }
        o
    }

    /// The harness's `job ...`, `rep <n>`, `own <thing>` and `progress save|reset`
    /// (harness/docs/jobs.md): `name` the first word of `line`, `args` the rest.
    pub(crate) fn jobs_command(&mut self, name: &str, line: &str, args: &[&str]) {
        let a: Vec<f32> = args.iter().filter_map(|v| v.parse().ok()).collect();
        let g = |i: usize, d: f32| a.get(i).copied().unwrap_or(d);
        let (word, arg) = (args.first().copied().unwrap_or(""), args.get(1).copied().unwrap_or(""));
        match name {
            "job" => match word {
                "start" => {
                    if let Some(kind) = JobKind::from_key(arg) {
                        self.job_start(kind, g(0, 1.0) as u32, None);
                    }
                }
                "goto" => self.job_goto(),
                "approach" => self.job_approach(g(0, 130.0)),
                "cancel" => self.job_cancel(),
                // `job board`: the nearest board; `job board camp`: the wagon's; `job board
                // <name>`: the board of the named place (any part of its name)
                "board" => {
                    let rest = line.splitn(3, ' ').nth(2).unwrap_or("").trim().to_lowercase();
                    let named = (!rest.is_empty() && rest != "camp").then(|| boards().iter().find(|b| !b.camp && b.name.to_lowercase().contains(&rest))).flatten();
                    let (x, z, f) = match named {
                        Some(b) => (b.stand().0, b.stand().1, b.face),
                        None if arg == "camp" => (CAMP_BOARD.0, CAMP_BOARD.1 - 1.5, (0.0, 1.0)),
                        None => {
                            let (x, z) = self.nearest_board();
                            let b = boards().iter().find(|b| (b.stand().0 - x).abs() < 0.01 && (b.stand().1 - z).abs() < 0.01);
                            (x, z, b.map_or((0.0, 1.0), |b| b.face))
                        }
                    };
                    if let Some(i) = self.player_car() {
                        self.cars[i].driver = Driver::None;
                        self.cars[i].hb = true;
                    }
                    self.stand(x, z, f.0.atan2(f.1));
                }
                "timer" => {
                    if let Some(j) = self.jobs.active.as_mut() {
                        j.timer = Some(g(0, 5.0));
                    }
                }
                _ => {}
            },
            "rep" => self.jobs.rep = g(0, 0.0) as i32,
            "own" => self.grant(word),
            "progress" => match word {
                "reset" => self.reset_progress(),
                "save" => self.jobs.dirty = true,
                _ => {}
            },
            _ => {}
        }
    }
}

/// Jobs and progression in the app shell (`feature::Feature`): the `job`, `rep`, `own` and
/// `progress` commands, the job fields of the snapshot, the job panel (`hw.panel`).
pub(crate) struct Work;

/// The snapshot fields of `Sim::jobs_snapshot` (harness/docs/jobs.md).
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
        cx.sim.jobs_command(name, line, args);
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        sim.jobs_snapshot()
    }

    /// The job panel, the board's list and the map's markers; the Romanes words he knows take
    /// the place of the English ones (STORY HOOK).
    fn hud(&mut self, cx: &mut crate::feature::Cx, page: &mut crate::feature::Page) {
        let json = cx.story().swap_hud(&cx.sim.jobs_json());
        page.panel("job").fields(json.strip_prefix('{').and_then(|j| j.strip_suffix('}')).unwrap_or(&json));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(s: &mut Sim, secs: f32) {
        let inp = Input::default();
        for _ in 0..(secs * 60.0) as usize {
            s.step(&inp, 1.0 / 60.0);
        }
    }

    /// Puts the player in a fresh vehicle of the given kind, away from traffic.
    fn seat(s: &mut Sim, kind: CarKind) -> u32 {
        let id = s.spawn_car(kind, s.player.x, s.player.z, 0.0, 0xffffff);
        let c = s.cars.iter_mut().find(|c| c.id == id).unwrap();
        c.driver = Driver::Player;
        c.hb = false;
        s.player.car = Some(id);
        id
    }

    /// Plays the current job by teleporting onto each target in turn. Returns the last result.
    fn play(s: &mut Sim, max_secs: f32) -> String {
        let mut t = 0.0;
        while s.jobs.active.is_some() && t < max_secs {
            // quiet streets: tests are about the job logic, not traffic
            s.cars.retain(|c| c.driver != Driver::Ai);
            let job = s.jobs.active.as_ref().unwrap();
            let st = &job.stages[job.stage];
            let near = s.job_nearest(job).unwrap();
            let mode = st.targets[near.0].mode;
            let jcar = job.car;
            match mode {
                Mode::Enter | Mode::Drive if jcar.is_some() && s.player.car != jcar => {
                    if let Some(i) = s.player_car() {
                        s.cars[i].driver = Driver::None;
                    }
                    let c = s.cars.iter_mut().find(|c| Some(c.id) == jcar).unwrap();
                    c.driver = Driver::Player;
                    c.hb = false;
                    s.player.car = jcar;
                }
                Mode::Foot => {
                    if let Some(i) = s.player_car() {
                        s.cars[i].driver = Driver::None;
                        s.cars[i].hb = true;
                        s.player.car = None;
                    }
                    s.job_goto();
                }
                _ => s.job_goto(),
            }
            run(s, 0.5);
            t += 0.5;
        }
        s.jobs.last.clone()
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
        s.jobs.rep = 100;
        assert!(s.job_start(JobKind::Fair, 1, None));
        assert!(!s.gry_chored());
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
        assert_eq!(boards().len(), count + 1);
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
        assert!(s.job_start(JobKind::Chippy, 4, None));
        let cash = s.player.cash;
        assert_eq!(play(&mut s, 60.0), "done:chippy");
        assert!(s.player.cash >= cash + 27, "cash {} -> {}", cash, s.player.cash);
        assert_eq!(s.jobs.rep, 4);
        assert_eq!(s.jobs.done, 1);
        assert!(s.pickups.iter().all(|p| p.tag != 1), "markers left behind");
    }

    #[test]
    fn timer_runs_out() {
        let mut s = Sim::new(22);
        s.jobs.rep = 10;
        assert!(s.job_start(JobKind::Chippy, 4, None));
        s.jobs.active.as_mut().unwrap().timer = Some(1.0);
        run(&mut s, 2.0);
        assert!(s.jobs.active.is_none());
        assert_eq!(s.jobs.last, "failed:chippy");
        assert_eq!(s.jobs.rep, 8);
    }

    #[test]
    fn scrap_round_with_a_lent_van_takes_the_hire_off() {
        let mut s = Sim::new(23);
        assert!(s.job_start(JobKind::Scrap, 2, None));
        let (lent, n, each) = {
            let j = s.jobs.active.as_ref().unwrap();
            (j.lent, j.stages[1].targets.len() as i64, j.pay)
        };
        assert!(lent);
        let cash = s.player.cash;
        assert_eq!(play(&mut s, 120.0), "done:scrap");
        let got = s.player.cash - cash;
        // the walk to the yard may cross a new district (discovery bonus), so compare the job's own figure
        assert_eq!(s.jobs.last_pay, n * each - n * each * 3 / 10, "got {}", got);
        assert!(s.cars.iter().all(|c| !c.job));
    }

    #[test]
    fn a_story_place_is_reached_pulled_up_by_it_on_a_trap() {
        // 07's sign in a gateway: 3 m on foot, but a trap's middle stops 4 to 5 m off at the road
        let mut s = Sim::new(31);
        let (x, z) = (s.player.x, s.player.z);
        seat(&mut s, CarKind::Trap);
        s.cars.retain(|c| c.driver != Driver::Ai);
        s.job_story("A", "The sign", x + 5.0, z, 3.0, Mode::Any, None, 0.0);
        run(&mut s, 0.5);
        assert_eq!(s.jobs.last, "done:story", "pulled up 5 m from it on the trap does not count");
        // on foot it is still 3 m
        let mut s = Sim::new(31);
        let (x, z) = (s.player.x, s.player.z);
        s.job_story("A", "The sign", x + 5.0, z, 3.0, Mode::Any, None, 0.0);
        run(&mut s, 0.5);
        assert!(s.jobs.active.is_some(), "5 m off on foot counted");
    }

    #[test]
    fn a_scrap_round_can_be_done_off_a_trap_and_the_gry_comes_home() {
        // rag and bone: sat on a trap, the round uses it and nobody lends a van
        let mut s = Sim::new(31);
        let id = seat(&mut s, CarKind::Trap);
        assert!(s.job_start(JobKind::Scrap, 2, None));
        let job = s.jobs.active.as_ref().unwrap();
        assert_eq!(job.car, Some(id));
        assert!(!job.lent);
        assert_eq!(play(&mut s, 200.0), "done:scrap");
        // the tarmac will not go on one
        let mut s = Sim::new(31);
        let id = seat(&mut s, CarKind::Trap);
        assert!(s.job_start(JobKind::Tarmac, 1, None));
        assert_ne!(s.jobs.active.as_ref().unwrap().car, Some(id));
        // someone's chored the gry: the cob is off its tether until it is driven home
        let mut s = Sim::new(32);
        assert!(s.horses.iter().any(|h| h.spot.home && !h.away));
        assert!(s.job_start(JobKind::Gry, 1, Some(CAMP_BOARD)));
        run(&mut s, 0.2);
        assert!(s.horses.iter().any(|h| h.spot.home && h.away), "the cob is still on the green");
        s.job_goto();
        run(&mut s, 0.5);
        let car = s.jobs.active.as_ref().unwrap().car.expect("the trap has been put out");
        assert!(s.cars.iter().any(|c| c.id == car && c.is_trap()));
        assert_eq!(play(&mut s, 200.0), "done:gry");
        // he gets down; the cob and trap stand where he pulled up while he can see them, and
        // the cob is not on his tether as well meanwhile
        let (tx, tz) = s.cars.iter().find(|c| c.id == car).map(|c| (c.x, c.z)).expect("the trap vanished as the job ended");
        s.cam.pos = crate::math::v3(tx + 6.0, ground_y(tx, tz) + 1.7, tz + 6.0);
        s.cam.target = crate::math::v3(tx, ground_y(tx, tz) + 1.0, tz);
        s.job_leave();
        assert!(s.cars.iter().any(|c| c.id == car), "the trap vanished in view");
        assert!(s.player.car.is_none() || s.player.board.is_some(), "he is still sat on the trap");
        assert!(s.gry_chored(), "the cob is on his tether and in the trap at once");
        // he is down; he looks away: the trap goes, and the cob is home
        run(&mut s, 3.0);
        assert!(s.player.car.is_none() && s.player.board.is_none());
        s.cam.pos = crate::math::v3(tx + 400.0, 0.0, tz + 400.0);
        s.cam.target = crate::math::v3(tx + 800.0, 0.0, tz + 800.0);
        s.job_leave();
        assert!(s.cars.iter().all(|c| c.id != car), "the trap is still about");
        assert!(!s.gry_chored());
        s.settle_cob();
        assert!(s.horses.iter().any(|h| h.spot.home && !h.away), "the cob is not back on its tether");
        // the wagon hands it out every third job
        assert_eq!(board_kinds(0, 2)[2], JobKind::Gry);
        assert_eq!(board_kinds(0, 0)[2], JobKind::Moor);
    }

    #[test]
    fn own_van_keeps_the_lot() {
        let mut s = Sim::new(24);
        s.grant("van");
        s.player.x = CAMP_KERB.0 + 4.0;
        s.player.z = CAMP_KERB.1;
        assert!(s.job_start(JobKind::Scrap, 2, None));
        let j = s.jobs.active.as_ref().unwrap();
        assert!(!j.lent);
        let (n, each) = (j.stages[1].targets.len() as i64, j.pay);
        assert_eq!(play(&mut s, 120.0), "done:scrap");
        assert_eq!(s.jobs.last_pay, n * each);
    }

    #[test]
    fn police_stop_a_weigh_in_until_lost() {
        let mut s = Sim::new(25);
        assert!(s.job_start(JobKind::Scrap, 2, None));
        // through the round, then turn up at the yard with the police about
        let mut guard = 0;
        while s.jobs.active.as_ref().unwrap().stage < 2 && guard < 200 {
            guard += 1;
            s.cars.retain(|c| c.driver != Driver::Ai);
            let job = s.jobs.active.as_ref().unwrap();
            if job.stage == 0 {
                let id = job.car.unwrap();
                let c = s.cars.iter_mut().find(|c| c.id == id).unwrap();
                c.driver = Driver::Player;
                c.hb = false;
                s.player.car = Some(id);
            } else {
                s.job_goto();
            }
            run(&mut s, 0.5);
        }
        s.crime(1.0, 1);
        s.job_goto();
        for _ in 0..60 {
            s.heat.unseen = 0.0;
            s.step(&Input::default(), 1.0 / 60.0);
        }
        let j = s.jobs.active.as_ref().expect("job should still be on");
        assert_eq!(j.stage, 2);
        assert!(j.blocked);
        s.heat = Default::default();
        s.cars.retain(|c| !c.kind.is_cop());
        s.humans.clear();
        run(&mut s, 3.0);
        assert_eq!(s.jobs.last, "done:scrap");
    }

    #[test]
    fn knocks_cost_a_passenger_their_patience() {
        let mut s = Sim::new(26);
        seat(&mut s, CarKind::Sedan);
        assert!(s.job_start(JobKind::Lift, 3, None));
        run(&mut s, 8.0);
        assert_eq!(s.jobs.active.as_ref().unwrap().stage, 1, "passenger should be aboard");
        let i = s.player_car().unwrap();
        s.cars[i].hp -= 10.0;
        run(&mut s, 0.1);
        let c = s.jobs.active.as_ref().unwrap().cond.unwrap();
        assert!((c - 70.0).abs() < 1.0, "patience {}", c);
        // springs halve it
        s.jobs.upgrades |= UP_SPRINGS;
        let i = s.player_car().unwrap();
        s.cars[i].hp -= 10.0;
        run(&mut s, 0.1);
        let c = s.jobs.active.as_ref().unwrap().cond.unwrap();
        assert!((c - 55.0).abs() < 1.0, "patience with springs {}", c);
        // and the police finish it off
        s.crime(1.0, 1);
        for _ in 0..(60 * 9) {
            s.heat.unseen = 0.0;
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert_eq!(s.jobs.last, "failed:lift");
    }

    #[test]
    fn the_other_kinds_play_through() {
        for (kind, seed) in [(JobKind::Lift, 1u32), (JobKind::Hay, 1), (JobKind::Tarmac, 1), (JobKind::Boot, 1), (JobKind::Moor, 1), (JobKind::Fetch, 1), (JobKind::Gry, 1), (JobKind::Stall, 1), (JobKind::Match, 1), (JobKind::Fair, 1)] {
            let mut s = Sim::new(30 + seed);
            s.jobs.rep = 100;
            s.player.cash = 500;
            if !kind.needs_van() && !matches!(kind, JobKind::Fetch | JobKind::Gry | JobKind::Stall | JobKind::Fair) {
                seat(&mut s, CarKind::Sedan);
            }
            assert!(s.job_start(kind, seed, None), "{:?} did not start", kind);
            let cash = s.player.cash;
            assert_eq!(play(&mut s, 240.0), format!("done:{}", kind.key()), "{:?}", kind);
            assert!(s.jobs.last_pay > 0);
            if kind == JobKind::Boot {
                assert!(s.player.cash > 500, "trade should clear a profit: {} then {}", cash, s.player.cash);
            }
        }
    }

    #[test]
    fn wrecking_the_job_vehicle_or_dying_loses_the_job() {
        let mut s = Sim::new(27);
        assert!(s.job_start(JobKind::Tarmac, 1, None));
        let id = s.jobs.active.as_ref().unwrap().car.unwrap();
        s.cars.iter_mut().find(|c| c.id == id).unwrap().wreck = true;
        run(&mut s, 0.2);
        assert_eq!(s.jobs.last, "failed:tarmac");

        let mut s = Sim::new(28);
        s.player.cash = 100;
        seat(&mut s, CarKind::Sedan);
        assert!(s.job_start(JobKind::Boot, 1, None));
        let stake = s.jobs.active.as_ref().unwrap().stake;
        assert_eq!(s.player.cash, 100 - stake);
        s.player.hp = 1.0;
        s.crime(1.0, 1);
        s.heat.busting = true;
        s.heat.bust_t = 5.0;
        s.job_fail("Nicked");
        assert_eq!(s.jobs.last, "failed:boot");
        assert_eq!(s.player.cash, 100 - stake);
    }

    #[test]
    fn boards_gate_work_by_name_and_take_number_keys() {
        let mut s = Sim::new(29);
        s.player.x = CAMP_BOARD.0;
        s.player.z = CAMP_BOARD.1;
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(s.board_open());
        assert_eq!(s.jobs.offers.len(), 3);
        assert!(s.jobs.offers[2].locked, "moor run needs a name");
        // locked: nothing starts, and the pistol stays in hand
        s.player.weapon = 0;
        s.step(&Input { weapon: Some(2), ..Default::default() }, 1.0 / 60.0);
        assert!(s.jobs.active.is_none());
        assert_eq!(s.player.weapon, 0);
        // the yard (G7): no motors, things for the cob, the trap and the varder; buy the feed
        s.player.cash = 800;
        s.step(&Input { weapon: Some(3), ..Default::default() }, 1.0 / 60.0);
        assert_eq!(s.jobs.page, 1);
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(s.jobs.rows.iter().all(|r| !r.title.contains("van") && !r.title.contains("4x4") && !r.title.contains("tune")), "a motor for sale at the yard");
        let n = s.jobs.yard.iter().position(|y| *y == Yard::Feed).unwrap();
        s.step(&Input { weapon: Some(n), ..Default::default() }, 1.0 / 60.0);
        assert_eq!(s.player.cash, 780);
        assert!(s.jobs.kit & KIT_FEED != 0);
        // the second cob comes last, once the rest is bought, and dear
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(!s.jobs.yard.contains(&Yard::Cob) && !s.jobs.yard.contains(&Yard::Feed));
        s.jobs.kit |= KIT_HARNESS | KIT_WHEEL;
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(s.jobs.yard.contains(&Yard::Cob) && yard_price(Yard::Cob) > yard_price(Yard::Paint));
        assert_eq!(s.jobs.owned & OWN_VAN, 0);
        // the wagon's board is Maureen's
        assert!(s.jobs.menu_title.contains("MAUREEN") || s.jobs.page == 1);
        // back, and take the first job
        s.step(&Input { weapon: Some(3), ..Default::default() }, 1.0 / 60.0);
        s.step(&Input { weapon: Some(0), ..Default::default() }, 1.0 / 60.0);
        assert_eq!(s.jobs.active.as_ref().map(|j| j.kind), Some(JobKind::Hay));
        // with a name, the moor run opens up
        s.job_cancel();
        s.jobs.rep = 60;
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(!s.jobs.offers[2].locked);
    }

    #[test]
    fn progress_survives_a_save_and_load() {
        let mut s = Sim::new(31);
        s.player.cash = 1234;
        s.jobs.rep = 50;
        s.jobs.done = 9;
        s.grant("van");
        s.grant("tune");
        s.grant("paint");
        let saved = s.save_string();
        let mut t = Sim::new(32);
        t.load_progress(&saved);
        assert_eq!((t.player.cash, t.jobs.rep, t.jobs.done, t.jobs.owned, t.jobs.upgrades), (1234, 50, 9, OWN_BIKE | OWN_VAN, UP_TUNE));
        assert!(t.cars.iter().any(|c| t.jobs.own_of(c.id) == 2 && c.boost > 0.0));
        assert_eq!(t.jobs.kit, KIT_PAINT);
        assert_eq!(t.tier(), 2);
        t.load_progress("rubbish");
        assert_eq!(t.player.cash, 1234);
        t.reset_progress();
        assert_eq!((t.player.cash, t.jobs.rep, t.jobs.owned), (0, 0, OWN_BIKE));
    }

    #[test]
    fn owned_and_job_vehicles_are_not_tidied_away() {
        let mut s = Sim::new(33);
        s.grant("van");
        assert!(s.job_start(JobKind::Tarmac, 1, None));
        seat(&mut s, CarKind::Sedan);
        let i = s.player_car().unwrap();
        s.cars[i].x = -900.0;
        s.cars[i].z = 600.0;
        run(&mut s, 3.0);
        assert!(s.cars.iter().any(|c| s.jobs.own_of(c.id) == 2), "own van was removed");
        assert!(s.cars.iter().any(|c| s.jobs.own_of(c.id) == 1), "own bike was removed");
        assert!(s.jobs.active.is_some(), "job van was removed");
    }

    /// His own vehicle at the start is a scrambler at the kerb of Garth Road; left far off, the
    /// yard brings it round to the green as a bike, at the kerb on its stand, and it is his.
    #[test]
    fn his_own_bike_starts_at_the_kerb_and_is_brought_round_as_a_bike() {
        let mut s = Sim::new(34);
        let own = |s: &Sim| s.cars.iter().filter(|c| s.jobs.own_of(c.id) == 1).map(|c| (c.id, c.kind, c.x, c.z)).collect::<Vec<_>>();
        let v = own(&s);
        assert_eq!(v.len(), 1, "one own vehicle at the start");
        assert_eq!(v[0].1, CarKind::Moto);
        assert!((v[0].2 - START_BIKE.0).abs() < 0.01 && (v[0].3 - START_BIKE.1).abs() < 0.01, "start bike at {:.1},{:.1}", v[0].2, v[0].3);
        let i = s.car_index(v[0].0).unwrap();
        (s.cars[i].x, s.cars[i].z) = (-900.0, 600.0);
        assert!(s.yard_items().contains(&Yard::Recall), "the yard does not offer to bring it round");
        s.player.cash = 100;
        s.yard_buy(Yard::Recall);
        assert_eq!(s.player.cash, 100 - yard_price(Yard::Recall));
        run(&mut s, 1.0);
        let v = own(&s);
        assert_eq!(v.len(), 1, "one own vehicle after bringing it round");
        assert_eq!(v[0].1, CarKind::Moto);
        let (x, z) = CAMP_SLOTS[0];
        assert!((v[0].2 - (x + BIKE_IN)).abs() < 0.05 && (v[0].3 - z).abs() < 0.05, "brought round to {:.1},{:.1}", v[0].2, v[0].3);
        let c = &s.cars[s.car_index(v[0].0).unwrap()];
        assert!((c.lean - crate::sim::moto::STAND_LEAN).abs() < 0.02, "not on its stand: lean {:.2}", c.lean);
        assert!(!s.yard_items().contains(&Yard::Recall));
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
            println!("board {:2} {:28} stand {:6.1},{:6.1} {:?}", k, b.name, b.stand().0, b.stand().1, board_kinds(k, 0).map(|k| k.key()));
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
