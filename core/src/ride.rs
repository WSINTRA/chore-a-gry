//! Riding along on somebody else's horse and trap. F at a trap with a driver on it does not take
//! it from him: the driver pulls up and shifts along the seat, Ladjo climbs up at the nearside
//! step and sits beside him, and the trap goes on wherever its driver was going (the traffic's
//! own AI, its lanes and turnings, untouched). Ladjo has no reins: the camera is his, nothing
//! else. F again and the driver pulls up for him to get down; at a walk he hops down there and
//! then. No heat, no crime: nothing is taken. The only traps he drives are his own and empty
//! ones (`Sim::try_enter`). Sat there he is `Mount::Riding` (`Sim::mount`), which is what the
//! prompts, the jobs, the gang and the renderer ask; getting up and down is `How::Beside`. The
//! simulation does not call in here: a trap with its own driver is its to know
//! (`Car::gives_rides`) and to have him climb up beside (`try_enter`); it says when he has sat
//! down and when he presses F there (`sim::Event`, heard by `hear`), and reads on the trap
//! itself that he is its guest and whether he has asked to get down (`Car::guest`, which this
//! file sets and takes away). What else is kept of a ride (`Rides`) is this file's own: the
//! simulation holds it for it (`sim::Parts`) and has no field or method for a ride.
//!
//! When it goes wrong he is never the one blamed (the driver has the reins):
//! - the trap sheds a wheel in a crash, or its driver gets down and runs: he gets down too, or
//!   at a trot or more he is thrown off (a tumble, hurt only at a canter);
//! - the horse bolts: he holds on; F while it bolts is a jump off at speed (thrown);
//! - the police after him: no driver stops for him then (a toast says so), and one he is up
//!   beside pulls up and puts him down;
//! - anything else that takes him out of the seat (a story scene's cut, the harness's `tp`, a
//!   knock-down): the driver takes the reins again and drives on.
use crate::sim::{CarKind, Cue, Driver, Event, Fx, How, Known, Mount, Phase, Sim, Step, THROWN, door_local};

/// At this pace or slower (a walk, m/s) he hops down where he is; faster, the driver pulls up.
pub(crate) const HOP: f32 = 2.6;


/// The ride system in the step (`app::systems::STEPS`).
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| update(s, dt))];

/// What the simulation says in the middle of its step that is a ride's (`app::systems::HEARS`):
/// he has sat down beside a driver; F, sat there.
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    match *ev {
        Event::SatBeside(i) => up(s, i),
        Event::GuestUse => use_key(s),
        _ => {}
    }
}

/// Who says the greeting: the trap's driver, a man or a woman (`story/scenes/ride-along.txt`).
pub(crate) const SPEAKERS: [&str; 2] = ["trapman", "trapwoman"];

/// The greetings, by key in that scene (`<n>-<speaker>`).
const GREETINGS: [[&str; 3]; 2] = [["g1-trapman", "g2-trapman", "g3-trapman"], ["g1-trapwoman", "g2-trapwoman", "g3-trapwoman"]];

/// A ride under way: he is sat beside the driver of trap `car`.
#[derive(Clone, Debug)]
struct Ride {
    car: u32,
    /// Seconds since he sat down.
    t: f32,
    /// Metres the trap has gone with him on it.
    m: f32,
    at: (f32, f32),
}

/// Riding along: this file's own, kept with the world (`rides`).
#[derive(Default)]
struct Rides {
    on: Option<Ride>,
    /// How the last ride ended: `down` (the driver pulled up), `hop` (got down at a walk),
    /// `jump` (off at speed), `thrown` (the trap crashed or its driver left it), `police`,
    /// `out` (something else took him out of the seat); `""` before any.
    last: &'static str,
    /// The key of the last greeting asked for (`""` none).
    bark: &'static str,
    /// Rides taken.
    rides: u32,
}

/// Which of `SPEAKERS` drives trap `id`: the look the renderer gives its driver
/// (`trap_driver_look`), a woman's models being 5 and 6.
pub(crate) fn speaker(id: u32) -> usize {
    crate::sim::trap_driver_woman(id) as usize
}

/// The rides, which the simulation keeps for this file (`sim::Parts`): to change.
fn rides(s: &mut Sim) -> &mut Rides {
    s.parts.own()
}

/// The ride under way, if he is on one.
fn under_way(s: &Sim) -> Option<&Ride> {
    s.parts.get::<Rides>()?.on.as_ref()
}

/// How the last ride ended, the last greeting asked for, and the rides taken (`Rides`).
fn told(s: &Sim) -> (&'static str, &'static str, u32) {
    s.parts.get::<Rides>().map_or(("", "", 0), |r| (r.last, r.bark, r.rides))
}

/// He is up and sat beside the driver (`Event::SatBeside`: the end of `How::Beside`).
pub(crate) fn up(s: &mut Sim, i: usize) {
    let (id, x, z) = s.sit_beside(i);
    let r = rides(s);
    r.on = Some(Ride { car: id, t: 0.0, m: 0.0, at: (x, z) });
    r.rides += 1;
    s.show(Fx::Sound { name: "creak", vol: 0.8 });
    // the driver says hello (a line in passing: the story's director plays it, `days.rs`)
    let who = speaker(id);
    let key = GREETINGS[who][(id.wrapping_mul(2246822519) >> 16) as usize % 3];
    if !s.asked.stand_down {
        s.cued().cue(Cue::Bark(SPEAKERS[who], key));
        rides(s).bark = key;
    }
}

/// F while riding (`Event::GuestUse`). At a walk or standing he gets down now; any
/// faster the driver pulls up first; while the horse bolts he jumps.
fn use_key(s: &mut Sim) {
    let Some(c) = s.his_car() else { return };
    let (id, sp, bolting, guest) = (c.id, c.speed(), c.bolt > 0.0, c.guest.is_some());
    if sp <= HOP {
        off(s, if sp < 0.6 { "down" } else { "hop" });
    } else if bolting {
        off(s, "jump");
    } else if guest {
        s.ask_down(id);
    }
}

/// For the renderer: Ladjo is climbing up beside the driver of trap `id`, sat there, or
/// getting down: how long since he began (the driver has shifted along and looks round).
pub fn view(s: &Sim, id: u32) -> Option<f32> {
    if let Some(b) = s.posing().him.board.as_ref().filter(|b| b.how == How::Beside && b.car == id) {
        return Some(if b.leaving { 9.0 } else { b.total });
    }
    under_way(s).filter(|r| r.car == id && s.him().car == Some(id)).map(|r| r.t + 1.0)
}

/// He gets off: `how` as `Rides::last`. Slowly he climbs down at the nearside step (the
/// driver waiting: `halt`); at speed he goes off the side with the trap's way on him,
/// and is thrown into the road.
pub(crate) fn off(s: &mut Sim, how: &'static str) {
    let Some(r) = rides(s).on.take() else { return };
    rides(s).last = how;
    s.set_down(r.car);
}

/// The ride goes on, or ends (the step: `STEPS`).
fn update(s: &mut Sim, dt: f32) {
    let Some(r) = rides(s).on.as_mut() else { return };
    r.t += dt;
    let car = r.car;
    let Some(c) = s.car(car) else {
        // (gone from under him: cleared away by something)
        let r = rides(s);
        r.on = None;
        r.last = "out";
        s.set_down(car);
        return;
    };
    let (x, z, sp) = (c.x, c.z, c.speed());
    // the trap crashed (a wheel shed) or its driver got down and ran: so does he
    let over = c.driver != Driver::Ai || c.broken() || c.wreck;
    let mut down = c.guest.is_some_and(|g| g.down);
    if s.him().car != Some(car) {
        // something else took him out of the seat (a cut, a jump, a knock-down): whatever
        // did it let go of the trap, and its driver takes the reins again and drives on
        let r = rides(s);
        r.on = None;
        r.last = "out";
        s.reins_again(car);
        return;
    }
    let police = s.heat.level > 0;
    let r = rides(s).on.as_mut().unwrap();
    r.m += (x - r.at.0).hypot(z - r.at.1);
    r.at = (x, z);
    if over {
        off(s, if sp > THROWN { "thrown" } else { "down" });
        return;
    }
    // the police after him: the driver wants none of it and puts him down
    if police && !down {
        s.ask_down(car);
        down = true;
        rides(s).last = "police";
        s.show(Fx::Toast("THE DRIVER PULLS UP: NOT WITH THE MUSKRA'S ABOUT".into()));
    }
    if down && sp < 0.8 {
        let how = if police { "police" } else { "down" };
        off(s, how);
    }
}

/// Snapshot fields (after `animals::Animals::snapshot`; harness/docs/animals.md).
pub(crate) fn snapshot(s: &Sim) -> String {
    let r = under_way(s).filter(|r| s.mount() == Mount::Riding(r.car));
    let c = r.and_then(|r| s.car(r.car));
    let (last, bark, rides) = told(s);
    format!(
        ",\"riding\":{},\"ride_ai\":{},\"ride_m\":{:.1},\"ride_hold\":{},\"ride_last\":\"{}\",\"ride_bark\":\"{}\",\"rides\":{}",
        r.is_some(),
        c.is_some_and(|c| c.driver == Driver::Ai && c.ai.is_some()),
        r.map_or(0.0, |r| r.m),
        (0..s.cars().len()).any(|i| s.halts_for_guest(i)),
        last,
        bark,
        rides,
    )
}

/// For a test: the ride is forgotten where he sits (he is aboard a trap that is nobody's ride).
#[cfg(test)]
pub(crate) fn forget(s: &mut Sim) {
    if let Some(r) = rides(s).on.take() {
        if let Some(c) = s.rig().vehicles.iter_mut().find(|c| c.id == r.car) {
            c.guest = None;
        }
    }
}

/// Harness: `ride meet`: him stood by the nearside step of the nearest trap with a driver,
/// a little ahead of it, facing it, so that F asks for a ride.
pub(crate) fn meet(s: &mut Sim) {
    let (px, pz) = (s.him().x, s.him().z);
    let best = s.cars().iter().filter(|c| c.gives_rides()).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)));
    let Some(c) = best else { return };
    let d = door_local(CarKind::Trap, -1.0);
    let (x, z) = c.local(d.0 - 0.6, d.1 + 1.6);
    let h = (c.x - x).atan2(c.z - z);
    s.stand(x, z, h);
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
        s.rig().him.x = p[0];
        s.rig().him.z = p[1];
        s.world.ensure(p[0], p[1], 10_000);
        s.absorb_fresh_cells();
        s.rig().vehicles.clear();
        s.rig().people.clear();
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        let id = s.spawn_car(CarKind::Trap, p[0], p[1], hd, 0);
        let (nn, nc) = crate::world::neighbors(ed.b as i32, 0);
        let next = nn[..nc].iter().find(|k| k.0 != ed.a as i32).map_or(ed.a as i32, |k| k.0);
        let c = s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap();
        c.driver = Driver::Ai;
        c.hb = false;
        c.ai = Some(Ai { fi: ed.a as i32, ti: ed.b as i32, ni: next, ..Default::default() });
        let d = door_local(CarKind::Trap, -1.0);
        let (x, z) = c.local(d.0 - 0.5, d.1);
        s.rig().him.x = x;
        s.rig().him.z = z;
        (s, id)
    }

    fn press() -> Input {
        Input { use_pressed: true, ..Default::default() }
    }

    fn run(s: &mut Sim, inp: &Input, secs: f32) {
        for _ in 0..(secs * 60.0) as usize {
            s.step(inp, 1.0 / 60.0);
            s.rig().people.clear();
        }
    }

    fn car(s: &Sim, id: u32) -> &crate::sim::Car {
        s.cars().iter().find(|c| c.id == id).unwrap()
    }

    #[test]
    fn f_at_a_driven_trap_gets_him_up_beside_the_driver_who_drives_on() {
        let (mut s, id) = with_driven_trap();
        let heat0 = s.heat.level;
        // let it get going first
        run(&mut s, &Input::default(), 0.05);
        s.step(&press(), 1.0 / 60.0);
        let b = s.posing().him.board.clone().expect("climbing up");
        assert!(b.how == How::Beside && b.side == -1.0, "up at the nearside step, beside the driver");
        let mut t = 0.0;
        while s.posing().him.board.is_some() && t < 5.0 {
            s.step(&Input::default(), 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert!(riding(&s), "sat beside the driver after {t:.1} s");
        let c = car(&s, id);
        assert_eq!(c.driver, Driver::Ai, "the driver still has the reins");
        assert!(c.ai.is_some(), "and his own way to go");
        assert_eq!(s.him().car, Some(id));
        assert_eq!((s.mount().drives(), s.mount().steers(), s.mount().seated()), (None, None, Some(id)), "he is not driving it");
        assert!(s.bark_ask.is_some() || told(&s).1 != "", "the driver says hello");
        // his keys do nothing to it: it goes on along its lanes at its own pace
        let (x0, z0) = (c.x, c.z);
        let inp = Input { fwd: -1.0, strafe: 1.0, jump: true, ..Default::default() };
        run(&mut s, &inp, 8.0);
        let c = car(&s, id);
        let gone = (c.x - x0).hypot(c.z - z0);
        assert!(gone > 20.0, "the trap went on its way: {gone:.1} m in 8 s");
        assert!(under_way(&s).unwrap().m > 20.0);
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
        assert!(car(&s, id).guest.is_some_and(|g| g.down), "asked to get down: the driver pulls up");
        let mut t = 0.0;
        while (riding(&s) || s.posing().him.board.is_some()) && t < 6.0 {
            s.step(&Input::default(), 1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert!(!riding(&s) && s.him().car.is_none() && s.posing().him.board.is_none(), "down after {t:.1} s");
        assert!(s.posing().him.rag.is_none(), "climbed down, not thrown");
        assert_eq!(told(&s).0, "down");
        let c = car(&s, id);
        let (r, f) = c.to_local(s.him().x, s.him().z);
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
            let c = s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap();
            c.driver = Driver::None;
            c.ai = None;
            c.hb = true;
        }
        s.step(&press(), 1.0 / 60.0);
        assert!(s.posing().him.board.as_ref().unwrap().how != How::Beside);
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
        s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().kind = CarKind::Hatch;
        s.step(&press(), 1.0 / 60.0);
        assert!(s.posing().him.board.as_ref().unwrap().how != How::Beside);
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
        let i = s.cars().iter().position(|c| c.id == id).unwrap();
        s.hurt_car(i, 500.0, false);
        run(&mut s, &Input::default(), 0.1);
        assert!(!riding(&s) && s.him().car.is_none());
        assert!(s.posing().him.rag.is_some(), "thrown off at a trot");
        assert_eq!(told(&s).0, "thrown");
        assert_eq!(s.heat.level, 0, "not his doing");
    }

    #[test]
    fn a_bolting_horse_he_holds_on_to_and_f_jumps_him_off() {
        let (mut s, id) = with_driven_trap();
        s.step(&press(), 1.0 / 60.0);
        run(&mut s, &Input::default(), 3.0);
        s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().bolt = 4.0;
        run(&mut s, &Input::default(), 2.0);
        assert!(riding(&s), "he holds on");
        assert!(car(&s, id).speed() > THROWN);
        s.step(&press(), 1.0 / 60.0);
        assert!(!riding(&s) && s.posing().him.rag.is_some());
        assert_eq!(told(&s).0, "jump");
        assert_eq!(s.heat.level, 0);
    }

    #[test]
    fn with_the_police_after_him_nobody_stops_and_a_ride_ends() {
        // asked: nobody stops
        let (mut s, id) = with_driven_trap();
        s.heat.level = 1;
        s.step(&press(), 1.0 / 60.0);
        assert!(s.posing().him.board.is_none() && s.him().car.is_none());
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
        while (riding(&s) || s.posing().him.board.is_some()) && t < 8.0 {
            s.step(&Input::default(), 1.0 / 60.0);
            s.rig().people.clear();
            t += 1.0 / 60.0;
        }
        assert!(!riding(&s) && s.him().car.is_none(), "put down after {t:.1} s");
        assert_eq!(told(&s).0, "police");
    }

    #[test]
    fn taken_out_of_the_seat_by_anything_else_the_driver_drives_on() {
        let (mut s, id) = with_driven_trap();
        s.step(&press(), 1.0 / 60.0);
        run(&mut s, &Input::default(), 3.0);
        assert!(riding(&s));
        // (the harness's `tp`, a story's cut: `stand` lets go of whatever he was in)
        let (x, z) = (s.him().x + 30.0, s.him().z);
        s.stand(x, z, 0.0);
        run(&mut s, &Input::default(), 0.1);
        assert!(!riding(&s) && under_way(&s).is_none());
        assert_eq!(car(&s, id).driver, Driver::Ai, "the driver has the reins again");
    }
}
