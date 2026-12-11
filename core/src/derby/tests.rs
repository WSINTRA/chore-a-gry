use super::round::{Out, COUNT, FINISH, LINEUP, ROUND_MAX};
use super::tally::{on_green, FIELD};
use super::*;
use crate::sim::{Car, CarKind, Driver, Known};
use crate::story::Director;
use crate::world::ground_y;

const DT: f32 = 1.0 / 60.0;

/// The Green with nobody else about, him on it (as the arcade's tests have it).
fn sim() -> Sim {
    let mut s = Sim::new(7);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s.rig().him.x = -30.0;
    s.rig().him.z = -45.0;
    s.rig().him.y = ground_y(-30.0, -45.0);
    s.step(&Input::default(), DT);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s.hour = 14.0;
    s
}

/// A vehicle of a kind stood on The Green (the `k`th spot of a row), him put at its wheel as
/// if he had driven it there; its id.
fn drive_on(s: &mut Sim, kind: CarKind, k: usize) -> u32 {
    let (x, z) = (-52.0 + k as f32 * 5.0, -50.0);
    assert!(on_green(x, z), "{x},{z} is on The Green");
    let id = s.bring_car(kind, x, z, 0.0, 0x8b8f87).id();
    seat(s, id);
    id
}

fn seat(s: &mut Sim, id: u32) {
    let i = s.cars().iter().position(|c| c.id == id).expect("the vehicle");
    s.seat_player(i);
}

/// He gets out and walks off a little way, leaving it where it is.
fn get_out(s: &mut Sim) {
    let p = s.him();
    s.stand(p.x + 3.0, p.z + 3.0, 0.0);
}

/// The count: six vans do nothing, the same van twice is one, a pickup is none, a van driven off
/// the green no longer counts, and the seventh (and only that) brings the field.
#[test]
fn seven_different_vans_on_the_green_and_only_seven() {
    let mut s = sim();
    let mut t = Tally::default();
    let mut vans = vec![];
    for k in 0..6 {
        vans.push(drive_on(&mut s, CarKind::Van, k));
        assert!(!t.tick(&s), "{} vans do nothing", k + 1);
        get_out(&mut s);
    }
    assert_eq!(t.tick(&s), false);
    assert_eq!(t.vans, vans, "six counted, in the order he brought them");
    // the same one again: still six
    seat(&mut s, vans[2]);
    assert!(!t.tick(&s), "the same van twice is one");
    assert_eq!(t.vans.len(), 6);
    get_out(&mut s);
    // a pickup is not a van; nor is the police's carrier
    drive_on(&mut s, CarKind::Pickup, 7);
    assert!(!t.tick(&s), "a pickup does not count");
    get_out(&mut s);
    drive_on(&mut s, CarKind::Swat, 8);
    assert!(!t.tick(&s), "nor the police's carrier");
    get_out(&mut s);
    assert_eq!(t.vans.len(), 6);
    // one driven off the green is forgotten, and counts again when it is back
    s.rig().vehicles.iter_mut().find(|c| c.id == vans[0]).unwrap().z = 40.0;
    assert!(!t.tick(&s));
    assert_eq!(t.vans.len(), 5, "driven off, it no longer counts");
    s.rig().vehicles.iter_mut().find(|c| c.id == vans[0]).unwrap().z = -50.0;
    seat(&mut s, vans[0]);
    assert!(!t.tick(&s));
    assert_eq!(t.vans.len(), 6, "back on, it counts again");
    get_out(&mut s);
    // one of his own does not count
    let own = drive_on(&mut s, CarKind::Van, 9);
    s.rig().vehicles.iter_mut().find(|c| c.id == own).unwrap().own = 2;
    assert!(!t.tick(&s), "his own van is none of it");
    get_out(&mut s);
    // the seventh
    let seventh = drive_on(&mut s, CarKind::Van, 10);
    assert!(t.tick(&s), "the seventh brings the field");
    assert_eq!(t.vans.len(), FIELD);
    assert_eq!(*t.vans.last().unwrap(), seventh);
}

fn car(s: &Sim, id: u32) -> &Car {
    s.car(id).expect("the vehicle")
}

/// DO NO HARM: two ordinary vans and a car, driven into each other and into the world as
/// ever: no banger is about, and what a knock does is what it did (pinned: re-bless by reading
/// the numbers off a run of the code before the change, never off the change itself). A banger
/// put through the same never catches fire, and a knock on its tail hurts it less than one on
/// its nose.
#[test]
fn ordinary_driving_and_crashes_are_as_they_were() {
    let run = |banger: bool| {
        let mut s = sim();
        let a = s.bring_car(CarKind::Van, -40.0, -30.0, std::f32::consts::FRAC_PI_2, 0xb01c1c).id();
        let b = s.bring_car(CarKind::Van, -20.0, -30.0, -std::f32::consts::FRAC_PI_2, 0xe8e6de).id();
        let c = s.bring_car(CarKind::Sedan, -30.0, -20.0, 0.0, 0x1f2f5a).id();
        for id in [a, b, c] {
            let m = s.take_on::<Car>(id).unwrap();
            let v = s.mine(m).unwrap();
            v.stripped = banger.then_some(&super::arena::BANGER);
            v.hb = false;
        }
        seat(&mut s, a);
        let mut hp_seen = vec![];
        for f in 0..(6 * 60) {
            // he drives at the other van, flat out; the car is run into the pair from the side
            let inp = Input { fwd: if f < 150 { 1.0 } else { -1.0 }, ..Input::default() };
            if let Some(v) = s.rig().vehicles.iter_mut().find(|v| v.id == c) {
                if f < 120 {
                    v.throttle = 1.0;
                    v.steer = 0.0;
                }
            }
            s.step(&inp, DT);
            if f % 60 == 59 {
                hp_seen.push([car(&s, a).hp, car(&s, b).hp, car(&s, c).hp]);
            }
        }
        let last = |id: u32| {
            let v = car(&s, id);
            (v.x, v.z, v.h, v.hp, v.burn)
        };
        (hp_seen, [last(a), last(b), last(c)], s.wanted())
    };
    let (hps, ends, wanted) = run(false);
    let fmt = |v: f32| format!("{v:.2}");
    let got: Vec<String> = ends.iter().map(|e| format!("{} {} {} {} {}", fmt(e.0), fmt(e.1), fmt(e.2), fmt(e.3), fmt(e.4))).collect();
    // (none of them is a banger: this is any day's crash; the knocks did hurt)
    assert!(hps.last().is_some_and(|h| h.iter().all(|hp| *hp < 140.0)), "they hit each other: {hps:?}");
    assert_eq!(got, PINNED, "ordinary crashes changed: {got:?}");
    assert_eq!(wanted, PINNED_WANTED);
    // the same as bangers: knocked about the same way, nothing alight, never below nothing
    let (_, ends_b, _) = run(true);
    assert!(ends_b.iter().all(|e| e.4 < 0.0 && e.3 >= 0.0), "a banger never burns: {ends_b:?}");
}

/// What `ordinary_driving_and_crashes_are_as_they_were` pins: where each of the three ends up
/// and how it is (x z heading health fuse), and the police's interest in him.
const PINNED: [&str; 3] = ["-42.15 -30.00 1.57 134.70 -1.00", "-10.70 -30.00 -1.57 131.17 -1.00", "-30.00 -11.28 0.00 85.39 -1.00"];
const PINNED_WANTED: u8 = 0;

/// A banger's knocks by where they land: its nose hurts most, its tail least.
#[test]
fn a_bangers_tail_takes_less_than_its_nose() {
    const BANGER_ENDS: [f32; 3] = super::arena::BANGER.ends;
    assert!(BANGER_ENDS[0] > BANGER_ENDS[1] && BANGER_ENDS[1] > BANGER_ENDS[2]);
}

/// Steps the round (and him, his van driving itself) for at most `secs`, until it is idle again;
/// the parts it went through.
fn play(s: &mut Sim, r: &mut Round, secs: f32) -> Vec<Phase> {
    let d = Director::new("");
    let mut phases = vec![];
    for _ in 0..(secs / DT) as usize {
        let mut inp = Input::default();
        r.keys(s, &mut inp);
        s.step(&inp, DT);
        r.tick(s, &d);
        if phases.last() != Some(&r.phase) {
            phases.push(r.phase);
        }
        if std::env::var("DERBY_DEBUG").is_ok() && (s.time * 60.0) as i64 % 120 == 0 {
            let line: Vec<String> = r.vans.iter().filter_map(|v| s.car(v.car.id()).map(|c| format!("{}{} ({:.0},{:.0}) v{:.1} hp{:.0} th{:.1} st{:.1} {:?}", if v.him { "*" } else { "" }, v.num, c.x, c.z, c.fwd(), c.hp, c.throttle, c.steer, v.out))).collect();
            eprintln!("{:?} {:.0}: {}", r.phase, r.t, line.join(" | "));
        }
        if r.phase == Phase::Idle && phases.len() > 1 {
            break;
        }
    }
    phases
}

/// The whole of it, from the seventh van rolling on: the line-up, the count, the round driven
/// to its end (his van driving itself as the drivers do), the finish and back to play. Whoever
/// wins (it is not fixed), the round ends by its rules: one van left moving, or none, or the
/// judges' call; every van that is out is out by a rule; nothing burns while it runs, the
/// police are not called, and the drivers get out after, him too, leaving the wrecks.
#[test]
fn a_derby_plays_through_to_a_winner() {
    let mut s = sim();
    let mut t = Tally::default();
    for k in 0..FIELD {
        drive_on(&mut s, CarKind::Van, k);
        let fired = t.tick(&s);
        if k + 1 < FIELD {
            assert!(!fired);
            get_out(&mut s);
        } else {
            assert!(fired);
        }
    }
    let field = std::mem::take(&mut t.vans);
    let mut r = Round::default();
    r.auto = true;
    r.begin(&mut s, &field);
    assert_eq!(r.phase, Phase::Lineup);
    assert_eq!(r.vans.len(), FIELD, "the seven are the field");
    assert_eq!(r.vans.iter().filter(|v| v.him).count(), 1, "him in one of them");
    assert!(field.iter().all(|id| car(&s, *id).stripped.is_some()), "all of them bangers");
    let crowd = s.people().iter().filter(|h| h.actor).count();
    assert!(crowd >= super::arena::PEOPLE, "a crowd at the rope: {crowd}");
    let phases = play(&mut s, &mut r, LINEUP + COUNT + ROUND_MAX + FINISH + 10.0);
    assert_eq!(phases, [Phase::Lineup, Phase::Count, Phase::Run, Phase::Finish, Phase::Idle]);
    let left: Vec<&round::Van> = r.vans.iter().filter(|v| v.out.is_none()).collect();
    match r.result {
        // he won: he is the one left moving (or the judges had it his way)
        "him" => assert!(left.iter().any(|v| v.him)),
        // a driver won: one of them is still in
        "other" => assert!(left.iter().any(|v| !v.him)),
        // nobody left
        "none" => assert!(left.is_empty()),
        other => panic!("the round ended as {other:?}"),
    }
    let outs = r.vans.iter().filter(|v| v.out.is_some()).count();
    assert!(outs >= 1, "somebody went out");
    assert!(r.vans.iter().filter_map(|v| v.out).all(|o| matches!(o, Out::Wrecked | Out::Stalled | Out::Left)));
    assert!(r.vans.iter().any(|v| v.dents.iter().any(|d| *d > 0.0)), "it was a derby: dents");
    assert!(s.cars().iter().all(|c| c.burn < 0.0), "nothing burns");
    assert_eq!(s.wanted(), 0, "nobody rang the police");
    assert!(field.iter().filter_map(|id| s.car(*id)).all(|c| c.driver != Driver::Ai), "the drivers out of their vans");
    assert_eq!(r.played, 1);
    // play goes on, on foot: every van of the field a burnt-out shell where it stopped, his too
    assert!(!r.on());
    assert_eq!(s.him().car, None, "he is out of his van");
    assert!(field.iter().filter_map(|id| s.car(*id)).all(|c| c.wreck && c.stripped.is_none()), "seven wrecks, no bangers");
}
