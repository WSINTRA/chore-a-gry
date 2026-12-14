//! The cars (and the horse traps): their kinds, how the traffic drives, their physics, damage and
//! crashes. Moved out of `sim.rs` as it was (AGILE.md 10.1).
use crate::footing::{self, Asker, Hint};
use super::*;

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
    /// The town's bus: a 9 m single-deck midibus in Arrayva's livery (assets/bus.py; baked in
    /// its colours, `Car::color` is not used). After the trap, so nothing before it renumbers.
    Bus,
    /// A two-stroke scrambler (assets/moto.py, `sim/moto.rs`): never in the traffic, only left
    /// about in a few places and ridden by the lads on the estates' recs (`scramblers.rs`).
    /// `Car::color` is its plastics. After the bus, so nothing before it renumbers.
    Moto,
    /// An old two-wheel-drive farm tractor (assets/tractor.py, `sim/tractor.rs`): never in the
    /// traffic, stood in the farms' yards (`farmyard.rs`). `Car::color` is its tinwork.
    Tractor,
    /// A farm quad (assets/quad.py, `sim/quad.rs`), in the farms' yards. `Car::color` is its
    /// plastics.
    Quad,
    /// A small single-cab farm pickup with a dropside back (assets/cars.py `pickup`,
    /// `sim/pickup.rs`): driven as a car, in the farms' yards.
    Pickup,
    /// A farm trailer (assets/trailer.py, `sim/trailer.rs`): nobody gets on it and it has no
    /// engine (`Car::unhitched` is always set on it); shoved about by what runs into it, towed
    /// by a tractor backed up to its drawbar. After the pickup, so nothing before it renumbers.
    Trailer,
    /// The building site's forward-tip dumper (assets/plant.py, `sim/dumper.rs`): never in the
    /// traffic or at a kerb, stood where the site keeps them (`plant.rs`). Its paint is baked in
    /// (`Car::color` is not used); its skip tips (`Car::tip`). Last, so nothing before it
    /// renumbers.
    Dumper,
    /// A rigid horsebox lorry of seven and a half tonnes (assets/horsebox.py, `sim/horsebox.rs`):
    /// driven as a heavy lorry, never in the traffic or at a kerb (a story scene's, or the
    /// harness's). Its ramp lets down at the back (`Car::tip`) for horses to walk up into its two
    /// stalls. Last, so nothing before it renumbers.
    Horsebox,
    /// A pavement mobility scooter (assets/scooter.py, `sim/scooter.rs`): never in the traffic or
    /// at a kerb; ridden along the pavements by old folk (`Look::Folk(FolkId::Scooter, ..)`, drawn
    /// on one: `scooters.rs`), and left where one was tipped off it. `Car::color` is its shrouds.
    /// Last, so nothing before it renumbers.
    Scooter,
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

/// Ground covered by one stride of a trot lengthened past the road trot (a match's,
/// `trotting/gait.rs`), metres: longer strides, a little quicker, never a canter's; at the road
/// trot and under, `horse_stride`.
pub fn trot_stride(v: f32) -> f32 {
    let v = v.abs();
    if v <= TRAP_TROT {
        horse_stride(v)
    } else {
        horse_stride(TRAP_TROT) * (v / TRAP_TROT).powf(0.6)
    }
}

/// The stride a trap's horse goes by: a match's trot, or its paces' (`horse_stride`).
pub fn trap_stride(v: f32, long_trot: bool) -> f32 {
    if long_trot { trot_stride(v) } else { horse_stride(v) }
}

/// What the player's cob has in him beyond a trot: how fast his canter is, m/s, how many seconds
/// his wind lasts at it (and fed, `KIT_FEED`), and how many it takes to come back (and in a
/// new harness, `KIT_HARNESS`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Wind {
    pub(crate) canter: f32,
    pub(crate) lasts: f32,
    pub(crate) lasts_fed: f32,
    pub(crate) back: f32,
    pub(crate) back_harness: f32,
}

/// As it was, and still is for everybody else's horse (the traffic's traps, a driver in a
/// fright): a canter of 35 km/h for nine seconds, sixteen to get his wind back.
pub(crate) const WIND_WAS: Wind = Wind { canter: TRAP_CANTER, lasts: 9.0, lasts_fed: 13.0, back: 16.0, back_harness: 10.0 };

/// The player's cob (`compare::Rule::Wind`, `harness/tasks/moor-ride.md`): a canter worth
/// asking for on a long road, 40 km/h for twenty seconds, ten to get his wind back; what is
/// bought for him helps in the proportions it always did.
pub(crate) const WIND: Wind = Wind { canter: 11.2, lasts: 20.0, lasts_fed: 29.0, back: 10.0, back_harness: 6.25 };

/// The wind of a trap's horse: the player's by the rule, anyone else's as it was.
pub(crate) fn wind_of(mine: bool) -> Wind {
    if mine && crate::compare::on(crate::compare::Rule::Wind) { WIND } else { WIND_WAS }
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
    pub(crate) len: f32,
    pub(crate) w: f32,
    pub(crate) h: f32,
    pub(crate) max: f32,
    pub(crate) acc: f32,
    pub(crate) hp: f32,
    pub(crate) mass: f32,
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
            CarKind::Bus => Spec { len: 9.0, w: 2.4, h: 2.1, max: 22.0, acc: 6.5, hp: 600.0, mass: 5.0 },
            CarKind::Moto => Spec { len: 2.0, w: 0.8, h: 0.75, max: super::moto::MOTO_MAX, acc: super::moto::MOTO_ACC, hp: 45.0, mass: 0.16 },
            CarKind::Tractor => super::tractor::SPEC,
            CarKind::Quad => super::quad::SPEC,
            CarKind::Pickup => super::pickup::SPEC,
            CarKind::Trailer => super::trailer::SPEC,
            CarKind::Dumper => super::dumper::SPEC,
            CarKind::Horsebox => super::horsebox::SPEC,
            CarKind::Scooter => super::scooter::SPEC,
        }
    }
    pub fn is_cop(self) -> bool {
        matches!(self, CarKind::Police | CarKind::Swat)
    }
    /// How fast its wheel, reins or bars come round to where the stick asks, a second: a bike's
    /// bars quicker than a wheel, a tractor's wheel heavy, a quad's bars quick.
    pub(crate) fn steer_rate(self) -> f32 {
        match self {
            CarKind::Moto => moto::steer_rate(),
            CarKind::Tractor => tractor::STEER_RATE,
            CarKind::Quad => quad::STEER_RATE,
            CarKind::Dumper => dumper::STEER_RATE,
            CarKind::Horsebox => horsebox::STEER_RATE,
            CarKind::Scooter => scooter::STEER_RATE,
            _ => 5.0,
        }
    }
    /// Burnt out, it goes up: the blast's radius in metres, what it does at its middle, and
    /// what it does to whoever is on it (a bike's small tank, not a car's: `moto::BLAST`).
    pub(crate) fn blast(self) -> (f32, f32, f32) {
        if self == CarKind::Moto { moto::BLAST } else { (9.0, 140.0, 250.0) }
    }
    /// Sat on in the open and climbed up onto from either side, with no door: the trap, the
    /// tractor, the quad, the dumper and the mobility scooter.
    pub fn climbed(self) -> bool {
        matches!(self, CarKind::Trap | CarKind::Tractor | CarKind::Quad | CarKind::Dumper | CarKind::Scooter)
    }
    /// Has an ordinary car's engine note and a radio in its dash (the trap has a horse, the bike,
    /// the tractor, the quad and the dumper engines of their own and no radio, the trailer nothing,
    /// the mobility scooter an electric whine).
    pub fn motor_car(self) -> bool {
        !matches!(self, CarKind::Trap | CarKind::Moto | CarKind::Tractor | CarKind::Quad | CarKind::Trailer | CarKind::Dumper | CarKind::Scooter)
    }
}

pub const CAR_COLORS: [u32; 12] = [0xb01c1c, 0xe8e6de, 0xb4b8bc, 0x1f2f5a, 0x1f4a34, 0x1f6a6a, 0x5a2a6a, 0xd8b81e, 0x18191c, 0x6a1a26, 0xc4b488, 0x3a6aa8];

/// How much faster than the road is driven a frightened driver goes, and the most it goes, m/s.
const PANIC_HURRY: f32 = 4.0;
const PANIC_MAX: f32 = 15.0;
/// How fast a driver pushing on past what holds it up creeps, and one backing out of trouble
/// goes, m/s: slow enough that a bump at it hurts nothing (`collide_cars` hurts a car from 4 m/s
/// into another, `car_physics` from 5 m/s into a wall).
const PUSH_CRAWL: f32 = 3.0;
const REV_CRAWL: f32 = 3.0;

/// What is parked or driving about: mostly small hatchbacks.
pub(super) fn civilian_kind(r: f32) -> CarKind {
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
    pub(crate) chase: bool,
    pub(crate) fi: i32,
    pub(crate) fj: i32,
    pub(crate) ti: i32,
    pub(crate) tj: i32,
    pub(crate) ni: i32,
    pub(crate) nj: i32,
    pub(crate) panic: f32,
    pub(crate) ignore: f32,
    pub(crate) blocked_t: f32,
    pub(crate) los_t: f32,
    pub(crate) see: bool,
    pub(crate) direct: bool,
    pub(crate) fire_cd: f32,
    pub(crate) replan: f32,
    /// The town bus (`bus.rs`): the place on its route of the junction it is heading for.
    pub(crate) bus: Option<u8>,
    /// How long it has stood at the stop it is at (0 when it is not at one).
    pub(crate) wait: f32,
}

/// A car driven by the AI as it is at the start of its step (`Sim::car_ai`): where, which way,
/// how fast forward, what it is.
struct AiCar {
    x: f32,
    z: f32,
    h: f32,
    vf: f32,
    kind: CarKind,
}

/// What an AI driver does with the controls this step, and what else it decided: the police get
/// out, the gang get out, back off what it is stuck on, and (a trap) the pace held.
#[derive(Default)]
struct Pedals {
    throttle: f32,
    steer: f32,
    hb: bool,
    deploy: bool,
    gang_out: bool,
    back_off: bool,
    pace: f32,
}

#[derive(Default)]
pub struct Car {
    pub(crate) id: u32,
    /// On the deck of a bridge rather than the road under it (`footing::Level`).
    pub(crate) upper: bool,
    pub(crate) kind: CarKind,
    pub(crate) color: u32,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) h: f32,
    pub(crate) vx: f32,
    pub(crate) vz: f32,
    pub(crate) hp: f32,
    pub(crate) throttle: f32,
    pub(crate) steer: f32,
    pub(crate) hb: bool,
    pub(crate) driver: Driver,
    pub(crate) ai: Option<Ai>,
    pub(crate) officers: u8,
    /// Its tyres, if a stinger has holed them (`sim/tyres.rs`).
    pub(crate) tyres: Tyres,
    pub(crate) wreck: bool,
    /// A burnt-out wreck with its wheels gone, up on bricks (`parking::KerbSpot::bricks`).
    pub(crate) bricks: bool,
    pub(crate) burn: f32,
    pub(crate) wreck_t: f32,
    pub(crate) stuck: f32,
    pub(crate) rev: f32,
    pub(crate) rev_steer: f32,
    pub fx_t: f32,
    pub(crate) p_hit: bool,
    pub(crate) pristine: bool,
    pub(crate) dead: bool,
    pub(crate) roll: f32,
    pub(crate) rad: f32,
    pub(crate) off: f32,
    /// In use by the current job: never tidied away.
    pub(crate) job: bool,
    /// Which of his own vehicles this is (the slot it fills by the green: 1 hot hatch, 2 van,
    /// 3 4x4), or 0. His own are never tidied away.
    pub(crate) own: u8,
    /// STORY HOOK: a scene's bus (`story/director/sight.rs`): its driver stays at the wheel
    /// with the traffic AI off, nobody else gets in (F passes it by), and it moves only when a
    /// cut scene drives it.
    pub(crate) held: bool,
    /// One of the story's people is at its wheel, taking him somewhere beside her: where to,
    /// by which junctions, whether she has got there, her look and her face (`driven.rs`
    /// sets it off and ends it; the traffic's driver asks it the next turning and whether to
    /// pull up).
    pub(crate) driven: Option<Box<Driven>>,
    /// He is sat up beside its own driver, who has the reins and goes where he was going
    /// (`Mount::Riding`). Whoever sat him there (told `Event::SatBeside`: `ride.rs`) sets it
    /// and takes it away; the traffic's driver asks it whether to pull up.
    pub(crate) guest: Option<Guest>,
    /// STORY HOOK: how far a cut scene holds its nearside front door open, 0..1.
    pub(crate) door: f32,
    /// Extra top speed and pull as a fraction (engine tune).
    pub(crate) boost: f32,
    /// Distance travelled along its own heading, metres (wheels turn by it).
    pub(crate) odo: f32,
    /// Turn rate, radians a second.
    pub(crate) yaw_rate: f32,
    // --- horse and trap only ---
    /// Driver is asking for more than a trot (Shift for the player, fright for others).
    pub(crate) push: bool,
    /// Wind left for cantering, 0..1; `blown` until it has some back.
    pub(crate) wind: f32,
    pub(crate) blown: bool,
    /// Seconds the horse will run on whatever the driver wants: it has taken fright.
    pub(crate) bolt: f32,
    /// Speed the driver is holding the horse to (0 = whatever the pace allows).
    pub(crate) pace: f32,
    /// Stride count (see `horse_stride`); the fraction is where the legs are in the stride.
    pub(crate) stride: f32,
    /// Held to a match's trot this step (`TrapHeld`): the legs keep to a trot at any pace
    /// (`trot_stride`); and whether the stride is short (the tell before a break: the head up).
    pub(crate) long_trot: bool,
    pub(crate) trot_tell: bool,
    /// Held to a match's canter this step: broken out of the trot (`TrapHeld`, a pace that is
    /// not a trot); its driver jolts as it goes (`render/drive.rs`).
    pub(crate) trot_broke: bool,
    /// STORY HOOK: no horse in its shafts (`vehicle <id> trap ... unhitched`): the shafts rest on
    /// the ground, nobody can get up on it, and it goes nowhere.
    pub(crate) unhitched: bool,
    // --- left at the kerb (`sim/parking.rs`) ---
    /// Came from a kerb spot.
    pub(crate) kerb: bool,
    /// Standing as it was left: no AI, no physics, no collisions of its own until something
    /// touches it (`car_physics` wakes it).
    pub(crate) asleep: bool,
    /// A door of another colour (0: none).
    pub(crate) panel: u32,
    /// How it stands while it is as it was left: on the drawn road under its four wheels, two of
    /// them up on the flags where it is that far over (`parking::kerb_lift`). None once it moves.
    pub(crate) rest: Option<super::parking::Rest>,
    // --- the scrambler only (`sim/moto.rs`) ---
    /// Leaned over, radians, positive to its left (into a turn the way `yaw_rate` is positive).
    pub(crate) lean: f32,
    /// How fast it is leaning over, radians a second.
    pub(crate) lean_v: f32,
    /// The bars turned, radians to its left (the front wheel's angle).
    pub(crate) lock: f32,
    /// Held upright off its side stand by somebody getting on or off it, 0..1 (set while they
    /// do, fading once they are done: `sim/moto/mount.rs`).
    pub(crate) held_up: f32,
    /// Its front up off the ground (a wheelie), radians.
    pub(crate) pitch: f32,
    /// Down on its side, 0..1 (dropped when its rider came off); picked up when somebody gets on.
    pub(crate) down: f32,
    /// On grass, a field or the moor this step (any vehicle that can be off the road:
    /// `sim/moto.rs` `soft_ground`).
    pub(crate) soft: bool,
    /// The hardest knock it took this step, m/s into whatever it hit (walls and other vehicles):
    /// what throws a rider off a bike (`scramblers.rs`). Any vehicle keeps it.
    pub(crate) knock: f32,
    /// Who is riding it, when it is one of the lads (`scramblers.rs`): drawn on it, and stood
    /// down off it when he comes off.
    pub(crate) rider: Option<Look>,
    // --- the farm's vehicles only (`sim/tractor.rs`, `sim/trailer.rs`) ---
    /// Which of its model's optional parts it has, as bits (`tractor::CAB`, `trailer::LOAD`,
    /// `trailer::STOCK`, `trailer::HITCHED`); on a dumper, `dumper::TIPPED`.
    pub(crate) trim: u8,
    // --- the site's dumper only (`sim/dumper.rs`) ---
    /// How far over its skip is: 0 down, 1 tipped right over.
    pub(crate) tip: f32,
    // --- stripped to be knocked about, set by whoever owns it (`sim::Mine`) ---
    /// Stripped down for knocking about, by the rules its owner hands it (`Stripped`): its tank
    /// drained to a splash and its glass out. Knocks take its health down to nothing and no
    /// further (it never catches fire, and nobody bails out of it), a knock hurts it by the end it
    /// lands on (`Stripped::ends`), a knocked-out one's engine will not pull, and each knock it
    /// takes is told (`Event::Knocked`). Nothing else is any different. None for any car the
    /// simulation makes.
    pub(crate) stripped: Option<&'static Stripped>,
    /// A burnt-out shell its owner has left standing (`Sim::burn_out`): it never cools away as a
    /// fresh wreck does, nor is it tidied away however far he goes, only when its owner sends it
    /// off or the town is let go of where it stands.
    pub(crate) kept: bool,
    /// Its roof lights going while it stands with nobody in it: a police car its owner has
    /// parked at a scene to be seen by (the stinger's, `stinger.rs`). Set by its owner, through
    /// `Mine`; never by the simulation.
    pub(crate) blues: bool,
}

/// The rules of a car stripped to be knocked about (`Car::stripped`), its owner's: what a knock
/// does to it by where it lands, of what it would do to any car, on its nose, on its side, on its
/// tail.
#[derive(Debug)]
pub(crate) struct Stripped {
    pub(crate) ends: [f32; 3],
}

impl Stripped {
    /// What a knock at this end of it (`collide_cars`'s `s`: 1 its nose, 0 its middle, -1 its
    /// tail) does to it, of what it would do to any car.
    fn at(&self, end: f32) -> f32 {
        if end > 0.5 {
            self.ends[0]
        } else if end < -0.5 {
            self.ends[2]
        } else {
            self.ends[1]
        }
    }
}

impl Car {
    /// What it stands on at its middle, on the level it is on (`footing::at` for a wheel).
    pub(crate) fn footing(&self) -> footing::Footing<'static> {
        footing::at(self.x, self.z, Asker::Wheel, Hint::on(self.upper.into()))
    }

    /// How the kerbs under its tyres stand it off the road's plane under its middle
    /// (`parking::kerb_lift`): as it was found when it was left at the kerb (`rest`), else as
    /// it stands now. The same rule either way, so it does not move when it wakes.
    pub(crate) fn lift(&self) -> super::parking::Rest {
        self.rest.unwrap_or_else(|| super::parking::kerb_lift(self.kind, self.x, self.z, self.h, self.upper.into(), |_, _| 0.0))
    }

    /// The height of the bottom of its wheels at its middle: the carriageway's level there
    /// (`Footing::road`) and what the kerbs under its tyres lift it.
    pub(crate) fn y(&self) -> f32 {
        self.footing().road() + self.lift().up
    }

    pub fn fwd(&self) -> f32 {
        self.vx * self.h.sin() + self.vz * self.h.cos()
    }
    pub fn speed(&self) -> f32 {
        self.vx.hypot(self.vz)
    }
    pub fn is_trap(&self) -> bool {
        self.kind == CarKind::Trap
    }
    pub fn is_moto(&self) -> bool {
        self.kind == CarKind::Moto
    }
    /// A trap with no health left has shed a wheel: it stays where it is. The horse is unhurt.
    pub fn broken(&self) -> bool {
        self.kind == CarKind::Trap && self.hp <= 0.0
    }
    /// A trap with somebody else driving it: F asks for a ride, it does not take it.
    pub fn gives_rides(&self) -> bool {
        self.is_trap() && self.driver == Driver::Ai && self.ai.is_some() && !self.broken() && !self.wreck && !self.held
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

/// Seconds a car burns before it goes up (`Sim::hurt_car`).
pub const FUSE: f32 = 3.2;
/// Seconds after the explosion from which a wreck gives off only thin smoke (the flames are
/// `fx.rs`'s to draw): one at the kerb is then left asleep ...
pub const WRECK_SMOULDER: f32 = 140.0;
/// ... and when a wreck is taken away (`Sim::car_physics`).
pub const WRECK_GONE: f32 = 170.0;

impl Sim {
    /// The caller's own vehicle is a burnt-out shell where it stands, long cold, as a wreck left
    /// at the kerb is (`Car::wreck`: soot and rust, no glass, down on its rims, no fire or smoke,
    /// and nobody can get in it): stopped, nobody in it (him put out of it if he is at its
    /// wheel), out of any rules it was knocked about by (`Car::stripped`), and nothing that is
    /// paid for or that the police hear of (it never went up: `explode_car`). It is left standing
    /// (`Car::kept`) until the caller sends it off.
    pub(crate) fn burn_out(&mut self, m: Mine<Car>) {
        if self.player.car == Some(m.id()) {
            self.haul_him_out();
        }
        let Some(c) = self.mine(m) else { return };
        c.driver = Driver::None;
        c.ai = None;
        (c.throttle, c.steer, c.hb, c.push) = (0.0, 0.0, true, false);
        (c.vx, c.vz, c.yaw_rate) = (0.0, 0.0, 0.0);
        c.stripped = None;
        c.wreck = true;
        c.bricks = false;
        c.hp = 0.0;
        c.burn = -1.0;
        c.wreck_t = WRECK_SMOULDER;
        c.p_hit = false;
        c.kept = true;
        // left as it is, asleep until something moves it (as a kerb car), down on its rims
        c.pristine = true;
        c.asleep = true;
        let (id, kind, x, z, h, lvl) = (c.id, c.kind, c.x, c.z, c.h, c.upper.into());
        c.rest = Some(super::parking::kerb_lift(kind, x, z, h, lvl, |i, w| super::parking::wreck_sink(id, i, w.r)));
    }
}

/// One of the story's people at a vehicle's wheel, taking him somewhere beside her
/// (`Car::driven`: `driven.rs` puts it there, keeps it going and takes it off).
pub struct Driven {
    pub(crate) to: (f32, f32),
    /// Where it pulls up: the point of the road it is driving along nearest `to` (a place's
    /// front can be well back from the kerb, so `to` itself may never be passed close).
    pub(crate) stop: (f32, f32),
    /// Who is at the wheel.
    pub(crate) look: Look,
    /// The junctions to pass, in order.
    pub(crate) path: Vec<u32>,
    pub(crate) arrived: bool,
    pub(crate) t: f32,
    /// What the driver is doing with her face (the story's director: she speaks in the ride's
    /// dialogue).
    pub(crate) perf: crate::gesture::Perform,
}

impl Driven {
    /// The traffic's driver asks (`car_ai`): the turning to take after the junction it is
    /// heading for.
    pub(crate) fn next(&self, ai: &Ai) -> Option<(i32, i32)> {
        let k = self.path.iter().rposition(|n| *n as i32 == ai.ti)?;
        self.path.get(k + 1).map(|n| (*n as i32, 0))
    }
}

/// Somebody sat up beside a vehicle's own driver (`Car::guest`).
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Guest {
    /// He has asked to get down: the driver pulls up for him.
    pub(crate) down: bool,
}

/// Who drives a trap (or any vehicle) in the traffic: a townsperson's look, by the vehicle's
/// number (the renderer's driver, and the ride-along's greeting, `ride.rs`).
pub fn trap_driver_look(id: u32) -> Look {
    Look::Town(id.wrapping_mul(2654435761) >> 8)
}

/// The traffic's driver of vehicle `id` is a woman (the town's models 5 and 6): "her" in
/// the prompt, and who says the ride-along's greeting.
pub fn trap_driver_woman(id: u32) -> bool {
    matches!(trap_driver_look(id).town_model(), Some(5 | 6))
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

/// Where a passenger sits, in the vehicle's frame as `seat_local`: beside the driver, or (the
/// bus) in the saloon.
pub fn passenger_local(kind: CarKind) -> (f32, f32, f32) {
    if let Some(p) = crate::meshgen::car_info(kind as usize).and_then(|i| i.passenger) {
        return (-p.x, p.z, p.y);
    }
    let s = seat_local(kind);
    (-s.0, s.1, s.2)
}

/// Where somebody stands to get in: outside a front door (`side` 1 = the right-hand side, the
/// driver's; -1 = the left), or at the trap's step. The doors are hinged at the front and swing
/// out about a metre, so he stands level with the door's back edge, clear of its sweep.
pub fn door_local(kind: CarKind, side: f32) -> (f32, f32) {
    let sp = kind.spec();
    // (the bus has one way in: the doorway at the nearside front)
    if let Some(d) = crate::meshgen::car_info(kind as usize).and_then(|i| i.door) {
        return (-d.x.abs(), d.z);
    }
    match kind {
        CarKind::Trap => (side * 1.22, 0.47 - TRAP_AXLE_BACK),
        // (FARM HOOK: beside the tractor's footplate, beside the quad's footwell)
        CarKind::Tractor => (side * super::tractor::STEP.0, super::tractor::STEP.1),
        CarKind::Quad => (side * super::quad::STEP.0, super::quad::STEP.1),
        CarKind::Dumper => (side * super::dumper::STEP.0, super::dumper::STEP.1),
        CarKind::Scooter => (side * super::scooter::STEP.0, super::scooter::STEP.1),
        _ => (side * (sp.w / 2.0 + 0.45), seat_local(kind).1 - 0.42),
    }
}

/// The trap: its cob's paces and wind (`kit`: what has been bought for him), and the long
/// turnout's steering. Takes and gives back its speed ahead and sideways, as the bike's
/// `moto::ride` does. The player's own cob goes as he is kept (`feel`: the trap as it always was
/// at its default); nobody else's reads it. A trap a match holds to a pace (`held`, `TrapHeld`:
/// the pace and whether it is a trot) goes at that pace in place of its trot and canter, and its
/// wind is the match's to count, not the paces'.
fn trap_paces(c: &mut Car, th: f32, vf: f32, vl: f32, on_sand: bool, kit: u8, feel: &TrapFeel, held: Option<Held>, dt: f32) -> (f32, f32) {
    let sp = c.kind.spec();
    let (mut vf, mut vl) = (vf, vl);
    // A horse has paces, not a throttle: it walks off, settles into a road trot, and
    // canters for as long as its wind lasts when pushed. Reins held in (the handbrake
    // key) with forward asked gives a walk; a frightened horse runs for a few seconds
    // whatever the driver wants.
    c.bolt = (c.bolt - dt).max(0.0);
    let bolting = c.bolt > 0.0 && !c.broken();
    let canter = (c.push && !c.blown) || bolting;
    let mine = c.driver == Driver::Player;
    let kit = if mine { kit } else { 0 };
    let w = wind_of(mine);
    let feel = if mine { *feel } else { TrapFeel::default() };
    if vf > TRAP_TROT + 0.8 && !bolting && held.is_none() {
        c.wind = (c.wind - dt / (if kit & crate::sim::KIT_FEED != 0 { w.lasts_fed } else { w.lasts } * feel.lasts)).max(0.0);
        if c.wind <= 0.0 {
            c.blown = true;
        }
    } else {
        c.wind = (c.wind + dt * feel.back / if kit & crate::sim::KIT_HARNESS != 0 { w.back_harness } else { w.back }).min(1.0);
        if c.wind > 0.4 {
            c.blown = false;
        }
    }
    let hold = if c.hp < sp.hp * 0.4 && kit & crate::sim::KIT_WHEEL == 0 { TRAP_TROT * 0.75 } else { w.canter } * if on_sand { 0.8 } else { 1.0 };
    let (tgt, rate) = if c.broken() {
        (0.0, 8.0)
    } else if bolting {
        (TRAP_CANTER * 0.95, 4.5)
    } else if th > 0.0 {
        let g = if c.hb {
            TRAP_WALK
        } else if let Some(h) = held {
            h.pace
        } else if canter {
            w.canter
        } else {
            TRAP_TROT * feel.trot
        };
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
    if c.x > SHORE && footing::at(c.x, c.z, Asker::Walker, Hint::NONE).kind != footing::Kind::Pier {
        vf -= vf * 3.0 * dt;
    }
    vl *= (-12.0 * dt).exp();
    // a long turnout swings wide: no spinning on the spot, no sliding the back out
    let yaw = c.steer * 1.25 * (vf / 5.5).clamp(-1.0, 1.0) / (1.0 + vf.abs() / 20.0) * if bolting { 0.6 } else { 1.0 };
    c.yaw_rate = yaw;
    c.h += yaw * dt;
    c.long_trot = held.is_some_and(|h| h.trot) && !bolting;
    c.trot_tell = held.is_some_and(|h| h.tell);
    c.trot_broke = held.is_some_and(|h| !h.trot) && !bolting;
    c.stride += vf.abs() * dt / trap_stride(vf, c.long_trot);
    (vf, vl)
}

/// Puts a car that has run into the world (up on a bridge, its parapets) or past the east
/// limit back out of it, turned and slowed by the blow. The hardest blow, m/s.
fn hit_world(world: &World, c: &mut Car) -> f32 {
    let mut impact = 0.0f32;
    let (sh, ch) = (c.h.sin(), c.h.cos());
    // (up on a bridge there is nothing to hit but its parapets)
    for s in [1.0f32, -1.0, 0.0] {
        let (mut px, mut pz) = (c.x + sh * c.off * s, c.z + ch * c.off * s);
        let hit = if c.upper { crate::roads::ground::deck_keep(&mut px, &mut pz, c.rad) } else { world.collide_circle(&mut px, &mut pz, c.rad) };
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
    let east = footing::east_limit(c.x, c.z, 0.0);
    if c.x > east {
        c.x = east;
        c.vx = c.vx.min(0.0);
    }
    impact
}

impl Sim {
    pub fn spawn_car(&mut self, kind: CarKind, x: f32, z: f32, h: f32, color: u32) -> u32 {
        let id = self.id();
        let sp = kind.spec();
        let rad = sp.w * 0.56;
        self.cars.push(Car { id, kind, color, x, z, h, hp: sp.hp, burn: -1.0, hb: true, pristine: true, rad, off: sp.len / 2.0 - rad, wind: 1.0, ..Default::default() });
        id
    }

    /// The driver of vehicle `i` pulls up and waits for him: while he climbs up beside them or
    /// down (`How::Beside`), and when he has asked to get down (`Guest::down`).
    pub fn halts_for_guest(&self, i: usize) -> bool {
        let c = &self.cars[i];
        self.player.board.as_ref().is_some_and(|b| b.how == How::Beside && b.car == c.id) || c.guest.is_some_and(|g| g.down)
    }

    /// Harness: an NPC horse and trap on a lane near the player.
    pub fn spawn_npc_trap(&mut self) -> bool {
        self.spawn_traffic_graph(true, true)
    }

    /// Harness: sits the player on the nearest vehicle at once, no getting in.
    pub fn mount_nearest(&mut self) {
        let (px, pz) = (self.player.x, self.player.z);
        let best = (0..self.cars.len()).filter(|i| !self.cars[*i].wreck && self.cars[*i].burn < 0.0 && !self.cars[*i].unhitched).min_by(|a, b| (self.cars[*a].x - px).hypot(self.cars[*a].z - pz).total_cmp(&(self.cars[*b].x - px).hypot(self.cars[*b].z - pz)));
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

    pub(super) fn spawn_traffic(&mut self, initial: bool) -> bool {
        self.spawn_traffic_graph(initial, false)
    }

    pub(crate) fn hurt_car(&mut self, i: usize, dmg: f32, by_player: bool) {
        // somebody on a bike that he hits (shot, rammed) comes off it (a knock off anything
        // else throws its rider only when it is hard: whoever put the rider on it says)
        if self.cars[i].is_moto() && self.cars[i].driver == Driver::Ai && dmg > 1.0 && by_player {
            self.tell(Event::RiderOff { car: i, thrown: true, by_player });
        }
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
            // (a trailer has nothing in it to burn: knocked about, never set alight)
            if c.kind == CarKind::Trailer {
                c.pristine = false;
                return;
            }
            // (a stripped car has next to nothing in its tank: knocked out, never set alight)
            if c.stripped.is_some() {
                c.pristine = false;
                c.hp = (c.hp - dmg).max(0.0);
                if by_player {
                    c.p_hit = true;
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
            c.burn = FUSE;
            bail = c.driver == Driver::Ai;
        }
        if bail {
            self.bail_out(i, true);
        }
    }

    /// AI occupants leave the car.
    pub(super) fn bail_out(&mut self, i: usize, panic: bool) {
        // a bike's rider is one of somebody's people: he gets off it as himself (theirs to do)
        if self.cars[i].is_moto() && self.cars[i].rider.is_some() {
            self.tell(Event::RiderOff { car: i, thrown: false, by_player: false });
            return;
        }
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
            let mut put = vec![];
            for k in 0..n.max(1) {
                let side = if k % 2 == 0 { 1.0 } else { -1.0 };
                let back = (k / 2) as f32 * 1.4;
                let (mut ox, mut oz) = (x + lx * 1.9 * side - h.sin() * back, z + lz * 1.9 * side - h.cos() * back);
                // (the rule `cordon`: out where there is room, not into the next car's door)
                if super::response::on() {
                    if let Some(p) = self.room_beside(i, k as usize, &put) {
                        (ox, oz) = p;
                    }
                    put.push((ox, oz));
                }
                let idx = self.spawn_human(if swat { HKind::Swat } else { HKind::Cop }, ox, oz);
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

    pub(super) fn lane_steer(car_x: f32, car_z: f32, car_h: f32, vf: f32, ai: &Ai) -> (f32, f32, f32) {
        graph::lane_steer(car_x, car_z, car_h, vf, ai)
    }

    /// Where a driver heading for (ti, tj) goes after it. Only along roads that are there
    /// (`world::neighbors`); ordinary traffic keeps out of dead ends and turns back only when
    /// there is no other way on.
    pub(crate) fn pick_next(&mut self, ai: &Ai, chase: bool) -> (i32, i32) {
        self.pick_next_to(ai, chase, false)
    }

    /// The same for a horse and trap (`trap`), kept off roads closed to traps as well.
    pub(crate) fn pick_next_to(&mut self, ai: &Ai, chase: bool, trap: bool) -> (i32, i32) {
        let (nb, n) = neighbors(ai.ti, ai.tj);
        if n == 0 {
            return (ai.fi, ai.fj);
        }
        if chase {
            let mut best = nb[0];
            let mut bs = f32::MAX;
            for k in &nb[..n] {
                let (x, z) = node_pos(k.0, k.1);
                let mut sc = (x - self.player.x).hypot(z - self.player.z) + self.rngs.police.range(0.0, 12.0);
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
            // no hairpin turns while there is another way on (`graph::hairpin`)
            let easy = on[..m].iter().filter(|k| !graph::hairpin(ai.fi, ai.ti, k.0)).count();
            if easy > 0 && easy < m {
                let mut j = 0;
                for q in 0..m {
                    if !graph::hairpin(ai.fi, ai.ti, on[q].0) {
                        on[j] = on[q];
                        j += 1;
                    }
                }
                m = j;
            }
            // STORY HOOK: not on to a road a story scene keeps clear while there is another way
            if !self.closed.is_empty() {
                let open: Vec<(i32, i32)> = on[..m].iter().copied().filter(|k| !self.closed_between_to(ai.ti, k.0, trap)).collect();
                if !open.is_empty() && open.len() < m {
                    return open[self.rngs.traffic.idx(open.len())];
                }
            }
            if m == 0 {
                from
            } else {
                on[self.rngs.traffic.idx(m)]
            }
        }
    }

    pub(super) fn car_ai(&mut self, i: usize, dt: f32) {
        if self.cars[i].wreck || self.cars[i].burn >= 0.0 || self.cars[i].driver != Driver::Ai {
            return;
        }
        let Some(mut ai) = self.cars[i].ai.take() else { return };
        let me = {
            let c = &self.cars[i];
            AiCar { x: c.x, z: c.z, h: c.h, vf: c.fwd(), kind: c.kind }
        };
        let vf = me.vf;
        ai.panic -= dt;
        ai.ignore -= dt;

        // GANG HOOK: one of Mallone's motors chases whatever the police heat
        let hunt = if ai.chase { self.hunt(self.cars[i].id) } else { None };
        let gang = hunt.is_some();
        let chase = ai.chase && (self.heat.level > 0 || gang) && !self.player.dead;
        let Pedals { mut throttle, mut steer, mut hb, deploy, gang_out, back_off, pace } = if chase { self.car_chase(i, &mut ai, &me, hunt, dt) } else { self.car_traffic(i, &mut ai, &me, dt) };

        if deploy {
            self.cars[i].ai = Some(ai);
            self.bail_out(i, false);
            return;
        }
        if gang_out {
            // GANG HOOK: pulled up by him: the lads get out
            self.cars[i].ai = Some(ai);
            self.tell(Event::HuntOut(i));
            return;
        }
        let rs = self.rngs.key(self.cars[i].id, self.time, 0x0c42).sign();
        let c = &mut self.cars[i];
        if back_off && c.rev <= 0.0 {
            c.rev = 1.5;
            c.rev_steer = rs;
        }
        if c.rev > 0.0 {
            // backing out of trouble, it cannot see much behind it: it goes slowly (backing
            // out at nearly 8 m/s, it hurt itself on the walls at the dead ends)
            c.rev -= dt;
            throttle = if vf > -REV_CRAWL { -1.0 } else { 0.0 };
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

    /// A police car (or one of Mallone's motors) after him: at him direct when it sees him close,
    /// else along the roads; at the third level of heat the police shoot from it.
    fn car_chase(&mut self, i: usize, ai: &mut Ai, me: &AiCar, hunt: Option<f32>, dt: f32) -> Pedals {
        let gang = hunt.is_some();
        let (cx, cz, ch, vf) = (me.x, me.z, me.h, me.vf);
        let sp = me.kind.spec();
        let (px, pz) = (self.player.x, self.player.z);
        let mut out = Pedals::default();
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
        // (in a story's chase from further off: it is to be seen on his tail, not round the block)
        if ai.see && hunt.is_some_and(|near| d < near) {
            // GANG HOOK: close and in sight, it boxes him in rather than ramming him
            ai.direct = true;
            let (t, s, h, o) = self.box_in(i);
            (out.throttle, out.steer, out.hb, out.gang_out) = (t, s, h, o);
        } else if ai.see && d < 55.0 && !gang {
            ai.direct = true;
            let lead = (d / 40.0).min(1.0) * 0.6;
            let (tx, tz) = (px + self.player.vx * lead, pz + self.player.vz * lead);
            let err = wrap_angle((tx - cx).atan2(tz - cz) - ch);
            out.steer = (err * 2.5).clamp(-1.0, 1.0);
            let foot_cops = self.humans.iter().filter(|h| h.kind != HKind::Ped && !h.dead).count();
            // (by the rule `arms` armed response gets out from further back, and whoever else is
            // about on foot: the only guns at five stars are theirs)
            let team = self.cars[i].kind == CarKind::Swat && crate::compare::on(crate::compare::Rule::Arms);
            if ps < 4.0 && self.player.car.is_none() && super::response::on() {
                // (the rule `cordon`: it comes up slowing and stops clear: `sim/response.rs`)
                (out.throttle, out.steer, out.hb, out.deploy) = self.pull_up(i, d, out.steer, team);
            } else if ps < 4.0 && d < if team { 28.0 } else { 15.0 } {
                out.throttle = if vf > 1.0 { -1.0 } else { 0.0 };
                if vf.abs() < 2.5 && (foot_cops < 12 || team) {
                    out.deploy = true;
                }
            } else if team && ps < 4.0 && vf.abs() < 1.0 && (self.cars[i].stuck > 0.8 || self.cars[i].rev > 0.0) {
                // (held up short of him, by railings or the cars about him: out from there)
                out.deploy = true;
            } else {
                out.throttle = if err.abs() > 1.2 && vf > 10.0 { -0.5 } else { 1.0 };
                out.hb = err.abs() > 0.9 && vf > 14.0;
            }
        } else {
            if ai.direct {
                ai.direct = false;
                let (ni, nj) = nearest_node(cx, cz);
                ai.fi = ni;
                ai.fj = nj;
                ai.ti = ni;
                ai.tj = nj;
                let t = self.pick_next(ai, true);
                ai.ti = t.0;
                ai.tj = t.1;
                let n = self.pick_next(ai, true);
                ai.ni = n.0;
                ai.nj = n.1;
            }
            ai.replan -= dt;
            let (mut err, mut s, mut l) = Self::lane_steer(cx, cz, ch, vf, ai);
            if s > l - 9.0 {
                ai.fi = ai.ti;
                ai.fj = ai.tj;
                ai.ti = ai.ni;
                ai.tj = ai.nj;
                let n = self.pick_next(ai, true);
                ai.ni = n.0;
                ai.nj = n.1;
                (err, s, l) = Self::lane_steer(cx, cz, ch, vf, ai);
            } else if ai.replan <= 0.0 && s < l - 30.0 {
                ai.replan = 0.4;
                let n = self.pick_next(ai, true);
                ai.ni = n.0;
                ai.nj = n.1;
            }
            out.steer = (err * 2.2).clamp(-1.0, 1.0);
            let turning = (ai.ti - ai.fi, ai.tj - ai.fj) != (ai.ni - ai.ti, ai.nj - ai.tj);
            let mut tgt = sp.max * 0.9;
            if turning && s > l - 34.0 {
                tgt = 9.5;
            }
            if err.abs() > 0.45 {
                tgt = tgt.min(9.0);
            }
            out.throttle = if vf < tgt { 1.0 } else if vf > tgt + 3.0 { -0.8 } else { 0.0 };
        }
        // (the rule `cordon`: close to him on foot, it does not drive into what is in its way)
        if !gang && d < 60.0 && ps < 4.0 && self.player.car.is_none() && !out.deploy && super::response::on() {
            if let Some((t, s, hb)) = self.give_way_near_him(i, vf, d) {
                (out.throttle, out.steer, out.hb) = (t, s, hb);
            }
        }
        // (no shots from the cars by the rule `arms`: only the armed officers on foot fire)
        if !gang && self.heat.level >= 3 && ai.see && d < 34.0 && !crate::compare::on(crate::compare::Rule::Arms) {
            ai.fire_cd -= dt;
            if ai.fire_cd <= 0.0 {
                ai.fire_cd = 0.7 + self.rngs.police.range(0.0, 0.6);
                self.cop_shoot(v3(cx, ground_y(cx, cz) + 1.3, cz), d, 0.5, 6.0);
            }
        }
        out
    }

    /// A car (a trap, the bus) in the traffic: along its lane, choosing its turnings, at the
    /// road's pace or a frightened driver's, stopping at the bus stop, the lights and the line,
    /// held up by what is in front of it and steering off the parked cars.
    fn car_traffic(&mut self, i: usize, ai: &mut Ai, me: &AiCar, dt: f32) -> Pedals {
        let (cx, cz, ch, vf, kind) = (me.x, me.z, me.h, me.vf, me.kind);
        let mut out = Pedals::default();
        let (mut err, mut s, mut l) = Self::lane_steer(cx, cz, ch, vf, ai);
        if s > l - 9.0 {
            ai.fi = ai.ti;
            ai.fj = ai.tj;
            ai.ti = ai.ni;
            ai.tj = ai.nj;
            // the bus goes where its route goes; anyone else chooses a turning
            let n = match ai.bus {
                Some(k) => {
                    let (k2, n) = crate::sim::bus::bus_next(k);
                    ai.bus = Some(k2);
                    ai.wait = 0.0;
                    n
                }
                // somebody taking the player somewhere goes the way worked out for her
                None => match self.cars[i].driven.as_ref().and_then(|d| d.next(ai)) {
                    Some(n) => n,
                    None => self.pick_next_to(ai, false, kind == CarKind::Trap),
                },
            };
            ai.ni = n.0;
            ai.nj = n.1;
            (err, s, l) = Self::lane_steer(cx, cz, ch, vf, ai);
        }
        out.steer = (err * 2.2).clamp(-1.0, 1.0);
        let panic = ai.panic > 0.0;
        let trap = kind == CarKind::Trap;
        // (a frightened driver hurries, a good bit over what the road is driven at, but still
        // drives: slows for the turn, brakes for what is in front and gives way. Racing off
        // at 24 m/s past everything, one car shunted at a junction ran into the next and the
        // pile-up spread down the street: `sim::traffic_tests`)
        let mut tgt: f32 = if trap {
            if panic { TRAP_CANTER } else { TRAP_TROT }
        } else if panic {
            (graph::cruise(ai) + PANIC_HURRY).min(PANIC_MAX)
        } else {
            graph::cruise(ai)
        };
        if err.abs() > 0.35 {
            tgt = tgt.min(if trap { 2.6 } else { 6.0 });
        }
        if s > l - 24.0 {
            tgt = tgt.min(if trap { 3.4 } else if panic { 9.0 } else { 7.5 });
        }
        // a speed hump ahead is taken at fifteen miles an hour (`roads::humps`; not by somebody
        // frightened)
        if !panic && graph::hump_ahead(ai, s) {
            tgt = tgt.min(crate::roads::humps::SPEED);
        }
        // the bus pulls up at its stop on the way in to a junction, and stands a while
        let mut halt = false;
        if let Some(st) = ai.bus.filter(|_| !panic).and_then(crate::sim::bus::bus_stop_at) {
            if ai.wait < crate::sim::bus::BUS_WAIT && s > st.s - 34.0 && s < st.s + 6.0 {
                if s > st.s - 3.0 {
                    halt = true;
                    ai.wait = if vf.abs() < 0.6 { ai.wait + dt } else { ai.wait.max(0.01) };
                } else {
                    tgt = tgt.min(if s > st.s - 14.0 { 3.0 } else { 6.0 });
                }
            }
        }
        // a red light or a level crossing closing: it slows to stop at the line, and stands
        // there (with the handbrake, as `halt` does: it is not held up by anything, so it
        // never loses patience and pushes on past the lights)
        if !panic {
            if let Some(line) = self.stop_line(ai, s, vf) {
                let room = line - s;
                if room < 1.0 {
                    halt = true;
                } else if room < 60.0 {
                    tgt = tgt.min((6.0 * (room - 0.8)).max(0.0).sqrt());
                }
            }
        }
        // a trotting match on the road (`TrapHeld`): it waits behind the traps at their pace,
        // and one coming the other way stands until they are by
        if let Some(pace) = self.clear_of_match(self.cars[i].id, me.x, me.z, me.h) {
            tgt = tgt.min(pace);
            halt |= pace <= 0.0;
        }
        let (blocked, stuck_on) = self.car_held_up(i, ai, me, &mut tgt);
        // steer off the cars left at the kerb rather than brush them (`sim/parking.rs`)
        if !trap {
            out.steer = (out.steer + self.kerb_nudge(i, me).clamp(-0.6, 0.6) * 1.5).clamp(-1.0, 1.0);
        }
        // she has got him there: it pulls up (and for him to climb up beside its driver or
        // down, or when he has asked to get down: `Car::halts_for_guest`)
        if self.cars[i].driven.as_ref().is_some_and(|d| d.arrived) || self.halts_for_guest(i) {
            halt = true;
        }
        if blocked {
            ai.blocked_t += dt;
            if ai.blocked_t > 6.0 {
                ai.blocked_t = 0.0;
                ai.ignore = 2.5;
                // nose to nose with a car that will not move (two turned round at a dead
                // end, two met across a junction, one left stood across the way): it backs
                // off a little to get round it
                out.back_off = stuck_on;
            }
            out.throttle = if vf > 0.5 { -1.0 } else { 0.0 };
        } else {
            ai.blocked_t = 0.0;
            out.throttle = if trap || vf < tgt { 0.7 } else if vf > tgt + 2.0 { -0.4 } else { 0.0 };
            out.pace = tgt;
            if halt {
                out.throttle = if vf > 0.4 { -1.0 } else { 0.0 };
                out.hb = vf.abs() < 0.6;
            }
        }
        out
    }

    /// Is a car in the traffic held up by what is in front of it (a vehicle, a person, him, a dog,
    /// or the give-way), and is it held up by a car right in front of it rather than by a person
    /// or the give-way: one that nobody is driving, or one that it is in the way of in turn, and
    /// that one the newer of the two, so that only one of them backs off. Something slower going
    /// the same way slows `tgt` to its pace instead.
    ///
    /// (After waiting a while it pushes on past whatever holds it up, as drivers do at a jammed
    /// junction: it no longer gives way, and edges past what is moving about in front of it at a
    /// crawl. But it never drives into anything right in front of it, a car or a person: pushing
    /// on at whatever speed past every car the traffic was driving, it ran into the car it had
    /// been waiting behind (`sim::traffic_tests`).)
    fn car_held_up(&self, i: usize, ai: &Ai, me: &AiCar, tgt: &mut f32) -> (bool, bool) {
        let (cx, cz, ch, vf) = (me.x, me.z, me.h, me.vf);
        let sp = me.kind.spec();
        let trap = me.kind == CarKind::Trap;
        let (px, pz) = (self.player.x, self.player.z);
        let mut blocked = false;
        let mut stuck_on = false;
        let pushy = ai.ignore > 0.0;
        if pushy {
            *tgt = tgt.min(PUSH_CRAWL);
        }
        let (fx, fz) = (ch.sin(), ch.cos());
        // (measured from the middle: a bus looks as far past its own nose as a van does;
        // pushing on, only as far as just past its nose)
        let reach = if pushy {
            sp.len * 0.5 + 1.6
        } else {
            5.5 + vf.max(0.0) * 0.9 + if trap { 1.5 } else { 0.0 } + (sp.len - 4.8).max(0.0) * 0.5
        };
        let check = |ox: f32, oz: f32| {
            let (rx, rz) = (ox - cx, oz - cz);
            let ahead = rx * fx + rz * fz;
            let lat = -rx * fz + rz * fx;
            ahead > 0.5 && ahead < reach && lat.abs() < 1.8
        };
        // a vehicle is as long as it is: its nose (a trap's horse), middle and tail
        let in_way = |o: &Car| {
            let half = o.kind.spec().len * 0.5 - 0.3;
            [0.0, half, -half].iter().any(|f| {
                let (x, z) = o.local(0.0, *f);
                check(x, z)
            })
        };
        // (V29, and the Quarry branch's Garnet Street Mini: a car left at the kerb square in
        // its way stops it even when pushing on, as every car does: pushing on, cars once
        // drove into them)
        for (k, o) in self.cars.iter().enumerate() {
            if k != i && in_way(o) {
                // something slower going the same way (a trap, as often as not): sit
                // behind it at its pace instead of braking and surging
                let gap = (o.x - cx) * fx + (o.z - cz) * fz - o.kind.spec().len * 0.5 - sp.len * 0.5;
                let lead = o.vx * fx + o.vz * fz;
                if gap > 2.2 && lead > 1.0 {
                    *tgt = tgt.min(lead * if gap > 5.0 { 1.05 } else { 0.9 });
                    continue;
                }
                blocked = true;
                let mutual = graph::in_front_of(o, &self.cars[i]);
                stuck_on = o.driver != Driver::Ai || mutual && o.id < self.cars[i].id;
                break;
            }
        }
        if !blocked {
            blocked = self.humans.iter().any(|h| !h.dead && check(h.x, h.z)) || (self.player.car.is_none() && check(px, pz)) || self.others_in(check);
        }
        if !pushy {
            blocked |= self.gives_way(i, ai);
        }
        (blocked, stuck_on)
    }

    /// How far a car in the traffic steers off the cars left at the kerb ahead of it rather than
    /// brush them (`sim/parking.rs`): a positive nudge turns it left.
    fn kerb_nudge(&self, i: usize, me: &AiCar) -> f32 {
        let (cx, cz, ch) = (me.x, me.z, me.h);
        let (fx, fz) = (ch.sin(), ch.cos());
        let mine = self.cars[i].rad;
        let mut nudge = 0.0f32;
        for o in self.cars.iter().filter(|o| o.asleep) {
            let (rx, rz) = (o.x - cx, o.z - cz);
            if rx.abs() > 12.0 || rz.abs() > 12.0 {
                continue;
            }
            let (ahead, lat) = (rx * fx + rz * fz, -rx * fz + rz * fx);
            let room = o.rad + mine + 0.45;
            if ahead > -(o.off + 2.0) && ahead < 9.0 && lat.abs() > 0.6 && lat.abs() < room {
                // (lat > 0: it is on the right; a positive steer turns left)
                nudge += lat.signum() * (room - lat.abs());
            }
        }
        nudge
    }

    pub(super) fn car_physics(&mut self, i: usize, dt: f32) {
        {
            // a car left at the kerb sleeps until something moves it, hurts it, sets it alight
            // or gets in, and then it is an ordinary car (off the kerb)
            let c = &mut self.cars[i];
            if c.asleep {
                if c.driver == Driver::None && c.burn < 0.0 && c.pristine && c.vx == 0.0 && c.vz == 0.0 && (!c.wreck || c.wreck_t >= WRECK_SMOULDER) {
                    return;
                }
                c.asleep = false;
                c.rest = None;
            }
        }
        let mut impact = 0.0f32;
        let mut explode = false;
        let is_player;
        // what he has bought for his cob at the wagon's yard (`Progress::kit`, G7): fed, his wind
        // lasts longer; a new harness, it comes back quicker; a better wheel, a knocked trap
        // does not go lame
        let kit = self.progress.kit;
        let feel = self.trap_feel();
        // (a trotting match's pace for it, if it is in one: `TrapHeld`)
        let held_id = self.cars[i].id;
        let held = self.parts.get::<TrapHeld>().and_then(|h| h.by.iter().find(|b| b.id == held_id)).copied();
        let cops_bog = !self.asked.cops_fly_grass;
        {
            let c = &mut self.cars[i];
            let sp = c.kind.spec();
            is_player = c.driver == Driver::Player;
            if c.wreck {
                c.throttle = 0.0;
                c.steer = 0.0;
                c.hb = true;
            }
            // (a stinger's spikes in its tyres: `sim/tyres.rs`)
            Self::on_flat_tyres(c, dt);
            let (sh, ch) = (c.h.sin(), c.h.cos());
            let mut vf = c.vx * sh + c.vz * ch;
            let mut vl = -c.vx * ch + c.vz * sh;
            let on_sand = c.x > BEACH0 && footing::at(c.x, c.z, Asker::Walker, Hint::NONE).kind != footing::Kind::Pier;
            let max = sp.max * (1.0 + c.boost) * if c.hp < 35.0 { 0.6 } else { 1.0 } * if on_sand { 0.75 } else { 1.0 };
            let th = if c.burn >= 0.0 || (c.stripped.is_some() && c.hp <= 0.0) { 0.0 } else { c.throttle };
            let trap = c.kind == CarKind::Trap;
            let moto = c.kind == CarKind::Moto;
            // (grass, fields and the moor: a bike barely notices, a car bogs down; only what can
            // be off the road is asked, his own and the police after him: the traffic keeps to it)
            // (`Asked::cops_fly_grass` lets them fly over it as they did)
            let after_him = cops_bog && c.kind.is_cop() && c.ai.as_ref().is_some_and(|a| a.chase);
            c.soft = (moto || c.driver == Driver::Player || after_him) && super::moto::soft_ground(c.x, c.z);
            let max = if c.soft && !moto { max * super::moto::soft_car(c.kind) } else { max };
            // (on tyres a stinger has holed, only what they let it make: `sim/tyres.rs`)
            let max = max * c.tyres.speed();
            // (FARM HOOK: the tractor and the quad go their own ways: `sim/tractor.rs`, `sim/quad.rs`)
            // (and the site's dumper: `sim/dumper.rs`; and the horsebox: `sim/horsebox.rs`)
            // (and the mobility scooter: `sim/scooter.rs`)
            let farm = matches!(c.kind, CarKind::Tractor | CarKind::Quad | CarKind::Dumper | CarKind::Horsebox | CarKind::Scooter);
            if moto {
                (vf, vl) = super::moto::ride(c, th, vf, vl, on_sand, dt);
            } else if c.kind == CarKind::Tractor {
                (vf, vl) = super::tractor::drive(c, th, vf, vl, on_sand, dt);
            } else if c.kind == CarKind::Quad {
                (vf, vl) = super::quad::ride(c, th, vf, vl, on_sand, dt);
            } else if c.kind == CarKind::Dumper {
                (vf, vl) = super::dumper::drive(c, th, vf, vl, on_sand, dt);
            } else if c.kind == CarKind::Horsebox {
                (vf, vl) = super::horsebox::drive(c, th, vf, vl, on_sand, dt);
            } else if c.kind == CarKind::Scooter {
                (vf, vl) = super::scooter::drive(c, th, vf, vl, on_sand, dt);
            } else if trap {
                (vf, vl) = trap_paces(c, th, vf, vl, on_sand, kit, &feel, held, dt);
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
            if !trap && !moto && !farm {
                vf -= vf * if th == 0.0 { 0.7 } else { 0.25 } * dt + if c.soft { vf * super::moto::soft_drag(c.kind) * dt } else { 0.0 };
                if c.x > SHORE && footing::at(c.x, c.z, Asker::Walker, Hint::NONE).kind != footing::Kind::Pier {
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
            Self::flat_tyres_hold(c, &mut vf, &mut vl, max, dt);
            c.odo += vf * dt;
            c.vx = sh * vf - ch * vl;
            c.vz = ch * vf + sh * vl;
            let was = c.footing().y;
            c.x += c.vx * dt;
            c.z += c.vz * dt;
            c.upper = footing::at(c.x, c.z, Asker::Wheel, Hint::was(c.upper.into(), was)).level == footing::Level::Upper;
            c.roll += (if moto { 0.0 } else { (vl * 0.02).clamp(-0.12, 0.12) } - c.roll) * (8.0 * dt).min(1.0);

            impact = impact.max(hit_world(&self.world, c));

            // FIRE (fx.rs): the steam, smoke and flames of a damaged, burning or burnt-out car are
            // made by `fx::Effects` from its state (hp, burn, wreck_t); here only the fuse runs and
            // the wreck cools until it is cleared away.
            if c.burn >= 0.0 {
                c.burn -= dt;
                if c.burn < 0.0 {
                    explode = true;
                }
            } else if c.wreck && !((c.kerb || c.kept) && c.wreck_t >= WRECK_SMOULDER) {
                // (a cold wreck from the kerb, or one left standing, stays as it is)
                c.wreck_t += dt;
                if c.wreck_t > WRECK_GONE {
                    c.dead = true;
                }
            }
        }
        // (what throws a rider off a bike: `scramblers.rs`)
        self.cars[i].knock = self.cars[i].knock.max(impact);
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

    pub(crate) fn explode_car(&mut self, i: usize) {
        let (x, z, p_hit, cop, was_player, (radius, dmg, on_it)) = {
            let c = &mut self.cars[i];
            c.wreck = true;
            c.burn = -1.0;
            c.wreck_t = 0.0;
            c.hp = 0.0;
            (c.x, c.z, c.p_hit, c.kind.is_cop(), c.driver == Driver::Player, c.kind.blast())
        };
        if was_player {
            self.exit_car();
            self.hurt_player(on_it);
        }
        self.explode(v3(x, ground_y(x, z) + 1.0, z), radius, dmg, p_hit);
        // (nothing is paid for what burns after he has gone down)
        if p_hit && !self.player.dead {
            // (a car he wrecked: whoever keeps count is told)
            self.tell(Event::Wrecked { cop });
            if cop {
                self.crime(40.0, 3);
                self.player.cash += 500;
            } else {
                self.crime(10.0, 1);
                self.player.cash += 100;
            }
        }
    }

    pub(super) fn collide_cars(&mut self) {
        let n = self.cars.len();
        // only pairs with at least one car awake: cars asleep at the kerb never meet each other
        let awake: Vec<usize> = (0..n).filter(|&i| !self.cars[i].asleep).collect();
        for &p in &awake {
            for q in 0..n {
                if q == p || (q < p && !self.cars[q].asleep) {
                    continue;
                }
                let (a, b) = (p.min(q), p.max(q));
                let (l, r) = self.cars.split_at_mut(b);
                let (ca, cb) = (&mut l[a], &mut r[0]);
                if ca.upper != cb.upper {
                    continue;
                }
                let reach = ca.rad + cb.rad + ca.off + cb.off;
                if (ca.x - cb.x).abs() > reach || (ca.z - cb.z).abs() > reach {
                    continue;
                }
                // (the rule `cordon`: a police car stood in another is still put out of it)
                if ca.speed() < 0.05 && cb.speed() < 0.05 && !((ca.kind.is_cop() || cb.kind.is_cop()) && super::response::on()) {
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
                // (n points from b to a: how fast each was going into the other)
                let (a_in, b_in) = ((-(ca.vx * nx + ca.vz * nz)).max(0.0), (cb.vx * nx + cb.vz * nz).max(0.0));
                let j = -(1.3) * rel / (1.0 / ma + 1.0 / mb);
                ca.vx += j / ma * nx;
                ca.vz += j / ma * nz;
                cb.vx -= j / mb * nx;
                cb.vz -= j / mb * nz;
                let imp = -rel;
                ca.knock = ca.knock.max(imp);
                cb.knock = cb.knock.max(imp);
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
                    // the wreck is his (and its bounty: `explode_car`) when he drove into it, not
                    // when it drove into him (a police car ramming him, a roadblock)
                    self.knock_both([(a, s, dmg * wa * 2.0 * fa, pb && b_in >= a_in), (b, t, dmg * (1.0 - wa) * 2.0 * fb, pa && a_in >= b_in)], imp);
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

    /// Two vehicles knocked into each other this hard (m/s into each other), each on an end of it
    /// (`collide_cars`'s `s` and `t`: 1 its nose, 0 its middle, -1 its tail), hurt by what the
    /// knock does to any car (and whether that is his doing: `hurt_car`) times what it does on
    /// that end to a stripped one (`Stripped::at`); a stripped one's knock is told
    /// (`Event::Knocked`: whoever stripped it keeps its dents).
    fn knock_both(&mut self, hit: [(usize, f32, f32, bool); 2], imp: f32) {
        let rules = hit.map(|(i, ..)| self.cars[i].stripped);
        for ((i, end, dmg, his), r) in hit.into_iter().zip(rules) {
            self.hurt_car(i, dmg * r.map_or(1.0, |r| r.at(end)), his);
        }
        let ids = hit.map(|(i, ..)| self.cars[i].id);
        for (k, ((_, end, ..), r)) in hit.into_iter().zip(rules).enumerate() {
            if r.is_some() {
                self.tell(Event::Knocked { id: ids[k], by: ids[1 - k], end: end as i8, hard: imp });
            }
        }
    }
}
