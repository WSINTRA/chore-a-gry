//! Animals that are not vehicles: cobs tethered on greens and loose in pastures, sheep grazing
//! the pastures and the moor, and the coursing on the fields (a running dog slipped after a hare,
//! which always gets away). The simulation moves them; render.rs gives them legs.
use crate::sim::{horse_gait, horse_stride, BoardStage, Driver, Event, HorseCue, Known, Phase, Reply, Sim, Step, Stood};
use crate::world::*;
use std::f32::consts::PI;
use crate::math::{Rng, hash, wrap_angle};

/// Where the three men stand at a coursing field (`world::COURSE_MEN`).
pub use crate::world::COURSE_MEN;

/// How near the middle of a horse has to be to hay to eat from it, head down; and how far off
/// its tether's spot a tethered one can get to reach it.
const FEED_REACH: f32 = 1.75;
const FEED_TETHER: f32 = 1.6;

pub struct Horse {
    pub(crate) id: u32,
    pub(crate) cell: (i32, i32),
    pub(crate) spot: HorseSpot,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) h: f32,
    pub(crate) speed: f32,
    /// Stride count, as for a horse in harness (`sim::horse_stride`).
    pub(crate) stride: f32,
    /// Head up and looking: somebody is close.
    pub(crate) alert: bool,
    /// Not there at the moment (the player's cob while it has been chored).
    pub(crate) away: bool,
    /// STORY HOOK: being led off its tether to here at a walk (`lead` in a scene), where it is
    /// shut in: away from then on (`Animals::lead_horse`); into a horsebox, it stands in its
    /// stall (`boxed`).
    pub(crate) led: Option<(f32, f32)>,
    /// The way it is led, a point at a time, each with the pace to walk to it at, m/s: up a
    /// horsebox's ramp, or down it (`sim::horsebox::load_way`, `unload_way`); else straight there.
    way: Vec<(f32, f32, f32)>,
    /// The horsebox it is being led into, and the stall (`sim::horsebox::STALLS`).
    into: Option<(u32, usize)>,
    /// STORY HOOK: in a horsebox's stall, going where it goes (until it is led out, or the box
    /// is gone: then it is away).
    pub(crate) boxed: Option<(u32, usize)>,
    /// Led down out of a horsebox: it stands where it is led to (until nobody sees it).
    out: bool,
    /// STORY HOOK: hay put down by it (`act setdown`): it goes to it as far as its tether lets
    /// it, and eats, head down, until the bale is gone.
    pub(crate) feed: Option<(f32, f32)>,
    /// Seconds left grazing where it stands.
    t: f32,
    tx: f32,
    tz: f32,
    going: bool,
    hurry: bool,
}

impl Horse {
    /// Led, or in a horsebox: kept whatever its tile does (`update_animals`).
    fn with_box(&self) -> bool {
        self.led.is_some() || self.boxed.is_some()
    }
}

/// A sheep in a little flock. She grazes where she stands, now and then walks a few steps on to
/// fresh grass, lifts her head to look at anybody coming, and trots off from anybody (or any
/// motor) that comes close; never off her own grass (`town::graze_ok`: her field, inside its
/// hedges and walls, off the roads and any paving), and not far from where she was put down.
pub struct Sheep {
    pub(crate) id: u32,
    pub(crate) cell: (i32, i32),
    pub(crate) spot: SheepSpot,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) h: f32,
    pub(crate) speed: f32,
    /// Stride count (`SHEEP_STRIDE` of ground a stride).
    pub(crate) stride: f32,
    /// Head up and watching: somebody is about.
    pub(crate) alert: bool,
    /// Seconds left grazing where she stands.
    t: f32,
    tx: f32,
    tz: f32,
    going: bool,
    hurry: bool,
    /// Her own dice, so that the sheep take nothing from the rest of the simulation's.
    rng: Rng,
}

/// Ground a sheep's stride covers at a walk, metres (a little longer at a trot).
pub(crate) const SHEEP_STRIDE: f32 = 0.75;
/// How far a sheep strays from where she was put down, metres.
const SHEEP_ROAM: f32 = 14.0;

impl Sheep {
    /// Whether she may walk straight from where she stands to (`x`, `z`): every metre and a half
    /// of the way on her own grass.
    fn path_ok(&self, x: f32, z: f32) -> bool {
        let d = (x - self.x).hypot(z - self.z);
        let n = (d / 1.5).ceil().max(1.0) as usize;
        (1..=n).all(|k| {
            let t = k as f32 / n as f32;
            crate::town::graze_ok([self.x + (x - self.x) * t, self.z + (z - self.z) * t], self.spot.field, self.spot.moor, crate::town::GRAZE_CLEAR)
        })
    }

    /// Sets her off for the first of the points `to` she may walk to; false if none.
    fn walk_to(&mut self, to: impl IntoIterator<Item = (f32, f32)>, hurry: bool) -> bool {
        for (x, z) in to {
            if self.path_ok(x, z) {
                self.tx = x;
                self.tz = z;
                self.going = true;
                self.hurry = hurry;
                return true;
            }
        }
        false
    }

    /// Harness (`sheep walk`): off a few metres on to fresh grass now, whichever way she can.
    pub(crate) fn amble(&mut self) -> bool {
        let (x, z, h) = (self.x, self.z, self.h);
        self.walk_to((0..12).map(|k| {
            let a = h + [0.0, 0.6, -0.6, 1.2, -1.2, 1.8, -1.8, 2.4, -2.4, PI, 0.3, -0.3][k];
            let r = if k < 10 { 6.0 } else { 3.5 };
            (x + a.sin() * r, z + a.cos() * r)
        }), false)
    }
}

/// Something that runs: the dog or the hare.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Runner {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) h: f32,
    pub(crate) speed: f32,
    /// Stride count; the fraction is the place in the gallop.
    pub(crate) stride: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CoursePhase {
    /// The dog stands on the slip.
    Wait,
    /// A hare is up and away; the dog is held until she has her law.
    Law,
    /// Slipped: the course itself.
    Run,
    /// The hare is through the far hedge; the dog casts about where she went.
    Check,
    /// Trotting back to the men.
    Back,
}

impl CoursePhase {
    pub fn key(self) -> &'static str {
        match self {
            CoursePhase::Wait => "wait",
            CoursePhase::Law => "law",
            CoursePhase::Run => "run",
            CoursePhase::Check => "check",
            CoursePhase::Back => "back",
        }
    }
}

pub struct Course {
    pub(crate) id: u32,
    pub(crate) cell: (i32, i32),
    pub(crate) spot: CourseSpot,
    pub(crate) phase: CoursePhase,
    pub(crate) t: f32,
    pub(crate) dog: Runner,
    pub(crate) hare: Runner,
    /// The hare is in the field (she is out of sight in the hedge otherwise).
    pub(crate) hare_out: bool,
    /// The hare's line, in the field's own frame: (metres up the field, metres to the right).
    path: Vec<(f32, f32)>,
    wp: usize,
    /// Courses run since the field was loaded.
    pub(crate) runs: u32,
    /// Closest the dog got to the hare in the last course, metres.
    pub(crate) closest: f32,
}

const HARE_SPEED: f32 = 12.5;
const DOG_SPEED: f32 = 16.5;
/// Strides of ground a gallop covers: the dog's double-suspension stride and the hare's bound.
pub const DOG_STRIDE: f32 = 4.2;
pub(crate) const HARE_STRIDE: f32 = 2.1;

fn turn_to(h: f32, want: f32, max: f32) -> f32 {
    h + wrap_angle(want - h).clamp(-max, max)
}

impl Course {
    /// A point of the field's frame in the world.
    pub fn world(&self, along: f32, right: f32) -> (f32, f32) {
        let (s, c) = (self.spot.yaw.sin(), self.spot.yaw.cos());
        (self.spot.x + along * s - right * c, self.spot.z + along * c + right * s)
    }
    fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (s, c) = (self.spot.yaw.sin(), self.spot.yaw.cos());
        let (dx, dz) = (x - self.spot.x, z - self.spot.z);
        (dx * s + dz * c, -dx * c + dz * s)
    }
    /// Where the men stand: (x, z, heading).
    pub fn men(&self) -> [(f32, f32, f32); 3] {
        let mut out = [(0.0, 0.0, 0.0); 3];
        for (k, (r, b)) in COURSE_MEN.iter().enumerate() {
            let (x, z) = self.world(-b, *r);
            // they watch the dog while it is out, and the far hedge otherwise
            let look = if self.phase == CoursePhase::Wait { self.spot.yaw + (k as f32 - 1.0) * 0.25 } else { (self.dog.x - x).atan2(self.dog.z - z) };
            out[k] = (x, z, look);
        }
        out
    }
    fn new(id: u32, cell: (i32, i32), spot: CourseSpot) -> Course {
        let dog = Runner { x: spot.x, z: spot.z, h: spot.yaw, ..Default::default() };
        Course { id, cell, spot, phase: CoursePhase::Wait, t: 5.0 + (id % 7) as f32, dog, hare: Runner::default(), hare_out: false, path: vec![], wp: 0, runs: 0, closest: 99.0 }
    }
    /// Starts a course now if the dog is on the slip.
    pub fn start(&mut self) {
        if self.phase == CoursePhase::Wait {
            self.t = 0.0;
        }
    }
    fn step(&mut self, rng: &mut Rng, dt: f32) {
        let sp = self.spot;
        match self.phase {
            CoursePhase::Wait => {
                self.t -= dt;
                self.dog.speed = 0.0;
                self.dog.h = turn_to(self.dog.h, sp.yaw, 3.0 * dt);
                if self.t <= 0.0 {
                    // a hare breaks from the side hedge a little way up, crosses in front of the
                    // dog and makes for the far hedge, jinking as she goes
                    let side = rng.sign();
                    let j = |rng: &mut Rng| rng.range(-2.0, 2.0);
                    let l = sp.len;
                    self.path = vec![
                        (4.0, side * sp.half),
                        (12.0, side * 4.0 + j(rng)),
                        (l * 0.42, -side * 7.0 + j(rng)),
                        (l * 0.58, side * 8.0 + j(rng)),
                        (l * 0.76, -side * 4.0 + j(rng)),
                        (l + 2.5, side * 2.0 + j(rng)),
                    ];
                    let (x, z) = self.world(self.path[0].0, self.path[0].1);
                    let (nx, nz) = self.world(self.path[1].0, self.path[1].1);
                    self.hare = Runner { x, z, h: (nx - x).atan2(nz - z), speed: HARE_SPEED * 0.8, stride: 0.0 };
                    self.hare_out = true;
                    self.wp = 1;
                    self.phase = CoursePhase::Law;
                    self.closest = 99.0;
                }
            }
            CoursePhase::Law | CoursePhase::Run => {
                // the hare
                let (tx, tz) = self.world(self.path[self.wp].0, self.path[self.wp].1);
                let want = (tx - self.hare.x).atan2(tz - self.hare.z);
                let err = wrap_angle(want - self.hare.h);
                self.hare.h = turn_to(self.hare.h, want, 9.0 * dt);
                // she checks as she jinks and is away again
                let top = HARE_SPEED * (1.0 - 0.4 * (err.abs() / 1.2).min(1.0));
                self.hare.speed += (top - self.hare.speed).clamp(-30.0 * dt, 16.0 * dt);
                self.hare.x += self.hare.h.sin() * self.hare.speed * dt;
                self.hare.z += self.hare.h.cos() * self.hare.speed * dt;
                self.hare.stride += self.hare.speed * dt / HARE_STRIDE;
                if (tx - self.hare.x).hypot(tz - self.hare.z) < 1.2 {
                    self.wp += 1;
                }
                let gone = self.wp >= self.path.len();
                if self.phase == CoursePhase::Law {
                    // the dog strains on the slip, watching her
                    self.dog.h = turn_to(self.dog.h, (self.hare.x - self.dog.x).atan2(self.hare.z - self.dog.z), 4.0 * dt);
                    if self.wp >= 2 {
                        self.phase = CoursePhase::Run;
                    }
                } else {
                    let d = (self.hare.x - self.dog.x).hypot(self.hare.z - self.dog.z);
                    self.closest = self.closest.min(d);
                    let want = (self.hare.x - self.dog.x).atan2(self.hare.z - self.dog.z);
                    let err = wrap_angle(want - self.dog.h);
                    // faster than the hare in a straight line but nothing like as handy: it runs
                    // wide at every turn, and she always has a length or two in hand
                    self.dog.h = turn_to(self.dog.h, want, (2.6 + 1.2 * (1.0 - self.dog.speed / DOG_SPEED)) * dt);
                    let mut top = DOG_SPEED * (1.0 - 0.3 * (err.abs() / 1.0).min(1.0));
                    if d < 2.4 {
                        top = top.min(self.hare.speed - 1.0 + (d - 1.6).max(0.0) * 4.0);
                    }
                    self.dog.speed += (top - self.dog.speed).clamp(-22.0 * dt, 10.0 * dt);
                    self.dog.speed = self.dog.speed.max(0.0);
                    // and if she doubles back under its nose it checks rather than strikes
                    if d < 1.5 && d > 1e-3 {
                        self.dog.speed = self.dog.speed.min(self.hare.speed * 0.6);
                        self.dog.x = self.hare.x - (self.hare.x - self.dog.x) / d * 1.5;
                        self.dog.z = self.hare.z - (self.hare.z - self.dog.z) / d * 1.5;
                    }
                }
                if gone {
                    self.hare_out = false;
                    self.hare.speed = 0.0;
                    self.phase = CoursePhase::Check;
                    self.t = 3.2;
                    self.runs += 1;
                }
            }
            CoursePhase::Check => {
                // pull up at the hedge and nose about where she went through
                self.t -= dt;
                let (tx, tz) = self.world(sp.len - 1.6, self.path.last().map_or(0.0, |p| p.1));
                let d = (tx - self.dog.x).hypot(tz - self.dog.z);
                let want = (tx - self.dog.x).atan2(tz - self.dog.z);
                if d > 0.5 {
                    self.dog.h = turn_to(self.dog.h, want, 3.5 * dt);
                }
                let top = (d * 2.2).min(DOG_SPEED) * if d > 0.5 { 1.0 } else { 0.0 };
                self.dog.speed += (top - self.dog.speed).clamp(-26.0 * dt, 8.0 * dt);
                self.dog.speed = self.dog.speed.max(0.0);
                if self.t <= 0.0 && self.dog.speed < 1.0 {
                    self.phase = CoursePhase::Back;
                }
            }
            CoursePhase::Back => {
                let d = (sp.x - self.dog.x).hypot(sp.z - self.dog.z);
                let want = (sp.x - self.dog.x).atan2(sp.z - self.dog.z);
                self.dog.h = turn_to(self.dog.h, want, 3.0 * dt);
                let top = if d > 4.0 { 4.6 } else { 0.6 + d * 0.9 };
                self.dog.speed += (top - self.dog.speed).clamp(-8.0 * dt, 4.0 * dt);
                if d < 0.35 {
                    self.dog.speed = 0.0;
                    self.dog.x = sp.x;
                    self.dog.z = sp.z;
                    self.phase = CoursePhase::Wait;
                    self.t = 12.0 + rng.range(0.0, 10.0);
                }
            }
        }
        if self.phase != CoursePhase::Wait && self.phase != CoursePhase::Law {
            self.dog.x += self.dog.h.sin() * self.dog.speed * dt;
            self.dog.z += self.dog.h.cos() * self.dog.speed * dt;
            // the gallop's stride shortens to a trot's as the dog slows
            let stride = 1.1 + (DOG_STRIDE - 1.1) * ((self.dog.speed - 4.0) / 8.0).clamp(0.0, 1.0);
            self.dog.stride += self.dog.speed * dt / stride;
            // never through the hedges
            let (a, r) = self.local(self.dog.x, self.dog.z);
            let (a2, r2) = (a.clamp(-2.0, sp.len - 0.8), r.clamp(-sp.half, sp.half));
            if a2 != a || r2 != r {
                let (x, z) = self.world(a2, r2);
                self.dog.x = x;
                self.dog.z = z;
            }
        }
    }
}

/// Whether one of The Green's own horses is to be away (`Some`), by the story's (cob, mare);
/// `None` for any other horse.
fn green_gone(h: &Horse, (cob, mare): (bool, bool)) -> Option<bool> {
    if h.spot.home {
        Some(cob)
    } else if h.spot.mare {
        Some(mare)
    } else {
        None
    }
}

/// What a scene asks of the horses (`sim::HorseCue`: the simulation hands it on,
/// `app::systems`).
pub(crate) fn cue(s: &mut Sim, c: HorseCue) -> Reply {
    match c {
        HorseCue::Away { cob, mare } => {
            let a = mine(s);
            (a.cob_away, a.mare_away) = (cob, mare);
        }
        HorseCue::Settle => with(s, |a, s| a.settle_cob(s)),
        HorseCue::Lead { horse, to } => return Reply::Yes(with(s, |a, s| a.lead_horse(s, horse, to.0, to.1))),
        HorseCue::Feed(x, z) => mine(s).feed_horses(x, z),
    }
    Reply::Done
}

/// The animals' system in the step (`app::systems::STEPS`).
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Animals, |s, _, dt| with(s, |a, s| a.update_animals(s, dt)))];
/// Where the horses and the sheep stand (`app::systems::STOOD`): watched for coming and going
/// in view, each by its name; no driver waits for one.
pub(crate) const HORSES: Stood = Stood {
    kind: "horse",
    halts: false,
    each: |s, each| {
        for h in of(s).horses.iter().filter(|h| !h.away) {
            each(h.id, h.x, h.z);
        }
    },
};
pub(crate) const SHEEP: Stood = Stood {
    kind: "sheep",
    halts: false,
    each: |s, each| {
        for q in &of(s).sheep {
            each(q.id, q.x, q.z);
        }
    },
};

/// The animals about: this file's own, kept with the world for it (`sim::Parts`).
#[derive(Default)]
pub struct Animals {
    pub(crate) horses: Vec<Horse>,
    pub(crate) sheep: Vec<Sheep>,
    pub(crate) courses: Vec<Course>,
    /// STORY HOOK: the story has the cob away from his tether (`story::Director`, flag `cob.gone`).
    pub(crate) cob_away: bool,
    /// STORY HOOK: the story has Maureen's mare away from her tether on The Green (`mare.gone`).
    pub(crate) mare_away: bool,
}

/// To read (no tile has come in yet: none).
pub(crate) fn of(s: &dyn Known) -> &Animals {
    static EMPTY: std::sync::OnceLock<Animals> = std::sync::OnceLock::new();
    s.parts().get::<Animals>().unwrap_or_else(|| EMPTY.get_or_init(Animals::default))
}

/// To change one of them where it stands: this file's, the harness's commands' and the tests'.
pub(crate) fn mine(s: &mut Sim) -> &mut Animals {
    s.parts.own()
}

/// Taken out for as long as `f` works on them beside the simulation, and put back.
pub(crate) fn with<R>(s: &mut Sim, f: impl FnOnce(&mut Animals, &mut Sim) -> R) -> R {
    let mut a = s.parts.lend::<Animals>();
    let r = f(&mut a, s);
    s.parts.back(a);
    r
}

/// What the simulation says that the animals go by (`app::systems::HEARS`): a tile of the map
/// has come in, with what lives on it.
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    if let Event::Fresh(k) = *ev {
        with(s, |a, s| a.animals_absorb(s, k));
    }
}

impl Animals {
    /// Brings the animals of freshly generated cells to life (and lets go of those whose cells
    /// have been dropped).
    /// A horse stood still where it is put, of this coat and these markings (the harness's
    /// `cobs`), belonging to the cell it stands in.
    pub(crate) fn spawn_horse(&mut self, sim: &mut Sim, x: f32, z: f32, yaw: f32, coat: u8, marks: crate::coats::Marks) -> u32 {
        let id = sim.id();
        let spot = crate::world::HorseSpot { x, z, yaw, coat, marks, scale: 1.0, roam: 0.0, home: false, mare: false };
        let cell = crate::grid::cell_of(x, z);
        self.horses.push(Horse { id, cell, spot, x, z, h: yaw, speed: 0.0, stride: 0.0, alert: false, away: false, led: None, way: vec![], into: None, boxed: None, out: false, feed: None, t: 1e6, tx: x, tz: z, going: false, hurry: false });
        id
    }

    pub(crate) fn animals_absorb(&mut self, sim: &mut Sim, k: (i32, i32)) {
        let Some(c) = sim.world().cells.get(&k) else { return };
        let (horses, courses, sheep) = (c.horses.clone(), c.coursing.clone(), c.sheep.clone());
        self.horses.retain(|h| h.cell != k || h.with_box());
        self.courses.retain(|c| c.cell != k);
        self.sheep.retain(|s| s.cell != k);
        for (i, spot) in sheep.into_iter().enumerate() {
            // (an id of their own, from the cell and her place in it, so that a flock coming
            // and going takes no numbers from the people and the traffic)
            let id = hash(k.0 * 4096 + i as i32, k.1, 418) | 0x8000_0000;
            let t = 1.0 + (id % 13) as f32;
            self.sheep.push(Sheep { id, cell: k, spot, x: spot.x, z: spot.z, h: spot.yaw, speed: 0.0, stride: 0.0, alert: false, t, tx: spot.x, tz: spot.z, going: false, hurry: false, rng: Rng(hash(spot.x as i32, spot.z as i32, 417) | 1) });
        }
        for spot in horses {
            // (not again while it is led or boxed: `with_box`)
            if self.horses.iter().any(|h| h.cell == k && h.with_box() && h.spot.x == spot.x && h.spot.z == spot.z) {
                continue;
            }
            let id = sim.id();
            let t = 3.0 + (id % 11) as f32;
            self.horses.push(Horse { id, cell: k, spot, x: spot.x, z: spot.z, h: spot.yaw, speed: 0.0, stride: 0.0, alert: false, away: false, led: None, way: vec![], into: None, boxed: None, out: false, feed: None, t, tx: spot.x, tz: spot.z, going: false, hurry: false });
        }
        for spot in courses {
            let id = sim.id();
            self.courses.push(Course::new(id, k, spot));
        }
    }

    /// STORY HOOK: hay put down at (`x`, `z`) (`act setdown`): the horses near it, tethered or
    /// loose, go to it and eat.
    pub(crate) fn feed_horses(&mut self, x: f32, z: f32) {
        for h in self.horses.iter_mut().filter(|h| !h.away && h.led.is_none() && h.boxed.is_none() && (h.x - x).hypot(h.z - z) < 5.0) {
            h.feed = Some((x, z));
            h.going = false;
        }
    }

    pub(crate) fn update_animals(&mut self, sim: &mut Sim, dt: f32) {
        let cells = &sim.world().cells;
        // (one led or boxed is kept, its cell gone or not: it goes with the horsebox)
        self.horses.retain(|h| cells.contains_key(&h.cell) || h.with_box());
        self.sheep.retain(|s| cells.contains_key(&s.cell));
        self.courses.retain(|c| cells.contains_key(&c.cell));
        self.tether_boxes(sim);
        let (px, pz) = (sim.him().x, sim.him().z);
        self.update_horses(sim, dt);
        self.update_sheep(sim, dt);
        let rng = &mut sim.rngs.animals;
        for c in self.courses.iter_mut() {
            // nothing happens until somebody is near enough to see it
            if (c.spot.x - px).hypot(c.spot.z - pz) < 260.0 || c.phase != CoursePhase::Wait {
                c.step(rng, dt);
            }
        }
    }

    /// The horses: off and back on their tethers unseen, led, fed, roaming, and kept clear of
    /// each other and the player.
    fn update_horses(&mut self, sim: &mut Sim, dt: f32) {
        let (px, pz) = (sim.him().x, sim.him().z);
        // the player's cob is not on its tether while somebody has made off with it; he goes, or
        // comes back, only while nobody can see the tether (never in front of the player)
        // (and Maureen's mare likewise, while the story has her away: `mare.gone`)
        let chored = self.cob_away || crate::jobs::of(sim).gry_chored();
        self.second_cob(sim);
        let gone = (chored, self.mare_away);
        // (hay put down for a horse: `feed`)
        let bales: Vec<(f32, f32)> = if self.horses.iter().any(|h| h.feed.is_some()) { sim.props.iter().filter(|p| p.kind == crate::world::PropKind::Bale && p.state == 0).map(|p| (p.x, p.z)).collect() } else { vec![] };
        let unseen: Vec<bool> = self.horses.iter().map(|h| h.led.is_none() && h.boxed.is_none() && green_gone(h, gone).is_some_and(|g| h.away != g) && !sim.in_sight(h.x, h.z, 1.5)).collect();
        // (the animals' dice out of the simulation for the loop: its vehicles are read by question)
        let mut dice = Rng(sim.rngs.animals.0);
        for (h, unseen) in self.horses.iter_mut().zip(unseen) {
            if unseen {
                let g = green_gone(h, gone).unwrap_or(false);
                if !g {
                    // (back on the tether, where it was put)
                    (h.x, h.z, h.h) = (h.spot.x, h.spot.z, h.spot.yaw);
                }
                h.away = g;
            }
            let dp = (h.x - px).hypot(h.z - pz);
            h.alert = dp < 7.0;
            if let Some((cid, k)) = h.boxed {
                // STORY HOOK: in its stall, where the box goes; away with it once it is gone
                match sim.car(cid).filter(|c| !c.wreck) {
                    Some(c) => {
                        (h.x, h.z, h.h) = crate::sim::horsebox::stall(c, k);
                        h.speed = 0.0;
                        h.away = false;
                    }
                    None => {
                        h.boxed = None;
                        h.away = true;
                    }
                }
                continue;
            }
            if h.led.is_some() {
                // STORY HOOK: led off at a walk, a point at a time, and shut in when it gets
                // there (into a horsebox: stood in its stall; out of one: stood there)
                let Some(&(tx, tz, pace)) = h.way.first() else {
                    h.led = None;
                    continue;
                };
                // (into a horsebox: it waits behind it while the ramp comes down; if the ramp is
                // put up, or never let down, it is in, as it was before there was a ramp)
                if let Some(c) = h.into.and_then(|(cid, _)| sim.car(cid)).filter(|c| h.way.len() <= 3 && !crate::sim::horsebox::ramp_down(c)) {
                    if c.trim & crate::sim::horsebox::RAMP_DOWN == 0 {
                        (h.led, h.boxed, h.speed) = (None, h.into.take(), 0.0);
                        h.way.clear();
                        continue;
                    }
                    h.speed = (h.speed - 3.0 * dt).max(0.0);
                    h.x += h.h.sin() * h.speed * dt;
                    h.z += h.h.cos() * h.speed * dt;
                    h.stride += h.speed * dt / horse_stride(h.speed.max(0.3));
                    continue;
                }
                let last = h.way.len() == 1;
                let (dx, dz) = (tx - h.x, tz - h.z);
                let d = dx.hypot(dz);
                if d < if last { if h.into.is_some() { 0.12 } else { 0.4 } } else { 0.45 } {
                    h.way.remove(0);
                    if h.way.is_empty() {
                        h.led = None;
                        h.speed = 0.0;
                        match h.into.take() {
                            Some(b) => h.boxed = Some(b),
                            None => h.away = !h.out,
                        }
                    }
                    continue;
                }
                let err = wrap_angle(dx.atan2(dz) - h.h);
                h.h += err.clamp(-1.6 * dt, 1.6 * dt);
                let top: f32 = if err.abs() > 0.6 { 0.45 } else { pace };
                let top = if last { top.min(0.3 + d * 1.2) } else { top };
                h.speed += (top - h.speed).clamp(-3.0 * dt, 1.5 * dt);
                h.x += h.h.sin() * h.speed * dt;
                h.z += h.h.cos() * h.speed * dt;
                h.stride += h.speed * dt / horse_stride(h.speed);
                continue;
            }
            if let (Some((fx, fz)), false) = (h.feed, h.away) {
                // STORY HOOK: to the hay, on the tether's length (or a loose one right up to it),
                // and eating
                if !bales.iter().any(|b| (b.0 - fx).hypot(b.1 - fz) < 0.8) {
                    h.feed = None;
                } else {
                    let (dx, dz) = (fx - h.x, fz - h.z);
                    let d = dx.hypot(dz);
                    let err = wrap_angle(dx.atan2(dz) - h.h);
                    h.h += err.clamp(-1.1 * dt, 1.1 * dt);
                    // (its muzzle reaches the hay this far in front of its middle, head down)
                    let tether = if h.spot.roam <= 0.0 { FEED_TETHER } else { 99.0 };
                    let room = (h.x + dx / d.max(0.01) * 0.1 - h.spot.x).hypot(h.z + dz / d.max(0.01) * 0.1 - h.spot.z) < tether;
                    let top: f32 = if d > FEED_REACH && room && err.abs() < 0.5 { 0.6 } else { 0.0 };
                    h.speed += (top - h.speed).clamp(-2.0 * dt, 1.0 * dt);
                    if h.speed > 0.0 {
                        h.x += h.h.sin() * h.speed * dt;
                        h.z += h.h.cos() * h.speed * dt;
                        h.stride += h.speed * dt / horse_stride(h.speed.max(0.3));
                    }
                    continue;
                }
            }
            if h.spot.roam <= 0.0 || h.away {
                continue;
            }
            if dp > 170.0 {
                h.speed = 0.0;
                continue;
            }
            horse_roam(h, dt, &mut dice, sim.cars(), sim.world(), &sim.keep_clear);
        }
        sim.rngs.animals = dice;
        self.horses_keep_clear(sim, dt);
    }

    /// The second cob bought at the wagon's yard (G7, `KIT_COB`): tethered beside his
    /// own, put there while nobody can see the spot.
    fn second_cob(&mut self, sim: &mut Sim) {
        if sim.progress.kit & crate::sim::KIT_COB != 0 {
            if let Some((cell, home)) = self.horses.iter().find(|h| h.spot.home).map(|h| (h.cell, h.spot)) {
                let (x, z) = (home.x - 2.6, home.z + 1.6);
                if !self.horses.iter().any(|h| (h.spot.x - x).abs() < 0.1 && (h.spot.z - z).abs() < 0.1) && !sim.in_sight(x, z, 1.5) {
                    let spot = crate::world::HorseSpot { x, z, yaw: home.yaw + 0.5, coat: 1, marks: crate::coats::Marks::NONE, scale: 0.92, roam: 0.0, home: false, mare: false };
                    let id = sim.id();
                    self.horses.push(Horse { id, cell, spot, x, z, h: spot.yaw, speed: 0.0, stride: 0.0, alert: false, away: false, led: None, way: vec![], into: None, boxed: None, out: false, feed: None, t: 5.0, tx: x, tz: z, going: false, hurry: false });
                }
            }
        }
    }

    /// Loose horses keep clear of each other, and nobody walks through one.
    fn horses_keep_clear(&mut self, sim: &mut Sim, dt: f32) {
        let on_foot = sim.him().car.is_none() && !sim.him().down && !sim.him().dead;
        // loose horses keep clear of each other
        for a in 0..self.horses.len() {
            for b in (a + 1)..self.horses.len() {
                if self.horses[a].spot.roam <= 0.0 && self.horses[b].spot.roam <= 0.0 {
                    continue;
                }
                let (dx, dz) = (self.horses[a].x - self.horses[b].x, self.horses[a].z - self.horses[b].z);
                let d = dx.hypot(dz);
                if d < 2.4 && d > 1e-3 {
                    let push = (2.4 - d) * 0.5 * dt * 2.0;
                    for (i, s) in [(a, 1.0), (b, -1.0)] {
                        if self.horses[i].spot.roam > 0.0 {
                            self.horses[i].x += dx / d * push * s;
                            self.horses[i].z += dz / d * push * s;
                        }
                    }
                }
            }
        }
        // nobody walks through a horse
        if on_foot && !sim.him().boarding {
            for h in self.horses.iter().filter(|h| h.spot.roam > 0.0 && !h.away) {
                for off in [0.55f32, -0.45] {
                    let (qx, qz) = (h.x + h.h.sin() * off * h.spot.scale, h.z + h.h.cos() * off * h.spot.scale);
                    let (dx, dz) = (sim.him().x - qx, sim.him().z - qz);
                    let d = dx.hypot(dz);
                    if d < 0.85 && d > 1e-3 {
                        sim.nudge_him(qx + dx / d * 0.85, qz + dz / d * 0.85);
                    }
                }
            }
        }
    }


    fn update_sheep(&mut self, sim: &mut Sim, dt: f32) {
        let (px, pz) = (sim.him().x, sim.him().z);
        let on_foot = sim.him().car.is_none() && !sim.him().dead;
        // what frightens a sheep: whoever is on foot near her, and motors going by
        let mut threats: Vec<(f32, f32, f32)> = sim.cars().iter().filter(|c| c.speed() > 2.0).map(|c| (c.x, c.z, 10.0)).collect();
        if on_foot {
            threats.push((px, pz, 5.0));
        }
        for s in self.sheep.iter_mut() {
            let dp = (s.x - px).hypot(s.z - pz);
            if dp > 200.0 {
                s.speed = 0.0;
                continue;
            }
            s.alert = dp < if on_foot { 10.0 } else { 18.0 };
            let scare = threats.iter().map(|t| (t.0, t.1, (t.0 - s.x).hypot(t.1 - s.z), t.2)).filter(|t| t.2 < t.3).min_by(|a, b| a.2.total_cmp(&b.2));
            if let Some((ox, oz, d, _)) = scare {
                if !s.hurry {
                    // away from it, as straight as her grass allows
                    let away = (s.x - ox).atan2(s.z - oz);
                    let _ = d;
                    let (x, z) = (s.x, s.z);
                    let ok = s.walk_to([0.0f32, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6].iter().flat_map(|da| [9.0f32, 5.0].map(|r| (x + (away + da).sin() * r, z + (away + da).cos() * r))), true);
                    if !ok {
                        // cornered against the hedge: stand and stare
                        s.going = false;
                    }
                }
            }
            if s.going {
                let (dx, dz) = (s.tx - s.x, s.tz - s.z);
                let d = dx.hypot(dz);
                let err = wrap_angle(dx.atan2(dz) - s.h);
                s.h += err.clamp(-2.2 * dt, 2.2 * dt);
                let top: f32 = if err.abs() > 0.8 { 0.3 } else if s.hurry { 2.4 } else { 0.6 };
                s.speed += (top.min(0.25 + d * 1.5) - s.speed).clamp(-3.0 * dt, 2.0 * dt);
                if d < 0.3 {
                    s.going = false;
                    s.hurry = false;
                    s.t = s.rng.range(5.0, 22.0);
                }
            } else {
                s.speed = (s.speed - 2.5 * dt).max(0.0);
                s.t -= dt;
                if s.t <= 0.0 && !s.alert {
                    // a few steps on to fresh grass, drifting back towards the rest of the flock
                    // (where they were put down) when she has strayed
                    let home = (s.spot.x - s.x).hypot(s.spot.z - s.z);
                    let mut a = s.rng.range(0.0, 2.0 * PI);
                    if home > SHEEP_ROAM * 0.5 {
                        a = (s.spot.x - s.x).atan2(s.spot.z - s.z) + s.rng.range(-0.7, 0.7);
                    }
                    let r = s.rng.range(1.5, 5.0);
                    let (x, z) = (s.x, s.z);
                    if !s.walk_to([0.0f32, 1.3, -1.3, PI].map(|da| (x + (a + da).sin() * r, z + (a + da).cos() * r)), false) {
                        s.t = 3.0;
                    }
                }
            }
            let (ox, oz) = (s.x, s.z);
            s.x += s.h.sin() * s.speed * dt;
            s.z += s.h.cos() * s.speed * dt;
            s.stride += s.speed * dt / if s.hurry { SHEEP_STRIDE * 1.5 } else { SHEEP_STRIDE } / s.spot.scale.max(0.5);
            // (the way to the target was looked at; a step that leaves her grass all the same,
            // turning on the way, or strays too far from the flock, is not taken)
            // (nor into anything solid: an open gate, a hedgerow tree)
            if s.speed > 0.0 && ((s.x - s.spot.x).hypot(s.z - s.spot.z) > SHEEP_ROAM + 6.0 || !crate::town::graze_ok([s.x, s.z], s.spot.field, s.spot.moor, crate::town::GRAZE_HARD) || sim.world().blocked(s.x + s.h.sin() * 0.55, s.z + s.h.cos() * 0.55, 0.3)) {
                s.x = ox;
                s.z = oz;
                s.going = false;
                s.speed = 0.0;
                s.hurry = false;
                s.t = 1.0;
            }
        }
        // a flock keeps a little room between them
        for a in 0..self.sheep.len() {
            for b in (a + 1)..self.sheep.len() {
                if self.sheep[a].cell != self.sheep[b].cell {
                    continue;
                }
                let (dx, dz) = (self.sheep[a].x - self.sheep[b].x, self.sheep[a].z - self.sheep[b].z);
                let d = dx.hypot(dz);
                let room = 0.55 * (self.sheep[a].spot.scale + self.sheep[b].spot.scale);
                if d < room && d > 1e-3 {
                    let push = (room - d) * 0.5 * (dt * 3.0).min(1.0);
                    for (i, s) in [(a, 1.0), (b, -1.0)] {
                        let sh = &mut self.sheep[i];
                        let (nx, nz) = (sh.x + dx / d * push * s, sh.z + dz / d * push * s);
                        // (only on to her own grass)
                        if crate::town::graze_ok([nx, nz], sh.spot.field, sh.spot.moor, crate::town::GRAZE_HARD) {
                            sh.x = nx;
                            sh.z = nz;
                        }
                    }
                }
            }
        }
        // nobody walks through a sheep
        if on_foot && !sim.him().boarding && !sim.him().down {
            for s in &self.sheep {
                let (dx, dz) = (sim.him().x - s.x, sim.him().z - s.z);
                let d = dx.hypot(dz);
                let r = 0.6 * s.spot.scale;
                if d < r && d > 1e-3 {
                    sim.nudge_him(s.x + dx / d * r, s.z + dz / d * r);
                }
            }
        }
    }

    /// Harness: the sheep nearest a point, by index.
    pub fn nearest_sheep(&self, x: f32, z: f32) -> Option<usize> {
        (0..self.sheep.len()).min_by(|a, b| {
            let d = |i: &usize| (self.sheep[*i].x - x).hypot(self.sheep[*i].z - z);
            d(a).total_cmp(&d(b))
        })
    }

    /// A horse on a tether has a box in the town where it stands (`town.rs` `Gen::horse`), so
    /// that nothing walks, sees or puts a camera through it. While the horse is not there
    /// (chored, away with the story, led off) the box goes too, and comes back with it: left
    /// standing, it kept him and the camera out of a horse that was not there (knelt at his
    /// cob's cut tether in 02 the follow camera had no room behind him and looked straight
    /// down on him: P68).
    fn tether_boxes(&mut self, sim: &mut Sim) {
        for h in self.horses.iter().filter(|h| h.spot.roam == 0.0) {
            sim.tether_box(h.cell, h.spot.x, h.spot.z, !h.away && h.led.is_none() && h.boxed.is_none() && !h.out);
        }
    }

    /// Puts the cob where the story or the job says at once, seen or not: for a cut, a jump
    /// or a fresh start, when the picture changes anyway (`story::Director`).
    pub(crate) fn settle_cob(&mut self, sim: &mut Sim) {
        let gone = (self.cob_away || crate::jobs::of(sim).gry_chored(), self.mare_away);
        for h in self.horses.iter_mut().filter(|h| h.led.is_none() && h.boxed.is_none()) {
            if let Some(g) = green_gone(h, gone) {
                if !g {
                    (h.x, h.z, h.h) = (h.spot.x, h.spot.z, h.spot.yaw);
                }
                h.away = g;
            }
        }
    }

    /// STORY HOOK: the cob or Maureen's mare is led off its tether to (`x`, `z`) at a walk and
    /// shut in there (`lead` in a scene). Whether it stays away after is the story's flag
    /// (`cob.gone`, `mare.gone`). False if that horse is not about.
    ///
    /// Led to a horsebox (a point in its box, or by the foot of its ramp: `horsebox::serving`) it
    /// is lined up behind the ramp, walks up it into a free stall and stands there, going where
    /// the box goes (`boxed`); led anywhere else from a stall, it walks down the ramp and on to
    /// the point, and stands there.
    pub(crate) fn lead_horse(&mut self, sim: &Sim, which: &str, x: f32, z: f32) -> bool {
        use crate::sim::horsebox;
        let Some(i) = self.horses.iter().position(|h| if which == "mare" { h.spot.mare } else { h.spot.home }) else { return false };
        let into = horsebox::serving(sim.cars(), x, z);
        let from = self.horses[i].boxed.and_then(|(cid, k)| sim.car(cid).map(|c| (c, k)));
        // (the stalls taken, by others boxed in it or on their way)
        let taken: Vec<(u32, usize)> = self.horses.iter().enumerate().filter(|(j, _)| *j != i).filter_map(|(_, h)| h.boxed.or(h.into)).collect();
        let h = &mut self.horses[i];
        (h.away, h.out, h.into, h.feed) = (false, false, None, None);
        h.led = Some((x, z));
        match (from, into) {
            (Some((c, _)), Some(b)) if b.id == c.id => {
                // (led to the box it is in: it stays in its stall)
                h.led = None;
                h.way.clear();
            }
            (Some((c, k)), _) => {
                let (at, way) = horsebox::unload_way(c, k, (x, z));
                (h.x, h.z, h.h) = at;
                h.boxed = None;
                h.out = true;
                h.way = way;
            }
            (None, Some(c)) => {
                let (right, _) = c.to_local(h.x, h.z);
                let side = if right < 0.0 { 0 } else { 1 };
                let k = [side, 1 - side].into_iter().find(|k| !taken.contains(&(c.id, *k))).unwrap_or(side);
                h.way = horsebox::load_way(c, k, (h.x, h.z));
                h.into = Some((c.id, k));
            }
            (None, None) => h.way = vec![(x, z, 1.25)],
        }
        true
    }



    /// Snapshot fields for the harness: horses, traps, getting in and out, coursing.
    pub(crate) fn snapshot(&self, sim: &Sim) -> String {
        let car = sim.his_car();
        let trap = car.filter(|c| c.is_trap());
        let boarding = match sim.posing().him.board.as_ref().map(|b| b.stage().0) {
            None => "",
            Some(BoardStage::Approach) => "approach",
            Some(BoardStage::Reach) => "reach",
            Some(BoardStage::In) => "in",
            Some(BoardStage::Out) => "out",
            Some(BoardStage::Clear) => "clear",
        };
        let (px, pz) = (sim.him().x, sim.him().z);
        let near_trap = sim.cars().iter().filter(|c| c.is_trap() && c.driver == Driver::Ai).map(|c| (c.x - px).hypot(c.z - pz)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m });
        let near_horse = self.horses.iter().filter(|h| !h.away).map(|h| (h.x - px).hypot(h.z - pz)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m });
        let c = self.nearest_course(sim).map(|i| &self.courses[i]);
        let near_sheep = self.sheep.iter().map(|s| (s.x - px).hypot(s.z - pz)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m });
        // sheep within 150 m standing on a road, a pavement, paving or anything but grass
        let off = self.sheep.iter().filter(|s| (s.x - px).hypot(s.z - pz) < 150.0 && crate::town::hard_ground(s.x, s.z)).count();
        let sheep = format!(
            ",\"sheep\":{},\"sheep_dist\":{:.0},\"sheep_walking\":{},\"sheep_alert\":{},\"sheep_off\":{}",
            self.sheep.len(),
            near_sheep,
            self.sheep.iter().filter(|s| s.speed > 0.2).count(),
            self.sheep.iter().filter(|s| s.alert).count(),
            off,
        );
        sheep + &format!(
            ",\"bus_dist\":{:.0},\"bus_wait\":{:.1},\"bus_stop\":\"{}\",\"on_trap\":{},\"gait\":{},\
                \"wind\":{:.2},\"bolting\":{},\"car_broken\":{},\"boarding\":\"{}\",\"traps\":{},\
                \"trap_dist\":{:.0},\"horses\":{},\"horses_loose\":{},\"horse_dist\":{:.0},\"horses_near\":{},\
                \"trap_pops\":{},\"course\":\"{}\",\"course_runs\":{},\"course_gap\":{:.1},\"hare_out\":{},\
                \"dog_kmh\":{:.0}",
            sim.bus().map_or(-1.0, |b| (b.x - px).hypot(b.z - pz)),
            sim.bus().and_then(|b| b.ai.as_ref()).map_or(0.0, |a| a.wait),
            sim.bus().filter(|b| b.speed() < 0.6).and_then(|b| b.ai.as_ref()).filter(|a| a.wait > 0.0).and_then(|a| a.bus).and_then(crate::sim::bus::bus_stop_at).map_or("", |s| s.name),
            trap.is_some(),
            trap.map_or(-1, |c| horse_gait(c.fwd()) as i32),
            trap.map_or(0.0, |c| c.wind),
            trap.map_or(false, |c| c.bolt > 0.0),
            car.map_or(false, |c| c.broken()),
            boarding,
            sim.cars().iter().filter(|c| c.is_trap() && c.driver == Driver::Ai).count(),
            near_trap,
            self.horses.len(),
            self.horses.iter().filter(|h| h.spot.roam > 0.0).count(),
            near_horse,
            self.horses.iter().filter(|h| !h.away && (h.x - px).hypot(h.z - pz) < 100.0).count(),
            sim.pops.traps.n,
            c.map_or("", |c| c.phase.key()),
            c.map_or(0, |c| c.runs),
            c.map_or(0.0, |c| c.closest),
            c.map_or(false, |c| c.hare_out),
            c.map_or(0.0, |c| c.dog.speed * 3.6),
        )
    }

    /// The coursing field nearest the player, if one is loaded.
    pub fn nearest_course(&self, sim: &Sim) -> Option<usize> {
        let (px, pz) = (sim.him().x, sim.him().z);
        (0..self.courses.len()).min_by(|a, b| {
            let d = |i: &usize| (self.courses[*i].spot.x - px).hypot(self.courses[*i].spot.z - pz);
            d(a).total_cmp(&d(b))
        })
    }

    /// Harness: where to stand to look at the nearest horse (`what` = "horse", a loose one with
    /// "loose"), coursing field ("course"), horse and trap in traffic ("trap"), flock ("sheep"),
    /// field hedge ("hedge"), corner of two hedges ("hedgecorner") or field gate ("fieldgate").
    /// Searches the map outwards, so it works before the place has been loaded.
    pub fn find_place(&self, sim: &Sim, what: &str) -> Option<(f32, f32, f32)> {
        let (px, pz) = (sim.him().x, sim.him().z);
        if what == "trap" {
            return sim.cars().iter().filter(|c| c.is_trap() && c.driver == crate::sim::Driver::Ai).map(|c| (c.x, c.z, (c.x - px).hypot(c.z - pz))).min_by(|a, b| a.2.total_cmp(&b.2)).map(|c| (c.0 + 6.0, c.1 + 6.0, 0.0));
        }
        // where to stand, and the heading, for each candidate of the kind asked for
        let n = crate::roads::net();
        let mut v: Vec<(f32, f32, f32)> = vec![];
        for (k, p) in n.layout.places.iter().enumerate() {
            match (what, p.kind.as_str()) {
                // a few steps from the men on the slip (the field is laid out from the place's point)
                ("course", "coursing") => v.push((p.x + 9.0, p.z + 30.0, PI)),
                // looking up the field at the loose cobs
                ("loose", "horses") => v.push((p.x + 3.0, p.z + 23.0, PI)),
                // beside the tethered cob on a green
                ("green", "green") if hash(n.place_key(k), 4, 93) % 2 == 0 => v.push((p.x + 8.0, p.z + 4.0, (-2.0f32).atan2(-8.0))),
                _ => {}
            }
        }
        if what == "sheep" {
            // looking across at the nearest flock from sixteen metres off, on its own grass
            for p in crate::town::flocks_near(px, pz, 1500.0).into_iter().take(12) {
                for k in 0..8 {
                    let a = k as f32 * PI / 4.0;
                    let s = [p[0] + a.sin() * 16.0, p[1] + a.cos() * 16.0];
                    if !crate::town::hard_ground(s[0], s[1]) {
                        return Some((s[0], s[1], (p[0] - s[0]).atan2(p[1] - s[1])));
                    }
                }
            }
            return None;
        }
        if matches!(what, "hedge" | "hedgecorner" | "fieldgate") {
            // a field hedge, a corner of two, a field gate (`town::hedge_view`)
            return crate::town::hedge_view(px, pz, 900.0, what);
        }
        if what == "verge" {
            for (q, to_lane) in crate::town::verge_horses() {
                let s = [q[0] + to_lane[0] * 3.5 + to_lane[1] * 1.5, q[1] + to_lane[1] * 3.5 - to_lane[0] * 1.5];
                v.push((s[0], s[1], (q[0] - s[0]).atan2(q[1] - s[1])));
            }
        }
        v.into_iter().min_by(|a, b| (a.0 - px).hypot(a.1 - pz).total_cmp(&(b.0 - px).hypot(b.1 - pz)))
    }
}

/// A loose horse on its own ground: off at a trot from a motor coming close, else wandering
/// and grazing; clear of a scene's people (`keep_clear`), and never through a hedge, a wall, a
/// tree or a post.
fn horse_roam(h: &mut Horse, dt: f32, rng: &mut Rng, cars: &[crate::sim::Car], world: &World, keep_clear: &[(f32, f32, f32)]) {
    // kept to the middle of its block (a field fills one), or, for a horse put out by a
    // place in the next block or put to stand somewhere (the cobs in Raven Gill Intake,
    // put out with the camp 65 m off on the top of the ridge, roaming a few metres), to
    // its own ground round where it was put: else it walks off to the camp
    let (bx, bz) = block_center(h.cell.0, h.cell.1);
    let ((cx, cz), half) = if h.spot.roam > 6.0 && (h.spot.x - bx).abs() <= 27.5 && (h.spot.z - bz).abs() <= 27.5 { ((bx, bz), 27.5) } else { ((h.spot.x, h.spot.z), h.spot.roam + 1.0) };
    let keep = |v: f32, c: f32| v.clamp(c - half, c + half);
    // a motor coming close sends it trotting off
    let near = cars.iter().filter(|c| c.speed() > 2.0 && !c.is_trap()).map(|c| (c.x, c.z, (c.x - h.x).hypot(c.z - h.z))).filter(|c| c.2 < 9.0).min_by(|a, b| a.2.total_cmp(&b.2));
    if let Some((ox, oz, d)) = near {
        if !h.hurry {
            let (ax, az) = ((h.x - ox) / d.max(0.1), (h.z - oz) / d.max(0.1));
            h.tx = keep(h.x + ax * 12.0, cx);
            h.tz = keep(h.z + az * 12.0, cz);
            h.going = true;
            h.hurry = true;
        }
    }
    if h.going {
        let (dx, dz) = (h.tx - h.x, h.tz - h.z);
        let d = dx.hypot(dz);
        let err = wrap_angle(dx.atan2(dz) - h.h);
        h.h += err.clamp(-1.5 * dt, 1.5 * dt);
        let top: f32 = if err.abs() > 0.6 { 0.5 } else if h.hurry { 3.6 } else { 1.3 };
        h.speed += (top.min(0.4 + d * 1.2) - h.speed).clamp(-3.0 * dt, 1.5 * dt);
        if d < 0.5 {
            h.going = false;
            h.hurry = false;
            h.t = rng.range(7.0, 20.0);
        }
    } else {
        h.speed = (h.speed - 3.0 * dt).max(0.0);
        h.t -= dt;
        if h.t <= 0.0 && !h.alert {
            let (a, r) = (rng.range(0.0, 2.0 * PI), rng.range(2.5, h.spot.roam.max(3.0)));
            h.tx = keep(h.spot.x + a.cos() * r, cx);
            h.tz = keep(h.spot.z + a.sin() * r, cz);
            // (never to graze up against a hedge or a wall: try again in a moment)
            h.going = !world.blocked(h.tx, h.tz, 1.6);
            if !h.going {
                h.t = 1.5;
            }
        }
    }
    // STORY HOOK: not into a scene's people or its camera (`Sim::keep_clear`): a horse
    // that comes near turns and walks off; one that is in the way is eased out of it
    for &(kx, kz, kr) in keep_clear {
        let (cx2, cz2) = (h.x - kx, h.z - kz);
        for f in [1.25f32, 0.3, -0.8] {
            let (qx, qz) = (h.x + h.h.sin() * f * h.spot.scale, h.z + h.h.cos() * f * h.spot.scale);
            let (dx, dz) = (qx - kx, qz - kz);
            let d = dx.hypot(dz);
            if d < kr + 1.2 && !(h.going && (h.tx - kx).hypot(h.tz - kz) > kr + 4.0) {
                let l = cx2.hypot(cz2).max(0.1);
                h.tx = keep(h.x + cx2 / l * 6.0, cx);
                h.tz = keep(h.z + cz2 / l * 6.0, cz);
                h.going = true;
            }
            if d < kr && d > 1e-3 {
                let push = ((kr - d) * 4.0 * dt).min(kr - d);
                h.x += dx / d * push;
                h.z += dz / d * push;
            }
        }
    }
    h.x += h.h.sin() * h.speed * dt;
    h.z += h.h.cos() * h.speed * dt;
    h.stride += h.speed * dt / horse_stride(h.speed);
    // never into a hedge, a wall or a fence: nose, middle and rump pushed out of them
    for off in [1.0f32, 0.0, -0.9] {
        let (ox, oz) = (h.x + h.h.sin() * off * h.spot.scale, h.z + h.h.cos() * off * h.spot.scale);
        let (mut qx, mut qz) = (ox, oz);
        if world.collide_circle(&mut qx, &mut qz, 0.45).is_some() {
            h.x += qx - ox;
            h.z += qz - oz;
            if !h.hurry {
                h.going = false;
            }
        }
    }
    // round trees and posts, never through them
    if let Some(c) = world.cells.get(&h.cell) {
        for t in c.colliders.iter().filter(|t| t.max_x - t.min_x < 1.0 && t.max_z - t.min_z < 1.0) {
            let (dx, dz) = (h.x - (t.min_x + t.max_x) * 0.5, h.z - (t.min_z + t.max_z) * 0.5);
            let d = dx.hypot(dz);
            if d < 1.4 && d > 0.01 {
                h.x += dx / d * (1.4 - d);
                h.z += dz / d * (1.4 - d);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::grid::cell_of;
    use super::*;
    use crate::sim::Input;

    fn at(what: &str) -> Sim {
        let mut s = Sim::new(8);
        let (x, z, _) = of(&s).find_place(&s, what).unwrap_or_else(|| panic!("no {what} on the map"));
        s.rig().him.x = x;
        s.rig().him.z = z;
        s.make_town_at(x, z);
        s
    }

    /// A tethered horse's box in the town is there while the horse is: with his cob away
    /// (chored, or the story's `cob.gone`) nothing solid is left standing where it stood, and
    /// back on its tether the box is back (P68: the camera kept out of a cob that was not there).
    #[test]
    fn a_tethered_horse_takes_its_box_with_it() {
        let mut s = Sim::new(8);
        let (x, z) = of(&s).horses.iter().find(|h| h.spot.home).map(|h| (h.spot.x, h.spot.z)).expect("the cob");
        let mid = crate::math::v3(x, ground_y(x, z) + 1.0, z);
        with(&mut s, |a, s| a.update_animals(s, 1.0 / 60.0));
        assert!(s.world().solid_at(mid, 0.1), "the cob on its tether is not solid");
        mine(&mut s).cob_away = true;
        with(&mut s, |a, s| a.settle_cob(s));
        with(&mut s, |a, s| a.update_animals(s, 1.0 / 60.0));
        assert!(of(&s).horses.iter().any(|h| h.spot.home && h.away));
        assert!(!s.world().solid_at(mid, 0.1), "a box is left where the cob stood");
        let (mut px, mut pz) = (x + 0.3, z);
        assert!(s.world().collide_circle(&mut px, &mut pz, 0.3).is_none(), "he cannot walk where the cob stood");
        mine(&mut s).cob_away = false;
        with(&mut s, |a, s| a.settle_cob(s));
        with(&mut s, |a, s| a.update_animals(s, 1.0 / 60.0));
        with(&mut s, |a, s| a.update_animals(s, 1.0 / 60.0));
        assert!(s.world().solid_at(mid, 0.1), "the cob is back and not solid");
        let cell = of(&s).horses.iter().find(|h| h.spot.home).unwrap().cell;
        let boxes = s.world().cells[&cell].colliders.iter().filter(|c| ((c.min_x + c.max_x) * 0.5 - x).abs() < 0.01 && ((c.min_z + c.max_z) * 0.5 - z).abs() < 0.01).count();
        assert_eq!(boxes, 1, "the cob's box was put back more than once");
    }

    #[test]
    fn there_are_horses_about_the_camp_and_in_the_fields() {
        // by the wagon: the player's cob and a neighbour's mare, and one on the next green
        let s = Sim::new(8);
        assert!(of(&s).horses.iter().any(|h| h.spot.home));
        assert!(of(&s).horses.iter().filter(|h| (h.x + 40.0).hypot(h.z + 40.0) < 45.0).count() >= 2);
        // (and a cob tethered on one of the town's greens)
        assert!({ let n = crate::roads::net(); n.layout.places.iter().enumerate().any(|(k, p)| p.kind == "green" && crate::math::hash(n.place_key(k), 4, 93) % 2 == 0) });
        // more than one coat about
        let s = at("loose");
        let mut coats: Vec<u8> = of(&s).horses.iter().map(|h| h.spot.coat).collect();
        coats.sort();
        coats.dedup();
        assert!(coats.len() >= 2, "coats: {:?}", coats);
        assert!(of(&s).horses.iter().any(|h| (h.spot.scale - 1.0).abs() > 0.03));
        // ... the whole range of them at the Fair Field, and two of a coat seldom marked alike
        let mut s = Sim::new(8);
        let (fx, fz) = (-290.0, 432.0);
        s.rig().him.x = fx;
        s.rig().him.z = fz;
        s.make_town_at(fx, fz);
        let fair: Vec<&Horse> = of(&s).horses.iter().filter(|h| (h.x - fx).hypot(h.z - fz) < 40.0).collect();
        let mut coats: Vec<u8> = fair.iter().map(|h| h.spot.coat).collect();
        coats.sort();
        coats.dedup();
        assert_eq!(coats.len(), crate::coats::COATS, "coats at the fair: {coats:?}");
        let mut marks: Vec<u16> = fair.iter().map(|h| h.spot.marks.of(h.spot.coat).0).collect();
        marks.sort();
        marks.dedup();
        assert!(marks.len() * 3 >= fair.len() * 2, "{} markings among {} cobs", marks.len(), fair.len());
        // and the story's own keep their coats: the cob a piebald, Maureen's mare a skewbald
        let s = Sim::new(8);
        let home = of(&s).horses.iter().find(|h| h.spot.home).expect("the cob");
        assert_eq!((home.spot.coat, home.spot.marks), (crate::coats::PIEBALD, crate::coats::Marks::NONE));
        let mare = of(&s).horses.iter().find(|h| h.spot.mare).expect("the mare");
        assert_eq!((mare.spot.coat, mare.spot.marks), (crate::coats::SKEWBALD, crate::coats::Marks::NONE));
    }

    #[test]
    fn loose_horses_wander_and_stay_in_their_field() {
        let mut s = at("loose");
        let cell = cell_of(s.him().x, s.him().z - 20.0);
        let (cx, cz) = block_center(cell.0, cell.1);
        let start: Vec<(u32, f32, f32)> = of(&s).horses.iter().filter(|h| h.cell == cell).map(|h| (h.id, h.x, h.z)).collect();
        assert!(start.len() >= 2, "{} horses in the field", start.len());
        let mut moved = 0.0f32;
        let mut top = 0.0f32;
        for _ in 0..(60 * 120) {
            s.step(&Input::default(), 1.0 / 60.0);
            for h in of(&s).horses.iter().filter(|h| h.cell == cell) {
                assert!((h.x - h.spot.x).hypot(h.z - h.spot.z) < h.spot.roam + 12.0, "horse out of its field at {}, {}", h.x - cx, h.z - cz);
                top = top.max(h.speed);
            }
        }
        for (id, x, z) in start {
            let h = of(&s).horses.iter().find(|h| h.id == id).unwrap();
            moved = moved.max((h.x - x).hypot(h.z - z));
            assert!((h.x - h.spot.x).hypot(h.z - h.spot.z) < h.spot.roam + 14.0);
        }
        assert!(moved > 2.0, "nothing wandered: {} m", moved);
        assert!(top > 0.8 && top < 4.0, "top speed {} m/s", top);
        // tethered ones never move
        let s2 = Sim::new(8);
        let home = of(&s2).horses.iter().find(|h| h.spot.home).unwrap();
        assert_eq!((home.x, home.z), (home.spot.x, home.spot.z));
    }

    #[test]
    fn sheep_graze_wander_and_keep_to_their_grass() {
        let mut s = at("sheep");
        let near: Vec<u32> = of(&s).sheep.iter().filter(|q| (q.x - s.him().x).hypot(q.z - s.him().z) < 40.0).map(|q| q.id).collect();
        assert!(near.len() >= 2, "{} sheep by the player", near.len());
        let start: Vec<(u32, f32, f32)> = of(&s).sheep.iter().map(|q| (q.id, q.x, q.z)).collect();
        let check = |s: &Sim| {
            for q in &of(s).sheep {
                assert!(crate::town::graze_ok([q.x, q.z], q.spot.field, q.spot.moor, crate::town::GRAZE_HARD), "a sheep off her grass at {}, {}", q.x, q.z);
                assert!(!crate::town::hard_ground(q.x, q.z), "a sheep on hard ground at {}, {}", q.x, q.z);
            }
        };
        // the player stands back and watches: they graze and walk about a little
        s.rig().him.x -= 30.0;
        let mut top = 0.0f32;
        for k in 0..(60 * 90) {
            s.step(&Input::default(), 1.0 / 60.0);
            if k % 60 == 0 {
                check(&s);
            }
            // (walking: a motor going by on a lane sends some trotting off)
            top = top.max(of(&s).sheep.iter().filter(|q| !q.hurry).map(|q| q.speed).fold(0.0, f32::max));
        }
        let moved = start.iter().filter(|(id, x, z)| of(&s).sheep.iter().find(|q| q.id == *id).is_some_and(|q| (q.x - x).hypot(q.z - z) > 1.0)).count();
        assert!(moved >= 2, "only {moved} sheep moved");
        assert!(top > 0.3 && top < 1.0, "top walking speed {top} m/s");
        // he walks up to the nearest: she trots off, and still not off her grass
        let i = of(&s).nearest_sheep(s.him().x + 30.0, s.him().z).unwrap();
        let (qx, qz) = (of(&s).sheep[i].x, of(&s).sheep[i].z);
        s.rig().him.x = qx + 2.5;
        s.rig().him.z = qz;
        let mut fled = 0.0f32;
        for k in 0..(60 * 6) {
            s.step(&Input::default(), 1.0 / 60.0);
            fled = fled.max(of(&s).sheep.iter().map(|q| q.speed).fold(0.0, f32::max));
            if k % 30 == 0 {
                check(&s);
            }
        }
        assert!(fled > 1.5, "nobody ran: {fled} m/s");
        assert!(of(&s).sheep.iter().any(|q| q.alert));
    }

    /// Where an animal's nose, middle or rump (`half` m before and behind its middle, `r` round
    /// each) is inside anything solid standing at an angle (hedges, walls, gates), if anywhere.
    fn in_solid(s: &Sim, x: f32, z: f32, h: f32, half: f32, r: f32) -> Option<(f32, f32)> {
        for off in [half, 0.0, -half] {
            let (px, pz) = (x + h.sin() * off, z + h.cos() * off);
            for c in s.world().cells.values() {
                for o in &c.obbs {
                    let (dx, dz) = (px - o.cx, pz - o.cz);
                    let (lx, lz) = (dx * o.ax + dz * o.az, -dx * o.az + dz * o.ax);
                    if lx.abs() < o.hx + r && lz.abs() < o.hz + r && o.h > crate::world::ground_y(o.cx, o.cz) + 0.3 {
                        return Some((px, pz));
                    }
                }
            }
        }
        None
    }

    #[test]
    fn no_animal_stands_inside_a_hedge() {
        // the flocks round Whinney Ings (by Cob Close, where one stood in its hedge), a hedgerow
        // lane under Hagg Wood and the fields to the west, and the loose cobs: put down, left to
        // graze, then walked up to and scattered; a sheep keeps her body 0.7 m off a hedge's
        // solid box, clear of the sprays and brambles that stand out of its face
        let mut seen = (0, 0);
        for (x, z) in [(-185.0f32, 392.0f32), (-1782.0, -760.0), (-900.0, 600.0), (-1400.0, 200.0)] {
            let mut s = Sim::new(8);
            let Some(f) = crate::town::flocks_near(x, z, 1500.0).into_iter().next() else { continue };
            s.rig().him.x = f[0] + 30.0;
            s.rig().him.z = f[1];
            s.make_town_at(f[0], f[1]);
            for k in 0..(60 * 50) {
                if k == 60 * 30 {
                    // he walks in among them
                    s.rig().him.x = f[0] + 1.5;
                }
                s.step(&Input::default(), 1.0 / 60.0);
                if k % 20 == 0 {
                    for q in of(&s).sheep.iter().filter(|q| (q.x - f[0]).hypot(q.z - f[1]) < 60.0) {
                        seen.0 += 1;
                        assert!(in_solid(&s, q.x, q.z, q.h, 0.55, 0.7).is_none(), "a sheep in a hedge at {:.1}, {:.1} (flock at {:?})", q.x, q.z, f);
                    }
                }
            }
        }
        let mut s = at("loose");
        for k in 0..(60 * 120) {
            s.step(&Input::default(), 1.0 / 60.0);
            if k % 20 == 0 {
                for h in of(&s).horses.iter().filter(|h| h.spot.roam > 0.0) {
                    seen.1 += 1;
                    assert!(in_solid(&s, h.x, h.z, h.h, 0.9 * h.spot.scale, 0.3).is_none(), "a cob in a hedge at {:.1}, {:.1}", h.x, h.z);
                }
            }
        }
        assert!(seen.0 > 200 && seen.1 > 100, "looked at only {seen:?}");
    }

    #[test]
    fn the_hare_always_gets_away() {
        let mut s = at("course");
        let i = of(&s).nearest_course(&s).expect("a coursing field");
        let (len, half) = (of(&s).courses[i].spot.len, of(&s).courses[i].spot.half);
        for run in 0..6 {
            mine(&mut s).courses[i].start();
            let (mut top, mut t, mut out_t) = (0.0f32, 0.0f32, 0.0f32);
            let mut phases = vec![];
            loop {
                s.step(&Input::default(), 1.0 / 60.0);
                t += 1.0 / 60.0;
                let c = &of(&s).courses[i];
                if phases.last() != Some(&c.phase) {
                    phases.push(c.phase);
                }
                top = top.max(c.dog.speed);
                if c.hare_out {
                    out_t += 1.0 / 60.0;
                    let d = (c.dog.x - c.hare.x).hypot(c.dog.z - c.hare.z);
                    assert!(d > 1.0, "run {}: the dog got to {} m of the hare", run, d);
                }
                // the dog stays in the field
                let (a, r) = c.local(c.dog.x, c.dog.z);
                assert!(a > -3.0 && a < len && r.abs() <= half + 0.1, "dog out of the field at {}, {}", a, r);
                if c.phase == CoursePhase::Wait && t > 2.0 {
                    break;
                }
                assert!(t < 80.0, "run {} never finished: {:?}", run, c.phase);
            }
            let c = &of(&s).courses[i];
            assert_eq!(phases, vec![CoursePhase::Law, CoursePhase::Run, CoursePhase::Check, CoursePhase::Back, CoursePhase::Wait], "run {}", run);
            assert_eq!(c.runs, run + 1);
            assert!(!c.hare_out);
            assert!(top > 14.0, "the dog only made {} m/s", top);
            assert!(c.closest > 1.0 && c.closest < 9.0, "run {}: closest {} m", run, c.closest);
            assert!(out_t > 4.0 && out_t < 12.0, "the hare was out for {} s", out_t);
            assert!((c.dog.x - c.spot.x).hypot(c.dog.z - c.spot.z) < 0.5, "the dog did not come back");
        }
    }
}
