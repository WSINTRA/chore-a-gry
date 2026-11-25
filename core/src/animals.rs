//! Animals that are not vehicles: cobs tethered on greens and loose in pastures, and the coursing
//! on the fields (a running dog slipped after a hare, which always gets away). The simulation
//! moves them; render.rs gives them legs.
use crate::sim::{horse_stride, Sim};
use crate::world::*;
use std::f32::consts::PI;
use crate::math::{Rng, hash, wrap_angle};

/// A camera as `Sim::in_sight` reads it.
struct Seen {
    pos: crate::math::V3,
    target: crate::math::V3,
    fov: f32,
}

/// How far off anything is drawn, metres (the horses' `render::traps::HORSE_VIEW`, the people's
/// a little more): beyond it nothing pops in or out in view.
pub(crate) const SIGHT: f32 = 230.0;

/// Where the three men stand at a coursing field, as (metres right of the slip, metres behind
/// it) looking up the field. The first holds the dog.
pub const COURSE_MEN: [(f32, f32); 3] = [(0.75, 0.35), (-1.7, 1.3), (2.3, 1.6)];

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
    /// Seconds left grazing where it stands.
    t: f32,
    tx: f32,
    tz: f32,
    going: bool,
    hurry: bool,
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

impl Sim {
    /// Brings the animals of freshly generated cells to life (and lets go of those whose cells
    /// have been dropped).
    pub(crate) fn animals_absorb(&mut self, k: (i32, i32)) {
        let Some(c) = self.world.cells.get(&k) else { return };
        let (horses, courses) = (c.horses.clone(), c.coursing.clone());
        self.horses.retain(|h| h.cell != k);
        self.courses.retain(|c| c.cell != k);
        for spot in horses {
            let id = self.id();
            let t = 3.0 + (id % 11) as f32;
            self.horses.push(Horse { id, cell: k, spot, x: spot.x, z: spot.z, h: spot.yaw, speed: 0.0, stride: 0.0, alert: false, away: false, t, tx: spot.x, tz: spot.z, going: false, hurry: false });
        }
        for spot in courses {
            let id = self.id();
            self.courses.push(Course::new(id, k, spot));
        }
    }

    pub(crate) fn update_animals(&mut self, dt: f32) {
        let cells = &self.world.cells;
        self.horses.retain(|h| cells.contains_key(&h.cell));
        self.courses.retain(|c| cells.contains_key(&c.cell));
        let (px, pz) = (self.player.x, self.player.z);
        let on_foot = self.player.car.is_none() && self.player.rag.is_none() && !self.player.dead;
        // the player's cob is not on its tether while somebody has made off with it; he goes, or
        // comes back, only while nobody can see the tether (never in front of the player)
        let chored = self.gry_chored();
        let unseen: Vec<bool> = self.horses.iter().map(|h| h.spot.home && h.away != chored && !self.in_sight(h.x, h.z, 1.5)).collect();
        let rng = &mut self.rng;
        for (h, unseen) in self.horses.iter_mut().zip(unseen) {
            if unseen {
                h.away = chored;
            }
            let dp = (h.x - px).hypot(h.z - pz);
            h.alert = dp < 7.0;
            if h.spot.roam <= 0.0 || h.away {
                continue;
            }
            if dp > 170.0 {
                h.speed = 0.0;
                continue;
            }
            let (cx, cz) = block_center(h.cell.0, h.cell.1);
            let keep = |v: f32, c: f32| v.clamp(c - 27.5, c + 27.5);
            // a motor coming close sends it trotting off
            let near = self.cars.iter().filter(|c| c.speed() > 2.0 && !c.is_trap()).map(|c| (c.x, c.z, (c.x - h.x).hypot(c.z - h.z))).filter(|c| c.2 < 9.0).min_by(|a, b| a.2.total_cmp(&b.2));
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
                    h.going = true;
                }
            }
            h.x += h.h.sin() * h.speed * dt;
            h.z += h.h.cos() * h.speed * dt;
            h.stride += h.speed * dt / horse_stride(h.speed);
            // round trees and posts, never through them
            if let Some(c) = self.world.cells.get(&h.cell) {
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
        if on_foot && self.player.board.is_none() {
            for h in self.horses.iter().filter(|h| h.spot.roam > 0.0 && !h.away) {
                for off in [0.55f32, -0.45] {
                    let (qx, qz) = (h.x + h.h.sin() * off * h.spot.scale, h.z + h.h.cos() * off * h.spot.scale);
                    let (dx, dz) = (self.player.x - qx, self.player.z - qz);
                    let d = dx.hypot(dz);
                    if d < 0.85 && d > 1e-3 {
                        self.player.x = qx + dx / d * 0.85;
                        self.player.z = qz + dz / d * 0.85;
                    }
                }
            }
        }
        for c in self.courses.iter_mut() {
            // nothing happens until somebody is near enough to see it
            if (c.spot.x - px).hypot(c.spot.z - pz) < 260.0 || c.phase != CoursePhase::Wait {
                c.step(rng, dt);
            }
        }
    }

    /// Puts the cob where the story or the job says at once, seen or not: for a cut, a jump
    /// or a fresh start, when the picture changes anyway (`story::Director`).
    pub(crate) fn settle_cob(&mut self) {
        let chored = self.gry_chored();
        for h in self.horses.iter_mut().filter(|h| h.spot.home) {
            h.away = chored;
        }
    }

    /// Whether something at (`x`, `z`), `r` metres about, may be in the picture: within drawing
    /// distance and ahead of the camera (with room for a wide screen), or so close to it that a
    /// turn would show it. Walls are not counted: behind a house is still in sight. Things that
    /// should not pop in or out in view (the cob going off his tether, a scene's people and props
    /// coming and going) wait until this is false.
    pub(crate) fn in_sight(&self, x: f32, z: f32, r: f32) -> bool {
        // (the camera the last frame was drawn from: a story shot's, or the follow camera as it
        // was then, not as a later sub-step of the simulation has moved it)
        let (pos, target, fov) = self.view.unwrap_or((self.cam.pos, self.cam.target, self.cam.fov));
        let c = Seen { pos, target, fov };
        let (dx, dz) = (x - c.pos.x, z - c.pos.z);
        let d = dx.hypot(dz);
        if d < r + 8.0 {
            return true;
        }
        if d > SIGHT + r {
            return false;
        }
        let f = c.target - c.pos;
        let flat = f.x.hypot(f.z);
        // looking (nearly) straight down, everything round about is in the picture
        if flat < 0.5 * f.norm() {
            return true;
        }
        // half the width of the picture at its widest (21:9), plus the thing's own size and a margin
        let half = ((c.fov * 0.5).tan() * 2.4).atan() + (r / d).min(1.0).asin() + 0.15;
        let cos = (dx * f.x + dz * f.z) / (d * flat);
        half >= PI || cos > half.cos()
    }

    /// Counts horses and traps in traffic that come or go while the camera can see where they
    /// are (a new one there, or one seen last step and gone now): the harness's `trap_pops`,
    /// which should stay 0. (One that stops being driven, or is taken, is not counted.)
    pub(crate) fn watch_traps(&mut self) {
        let max = self.cars.iter().map(|c| c.id).max().unwrap_or(0);
        // (a cut to another shot, or a jump, is a new picture: nothing popped in it)
        let (pos, target, _) = self.view.unwrap_or((self.cam.pos, self.cam.target, self.cam.fov));
        let (p0, t0) = self.trap_cam;
        let cut = (pos - p0).norm() > 6.0 || ((target - pos).normalize() - (t0 - p0).normalize()).norm() > 0.35;
        self.trap_cam = (pos, target);
        for id in std::mem::take(&mut self.trap_seen) {
            if !cut && !self.cars.iter().any(|c| c.id == id) {
                self.trap_pops += 1;
            }
        }
        let seen: Vec<(u32, bool)> = self.cars.iter().filter(|c| c.is_trap() && c.driver == crate::sim::Driver::Ai).map(|c| (c.id, self.in_sight(c.x, c.z, 3.0))).collect();
        for (id, s) in seen {
            if s {
                if id > self.trap_max && self.trap_max > 0 && !cut {
                    self.trap_pops += 1;
                }
                self.trap_seen.push(id);
            }
        }
        self.trap_max = self.trap_max.max(max);
    }

    /// The coursing field nearest the player, if one is loaded.
    pub fn nearest_course(&self) -> Option<usize> {
        let (px, pz) = (self.player.x, self.player.z);
        (0..self.courses.len()).min_by(|a, b| {
            let d = |i: &usize| (self.courses[*i].spot.x - px).hypot(self.courses[*i].spot.z - pz);
            d(a).total_cmp(&d(b))
        })
    }

    /// Harness: where to stand to look at the nearest horse (`what` = "horse", a loose one with
    /// "loose"), coursing field ("course") or horse and trap in traffic ("trap"). Searches the
    /// map outwards, so it works before the place has been loaded.
    pub fn find_place(&self, what: &str) -> Option<(f32, f32, f32)> {
        let (px, pz) = (self.player.x, self.player.z);
        if what == "trap" {
            return self.cars.iter().filter(|c| c.is_trap() && c.driver == crate::sim::Driver::Ai).map(|c| (c.x, c.z, (c.x - px).hypot(c.z - pz))).min_by(|a, b| a.2.total_cmp(&b.2)).map(|c| (c.0 + 6.0, c.1 + 6.0, 0.0));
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
                ("green", "green") if hash(k as i32, 4, 93) % 2 == 0 => v.push((p.x + 8.0, p.z + 4.0, (-2.0f32).atan2(-8.0))),
                _ => {}
            }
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

#[cfg(test)]
mod tests {
    use crate::grid::cell_of;
    use super::*;
    use crate::sim::Input;

    fn at(what: &str) -> Sim {
        let mut s = Sim::new(8);
        let (x, z, _) = s.find_place(what).unwrap_or_else(|| panic!("no {what} on the map"));
        s.player.x = x;
        s.player.z = z;
        s.world.ensure(x, z, 10_000);
        s.absorb_fresh_cells();
        s
    }

    #[test]
    fn there_are_horses_about_the_camp_and_in_the_fields() {
        // by the wagon: the player's cob and a neighbour's mare, and one on the next green
        let s = Sim::new(8);
        assert!(s.horses.iter().any(|h| h.spot.home));
        assert!(s.horses.iter().filter(|h| (h.x + 40.0).hypot(h.z + 40.0) < 45.0).count() >= 2);
        // (and a cob tethered on one of the town's greens)
        assert!(crate::roads::net().layout.places.iter().enumerate().any(|(k, p)| p.kind == "green" && crate::math::hash(k as i32, 4, 93) % 2 == 0));
        // more than one coat about
        let s = at("loose");
        let mut coats: Vec<u8> = s.horses.iter().map(|h| h.spot.coat).collect();
        coats.sort();
        coats.dedup();
        assert!(coats.len() >= 2, "coats: {:?}", coats);
        assert!(s.horses.iter().any(|h| (h.spot.scale - 1.0).abs() > 0.03));
    }

    #[test]
    fn loose_horses_wander_and_stay_in_their_field() {
        let mut s = at("loose");
        let cell = cell_of(s.player.x, s.player.z - 20.0);
        let (cx, cz) = block_center(cell.0, cell.1);
        let start: Vec<(u32, f32, f32)> = s.horses.iter().filter(|h| h.cell == cell).map(|h| (h.id, h.x, h.z)).collect();
        assert!(start.len() >= 2, "{} horses in the field", start.len());
        let mut moved = 0.0f32;
        let mut top = 0.0f32;
        for _ in 0..(60 * 120) {
            s.step(&Input::default(), 1.0 / 60.0);
            for h in s.horses.iter().filter(|h| h.cell == cell) {
                assert!((h.x - h.spot.x).hypot(h.z - h.spot.z) < h.spot.roam + 12.0, "horse out of its field at {}, {}", h.x - cx, h.z - cz);
                top = top.max(h.speed);
            }
        }
        for (id, x, z) in start {
            let h = s.horses.iter().find(|h| h.id == id).unwrap();
            moved = moved.max((h.x - x).hypot(h.z - z));
            assert!((h.x - h.spot.x).hypot(h.z - h.spot.z) < h.spot.roam + 14.0);
        }
        assert!(moved > 2.0, "nothing wandered: {} m", moved);
        assert!(top > 0.8 && top < 4.0, "top speed {} m/s", top);
        // tethered ones never move
        let s2 = Sim::new(8);
        let home = s2.horses.iter().find(|h| h.spot.home).unwrap();
        assert_eq!((home.x, home.z), (home.spot.x, home.spot.z));
    }

    #[test]
    fn the_hare_always_gets_away() {
        let mut s = at("course");
        let i = s.nearest_course().expect("a coursing field");
        let (len, half) = (s.courses[i].spot.len, s.courses[i].spot.half);
        for run in 0..6 {
            s.courses[i].start();
            let (mut top, mut t, mut out_t) = (0.0f32, 0.0f32, 0.0f32);
            let mut phases = vec![];
            loop {
                s.step(&Input::default(), 1.0 / 60.0);
                t += 1.0 / 60.0;
                let c = &s.courses[i];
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
            let c = &s.courses[i];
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
