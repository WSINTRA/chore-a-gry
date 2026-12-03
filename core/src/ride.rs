//! Riding along on somebody else's horse and trap. F at a trap with a driver on it does not take
//! it from him: the driver pulls up and shifts along the seat, Ladjo climbs up at the nearside
//! step and sits beside him, and the trap goes on wherever its driver was going (the traffic's
//! own AI, its lanes and turnings, untouched). Ladjo has no reins: the camera is his, nothing
//! else. F again and the driver pulls up for him to get down; at a walk he hops down there and
//! then. No heat, no crime: nothing is taken. The only traps he drives are his own and empty
//! ones (`Sim::try_enter`). Sat there he is `Mount::Riding` (`Sim::mount`), which is what the
//! prompts, the jobs, the gang and the renderer ask; getting up and down is `How::Beside`. The
//! rest of the simulation calls in here at three places: `try_enter` (`ride_ask`), `update_board`
//! (`ride_on`) and the traffic's driver (`ride_halt`).
//!
//! When it goes wrong he is never the one blamed (the driver has the reins):
//! - the trap sheds a wheel in a crash, or its driver gets down and runs: he gets down too, or
//!   at a trot or more he is thrown off (a tumble, hurt only at a canter);
//! - the horse bolts: he holds on; F while it bolts is a jump off at speed (thrown);
//! - the police after him: no driver stops for him then (a toast says so), and one he is up
//!   beside pulls up and puts him down;
//! - anything else that takes him out of the seat (a story scene's cut, the harness's `tp`, a
//!   knock-down): the driver takes the reins again and drives on.
use crate::footing::{self, Asker, Hint};
use crate::math::v3;
use crate::ragdoll::Ragdoll;
use crate::sim::{door_local, passenger_local, Board, CarKind, Cue, Driver, Fx, How, Mount, Phase, Sim, Step};

/// At this pace or slower (a walk, m/s) he hops down where he is; faster, the driver pulls up.
pub(crate) const HOP: f32 = 2.6;

/// Getting off any faster than this (m/s) throws him: a tumble in the road.
pub(crate) const THROWN: f32 = 4.0;

/// The ride system in the step (`feature::STEPS`).
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| s.update_ride(dt))];

/// Who says the greeting: the trap's driver, a man or a woman (`story/scenes/ride-along.txt`).
pub(crate) const SPEAKERS: [&str; 2] = ["trapman", "trapwoman"];

/// The greetings, by key in that scene (`<n>-<speaker>`).
const GREETINGS: [[&str; 3]; 2] = [["g1-trapman", "g2-trapman", "g3-trapman"], ["g1-trapwoman", "g2-trapwoman", "g3-trapwoman"]];

/// A ride under way: he is sat beside the driver of trap `car`.
#[derive(Clone, Debug)]
pub struct Ride {
    pub(crate) car: u32,
    /// Seconds since he sat down.
    pub(crate) t: f32,
    /// Metres the trap has gone with him on it.
    pub(crate) m: f32,
    at: (f32, f32),
    /// He has asked to get down: the driver is pulling up.
    pub(crate) down: bool,
}

/// Riding along (`Sim::ride`).
#[derive(Default)]
pub struct Rides {
    pub(crate) on: Option<Ride>,
    /// How the last ride ended: `down` (the driver pulled up), `hop` (got down at a walk),
    /// `jump` (off at speed), `thrown` (the trap crashed or its driver left it), `police`,
    /// `out` (something else took him out of the seat); `""` before any.
    pub(crate) last: &'static str,
    /// The key of the last greeting asked for (`""` none).
    pub(crate) bark: &'static str,
    /// Rides taken.
    pub(crate) rides: u32,
}

/// Which of `SPEAKERS` drives trap `id`: the look the renderer gives its driver
/// (`trap_driver_look`), a woman's models being 5 and 6.
pub(crate) fn speaker(id: u32) -> usize {
    match crate::sim::trap_driver_look(id).town_model() {
        Some(5 | 6) => 1,
        _ => 0,
    }
}

impl Sim {
    /// Car `i` is a trap with somebody else driving it: F asks for a ride, it does not take it.
    pub(crate) fn ride_offered(&self, i: usize) -> bool {
        let c = &self.cars[i];
        c.is_trap() && c.driver == Driver::Ai && c.ai.is_some() && !c.broken() && !c.wreck && !c.held
    }

    /// The prompt for F at a trap with a driver.
    pub(crate) fn ride_prompt(&self, i: usize) -> &'static str {
        if speaker(self.cars[i].id) == 1 { "Get up beside her" } else { "Get up beside him" }
    }

    /// F at a trap somebody is driving (`try_enter`): he goes round to the nearside step while
    /// the driver pulls up, climbs up and sits beside them (`update_board`, `ride_on`). Not with
    /// the police after him: nobody stops for that.
    pub(crate) fn ride_ask(&mut self, i: usize, path: [(f32, f32); 4], n: usize, len: f32) {
        if self.heat.level > 0 {
            self.fx.push(Fx::Toast("NOBODY STOPS FOR YOU WITH THE MUSKRA'S ABOUT".into()));
            return;
        }
        let id = self.cars[i].id;
        self.player.board = Some(Board { car: id, leaving: false, t: 0.0, total: 0.0, path, n, len, side: -1.0, how: How::Beside, latch: false });
        self.player.kx = 0.0;
        self.player.kz = 0.0;
    }

    /// He is up and sat beside the driver (`update_board`, at the end of `How::Beside`).
    pub(crate) fn ride_on(&mut self, i: usize) {
        let c = &self.cars[i];
        let (id, x, z, h) = (c.id, c.x, c.z, c.h);
        self.player.car = Some(id);
        self.player.board = None;
        self.player.x = x;
        self.player.z = z;
        self.player.heading = h;
        self.player.speed = 0.0;
        self.ride.on = Some(Ride { car: id, t: 0.0, m: 0.0, at: (x, z), down: false });
        self.ride.rides += 1;
        self.fx.push(Fx::Sound { name: "creak", vol: 0.8 });
        // the driver says hello (a line in passing: the story's director plays it, `days.rs`)
        let who = speaker(id);
        let key = GREETINGS[who][(id.wrapping_mul(2246822519) >> 16) as usize % 3];
        if !self.asked.stand_down {
            self.cued().cue(Cue::Bark(SPEAKERS[who], key));
            self.ride.bark = key;
        }
    }

    /// F while riding (`update_player`). At a walk or standing he gets down now; any
    /// faster the driver pulls up first; while the horse bolts he jumps.
    pub(crate) fn ride_use(&mut self) {
        let Some(i) = self.player_car() else { return };
        let c = &self.cars[i];
        let sp = c.speed();
        if sp <= HOP {
            self.ride_off(if sp < 0.6 { "down" } else { "hop" });
        } else if c.bolt > 0.0 {
            self.ride_off("jump");
        } else if let Some(r) = self.ride.on.as_mut() {
            r.down = true;
        }
    }

    /// The driver pulls up and waits (`car_ai`): while he climbs up or down, and when
    /// he has asked to get down.
    pub(crate) fn ride_halt(&self, i: usize) -> bool {
        let id = self.cars[i].id;
        self.player.board.as_ref().is_some_and(|b| b.how == How::Beside && b.car == id) || self.ride.on.as_ref().is_some_and(|r| r.car == id && r.down)
    }

    /// For the renderer: Ladjo is climbing up beside the driver of trap `id`, sat there, or
    /// getting down: how long since he began (the driver has shifted along and looks round).
    pub fn ride_view(&self, id: u32) -> Option<f32> {
        if let Some(b) = self.player.board.as_ref().filter(|b| b.how == How::Beside && b.car == id) {
            return Some(if b.leaving { 9.0 } else { b.total });
        }
        self.ride.on.as_ref().filter(|r| r.car == id && self.player.car == Some(id)).map(|r| r.t + 1.0)
    }

    /// He gets off: `how` as `Rides::last`. Slowly he climbs down at the nearside step (the
    /// driver waiting: `ride_halt`); at speed he goes off the side with the trap's way on him,
    /// and is thrown into the road.
    pub(crate) fn ride_off(&mut self, how: &'static str) {
        let Some(r) = self.ride.on.take() else { return };
        self.ride.last = how;
        let Some(i) = self.car_index(r.car) else {
            if self.player.car == Some(r.car) {
                self.player.car = None;
            }
            return;
        };
        if self.player.car != Some(r.car) {
            return;
        }
        let c = &self.cars[i];
        let (kind, id, vx, vz, h, sp) = (c.kind, c.id, c.vx, c.vz, c.h, c.speed());
        self.player.car = None;
        self.player.heading = h;
        let door = door_local(kind, -1.0);
        let seat = passenger_local(kind);
        if sp > THROWN {
            let (mut x, mut z) = self.cars[i].local(door.0 - 0.3, door.1);
            self.world.collide_circle(&mut x, &mut z, 0.4);
            let level = self.cars[i].upper.into();
            let p = &mut self.player;
            (p.x, p.z) = (x, z);
            p.y = footing::at(x, z, Asker::Walker, Hint::on(level)).y;
            (p.kx, p.kz) = (vx * 0.6, vz * 0.6);
            p.speed = 0.0;
            p.board = None;
            p.rag = Some(Box::new(Ragdoll::new(p.x, p.y + 0.6, p.z, h, v3(vx * 0.7, 1.2, vz * 0.7), &mut self.rngs.fx)));
            self.fx.push(Fx::Sound { name: "creak", vol: 0.8 });
            if sp > crate::sim::TRAP_TROT + 1.5 {
                self.hurt_player((sp - crate::sim::TRAP_TROT) * 3.0);
            }
            return;
        }
        let mut path = [(seat.0, seat.1); 4];
        path[1] = (door.0 - 0.12, door.1);
        let len = (path[1].0 - path[0].0).hypot(path[1].1 - path[0].1);
        self.player.board = Some(Board { car: id, leaving: true, t: 0.0, total: 0.0, path, n: 2, len, side: -1.0, how: How::Beside, latch: false });
        let (x, z) = self.cars[i].local(seat.0, seat.1);
        let p = &mut self.player;
        (p.x, p.z) = (x, z);
        (p.kx, p.kz) = (0.0, 0.0);
        p.speed = 0.0;
        self.fx.push(Fx::Sound { name: "creak", vol: 0.7 });
    }

    /// The ride goes on, or ends (the step: `STEPS`).
    pub(crate) fn update_ride(&mut self, dt: f32) {
        let Some(r) = self.ride.on.as_mut() else { return };
        r.t += dt;
        let car = r.car;
        let Some(i) = self.car_index(car) else {
            // (gone from under him: cleared away by something)
            self.ride.on = None;
            self.ride.last = "out";
            if self.player.car == Some(car) {
                self.player.car = None;
            }
            return;
        };
        if self.player.car != Some(car) {
            // something else took him out of the seat (a cut, a jump, a knock-down): whatever
            // did it let go of the trap, and its driver takes the reins again and drives on
            self.ride.on = None;
            self.ride.last = "out";
            let c = &mut self.cars[i];
            if c.driver == Driver::None && c.ai.is_some() && !c.broken() && !c.wreck {
                c.driver = Driver::Ai;
                c.hb = false;
            }
            return;
        }
        let c = &self.cars[i];
        let (x, z, sp) = (c.x, c.z, c.speed());
        let r = self.ride.on.as_mut().unwrap();
        r.m += (x - r.at.0).hypot(z - r.at.1);
        r.at = (x, z);
        // the trap crashed (a wheel shed) or its driver got down and ran: so does he
        if c.driver != Driver::Ai || c.broken() || c.wreck {
            self.ride_off(if sp > THROWN { "thrown" } else { "down" });
            return;
        }
        // the police after him: the driver wants none of it and puts him down
        if self.heat.level > 0 && !r.down {
            r.down = true;
            self.ride.last = "police";
            self.fx.push(Fx::Toast("THE DRIVER PULLS UP: NOT WITH THE MUSKRA'S ABOUT".into()));
        }
        if r.down && sp < 0.8 {
            let how = if self.heat.level > 0 { "police" } else { "down" };
            self.ride_off(how);
        }
    }

    /// Snapshot fields (`animals_snapshot`; harness/docs/animals.md).
    pub(crate) fn ride_snapshot(&self) -> String {
        let r = self.ride.on.as_ref().filter(|r| self.mount() == Mount::Riding(r.car));
        let c = r.and_then(|r| self.car_index(r.car)).map(|i| &self.cars[i]);
        format!(
            ",\"riding\":{},\"ride_ai\":{},\"ride_m\":{:.1},\"ride_hold\":{},\"ride_last\":\"{}\",\"ride_bark\":\"{}\",\"rides\":{}",
            r.is_some(),
            c.is_some_and(|c| c.driver == Driver::Ai && c.ai.is_some()),
            r.map_or(0.0, |r| r.m),
            (0..self.cars.len()).any(|i| self.ride_halt(i)),
            self.ride.last,
            self.ride.bark,
            self.ride.rides,
        )
    }

    /// Harness: `ride meet`: him stood by the nearside step of the nearest trap with a driver,
    /// a little ahead of it, facing it, so that F asks for a ride.
    pub(crate) fn ride_meet(&mut self) {
        let (px, pz) = (self.player.x, self.player.z);
        let best = (0..self.cars.len()).filter(|&i| self.ride_offered(i)).min_by(|&a, &b| (self.cars[a].x - px).hypot(self.cars[a].z - pz).total_cmp(&(self.cars[b].x - px).hypot(self.cars[b].z - pz)));
        let Some(i) = best else { return };
        let c = &self.cars[i];
        let d = door_local(CarKind::Trap, -1.0);
        let (x, z) = c.local(d.0 - 0.6, d.1 + 1.6);
        let h = (c.x - x).atan2(c.z - z);
        self.stand(x, z, h);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Ai, Input};

    /// He is sat beside somebody else driving a trap.
    fn riding(s: &Sim) -> bool {
        matches!(s.mount(), Mount::Riding(_))
    }

    /// A quiet world with one trap driven along The Front by its own driver (the traffic's AI),
    /// and the player stood by its nearside step.
    fn with_driven_trap() -> (Sim, u32) {
        let mut s = Sim::new(3);
        let n = crate::roads::net();
        let h = n.nearest_where(166.0, -400.0, 40.0, |k, e| e.class.traffic() && n.name(k) == "The Front").expect("The Front");
        let ed = &n.edges[h.edge as usize];
        let (p, hd) = n.lane(h.edge, h.s, true);
        s.player.x = p[0];
        s.player.z = p[1];
        s.world.ensure(p[0], p[1], 10_000);
        s.absorb_fresh_cells();
        s.cars.clear();
        s.humans.clear();
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        let id = s.spawn_car(CarKind::Trap, p[0], p[1], hd, 0);
        let (nn, nc) = crate::world::neighbors(ed.b as i32, 0);
        let next = nn[..nc].iter().find(|k| k.0 != ed.a as i32).map_or(ed.a as i32, |k| k.0);
        let c = s.cars.iter_mut().find(|c| c.id == id).unwrap();
        c.driver = Driver::Ai;
        c.hb = false;
        c.ai = Some(Ai { fi: ed.a as i32, ti: ed.b as i32, ni: next, ..Default::default() });
        let d = door_local(CarKind::Trap, -1.0);
        let (x, z) = c.local(d.0 - 0.5, d.1);
        s.player.x = x;
        s.player.z = z;
        (s, id)
    }

    fn press() -> Input {
        Input { use_pressed: true, ..Default::default() }
    }

    fn run(s: &mut Sim, inp: &Input, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            s.step(inp, 1.0 / 60.0);
            s.humans.clear();
        }
    }

    fn car(s: &Sim, id: u32) -> &crate::sim::Car {
        s.cars.iter().find(|c| c.id == id).unwrap()
    }

    #[test]
    fn f_at_a_driven_trap_gets_him_up_beside_the_driver_who_drives_on() {
        let (mut s, id) = with_driven_trap();
        let heat0 = s.heat.level;
        // let it get going first
        run(&mut s, &Input::default(), 0.05);
        s.step(&press(), 1.0 / 60.0);
        let b = s.player.board.clone().expect("climbing up");
        assert!(b.how == How::Beside && b.side == -1.0, "up at the nearside step, beside the driver");
        let mut t = 0.0;
        while s.player.board.is_some() && t < 5.0 {
            s.step(&Input::default(), 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert!(riding(&s), "sat beside the driver after {t:.1} s");
        let c = car(&s, id);
        assert_eq!(c.driver, Driver::Ai, "the driver still has the reins");
        assert!(c.ai.is_some(), "and his own way to go");
        assert_eq!(s.player.car, Some(id));
        assert_eq!((s.mount().drives(), s.mount().steers(), s.mount().seated()), (None, None, Some(id)), "he is not driving it");
        assert!(s.bark_ask.is_some() || s.ride.bark != "", "the driver says hello");
        // his keys do nothing to it: it goes on along its lanes at its own pace
        let (x0, z0) = (c.x, c.z);
        let inp = Input { fwd: -1.0, strafe: 1.0, jump: true, ..Default::default() };
        run(&mut s, &inp, 8.0);
        let c = car(&s, id);
        let gone = (c.x - x0).hypot(c.z - z0);
        assert!(gone > 20.0, "the trap went on its way: {gone:.1} m in 8 s");
        assert!(s.ride.on.as_ref().unwrap().m > 20.0);
        assert!(riding(&s) && car(&s, id).driver == Driver::Ai);
        // no heat, nothing taken
        assert_eq!(s.heat.level, heat0);
        assert_eq!(s.prompt, "Get down");
    }

    #[test]
    fn f_again_the_driver_pulls_up_and_he_gets_down() {
        let (mut s, id) = with_driven_trap();
        s.step(&press(), 1.0 / 60.0);
        run(&mut s, &Input::default(), 3.0);
        assert!(riding(&s));
        run(&mut s, &Input::default(), 5.0);
        assert!(car(&s, id).speed() > HOP, "trotting on");
        s.step(&press(), 1.0 / 60.0);
        assert!(s.ride.on.as_ref().is_some_and(|r| r.down), "asked to get down: the driver pulls up");
        let mut t = 0.0;
        while (riding(&s) || s.player.board.is_some()) && t < 6.0 {
            s.step(&Input::default(), 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert!(!riding(&s) && s.player.car.is_none() && s.player.board.is_none(), "down after {t:.1} s");
        assert!(s.player.rag.is_none(), "climbed down, not thrown");
        assert_eq!(s.ride.last, "down");
        let c = car(&s, id);
        let (r, f) = c.to_local(s.player.x, s.player.z);
        assert!(r < -0.8 && f.abs() < 3.0, "beside the nearside step: {r:.1}, {f:.1}");
        // and the driver goes on without him
        let (x0, z0) = (c.x, c.z);
        run(&mut s, &Input::default(), 5.0);
        let c = car(&s, id);
        assert!(c.driver == Driver::Ai && (c.x - x0).hypot(c.z - z0) > 10.0, "the trap drives on");
        assert_eq!(s.heat.level, 0);
    }

    #[test]
    fn only_his_own_or_an_empty_trap_is_his_to_drive() {
        // an empty one: F takes the reins, as ever
        let (mut s, id) = with_driven_trap();
        {
            let c = s.cars.iter_mut().find(|c| c.id == id).unwrap();
            c.driver = Driver::None;
            c.ai = None;
            c.hb = true;
        }
        s.step(&press(), 1.0 / 60.0);
        assert!(s.player.board.as_ref().unwrap().how != How::Beside);
        run(&mut s, &Input::default(), 3.0);
        assert_eq!(car(&s, id).driver, Driver::Player);
        assert!(!riding(&s));
        // a driven one is never his: nobody is pulled off it, no crime
        let (mut s, id) = with_driven_trap();
        s.step(&press(), 1.0 / 60.0);
        assert_eq!(car(&s, id).driver, Driver::Ai, "nobody thrown off it");
        run(&mut s, &Input::default(), 3.0);
        assert_eq!(car(&s, id).driver, Driver::Ai);
        assert_eq!(s.heat.level, 0);
        // a car with a driver is still a car: taken, as before
        let (mut s, id) = with_driven_trap();
        s.cars.iter_mut().find(|c| c.id == id).unwrap().kind = CarKind::Hatch;
        s.step(&press(), 1.0 / 60.0);
        assert!(s.player.board.as_ref().unwrap().how != How::Beside);
        assert!(s.heat.level > 0);
    }

    #[test]
    fn a_crash_puts_him_off_and_he_is_not_blamed() {
        let (mut s, id) = with_driven_trap();
        s.step(&press(), 1.0 / 60.0);
        run(&mut s, &Input::default(), 3.0);
        // (on at a trot: not slowed for a junction)
        let mut t = 0.0;
        while car(&s, id).speed() < THROWN + 0.8 && t < 20.0 {
            run(&mut s, &Input::default(), 0.1);
            t += 0.1;
        }
        assert!(riding(&s));
        let sp = car(&s, id).speed();
        assert!(sp > THROWN, "trotting: {sp:.1}");
        // a wheel comes off: the driver gets down, and he goes off the side
        let i = s.cars.iter().position(|c| c.id == id).unwrap();
        s.hurt_car(i, 500.0, false);
        run(&mut s, &Input::default(), 0.1);
        assert!(!riding(&s) && s.player.car.is_none());
        assert!(s.player.rag.is_some(), "thrown off at a trot");
        assert_eq!(s.ride.last, "thrown");
        assert_eq!(s.heat.level, 0, "not his doing");
    }

    #[test]
    fn a_bolting_horse_he_holds_on_to_and_f_jumps_him_off() {
        let (mut s, id) = with_driven_trap();
        s.step(&press(), 1.0 / 60.0);
        run(&mut s, &Input::default(), 3.0);
        s.cars.iter_mut().find(|c| c.id == id).unwrap().bolt = 4.0;
        run(&mut s, &Input::default(), 2.0);
        assert!(riding(&s), "he holds on");
        assert!(car(&s, id).speed() > THROWN);
        s.step(&press(), 1.0 / 60.0);
        assert!(!riding(&s) && s.player.rag.is_some());
        assert_eq!(s.ride.last, "jump");
        assert_eq!(s.heat.level, 0);
    }

    #[test]
    fn with_the_police_after_him_nobody_stops_and_a_ride_ends() {
        // asked: nobody stops
        let (mut s, id) = with_driven_trap();
        s.heat.level = 1;
        s.step(&press(), 1.0 / 60.0);
        assert!(s.player.board.is_none() && s.player.car.is_none());
        assert_eq!(car(&s, id).driver, Driver::Ai, "nor is it taken");
        // riding when they come: the driver pulls up and puts him down
        let (mut s, _) = with_driven_trap();
        s.step(&press(), 1.0 / 60.0);
        run(&mut s, &Input::default(), 6.0);
        assert!(riding(&s));
        s.heat.level = 1;
        s.heat.unseen = -1.0e9;
        s.dispatch_t = 1.0e9;
        let mut t = 0.0;
        while (riding(&s) || s.player.board.is_some()) && t < 8.0 {
            s.step(&Input::default(), 1.0 / 60.0);
            s.humans.clear();
            t += 1.0 / 60.0;
        }
        assert!(!riding(&s) && s.player.car.is_none(), "put down after {t:.1} s");
        assert_eq!(s.ride.last, "police");
    }

    #[test]
    fn taken_out_of_the_seat_by_anything_else_the_driver_drives_on() {
        let (mut s, id) = with_driven_trap();
        s.step(&press(), 1.0 / 60.0);
        run(&mut s, &Input::default(), 3.0);
        assert!(riding(&s));
        // (the harness's `tp`, a story's cut: `stand` lets go of whatever he was in)
        let (x, z) = (s.player.x + 30.0, s.player.z);
        s.stand(x, z, 0.0);
        run(&mut s, &Input::default(), 0.1);
        assert!(!riding(&s) && s.ride.on.is_none());
        assert_eq!(car(&s, id).driver, Driver::Ai, "the driver has the reins again");
    }
}
