//! The catalogue of jobs: the kinds, what a job is made of (its targets and stages, the props it
//! puts down), the work boards and where they stand, finding plots and places for a job, and
//! `build_job`, which lays out a job of a kind from a seed. Moved out of `jobs.rs` as it was
//! (AGILE.md 10.3).
use super::*;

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
    /// A day's labouring on the building site: blocks by dumper from the compound to three
    /// plots against the clock, without tipping the load (`labour.rs`). Last, so that nothing
    /// renumbers.
    Labour,
}

pub const KINDS: [JobKind; 13] = [JobKind::Chippy, JobKind::Scrap, JobKind::Lift, JobKind::Hay, JobKind::Tarmac, JobKind::Boot, JobKind::Moor, JobKind::Fetch, JobKind::Gry, JobKind::Stall, JobKind::Match, JobKind::Fair, JobKind::Labour];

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
            JobKind::Labour => "labour",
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
            JobKind::Labour => "A day's labouring, cash in hand",
        }
    }
    pub(crate) fn min_tier(self) -> usize {
        match self {
            JobKind::Chippy | JobKind::Scrap | JobKind::Lift | JobKind::Hay | JobKind::Gry | JobKind::Stall | JobKind::Match => 0,
            JobKind::Tarmac | JobKind::Boot | JobKind::Fair => 1,
            JobKind::Moor | JobKind::Fetch => 2,
            JobKind::Story | JobKind::Labour => 0,
        }
    }
    pub(super) fn needs_van(self) -> bool {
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
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) r: f32,
    pub(crate) mode: Mode,
    /// Drive targets: has to be (nearly) stopped.
    pub(crate) stop: bool,
    /// Seconds to stay in place.
    pub(crate) dwell: f32,
    pub(crate) act: Act,
    pub(crate) done: bool,
    /// Follows the job vehicle (bale stowing).
    pub(crate) follow_car: bool,
    /// Search area (centre x, z, radius) shown instead of the exact place until you are close.
    pub(crate) hid: Option<(f32, f32, f32)>,
    /// Index into `Job::props`.
    pub(crate) prop: Option<usize>,
}

impl Target {
    pub(super) fn at(x: f32, z: f32, r: f32, mode: Mode) -> Target {
        Target { x, z, r, mode, stop: mode == Mode::Drive, dwell: 0.0, act: Act::None, done: false, follow_car: false, hid: None, prop: None }
    }
    pub(super) fn dwell(mut self, s: f32) -> Target {
        self.dwell = s;
        self
    }
    pub(super) fn act(mut self, a: Act) -> Target {
        self.act = a;
        self
    }
}

#[derive(Clone, Debug)]
pub struct Stage {
    pub(crate) text: String,
    pub(crate) targets: Vec<Target>,
    /// Cannot be completed while the police are after you.
    pub(crate) clean: bool,
    /// Starts (or restarts) the clock when the stage begins.
    pub(crate) timer: Option<f32>,
}

impl Stage {
    pub(super) fn new(text: impl Into<String>, targets: Vec<Target>) -> Stage {
        Stage { text: text.into(), targets, clean: false, timer: None }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct JobProp {
    pub(crate) kind: PropKind,
    pub(crate) color: u32,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) yaw: f32,
    pub(crate) id: u32,
    pub(crate) gone: bool,
}

#[derive(Clone, Debug)]
pub struct Job {
    pub(crate) kind: JobKind,
    /// STORY HOOK: the title shown for a story stage (the scene's); empty for the other kinds.
    pub(crate) label: String,
    pub(crate) seed: u32,
    pub(crate) giver: String,
    pub(crate) place: String,
    pub origin: (f32, f32),
    /// Metres of travel the job was priced on.
    pub(crate) dist: f32,
    pub(crate) stages: Vec<Stage>,
    pub(crate) stage: usize,
    pub(crate) timer: Option<f32>,
    pub(crate) timer_total: f32,
    /// Load / patience / stock / bodywork, 0..100.
    pub(crate) cond: Option<f32>,
    pub(crate) cond_label: &'static str,
    pub(crate) cond_rate: f32,
    pub(crate) cond_min: f32,
    pub(crate) cond_from: usize,
    pub(crate) heat_drain: f32,
    pub(crate) items: u32,
    pub(crate) carrying: bool,
    pub(crate) car: Option<u32>,
    pub(crate) lent: bool,
    pub(crate) car_dmg: f32,
    pub(crate) pay: i64,
    pub(crate) stake: i64,
    pub(crate) rep: i32,
    pub(crate) earned: i64,
    pub(crate) props: Vec<JobProp>,
    /// What is on the vehicle, in the order it went on: lots of scrap, bales.
    pub(crate) load: Vec<PropKind>,
    /// Whoever is being given a lift.
    pub(crate) rider: Option<Rider>,
    pub(crate) time: f32,
    pub(crate) dwell_t: f32,
    pub(crate) dwell_i: usize,
    pub(crate) blocked: bool,
    pub(super) drop_t: f32,
    /// Vehicle to spawn for a Fetch job: kind and colour index.
    pub(super) fetch: (CarKind, usize),
    /// The way it stands, when it matters (the cob tied up in a garage court); else any way.
    pub(super) fetch_h: Option<f32>,
}

impl Job {
    pub(super) fn new(kind: JobKind, seed: u32, origin: (f32, f32)) -> Job {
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
            fetch_h: None,
        }
    }
    pub(super) fn prop(&mut self, kind: PropKind, color: u32, x: f32, z: f32) -> usize {
        self.props.push(JobProp { kind, color, x, z, yaw: 0.0, id: 0, gone: false });
        self.props.len() - 1
    }
    /// A prop whose front faces the point (tx, tz).
    pub(super) fn prop_facing(&mut self, kind: PropKind, x: f32, z: f32, tx: f32, tz: f32) -> usize {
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
    pub(super) fn margin(&self) -> f32 {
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

pub struct Board {
    /// Where to stand to read it.
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) camp: bool,
    /// Unit vector from there to the board itself.
    pub(crate) face: (f32, f32),
    /// What sort of place posts it (`None` at the wagon).
    pub(crate) kind: Option<plan::Kind>,
    /// The place's name.
    pub(crate) name: String,
    /// The building site's, at its office (`labour.rs`): nobody's name is on it.
    pub(crate) site: bool,
}

impl Board {
    /// A step back from it, facing it (where the harness's `job board` puts the player).
    pub fn stand(&self) -> (f32, f32) {
        (self.x - self.face.0 * 1.5, self.z - self.face.1 * 1.5)
    }
}

pub(super) fn net() -> &'static Net {
    crate::roads::net()
}

/// Where a named place posts its work. A landmark on a site of its own has it on the pavement
/// by its front, where its builder leaves room (local coordinates as `roads::spots::local`
/// takes them: x along the front, the front itself at z = -32); a place without a site (the
/// fair field, the amusements on the front) at the back of the verge or pavement of its road.
pub(super) fn place_board(k: usize) -> Option<Board> {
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
        return Some(Board { x: p[0], z: p[1], camp: false, face: (-pl.face[0], -pl.face[1]), kind: Some(kind), name: pl.name.clone(), site: false });
    }
    let sp = n.place_spot(k)?;
    let c = n.edges[sp.e as usize].class;
    let o = (c.corridor() - 1.0).max(c.half() + c.verge().max(1.8) - 0.4);
    let p = n.out(sp, o);
    let f = roads::unit(roads::sub(n.out(sp, o + 1.0), p));
    Some(Board { x: p[0], z: p[1], camp: false, face: (f[0], f[1]), kind: Some(kind), name: pl.name.clone(), site: false })
}

/// Every work board in the town: the wagon's first, then one at each named place that posts
/// work (the Post Office, the pubs, the chippy, the market, the shops, the scrapyard, the bus
/// station, the amusements, the fair), and last the building site's, at its office.
pub fn boards() -> &'static Vec<Board> {
    static B: std::sync::OnceLock<Vec<Board>> = std::sync::OnceLock::new();
    B.get_or_init(|| {
        let mut v = vec![Board { x: CAMP_BOARD.0, z: CAMP_BOARD.1, camp: true, face: (0.0, 1.0), kind: None, name: "The Green".into(), site: false }];
        v.extend((0..net().layout.places.len()).filter_map(place_board));
        v.extend(super::labour::site_board());
        v
    })
}

/// The boards standing in a tile (`board_spawn` puts them up when it is made).
pub(crate) fn boards_in(ci: i32, cj: i32) -> impl Iterator<Item = (usize, &'static Board)> {
    boards().iter().enumerate().filter(move |(_, b)| cell_of(b.x, b.z) == (ci, cj))
}

/// A named place of the given kinds a job can send you to, with where to pull up beside it: at
/// least `min_d` metres from `o` and within 2.4 km, chosen by the seed.
pub(super) fn named_place(o: (f32, f32), seed: u32, min_d: f32, kinds: &[plan::Kind]) -> Option<(usize, (f32, f32))> {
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

pub(super) fn place_of(kind: plan::Kind) -> Option<usize> {
    net().layout.places.iter().position(|p| plan::kind_of(&p.kind) == Some(kind))
}

/// In the near lane of the road in front of a named place, a little along it by the seed.
pub(super) fn pull_up(k: usize, seed: u32) -> Option<(f32, f32)> {
    let n = net();
    let sp = n.place_spot(k)?;
    let t = (hash(k as i32, 5, seed) % 21) as f32 - 10.0;
    let p = n.kerb(n.slide(sp, t));
    Some((p[0], p[1]))
}

/// Where the scrap man weighs in: in the road at his gate, the scrap round's last stop (the
/// building site's loot is weighed in there too: `site/loot.rs`).
pub(crate) fn weigh_in() -> Option<(f32, f32)> {
    static W: std::sync::OnceLock<Option<(f32, f32)>> = std::sync::OnceLock::new();
    *W.get_or_init(|| place_of(plan::Kind::Scrapyard).and_then(|k| pull_up(k, 0)))
}

/// What a plot is wanted for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Lot {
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

pub(super) fn lot_ok(n: &Net, i: usize, want: Lot) -> bool {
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
pub(super) fn find_plots(o: (f32, f32), r0: f32, r1: f32, seed: u32, count: usize, want: Lot) -> Vec<usize> {
    let n = net();
    let mut c: Vec<(u32, usize)> = (0..n.plots.len())
        .filter(|i| {
            let p = &n.plots[*i];
            let d = (p.x - o.0).hypot(p.z - o.1);
            d >= r0 && d <= r1 && lot_ok(n, *i, want)
        })
        // (by where the plot is, not its number: plots elsewhere come and go)
        .map(|i| (hash(n.plot_key(i as u32), 17, seed), i))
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
pub(super) fn find_plot(o: (f32, f32), r0: f32, r1: f32, seed: u32, want: Lot, not_named: Option<&str>) -> Option<usize> {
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
pub(super) fn lot_spot(i: usize, salt: u32) -> (Spot, (f32, f32), (f32, f32), (f32, f32)) {
    let n = net();
    let sp = n.plot_spot(&n.plots[i]);
    let sp = n.slide(sp, ((hash(n.plot_key(i as u32), 3, salt) % 5) as f32 - 2.0) * 0.8);
    let (k, a, d) = (n.kerb(sp), n.pave(sp), n.door(sp));
    (sp, (k[0], k[1]), (a[0], a[1]), (d[0], d[1]))
}

/// A garage court (`PlotKind::Garages`, `town::Gen::garages`: lock-ups behind a concrete apron)
/// between `r0` and `r1` metres off, one of the nearest by the seed, on a street a vehicle can get
/// down; and where a horse and trap stand tucked up on its apron at the far end of the row,
/// along it: (plot, x, z, heading).
pub(super) fn garage_court(o: (f32, f32), r0: f32, r1: f32, seed: u32) -> Option<(usize, f32, f32, f32)> {
    let n = net();
    let mut c: Vec<(f32, usize)> = (0..n.plots.len())
        .filter(|i| n.plots[*i].kind == PlotKind::Garages && n.plots[*i].edge != u32::MAX && n.edges[n.plots[*i].edge as usize].class.traffic())
        .map(|i| ((n.plots[i].x - o.0).hypot(n.plots[i].z - o.1), i))
        .filter(|q| q.0 >= r0 && q.0 <= r1)
        .collect();
    c.sort_by(|a, b| a.0.total_cmp(&b.0));
    let i = c.get((hash(seed as i32, c.len() as i32, 63) % c.len().max(1) as u32) as usize)?.1;
    let p = &n.plots[i];
    // the frame `build_plot` lays the court in: along the frontage (ex) and back from the
    // pavement (ez), from its left end; the apron runs 0..w along and 0.5..8.5 back
    let (ez, ex) = ((p.nx, p.nz), (p.nz, -p.nx));
    let (ox, oz) = (p.x - ex.0 * p.w * 0.5, p.z - ex.1 * p.w * 0.5);
    let (along, back) = (p.w - 4.5, 5.3);
    // (facing back along the row, the horse's head to the near end)
    Some((i, ox + ex.0 * along + ez.0 * back, oz + ex.1 * along + ez.1 * back, (-ex.0).atan2(-ex.1)))
}

/// What a plot is called when a job sends you there: its street, or its district.
pub(super) fn lot_name(i: usize) -> String {
    let n = net();
    let p = &n.plots[i];
    let s = n.name(p.edge);
    if !s.is_empty() {
        return s.to_string();
    }
    n.layout.districts.get(p.district as usize).map_or_else(|| "the town".to_string(), |d| d.name.clone())
}

/// The name of the district (or open space) a point is in, for telling one place from another.
pub(super) fn area_name(x: f32, z: f32) -> String {
    let (ci, cj) = cell_of(x, z);
    district_name(ci, cj)
}

pub(super) fn road_dist(a: (f32, f32), b: (f32, f32)) -> f32 {
    net().road_dist([a.0, a.1], [b.0, b.1])
}

pub(super) const NAMES: [&str; 12] = ["Mrs Ollerenshaw", "Auld Tommy", "Big Kev", "Our Sandra", "Mr Dhillon", "Jean from No. 9", "Young Daz", "Father Brennan", "Maureen", "Geordie Bill", "Mrs Akhtar", "Stan the fish"];

pub(super) const COLOR_NAMES: [&str; 12] = ["red", "white", "silver", "navy", "green", "teal", "purple", "yellow", "black", "maroon", "beige", "blue"];

pub(super) fn car_word(k: CarKind) -> &'static str {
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
pub(super) fn moor_walk(o: (f32, f32), seed: u32) -> Option<Vec<u32>> {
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

pub(super) fn walk_from(n: &Net, start: u32, seed: u32, lane: &dyn Fn(u32) -> bool, lanes: &dyn Fn(u32) -> usize) -> Vec<u32> {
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
    let mut j = Job::new(kind, seed, origin);
    // a board's work comes from its regular (G8); elsewhere, a neighbour
    j.giver = super::regular_at(origin).unwrap_or(NAMES[(hash(o.0, o.1, 88 + seed) % 12) as usize]).to_string();
    let bonus = 1.0 + 0.1 * tier as f32;
    let made = match kind {
        JobKind::Chippy => job_chippy(&mut j, origin, seed, tier, bonus),
        JobKind::Scrap => job_scrap(&mut j, origin, seed, tier, bonus),
        JobKind::Lift => job_lift(&mut j, origin, seed, tier, bonus),
        JobKind::Hay => job_hay(&mut j, origin, seed, tier, bonus),
        JobKind::Tarmac => job_tarmac(&mut j, origin, seed, tier, bonus),
        JobKind::Boot => job_boot(&mut j, origin, seed, tier, bonus),
        JobKind::Moor => job_moor(&mut j, origin, seed, tier, bonus),
        JobKind::Fetch => job_fetch(&mut j, origin, seed, tier, bonus),
        JobKind::Stall => job_stall(&mut j, origin, seed, tier, bonus),
        JobKind::Match => job_match(&mut j, origin, seed, tier, bonus),
        JobKind::Fair => job_fair(&mut j, origin, seed, tier, bonus),
        JobKind::Gry => job_gry(&mut j, origin, seed, tier, bonus),
        // story stages are made by `Sim::job_story`, never from a board
        JobKind::Story => None,
        JobKind::Labour => super::labour::job_labour(&mut j, origin, seed, tier, bonus),
    };
    made.map(|()| j)
}

/// Suppers to three or four doors before they go cold, against the clock.
fn job_chippy(j: &mut Job, origin: (f32, f32), seed: u32, tier: usize, bonus: f32) -> Option<()> {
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
    Some(())
}

/// The scrap round in the van: lots left out on the pavement, weighed in at the yard.
fn job_scrap(j: &mut Job, origin: (f32, f32), seed: u32, tier: usize, bonus: f32) -> Option<()> {
    let n = net();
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
    Some(())
}

/// A fare to somewhere (two in three with a name), minding their patience.
fn job_lift(j: &mut Job, origin: (f32, f32), seed: u32, _tier: usize, bonus: f32) -> Option<()> {
    let n = net();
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
    j.rider = Some(Rider { x: origin.0, z: origin.1, heading: 0.0, phase: 0.0, speed: 0.0, look: crate::look::Look::Town(hash(seed as i32, 9, 31) % 10), state: RiderState::Wait, t: 0.0 });
    j.pay = ((14.0 + j.dist / 13.0) * bonus) as i64;
    j.rep = 5;
    Some(())
}

/// Bales from a farm's gate home to the green, forked out for the cob.
fn job_hay(j: &mut Job, origin: (f32, f32), seed: u32, _tier: usize, bonus: f32) -> Option<()> {
    let n = net();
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
    Some(())
}

/// A hot load to a drive before it goes off, without spilling it.
fn job_tarmac(j: &mut Job, origin: (f32, f32), seed: u32, tier: usize, bonus: f32) -> Option<()> {
    let n = net();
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
    Some(())
}

/// Stock to a pitch on the market or the fair field in one piece, for a stake.
fn job_boot(j: &mut Job, origin: (f32, f32), seed: u32, tier: usize, _bonus: f32) -> Option<()> {
    let n = net();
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
    Some(())
}

/// Over the tops along the lanes, gate to gate, the vet's parcel to the hill farm.
fn job_moor(j: &mut Job, origin: (f32, f32), seed: u32, tier: usize, bonus: f32) -> Option<()> {
    let n = net();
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
    Some(())
}

/// Somebody's car found where it was dumped and fetched back without a mark.
fn job_fetch(j: &mut Job, origin: (f32, f32), seed: u32, _tier: usize, bonus: f32) -> Option<()> {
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
    Some(())
}

/// A market stall: behind it, then sales, with boxes of stock from the van between.
fn job_stall(j: &mut Job, origin: (f32, f32), _seed: u32, tier: usize, bonus: f32) -> Option<()> {
    let n = net();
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
    Some(())
}

/// The Lift job, for the football ground, against the kick-off.
fn job_match(j: &mut Job, origin: (f32, f32), seed: u32, _tier: usize, bonus: f32) -> Option<()> {
    let n = net();
    // the Lift job, for the football ground, against the kick-off
    let k = place_of(plan::Kind::Football)?;
    let (x, z) = pull_up(k, seed)?;
    j.place = n.layout.places[k].name.clone();
    j.dist = road_dist(origin, (x, z));
    j.stages.push(Stage::new(format!("Pull up in a motor for {}: there's a ticket for the match", j.giver), vec![Target::at(origin.0, origin.1, 11.0, Mode::Drive).dwell(1.2)]));
    let mut st = Stage::new(format!("Get {} to {} for kick-off, and mind the bumps", j.giver, j.place), vec![Target::at(x, z, 10.0, Mode::Drive).dwell(1.0)]);
    st.timer = Some(30.0 + j.dist / 8.0);
    j.stages.push(st);
    j.cond = Some(100.0);
    j.cond_label = "Patience";
    j.cond_rate = 3.0;
    j.cond_from = 1;
    j.heat_drain = 7.0;
    j.rider = Some(Rider { x: origin.0, z: origin.1, heading: 0.0, phase: 0.0, speed: 0.0, look: crate::look::Look::Town([2, 3, 2, 3, 0, 8][(hash(seed as i32, 9, 31) % 6) as usize]), state: RiderState::Wait, t: 0.0 });
    j.pay = ((20.0 + j.dist / 10.0) * bonus) as i64;
    j.rep = 6;
    Some(())
}

/// A cob fetched in its trap from where the cobs are turned out, shown at the fair.
fn job_fair(j: &mut Job, origin: (f32, f32), seed: u32, _tier: usize, bonus: f32) -> Option<()> {
    let n = net();
    let o = cell_of(origin.0, origin.1);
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
    Some(())
}

/// The player's own horse and trap, found where it was tied up and driven home.
fn job_gry(j: &mut Job, origin: (f32, f32), seed: u32, _tier: usize, bonus: f32) -> Option<()> {
    // the Fetch job with the motor swapped for the player's own horse and trap: tied up
    // out of the way on one of the estates' garage courts not too far off (the lock-ups
    // nobody uses, where a stolen cob is left for collecting: 02-the-green's "tied up
    // behind the garages on the Garth"), or else left on a kerb, to be driven home quietly
    let (x, z, dest, court) = match garage_court(origin, 120.0, 480.0, seed) {
        Some((i, x, z, h)) => {
            j.fetch_h = Some(h);
            (x, z, i, true)
        }
        None => {
            let dest = find_plot(origin, 160.0, 480.0, seed, Lot::Home, None).or_else(|| find_plot(origin, 160.0, 720.0, seed, Lot::Any, None))?;
            let (_, (x, z), _, _) = lot_spot(dest, seed + 9);
            (x, z, dest, false)
        }
    };
    let h = hash(dest as i32, 4, seed + 9);
    let mut t = Target::at(x, z, 0.0, Mode::Enter);
    t.hid = Some((x + (h % 70) as f32 - 35.0, z + ((h >> 8) % 70) as f32 - 35.0, 70.0));
    j.fetch = (CarKind::Trap, 0);
    j.place = if court { format!("the garages on {}", lot_name(dest)) } else { lot_name(dest) };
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
    Some(())
}


/// The kinds of work a board hands out, by what sort of place it is at: three, but for the
/// building site's, which has its own and no other.
pub(super) fn board_kinds(b: usize, done: u32) -> Vec<JobKind> {
    use JobKind::*;
    let board = &boards()[b];
    if board.site {
        return vec![Labour];
    }
    if board.camp {
        // every third job at the wagon, the cob has gone missing
        return if done % 3 == 2 { vec![Hay, Scrap, Gry] } else { vec![Hay, Scrap, Moor] };
    }
    use plan::Kind as K;
    let three = match board.kind {
        Some(K::PostOffice) => [Lift, Fetch, Boot],
        Some(K::Pub) => [Match, Fetch, Tarmac],
        Some(K::Market) => [Stall, Boot, Chippy],
        Some(K::Shops) => [Chippy, Lift, Scrap],
        Some(K::Scrapyard) => [Scrap, Tarmac, Fetch],
        Some(K::BusStation) => [Lift, Match, Chippy],
        Some(K::Fair) => [Hay, Fair, Moor],
        _ => [Chippy, Lift, Boot],
    };
    three.to_vec()
}
