//! The cars at the kerb: where they stand, how many, and how they come, go, sleep and wake.
use super::*;

/// Kerb spots by the district's pattern and the road's class: (metres of road, cars).
fn density() -> HashMap<(String, Class), (f32, usize)> {
    let n = roads::net();
    let mut m: HashMap<(String, Class), (f32, usize)> = HashMap::new();
    for e in 0..n.edges.len() as u32 {
        let ed = &n.edges[e as usize];
        let (mid, _) = ed.at(ed.len * 0.5);
        let Some(d) = n.layout.district_at(mid) else { continue };
        let v = m.entry((format!("{:?}", n.layout.districts[d].pattern), ed.class)).or_default();
        v.0 += ed.len;
        v.1 += edge_spots(e).len();
    }
    m
}

#[test]
fn terraced_streets_are_lined_with_cars_and_estates_are_not() {
    let m = density();
    let per = |p: &str, c: Class| m.get(&(p.to_string(), c)).map_or(0.0, |v| v.1 as f32 / v.0 * 100.0);
    let mut rows: Vec<_> = m.iter().map(|(k, v)| (k.0.clone(), k.1, v.0, v.1)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    for r in rows.iter().filter(|r| r.3 > 0) {
        println!("{:10} {:8} {:7.0} m {:5} cars {:5.1} per 100 m of road", r.0, r.1.key(), r.2, r.3, r.3 as f32 / r.2 * 100.0);
    }
    // both kerbs of 100 m hold about 40 cars nose to tail; less the junctions, the terraces want
    // well over half of that
    let terr = per("Terraces", Class::Terrace);
    assert!(terr > 13.0, "terraces {terr}");
    assert!(per("Estate", Class::Estate) < terr * 0.3);
    assert!(per("Centre", Class::Street) > per("Estate", Class::Estate));
    let main = ["Terraces", "Centre", "Estate", "Works", "Front", "Avenues"].iter().map(|p| per(p, Class::Main)).fold(0.0, f32::max);
    assert!(main < per("Centre", Class::Street), "main roads have fewer");
    // and the odd wreck, on some terraced streets
    let wrecks: usize = (0..roads::net().edges.len() as u32).map(|e| edge_spots(e).iter().filter(|s| s.wreck).count()).sum();
    println!("{wrecks} burnt-out wrecks");
    assert!(wrecks > 5);
}

#[test]
fn kerb_cars_keep_out_of_the_lanes_off_the_corners_and_off_each_other() {
    let n = roads::net();
    let mut seen = 0;
    for e in 0..n.edges.len() as u32 {
        let ed = &n.edges[e as usize];
        let spots = edge_spots(e);
        assert_eq!(spots, edge_spots(e), "the same every time");
        for sp in &spots {
            seen += 1;
            let hit = n.nearest_where(sp.x, sp.z, 12.0, |k, _| k == e).expect("on its edge");
            // a van in the lane goes by
            // (the circles `collide_cars` sees: a van's reach is its width x 0.56)
            assert!(hit.off.abs() - sp.kind.spec().w * 0.56 >= ed.class.lane() + CarKind::Van.spec().w * 0.56 + 0.25, "edge {e}: a car in the lane at {:.1},{:.1}", sp.x, sp.z);
            assert!(hit.s > ed.ta + 8.5 && hit.s < ed.len - ed.tb - 8.5, "edge {e}: a car on the corner at {:.1},{:.1}", sp.x, sp.z);
        }
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                let d = (a.x - b.x).hypot(a.z - b.z);
                assert!(d >= (a.kind.spec().len + b.kind.spec().len) * 0.5 + 0.5, "edge {e}: two cars on one place at {:.1},{:.1}", a.x, a.z);
            }
        }
    }
    assert!(seen > 1000, "{seen}");
    // a cell's spots are those of the edges that stand in it
    let (ci, cj) = cell_of(-200.0, -650.0);
    let a = kerb_spots(ci, cj);
    assert!(!a.is_empty() && a.iter().all(|s| cell_of(s.x, s.z) == (ci, cj)));
    assert_eq!(a, kerb_spots(ci, cj));
}

fn run(s: &mut Sim, secs: f32) {
    for _ in 0..(secs * 60.0) as usize {
        s.step(&Input::default(), 1.0 / 60.0);
    }
}

#[test]
fn kerb_cars_come_and_go_with_the_player_and_the_traffic_goes_round_them() {
    let mut s = Sim::new(7);
    // Staithe Bank's terraces
    s.stand(-200.0, -650.0, 0.0);
    run(&mut s, 1.0);
    let near = s.cars.iter().filter(|c| c.kerb).count();
    println!("{} cars at the kerb round Staithe Bank, {} in all, {} traffic", near, s.cars.len(), s.cars.iter().filter(|c| c.driver == Driver::Ai).count());
    assert!(near > 60, "{near}");
    assert!(s.cars.iter().filter(|c| c.kerb).all(|c| (c.x + 200.0).hypot(c.z + 650.0) < DROP_R + 1.0));
    assert!(s.cars.iter().filter(|c| c.kerb).all(|c| c.asleep), "nothing has touched them yet");
    // two minutes of traffic: it goes round them
    let ids: Vec<u32> = s.cars.iter().filter(|c| c.kerb).map(|c| c.id).collect();
    let mut told: Vec<u32> = vec![];
    for f in 0..120 * 60 {
        s.step(&Input::default(), 1.0 / 60.0);
        if std::env::var("KERB_DEBUG").is_ok() {
            if let Some(k) = s.cars.iter().find(|c| c.kerb && !c.asleep && ids.contains(&c.id) && !told.contains(&c.id)) {
                told.push(k.id);
                let (kx, kz) = (k.x, k.z);
                println!("frame {f}: kerb car {} {:?} woke at {:.1},{:.1} h {:.2}", k.id, k.kind, kx, kz, k.h);
                for c in s.cars.iter().filter(|c| !c.kerb && (c.x - kx).hypot(c.z - kz) < 9.0) {
                    let a = c.ai.as_ref();
                    println!("  {:?} {:?} at {:.1},{:.1} h {:.2} v {:.1} rev {:.1} ignore {:.1} panic {:.1} chase {:?} street {:?}", c.kind, c.driver, c.x, c.z, c.h, c.fwd(), c.rev, a.map_or(0.0, |a| a.ignore), a.map_or(0.0, |a| a.panic), a.map(|a| a.chase), crate::world::street_at(c.x, c.z));
                }
            }
        }
    }
    let hit: Vec<(f32, f32)> = s.cars.iter().filter(|c| c.kerb && !c.asleep && ids.contains(&c.id)).map(|c| (c.x, c.z)).collect();
    assert!(hit.is_empty(), "traffic ran into kerb cars at {hit:?}");
    let ai = s.cars.iter().filter(|c| c.driver == Driver::Ai).count();
    assert!(ai >= 8, "the traffic still comes ({ai})");
    // far off, they are taken away, and none are made out there
    s.stand(-1000.0, 205.0, 0.0);
    run(&mut s, 1.0);
    assert!(s.cars.iter().filter(|c| c.kerb).all(|c| (c.x + 1000.0).hypot(c.z - 205.0) < SPAWN_R + 1.0));
}

#[test]
fn a_kerb_car_can_be_taken_and_its_place_stays_empty() {
    let mut s = Sim::new(7);
    s.stand(-200.0, -650.0, 0.0);
    run(&mut s, 0.5);
    // one with room in front of it to drive out
    let clear = |s: &Sim, i: usize| {
        let c = &s.cars[i];
        !s.cars.iter().any(|o| o.id != c.id && {
            let (r, f) = c.to_local(o.x, o.z);
            f > 0.0 && f < 9.0 && r.abs() < 2.4
        })
    };
    let i = (0..s.cars.len()).filter(|&i| s.cars[i].kerb && s.cars[i].asleep && !s.cars[i].wreck && clear(&s, i)).min_by(|&a, &b| (s.cars[a].x + 200.0).hypot(s.cars[a].z + 650.0).total_cmp(&(s.cars[b].x + 200.0).hypot(s.cars[b].z + 650.0))).expect("a car at the kerb");
    let (id, x0, z0) = (s.cars[i].id, s.cars[i].x, s.cars[i].z);
    s.player.x = x0;
    s.player.z = z0;
    s.mount_nearest();
    assert_eq!(s.player.car, Some(id));
    let inp = Input { fwd: 1.0, ..Default::default() };
    for _ in 0..120 {
        s.step(&inp, 1.0 / 60.0);
    }
    let c = s.cars.iter().find(|c| c.id == id).unwrap();
    assert!(!c.asleep && c.perch == 0.0 && (c.x - x0).hypot(c.z - z0) > 2.0, "it drives off the kerb");
    run(&mut s, 1.0);
    assert!(!s.cars.iter().any(|c| c.id != id && c.kerb && (c.x - x0).hypot(c.z - z0) < 1.5), "nothing is put in its place");
}

#[test]
fn a_kerb_wreck_is_cold_and_stays() {
    let mut s = Sim::new(7);
    // stand by the wrecks on the streets until one is there as a car
    let n = roads::net();
    let mut found = None;
    for w in (0..n.edges.len() as u32).flat_map(edge_spots).filter(|sp| sp.wreck).take(8) {
        s.stand(w.x + 6.0, w.z, 0.0);
        run(&mut s, 0.5);
        if let Some(c) = s.cars.iter().find(|c| c.kerb && c.wreck && (c.x - w.x).hypot(c.z - w.z) < 0.5) {
            found = Some(c.id);
            break;
        }
    }
    let id = found.expect("a wreck at the kerb");
    let c = s.cars.iter().find(|c| c.id == id).unwrap();
    assert!(c.asleep && c.wreck_t >= crate::fx::WRECK_SMOULDER);
    let id = c.id;
    // it is not cleared away, and it stays cold (past the smoulder: no flames, no smoke, `fx.rs`)
    run(&mut s, crate::fx::WRECK_GONE - crate::fx::WRECK_SMOULDER + 5.0);
    let c = s.cars.iter().find(|c| c.id == id).expect("the wreck is still there");
    assert!(c.wreck_t >= crate::fx::WRECK_SMOULDER && c.wreck_t < crate::fx::WRECK_GONE);
    // nobody can get into it
    let i = s.cars.iter().position(|c| c.id == id).unwrap();
    s.player.x = s.cars[i].x + 2.0;
    s.player.z = s.cars[i].z;
    s.mount_nearest();
    assert_ne!(s.player.car, Some(id));
}

/// Prints, for the districts the `parked` scenario looks at, their longest streets with where to
/// stand and which way they run (`cargo test -p chore_core --release parked_streets -- --ignored --nocapture`).
#[test]
#[ignore]
fn parked_streets() {
    let n = roads::net();
    for (dist, class) in [("Staithe Bank", Class::Terrace), ("Kiln Garth", Class::Terrace), ("Langrigg Rows", Class::Terrace), ("Whinney Garth Estate", Class::Estate), ("Whinney Garth Estate", Class::Street), ("Skelby Town Centre", Class::Street), ("Carr Lane Estate", Class::Estate)] {
        let mut best: Vec<(f32, u32)> = vec![];
        for e in 0..n.edges.len() as u32 {
            let ed = &n.edges[e as usize];
            let (mid, _) = ed.at(ed.len * 0.5);
            if ed.class == class && n.layout.district_at(mid).is_some_and(|d| n.layout.districts[d].name == dist) {
                best.push((ed.len - ed.ta - ed.tb, e));
            }
        }
        best.sort_by(|a, b| b.0.total_cmp(&a.0));
        for &(l, e) in best.iter().take(3) {
            let ed = &n.edges[e as usize];
            let (p, d) = ed.at(ed.ta + (ed.len - ed.ta - ed.tb) * 0.5);
            let (a, _) = ed.at(ed.ta + 12.0);
            let sp = edge_spots(e);
            println!("{dist:22} {:16} edge {e:5} {l:4.0} m  mid {:7.1} {:7.1}  start {:7.1} {:7.1}  heading {:.3}  spots {} wrecks {}", n.name(e), p[0], p[1], a[0], a[1], d[0].atan2(d[1]), sp.len(), sp.iter().filter(|s| s.wreck).count());
        }
    }
}
