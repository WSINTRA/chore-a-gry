//! The Pavement Proficiency (docs/SCOOTER_MINIGAMES.md, idea 3): the first playable toy. A cone
//! course for the mobility scooter, against the clock: through the start gate, an 8-cone
//! slalom, a figure of eight round two posts, back down a straight where a whistle goes and he
//! must stop in a box, and through the finish. Every cone knocked costs `CONE_S`; the stop is
//! judged by how far outside the box he comes to rest (`stop_err`), and every `STOP_STEP` metres
//! of that costs a second. There is no fail: the time is graded against three old lads' times on
//! the card (`lads`), Pass, Merit or Distinction (`grade`). F at the finish lays the cones again
//! and puts him back at the start on a scooter.
//!
//! Off unless asked for: the harness's `prof set` lays it where he stands (turned to where it
//! fits), and the page's `?prof=1` lays it on the paved square among the terraces on The Front
//! (`CAMP`), with a scooter lent at its start, and stands him by it. Nothing else changes: the course is cones put down by `PropCue::Put`,
//! read back by `Known::props` (a knocked one's `state` is no longer 0); the scooter is the one
//! the game has (`CarKind::Scooter`, its handling untouched: its top speed is asked of its
//! `Spec`, never written here), lent (brought by `bring_car`, nobody's, no heat); the loose
//! horses are kept off it while a run is on (`TownCue::KeepClear`). The whistle is a flash on the
//! page and the count's beep; the clock's start and stop the click. No officer, no barks, no
//! art. One thing is saved: that he has passed, at any grade (`passed`, `KEPT`: `pp=`), which
//! opens the scooter races (`races.rs`); the first pass says so (`OPENED`).
//!
//! Its state is its own (`Proficiency`, held by the shell's list); it ticks in `after_story`, as
//! the eggs do, and takes the keys in `input` (F at the finish; the bot's pedals). The pass is
//! kept with the world (`sim::Parts`, as `firsts.rs`), so that a save and the races can read it.
use crate::feature::{Cx, Feature, Page, StoryView};
use crate::math::{hash, wrap_angle};
use crate::sim::{Car, CarKind, Cue, Fx, Input, Kept, Known, Mine, PropCue, Sim, TownCue};
use crate::world::PropKind;

// ---- the course, in its own frame: `r` metres to the right of the way in, `f` metres ahead
// of the start gate

/// Half the width of the start and finish gates, metres.
const GATE: f32 = 1.6;
/// The slalom's first cone and the gap between cones, metres ahead.
const SLALOM_F: f32 = 7.0;
const SLALOM_GAP: f32 = 5.5;
/// The figure of eight: its two posts this far either side of the middle (the radius it is
/// ridden round at), this far ahead.
const R8: f32 = 2.75;
const F8: f32 = 54.0;
/// The straight back: its line, to the right of the way in (the far side of the right post).
const LANE: f32 = 2.0 * R8;
/// The stop box on the straight: its near and far ends, metres down the straight from the
/// figure of eight (`s`), and its half width.
pub(crate) const BOX_S: (f32, f32) = (37.0, 41.0);
const BOX_HALF: f32 = 1.3;
/// The finish gate, metres ahead of the start gate (behind it: the straight runs on past).
const FINISH_F: f32 = -3.0;
/// Where he stands to ride it, metres behind the start gate.
const START_BACK: f32 = 4.0;

/// The cones, in the course's frame (r, f): the start gate, the slalom, the posts of the figure
/// of eight (two cones each), the box's corners, the finish gate.
pub(crate) const CONES: [(f32, f32); 20] = [
    (-GATE, 0.0),
    (GATE, 0.0),
    (0.0, SLALOM_F),
    (0.0, SLALOM_F + SLALOM_GAP),
    (0.0, SLALOM_F + SLALOM_GAP * 2.0),
    (0.0, SLALOM_F + SLALOM_GAP * 3.0),
    (0.0, SLALOM_F + SLALOM_GAP * 4.0),
    (0.0, SLALOM_F + SLALOM_GAP * 5.0),
    (0.0, SLALOM_F + SLALOM_GAP * 6.0),
    (0.0, SLALOM_F + SLALOM_GAP * 7.0),
    (-R8, F8 - 0.35),
    (-R8, F8 + 0.35),
    (R8, F8 - 0.35),
    (R8, F8 + 0.35),
    (LANE - BOX_HALF, F8 - BOX_S.0),
    (LANE + BOX_HALF, F8 - BOX_S.0),
    (LANE - BOX_HALF, F8 - BOX_S.1),
    (LANE + BOX_HALF, F8 - BOX_S.1),
    (LANE - GATE, FINISH_F),
    (LANE + GATE, FINISH_F),
];

// ---- the rules

/// Seconds a knocked cone costs.
pub(crate) const CONE_S: f32 = 3.0;
/// After the whistle he has this long to be stopped, seconds.
pub(crate) const STOP_IN: f32 = 1.2;
/// Each this many metres outside the box costs a second.
pub(crate) const STOP_STEP: f32 = 0.5;
/// Slower than this (m/s) he is at rest.
const REST: f32 = 0.2;
/// Where the whistle goes: about where a prompt stop at the scooter's top speed comes to rest in
/// the middle of the box (`FAIR_STOP` seconds of its top speed short of it), give or take
/// `WHISTLE_SPREAD` metres, drawn from the run's number.
const FAIR_STOP: f32 = 0.5;
const WHISTLE_SPREAD: f32 = 1.0;
/// He has run on this far past the box without stopping: it is judged where he is.
const OVERRUN: f32 = 8.0;

/// The old lads on the card: who, and their pace against the course's own best line (1 is
/// that line taken at the scooter's top speed on the straight and `V_TWIST` through the cones).
const LADS: [(&str, f32); 3] = [("WILF", 0.93), ("CYRIL", 0.85), ("STAN", 0.77)];
/// What an old lad takes the slalom and the eight at, m/s (or the top speed, if lower).
const V_TWIST: f32 = 3.3;
/// What the stop costs anybody, seconds.
const STOP_COST: f32 = 2.5;

/// What the run comes to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grade {
    Pass,
    Merit,
    Distinction,
}

impl Grade {
    fn key(self) -> &'static str {
        match self {
            Grade::Pass => "pass",
            Grade::Merit => "merit",
            Grade::Distinction => "distinction",
        }
    }
    fn card(self) -> &'static str {
        match self {
            Grade::Pass => "PASS",
            Grade::Merit => "PASS WITH MERIT",
            Grade::Distinction => "DISTINCTION",
        }
    }
}

/// The seconds a stop `err` metres out costs: a second for every whole `STOP_STEP`.
pub(crate) fn stop_penalty(err: f32) -> f32 {
    (err.max(0.0) / STOP_STEP + 1e-4).floor()
}

/// The time on the card: the clock, the cones, the stop.
pub(crate) fn total(clock: f32, cones: u32, err: f32) -> f32 {
    clock + cones as f32 * CONE_S + stop_penalty(err)
}

/// How far a stop was out: how far outside the box (short of it or past it, metres down the
/// straight) he came to rest at `s`, and how far he went on after his time to stop ran out.
pub(crate) fn stop_err(s: f32, late: f32) -> f32 {
    (BOX_S.0 - s).max(s - BOX_S.1).max(0.0) + late.max(0.0)
}

/// The grade of a time against the old lads' (fastest first): beat the best of them for a
/// Distinction, the middle one for a Merit; anything else is a Pass.
pub(crate) fn grade(time: f32, lads: &[f32; 3]) -> Grade {
    if time < lads[0] {
        Grade::Distinction
    } else if time < lads[1] {
        Grade::Merit
    } else {
        Grade::Pass
    }
}

/// The old lads' times, fastest first, for a scooter that goes `max` m/s flat out and `bend`
/// m/s round the course's bends: the course's best line (`Line::Clean`) through the cones at the
/// slower of `bend` and `V_TWIST`, down the straight flat out, and the stop, at each one's pace.
pub(crate) fn lads(max: f32, bend: f32) -> [f32; 3] {
    let p = path(Line::Clean);
    let exit = p.iter().position(|q| q.0 > LANE - 0.01 && q.1 < F8).unwrap_or(p.len());
    let len = |a: usize, b: usize| p[a..b].windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum::<f32>();
    let start = p.iter().position(|q| q.1 >= 0.0).unwrap_or(0);
    let finish = p.iter().position(|q| q.0 > LANE - 0.01 && q.1 <= FINISH_F).unwrap_or(p.len());
    let base = len(start, exit) / V_TWIST.min(bend).min(max) + len(exit, finish) / max + STOP_COST;
    LADS.map(|(_, k)| (base / k * 10.0).round() / 10.0)
}

/// The tightest circle the course's bends ask of a rider who keeps a little in hand, metres (it
/// is ridden round at `R8`).
const BEND_R: f32 = 2.2;

/// The fastest the scooter can go and still turn a circle of `BEND_R` at full lock, m/s, as its
/// own drive has it (asked of `sim::scooter::drive` on a scooter of nobody's, never written
/// here): its turn may widen with its pace, and the old lads' times follow.
pub(crate) fn bend_pace() -> f32 {
    let spec = CarKind::Scooter.spec();
    let mut best = 1.0f32;
    let mut v = 0.5;
    while v <= spec.max + 1e-3 {
        let mut c = Car { kind: CarKind::Scooter, hp: spec.hp, steer: 1.0, burn: -1.0, ..Default::default() };
        let (vf, _) = crate::sim::scooter::drive(&mut c, 1.0, v, 0.0, false, 1e-3);
        if c.yaw_rate > 1e-4 && vf / c.yaw_rate <= BEND_R {
            best = v;
        }
        v += 0.1;
    }
    best
}

/// Which line through the course: the best, or ploughing straight down the slalom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Line {
    Clean,
    Sloppy,
}

/// How far either side of the slalom's cones the clean line passes, metres.
const WEAVE: f32 = 1.15;

/// The line through the course, in its frame, a point every quarter metre or so: from where he
/// stands to ride it, through the start gate, the slalom (woven, or straight down it), round
/// the left post and over the top of the right one, and down the straight past the finish.
pub(crate) fn path(line: Line) -> Vec<(f32, f32)> {
    const STEP: f32 = 0.25;
    let mut p = vec![];
    let (w0, w1) = (SLALOM_F - SLALOM_GAP * 0.5, SLALOM_F + SLALOM_GAP * 7.5);
    let mut f = -START_BACK;
    while f < F8 {
        let r = match line {
            Line::Clean if f > w0 && f < w1 => WEAVE * (std::f32::consts::PI * (f - SLALOM_F) / SLALOM_GAP).cos(),
            _ => 0.0,
        };
        p.push((r, f));
        f += STEP;
    }
    // round the left post (anticlockwise from its right), and back to the middle
    let n = (2.0 * std::f32::consts::PI * R8 / STEP) as usize;
    for k in 0..n {
        let a = k as f32 / n as f32 * 2.0 * std::f32::consts::PI;
        p.push((-R8 + R8 * a.cos(), F8 + R8 * a.sin()));
    }
    // over the top of the right post (clockwise from its left) to its far side
    for k in 0..=n / 2 {
        let a = k as f32 / (n / 2) as f32 * std::f32::consts::PI;
        p.push((R8 - R8 * a.cos(), F8 + R8 * a.sin()));
    }
    // and down the straight, through the box and the finish, on a way
    let mut f = F8 - STEP;
    while f > FINISH_F - 20.0 {
        p.push((LANE, f));
        f -= STEP;
    }
    p
}

// ---- where the course is

/// Where the page's `?prof=1` lays it: the start gate's middle (x, z) and the way in (a heading):
/// the paved square among the terraces on The Front, east of The Green (about 260 m from the
/// camp), clear and hard all over (`prof camp`; the test `the_camp_spot_fits` keeps it so).
pub(crate) const CAMP: (f32, f32, f32) = (140.5, -151.7, -0.485);

/// A course laid: its frame and its cones (by the props' ids, in the order of `CONES`).
struct Laid {
    x: f32,
    z: f32,
    h: f32,
    cones: Vec<u32>,
    /// The scooter it lent him, while it is about.
    lent: Option<Mine<Car>>,
    /// The share of its line on hard ground (`hard_share`).
    hard: f32,
}

impl Laid {
    /// A point of the course's frame on the map.
    fn at(&self, r: f32, f: f32) -> (f32, f32) {
        to_map((self.x, self.z, self.h), r, f)
    }
    /// A point of the map in the course's frame.
    fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.x, z - self.z);
        let (s, c) = self.h.sin_cos();
        (-dx * c + dz * s, dx * s + dz * c)
    }
}

/// The share of a course's line on hard ground (the rest is grass, a field, the moor).
fn hard_share(at: (f32, f32, f32)) -> f32 {
    let p = path(Line::Clean);
    let n = p.iter().step_by(4).count().max(1);
    p.iter().step_by(4).filter(|&&(r, f)| {
        let (x, z) = to_map(at, r, f);
        crate::town::hard_ground(x, z)
    }).count() as f32 / n as f32
}

/// What grass leaves a scooter of its pace, as the scooter has it (`sim/scooter.rs`, `SOFT`):
/// for the old lads' times on a course laid on grass.
const GRASS: f32 = 0.6;

/// How far from him `prof set` looks for room, metres, and the share of the course's line it
/// wants on hard ground.
const SEARCH: f32 = 64.0;
const HARD: f32 = 0.9;

/// A point of a course's frame (origin and heading) on the map.
fn to_map((x, z, h): (f32, f32, f32), r: f32, f: f32) -> (f32, f32) {
    let (s, c) = h.sin_cos();
    (x + s * f - c * r, z + c * f + s * r)
}

/// How well a course fits with its start gate at (`x`, `z`) and its way in along `h`: none if
/// anything solid, a vehicle or a road's carriageway is on its line or at its cones, or the
/// ground rises or falls more than a metre and a half over it; else the share of it on hard
/// ground.
pub(crate) fn fits(s: &dyn Known, x: f32, z: f32, h: f32) -> Option<f32> {
    let mut pts: Vec<((f32, f32), f32)> = path(Line::Clean).iter().step_by(4).map(|&(r, f)| (to_map((x, z, h), r, f), 1.4)).collect();
    pts.extend(CONES.iter().map(|&(r, f)| (to_map((x, z, h), r, f), 0.8)));
    let (mut lo, mut hi, mut hard) = (f32::MAX, f32::MIN, 0);
    let net = crate::roads::net();
    for &((px, pz), room) in &pts {
        let (mut qx, mut qz) = (px, pz);
        if s.world().collide_circle(&mut qx, &mut qz, room).is_some() || s.world().inside_solid(px, pz, 0.0) {
            return None;
        }
        if s.cars().iter().any(|c| (c.x - px).hypot(c.z - pz) < room + 2.0) {
            return None;
        }
        if matches!(net.surface(px, pz).0, crate::roads::Surface::Carriageway) {
            return None;
        }
        let y = crate::world::ground_y(px, pz);
        lo = lo.min(y);
        hi = hi.max(y);
        hard += crate::town::hard_ground(px, pz) as u32;
    }
    (hi - lo < 1.5).then_some(hard as f32 / pts.len() as f32)
}

// ---- a run

/// Where a run is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Phase {
    /// No course laid.
    #[default]
    Off,
    /// Laid, the clock not started.
    Idle,
    /// The clock running.
    Run,
    /// The whistle has gone: stop!
    Stop,
    /// Through the finish: the card.
    Done,
}

impl Phase {
    fn key(self) -> &'static str {
        match self {
            Phase::Off => "off",
            Phase::Idle => "idle",
            Phase::Run => "run",
            Phase::Stop => "stop",
            Phase::Done => "done",
        }
    }
}

/// The bot that rides the course (the harness's `prof bot`): its line, where along it it has
/// got, how wide the scooter turns at full lock (learnt as it goes), and how slow it is off the
/// mark at the whistle.
struct Bot {
    line: Line,
    path: Vec<(f32, f32)>,
    /// The tightest radius the path asks at each point, metres.
    bend: Vec<f32>,
    at: usize,
    turn_r: f32,
    react: f32,
}

impl Bot {
    fn new(line: Line) -> Bot {
        let path = path(line);
        let n = path.len();
        let bend = (0..n)
            .map(|i| {
                let (a, b, c) = (path[i.saturating_sub(3)], path[i], path[(i + 3).min(n - 1)]);
                // the circle through three points
                let (ab, bc, ca) = ((b.0 - a.0).hypot(b.1 - a.1), (c.0 - b.0).hypot(c.1 - b.1), (a.0 - c.0).hypot(a.1 - c.1));
                let cross = ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs();
                if cross < 1e-5 {
                    f32::MAX
                } else {
                    ab * bc * ca / (2.0 * cross)
                }
            })
            .collect();
        Bot { line, path, bend, at: 0, turn_r: 1.5, react: if line == Line::Clean { 0.1 } else { 0.55 } }
    }

    /// Its pedals (throttle, steer: positive steer turns the way the heading grows) for the
    /// scooter at (r, f) in the course's frame, facing `yaw` from the way in, at `v` m/s.
    fn pedals(&mut self, r: f32, f: f32, yaw: f32, v: f32, max: f32) -> (f32, f32) {
        // where it is along the line: the nearest point a little way on from the last
        let end = (self.at + 60).min(self.path.len());
        let d = |i: usize| (self.path[i].0 - r).hypot(self.path[i].1 - f);
        self.at = (self.at..end).min_by(|a, b| d(*a).total_cmp(&d(*b))).unwrap_or(self.at);
        // a point some way ahead along it, and the arc to it
        let look = 1.4 + 0.3 * v.max(0.0);
        let mut k = self.at;
        while k + 1 < self.path.len() && d(k) < look {
            k += 1;
        }
        let (tr, tf) = self.path[k];
        let want = (-(tr - r)).atan2(tf - f);
        let a = wrap_angle(want - yaw);
        let bend = 2.0 * a.sin() / look.max(0.5);
        let steer = (bend * self.turn_r).clamp(-1.0, 1.0);
        // the pace the bends ahead allow, with the turn it has
        let ahead = 1.5 + 0.6 * v.max(0.0);
        let mut pace = max;
        let mut s = 0.0;
        let mut j = self.at;
        while j + 1 < self.path.len() && s < ahead {
            let need = self.bend[j];
            // (about 4 m/s^2 across, and no faster than the scooter turns that tight)
            let mut p = (4.0 * need).sqrt();
            if self.turn_r > need * 0.8 {
                p = p.min(v * 0.8);
            }
            pace = pace.min(p.max(1.0));
            s += (self.path[j + 1].0 - self.path[j].0).hypot(self.path[j + 1].1 - self.path[j].1);
            j += 1;
        }
        let th = if v < pace - 0.05 {
            1.0
        } else if v > pace + 0.4 {
            0.0
        } else {
            (0.12 + (pace - v) * 2.0).clamp(0.02, 1.0)
        };
        (th, steer)
    }

    /// What it learns of the scooter's turn from how it is turning now.
    fn learn(&mut self, c: &Car) {
        let v = c.fwd();
        if c.steer.abs() > 0.2 && v > 0.8 && c.yaw_rate.abs() > 0.05 {
            let r = (v * c.steer / c.yaw_rate).abs();
            self.turn_r += (r.clamp(0.5, 20.0) - self.turn_r) * 0.1;
        }
    }
}

/// The feature: the course, the run on it, the best time.
#[derive(Default)]
pub(crate) struct Proficiency {
    laid: Option<Laid>,
    phase: Phase,
    /// The game's time the clock started at, and the clock when it stopped.
    t0: f32,
    clock: f32,
    /// The cones charged this run (by their place in `CONES`).
    charged: Vec<usize>,
    /// Where the whistle goes this run (metres down the straight), and when it went.
    whistle_s: f32,
    whistled: Option<f32>,
    /// Where he was down the straight when his time to stop ran out.
    deadline_s: Option<f32>,
    /// The stop's judgement, metres out (none yet).
    stop: Option<f32>,
    /// The last run's time on the card, the best, its grade.
    result: f32,
    best: Option<f32>,
    grade: Option<Grade>,
    /// Runs begun (the whistle's draw).
    runs: u32,
    /// The last penalty, for the page, and how many there have been.
    pen: String,
    pen_k: u32,
    /// The page has been told it is on (and must be told when it is not).
    told: bool,
    bot: Option<Bot>,
    /// He was here in the course's frame last frame.
    was: Option<(f32, f32)>,
    /// The loose horses are being kept off it.
    clear: bool,
}

/// He has passed, at any grade (kept with the world, `sim::Parts`; saved: `pp=`).
#[derive(Default)]
struct Passed(bool);

/// Has he passed the Pavement Proficiency, at any grade, this game or a saved one?
pub(crate) fn passed(sim: &Sim) -> bool {
    sim.parts().get::<Passed>().is_some_and(|p| p.0)
}

/// The pass in a save (`app::systems::KEPT`): `pp=1`, only once he has passed.
pub(crate) const KEPT: Kept = Kept { key: "pp", save: |s| passed(s).then(|| "1".to_string()), load: |s, v| s.parts.own::<Passed>().0 = v == "1" };

/// What the first pass tells him (the HUD's toast, over the card).
pub(crate) const OPENED: &str = "CERTIFICATE ISSUED: THE PAVEMENT RACE ROUTES ARE NOW OPEN TO YOU";

/// The prompt for F at the finish.
const AGAIN: &str = "Have another go";

/// The lent scooter's colour: the council's navy.
const LENT: u32 = 0x1c2a5a;

/// Seconds since the game began, as the course keeps time.
fn now(s: &Sim) -> f32 {
    s.time
}

impl Proficiency {
    /// The scooter's top speed, m/s, as the game has it.
    fn max() -> f32 {
        CarKind::Scooter.spec().max
    }

    /// The old lads' times on the card for this course (`lads`).
    fn card(&self) -> [f32; 3] {
        let ground = self.pace() / Self::max();
        lads(self.pace(), bend_pace() * ground)
    }

    /// What the scooter does flat out over this course's ground, m/s (its top speed, less on
    /// grass): what the old lads' times are made for.
    fn pace(&self) -> f32 {
        let hard = self.laid.as_ref().map_or(1.0, |l| l.hard);
        Self::max() * (hard + (1.0 - hard) * GRASS)
    }

    /// The course laid with its start gate at (`x`, `z`), its way in along `h` (any laid before
    /// taken up).
    fn lay(&mut self, s: &mut Sim, x: f32, z: f32, h: f32) {
        self.take_up(s);
        let (mx, mz) = to_map((x, z, h), LANE * 0.5, F8 * 0.5);
        s.make_town_at(mx, mz);
        let mut laid = Laid { x, z, h, cones: vec![], lent: None, hard: hard_share((x, z, h)) };
        for &(r, f) in &CONES {
            let (px, pz) = laid.at(r, f);
            laid.cones.push(s.cued().cue(Cue::Prop(PropCue::Put { kind: PropKind::Cone, at: (px, pz), yaw: h })).id());
        }
        self.laid = Some(laid);
        self.phase = Phase::Idle;
        self.reset_run();
    }

    /// The course taken up: its cones gone, the lent scooter left where it is for the town.
    fn take_up(&mut self, s: &mut Sim) {
        if let Some(l) = self.laid.take() {
            for id in l.cones {
                s.cued().cue(Cue::Prop(PropCue::Take(id)));
            }
        }
        self.phase = Phase::Off;
        self.bot = None;
        self.reset_run();
    }

    fn reset_run(&mut self) {
        self.t0 = 0.0;
        self.clock = 0.0;
        self.charged.clear();
        self.whistled = None;
        self.deadline_s = None;
        self.stop = None;
        self.grade = None;
        self.was = None;
        self.pen.clear();
    }

    /// The cones knocked stood up again where they belong (each a new prop).
    fn stand_cones(&mut self, s: &mut Sim) {
        let Some(l) = self.laid.as_mut() else { return };
        for k in 0..CONES.len() {
            let up = s.props().iter().find(|p| p.id == l.cones[k]).is_some_and(|p| p.state == 0 && {
                let (x, z) = to_map((l.x, l.z, l.h), CONES[k].0, CONES[k].1);
                (p.x - x).hypot(p.z - z) < 0.3
            });
            if !up {
                s.cued().cue(Cue::Prop(PropCue::Take(l.cones[k])));
                let (x, z) = l.at(CONES[k].0, CONES[k].1);
                l.cones[k] = s.cued().cue(Cue::Prop(PropCue::Put { kind: PropKind::Cone, at: (x, z), yaw: l.h })).id();
            }
        }
    }

    /// Again: the cones stood up, him at the start on a scooter facing the way in (his own if
    /// he is on one, else the one lent him, else one lent now), the clock at nothing.
    fn again(&mut self, s: &mut Sim) {
        self.stand_cones(s);
        let Some(l) = self.laid.as_mut() else { return };
        let (x, z) = l.at(0.0, -START_BACK);
        let h = l.h;
        let mine = s.his_car().filter(|c| c.kind == CarKind::Scooter).map(|c| c.id);
        if let Some(id) = mine {
            s.cued().cue(Cue::Car(id, crate::sim::CarCue::Park { x, z, h }));
        } else {
            let lent = l.lent.filter(|m| s.car(m.id()).is_some_and(|c| !c.wreck && c.driver == crate::sim::Driver::None));
            let lent = match lent {
                Some(m) => {
                    s.cued().cue(Cue::Car(m.id(), crate::sim::CarCue::Park { x, z, h }));
                    m
                }
                None => s.bring_car(CarKind::Scooter, x, z, h, LENT),
            };
            l.lent = Some(lent);
            s.stand(x, z, h);
            if let Some(i) = s.car_index(lent.id()) {
                s.seat_player(i);
            }
        }
        s.look_along(h);
        self.phase = Phase::Idle;
        self.reset_run();
        if let Some(b) = self.bot.as_mut() {
            *b = Bot::new(b.line);
        }
    }

    /// The course laid where he stands, or as near as it fits: its start (where he is put, the
    /// start gate four metres ahead) where he is, else on rings 8 m apart out to `SEARCH` m,
    /// nearest first; at each, turned through twenty-four headings (his own first). It must be
    /// clear (`fits`) and on hard ground (`HARD`): on grass a scooter is too slow to knock a cone
    /// over, and the course would be walls. Him stood at its start facing in. False if it fits
    /// nowhere near.
    fn set_here(&mut self, s: &mut Sim) -> bool {
        let p = s.him();
        s.make_town_at(p.x, p.z);
        for ring in 0..=(SEARCH / 8.0) as i32 {
            let n = if ring == 0 { 1 } else { ring * 6 };
            let mut best: Option<(f32, f32, f32, f32)> = None;
            for j in 0..n {
                let a = j as f32 / n as f32 * std::f32::consts::TAU;
                let (sx, sz) = (p.x + a.sin() * ring as f32 * 8.0, p.z + a.cos() * ring as f32 * 8.0);
                for k in 0..24 {
                    let turn = (k as f32 * 0.5).ceil() * if k % 2 == 1 { 1.0 } else { -1.0 };
                    let h = p.heading + turn * std::f32::consts::TAU / 24.0;
                    let (x, z) = to_map((sx, sz, h), 0.0, START_BACK);
                    if let Some(fit) = fits(&*s, x, z, h).filter(|f| *f >= HARD) {
                        if best.is_none_or(|b| fit > b.3 + 0.02) {
                            best = Some((sx, sz, h, fit));
                        }
                    }
                }
            }
            if let Some((sx, sz, h, _)) = best {
                let (x, z) = to_map((sx, sz, h), 0.0, START_BACK);
                self.lay(s, x, z, h);
                s.stand(sx, sz, h);
                s.look_along(h);
                return true;
            }
        }
        false
    }

    /// The scooter lent at the start, for him to get on (`prof camp`), unless one is there.
    fn lend(&mut self, s: &mut Sim) {
        let Some(l) = self.laid.as_mut() else { return };
        if l.lent.is_some_and(|m| s.car(m.id()).is_some()) {
            return;
        }
        let (x, z) = l.at(-1.2, -START_BACK);
        l.lent = Some(s.bring_car(CarKind::Scooter, x, z, l.h, LENT));
    }

    /// Where he is in the course's frame, and the scooter he is on.
    fn where_he_is(&self, s: &Sim) -> Option<(f32, f32)> {
        let l = self.laid.as_ref()?;
        let p = s.him();
        Some(l.local(p.x, p.z))
    }

    fn on_scooter(s: &Sim) -> bool {
        s.his_car().is_some_and(|c| c.kind == CarKind::Scooter)
    }

    /// His keys, before he is stepped: F at the finish is another go; the bot's pedals.
    fn keys(&mut self, s: &mut Sim, inp: &mut Input) {
        if self.laid.is_none() {
            return;
        }
        if inp.use_pressed && self.phase == Phase::Done {
            if let Some((r, f)) = self.where_he_is(s) {
                if (r - LANE).hypot(f - FINISH_F) < 16.0 {
                    inp.use_pressed = false;
                    self.again(s);
                    return;
                }
            }
        }
        let (Some(l), Some(bot)) = (self.laid.as_ref(), self.bot.as_mut()) else { return };
        let Some(c) = s.his_car().filter(|c| c.kind == CarKind::Scooter) else { return };
        bot.learn(c);
        let (r, f) = l.local(c.x, c.z);
        let yaw = wrap_angle(c.h - l.h);
        let (mut th, steer) = bot.pedals(r, f, yaw, c.fwd(), Self::max());
        let t = now(s);
        // at the whistle (once it has reacted) it lets go and waits to be judged; through the
        // finish it pulls up
        if self.phase == Phase::Stop && self.whistled.is_some_and(|w| t - w >= bot.react) || self.phase == Phase::Done {
            th = 0.0;
        }
        inp.fwd = th;
        inp.strafe = -steer;
    }

    /// Every frame.
    fn tick(&mut self, s: &mut Sim, story_on: bool) {
        let Some(l) = self.laid.as_ref() else { return };
        let (lx, lz, lh) = (l.x, l.z, l.h);
        let running = matches!(self.phase, Phase::Run | Phase::Stop);
        // a scene stops a run; so does getting off, or going down
        if running && (story_on || s.him().dead || !Self::on_scooter(s)) {
            self.phase = Phase::Idle;
            self.reset_run();
            self.keep_clear(s, false, story_on);
            return;
        }
        let Some((r, f)) = self.where_he_is(s) else { return };
        let was = self.was.replace((r, f));
        let t = now(s);
        match self.phase {
            Phase::Off => {}
            Phase::Idle | Phase::Done => {
                // through the start gate on a scooter: the clock starts
                let through = was.is_some_and(|(_, wf)| wf < 0.0 && f >= 0.0) && r.abs() < GATE + 0.4;
                if through && Self::on_scooter(s) && !story_on {
                    self.stand_cones(s);
                    self.reset_run();
                    self.was = Some((r, f));
                    self.phase = Phase::Run;
                    self.t0 = t;
                    self.runs += 1;
                    let u = (hash(self.runs as i32, 77, 5011) % 10_000) as f32 / 10_000.0;
                    let mid = (BOX_S.0 + BOX_S.1) * 0.5;
                    self.whistle_s = mid - FAIR_STOP * self.pace() + (u * 2.0 - 1.0) * WHISTLE_SPREAD;
                    s.show(Fx::Sound { name: "click", vol: 1.0 });
                }
            }
            Phase::Run | Phase::Stop => {
                self.clock = t - self.t0;
                self.charge_cones(s);
                let on_lane = (r - LANE).abs() < 3.0 && f < F8;
                let down = F8 - f;
                if self.phase == Phase::Run && self.whistled.is_none() && on_lane && down >= self.whistle_s {
                    self.phase = Phase::Stop;
                    self.whistled = Some(t);
                    s.show(Fx::Sound { name: "beep", vol: 1.4 });
                }
                if let (Phase::Stop, Some(w)) = (self.phase, self.whistled) {
                    if self.deadline_s.is_none() && t - w >= STOP_IN {
                        self.deadline_s = Some(down);
                    }
                    let v = s.his_car().map_or(0.0, |c| c.speed());
                    if v < REST || down > BOX_S.1 + OVERRUN {
                        let late = self.deadline_s.map_or(0.0, |d| down - d);
                        let err = stop_err(down, late);
                        self.stop = Some(err);
                        self.phase = Phase::Run;
                        let p = stop_penalty(err);
                        if p > 0.0 {
                            self.penalty(format!("+{p:.0} s  STOP {err:.1} m OUT"));
                        } else {
                            self.penalty("STOPPED IN THE BOX".into());
                        }
                    }
                }
                // through the finish, once stopped: the clock stops
                let through = was.is_some_and(|(_, wf)| wf > FINISH_F && f <= FINISH_F) && (r - LANE).abs() < GATE + 0.4;
                if through && self.stop.is_some() {
                    self.finish(s);
                }
            }
        }
        // at the finish, F is another go (`keys`): the prompt says so, over the scooter's own
        if self.phase == Phase::Done && (r - LANE).hypot(f - FINISH_F) < 16.0 {
            s.cued().cue(Cue::Prompt(AGAIN));
        }
        let on = matches!(self.phase, Phase::Run | Phase::Stop);
        if on {
            let (mx, mz) = to_map((lx, lz, lh), LANE * 0.5, F8 * 0.5);
            s.cued().cue(Cue::Town(TownCue::KeepClear(vec![(mx, mz, F8 * 0.5 + 8.0)])));
            self.clear = true;
        } else {
            self.keep_clear(s, false, story_on);
        }
    }

    /// The loose horses no longer kept off it (if it was this that kept them, and no scene has
    /// taken the keeping over).
    fn keep_clear(&mut self, s: &mut Sim, _on: bool, story_on: bool) {
        if std::mem::take(&mut self.clear) && !story_on {
            s.cued().cue(Cue::Town(TownCue::KeepClear(vec![])));
        }
    }

    /// Cones knocked since last looked: each charged once.
    fn charge_cones(&mut self, s: &mut Sim) {
        let Some(l) = self.laid.as_ref() else { return };
        let down: Vec<usize> = (0..CONES.len()).filter(|k| !self.charged.contains(k) && s.props().iter().find(|p| p.id == l.cones[*k]).is_none_or(|p| p.state != 0)).collect();
        for k in down {
            self.charged.push(k);
            self.penalty(format!("+{CONE_S:.0} s  CONE"));
        }
    }

    fn penalty(&mut self, text: String) {
        self.pen = text;
        self.pen_k += 1;
    }

    /// Through the finish: the time on the card, the best, the grade.
    fn finish(&mut self, s: &mut Sim) {
        self.phase = Phase::Done;
        let time = total(self.clock, self.charged.len() as u32, self.stop.unwrap_or(0.0));
        self.result = time;
        self.best = Some(self.best.map_or(time, |b| b.min(time)));
        let g = grade(time, &self.card());
        self.grade = Some(g);
        s.show(Fx::Sound { name: "click", vol: 1.0 });
        s.show(Fx::Sound { name: if g == Grade::Distinction { "discover" } else { "coin" }, vol: 0.9 });
        // (any grade is a pass: the first is kept, saved soon, and opens the races)
        if !passed(s) {
            s.parts.own::<Passed>().0 = true;
            s.progress.stale();
            s.show(Fx::Toast(OPENED.into()));
        }
    }

    /// The time shown: the clock and what has been charged so far, or the card's.
    fn shown_time(&self) -> f32 {
        match self.phase {
            Phase::Done => self.result,
            Phase::Run | Phase::Stop => total(self.clock, self.charged.len() as u32, self.stop.unwrap_or(0.0)),
            _ => 0.0,
        }
    }

    fn panel(&mut self, s: &Sim, page: &mut Page) {
        if self.laid.is_none() {
            if std::mem::take(&mut self.told) {
                page.panel("prof").raw("on", "false");
            }
            return;
        }
        self.told = true;
        let t = now(s);
        let whistle = self.phase == Phase::Stop && self.whistled.is_some_and(|w| t - w < STOP_IN + 0.6);
        let lads = self.card();
        let lads_json = format!("[{}]", LADS.iter().zip(lads).map(|((n, _), t)| format!("[\"{n}\",{t:.1}]")).collect::<Vec<_>>().join(","));
        let cones = self.charged.len();
        let sub = match self.phase {
            Phase::Done => {
                let stop = self.stop.map_or(0.0, stop_penalty);
                format!("CLOCK {:.1} s  +  CONES {} x {CONE_S:.0} s  +  STOP {stop:.0} s", self.clock, cones)
            }
            _ => String::new(),
        };
        let near_start = self.where_he_is(s).is_some_and(|(r, f)| r.hypot(f + START_BACK) < 25.0);
        page.panel("prof")
            .raw("on", "true")
            .str("ph", self.phase.key())
            .str("time", &format!("{:.1}", self.shown_time()))
            .raw("cones", &cones.to_string())
            .str("pen", &self.pen)
            .raw("pen_k", &self.pen_k.to_string())
            .raw("whistle", if whistle { "true" } else { "false" })
            .str("grade", self.grade.map_or("", |g| g.card()))
            .str("sub", &sub)
            .str("best", &self.best.map_or(String::new(), |b| format!("{b:.1}")))
            .raw("lads", &lads_json)
            .raw("hint", if self.phase == Phase::Idle && near_start { "true" } else { "false" });
    }
}

impl Feature for Proficiency {
    fn name(&self) -> &'static str {
        "prof"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["prof"]
    }

    /// `prof set`: the course laid where he stands, or as near as it fits on hard ground
    /// (`set_here`), him at its start facing in; `prof camp`: laid at `CAMP` with a scooter lent
    /// at its start, and him stood by it (not while a scene has him); `prof reset`: again from the start (as F at the finish);
    /// `prof bot clean|sloppy|off`: his scooter ridden round the course's line (or straight
    /// down the slalom, slow at the whistle), or not; `prof off`: taken up.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let story_on = cx.story().active();
        let s = &mut *cx.sim;
        match args.first().copied() {
            Some("set") => {
                if !self.set_here(s) {
                    crate::js::error("prof set: no clear hard ground for the course within 64 m of him");
                }
            }
            Some("camp") => {
                let (x, z, h) = CAMP;
                self.lay(s, x, z, h);
                self.lend(s);
                // (by it, unless a scene has him: then it waits for him on The Front)
                if story_on {
                    s.show(Fx::Toast("A CONE COURSE IS LAID ON THE FRONT".into()));
                } else {
                    let (sx, sz) = to_map(CAMP, 1.0, -START_BACK - 3.0);
                    s.stand(sx, sz, h);
                    s.look_along(h);
                }
            }
            Some("reset") => self.again(s),
            Some("bot") => {
                self.bot = match args.get(1).copied() {
                    Some("clean") => Some(Bot::new(Line::Clean)),
                    Some("sloppy") => Some(Bot::new(Line::Sloppy)),
                    _ => None,
                }
            }
            Some("off") => {
                let on = matches!(self.phase, Phase::Run | Phase::Stop);
                self.take_up(s);
                if on || self.clear {
                    self.clear = true;
                    self.keep_clear(s, false, story_on);
                }
            }
            _ => crate::js::error("prof: set | camp | reset | bot clean|sloppy|off | off"),
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["prof", "prof_time", "prof_cones", "prof_stop_err", "prof_best", "prof_grade"]
    }

    fn snapshot(&self, _sim: &Sim, _story: &dyn StoryView) -> String {
        format!(
            ",\"prof\":\"{}\",\"prof_time\":{:.2},\"prof_cones\":{},\"prof_stop_err\":{:.2},\"prof_best\":{:.2},\"prof_grade\":\"{}\"",
            self.phase.key(),
            self.shown_time(),
            self.charged.len(),
            self.stop.unwrap_or(-1.0),
            self.best.unwrap_or(0.0),
            self.grade.map_or("", |g| g.key())
        )
    }

    fn input(&mut self, cx: &mut Cx, inp: &mut Input) {
        self.keys(cx.sim, inp);
    }

    fn after_story(&mut self, cx: &mut Cx) {
        let on = cx.story().active();
        self.tick(cx.sim, on);
    }

    fn hud(&mut self, cx: &mut Cx, page: &mut Page) {
        self.panel(cx.sim, page);
    }
}

/// A run's end as `tick` comes to it, at a time the card grades `g` (stopped in the box), for
/// the tests here and other features' (the races').
#[cfg(test)]
pub(crate) fn finish_at(p: &mut Proficiency, s: &mut Sim, g: Grade) {
    let lads = p.card();
    p.clock = match g {
        Grade::Distinction => lads[0] - 1.0,
        Grade::Merit => lads[1] - 0.5,
        Grade::Pass => lads[2] + 60.0,
    };
    p.stop = Some(0.0);
    p.finish(s);
    assert_eq!(p.grade, Some(g), "a time of {} against {lads:?}", p.clock);
}

#[cfg(test)]
mod tests;
