//! A job being done: starting one (from a board or the story) and ending it (paid, lost, failed,
//! cancelled), each frame's tick of its targets and stages, the passenger given a lift, and the
//! job's props, markers and vehicle kept in step with the sim. Moved out of `jobs.rs` as it was
//! (AGILE.md 10.3).
use crate::footing::{self, Asker, Hint};
use super::*;

pub(super) enum Tick {
    Go,
    Done,
    Fail(String),
}

/// How much further off a story's place may be when he pulls up by it in a vehicle, metres.
const STORY_PULL_UP: f32 = 3.0;

/// What the job carries (a passenger, a cob, a load, the stock) the worse for this frame's
/// knocks (`dmg`, `soft`: the share of them the springs let through) and for a chase; says why
/// the job is lost when it has had too much.
fn cargo_wear(job: &mut Job, dmg: f32, soft: f32, heat: u8, dt: f32) -> Option<String> {
    if job.stage >= job.cond_from {
        if let Some(c) = job.cond.as_mut() {
            *c -= dmg * job.cond_rate * soft;
            if heat > 0 {
                *c -= job.heat_drain * dt;
            }
            if *c <= job.cond_min {
                return Some(match job.kind {
                    JobKind::Lift | JobKind::Match => format!("{} got out and walked", job.giver),
                    JobKind::Fair => "No dealer will look at a cob in that state".into(),
                    JobKind::Tarmac | JobKind::Labour => "Half the load is on the road".into(),
                    JobKind::Boot => "The stock is smashed to bits".into(),
                    _ => "You have wrecked it".into(),
                });
            }
        }
    }
    None
}

/// A scrap round: a hard knock, or a chase, shakes a lot off the back of the vehicle.
fn shed_scrap(sim: &mut Sim, job: &mut Job, car_i: Option<usize>, dmg: f32, dt: f32) {
    let heat = sim.heat.level;
    if job.kind == JobKind::Scrap && job.items > 0 {
        // a hard knock, or a chase, shakes a lot off the back
        job.drop_t = if heat >= 2 { job.drop_t + dt } else { 0.0 };
        if dmg >= 9.0 || job.drop_t > 7.0 {
            job.drop_t = 0.0;
            job.items -= 1;
            let fell = job.load.pop().unwrap_or(PropKind::Washer);
            if let Some(i) = car_i {
                let (x, z, h) = (sim.cars[i].x, sim.cars[i].z, sim.cars[i].h);
                let id = sim.id();
                sim.props.push(Prop { id, kind: fell, color: 0, x: x - h.sin() * 3.6, y: footing::at(x, z, Asker::Walker, Hint::NONE).y + 1.0, z: z - h.cos() * 3.6, vy: 2.0, vx: -h.sin() * 3.0, vz: -h.cos() * 3.0, spin: 5.0, state: 1, ..Default::default() });
            }
            sim.show(Fx::Sound { name: "clank", vol: 0.9 });
            sim.toast("A LOT FELL OFF THE BACK");
        }
    }
}

/// The target of the current stage he is at, if any (its index and how long he must stay);
/// whether one is held back until the police have lost him; and whether he has pulled up by
/// whoever wants the lift.
fn stage_reached(sim: &Sim, job: &Job) -> (Option<(usize, f32)>, bool, bool) {
    let heat = sim.heat.level;
    let mut blocked = false;
    let pcar = sim.player.car;
    let dcar = sim.mount().drives();
    let (px, pz) = (sim.player.x, sim.player.z);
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
        let (tx, tz) = sim.target_pos(job, t);
        let d = (tx - px).hypot(tz - pz);
        let ok = match t.mode {
            // (a story's place reached in anything: pulled up by it counts, the vehicle being
            // as long as it is; a sign in a gateway is no nearer than the road)
            Mode::Any if job.kind == JobKind::Story && pcar.is_some() => d < t.r + STORY_PULL_UP,
            Mode::Any => d < t.r,
            Mode::Foot => pcar.is_none() && d < t.r,
            Mode::Drive => dcar.is_some() && (job.car.is_none() || dcar == job.car) && d < t.r && (!t.stop || sim.player.speed < 2.5),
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
    (hit, blocked, pulled_up)
}

/// Leaving a stage with all its targets done: what is said, the next stage and its clock, or
/// the job done.
fn leave_stage(sim: &mut Sim, job: &mut Job) -> Tick {
    match (job.kind, job.stage) {
        (JobKind::Hay, 0) => {
            job.car = sim.player.car;
            if let Some(c) = sim.player_car() {
                sim.cars[c].job = true;
            }
        }
        (JobKind::Lift | JobKind::Match, 0) => sim.toast(format!("{} IS IN", job.giver.to_uppercase())),
        (JobKind::Fair, 0) => sim.toast("WALK ON: W TROTS, SPACE HOLDS HIM TO A WALK"),
        (JobKind::Stall, 0) => sim.toast("YOUR PITCH. STAND TO IT AND THEY WILL COME"),
        (JobKind::Fetch, 0) => sim.toast("GOT IT. NOW TAKE IT HOME"),
        (JobKind::Gry, 0) => sim.toast("THERE'S THE LAD. WALK ON: W TROTS, SPACE HOLDS HIM TO A WALK"),
        _ => {}
    }
    job.stage += 1;
    sim.jobs.track = (0, 0.0);
    if job.stage >= job.stages.len() {
        return Tick::Done;
    }
    if let Some(t) = job.stages[job.stage].timer {
        job.timer = Some(t);
        job.timer_total = t;
    }
    sim.show(Fx::Sound { name: "click", vol: 1.0 });
    Tick::Go
}

impl Sim {
    /// Starts a job. `origin` defaults to where the player stands.
    pub fn job_start(&mut self, kind: JobKind, seed: u32, origin: Option<(f32, f32)>) -> bool {
        let o = origin.unwrap_or((self.player.x, self.player.z));
        let Some(job) = build_job(kind, seed, o, self.tier()) else { return false };
        self.job_begin(job, None);
        true
    }

    pub(super) fn job_begin(&mut self, mut job: Job, board: Option<&Board>) {
        self.job_cancel();
        self.player.cash -= job.stake;
        if job.kind.needs_van() {
            // your own van or 4x4 if it is to hand (or whatever van you are sat in); else a lend of one
            let pid = self.mount().drives();
            let (px, pz) = (self.player.x, self.player.z);
            // (a scrap round off the back of a trap is the old way of doing it; hot tarmac is not)
            let rag_and_bone = job.kind == JobKind::Scrap;
            let mine = self.cars.iter().filter(|c| !c.wreck && c.burn < 0.0 && !c.broken() && (matches!(c.kind, CarKind::Van | CarKind::Jeep) || (rag_and_bone && c.is_trap() && Some(c.id) == pid)) && (Some(c.id) == pid || (c.own > 0 && (c.x - px).hypot(c.z - pz) < 70.0)))
                .min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)))
                .map(|c| c.id);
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
        // LABOUR HOOK (`labour.rs`): one of the building site's dumpers
        if job.kind == JobKind::Labour {
            super::labour::begin(self, &mut job);
        }
        if let Some(t) = job.stages[0].timer {
            job.timer = Some(t);
            job.timer_total = t;
        }
        self.jobs.fresh_start();
        self.show(Fx::Sound { name: "pickup", vol: 1.0 });
        let line = match (job.kind, job.lent) {
            (_, true) => format!("{}: A VAN LENT FOR 30% OF THE TAKE", job.kind.title().to_uppercase()),
            (JobKind::Boot, _) => format!("{}: \u{a3}{} OF STOCK IN THE BACK", job.kind.title().to_uppercase(), job.stake),
            _ => job.title().to_uppercase(),
        };
        // (a story stage's target is not a job taken on: the scene's objective says what it is)
        if job.kind != JobKind::Story {
            self.toast(line);
        }
        self.jobs.take_on(job);
    }

    pub(super) fn job_cleanup(&mut self, job: &Job) {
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
        self.progress.stale();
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

    pub(super) fn job_lost(&mut self, job: Job, why: String) {
        self.job_cleanup(&job);
        // (his name suffers)
        self.progress.rep = (self.progress.rep - 2).max(0);
        self.jobs.lost(job.kind.key(), job.earned);
        let sub = if job.stake > 0 { format!("{} \u{b7} \u{a3}{} of stock gone", why, job.stake) } else { why };
        self.jobs.banner("JOB LOST".into(), sub, false, 6.0);
        self.show(Fx::Sound { name: "evade", vol: 1.0 });
    }

    pub(super) fn job_paid(&mut self, job: Job) {
        if job.kind == JobKind::Story {
            // STORY HOOK: a story stage reached: no pay, no count; the director moves the story on
            self.jobs.last = "done:story".into();
            self.show(Fx::Sound { name: "click", vol: 1.0 });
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
            JobKind::Fetch | JobKind::Gry | JobKind::Fair | JobKind::Labour => (job.pay as f32 * c) as i64,
            JobKind::Hay | JobKind::Story => job.pay,
        };
        if matches!(job.kind, JobKind::Fair | JobKind::Gry) {
            // the dealer takes the cob and the trap, or the cob is home and goes back on his
            // tether: he gets down, and the trap stands where he pulled up until nobody can see
            // it (`job_leave`): nothing vanishes in front of him
            if let Some(id) = job.car {
                if self.player.car == Some(id) {
                    self.exit_car();
                }
                if let Some(c) = self.cars.iter_mut().find(|c| c.id == id) {
                    c.hb = true;
                    c.throttle = 0.0;
                    self.jobs.left.push((id, job.kind == JobKind::Gry));
                }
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
        self.progress.rep += job.rep;
        self.progress.done += 1;
        self.jobs.paid(job.kind.key(), pay + job.earned);
        // (honest work done and paid: whoever keeps count is told)
        self.tell(crate::sim::Event::Paid(job.kind.key()));
        notes.insert(0, format!("{} \u{b7} name +{}", job.kind.title(), job.rep));
        let after = self.tier();
        if after > before {
            notes.push(format!("they have you down as a {} now", TIERS[after].0.to_uppercase()));
        }
        self.jobs.banner(format!("KUSHTI  +\u{a3}{}", pay + job.earned), notes.join(" \u{b7} "), true, 7.0);
        self.show(Fx::Sound { name: "discover", vol: 1.0 });
        self.job_cleanup(&job);
    }

    pub(super) fn target_pos(&self, job: &Job, t: &Target) -> (f32, f32) {
        if t.follow_car || t.mode == Mode::Enter {
            if let Some(i) = job.car.and_then(|id| self.car_index(id)) {
                return (self.cars[i].x, self.cars[i].z);
            }
        }
        (t.x, t.z)
    }

    /// Nearest target of the current stage still to do: (index, x, z, distance).
    pub(super) fn job_nearest(&self, job: &Job) -> Option<(usize, f32, f32, f32)> {
        let st = job.cur()?;
        let (px, pz) = (self.player.x, self.player.z);
        st.targets.iter().enumerate().filter(|(_, t)| !t.done && !(t.act == Act::Bale && job.carrying)).map(|(i, t)| {
            let (x, z) = self.target_pos(job, t);
            (i, x, z, (x - px).hypot(z - pz))
        }).min_by(|a, b| a.3.total_cmp(&b.3))
    }

    pub(super) fn job_tick(&mut self, job: &mut Job, inp: &Input, dt: f32) -> Tick {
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
        // LABOUR HOOK (`labour.rs`): the dumper wrecked with the load on (the rest goes by
        // hand), or its skip tipped with the load aboard
        if let Some(why) = super::labour::tick(self, job) {
            return Tick::Fail(why);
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
        match car_i.or(self.mount().drives().and_then(|id| self.car_index(id))) {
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
        let soft = if self.progress.upgrades & UP_SPRINGS != 0 { 0.5 } else { 1.0 };
        if let Some(why) = cargo_wear(job, dmg, soft, heat, dt) {
            return Tick::Fail(why);
        }
        shed_scrap(self, job, car_i, dmg, dt);

        // targets of the current stage
        let (hit, blocked, pulled_up) = stage_reached(self, job);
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
            return leave_stage(self, job);
        }
        Tick::Go
    }

    /// Moves the passenger: waiting, round the motor to the nearside front door once it has
    /// pulled up, a hand to the door, in and across onto the seat, and from then on sat in it.
    pub(super) fn rider_tick(&mut self, job: &mut Job, pulled_up: bool, dt: f32) {
        let Some(r) = job.rider.as_mut() else { return };
        let Some(i) = self.mount().drives().and_then(|id| self.car_index(id)) else {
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
                    self.show(Fx::Sound { name: if kind == CarKind::Trap { "creak" } else { "latch" }, vol: 0.6 });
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
                    self.show(Fx::Sound { name: "door", vol: 0.8 });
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
            Some(job) => LoadView { car: job.car.or(if job.load.is_empty() { None } else { self.player.car }), load: job.load.clone(), carrying: job.carrying || self.player.carry },
            None => LoadView { carrying: self.player.carry, ..LoadView::default() },
        }
    }

    pub(super) fn target_done(&mut self, job: &mut Job, ti: usize) {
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
                self.show(Fx::Sound { name: "clank", vol: 0.8 });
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
                self.show(Fx::Sound { name: "pickup", vol: 1.0 });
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
                self.show(Fx::Sound { name: "thud", vol: 0.6 });
            }
            Act::Stow => {
                job.carrying = false;
                job.items += 1;
                job.load.push(PropKind::Bale);
                self.show(Fx::Sound { name: "door", vol: 0.8 });
            }
        }
    }

    /// Keeps the job's props, markers and vehicle present in the loaded world.
    pub(super) fn job_sync(&mut self, job: &mut Job) {
        let (px, pz) = (self.player.x, self.player.z);
        for k in 0..job.props.len() {
            let jp = &job.props[k];
            if jp.gone || (jp.id != 0 && self.props.iter().any(|p| p.id == jp.id)) || !self.world.cells.contains_key(&cell_of(jp.x, jp.z)) {
                continue;
            }
            let id = self.id();
            self.props.push(Prop { id, kind: jp.kind, color: jp.color, x: jp.x, y: footing::at(jp.x, jp.z, Asker::Walker, Hint::NONE).y, z: jp.z, yaw: jp.yaw, ..Default::default() });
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
                let h = job.fetch_h.unwrap_or((hash(job.seed as i32, 3, 5) % 628) as f32 / 100.0);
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

    /// What finished jobs gave back goes once it is out of sight (and nobody is sat in it); the
    /// cob is back on his tether (animals.rs) only after that.
    pub(crate) fn job_leave(&mut self) {
        if self.jobs.left.is_empty() {
            return;
        }
        let pcar = self.player.car;
        let board = self.player.board.as_ref().map(|b| b.car);
        let mut left = std::mem::take(&mut self.jobs.left);
        let mut gone = vec![];
        left.retain(|&(id, _)| match self.cars.iter().find(|c| c.id == id) {
            None => false,
            Some(c) if Some(id) == pcar || Some(id) == board || c.driver != Driver::None || self.in_sight(c.x, c.z, 3.0) => true,
            Some(_) => {
                gone.push(id);
                false
            }
        });
        self.jobs.left = left;
        self.cars.retain(|c| !gone.contains(&c.id));
    }

    /// The picture changes (a fade to black, a jump): what jobs left about goes at once.
    pub(crate) fn job_leave_now(&mut self) {
        let pcar = self.player.car;
        let ids: Vec<u32> = std::mem::take(&mut self.jobs.left).into_iter().map(|l| l.0).filter(|id| Some(*id) != pcar).collect();
        self.cars.retain(|c| !ids.contains(&c.id));
    }

    pub fn update_jobs(&mut self, inp: &Input, dt: f32) {
        self.job_leave();
        self.jobs.clocks(dt);
        let cell = cell_of(self.player.x, self.player.z);
        self.jobs.boards_near(cell, self.player.x, self.player.z);
        // (not while a story scene is on: it has work of its own for him)
        if !self.asked.stand_down && self.jobs.hint_due(self.progress.done == 0, dt) {
            self.toast("LOOKING FOR WORK? TRY THE WAGON ON THE GREEN");
        }
        let sync = self.jobs.sync_due(dt);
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
        // a stage on the scene's vehicle with him not on it: first, get up on it (the marker on
        // the trap, not on the far end of the ride: he walks to it)
        if let Some(c) = car.filter(|c| self.player.car != Some(*c)).and_then(|c| self.cars.iter().find(|v| v.id == c)) {
            let get = if c.is_trap() { "Get up on the trap" } else { "Get in the motor" };
            job.stages.push(Stage::new(get, vec![Target::at(c.x, c.z, 0.0, Mode::Enter)]));
        }
        let mut t = Target::at(x, z, r, mode).dwell(dwell);
        t.stop = mode == Mode::Drive;
        job.stages.push(Stage::new(text, vec![t]));
        self.job_begin(job, None);
    }
}
