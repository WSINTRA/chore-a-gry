//! The farms' vehicles: every farm has them, each a real vehicle on open ground, the same each
//! visit and gone once taken; F gets him up on the tractor and astride the quad and off again;
//! a trailer is passed by, picked up by a tractor backed onto it, towed and dropped.
use super::*;
use crate::sim::Input;

const DT: f32 = 1.0 / 60.0;

fn farm(name: &str) -> &'static crate::roads::layout::Place {
    crate::roads::net().layout.places.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"))
}

/// A quiet game with him stood at a farm's gate, the farms' vehicles put down.
fn at_farm(name: &str, hour: f32) -> (Sim, Farmyard) {
    let mut s = Sim::new(5);
    s.hour = hour;
    s.spawn_t = 1.0e9;
    let pl = farm(name);
    s.stand(pl.x, pl.z, 0.0);
    s.cars.clear();
    let mut f = Farmyard::default();
    f.tick(&mut s, hour);
    (s, f)
}

/// Steps the game and the farms for `secs`, with the keys held.
fn run(s: &mut Sim, f: &mut Farmyard, inp: &Input, secs: f32, hour: f32) {
    for _ in 0..(secs / DT) as usize {
        s.step(inp, DT);
        f.tick(s, hour);
    }
}

/// The farm vehicles within 90 m of a farm's middle (another farm's yard may be made too).
fn kinds(s: &Sim, pl: &crate::roads::layout::Place) -> Vec<(CarKind, i32, i32, u32, u8)> {
    let mut v: Vec<_> = s.cars.iter().filter(|c| !word_of(c.kind).is_empty() && (c.x - pl.x).hypot(c.z - pl.z) < 90.0).map(|c| (c.kind, (c.x * 10.0).round() as i32, (c.z * 10.0).round() as i32, c.color, c.trim)).collect();
    v.sort_by_key(|k| (k.0 as usize, k.1, k.2));
    v
}

/// Every farm's yard has a tractor, a trailer, the quad and the pickup, each a real vehicle of
/// its kind on open ground, nothing solid where it stands and well clear of the others; the
/// sheep farms with their pens standing have a stock trailer too; and a farm's plan is the same
/// every time it is asked.
#[test]
fn every_farm_has_its_vehicles_on_open_ground() {
    let n = crate::roads::net();
    let farms: Vec<_> = n.layout.places.iter().filter(|p| p.kind == "farm").collect();
    assert!(farms.len() >= 4, "{} farms", farms.len());
    let mut stock = 0;
    for pl in &farms {
        let kit = crate::town::farm_kit(n, pl);
        let again = crate::town::farm_kit(n, pl);
        assert_eq!(kit.iter().map(|k| (k.kit, k.x.to_bits(), k.z.to_bits(), k.h.to_bits(), k.color, k.cab, k.load, k.stock)).collect::<Vec<_>>(), again.iter().map(|k| (k.kit, k.x.to_bits(), k.z.to_bits(), k.h.to_bits(), k.color, k.cab, k.load, k.stock)).collect::<Vec<_>>(), "{}: not the same twice", pl.name);
        for want in [FarmKit::Tractor, FarmKit::Trailer, FarmKit::Quad, FarmKit::Pickup] {
            assert!(kit.iter().any(|k| k.kit == want), "{} has no {want:?}", pl.name);
        }
        stock += kit.iter().filter(|k| k.stock).count();
        let (mut s, _f) = at_farm(&pl.name, 12.0);
        let mine: Vec<&Car> = s.cars.iter().filter(|c| !word_of(c.kind).is_empty() && (c.x - pl.x).hypot(c.z - pl.z) < 90.0).collect();
        assert_eq!(mine.len(), kit.len(), "{}: {} vehicles put down of {}", pl.name, mine.len(), kit.len());
        for c in &mine {
            assert!(c.driver == Driver::None && !c.wreck && c.hp > 0.0);
            assert_eq!(c.unhitched, c.kind == CarKind::Trailer, "only a trailer is passed by");
            for e in [-1.0f32, 0.0, 1.0] {
                let (x, z) = c.local(0.0, e * c.off);
                assert!(!s.world.inside_solid(x, z, 0.3), "{}: the {} is in something solid at ({x:.1}, {z:.1})", pl.name, word_of(c.kind));
                let (mut qx, mut qz) = (x, z);
                s.world.collide_circle(&mut qx, &mut qz, c.rad * 0.8);
                assert!((qx - x).hypot(qz - z) < 0.35, "{}: the {} at ({x:.1}, {z:.1}) stands {:.2} m into something", pl.name, word_of(c.kind), (qx - x).hypot(qz - z));
            }
            for o in &mine {
                assert!(o.id == c.id || (o.x - c.x).hypot(o.z - c.z) > c.rad + o.rad, "{}: the {} and the {} stand in each other", pl.name, word_of(c.kind), word_of(o.kind));
            }
        }
        // left alone, each stays where it was put
        let before = kinds(&s, pl);
        let mut f = _f;
        run(&mut s, &mut f, &Input::default(), 3.0, 12.0);
        assert_eq!(kinds(&s, pl), before, "{}: the vehicles moved by themselves", pl.name);
    }
    assert!(stock >= 1, "no sheep farm has its stock trailer");
}

/// High Rigg Farm: the same vehicles in the same places and paint each visit; the quad he
/// takes is gone for good (and the farmer sees him, by day); by night nobody does.
#[test]
fn a_farms_vehicles_are_the_same_each_visit_and_gone_once_taken() {
    let (mut s, mut f) = at_farm("High Rigg Farm", 12.0);
    let pl = farm("High Rigg Farm");
    let first = kinds(&s, pl);
    assert!(first.len() >= 4, "{first:?}");
    // away (the yard's ground let go) and back
    s.stand(pl.x + 1200.0, pl.z, 0.0);
    run(&mut s, &mut f, &Input::default(), 1.5, 12.0);
    assert!(kinds(&s, pl).is_empty(), "the farm's vehicles are there with its ground gone: {:?}", kinds(&s, pl));
    s.stand(pl.x, pl.z, 0.0);
    run(&mut s, &mut f, &Input::default(), 0.2, 12.0);
    assert_eq!(kinds(&s, pl), first, "not as they were");
    // he takes the quad
    let (heat, q) = (s.heat.level, s.cars.iter().position(|c| c.kind == CarKind::Quad && (c.x - pl.x).hypot(c.z - pl.z) < 90.0).unwrap());
    s.seat_player(q);
    run(&mut s, &mut f, &Input::default(), 0.2, 12.0);
    assert_eq!((f.taken, f.thefts), (1, 1), "taken by day");
    assert!(s.heat.level >= heat.max(1), "the farmer saw nothing");
    // off it, away and back: the others are there, the quad is not
    s.stand(pl.x + 1200.0, pl.z, 0.0);
    run(&mut s, &mut f, &Input::default(), 1.5, 12.0);
    s.stand(pl.x, pl.z, 0.0);
    run(&mut s, &mut f, &Input::default(), 0.2, 12.0);
    let now = kinds(&s, pl);
    assert!(!now.iter().any(|k| k.0 == CarKind::Quad), "the quad is back");
    assert_eq!(now.len(), first.len() - 1);
    // in the small hours nobody is up
    let (mut s, mut f) = at_farm("High Rigg Farm", 2.0);
    let heat = s.heat.level;
    let t = s.cars.iter().position(|c| c.kind == CarKind::Tractor && (c.x - pl.x).hypot(c.z - pl.z) < 90.0).unwrap();
    s.seat_player(t);
    run(&mut s, &mut f, &Input::default(), 0.2, 2.0);
    assert_eq!((f.taken, f.thefts, s.heat.level), (1, 0, heat));
}

/// F by the tractor gets him up on it and F again down; the same astride the quad; F by a
/// trailer does nothing. Each then goes at its own pace.
#[test]
fn he_gets_on_the_tractor_and_the_quad_with_the_use_key() {
    for (kind, top) in [(CarKind::Tractor, tractor::MAX), (CarKind::Quad, quad::MAX)] {
        let (mut s, mut f) = at_farm("High Rigg Farm", 2.0);
        let pl = farm("High Rigg Farm");
        let i = s.cars.iter().position(|c| c.kind == kind && (c.x - pl.x).hypot(c.z - pl.z) < 90.0).unwrap();
        let id = s.cars[i].id;
        let d = door_local(kind, 1.0);
        let (x, z) = s.cars[i].local(d.0 + 0.6, d.1);
        s.cars.retain(|c| c.id == id);
        s.stand(x, z, 0.0);
        run(&mut s, &mut f, &Input { use_pressed: true, ..Default::default() }, DT, 2.0);
        assert!(s.player.board.is_some(), "{kind:?}: F did not start him getting on");
        run(&mut s, &mut f, &Input::default(), 3.0, 2.0);
        assert_eq!(s.player.car, Some(id), "{kind:?}: not on it three seconds after F");
        assert_eq!(f.taken, 1);
        // off it again
        run(&mut s, &mut f, &Input { use_pressed: true, ..Default::default() }, DT, 2.0);
        run(&mut s, &mut f, &Input::default(), 2.0, 2.0);
        assert!(s.player.car.is_none() && s.player.board.is_none(), "{kind:?}: still on it");
        let c = &s.cars[s.car_index(id).unwrap()];
        assert!((s.player.x - c.x).hypot(s.player.z - c.z) < 2.5 && c.driver == Driver::None);
        // out in the open it gets to its pace
        let open = crate::roads::named::find("The Green").expect("no Green");
        s.stand(open.cx, open.cz, 0.0);
        s.cars.clear();
        let id = put(&mut s, &FarmKitSpot { kit: kit_of(kind), x: open.cx, z: open.cz, h: 0.0, color: 1, cab: false, load: false, stock: false });
        let i = s.car_index(id).unwrap();
        s.seat_player(i);
        let mut best = 0.0f32;
        for _ in 0..(3.0 / DT) as usize {
            s.step(&Input { fwd: 1.0, ..Default::default() }, DT);
            f.tick(&mut s, 2.0);
            best = best.max(s.cars[s.car_index(id).unwrap()].speed());
        }
        assert!(best > top * 0.6 && best <= top * 1.02, "{kind:?}: {best} m/s in three seconds (flat out {top})");
    }
    // a trailer: nothing to get on
    let (mut s, mut f) = at_farm("High Rigg Farm", 2.0);
    let pl = farm("High Rigg Farm");
    let i = s.cars.iter().position(|c| c.kind == CarKind::Trailer && (c.x - pl.x).hypot(c.z - pl.z) < 90.0).unwrap();
    let id = s.cars[i].id;
    let (x, z) = s.cars[i].local(1.8, 0.0);
    s.cars.retain(|c| c.id == id);
    s.stand(x, z, 0.0);
    run(&mut s, &mut f, &Input { use_pressed: true, ..Default::default() }, DT, 2.0);
    run(&mut s, &mut f, &Input::default(), 1.0, 2.0);
    assert!(s.player.board.is_none() && s.player.car.is_none(), "he got on a trailer");
}

/// A tractor backed up to a trailer's drawbar picks it up; it follows, its ring on the pin,
/// round a turn; the handbrake held at a standstill drops it, and it stays where it was left.
#[test]
fn a_tractor_picks_up_a_trailer_tows_it_and_drops_it() {
    let mut s = Sim::new(5);
    s.spawn_t = 1.0e9;
    let open = crate::roads::named::find("The Green").expect("no Green");
    s.stand(open.cx, open.cz, 0.0);
    s.cars.clear();
    s.humans.clear();
    let mut f = Farmyard::default();
    let spot = |kit: FarmKit, z: f32| FarmKitSpot { kit, x: open.cx, z: open.cz + z, h: 0.0, color: 1, cab: false, load: true, stock: false };
    let t = put(&mut s, &spot(FarmKit::Tractor, 0.0));
    // the trailer in line behind it, its ring 1.2 m short of the pin
    let (ring, _) = trailer::ring_axle();
    let pin = trailer::pin(CarKind::Tractor).unwrap();
    let r = put(&mut s, &spot(FarmKit::Trailer, pin - 1.2 - ring));
    let ti = s.car_index(t).unwrap();
    s.seat_player(ti);
    run(&mut s, &mut f, &Input::default(), 0.5, 12.0);
    assert!(f.tow.is_none(), "picked up from 1.2 m off");
    // back onto it
    let mut on = false;
    for _ in 0..(4.0 / DT) as usize {
        s.step(&Input { fwd: -1.0, ..Default::default() }, DT);
        f.tick(&mut s, 12.0);
        if f.tow.is_some() {
            on = true;
            break;
        }
    }
    assert!(on, "backed onto the drawbar and nothing happened");
    assert_eq!(f.tow.map(|w| (w.tractor, w.trailer)), Some((t, r)));
    assert!(s.cars[s.car_index(r).unwrap()].trim & trailer::HITCHED != 0);
    // away, and round to the left (a circle on the grass)
    let (mut last, mut went, mut turned) = ({ let c = &s.cars[s.car_index(r).unwrap()]; (c.x, c.z, c.h) }, 0.0f32, 0.0f32);
    for k in 0..(6.0 / DT) as usize {
        s.step(&Input { fwd: 1.0, strafe: if k > 60 { -1.0 } else { 0.0 }, ..Default::default() }, DT);
        f.tick(&mut s, 12.0);
        let (tc, rc) = (&s.cars[s.car_index(t).unwrap()], &s.cars[s.car_index(r).unwrap()]);
        went += (rc.x - last.0).hypot(rc.z - last.1);
        turned += wrap_angle(rc.h - last.2).abs();
        last = (rc.x, rc.z, rc.h);
        let (p, g) = (trailer::pin_at(tc).unwrap(), trailer::ring_at(rc));
        assert!((p.0 - g.0).hypot(p.1 - g.1) < 0.02, "the ring is {:.2} m off the pin", (p.0 - g.0).hypot(p.1 - g.1));
        assert!(wrap_angle(rc.h - tc.h).abs() <= trailer::MAX_BEND + 1e-3);
    }
    assert!(went > 15.0, "the trailer went {went:.1} m");
    assert!(turned > 1.5, "the trailer came round {turned:.2} rad behind the tractor");
    // (round the tractor's tightest circle it trails at a steady bend, well short of folding)
    let (tc, rc) = (&s.cars[s.car_index(t).unwrap()], &s.cars[s.car_index(r).unwrap()]);
    let bend = wrap_angle(rc.h - tc.h).abs();
    assert!((0.4..1.0).contains(&bend), "bent {bend:.2} rad round a steady circle");
    // stopped, the handbrake held: dropped, and left behind
    run(&mut s, &mut f, &Input { jump: true, ..Default::default() }, 3.5, 12.0);
    assert!(f.tow.is_none(), "not dropped");
    let left = { let c = &s.cars[s.car_index(r).unwrap()]; assert!(c.trim & trailer::HITCHED == 0); (c.x, c.z) };
    run(&mut s, &mut f, &Input { fwd: 1.0, ..Default::default() }, 3.0, 12.0);
    let (tc, rc) = (&s.cars[s.car_index(t).unwrap()], &s.cars[s.car_index(r).unwrap()]);
    assert!((rc.x - left.0).hypot(rc.z - left.1) < 0.3 && (tc.x - rc.x).hypot(tc.z - rc.z) > 10.0, "the dropped trailer came too");
    // run into, it is shoved, and never burns
    let i = s.car_index(r).unwrap();
    s.hurt_car(i, 5000.0, true);
    assert!(s.cars[i].burn < 0.0 && !s.cars[i].wreck, "a trailer set alight");
}
