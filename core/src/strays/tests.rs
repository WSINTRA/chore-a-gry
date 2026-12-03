//! The stray dogs: where they live, how they go about, and that nothing ever hurts them.
use super::*;
use crate::sim::{CarKind, Input};

const DT: f32 = 1.0 / 30.0;

/// A game with him stood where `goto strays` puts him (by the haunt nearest `near`), the pack
/// there come on.
fn at_haunt(near: (f32, f32)) -> (Sim, usize) {
    let mut s = Sim::new(8);
    let (k, h) = haunts().iter().enumerate().min_by(|a, b| (a.1.x - near.0).hypot(a.1.z - near.1).total_cmp(&(b.1.x - near.0).hypot(b.1.z - near.1))).unwrap();
    s.rig().him.x = h.x;
    s.rig().him.z = h.z;
    let (x, z, hd) = viewpoint(&s).unwrap();
    s.stand(x, z, hd);
    s.world.ensure(x, z, 10_000);
    s.absorb_fresh_cells();
    s.step(&Input::default(), DT);
    (s, k)
}

/// Everything the dogs must never be: on a carriageway for more than two seconds, in a
/// building, under a vehicle.
fn check(s: &Sim, what: &str) {
    for d in of(s).dogs() {
        assert!(d.off_t <= 2.0, "{what}: a dog {:.1} s on the road or in a wall at {:.1}, {:.1} ({:?})", d.off_t, d.x, d.z, d.act);
        assert!(!s.world.inside_solid(d.x, d.z, 0.05), "{what}: a dog in a building at {:.1}, {:.1}", d.x, d.z);
        assert_eq!(d.hit, 0, "{what}: a dog under a vehicle at {:.1}, {:.1}", d.x, d.z);
    }
}

#[test]
fn packs_live_in_the_terraces_and_estates_not_the_centre_the_fields_or_the_docks() {
    let n = roads::net();
    let hs = haunts();
    println!("{} haunts, {} dogs", hs.len(), hs.iter().map(|h| h.dogs as u32).sum::<u32>());
    assert!(hs.len() >= 6 && hs.len() <= 40, "{} haunts", hs.len());
    let mut names = std::collections::BTreeSet::new();
    for h in hs {
        let ed = &n.edges[h.e as usize];
        assert!(matches!(ed.class, Class::Terrace | Class::Alley | Class::Estate), "a haunt on a {:?}", ed.class);
        let d = n.layout.district_at([h.x, h.z]).expect("a haunt out of town");
        let dist = &n.layout.districts[d];
        assert!(!dist.name.contains("Centre") && !dist.name.contains("Front"), "a haunt in {}", dist.name);
        assert!((1..=3).contains(&h.dogs));
        assert!(!crate::town::graze_ok([h.x, h.z], (0, 0), true, 0.0), "a haunt on grazing");
        names.insert(dist.name.clone());
    }
    println!("{names:?}");
    for want in ["Staithe Bank", "Kiln Garth"] {
        assert!(names.contains(want), "no pack in {want}: {names:?}");
    }
    assert!(names.iter().any(|n| n.contains("Estate")), "no pack on an estate");
    // three coats about, and the terrier smaller
    let s = at_haunt((-250.0, -700.0)).0;
    assert!(of(&s).dogs().count() >= 1);
    let coats: std::collections::BTreeSet<u8> = hs.iter().enumerate().flat_map(|(_, h)| (0..h.dogs as usize).map(move |i| ((h.seed >> (12 + 3 * i)) % 3) as u8)).collect();
    assert_eq!(coats.len(), 3);
}

#[test]
fn they_trot_the_back_streets_sniff_sit_and_lie_never_on_the_road_or_in_a_wall_or_under_a_wheel() {
    // a few haunts: Staithe Bank, Kiln Garth, an estate
    let mut acts = std::collections::BTreeSet::new();
    let mut crossed = 0;
    for near in [(-250.0, -700.0), (-760.0, -650.0), (-700.0, 0.0), (-150.0, -400.0)] {
        let (mut s, _) = at_haunt(near);
        s.hour = 13.0;
        let ids: Vec<(u32, f32, f32)> = of(&s).dogs().map(|d| (d.id, d.x, d.z)).collect();
        assert!(!ids.is_empty(), "no pack came on by {near:?}");
        // he stands back and watches (well out of their way); the town's traffic goes by
        s.rig().him.x += 70.0;
        s.rig().him.z += 70.0;
        let mut was_road = vec![false; 0];
        let mut went = 0.0f32;
        for k in 0..(150.0 / DT) as usize {
            s.step(&Input::default(), DT);
            check(&s, &format!("by {near:?} at {:.1} s", k as f32 * DT));
            for d in of(&s).dogs() {
                acts.insert(d.act.key());
                if let Some((_, x, z)) = ids.iter().find(|i| i.0 == d.id) {
                    went = went.max((d.x - x).hypot(d.z - z));
                }
            }
            let now: Vec<bool> = of(&s).dogs().map(|d| on_carriageway(d.x, d.z)).collect();
            if now.len() == was_road.len() {
                crossed += now.iter().zip(&was_road).filter(|(a, b)| **a && !**b).count();
            }
            was_road = now;
        }
        assert!(went > 10.0, "nobody went anywhere by {near:?}: {went:.1} m at most");
    }
    println!("acts {acts:?}, roads crossed {crossed}");
    for want in ["trot", "sniff", "sit"] {
        assert!(acts.contains(want), "never `{want}`: {acts:?}");
    }
    assert!(crossed >= 1, "they never crossed a road");
}

#[test]
fn they_bark_at_him_keep_off_scatter_when_he_runs_at_them_and_come_back() {
    let (mut s, _) = at_haunt((-250.0, -700.0));
    let (lx, lz) = {
        let d = &of(&s).packs.iter().min_by(|a, b| (a.dogs[0].x - s.him().x).hypot(a.dogs[0].z - s.him().z).total_cmp(&(b.dogs[0].x - s.him().x).hypot(b.dogs[0].z - s.him().z))).unwrap().dogs[0];
        (d.x, d.z)
    };
    // he walks up to within five metres of the leader: barked at, kept off
    let (dx, dz) = (s.him().x - lx, s.him().z - lz);
    let l = dx.hypot(dz);
    s.rig().him.x = lx + dx / l * 5.0;
    s.rig().him.z = lz + dz / l * 5.0;
    let (mut barking, mut closest) = (0, 99.0f32);
    let b0 = of(&s).barks;
    for k in 0..(5.0 / DT) as usize {
        s.step(&Input::default(), DT);
        check(&s, "barking");
        barking = barking.max(of(&s).dogs().filter(|d| d.act == Act::Bark).count());
        if k > 45 {
            closest = closest.min(of(&s).dogs().map(|d| (d.x - s.him().x).hypot(d.z - s.him().z)).fold(99.0, f32::min));
        }
    }
    assert!(barking >= 1, "nobody barked");
    assert!(of(&s).barks > b0, "no bark heard");
    assert!(closest > 3.2, "a dog came to {closest:.1} m of him");
    assert!(s.shown().iter().any(|f| matches!(f, Fx::SoundAt { name: "bark" | "yap", .. })) || of(&s).barks > b0);
    // he runs at them: they scatter, flat out
    let i = of(&s).packs.iter().position(|p| p.dogs.iter().any(|d| d.act == Act::Bark)).unwrap();
    let id = of(&s).packs[i].dogs[0].id;
    let mut top = 0.0f32;
    for _ in 0..(1.2 / DT) as usize {
        let d = of(&s).dogs().find(|d| d.id == id).unwrap();
        let (dx, dz) = (d.x - s.him().x, d.z - s.him().z);
        let l = dx.hypot(dz).max(0.1);
        s.rig().him.x += dx / l * 7.5 * DT;
        s.rig().him.z += dz / l * 7.5 * DT;
        s.step(&Input::default(), DT);
        check(&s, "scattering");
        top = top.max(of(&s).dogs().map(|d| d.speed).fold(0.0, f32::max));
    }
    assert!(of(&s).packs.iter().any(|p| p.scatters > 0), "they did not scatter");
    assert!(top > 5.0, "they only made {top:.1} m/s");
    // he walks off: they settle and come back to their street
    s.rig().him.x += 60.0;
    let mut back = false;
    for _ in 0..(40.0 / DT) as usize {
        s.step(&Input::default(), DT);
        check(&s, "coming back");
        if of(&s).dogs().all(|d| !matches!(d.act, Act::Scatter | Act::Hide | Act::Back | Act::Bark)) {
            back = true;
        }
    }
    assert!(back, "they never came back: {:?}", of(&s).dogs().map(|d| d.act).collect::<Vec<_>>());
}

#[test]
fn they_chase_a_trap_going_by_and_give_up_and_the_horse_never_bolts() {
    let mut chased = false;
    for near in [(-250.0, -700.0), (-760.0, -650.0), (-150.0, -400.0), (-700.0, 0.0), (-10.0, -650.0)] {
        let (mut s, _) = at_haunt(near);
        // the pack beside a road with traffic, and him well back
        let Some(i) = (0..of(&s).packs.len()).find(|i| roads::net().nearest_where(of(&s).packs[*i].dogs[0].x, of(&s).packs[*i].dogs[0].z, 14.0, |_, ed| ed.class.traffic()).is_some()) else { continue };
        let (lx, lz) = (of(&s).packs[i].dogs[0].x, of(&s).packs[i].dogs[0].z);
        s.rig().him.x = lx + 60.0;
        s.rig().him.z = lz + 60.0;
        let before = s.cars().len();
        // (the nearest pack to him is this one)
        s.rig().him.x = lx + 30.0;
        with(&mut s, |st, s| command(st, s, &["trap", "30"]));
        if s.cars().len() == before {
            continue;
        }
        let trap = s.cars().last().unwrap().id;
        let mut chasing = 0;
        for _ in 0..(25.0 / DT) as usize {
            s.step(&Input::default(), DT);
            check(&s, "chasing");
            chasing = chasing.max(of(&s).dogs().filter(|d| d.act == Act::Chase).count());
            if let Some(c) = s.cars().iter().find(|c| c.id == trap) {
                assert_eq!(c.bolt, 0.0, "the horse bolted");
                assert!(c.hp >= 80.0 - 1e-3, "the trap was knocked");
            }
        }
        if chasing == 0 {
            continue;
        }
        chased = true;
        assert!(of(&s).packs[i].chases >= 1);
        // they gave it up
        assert!(of(&s).dogs().all(|d| d.act != Act::Chase), "still chasing after 25 s");
        break;
    }
    assert!(chased, "no pack chased a trap");
}

#[test]
fn traffic_brakes_for_a_dog_in_the_road_and_never_runs_one_over() {
    let (mut s, _) = at_haunt((-250.0, -700.0));
    // a dog stood in the lane, a car coming at it
    let n = roads::net();
    let (i, e) = (0..of(&s).packs.len()).find_map(|i| n.nearest_where(of(&s).packs[i].dogs[0].x, of(&s).packs[i].dogs[0].z, 14.0, |_, ed| ed.class.traffic()).map(|h| (i, h))).expect("a pack by a road");
    let ed = &n.edges[e.edge as usize];
    let s0 = e.s.clamp(ed.ta + 30.0, ed.len - ed.tb - 5.0);
    let (p, hd) = n.lane(e.edge, s0, true);
    let (q, _) = n.lane(e.edge, s0 - 25.0, true);
    s.rig().him.x = p[0] + 50.0;
    for d in mine(&mut s).packs[i].dogs.iter_mut() {
        (d.x, d.z) = (p[0], p[1]);
        d.act = Act::Sit;
        d.t = 30.0;
    }
    let id = s.spawn_car(CarKind::Hatch, q[0], q[1], hd, 0);
    let ed2 = &n.edges[e.edge as usize];
    if let Some(c) = s.rig().vehicles.iter_mut().find(|c| c.id == id) {
        c.driver = Driver::Ai;
        c.vx = hd.sin() * 8.0;
        c.vz = hd.cos() * 8.0;
        let next = n.nodes[ed2.b as usize].out.iter().map(|o| n.edges[o.0 as usize].other(ed2.b)).find(|k| *k != ed2.a).unwrap_or(ed2.a);
        c.ai = Some(crate::sim::Ai { fi: ed2.a as i32, ti: ed2.b as i32, ni: next as i32, ..Default::default() });
    }
    let mut slowest = 99.0f32;
    for _ in 0..(6.0 / DT) as usize {
        // (they stay sat in the lane: a pack whose haunt is near gets up and trots to the kerb
        // before the car is near, and then there is nothing to brake for; which pack comes first
        // here moves with the network's edge numbers)
        for d in mine(&mut s).packs[i].dogs.iter_mut() {
            (d.x, d.z) = (p[0], p[1]);
            d.act = Act::Sit;
            d.t = 30.0;
        }
        s.step(&Input::default(), DT);
        for d in of(&s).dogs() {
            assert_eq!(d.hit, 0, "a dog under the car");
        }
        if let Some(c) = s.cars().iter().find(|c| c.id == id) {
            slowest = slowest.min(c.speed());
        }
    }
    assert!(slowest < 4.0, "the car never slowed for the dogs: {slowest:.1} m/s");
}

#[test]
fn a_story_scenes_set_is_cleared_of_them_and_they_keep_out() {
    let (mut s, _) = at_haunt((-250.0, -700.0));
    assert!(of(&s).dogs().count() >= 1);
    let d0 = of(&s).dogs().next().map(|d| (d.x, d.z)).unwrap();
    // a scene's cut set round the first dog: gone at once
    s.closed.push((d0.0, d0.1, 14.0, false));
    cue(&mut s, &[d0], 14.0, true);
    assert!(!of(&s).dogs().any(|d| (d.x - d0.0).hypot(d.z - d0.1) < 14.0), "a dog left in the set");
    // and none come into it, nor come on in it, while it plays
    for _ in 0..(60.0 / DT) as usize {
        s.step(&Input::default(), DT);
        assert!(!of(&s).dogs().any(|d| (d.x - d0.0).hypot(d.z - d0.1) < 14.0), "a dog walked into the set");
    }
    s.closed.clear();
}

#[test]
fn the_story_director_clears_strays_from_a_cut_scenes_set() {
    use crate::story::Director;
    for id in ["02-the-green", "05-crossing-over"] {
        let mut sim = Sim::new(20266);
        let mut d = Director::default();
        assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
        // a pack right where he stands as the scene opens
        let (px, pz) = (sim.him().x, sim.him().z);
        let k = haunts().iter().enumerate().min_by(|a, b| (a.1.x - px).hypot(a.1.z - pz).total_cmp(&(b.1.x - px).hypot(b.1.z - pz))).unwrap().0;
        let mut st = sim.parts.lend::<Strays>();
        if let Some(mut p) = pack_at(&sim, &mut st, k, true) {
            // (on the pavement by him)
            let w = way_at(px, pz).unwrap();
            for (j, dg) in p.dogs.iter_mut().enumerate() {
                let q = walk_point(w.e, w.s + 2.0 * j as f32, w.side);
                (dg.x, dg.z) = (q[0], q[1]);
                (dg.tx, dg.tz) = (q[0], q[1]);
                dg.way = w;
            }
            st.packs.push(p);
        }
        sim.parts.back(st);
        let mut in_set = 0;
        for _ in 0..(40.0 / DT) as usize {
            sim.step(&Input::default(), DT);
            d.update(&mut sim.cued(), DT);
            // none in a cut's set or a conversation's ground in view
            in_set += of(&sim).dogs().filter(|g| in_keep(&sim, g.x, g.z, 0.0) && sim.in_sight(g.x, g.z, 1.0)).count();
            check(&sim, id);
        }
        assert_eq!(in_set, 0, "{id}: strays in the scene's set in view {in_set} times");
    }
}

/// The strays take nothing from the town: with a pack about and without, the game's dice, its
/// ids and its people come out the same (the traffic too, but for a car braking for a dog).
#[test]
fn they_take_nothing_from_the_traffic_or_the_people() {
    let run = |off: bool| {
        let mut s = Sim::new(8);
        mine(&mut s).off = off;
        let h = haunts()[0];
        s.rig().him.x = h.x;
        s.rig().him.z = h.z;
        let (x, z, hd) = viewpoint(&s).unwrap();
        s.stand(x, z, hd);
        s.world.ensure(x, z, 10_000);
        s.absorb_fresh_cells();
        for _ in 0..(20.0 / DT) as usize {
            s.step(&Input::default(), DT);
        }
        let people: Vec<(u32, i32, i32)> = s.people().iter().map(|h| (h.id, (h.x * 100.0) as i32, (h.z * 100.0) as i32)).collect();
        let cars: Vec<u32> = s.cars().iter().map(|c| c.id).collect();
        ((s.rngs.traffic.0, s.rngs.peds.0, s.rngs.police.0), s.id(), people, cars, of(&s).dogs().count())
    };
    let (with, without) = (run(false), run(true));
    assert!(with.4 > 0 && without.4 == 0);
    assert_eq!(with.0, without.0, "the game's dice differ");
    assert_eq!(with.1, without.1, "the ids differ");
    assert_eq!(with.3, without.3, "different traffic came and went");
    assert_eq!(with.2, without.2, "the people differ");
}

/// Every haunt in the town, two minutes each with the traffic going by (`--ignored`: a soak).
#[test]
#[ignore]
fn soak_every_haunt() {
    let mut worst = 0.0f32;
    for (k, h) in haunts().iter().enumerate() {
        let (mut s, _) = at_haunt((h.x, h.z));
        s.hour = 10.0 + k as f32 * 0.4;
        s.rig().him.x += 70.0;
        s.rig().him.z += 70.0;
        for f in 0..(120.0 / DT) as usize {
            s.step(&Input::default(), DT);
            check(&s, &format!("haunt {k} at {:.1} s", f as f32 * DT));
            worst = worst.max(of(&s).dogs().map(|d| d.off_t).fold(0.0, f32::max));
        }
    }
    println!("longest on a road {worst:.2} s");
}

/// A pack's doings printed (`--ignored --nocapture`; `HAUNT=k` or `NEAR=x,z`, `SECS`, `ROAD=1`
/// for only the dogs on a road): for looking into what a dog did.
#[test]
#[ignore]
fn debug_trace() {
    let mut near: Vec<f32> = std::env::var("NEAR").unwrap_or("-760,-650".into()).split(',').map(|v| v.parse().unwrap()).collect();
    let hk: Option<usize> = std::env::var("HAUNT").ok().and_then(|v| v.parse().ok());
    if let Some(k) = hk {
        near = vec![haunts()[k].x, haunts()[k].z];
    }
    let (mut s, k) = at_haunt((near[0], near[1]));
    s.hour = hk.map_or(13.0, |k| 10.0 + k as f32 * 0.4);
    let h = haunts()[k];
    println!("haunt {k} e {} {:?} at {:.0},{:.0} dogs {}", h.e, roads::net().edges[h.e as usize].class, h.x, h.z, h.dogs);
    s.rig().him.x += 70.0;
    s.rig().him.z += 70.0;
    let secs: f32 = std::env::var("SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(60.0);
    for f in 0..(secs / DT) as usize {
        s.step(&Input::default(), DT);
        let road_only = std::env::var("ROAD").is_ok();
        if f % if road_only { 3 } else { 15 } == 0 {
            for p in &of(&s).packs {
                for d in p.dogs.iter().filter(|d| !road_only || d.off_t > 0.0) {
                    println!(
                        "t {:.1} pack {} id {} {:?} at {:.1},{:.1} sp {:.1} t {:.1} -> {:.1},{:.1} way e{} s{:.1} side{} fwd{} cross {} road {} off {:.1}",
                        f as f32 * DT, p.haunt, d.id - ID_BASE, d.act, d.x, d.z, d.speed, d.t, d.tx, d.tz, d.way.e,
                        d.way.s, d.way.side, d.way.fwd, d.crossing, on_carriageway(d.x, d.z), d.off_t
                    );
                }
            }
        }
    }
}
