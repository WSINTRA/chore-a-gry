//! One round of the derby: the line-up, the count, the round itself, the finish. See `derby.rs`.
use super::arena::{self, MID};
use super::{take_knocks, Banger, Bit, BitKind, Flag, Show};
use crate::feature::{Page, StoryView};
use crate::footing::{self, Asker, Hint};
use crate::math::{hash, v3, wrap_angle};
use crate::sim::{Car, Cue, Driver, Fx, HKind, Human, Input, Known, Mine, Sim, TownCue};
use std::f32::consts::PI;

/// Seconds of each part: the line-up (the vans put in their places, the welcome); the count of
/// three; the finish card before play is itself again.
pub(crate) const LINEUP: f32 = 6.0;
pub(crate) const COUNT: f32 = 3.0;
pub(crate) const FINISH: f32 = 7.0;
/// The longest a round goes (then the judges have it: the van in the best shape still moving),
/// and how long it goes on once he is out before they call it the same way.
pub(crate) const ROUND_MAX: f32 = 120.0;
pub(crate) const AFTER_HIM: f32 = 20.0;
/// A van stood still (under `STALL_V` m/s) for `STALL` seconds is out; none is counted still in
/// the first `GRACE` seconds after the flag.
pub(crate) const STALL: f32 = 8.0;
pub(crate) const STALL_V: f32 = 1.0;
const GRACE: f32 = 2.0;
/// How far he has to have gone from the arena after a round for it to be taken down (the tyres,
/// the bales, the rope and what came off the vans): metres.
pub(crate) const TAKEN_DOWN: f32 = 220.0;

/// His race number (he is in the seventh), and the others' (by their vans' ids).
pub(crate) const HIS_NUMBER: u8 = 7;
const NUMBERS: [u8; 12] = [13, 22, 4, 66, 9, 51, 88, 31, 17, 45, 3, 99];
/// What the drivers' vans are sprayed: primer, rust-brown, and whatever was in the shed.
const BODIES: [u32; 8] = [0x8b8f87, 0x7a4a2a, 0xc8461f, 0x2f5d9e, 0xd9c21e, 0x5c7a3a, 0xe6e2d6, 0x6a1a26];
/// Their doors (off another van, or the driver's door painted so it is not hit): white, blaze
/// orange, primer, black.
const DOORS: [u32; 4] = [0xf2f0e8, 0xff7a1a, 0x9a9d95, 0x26272a];
/// The roofs, painted all over in a grade's colour: white (a novice: his), yellow, blue, red.
pub(crate) const ROOFS: [u32; 4] = [0xf4f4f0, 0xf2d21a, 0x1f4fbf, 0xc81e1e];

/// The PA's lines (the `barks` scene `derby`, `story/scenes/derby.txt`), by key.
pub(crate) const LINES: [&str; 15] = ["welcome", "rules", "wrong-way", "go", "big-1", "big-2", "big-3", "back-in", "first-out", "move-it", "him-out", "him-wins", "they-win", "council", "time"];
/// Who says them (`story/cast.txt`).
pub(crate) const PA: &str = "announcer";
/// Seconds left between two of the PA's lines (one is dropped if it comes over another).
const PA_GAP: f32 = 4.2;

/// Where the round is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Phase {
    #[default]
    Idle,
    Lineup,
    Count,
    Run,
    Finish,
}

impl Phase {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Phase::Idle => "idle",
            Phase::Lineup => "lineup",
            Phase::Count => "count",
            Phase::Run => "run",
            Phase::Finish => "finish",
        }
    }
}

/// Why a van is out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Out {
    /// Its health gone (`Car::hp`), or the van gone from the town.
    Wrecked,
    /// Stood still for `STALL` seconds.
    Stalled,
    /// He got out of it.
    Left,
}

impl Out {
    fn key(self) -> &'static str {
        match self {
            Out::Wrecked => "wrecked",
            Out::Stalled => "stalled",
            Out::Left => "left",
        }
    }
}

/// One van of the field, and its driver's mind.
pub(crate) struct Van {
    pub(crate) car: Mine<Car>,
    pub(crate) num: u8,
    pub(crate) roof: u32,
    pub(crate) him: bool,
    pub(crate) out: Option<Out>,
    /// Its place in the line-up.
    seat: (f32, f32, f32),
    /// Seconds stood still.
    still: f32,
    /// Whom it is going for, and the seconds until it thinks again.
    target: Option<u32>,
    think: f32,
    /// Seconds left of swinging round to bring its tail to bear, and which way.
    turn: f32,
    turn_way: f32,
    /// Seconds left of going the other way out of a jam, backwards or not; seconds jammed.
    unstick: f32,
    unstick_back: bool,
    jammed: f32,
    /// A driver who goes in nose first anyway (one in three).
    pub(crate) nose: bool,
    /// How bent it is at its nose, its tail and its sides, 0..1.
    pub(crate) dents: [f32; 3],
    /// Its body's colour (for what comes off it).
    color: u32,
    /// A front bumper still on it.
    bumper: bool,
}

/// The round (the derby's own: `Derby::round`).
#[derive(Default)]
pub(crate) struct Round {
    pub(crate) phase: Phase,
    /// Seconds into the part it is in, and the game's time last seen.
    pub(crate) t: f32,
    last_t: f32,
    pub(crate) vans: Vec<Van>,
    crowd: Vec<Mine<Human>>,
    marshal: Option<Mine<Human>>,
    /// The tyres are up on the green (until he has gone off a way after the round).
    pub(crate) arena: bool,
    pub(crate) bits: Vec<Bit>,
    flag: (Flag, f32),
    /// How the last round ended: "" none yet, "him" he won, "other" a driver won, "none" nobody
    /// was left, "off" it was stopped.
    pub(crate) result: &'static str,
    /// The winner's number.
    winner: Option<u8>,
    /// Seconds into the round he went out.
    him_out_t: Option<f32>,
    /// What his van is to be driven with (`auto`): throttle, steer.
    his_pedals: (f32, f32),
    /// Harness and tests: his van drives itself as the drivers' do.
    pub(crate) auto: bool,
    /// The PA: lines said this round (bits), those waiting, and seconds until it may speak.
    said: u32,
    queue: Vec<usize>,
    pa_gap: f32,
    /// The card over the picture (`hud`), and how long it has been up.
    card: (&'static str, String, f32),
    /// Rounds begun (for the harness).
    pub(crate) played: u32,
    /// The dice: a count turned through `hash`.
    dice: u32,
    /// The page has been told it is on (and so must be told when it is not).
    told: bool,
}

/// Whether a round may begin now: no scene, nobody after him, not shielded, alive.
pub(crate) fn may_begin(s: &Sim, story: &dyn StoryView) -> bool {
    !story.active() && s.wanted() == 0 && !s.shielded() && !s.him().dead
}

/// The PA says line `k` (once a round), with its crackle.
fn speak(s: &mut Sim, k: usize) {
    s.cued().cue(Cue::Bark(PA, LINES[k]));
    s.show(Fx::Sound { name: "pa", vol: 0.7 });
}

impl Round {
    /// It is on.
    pub(crate) fn on(&self) -> bool {
        self.phase != Phase::Idle
    }

    fn roll(&mut self, salt: u32) -> f32 {
        self.dice = self.dice.wrapping_add(1);
        (hash(self.dice as i32, salt as i32, 9203) % 10_000) as f32 / 10_000.0
    }

    /// Vans still in.
    pub(crate) fn left(&self) -> usize {
        if !self.on() {
            return 0;
        }
        self.vans.iter().filter(|v| v.out.is_none()).count()
    }

    /// His van's health, 0..1 (0 when there is no round or no van).
    pub(crate) fn his_health(&self, s: &dyn Known) -> f32 {
        self.vans.iter().find(|v| v.him).and_then(|v| s.car(v.car.id())).map_or(0.0, |c| (c.hp / c.kind.spec().hp).clamp(0.0, 1.0))
    }

    /// Why he is out, or "".
    pub(crate) fn his_out(&self) -> &'static str {
        self.vans.iter().find(|v| v.him).and_then(|v| v.out).map_or("", |o| o.key())
    }

    /// Asks for a line of the PA's: said when it is quiet (`PA_GAP`); a line that must be heard
    /// (`must`) waits for its turn, any other is let go if the PA is busy.
    fn say(&mut self, k: usize, must: bool) {
        if self.said & (1 << k) != 0 {
            return;
        }
        if must || (self.queue.is_empty() && self.pa_gap <= 0.0) {
            self.said |= 1 << k;
            self.queue.push(k);
        }
    }

    fn pa(&mut self, s: &mut Sim, dt: f32) {
        self.pa_gap -= dt;
        if self.pa_gap <= 0.0 && !self.queue.is_empty() {
            let k = self.queue.remove(0);
            speak(s, k);
            self.pa_gap = PA_GAP;
        }
    }

    /// Begins a round with these vans, his the one he is at the wheel of (harness: `derby fire`;
    /// in play, the seventh on The Green).
    pub(crate) fn begin(&mut self, s: &mut Sim, field: &[u32]) {
        self.end(s, false);
        // the last round's wrecks are cleared off the green for this one
        self.clear_wrecks(s);
        let his = s.him().car;
        let mut ids: Vec<u32> = field.iter().copied().filter(|id| Some(*id) != his).collect();
        if let Some(h) = his.filter(|h| field.contains(h)) {
            ids.insert(0, h);
        }
        let n = ids.len();
        let mut vans = vec![];
        let mut numbers: Vec<u8> = vec![HIS_NUMBER];
        for (k, id) in ids.iter().enumerate() {
            // (the seven are the field: the town's vans he brought, the round's while it lasts)
            let Some(car) = s.take_on::<Car>(*id) else { continue };
            let him = Some(*id) == his;
            let h = hash(*id as i32, 17, 4129);
            let num = if him {
                HIS_NUMBER
            } else {
                let mut j = h as usize % NUMBERS.len();
                while numbers.contains(&NUMBERS[j]) {
                    j = (j + 1) % NUMBERS.len();
                }
                numbers.push(NUMBERS[j]);
                NUMBERS[j]
            };
            let roof = if him { ROOFS[0] } else { ROOFS[1 + (h >> 4) as usize % 3] };
            let seat = arena::grid(k, n);
            let Some(c) = s.mine(car) else { continue };
            c.stripped = Some(&arena::BANGER);
            c.pristine = false;
            c.asleep = false;
            c.rest = None;
            c.upper = false;
            if !him {
                c.color = BODIES[(h >> 8) as usize % BODIES.len()];
                c.panel = DOORS[(h >> 12) as usize % DOORS.len()];
                c.driver = Driver::Ai;
                // (no traffic driver's mind: the round drives it, `drive`)
                c.ai = None;
            } else {
                // (his own van as he found it, but for the door painted white: a novice)
                c.panel = DOORS[0];
            }
            let color = c.color;
            vans.push(Van { car, num, roof, him, out: None, seat, still: 0.0, target: None, think: 0.0, turn: 0.0, turn_way: 1.0, unstick: 0.0, unstick_back: false, jammed: 0.0, nose: h % 3 == 0, dents: [0.0; 3], color, bumper: true });
        }
        *self = Round { phase: Phase::Lineup, last_t: s.time, vans, arena: true, played: self.played + 1, auto: self.auto, dice: self.dice, flag: (Flag::Red, 0.0), ..Round::default() };
        self.hold_seats(s);
        // passers-by off the arena, and the crowd and the marshal at the rope
        let off: Vec<u32> = s.people().iter().filter(|h| h.kind == HKind::Ped && !h.actor && arena::out(h.x, h.z, arena::ROPE) < 1.0).map(|h| h.id).collect();
        if !off.is_empty() {
            s.cued().cue(Cue::Town(TownCue::PeopleGone(&off)));
        }
        for k in 0..arena::PEOPLE {
            let (p, face) = arena::crowd(k);
            let who = s.bring_person(HKind::Ped, p[0], p[2]);
            if let Some(m) = s.mine(who) {
                m.y = p[1];
                m.heading = face;
                m.actor = true;
                m.speed = 0.0;
            }
            self.crowd.push(who);
        }
        let p = arena::marshal();
        let who = s.bring_person(HKind::Ped, p[0], p[2]);
        if let Some(m) = s.mine(who) {
            m.y = p[1];
            m.heading = (MID.0 - p[0]).atan2(MID.1 - p[2]);
            m.actor = true;
        }
        self.marshal = Some(who);
        s.show(Fx::Sound { name: "cheer", vol: 0.6 });
        self.say(0, true);
    }

    /// Ends it now, whatever part it is in (`win`: it came to its end, not stopped): the drivers
    /// out of their vans and away, him out of his, the crowd and the marshal let go. The vans are
    /// burnt-out shells where they stopped (`Sim::burn_out`: no banger's rules, nobody can drive
    /// one), left standing as a reminder until the next round clears them (`clear_wrecks`); the
    /// tyres stay up until he has gone off a way.
    pub(crate) fn end(&mut self, s: &mut Sim, win: bool) {
        if !self.on() {
            return;
        }
        for v in &self.vans {
            if v.him {
                continue;
            }
            let Some(c) = s.mine(v.car) else { continue };
            c.throttle = 0.0;
            c.steer = 0.0;
            c.hb = true;
            c.driver = Driver::None;
            let (x, z) = c.local(1.9, 0.0);
            let h = c.h;
            // (the driver climbs out and is one of the town)
            let who = s.bring_person(HKind::Ped, x, z);
            if let Some(m) = s.mine(who) {
                m.heading = h + PI * 0.5;
            }
        }
        for v in &self.vans {
            s.burn_out(v.car);
        }
        for who in self.crowd.drain(..).chain(self.marshal.take()) {
            if let Some(m) = s.mine(who) {
                m.actor = false;
                m.gesture = 0;
            }
        }
        if !win {
            self.result = "off";
        }
        self.phase = Phase::Idle;
        self.queue.clear();
        self.flag = (Flag::None, 0.0);
    }

    /// The last round's wrecks taken off the green (sent off now: the new line-up stands where
    /// they stood), and forgotten.
    pub(crate) fn clear_wrecks(&mut self, s: &mut Sim) {
        let cars: Vec<Mine<Car>> = self.vans.drain(..).map(|v| v.car).collect();
        s.send_off_now(&cars);
    }

    /// The last round's wrecks still standing.
    pub(crate) fn wrecks(&self, s: &dyn Known) -> usize {
        if self.on() {
            return 0;
        }
        self.vans.iter().filter(|v| s.car(v.car.id()).is_some_and(|c| c.wreck)).count()
    }

    /// The vans put in their places and held there, brakes on (the line-up and the count).
    fn hold_seats(&self, s: &mut Sim) {
        for v in &self.vans {
            let him = v.him;
            let Some(c) = s.mine(v.car) else { continue };
            (c.x, c.z, c.h) = v.seat;
            c.vx = 0.0;
            c.vz = 0.0;
            c.hb = true;
            if !him {
                c.throttle = 0.0;
                c.steer = 0.0;
            }
        }
    }

    /// His keys, before he is stepped (`Feature::input`): nothing to drive with before the flag,
    /// nor once he is out or it is over; or, set to drive itself, the drivers' pedals for him.
    pub(crate) fn keys(&mut self, s: &Sim, inp: &mut Input) {
        let Some(v) = self.vans.iter().find(|v| v.him) else { return };
        if !self.on() || s.him().car != Some(v.car.id()) {
            return;
        }
        let held = matches!(self.phase, Phase::Lineup | Phase::Count | Phase::Finish) || v.out.is_some();
        if held {
            inp.fwd = 0.0;
            inp.strafe = 0.0;
        } else if self.auto {
            inp.fwd = self.his_pedals.0;
            inp.strafe = -self.his_pedals.1;
        }
    }

    /// Every frame (`Derby::after_story`).
    pub(crate) fn tick(&mut self, s: &mut Sim, story: &dyn StoryView) {
        let dt = (s.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = s.time;
        self.flag.1 += dt;
        self.card.2 += dt;
        self.fall(dt);
        if !self.on() {
            // (taken down once he has gone off a way; the wrecks stay until the next round)
            if self.arena && (s.him().x - MID.0).hypot(s.him().z - MID.1) > TAKEN_DOWN {
                self.arena = false;
                self.bits.clear();
            }
            return;
        }
        // a scene, or his death, stops it
        if story.active() || s.him().dead {
            self.end(s, false);
            return;
        }
        // the police stood down while it runs, as for a scene's; the loose horses kept out
        s.cued().cue(Cue::Town(TownCue::Hold { stand_down: true, shield: false, retry: None }));
        s.cued().cue(Cue::Town(TownCue::KeepClear(vec![(MID.0, MID.1, arena::HALF.0 + arena::CROWD)])));
        self.t += dt;
        self.knocks(s);
        self.pa(s, dt);
        self.crowd_cheers(s);
        match self.phase {
            Phase::Lineup => {
                self.hold_seats(s);
                self.wide(s);
                if self.t > 2.6 {
                    self.say(1, true);
                }
                if self.t >= LINEUP {
                    self.next(s, Phase::Count);
                    if let Some(h) = self.vans.iter().find(|v| v.him).and_then(|v| s.car(v.car.id())).map(|c| c.h) {
                        s.look_along(h);
                    }
                    self.say(2, false);
                }
            }
            Phase::Count => {
                self.hold_seats(s);
                // a beep at each of three, two, one
                if (self.t - dt).floor() != self.t.floor() || self.t <= dt {
                    s.show(Fx::Sound { name: "beep", vol: 0.8 });
                }
                if self.t >= COUNT {
                    self.next(s, Phase::Run);
                    self.flag = (Flag::Green, 0.0);
                    s.show(Fx::Sound { name: "airhorn", vol: 1.0 });
                    s.show(Fx::Sound { name: "cheer", vol: 1.0 });
                    self.card = ("GO!", String::new(), 0.0);
                    self.say(3, true);
                    for v in &self.vans {
                        if let Some(c) = s.mine(v.car) {
                            c.hb = false;
                        }
                    }
                }
            }
            Phase::Run => self.run(s, dt),
            Phase::Finish => {
                self.brake_all(s);
                if self.t < 4.0 {
                    self.on_the_winner(s);
                }
                if self.t > 3.5 {
                    self.say(13, false);
                }
                if self.t >= FINISH {
                    self.end(s, true);
                }
            }
            Phase::Idle => {}
        }
    }

    fn next(&mut self, _s: &mut Sim, ph: Phase) {
        self.phase = ph;
        self.t = 0.0;
    }

    /// The round itself: the drivers drive, the tyres hold them, and who is out is called.
    fn run(&mut self, s: &mut Sim, dt: f32) {
        if self.flag.0 == Flag::Black && self.flag.1 > 2.5 {
            self.flag = (Flag::Green, 0.0);
        }
        let his = s.him().car;
        for k in 0..self.vans.len() {
            let (id, him) = (self.vans[k].car.id(), self.vans[k].him);
            // the tyres hold everybody, out or not
            if let Some(c) = s.mine(self.vans[k].car) {
                let (_, hurt) = arena::keep_in(c);
                c.hp = (c.hp - hurt).max(0.0);
            }
            if self.vans[k].out.is_some() {
                if !him {
                    if let Some(c) = s.mine(self.vans[k].car) {
                        c.throttle = 0.0;
                        c.hb = true;
                    }
                }
                continue;
            }
            let Some((hp, speed)) = s.car(id).map(|c| (c.hp, c.speed())) else {
                self.out(s, k, Out::Wrecked);
                continue;
            };
            if him && his != Some(id) {
                self.out(s, k, Out::Left);
                continue;
            }
            if hp <= 0.0 {
                self.out(s, k, Out::Wrecked);
                continue;
            }
            if speed < STALL_V && self.t > GRACE {
                self.vans[k].still += dt;
            } else {
                self.vans[k].still = 0.0;
            }
            if him && self.vans[k].still > STALL * 0.45 {
                self.say(9, false);
            }
            if self.vans[k].still >= STALL {
                self.out(s, k, Out::Stalled);
                continue;
            }
            let pedals = self.drive(s, k, dt);
            if him {
                self.his_pedals = pedals;
            } else if let Some(c) = s.mine(self.vans[k].car) {
                (c.throttle, c.steer) = pedals;
                c.hb = false;
            }
        }
        // the end: one left (or none), or the judges' call
        let left: Vec<usize> = (0..self.vans.len()).filter(|k| self.vans[*k].out.is_none()).collect();
        let judged = self.t >= ROUND_MAX || self.him_out_t.is_some_and(|t| self.t - t >= AFTER_HIM);
        if left.len() <= 1 || judged {
            let best = left.iter().copied().max_by(|a, b| {
                let hp = |k: usize| s.car(self.vans[k].car.id()).map_or(0.0, |c| c.hp);
                hp(*a).total_cmp(&hp(*b))
            });
            self.finish(s, best, left.len() > 1);
        }
    }

    /// Van `k` is out.
    fn out(&mut self, s: &mut Sim, k: usize, why: Out) {
        self.vans[k].out = Some(why);
        self.flag = (Flag::Black, 0.0);
        s.show(Fx::Sound { name: "cheer", vol: 0.7 });
        if self.vans[k].him {
            self.him_out_t = Some(self.t);
            let card = match why {
                Out::Wrecked => "WRECKED",
                Out::Stalled => "STALLED",
                Out::Left => "OUT",
            };
            self.card = (card, "KNOCKED OUT".into(), 0.0);
            self.say(10, true);
        } else if self.vans.iter().filter(|v| v.out.is_some()).count() == 1 {
            self.say(8, false);
        }
    }

    /// The end of the round: the winner (by their place in the field), or nobody; `judged`, time
    /// was called with more than one still going and the best kept of them has it.
    fn finish(&mut self, s: &mut Sim, winner: Option<usize>, judged: bool) {
        self.next(s, Phase::Finish);
        self.flag = (Flag::Chequered, 0.0);
        self.winner = winner.map(|k| self.vans[k].num);
        let him = winner.is_some_and(|k| self.vans[k].him);
        self.result = match winner {
            Some(_) if him => "him",
            Some(_) => "other",
            None => "none",
        };
        let his_in = self.vans.iter().any(|v| v.him && v.out.is_none());
        let how = if judged { "ON THE JUDGES' CALL" } else { "LAST ONE MOVING" };
        self.card = match (him, self.winner) {
            (true, _) => ("WINNER!", format!("No. {HIS_NUMBER}: {how}"), 0.0),
            (false, Some(n)) if his_in => ("BEATEN", format!("No. {n} WINS {how}"), 0.0),
            (false, Some(n)) => ("KNOCKED OUT", format!("No. {n} WINS"), 0.0),
            (false, None) => ("ALL OUT", "NOBODY LEFT MOVING".into(), 0.0),
        };
        s.show(Fx::Sound { name: "airhorn", vol: 0.8 });
        s.show(Fx::Sound { name: "cheer", vol: 1.2 });
        self.queue.clear();
        self.pa_gap = 0.0;
        if judged {
            self.say(14, true);
        }
        self.say(if him { 11 } else { 12 }, true);
    }

    /// Every van stood still, brakes on (the finish).
    fn brake_all(&self, s: &mut Sim) {
        for v in &self.vans {
            if v.him {
                continue;
            }
            if let Some(c) = s.mine(v.car) {
                c.throttle = 0.0;
                c.hb = true;
            }
        }
    }

    /// A driver's mind for van `k`: its throttle and steer. It picks somebody still in (him a
    /// little more often), backs into them when they are behind it (the radiator is in front),
    /// swings round to bring its tail to bear when they are close in front of it (unless it is a
    /// driver who goes in nose first), drives at them when they are far, and gets itself out of
    /// a jam by going the other way.
    fn drive(&mut self, s: &Sim, k: usize, dt: f32) -> (f32, f32) {
        let Some(me) = s.car(self.vans[k].car.id()) else { return (0.0, 0.0) };
        let (x, z, h, vf) = (me.x, me.z, me.h, me.fwd());
        let v = &self.vans[k];
        let (mut think, mut target) = (v.think - dt, v.target);
        let alive = |id: u32| self.vans.iter().any(|o| o.car.id() == id && o.out.is_none());
        if think <= 0.0 || !target.is_some_and(alive) {
            let r = self.roll(k as u32 * 7 + 1);
            let v = &self.vans[k];
            target = self
                .vans
                .iter()
                .filter(|o| o.out.is_none() && o.car.id() != v.car.id())
                .filter_map(|o| s.car(o.car.id()).map(|c| (o.car.id(), (c.x - x).hypot(c.z - z) * if o.him { 0.75 } else { 1.0 } + hash(o.car.id() as i32, (r * 1000.0) as i32, 31) as f32 % 9.0)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map(|t| t.0);
            think = 2.2 + r * 2.0;
        }
        let r = self.roll(k as u32 * 7 + 2);
        let v = &mut self.vans[k];
        v.think = think;
        v.target = target;
        let (tx, tz) = target.and_then(|id| s.car(id)).map_or((MID.0, MID.1), |c| (c.x, c.z));
        let (dx, dz) = (tx - x, tz - z);
        let d = dx.hypot(dz);
        let want = dx.atan2(dz);
        let ahead = wrap_angle(want - h);
        let behind = wrap_angle(want - (h + PI));
        let fwd_steer = (ahead * 2.5).clamp(-1.0, 1.0);
        let back_steer = (-behind * 2.5).clamp(-1.0, 1.0);
        let (th, st): (f32, f32) = if v.unstick > 0.0 {
            v.unstick -= dt;
            (if v.unstick_back { -1.0 } else { 1.0 }, v.turn_way)
        } else if v.turn > 0.0 {
            v.turn -= dt;
            (0.8, v.turn_way)
        } else if ahead.abs() > 1.9 && !v.nose {
            (-1.0, back_steer)
        } else if d > 11.0 || v.nose {
            (1.0, fwd_steer)
        } else {
            v.turn = 1.0 + r * 0.6;
            v.turn_way = -ahead.signum();
            (0.8, v.turn_way)
        };
        // jammed (against a van or the tyres, going nowhere): the other way for a second
        if th.abs() > 0.5 && vf.abs() < 0.7 && v.unstick <= 0.0 {
            v.jammed += dt;
            if v.jammed > 1.2 {
                v.jammed = 0.0;
                v.unstick = 1.0;
                v.unstick_back = th > 0.0;
                v.turn_way = if r < 0.5 { -1.0 } else { 1.0 };
            }
        } else {
            v.jammed = 0.0;
        }
        (th, st)
    }

    /// The knocks the step told of: dents, bits off, the crunch of two drivers' vans meeting
    /// (his own he hears already), the crowd and the PA.
    fn knocks(&mut self, s: &mut Sim) {
        let knocks = take_knocks(s);
        let his = self.vans.iter().find(|v| v.him).map(|v| v.car.id());
        let cam = s.shot().pos;
        for kn in knocks {
            let Some(k) = self.vans.iter().position(|v| v.car.id() == kn.id) else { continue };
            let end = match kn.end {
                1 => 0,
                -1 => 1,
                _ => 2,
            };
            let v = &mut self.vans[k];
            v.dents[end] = (v.dents[end] + (kn.hard - 3.0).max(0.0) / 40.0).min(1.0);
            let r = self.roll(kn.id ^ 0x55);
            if kn.hard > 8.5 && r < 0.4 && self.bits.len() < 40 {
                let v = &mut self.vans[k];
                let kind = if end == 0 && v.bumper {
                    v.bumper = false;
                    BitKind::Bumper
                } else if r < 0.12 {
                    BitKind::Hubcap
                } else {
                    BitKind::Panel
                };
                let color = if kind == BitKind::Hubcap { 0xb4b8bc } else { v.color };
                if let Some(c) = s.car(kn.id) {
                    let along = match kn.end {
                        1 => 2.5,
                        -1 => -2.5,
                        _ => 0.0,
                    };
                    let side = if kn.end == 0 { if r < 0.2 { 1.1 } else { -1.1 } } else { (r - 0.2) * 2.0 };
                    let (bx, bz) = c.local(side, along);
                    let y = footing::at(bx, bz, Asker::Walker, Hint::NONE).y;
                    self.bits.push(Bit { at: [bx, y, bz], yaw: c.h + r * 3.0, fall: 0.0, kind, color });
                }
            }
            let mine = Some(kn.id) == his || Some(kn.by) == his;
            let pair_once = kn.id < kn.by || !self.vans.iter().any(|v| v.car.id() == kn.by);
            if !mine && pair_once {
                if let Some(c) = s.car(kn.id) {
                    let far = (c.x - cam.x).hypot(c.z - cam.z);
                    let vol = (kn.hard / 22.0).min(1.0) * (1.0 - far / 90.0).max(0.0);
                    if vol > 0.03 {
                        s.show(Fx::Sound { name: "crash", vol });
                    }
                }
            }
            if pair_once && kn.hard > 12.0 && self.phase == Phase::Run {
                s.show(Fx::Sound { name: "cheer", vol: 0.8 });
                let line = 4 + (self.said >> 4 & 0b111).count_ones() as usize;
                if line <= 6 {
                    self.say(line, false);
                }
            }
            // a driver's tail into somebody, hard: the PA approves
            if kn.end == -1 && kn.hard > 8.0 && Some(kn.id) != his && self.phase == Phase::Run {
                self.say(7, false);
            }
        }
    }

    /// The crowd: arms up when something good happens (a gesture each, by the seed, for a while).
    fn crowd_cheers(&mut self, s: &mut Sim) {
        let up = matches!(self.phase, Phase::Run | Phase::Finish) && (self.flag.1 < 2.0 || self.card.2 < 2.0) || self.phase == Phase::Lineup && self.t < 2.0;
        for (k, who) in self.crowd.iter().enumerate() {
            if let Some(m) = s.mine(*who) {
                m.gesture = if up && k % 3 != 1 { if k % 2 == 0 { crate::gesture::CHEER } else { crate::gesture::WINARM } } else { 0 };
            }
        }
        if let Some(m) = self.marshal.and_then(|w| s.mine(w)) {
            m.gesture = if self.flag.0 != Flag::None { crate::gesture::WINARM } else { 0 };
        }
    }

    /// The bits that came off falling to the ground.
    fn fall(&mut self, dt: f32) {
        for b in &mut self.bits {
            b.fall = (b.fall + dt * 2.5).min(1.0);
        }
    }

    /// The line-up from across the arena: high, from the north side, the whole oval in it.
    fn wide(&self, s: &mut Sim) {
        let (x, z) = (MID.0 + 4.0, MID.1 - arena::HALF.1 - 15.0);
        let g = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        let gm = footing::at(MID.0, MID.1, Asker::Walker, Hint::NONE).y;
        let shot = s.shot().aimed(v3(x, g + 10.0, z), v3(MID.0, gm, MID.1 + 2.0));
        s.frame(shot);
    }

    /// The finish: the winner (or the middle) from the crowd's side.
    fn on_the_winner(&self, s: &mut Sim) {
        let at = self.winner.and_then(|n| self.vans.iter().find(|v| v.num == n)).and_then(|v| s.car(v.car.id())).map_or((MID.0, MID.1), |c| (c.x, c.z));
        let (x, z) = (at.0 + 3.0, at.1 + 9.0);
        let g = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        let ga = footing::at(at.0, at.1, Asker::Walker, Hint::NONE).y;
        let shot = s.shot().aimed(v3(x, g + 3.6, z), v3(at.0, ga + 0.8, at.1));
        s.frame(shot);
    }

    /// What the renderer draws of it.
    pub(crate) fn show(&self) -> Show {
        // (a wreck keeps its marks and its dents, burnt, as long as it stands)
        let vans = self.vans.iter().map(|v| Banger { id: v.car.id(), num: v.num, roof: v.roof, dents: v.dents, out: v.out.is_some(), burnt: !self.on() }).collect();
        if !self.arena {
            return Show { vans, ..Show::default() };
        }
        Show {
            arena: true,
            vans,
            bits: self.bits.clone(),
            flag: self.flag,
            marshal: arena::marshal(),
        }
    }

    /// The page's panel (`main.js`, `drawDerby`): while a round is on, and once more when not.
    pub(crate) fn hud(&mut self, s: &Sim, page: &mut Page) {
        if !self.on() {
            if std::mem::take(&mut self.told) {
                page.panel("derby").raw("on", "false");
            }
            return;
        }
        self.told = true;
        let count = if self.phase == Phase::Count { (COUNT - self.t).ceil().max(1.0) as i32 } else { -1 };
        let (card, sub) = if self.card.2 < 3.5 || self.phase == Phase::Finish { (self.card.0, self.card.1.as_str()) } else { ("", "") };
        let flag = match self.flag.0 {
            Flag::None => "",
            Flag::Red => "red",
            Flag::Green => "green",
            Flag::Black => "black",
            Flag::Chequered => "chequered",
        };
        let him_in = self.vans.iter().any(|v| v.him && v.out.is_none());
        page.panel("derby")
            .raw("on", "true")
            .str("ph", self.phase.key())
            .raw("count", &count.to_string())
            .str("card", card)
            .str("sub", sub)
            .str("flag", flag)
            .raw("left", &self.left().to_string())
            .raw("field", &self.vans.len().to_string())
            .raw("num", &HIS_NUMBER.to_string())
            .raw("hp", &format!("{:.2}", self.his_health(s)))
            .raw("in", if him_in { "true" } else { "false" });
    }
}

#[cfg(test)]
mod tests;
