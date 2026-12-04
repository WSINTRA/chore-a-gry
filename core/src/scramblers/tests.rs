//! The scramblers: where the bikes are (few, and never in the traffic), where the lads ride and
//! when, and what happens when one is knocked off or Ladjo comes off.
use super::*;
use crate::roads::layout::Pattern;
use crate::sim::Input;

const DT: f32 = 1.0 / 30.0;

/// A quiet game at midday, nothing on the roads, with him stood `d` m off rec `k`'s middle.
fn by_rec(k: usize, d: f32) -> Sim {
    let mut s = Sim::new(5);
    s.hour = 12.0;
    let r = &recs()[k];
    s.rig().vehicles.clear();
    s.rig().people.clear();
    s.spawn_t = 1.0e9;
    s.stand(r.x, r.z + d, std::f32::consts::PI);
    s.rig().vehicles.retain(|c| c.is_moto());
    s
}

fn steps(s: &mut Sim, secs: f32) {
    for _ in 0..(secs / DT) as usize {
        s.step(&Input::default(), DT);
    }
}

/// Three recs, each found on the map, in a council estate, with two to four lads to it; and
/// the building site's stripped ground, last, on its field.
#[test]
fn the_lads_ride_on_recs_in_the_estates() {
    let lay = &crate::roads::net().layout;
    assert_eq!(recs().len(), RECS.len() + 1, "a rec missing from the map");
    let site = recs().last().unwrap();
    assert!(site.site && (2..=4).contains(&site.riders) && site.rx > 8.0 && site.rz > 8.0, "the site's ground: a loop of {:.0} by {:.0} m", site.rx * 2.0, site.rz * 2.0);
    assert!(crate::town::site_spots::on_site(site.x, site.z) && lay.areas.iter().any(|a| a.kind == "newbuild" && a.name == site.name));
    for r in recs().iter().filter(|r| !r.site) {
        assert!((2..=4).contains(&r.riders), "{}: {} lads", r.name, r.riders);
        let d = lay.district_at([r.x, r.z]).unwrap_or_else(|| panic!("{} is in no district", r.name));
        let dist = &lay.districts[d];
        assert!(matches!(dist.pattern, Pattern::Estate) || dist.name.contains("Estate"), "{} is in {} (not an estate)", r.name, dist.name);
        assert!(r.rx > 15.0 && r.rz > 15.0, "{}: a loop of {:.0} by {:.0} m", r.name, r.rx * 2.0, r.rz * 2.0);
    }
}

/// Bikes are rare: a handful left about the town, far apart, each on open ground (nothing solid
/// where it stands), and the traffic never has one.
#[test]
fn bikes_are_few_far_apart_and_never_in_the_traffic() {
    assert!((3..=6).contains(&DUMPS.len()), "{} bikes left about", DUMPS.len());
    for (k, a) in DUMPS.iter().enumerate() {
        for b in &DUMPS[k + 1..] {
            assert!((a.x - b.x).hypot(a.z - b.z) > 250.0, "{} and {} are close together", a.what, b.what);
        }
    }
    let mut s = Sim::new(5);
    lads(&mut s).dumps = vec![(None, false, None); DUMPS.len()];
    for (k, d) in DUMPS.iter().enumerate() {
        s.rig().town.ensure(d.x, d.z, 10_000);
        let (x, z) = with(&mut s, |st, s| st.dump_spot(s, k)).unwrap_or_else(|| panic!("{}: no open ground near ({:.1}, {:.1})", d.what, d.x, d.z));
        assert!((x - d.x).hypot(z - d.z) < 12.0, "{}: left {:.1} m from its spot", d.what, (x - d.x).hypot(z - d.z));
        for f in [-1.0f32, 0.0, 1.0] {
            let (wx, wz) = (x + d.h.sin() * f, z + d.h.cos() * f);
            assert!(!s.world().inside_solid(wx, wz, 0.3), "{}: in something solid at ({:.1}, {:.1})", d.what, wx, wz);
        }
        println!("{}: ({:.1}, {:.1}), {}", d.what, x, z, crate::town::hard_ground(x, z));
    }
    // (nor the traffic, however long it runs)
    s.hour = 3.0;
    for _ in 0..600 {
        s.step(&Input::default(), DT);
        assert!(!s.cars().iter().any(|c| c.is_moto() && c.driver == Driver::Ai), "a bike in the traffic");
    }
}

/// A bike left at its spot is there when he comes by, and gone for good once ridden off.
#[test]
fn a_left_bike_is_there_until_somebody_rides_it_off() {
    let mut s = Sim::new(5);
    s.hour = 12.0;
    let d = &DUMPS[0];
    // (stood with his back to it: it comes on out of sight)
    s.stand(d.x - 16.0, d.z, -std::f32::consts::FRAC_PI_2);
    s.step(&Input::default(), DT);
    s.look_along(std::f32::consts::FRAC_PI_2 + std::f32::consts::PI);
    steps(&mut s, 0.5);
    let at = kept(&s).dumps[0].2.expect("the first spot was not found");
    let i = s.cars().iter().position(|c| c.is_moto() && (c.x - at.0).hypot(c.z - at.1) < 1.0).expect("no bike at the first spot");
    assert_eq!(s.cars()[i].driver, Driver::None);
    let near: Vec<(f32, f32)> = s.cars().iter().filter(|c| c.is_moto()).map(|c| (c.x, c.z)).collect();
    assert_eq!(near.len(), 1, "one bike left there, and none else about: {near:?}");
    s.mount_nearest();
    assert!(s.player_car().is_some_and(|i| s.cars()[i].is_moto()), "not on the bike");
    steps(&mut s, 0.2);
    assert_eq!((kept(&s).dumps[0].0, kept(&s).dumps[0].1), (None, true), "the spot is not empty for good");
}

/// By day, near a rec, its lads are out on it and stay on it riding round; they go when he goes
/// away; at night nobody comes out. On the building site's ground they are out only once the
/// works have shut.
#[test]
fn the_lads_come_out_by_day_ride_round_and_go_when_he_leaves() {
    for k in 0..recs().len() {
        let mut s = by_rec(k, 150.0);
        let r = &recs()[k];
        if r.site {
            steps(&mut s, 0.2);
            assert!(kept(&s).riders.is_empty(), "{}: lads out with the works open", r.name);
            s.hour = 18.0;
        }
        steps(&mut s, 0.2);
        assert_eq!(kept(&s).riders.len(), r.riders as usize, "{}: lads out", r.name);
        let start: Vec<(f32, f32)> = kept(&s).riders.iter().map(|q| { let c = &s.cars()[s.car_index(q.bike.id()).unwrap()]; (c.x, c.z) }).collect();
        let mut went = vec![0.0f32; start.len()];
        let mut last = start.clone();
        for _ in 0..(20.0 / DT) as usize {
            s.step(&Input::default(), DT);
            for (j, q) in kept(&s).riders.iter().enumerate() {
                let c = &s.cars()[s.car_index(q.bike.id()).unwrap()];
                went[j] += (c.x - last[j].0).hypot(c.z - last[j].1);
                last[j] = (c.x, c.z);
                assert!(((c.x - r.x) / (r.rx * 1.9)).hypot((c.z - r.z) / (r.rz * 1.9)) < 1.0, "{}: a lad off the rec at {:.1}, {:.1}", r.name, c.x, c.z);
            }
        }
        assert_eq!(kept(&s).riders.len(), r.riders as usize, "{}: a lad came off by himself", r.name);
        for w in &went {
            assert!(*w > 80.0, "{}: a lad rode only {:.0} m in 20 s ({:?})", r.name, w, went);
        }
        // (inland of the building site: east of it is the sea)
        s.stand(if r.site { r.x - 600.0 } else { r.x + 600.0 }, r.z, 0.0);
        steps(&mut s, 0.2);
        assert!(kept(&s).riders.is_empty() && !s.cars().iter().any(|c| c.is_moto() && c.driver == Driver::Ai), "{}: lads still out with him gone", r.name);
    }
    let mut s = by_rec(0, 150.0);
    s.hour = 23.0;
    lads(&mut s).riders.clear();
    for c in s.rig().vehicles.iter_mut().filter(|c| c.is_moto()) {
        c.dead = true;
    }
    lads(&mut s).out = vec![];
    steps(&mut s, 0.5);
    assert!(kept(&s).riders.is_empty(), "lads out at night");
}

/// A lad on a bike that is shot comes off it, is up again as himself, and comes for him; his
/// bike is left for the taking, and stealing a lad's bike with F is a crime.
#[test]
fn a_lad_knocked_off_comes_for_him_and_leaves_his_bike() {
    let mut s = by_rec(0, 40.0);
    steps(&mut s, 0.5);
    let id = kept(&s).riders[0].bike.id();
    let i = s.car_index(id).unwrap();
    let look = s.cars()[i].rider.unwrap();
    s.hurt_car(i, 10.0, true);
    let i = s.car_index(id).unwrap();
    assert!(s.cars()[i].rider.is_none() && s.cars()[i].driver == Driver::None, "still on it");
    let h = s.people().iter().find(|h| h.look == look).expect("he is not on foot");
    let hid = h.id;
    assert!(h.rag.is_some(), "he was not knocked off");
    assert!(s.heat.level >= 1, "knocking him off was no crime");
    steps(&mut s, 4.0);
    assert!(crate::fight::of(&s).fighter(hid).is_some(), "he did not come for him");
    assert_eq!(kept(&s).offs, 1);
    // the others are riled
    assert!(kept(&s).riders.iter().all(|r| r.mode == Mode::Buzz || r.mode == Mode::Lap));
}

/// A hard knock on a bike throws him off it: he is in a heap, hurt, and the bike is down.
#[test]
fn a_hard_knock_throws_him_off() {
    let mut s = Sim::new(5);
    s.rig().vehicles.clear();
    let (x, z) = (-1000.0, 205.0);
    s.stand(x, z, 0.0);
    let id = s.spawn_car(CarKind::Moto, x + 3.0, z, 0.0, MOTO_COLORS[0]);
    s.mount_nearest();
    let i = s.car_index(id).unwrap();
    assert_eq!(s.him().car, Some(id));
    s.rig().vehicles[i].vz = 14.0;
    s.rig().vehicles[i].knock = moto::THROW + 4.0;
    let hp = s.posing().him.hp;
    s.step(&Input::default(), DT);
    assert!(s.him().car.is_none() && s.posing().him.rag.is_some(), "not thrown off");
    assert!(s.posing().him.hp < hp, "not hurt");
    steps(&mut s, 2.0);
    let i = s.car_index(id).unwrap();
    assert!(s.cars()[i].down > 0.9, "the bike is not down");
    assert_eq!(kept(&s).thrown, 1);
    // a knock under the mark is ridden out
    let mut s = Sim::new(5);
    s.rig().vehicles.clear();
    s.stand(x, z, 0.0);
    let id = s.spawn_car(CarKind::Moto, x + 3.0, z, 0.0, MOTO_COLORS[0]);
    s.mount_nearest();
    let i = s.car_index(id).unwrap();
    s.rig().vehicles[i].knock = moto::THROW - 2.0;
    s.step(&Input::default(), DT);
    assert_eq!(s.him().car, Some(id), "thrown by a small knock");
}
