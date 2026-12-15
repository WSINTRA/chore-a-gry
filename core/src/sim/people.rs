//! The people: the townspeople and the player, getting in and out of a vehicle, walking, the
//! crowd scattering, and people against cars and each other. Moved out of `sim.rs` as it was
//! (AGILE.md 10.1).
use crate::footing::{self, Asker, Hint};
use super::*;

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

/// (the rule `boardease`, by a car's door) How long he takes to get going on the way round to
/// the door and to pull up at it, s: never from standing to the run, or from the run to
/// standing, in a frame. The way round takes half of the two longer, at the same pace between.
const BOARD_UP: f32 = 0.2;
const BOARD_DOWN: f32 = 0.3;
/// (`boardease`) How far either side of where he is the way round is averaged, m: he runs round
/// its corners rather than turning on them in a frame.
const BOARD_ROUND: f32 = 0.4;
/// (`boardease`) How stiff his turns are (`Board::turn`), rad/s: all of a turn is taken up and
/// let go in about half a second, never more than a few degrees a frame quicker or slower.
const BOARD_SPIN: f32 = 10.0;

#[derive(Clone, Debug)]
pub struct Board {
    pub(crate) car: u32,
    pub(crate) leaving: bool,
    /// Seconds into the sequence (stands still while a moving vehicle pulls up).
    pub(crate) t: f32,
    /// Seconds since it began, whatever happened: the sequence is forced to finish in time.
    pub(crate) total: f32,
    /// The way to the door in the vehicle's frame, (right, forward); the last point is the door.
    pub(crate) path: [(f32, f32); 4],
    pub(crate) n: usize,
    pub(crate) len: f32,
    /// 1 = by the right-hand door or step, -1 = the left.
    pub(crate) side: f32,
    /// The way of it: by a door, up at a step, up beside a driver, onto a bike.
    pub(crate) how: How,
    pub(crate) latch: bool,
    /// How fast he is turning, rad/s (`boardease`: his heading on a spring, not snapped round).
    pub(crate) spin: f32,
}

/// How he gets into or onto a vehicle, and out of or off it: what the sequence's times, its
/// end and its pose go by (`Board::how`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum How {
    /// By a motor's door.
    Door,
    /// Climbed onto at a step, with no door: a trap, a tractor, a quad, a dumper
    /// (`CarKind::climbed`).
    Step,
    /// Up at the nearside step beside a trap's own driver, or down from there (`ride.rs`): to
    /// and from the passenger's side of the seat, the driver keeping the reins.
    Beside,
    /// On or off a bike, and which way (`sim/moto/mount.rs`): its own way on, times and pose.
    Bike(moto::Way),
}

impl How {
    /// Not by a door: up onto it in the open.
    pub(crate) fn climbed(self) -> bool {
        self != How::Door
    }
    /// The way onto or off a bike, if it is one.
    pub(crate) fn bike(self) -> Option<moto::Way> {
        match self {
            How::Bike(m) => Some(m),
            _ => None,
        }
    }
}

/// What he is on, and how: the one answer to "is he driving?" (`Sim::mount`). The gang, the
/// jobs, the prompts, the renderer and the secrets ask this, by one of `seated`, `drives` and
/// `steers`, and not the vehicle, the ride or the story's driver themselves; a new way of being
/// on something is a variant here and a line in each of those three. (How he gets onto a bike is
/// `moto::Way`; how he boards anything, `How`.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mount {
    /// On his feet (or off them: down, thrown).
    Foot,
    /// Getting into or onto this vehicle, or out of or off it (`Player::board` has how far).
    Mounting(u32),
    /// At its wheel or with its reins, the vehicle his: a motor, a trap, a tractor, a quad, a
    /// dumper (they differ by `CarKind`, not in what he is to them).
    Driving(u32),
    /// Astride a bike, at its bars.
    Astride(u32),
    /// Up beside somebody else driving their own trap (`ride.rs`): nothing is his but the view.
    Riding(u32),
    /// In the seat beside one of the story's people, who has the wheel (`driven.rs`).
    Driven(u32),
    /// Sat in or on something that is not his and that nobody is taking him anywhere in: put
    /// there by a scene (`board`: a bus), or in a seat whose vehicle does not have him as its
    /// driver. The keys are still his (F gets him out).
    Aboard(u32),
}

impl Mount {
    /// The vehicle he is sat in or on, whoever drives it (none while he is still getting on).
    pub fn seated(self) -> Option<u32> {
        match self {
            Mount::Driving(id) | Mount::Astride(id) | Mount::Riding(id) | Mount::Driven(id) | Mount::Aboard(id) => Some(id),
            Mount::Foot | Mount::Mounting(_) => None,
        }
    }

    /// The vehicle that counts as his: what he can be boxed in in, what a job takes to be his
    /// motor, what a job's passenger climbs into. Any he is sat in but a stranger's trap he
    /// rides along on (that is the driver's).
    pub fn drives(self) -> Option<u32> {
        match self {
            Mount::Riding(_) => None,
            m => m.seated(),
        }
    }

    /// The vehicle his keys work: the stick is its wheel, reins or bars, and F gets him out of
    /// it. Not with somebody else driving him (`Riding`, `Driven`): his hands are in his lap.
    pub fn steers(self) -> Option<u32> {
        match self {
            Mount::Riding(_) | Mount::Driven(_) => None,
            m => m.seated(),
        }
    }
}

impl Board {
    pub(super) fn walk_t(&self) -> f32 {
        // (`boardease`: and the time it takes to get going and to pull up, at the same pace
        // between)
        let ramp = if self.how == How::Door && crate::compare::on(crate::compare::Rule::Boardease) { 0.5 * (BOARD_UP + BOARD_DOWN) } else { 0.0 };
        (self.len / BOARD_RUN).max(0.08) + ramp
    }
    pub(super) fn reach_t(&self) -> f32 {
        self.how.bike().map_or(BOARD_REACH, |m| m.reach_t())
    }
    pub(super) fn in_t(&self) -> f32 {
        match self.how {
            How::Bike(m) => m.in_t(),
            How::Door => BOARD_IN,
            How::Step | How::Beside => BOARD_IN + 0.3,
        }
    }
    pub(super) fn out_t(&self) -> f32 {
        match self.how {
            How::Bike(m) => m.out_t(),
            How::Door => BOARD_OUT,
            How::Step | How::Beside => BOARD_OUT + 0.12,
        }
    }
    pub(super) fn clear_t(&self) -> f32 {
        self.how.bike().map_or(BOARD_CLEAR, |m| m.clear_t())
    }
    /// The stage and how far through it (0..1).
    pub fn stage(&self) -> (BoardStage, f32) {
        if self.leaving {
            if self.t < self.out_t() {
                (BoardStage::Out, self.t / self.out_t())
            } else {
                (BoardStage::Clear, ((self.t - self.out_t()) / self.clear_t()).min(1.0))
            }
        } else {
            let w = self.walk_t();
            if self.t < w {
                (BoardStage::Approach, self.t / w)
            } else if self.t < w + self.reach_t() {
                (BoardStage::Reach, (self.t - w) / self.reach_t())
            } else {
                (BoardStage::In, ((self.t - w - self.reach_t()) / self.in_t()).min(1.0))
            }
        }
    }
    /// Whole length of the sequence in seconds.
    pub(crate) fn duration(&self) -> f32 {
        if self.leaving { self.out_t() + self.clear_t() } else { self.walk_t() + self.reach_t() + self.in_t() }
    }
    /// (`boardease`) How far along the way round he is at `k` of its time, as a share of `len`,
    /// and his speed then as a share of `len / walk_t()`: from standing up to the run over
    /// `BOARD_UP` and down to standing at the door over `BOARD_DOWN` (his speed eased,
    /// `smooth01`), and at the run's pace between.
    pub(super) fn run_at(&self, k: f32) -> (f32, f32) {
        let (up, down) = self.ramps();
        let top = 1.0 / (1.0 - 0.5 * (up + down));
        // (`smooth01` and how far it has gone, its integral)
        let ramp = |x: f32| x * x * (3.0 - 2.0 * x);
        let gone = |x: f32| x * x * x - 0.5 * x * x * x * x;
        let k = k.clamp(0.0, 1.0);
        if k < up {
            (top * up * gone(k / up), top * ramp(k / up))
        } else if k > 1.0 - down {
            (1.0 - top * down * gone((1.0 - k) / down), top * ramp((1.0 - k) / down))
        } else {
            (top * (k - 0.5 * up), top)
        }
    }

    /// (`boardease`) The shares of the way round's time spent getting going and pulling up.
    pub(super) fn ramps(&self) -> (f32, f32) {
        let (up, down) = (BOARD_UP / self.walk_t(), BOARD_DOWN / self.walk_t());
        let over = (up + down).max(1.0);
        (up / over, down / over)
    }

    /// (`boardease`) `along`, the way averaged over `BOARD_ROUND` either side (less near its
    /// ends, so that it still starts where he stood and ends at the door): its corners rounded, and not cut.
    pub(super) fn along_round(&self, d: f32) -> ((f32, f32), (f32, f32)) {
        let w = BOARD_ROUND.min(d).min(self.len - d);
        if w < 1e-3 {
            return self.along(d);
        }
        const N: usize = 16;
        let (mut at, mut dir) = ((0.0, 0.0), (0.0, 0.0));
        for i in 0..=N {
            let (p, q) = self.along(d - w + 2.0 * w * i as f32 / N as f32);
            at = (at.0 + p.0, at.1 + p.1);
            dir = (dir.0 + q.0, dir.1 + q.1);
        }
        let n = (N + 1) as f32;
        let l = dir.0.hypot(dir.1).max(1e-5);
        let (mut x, mut z) = (at.0 / n, at.1 / n);
        // (the average cuts inside each corner, by a quarter of the window times the change of
        // direction there, and the way may go as close by the vehicle as his body allows: so the
        // corner is put back out by as much, fading off over the window on a cosine so that
        // his speed still changes smoothly)
        let mut s = 0.0;
        for k in 1..self.n.saturating_sub(1) {
            let (p, c, q) = (self.path[k - 1], self.path[k], self.path[k + 1]);
            let (li, lo) = ((c.0 - p.0).hypot(c.1 - p.1), (q.0 - c.0).hypot(q.1 - c.1));
            s += li;
            if li < 1e-4 || lo < 1e-4 {
                continue;
            }
            let wc = BOARD_ROUND.min(s).min(self.len - s);
            let off = d - s;
            if wc < 1e-3 || off.abs() >= wc {
                continue;
            }
            let (a, b) = (((c.0 - p.0) / li, (c.1 - p.1) / li), ((q.0 - c.0) / lo, (q.1 - c.1) / lo));
            let f = 0.25 * wc * 0.5 * (1.0 + (std::f32::consts::PI * off / wc).cos());
            (x, z) = (x + (a.0 - b.0) * f, z + (a.1 - b.1) * f);
        }
        ((x, z), (dir.0 / l, dir.1 / l))
    }

    /// (`boardease`) His heading turned towards `to` on a critically damped spring of `rate`
    /// (rad/s), so that he takes up a turn and lets it go rather than starting it at full speed.
    pub(super) fn turn(&mut self, from: f32, to: f32, rate: f32, dt: f32) -> f32 {
        let off = wrap_angle(to - from);
        self.spin += (rate * rate * off - 2.0 * rate * self.spin) * dt;
        from + self.spin * dt
    }

    /// Point at a distance along the path, and the direction of travel there (right, forward).
    pub(super) fn along(&self, d: f32) -> ((f32, f32), (f32, f32)) {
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
    pub(crate) car: u32,
    pub(crate) stage: BoardStage,
    pub(crate) k: f32,
    pub(crate) trap: bool,
    pub(crate) side: f32,
    pub(crate) seat_y: f32,
    /// On or off a bike (`How::Bike`): which way, and how far through it (past the walk round), 0..1.
    pub(crate) moto: Option<(moto::Way, f32)>,
    pub(crate) leaving: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum HKind {
    #[default]
    Ped,
    Cop,
    Swat,
}

impl HKind {
    /// What somebody of this kind with look number `n` looks like: the police by their kind,
    /// anybody else by the number (`Look::from_u32`).
    pub fn wear(self, n: u32) -> Look {
        match self {
            HKind::Ped => Look::from_u32(n),
            HKind::Cop => Look::Bobby(n),
            HKind::Swat => Look::Armed(n),
        }
    }
}

/// Who walks the pavements where: a passer-by's random look (`spawn_human`) turned, now and then,
/// into one of the townsfolk who belong to that part of the town, or into a working man where the
/// works and the docks are. Pensioners and women with their shopping about the shops, mums with
/// prams on the estates and terraces, the postman everywhere houses are, teenagers on the estates
/// and in town. Decided by the look itself (no draw from the game's random numbers), so a place
/// keeps its mix whoever comes.
pub fn folk_look(look: Look, x: f32, z: f32) -> Look {
    use crate::look::FolkId::{self, *};
    use crate::roads::layout::Pattern;
    let Look::Town(n) = look else { return look };
    let lay = &crate::roads::net().layout;
    // (the docks are an area of their own, not a district)
    let docks = lay.areas.iter().any(|a| matches!(a.kind.as_str(), "docks" | "quay" | "works") && (crate::roads::poly_contains(&a.poly, [x, z]) || crate::roads::poly_dist(&a.poly, [x, z]) < 60.0));
    let pattern = lay.district_at([x, z]).map(|d| lay.districts[d].pattern);
    // (what of the look is left after the model and the height: the same person, the same choice)
    let roll = n.wrapping_mul(0x9e37_79b9) >> 24;
    // (their height kept)
    let folk = |f: FolkId| Look::Folk(f, (n >> 8) as u8);
    let pick = |w: &[(FolkId, u32)]| {
        let total: u32 = w.iter().map(|q| q.1).sum();
        let mut r = (n >> 16) % total.max(1);
        for (k, c) in w {
            if r < *c {
                return Some(*k);
            }
            r -= c;
        }
        None
    };
    let workman = look.wearing(crate::look::WORKMAN);
    // (chance out of 256 that a passer-by here is one of the townsfolk, and which)
    let (chance, mix): (u32, &[(FolkId, u32)]) = match pattern {
        _ if docks => return if roll < 110 { workman } else if roll < 140 { folk(Postie) } else { look },
        Some(Pattern::Works) => return if roll < 90 { workman } else { look },
        Some(Pattern::Centre) => (110, &[(Pensioner, 4), (Headscarf, 3), (Mum, 2), (Goth, 2), (Postie, 1)]),
        Some(Pattern::Terraces) => (95, &[(Pensioner, 3), (Headscarf, 3), (Mum, 3), (Postie, 2), (Goth, 1)]),
        Some(Pattern::Estate | Pattern::Avenues | Pattern::Towers) => (95, &[(Mum, 4), (Goth, 2), (Pensioner, 2), (Postie, 2), (Headscarf, 1)]),
        Some(Pattern::Front) => (70, &[(Pensioner, 4), (Mum, 2), (Goth, 1)]),
        Some(Pattern::Closes | Pattern::Village) => (70, &[(Pensioner, 3), (Postie, 2), (Mum, 1)]),
        None => (40, &[(Pensioner, 1), (Postie, 1)]),
    };
    match pick(mix) {
        Some(k) if roll < chance => folk(k),
        _ => look,
    }
}

#[derive(Default)]
pub struct Human {
    pub(crate) id: u32,
    pub(crate) kind: HKind,
    pub(crate) look: Look,
    /// Wears the club's red-and-white scarf: on the way to the match (`crowd::Kit::Fan`).
    pub(crate) scarf: bool,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) y: f32,
    pub(crate) vy: f32,
    pub(crate) kx: f32,
    pub(crate) kz: f32,
    pub(crate) heading: f32,
    pub(crate) hp: f32,
    pub(crate) dead: bool,
    pub(crate) dead_t: f32,
    pub(crate) phase: f32,
    pub(crate) speed: f32,
    pub(crate) panic: f32,
    pub(crate) threat: (f32, f32),
    pub(crate) turn: f32,
    pub(crate) turn_t: f32,
    pub(crate) hit_cd: f32,
    pub(crate) fire_cd: f32,
    pub(crate) los_t: f32,
    pub(crate) see: bool,
    pub(crate) node: Option<(i32, i32, i32, i32)>,
    pub(crate) beach: bool,
    pub(crate) tx: f32,
    pub(crate) tz: f32,
    pub(crate) jx: f32,
    pub(crate) jz: f32,
    pub(crate) stuck_t: f32,
    pub(crate) lx: f32,
    pub(crate) lz: f32,
    pub(crate) remove: bool,
    pub(crate) aiming: bool,
    pub(crate) armed: bool,
    pub(crate) rag: Option<Box<Ragdoll>>,
    /// Somebody at a place (`crowd.rs`): where they belong and what they do there.
    /// How they hold themselves when stood still at their place: 0 standing, 1 sat, 2 leaning.
    pub(crate) pose: u8,
    /// STORY HOOK: one of a story scene's people (`story::Director` moves them; no AI of their own).
    pub(crate) actor: bool,
    /// STEALTH HOOK: posted by a feature (a guard of the warehouse's, the building site's
    /// watchman): it moves them, the pavements' AI does not (`Sim::step_people`).
    pub(crate) posted: bool,
    /// STORY HOOK: what their hands are doing, an index into `story::data::GESTURES` (0 none).
    pub(crate) gesture: u8,
    /// CARRY HOOK: giving way with a pram, and the pram rocking (`sim/carry.rs`).
    pub(crate) give: carry::Give,
}

pub struct Player {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) y: f32,
    pub(crate) vy: f32,
    pub(crate) heading: f32,
    pub(crate) hp: f32,
    pub(crate) armor: f32,
    pub(crate) car: Option<u32>,
    pub(crate) dead: bool,
    pub(crate) cash: i64,
    pub(crate) weapon: usize,
    pub(crate) ammo: [i32; 4],
    pub(crate) cd: f32,
    pub(crate) aim_t: f32,
    pub(crate) phase: f32,
    pub(crate) speed: f32,
    pub(crate) kx: f32,
    pub(crate) kz: f32,
    pub(crate) hit_cd: f32,
    pub(crate) vx: f32,
    pub(crate) vz: f32,
    pub(crate) regen_t: f32,
    pub(crate) fire_latch: bool,
    pub(crate) rag: Option<Box<Ragdoll>>,
    pub(crate) step_t: f32,
    /// Getting into or out of a vehicle.
    pub(crate) board: Option<Board>,
    /// STORY HOOK: Ladjo's acting in a story scene: look, face, speech, hands (`gesture.rs`).
    pub(crate) perf: crate::gesture::Perform,
    /// MOVES: sprint, jump and roll state (`sim/moves.rs`).
    pub(crate) moves: moves::Moves,
    /// PLAY-AS HOOK: whom the player is: `None` Ladjo, else one of the story's people with a model
    /// of their own, drawn on the shared rig with the same controls (`Sim::play_as`).
    pub(crate) look: Option<CastId>,
    /// STORY HOOK: a bale of hay in his arms, taken up by a scene (`act lift`, put down by `act
    /// setdown`): drawn as a job's is, and he walks with it, no faster.
    pub(crate) carry: bool,
    /// Harness: how far his body went into vehicles the last time he got in and out
    /// (`doors::Through`).
    pub(crate) through: doors::Through,
}

/// PLAY-AS HOOK: what is kept of Ladjo while the player is somebody else, and given back to him
/// when he is Ladjo again: where he was, his health, his money, his guns, the police's
/// interest in him. (Whoever he plays begins with none of it: no money, no guns, no heat.)
pub(crate) struct Kept {
    at: (f32, f32, f32, f32),
    hp: f32,
    armor: f32,
    pub(crate) cash: i64,
    weapon: usize,
    ammo: [i32; 4],
    heat: Heat,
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

impl Sim {
    /// PLAY-AS HOOK: the player becomes somebody else (`Some(who)`, one of the story's people
    /// with a model of their own) or Ladjo again (`None`), with the same controls, HUD and camera. Ladjo's own state
    /// is kept (`Kept`) the first time he is left and given back, where he was, when he is
    /// played again. Out of any vehicle either way. (The story's director does this under a dip
    /// to black: `play` in a scene.)
    pub fn play_as(&mut self, look: Option<CastId>) {
        if look == self.player.look {
            return;
        }
        if let Some(i) = self.player_car() {
            if self.cars[i].driver == Driver::Player {
                self.cars[i].driver = Driver::None;
            }
            self.cars[i].hb = true;
        }
        let p = &mut self.player;
        p.car = None;
        p.rag = None;
        p.board = None;
        p.dead = false;
        p.speed = 0.0;
        p.aim_t = 0.0;
        p.perf = Default::default();
        match (p.look.is_none(), look) {
            // Ladjo leaves: his things are put by
            (true, Some(_)) => {
                self.kept = Some(Box::new(Kept { at: (p.x, p.z, p.y, p.heading), hp: p.hp, armor: p.armor, cash: p.cash, weapon: p.weapon, ammo: p.ammo, heat: std::mem::take(&mut self.heat) }));
                p.hp = 100.0;
                p.armor = 0.0;
                p.cash = 0;
                p.weapon = 0;
                p.ammo = [-1, 0, 0, 0];
            }
            // back to him: as he was, where he was
            (false, None) => {
                if let Some(k) = self.kept.take() {
                    (p.x, p.z, p.y, p.heading) = k.at;
                    p.hp = k.hp;
                    p.armor = k.armor;
                    p.cash = k.cash;
                    p.weapon = k.weapon;
                    p.ammo = k.ammo;
                    self.heat = k.heat;
                    self.world.ensure(p.x, p.z, 10_000);
                    self.absorb_fresh_cells();
                } else {
                    self.heat = Heat::default();
                }
            }
            // one somebody else to another: only the look changes
            _ => {}
        }
        self.player.look = look;
    }

    /// The people, living and on their feet, who stand inside a wall, a shed or a house
    /// (`world::inside_solid`): the snapshot's `humans_in_walls` counts them, `in_wall` names
    /// the first (`who`, where).
    pub(crate) fn in_walls(&self) -> impl Iterator<Item = &Human> {
        self.humans.iter().filter(|h| !h.dead && h.rag.is_none() && self.world.inside_solid(h.x, h.z, 0.05))
    }

    /// Who somebody is, for a diagnosis: a story actor by their cast name, one of the people at
    /// a place by what they do there, else a passer-by, a cop or the armed police; with their id.
    pub(crate) fn who(&self, h: &Human) -> String {
        let what = if h.actor {
            match h.look.cast() {
                Some(c) => format!("cast:{}", c.name()),
                None => "cast:extra".to_string(),
            }
        } else if let Some(st) = self.crowd.stay(h.id) {
            format!("stay:{:?}", st.spot.act)
        } else {
            match h.kind {
                HKind::Ped => "ped",
                HKind::Cop => "cop",
                HKind::Swat => "swat",
            }
            .to_string()
        };
        format!("{what}#{}", h.id)
    }

    pub fn spawn_human(&mut self, kind: HKind, x: f32, z: f32) -> usize {
        let id = self.id();
        // (their dice are their own: what came before does not change them)
        let mut r = self.rngs.key(id, 0.0, 0x5ba7);
        // (never with the named-cast bit: half the town walked about as the story's people, a
        // constable among them by the trap burning in 05)
        let look = kind.wear(r.0 & !crate::look::CAST_BIT);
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
            heading: r.range(-PI, PI),
            phase: r.range(0.0, 6.0),
            fire_cd: r.range(0.3, 1.2),
            jx: r.range(-0.9, 0.9),
            jz: r.range(-0.9, 0.9),
            tx: x,
            tz: z,
            lx: x,
            lz: z,
            // (on the floor there from the start: on the pier's deck, not under it)
            y: footing::at(x, z, Asker::Walker, Hint::NONE).y,
            ..Default::default()
        };
        self.humans.push(h);
        self.humans.len() - 1
    }

    pub(super) fn spawn_ped(&mut self, initial: bool) -> bool {
        self.spawn_ped_graph(initial)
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
        // (his own cob takes a fright as long as how he is kept says: `TrapFeel::startle`)
        let startle = self.trap_feel().startle;
        for c in self.cars.iter_mut() {
            if (c.x - x).abs() < r && (c.z - z).abs() < r {
                if let Some(ai) = c.ai.as_mut() {
                    if !ai.chase {
                        ai.panic = 6.0;
                    }
                }
                // gunfire and bangs close by: a horse in harness takes fright and runs
                if c.is_trap() && !c.broken() && (c.x - x).hypot(c.z - z) < r * 0.6 {
                    c.bolt = c.bolt.max(3.0 * if c.driver == Driver::Player { startle } else { 1.0 });
                }
            }
        }
    }

    /// What he is on, and how (`Mount`). Asked of the simulation, not of `Player`, because the
    /// answer is not his alone: it takes the vehicle (who drives it, what kind it is), the ride
    /// along (`ride.rs`) and the story's driver (`driven.rs`).
    pub fn mount(&self) -> Mount {
        let Some(id) = self.player.car else {
            return self.player.board.as_ref().map_or(Mount::Foot, |b| Mount::Mounting(b.car));
        };
        match self.cars.iter().find(|c| c.id == id) {
            Some(c) if c.guest.is_some() => Mount::Riding(id),
            Some(c) if c.driven.is_some() => Mount::Driven(id),
            Some(c) if c.driver == Driver::Player && c.is_moto() => Mount::Astride(id),
            Some(c) if c.driver == Driver::Player => Mount::Driving(id),
            _ => Mount::Aboard(id),
        }
    }

    /// F on foot: start getting into the nearest vehicle (see `update_board`).
    pub(super) fn try_enter(&mut self) {
        let (px, pz) = (self.player.x, self.player.z);
        let mut best = None;
        let mut bd = 4.4f32;
        // (the vehicle a job wants him in counts a step and a half nearer: by the chored trap
        // with a bike left lying beside it, F takes the trap)
        let wanted = (self.systems.sought)(self);
        for (i, c) in self.cars.iter().enumerate() {
            if c.wreck || c.burn >= 0.0 || c.held || c.unhitched {
                continue;
            }
            let d = (c.x - px).hypot(c.z - pz) - if Some(c.id) == wanted { 1.5 } else { 0.0 };
            if d < bd {
                bd = d;
                best = Some(i);
            }
        }
        // SCOOTER HOOK: an old lad on his mobility scooter, nearer than any vehicle: tipped off
        // it, and it is the one taken, as a car is from its driver (`sim/scooter.rs`)
        if let Some(i) = self.tip_off_near(px, pz, bd) {
            best = Some(i);
        }
        let Some(i) = best else { return };
        // a trap somebody is driving is not his to take: he asks to get up beside them
        let ride = self.cars[i].gives_rides();
        let cop = self.cars[i].kind.is_cop();
        if self.cars[i].driver == Driver::Ai && !ride {
            self.bail_out(i, true);
            if !cop {
                self.crime(10.0, 1);
            }
        }
        // a police car is the police's with nobody in it too (its officers out on foot, parked
        // on the verge): taking it is as taking it from them, and it is missed and called in at
        // once, so the cars sent find him though nobody is by him to see him go
        if cop && !ride {
            self.crime(25.0, 2);
            self.reported(REPORTED_CAR);
        }
        if !ride {
            let c = &mut self.cars[i];
            c.ai = None;
            c.hb = true;
            c.throttle = 0.0;
            c.pristine = false;
        }
        let (kind, id) = (self.cars[i].kind, self.cars[i].id);
        let (r0, f0) = self.cars[i].to_local(px, pz);
        // a bike is got on its own ways (`How::Bike`: `sim/moto/mount.rs`)
        if kind == CarKind::Moto && !ride {
            self.through_from(i);
            moto::board_on(self, i, r0, f0);
            return;
        }
        // (FARM HOOK: the tractor and the quad are climbed onto as the trap is, from either side)
        let trap = kind.climbed();
        let (side, path, n, len) = if crate::compare::on(crate::compare::Rule::Doors) {
            // round it to the nearer door or step, clear of it and of what is beside it
            // (`sim/doors.rs`): up beside a driver the nearside step; the bus by its one door
            self.way_to_door(i, (r0, f0), if ride { &[-1.0] } else { doors::sides(kind) })
        } else {
            self.way_to_door_was(i, kind, ride, trap, (r0, f0))
        };
        // (up beside a driver: he goes round to the nearside step while the driver pulls up,
        // climbs up and sits beside them; not with the police after him: nobody stops for that)
        if ride && self.heat.level > 0 {
            self.fx.push(Fx::Toast("NOBODY STOPS FOR YOU WITH THE MUSKRA'S ABOUT".into()));
            return;
        }
        self.through_from(i);
        self.player.board = Some(Board { car: id, leaving: false, t: 0.0, total: 0.0, path, n, len, side, how: if ride { How::Beside } else if trap { How::Step } else { How::Door }, latch: false, spin: 0.0 });
        self.player.kx = 0.0;
        self.player.kz = 0.0;
    }

    /// The walk to a door as it was before `Rule::Doors`: the side, the way in the vehicle's
    /// frame, how many points and its length.
    fn way_to_door_was(&self, i: usize, kind: CarKind, ride: bool, trap: bool, (r0, f0): (f32, f32)) -> (f32, [(f32, f32); 4], usize, f32) {
        let sp = kind.spec();
        // The driver's door is on the right; the trap has a step either side. If the door is
        // against a wall he goes in from the other side and slides across. (Up beside a driver
        // it is the nearside step, whichever side he is on.)
        let mut side = if ride || (trap && r0 < 0.0) { -1.0 } else { 1.0 };
        for _ in 0..if ride { 0 } else { 2 } {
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
            if r0 * side < 0.0 {
                if f0.abs() < end - 0.1 {
                    // beside it on the wrong side: round the nearer end
                    path[n] = (-side * clear, e * end);
                    n += 1;
                }
                path[n] = (side * clear, e * end);
            } else if f0.abs() < sp.len / 2.0 {
                // on the right side but in close (between a trap's wheel and its shafts, or
                // tight to a door): out to the line of the door first, then along it, so he
                // never cuts through a wheel, a shaft or the horse
                path[n] = (side * clear, f0);
            } else {
                // off an end on the right side (behind the tailboard, before the horse's head):
                // out round the corner, then along the side
                path[n] = (side * clear, e * end);
            }
            n += 1;
        }
        path[n] = door;
        n += 1;
        let len = (1..n).map(|k| (path[k].0 - path[k - 1].0).hypot(path[k].1 - path[k - 1].1)).sum();
        (side, path, n, len)
    }

    /// The player is in the seat: the vehicle is his.
    pub(crate) fn seat_player(&mut self, i: usize) {
        let c = &mut self.cars[i];
        c.driver = Driver::Player;
        c.ai = None;
        c.hb = false;
        c.pristine = false;
        // (a bike down on its side is picked up)
        c.down = 0.0;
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
        if crate::compare::on(crate::compare::Rule::Doors) {
            // (a wall or another vehicle: `sim/doors.rs`)
            side = self.side_out(i);
            let d = door_local(kind, side);
            let (mut wx, mut wz) = self.cars[i].local(d.0 + side * 0.25, d.1);
            self.world.collide_circle(&mut wx, &mut wz, 0.4);
            spot = (wx, wz);
        } else {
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
        }
        self.player.through.out = 0.0;
        self.player.car = None;
        self.player.heading = h;
        if sp > 4.0 {
            self.player.x = spot.0;
            self.player.z = spot.1;
            self.player.kx = vx * 0.6;
            self.player.kz = vz * 0.6;
            self.player.through.out = self.through_now(i, door_local(kind, side)).0;
            self.fx.push(Fx::Sound { name: "door", vol: 0.8 });
            if sp > 12.0 {
                self.hurt_player((sp - 10.0) * 1.2);
            }
            return;
        }
        // off a bike with a leg over, or a hop (`How::Bike`: `sim/moto/mount.rs`)
        if kind == CarKind::Moto {
            moto::board_off(self, i, sp);
            return;
        }
        let seat = seat_local(kind);
        let door = door_local(kind, side);
        let mut path = [(seat.0, seat.1); 4];
        path[1] = (door.0 + side * 0.12, door.1);
        let len = (path[1].0 - path[0].0).hypot(path[1].1 - path[0].1);
        let trap = kind.climbed();
        self.player.board = Some(Board { car: id, leaving: true, t: 0.0, total: 0.0, path, n: 2, len, side, how: if trap { How::Step } else { How::Door }, latch: false, spin: 0.0 });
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
    pub(super) fn update_board(&mut self, dt: f32) {
        let Some(mut b) = self.player.board.take() else { return };
        let Some(i) = self.car_index(b.car) else { return };
        // (climbing up beside a driver wants the driver there; anything else an empty seat)
        let want = if b.how == How::Beside { Driver::Ai } else { Driver::None };
        if self.cars[i].wreck || self.cars[i].burn >= 0.0 || (!b.leaving && self.cars[i].driver != want) {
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
            let doors = crate::compare::on(crate::compare::Rule::Doors) && b.how.bike().is_none();
            // (with the rule, out of its way if it comes at him: `sim/doors.rs`)
            if doors {
                self.out_of_its_way(i);
            }
            let (r, f) = self.cars[i].to_local(self.player.x, self.player.z);
            let old = b.path[0];
            b.path[0] = (r, f);
            b.len += (b.path[1].0 - r).hypot(b.path[1].1 - f) - (b.path[1].0 - old.0).hypot(b.path[1].1 - old.1);
            // (and the way round from where he is now to the same door, when the one he had
            // would go through it)
            if doors && !self.way_holds(i, &b.path, b.n) {
                (_, b.path, b.n, b.len) = self.way_to_door(i, (r, f), &[b.side]);
            }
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
                // (hopped off a rolling bike, he carries on a step or two)
                let (kx, kz) = if b.how == How::Bike(moto::Way::Hop) { (self.cars[i].vx * 0.6, self.cars[i].vz * 0.6) } else { (0.0, 0.0) };
                let p = &mut self.player;
                p.x = x;
                p.z = z;
                p.kx = kx;
                p.kz = kz;
                p.speed = 0.0;
                self.world.collide_circle(&mut self.player.x, &mut self.player.z, 0.38);
                let (out, by) = self.through_now(i, b.path[1]);
                let t = &mut self.player.through;
                (t.out, t.by) = (t.out.max(out), t.by.max(by));
            } else if b.how == How::Beside {
                self.tell(Event::SatBeside(i));
            } else {
                self.seat_player(i);
            }
            return;
        }
        let (stage, k) = b.stage();
        let ease = k * k * (3.0 - 2.0 * k);
        let seat = if b.how == How::Beside { passenger_local(kind) } else { seat_local(kind) };
        // heading that looks across the vehicle from the door
        let facing = ch + b.side * PI / 2.0;
        // (on or off a bike, past the walk round to it, his hips where `sim/moto/mount.rs` says)
        let moto = b.how.bike().filter(|_| stage != BoardStage::Approach).map(|m| moto::board_step(self, i, &mut b, m, dt));
        // (the rule `boardease`, by a car's door: the run round eased at both ends and round its
        // corners, his turns on a spring; off, as before)
        let eased = b.how == How::Door && crate::compare::on(crate::compare::Rule::Boardease);
        // where he faces at the handle
        let at_handle = if b.how.climbed() { ch + b.side * 0.9 } else { facing - b.side * 0.5 };
        let (local, heading, speed) = if let Some((at, h)) = moto { (at, h, 0.0) } else {
            // where he is, which way he turns and how quickly (rad/s), how fast he goes
            let (local, to, rate, speed) = match stage {
                BoardStage::Approach if eased => {
                    let (d, v) = b.run_at(k);
                    let (pt, dir) = b.along_round(b.len * d);
                    let (sh, c2) = (ch.sin(), ch.cos());
                    let (wx, wz) = (dir.1 * sh - dir.0 * c2, dir.1 * c2 + dir.0 * sh);
                    // (turning to the handle as he pulls up)
                    let r = b.ramps().1;
                    let to = lerp_angle(wx.atan2(wz), at_handle, smooth01((k - (1.0 - r)) / r));
                    (pt, to, 14.0, v * b.len / b.walk_t())
                }
                BoardStage::Approach => {
                    let (pt, dir) = b.along(b.len * k);
                    // direction of travel in the world
                    let (sh, c2) = (ch.sin(), ch.cos());
                    let (wx, wz) = (dir.1 * sh - dir.0 * c2, dir.1 * c2 + dir.0 * sh);
                    (pt, wx.atan2(wz), 14.0, BOARD_RUN.min(b.len / b.walk_t()))
                }
                BoardStage::Reach => {
                    if !b.latch {
                        b.latch = true;
                        self.fx.push(Fx::Sound { name: if b.how.climbed() { "creak" } else { "latch" }, vol: 0.6 });
                    }
                    (b.path[b.n - 1], at_handle, 16.0, 0.0)
                }
                BoardStage::In => {
                    let d = b.path[b.n - 1];
                    // sideways first, then settle; a trap is climbed: up at the step, then across
                    let kx = if b.how.climbed() { smooth01((k - 0.4) / 0.6) } else { ease };
                    // (eased: round to the front as he goes across, not all at once at the door)
                    let to = if eased { lerp_angle(at_handle, ch, smooth01(k / 0.6)) } else { ch };
                    ((d.0 + (seat.0 - d.0) * kx, d.1 + (seat.1 - d.1) * kx), to, if b.how.climbed() { 5.0 } else { 9.0 }, 0.0)
                }
                BoardStage::Out => {
                    let d = b.path[1];
                    let kx = if b.how.climbed() { smooth01(k / 0.6) } else { ease };
                    ((seat.0 + (d.0 - seat.0) * kx, seat.1 + (d.1 - seat.1) * kx), ch - b.side * 0.5, 6.0, 0.0)
                }
                BoardStage::Clear => {
                    if !b.latch {
                        b.latch = true;
                        if !b.how.climbed() {
                            self.fx.push(Fx::Sound { name: "door", vol: 0.8 });
                        }
                    }
                    (b.path[1], ch - b.side * 0.25, 8.0, 0.0)
                }
            };
            let h = self.player.heading;
            let heading = if eased { b.turn(h, to, BOARD_SPIN, dt) } else { lerp_angle(h, to, rate * dt) };
            // (sat, he faces the way the seat does: what the spring has still to turn is taken
            // up over the second half of the way across, not left to the frame he sits)
            let heading = if eased && stage == BoardStage::In { lerp_angle(heading, ch, smooth01((k - 0.5) / 0.5)) } else { heading };
            (local, heading, speed)
        };
        let (x, z) = self.cars[i].local(local.0, local.1);
        // (beside the vehicle on its own level: up on a bridge's deck he gets out onto the deck,
        // not onto the road 6.6 m under it)
        let level = self.cars[i].upper.into();
        let p = &mut self.player;
        p.vx = (x - p.x) / dt.max(1e-4);
        p.vz = (z - p.z) / dt.max(1e-4);
        p.x = x;
        p.z = z;
        p.y = footing::at(x, z, Asker::Walker, Hint::on(level)).y;
        p.vy = 0.0;
        p.heading = heading;
        p.speed = speed;
        p.phase += speed * dt * gait_rate(speed);
        // (the measure: into it on the walk to the door, into it or anything else; and where
        // he stands getting out, once he is out of the seat)
        let (into, by) = self.through_now(i, if b.leaving { b.path[1] } else { b.path[b.n - 1] });
        let t = &mut self.player.through;
        match stage {
            BoardStage::Approach => (t.walk, t.by) = (t.walk.max(into - t.from.0), t.by.max(by - t.from.1)),
            // (off a bike he stands to it, holding it, as `sim/moto/mount.rs` has him)
            BoardStage::Clear if b.how.bike().is_none() => (t.out, t.by) = (t.out.max(into), t.by.max(by)),
            _ => {}
        }
        self.player.board = Some(b);
    }

    /// For the renderer: how the player is getting in or out right now.
    pub fn board_view(&self) -> Option<BoardView> {
        let b = self.player.board.as_ref()?;
        let c = self.cars.iter().find(|c| c.id == b.car)?;
        let (stage, k) = b.stage();
        Some(BoardView { car: b.car, stage, k, trap: b.how.climbed(), side: b.side, seat_y: seat_local(c.kind).2, moto: b.how.bike().map(|m| (m, b.mount_u(m))), leaving: b.leaving })
    }

    /// How far a vehicle's driver's door stands open, 0..1 (for models that have a door to swing).
    pub fn door_open(&self, car: u32) -> f32 {
        match self.player.board.as_ref() {
            Some(b) if b.car == car && !b.how.climbed() => match b.stage() {
                (BoardStage::Approach, _) => 0.0,
                (BoardStage::Reach, k) => smooth01(k),
                (BoardStage::In, k) => 1.0 - smooth01((k - 0.75) / 0.25),
                (BoardStage::Out, k) => smooth01(k / 0.3),
                (BoardStage::Clear, k) => 1.0 - smooth01(k),
            },
            _ => 0.0,
        }
    }

    pub(super) fn update_player(&mut self, inp: &Input, dt: f32) {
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
        let fists = self.systems.fight.hands(self, inp, dt);
        if self.player.rag.is_some() {
            self.player.fire_latch = inp.fire;
            self.player.board = None;
            return;
        }
        if self.player.board.is_some() {
            // F again while getting in: think better of it
            // (on a bike, only before he is off the ground)
            if inp.use_pressed && self.player.board.as_ref().map_or(false, |b| !b.leaving && (b.how.bike().is_none() || b.stage().0 != BoardStage::In)) {
                self.player.board = None;
                self.player.speed = 0.0;
            } else {
                self.update_board(dt);
            }
            self.player.fire_latch = inp.fire;
            return;
        }
        match self.mount() {
            // up beside somebody else driving a trap: F gets him down, nothing else is his
            Mount::Riding(_) => {
                if inp.use_pressed {
                    self.tell(Event::GuestUse);
                }
                self.player.fire_latch = inp.fire;
                return;
            }
            // DRIVEN HOOK: somebody else has the wheel: his hands are in his lap
            Mount::Driven(_) => {
                self.player.fire_latch = inp.fire;
                return;
            }
            _ => {}
        }
        if inp.use_pressed {
            if self.player.car.is_some() {
                self.exit_car();
            } else if self.use_taken() {
                // (F at a fair-fight venue, a shop door, or something of the warehouse's:
                // whoever was listed for the use key, `Systems::uses`)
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
            let rate = c.kind.steer_rate();
            c.steer += (target - c.steer).clamp(-rate * dt, rate * dt);
            c.hb = inp.jump;
            c.push = inp.sprint;
            c.pace = 0.0;
            return;
        }
        // MOVES HOOK: on foot he walks, sprints, jumps and rolls in sim/moves.rs
        self.foot(inp, dt);
    }

    pub(crate) fn move_human(world: &World, h: &mut Human, vx: f32, vz: f32, dt: f32) {
        let was = (h.x, h.z, h.heading);
        h.x += (vx + h.kx) * dt;
        h.z += (vz + h.kz) * dt;
        let k = (-3.0 * dt).exp();
        h.kx *= k;
        h.kz *= k;
        let sp = vx.hypot(vz);
        if sp > 0.2 {
            h.heading = lerp_angle(h.heading, vx.atan2(vz), 12.0 * dt);
            h.phase += sp * dt * gait_rate(sp);
        }
        h.speed = sp;
        world.collide_circle(&mut h.x, &mut h.z, 0.35);
        // CARRY HOOK: the pram (or the trolley, or the shopping) is kept out of walls too
        Self::gear_vs_world(world, h);
        // (and where she cannot be put with it clear, in a corner, turning, she stays where she
        // was: a mum frightened by a car brushing past ran with the pram into a wall at 6.6 m/s,
        // her turn swinging it in where the push out of one wall put it into the other)
        if crate::sim::gear_at(h.look, h.x, h.z, h.heading).is_some_and(|c| c.discs().iter().any(|d| world.inside_solid(d.0, d.1, 0.05))) {
            (h.x, h.z, h.heading) = was;
        }
        h.x = h.x.min(footing::east_limit(h.x, h.z, 16.0));
        let gy = footing::at(h.x, h.z, Asker::Walker, Hint::at(h.y)).y;
        h.vy -= 18.0 * dt;
        h.y += h.vy * dt;
        if h.y < gy {
            h.y = gy;
            h.vy = 0.0;
        }
    }

    pub(super) fn next_target(rng: &mut Rng, h: &mut Human) {
        if h.beach {
            h.tx = rng.range(172.0, 254.0);
            h.tz = h.z + rng.range(-40.0, 40.0);
            return;
        }
        graph::next_target(rng, h)
    }

    pub(super) fn ped_update(&mut self, h: &mut Human, dt: f32) {
        if self.crowd.stay(h.id).is_some() && h.panic <= 0.0 {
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
                h.turn = self.rngs.key(h.id, self.time, 0x7a2e).sign();
                h.turn_t = 1.2;
            }
            if h.turn_t > 0.0 {
                let (ox, oz) = (dx, dz);
                dx = -oz * h.turn;
                dz = ox * h.turn;
            }
            // (an old lad on his scooter gets away no faster than it goes: `sim/scooter.rs`)
            let run = if scooter::rides(h.look) { scooter::flee(h.look) } else { 6.6 };
            Self::move_human(&self.world, h, dx * run, dz * run, dt);
            if h.panic <= 0.0 {
                h.node = None;
                Self::next_target(&mut self.rngs.key(h.id, self.time, 0x91e7), h);
            }
        } else {
            let (dx, dz) = (h.tx - h.x, h.tz - h.z);
            let d = dx.hypot(dz);
            if d < 1.0 || stuck || (h.tx == h.x && h.tz == h.z) {
                Self::next_target(&mut self.rngs.key(h.id, self.time, 0x91e7), h);
                Self::move_human(&self.world, h, 0.0, 0.0, dt);
            } else {
                // (an old lad on his scooter at its pace, his own: `scooter::pace`)
                let sp = if scooter::rides(h.look) { scooter::pace(h.look) } else { (1.5 + (h.id % 5) as f32 * 0.12) * h.look.pace() };
                let (ux, uz) = Self::steer_clear(&self.world, h, dx / d, dz / d, dt);
                // CARRY HOOK: with a pram, slow for whoever is in its way, stop, steer round
                let (ux, uz, k) = self.give_way(h, ux, uz, dt, true);
                Self::move_human(&self.world, h, ux * sp * k, uz * sp * k, dt);
            }
        }
    }

    /// A walker's way round what stands in it: a feeler a stride ahead along the way to their
    /// target; if it would touch a wall, a shed or a house they bear off to one side (the side
    /// they chose the last time, for a while, so that they follow the wall round rather than
    /// dither at it), as little as clears it, up to walking back the way they came. Returns the
    /// direction to walk in (a unit vector).
    pub(crate) fn steer_clear(world: &World, h: &mut Human, ux: f32, uz: f32, dt: f32) -> (f32, f32) {
        const AHEAD: f32 = 0.9;
        const R: f32 = 0.38;
        h.turn_t -= dt;
        let free = |a: f32| {
            let (s, c) = a.sin_cos();
            let (vx, vz) = (ux * c - uz * s, ux * s + uz * c);
            // CARRY HOOK: and room for the pram (or the trolley) that way, half a stride on
            let gear = carry::gear_at(h.look, h.x + vx * AHEAD * 0.5, h.z + vz * AHEAD * 0.5, vx.atan2(vz)).map_or(true, |g| g.discs().iter().all(|d| !world.blocked(d.0, d.1, g.r * 0.9)));
            (gear && !world.blocked(h.x + vx * AHEAD, h.z + vz * AHEAD, R) && !world.blocked(h.x + vx * AHEAD * 0.5, h.z + vz * AHEAD * 0.5, R)).then_some((vx, vz))
        };
        if let Some(v) = free(0.0) {
            return v;
        }
        if h.turn_t <= 0.0 || h.turn == 0.0 {
            // (their own habit, not a draw from the game's random numbers: the rest of the
            // town's draws stay as they were whether or not somebody meets a wall)
            h.turn = if h.id % 2 == 0 { 1.0 } else { -1.0 };
        }
        h.turn_t = 1.5;
        // their side first all the way round (so they follow the wall and do not dither at it),
        // the other only if theirs is shut
        for side in [h.turn, -h.turn] {
            for k in 1..=6 {
                if let Some(v) = free(k as f32 * 0.5 * side) {
                    h.turn = side;
                    return v;
                }
            }
        }
        (ux, uz)
    }

    pub(super) fn humans_vs_cars(&mut self) {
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
                            // CARRY HOOK: not out of the vehicle into a wall, nor the pram
                            Self::out_of_walls(&self.world, h);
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
                            self.hurt_human(hi, (relv - 3.0) * 7.0, by_player, vx * 0.9 + nx * 3.0, vz * 0.9 + nz * 3.0, Harm::Motor);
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
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sim with nobody else about, the player at a point, the cells round it built.
    fn alone(x: f32, z: f32) -> Sim {
        let mut s = Sim::new(7);
        s.player.x = x;
        s.player.z = z;
        s.player.y = ground_y(x, z);
        s.world.ensure(x, z, 10_000);
        s.absorb_fresh_cells();
        s.cars.clear();
        s.humans.clear();
        s.props.clear();
        s
    }

    /// Somebody stood just inside the nose of `car` (its front circle), struck by it once at
    /// `speed` m/s along its heading (0: +z): the sim after.
    fn run_down(x: f32, z: f32, kind: CarKind, driver: Driver, who: HKind, speed: f32, stood_down: bool) -> Sim {
        let mut s = alone(x, z);
        s.asked.stand_down = stood_down;
        let car = s.spawn_car(kind, x, z, 0.0, 0);
        let i = s.car_index(car).unwrap();
        if driver == Driver::Player {
            s.seat_player(i);
        } else {
            s.cars[i].driver = driver;
        }
        s.cars[i].vz = speed;
        let (off, rad) = (s.cars[i].off, s.cars[i].rad);
        s.spawn_human(who, x, z + off + rad * 0.5);
        s.humans_vs_cars();
        s
    }

    /// Running somebody down in anything he drives is a crime the police come to and know
    /// where to find him for (`Sim::reported`), sized by the harm: knocked down, heat 1; killed,
    /// heat 2; an officer killed, heat 3. And it pays him nothing: no cash
    /// dropped by the dead, nothing for an officer. Stood down for a scene's beats, nothing is
    /// raised; a car nobody is driving is not his crime.
    #[test]
    fn running_somebody_down_brings_the_police_and_pays_him_nothing() {
        let (x, z) = open_spot();
        let kinds = [CarKind::Sedan, CarKind::Police, CarKind::Pickup, CarKind::Trap, CarKind::Moto, CarKind::Tractor, CarKind::Quad, CarKind::Dumper, CarKind::Horsebox];
        for kind in kinds {
            for (speed, killed, level, told) in [(7.0, false, 1, REPORTED_HURT), (12.0, true, 2, REPORTED_KILLED)] {
                let s = run_down(x, z, kind, Driver::Player, HKind::Ped, speed, false);
                let what = format!("{kind:?} at {speed} m/s");
                assert_eq!(s.humans[0].dead, killed, "{what}: killed");
                assert!(s.humans[0].hp < 40.0, "{what}: not struck");
                assert_eq!(s.heat.level, level, "{what}: heat");
                assert!(s.heat.told >= told, "{what}: the police know where he is for {} s", s.heat.told);
                assert_eq!(s.player.cash, 0, "{what}: cash");
                assert!(s.pickups.iter().all(|p| p.kind != PickKind::Cash), "{what}: cash dropped");
            }
        }
        // an officer killed: heat 3 and nothing paid
        let s = run_down(x, z, CarKind::Sedan, Driver::Player, HKind::Cop, 20.0, false);
        assert!(s.humans[0].dead);
        assert_eq!((s.heat.level, s.player.cash), (3, 0));
        // stood down for a scene: nothing raised, nothing reported
        let s = run_down(x, z, CarKind::Sedan, Driver::Player, HKind::Ped, 12.0, true);
        assert!(s.humans[0].dead);
        assert_eq!((s.heat.level, s.heat.told), (0, 0.0));
        // somebody else's driving: not his crime, and nothing on the ground for him either
        let s = run_down(x, z, CarKind::Sedan, Driver::Ai, HKind::Ped, 12.0, false);
        assert!(s.humans[0].dead);
        assert_eq!((s.heat.level, s.heat.told), (0, 0.0));
        assert!(s.pickups.iter().all(|p| p.kind != PickKind::Cash));
    }

    /// An open, nearly flat spot near the start: nothing solid within 14 m.
    fn open_spot() -> (f32, f32) {
        let s = alone(-72.7, 16.0);
        for r in 0..900 {
            let (x, z) = (-130.0 + (r % 30) as f32 * 4.0, -50.0 + (r / 30) as f32 * 4.0);
            let flat = (0..8).all(|k| {
                let a = k as f32 * PI / 4.0;
                (ground_y(x + a.sin() * 12.0, z + a.cos() * 12.0) - ground_y(x, z)).abs() < 0.4
            });
            if flat && !s.world.blocked(x, z, 14.0) {
                return (x, z);
            }
        }
        panic!("no open spot");
    }

    /// Every solid box of every loaded cell, whichever cell keeps it: is the point inside one?
    fn in_any(s: &Sim, x: f32, z: f32) -> bool {
        s.world.cells.values().any(|c| {
            c.colliders.iter().any(|o| x > o.min_x && x < o.max_x && z > o.min_z && z < o.max_z && o.h > ground_y(x, z) + 0.3)
                || c.obbs.iter().any(|o| {
                    let (dx, dz) = (x - o.cx, z - o.cz);
                    let (lx, lz) = (dx * o.ax + dz * o.az, -dx * o.az + dz * o.ax);
                    lx.abs() < o.hx && lz.abs() < o.hz && o.h > ground_y(x, z) + 0.3
                })
        })
    }

    /// One walker on their way from `from` to `to`, left to it for `secs`: whether they got
    /// there, and whether they were ever found inside something solid.
    fn walk(s: &mut Sim, from: (f32, f32), to: (f32, f32), secs: f32) -> (bool, bool) {
        s.humans.clear();
        let i = s.spawn_human(HKind::Ped, from.0, from.1);
        let id = s.humans[i].id;
        s.humans[i].node = None;
        let (mut there, mut inside) = (false, false);
        let inp = Input::default();
        for _ in 0..(secs * 30.0) as usize {
            let k = s.humans.iter().position(|h| h.id == id).unwrap();
            if !there {
                s.humans[k].tx = to.0;
                s.humans[k].tz = to.1;
            }
            s.cars.clear();
            s.step(&inp, 1.0 / 30.0);
            s.humans.retain(|h| h.id == id);
            let h = &s.humans[0];
            inside |= in_any(s, h.x, h.z);
            there |= (h.x - to.0).hypot(h.z - to.1) < 1.5;
        }
        (there, inside)
    }

    #[test]
    fn a_walker_sent_across_a_wall_goes_round_it_and_never_stands_in_it() {
        let (x, z) = open_spot();
        let gy = ground_y(x, z);
        let k = cell_of(x, z);
        // a yard wall square across the way, 10 m long: round the end of it
        let mut s = alone(x, z);
        s.world.cells.get_mut(&k).unwrap().colliders.push(Collider { min_x: x - 0.11, max_x: x + 0.11, min_z: z - 5.0, max_z: z + 5.0, h: gy + 1.9, los: true });
        let (there, inside) = walk(&mut s, (x - 4.0, z + 0.3), (x + 4.0, z - 0.2), 40.0);
        assert!(!inside, "the walker went into the wall");
        assert!(there, "the walker never got round the wall");
        // a shed at an angle (a house along a curving street is one of these)
        let mut s = alone(x, z);
        let (ax, az) = (0.6f32.cos(), 0.6f32.sin());
        s.world.cells.get_mut(&k).unwrap().obbs.push(Obb { cx: x, cz: z, ax, az, hx: 3.0, hz: 2.0, h: gy + 2.4, los: true });
        let (there, inside) = walk(&mut s, (x - 6.0, z + 0.5), (x + 6.0, z - 0.5), 40.0);
        assert!(!inside, "the walker went into the shed");
        assert!(there, "the walker never got round the shed");
    }

    #[test]
    fn a_wall_that_reaches_over_the_edge_of_its_tile_is_solid_from_the_next() {
        // a collider belongs to the cell its middle is in; one 12 m long whose middle is 2 m
        // inside a cell reaches 4 m into the next, and stops a walker there all the same
        let (x, z) = open_spot();
        let mut s = alone(x, z);
        let k = cell_of(x, z);
        let edge = crate::grid::road_x(k.0) + crate::grid::CELL;
        let gy = ground_y(edge, z);
        let c = s.world.cells.get_mut(&k).unwrap();
        c.colliders.push(Collider { min_x: edge - 8.0, max_x: edge + 4.0, min_z: z - 0.11, max_z: z + 0.11, h: gy + 1.9, los: true });
        c.measure_spill(k.0, k.1);
        let (mut px, mut pz) = (edge + 3.0, z + 0.2);
        assert!(s.world.collide_circle(&mut px, &mut pz, 0.35).is_some(), "the wall is not there from the next tile");
        assert!(s.world.blocked(edge + 3.0, z + 0.3, 0.38));
    }

    #[test]
    fn nobody_walks_through_the_shop_yards_on_coble_row() {
        // the back yards of the High Street parade along Coble Row, Kiln Garth, where somebody
        // was seen walking through the wall: four minutes of the street's people, and nobody is
        // ever inside a wall, a coal house or a house; and the player, walked at the walls from
        // the pavement, is stopped by them
        let (x, z) = (-847.5, -528.0);
        // the walled yards behind the shops near by: nobody from the street is ever in one
        let yards: Vec<_> = crate::roads::net().plots.iter().filter(|p| p.kind == crate::roads::layout::PlotKind::Shop && p.d > 13.0 && (p.x - x).hypot(p.z - z) < 60.0).copied().collect();
        assert!(yards.len() >= 4, "{} shop yards on Coble Row", yards.len());
        let in_yard = |hx: f32, hz: f32| {
            yards.iter().any(|p| {
                let (ex, ez) = (p.nz, -p.nx);
                let (ox, oz) = (p.x - ex * p.w * 0.5, p.z - ez * p.w * 0.5);
                let (lx, lz) = ((hx - ox) * ex + (hz - oz) * ez, (hx - ox) * p.nx + (hz - oz) * p.nz);
                lx > 0.0 && lx < p.w && lz > 10.0 && lz < p.d - 0.2
            })
        };
        let mut s = alone(x, z);
        // walkers sent from the pavement straight at the yards, to the shops' back doors
        for to in [(-858.0, -529.0), (-856.0, -540.0), (-856.0, -520.0)] {
            let (_, inside) = walk(&mut s, (x, z), to, 20.0);
            assert!(!inside, "a walker sent at the yards went into a wall");
            let h = &s.humans[0];
            assert!(!in_yard(h.x, h.z), "a walker sent at the yards from the street got into one, at {:.1}, {:.1}", h.x, h.z);
        }
        let mut s = alone(x, z);
        let inp = Input::default();
        let mut most = 0;
        for _ in 0..(240 * 30) {
            s.player.x = x;
            s.player.z = z;
            s.step(&inp, 1.0 / 30.0);
            most = most.max(s.humans.len());
            for h in &s.humans {
                if h.dead || h.rag.is_some() || h.actor {
                    continue;
                }
                assert!(!in_any(&s, h.x, h.z), "somebody is inside a wall at {:.2}, {:.2}", h.x, h.z);
                assert!(!in_yard(h.x, h.z), "somebody from the street is in a shop's yard at {:.2}, {:.2}", h.x, h.z);
            }
        }
        assert!(most > 10, "{most} people about");
        for heading in [-PI / 2.0, -PI * 0.75, -PI * 0.25] {
            let mut s = alone(x, z);
            s.cam.yaw = heading;
            s.player.heading = heading;
            let go = Input { fwd: 1.0, ..Default::default() };
            for _ in 0..(6 * 60) {
                s.humans.clear();
                s.step(&go, 1.0 / 60.0);
                assert!(!in_any(&s, s.player.x, s.player.z), "the player walked into a wall at {:.2}, {:.2}", s.player.x, s.player.z);
                assert!(!in_yard(s.player.x, s.player.z) || s.player.y > ground_y(s.player.x, s.player.z) + 1.0, "the player walked into a yard at {:.2}, {:.2}", s.player.x, s.player.z);
            }        }
    }
}
