//! Engine-independent game simulation: vehicles, people, police response, weapons.
use crate::footing::{self, Asker, Hint};
use crate::math::{V3, v3};
use crate::ragdoll::{CarSnap, Ragdoll};
use crate::world::*;
use std::f32::consts::PI;
use crate::grid::cell_of;
use crate::math::{Rng, hash, wrap_angle};
pub use crate::look::{CastId, FolkId, Look};

mod cars;
pub use cars::*;
mod people;
pub use people::*;
mod police;
pub use police::*;
mod hazards;
pub use hazards::*;
mod camera;
pub use camera::*;
/// Round a vehicle to its door and out beside it, and how far into it he went.
pub(crate) mod doors;
pub(crate) mod graph;
pub(crate) mod parking;
/// MOTO: how the scrambler goes (`CarKind::Moto`).
pub mod moto;
/// PLANT: how the building site's dumper goes, and its skip (`CarKind::Dumper`).
pub mod dumper;
/// The horsebox: how it goes, its ramp and its stalls (`CarKind::Horsebox`).
pub mod horsebox;
/// FARM: how the farm's pickup goes (`CarKind::Pickup`).
pub mod pickup;
/// FARM: how the farm's quad goes (`CarKind::Quad`).
pub mod quad;
/// SCOOTERS: how the mobility scooter goes, and the old lads who ride them on the pavements
/// (`CarKind::Scooter`).
pub mod scooter;
/// FARM: how the farm's tractor goes (`CarKind::Tractor`).
pub mod tractor;
/// FARM: the farm's trailer and how it follows what tows it (`CarKind::Trailer`).
pub mod trailer;
/// MOVES: sprint, high jump and dodge rolls on foot.
pub mod moves;
/// MANTLE: the climb up onto a wall or a car's roof, in its own time.
pub mod mantle;
/// CARRY: room for the pram, the trolley, the shopping and the busker's case.
pub mod carry;
pub use carry::{case_at, gear_at, Capsule, Give};
/// The town bus: traffic on a route, with stops.
pub mod bus;
/// The people at places: who stands, sits, queues or drinks where, by the part of the day.
pub mod crowd;
/// CUES: what a director outside the simulation asks of it (the story).
mod cue;
mod hunt;
pub use cue::Cued;
pub use cue::Mode;
pub(crate) use cue::{CarCue, CarRole, CastCue, Cue, DriverCue, FightCue, GangCue, Handed, HimCue, HorseCue, JobCue, PropCue, Put, Reply, Still, TownCue};
mod way;
mod rescue;
pub use rescue::Rescues;
mod response;
pub(crate) use response::AT_HIM;
mod trap_feel;
pub(crate) use trap_feel::{BoxAct, BoxActs, Held, TrapFeel, TrapHeld};
/// The dice, a stream for each subsystem.
mod rngs;
pub(crate) use rngs::Rngs;
/// What the features keep with the world, each its own.
mod parts;
/// The systems the simulation is handed to run.
mod systems;
pub(crate) use systems::{Event, Fighting, Hear, Kept, Keys, Lost, Solid, Stood, Systems};
/// POPS: what comes or goes near the camera in view (the harness's `pops`).
pub(crate) mod pops;
mod shown;
/// What may be known of it from outside: the questions.
mod known;
pub(crate) mod progress;
pub use progress::Progress;
pub(crate) use progress::{KIT_COB, KIT_FEED, KIT_HARNESS, KIT_PAINT, KIT_WHEEL, UP_SPRINGS};
pub use known::{Him, Known, Looks, Shot};
/// The town as the renderer and the shell's snapshot read it: everything, to look at.
mod posing;
pub use posing::Posing;
/// The back door for the harness's commands and the tests.
mod rig;
/// A feature's own people and vehicles: the handle it holds them by.
mod mine;
pub(crate) use mine::Mine;
/// What a feature asks of the people, the vehicles and him that are not its own.
mod verbs;
/// Tyres let down by a stinger's spikes.
mod tyres;
pub use tyres::Tyres;
/// Him as a trap driver's guest: sat beside, set down (`ride.rs` says when).
mod guest;
pub(crate) use guest::THROWN;
/// Struck by hand: shoved along, put on the floor, running from it (`fight.rs` says when).
mod struck;
pub(crate) use struck::{Floored, Whom};
#[cfg(test)]
mod traffic_tests;
#[cfg(test)]
mod lip_tests;
#[cfg(test)]
mod camp_tests;
#[cfg(test)]
mod garden_tests;
#[cfg(test)]
mod police_tests;

// ---------------------------------------------------------------------------------------------
// Data
// ---------------------------------------------------------------------------------------------

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub(crate) fwd: f32,
    pub(crate) strafe: f32,
    pub(crate) sprint: bool,
    pub(crate) jump: bool,
    pub(crate) fire: bool,
    pub(crate) use_pressed: bool,
    pub(crate) weapon: Option<usize>,
    pub(crate) wheel: i32,
    pub(crate) mdx: f32,
    pub(crate) mdy: f32,
    /// Abandon the current job (X).
    pub(crate) cancel: bool,
    // BOXING HOOK: the fighting keys (`fight.rs`): the rear hand (held), square up (Q), slip or
    // duck (C), shove (V), put a gun away (G). The last four are presses.
    pub(crate) alt: bool,
    pub(crate) lock: bool,
    pub(crate) slip: bool,
    pub(crate) shove: bool,
    pub(crate) holster: bool,
    /// MOVES: a roll asked for this frame: 1 left, 2 right, 4 the roll key Z (left or right with A or D held, else forward).
    pub(crate) roll: u8,
    /// STEALTH: T throws a bolt where he looks (`stealth.rs`). (C, `slip`, crouches when his hands are down.)
    pub(crate) throw: bool,
}

pub enum Fx {
    Water { p: V3 },
    Explosion { p: V3, size: f32 },
    Smoke { p: V3, dark: bool },
    Fire { p: V3 },
    /// A small flame: a camp fire in its hearth (`story` `burn ... low`, `act kindle`), `k` how
    /// far it has taken, 0..1 (a fire just catching is a flicker of small tongues and little light).
    Hearth { p: V3, k: f32 },
    Spark { p: V3 },
    Blood { p: V3 },
    Tracer { a: V3, b: V3, cop: bool },
    Sound { name: &'static str, vol: f32 },
    /// A sound from somewhere about: how loud, and from which side of the camera (-1 left, 1 right).
    SoundAt { name: &'static str, vol: f32, pan: f32 },
    Toast(String),
    Big(String, String),
    ClearBig,
    Hurt,
}

pub struct Sim {
    /// The systems it runs: handed in by whoever made it (`Sim::with`; `sim/systems.rs`).
    systems: &'static Systems,
    /// The map as built so far: private to `sim/` (M34 (c5)). Outside it what is solid is asked
    /// of `Known::world()`, the town is made somewhere by `make_town_at`, the renderer takes
    /// the tiles made and dropped by `take_tiles`, and the tests reach it through `rig()`.
    world: World,
    /// The dice, a stream for each subsystem (`rngs.rs`).
    pub(crate) rngs: Rngs,
    pub(crate) time: f32,
    /// Him, every vehicle and everybody: private to `sim/` (M34 (j)). Outside it they are read
    /// by a question (`Known`), posed from `posing()`, changed by a verb or a cue, held by a
    /// `Mine`, and reached by the harness and the tests through `rig()`.
    player: Player,
    cars: Vec<Car>,
    humans: Vec<Human>,
    pub(crate) rockets: Vec<Rocket>,
    pub(crate) pickups: Vec<Pickup>,
    pub(crate) props: Vec<Prop>,
    /// Broken hydrants: (x, z, seconds left)
    pub(crate) jets: Vec<(f32, f32, f32)>,
    pub(crate) skid: f32,
    scream_cd: f32,
    pub(crate) heli: Heli,
    pub(crate) heat: Heat,
    /// STORY HOOK: the police stood down, him shielded, and where he goes back to (police.rs).
    pub(crate) asked: Asked,
    /// PLAY-AS HOOK: Ladjo, put by while the player is somebody else (`Sim::play_as`).
    pub(crate) kept: Option<Box<people::Kept>>,
    /// Seconds of the fade back in after going down (`down_fade`).
    wake_t: f32,
    /// How many tiles each step builds round him (`stream_tiles`): one for a `Sim` stepped on its
    /// own (the tests, a step to a frame); none under `App`, which builds one a frame itself, so
    /// that a frame of several sub-steps still builds only one.
    pub(crate) tiles_each_step: usize,
    /// Where he was when the tiles were last streamed: which way he is going.
    tiles_at: (f32, f32),
    /// The safety net under the ground (`sim/rescue.rs`): how often it caught something.
    pub(crate) rescues: Rescues,
    /// The camera: private to `sim/` (M34 (c5)). Outside it the picture is asked of
    /// `Known::shot()` and the way he looks of `looks()`; the follow camera is pointed by
    /// `look_along` and `tilt`, shaken by `shake`, and whoever has the picture for a frame (a
    /// scene's shot, a photo mode, the fight's hold on the pair) gives it by `frame`.
    cam: Cam,
    /// What is to be seen and heard this frame (`sim/shown.rs`: `Sim::show`).
    fx: Vec<Fx>,
    pub(crate) prompt: &'static str,
    pub(crate) district: String,
    pub(crate) discovered: std::collections::HashSet<String>,
    /// His standing and belongings, and the note that they want saving (`sim/progress.rs`).
    pub(crate) progress: Progress,
    /// Horses on greens and in pastures, and the coursing fields (see animals.rs).
    /// The level crossings closed for a train (`signals.rs`); the signals run on `time` alone.
    pub(crate) closings: crate::roads::signals::Closings,
    next_id: u32,
    /// STORY HOOK: stretches of road a story scene keeps clear (x, z, radius, traps only): no
    /// traffic is sent onto a road through one, nor passers-by, while it runs; with `traps only`,
    /// no horse and trap, the cars and people as ever (`story::Director`).
    pub(crate) closed: Vec<(f32, f32, f32, bool)>,
    /// STORY HOOK: where a scene's people stand and the camera of a cut scene or a conversation
    /// is (x, z, radius): the loose horses keep out (animals.rs), set by the director each frame.
    pub(crate) keep_clear: Vec<(f32, f32, f32)>,
    respawn_t: f32,
    busted: bool,
    pub(crate) spawn_t: f32,
    pub(crate) dispatch_t: f32,
    clean_t: f32,
    /// Anything that came, went or jumped within 80 m of the camera in view (`Sim::watch_pops`),
    /// and the horses and traps that came or went anywhere in it (`Sim::watch_traps`).
    pub(crate) pops: pops::Pops,
    /// The camera the last frame was drawn from (position, target, field of view): what
    /// `in_sight` asks about. Set by the app each frame; the follow camera when not set (tests).
    pub(crate) view: Option<(V3, V3, f32)>,
    /// Hour of the day, 0-24 (the application sets it; it decides who is about, `crowd.rs`).
    pub(crate) hour: f32,
    /// The people at places: the blocks filled, and who stays where (`crowd.rs`).
    pub(crate) crowd: crate::sim::crowd::Crowd,
    /// STORY HOOK: how a story scene has the townspeople act (`gesture.rs`).
    pub(crate) acting: crate::gesture::Acting,
    /// GANG HOOK: Mallone's organisation (`gang.rs`).
    /// The secrets he has found, one bit each (`clocks::FOUND_CLOCKS`); saved as `fd=`.
    pub(crate) finds: u32,
    /// What the features whose systems run inside the step keep with the world, each its
    /// own (`sim/parts.rs`): the simulation holds them and cannot see into them.
    pub(crate) parts: parts::Parts,
    /// STEALTH HOOK: the warehouse's guards, dogs, doors and distractions (`stealth.rs`).
    /// The cars left at the kerbs of the loaded cells (`sim/parking.rs`).
    pub(crate) parking: parking::Parking,
    /// A line somebody in the world asks to say in passing: (who, the line's key in a `barks`
    /// scene); the story's director says it when nothing else is being said (`days.rs`).
    /// Asked for, taken and taken back by a cue (`Cue::Bark`, `Barks`, `BarkBack`), by the
    /// features as by the story: nothing else writes it.
    pub(crate) bark_ask: Option<(&'static str, &'static str)>,
}

use crate::math::lerp_angle;
use crate::math::smooth01;

/// Metres he must be into a district, every way round, before its name comes up.
const DISTRICT_MARGIN: f32 = 8.0;

// ---------------------------------------------------------------------------------------------
// Simulation
// ---------------------------------------------------------------------------------------------

impl Sim {
    /// A simulation that runs these systems (the shell's list: `app/systems.rs`).
    pub(crate) fn with(seed: u32, systems: &'static Systems) -> Self {
        let mut s = Sim {
            systems,
            world: World::new(crate::town::gen_cell),
            rngs: Rngs::new(seed),
            time: 0.0,
            player: Player {
                x: -70.4,
                z: 14.5,
                y: 0.0,
                vy: 0.0,
                heading: -PI / 2.0,
                hp: 100.0,
                armor: 0.0,
                car: None,
                dead: false,
                cash: 0,
                weapon: 0,
                ammo: [-1, 400, 40, 10],
                cd: 0.0,
                aim_t: 0.0,
                phase: 0.0,
                speed: 0.0,
                kx: 0.0,
                kz: 0.0,
                hit_cd: 0.0,
                vx: 0.0,
                vz: 0.0,
                regen_t: 0.0,
                fire_latch: false,
                rag: None,
                step_t: 0.0,
                board: None,
                perf: Default::default(),
                moves: Default::default(),
                look: None,
                carry: false,
                through: Default::default(),
            },
            cars: vec![],
            humans: vec![],
            rockets: vec![],
            pickups: vec![],
            props: vec![],
            jets: vec![],
            skid: 0.0,
            scream_cd: 0.0,
            heli: Heli::default(),
            heat: Heat::default(),
            asked: Asked::default(),
            kept: None,
            wake_t: 0.0,
            tiles_each_step: 1,
            tiles_at: (0.0, 0.0),
            rescues: Rescues::default(),
            cam: Cam { yaw: -PI / 2.0, pitch: 0.28, pos: v3(-65.0, 3.0, 14.5), target: v3(-70.4, 1.6, 14.5), dist: 5.2, idle: 9.0, shake: 0.0, fov: 58f32.to_radians(), lift: 0.0, framing: Default::default() },
            fx: vec![],
            prompt: "",
            district: String::new(),
            discovered: Default::default(),
            progress: Default::default(),
            closings: Default::default(),
            next_id: 1,
            closed: vec![],
            keep_clear: vec![],
            respawn_t: 0.0,
            busted: false,
            spawn_t: 0.0,
            dispatch_t: 0.0,
            pops: Default::default(),
            view: None,
            clean_t: 0.0,
            hour: 6.25,
            crowd: Default::default(),
            acting: Default::default(),
            finds: 0,
            parts: Default::default(),
            parking: Default::default(),
            bark_ask: None,
        };
        s.reseed(seed);
        s.world.ensure(s.player.x, s.player.z, 10_000);
        s.absorb_fresh_cells();
        // a ride waiting at the curb
        // on the road graph Garth Road is narrower: the kerb, and the pavement he stands on, are further in
        let kerb = -75.0;
        s.player.x = -72.7;
        let id = s.spawn_car(CarKind::Sports, kerb, 16.0, 0.0, 0xb01c1c);
        if let Some(c) = s.car_mut(id) {
            c.pristine = false;
            c.own = 1;
        }
        for _ in 0..16 {
            s.spawn_traffic(true);
        }
        for _ in 0..34 {
            s.spawn_ped(true);
        }
        s.player.y = footing::at(s.player.x, s.player.z, Asker::Walker, Hint::NONE).y;
        s.cam.pos.y += s.player.y;
        s.cam.target.y += s.player.y;
        s.district = district_name(cell_of(s.player.x, s.player.z).0, cell_of(s.player.x, s.player.z).1);
        s.discovered.insert(s.district.clone());
        s.parking_tick(0.0, true);
        s
    }

    pub(crate) fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    pub fn car_index(&self, id: u32) -> Option<usize> {
        self.cars.iter().position(|c| c.id == id)
    }
    fn car_mut(&mut self, id: u32) -> Option<&mut Car> {
        self.cars.iter_mut().find(|c| c.id == id)
    }
    pub fn player_car(&self) -> Option<usize> {
        self.player.car.and_then(|id| self.car_index(id))
    }
    pub(crate) fn snd(&mut self, name: &'static str, x: f32, z: f32, base: f32) {
        let d = (x - self.player.x).hypot(z - self.player.z);
        let vol = base * (1.0 - d / 140.0).max(0.0).powi(2);
        if vol > 0.02 {
            self.fx.push(Fx::Sound { name, vol });
        }
    }

    // ---------------- spawning ----------------

    /// Stands the player at a point facing a heading, out of any vehicle, with the cells round
    /// him made at once (the harness's `place`, `street`, `goto`, `job board`).
    pub(crate) fn stand(&mut self, x: f32, z: f32, h: f32) {
        if let Some(i) = self.player_car() {
            self.cars[i].driver = Driver::None;
            self.cars[i].hb = true;
        }
        self.player.car = None;
        self.player.rag = None;
        self.player.board = None;
        self.player.x = x;
        self.player.z = z;
        self.player.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        self.player.heading = h;
        self.cam.yaw = h + std::f32::consts::PI;
        self.make_town_at(x, z);
        self.parking_tick(0.0, true);
        self.cars.retain(|c| !c.dead);
    }

    /// Builds up to `budget` of the missing tiles round him, those ahead of the way he is going
    /// first (`World::ensure_toward`), and lets in what they hold. Moved further than any vehicle
    /// goes in a frame since last time (a teleport or a cut that did not build the town round
    /// where it put him), everything at once, so that the view never jumps into a hole.
    pub(crate) fn stream_tiles(&mut self, budget: usize) {
        /// Metres between two calls beyond which he jumped rather than went.
        const JUMP: f32 = 30.0;
        let (x, z) = (self.player.x, self.player.z);
        let (dx, dz) = (x - self.tiles_at.0, z - self.tiles_at.1);
        self.tiles_at = (x, z);
        let moved = dx.hypot(dz);
        let dir = if moved > 0.05 {
            (dx, dz)
        } else {
            // standing still: the way he (or what he drives) faces
            let h = self.player_car().map_or(self.player.heading, |i| self.cars[i].h);
            (h.sin(), h.cos())
        };
        self.world.ensure_toward(x, z, dir, if moved > JUMP { usize::MAX } else { budget });
        self.absorb_fresh_cells();
    }

    fn absorb_fresh_cells(&mut self) {
        let fresh = std::mem::take(&mut self.world.fresh);
        for k in fresh {
            self.tell(Event::Fresh(k));
            self.parking.absorb(k);
            let (parked, picks, props) = match self.world.cells.get(&k) {
                Some(c) => (c.parked.clone(), c.pickups.clone(), c.props.clone()),
                None => continue,
            };
            for ps in props {
                let id = self.id();
                self.props.push(Prop { id, kind: ps.kind, color: ps.color, x: ps.x, y: footing::at(ps.x, ps.z, Asker::Walker, Hint::NONE).y, z: ps.z, yaw: ps.yaw, ..Default::default() });
            }
            for (x, z, h) in parked {
                if self.cars.iter().any(|c| (c.x - x).abs() < 5.0 && (c.z - z).abs() < 5.0) {
                    continue;
                }
                // keep the kerb ahead of the starter car clear so the first drive is not a crash
                if (x + 74.0).abs() < 3.8 && (10.0..80.0).contains(&z) {
                    continue;
                }
                let r = self.rngs.parked.f();
                let kind = civilian_kind(r);
                let col = CAR_COLORS[self.rngs.parked.idx(12)];
                self.spawn_car(kind, x, z, h, col);
            }
            for (n, (x, z)) in picks.into_iter().enumerate() {
                let kind = [PickKind::Health, PickKind::Armor, PickKind::Ammo][(hash(k.0, k.1, 40 + n as u32) % 3) as usize];
                let id = self.id();
                self.pickups.push(Pickup { id, kind, x, z, ttl: -1.0, amount: 0, tag: 0 });
            }
        }
    }

    // ---------------- population ----------------

    fn manage(&mut self, dt: f32) {
        self.crowd_manage(dt);
        self.parking_tick(dt, false);
        self.spawn_t -= dt;
        if self.spawn_t <= 0.0 {
            self.spawn_t = 0.35;
            // (the lads on their bikes are not the traffic: `scramblers.rs`)
            let traffic = self.cars.iter().filter(|c| c.driver == Driver::Ai && !c.kind.is_cop() && !c.is_moto()).count();
            if traffic < 16 {
                self.spawn_traffic(false);
            }
            self.bus_manage();
            let peds = self.humans.iter().filter(|h| h.kind == HKind::Ped && !h.dead && self.crowd.stay(h.id).is_none() && !h.actor).count();
            if peds < 34 {
                self.spawn_ped(false);
            }
        }
        self.dispatch_t -= dt;
        if self.dispatch_t <= 0.0 {
            self.dispatch_t = 1.3;
            self.dispatch();
        }
        self.clean_t -= dt;
        if self.clean_t <= 0.0 {
            self.clean_t = 0.5;
            let (px, pz) = (self.player.x, self.player.z);
            let pcar = self.player.car;
            let lvl = self.heat.level;
            for c in self.cars.iter_mut() {
                if Some(c.id) == pcar || ((c.own > 0 || c.job) && !c.wreck) {
                    continue;
                }
                let d = (c.x - px).hypot(c.z - pz);
                let loaded = self.world.cells.contains_key(&cell_of(c.x, c.z));
                let chase = c.ai.as_ref().map_or(false, |a| a.chase) && lvl > 0;
                let lim = match (c.driver, c.pristine) {
                    // (a shell its owner left standing: `Sim::burn_out`)
                    _ if c.kept => 1.0e9,
                    (Driver::Ai, _) if chase => 330.0,
                    (Driver::Ai, _) => 260.0,
                    (_, true) => 1.0e9,
                    _ => 300.0,
                };
                if d > lim || !loaded {
                    c.dead = true;
                }
            }
            for h in self.humans.iter_mut() {
                let d = (h.x - px).hypot(h.z - pz);
                // (people at places are kept and let go block by block: `crowd_manage`)
                let lim = if self.crowd.stay(h.id).is_some() || h.actor { 1.0e9 } else if h.kind == HKind::Ped { 230.0 } else { 130.0 };
                if d > lim || (h.dead && h.dead_t > 25.0) || (!h.actor && !self.world.cells.contains_key(&cell_of(h.x, h.z))) {
                    h.remove = true;
                }
            }
            self.pickups.retain(|p| self.world.cells.contains_key(&cell_of(p.x, p.z)));
            self.props.retain(|p| p.keep || self.world.cells.contains_key(&cell_of(p.x, p.z)));
        }
        // (the harness counts parked cars and traffic taken away in view within 150 m of him:
        // there should be none. Farther, a teleport leaves the camera behind for a frame.)
        let (px, pz) = (self.player.x, self.player.z);
        let lens = std::mem::take(&mut self.parking.lens);
        let gone = self.cars.iter().filter(|c| c.dead && !c.wreck && ((c.kerb && c.asleep) || c.driver == Driver::Ai) && !lens.contains(&c.id) && (c.x - px).hypot(c.z - pz) < 150.0 && self.in_sight(c.x, c.z, c.kind.spec().len * 0.5)).count();
        self.parking.gone_in_sight += gone as u32;
        self.cars.retain(|c| !c.dead);
        self.humans.retain(|h| !h.remove);
    }

    // ---------------- main step ----------------

    /// One step of play: the systems of every phase (`Phase::ALL`, in order), each phase's in
    /// the order they were handed in (`Systems::steps`).
    pub fn step(&mut self, inp: &Input, dt: f32) {
        let dt = dt.clamp(0.0005, 0.05);
        for phase in Phase::ALL {
            for systems in self.systems.steps {
                for &(p, run) in *systems {
                    if p == phase {
                        run(self, inp, dt);
                    }
                }
            }
        }
    }

    /// The clock, the heat's timers, the map round him, coming back after a death.
    fn step_start(&mut self, dt: f32) {
        // (with the camera the last frame was drawn from: a story shot's, not the follow camera's)
        self.watch_traps();
        self.time += dt;
        self.closings.tidy(self.time);
        // (while a reported crime is fresh the police know where he is: `heat` harness command)
        self.heat.told = (self.heat.told - dt).max(0.0);
        self.heat.seen = self.heat.told > 0.0;
        self.heat.busting = false;
        // STORY HOOK: a scene's beats stand the police down: what heat there was is let go
        // quietly (the cars stop chasing, the officers go back to being people, the chopper leaves)
        // (and with no police asked for: `Asked::no_police`)
        if (self.asked.stand_down || self.asked.no_police) && self.heat.level > 0 {
            self.clear_heat(None);
        }
        self.wake_t = (self.wake_t - dt).max(0.0);

        if self.tiles_each_step > 0 {
            self.stream_tiles(self.tiles_each_step);
        }

        if self.respawn_t > 0.0 {
            self.respawn_t -= dt;
            if self.respawn_t <= 0.0 {
                self.respawn();
                self.world.ensure(self.player.x, self.player.z, 10_000);
                self.absorb_fresh_cells();
            }
        }
    }

    /// The player, from the keys.
    fn step_player(&mut self, inp: &Input, dt: f32) {
        if !self.player.dead {
            // (whoever has his keys first: at a work board the number keys pick from its list
            // instead of changing weapon; the tests and the harness can let him fight by himself)
            let pin = self.keys_for(inp);
            self.update_player(&pin, dt);
        }
    }

    /// The cars driven and moved, and the player with the one he is in.
    fn step_cars(&mut self, dt: f32) {
        for i in 0..self.cars.len() {
            self.car_ai(i, dt);
        }
        for i in 0..self.cars.len() {
            self.car_physics(i, dt);
        }
        self.collide_cars();
        self.keep_above_ground();

        self.skid = 0.0;
        if let Some(i) = self.player_car() {
            let c = &self.cars[i];
            let vl = (-c.vx * c.h.cos() + c.vz * c.h.sin()).abs();
            let braking = if c.hb && c.speed() > 6.0 { 0.7 } else { 0.0 };
            self.skid = if c.is_trap() || (c.is_moto() && c.soft) { 0.0 } else { ((vl - 2.5) / 8.0).clamp(0.0, 1.0).max(braking) * if c.x > BEACH0 && footing::at(c.x, c.z, Asker::Walker, Hint::NONE).kind != footing::Kind::Pier { 0.3 } else { 1.0 } };
            let p = &mut self.player;
            p.x = c.x;
            p.z = c.z;
            p.y = c.y();
            p.vx = c.vx;
            p.vz = c.vz;
            p.heading = c.h;
            p.speed = c.speed();
        }
    }

    /// The ragdolls, his and theirs, and the townspeople and police.
    fn step_people(&mut self, dt: f32) {
        self.scream_cd -= dt;
        let snaps: Vec<CarSnap> = self.cars.iter().map(|c| CarSnap { x: c.x, z: c.z, sh: c.h.sin(), ch: c.h.cos(), off: c.off, rad: c.rad, vx: c.vx, vz: c.vz, top: c.y() + 0.34 + c.kind.spec().h + 0.5, hl: c.kind.spec().len * 0.5, hw: c.kind.spec().w * 0.5 }).collect();
        if let Some(mut rd) = self.player.rag.take() {
            rd.step(&self.world, &snaps, dt);
            let hp = rd.hips();
            let p = &mut self.player;
            p.x = hp.x;
            p.z = hp.z;
            p.y = footing::at(hp.x, hp.z, Asker::Walker, Hint::NONE).y;
            p.vx = 0.0;
            p.vz = 0.0;
            p.kx = 0.0;
            p.kz = 0.0;
            p.vy = 0.0;
            p.speed = 0.0;
            let mut up = false;
            if !p.dead {
                rd.t -= dt;
                if rd.t <= 0.0 && (rd.rest > 0.2 || rd.t < -1.5) {
                    p.heading = rd.heading();
                    up = true;
                }
            }
            if !up {
                p.rag = Some(rd);
            }
        }
        for i in 0..self.humans.len() {
            let mut h = std::mem::take(&mut self.humans[i]);
            h.hit_cd -= dt;
            if let Some(rd) = h.rag.as_mut() {
                if rd.frozen && rd.under(&snaps) {
                    // a vehicle come onto a body left lying puts it out from under it
                    rd.frozen = false;
                }
                if !rd.frozen {
                    rd.step(&self.world, &snaps, dt);
                }
                let hp = rd.hips();
                h.x = hp.x;
                h.z = hp.z;
                h.y = footing::at(hp.x, hp.z, Asker::Walker, Hint::NONE).y;
                h.kx = 0.0;
                h.kz = 0.0;
                h.vy = 0.0;
                h.speed = 0.0;
                if h.dead {
                    h.dead_t += dt;
                    if rd.rest > 2.5 || h.dead_t > 9.0 {
                        rd.frozen = true;
                    }
                } else {
                    rd.t -= dt;
                    if rd.t <= 0.0 && (rd.rest > 0.25 || rd.t < -2.0) {
                        h.heading = rd.heading();
                        h.rag = None;
                        h.stuck_t = 0.0;
                        h.lx = h.x;
                        h.lz = h.z;
                        if h.kind == HKind::Ped {
                            h.panic = 7.0;
                            h.threat = (self.player.x, self.player.z);
                            h.node = None;
                        }
                    }
                }
            } else if h.dead {
                h.dead_t += dt;
                Self::move_human(&self.world, &mut h, 0.0, 0.0, dt);
            } else if h.actor {
                // STORY HOOK: a story scene's people are moved by the director (story/director.rs)
            } else if self.systems.fight.moves(self, &mut h, dt) {
                // BOXING HOOK: squared up or fighting (fight.rs)
            } else if h.posted {
                // STEALTH HOOK: the warehouse's guards are moved by stealth.rs
            } else if h.kind == HKind::Ped {
                self.ped_update(&mut h, dt);
            } else {
                self.cop_update(&mut h, dt);
            }
            self.humans[i] = h;
        }
    }

    /// The heat's bookkeeping: busted, or lost.
    fn step_heat(&mut self, dt: f32) {
        self.nick_floored();
        if self.heat.level > 0 && !self.player.dead {
            if self.heat.busting {
                self.heat.bust_t += dt;
                if self.heat.bust_t > 1.3 {
                    self.end_run(true);
                }
            } else {
                self.heat.bust_t = 0.0;
            }
            if self.heat.seen {
                self.heat.unseen = 0.0;
            } else {
                self.heat.unseen += dt;
                if self.heat.unseen > 7.0 + self.heat.level as f32 * 3.0 {
                    self.clear_heat(Some("MUSKRA'S LOST"));
                }
            }
        }
    }

    /// What the use key would do (`prompt`; a feature's, `Systems::prompts`, before the
    /// vehicle's), and a new patch found.
    fn step_prompts(&mut self) {
        self.prompt = "";
        if !self.player.dead {
            let mount = self.mount();
            if matches!(mount, Mount::Driven(_)) {
                // DRIVEN HOOK: a passenger: nothing to do with his hands
            } else if matches!(mount, Mount::Riding(_)) {
                // up beside somebody else's driver: F gets him down at any pace (the driver
                // pulls up for him first)
                self.prompt = "Get down";
            } else if let Some(i) = self.player_car() {
                if self.player.speed < 2.0 {
                    self.prompt = match self.cars[i].kind {
                        CarKind::Trap => "Get down",
                        CarKind::Moto => "Get off the bike",
                        CarKind::Tractor => "Get down off the tractor",
                        CarKind::Quad => "Get off the quad",
                        CarKind::Dumper => "Get down off the dumper",
                        CarKind::Scooter => "Get off the scooter",
                        _ => "Exit vehicle",
                    };
                }
            } else if self.player.board.is_none() {
                let (px, pz) = (self.player.x, self.player.z);
                let near = self.cars.iter().enumerate().filter(|(_, c)| !c.wreck && c.burn < 0.0 && !c.unhitched).map(|(i, c)| ((c.x - px).hypot(c.z - pz), c.kind, i)).filter(|c| c.0 < 4.4).min_by(|a, b| a.0.total_cmp(&b.0));
                // (the rule `cordon`: none in a fight with the police; else what F would use)
                let near = near.filter(|_| !response::on() || !self.in_police_fight());
                if let Some((_, kind, i)) = near {
                    self.prompt = match kind {
                        // somebody else's trap, with them on it: a ride, not a theft
                        CarKind::Trap if self.cars[i].gives_rides() => {
                            if trap_driver_woman(self.cars[i].id) {
                                "Get up beside her"
                            } else {
                                "Get up beside him"
                            }
                        }
                        CarKind::Trap => "Get on the trap",
                        CarKind::Moto => "Get on the bike",
                        CarKind::Tractor => "Get up on the tractor",
                        CarKind::Quad => "Get on the quad",
                        CarKind::Dumper => "Get up on the dumper",
                        CarKind::Scooter => "Get on the scooter",
                        _ => ENTER_VEHICLE,
                    };
                }
                // the features' (a fight to be had, a shop door ...): the first that has one
                if let Some(p) = self.systems.prompts.iter().flat_map(|s| s.iter()).find_map(|f| f(self)) {
                    self.prompt = p;
                }
            }
        }
        // a new patch once he is properly in it: the name where he stands and a few metres round
        // him all agree (no flicking back and forth along a boundary); and no toasts while a
        // story scene is on (a new patch is found when he comes back to it in his own time)
        let at = |x: f32, z: f32| {
            let (ci, cj) = cell_of(x, z);
            district_name(ci.min(5), cj)
        };
        let (px, pz) = (self.player.x, self.player.z);
        let name = at(px, pz);
        let m = DISTRICT_MARGIN;
        let settled = || self.district.is_empty() || [(m, 0.0), (-m, 0.0), (0.0, m), (0.0, -m)].iter().all(|(dx, dz)| at(px + dx, pz + dz) == name);
        if name != self.district && settled() {
            self.district = name.clone();
            if self.asked.stand_down {
                // (quiet)
            } else if self.discovered.insert(name.clone()) {
                let bonus = 20;
                self.player.cash += bonus;
                self.fx.push(Fx::Toast(format!("NEW PATCH: {}  +\u{a3}{}", name.to_uppercase(), bonus)));
                self.fx.push(Fx::Sound { name: "discover", vol: 1.0 });
            } else {
                self.fx.push(Fx::Toast(name.to_uppercase()));
            }
        }
    }
}

/// The phases of a step (`Sim::step`), in the order they run. A system names its phase when it
/// registers (`Systems::steps`); within a phase the systems run in the order they are
/// registered. The told golden (`app/tests.rs`) pins the order: add a phase only where the
/// order needs one, and say what is in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    /// The clock, the heat's timers, the map round him, a respawn.
    Start,
    /// The player, from the keys.
    Player,
    /// The cars driven and moved; the player with the one he is in.
    Cars,
    /// The ragdolls, the townspeople and the police.
    People,
    /// The features that act on them: the boxing, the gang, prejudice, a ride, stealth.
    Features,
    /// People and gear against the cars and the street furniture.
    Contact,
    /// People, props and gear set apart again.
    Settle,
    /// The helicopter, the rockets, the pickups.
    Hazards,
    /// What is kept and let go round him (`manage`).
    Manage,
    Animals,
    Jobs,
    /// Busted, or lost.
    Heat,
    /// What the use key would do; a new patch found.
    Prompts,
    Camera,
    /// Last: what this step put down, seen under the same camera (`watch_pops`).
    End,
}

impl Phase {
    pub(crate) const ALL: [Phase; 15] = [
        Phase::Start,
        Phase::Player,
        Phase::Cars,
        Phase::People,
        Phase::Features,
        Phase::Contact,
        Phase::Settle,
        Phase::Hazards,
        Phase::Manage,
        Phase::Animals,
        Phase::Jobs,
        Phase::Heat,
        Phase::Prompts,
        Phase::Camera,
        Phase::End,
    ];
}

/// A system of the step: run once a step in its phase, with the keys and the step's time
/// (clamped, seconds).
pub(crate) type Step = fn(&mut Sim, &Input, f32);

/// A feature's prompt for the use key, if it has one now (`Systems::prompts`).
pub(crate) type Prompt = fn(&mut Sim) -> Option<&'static str>;

/// The use key's prompt by a motor he could get into (the HUD stops showing it once he has
/// learnt it: `firsts::shown`).
pub(crate) const ENTER_VEHICLE: &str = "Enter vehicle";

/// A feature's turn at the use key when he presses it on foot: whether it took it
/// (`Systems::uses`).
pub(crate) type Use = fn(&mut Sim) -> bool;

/// The simulation's own systems.
pub(crate) const STEPS: &[(Phase, Step)] = &[
    (Phase::Start, |s, _, dt| s.step_start(dt)),
    (Phase::Player, |s, inp, dt| s.step_player(inp, dt)),
    (Phase::Cars, |s, _, dt| s.step_cars(dt)),
    (Phase::People, |s, _, dt| s.step_people(dt)),
    (Phase::Contact, |s, _, _| s.humans_vs_cars()),
    // (`sim/carry.rs`: everybody set apart, before the props; the gear after them, `carry::STEPS`)
    (Phase::Settle, |s, _, dt| s.separate_humans(dt)),
    // (`sim/response.rs`: police cars stood apart, and nobody of the police inside a vehicle)
    (Phase::Settle, |s, _, _| s.police_cars_stand_clear()),
    (Phase::Settle, |s, _, _| s.officers_clear_of_cars()),
    (Phase::Settle, |s, _, dt| s.update_props(dt)),
    (Phase::Hazards, |s, _, dt| s.update_heli(dt)),
    (Phase::Hazards, |s, _, dt| s.update_rockets(dt)),
    (Phase::Hazards, |s, _, dt| s.update_pickups(dt)),
    (Phase::Manage, |s, _, dt| s.manage(dt)),
    // (his progress watched for something to save: where it has always been, before the turn of the work)
    (Phase::Jobs, |s, _, dt| s.watch_progress(dt)),
    (Phase::Heat, |s, _, dt| s.step_heat(dt)),
    (Phase::Prompts, |s, _, _| s.step_prompts()),
    (Phase::Camera, |s, inp, dt| s.update_camera(inp, dt)),
    // (at the end: what this step put down is seen under the same camera, so whatever a
    // cut's step brought on is part of the new picture)
    (Phase::End, |s, _, _| s.watch_pops()),
];

/// For the tests: a simulation with the whole game's systems, as the shell makes it. (In test
/// code only: the simulation itself does not know the list.)
#[cfg(test)]
mod whole {
    impl super::Sim {
        pub fn new(seed: u32) -> Self {
            Self::with(seed, &crate::app::systems::ALL)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn finite(s: &Sim) {
        assert!(s.player.x.is_finite() && s.player.z.is_finite());
        for c in &s.cars {
            assert!(c.x.is_finite() && c.z.is_finite() && c.h.is_finite(), "car nan");
        }
        for h in &s.humans {
            assert!(h.x.is_finite() && h.z.is_finite(), "human nan");
        }
    }

    /// What he is on (`Sim::mount`): on his feet, getting in, at the wheel, sat in something
    /// whose driver is not him, getting out, astride a bike; and what each of the three
    /// questions makes of it. (Up beside a trap's driver: `ride.rs`; driven: `driven.rs`.)
    #[test]
    fn what_he_is_on_is_one_answer() {
        let mut s = Sim::new(5);
        s.cars.clear();
        s.humans.clear();
        s.spawn_t = 1.0e9;
        let asks = |s: &Sim| (s.mount().seated(), s.mount().drives(), s.mount().steers());
        assert_eq!((s.mount(), asks(&s)), (Mount::Foot, (None, None, None)));
        let (x, z) = (s.player.x, s.player.z);
        let car = s.spawn_car(CarKind::Hatch, x + 2.5, z, 0.0, 0xffffff);
        s.try_enter();
        assert_eq!((s.mount(), asks(&s)), (Mount::Mounting(car), (None, None, None)));
        let i = s.car_index(car).unwrap();
        s.seat_player(i);
        assert_eq!((s.mount(), asks(&s)), (Mount::Driving(car), (Some(car), Some(car), Some(car))));
        // (as a scene sits him on a bus: its own driver keeps the wheel, the keys are still his)
        s.cars[i].driver = Driver::Ai;
        assert_eq!((s.mount(), asks(&s)), (Mount::Aboard(car), (Some(car), Some(car), Some(car))));
        s.cars[i].driver = Driver::Player;
        s.exit_car();
        assert_eq!(s.mount(), Mount::Mounting(car));
        s.player.board = None;
        let bike = s.spawn_car(CarKind::Moto, x, z + 3.0, 0.0, 0xffffff);
        let j = s.car_index(bike).unwrap();
        s.seat_player(j);
        assert_eq!((s.mount(), asks(&s)), (Mount::Astride(bike), (Some(bike), Some(bike), Some(bike))));
    }

    #[test]
    fn idle_world_runs() {
        let mut s = Sim::new(7);
        let inp = Input::default();
        for _ in 0..3000 {
            s.step(&inp, 1.0 / 60.0);
        }
        finite(&s);
        assert!(s.cars.len() > 10);
        assert!(s.humans.len() > 20);
        // traffic keeps moving
        let moving = s.cars.iter().filter(|c| c.driver == Driver::Ai && c.speed() > 2.0).count();
        assert!(moving >= 5, "moving traffic: {}", moving);
    }

    #[test]
    fn nothing_overlaps() {
        let mut s = Sim::new(9);
        let inp = Input::default();
        let (mut worst_car, mut worst_wall, mut worst_people) = (f32::MAX, 0.0f32, f32::MAX);
        for f in 0..2400 {
            s.step(&inp, 1.0 / 120.0);
            if f < 600 || f % 10 != 0 {
                continue;
            }
            for a in 0..s.cars.len() {
                for b in (a + 1)..s.cars.len() {
                    let d = (s.cars[a].x - s.cars[b].x).hypot(s.cars[a].z - s.cars[b].z);
                    worst_car = worst_car.min(d);
                }
            }
            for h in s.humans.iter().filter(|h| !h.dead && h.rag.is_none()) {
                let (mut x, mut z) = (h.x, h.z);
                if s.world.collide_circle(&mut x, &mut z, 0.2).is_some() {
                    worst_wall = worst_wall.max((x - h.x).hypot(z - h.z));
                }
            }
            for a in 0..s.humans.len() {
                for b in (a + 1)..s.humans.len() {
                    if s.humans[a].rag.is_none() && s.humans[b].rag.is_none() {
                        worst_people = worst_people.min((s.humans[a].x - s.humans[b].x).hypot(s.humans[a].z - s.humans[b].z));
                    }
                }
            }
        }
        // car centres never closer than a car width; nobody inside a wall or each other
        assert!(worst_car > 1.6, "cars overlap: {}", worst_car);
        assert!(worst_wall < 0.05, "human inside wall by {}", worst_wall);
        assert!(worst_people > 0.5, "people overlap: {}", worst_people);
    }

    #[test]
    fn ragdoll_settles_and_gets_up() {
        let mut s = Sim::new(4);
        s.player.kx = 9.0;
        s.player.vy = 4.0;
        s.knock_player(1.2);
        assert!(s.player.rag.is_some());
        let inp = Input::default();
        let mut max_y = 0.0f32;
        for _ in 0..(120 * 6) {
            s.cars.clear();
            s.step(&inp, 1.0 / 120.0);
            if let Some(rd) = s.player.rag.as_ref() {
                for p in rd.p.iter() {
                    assert!(p.x.is_finite() && p.y.is_finite() && p.y > ground_y(p.x, p.z) - 0.2, "ragdoll point {:?}", p);
                    max_y = max_y.max(p.y - ground_y(p.x, p.z));
                }
            }
        }
        assert!(s.player.rag.is_none(), "player never got back up");
        assert!(max_y < 6.0, "ragdoll flew to {}", max_y);
    }

    #[test]
    fn drive_west_generates_new_territory() {
        let mut s = Sim::new(3);
        // get in the starter car
        s.player.x = -71.5;
        s.player.z = 16.0;
        let mut inp = Input { use_pressed: true, ..Default::default() };
        s.step(&inp, 1.0 / 60.0);
        get_in(&mut s);
        // teleport the car onto Moor Road going west out of town, and floor it, kept on its
        // lane (this is about the map, not the driving)
        let n = crate::roads::net();
        let moor = |x: f32, z: f32| n.nearest_where(x, z, 200.0, |_, e| e.class == crate::roads::Class::A && n.names[e.name as usize] == "Moor Road");
        let i = s.player_car().unwrap();
        let h0 = moor(-1700.0, -560.0).unwrap();
        let fwd0 = n.edges[h0.edge as usize].at(h0.s).1[0] < 0.0;
        let (p, hd) = n.lane(h0.edge, h0.s, fwd0);
        (s.cars[i].x, s.cars[i].z, s.cars[i].h) = (p[0], p[1], hd);
        inp = Input { fwd: 1.0, ..Default::default() };
        let start_cells = s.world.cells.len();
        for f in 0..(60 * 60) {
            s.step(&inp, 1.0 / 60.0);
            let _ = f;
            if let Some(i) = s.player_car() {
                s.cars[i].hp = 95.0;
                let c = &mut s.cars[i];
                if let Some(h) = moor(c.x, c.z) {
                    let ed = &n.edges[h.edge as usize];
                    let fwd = ed.at(h.s).1[0] < 0.0;
                    let (q, _) = n.lane(h.edge, (h.s + if fwd { 15.0 } else { -15.0 }).clamp(0.0, ed.len), fwd);
                    c.h = (q[0] - c.x).atan2(q[1] - c.z);
                    let v = c.vx.hypot(c.vz);
                    (c.vx, c.vz) = (c.h.sin() * v, c.h.cos() * v);
                }
            }
            // (nothing else on the road: this is about the map, not the traffic)
            let own = s.player.car;
            s.cars.retain(|c| Some(c.id) == own);
        }
        finite(&s);
        assert!(s.player.x < -2300.0, "player x {}", s.player.x);
        assert!(s.world.cells.contains_key(&cell_of(s.player.x, s.player.z)));
        assert!(s.world.cells.len() <= start_cells + 60);
        assert!(s.discovered.len() >= 2);
    }

    /// Steps until the getting-in or getting-out that is under way has finished.
    fn get_in(s: &mut Sim) -> f32 {
        let mut t = 0.0;
        while s.player.board.is_some() && t < 6.0 {
            s.step(&Input::default(), 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert!(s.player.board.is_none(), "still getting in after {} s", t);
        t
    }

    /// Where `with_vehicle` puts it: the southbound lane of The Front, a long straight street.
    fn front_lane() -> (f32, f32) {
        let n = crate::roads::net();
        let h = n.nearest_where(166.0, -400.0, 40.0, |k, e| e.class.traffic() && n.name(k) == "The Front").expect("The Front");
        let fwd = n.edges[h.edge as usize].at(h.s).1[1] > 0.0;
        let (p, _) = n.lane(h.edge, h.s, fwd);
        (p[0], p[1])
    }

    /// A quiet world with one vehicle of a kind on a long straight street heading south, and
    /// the player standing at its near side (the left: the far side from the driver's door).
    fn with_vehicle(kind: CarKind) -> (Sim, u32) {
        let mut s = Sim::new(3);
        let (x, z) = front_lane();
        s.player.x = x;
        s.player.z = z;
        s.world.ensure(x, z, 10_000);
        s.absorb_fresh_cells();
        s.cars.clear();
        s.humans.clear();
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        let id = s.spawn_car(kind, x, z, 0.0, 0);
        s.player.x = x + kind.spec().w / 2.0 + 0.8;
        s.player.z = z;
        (s, id)
    }

    #[test]
    fn getting_in_and_out_takes_a_moment() {
        for kind in [CarKind::Hatch, CarKind::Van, CarKind::Trap] {
            let (mut s, id) = with_vehicle(kind);
            s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
            assert!(s.player.car.is_none(), "{:?}: in the seat at once", kind);
            let b = s.player.board.clone().expect("getting in");
            assert!(!b.leaving && b.car == id);
            // the stages come in order and he ends up seated, in about a second and well inside four
            let mut seen = vec![];
            let mut t = 0.0;
            while s.player.board.is_some() {
                let st = s.player.board.as_ref().unwrap().stage().0;
                if seen.last() != Some(&st) {
                    seen.push(st);
                }
                s.step(&Input::default(), 1.0 / 60.0);
                t += 1.0 / 60.0;
                assert!(t < 3.0, "{:?}: stuck getting in", kind);
            }
            assert_eq!(seen, vec![BoardStage::Approach, BoardStage::Reach, BoardStage::In], "{:?}", kind);
            assert_eq!(s.player.car, Some(id));
            assert!(t > 0.6 && t < 2.6, "{:?}: took {} s", kind, t);
            assert_eq!(s.cars[0].driver, Driver::Player);
            // and out again: free of the vehicle at once in the rules, on his feet beside it shortly
            s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
            assert!(s.player.car.is_none());
            assert!(s.player.board.as_ref().map_or(false, |b| b.leaving));
            let t = get_in(&mut s);
            assert!(t > 0.3 && t < 1.2, "{:?}: took {} s to get out", kind, t);
            let (r, f) = s.cars[0].to_local(s.player.x, s.player.z);
            assert!(r > kind.spec().w / 2.0 + 0.2 && f.abs() < kind.spec().len / 2.0, "{:?}: got out at {}, {}", kind, r, f);
            // free to walk off
            let z0 = s.player.z;
            for _ in 0..30 {
                s.step(&Input { fwd: 1.0, ..Default::default() }, 1.0 / 60.0);
            }
            let x0 = front_lane().0 + kind.spec().w / 2.0 + 0.8;
            assert!((s.player.x - x0).hypot(s.player.z - z0) > 0.5 || (s.player.z - z0).abs() > 0.5, "{:?}: cannot walk away", kind);
        }
    }

    #[test]
    fn the_driver_gets_in_from_the_right_and_the_trap_from_either_side() {
        // a car heading west has its right-hand side to the north (smaller z); without the rule
        // `doors` he goes round to the driver's door, with it he takes the near one and slides
        // across (`sim/doors.rs`)
        for (rule, side) in [(false, 1.0), (true, -1.0)] {
            crate::compare::set(crate::compare::Rule::Doors, rule);
            let (mut s, _) = with_vehicle(CarKind::Hatch);
            s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
            let b = s.player.board.clone().unwrap();
            assert_eq!(b.side, side, "the rule doors {rule}");
            assert!(rule || b.n >= 3, "he has to go round the car: {:?}", b.path);
        }
        crate::compare::set(crate::compare::Rule::Doors, true);
        let (mut s, _) = with_vehicle(CarKind::Trap);
        s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
        let b = s.player.board.clone().unwrap();
        assert_eq!(b.side, -1.0, "the trap is mounted from the side he is on");
    }

    #[test]
    fn he_walks_round_to_the_trap_step_not_through_the_wheel_or_the_shafts() {
        // the trap in its own frame (right, forward from its middle; the axle is TRAP_AXLE_BACK
        // behind that, `assets/cart.py`): the wheels, the bed, and the shafts with the horse
        let a = -TRAP_AXLE_BACK;
        let solid = |r: f32, f: f32| {
            let wheel = r.abs() > 0.66 && r.abs() < 0.92 && (f - a).abs() < 0.64;
            let bed = r.abs() < 0.64 && f > a - 0.75 && f < a + 0.85;
            let shafts = r.abs() < 0.6 && f > a + 0.85 && f < a + 3.4;
            wheel || bed || shafts
        };
        let (mut s, _) = with_vehicle(CarKind::Trap);
        let (cx, cz, ch) = (s.cars[0].x, s.cars[0].z, s.cars[0].h);
        let mut tried = 0;
        for k in 0..48 {
            for rad in [1.6f32, 2.4, 3.4] {
                let ang = k as f32 / 48.0 * std::f32::consts::TAU;
                s.player.board = None;
                s.player.car = None;
                let c = &mut s.cars[0];
                (c.driver, c.x, c.z, c.h, c.vx, c.vz, c.hb) = (Driver::None, cx, cz, ch, 0.0, 0.0, true);
                let (r, f) = (ang.sin() * rad * 0.8, ang.cos() * rad * 1.6);
                let (x, z) = s.cars[0].local(r, f);
                s.player.x = x;
                s.player.z = z;
                (s.player.y, s.player.vx, s.player.vy, s.player.vz, s.player.kx, s.player.kz) = (ground_y(x, z), 0.0, 0.0, 0.0, 0.0, 0.0);
                // (where he could not be standing: inside the trap and its horse)
                if solid(r, f) || (r.abs() < 0.9 && f.abs() < 2.25) || (x - cx).hypot(z - cz) > 4.3 {
                    continue;
                }
                // (F pressed: `try_enter` is what it does on foot)
                s.try_enter();
                let Some(b) = s.player.board.clone() else { continue };
                tried += 1;
                for i in 0..=60 {
                    let (p, _) = b.along(b.len * i as f32 / 60.0);
                    assert!(!solid(p.0, p.1), "from ({r:.1}, {f:.1}) he goes through the trap at ({:.2}, {:.2}): {:?}", p.0, p.1, &b.path[..b.n]);
                }
            }
        }
        assert!(tried > 60, "only {tried} starts");
    }

    #[test]
    fn getting_in_can_be_broken_off() {
        // being hurt stops it
        let (mut s, _) = with_vehicle(CarKind::Hatch);
        s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
        for _ in 0..20 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        s.hurt_player(5.0);
        assert!(s.player.board.is_none() && s.player.car.is_none());
        let (x0, z0) = (s.player.x, s.player.z);
        for _ in 0..40 {
            s.step(&Input { fwd: 1.0, ..Default::default() }, 1.0 / 60.0);
        }
        assert!((s.player.x - x0).hypot(s.player.z - z0) > 1.0, "left stuck after being hit");
        // pressing F again backs out of it
        let (mut s, _) = with_vehicle(CarKind::Hatch);
        s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
        s.step(&Input::default(), 1.0 / 60.0);
        s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
        assert!(s.player.board.is_none() && s.player.car.is_none());
        // the vehicle going away ends it
        let (mut s, _) = with_vehicle(CarKind::Trap);
        s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
        s.cars.clear();
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(s.player.board.is_none() && s.player.car.is_none());
        // a knock-down ends it
        let (mut s, _) = with_vehicle(CarKind::Hatch);
        s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
        s.knock_player(1.0);
        s.step(&Input::default(), 1.0 / 60.0);
        assert!(s.player.board.is_none() && s.player.car.is_none() && s.player.rag.is_some());
    }

    #[test]
    fn a_horse_has_paces_not_a_throttle() {
        let (mut s, _) = with_vehicle(CarKind::Trap);
        s.mount_nearest();
        let drive = |s: &mut Sim, inp: Input, secs: f32| {
            for _ in 0..(secs * 60.0) as usize {
                s.step(&inp, 1.0 / 60.0);
            }
            s.cars[0].fwd()
        };
        // forward: settles to a road trot of about 20 km/h
        let v = drive(&mut s, Input { fwd: 1.0, ..Default::default() }, 6.0);
        assert!((v - TRAP_TROT).abs() < 0.3, "trot is {} m/s", v);
        assert_eq!(horse_gait(v), 2);
        // pushed: a canter of about 40 km/h (`WIND`), for as long as its wind lasts
        let w = wind_of(true);
        let v = drive(&mut s, Input { fwd: 1.0, sprint: true, ..Default::default() }, 4.0);
        assert!(v > 8.5 && v <= w.canter + 0.1, "canter is {} m/s", v);
        assert_eq!(horse_gait(v), 3);
        let v = drive(&mut s, Input { fwd: 1.0, sprint: true, ..Default::default() }, w.lasts - 1.5);
        assert!(v < TRAP_TROT + 0.5, "still cantering when blown: {} m/s", v);
        // reins held in: a walk
        let v = drive(&mut s, Input { fwd: 1.0, jump: true, ..Default::default() }, 4.0);
        assert!((v - TRAP_WALK).abs() < 0.3, "walk is {} m/s", v);
        assert_eq!(horse_gait(v), 1);
        // let go: it comes back to a halt of its own accord
        let v = drive(&mut s, Input::default(), 4.0);
        assert!(v.abs() < 0.1, "still moving at {} m/s", v);
        assert_eq!(horse_gait(v), 0);
        // never quicker than a car, and the stride count has been kept
        assert!(w.canter < CarKind::Mini.spec().max);
        assert!(s.cars[0].stride > 20.0 && s.cars[0].odo > 60.0);
    }

    #[test]
    fn a_trap_swings_wide() {
        let radius = |kind: CarKind| {
            let (mut s, _) = with_vehicle(kind);
            s.mount_nearest();
            for _ in 0..180 {
                s.step(&Input { fwd: 1.0, ..Default::default() }, 1.0 / 60.0);
                // hold a car back to the trap's pace so the turn is like for like
                let c = &mut s.cars[0];
                let v = c.speed();
                if v > TRAP_TROT {
                    c.vx *= TRAP_TROT / v;
                    c.vz *= TRAP_TROT / v;
                }
            }
            s.step(&Input { fwd: 1.0, strafe: -1.0, ..Default::default() }, 1.0 / 60.0);
            for _ in 0..30 {
                s.step(&Input { fwd: 1.0, strafe: -1.0, ..Default::default() }, 1.0 / 60.0);
                let c = &mut s.cars[0];
                let v = c.speed();
                if v > TRAP_TROT {
                    c.vx *= TRAP_TROT / v;
                    c.vz *= TRAP_TROT / v;
                }
            }
            let c = &s.cars[0];
            c.speed() / c.yaw_rate.abs().max(1e-3)
        };
        let (trap, car) = (radius(CarKind::Trap), radius(CarKind::Hatch));
        assert!(trap > 4.5 && trap < 9.0, "trap turns in {} m", trap);
        assert!(trap > car * 1.4, "trap {} m, car {} m", trap, car);
    }

    #[test]
    fn a_trap_breaks_but_never_burns_and_the_horse_bolts_at_gunfire() {
        let (mut s, _) = with_vehicle(CarKind::Trap);
        s.mount_nearest();
        // a bang close by: it runs whatever the driver wants, then comes back to hand
        s.scare(s.cars[0].x + 2.0, s.cars[0].z, 45.0);
        assert!(s.cars[0].bolt > 0.0);
        for _ in 0..120 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert!(s.cars[0].fwd() > TRAP_TROT, "bolting at {} m/s", s.cars[0].fwd());
        for _ in 0..(60 * 9) {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert!(s.cars[0].bolt <= 0.0 && s.cars[0].fwd() < 0.5);
        // any amount of damage: it sheds a wheel and stops; no fire, no explosion, no wreck
        s.hurt_car(0, 10_000.0, true);
        s.explode(v3(s.cars[0].x, 1.0, s.cars[0].z), 9.0, 500.0, true);
        for _ in 0..(60 * 12) {
            s.step(&Input { fwd: 1.0, sprint: true, ..Default::default() }, 1.0 / 60.0);
        }
        let c = &s.cars[0];
        assert!(c.broken() && !c.wreck && c.burn < 0.0 && !c.dead);
        assert!(c.speed() < 0.2, "a broken trap is moving at {}", c.speed());
        assert!(s.fx.iter().all(|f| !matches!(f, Fx::Fire { .. })));
    }

    #[test]
    fn traps_join_the_traffic_and_cars_sit_behind_them() {
        // somewhere in town there is a trap about before long
        let mut s = Sim::new(21);
        let mut seen = 0;
        for f in 0..(60 * 90) {
            s.step(&Input::default(), 1.0 / 60.0);
            if f % 60 == 0 && s.cars.iter().any(|c| c.is_trap() && c.driver == Driver::Ai) {
                seen += 1;
            }
        }
        finite(&s);
        assert!(seen > 20, "a trap was about for only {} s of 90", seen);
        // they keep to a horse's pace and keep going
        // (each try is eight random places on the roads about: any of them may be taken)
        assert!((0..20).any(|_| s.spawn_npc_trap()));
        let id = s.cars.last().unwrap().id;
        let (x0, z0) = (s.cars.last().unwrap().x, s.cars.last().unwrap().z);
        let mut top = 0.0f32;
        for _ in 0..(60 * 25) {
            s.step(&Input::default(), 1.0 / 60.0);
            if let Some(c) = s.cars.iter().find(|c| c.id == id) {
                top = top.max(c.speed());
            }
        }
        assert!(top > 3.0 && top < TRAP_CANTER + 0.5, "NPC trap topped out at {} m/s", top);
        if let Some(c) = s.cars.iter().find(|c| c.id == id) {
            assert!((c.x - x0).hypot(c.z - z0) > 25.0, "NPC trap went nowhere");
            assert!(!c.wreck && c.burn < 0.0);
        }
        // a car coming up behind a trap on a straight lane slows to its pace instead of ramming it
        let (mut s, trap) = with_vehicle(CarKind::Trap);
        // the junctions of The Front it is between, and the one after, southbound
        let n = crate::roads::net();
        let (tx, tz) = (s.cars[0].x, s.cars[0].z);
        let h = n.nearest_where(tx, tz, 20.0, |k, _| n.name(k) == "The Front").unwrap();
        let ed = &n.edges[h.edge as usize];
        let (from, to) = if ed.at(h.s).1[1] > 0.0 { (ed.a, ed.b) } else { (ed.b, ed.a) };
        let next = n.nodes[to as usize].out.iter().map(|o| n.edges[o.0 as usize].other(to)).find(|k| *k != from && n.edge_between(to, *k).is_some_and(|e| n.name(e) == "The Front")).unwrap_or(from);
        let mk = || Ai { fi: from as i32, ti: to as i32, ni: next as i32, ..Default::default() };
        {
            let c = s.cars.iter_mut().find(|c| c.id == trap).unwrap();
            c.driver = Driver::Ai;
            c.hb = false;
            c.ai = Some(mk());
        }
        let car = s.spawn_car(CarKind::Sedan, tx, tz - 22.0, 0.0, 0);
        {
            let c = s.cars.iter_mut().find(|c| c.id == car).unwrap();
            c.driver = Driver::Ai;
            c.hb = false;
            c.ai = Some(mk());
        }
        s.player.x = tx - 30.0;
        s.player.z = tz;
        let mut closest = f32::MAX;
        let mut car_hp = 0.0;
        for f in 0..(60 * 10) {
            s.step(&Input::default(), 1.0 / 60.0);
            let (t, c) = (s.cars.iter().find(|c| c.id == trap).unwrap(), s.cars.iter().find(|c| c.id == car).unwrap());
            closest = closest.min((t.x - c.x).hypot(t.z - c.z));
            car_hp = c.hp;
            if f == 60 * 6 {
                assert!(c.speed() < TRAP_TROT + 1.5 && c.speed() > 1.5, "the car behind is doing {} m/s", c.speed());
            }
        }
        assert!(closest > 4.2, "the car ran into the trap: {} m", closest);
        assert_eq!(car_hp, CarKind::Sedan.spec().hp);
        // a horse and trap stood in the road with nobody on it (a job's, he has got down) and him
        // stood beside it: the car stops behind, and waits, and does not push on into the trap or
        // him when it tires of waiting (it gives up on a jammed junction after 6 s)
        {
            let c = s.cars.iter_mut().find(|c| c.id == trap).unwrap();
            c.driver = Driver::None;
            c.ai = None;
            c.hb = true;
            c.vx = 0.0;
            c.vz = 0.0;
            c.h = 0.0;
            c.x = tx;
            c.z = tz;
        }
        let (bx, bz) = s.cars.iter().find(|c| c.id == trap).map(|c| c.local(c.kind.spec().w / 2.0 + 0.7, 0.4)).unwrap();
        s.player.x = bx;
        s.player.z = bz;
        s.player.y = ground_y(bx, bz);
        let car2 = s.spawn_car(CarKind::Sedan, tx, tz - 26.0, 0.0, 0);
        {
            let c = s.cars.iter_mut().find(|c| c.id == car2).unwrap();
            c.driver = Driver::Ai;
            c.hb = false;
            c.ai = Some(mk());
        }
        s.cars.retain(|c| c.id == trap || c.id == car2);
        let hp0 = s.player.hp;
        let mut closest = f32::MAX;
        for _ in 0..(60 * 16) {
            s.step(&Input::default(), 1.0 / 60.0);
            let (t, c) = (s.cars.iter().find(|c| c.id == trap).unwrap(), s.cars.iter().find(|c| c.id == car2).unwrap());
            closest = closest.min((t.x - c.x).hypot(t.z - c.z));
        }
        let (t, c) = (s.cars.iter().find(|c| c.id == trap).unwrap(), s.cars.iter().find(|c| c.id == car2).unwrap());
        assert!(closest > 4.4, "the car drove into the standing trap: {} m", closest);
        assert_eq!((c.hp, t.hp), (CarKind::Sedan.spec().hp, CarKind::Trap.spec().hp), "something was hit");
        assert_eq!(s.player.hp, hp0, "the car hit him");
        assert!(c.speed() < 0.5, "it is not waiting: {} m/s", c.speed());
    }

    #[test]
    fn traffic_comes_on_out_of_sight() {
        // once the town is under way, a motor or a horse and trap never appears in the road in
        // front of him: it comes on only where the camera cannot see it
        let mut s = Sim::new(21);
        for _ in 0..60 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        let mut made = 0;
        for k in 0..600 {
            if k % 50 == 0 {
                // turn round now and then
                s.cam.yaw += 1.3;
                for _ in 0..10 {
                    s.step(&Input::default(), 1.0 / 60.0);
                }
            }
            let before: Vec<u32> = s.cars.iter().map(|c| c.id).collect();
            if s.spawn_traffic(false) {
                let c = s.cars.iter().find(|c| !before.contains(&c.id)).unwrap();
                assert!(!s.in_sight(c.x, c.z, 3.0), "a {:?} came on in view at {:.0}, {:.0}", c.kind, c.x, c.z);
                made += 1;
            }
        }
        assert!(made > 10, "only {made} came on");
        // and over two minutes of the town going about its business, with him turning round, no
        // horse and trap comes or goes where he can see it (`trap_pops`)
        let mut s = Sim::new(22);
        for f in 0..(60 * 120) {
            if f % 600 == 0 {
                s.cam.yaw += 2.1;
            }
            s.step(&Input::default(), 1.0 / 60.0);
            if f == 60 {
                s.pops.traps.n = 0;
            }
        }
        assert_eq!(s.pops.traps.n, 0, "horses and traps came or went in view");
    }

    #[test]
    fn traffic_keeps_to_the_roads_that_are_there() {
        // round the town and out in the lanes: no driver is ever sent along a road that is not
        // there (or the wrong way down a one-way slip), or back the way they came where there
        // is another way on
        let n = crate::roads::net();
        let road = |a: i32, b: i32| n.edge_between(a as u32, b as u32).is_some_and(|e| {
            let ed = &n.edges[e as usize];
            ed.class.traffic() && !(ed.oneway && ed.a != a as u32)
        });
        for (seed, x, z) in [(51u32, -70.0f32, 14.0f32), (52, -600.0, -560.0), (53, -1320.0, -540.0), (54, -1560.0, -470.0), (55, -300.0, -900.0), (56, -900.0, 500.0)] {
            let mut s = Sim::new(seed);
            s.player.x = x;
            s.player.z = z;
            let inp = Input::default();
            let (mut seen, mut legs) = (0, 0);
            let mut last: std::collections::HashMap<u32, (i32, i32, i32, i32)> = Default::default();
            for f in 0..(50 * 30) {
                s.step(&inp, 1.0 / 30.0);
                if f % 5 != 0 {
                    continue;
                }
                for c in s.cars.iter().filter(|c| c.driver == Driver::Ai && !c.wreck) {
                    let Some(ai) = c.ai.as_ref() else { continue };
                    if ai.chase {
                        continue;
                    }
                    seen += 1;
                    assert!(road(ai.fi, ai.ti), "a driver near {x}, {z} is on the stretch from junction {} to {}, which is not a road", ai.fi, ai.ti);
                    assert!(road(ai.ti, ai.ni) || ai.ni == ai.fi, "a driver near {x}, {z} means to turn from junction {} to {}, which is not a road", ai.ti, ai.ni);
                    assert!(ai.ni != ai.fi || neighbors(ai.ti, 0).1 <= 1, "a driver means to turn round at junction {}", ai.ti);
                    if last.insert(c.id, (ai.fi, ai.fj, ai.ti, ai.tj)).is_some_and(|l| l != (ai.fi, ai.fj, ai.ti, ai.tj)) {
                        legs += 1;
                    }
                }
            }
            assert!(seen > 200, "hardly any traffic near {x}, {z}: {seen} sightings");
            assert!(legs >= 3, "the traffic near {x}, {z} is not getting anywhere: {legs} junctions passed");
        }
    }

    #[test]
    fn the_police_come_when_called() {
        // wanted at the start: police cars come from the junctions round about, and officers
        // get out on foot, within half a minute
        let mut s = Sim::new(12);
        let inp = Input::default();
        s.crime(0.0, 2);
        let (mut cars, mut foot) = (0, 0);
        for _ in 0..(30 * 30) {
            s.step(&inp, 1.0 / 30.0);
            cars = cars.max(s.cars.iter().filter(|c| c.kind.is_cop()).count());
            foot = foot.max(s.humans.iter().filter(|h| h.kind != HKind::Ped).count());
        }
        assert!(cars > 0, "no police car came");
        assert!(foot > 0, "{cars} police cars came but nobody got out");
    }

    #[test]
    fn rampage_escalates_heat() {
        let mut s = Sim::new(11);
        // (BOXING HOOK: he has a gun to draw)
        s.systems.fight.gun(&mut s);
        let mut inp = Input { fire: true, weapon: Some(3), ..Default::default() };
        let mut max_level = 0;
        for f in 0..(60 * 90) {
            inp.mdx = if f % 120 < 60 { 6.0 } else { 0.0 };
            inp.weapon = Some(if f % 600 < 300 { 3 } else { 1 });
            s.player.ammo = [-1, 400, 40, 10];
            s.player.hp = 100.0;
            s.step(&inp, 1.0 / 60.0);
            max_level = max_level.max(s.heat.level);
        }
        finite(&s);
        assert!(max_level >= 3, "max heat {}", max_level);
        assert!(s.cars.iter().any(|c| c.kind.is_cop()));
    }

    #[test]
    fn heat_decays_when_hidden() {
        let mut s = Sim::new(5);
        s.crime(1.0, 1);
        assert_eq!(s.heat.level, 1);
        // remove all police so nobody can see the player
        let inp = Input::default();
        for _ in 0..(60 * 14) {
            s.cars.retain(|c| !c.kind.is_cop());
            s.humans.retain(|h| h.kind == HKind::Ped);
            s.step(&inp, 1.0 / 60.0);
        }
        assert_eq!(s.heat.level, 0);
    }

    /// STORY HOOK: stood down for a scene's beats, a crime raises no heat and the heat there
    /// was is let go; outside a scene the same crime brings them as ever.
    #[test]
    fn the_police_stand_down_for_a_story_and_come_as_ever_outside_one() {
        let inp = Input::default();
        let mut s = Sim::new(12);
        s.crime(0.0, 2);
        s.step(&inp, 1.0 / 30.0);
        assert_eq!(s.heat.level, 2);
        s.asked.stand_down = true;
        s.step(&inp, 1.0 / 30.0);
        assert_eq!(s.heat.level, 0, "the heat there was is let go");
        s.crime(50.0, 2);
        let mut cars = 0;
        for _ in 0..(20 * 30) {
            s.step(&inp, 1.0 / 30.0);
            cars = cars.max(s.cars.iter().filter(|c| c.kind.is_cop() && c.ai.as_ref().is_some_and(|a| a.chase)).count());
        }
        assert_eq!((s.heat.level, cars), (0, 0), "stood down, a crime brought the police");
        s.asked = Asked::default();
        s.crime(50.0, 2);
        assert_eq!(s.heat.level, 2, "outside a scene the police are as ever");
    }

    /// Going down: the fine or the bill is what the message says, taken once; nothing is paid
    /// for what burns while he is down; the screen fades out before he is moved and back in
    /// after; in a story scene he is put back where the stage began.
    #[test]
    fn going_down_fades_costs_what_it_says_and_puts_him_back_at_the_retry() {
        let inp = Input::default();
        let mut s = Sim::new(12);
        s.player.cash = 1000;
        s.asked.retry = Some((s.player.x + 6.0, s.player.z + 4.0, 1.0));
        let want = s.asked.retry.unwrap();
        s.end_run(false);
        assert_eq!(s.player.cash, 900, "the bill is taken when it is shown");
        // a police car he had rammed burns out while he is down: no bounty
        let id = s.spawn_car(CarKind::Police, s.player.x + 30.0, s.player.z, 0.0, 0);
        let ci = s.cars.iter().position(|c| c.id == id).unwrap();
        s.cars[ci].p_hit = true;
        s.explode_car(ci);
        assert_eq!(s.player.cash, 900, "paid for a wreck while down");
        let mut fade_max: f32 = 0.0;
        let mut moved_at_black = false;
        let (x0, z0) = (s.player.x, s.player.z);
        for _ in 0..(8 * 30) {
            s.step(&inp, 1.0 / 30.0);
            if !moved_at_black && (s.player.x - x0).hypot(s.player.z - z0) > 1.0 {
                moved_at_black = true;
                assert!(s.down_fade() > 0.95, "moved with the screen at {}", s.down_fade());
            }
            fade_max = fade_max.max(s.down_fade());
        }
        assert!(fade_max > 0.99 && s.down_fade() == 0.0, "fade {fade_max}, now {}", s.down_fade());
        assert!(!s.player.dead);
        assert_eq!(s.player.cash, 900, "nothing more taken on waking");
        assert!((s.player.x - want.0).abs() < 0.5 && (s.player.z - want.1).abs() < 0.5, "not put back at the stage's start");
    }

    /// FT7 (first-ten.md): knocked down in free play he comes to where he fell (on its
    /// pavement), and the message says so and names what went; with nothing to take it says
    /// so; nicked, he is let go with a caution; in a scene, back where he set off from. With
    /// the rule `cometo` off he is put a street away, as before.
    #[test]
    fn going_down_says_where_he_comes_to_and_what_went() {
        let big = |s: &Sim| s.shown().iter().rev().find_map(|f| if let Fx::Big(a, b) = f { Some(format!("{a} {b}")) } else { None }).unwrap_or_default();
        let mut s = Sim::new(12);
        s.player.cash = 1000;
        let (x0, z0) = (s.player.x, s.player.z);
        s.end_run(false);
        let says = big(&s);
        assert!(says.starts_with("FLOGGED You came to ") && says.ends_with("\u{b7} \u{2212}\u{a3}100") && !says.contains("General"), "{says}");
        for _ in 0..(8 * 30) {
            s.step(&Input::default(), 1.0 / 30.0);
        }
        assert!(!s.player.dead && (s.player.x - x0).hypot(s.player.z - z0) < hazards::COME_TO + 2.0, "he came to {:.0} m from where he fell", (s.player.x - x0).hypot(s.player.z - z0));
        let mut s = Sim::new(12);
        s.player.cash = 0;
        s.end_run(true);
        assert_eq!(big(&s), "NICKED Let go with a caution \u{b7} Nothing taken");
        let mut s = Sim::new(12);
        s.player.cash = 50;
        s.asked.retry = Some((s.player.x + 6.0, s.player.z, 0.0));
        s.end_run(false);
        assert_eq!(big(&s), "FLOGGED You came to where you set off from \u{b7} \u{2212}\u{a3}5");
        crate::compare::set(crate::compare::Rule::Cometo, false);
        let mut s = Sim::new(12);
        let (x0, z0) = (s.player.x, s.player.z);
        s.end_run(false);
        assert!(big(&s).contains("a street away"), "{}", big(&s));
        for _ in 0..(8 * 30) {
            s.step(&Input::default(), 1.0 / 30.0);
        }
        crate::compare::set(crate::compare::Rule::Cometo, true);
        assert!((s.player.x - x0).hypot(s.player.z - z0) > 40.0, "the rule off: he came to where he fell");
    }

    /// Shielded (a cut scene, a conversation), nothing hurts him and he is neither arrested
    /// nor put in hospital.
    #[test]
    fn shielded_he_is_not_hurt_nicked_or_flogged() {
        let mut s = Sim::new(12);
        s.asked.shield = true;
        s.hurt_player(500.0);
        s.end_run(true);
        assert!(!s.player.dead && s.player.hp == 100.0);
        s.asked.shield = false;
        s.hurt_player(500.0);
        assert!(s.player.dead);
    }

    /// A police car that drives into his standing car is not his wreck: he is paid nothing
    /// when it burns. One he drives into is.
    #[test]
    fn a_car_that_rams_him_is_not_his_wreck() {
        let mut s = Sim::new(12);
        let (x, z) = (s.player.x, s.player.z);
        let mine = s.spawn_car(CarKind::Hatch, x, z, 0.0, 0);
        let mi = s.cars.iter().position(|c| c.id == mine).unwrap();
        s.cars[mi].driver = Driver::Player;
        s.player.car = Some(mine);
        let cop = s.spawn_car(CarKind::Police, x, z - 3.7, 0.0, 0);
        let ci = s.cars.iter().position(|c| c.id == cop).unwrap();
        s.cars[ci].vz = 14.0;
        s.collide_cars();
        assert!(!s.cars[ci].p_hit, "rammed, and the rammer counts as his");
        (s.cars[ci].vz, s.cars[ci].z, s.cars[ci].x) = (0.0, z - 3.7, x);
        (s.cars[mi].vz, s.cars[mi].z, s.cars[mi].x, s.cars[mi].h) = (-14.0, z, x, 0.0);
        s.cars[ci].h = 0.0;
        s.collide_cars();
        assert!(s.cars[ci].p_hit, "he drove into it and it is not his");
    }

    /// The traffic runs past the Post Office and round the streets behind it without crashing:
    /// three minutes of it, from eight seeds, watched from where he walks by in 08's search, and
    /// none of it hurt by a wall or by another car on the move. A pile-up burned there over the
    /// search (P24) with heat and cops at 0. The Post Office's two parades were square to the
    /// map, not to its site (`town::centre_block`): the back one stood across Dorman Street's
    /// carriageway by the High Street and the front one's gable reached the High Street's kerb,
    /// and the traffic ran into them. Cars spawned heading into the stub of Chapel Street
    /// (`world::through_neighbors` let any car into a dead end) turned round and round at its
    /// end into each other, and at the right-angled bend from Dorman Street into Lowther Street
    /// the way through was a quarter circle under three metres across that no car could hold
    /// (`Net::bend_back`): they ran wide into the other lane and into each other.
    ///
    /// It ran clean from two seeds and then failed on changes that had nothing to do with it (a
    /// board outside a shop, one more front in a list) because the traffic was chaotic: a car
    /// held up six seconds pushed on at full speed into whatever it had waited behind, two cars
    /// that reached a crossroads together went into it together, cars set off into dead ends
    /// and round a hairpin over a wedge of houses, backed out at 8 m/s into walls, and a car that
    /// was hit raced off at 24 m/s past everything into the next. `sim/traffic_tests.rs` tells
    /// every crash in many seeds (`traffic_sweep`); this holds eight of them. (A brush with a car
    /// left at the kerb is `sim/parking.rs`'s, and is told apart.)
    #[test]
    fn the_traffic_runs_by_the_post_office_without_crashing() {
        use traffic_tests::{traffic_run, POST_OFFICE};
        let seeds = [8u32, 24, 1, 22, 29, 85, 134, 211];
        let all: Vec<traffic_tests::Crash> = std::thread::scope(|sc| {
            let hs: Vec<_> = seeds.iter().map(|&k| sc.spawn(move || traffic_run(k, POST_OFFICE.0, POST_OFFICE.1, 180))).collect();
            hs.into_iter().flat_map(|h| h.join().unwrap()).collect()
        });
        for c in &all {
            println!("{c}");
        }
        let hits = all.iter().filter(|c| c.near && !c.kerb).count();
        assert!(hits == 0, "{hits} cars of the traffic hurt by the Post Office");
    }

    /// Do two cars' outlines overlap (each its length and width about its middle, turned by
    /// its heading), less `slack` metres off every side?
    fn cars_touch(a: &Car, b: &Car, slack: f32) -> bool {
        let (sa, sb) = (a.kind.spec(), b.kind.spec());
        let axes = |c: &Car| [(c.h.sin(), c.h.cos()), (c.h.cos(), -c.h.sin())];
        let half = |s: &cars::Spec| [s.len * 0.5 - slack, s.w * 0.5 - slack];
        let (ha, hb) = (half(&sa), half(&sb));
        let (d0, d1) = (b.x - a.x, b.z - a.z);
        for (x, z) in axes(a).into_iter().chain(axes(b)) {
            let reach = |c: &Car, h: [f32; 2]| axes(c).iter().zip(h).map(|(q, e)| (q.0 * x + q.1 * z).abs() * e).sum::<f32>();
            if (d0 * x + d1 * z).abs() > reach(a, ha) + reach(b, hb) {
                return false;
            }
        }
        true
    }

    /// Pushing on never drives into a car left at the kerb: a car held up long enough to push
    /// past what holds it (`Ai::ignore`) still stops for a kerb car in its way. Eight seeds of two
    /// minutes each where the traffic jams among kerb cars: by the Post Office, on Garnet Street
    /// (where a Mini pushed on round a jam straight into two of them once the Quarry's roads
    /// renumbered the edges) and in Back Staithe Street's dead end (V29). Every moment a car
    /// pushing on overlaps a kerb car by more than a few centimetres is told and fails it.
    #[test]
    fn pushing_on_never_drives_into_a_kerb_car() {
        let n = crate::roads::net();
        let on = |name: &'static str| {
            let e = (0..n.edges.len() as u32).find(|e| n.name(*e) == name).unwrap_or_else(|| panic!("no {name}"));
            let ed = &n.edges[e as usize];
            (name, ed.at(ed.len * 0.5).0)
        };
        let spots = [("by the Post Office", [-496.0f32, -573.0f32]), on("Garnet Street"), on("Back Staithe Street")];
        let runs: Vec<(u32, &str, [f32; 2])> = [8u32, 24, 3, 11, 17, 29, 40, 57].iter().flat_map(|s| spots.iter().map(move |(w, p)| (*s, *w, *p))).collect();
        let found: Vec<String> = std::thread::scope(|sc| {
            let hs: Vec<_> = runs
                .iter()
                .map(|&(seed, where_, p)| {
                    sc.spawn(move || {
                        let mut s = Sim::new(seed);
                        s.stand(p[0], p[1], 0.0);
                        let inp = Input::default();
                        let mut out: Vec<String> = vec![];
                        let mut pushes = 0u32;
                        for step in 0..120 * 60 {
                            s.step(&inp, 1.0 / 60.0);
                            for c in s.cars.iter().filter(|c| c.driver == Driver::Ai && c.ai.as_ref().is_some_and(|a| a.ignore > 0.0)) {
                                pushes += 1;
                                for o in s.cars.iter().filter(|o| o.asleep && o.id != c.id) {
                                    if cars_touch(c, o, 0.05) && !out.iter().any(|l| l.starts_with(&format!("seed {seed} #{} ", c.id))) {
                                        out.push(format!("seed {seed} #{} {:?} pushing on at {:.1}, {:.1} ({where_}, {:?}, {:.1}s) into kerb car #{} {:?}", c.id, c.kind, c.x, c.z, crate::world::street_at(c.x, c.z), step as f32 / 60.0, o.id, o.kind));
                                    }
                                }
                            }
                        }
                        (out, pushes)
                    })
                })
                .collect();
            let all: Vec<(Vec<String>, u32)> = hs.into_iter().map(|h| h.join().unwrap()).collect();
            println!("{} car-steps of pushing on over {} runs", all.iter().map(|a| a.1).sum::<u32>(), all.len());
            all.into_iter().flat_map(|a| a.0).collect()
        });
        for l in &found {
            println!("{l}");
        }
        assert!(found.is_empty(), "{} cars pushing on drove into a car at the kerb", found.len());
    }

    /// The step's time, for comparing two builds (M34: the step is handed its systems): the
    /// town as it starts, nobody at the keys, the best of seven runs of 3,000 steps.
    ///     cargo test -p chore_core --release step_bench -- --ignored --nocapture
    #[test]
    #[ignore]
    fn step_bench() {
        let inp = Input::default();
        let mut best = f64::MAX;
        let mut sum = 0.0f64;
        for _ in 0..7 {
            let mut s = Sim::new(11);
            for _ in 0..600 {
                s.step(&inp, 1.0 / 60.0);
            }
            let t = std::time::Instant::now();
            for _ in 0..3000 {
                s.step(&inp, 1.0 / 60.0);
            }
            best = best.min(t.elapsed().as_secs_f64() / 3000.0);
            sum += (s.player.x + s.cars.iter().map(|c| c.x).sum::<f32>()) as f64;
        }
        println!("step_bench: {:.2} us a step (best of 7 x 3000), check {sum:.3}", best * 1.0e6);
    }
}
