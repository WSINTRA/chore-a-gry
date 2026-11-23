//! Engine-independent game simulation: vehicles, people, police response, weapons.
use crate::math::{V3, v3};
use crate::ragdoll::{CarSnap, Ragdoll};
use crate::world::*;
use std::f32::consts::PI;
use crate::grid::cell_of;
use crate::math::{Rng, hash, wrap_angle};

pub(crate) mod graph;
/// MOVES: sprint, high jump and dodge rolls on foot.
pub mod moves;

// ---------------------------------------------------------------------------------------------
// Data
// ---------------------------------------------------------------------------------------------

#[derive(Default, Clone, Copy)]
pub struct Input {
    pub fwd: f32,
    pub strafe: f32,
    pub sprint: bool,
    pub jump: bool,
    pub fire: bool,
    pub use_pressed: bool,
    pub weapon: Option<usize>,
    pub wheel: i32,
    pub mdx: f32,
    pub mdy: f32,
    /// Abandon the current job (X).
    pub cancel: bool,
    // BOXING HOOK: the fighting keys (`fight.rs`): the rear hand (held), square up (Q), slip or
    // duck (C), shove (V), put a gun away (G). The last four are presses.
    pub alt: bool,
    pub lock: bool,
    pub slip: bool,
    pub shove: bool,
    pub holster: bool,
    /// MOVES: a roll asked for this frame: 1 left, 2 right, 4 the roll key Z (left or right with A or D held, else forward).
    pub roll: u8,
    /// STEALTH: T throws a bolt where he looks (`stealth.rs`). (C, `slip`, crouches when his hands are down.)
    pub throw: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum CarKind {
    #[default]
    /// Family saloon.
    Sedan,
    /// Hot hatch with a whale-tail spoiler.
    Sports,
    /// Panel van.
    Van,
    /// Panda car.
    Police,
    /// Police carrier van.
    Swat,
    /// Rounded 90s supermini.
    Hatch,
    /// Boxy 80s city car.
    Mini,
    /// Big square 4x4.
    Jeep,
    /// A cob in the shafts of a two-wheeled trap. `Car::color` is the horse's coat (0-3).
    Trap,
}

/// The trap's axle sits this far behind the middle of the whole turnout (horse and cart).
pub const TRAP_AXLE_BACK: f32 = 1.2;
/// Paces of a horse in harness, m/s: walk, road trot (20 km/h), canter (35 km/h).
pub(crate) const TRAP_WALK: f32 = 1.8;
pub(crate) const TRAP_TROT: f32 = 5.6;
pub(crate) const TRAP_CANTER: f32 = 9.7;

/// Ground covered by one full stride of a cob at a speed, in metres: short at the walk, long at
/// the canter. The renderer and the hoof sounds both run off distance / stride.
pub fn horse_stride(v: f32) -> f32 {
    let v = v.abs();
    if v <= 2.0 {
        1.7
    } else if v <= TRAP_TROT {
        1.7 + (v - 2.0) / (TRAP_TROT - 2.0) * 1.2
    } else {
        2.9 + ((v - TRAP_TROT) / (TRAP_CANTER - TRAP_TROT)).min(1.0) * 1.3
    }
}

/// 0 = standing, 1 = walk, 2 = trot, 3 = canter.
pub(crate) fn horse_gait(v: f32) -> u8 {
    let v = v.abs();
    if v < 0.25 {
        0
    } else if v < 2.8 {
        1
    } else if v < 7.0 {
        2
    } else {
        3
    }
}

pub(crate) struct Spec {
    pub len: f32,
    pub w: f32,
    pub h: f32,
    pub max: f32,
    pub acc: f32,
    pub hp: f32,
    pub mass: f32,
}

impl CarKind {
    pub(crate) fn spec(self) -> Spec {
        match self {
            CarKind::Sedan => Spec { len: 4.4, w: 1.72, h: 0.56, max: 31.0, acc: 14.0, hp: 100.0, mass: 1.0 },
            CarKind::Sports => Spec { len: 4.05, w: 1.72, h: 0.52, max: 45.0, acc: 23.0, hp: 95.0, mass: 0.92 },
            CarKind::Van => Spec { len: 4.8, w: 1.96, h: 1.14, max: 26.0, acc: 11.0, hp: 140.0, mass: 1.5 },
            CarKind::Police => Spec { len: 4.2, w: 1.7, h: 0.56, max: 41.0, acc: 21.0, hp: 160.0, mass: 1.1 },
            CarKind::Swat => Spec { len: 5.2, w: 2.06, h: 1.3, max: 35.0, acc: 17.0, hp: 400.0, mass: 2.2 },
            CarKind::Hatch => Spec { len: 3.74, w: 1.62, h: 0.58, max: 30.0, acc: 14.5, hp: 85.0, mass: 0.8 },
            CarKind::Mini => Spec { len: 3.4, w: 1.56, h: 0.52, max: 26.0, acc: 12.0, hp: 70.0, mass: 0.7 },
            CarKind::Jeep => Spec { len: 4.45, w: 1.82, h: 0.94, max: 33.0, acc: 15.0, hp: 190.0, mass: 1.7 },
            CarKind::Trap => Spec { len: 4.5, w: 1.6, h: 0.9, max: TRAP_CANTER, acc: 3.2, hp: 80.0, mass: 0.75 },
        }
    }
    pub fn is_cop(self) -> bool {
        matches!(self, CarKind::Police | CarKind::Swat)
    }
}

pub const CAR_COLORS: [u32; 12] = [0xb01c1c, 0xe8e6de, 0xb4b8bc, 0x1f2f5a, 0x1f4a34, 0x1f6a6a, 0x5a2a6a, 0xd8b81e, 0x18191c, 0x6a1a26, 0xc4b488, 0x3a6aa8];

/// What is parked or driving about: mostly small hatchbacks.
fn civilian_kind(r: f32) -> CarKind {
    if r < 0.27 {
        CarKind::Hatch
    } else if r < 0.48 {
        CarKind::Mini
    } else if r < 0.7 {
        CarKind::Sedan
    } else if r < 0.8 {
        CarKind::Sports
    } else if r < 0.9 {
        CarKind::Jeep
    } else {
        CarKind::Van
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Driver {
    #[default]
    None,
    Player,
    Ai,
}

#[derive(Clone, Default)]
pub struct Ai {
    pub chase: bool,
    pub fi: i32,
    pub fj: i32,
    pub ti: i32,
    pub tj: i32,
    pub ni: i32,
    pub nj: i32,
    pub panic: f32,
    pub ignore: f32,
    pub blocked_t: f32,
    pub los_t: f32,
    pub see: bool,
    pub direct: bool,
    pub fire_cd: f32,
    pub replan: f32,
    /// The town bus (`bus.rs`): the place on its route of the junction it is heading for.
    pub bus: Option<u8>,
    /// How long it has stood at the stop it is at (0 when it is not at one).
    pub wait: f32,
}

#[derive(Default)]
pub struct Car {
    pub id: u32,
    /// On the deck of a bridge rather than the road under it (`world::level`).
    pub upper: bool,
    pub kind: CarKind,
    pub color: u32,
    pub x: f32,
    pub z: f32,
    pub h: f32,
    pub vx: f32,
    pub vz: f32,
    pub hp: f32,
    pub throttle: f32,
    pub steer: f32,
    pub hb: bool,
    pub driver: Driver,
    pub ai: Option<Ai>,
    pub officers: u8,
    pub wreck: bool,
    pub burn: f32,
    pub wreck_t: f32,
    pub stuck: f32,
    pub rev: f32,
    pub rev_steer: f32,
    pub fx_t: f32,
    pub p_hit: bool,
    pub pristine: bool,
    pub dead: bool,
    pub roll: f32,
    pub rad: f32,
    pub off: f32,
    /// One of the player's own vehicles (1 hot hatch, 2 van, 3 4x4): never tidied away.
    pub own: u8,
    /// In use by the current job: never tidied away.
    pub job: bool,
    /// Extra top speed and pull as a fraction (engine tune).
    pub boost: f32,
    /// Distance travelled along its own heading, metres (wheels turn by it).
    pub odo: f32,
    /// Turn rate, radians a second.
    pub yaw_rate: f32,
    // --- horse and trap only ---
    /// Driver is asking for more than a trot (Shift for the player, fright for others).
    pub push: bool,
    /// Wind left for cantering, 0..1; `blown` until it has some back.
    pub wind: f32,
    pub blown: bool,
    /// Seconds the horse will run on whatever the driver wants: it has taken fright.
    pub bolt: f32,
    /// Speed the driver is holding the horse to (0 = whatever the pace allows).
    pub pace: f32,
    /// Stride count (see `horse_stride`); the fraction is where the legs are in the stride.
    pub stride: f32,
    /// GANG HOOK: one of Mallone's motors (1 after the player, 2 called off: ordinary traffic).
    pub gang: u8,
}

impl Car {
    pub fn fwd(&self) -> f32 {
        self.vx * self.h.sin() + self.vz * self.h.cos()
    }
    pub fn speed(&self) -> f32 {
        self.vx.hypot(self.vz)
    }
    pub fn is_trap(&self) -> bool {
        self.kind == CarKind::Trap
    }
    /// A trap with no health left has shed a wheel: it stays where it is. The horse is unhurt.
    pub fn broken(&self) -> bool {
        self.kind == CarKind::Trap && self.hp <= 0.0
    }
    /// A point given in the vehicle's frame (metres to its right, metres forward) in the world.
    pub fn local(&self, right: f32, fwd: f32) -> (f32, f32) {
        let (sh, ch) = (self.h.sin(), self.h.cos());
        (self.x + fwd * sh - right * ch, self.z + fwd * ch + right * sh)
    }
    /// The inverse of `local`.
    pub fn to_local(&self, x: f32, z: f32) -> (f32, f32) {
        let (sh, ch) = (self.h.sin(), self.h.cos());
        let (dx, dz) = (x - self.x, z - self.z);
        (-dx * ch + dz * sh, dx * sh + dz * ch)
    }
}

/// Where the driver sits, in the vehicle's frame: (metres right of the centre line, metres ahead
/// of the centre, height of the hips above the ground). Right-hand drive. For the cars it is the
/// hip point the model was built round (`car_<kind>.json`).
pub fn seat_local(kind: CarKind) -> (f32, f32, f32) {
    let sp = kind.spec();
    if let Some(info) = crate::meshgen::car_info(kind as usize) {
        return (-info.seat.x, info.seat.z, info.seat.y);
    }
    match kind {
        CarKind::Trap => (0.26, 0.1 - TRAP_AXLE_BACK, 1.36),
        CarKind::Van | CarKind::Swat => (sp.w * 0.24, sp.len * 0.16, 0.74),
        CarKind::Jeep => (sp.w * 0.22, 0.05, 0.66),
        _ => (sp.w * 0.21, -0.05, 0.44),
    }
}

/// Where somebody stands to get in: outside a front door (`side` 1 = the right-hand side, the
/// driver's; -1 = the left), or at the trap's step. The doors are hinged at the front and swing
/// out about a metre, so he stands level with the door's back edge, clear of its sweep.
pub fn door_local(kind: CarKind, side: f32) -> (f32, f32) {
    let sp = kind.spec();
    match kind {
        CarKind::Trap => (side * 1.22, 0.47 - TRAP_AXLE_BACK),
        _ => (side * (sp.w / 2.0 + 0.45), seat_local(kind).1 - 0.42),
    }
}

/// Getting into or out of a vehicle takes a moment (see `Sim::update_board`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoardStage {
    /// Walking round to the door or the step.
    Approach,
    /// Hand on the door handle or the seat rail; the door opens.
    Reach,
    /// Ducking in and across to the seat, or climbing up.
    In,
    /// Out of the seat to stand beside the vehicle.
    Out,
    /// Shutting the door behind him.
    Clear,
}

pub(crate) const BOARD_REACH: f32 = 0.22;
pub(crate) const BOARD_IN: f32 = 0.5;
pub(crate) const BOARD_OUT: f32 = 0.46;
pub(crate) const BOARD_CLEAR: f32 = 0.2;
/// How fast he moves round to the door, m/s.
pub(crate) const BOARD_RUN: f32 = 6.0;

#[derive(Clone, Debug)]
pub struct Board {
    pub car: u32,
    pub leaving: bool,
    /// Seconds into the sequence (stands still while a moving vehicle pulls up).
    pub t: f32,
    /// Seconds since it began, whatever happened: the sequence is forced to finish in time.
    pub total: f32,
    /// The way to the door in the vehicle's frame, (right, forward); the last point is the door.
    pub path: [(f32, f32); 4],
    pub n: usize,
    pub len: f32,
    /// 1 = by the right-hand door or step, -1 = the left.
    pub side: f32,
    pub trap: bool,
    pub latch: bool,
}

impl Board {
    fn walk_t(&self) -> f32 {
        (self.len / BOARD_RUN).max(0.08)
    }
    fn in_t(&self) -> f32 {
        if self.trap { BOARD_IN + 0.3 } else { BOARD_IN }
    }
    fn out_t(&self) -> f32 {
        if self.trap { BOARD_OUT + 0.12 } else { BOARD_OUT }
    }
    /// The stage and how far through it (0..1).
    pub fn stage(&self) -> (BoardStage, f32) {
        if self.leaving {
            if self.t < self.out_t() {
                (BoardStage::Out, self.t / self.out_t())
            } else {
                (BoardStage::Clear, ((self.t - self.out_t()) / BOARD_CLEAR).min(1.0))
            }
        } else {
            let w = self.walk_t();
            if self.t < w {
                (BoardStage::Approach, self.t / w)
            } else if self.t < w + BOARD_REACH {
                (BoardStage::Reach, (self.t - w) / BOARD_REACH)
            } else {
                (BoardStage::In, ((self.t - w - BOARD_REACH) / self.in_t()).min(1.0))
            }
        }
    }
    /// Whole length of the sequence in seconds.
    pub(crate) fn duration(&self) -> f32 {
        if self.leaving { self.out_t() + BOARD_CLEAR } else { self.walk_t() + BOARD_REACH + self.in_t() }
    }
    /// Point at a distance along the path, and the direction of travel there (right, forward).
    fn along(&self, d: f32) -> ((f32, f32), (f32, f32)) {
        let mut left = d.max(0.0);
        let mut dir = (0.0, 1.0);
        for k in 0..self.n.saturating_sub(1) {
            let (a, b) = (self.path[k], self.path[k + 1]);
            let l = (b.0 - a.0).hypot(b.1 - a.1);
            if l > 1e-4 {
                dir = ((b.0 - a.0) / l, (b.1 - a.1) / l);
            }
            if left <= l || k + 2 == self.n {
                let t = if l > 1e-4 { (left / l).min(1.0) } else { 1.0 };
                return ((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), dir);
            }
            left -= l;
        }
        (self.path[self.n.saturating_sub(1)], dir)
    }
}

/// What the renderer needs to pose somebody getting in or out.
#[derive(Clone, Copy, Debug)]
pub struct BoardView {
    pub car: u32,
    pub stage: BoardStage,
    pub k: f32,
    pub trap: bool,
    pub side: f32,
    pub seat_y: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HKind {
    #[default]
    Ped,
    Cop,
    Swat,
}

/// A `Human::look` with this bit set is one of the story's named people, by their index in
/// `meshgen::CAST_MODELS` (`render::ped_model`).
pub const NAMED_LOOK: u32 = 1 << 30;

#[derive(Default)]
pub struct Human {
    pub id: u32,
    pub kind: HKind,
    pub look: u32,
    pub x: f32,
    pub z: f32,
    pub y: f32,
    pub vy: f32,
    pub kx: f32,
    pub kz: f32,
    pub heading: f32,
    pub hp: f32,
    pub dead: bool,
    pub dead_t: f32,
    pub phase: f32,
    pub speed: f32,
    pub panic: f32,
    pub threat: (f32, f32),
    pub turn: f32,
    pub turn_t: f32,
    pub hit_cd: f32,
    pub fire_cd: f32,
    pub los_t: f32,
    pub see: bool,
    pub node: Option<(i32, i32, i32, i32)>,
    pub beach: bool,
    pub tx: f32,
    pub tz: f32,
    pub jx: f32,
    pub jz: f32,
    pub stuck_t: f32,
    pub lx: f32,
    pub lz: f32,
    pub remove: bool,
    pub aiming: bool,
    pub armed: bool,
    pub rag: Option<Box<Ragdoll>>,
    /// Somebody at a place (`crowd.rs`): where they belong and what they do there.
    pub stay: Option<crate::crowd::Stay>,
    /// How they hold themselves when stood still at their place: 0 standing, 1 sat, 2 leaning.
    pub pose: u8,
    /// STORY HOOK: one of a story scene's people (`story::Director` moves them; no AI of their own).
    pub actor: bool,
    /// STORY HOOK: what their hands are doing, an index into `story::data::GESTURES` (0 none).
    pub gesture: u8,
    /// BOXING HOOK: squared up, or been hit, or fighting the player (`boxing.rs`, `fight.rs`).
    pub fight: Option<Box<crate::boxing::Fighter>>,
    /// GANG HOOK: 1 = on the phone (a lookout ringing ahead).
    pub signal: u8,
    /// STORY HOOK: how a story scene has them act: look, face, speech, hands (`gesture.rs`).
    pub perf: crate::gesture::Perform,
    /// STEALTH HOOK: one of the warehouse's guards (`stealth.rs` moves them).
    pub guard: bool,
}

pub(crate) struct Weapon {
    pub name: &'static str,
    pub snd: &'static str,
    pub dmg: f32,
    pub rate: f32,
    pub spread: f32,
    pub pellets: u32,
    pub auto: bool,
}

pub(crate) const WEAPONS: [Weapon; 4] = [
    Weapon { name: "Pistol", snd: "pistol", dmg: 26.0, rate: 0.28, spread: 0.008, pellets: 1, auto: false },
    Weapon { name: "SMG", snd: "smg", dmg: 15.0, rate: 0.075, spread: 0.022, pellets: 1, auto: true },
    Weapon { name: "Shotgun", snd: "shotgun", dmg: 14.0, rate: 0.75, spread: 0.06, pellets: 8, auto: false },
    Weapon { name: "Launcher", snd: "launcher", dmg: 160.0, rate: 1.1, spread: 0.0, pellets: 1, auto: false },
];

pub struct Player {
    pub x: f32,
    pub z: f32,
    pub y: f32,
    pub vy: f32,
    pub heading: f32,
    pub hp: f32,
    pub armor: f32,
    pub car: Option<u32>,
    pub dead: bool,
    pub cash: i64,
    pub weapon: usize,
    pub ammo: [i32; 4],
    pub cd: f32,
    pub aim_t: f32,
    pub phase: f32,
    pub speed: f32,
    pub kx: f32,
    pub kz: f32,
    pub hit_cd: f32,
    pub vx: f32,
    pub vz: f32,
    pub regen_t: f32,
    pub fire_latch: bool,
    pub rag: Option<Box<Ragdoll>>,
    pub step_t: f32,
    /// Getting into or out of a vehicle.
    pub board: Option<Board>,
    /// STORY HOOK: Ladjo's acting in a story scene: look, face, speech, hands (`gesture.rs`).
    pub perf: crate::gesture::Perform,
    /// MOVES: sprint, jump and roll state (`sim/moves.rs`).
    pub moves: moves::Moves,
}

#[derive(Default)]
pub struct Heat {
    pub points: f32,
    pub level: u8,
    pub unseen: f32,
    pub seen: bool,
    pub bust_t: f32,
    pub busting: bool,
}

pub struct Cam {
    pub yaw: f32,
    pub pitch: f32,
    pub pos: V3,
    pub target: V3,
    pub dist: f32,
    pub idle: f32,
    pub shake: f32,
    /// Vertical field of view, radians (the game's 58 degrees; a story shot's lens changes it).
    pub fov: f32,
}

pub(crate) struct Rocket {
    pub id: u32,
    pub p: V3,
    pub d: V3,
    pub life: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickKind {
    Health,
    Armor,
    Ammo,
    Cash,
}

pub struct Pickup {
    pub id: u32,
    pub kind: PickKind,
    pub x: f32,
    pub z: f32,
    pub ttl: f32,
    pub amount: i64,
    /// 0 = an ordinary pickup. 1 = job marker, 2 = work board: markers only, never collected.
    pub tag: u8,
}

#[derive(Default)]
pub(crate) struct Heli {
    pub active: bool,
    pub down: bool,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vy: f32,
    pub yaw: f32,
    pub hp: f32,
    pub ang: f32,
    pub fire_cd: f32,
    pub respawn: f32,
    pub spin: f32,
}

/// Loose street object that can be knocked over and thrown around.
#[derive(Default)]
pub struct Prop {
    pub id: u32,
    pub kind: PropKind,
    pub color: u32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub vx: f32,
    pub vy: f32,
    pub vz: f32,
    pub yaw: f32,
    pub tumble: f32,
    pub spin: f32,
    /// 0 standing, 1 airborne, 2 lying
    pub state: u8,
}

pub enum Fx {
    Water { p: V3 },
    Explosion { p: V3, size: f32 },
    Smoke { p: V3, dark: bool },
    Fire { p: V3 },
    Spark { p: V3 },
    Blood { p: V3 },
    Tracer { a: V3, b: V3, cop: bool },
    Sound { name: &'static str, vol: f32 },
    Toast(String),
    Big(String, String),
    ClearBig,
    Hurt,
}

pub struct Sim {
    pub world: World,
    pub rng: Rng,
    pub time: f32,
    pub player: Player,
    pub cars: Vec<Car>,
    pub humans: Vec<Human>,
    pub(crate) rockets: Vec<Rocket>,
    pub pickups: Vec<Pickup>,
    pub props: Vec<Prop>,
    /// Broken hydrants: (x, z, seconds left)
    pub jets: Vec<(f32, f32, f32)>,
    pub skid: f32,
    scream_cd: f32,
    pub(crate) heli: Heli,
    pub heat: Heat,
    pub cam: Cam,
    pub fx: Vec<Fx>,
    pub prompt: &'static str,
    pub district: String,
    pub discovered: std::collections::HashSet<String>,
    /// Jobs and progression (see jobs.rs).
    pub jobs: crate::jobs::Jobs,
    /// Horses on greens and in pastures, and the coursing fields (see animals.rs).
    pub horses: Vec<crate::animals::Horse>,
    pub courses: Vec<crate::animals::Course>,
    next_id: u32,
    respawn_t: f32,
    busted: bool,
    spawn_t: f32,
    dispatch_t: f32,
    clean_t: f32,
    force_trap: bool,
    /// Hour of the day, 0-24 (the application sets it; it decides who is about, `crowd.rs`).
    pub hour: f32,
    /// Blocks whose people at places are there: the part of the day they were filled for, and
    /// whether in full.
    pub crowd: std::collections::HashMap<(i32, i32), (u8, bool)>,
    pub crowd_t: f32,
    /// BOXING HOOK: fists, fair fights, street fights (`fight.rs`).
    pub boxing: crate::fight::Boxing,
    /// GANG HOOK: Mallone's organisation (`gang.rs`).
    pub gang: crate::gang::Gang,
    /// PREJUDICE HOOK: stop and search, shopkeepers, the Gazette (`prejudice.rs`).
    pub prej: crate::prejudice::Prejudice,
    /// DRIVEN HOOK: somebody else at the wheel with the player beside them (`driven.rs`).
    pub driven: Option<crate::driven::Driven>,
    /// STEALTH HOOK: the warehouse's guards, dogs, doors and distractions (`stealth.rs`).
    pub stealth: crate::stealth::Stealth,
}

enum Hit {
    None,
    Human(usize),
    Car(usize),
    Heli,
    World,
}

fn ray_sphere(o: V3, d: V3, c: V3, r: f32) -> Option<f32> {
    let oc = o - c;
    let b = oc.dot(&d);
    let cc = oc.dot(&oc) - r * r;
    let disc = b * b - cc;
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    (t > 0.0).then_some(t)
}

/// Walk-cycle phase advance in radians per metre: short quick steps at a stroll, long strides at a
/// sprint, so the cadence stays believable across speeds.
pub fn gait_rate(speed: f32) -> f32 {
    if speed <= 1.5 {
        3.9
    } else if speed <= 4.2 {
        3.9 - (speed - 1.5) / 2.7 * 1.75
    } else {
        2.15 - ((speed - 4.2) / 3.4).min(1.0) * 0.45
    }
}

use crate::math::lerp_angle;
use crate::math::smooth01;

// ---------------------------------------------------------------------------------------------
// Simulation
// ---------------------------------------------------------------------------------------------

impl Sim {
    pub fn new(seed: u32) -> Self {
        let mut s = Sim {
            world: World::default(),
            rng: Rng(seed | 1),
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
            cam: Cam { yaw: -PI / 2.0, pitch: 0.28, pos: v3(-65.0, 3.0, 14.5), target: v3(-70.4, 1.6, 14.5), dist: 5.2, idle: 9.0, shake: 0.0, fov: 58f32.to_radians() },
            fx: vec![],
            prompt: "",
            district: String::new(),
            discovered: Default::default(),
            jobs: Default::default(),
            horses: vec![],
            courses: vec![],
            next_id: 1,
            respawn_t: 0.0,
            busted: false,
            spawn_t: 0.0,
            dispatch_t: 0.0,
            clean_t: 0.0,
            force_trap: false,
            hour: 6.25,
            crowd: Default::default(),
            crowd_t: 0.0,
            boxing: Default::default(),
            gang: Default::default(),
            prej: Default::default(),
            driven: None,
            stealth: Default::default(),
        };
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
        s.player.y = ground_y(s.player.x, s.player.z);
        s.cam.pos.y += s.player.y;
        s.cam.target.y += s.player.y;
        s.district = district_name(cell_of(s.player.x, s.player.z).0, cell_of(s.player.x, s.player.z).1);
        s.discovered.insert(s.district.clone());
        s
    }

    pub(crate) fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    pub fn car_index(&self, id: u32) -> Option<usize> {
        self.cars.iter().position(|c| c.id == id)
    }
    pub(crate) fn car_mut(&mut self, id: u32) -> Option<&mut Car> {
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

    pub fn spawn_car(&mut self, kind: CarKind, x: f32, z: f32, h: f32, color: u32) -> u32 {
        let id = self.id();
        let sp = kind.spec();
        let rad = sp.w * 0.56;
        self.cars.push(Car { id, kind, color, x, z, h, hp: sp.hp, burn: -1.0, hb: true, pristine: true, rad, off: sp.len / 2.0 - rad, wind: 1.0, ..Default::default() });
        id
    }

    pub fn spawn_human(&mut self, kind: HKind, x: f32, z: f32) -> usize {
        let id = self.id();
        let look = self.rng.0 ^ id.wrapping_mul(2654435761);
        let hp = match kind {
            HKind::Ped => 40.0,
            HKind::Cop => 75.0,
            HKind::Swat => 130.0,
        };
        let h = Human {
            id,
            kind,
            look,
            x,
            z,
            hp,
            heading: self.rng.range(-PI, PI),
            phase: self.rng.range(0.0, 6.0),
            fire_cd: self.rng.range(0.3, 1.2),
            jx: self.rng.range(-0.9, 0.9),
            jz: self.rng.range(-0.9, 0.9),
            tx: x,
            tz: z,
            lx: x,
            lz: z,
            ..Default::default()
        };
        self.humans.push(h);
        self.humans.len() - 1
    }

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
        self.player.y = crate::world::ground_y(x, z);
        self.player.heading = h;
        self.cam.yaw = h + std::f32::consts::PI;
        self.world.ensure(x, z, 10_000);
        self.absorb_fresh_cells();
    }

    pub(crate) fn absorb_fresh_cells(&mut self) {
        let fresh = std::mem::take(&mut self.world.fresh);
        for k in fresh {
            self.board_spawn(k);
            self.animals_absorb(k);
            let (parked, picks, props) = match self.world.cells.get(&k) {
                Some(c) => (c.parked.clone(), c.pickups.clone(), c.props.clone()),
                None => continue,
            };
            for ps in props {
                let id = self.id();
                self.props.push(Prop { id, kind: ps.kind, color: ps.color, x: ps.x, y: ground_y(ps.x, ps.z), z: ps.z, yaw: ps.yaw, ..Default::default() });
            }
            for (x, z, h) in parked {
                if self.cars.iter().any(|c| (c.x - x).abs() < 5.0 && (c.z - z).abs() < 5.0) {
                    continue;
                }
                // keep the kerb ahead of the starter car clear so the first drive is not a crash
                if (x + 74.0).abs() < 3.8 && (10.0..80.0).contains(&z) {
                    continue;
                }
                let r = self.rng.f();
                let kind = civilian_kind(r);
                let col = CAR_COLORS[self.rng.idx(12)];
                self.spawn_car(kind, x, z, h, col);
            }
            for (n, (x, z)) in picks.into_iter().enumerate() {
                let kind = [PickKind::Health, PickKind::Armor, PickKind::Ammo][(hash(k.0, k.1, 40 + n as u32) % 3) as usize];
                let id = self.id();
                self.pickups.push(Pickup { id, kind, x, z, ttl: -1.0, amount: 0, tag: 0 });
            }
        }
    }

    /// Harness: an NPC horse and trap on a lane near the player.
    pub fn spawn_npc_trap(&mut self) -> bool {
        self.force_trap = true;
        let ok = self.spawn_traffic(true);
        self.force_trap = false;
        ok
    }

    /// Harness: sits the player on the nearest vehicle at once, no getting in.
    pub fn mount_nearest(&mut self) {
        let (px, pz) = (self.player.x, self.player.z);
        let best = (0..self.cars.len()).filter(|i| !self.cars[*i].wreck && self.cars[*i].burn < 0.0).min_by(|a, b| (self.cars[*a].x - px).hypot(self.cars[*a].z - pz).total_cmp(&(self.cars[*b].x - px).hypot(self.cars[*b].z - pz)));
        if let Some(i) = best {
            if let Some(j) = self.player_car() {
                self.cars[j].driver = Driver::None;
            }
            if self.cars[i].driver == Driver::Ai {
                self.bail_out(i, false);
            }
            self.seat_player(i);
            self.cam.yaw = self.cars[i].h;
        }
    }

    /// Snapshot fields for the harness: horses, traps, getting in and out, coursing.
    pub fn animals_snapshot(&self) -> String {
        let car = self.player_car().map(|i| &self.cars[i]);
        let trap = car.filter(|c| c.is_trap());
        let boarding = match self.player.board.as_ref().map(|b| b.stage().0) {
            None => "",
            Some(BoardStage::Approach) => "approach",
            Some(BoardStage::Reach) => "reach",
            Some(BoardStage::In) => "in",
            Some(BoardStage::Out) => "out",
            Some(BoardStage::Clear) => "clear",
        };
        let (px, pz) = (self.player.x, self.player.z);
        let near_trap = self.cars.iter().filter(|c| c.is_trap() && c.driver == Driver::Ai).map(|c| (c.x - px).hypot(c.z - pz)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m });
        let near_horse = self.horses.iter().filter(|h| !h.away).map(|h| (h.x - px).hypot(h.z - pz)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m });
        let c = self.nearest_course().map(|i| &self.courses[i]);
        format!(
            ",\"bus_dist\":{:.0},\"bus_wait\":{:.1},\"bus_stop\":\"{}\",\"on_trap\":{},\"gait\":{},\"wind\":{:.2},\"bolting\":{},\"car_broken\":{},\"boarding\":\"{}\",\"traps\":{},\"trap_dist\":{:.0},\"horses\":{},\"horses_loose\":{},\"horse_dist\":{:.0},\"course\":\"{}\",\"course_runs\":{},\"course_gap\":{:.1},\"hare_out\":{},\"dog_kmh\":{:.0}",
            self.bus().map_or(-1.0, |b| (b.x - px).hypot(b.z - pz)),
            self.bus().and_then(|b| b.ai.as_ref()).map_or(0.0, |a| a.wait),
            self.bus().filter(|b| b.speed() < 0.6).and_then(|b| b.ai.as_ref()).filter(|a| a.wait > 0.0).and_then(|a| a.bus).and_then(crate::bus::bus_stop_at).map_or("", |s| s.name),
            trap.is_some(),
            trap.map_or(-1, |c| horse_gait(c.fwd()) as i32),
            trap.map_or(0.0, |c| c.wind),
            trap.map_or(false, |c| c.bolt > 0.0),
            car.map_or(false, |c| c.broken()),
            boarding,
            self.cars.iter().filter(|c| c.is_trap() && c.driver == Driver::Ai).count(),
            near_trap,
            self.horses.len(),
            self.horses.iter().filter(|h| h.spot.roam > 0.0).count(),
            near_horse,
            c.map_or("", |c| c.phase.key()),
            c.map_or(0, |c| c.runs),
            c.map_or(0.0, |c| c.closest),
            c.map_or(false, |c| c.hare_out),
            c.map_or(0.0, |c| c.dog.speed * 3.6),
        )
    }

    fn spawn_traffic(&mut self, initial: bool) -> bool {
        self.spawn_traffic_graph(initial)
    }

    fn spawn_ped(&mut self, initial: bool) -> bool {
        self.spawn_ped_graph(initial)
    }

    // ---------------- heat ----------------

    pub fn crime(&mut self, pts: f32, min_level: u8) {
        if self.player.dead {
            return;
        }
        // PREJUDICE HOOK: the same act counts for more when it is him
        let pts = self.prej_heat(pts);
        self.heat.points += pts;
        const T: [f32; 6] = [0.0, 1.0, 40.0, 110.0, 220.0, 380.0];
        let mut lvl = 0u8;
        for (i, t) in T.iter().enumerate() {
            if self.heat.points >= *t {
                lvl = i as u8;
            }
        }
        lvl = lvl.max(min_level).max(self.heat.level).min(5);
        if lvl > self.heat.level {
            if self.heat.level == 0 {
                self.heat.unseen = 0.0;
                for c in self.cars.iter_mut() {
                    if c.kind.is_cop() && !c.wreck {
                        if let Some(ai) = c.ai.as_mut() {
                            ai.chase = true;
                        }
                    }
                }
            }
            self.heat.level = lvl;
            self.heat.points = self.heat.points.max(T[lvl as usize]);
            self.fx.push(Fx::Sound { name: "heat", vol: 1.0 });
            let msg = ["", "HEAT x1 - MUSKRA'S CALLED", "HEAT x2 - ARMED RESPONSE", "HEAT x3 - EVERY PANDA IN TOWN", "HEAT x4 - CHOPPER UP", "HEAT x5 - RIOT VANS"][lvl as usize];
            self.fx.push(Fx::Toast(msg.to_string()));
        }
    }

    fn clear_heat(&mut self, msg: Option<&str>) {
        if self.heat.level > 0 {
            if let Some(m) = msg {
                self.fx.push(Fx::Toast(m.to_string()));
                self.fx.push(Fx::Sound { name: "evade", vol: 1.0 });
            }
        }
        self.heat = Heat::default();
        for c in self.cars.iter_mut() {
            if let Some(ai) = c.ai.as_mut() {
                ai.chase = false;
                ai.direct = false;
            }
        }
    }

    pub(crate) fn scare(&mut self, x: f32, z: f32, r: f32) {
        let mut newly = false;
        for h in self.humans.iter_mut() {
            if h.kind == HKind::Ped && !h.dead && (h.x - x).abs() < r && (h.z - z).abs() < r {
                newly |= h.panic <= 0.0;
                h.panic = 6.0 + (h.id % 5) as f32;
                h.threat = (x, z);
            }
        }
        if newly && self.scream_cd <= 0.0 {
            self.scream_cd = 1.2;
            self.snd("scream", x, z, 0.9);
        }
        for c in self.cars.iter_mut() {
            if (c.x - x).abs() < r && (c.z - z).abs() < r {
                if let Some(ai) = c.ai.as_mut() {
                    if !ai.chase {
                        ai.panic = 6.0;
                    }
                }
                // gunfire and bangs close by: a horse in harness takes fright and runs
                if c.is_trap() && !c.broken() && (c.x - x).hypot(c.z - z) < r * 0.6 {
                    c.bolt = c.bolt.max(3.0);
                }
            }
        }
    }

    // ---------------- damage ----------------

    fn hurt_player(&mut self, dmg: f32) {
        if self.player.dead {
            return;
        }
        let a = self.player.armor.min(dmg);
        self.player.armor -= a;
        self.player.hp -= dmg - a;
        self.player.regen_t = 6.0;
        // being hit stops him getting in (he is left on his feet) and hurries him out
        self.player.board = None;
        self.fx.push(Fx::Hurt);
        if self.player.hp <= 0.0 {
            self.player.hp = 0.0;
            self.end_run(false);
        }
    }

    fn end_run(&mut self, busted: bool) {
        if self.player.dead {
            return;
        }
        self.player.dead = true;
        self.busted = busted;
        self.job_fail(if busted { "Nicked, and the muskra's kept the lot" } else { "You were in no state to finish it" });
        self.respawn_t = 4.5;
        self.player.board = None;
        if let Some(i) = self.player_car() {
            let c = &mut self.cars[i];
            c.driver = Driver::None;
            c.throttle = 0.0;
            c.hb = true;
            self.player.x = c.x + c.h.cos() * 2.0;
            self.player.z = c.z - c.h.sin() * 2.0;
            self.player.car = None;
        }
        if !busted && self.player.rag.is_none() {
            let p = &mut self.player;
            p.rag = Some(Box::new(Ragdoll::new(p.x, p.y, p.z, p.heading, v3(p.kx, p.vy.max(0.5), p.kz), &mut self.rng)));
        }
        let loss = self.player.cash / 10;
        if busted {
            self.fx.push(Fx::Big("NICKED".into(), format!("The muskra's took \u{a3}{} off you", loss)));
        } else {
            self.fx.push(Fx::Big("FLOGGED".into(), format!("Patched up at the General: \u{a3}{}", loss)));
        }
        self.fx.push(Fx::Sound { name: "fail", vol: 1.0 });
    }

    fn respawn(&mut self) {
        let p = &mut self.player;
        p.cash -= p.cash / 10;
        p.dead = false;
        p.rag = None;
        p.hp = 100.0;
        p.armor = 0.0;
        // on the pavement of a street a little way from where it ended (south of it when the
        // police took him, north when he was knocked down)
        let n = crate::roads::net();
        let want = [p.x, p.z + if self.busted { 90.0 } else { -90.0 }];
        if let Some(sp) = n.spot_near(want, 2000.0) {
            let q = n.pave(sp);
            p.x = q[0];
            p.z = q[1];
        }
        p.y = ground_y(p.x, p.z);
        p.kx = 0.0;
        p.kz = 0.0;
        p.heading = -PI / 2.0;
        p.ammo = [-1, p.ammo[1].max(200), p.ammo[2].max(20), p.ammo[3].max(4)];
        self.cam.yaw = -PI / 2.0;
        self.clear_heat(None);
        for h in self.humans.iter_mut() {
            if h.kind != HKind::Ped {
                h.remove = true;
            }
        }
        for c in self.cars.iter_mut() {
            if c.kind.is_cop() {
                c.dead = true;
            }
        }
        self.heli.active = false;
        self.heli.down = false;
        self.heli.respawn = 0.0;
        self.fx.push(Fx::ClearBig);
    }

    fn hurt_human(&mut self, i: usize, dmg: f32, by_player: bool, kx: f32, kz: f32) {
        let (kind, x, y, z, dead_now, id);
        {
            let h = &mut self.humans[i];
            if h.dead {
                return;
            }
            h.hp -= dmg;
            h.kx += kx;
            h.kz += kz;
            kind = h.kind;
            x = h.x;
            y = h.y;
            z = h.z;
            id = h.id;
            if h.hp <= 0.0 {
                h.dead = true;
                h.dead_t = 0.0;
                h.aiming = false;
                dead_now = true;
                match h.rag.as_mut() {
                    Some(rd) => rd.impulse(v3(kx, 0.5, kz) * 0.5),
                    None => h.rag = Some(Box::new(Ragdoll::new(h.x, h.y, h.z, h.heading, v3(h.kx, h.vy.max(0.0), h.kz), &mut self.rng))),
                }
            } else {
                dead_now = false;
                if kind == HKind::Ped {
                    h.panic = 8.0;
                    h.threat = (self.player.x, self.player.z);
                }
            }
        }
        self.fx.push(Fx::Blood { p: v3(x, y + 1.2, z) });
        if by_player {
            if kind == HKind::Ped {
                self.crime(8.0, 1);
            } else {
                self.crime(18.0, 2);
            }
        }
        if dead_now {
            if kind == HKind::Ped {
                let amount = 20 + (id % 100) as i64;
                let pid = self.id();
                self.pickups.push(Pickup { id: pid, kind: PickKind::Cash, x, z, ttl: 40.0, amount, tag: 0 });
                if by_player {
                    self.crime(14.0, 1);
                }
            } else if by_player {
                self.crime(35.0, 3);
                self.player.cash += 200;
            }
        }
    }

    /// Knocks a living character off their feet for a moment.
    pub(crate) fn knock_human(&mut self, i: usize, secs: f32) {
        let h = &mut self.humans[i];
        if h.dead || h.rag.is_some() {
            return;
        }
        let mut rd = Ragdoll::new(h.x, h.y, h.z, h.heading, v3(h.kx, h.vy.max(0.0), h.kz), &mut self.rng);
        rd.t = secs;
        h.rag = Some(Box::new(rd));
        h.aiming = false;
    }

    pub fn knock_player(&mut self, secs: f32) {
        self.player.board = None;
        let p = &mut self.player;
        if p.car.is_some() || p.rag.is_some() {
            return;
        }
        let mut rd = Ragdoll::new(p.x, p.y, p.z, p.heading, v3(p.kx, p.vy.max(0.0), p.kz), &mut self.rng);
        rd.t = secs;
        p.rag = Some(Box::new(rd));
    }

    fn hurt_car(&mut self, i: usize, dmg: f32, by_player: bool) {
        let bail;
        {
            let c = &mut self.cars[i];
            if c.wreck {
                return;
            }
            if c.kind == CarKind::Trap {
                // A trap takes knocks until a wheel comes off; nothing burns or blows up and the
                // horse is never hurt. It just will not go until it is mended.
                c.pristine = false;
                let was = c.hp;
                c.hp = (c.hp - dmg * 0.6).max(0.0);
                if was <= 0.0 || c.hp > 0.0 {
                    return;
                }
                c.bolt = 0.0;
                c.throttle = 0.0;
                c.hb = true;
                let (x, z, ai, pl) = (c.x, c.z, c.driver == Driver::Ai, c.driver == Driver::Player);
                self.snd("crash", x, z, 0.7);
                if ai {
                    self.bail_out(i, true);
                }
                if pl {
                    self.fx.push(Fx::Toast("THE TRAP'S SHED A WHEEL".into()));
                } else if by_player {
                    self.crime(8.0, 1);
                }
                return;
            }
            c.hp -= dmg;
            c.pristine = false;
            if by_player {
                c.p_hit = true;
            }
            if c.hp > 0.0 || c.burn >= 0.0 {
                return;
            }
            c.hp = 0.0;
            c.burn = crate::fx::FUSE;
            bail = c.driver == Driver::Ai;
        }
        if bail {
            self.bail_out(i, true);
        }
    }

    /// AI occupants leave the car.
    fn bail_out(&mut self, i: usize, panic: bool) {
        let (x, z, h, cop, swat, n) = {
            let c = &mut self.cars[i];
            let r = (c.x, c.z, c.h, c.kind.is_cop(), c.kind == CarKind::Swat, c.officers);
            c.driver = Driver::None;
            c.ai = None;
            c.officers = 0;
            c.throttle = 0.0;
            c.hb = true;
            r
        };
        let (lx, lz) = (h.cos(), -h.sin());
        if cop {
            for k in 0..n.max(1) {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let back = (k / 2) as f32 * 1.4;
                let idx = self.spawn_human(if swat { HKind::Swat } else { HKind::Cop }, x + lx * 1.9 * side - h.sin() * back, z + lz * 1.9 * side - h.cos() * back);
                self.humans[idx].armed = true;
            }
        } else {
            let idx = self.spawn_human(HKind::Ped, x + lx * 1.9, z + lz * 1.9);
            let hmn = &mut self.humans[idx];
            hmn.node = None;
            if panic {
                hmn.panic = 12.0;
                hmn.threat = (x, z);
            }
        }
    }

    fn explode(&mut self, p: V3, radius: f32, dmg: f32, by_player: bool) {
        self.fx.push(Fx::Explosion { p, size: radius / 9.0 });
        self.snd("boom", p.x, p.z, 1.4);
        let dp = (p.x - self.player.x).hypot(p.z - self.player.z);
        self.cam.shake = self.cam.shake.max((1.0 - dp / 60.0).max(0.0) * 0.9);
        for i in 0..self.humans.len() {
            let (dx, dz) = (self.humans[i].x - p.x, self.humans[i].z - p.z);
            let d = dx.hypot(dz);
            if d < radius {
                let f = 1.0 - d / radius;
                let n = d.max(0.3);
                self.humans[i].vy = 4.0 + 5.0 * f;
                self.hurt_human(i, dmg * f, by_player, dx / n * 12.0 * f, dz / n * 12.0 * f);
                self.knock_human(i, 2.0);
            }
        }
        for pr in self.props.iter_mut() {
            let (dx, dz) = (pr.x - p.x, pr.z - p.z);
            let d = dx.hypot(dz);
            if d < radius + 1.0 {
                let f = 1.0 - d / (radius + 1.0);
                let n = d.max(0.3);
                pr.vx = dx / n * 16.0 * f;
                pr.vz = dz / n * 16.0 * f;
                pr.vy = 5.0 + 9.0 * f;
                pr.spin = 9.0;
                pr.state = 1;
            }
        }
        if self.player.car.is_none() && dp < radius {
            let f = 1.0 - dp / radius;
            let n = dp.max(0.3);
            self.player.kx += (self.player.x - p.x) / n * 10.0 * f;
            self.player.kz += (self.player.z - p.z) / n * 10.0 * f;
            self.player.vy = 3.0 + 3.0 * f;
            self.knock_player(1.4);
            self.hurt_player(dmg * f * 0.55);
        }
        for i in 0..self.cars.len() {
            let (dx, dz) = (self.cars[i].x - p.x, self.cars[i].z - p.z);
            let d = dx.hypot(dz);
            let r = radius + 2.0;
            if d < r && d > 0.01 {
                let f = 1.0 - d / r;
                let m = self.cars[i].kind.spec().mass;
                self.cars[i].vx += dx / d * 14.0 * f / m;
                self.cars[i].vz += dz / d * 14.0 * f / m;
                self.hurt_car(i, dmg * f * 0.9, by_player);
            }
        }
        if self.heli.active && !self.heli.down {
            let d = (v3(self.heli.x, self.heli.y, self.heli.z) - p).norm();
            if d < radius + 4.0 {
                self.heli.hp -= dmg * 1.5;
            }
        }
        self.scare(p.x, p.z, 70.0);
    }

    // ---------------- ray casting ----------------

    fn ray_hit(&self, o: V3, d: V3, max_t: f32, min_t: f32, skip_car: Option<usize>) -> (f32, Hit) {
        let mut best = max_t;
        let mut hit = Hit::None;
        if let Some(t) = self.world.ray_boxes(o, d, best) {
            best = t;
            hit = Hit::World;
        }
        // the ground: march along the ray until it dips under the terrain, then bisect
        {
            let step = 2.5f32;
            let mut t0 = 0.0f32;
            while t0 < best {
                let t1 = (t0 + step).min(best);
                let p = o + d * t1;
                if p.y < ground_y(p.x, p.z) {
                    let (mut a, mut b) = (t0, t1);
                    for _ in 0..6 {
                        let m = (a + b) * 0.5;
                        let q = o + d * m;
                        if q.y < ground_y(q.x, q.z) {
                            b = m;
                        } else {
                            a = m;
                        }
                    }
                    if b > 0.0 && b < best {
                        best = b;
                        hit = Hit::World;
                    }
                    break;
                }
                t0 = t1;
            }
        }
        for (i, h) in self.humans.iter().enumerate() {
            if h.dead || (h.x - o.x).abs() > max_t || (h.z - o.z).abs() > max_t {
                continue;
            }
            for yy in [0.55, 1.35] {
                if let Some(t) = ray_sphere(o, d, v3(h.x, h.y + yy, h.z), 0.5) {
                    if t > min_t && t < best {
                        best = t;
                        hit = Hit::Human(i);
                    }
                }
            }
        }
        for (i, c) in self.cars.iter().enumerate() {
            if Some(i) == skip_car {
                continue;
            }
            let hh = c.kind.spec().h;
            if let Some(t) = ray_sphere(o, d, v3(c.x, ground_y(c.x, c.z) + 0.7 + hh * 0.3, c.z), 1.5 + hh * 0.3) {
                if t > min_t && t < best {
                    best = t;
                    hit = Hit::Car(i);
                }
            }
        }
        if self.heli.active {
            if let Some(t) = ray_sphere(o, d, v3(self.heli.x, self.heli.y, self.heli.z), 2.8) {
                if t > min_t && t < best {
                    best = t;
                    hit = Hit::Heli;
                }
            }
        }
        (best, hit)
    }

    fn fire(&mut self) {
        let wi = self.player.weapon;
        let w = &WEAPONS[wi];
        if self.player.ammo[wi] == 0 {
            self.fx.push(Fx::Sound { name: "click", vol: 0.6 });
            self.player.weapon = 0;
            self.player.cd = 0.3;
            return;
        }
        if self.player.ammo[wi] > 0 {
            self.player.ammo[wi] -= 1;
        }
        self.player.cd = w.rate;
        // STEALTH HOOK: everybody in the warehouse hears a shot
        let (px, pz) = (self.player.x, self.player.z);
        self.stealth.noise(crate::stealth::NoiseKind::Gun, px, pz);
        self.player.aim_t = 0.8;
        let car = self.player_car();
        let o = self.cam.pos;
        let dir = (self.cam.target - self.cam.pos).normalize();
        let min_t = self.cam.dist * 0.9;
        let fwd = v3(self.cam.yaw.sin(), 0.0, self.cam.yaw.cos());
        let muzzle = v3(self.player.x, self.player.y + if car.is_some() { 1.5 } else { 1.45 }, self.player.z) + fwd * 0.6;
        self.fx.push(Fx::Sound { name: w.snd, vol: 1.0 });
        if wi == 3 {
            let (t, _) = self.ray_hit(o, dir, 300.0, min_t, car);
            let aim = o + dir * t;
            let d = (aim - muzzle).normalize();
            let id = self.id();
            self.rockets.push(Rocket { id, p: muzzle + d * 1.2, d, life: 4.0 });
        } else {
            for _ in 0..w.pellets {
                let d = (dir + v3(self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0), self.rng.range(-1.0, 1.0)) * w.spread).normalize();
                let (t, hit) = self.ray_hit(o, d, 240.0, min_t, car);
                let pt = o + d * t;
                self.fx.push(Fx::Tracer { a: muzzle, b: pt, cop: false });
                match hit {
                    Hit::Human(i) => self.hurt_human(i, w.dmg, true, d.x * 2.0, d.z * 2.0),
                    Hit::Car(i) => {
                        self.fx.push(Fx::Spark { p: pt });
                        self.hurt_car(i, w.dmg * 0.55, true);
                        let cop = self.cars[i].kind.is_cop();
                        if cop {
                            self.crime(3.0, 2);
                        }
                        if let Some(ai) = self.cars[i].ai.as_mut() {
                            if !ai.chase {
                                ai.panic = 8.0;
                            }
                        }
                    }
                    Hit::Heli => {
                        self.fx.push(Fx::Spark { p: pt });
                        self.heli.hp -= w.dmg;
                    }
                    Hit::World => self.fx.push(Fx::Spark { p: pt }),
                    Hit::None => {}
                }
            }
        }
        self.cam.pitch -= 0.004;
        let (px, pz) = (self.player.x, self.player.z);
        self.scare(px, pz, 45.0);
        self.crime(1.5, 1);
    }

    fn cop_shoot(&mut self, from: V3, dist: f32, acc: f32, dmg: f32) {
        let car = self.player_car();
        let ps = self.player.vx.hypot(self.player.vz);
        // MOVES HOOK: a dodge roll throws their aim
        let mut chance = (0.55 - dist / 110.0).clamp(0.08, 0.5) * acc * moves::hit_scale(&self.player.moves);
        chance *= if ps > 12.0 { 0.45 } else if ps > 5.0 { 0.7 } else { 1.0 };
        let target = v3(self.player.x, self.player.y + 1.1, self.player.z);
        self.snd("copshot", from.x, from.z, 0.7);
        if self.rng.chance(chance) {
            self.fx.push(Fx::Tracer { a: from, b: target, cop: true });
            if let Some(ci) = car {
                self.hurt_car(ci, dmg * 0.6, false);
                self.hurt_player(dmg * 0.45);
            } else {
                self.hurt_player(dmg);
            }
        } else {
            let miss = target + v3(self.rng.range(-1.5, 1.5), self.rng.range(-0.8, 1.2), self.rng.range(-1.5, 1.5));
            let d = (miss - from).normalize();
            self.fx.push(Fx::Tracer { a: from, b: from + d * (dist + 12.0), cop: true });
        }
    }

    // ---------------- player ----------------

    /// F on foot: start getting into the nearest vehicle (see `update_board`).
    fn try_enter(&mut self) {
        let (px, pz) = (self.player.x, self.player.z);
        let mut best = None;
        let mut bd = 4.4f32;
        for (i, c) in self.cars.iter().enumerate() {
            if c.wreck || c.burn >= 0.0 {
                continue;
            }
            let d = (c.x - px).hypot(c.z - pz);
            if d < bd {
                bd = d;
                best = Some(i);
            }
        }
        let Some(i) = best else { return };
        if self.cars[i].driver == Driver::Ai {
            let cop = self.cars[i].kind.is_cop();
            self.bail_out(i, true);
            if cop {
                self.crime(25.0, 2);
            } else {
                self.crime(10.0, 1);
            }
        }
        let c = &mut self.cars[i];
        c.ai = None;
        c.hb = true;
        c.throttle = 0.0;
        c.pristine = false;
        let (kind, id) = (c.kind, c.id);
        let trap = kind == CarKind::Trap;
        let sp = kind.spec();
        let (r0, f0) = c.to_local(px, pz);
        // The driver's door is on the right; the trap has a step either side. If the door is
        // against a wall he goes in from the other side and slides across.
        let mut side = if trap && r0 < 0.0 { -1.0 } else { 1.0 };
        for _ in 0..2 {
            let d = door_local(kind, side);
            let (mut wx, mut wz) = self.cars[i].local(d.0, d.1);
            let (ox, oz) = (wx, wz);
            self.world.collide_circle(&mut wx, &mut wz, 0.3);
            if (wx - ox).hypot(wz - oz) < 0.25 {
                break;
            }
            side = -side;
        }
        let door = door_local(kind, side);
        let clear = door.0.abs() + 0.12;
        let end = sp.len / 2.0 + 0.55;
        let mut path = [(r0, f0); 4];
        let mut n = 1;
        if r0 * side < clear - 0.1 {
            let e = if f0 >= 0.0 { 1.0 } else { -1.0 };
            if f0.abs() < end - 0.1 {
                // beside it on the wrong side: round the nearer end
                path[n] = (-side * clear, e * end);
                n += 1;
            }
            path[n] = (side * clear, e * end);
            n += 1;
        }
        path[n] = door;
        n += 1;
        let len = (1..n).map(|k| (path[k].0 - path[k - 1].0).hypot(path[k].1 - path[k - 1].1)).sum();
        self.player.board = Some(Board { car: id, leaving: false, t: 0.0, total: 0.0, path, n, len, side, trap, latch: false });
        self.player.kx = 0.0;
        self.player.kz = 0.0;
    }

    /// The player is in the seat: the vehicle is his.
    fn seat_player(&mut self, i: usize) {
        let c = &mut self.cars[i];
        c.driver = Driver::Player;
        c.ai = None;
        c.hb = false;
        c.pristine = false;
        self.player.car = Some(c.id);
        self.player.x = c.x;
        self.player.z = c.z;
        self.player.heading = c.h;
        self.player.speed = 0.0;
        self.player.board = None;
        let (trap, broken) = (c.is_trap(), c.broken());
        self.fx.push(Fx::Sound { name: if trap { "creak" } else { "door" }, vol: 0.8 });
        if broken {
            self.fx.push(Fx::Toast("THIS TRAP'S SHED A WHEEL: IT'S GOING NOWHERE".into()));
        }
    }

    /// F in a vehicle: get out. Standing or rolling slowly he climbs out properly; at speed he
    /// throws himself out as before.
    pub(crate) fn exit_car(&mut self) {
        let Some(i) = self.player_car() else { return };
        let c = &mut self.cars[i];
        let sp = c.speed();
        c.driver = Driver::None;
        c.throttle = 0.0;
        c.steer = 0.0;
        c.hb = true;
        c.push = false;
        let (kind, id, vx, vz, h) = (c.kind, c.id, c.vx, c.vz, c.h);
        // out of the driver's door unless something is in the way
        let mut side = 1.0;
        let mut spot = (0.0, 0.0);
        for _ in 0..2 {
            let d = door_local(kind, side);
            let (mut wx, mut wz) = self.cars[i].local(d.0 + side * 0.25, d.1);
            let (ox, oz) = (wx, wz);
            self.world.collide_circle(&mut wx, &mut wz, 0.4);
            spot = (wx, wz);
            if (wx - ox).hypot(wz - oz) < 0.25 {
                break;
            }
            side = -side;
        }
        self.player.car = None;
        self.player.heading = h;
        if sp > 4.0 {
            self.player.x = spot.0;
            self.player.z = spot.1;
            self.player.kx = vx * 0.6;
            self.player.kz = vz * 0.6;
            self.fx.push(Fx::Sound { name: "door", vol: 0.8 });
            if sp > 12.0 {
                self.hurt_player((sp - 10.0) * 1.2);
            }
            return;
        }
        let seat = seat_local(kind);
        let door = door_local(kind, side);
        let mut path = [(seat.0, seat.1); 4];
        path[1] = (door.0 + side * 0.12, door.1);
        let len = (path[1].0 - path[0].0).hypot(path[1].1 - path[0].1);
        let trap = kind == CarKind::Trap;
        self.player.board = Some(Board { car: id, leaving: true, t: 0.0, total: 0.0, path, n: 2, len, side, trap, latch: false });
        let (x, z) = self.cars[i].local(seat.0, seat.1);
        self.player.x = x;
        self.player.z = z;
        self.player.kx = 0.0;
        self.player.kz = 0.0;
        self.player.speed = 0.0;
        self.fx.push(Fx::Sound { name: if trap { "creak" } else { "latch" }, vol: 0.7 });
    }

    /// Runs the getting-in or getting-out sequence: round to the door (or the trap's step), a
    /// hand to the handle, in and across to the seat; the reverse on leaving. It is over in about
    /// a second, anything that hurts him breaks it off, pressing F again backs out of it, and
    /// whatever happens it ends within a few seconds so he can never be left stuck.
    fn update_board(&mut self, dt: f32) {
        let Some(mut b) = self.player.board.take() else { return };
        let Some(i) = self.car_index(b.car) else { return };
        if self.cars[i].wreck || self.cars[i].burn >= 0.0 || (!b.leaving && self.cars[i].driver != Driver::None) {
            return;
        }
        b.total += dt;
        let (stage, _) = b.stage();
        let rolling = self.cars[i].speed() > 2.0;
        if stage == BoardStage::Approach && rolling && b.total < 2.5 {
            // let it pull up first: he stands and waits, and the path starts from where he is
            let (r, f) = self.cars[i].to_local(self.player.x, self.player.z);
            if r.hypot(f) > 10.0 {
                return;
            }
            let old = b.path[0];
            b.path[0] = (r, f);
            b.len += (b.path[1].0 - r).hypot(b.path[1].1 - f) - (b.path[1].0 - old.0).hypot(b.path[1].1 - old.1);
            b.t = 0.0;
            self.player.speed = 0.0;
            self.player.board = Some(b);
            return;
        }
        b.t += dt;
        if b.total > 3.2 {
            b.t = b.duration();
        }
        let (kind, ch) = (self.cars[i].kind, self.cars[i].h);
        if b.t >= b.duration() {
            if b.leaving {
                let (x, z) = self.cars[i].local(b.path[1].0, b.path[1].1);
                let p = &mut self.player;
                p.x = x;
                p.z = z;
                p.speed = 0.0;
                self.world.collide_circle(&mut self.player.x, &mut self.player.z, 0.38);
            } else {
                self.seat_player(i);
            }
            return;
        }
        let (stage, k) = b.stage();
        let ease = k * k * (3.0 - 2.0 * k);
        let seat = seat_local(kind);
        // heading that looks across the vehicle from the door
        let facing = ch + b.side * PI / 2.0;
        let (local, heading, speed) = match stage {
            BoardStage::Approach => {
                let (pt, dir) = b.along(b.len * k);
                // direction of travel in the world
                let (sh, c2) = (ch.sin(), ch.cos());
                let (wx, wz) = (dir.1 * sh - dir.0 * c2, dir.1 * c2 + dir.0 * sh);
                (pt, lerp_angle(self.player.heading, wx.atan2(wz), 14.0 * dt), BOARD_RUN.min(b.len / b.walk_t()))
            }
            BoardStage::Reach => {
                if !b.latch {
                    b.latch = true;
                    self.fx.push(Fx::Sound { name: if b.trap { "creak" } else { "latch" }, vol: 0.6 });
                }
                (b.path[b.n - 1], lerp_angle(self.player.heading, if b.trap { ch + b.side * 0.9 } else { facing - b.side * 0.5 }, 16.0 * dt), 0.0)
            }
            BoardStage::In => {
                let d = b.path[b.n - 1];
                // sideways first, then settle; a trap is climbed: up at the step, then across
                let kx = if b.trap { smooth01((k - 0.4) / 0.6) } else { ease };
                ((d.0 + (seat.0 - d.0) * kx, d.1 + (seat.1 - d.1) * kx), lerp_angle(self.player.heading, ch, (if b.trap { 5.0 } else { 9.0 }) * dt), 0.0)
            }
            BoardStage::Out => {
                let d = b.path[1];
                let kx = if b.trap { smooth01(k / 0.6) } else { ease };
                ((seat.0 + (d.0 - seat.0) * kx, seat.1 + (d.1 - seat.1) * kx), lerp_angle(self.player.heading, ch - b.side * 0.5, 6.0 * dt), 0.0)
            }
            BoardStage::Clear => {
                if !b.latch {
                    b.latch = true;
                    if !b.trap {
                        self.fx.push(Fx::Sound { name: "door", vol: 0.8 });
                    }
                }
                (b.path[1], lerp_angle(self.player.heading, ch - b.side * 0.25, 8.0 * dt), 0.0)
            }
        };
        let (x, z) = self.cars[i].local(local.0, local.1);
        let p = &mut self.player;
        p.vx = (x - p.x) / dt.max(1e-4);
        p.vz = (z - p.z) / dt.max(1e-4);
        p.x = x;
        p.z = z;
        p.y = ground_y(x, z);
        p.vy = 0.0;
        p.heading = heading;
        p.speed = speed;
        p.phase += speed * dt * gait_rate(speed);
        p.board = Some(b);
    }

    /// For the renderer: how the player is getting in or out right now.
    pub fn board_view(&self) -> Option<BoardView> {
        let b = self.player.board.as_ref()?;
        let c = self.cars.iter().find(|c| c.id == b.car)?;
        let (stage, k) = b.stage();
        Some(BoardView { car: b.car, stage, k, trap: b.trap, side: b.side, seat_y: seat_local(c.kind).2 })
    }

    /// How far a vehicle's driver's door stands open, 0..1 (for models that have a door to swing).
    pub fn door_open(&self, car: u32) -> f32 {
        match self.player.board.as_ref() {
            Some(b) if b.car == car && !b.trap => match b.stage() {
                (BoardStage::Approach, _) => 0.0,
                (BoardStage::Reach, k) => smooth01(k),
                (BoardStage::In, k) => 1.0 - smooth01((k - 0.75) / 0.25),
                (BoardStage::Out, k) => smooth01(k / 0.3),
                (BoardStage::Clear, k) => 1.0 - smooth01(k),
            },
            _ => 0.0,
        }
    }

    fn update_player(&mut self, inp: &Input, dt: f32) {
        let p = &mut self.player;
        p.cd -= dt;
        p.aim_t -= dt;
        p.hit_cd -= dt;
        p.regen_t -= dt;
        if p.regen_t <= 0.0 && p.hp < 50.0 {
            p.hp = (p.hp + 4.0 * dt).min(50.0);
        }
        if let Some(wi) = inp.weapon {
            if wi < 4 {
                p.weapon = wi;
            }
        }
        if inp.wheel != 0 {
            p.weapon = (p.weapon as i32 + inp.wheel.signum()).rem_euclid(4) as usize;
        }
        // BOXING HOOK: a gun only if he has one; the fire buttons are his fists otherwise
        self.box_weapon_keys(inp);
        let fists = self.box_input(inp, dt);
        if self.player.rag.is_some() {
            self.player.fire_latch = inp.fire;
            self.player.board = None;
            return;
        }
        if self.player.board.is_some() {
            // F again while getting in: think better of it
            if inp.use_pressed && self.player.board.as_ref().map_or(false, |b| !b.leaving) {
                self.player.board = None;
                self.player.speed = 0.0;
            } else {
                self.update_board(dt);
            }
            self.player.fire_latch = inp.fire;
            return;
        }
        // DRIVEN HOOK: somebody else has the wheel: his hands are in his lap
        if self.driven.as_ref().is_some_and(|d| Some(d.car) == self.player.car) {
            self.player.fire_latch = inp.fire;
            return;
        }
        if inp.use_pressed {
            if self.player.car.is_some() {
                self.exit_car();
            } else if self.box_use() || self.shop_use() || self.stealth_use() {
                // BOXING HOOK / PREJUDICE HOOK / STEALTH HOOK: F at a fair-fight venue, a shop
                // door, or something of the warehouse's
            } else {
                self.try_enter();
            }
        }
        let auto = WEAPONS[self.player.weapon].auto;
        if !fists && inp.fire && self.player.cd <= 0.0 && (auto || !self.player.fire_latch) {
            self.fire();
        }
        self.player.fire_latch = inp.fire;

        if let Some(i) = self.player_car() {
            let c = &mut self.cars[i];
            c.throttle = inp.fwd;
            let target = -inp.strafe;
            c.steer += (target - c.steer).clamp(-5.0 * dt, 5.0 * dt);
            c.hb = inp.jump;
            c.push = inp.sprint;
            c.pace = 0.0;
            return;
        }
        // MOVES HOOK: on foot he walks, sprints, jumps and rolls in sim/moves.rs
        self.foot(inp, dt);
    }

    // ---------------- cars ----------------

    fn lane_steer(car_x: f32, car_z: f32, car_h: f32, vf: f32, ai: &Ai) -> (f32, f32, f32) {
        graph::lane_steer(car_x, car_z, car_h, vf, ai)
    }

    /// Where a driver heading for (ti, tj) goes after it. Only along roads that are there
    /// (`world::neighbors`); ordinary traffic keeps out of dead ends and turns back only when
    /// there is no other way on.
    pub(crate) fn pick_next(&mut self, ai: &Ai, chase: bool) -> (i32, i32) {
        let (nb, n) = neighbors(ai.ti, ai.tj);
        if n == 0 {
            return (ai.fi, ai.fj);
        }
        if chase {
            let mut best = nb[0];
            let mut bs = f32::MAX;
            for k in &nb[..n] {
                let (x, z) = node_pos(k.0, k.1);
                let mut sc = (x - self.player.x).hypot(z - self.player.z) + self.rng.range(0.0, 12.0);
                if *k == (ai.fi, ai.fj) {
                    sc += 70.0;
                }
                if sc < bs {
                    bs = sc;
                    best = *k;
                }
            }
            best
        } else {
            let from = (ai.fi, ai.fj);
            let (th, tn) = through_neighbors(ai.ti, ai.tj);
            let mut on = [(0, 0); 4];
            let mut m = 0;
            for k in &th[..tn] {
                if *k != from {
                    on[m] = *k;
                    m += 1;
                }
            }
            if m == 0 {
                // off the through network (it should not be): any way on, or back
                for k in &nb[..n] {
                    if *k != from {
                        on[m] = *k;
                        m += 1;
                    }
                }
            }
            if m == 0 {
                from
            } else {
                on[self.rng.idx(m)]
            }
        }
    }

    fn car_ai(&mut self, i: usize, dt: f32) {
        if self.cars[i].wreck || self.cars[i].burn >= 0.0 || self.cars[i].driver != Driver::Ai {
            return;
        }
        let Some(mut ai) = self.cars[i].ai.take() else { return };
        let (cx, cz, ch, vf, kind) = {
            let c = &self.cars[i];
            (c.x, c.z, c.h, c.fwd(), c.kind)
        };
        let sp = kind.spec();
        let (px, pz) = (self.player.x, self.player.z);
        let (mut throttle, mut steer, mut hb) = (0.0f32, 0.0f32, false);
        let mut deploy = false;
        // the speed a trap's driver holds the horse to
        let mut pace = 0.0f32;
        ai.panic -= dt;
        ai.ignore -= dt;

        // GANG HOOK: one of Mallone's motors chases whatever the police heat
        let gang = self.cars[i].gang == 1;
        let mut gang_out = false;
        let chase = ai.chase && (self.heat.level > 0 || gang) && !self.player.dead;
        if chase {
            let (dx, dz) = (px - cx, pz - cz);
            let d = dx.hypot(dz);
            ai.los_t -= dt;
            if ai.los_t <= 0.0 {
                ai.los_t = 0.25;
                ai.see = d < 140.0 && !self.world.los_blocked(cx, cz, px, pz);
            }
            if ai.see && d < 110.0 && !gang {
                self.heat.seen = true;
            }
            let ps = self.player.vx.hypot(self.player.vz);
            if gang && ai.see && d < 48.0 {
                // GANG HOOK: close and in sight, it boxes him in rather than ramming him
                ai.direct = true;
                let (t, s, h, out) = self.gang_drive(i);
                (throttle, steer, hb, gang_out) = (t, s, h, out);
            } else if ai.see && d < 55.0 && !gang {
                ai.direct = true;
                let lead = (d / 40.0).min(1.0) * 0.6;
                let (tx, tz) = (px + self.player.vx * lead, pz + self.player.vz * lead);
                let err = wrap_angle((tx - cx).atan2(tz - cz) - ch);
                steer = (err * 2.5).clamp(-1.0, 1.0);
                let foot_cops = self.humans.iter().filter(|h| h.kind != HKind::Ped && !h.dead).count();
                if ps < 4.0 && d < 15.0 {
                    throttle = if vf > 1.0 { -1.0 } else { 0.0 };
                    if vf.abs() < 2.5 && foot_cops < 12 {
                        deploy = true;
                    }
                } else {
                    throttle = if err.abs() > 1.2 && vf > 10.0 { -0.5 } else { 1.0 };
                    hb = err.abs() > 0.9 && vf > 14.0;
                }
            } else {
                if ai.direct {
                    ai.direct = false;
                    let (ni, nj) = nearest_node(cx, cz);
                    ai.fi = ni;
                    ai.fj = nj;
                    ai.ti = ni;
                    ai.tj = nj;
                    let t = self.pick_next(&ai, true);
                    ai.ti = t.0;
                    ai.tj = t.1;
                    let n = self.pick_next(&ai, true);
                    ai.ni = n.0;
                    ai.nj = n.1;
                }
                ai.replan -= dt;
                let (mut err, mut s, mut l) = Self::lane_steer(cx, cz, ch, vf, &ai);
                if s > l - 9.0 {
                    ai.fi = ai.ti;
                    ai.fj = ai.tj;
                    ai.ti = ai.ni;
                    ai.tj = ai.nj;
                    let n = self.pick_next(&ai, true);
                    ai.ni = n.0;
                    ai.nj = n.1;
                    (err, s, l) = Self::lane_steer(cx, cz, ch, vf, &ai);
                } else if ai.replan <= 0.0 && s < l - 30.0 {
                    ai.replan = 0.4;
                    let n = self.pick_next(&ai, true);
                    ai.ni = n.0;
                    ai.nj = n.1;
                }
                steer = (err * 2.2).clamp(-1.0, 1.0);
                let turning = (ai.ti - ai.fi, ai.tj - ai.fj) != (ai.ni - ai.ti, ai.nj - ai.tj);
                let mut tgt = sp.max * 0.9;
                if turning && s > l - 34.0 {
                    tgt = 9.5;
                }
                if err.abs() > 0.45 {
                    tgt = tgt.min(9.0);
                }
                throttle = if vf < tgt { 1.0 } else if vf > tgt + 3.0 { -0.8 } else { 0.0 };
            }
            if !gang && self.heat.level >= 3 && ai.see && d < 34.0 {
                ai.fire_cd -= dt;
                if ai.fire_cd <= 0.0 {
                    ai.fire_cd = 0.7 + self.rng.range(0.0, 0.6);
                    self.cop_shoot(v3(cx, ground_y(cx, cz) + 1.3, cz), d, 0.5, 6.0);
                }
            }
        } else {
            let (mut err, mut s, mut l) = Self::lane_steer(cx, cz, ch, vf, &ai);
            if s > l - 9.0 {
                ai.fi = ai.ti;
                ai.fj = ai.tj;
                ai.ti = ai.ni;
                ai.tj = ai.nj;
                // the bus goes where its route goes; anyone else chooses a turning
                let n = match ai.bus {
                    Some(k) => {
                        let (k2, n) = crate::bus::bus_next(k);
                        ai.bus = Some(k2);
                        ai.wait = 0.0;
                        n
                    }
                    // DRIVEN HOOK: somebody taking the player somewhere goes the shortest way
                    None => match self.driven_next(i, &ai) {
                        Some(n) => n,
                        None => self.pick_next(&ai, false),
                    },
                };
                ai.ni = n.0;
                ai.nj = n.1;
                (err, s, l) = Self::lane_steer(cx, cz, ch, vf, &ai);
            }
            steer = (err * 2.2).clamp(-1.0, 1.0);
            let panic = ai.panic > 0.0;
            let trap = kind == CarKind::Trap;
            let mut tgt: f32 = if trap {
                if panic { TRAP_CANTER } else { TRAP_TROT }
            } else if panic {
                24.0
            } else {
                11.0
            };
            if !panic && !trap {
                tgt = graph::cruise(&ai);
            }
            if err.abs() > 0.35 {
                tgt = tgt.min(if trap { 2.6 } else { 6.0 });
            }
            if s > l - 24.0 && !panic {
                tgt = tgt.min(if trap { 3.4 } else { 7.5 });
            }
            // the bus pulls up at its stop on the way in to a junction, and stands a while
            let mut halt = false;
            if let Some(st) = ai.bus.filter(|_| !panic).and_then(crate::bus::bus_stop_at) {
                if ai.wait < crate::bus::BUS_WAIT && s > st.s - 34.0 && s < st.s + 6.0 {
                    if s > st.s - 3.0 {
                        halt = true;
                        ai.wait = if vf.abs() < 0.6 { ai.wait + dt } else { ai.wait.max(0.01) };
                    } else {
                        tgt = tgt.min(if s > st.s - 14.0 { 3.0 } else { 6.0 });
                    }
                }
            }
            let mut blocked = !panic && ai.ignore <= 0.0 && self.gives_way(i, &ai);
            if !panic && ai.ignore <= 0.0 {
                let (fx, fz) = (ch.sin(), ch.cos());
                let reach = 5.5 + vf.max(0.0) * 0.9 + if trap { 1.5 } else { 0.0 };
                let mut check = |ox: f32, oz: f32| {
                    let (rx, rz) = (ox - cx, oz - cz);
                    let ahead = rx * fx + rz * fz;
                    let lat = -rx * fz + rz * fx;
                    ahead > 0.5 && ahead < reach && lat.abs() < 1.8
                };
                for (k, o) in self.cars.iter().enumerate() {
                    if k != i && check(o.x, o.z) {
                        // something slower going the same way (a trap, as often as not): sit
                        // behind it at its pace instead of braking and surging
                        let gap = (o.x - cx) * fx + (o.z - cz) * fz - o.kind.spec().len * 0.5 - sp.len * 0.5;
                        let lead = o.vx * fx + o.vz * fz;
                        if gap > 2.2 && lead > 1.0 {
                            tgt = tgt.min(lead * if gap > 5.0 { 1.05 } else { 0.9 });
                            continue;
                        }
                        blocked = true;
                        break;
                    }
                }
                if !blocked {
                    blocked = self.humans.iter().any(|h| !h.dead && check(h.x, h.z)) || (self.player.car.is_none() && check(px, pz));
                }
                blocked |= self.gives_way(i, &ai);
            }
            // DRIVEN HOOK: there: it pulls up
            if self.driven_halt(i) {
                halt = true;
            }
            if blocked {
                ai.blocked_t += dt;
                if ai.blocked_t > 6.0 {
                    ai.blocked_t = 0.0;
                    ai.ignore = 2.5;
                }
                throttle = if vf > 0.5 { -1.0 } else { 0.0 };
            } else {
                ai.blocked_t = 0.0;
                throttle = if trap || vf < tgt { 0.7 } else if vf > tgt + 2.0 { -0.4 } else { 0.0 };
                pace = tgt;
                if halt {
                    throttle = if vf > 0.4 { -1.0 } else { 0.0 };
                    hb = vf.abs() < 0.6;
                }
            }
        }

        if deploy {
            self.cars[i].ai = Some(ai);
            self.bail_out(i, false);
            return;
        }
        if gang_out {
            // GANG HOOK: pulled up by him: the lads get out
            self.cars[i].ai = Some(ai);
            self.gang_deploy(i);
            return;
        }
        let rs = self.rng.sign();
        let c = &mut self.cars[i];
        if c.rev > 0.0 {
            c.rev -= dt;
            throttle = -1.0;
            steer = c.rev_steer;
            hb = false;
        } else if throttle > 0.5 && vf.abs() < 0.8 {
            c.stuck += dt;
            if c.stuck > 1.4 {
                c.stuck = 0.0;
                c.rev = 1.3;
                c.rev_steer = if steer.abs() > 0.2 { -steer.signum() } else { rs };
            }
        } else {
            c.stuck = 0.0;
        }
        c.throttle = throttle;
        c.steer = steer;
        c.hb = hb;
        if c.kind == CarKind::Trap {
            // the driver holds the horse to a pace; a frightened driver lets it run
            c.push = ai.panic > 0.0;
            c.pace = pace;
        }
        c.ai = Some(ai);
    }

    fn car_physics(&mut self, i: usize, dt: f32) {
        let mut impact = 0.0f32;
        let mut explode = false;
        let is_player;
        {
            let c = &mut self.cars[i];
            let sp = c.kind.spec();
            is_player = c.driver == Driver::Player;
            if c.wreck {
                c.throttle = 0.0;
                c.steer = 0.0;
                c.hb = true;
            }
            let (sh, ch) = (c.h.sin(), c.h.cos());
            let mut vf = c.vx * sh + c.vz * ch;
            let mut vl = -c.vx * ch + c.vz * sh;
            let on_sand = c.x > BEACH0;
            let max = sp.max * (1.0 + c.boost) * if c.hp < 35.0 { 0.6 } else { 1.0 } * if on_sand { 0.75 } else { 1.0 };
            let th = if c.burn >= 0.0 { 0.0 } else { c.throttle };
            let trap = c.kind == CarKind::Trap;
            if trap {
                // A horse has paces, not a throttle: it walks off, settles into a road trot, and
                // canters for as long as its wind lasts when pushed. Reins held in (the handbrake
                // key) with forward asked gives a walk; a frightened horse runs for a few seconds
                // whatever the driver wants.
                c.bolt = (c.bolt - dt).max(0.0);
                let bolting = c.bolt > 0.0 && !c.broken();
                let canter = (c.push && !c.blown) || bolting;
                if vf > TRAP_TROT + 0.8 && !bolting {
                    c.wind = (c.wind - dt / 9.0).max(0.0);
                    if c.wind <= 0.0 {
                        c.blown = true;
                    }
                } else {
                    c.wind = (c.wind + dt / 16.0).min(1.0);
                    if c.wind > 0.4 {
                        c.blown = false;
                    }
                }
                let hold = if c.hp < sp.hp * 0.4 { TRAP_TROT * 0.75 } else { TRAP_CANTER } * if on_sand { 0.8 } else { 1.0 };
                let (tgt, rate) = if c.broken() {
                    (0.0, 8.0)
                } else if bolting {
                    (TRAP_CANTER * 0.95, 4.5)
                } else if th > 0.0 {
                    let g = if c.hb { TRAP_WALK } else if canter { TRAP_CANTER } else { TRAP_TROT };
                    let g = if c.pace > 0.0 { g.min(c.pace.max(1.0)) } else { g };
                    (g.min(hold), if vf > g { 3.0 } else { sp.acc })
                } else if th < 0.0 {
                    // pull up, then back a step at a time
                    if vf > 0.3 { (0.0, 6.5) } else { (-1.0, 1.5) }
                } else if c.hb {
                    (0.0, 6.5)
                } else {
                    (0.0, 1.6)
                };
                vf += (tgt - vf).clamp(-rate * dt, rate * dt);
                if c.x > SHORE {
                    vf -= vf * 3.0 * dt;
                }
                vl *= (-12.0 * dt).exp();
                // a long turnout swings wide: no spinning on the spot, no sliding the back out
                let yaw = c.steer * 1.25 * (vf / 5.5).clamp(-1.0, 1.0) / (1.0 + vf.abs() / 20.0) * if bolting { 0.6 } else { 1.0 };
                c.yaw_rate = yaw;
                c.h += yaw * dt;
                c.stride += vf.abs() * dt / horse_stride(vf);
            } else if th > 0.0 {
                if vf < max {
                    vf += th * sp.acc * dt * if vf < 0.0 { 2.0 } else { 1.0 };
                }
            } else if th < 0.0 {
                if vf > 1.0 {
                    vf += th * 30.0 * dt;
                } else if vf > -sp.max * 0.35 {
                    vf += th * sp.acc * 0.7 * dt;
                }
            }
            if !trap {
                vf -= vf * if th == 0.0 { 0.7 } else { 0.25 } * dt;
                if c.x > SHORE {
                    vf -= vf * 3.0 * dt;
                }
                if c.hb {
                    vf -= vf.signum() * vf.abs().min(14.0 * dt);
                }
                vl *= (-(if c.hb { 2.2 } else if on_sand { 4.0 } else { 9.0 }) * dt).exp();
                let sf = (vf / 7.0).clamp(-1.0, 1.0) / (1.0 + vf.abs() / 45.0);
                c.yaw_rate = c.steer * 2.4 * sf * if c.hb { 1.5 } else { 1.0 };
                c.h += c.yaw_rate * dt;
            }
            c.odo += vf * dt;
            c.vx = sh * vf - ch * vl;
            c.vz = ch * vf + sh * vl;
            let was = road_y(c.x, c.z, c.upper);
            c.x += c.vx * dt;
            c.z += c.vz * dt;
            c.upper = level(c.x, c.z, c.upper, was);
            c.roll += ((vl * 0.02).clamp(-0.12, 0.12) - c.roll) * (8.0 * dt).min(1.0);

            let (sh, ch) = (c.h.sin(), c.h.cos());
            // (up on a bridge there is nothing to hit but its parapets)
            for s in [1.0f32, -1.0, 0.0] {
                let (mut px, mut pz) = (c.x + sh * c.off * s, c.z + ch * c.off * s);
                let hit = if c.upper { crate::roads::ground::deck_keep(&mut px, &mut pz, c.rad) } else { self.world.collide_circle(&mut px, &mut pz, c.rad) };
                if let Some((nx, nz)) = hit {
                    c.x = px - sh * c.off * s;
                    c.z = pz - ch * c.off * s;
                    let vn = c.vx * nx + c.vz * nz;
                    if vn < 0.0 {
                        c.vx -= 1.3 * vn * nx;
                        c.vz -= 1.3 * vn * nz;
                        impact = impact.max(-vn);
                        c.h += s * (ch * nx - sh * nz) * (-vn).min(10.0) * 0.02;
                    }
                }
            }
            if c.x > MAX_X {
                c.x = MAX_X;
                c.vx = c.vx.min(0.0);
            }

            // FIRE (fx.rs): the steam, smoke and flames of a damaged, burning or burnt-out car are
            // made by `fx::Effects` from its state (hp, burn, wreck_t); here only the fuse runs and
            // the wreck cools until it is cleared away.
            if c.burn >= 0.0 {
                c.burn -= dt;
                if c.burn < 0.0 {
                    explode = true;
                }
            } else if c.wreck {
                c.wreck_t += dt;
                if c.wreck_t > crate::fx::WRECK_GONE {
                    c.dead = true;
                }
            }
        }
        if impact > 5.0 {
            if is_player {
                self.fx.push(Fx::Sound { name: "crash", vol: (impact / 22.0).min(1.0) });
                self.cam.shake = self.cam.shake.max((impact / 60.0).min(0.4));
            }
            self.hurt_car(i, (impact - 5.0) * if is_player { 1.1 } else { 1.6 }, false);
        }
        if explode {
            self.explode_car(i);
        }
    }

    fn explode_car(&mut self, i: usize) {
        let (x, z, p_hit, cop, was_player) = {
            let c = &mut self.cars[i];
            c.wreck = true;
            c.burn = -1.0;
            c.wreck_t = 0.0;
            c.hp = 0.0;
            (c.x, c.z, c.p_hit, c.kind.is_cop(), c.driver == Driver::Player)
        };
        if was_player {
            self.exit_car();
            self.hurt_player(250.0);
        }
        self.explode(v3(x, ground_y(x, z) + 1.0, z), 9.0, 140.0, p_hit);
        if p_hit {
            if cop {
                self.crime(40.0, 3);
                self.player.cash += 500;
            } else {
                self.crime(10.0, 1);
                self.player.cash += 100;
            }
        }
    }

    fn collide_cars(&mut self) {
        let n = self.cars.len();
        for a in 0..n {
            for b in (a + 1)..n {
                let (l, r) = self.cars.split_at_mut(b);
                let (ca, cb) = (&mut l[a], &mut r[0]);
                if ca.upper != cb.upper {
                    continue;
                }
                let reach = ca.rad + cb.rad + ca.off + cb.off;
                if (ca.x - cb.x).abs() > reach || (ca.z - cb.z).abs() > reach {
                    continue;
                }
                if ca.speed() < 0.05 && cb.speed() < 0.05 {
                    continue;
                }
                let (sa, cha, sb, chb) = (ca.h.sin(), ca.h.cos(), cb.h.sin(), cb.h.cos());
                let mut best: Option<(f32, f32, f32, f32, f32)> = None; // pen, nx, nz, sa, sb
                for s in [1.0f32, 0.0, -1.0] {
                    for t in [1.0f32, 0.0, -1.0] {
                        let (ax, az) = (ca.x + sa * ca.off * s, ca.z + cha * ca.off * s);
                        let (bx, bz) = (cb.x + sb * cb.off * t, cb.z + chb * cb.off * t);
                        let (dx, dz) = (ax - bx, az - bz);
                        let d = dx.hypot(dz);
                        let pen = ca.rad + cb.rad - d;
                        if pen > 0.0 && d > 1e-4 && best.map_or(true, |q| pen > q.0) {
                            best = Some((pen, dx / d, dz / d, s, t));
                        }
                    }
                }
                let Some((pen, nx, nz, s, t)) = best else { continue };
                let (ma, mb) = (ca.kind.spec().mass, cb.kind.spec().mass);
                let wa = mb / (ma + mb);
                ca.x += nx * pen * wa;
                ca.z += nz * pen * wa;
                cb.x -= nx * pen * (1.0 - wa);
                cb.z -= nz * pen * (1.0 - wa);
                let rel = (ca.vx - cb.vx) * nx + (ca.vz - cb.vz) * nz;
                if rel >= 0.0 {
                    continue;
                }
                let j = -(1.3) * rel / (1.0 / ma + 1.0 / mb);
                ca.vx += j / ma * nx;
                ca.vz += j / ma * nz;
                cb.vx -= j / mb * nx;
                cb.vz -= j / mb * nz;
                let imp = -rel;
                ca.h += s * (cha * nx - sa * nz) * imp.min(10.0) * 0.015;
                cb.h += t * (chb * -nx - sb * -nz) * imp.min(10.0) * 0.015;
                ca.pristine = false;
                cb.pristine = false;
                let pa = ca.driver == Driver::Player;
                let pb = cb.driver == Driver::Player;
                let (cop_a, cop_b) = (ca.kind.is_cop(), cb.kind.is_cop());
                let (ai_a, ai_b) = (ca.driver == Driver::Ai, cb.driver == Driver::Ai);
                if imp > 6.0 {
                    if let Some(ai) = ca.ai.as_mut() {
                        if !ai.chase {
                            ai.panic = 5.0;
                        }
                    }
                    if let Some(ai) = cb.ai.as_mut() {
                        if !ai.chase {
                            ai.panic = 5.0;
                        }
                    }
                }
                let (mx, mz) = ((ca.x + cb.x) * 0.5, (ca.z + cb.z) * 0.5);
                if imp > 4.0 {
                    let dmg = (imp - 4.0) * 1.3;
                    // ramming favours the player a little so chases last
                    let (fa, fb) = (if pa { 0.6 } else { 1.0 }, if pb { 0.6 } else { 1.0 });
                    self.hurt_car(a, dmg * wa * 2.0 * fa, pb);
                    self.hurt_car(b, dmg * (1.0 - wa) * 2.0 * fb, pa);
                    self.fx.push(Fx::Spark { p: v3(mx, ground_y(mx, mz) + 0.8, mz) });
                    if pa || pb {
                        self.fx.push(Fx::Sound { name: "crash", vol: (imp / 22.0).min(1.0) });
                        self.cam.shake = self.cam.shake.max((imp / 60.0).min(0.4));
                        if imp > 8.0 {
                            if (pa && cop_b) || (pb && cop_a) {
                                self.crime(5.0, 1);
                            } else if (pa && ai_b) || (pb && ai_a) {
                                self.crime(3.0, 1);
                            }
                        }
                    }
                }
            }
        }
    }

    // ---------------- humans ----------------

    pub(crate) fn move_human(world: &World, h: &mut Human, vx: f32, vz: f32, dt: f32) {
        h.x += (vx + h.kx) * dt;
        h.z += (vz + h.kz) * dt;
        let k = (-3.0 * dt).exp();
        h.kx *= k;
        h.kz *= k;
        world.collide_circle(&mut h.x, &mut h.z, 0.35);
        h.x = h.x.min(MAX_X - 16.0);
        let gy = ground_y(h.x, h.z);
        h.vy -= 18.0 * dt;
        h.y += h.vy * dt;
        if h.y < gy {
            h.y = gy;
            h.vy = 0.0;
        }
        let sp = vx.hypot(vz);
        if sp > 0.2 {
            h.heading = lerp_angle(h.heading, vx.atan2(vz), 12.0 * dt);
            h.phase += sp * dt * gait_rate(sp);
        }
        h.speed = sp;
    }

    fn next_target(rng: &mut Rng, h: &mut Human) {
        if h.beach {
            h.tx = rng.range(172.0, 254.0);
            h.tz = h.z + rng.range(-40.0, 40.0);
            return;
        }
        graph::next_target(rng, h)
    }

    fn ped_update(&mut self, h: &mut Human, dt: f32) {
        if h.stay.is_some() && h.panic <= 0.0 {
            return self.stay_update(h, dt);
        }
        h.stuck_t += dt;
        let mut stuck = false;
        if h.stuck_t > 1.0 {
            h.stuck_t = 0.0;
            stuck = (h.x - h.lx).hypot(h.z - h.lz) < 0.5;
            h.lx = h.x;
            h.lz = h.z;
        }
        h.turn_t -= dt;
        if h.panic > 0.0 {
            h.panic -= dt;
            let (mut dx, mut dz) = (h.x - h.threat.0, h.z - h.threat.1);
            let d = dx.hypot(dz).max(0.01);
            dx /= d;
            dz /= d;
            if stuck {
                h.turn = self.rng.sign();
                h.turn_t = 1.2;
            }
            if h.turn_t > 0.0 {
                let (ox, oz) = (dx, dz);
                dx = -oz * h.turn;
                dz = ox * h.turn;
            }
            Self::move_human(&self.world, h, dx * 6.6, dz * 6.6, dt);
            if h.panic <= 0.0 {
                h.node = None;
                Self::next_target(&mut self.rng, h);
            }
        } else {
            let (dx, dz) = (h.tx - h.x, h.tz - h.z);
            let d = dx.hypot(dz);
            if d < 1.0 || stuck || (h.tx == h.x && h.tz == h.z) {
                Self::next_target(&mut self.rng, h);
                Self::move_human(&self.world, h, 0.0, 0.0, dt);
            } else {
                let sp = 1.5 + (h.id % 5) as f32 * 0.12;
                Self::move_human(&self.world, h, dx / d * sp, dz / d * sp, dt);
            }
        }
    }

    fn cop_update(&mut self, h: &mut Human, dt: f32) {
        let lvl = self.heat.level;
        if lvl == 0 || self.player.dead {
            h.aiming = false;
            h.armed = false;
            h.panic = 0.0;
            self.ped_update(h, dt);
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        let (dx, dz) = (px - h.x, pz - h.z);
        let d = dx.hypot(dz).max(0.01);
        h.los_t -= dt;
        if h.los_t <= 0.0 {
            h.los_t = 0.3;
            h.see = d < 75.0 && !self.world.los_blocked(h.x, h.z, px, pz);
        }
        if h.see {
            self.heat.seen = true;
        }
        let armed = lvl >= 2;
        h.armed = true;
        let stop = if armed { if h.see { 13.0 } else { 0.0 } } else { 1.3 };
        h.stuck_t += dt;
        if h.stuck_t > 0.8 {
            h.stuck_t = 0.0;
            if d > stop && (h.x - h.lx).hypot(h.z - h.lz) < 0.4 {
                h.turn = self.rng.sign();
                h.turn_t = 0.9;
            }
            h.lx = h.x;
            h.lz = h.z;
        }
        h.turn_t -= dt;
        if d > stop {
            let sp = if h.see { 5.6 } else { 6.8 };
            let (mut mx, mut mz) = (dx / d, dz / d);
            if h.turn_t > 0.0 {
                let (ox, oz) = (mx, mz);
                mx = -oz * h.turn;
                mz = ox * h.turn;
            }
            Self::move_human(&self.world, h, mx * sp, mz * sp, dt);
        } else {
            Self::move_human(&self.world, h, 0.0, 0.0, dt);
            h.heading = lerp_angle(h.heading, dx.atan2(dz), 10.0 * dt);
        }
        h.aiming = armed && h.see && d < 50.0;
        if h.aiming {
            if d <= stop + 2.0 {
                h.heading = lerp_angle(h.heading, dx.atan2(dz), 10.0 * dt);
            }
            h.fire_cd -= dt;
            if h.fire_cd <= 0.0 {
                let fast = lvl >= 4 || h.kind == HKind::Swat;
                h.fire_cd = if fast { 0.32 } else { 0.85 } + self.rng.range(0.0, 0.3);
                self.cop_shoot(v3(h.x, h.y + 1.45, h.z), d, 1.0, if h.kind == HKind::Swat { 9.0 } else { 7.0 });
            }
        }
        // arrest when cornered at low heat
        if lvl == 1 && d < 2.4 && self.player.vx.hypot(self.player.vz) < 2.5 && self.player.rag.is_none() {
            self.heat.busting = true;
        }
    }

    fn humans_vs_cars(&mut self) {
        let pcar = self.player_car();
        let boarding = self.player.board.as_ref().map(|b| b.car);
        // index humans.len() stands for the player on foot
        let n = self.humans.len();
        for hi in 0..=n {
            let (hx, hz, hit_cd) = if hi == n {
                if pcar.is_some() || self.player.dead || self.player.rag.is_some() {
                    continue;
                }
                (self.player.x, self.player.z, self.player.hit_cd)
            } else {
                let h = &self.humans[hi];
                if h.dead || h.rag.is_some() {
                    continue;
                }
                (h.x, h.z, h.hit_cd)
            };
            for ci in 0..self.cars.len() {
                let (cx, cz, sh, ch, vx, vz, rad, off, by_player) = {
                    let c = &self.cars[ci];
                    if (c.x - hx).abs() > 5.0 || (c.z - hz).abs() > 5.0 {
                        continue;
                    }
                    // the vehicle he is getting into or out of does not shove him about
                    if hi == n && boarding == Some(c.id) {
                        continue;
                    }
                    // MOVES HOOK: up on it or over it (sim/moves.rs keeps him out of its cabin)
                    if hi == n && moves::over_car(self.player.y, c) {
                        continue;
                    }
                    (c.x, c.z, c.h.sin(), c.h.cos(), c.vx, c.vz, c.rad, c.off, c.driver == Driver::Player)
                };
                for s in [1.0f32, 0.0, -1.0] {
                    let (qx, qz) = (cx + sh * off * s, cz + ch * off * s);
                    let (dx, dz) = (hx - qx, hz - qz);
                    let d = dx.hypot(dz);
                    if d >= rad + 0.35 || d < 1e-4 {
                        continue;
                    }
                    let (nx, nz) = (dx / d, dz / d);
                    let relv = vx * nx + vz * nz;
                    let (nxp, nzp) = (qx + nx * (rad + 0.36), qz + nz * (rad + 0.36));
                    if hi == n {
                        self.player.x = nxp;
                        self.player.z = nzp;
                        if relv > 5.0 && hit_cd <= 0.0 {
                            self.player.hit_cd = 0.7;
                            self.player.kx = vx * 0.8;
                            self.player.kz = vz * 0.8;
                            self.player.vy = 3.0;
                            self.fx.push(Fx::Sound { name: "thud", vol: 1.0 });
                            self.player.kx += nx * 2.0;
                            self.player.kz += nz * 2.0;
                            self.knock_player(1.2 + relv * 0.05);
                            self.hurt_player((relv - 3.0) * 3.0);
                        }
                    } else {
                        {
                            let h = &mut self.humans[hi];
                            h.x = nxp;
                            h.z = nzp;
                        }
                        if relv > 5.0 && hit_cd <= 0.0 {
                            {
                                let h = &mut self.humans[hi];
                                h.hit_cd = 0.6;
                                h.vy = 3.0 + relv * 0.12;
                            }
                            self.cars[ci].vx *= 0.96;
                            self.cars[ci].vz *= 0.96;
                            self.snd("thud", hx, hz, 1.0);
                            self.hurt_human(hi, (relv - 3.0) * 7.0, by_player, vx * 0.9 + nx * 3.0, vz * 0.9 + nz * 3.0);
                            self.knock_human(hi, 1.6 + relv * 0.08);
                        } else if relv <= 5.0 && self.humans[hi].kind == HKind::Ped && self.humans[hi].panic <= 0.0 && relv > 1.0 {
                            self.humans[hi].panic = 3.0;
                            self.humans[hi].threat = (cx, cz);
                        }
                    }
                    break;
                }
            }
        }
    }

    /// People never overlap each other.
    fn separate_humans(&mut self) {
        let n = self.humans.len();
        let player_solid = self.player.car.is_none() && self.player.rag.is_none() && !self.player.dead;
        for a in 0..n {
            if self.humans[a].rag.is_some() {
                continue;
            }
            for b in (a + 1)..n {
                if self.humans[b].rag.is_some() {
                    continue;
                }
                let (dx, dz) = (self.humans[b].x - self.humans[a].x, self.humans[b].z - self.humans[a].z);
                if dx.abs() > 0.7 || dz.abs() > 0.7 {
                    continue;
                }
                let d = dx.hypot(dz);
                if d < 0.68 && d > 1e-4 {
                    let push = (0.68 - d) * 0.5;
                    let (nx, nz) = (dx / d, dz / d);
                    self.humans[a].x -= nx * push;
                    self.humans[a].z -= nz * push;
                    self.humans[b].x += nx * push;
                    self.humans[b].z += nz * push;
                }
            }
            if player_solid {
                let (dx, dz) = (self.player.x - self.humans[a].x, self.player.z - self.humans[a].z);
                let d = dx.hypot(dz);
                if d < 0.72 && d > 1e-4 {
                    let push = (0.72 - d) * 0.5;
                    self.humans[a].x -= dx / d * push;
                    self.humans[a].z -= dz / d * push;
                    self.player.x += dx / d * push;
                    self.player.z += dz / d * push;
                }
            }
        }
    }

    fn update_props(&mut self, dt: f32) {
        // broken hydrants
        let mut j = 0;
        while j < self.jets.len() {
            self.jets[j].2 -= dt;
            let (x, z, t) = self.jets[j];
            if (self.time * 30.0) as i32 % 2 == 0 {
                self.fx.push(Fx::Water { p: v3(x, ground_y(x, z) + 0.3, z) });
            }
            if t <= 0.0 {
                self.jets.swap_remove(j);
            } else {
                j += 1;
            }
        }
        let player_solid = self.player.car.is_none() && self.player.rag.is_none();
        for pi in 0..self.props.len() {
            let (r, _h) = self.props[pi].kind.size();
            // vehicles
            if self.props[pi].state != 1 {
                for ci in 0..self.cars.len() {
                    let (cx, cz, sh, ch, vx, vz, rad, off) = {
                        let c = &self.cars[ci];
                        if (c.x - self.props[pi].x).abs() > 5.0 || (c.z - self.props[pi].z).abs() > 5.0 {
                            continue;
                        }
                        (c.x, c.z, c.h.sin(), c.h.cos(), c.vx, c.vz, c.rad, c.off)
                    };
                    for s in [1.0f32, 0.0, -1.0] {
                        let (qx, qz) = (cx + sh * off * s, cz + ch * off * s);
                        let (dx, dz) = (self.props[pi].x - qx, self.props[pi].z - qz);
                        let d = dx.hypot(dz);
                        if d >= rad + r || d < 1e-4 {
                            continue;
                        }
                        let (nx, nz) = (dx / d, dz / d);
                        let vn = vx * nx + vz * nz;
                        if vn > 2.5 {
                            let spin_sign = self.rng.sign();
                            let pr = &mut self.props[pi];
                            let standing = pr.state == 0;
                            pr.state = 1;
                            pr.vx = vx * 1.05 + nx * 2.0;
                            pr.vz = vz * 1.05 + nz * 2.0;
                            pr.vy = 2.5 + vn * 0.14;
                            pr.spin = spin_sign * (5.0 + vn * 0.4);
                            pr.yaw = vx.atan2(vz);
                            let (kind, x, z) = (pr.kind, pr.x, pr.z);
                            let heavy = if kind == PropKind::Bench || kind == PropKind::Postbox { 0.93 } else { 0.985 };
                            self.cars[ci].vx *= heavy;
                            self.cars[ci].vz *= heavy;
                            self.snd("clank", x, z, 0.9);
                            let _ = standing;
                            if self.cars[ci].driver == Driver::Player {
                                self.cam.shake = self.cam.shake.max(0.12);
                            }
                        } else if self.props[pi].state == 0 {
                            // slow contact: the object is solid
                            let pen = rad + r - d;
                            let c = &mut self.cars[ci];
                            c.x -= nx * pen;
                            c.z -= nz * pen;
                            let cvn = c.vx * -nx + c.vz * -nz;
                            if cvn < 0.0 {
                                c.vx -= cvn * -nx;
                                c.vz -= cvn * -nz;
                            }
                        }
                        break;
                    }
                }
            }
            let pr = &mut self.props[pi];
            match pr.state {
                0 => {
                    // people walk around standing objects
                    for h in self.humans.iter_mut() {
                        if h.rag.is_some() {
                            continue;
                        }
                        let (dx, dz) = (h.x - pr.x, h.z - pr.z);
                        if dx.abs() > 1.2 || dz.abs() > 1.2 {
                            continue;
                        }
                        let d = dx.hypot(dz);
                        if d < r + 0.33 && d > 1e-4 {
                            h.x = pr.x + dx / d * (r + 0.33);
                            h.z = pr.z + dz / d * (r + 0.33);
                        }
                    }
                    if player_solid {
                        let (dx, dz) = (self.player.x - pr.x, self.player.z - pr.z);
                        let d = dx.hypot(dz);
                        if d < r + 0.36 && d > 1e-4 {
                            self.player.x = pr.x + dx / d * (r + 0.36);
                            self.player.z = pr.z + dz / d * (r + 0.36);
                        }
                    }
                }
                1 => {
                    pr.vy -= 20.0 * dt;
                    pr.x += pr.vx * dt;
                    pr.y += pr.vy * dt;
                    pr.z += pr.vz * dt;
                    pr.tumble += pr.spin * dt;
                    let (mut x, mut z) = (pr.x, pr.z);
                    if let Some((nx, nz)) = self.world.collide_circle(&mut x, &mut z, r) {
                        let vn = pr.vx * nx + pr.vz * nz;
                        if vn < 0.0 {
                            pr.vx -= 1.5 * vn * nx;
                            pr.vz -= 1.5 * vn * nz;
                        }
                        pr.x = x;
                        pr.z = z;
                    }
                    let gy = ground_y(pr.x, pr.z) + r * 0.6;
                    if pr.y < gy {
                        pr.y = gy;
                        if pr.vy < -3.0 {
                            pr.vy = -pr.vy * 0.35;
                        } else {
                            pr.vy = 0.0;
                        }
                        pr.vx *= 0.72;
                        pr.vz *= 0.72;
                        pr.spin *= 0.7;
                        if pr.vx.hypot(pr.vz) < 0.8 && pr.vy == 0.0 {
                            pr.state = 2;
                            pr.vx = 0.0;
                            pr.vz = 0.0;
                            // settle lying on its side
                            let q = PI / 2.0;
                            let k = ((pr.tumble - q) / PI).round();
                            pr.tumble = q + k * PI;
                        }
                    }
                    pr.x = pr.x.min(MAX_X);
                }
                _ => {}
            }
        }
    }

    // ---------------- helicopter, rockets, pickups ----------------

    fn update_heli(&mut self, dt: f32) {
        let lvl = self.heat.level;
        let (px, pz) = (self.player.x, self.player.z);
        let hl = &mut self.heli;
        hl.respawn -= dt;
        hl.spin += dt * 28.0;
        if !hl.active {
            if lvl >= 4 && hl.respawn <= 0.0 && !self.player.dead {
                *hl = Heli { active: true, x: px - 160.0, y: 70.0, z: pz + 160.0, hp: 320.0, fire_cd: 3.0, ..Default::default() };
                self.fx.push(Fx::Toast("POLICE CHOPPER INBOUND".into()));
            }
            return;
        }
        if hl.down {
            hl.vy -= 12.0 * dt;
            hl.y += hl.vy * dt;
            hl.yaw += dt * 7.0;
            let p = v3(hl.x, hl.y, hl.z);
            self.fx.push(Fx::Smoke { p, dark: true });
            if hl.y <= ground_y(hl.x, hl.z) + 1.2 {
                hl.active = false;
                hl.down = false;
                hl.respawn = 30.0;
                let pos = v3(hl.x, ground_y(hl.x, hl.z) + 1.0, hl.z);
                self.explode(pos, 13.0, 200.0, true);
                self.crime(60.0, 5);
                self.player.cash += 2000;
                self.fx.push(Fx::Toast("POLICE CHOPPER DOWN  +\u{a3}2000".into()));
            }
            return;
        }
        if hl.hp <= 0.0 {
            hl.down = true;
            hl.vy = 0.0;
            let p = v3(hl.x, hl.y, hl.z);
            self.fx.push(Fx::Explosion { p, size: 0.8 });
            self.snd("boom", p.x, p.z, 1.0);
            return;
        }
        if lvl == 0 {
            hl.y += 14.0 * dt;
            hl.x -= 20.0 * dt;
            if hl.y > ground_y(hl.x, hl.z) + 130.0 {
                hl.active = false;
            }
            return;
        }
        hl.ang += dt * 0.35;
        let roof = self.world.max_height(hl.x, hl.z, 14.0).max(self.world.max_height(px + hl.ang.cos() * 22.0, pz + hl.ang.sin() * 22.0, 14.0));
        let (tx, ty, tz) = (px + hl.ang.cos() * 22.0, (roof + 9.0).max(ground_y(px, pz) + 27.0), pz + hl.ang.sin() * 22.0);
        let (dx, dy, dz) = (tx - hl.x, ty - hl.y, tz - hl.z);
        let d = (dx * dx + dy * dy + dz * dz).sqrt().max(0.01);
        let sp = (d * 1.4).min(48.0);
        hl.x += dx / d * sp * dt;
        hl.y += dy / d * sp * dt;
        hl.z += dz / d * sp * dt;
        hl.yaw = lerp_angle(hl.yaw, (px - hl.x).atan2(pz - hl.z), 3.0 * dt);
        let hd = (px - hl.x).hypot(pz - hl.z);
        if hd < 90.0 {
            self.heat.seen = true;
        }
        hl.fire_cd -= dt;
        if hl.fire_cd <= 0.0 && hd < 48.0 {
            hl.fire_cd = if lvl >= 5 { 1.1 } else { 1.7 };
            let from = v3(hl.x, hl.y - 1.0, hl.z);
            let dist = (from - v3(px, ground_y(px, pz) + 1.0, pz)).norm();
            for _ in 0..3 {
                self.cop_shoot(from, dist, 0.55, 6.0);
            }
        }
    }

    fn update_rockets(&mut self, dt: f32) {
        let car = self.player_car();
        let mut i = 0;
        while i < self.rockets.len() {
            let (p, d) = (self.rockets[i].p, self.rockets[i].d);
            let step = 70.0 * dt;
            let (t, hit) = self.ray_hit(p, d, step, 0.0, car);
            self.rockets[i].life -= dt;
            let done = !matches!(hit, Hit::None) || self.rockets[i].life <= 0.0;
            self.fx.push(Fx::Smoke { p, dark: false });
            if done {
                let at = p + d * t.min(step);
                self.rockets.swap_remove(i);
                self.explode(v3(at.x, at.y.max(ground_y(at.x, at.z) + 0.3), at.z), 9.5, 170.0, true);
            } else {
                self.rockets[i].p = p + d * step;
                i += 1;
            }
        }
    }

    fn update_pickups(&mut self, dt: f32) {
        if self.player.dead {
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        let mut i = 0;
        while i < self.pickups.len() {
            let pk = &mut self.pickups[i];
            let mut gone = false;
            if pk.ttl > 0.0 {
                pk.ttl -= dt;
                gone = pk.ttl <= 0.0;
            }
            if !gone && pk.tag == 0 && (pk.x - px).abs() < 2.4 && (pk.z - pz).abs() < 2.4 {
                let p = &mut self.player;
                let msg = match pk.kind {
                    PickKind::Health if p.hp < 100.0 => {
                        p.hp = 100.0;
                        Some("HEALTH".to_string())
                    }
                    PickKind::Armor if p.armor < 100.0 => {
                        p.armor = 100.0;
                        Some("STAB VEST".to_string())
                    }
                    PickKind::Ammo => {
                        p.ammo[1] += 150;
                        p.ammo[2] += 16;
                        p.ammo[3] += 4;
                        // BOXING HOOK: a gun found is a gun carried (and drawn with the number keys)
                        let first = !self.boxing.has_gun;
                        self.boxing.has_gun = true;
                        Some(if first { "A GUN. THE NUMBER KEYS DRAW IT, G PUTS IT AWAY".to_string() } else { "AMMO".to_string() })
                    }
                    PickKind::Cash => {
                        p.cash += pk.amount;
                        Some(format!("KUSHTI  +\u{a3}{}", pk.amount))
                    }
                    _ => None,
                };
                if let Some(m) = msg {
                    gone = true;
                    self.fx.push(Fx::Toast(m));
                    self.fx.push(Fx::Sound { name: "pickup", vol: 1.0 });
                }
            }
            if gone {
                self.pickups.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    // ---------------- population ----------------

    fn dispatch(&mut self) {
        let lvl = self.heat.level as usize;
        if lvl == 0 || self.player.dead {
            return;
        }
        let active = self.cars.iter().filter(|c| !c.wreck && c.driver == Driver::Ai && c.ai.as_ref().map_or(false, |a| a.chase)).count();
        let want = [0, 2, 3, 4, 5, 6][lvl];
        if active >= want {
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        // a junction 90 to 210 m off, out of sight if one can be found
        let n = crate::roads::net();
        let mut cand: Vec<u32> = vec![];
        n.nodes_near(px, pz, 210.0, |k| {
            let nd = &n.nodes[k as usize];
            let d = (nd.x - px).hypot(nd.z - pz);
            if (90.0..=210.0).contains(&d) && neighbors(k as i32, 0).1 > 0 && n.nodes[k as usize].out.iter().any(|o| n.edges[o.0 as usize].class.traffic()) {
                cand.push(k);
            }
        });
        let mut pick = None;
        for attempt in 0..14 {
            if cand.is_empty() {
                break;
            }
            let k = cand[self.rng.idx(cand.len())];
            let (x, z) = node_pos(k as i32, 0);
            if self.cars.iter().any(|c| (c.x - x).abs() < 10.0 && (c.z - z).abs() < 10.0) {
                continue;
            }
            if attempt < 9 && !self.world.los_blocked(x, z, px, pz) {
                continue;
            }
            pick = Some(k as i32);
            break;
        }
        let Some(i) = pick else { return };
        let mut ai = Ai { chase: true, fi: i, fj: 0, ti: i, tj: 0, ..Default::default() };
        let t = self.pick_next(&ai, true);
        ai.ti = t.0;
        ai.tj = t.1;
        if ai.ti == ai.fi {
            return;
        }
        let n2 = self.pick_next(&ai, true);
        ai.ni = n2.0;
        ai.nj = n2.1;
        let kind = if lvl >= 5 && self.rng.chance(0.45) { CarKind::Swat } else { CarKind::Police };
        let (p, hd) = graph::leave(ai.fi as u32, ai.ti as u32, 10.0);
        let id = self.spawn_car(kind, p[0], p[1], hd, 0);
        let c = self.car_mut(id).unwrap();
        c.driver = Driver::Ai;
        c.hb = false;
        c.pristine = false;
        c.officers = if kind == CarKind::Swat { 4 } else { 2 };
        c.vx = hd.sin() * 15.0;
        c.vz = hd.cos() * 15.0;
        c.ai = Some(ai);
    }

    fn manage(&mut self, dt: f32) {
        self.crowd_manage(dt);
        self.spawn_t -= dt;
        if self.spawn_t <= 0.0 {
            self.spawn_t = 0.35;
            let traffic = self.cars.iter().filter(|c| c.driver == Driver::Ai && !c.kind.is_cop()).count();
            if traffic < 16 {
                self.spawn_traffic(false);
            }
            self.bus_manage();
            let peds = self.humans.iter().filter(|h| h.kind == HKind::Ped && !h.dead && h.stay.is_none() && !h.actor).count();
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
                let lim = if h.stay.is_some() || h.actor { 1.0e9 } else if h.kind == HKind::Ped { 230.0 } else { 130.0 };
                if d > lim || (h.dead && h.dead_t > 25.0) || (!h.actor && !self.world.cells.contains_key(&cell_of(h.x, h.z))) {
                    h.remove = true;
                }
            }
            self.pickups.retain(|p| self.world.cells.contains_key(&cell_of(p.x, p.z)));
            self.props.retain(|p| self.world.cells.contains_key(&cell_of(p.x, p.z)));
        }
        self.cars.retain(|c| !c.dead);
        self.humans.retain(|h| !h.remove);
    }

    // ---------------- camera ----------------

    fn update_camera(&mut self, inp: &Input, dt: f32) {
        let cam = &mut self.cam;
        cam.yaw = wrap_angle(cam.yaw - inp.mdx * 0.0024);
        cam.pitch = (cam.pitch + inp.mdy * 0.0020).clamp(-0.25, 1.25);
        cam.idle = if inp.mdx.abs() + inp.mdy.abs() > 0.5 { 0.0 } else { cam.idle + dt };
        cam.shake = (cam.shake - dt * 1.6).max(0.0);
        let p = &self.player;
        let mut in_car = false;
        let mut want = 5.2;
        let mut target = match p.rag.as_ref() {
            Some(rd) => rd.hips() + v3(0.0, 0.7, 0.0),
            // MOVES HOOK: the camera dips with a roll or a hard landing and beats with a sprint
            None => v3(p.x, p.y + 1.65 + moves::cam_dip(p), p.z),
        };
        if let Some(ci) = self.player.car.and_then(|id| self.cars.iter().position(|c| c.id == id)) {
            let c = &self.cars[ci];
            in_car = true;
            let vf = c.fwd();
            want = 8.5 + c.kind.spec().h * 1.5 + c.speed() * 0.07;
            target = v3(c.x, road_y(c.x, c.z, c.upper) + 1.5 + c.kind.spec().h * 0.5, c.z);
            if cam.idle > 1.2 && vf > 3.0 {
                cam.yaw = lerp_angle(cam.yaw, c.h, 2.6 * dt);
                cam.pitch += (0.26 - cam.pitch) * (1.5 * dt).min(1.0);
            }
        }
        if !in_car && self.player.rag.is_none() {
            // over the shoulder
            target += v3(-cam.yaw.cos(), 0.0, cam.yaw.sin()) * 0.55;
        }
        // STEALTH HOOK: under a roof (the warehouse, `docks.rs`) the camera comes in closer and
        // stays under the ceiling
        let roof = if in_car { None } else { crate::docks::ceiling(target.x, target.z).map(|c| ground_y(target.x, target.z) + c - 0.35) };
        if roof.is_some() {
            want = want.min(3.6);
        }
        let dir = v3(-cam.yaw.sin() * cam.pitch.cos(), cam.pitch.sin(), -cam.yaw.cos() * cam.pitch.cos());
        let mut dist = want;
        if let Some(t) = self.world.ray_boxes(target, dir, want + 0.4) {
            dist = (t - 0.4).max(0.8);
        }
        if let Some(top) = roof {
            if dir.y > 1e-3 && target.y + dir.y * dist > top {
                dist = ((top - target.y) / dir.y).max(0.6);
            }
        }
        let mut pos = target + dir * dist;
        let floor = ground_y(pos.x, pos.z) + 0.35;
        if pos.y < floor {
            pos.y = floor;
        }
        if cam.shake > 0.0 {
            let t = self.time * 47.0;
            pos += v3(t.sin(), (t * 1.7).cos(), (t * 1.3).sin()) * cam.shake * 0.5;
        }
        cam.dist = dist;
        cam.pos = pos;
        cam.target = target;
    }

    // ---------------- main step ----------------

    pub fn step(&mut self, inp: &Input, dt: f32) {
        let dt = dt.clamp(0.0005, 0.05);
        self.time += dt;
        self.heat.seen = false;
        self.heat.busting = false;

        self.world.ensure(self.player.x, self.player.z, 2);
        self.absorb_fresh_cells();

        if self.respawn_t > 0.0 {
            self.respawn_t -= dt;
            if self.respawn_t <= 0.0 {
                self.respawn();
                self.world.ensure(self.player.x, self.player.z, 10_000);
                self.absorb_fresh_cells();
            }
        }
        if !self.player.dead {
            // at a work board the number keys pick from its list instead of changing weapon
            let mut pin = *inp;
            if self.board_open() {
                pin.weapon = None;
                pin.wheel = 0;
            }
            // BOXING HOOK: tests and the harness can let him fight by himself (`box auto`)
            let pin = self.box_auto(&pin);
            self.update_player(&pin, dt);
        }

        for i in 0..self.cars.len() {
            self.car_ai(i, dt);
        }
        for i in 0..self.cars.len() {
            self.car_physics(i, dt);
        }
        self.collide_cars();

        self.skid = 0.0;
        if let Some(i) = self.player_car() {
            let c = &self.cars[i];
            let vl = (-c.vx * c.h.cos() + c.vz * c.h.sin()).abs();
            let braking = if c.hb && c.speed() > 6.0 { 0.7 } else { 0.0 };
            self.skid = if c.is_trap() { 0.0 } else { ((vl - 2.5) / 8.0).clamp(0.0, 1.0).max(braking) * if c.x > BEACH0 { 0.3 } else { 1.0 } };
            let p = &mut self.player;
            p.x = c.x;
            p.z = c.z;
            p.y = road_y(c.x, c.z, c.upper);
            p.vx = c.vx;
            p.vz = c.vz;
            p.heading = c.h;
            p.speed = c.speed();
        }

        self.scream_cd -= dt;
        let snaps: Vec<CarSnap> = self.cars.iter().map(|c| CarSnap { x: c.x, z: c.z, sh: c.h.sin(), ch: c.h.cos(), off: c.off, rad: c.rad, vx: c.vx, vz: c.vz, top: ground_y(c.x, c.z) + 0.34 + c.kind.spec().h + 0.5 }).collect();
        if let Some(mut rd) = self.player.rag.take() {
            rd.step(&self.world, &snaps, dt);
            let hp = rd.hips();
            let p = &mut self.player;
            p.x = hp.x;
            p.z = hp.z;
            p.y = ground_y(hp.x, hp.z);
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
                if !rd.frozen {
                    rd.step(&self.world, &snaps, dt);
                }
                let hp = rd.hips();
                h.x = hp.x;
                h.z = hp.z;
                h.y = ground_y(hp.x, hp.z);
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
            } else if h.fight.is_some() && self.fighter_update(&mut h, dt) {
                // BOXING HOOK: squared up or fighting (fight.rs)
            } else if h.guard {
                // STEALTH HOOK: the warehouse's guards are moved by stealth.rs
            } else if h.kind == HKind::Ped {
                self.ped_update(&mut h, dt);
            } else {
                self.cop_update(&mut h, dt);
            }
            self.humans[i] = h;
        }
        // BOXING HOOK, GANG HOOK, PREJUDICE HOOK, DRIVEN HOOK: punches landing, turns, fair
        // fights; Mallone's lookouts and lads; the constable and the shopkeeper; a ride
        self.update_boxing(dt);
        self.update_gang(dt);
        self.update_prejudice(dt);
        self.update_driven(dt);
        // STEALTH HOOK: guards, dogs, noises, the store room's door (stealth.rs)
        self.update_stealth(inp, dt);
        self.humans_vs_cars();
        self.separate_humans();
        self.update_props(dt);
        self.update_heli(dt);
        self.update_rockets(dt);
        self.update_pickups(dt);
        self.manage(dt);
        self.update_animals(dt);
        self.update_jobs(inp, dt);

        // heat bookkeeping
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

        // prompts and discovery
        self.prompt = "";
        if !self.player.dead {
            if self.driven.is_some() && self.player.car.is_some() {
                // DRIVEN HOOK: a passenger: nothing to do with his hands
            } else if let Some(i) = self.player_car() {
                if self.player.speed < 2.0 {
                    self.prompt = if self.cars[i].is_trap() { "Get down" } else { "Exit vehicle" };
                }
            } else if self.player.board.is_none() {
                let (px, pz) = (self.player.x, self.player.z);
                let near = self.cars.iter().filter(|c| !c.wreck && c.burn < 0.0).map(|c| ((c.x - px).hypot(c.z - pz), c.is_trap())).filter(|c| c.0 < 4.4).min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, trap)) = near {
                    self.prompt = if trap { "Get on the trap" } else { "Enter vehicle" };
                }
                // BOXING HOOK / PREJUDICE HOOK: a fight to be had, a shop door
                if let Some(p) = self.box_prompt().or_else(|| self.shop_prompt()).or_else(|| self.stealth_prompt()) {
                    self.prompt = p;
                }
            }
        }
        let (ci, cj) = cell_of(self.player.x, self.player.z);
        let name = district_name(ci.min(5), cj);
        if name != self.district {
            self.district = name.clone();
            if self.discovered.insert(name.clone()) {
                let bonus = 20;
                self.player.cash += bonus;
                self.fx.push(Fx::Toast(format!("NEW PATCH: {}  +\u{a3}{}", name.to_uppercase(), bonus)));
                self.fx.push(Fx::Sound { name: "discover", vol: 1.0 });
            } else {
                self.fx.push(Fx::Toast(name.to_uppercase()));
            }
        }

        self.update_camera(inp, dt);
        // BOXING HOOK: squared up, the camera holds the two of them
        self.box_camera(inp, dt);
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
        // a car heading west has its right-hand side to the north (smaller z)
        let (mut s, _) = with_vehicle(CarKind::Hatch);
        s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
        let b = s.player.board.clone().unwrap();
        assert_eq!(b.side, 1.0);
        assert!(b.n >= 3, "he has to go round the car: {:?}", b.path);
        let (mut s, _) = with_vehicle(CarKind::Trap);
        s.step(&Input { use_pressed: true, ..Default::default() }, 1.0 / 60.0);
        let b = s.player.board.clone().unwrap();
        assert_eq!(b.side, -1.0, "the trap is mounted from the side he is on");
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
        // pushed: a canter of about 35 km/h, for as long as its wind lasts
        let v = drive(&mut s, Input { fwd: 1.0, sprint: true, ..Default::default() }, 4.0);
        assert!(v > 8.5 && v <= TRAP_CANTER + 0.1, "canter is {} m/s", v);
        assert_eq!(horse_gait(v), 3);
        let v = drive(&mut s, Input { fwd: 1.0, sprint: true, ..Default::default() }, 12.0);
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
        assert!(TRAP_CANTER < CarKind::Mini.spec().max);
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
        assert!(s.spawn_npc_trap());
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
        s.boxing.has_gun = true;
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
}
