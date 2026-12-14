//! Taking a police car: with its officers in it or with nobody in it, it brings the police.
use super::*;

/// A town with nobody in it but him, and one vehicle of `kind` beside him with `driver` at the
/// wheel (its officers with it). Returns the sim and the vehicle's index.
fn by_a(kind: CarKind, driver: Driver) -> (Sim, usize) {
    let mut s = Sim::new(5);
    s.cars.clear();
    s.humans.clear();
    s.spawn_t = 1.0e9;
    let (x, z) = (s.player.x, s.player.z);
    let id = s.spawn_car(kind, x + 2.6, z, 0.0, 0);
    let i = s.car_index(id).unwrap();
    s.cars[i].driver = driver;
    if driver == Driver::Ai {
        s.cars[i].ai = Some(Ai::default());
        s.cars[i].officers = if kind == CarKind::Swat { 4 } else { 2 };
    }
    (s, i)
}

/// A police car (or armed response's) taken with nobody in it, its officers out on foot or
/// parked up, is two stars, as one taken from its officers is, and is called in (the police
/// know where he is for `REPORTED_CAR`). A car of anybody else's with nobody in it is no crime.
#[test]
fn an_empty_police_car_taken_is_two_stars() {
    for kind in [CarKind::Police, CarKind::Swat] {
        for driver in [Driver::Ai, Driver::None] {
            let (mut s, _) = by_a(kind, driver);
            s.try_enter();
            assert!(s.player.board.is_some(), "{kind:?} ({driver:?}): F gets him in");
            assert!(s.heat.level >= 2, "{kind:?} ({driver:?}): taken, heat {}", s.heat.level);
            assert!(s.heat.told >= REPORTED_CAR, "{kind:?} ({driver:?}): called in, told {}", s.heat.told);
        }
    }
    let (mut s, _) = by_a(CarKind::Hatch, Driver::None);
    s.try_enter();
    assert!(s.player.board.is_some());
    assert_eq!(s.heat.level, 0, "a parked car of nobody's is no crime");
}

/// The officers out of an emptied police car, stood a few metres off, go for him when he takes
/// it: by the time he is in it one is at it.
#[test]
fn the_officers_by_an_empty_police_car_go_for_him_when_he_takes_it() {
    let (mut s, i) = by_a(CarKind::Police, Driver::None);
    let (cx, cz) = (s.cars[i].x, s.cars[i].z);
    let mut ids = vec![];
    for (dx, dz) in [(6.0, 7.0), (-5.0, 8.0)] {
        let k = s.spawn_human(HKind::Cop, cx + dx, cz + dz);
        ids.push(s.humans[k].id);
    }
    let near = |s: &Sim| ids.iter().filter_map(|id| s.humans.iter().find(|h| h.id == *id)).map(|h| (h.x - s.player.x).hypot(h.z - s.player.z)).fold(f32::MAX, f32::min);
    let d0 = near(&s);
    s.try_enter();
    for _ in 0..(3 * 30) {
        s.step(&Input::default(), 1.0 / 30.0);
    }
    assert!(s.heat.level >= 1, "the heat held while they are by him: {}", s.heat.level);
    let d1 = near(&s);
    assert!(d1 < d0 - 2.0, "an officer came for him: {d0:.1} m to {d1:.1} m");
}
