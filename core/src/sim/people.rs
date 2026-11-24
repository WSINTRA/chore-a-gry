//! The people: the townspeople and the player, getting in and out of a vehicle, walking, the
//! crowd scattering, and people against cars and each other. Moved out of `sim.rs` as it was
//! (AGILE.md 10.1).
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
    pub(crate) trap: bool,
    pub(crate) latch: bool,
}

impl Board {
    pub(super) fn walk_t(&self) -> f32 {
        (self.len / BOARD_RUN).max(0.08)
    }
    pub(super) fn in_t(&self) -> f32 {
        if self.trap { BOARD_IN + 0.3 } else { BOARD_IN }
    }
    pub(super) fn out_t(&self) -> f32 {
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
    pub(crate) id: u32,
    pub(crate) kind: HKind,
    pub(crate) look: u32,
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
    /// STORY HOOK: what their hands are doing, an index into `story::data::GESTURES` (0 none).
    pub(crate) gesture: u8,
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

    /// F on foot: start getting into the nearest vehicle (see `update_board`).
    pub(super) fn try_enter(&mut self) {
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
    pub(super) fn seat_player(&mut self, i: usize) {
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
    pub(super) fn update_board(&mut self, dt: f32) {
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
    pub(super) fn separate_humans(&mut self) {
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
}
