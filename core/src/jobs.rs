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
use crate::sim::{door_local, gait_rate, seat_local, CarKind, Driver, Fx, Input, PickKind, Pickup, Prop, Sim};
use crate::math::lerp_angle;
use std::f32::consts::PI;
use crate::world::*;
use crate::plan;
use crate::roads::{self, layout::PlotKind, spots, spots::Spot, Net};
use std::fmt::Write as _;
use crate::grid::cell_of;
use crate::math::hash;

/// Where you stand to look for work at the wagon.
pub const CAMP_BOARD: (f32, f32) = (-57.5, -51.5);
/// Where a vehicle pulls up beside the green.
pub(crate) const CAMP_KERB: (f32, f32) = (-75.0, -44.0);
/// Kerb slots beside the green for the vehicles you own: hot hatch, van, 4x4.
const CAMP_SLOTS: [(f32, f32); 3] = [(-75.0, -22.0), (-75.0, -34.0), (-75.0, -52.0)];

pub(crate) const TIERS: [(&str, i32); 5] = [("New face", 0), ("Known face", 15), ("Grafter", 45), ("Trusted hand", 100), ("Good name", 200)];

pub(crate) fn tier_of(rep: i32) -> usize {
    TIERS.iter().rposition(|t| rep >= t.1).unwrap_or(0)
}

pub(crate) const OWN_HATCH: u8 = 1;
pub(crate) const OWN_VAN: u8 = 2;
pub(crate) const OWN_JEEP: u8 = 4;
pub(crate) const UP_SPRINGS: u8 = 1;
pub(crate) const UP_TUNE: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum JobKind {
    /// Fish suppers to three doors, any order, before they go cold. Works on foot.
    Chippy,
    /// Collect scrap left out on the pavements in a van and weigh it in.
    Scrap,
    /// Give a neighbour a lift; their patience drops with knocks and police.
    Lift,
    /// Fetch hay from a farm gate for the cob: carrying on foot, then home to feed.
    Hay,
    /// A hot load of tarmac to a driveway against the clock without spilling it.
    Tarmac,
    /// Buy stock with your own money and sell it at a market elsewhere.
    Boot,
    /// A timed run over the moor lanes.
    Moor,
    /// Somebody's motor has been chored and dumped: find it and bring it back unmarked.
    Fetch,
    /// Somebody has chored the gry: the player's own cob has been had away, trap and all. Find
    /// him in a search area and drive him home to the green without frightening him.
    Gry,
    /// Market day: a pitch on Skelby Market Place to be manned, selling against the clock and
    /// fetching more stock from the van between sales. On foot.
    Stall,
    /// Match day: a fare (the Lift job) who has to be at the football ground for kick-off.
    Match,
    /// The horse fair: a cob and trap to be driven from the field where the cobs are turned
    /// out to the Fair Field and shown to a dealer, with his nerves intact (the Gry job's trap).
    Fair,
    /// STORY HOOK: a stage of a story scene (`story::Director`): one place to reach, unpaid,
    /// never offered on a board (not in `KINDS`).
    Story,
}

pub const KINDS: [JobKind; 12] = [JobKind::Chippy, JobKind::Scrap, JobKind::Lift, JobKind::Hay, JobKind::Tarmac, JobKind::Boot, JobKind::Moor, JobKind::Fetch, JobKind::Gry, JobKind::Stall, JobKind::Match, JobKind::Fair];

/// Where the cob is brought home to: the kerb beside the wagon.
pub(crate) const GRY_HOME: (f32, f32) = (-75.0, -46.0);

impl JobKind {
    pub fn key(self) -> &'static str {
        match self {
            JobKind::Chippy => "chippy",
            JobKind::Scrap => "scrap",
            JobKind::Lift => "lift",
            JobKind::Hay => "hay",
            JobKind::Tarmac => "tarmac",
            JobKind::Boot => "boot",
            JobKind::Moor => "moor",
            JobKind::Fetch => "fetch",
            JobKind::Gry => "gry",
            JobKind::Stall => "stall",
            JobKind::Match => "match",
            JobKind::Fair => "fair",
            JobKind::Story => "story",
        }
    }
    pub fn from_key(s: &str) -> Option<JobKind> {
        KINDS.iter().copied().find(|k| k.key() == s)
    }
    pub fn title(self) -> &'static str {
        match self {
            JobKind::Chippy => "Chippy run",
            JobKind::Scrap => "Scrap round",
            JobKind::Lift => "Giving a lift",
            JobKind::Hay => "Hay for the cob",
            JobKind::Tarmac => "Hot load",
            JobKind::Boot => "Car boot run",
            JobKind::Moor => "Over the tops",
            JobKind::Fetch => "Chore it back",
            JobKind::Gry => "Someone's chored the gry",
            JobKind::Stall => "Market day",
            JobKind::Match => "Match day",
            JobKind::Fair => "To the fair",
            JobKind::Story => "Story",
        }
    }
    pub(crate) fn min_tier(self) -> usize {
        match self {
            JobKind::Chippy | JobKind::Scrap | JobKind::Lift | JobKind::Hay | JobKind::Gry | JobKind::Stall | JobKind::Match => 0,
            JobKind::Tarmac | JobKind::Boot | JobKind::Fair => 1,
            JobKind::Moor | JobKind::Fetch => 2,
            JobKind::Story => 0,
        }
    }
    fn needs_van(self) -> bool {
        matches!(self, JobKind::Scrap | JobKind::Tarmac)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// Be within the radius, on foot or in anything.
    Any,
    /// Be within the radius in a vehicle (the job's vehicle if it has one).
    Drive,
    /// Be within the radius on foot.
    Foot,
    /// Be sitting in the job's vehicle.
    Enter,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    None,
    /// Load one lot of scrap (removes the prop).
    Item,
    /// A paid drop (chippy): cash on the door.
    Drop,
    /// Pick a bale up; it then has to be carried to the vehicle.
    Bale,
    /// Put the carried bale in the vehicle.
    Stow,
}

#[derive(Clone, Debug)]
pub(crate) struct Target {
    pub x: f32,
    pub z: f32,
    pub r: f32,
    pub mode: Mode,
    /// Drive targets: has to be (nearly) stopped.
    pub stop: bool,
    /// Seconds to stay in place.
    pub dwell: f32,
    pub act: Act,
    pub done: bool,
    /// Follows the job vehicle (bale stowing).
    pub follow_car: bool,
    /// Search area (centre x, z, radius) shown instead of the exact place until you are close.
    pub hid: Option<(f32, f32, f32)>,
    /// Index into `Job::props`.
    pub prop: Option<usize>,
}

impl Target {
    fn at(x: f32, z: f32, r: f32, mode: Mode) -> Target {
        Target { x, z, r, mode, stop: mode == Mode::Drive, dwell: 0.0, act: Act::None, done: false, follow_car: false, hid: None, prop: None }
    }
    fn dwell(mut self, s: f32) -> Target {
        self.dwell = s;
        self
    }
    fn act(mut self, a: Act) -> Target {
        self.act = a;
        self
    }
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub text: String,
    pub(crate) targets: Vec<Target>,
    /// Cannot be completed while the police are after you.
    pub clean: bool,
    /// Starts (or restarts) the clock when the stage begins.
    pub timer: Option<f32>,
}

impl Stage {
    fn new(text: impl Into<String>, targets: Vec<Target>) -> Stage {
        Stage { text: text.into(), targets, clean: false, timer: None }
    }
}

/// Somebody who is given a lift: they wait where the job was taken, walk round to the nearside
/// front door when the motor pulls up, get in and sit.
#[derive(Clone, Debug)]
pub(crate) struct Rider {
    pub x: f32,
    pub z: f32,
    pub heading: f32,
    pub phase: f32,
    pub speed: f32,
    /// which townsperson (as `Human::look`)
    pub look: u32,
    pub state: RiderState,
    /// seconds into `Reach` or `In`
    pub t: f32,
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
    pub x: f32,
    pub z: f32,
    pub heading: f32,
    pub phase: f32,
    pub speed: f32,
    pub look: u32,
    /// the vehicle they are getting into or sat in
    pub car: Option<u32>,
    pub state: RiderState,
    /// how far through `Reach` or `In`, 0..1
    pub k: f32,
}

/// What the job has put on a vehicle, and what the player has in his arms.
#[derive(Clone, Debug, Default)]
pub struct LoadView {
    pub car: Option<u32>,
    pub load: Vec<PropKind>,
    pub carrying: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct JobProp {
    pub kind: PropKind,
    pub color: u32,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    pub id: u32,
    pub gone: bool,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub kind: JobKind,
    /// STORY HOOK: the title shown for a story stage (the scene's); empty for the other kinds.
    pub label: String,
    pub seed: u32,
    pub giver: String,
    pub place: String,
    pub origin: (f32, f32),
    /// Metres of travel the job was priced on.
    pub dist: f32,
    pub stages: Vec<Stage>,
    pub stage: usize,
    pub timer: Option<f32>,
    pub timer_total: f32,
    /// Load / patience / stock / bodywork, 0..100.
    pub cond: Option<f32>,
    pub cond_label: &'static str,
    pub cond_rate: f32,
    pub cond_min: f32,
    pub cond_from: usize,
    pub heat_drain: f32,
    pub items: u32,
    pub carrying: bool,
    pub car: Option<u32>,
    pub lent: bool,
    pub car_dmg: f32,
    pub pay: i64,
    pub stake: i64,
    pub rep: i32,
    pub earned: i64,
    pub(crate) props: Vec<JobProp>,
    /// What is on the vehicle, in the order it went on: lots of scrap, bales.
    pub load: Vec<PropKind>,
    /// Whoever is being given a lift.
    pub(crate) rider: Option<Rider>,
    pub time: f32,
    pub dwell_t: f32,
    pub dwell_i: usize,
    pub blocked: bool,
    drop_t: f32,
    /// Vehicle to spawn for a Fetch job: kind and colour index.
    fetch: (CarKind, usize),
}

impl Job {
    fn new(kind: JobKind, seed: u32, origin: (f32, f32)) -> Job {
        Job {
            kind,
            label: String::new(),
            seed,
            giver: String::new(),
            place: String::new(),
            origin,
            dist: 0.0,
            stages: vec![],
            stage: 0,
            timer: None,
            timer_total: 0.0,
            cond: None,
            cond_label: "",
            cond_rate: 0.0,
            cond_min: 0.0,
            cond_from: 0,
            heat_drain: 0.0,
            items: 0,
            carrying: false,
            car: None,
            lent: false,
            car_dmg: 0.0,
            pay: 0,
            stake: 0,
            rep: 5,
            earned: 0,
            props: vec![],
            load: vec![],
            rider: None,
            time: 0.0,
            dwell_t: 0.0,
            dwell_i: usize::MAX,
            blocked: false,
            drop_t: 0.0,
            fetch: (CarKind::Sedan, 0),
        }
    }
    fn prop(&mut self, kind: PropKind, color: u32, x: f32, z: f32) -> usize {
        self.props.push(JobProp { kind, color, x, z, yaw: 0.0, id: 0, gone: false });
        self.props.len() - 1
    }
    /// A prop whose front faces the point (tx, tz).
    fn prop_facing(&mut self, kind: PropKind, x: f32, z: f32, tx: f32, tz: f32) -> usize {
        let i = self.prop(kind, 0, x, z);
        self.props[i].yaw = (tx - x).atan2(tz - z);
        i
    }
    /// What the job should pay if it goes well (shown on the board).
    pub(crate) fn estimate(&self) -> i64 {
        match self.kind {
            JobKind::Chippy => self.stages[0].targets.len() as i64 * (self.pay + self.pay / 2),
            JobKind::Stall => self.stages.iter().map(|s| s.targets.iter().filter(|t| t.act == Act::Drop).count()).sum::<usize>() as i64 * (self.pay + self.pay / 2),
            JobKind::Scrap => self.stages.iter().map(|s| s.targets.iter().filter(|t| t.act == Act::Item).count()).sum::<usize>() as i64 * self.pay,
            JobKind::Boot => (self.stake as f32 * self.margin()) as i64,
            JobKind::Moor => self.pay + 30,
            _ => self.pay,
        }
    }
    fn margin(&self) -> f32 {
        (1.55 + self.dist / 1100.0).min(2.6)
    }
    pub fn cur(&self) -> Option<&Stage> {
        self.stages.get(self.stage)
    }
    /// The title on the job panel.
    pub fn title(&self) -> &str {
        if self.label.is_empty() {
            self.kind.title()
        } else {
            &self.label
        }
    }
}

pub(crate) struct Offer {
    pub job: Job,
    pub locked: bool,
}

/// One line of the list shown at a board.
pub struct Row {
    pub title: String,
    pub desc: String,
    pub pay: String,
    pub lock: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Yard {
    Repair(u32, i64),
    Recall,
    Van,
    Springs,
    Jeep,
    Tune,
}

pub struct Jobs {
    pub active: Option<Job>,
    pub rep: i32,
    pub done: u32,
    pub owned: u8,
    pub upgrades: u8,
    /// Board the player is standing at.
    pub at_board: Option<usize>,
    pub(crate) offers: Vec<Offer>,
    offers_key: (i32, i32, u32, usize),
    pub page: u8,
    pub rows: Vec<Row>,
    pub menu_title: String,
    pub menu_note: String,
    yard: Vec<Yard>,
    /// Result of the last job: "done:scrap", "failed:lift".
    pub last: String,
    pub last_pay: i64,
    pub banner: (String, String, bool),
    pub banner_t: f32,
    /// Progress changed and wants saving (the page keeps it in localStorage).
    pub dirty: bool,
    save_t: f32,
    saved: (i64, usize),
    track: (u32, f32),
    cancel_t: f32,
    sync_t: f32,
    pub boards: Vec<(f32, f32, bool)>,
    boards_cell: (i32, i32),
    hint_t: f32,
    /// STORY HOOK: the story has the cob away from his tether (`story::Director`, flag `cob.gone`).
    pub cob_away: bool,
}

impl Default for Jobs {
    fn default() -> Self {
        Jobs {
            active: None,
            rep: 0,
            done: 0,
            owned: OWN_HATCH,
            upgrades: 0,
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
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Places
// ---------------------------------------------------------------------------------------------

pub struct Board {
    /// Where to stand to read it.
    pub x: f32,
    pub z: f32,
    pub camp: bool,
    /// Unit vector from there to the board itself.
    pub face: (f32, f32),
    /// What sort of place posts it (`None` at the wagon).
    pub kind: Option<plan::Kind>,
    /// The place's name.
    pub name: String,
}

impl Board {
    /// A step back from it, facing it (where the harness's `job board` puts the player).
    pub fn stand(&self) -> (f32, f32) {
        (self.x - self.face.0 * 1.5, self.z - self.face.1 * 1.5)
    }
}

fn net() -> &'static Net {
    crate::roads::net()
}

/// Where a named place posts its work. A landmark on a site of its own has it on the pavement
/// by its front, where its builder leaves room (local coordinates as `roads::spots::local`
/// takes them: x along the front, the front itself at z = -32); a place without a site (the
/// fair field, the amusements on the front) at the back of the verge or pavement of its road.
fn place_board(k: usize) -> Option<Board> {
    use plan::Kind::*;
    let n = net();
    let pl = &n.layout.places[k];
    let kind = plan::kind_of(&pl.kind).filter(|k| k.has_board())?;
    if pl.half > 0.0 {
        let (lx, lz) = match kind {
            PostOffice | Chippy => (-12.0, -30.7),
            Pub => (-13.6, -30.7),
            Market => (-3.0, -29.8),
            Shops => (-27.5, -30.8),
            Scrapyard => (8.0, -31.6),
            BusStation => (29.0, -30.7),
            _ => (0.0, -30.7),
        };
        let p = spots::local(pl, lx, lz);
        return Some(Board { x: p[0], z: p[1], camp: false, face: (-pl.face[0], -pl.face[1]), kind: Some(kind), name: pl.name.clone() });
    }
    let sp = n.place_spot(k)?;
    let c = n.edges[sp.e as usize].class;
    let o = (c.corridor() - 1.0).max(c.half() + c.verge().max(1.8) - 0.4);
    let p = n.out(sp, o);
    let f = roads::unit(roads::sub(n.out(sp, o + 1.0), p));
    Some(Board { x: p[0], z: p[1], camp: false, face: (f[0], f[1]), kind: Some(kind), name: pl.name.clone() })
}

/// Every work board in the town: the wagon's first, then one at each named place that posts
/// work (the Post Office, the pubs, the chippy, the market, the shops, the scrapyard, the bus
/// station, the amusements, the fair).
pub fn boards() -> &'static Vec<Board> {
    static B: std::sync::OnceLock<Vec<Board>> = std::sync::OnceLock::new();
    B.get_or_init(|| {
        let mut v = vec![Board { x: CAMP_BOARD.0, z: CAMP_BOARD.1, camp: true, face: (0.0, 1.0), kind: None, name: "The Green".into() }];
        v.extend((0..net().layout.places.len()).filter_map(place_board));
        v
    })
}

/// The boards standing in a tile (`board_spawn` puts them up when it is made).
pub(crate) fn boards_in(ci: i32, cj: i32) -> impl Iterator<Item = (usize, &'static Board)> {
    boards().iter().enumerate().filter(move |(_, b)| cell_of(b.x, b.z) == (ci, cj))
}

/// A named place of the given kinds a job can send you to, with where to pull up beside it: at
/// least `min_d` metres from `o` and within 2.4 km, chosen by the seed.
fn named_place(o: (f32, f32), seed: u32, min_d: f32, kinds: &[plan::Kind]) -> Option<(usize, (f32, f32))> {
    let n = net();
    let c: Vec<usize> = (0..n.layout.places.len())
        .filter(|k| {
            let p = &n.layout.places[*k];
            let d = (p.x - o.0).hypot(p.z - o.1);
            plan::kind_of(&p.kind).is_some_and(|kd| kinds.contains(&kd)) && d >= min_d && d <= 2400.0
        })
        .collect();
    if c.is_empty() {
        return None;
    }
    let k = c[(hash(seed as i32, c.len() as i32, 63) % c.len() as u32) as usize];
    Some((k, pull_up(k, seed)?))
}

fn place_of(kind: plan::Kind) -> Option<usize> {
    net().layout.places.iter().position(|p| plan::kind_of(&p.kind) == Some(kind))
}

/// In the near lane of the road in front of a named place, a little along it by the seed.
fn pull_up(k: usize, seed: u32) -> Option<(f32, f32)> {
    let n = net();
    let sp = n.place_spot(k)?;
    let t = (hash(k as i32, 5, seed) % 21) as f32 - 10.0;
    let p = n.kerb(n.slide(sp, t));
    Some((p[0], p[1]))
}

/// What a plot is wanted for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Lot {
    /// Somebody's house: a terrace, a semi, a private house, a cottage, the flats.
    Home,
    /// A shop.
    Shop,
    /// A guest house on the front.
    Guest,
    /// A works unit.
    Works,
    /// Any of those.
    Any,
}

fn lot_ok(n: &Net, i: usize, want: Lot) -> bool {
    use PlotKind::*;
    let p = &n.plots[i];
    if p.edge == u32::MAX {
        return false;
    }
    let ed = &n.edges[p.edge as usize];
    if !ed.class.traffic() || ed.oneway || ed.class == roads::Class::Dual || ed.len - ed.ta - ed.tb < 20.0 {
        return false;
    }
    match want {
        Lot::Home => matches!(p.kind, Terrace | Semi | Row | Detached | Cottage | Flats),
        Lot::Shop => p.kind == Shop,
        Lot::Guest => p.kind == Guest,
        Lot::Works => p.kind == Shed,
        Lot::Any => !matches!(p.kind, Place | Garages),
    }
}

/// Up to `count` plots of a sort between `r0` and `r1` metres from `o`, in an order set by the
/// seed, no two on the same stretch of road or within 40 m of each other.
fn find_plots(o: (f32, f32), r0: f32, r1: f32, seed: u32, count: usize, want: Lot) -> Vec<usize> {
    let n = net();
    let mut c: Vec<(u32, usize)> = (0..n.plots.len())
        .filter(|i| {
            let p = &n.plots[*i];
            let d = (p.x - o.0).hypot(p.z - o.1);
            d >= r0 && d <= r1 && lot_ok(n, *i, want)
        })
        .map(|i| (hash(i as i32, 17, seed), i))
        .collect();
    c.sort();
    let mut out: Vec<usize> = vec![];
    for (_, i) in c {
        if out.iter().any(|k| n.plots[*k].edge == n.plots[i].edge || (n.plots[*k].x - n.plots[i].x).hypot(n.plots[*k].z - n.plots[i].z) < 40.0) {
            continue;
        }
        out.push(i);
        if out.len() == count {
            break;
        }
    }
    out
}

/// One plot of a sort between `r0` and `r1` metres away: one of the nearest, chosen by the seed.
fn find_plot(o: (f32, f32), r0: f32, r1: f32, seed: u32, want: Lot, not_named: Option<&str>) -> Option<usize> {
    let n = net();
    let mut c: Vec<(f32, usize)> = (0..n.plots.len())
        .filter_map(|i| {
            let p = &n.plots[i];
            let d = (p.x - o.0).hypot(p.z - o.1);
            (d >= r0 && d <= r1 && lot_ok(n, i, want) && not_named.map_or(true, |s| lot_name(i) != s)).then_some((d, i))
        })
        .collect();
    c.sort_by(|a, b| a.0.total_cmp(&b.0));
    let first = c.first()?.0;
    let c: Vec<usize> = c.into_iter().take_while(|q| q.0 < first + 160.0).map(|q| q.1).collect();
    Some(c[(hash(seed as i32, c.len() as i32, 61) % c.len() as u32) as usize])
}

/// The spot in front of a plot, and the near lane, the pavement and the door there.
fn lot_spot(i: usize, salt: u32) -> (Spot, (f32, f32), (f32, f32), (f32, f32)) {
    let n = net();
    let sp = n.plot_spot(&n.plots[i]);
    let sp = n.slide(sp, ((hash(i as i32, 3, salt) % 5) as f32 - 2.0) * 0.8);
    let (k, a, d) = (n.kerb(sp), n.pave(sp), n.door(sp));
    (sp, (k[0], k[1]), (a[0], a[1]), (d[0], d[1]))
}

/// What a plot is called when a job sends you there: its street, or its district.
fn lot_name(i: usize) -> String {
    let n = net();
    let p = &n.plots[i];
    let s = n.name(p.edge);
    if !s.is_empty() {
        return s.to_string();
    }
    n.layout.districts.get(p.district as usize).map_or_else(|| "the town".to_string(), |d| d.name.clone())
}

/// The name of the district (or open space) a point is in, for telling one place from another.
fn area_name(x: f32, z: f32) -> String {
    let (ci, cj) = cell_of(x, z);
    district_name(ci, cj)
}

fn road_dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    net().road_dist([a.0, a.1], [b.0, b.1])
}

const NAMES: [&str; 12] = ["Mrs Ollerenshaw", "Auld Tommy", "Big Kev", "Our Sandra", "Mr Dhillon", "Jean from No. 9", "Young Daz", "Father Brennan", "Maureen", "Geordie Bill", "Mrs Akhtar", "Stan the fish"];
const COLOR_NAMES: [&str; 12] = ["red", "white", "silver", "navy", "green", "teal", "purple", "yellow", "black", "maroon", "beige", "blue"];

fn car_word(k: CarKind) -> &'static str {
    match k {
        CarKind::Sedan => "saloon",
        CarKind::Sports => "hot hatch",
        CarKind::Van => "van",
        CarKind::Hatch => "hatchback",
        CarKind::Mini => "little runabout",
        CarKind::Jeep => "4x4",
        CarKind::Trap => "horse and trap",
        _ => "motor",
    }
}

/// A walk of the lanes over the rough ground for the moor run: from a junction up on the tops,
/// eight stretches of lane without doubling back, preferring the rough ground and lanes that
/// lead on. The junctions in order.
fn moor_walk(o: (f32, f32), seed: u32) -> Option<Vec<u32>> {
    let n = net();
    let lane = |e: u32| {
        let ed = &n.edges[e as usize];
        ed.class.traffic() && ed.class != roads::Class::Dual && !ed.oneway
    };
    let lanes = |i: u32| n.nodes[i as usize].out.iter().filter(|q| lane(q.0)).count();
    // the roughest junctions within reach, then the nearer of those
    let mut c: Vec<(f32, f32, u32)> = (0..n.nodes.len() as u32)
        .filter_map(|i| {
            let nd = &n.nodes[i as usize];
            let d = (nd.x - o.0).hypot(nd.z - o.1);
            (d > 80.0 && d < 4000.0 && lanes(i) >= 2).then_some((ruggedness(nd.x, nd.z), d, i))
        })
        .collect();
    c.sort_by(|a, b| b.0.total_cmp(&a.0));
    c.truncate(24);
    c.sort_by(|a, b| a.1.total_cmp(&b.1));
    let first = c.first()?.1;
    let c: Vec<u32> = c.into_iter().take_while(|q| q.1 < first + 900.0).map(|q| q.2).collect();
    let k0 = (hash(seed as i32, c.len() as i32, 64) % c.len() as u32) as usize;
    // from the seed's junction, or the next that leads far enough
    (0..c.len()).map(|k| c[(k0 + k) % c.len()]).map(|start| walk_from(n, start, seed, &lane, &lanes)).find(|w| w.len() >= 5)
}

fn walk_from(n: &Net, start: u32, seed: u32, lane: &dyn Fn(u32) -> bool, lanes: &dyn Fn(u32) -> usize) -> Vec<u32> {
    let mut walk = vec![start];
    for step in 0..8 {
        let at = *walk.last().unwrap();
        let mut best: Option<(f32, u32)> = None;
        for &(e, _) in &n.nodes[at as usize].out {
            if !lane(e) {
                continue;
            }
            let m = n.edges[e as usize].other(at);
            if walk.contains(&m) {
                continue;
            }
            let nd = &n.nodes[m as usize];
            let s = ruggedness(nd.x, nd.z) + (hash(m as i32 + step, 1, seed) % 100) as f32 / 300.0 + if lanes(m) >= 2 { 0.5 } else { 0.0 };
            if best.map_or(true, |b| s > b.0) {
                best = Some((s, m));
            }
        }
        match best {
            Some((_, m)) => walk.push(m),
            None => break,
        }
    }
    walk
}

/// Builds a job of the given kind starting from `origin`. Pure: depends only on the map, the seed
/// and the tier, so offers are the same every time. None if the map has nowhere suitable in reach.
pub(crate) fn build_job(kind: JobKind, seed: u32, origin: (f32, f32), tier: usize) -> Option<Job> {
    let o = cell_of(origin.0, origin.1);
    let n = net();
    let mut j = Job::new(kind, seed, origin);
    j.giver = NAMES[(hash(o.0, o.1, 88 + seed) % 12) as usize].to_string();
    let bonus = 1.0 + 0.1 * tier as f32;
    match kind {
        JobKind::Chippy => {
            let count = if tier >= 2 { 4 } else { 3 };
            let mut lots = find_plots(origin, 0.0, 200.0, seed, count, Lot::Home);
            if lots.len() < count {
                lots = find_plots(origin, 0.0, 300.0, seed, count, Lot::Any);
            }
            if lots.len() < count {
                return None;
            }
            let mut ts = vec![];
            let (mut at, mut path) = (origin, 0.0);
            for (k, i) in lots.iter().enumerate() {
                let (_, _, _, (x, z)) = lot_spot(*i, seed + k as u32);
                path += road_dist(at, (x, z));
                at = (x, z);
                ts.push(Target::at(x, z, 5.0, Mode::Any).act(Act::Drop));
            }
            j.place = lot_name(lots[0]);
            j.dist = path;
            let mut st = Stage::new("Suppers to the doors before they go cold", ts);
            // sprinting pace with a bit over, so it can be done on foot
            st.timer = Some(45.0 + path / 5.2);
            j.stages.push(st);
            j.pay = (9.0 * bonus) as i64;
            j.rep = 4;
        }
        JobKind::Scrap => {
            let count = 4 + tier.min(2);
            let mut lots = find_plots(origin, 0.0, 280.0, seed, count, Lot::Home);
            if lots.len() < count {
                lots = find_plots(origin, 0.0, 360.0, seed, count, Lot::Any);
            }
            if lots.len() < 2 {
                return None;
            }
            let mut ts = vec![];
            for (k, i) in lots.iter().enumerate() {
                let salt = seed + 7 * k as u32;
                let (_, (x, z), (px, pz), _) = lot_spot(*i, salt);
                // a dead fridge or a twin-tub left out for the scrap man
                let pk = [PropKind::Fridge, PropKind::Washer, PropKind::Cooker][(hash(*i as i32, 2, salt) % 3) as usize];
                let mut t = Target::at(x, z, 8.0, Mode::Drive).dwell(1.0).act(Act::Item);
                // stood on the pavement facing the road, not quite square to it
                let p = j.prop_facing(pk, px, pz, x, z);
                j.props[p].yaw += (hash(*i as i32, 3, salt + 1) % 100) as f32 / 100.0 - 0.5;
                t.prop = Some(p);
                ts.push(t);
            }
            // the town has one scrap man: weigh in at his gate (or, failing him, at a works)
            let ((yx, yz), place) = match named_place(origin, 0, 1.0, &[plan::Kind::Scrapyard]) {
                Some((k, at)) => (at, n.layout.places[k].name.clone()),
                None => {
                    let w = find_plot(origin, 160.0, 1600.0, seed, Lot::Works, None)?;
                    (lot_spot(w, seed + 3).1, lot_name(w))
                }
            };
            j.place = place;
            j.dist = road_dist(origin, (yx, yz));
            j.stages.push(Stage::new("Get in the van", vec![Target::at(origin.0, origin.1, 0.0, Mode::Enter)]));
            j.stages.push(Stage::new("Pull up by each lot of scrap left out on the pavement", ts));
            let mut st = Stage::new(format!("Weigh in at {}", if j.place.to_lowercase().contains("yard") { j.place.clone() } else { format!("the yard, {}", j.place) }), vec![Target::at(yx, yz, 10.0, Mode::Drive).dwell(1.5)]);
            st.clean = true;
            j.stages.push(st);
            j.pay = ((20.0 + j.dist / 90.0) * bonus) as i64;
            j.rep = 6;
        }
        JobKind::Lift => {
            let dest = match seed % 3 {
                0 => find_plot(origin, 240.0, 2400.0, seed, Lot::Guest, None),
                1 => find_plot(origin, 240.0, 1300.0, seed, Lot::Shop, None),
                _ => find_plot(origin, 320.0, 720.0, seed, Lot::Home, None),
            }
            .or_else(|| find_plot(origin, 240.0, 1000.0, seed, Lot::Any, None))?;
            let (_, (mut x, mut z), _, _) = lot_spot(dest, seed);
            j.place = lot_name(dest);
            // two fares in three are for somewhere with a name
            if seed % 3 != 2 {
                use plan::Kind::*;
                if let Some((k, at)) = named_place(origin, seed, 240.0, &[Pier, Amusements, BusStation, Church, Market, Football, Cemetery, Pub, School]) {
                    (x, z) = at;
                    j.place = n.layout.places[k].name.clone();
                }
            }
            j.dist = road_dist(origin, (x, z));
            j.stages.push(Stage::new(format!("Pull up in a motor for {}", j.giver), vec![Target::at(origin.0, origin.1, 11.0, Mode::Drive).dwell(1.2)]));
            j.stages.push(Stage::new(format!("Take {} to {}: mind the bumps", j.giver, j.place), vec![Target::at(x, z, 10.0, Mode::Drive).dwell(1.0)]));
            j.cond = Some(100.0);
            j.cond_label = "Patience";
            j.cond_rate = 3.0;
            j.cond_from = 1;
            j.heat_drain = 7.0;
            j.rider = Some(Rider { x: origin.0, z: origin.1, heading: 0.0, phase: 0.0, speed: 0.0, look: hash(seed as i32, 9, 31) % 10, state: RiderState::Wait, t: 0.0 });
            j.pay = ((14.0 + j.dist / 13.0) * bonus) as i64;
            j.rep = 5;
        }
        JobKind::Hay => {
            // a farm with a name, one of the nearer ones by the seed; the bales wait on the verge
            // of the road its track comes out on, beside the gateway
            let mut farms: Vec<(f32, usize)> = n.layout.places.iter().enumerate().filter(|p| p.1.kind == "farm").map(|(k, p)| ((p.x - origin.0).hypot(p.z - origin.1), k)).filter(|q| q.0 > 80.0).collect();
            farms.sort_by(|a, b| a.0.total_cmp(&b.0));
            farms.truncate(4);
            let (_, fk) = *farms.get((hash(seed as i32, farms.len() as i32, 65) % farms.len().max(1) as u32) as usize)?;
            let farm = &n.layout.places[fk];
            let gate = n.spot_near([farm.x, farm.z], 900.0)?;
            let gp = n.kerb(gate);
            let mut bales = vec![];
            for k in 0..3 {
                let b = n.pave(n.slide(gate, 9.0 + 6.0 * k as f32));
                let mut bt = Target::at(b[0], b[1], 2.3, Mode::Foot).act(Act::Bale);
                let i = j.prop(PropKind::Bale, 0, b[0], b[1]);
                j.props[i].yaw = k as f32 * 0.7 + 0.3;
                bt.prop = Some(i);
                bales.push(bt);
            }
            j.place = farm.name.clone();
            j.dist = road_dist(origin, (gp[0], gp[1])) + road_dist((gp[0], gp[1]), CAMP_KERB);
            j.stages.push(Stage::new(format!("Drive out to the gate of {}", j.place), vec![Target::at(gp[0], gp[1], 11.0, Mode::Drive).dwell(0.5)]));
            j.stages.push(Stage::new("Carry the bales from the verge to your motor", bales));
            j.stages.push(Stage::new("Take the hay home to the green", vec![Target::at(CAMP_KERB.0, CAMP_KERB.1, 11.0, Mode::Drive).dwell(0.5)]));
            j.stages.push(Stage::new("Fork the hay out for the cob", vec![Target::at(CAMP_BOARD.0 + 5.0, CAMP_BOARD.1, 3.6, Mode::Foot).dwell(1.5)]));
            j.giver = "the farmer".into();
            j.pay = ((28.0 + j.dist / 40.0) * bonus) as i64;
            j.rep = 7;
        }
        JobKind::Tarmac => {
            let dest = find_plot(origin, 320.0, 720.0, seed, Lot::Home, None).or_else(|| find_plot(origin, 240.0, 1000.0, seed, Lot::Any, None))?;
            let salt = seed + 11;
            let (sp, (x, z), (px, pz), _) = lot_spot(dest, salt);
            let along = n.lane_dir(sp);
            for k in [-1.0f32, 0.0, 1.0] {
                j.prop(PropKind::Cone, 0xff6a1a, px + along[0] * k * 3.0, pz + along[1] * k * 3.0);
            }
            j.place = lot_name(dest);
            j.dist = road_dist(origin, (x, z));
            j.stages.push(Stage::new("Get in the van: the load is going off", vec![Target::at(origin.0, origin.1, 0.0, Mode::Enter)]));
            let mut st = Stage::new(format!("Hot load to the drive on {} without spilling it", j.place), vec![Target::at(x, z, 9.0, Mode::Drive).dwell(2.0)]);
            st.timer = Some(28.0 + j.dist / 10.0 - 2.0 * tier.min(3) as f32);
            st.clean = true;
            j.stages.push(st);
            j.cond = Some(100.0);
            j.cond_label = "Load";
            j.cond_rate = 2.6;
            j.cond_min = 35.0;
            j.cond_from = 1;
            j.pay = ((50.0 + j.dist / 8.0) * bonus) as i64;
            j.rep = 7;
        }
        JobKind::Boot => {
            let home = area_name(origin.0, origin.1);
            let dest = find_plot(origin, 320.0, 1600.0, seed, Lot::Shop, Some(&home)).or_else(|| find_plot(origin, 400.0, 1000.0, seed, Lot::Any, None))?;
            let (_, (mut x, mut z), (mut px, mut pz), _) = lot_spot(dest, seed + 5);
            j.place = lot_name(dest);
            // the pitch is on the market place, or at the horse-fair field
            if let Some((k, at)) = named_place(origin, seed, 240.0, &[plan::Kind::Market, plan::Kind::Fair]) {
                (x, z) = at;
                // the stall stands on the pavement (or verge) beside where the motor pulls up
                if let Some(sp) = n.place_spot(k) {
                    let p = n.pave(n.slide(sp, (hash(k as i32, 5, seed) % 21) as f32 - 10.0));
                    (px, pz) = (p[0], p[1]);
                }
                j.place = n.layout.places[k].name.clone();
            }
            j.prop_facing(PropKind::Stall, px, pz, x, z);
            j.dist = road_dist(origin, (x, z));
            j.stake = [30, 80, 200, 450][(seed as usize % 2 + tier.saturating_sub(1)).min(3)];
            let mut st = Stage::new(format!("Run the stock to the pitch at {} in one piece", j.place), vec![Target::at(x, z, 10.0, Mode::Drive).dwell(1.5)]);
            st.clean = true;
            st.timer = Some(50.0 + j.dist / 8.5);
            j.stages.push(st);
            j.cond = Some(100.0);
            j.cond_label = "Stock";
            j.cond_rate = 2.2;
            j.cond_min = 20.0;
            j.rep = 6;
        }
        JobKind::Moor => {
            // a way over the tops along the lanes: a gate every second junction (so a gate may
            // be round a corner from the last)
            let walk = moor_walk(origin, seed)?;
            let pts: Vec<(f32, f32)> = walk.iter().step_by(2).map(|i| (n.nodes[*i as usize].x, n.nodes[*i as usize].z)).collect();
            if pts.len() < 3 {
                return None;
            }
            let p0 = pts[0];
            j.place = area_name(p0.0, p0.1);
            j.dist = walk.windows(2).filter_map(|w| n.edge_between(w[0], w[1])).map(|e| n.edges[e as usize].len).sum();
            j.stages.push(Stage::new(format!("Get up to the lane end on {}", j.place), vec![Target::at(p0.0, p0.1, 14.0, Mode::Drive)]));
            for (k, p) in pts.iter().enumerate().skip(1) {
                let last = k == pts.len() - 1;
                let mut st = Stage::new(if last { "Last gate: the vet's parcel to the hill farm".to_string() } else { format!("Over the tops: gate {} of {}", k, pts.len() - 1) }, vec![Target::at(p.0, p.1, 14.0, Mode::Drive)]);
                if k == 1 {
                    st.timer = Some(j.dist / 17.0 + 14.0 - tier.min(4) as f32);
                }
                j.stages.push(st);
            }
            for st in j.stages.iter_mut() {
                st.targets[0].stop = false;
            }
            j.giver = "the vet".into();
            j.pay = (70.0 * bonus) as i64;
            j.rep = 9;
        }
        JobKind::Fetch => {
            let dest = find_plot(origin, 240.0, 640.0, seed, Lot::Home, None).or_else(|| find_plot(origin, 240.0, 800.0, seed, Lot::Any, None))?;
            let (_, (x, z), _, _) = lot_spot(dest, seed + 9);
            let h = hash(dest as i32, 4, seed + 9);
            let mut t = Target::at(x, z, 0.0, Mode::Enter);
            t.hid = Some((x + (h % 90) as f32 - 45.0, z + ((h >> 8) % 90) as f32 - 45.0, 85.0));
            j.fetch = ([CarKind::Sedan, CarKind::Hatch, CarKind::Mini, CarKind::Sedan][(h >> 4) as usize % 4], (h >> 12) as usize % 12);
            j.place = lot_name(dest);
            j.dist = road_dist(origin, (x, z));
            j.stages.push(Stage::new(format!("Find {}'s {} {}, dumped round {}", j.giver, COLOR_NAMES[j.fetch.1], car_word(j.fetch.0), j.place), vec![t]));
            j.stages.push(Stage::new(format!("Fetch it back to {} without another mark on it", j.giver), vec![Target::at(origin.0, origin.1, 11.0, Mode::Drive).dwell(1.0)]));
            j.cond = Some(100.0);
            j.cond_label = "Bodywork";
            j.cond_rate = 2.5;
            j.cond_min = 25.0;
            j.cond_from = 1;
            j.pay = ((55.0 + j.dist / 9.0) * bonus) as i64;
            j.rep = 8;
        }
        JobKind::Stall => {
            // a pitch on the market place: get behind it, then sell, fetching another box from
            // the van between sales, until the stock or the clock runs out
            let k = place_of(plan::Kind::Market)?;
            let pl = &n.layout.places[k];
            let at = |x: f32, z: f32| {
                let p = spots::local(pl, x, z);
                (p[0], p[1])
            };
            // (the gap in the middle row beside the market cross: `town::places::market`)
            let (sx, sz) = at(5.5, -11.5);
            let (bx, bz) = at(5.5, -10.2);
            let (fx, fz) = at(5.5, -14.0);
            let (vx, vz) = at(24.6, -9.0);
            j.prop_facing(PropKind::Stall, sx, sz, fx, fz);
            j.place = pl.name.clone();
            j.dist = road_dist(origin, (bx, bz));
            j.stages.push(Stage::new(format!("{} has a pitch for you on {}: get behind the stall", j.giver, j.place), vec![Target::at(bx, bz, 1.6, Mode::Foot)]));
            let sales = 3 + tier.min(2);
            for k in 0..sales {
                let mut st = Stage::new(if k == 0 { "Sell: stand to the stall while they make their minds up".to_string() } else { format!("Sell: sale {} of {}", k + 1, sales) }, vec![Target::at(bx, bz, 1.6, Mode::Foot).dwell(3.0).act(Act::Drop)]);
                if k == 0 {
                    st.timer = Some(22.0 + 17.0 * sales as f32);
                }
                j.stages.push(st);
                if k + 1 < sales {
                    j.stages.push(Stage::new("Another box of stock from the van", vec![Target::at(vx, vz, 2.4, Mode::Foot).dwell(0.6)]));
                }
            }
            j.pay = (8.0 * bonus) as i64;
            j.rep = 5;
        }
        JobKind::Match => {
            // the Lift job, for the football ground, against the kick-off
            let k = place_of(plan::Kind::Football)?;
            let (x, z) = pull_up(k, seed)?;
            j.place = n.layout.places[k].name.clone();
            j.dist = road_dist(origin, (x, z));
            j.stages.push(Stage::new(format!("Pull up in a motor for {}: he has a ticket for the match", j.giver), vec![Target::at(origin.0, origin.1, 11.0, Mode::Drive).dwell(1.2)]));
            let mut st = Stage::new(format!("Get {} to {} for kick-off, and mind the bumps", j.giver, j.place), vec![Target::at(x, z, 10.0, Mode::Drive).dwell(1.0)]);
            st.timer = Some(30.0 + j.dist / 8.0);
            j.stages.push(st);
            j.cond = Some(100.0);
            j.cond_label = "Patience";
            j.cond_rate = 3.0;
            j.cond_from = 1;
            j.heat_drain = 7.0;
            j.rider = Some(Rider { x: origin.0, z: origin.1, heading: 0.0, phase: 0.0, speed: 0.0, look: [2, 3, 2, 3, 0, 8][(hash(seed as i32, 9, 31) % 6) as usize], state: RiderState::Wait, t: 0.0 });
            j.pay = ((20.0 + j.dist / 10.0) * bonus) as i64;
            j.rep = 6;
        }
        JobKind::Fair => {
            // the Gry job's trap, the other way about: fetched from where the cobs are turned
            // out and driven to the fair to be shown
            let fk = place_of(plan::Kind::Fair)?;
            let fair = &n.layout.places[fk];
            let from = n.layout.places.iter().enumerate().filter(|p| p.1.kind == "horses").min_by(|a, b| (a.1.x - fair.x).hypot(a.1.z - fair.z).total_cmp(&(b.1.x - fair.x).hypot(b.1.z - fair.z)))?;
            let (x, z) = pull_up(from.0, seed)?;
            let (fx, fz) = pull_up(fk, seed + 1)?;
            j.fetch = (CarKind::Trap, 0);
            j.place = fair.name.clone();
            j.giver = NAMES[(hash(o.0, o.1, 89 + seed) % 12) as usize].to_string();
            j.dist = road_dist(origin, (x, z)) + road_dist((x, z), (fx, fz));
            j.stages.push(Stage::new(format!("{} has a cob to sell: he is in the trap at {}", j.giver, from.1.name), vec![Target::at(x, z, 0.0, Mode::Enter)]));
            j.stages.push(Stage::new(format!("Drive him to {} and show him off: steady, a dealer will not buy a cob in a lather", j.place), vec![Target::at(fx, fz, 10.0, Mode::Drive).dwell(1.5)]));
            j.cond = Some(100.0);
            j.cond_label = "Cob's nerves";
            j.cond_rate = 3.0;
            j.cond_min = 20.0;
            j.cond_from = 1;
            j.heat_drain = 4.0;
            j.pay = ((45.0 + j.dist / 14.0) * bonus) as i64;
            j.rep = 8;
        }
        JobKind::Gry => {
            // the Fetch job with the motor swapped for the player's own horse and trap: left
            // on a kerb somewhere not too far off, to be driven home quietly
            let dest = find_plot(origin, 160.0, 480.0, seed, Lot::Home, None).or_else(|| find_plot(origin, 160.0, 720.0, seed, Lot::Any, None))?;
            let (_, (x, z), _, _) = lot_spot(dest, seed + 9);
            let h = hash(dest as i32, 4, seed + 9);
            let mut t = Target::at(x, z, 0.0, Mode::Enter);
            t.hid = Some((x + (h % 70) as f32 - 35.0, z + ((h >> 8) % 70) as f32 - 35.0, 70.0));
            j.fetch = (CarKind::Trap, 0);
            j.place = lot_name(dest);
            j.giver = "the cob".into();
            j.dist = road_dist(GRY_HOME, (x, z));
            j.stages.push(Stage::new(format!("Somebody's had the cob away, trap and all. He was seen round {}", j.place), vec![t]));
            j.stages.push(Stage::new("Drive him home to the green, steady: no knocks, no gavvers", vec![Target::at(GRY_HOME.0, GRY_HOME.1, 10.0, Mode::Drive).dwell(1.0)]));
            j.cond = Some(100.0);
            j.cond_label = "Cob's nerves";
            j.cond_rate = 3.0;
            j.cond_min = 20.0;
            j.cond_from = 1;
            j.heat_drain = 4.0;
            j.pay = ((30.0 + j.dist / 12.0) * bonus) as i64;
            j.rep = 9;
        }
        // story stages are made by `Sim::job_story`, never from a board
        JobKind::Story => return None,
    }
    Some(j)
}

/// The kinds of work a board hands out, by what sort of place it is at.
fn board_kinds(b: usize, done: u32) -> [JobKind; 3] {
    use JobKind::*;
    let board = &boards()[b];
    if board.camp {
        // every third job at the wagon, the cob has gone missing
        return if done % 3 == 2 { [Hay, Scrap, Gry] } else { [Hay, Scrap, Moor] };
    }
    use plan::Kind as K;
    match board.kind {
        Some(K::PostOffice) => [Lift, Fetch, Boot],
        Some(K::Pub) => [Match, Fetch, Tarmac],
        Some(K::Market) => [Stall, Boot, Chippy],
        Some(K::Shops) => [Chippy, Lift, Scrap],
        Some(K::Scrapyard) => [Scrap, Tarmac, Fetch],
        Some(K::BusStation) => [Lift, Match, Chippy],
        Some(K::Fair) => [Hay, Fair, Moor],
        _ => [Chippy, Lift, Boot],
    }
}

fn esc(s: &str) -> String {
    s.replace('\\', "").replace('"', "'")
}

fn money(v: i64) -> String {
    format!("\u{a3}{}", v)
}

// ---------------------------------------------------------------------------------------------
// Simulation side
// ---------------------------------------------------------------------------------------------

enum Tick {
    Go,
    Done,
    Fail(String),
}

impl Sim {
    /// True while the player's own cob has been made off with (the Gry job): it is not on its
    /// tether by the wagon.
    pub fn gry_chored(&self) -> bool {
        self.jobs.cob_away || self.jobs.active.as_ref().map_or(false, |j| j.kind == JobKind::Gry)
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
            1 => CarKind::Sports,
            2 => CarKind::Van,
            _ => CarKind::Jeep,
        }
    }

    /// Parks an owned vehicle in its slot beside the green (replacing a lost or wrecked one).
    fn park_owned(&mut self, slot: u8) {
        let (x, z) = CAMP_SLOTS[slot as usize - 1];
        let pid = self.player.car;
        if let Some(c) = self.cars.iter_mut().find(|c| c.own == slot && !c.wreck && c.burn < 0.0) {
            if Some(c.id) == pid {
                return;
            }
            c.dead = true;
        }
        for c in self.cars.iter_mut() {
            if c.own == slot || (c.driver == Driver::None && Some(c.id) != pid && (c.x - x).abs() < 4.0 && (c.z - z).abs() < 6.5) {
                c.dead = true;
            }
        }
        self.cars.retain(|c| !c.dead);
        let color = [0xb01c1c, 0xe8e6de, 0x1f4a34][slot as usize - 1];
        let id = self.spawn_car(Self::own_kind(slot), x, z, 0.0, color);
        let tune = self.jobs.upgrades & UP_TUNE != 0;
        let c = self.cars.iter_mut().find(|c| c.id == id).unwrap();
        c.own = slot;
        c.pristine = false;
        c.boost = if tune { 0.12 } else { 0.0 };
    }

    fn apply_tune(&mut self) {
        let tune = self.jobs.upgrades & UP_TUNE != 0;
        for c in self.cars.iter_mut().filter(|c| c.own > 0) {
            c.boost = if tune { 0.12 } else { 0.0 };
        }
    }

    // ---------------- progress ----------------

    pub fn save_string(&self) -> String {
        let mut disc: Vec<&str> = self.discovered.iter().map(|s| s.as_str()).collect();
        disc.sort();
        format!("v1;cash={};rep={};done={};own={};up={};disc={}", self.player.cash, self.jobs.rep, self.jobs.done, self.jobs.owned, self.jobs.upgrades, disc.join(","))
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
                "own" => self.jobs.owned = v.parse::<u8>().unwrap_or(0) | OWN_HATCH,
                "up" => self.jobs.upgrades = v.parse().unwrap_or(0),
                "disc" => {
                    for d in v.split(',').filter(|d| !d.is_empty()) {
                        self.discovered.insert(d.to_string());
                    }
                }
                _ => {}
            }
        }
        for slot in [2u8, 3] {
            if self.jobs.owned & (1 << (slot - 1)) != 0 && !self.cars.iter().any(|c| c.own == slot) {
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
        j.owned = OWN_HATCH;
        j.upgrades = 0;
        j.offers_key.0 = i32::MAX;
        j.dirty = true;
        for c in self.cars.iter_mut() {
            if c.own > 1 {
                c.dead = true;
            }
        }
        self.apply_tune();
    }

    // ---------------- starting and ending ----------------

    /// Starts a job. `origin` defaults to where the player stands.
    pub fn job_start(&mut self, kind: JobKind, seed: u32, origin: Option<(f32, f32)>) -> bool {
        let o = origin.unwrap_or((self.player.x, self.player.z));
        let Some(job) = build_job(kind, seed, o, self.tier()) else { return false };
        self.job_begin(job, None);
        true
    }

    fn job_begin(&mut self, mut job: Job, board: Option<&Board>) {
        self.job_cancel();
        self.player.cash -= job.stake;
        if job.kind.needs_van() {
            // your own van or 4x4 if it is to hand (or whatever van you are sat in); else a lend of one
            let pid = self.player.car;
            let (px, pz) = (self.player.x, self.player.z);
            // (a scrap round off the back of a trap is the old way of doing it; hot tarmac is not)
            let rag_and_bone = job.kind == JobKind::Scrap;
            let mine = self.cars.iter().filter(|c| !c.wreck && c.burn < 0.0 && !c.broken() && (matches!(c.kind, CarKind::Van | CarKind::Jeep) || (rag_and_bone && c.is_trap() && Some(c.id) == pid)) && (Some(c.id) == pid || (c.own > 0 && (c.x - px).hypot(c.z - pz) < 70.0))).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz))).map(|c| c.id);
            let id = match mine {
                Some(id) => id,
                None => {
                    let (x, z, h) = match board {
                        Some(b) if b.camp => (-73.2, -43.0, 0.0),
                        Some(b) => (b.x, b.z + 2.3, std::f32::consts::FRAC_PI_2),
                        None => (px + self.player.heading.sin() * 5.0, pz + self.player.heading.cos() * 5.0, self.player.heading + 1.2),
                    };
                    for c in self.cars.iter_mut() {
                        if c.driver == Driver::None && c.own == 0 && (c.x - x).abs() < 5.5 && (c.z - z).abs() < 5.5 {
                            c.dead = true;
                        }
                    }
                    self.cars.retain(|c| !c.dead);
                    job.lent = true;
                    self.spawn_car(CarKind::Van, x, z, h, 0xe8e6de)
                }
            };
            if let Some(c) = self.cars.iter_mut().find(|c| c.id == id) {
                c.job = true;
                c.pristine = false;
            }
            job.car = Some(id);
        }
        if let Some(t) = job.stages[0].timer {
            job.timer = Some(t);
            job.timer_total = t;
        }
        self.jobs.track = (0, 0.0);
        self.jobs.banner_t = 0.0;
        self.jobs.cancel_t = 0.0;
        self.fx.push(Fx::Sound { name: "pickup", vol: 1.0 });
        let line = match (job.kind, job.lent) {
            (_, true) => format!("{}: {} lends the van for 30% of the take", job.kind.title().to_uppercase(), job.giver.to_uppercase()),
            (JobKind::Boot, _) => format!("{}: \u{a3}{} OF STOCK IN THE BACK", job.kind.title().to_uppercase(), job.stake),
            _ => job.title().to_uppercase(),
        };
        self.toast(line);
        self.jobs.active = Some(job);
        self.jobs.sync_t = 0.0;
    }

    fn job_cleanup(&mut self, job: &Job) {
        let ids: Vec<u32> = job.props.iter().map(|p| p.id).filter(|id| *id != 0).collect();
        self.props.retain(|p| !ids.contains(&p.id));
        self.pickups.retain(|p| p.tag != 1);
        if let Some(r) = job.rider.as_ref().filter(|r| r.state == RiderState::Seated) {
            // whoever was given the lift is stood on the kerb by the nearside door
            if let Some(i) = self.player_car() {
                let d = door_local(self.cars[i].kind, -1.0);
                let (x, z) = self.cars[i].local(d.0 - 0.3, d.1);
                let h = self.spawn_human(crate::sim::HKind::Ped, x, z);
                self.humans[h].look = r.look;
                self.humans[h].heading = self.cars[i].h - PI / 2.0;
            }
        }
        if let Some(id) = job.car {
            if let Some(c) = self.cars.iter_mut().find(|c| c.id == id) {
                c.job = false;
            }
        }
        self.jobs.offers_key.0 = i32::MAX;
        self.jobs.dirty = true;
    }

    /// Drops the current job without penalty beyond a lost stake (harness and internal use).
    pub fn job_cancel(&mut self) {
        if let Some(job) = self.jobs.active.take() {
            self.job_cleanup(&job);
            self.jobs.last = format!("cancelled:{}", job.kind.key());
        }
    }

    /// Fails the current job from outside the job update (death, arrest).
    pub(crate) fn job_fail(&mut self, why: &str) {
        if let Some(job) = self.jobs.active.take() {
            self.job_lost(job, why.to_string());
        }
    }

    fn job_lost(&mut self, job: Job, why: String) {
        self.job_cleanup(&job);
        self.jobs.rep = (self.jobs.rep - 2).max(0);
        self.jobs.last = format!("failed:{}", job.kind.key());
        self.jobs.last_pay = job.earned;
        let sub = if job.stake > 0 { format!("{} \u{b7} \u{a3}{} of stock gone", why, job.stake) } else { why };
        self.jobs.banner = ("JOB LOST".into(), sub, false);
        self.jobs.banner_t = 6.0;
        self.fx.push(Fx::Sound { name: "evade", vol: 1.0 });
    }

    fn job_paid(&mut self, job: Job) {
        if job.kind == JobKind::Story {
            // STORY HOOK: a story stage reached: no pay, no count; the director moves the story on
            self.jobs.last = "done:story".into();
            self.fx.push(Fx::Sound { name: "click", vol: 1.0 });
            self.job_cleanup(&job);
            return;
        }
        let c = job.cond.unwrap_or(100.0).clamp(0.0, 100.0) / 100.0;
        let mut notes: Vec<String> = vec![];
        let mut pay = match job.kind {
            JobKind::Chippy | JobKind::Stall => job.pay,
            JobKind::Scrap => job.items as i64 * job.pay,
            JobKind::Tarmac => (job.pay as f32 * c) as i64,
            JobKind::Lift | JobKind::Match => {
                let tip = if c >= 0.9 { job.pay / 4 } else { 0 };
                if tip > 0 {
                    notes.push(format!("\u{a3}{} tip for a smooth ride", tip));
                }
                (job.pay as f32 * (0.4 + 0.6 * c)) as i64 + tip
            }
            JobKind::Boot => (job.stake as f32 * job.margin() * c) as i64,
            JobKind::Moor => {
                let left = job.timer.unwrap_or(0.0).max(0.0);
                notes.push(format!("{:.1}s in hand", left));
                job.pay + (left * 3.0) as i64
            }
            JobKind::Fetch | JobKind::Gry | JobKind::Fair => (job.pay as f32 * c) as i64,
            JobKind::Hay | JobKind::Story => job.pay,
        };
        if job.kind == JobKind::Fair {
            // the dealer takes the cob and the trap: he is stood down beside where he pulled up
            if let Some(id) = job.car {
                if self.player.car == Some(id) {
                    let (x, z) = self.cars.iter().find(|c| c.id == id).map_or((self.player.x, self.player.z), |c| (c.x, c.z));
                    self.player.car = None;
                    self.player.board = None;
                    self.player.x = x;
                    self.player.z = z;
                }
                self.cars.retain(|c| c.id != id);
            }
        }
        if job.kind == JobKind::Gry {
            // the trap is put away and the cob goes back on his tether (animals.rs)
            if let Some(id) = job.car {
                if self.player.car == Some(id) {
                    self.player.car = None;
                    self.player.board = None;
                    self.player.x = GRY_HOME.0 + 2.2;
                    self.player.z = GRY_HOME.1;
                }
                self.cars.retain(|c| c.id != id);
            }
        }
        if job.lent {
            let hire = pay * 3 / 10;
            let knocks = (job.car_dmg as i64).min(pay - hire);
            pay -= hire + knocks;
            notes.push(if knocks > 0 { format!("van hire \u{a3}{}, knocks \u{a3}{}", hire, knocks) } else { format!("van hire \u{a3}{}", hire) });
        }
        if job.kind == JobKind::Boot {
            notes.push(format!("\u{a3}{} clear", pay - job.stake));
        }
        if job.cond.is_some() && c < 0.9 && job.kind != JobKind::Boot {
            notes.push(format!("{} {:.0}%", job.cond_label.to_lowercase(), c * 100.0));
        }
        let before = self.tier();
        self.player.cash += pay;
        self.jobs.rep += job.rep;
        self.jobs.done += 1;
        self.jobs.last = format!("done:{}", job.kind.key());
        self.jobs.last_pay = pay + job.earned;
        notes.insert(0, format!("{} \u{b7} name +{}", job.kind.title(), job.rep));
        let after = self.tier();
        if after > before {
            notes.push(format!("they have you down as a {} now", TIERS[after].0.to_uppercase()));
        }
        self.jobs.banner = (format!("KUSHTI  +\u{a3}{}", pay + job.earned), notes.join(" \u{b7} "), true);
        self.jobs.banner_t = 7.0;
        self.fx.push(Fx::Sound { name: "discover", vol: 1.0 });
        self.job_cleanup(&job);
    }

    fn target_pos(&self, job: &Job, t: &Target) -> (f32, f32) {
        if t.follow_car || t.mode == Mode::Enter {
            if let Some(i) = job.car.and_then(|id| self.car_index(id)) {
                return (self.cars[i].x, self.cars[i].z);
            }
        }
        (t.x, t.z)
    }

    /// Nearest target of the current stage still to do: (index, x, z, distance).
    fn job_nearest(&self, job: &Job) -> Option<(usize, f32, f32, f32)> {
        let st = job.cur()?;
        let (px, pz) = (self.player.x, self.player.z);
        st.targets.iter().enumerate().filter(|(_, t)| !t.done && !(t.act == Act::Bale && job.carrying)).map(|(i, t)| {
            let (x, z) = self.target_pos(job, t);
            (i, x, z, (x - px).hypot(z - pz))
        }).min_by(|a, b| a.3.total_cmp(&b.3))
    }

    fn job_tick(&mut self, job: &mut Job, inp: &Input, dt: f32) -> Tick {
        job.time += dt;
        if inp.cancel {
            if self.jobs.cancel_t > 0.0 {
                return Tick::Fail("You jacked it in".into());
            }
            self.jobs.cancel_t = 3.0;
            self.toast("PRESS X AGAIN TO JACK THE JOB IN");
        }
        if let Some(t) = job.timer.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                return Tick::Fail(match job.kind {
                    JobKind::Chippy => "The suppers went cold",
                    JobKind::Tarmac => "The load went off in the van",
                    JobKind::Boot | JobKind::Stall => "The market had packed up",
                    JobKind::Match => "They had kicked off without him",
                    _ => "Too slow",
                }
                .into());
            }
        }
        let car_i = job.car.and_then(|id| self.car_index(id));
        if job.car.is_some() {
            match car_i {
                None => return Tick::Fail("The motor is gone".into()),
                Some(i) if self.cars[i].wreck || self.cars[i].burn >= 0.0 => return Tick::Fail("The motor is a write-off".into()),
                Some(i) if self.cars[i].broken() => return Tick::Fail("The trap has shed a wheel".into()),
                _ => {}
            }
        }
        // knocks: damage to the job's vehicle, or to whatever is being driven
        let mut dmg = 0.0f32;
        match car_i.or(self.player_car()) {
            Some(i) => {
                let c = &self.cars[i];
                if self.jobs.track.0 == c.id {
                    dmg = (self.jobs.track.1 - c.hp).max(0.0);
                }
                self.jobs.track = (c.id, c.hp);
            }
            None => self.jobs.track = (0, 0.0),
        }
        if job.lent {
            job.car_dmg += dmg;
        }
        let heat = self.heat.level;
        if job.stage >= job.cond_from {
            if let Some(c) = job.cond.as_mut() {
                let soft = if self.jobs.upgrades & UP_SPRINGS != 0 { 0.5 } else { 1.0 };
                *c -= dmg * job.cond_rate * soft;
                if heat > 0 {
                    *c -= job.heat_drain * dt;
                }
                if *c <= job.cond_min {
                    return Tick::Fail(match job.kind {
                        JobKind::Lift | JobKind::Match => format!("{} got out and walked", job.giver),
                        JobKind::Fair => "No dealer will look at a cob in that state".into(),
                        JobKind::Tarmac => "Half the load is on the road".into(),
                        JobKind::Boot => "The stock is smashed to bits".into(),
                        _ => "You have wrecked it".into(),
                    });
                }
            }
        }
        if job.kind == JobKind::Scrap && job.items > 0 {
            // a hard knock, or a chase, shakes a lot off the back
            job.drop_t = if heat >= 2 { job.drop_t + dt } else { 0.0 };
            if dmg >= 9.0 || job.drop_t > 7.0 {
                job.drop_t = 0.0;
                job.items -= 1;
                let fell = job.load.pop().unwrap_or(PropKind::Washer);
                if let Some(i) = car_i {
                    let (x, z, h) = (self.cars[i].x, self.cars[i].z, self.cars[i].h);
                    let id = self.id();
                    self.props.push(Prop { id, kind: fell, color: 0, x: x - h.sin() * 3.6, y: ground_y(x, z) + 1.0, z: z - h.cos() * 3.6, vy: 2.0, vx: -h.sin() * 3.0, vz: -h.cos() * 3.0, spin: 5.0, state: 1, ..Default::default() });
                }
                self.fx.push(Fx::Sound { name: "clank", vol: 0.9 });
                self.toast("A LOT FELL OFF THE BACK");
            }
        }

        // targets of the current stage
        let mut blocked = false;
        let pcar = self.player.car;
        let (px, pz) = (self.player.x, self.player.z);
        let clean = job.stages[job.stage].clean;
        let mut hit = None;
        // a lift: the stage is not done until whoever it is has walked over and got in
        let pickup_stage = matches!(job.kind, JobKind::Lift | JobKind::Match) && job.stage == 0;
        let aboard = job.rider.as_ref().map_or(true, |r| r.state == RiderState::Seated);
        let mut pulled_up = false;
        for (ti, t) in job.stages[job.stage].targets.iter().enumerate() {
            if t.done || (t.act == Act::Bale && job.carrying) {
                continue;
            }
            let (tx, tz) = self.target_pos(job, t);
            let d = (tx - px).hypot(tz - pz);
            let ok = match t.mode {
                Mode::Any => d < t.r,
                Mode::Foot => pcar.is_none() && d < t.r,
                Mode::Drive => pcar.is_some() && (job.car.is_none() || pcar == job.car) && d < t.r && (!t.stop || self.player.speed < 2.5),
                Mode::Enter => job.car.is_some() && pcar == job.car,
            };
            if ok && pickup_stage {
                pulled_up = true;
            }
            if !ok || (pickup_stage && !aboard) {
                continue;
            }
            if clean && heat > 0 {
                blocked = true;
                continue;
            }
            hit = Some((ti, t.dwell));
            break;
        }
        job.blocked = blocked;
        self.rider_tick(job, pulled_up, dt);
        match hit {
            None => {
                job.dwell_t = 0.0;
                job.dwell_i = usize::MAX;
            }
            Some((ti, dwell)) => {
                if job.dwell_i != ti {
                    job.dwell_i = ti;
                    job.dwell_t = 0.0;
                }
                job.dwell_t += dt;
                if job.dwell_t >= dwell {
                    job.dwell_t = 0.0;
                    job.dwell_i = usize::MAX;
                    self.target_done(job, ti);
                }
            }
        }
        if job.stages[job.stage].targets.iter().all(|t| t.done) {
            // leaving a stage
            match (job.kind, job.stage) {
                (JobKind::Hay, 0) => {
                    job.car = self.player.car;
                    if let Some(c) = self.player_car() {
                        self.cars[c].job = true;
                    }
                }
                (JobKind::Lift | JobKind::Match, 0) => self.toast(format!("{} IS IN", job.giver.to_uppercase())),
                (JobKind::Fair, 0) => self.toast("WALK ON: W TROTS, SPACE HOLDS HIM TO A WALK"),
                (JobKind::Stall, 0) => self.toast("YOUR PITCH. STAND TO IT AND THEY WILL COME"),
                (JobKind::Fetch, 0) => self.toast("GOT IT. NOW TAKE IT HOME"),
                (JobKind::Gry, 0) => self.toast("THERE'S THE LAD. WALK ON: W TROTS, SPACE HOLDS HIM TO A WALK"),
                _ => {}
            }
            job.stage += 1;
            self.jobs.track = (0, 0.0);
            if job.stage >= job.stages.len() {
                return Tick::Done;
            }
            if let Some(t) = job.stages[job.stage].timer {
                job.timer = Some(t);
                job.timer_total = t;
            }
            self.fx.push(Fx::Sound { name: "click", vol: 1.0 });
        }
        Tick::Go
    }

    /// Moves the passenger: waiting, round the motor to the nearside front door once it has
    /// pulled up, a hand to the door, in and across onto the seat, and from then on sat in it.
    fn rider_tick(&mut self, job: &mut Job, pulled_up: bool, dt: f32) {
        let Some(r) = job.rider.as_mut() else { return };
        let Some(i) = self.player_car() else {
            if r.state != RiderState::Seated {
                r.state = RiderState::Wait;
                r.speed = 0.0;
            }
            return;
        };
        let kind = self.cars[i].kind;
        if r.state == RiderState::Wait {
            // the job was taken from the driving seat: they are stood on the kerb side of the
            // motor, not in it
            let sp = kind.spec();
            let (lr, lf) = self.cars[i].to_local(r.x, r.z);
            if lr.abs() < sp.w / 2.0 + 0.5 && lf.abs() < sp.len / 2.0 + 0.5 {
                let (mut x, mut z) = self.cars[i].local(-(sp.w / 2.0 + 2.4), sp.len / 2.0 + 0.4);
                self.world.collide_circle(&mut x, &mut z, 0.35);
                (r.x, r.z) = (x, z);
            }
        }
        let c = &self.cars[i];
        // a trap has no door: they climb up at the nearside step
        let (door, seat) = (door_local(kind, -1.0), seat_local(kind));
        let seat = (-seat.0, seat.1);
        let sp = kind.spec();
        let (clear, end) = (door.0.abs() + 0.12, sp.len / 2.0 + 0.6);
        match r.state {
            RiderState::Wait => {
                r.speed = 0.0;
                // looks towards the motor while they wait
                r.heading = lerp_angle(r.heading, (c.x - r.x).atan2(c.z - r.z), 4.0 * dt);
                if pulled_up {
                    r.state = RiderState::Walk;
                }
            }
            RiderState::Walk => {
                if !pulled_up {
                    r.state = RiderState::Wait;
                    return;
                }
                let (lr, lf) = c.to_local(r.x, r.z);
                let e = if lf >= 0.0 { 1.0 } else { -1.0 };
                // on the off side: round the nearer end of the motor first
                let wp = if -lr >= clear - 0.2 {
                    door
                } else if lf.abs() >= end - 0.2 {
                    (-clear, e * end)
                } else {
                    (clear.max(lr), e * end)
                };
                let (wx, wz) = c.local(wp.0, wp.1);
                let (dx, dz) = (wx - r.x, wz - r.z);
                let d = dx.hypot(dz);
                r.speed = 2.6;
                let step = (r.speed * dt).min(d);
                if d > 1e-3 {
                    r.x += dx / d * step;
                    r.z += dz / d * step;
                    r.heading = lerp_angle(r.heading, dx.atan2(dz), 12.0 * dt);
                }
                r.phase += r.speed * dt * gait_rate(r.speed);
                if wp == door && d < 0.12 {
                    r.state = RiderState::Reach;
                    r.t = 0.0;
                    r.speed = 0.0;
                    self.fx.push(Fx::Sound { name: if kind == CarKind::Trap { "creak" } else { "latch" }, vol: 0.6 });
                }
            }
            RiderState::Reach => {
                r.t += dt;
                (r.x, r.z) = c.local(door.0, door.1);
                r.heading = lerp_angle(r.heading, c.h - PI / 2.0 + 0.5, 16.0 * dt);
                if r.t >= RIDER_REACH {
                    r.state = RiderState::In;
                    r.t = 0.0;
                }
            }
            RiderState::In => {
                r.t += dt;
                let k = (r.t / RIDER_IN).min(1.0);
                let k = k * k * (3.0 - 2.0 * k);
                (r.x, r.z) = c.local(door.0 + (seat.0 - door.0) * k, door.1 + (seat.1 - door.1) * k);
                r.heading = lerp_angle(r.heading, c.h, 9.0 * dt);
                if r.t >= RIDER_IN {
                    r.state = RiderState::Seated;
                    self.fx.push(Fx::Sound { name: "door", vol: 0.8 });
                }
            }
            RiderState::Seated => {
                (r.x, r.z) = c.local(seat.0, seat.1);
                r.heading = c.h;
            }
        }
    }

    /// For the renderer: the passenger of a lift, if there is one to draw.
    pub(crate) fn rider_view(&self) -> Option<RiderView> {
        let job = self.jobs.active.as_ref()?;
        let r = job.rider.as_ref()?;
        let k = match r.state {
            RiderState::Reach => r.t / RIDER_REACH,
            RiderState::In => r.t / RIDER_IN,
            _ => 0.0,
        };
        let car = if matches!(r.state, RiderState::Wait | RiderState::Walk) { None } else { self.player.car };
        if r.state == RiderState::Seated && car.is_none() {
            // the driver has got out: they wait in the motor, which the player's seat no longer names
            return None;
        }
        Some(RiderView { x: r.x, z: r.z, heading: r.heading, phase: r.phase, speed: r.speed, look: r.look, car, state: r.state, k: k.clamp(0.0, 1.0) })
    }

    /// For the renderer: what the job has loaded onto a vehicle and whether the player has a bale
    /// in his arms.
    pub fn load_view(&self) -> LoadView {
        match self.jobs.active.as_ref() {
            Some(job) => LoadView { car: job.car.or(if job.load.is_empty() { None } else { self.player.car }), load: job.load.clone(), carrying: job.carrying },
            None => LoadView::default(),
        }
    }

    fn target_done(&mut self, job: &mut Job, ti: usize) {
        let st = job.stage;
        job.stages[st].targets[ti].done = true;
        let t = job.stages[st].targets[ti].clone();
        match t.act {
            Act::None => {}
            Act::Item => {
                job.items += 1;
                if let Some(pi) = t.prop {
                    let id = job.props[pi].id;
                    job.props[pi].gone = true;
                    job.load.push(job.props[pi].kind);
                    self.props.retain(|p| p.id != id);
                }
                self.fx.push(Fx::Sound { name: "clank", vol: 0.8 });
            }
            Act::Drop => {
                let frac = job.timer.unwrap_or(0.0) / job.timer_total.max(1.0);
                let tip = (job.pay as f32 * frac.clamp(0.0, 1.0)) as i64;
                self.player.cash += job.pay + tip;
                job.earned += job.pay + tip;
                job.items += 1;
                self.toast(match (job.kind, tip > 0) {
                    (JobKind::Stall, true) => format!("SOLD  +\u{a3}{} AND \u{a3}{} OVER THE ODDS", job.pay, tip),
                    (JobKind::Stall, false) => format!("SOLD  +\u{a3}{}", job.pay),
                    (_, true) => format!("STILL HOT  +\u{a3}{} AND \u{a3}{} TIP", job.pay, tip),
                    _ => format!("SUPPER DELIVERED  +\u{a3}{}", job.pay),
                });
                self.fx.push(Fx::Sound { name: "pickup", vol: 1.0 });
            }
            Act::Bale => {
                job.carrying = true;
                if let Some(pi) = t.prop {
                    let id = job.props[pi].id;
                    job.props[pi].gone = true;
                    self.props.retain(|p| p.id != id);
                }
                let mut stow = Target::at(t.x, t.z, 4.2, Mode::Foot).act(Act::Stow);
                stow.follow_car = true;
                job.stages[st].targets.push(stow);
                self.fx.push(Fx::Sound { name: "thud", vol: 0.6 });
            }
            Act::Stow => {
                job.carrying = false;
                job.items += 1;
                job.load.push(PropKind::Bale);
                self.fx.push(Fx::Sound { name: "door", vol: 0.8 });
            }
        }
    }

    /// Keeps the job's props, markers and vehicle present in the loaded world.
    fn job_sync(&mut self, job: &mut Job) {
        let (px, pz) = (self.player.x, self.player.z);
        for k in 0..job.props.len() {
            let jp = &job.props[k];
            if jp.gone || (jp.id != 0 && self.props.iter().any(|p| p.id == jp.id)) || !self.world.cells.contains_key(&cell_of(jp.x, jp.z)) {
                continue;
            }
            let id = self.id();
            self.props.push(Prop { id, kind: jp.kind, color: jp.color, x: jp.x, y: ground_y(jp.x, jp.z), z: jp.z, yaw: jp.yaw, ..Default::default() });
            job.props[k].id = id;
        }
        if matches!(job.kind, JobKind::Fetch | JobKind::Gry | JobKind::Fair) && job.car.is_none() {
            let t = &job.stages[0].targets[0];
            let (x, z) = (t.x, t.z);
            if (x - px).hypot(z - pz) < 250.0 && self.world.cells.contains_key(&cell_of(x, z)) {
                for c in self.cars.iter_mut() {
                    if c.driver == Driver::None && (c.x - x).abs() < 5.5 && (c.z - z).abs() < 5.5 {
                        c.dead = true;
                    }
                }
                self.cars.retain(|c| !c.dead);
                let h = (hash(job.seed as i32, 3, 5) % 628) as f32 / 100.0;
                let trap = job.fetch.0 == CarKind::Trap;
                let id = self.spawn_car(job.fetch.0, x, z, h, if trap { 0 } else { crate::sim::CAR_COLORS[job.fetch.1] });
                let c = self.cars.iter_mut().find(|c| c.id == id).unwrap();
                c.job = true;
                c.pristine = false;
                if !trap {
                    c.hp *= 0.7;
                }
                job.car = Some(id);
            }
        }
        // markers: a glowing diamond over every place still to visit
        let mut want: Vec<(f32, f32, f32)> = vec![];
        if let Some(st) = job.cur() {
            for t in st.targets.iter().filter(|t| !t.done && !t.follow_car && !(t.act == Act::Bale && job.carrying)) {
                let (x, z) = self.target_pos(job, t);
                if t.mode == Mode::Enter && self.player.car == job.car && job.car.is_some() {
                    continue;
                }
                if t.hid.is_some() && (x - px).hypot(z - pz) > 45.0 {
                    continue;
                }
                // the ring on the ground is the place to stop in or walk into
                want.push((x, z, if t.mode == Mode::Enter { 0.0 } else { t.r }));
            }
        }
        self.pickups.retain(|p| p.tag != 1 || want.iter().any(|w| (w.0 - p.x).abs() < 0.3 && (w.1 - p.z).abs() < 0.3));
        for (x, z, r) in want {
            if !self.pickups.iter().any(|p| p.tag == 1 && (p.x - x).abs() < 0.3 && (p.z - z).abs() < 0.3) && self.world.cells.contains_key(&cell_of(x, z)) {
                let id = self.id();
                self.pickups.push(Pickup { id, kind: PickKind::Ammo, x, z, ttl: -1.0, amount: (r * 10.0) as i64, tag: 1 });
            }
        }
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
        if let Some(c) = self.cars.iter().filter(|c| !c.wreck && (c.own > 0 || Some(c.id) == self.player.car)).filter(near).filter(|c| c.hp < c.kind.spec().hp - 1.0).min_by(|a, b| a.hp.total_cmp(&b.hp)) {
            v.push(Yard::Repair(c.id, (((c.kind.spec().hp - c.hp) * 0.8) as i64).max(5)));
        }
        let owned = self.jobs.owned;
        let away = (1..=3u8).any(|s| owned & (1 << (s - 1)) != 0 && !self.cars.iter().any(|c| c.own == s && !c.wreck && near(&c)));
        if away {
            v.push(Yard::Recall);
        }
        if owned & OWN_VAN == 0 {
            v.push(Yard::Van);
        }
        if self.jobs.upgrades & UP_SPRINGS == 0 {
            v.push(Yard::Springs);
        }
        if owned & OWN_JEEP == 0 {
            v.push(Yard::Jeep);
        }
        if self.jobs.upgrades & UP_TUNE == 0 {
            v.push(Yard::Tune);
        }
        v.truncate(3);
        v
    }

    fn yard_buy(&mut self, item: Yard) {
        let price = match item {
            Yard::Repair(_, p) => p,
            Yard::Recall => 15,
            Yard::Van => 750,
            Yard::Springs => 300,
            Yard::Jeep => 1800,
            Yard::Tune => 500,
        };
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
            Yard::Van => {
                self.jobs.owned |= OWN_VAN;
                self.park_owned(2);
                self.toast("THE VAN IS YOURS: IT IS BY THE GREEN");
            }
            Yard::Jeep => {
                self.jobs.owned |= OWN_JEEP;
                self.park_owned(3);
                self.toast("THE 4X4 IS YOURS: IT IS BY THE GREEN");
            }
            Yard::Springs => {
                self.jobs.upgrades |= UP_SPRINGS;
                self.toast("HEAVY SPRINGS FITTED");
            }
            Yard::Tune => {
                self.jobs.upgrades |= UP_TUNE;
                self.apply_tune();
                self.toast("SHE GOES LIKE THE CLAPPERS NOW");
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
            self.jobs.at_board = None;
            self.jobs.rows.clear();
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
            self.jobs.menu_title = if b.camp { "THE WAGON \u{b7} WORK".to_string() } else { format!("WORK \u{b7} {}", b.name.to_uppercase()) };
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
                rows.push(Row { title: "The yard".into(), desc: "Motors, repairs and bits for them".into(), pay: String::new(), lock: String::new() });
            }
        } else {
            self.jobs.menu_title = "THE WAGON \u{b7} YARD".to_string();
            self.jobs.yard = self.yard_items();
            for y in &self.jobs.yard {
                let (title, desc, price) = match *y {
                    Yard::Repair(_, p) => ("Fix the motor up", "Knock the dents out of the worst one parked here", p),
                    Yard::Recall => ("Have my motors brought round", "Whatever you own, back by the green", 15),
                    Yard::Van => ("Buy a panel van", "No more hire money off scrap and tarmac jobs", 750),
                    Yard::Springs => ("Heavy springs", "Loads, stock and passengers take knocks half as hard", 300),
                    Yard::Jeep => ("Buy a 4x4", "Carries like a van, shrugs off knocks, quick up the lanes", 1800),
                    Yard::Tune => ("Engine tune", "Everything you own goes a bit quicker", 500),
                };
                rows.push(Row { title: title.into(), desc: desc.into(), pay: money(price), lock: String::new() });
            }
            while rows.len() < 3 {
                rows.push(Row { title: String::new(), desc: String::new(), pay: String::new(), lock: String::new() });
            }
            rows.push(Row { title: "Back to the work".into(), desc: String::new(), pay: String::new(), lock: String::new() });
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
        self.jobs.at_board = None;
        self.jobs.rows.clear();
        self.job_begin(job, Some(b));
    }

    /// True while the number keys belong to a board's list rather than the weapons.
    pub fn board_open(&self) -> bool {
        self.jobs.active.is_none() && self.jobs.at_board.is_some()
    }

    pub fn update_jobs(&mut self, inp: &Input, dt: f32) {
        self.jobs.banner_t -= dt;
        self.jobs.cancel_t -= dt;
        self.jobs.save_t -= dt;
        if self.jobs.save_t <= 0.0 {
            self.jobs.save_t = 4.0;
            let now = (self.player.cash, self.discovered.len());
            if now != self.jobs.saved {
                self.jobs.saved = now;
                self.jobs.dirty = true;
            }
        }
        let cell = cell_of(self.player.x, self.player.z);
        if cell != self.jobs.boards_cell {
            self.jobs.boards_cell = cell;
            // boards are few and far between: tell the map about every one within a kilometre, and the wagon's
            let (px, pz) = (self.player.x, self.player.z);
            self.jobs.boards = boards().iter().filter(|b| b.camp || (b.x - px).hypot(b.z - pz) < 1000.0).map(|b| (b.x, b.z, b.camp)).collect();
        }
        if self.jobs.hint_t > 0.0 && self.jobs.done == 0 && self.jobs.active.is_none() && self.jobs.at_board.is_none() {
            self.jobs.hint_t -= dt;
            if self.jobs.hint_t <= 0.0 {
                self.toast("LOOKING FOR WORK? TRY THE WAGON ON THE GREEN");
            }
        }
        self.jobs.sync_t -= dt;
        let sync = self.jobs.sync_t <= 0.0;
        if sync {
            self.jobs.sync_t = 0.2;
        }
        if let Some(mut job) = self.jobs.active.take() {
            self.jobs.at_board = None;
            match self.job_tick(&mut job, inp, dt) {
                Tick::Go => {
                    if sync {
                        self.job_sync(&mut job);
                    }
                    self.jobs.active = Some(job);
                }
                Tick::Done => self.job_paid(job),
                Tick::Fail(why) => self.job_lost(job, why),
            }
        } else if !self.player.dead {
            self.board_tick(inp);
        }
    }

    /// STORY HOOK: starts a story stage as a job of one target (`story::Director`): the marker,
    /// the panel and the map ring are the jobs' own. `car`: the vehicle to be in (Drive mode).
    #[allow(clippy::too_many_arguments)]
    pub fn job_story(&mut self, title: &str, text: &str, x: f32, z: f32, r: f32, mode: Mode, car: Option<u32>, dwell: f32) {
        let mut job = Job::new(JobKind::Story, 0, (x, z));
        job.label = title.to_string();
        job.giver = title.to_string();
        job.car = car;
        job.rep = 0;
        let mut t = Target::at(x, z, r, mode).dwell(dwell);
        t.stop = mode == Mode::Drive;
        job.stages.push(Stage::new(text, vec![t]));
        self.job_begin(job, None);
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
                if !inside {
                    let f = (self.cam.target - self.cam.pos).normalize();
                    let r = f.cross(&crate::math::v3(0.0, 1.0, 0.0)).normalize();
                    let u = r.cross(&f);
                    let p = crate::math::v3(mx, surface_y(mx, mz) + 2.2, mz) - self.cam.pos;
                    let _ = write!(o, ",\"mk\":[{:.2},{:.2},{:.2}],\"dist\":{:.0}", p.dot(&r), p.dot(&u), p.dot(&f), dist);
                }
            }
            o.push('}');
        } else if !j.rows.is_empty() {
            let _ = write!(o, ",\"menu\":{{\"title\":\"{}\",\"note\":\"{}\",\"rows\":[", esc(&j.menu_title), esc(&j.menu_note));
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
        let _ = write!(o, ",\"rep\":{},\"tier\":{},\"jobs_done\":{},\"owned\":{},\"upgrades\":{},\"at_board\":{},\"offers\":\"{}\",\"job_last\":\"{}\",\"job_last_pay\":{}", j.rep, self.tier(), j.done, j.owned, j.upgrades, self.board_open(), if self.board_open() { offers.join(",") } else { String::new() }, j.last, j.last_pay);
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
    "rep", "tier", "jobs_done", "owned", "upgrades", "at_board", "offers", "job_last", "job_last_pay", "job", "job_stage", "job_stages", "job_text", "job_tx", "job_tz", "job_dist", "job_left", "job_timer", "job_cond", "job_items", "job_blocked", "job_lent", "job_in_car", "job_place",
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

    fn snapshot(&self, sim: &Sim, _story: &crate::story::Director) -> String {
        sim.jobs_snapshot()
    }

    /// The job panel, the board's list and the map's markers; the Romanes words he knows take
    /// the place of the English ones (STORY HOOK).
    fn hud(&mut self, cx: &mut crate::feature::Cx, page: &mut crate::feature::Page) {
        let json = cx.story.swap_hud(&cx.sim.jobs_json());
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
        assert!((t.x - ground.x).hypot(t.z - ground.z) < 60.0, "{} {}", t.x, t.z);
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
            assert!(cell.parked.iter().any(|q| (q.0 - p.x - 6.0).abs() < 0.1 && (q.1 - p.z - 2.0).abs() < 0.1), "no farmyard at {}", p.name);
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
        run(&mut s, 0.2);
        assert!(s.cars.iter().all(|c| c.id != car), "the trap is still about");
        assert!(s.player.car.is_none());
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
        // the yard: buy the van
        s.player.cash = 800;
        s.step(&Input { weapon: Some(3), ..Default::default() }, 1.0 / 60.0);
        assert_eq!(s.jobs.page, 1);
        s.step(&Input::default(), 1.0 / 60.0);
        let n = s.jobs.yard.iter().position(|y| *y == Yard::Van).unwrap();
        s.step(&Input { weapon: Some(n), ..Default::default() }, 1.0 / 60.0);
        assert_eq!(s.player.cash, 50);
        assert!(s.jobs.owned & OWN_VAN != 0);
        assert!(s.cars.iter().any(|c| c.own == 2 && c.kind == CarKind::Van));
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
        let saved = s.save_string();
        let mut t = Sim::new(32);
        t.load_progress(&saved);
        assert_eq!((t.player.cash, t.jobs.rep, t.jobs.done, t.jobs.owned, t.jobs.upgrades), (1234, 50, 9, OWN_HATCH | OWN_VAN, UP_TUNE));
        assert!(t.cars.iter().any(|c| c.own == 2 && c.boost > 0.0));
        assert_eq!(t.tier(), 2);
        t.load_progress("rubbish");
        assert_eq!(t.player.cash, 1234);
        t.reset_progress();
        assert_eq!((t.player.cash, t.jobs.rep, t.jobs.owned), (0, 0, OWN_HATCH));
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
        assert!(s.cars.iter().any(|c| c.own == 2), "own van was removed");
        assert!(s.cars.iter().any(|c| c.own == 1), "own hatch was removed");
        assert!(s.jobs.active.is_some(), "job van was removed");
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
}
