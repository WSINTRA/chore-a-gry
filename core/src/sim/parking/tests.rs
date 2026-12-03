//! The cars at the kerb: where they stand, how many, and how they come, go, sleep and wake.
use crate::footing::{self, Asker, Hint};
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
    let hit = two_minutes_of_traffic(&mut s, 7, std::env::var("KERB_DEBUG").is_ok());
    assert!(hit.is_empty(), "traffic ran into kerb cars at {hit:?}");
    let ai = s.cars.iter().filter(|c| c.driver == Driver::Ai).count();
    assert!(ai >= 8, "the traffic still comes ({ai})");
    // far off, they are taken away, and none are made out there
    s.stand(-1000.0, 205.0, 0.0);
    run(&mut s, 1.0);
    assert!(s.cars.iter().filter(|c| c.kerb).all(|c| (c.x + 1000.0).hypot(c.z - 205.0) < SPAWN_R + 1.0));
}

/// Two minutes of traffic past the kerb cars standing now: where it woke (hit) any of them.
fn two_minutes_of_traffic(s: &mut Sim, seed: u32, debug: bool) -> Vec<(f32, f32)> {
    let ids: Vec<u32> = s.cars.iter().filter(|c| c.kerb).map(|c| c.id).collect();
    let mut told: Vec<u32> = vec![];
    for f in 0..120 * 60 {
        s.step(&Input::default(), 1.0 / 60.0);
        if debug {
            if let Some(k) = s.cars.iter().find(|c| c.kerb && !c.asleep && ids.contains(&c.id) && !told.contains(&c.id)) {
                told.push(k.id);
                let (kx, kz) = (k.x, k.z);
                println!("seed {seed} frame {f}: kerb car {} {:?} woke at {:.1},{:.1} h {:.2}", k.id, k.kind, kx, kz, k.h);
                for c in s.cars.iter().filter(|c| !c.kerb && (c.x - kx).hypot(c.z - kz) < 9.0) {
                    let a = c.ai.as_ref();
                    println!("  {:?} {:?} at {:.1},{:.1} h {:.2} v {:.1} rev {:.1} ignore {:.1} panic {:.1} chase {:?} street {:?}", c.kind, c.driver, c.x, c.z, c.h, c.fwd(), c.rev, a.map_or(0.0, |a| a.ignore), a.map_or(0.0, |a| a.panic), a.map(|a| a.chase), crate::world::street_at(c.x, c.z));
                }
            }
        }
    }
    s.cars.iter().filter(|c| c.kerb && !c.asleep && ids.contains(&c.id)).map(|c| (c.x, c.z)).collect()
}

/// V29: the same two minutes round Staithe Bank on sixteen seeds (slow: `-- --ignored`): no kerb
/// car is hit, in Back Staithe Street's dead end or anywhere.
#[test]
#[ignore]
fn kerb_cars_are_not_hit_on_any_of_sixteen_seeds() {
    let debug = std::env::var("KERB_DEBUG").is_ok();
    let mut bad = vec![];
    // (KERB_SEEDS=a-b sweeps others)
    let (a, b) = std::env::var("KERB_SEEDS").ok().and_then(|v| v.split_once('-').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))).unwrap_or((0u32, 16u32));
    for seed in a..b {
        let mut s = Sim::new(seed);
        s.stand(-200.0, -650.0, 0.0);
        run(&mut s, 1.0);
        let hit = two_minutes_of_traffic(&mut s, seed, debug);
        println!("seed {seed}: {} hit {hit:?}", hit.len());
        if !hit.is_empty() {
            bad.push((seed, hit));
        }
    }
    assert!(bad.is_empty(), "kerb cars hit: {bad:?}");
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
    assert!(!c.asleep && c.rest.is_none() && (c.x - x0).hypot(c.z - z0) > 2.0, "it drives off the kerb");
    run(&mut s, 1.0);
    assert!(!s.cars.iter().any(|c| c.id != id && c.kerb && (c.x - x0).hypot(c.z - z0) < 1.5), "nothing is put in its place");
}

/// A job's vehicle being driven past (the chored gry's trap taken home) leaves the kerb cars it
/// goes by where they are; one left standing gets room only from cars made after it, and no
/// parked car is ever taken away in view.
#[test]
fn a_job_vehicle_going_by_takes_no_kerb_car_away() {
    let mut s = Sim::new(7);
    s.stand(-200.0, -650.0, 0.0);
    run(&mut s, 0.5);
    let k = (0..s.cars.len()).filter(|&i| s.cars[i].kerb && s.cars[i].asleep).min_by(|&a, &b| (s.cars[a].x + 200.0).hypot(s.cars[a].z + 650.0).total_cmp(&(s.cars[b].x + 200.0).hypot(s.cars[b].z + 650.0))).expect("a kerb car");
    let (kid, kx, kz, kh) = (s.cars[k].id, s.cars[k].x, s.cars[k].z, s.cars[k].h);
    // a job's van driven along beside it, 3 m out in the road, the camera with it
    let (rx, rz) = (-kh.cos() * 3.0, kh.sin() * 3.0);
    let id = s.spawn_car(CarKind::Van, kx + rx, kz + rz, kh, 0xe8e6de);
    let j = s.cars.iter().position(|c| c.id == id).unwrap();
    s.cars[j].job = true;
    s.cars[j].driver = Driver::Player;
    s.player.x = kx + rx;
    s.player.z = kz + rz;
    for _ in 0..60 {
        s.parking_tick(0.25, false);
        s.cars.retain(|c| !c.dead);
    }
    assert!(s.cars.iter().any(|c| c.id == kid), "the kerb car it went by is still there");
    // left standing, it gets its room, but only once the camera is off the kerb car
    let j = s.cars.iter().position(|c| c.id == id).unwrap();
    s.cars[j].driver = Driver::None;
    s.cam.pos = v3(kx, 2.0, kz + 30.0);
    s.cam.target = v3(kx, 1.0, kz);
    s.parking_tick(0.25, false);
    s.cars.retain(|c| !c.dead);
    assert!(s.cars.iter().any(|c| c.id == kid), "not while it is in view");
    s.cam.pos = v3(kx, 2.0, kz + 30.0);
    s.cam.target = v3(kx, 1.0, kz + 60.0);
    s.parking_tick(0.25, false);
    s.cars.retain(|c| !c.dead);
    assert!(!s.cars.iter().any(|c| c.id == kid), "a job's vehicle left standing gets room");
    // (the shell moves the camera; here it is put where he is, looking along the street)
    s.cam.pos = v3(s.player.x, 2.0, s.player.z);
    s.cam.target = v3(s.player.x + kh.sin(), 1.0, s.player.z + kh.cos());
    run(&mut s, 2.0);
    assert_eq!(s.parking.gone_in_sight, 0);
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
    assert!(c.asleep && c.wreck_t >= crate::sim::WRECK_SMOULDER);
    let id = c.id;
    // it is not cleared away, and it stays cold (past the smoulder: no flames, no smoke, `fx.rs`)
    run(&mut s, crate::sim::WRECK_GONE - crate::sim::WRECK_SMOULDER + 5.0);
    let c = s.cars.iter().find(|c| c.id == id).expect("the wreck is still there");
    assert!(c.wreck_t >= crate::sim::WRECK_SMOULDER && c.wreck_t < crate::sim::WRECK_GONE);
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

// ---------------------------------------------------------------------------------------------
// Wheels on what is drawn under them
// ---------------------------------------------------------------------------------------------

/// The drawn surfaces of a tile (road, kerb, pavement, verge, sites) as triangles, for rays down.
struct Drawn {
    tris: Vec<[V3; 3]>,
}

impl Drawn {
    fn of(ci: i32, cj: i32) -> Drawn {
        let (_, p) = crate::town::gen_cell(ci, cj);
        let mut tris = vec![];
        let mut add = |g: &crate::meshgen::Geo| {
            for t in &g.t {
                tris.push(t.0.map(|k| g.v[k as usize].position));
            }
        };
        add(&p.solid);
        for (_, g) in &p.tex {
            add(g);
        }
        Drawn { tris }
    }

    /// Only the triangles near (x, z).
    fn near(&self, x: f32, z: f32, r: f32) -> Drawn {
        let tris = self.tris.iter().filter(|[a, b, c]| a.x.min(b.x).min(c.x) < x + r && a.x.max(b.x).max(c.x) > x - r && a.z.min(b.z).min(c.z) < z + r && a.z.max(b.z).max(c.z) > z - r).copied().collect();
        Drawn { tris }
    }

    /// The highest drawn surface at (x, z) no higher than `top`, or the ground if nothing is
    /// drawn there.
    fn y(&self, x: f32, z: f32, top: f32) -> f32 {
        let mut best = f32::MIN;
        for [a, b, c] in &self.tris {
            let d = (b.z - c.z) * (a.x - c.x) + (c.x - b.x) * (a.z - c.z);
            if d.abs() < 1e-9 {
                continue;
            }
            let l1 = ((b.z - c.z) * (x - c.x) + (c.x - b.x) * (z - c.z)) / d;
            let l2 = ((c.z - a.z) * (x - c.x) + (a.x - c.x) * (z - c.z)) / d;
            let l3 = 1.0 - l1 - l2;
            if l1 < -1e-4 || l2 < -1e-4 || l3 < -1e-4 {
                continue;
            }
            let y = l1 * a.y + l2 * b.y + l3 * c.y;
            if y <= top && y > best {
                best = y;
            }
        }
        if best == f32::MIN { crate::world::ground_y(x, z) } else { best }
    }
}

/// Each wheel of a kind of car in the model's frame: the middle of its tread at the bottom, its
/// half width (across the car, along the model's z) and its radius.
fn wheel_feet(kind: CarKind) -> Vec<(V3, f32, f32)> {
    let models = crate::meshgen::car_models(kind as usize);
    let mut out = vec![];
    for m in models.iter().filter(|m| m.name.starts_with("wheel_")) {
        let pts: Vec<V3> = m.geo.v.iter().map(|v| v.position + m.pivot).collect();
        let lo = pts.iter().fold(V3::repeat(f32::MAX), |a, p| a.inf(p));
        let hi = pts.iter().fold(V3::repeat(f32::MIN), |a, p| a.sup(p));
        let mid = (lo + hi) * 0.5;
        out.push((v3(mid.x, lo.y, mid.z), (hi.z - lo.z) * 0.5, (hi.y - lo.y) * 0.5));
    }
    out
}

/// One wheel's measure: how far the bottom of its tread is above the highest surface under its
/// footprint (negative: sunk into it), how far that surface steps across the footprint (a
/// kerb's face inside the tyre), and where it is.
#[derive(Debug, Clone, Copy)]
struct Foot {
    gap: f32,
    step: f32,
    at: V3,
}

/// Measures every wheel of a car posed as the renderer poses it (a wreck by its rims: its tyres
/// are flat).
fn measure(c: &Car, d: &Drawn) -> Vec<Foot> {
    let (pos, rot) = crate::render::car_frame(c);
    let feet = wheel_feet(c.kind);
    let r = feet.iter().map(|f| f.2).fold(0.0, f32::max);
    let (at, turn) = crate::render::model_set(c, r);
    let d = d.near(c.x, c.z, 4.0);
    let mut out = vec![];
    for (i, (w, hw, r)) in feet.into_iter().enumerate() {
        // (a wreck still at the kerb is let down on its rims by `Car::rest`, unless it is up on
        // bricks where its wheels were; a moved one by `model_set`)
        let lift = if !c.wreck || c.bricks { 0.0 } else if c.rest.is_some() { wreck_sink(c.id, i, r) } else { 0.3 * r };
        let mut ys = vec![];
        let mut bottom = f32::MAX;
        let mut mid = V3::zeros();
        // the tread's footprint: across the tyre, and 12 cm fore and aft
        for (dx, dz) in [(0.0f32, 0.0f32), (-0.12, -1.0), (0.12, -1.0), (-0.12, 1.0), (0.12, 1.0), (0.0, -1.0), (0.0, 1.0), (-0.12, 0.0), (0.12, 0.0)] {
            let p = pos + rot * (at + turn * (w + v3(dx, lift, dz * hw * 0.9)));
            if dx == 0.0 && dz == 0.0 {
                mid = p;
            }
            bottom = bottom.min(p.y);
            ys.push(d.y(p.x, p.z, p.y + r));
        }
        let top = ys.iter().fold(f32::MIN, |a, &b| a.max(b));
        let low = ys.iter().fold(f32::MAX, |a, &b| a.min(b));
        out.push(Foot { gap: bottom - top, step: top - low, at: mid });
    }
    out
}

/// Every kerb car of a district's cells, made as the simulation makes them.
fn district_cars(name: &str) -> Vec<(Car, (i32, i32))> {
    let n = roads::net();
    let mut cells: Vec<(i32, i32)> = vec![];
    for e in 0..n.edges.len() as u32 {
        for sp in edge_spots(e) {
            if n.layout.district_at([sp.x, sp.z]).is_some_and(|d| n.layout.districts[d].name == name) {
                let k = cell_of(sp.x, sp.z);
                if !cells.contains(&k) {
                    cells.push(k);
                }
            }
        }
    }
    let mut s = Sim::new(7);
    let mut out = vec![];
    for k in cells {
        for sp in kerb_spots(k.0, k.1) {
            s.cars.clear();
            s.spawn_kerb_car(&sp);
            out.push((s.cars.pop().unwrap(), k));
        }
    }
    out
}

/// Every kerb car of a few districts, each wheel against what is drawn under it: the bottom of
/// its tread within 3 cm of the surface, and no kerb's face inside the tyre.
/// (`cargo test -p chore_core --release kerb_wheels -- --nocapture`)
#[test]
fn kerb_wheels_stand_on_what_is_under_them() {
    let mut bad = vec![];
    let mut all: Vec<f32> = vec![];
    for k in [CarKind::Hatch, CarKind::Mini, CarKind::Sedan, CarKind::Van, CarKind::Sports, CarKind::Jeep] {
        println!("{k:?} {:?}", wheel_feet(k).iter().map(|f| format!("{:.3},{:.3},{:.3} hw {:.3} r {:.3}", f.0.x, f.0.y, f.0.z, f.1, f.2)).collect::<Vec<_>>());
    }
    for dist in ["Staithe Bank", "Kiln Garth", "Whinney Garth Estate", "Skelby Town Centre"] {
        let cars = district_cars(dist);
        let mut tiles: HashMap<(i32, i32), Drawn> = HashMap::new();
        let (mut worst, mut stepped, mut n) = (0.0f32, 0usize, 0usize);
        for (c, k) in &cars {
            // (a road's stretch is drawn by the tile its middle is in: the tiles round it too)
            let mut d = Drawn { tris: vec![] };
            for di in -1..=1 {
                for dj in -1..=1 {
                    let t = tiles.entry((k.0 + di, k.1 + dj)).or_insert_with(|| Drawn::of(k.0 + di, k.1 + dj));
                    d.tris.extend(t.near(c.x, c.z, 4.0).tris);
                }
            }
            for f in measure(c, &d) {
                n += 1;
                all.push(f.gap);
                worst = if f.gap.abs() > worst.abs() { f.gap } else { worst };
                let off = f.gap.abs() > 0.03;
                let face = f.step > 0.03;
                stepped += face as usize;
                if off || face {
                    let hit = roads::net().nearest(f.at.x, f.at.z, 22.0);
                    let dbg = hit.map(|h| format!("e{} {:?} off {:.2} half {:.2} s {:.1}/{:.1}", h.edge, roads::net().edges[h.edge as usize].class, h.off, roads::net().edges[h.edge as usize].class.half(), h.s, roads::net().edges[h.edge as usize].len)).unwrap_or_default();
                    bad.push((
                        f.gap.abs().max(f.step),
                        format!(
                            "{dist}: {:?}{} at {:.2},{:.2},{:.2} rest {:?}: tread {:+.3} m off the surface, a {:.3} m step under it; ground {:.3} walk {:.3} [{dbg}]",
                            c.kind, if c.wreck { " wreck" } else { "" }, f.at.x, f.at.y, f.at.z, c.rest, f.gap,
                            f.step, crate::world::ground_y(f.at.x, f.at.z) - f.at.y,
                            footing::at(f.at.x, f.at.z, Asker::Feet, Hint::NONE).y - f.at.y
                        )
                    ));
                }
            }
        }
        println!("{dist:22} {:4} cars {n:5} wheels: worst {worst:+.3} m, {stepped} on a kerb's face", cars.len());
    }
    all.sort_by(|a, b| a.total_cmp(b));
    let q = |p: f32| all[((all.len() - 1) as f32 * p) as usize];
    println!("tread to surface: min {:+.3} 5% {:+.3} median {:+.3} 95% {:+.3} max {:+.3}", q(0.0), q(0.05), q(0.5), q(0.95), q(1.0));
    bad.sort_by(|a, b| b.0.total_cmp(&a.0));
    for b in bad.iter().take(40) {
        println!("  {}", b.1);
    }
    assert!(bad.is_empty(), "{} wheels of {} off what is under them", bad.len(), all.len());
}

/// P27: a car left up on the pavement leaves room to walk past it. On Forge Street, on the walk
/// home in 01, a sedan two wheels up beside a meter cabinet at the back of the flags shut the
/// pavement; here, on that street and Staithe Bank's terraces, every kerb car up on the flags has
/// a walker's way (a disc of 0.36 m, as he is) clear of everything solid along its outer side.
#[test]
fn a_car_up_on_the_pavement_leaves_room_to_walk_by() {
    let mut s = Sim::new(20261);
    let (mut looked, mut bad) = (0, vec![]);
    for (x, z) in [(-764.0f32, -475.0f32), (-200.0, -650.0)] {
        s.stand(x, z, 0.0);
        run(&mut s, 1.0);
        for spots in s.parking.cells.values() {
            for (sp, st) in spots {
                let State::Live(id) = st else { continue };
                let Some(c) = s.cars.iter().find(|c| c.id == *id && !c.dead) else { continue };
                if sp.up <= 0.0 {
                    continue;
                }
                looked += 1;
                let (w, len) = (c.kind.spec().w * 0.5, c.kind.spec().len * 0.5);
                for k in -4..=4 {
                    let a = k as f32 / 4.0 * len;
                    let (px, pz) = (c.x + c.h.sin() * a + sp.out[0] * (w + 0.38), c.z + c.h.cos() * a + sp.out[1] * (w + 0.38));
                    if s.world.blocked(px, pz, 0.36) {
                        bad.push(format!("{:?} {id} at {:.1}, {:.1}: the way by it shut {a:.1} m along by {:?}", c.kind, c.x, c.z, s.world.solids_near(px, pz, 0.36)));
                        break;
                    }
                }
            }
        }
    }
    assert!(looked > 40, "only {looked} cars up on the flags");
    assert!(bad.is_empty(), "{} of {looked} cars shut the pavement:\n{}", bad.len(), bad.join("\n"));
}

/// No car left at the kerb stands anywhere but at its own road's kerb: its outline out of every
/// other road's carriageway and every junction (`Net::clearance`), and on its own road on its own
/// side, clear of the middle (out at the kerb, or with two wheels up on the flags). (What else
/// stands beside the roads: `town::graph::tests::nothing_stands_in_a_carriageway`, in
/// `chore_map`.)
#[test]
fn kerb_cars_keep_to_their_own_kerb() {
    let n = roads::net();
    let traffic = |e: &roads::Edge| e.class.traffic();
    let outline = |x: f32, z: f32, h: f32, len: f32, w: f32| {
        let (f, s) = ([h.sin(), h.cos()], [h.cos(), -h.sin()]);
        let mut v = vec![];
        for i in -2..=2 {
            for j in [-1.0f32, 0.0, 1.0] {
                v.push(add([x, z], add(mul(f, len * 0.5 * i as f32 / 2.0), mul(s, w * 0.5 * j))));
            }
        }
        v
    };
    let mut bad: Vec<String> = vec![];
    let mut kerb = 0;
    for e in 0..n.edges.len() as u32 {
        let own = &n.edges[e as usize];
        for sp in edge_spots(e) {
            kerb += 1;
            let spec = sp.kind.spec();
            let pts = outline(sp.x, sp.z, sp.h, spec.len - 0.1, spec.w - 0.1);
            let others = pts.iter().map(|q| n.clearance(*q, |ed| traffic(ed) && !std::ptr::eq(ed, own), |c| c.half())).fold(f32::MAX, f32::min);
            if others < 0.0 {
                bad.push(format!("a {:?} at the kerb of {} {:.2} m into another road or a junction at {:.1}, {:.1}", sp.kind, n.name(e), -others, sp.x, sp.z));
            }
            let hit = n.nearest_where(sp.x, sp.z, 20.0, |k, _| k == e).expect("a kerb car by its road");
            let near = hit.off.abs() - spec.w * 0.5;
            if near < 0.2 {
                bad.push(format!("a {:?} at the kerb of {} comes within {near:.2} m of its middle at {:.1}, {:.1}", sp.kind, n.name(e), sp.x, sp.z));
            }
        }
    }
    for b in &bad {
        println!("{b}");
    }
    println!("{kerb} cars at the kerb; {} in a road", bad.len());
    assert!(bad.is_empty(), "{} cars at the kerb stand in a carriageway", bad.len());
}

/// Every car left at the kerb of the whole network, by where it stands (so that the numbering of
/// the edges does not come into it), hashed: where, which way, what, its colour, panel and wreck.
fn kerb_hash() -> u64 {
    let n = roads::net();
    let mut v: Vec<KerbSpot> = (0..n.edges.len() as u32).flat_map(edge_spots).filter(|k| k.z < 2400.0).collect();
    v.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.z.total_cmp(&b.z)));
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut put = |x: u64| h = (h ^ x).wrapping_mul(0x100_0000_01b3);
    for k in &v {
        [k.x, k.z, k.h].into_iter().for_each(|x| put(x.to_bits() as u64));
        format!("{:?}", k.kind).bytes().for_each(|b| put(b as u64));
        put(k.color as u64 ^ (k.panel as u64) << 24 ^ (k.wreck as u64) << 48);
    }
    put(v.len() as u64);
    h
}

/// Run by `kerb_cars_are_stable_under_a_far_road` in a process of its own, with `roads::FAR_ROAD`
/// put before the network: prints the number of edges and the kerb cars' hash.
#[test]
#[ignore]
fn far_road_kerb_hash() {
    println!("EDGES {} KERB {:016x}", roads::net().edges.len(), kerb_hash());
}

/// The cars left at the kerb do not hang on how the network's edges are numbered: with a road
/// added 2.6 km off before everything else in `network.txt` (`roads::FAR_ROAD`, in a process of
/// its own, as `town::graph::tests::placement_is_stable_under_a_far_road` does for the tiles),
/// the same cars stand at the same kerbs (south of the far road).
#[test]
fn kerb_cars_are_stable_under_a_far_road() {
    if std::env::var("CAG_TEST_NETWORK_BEFORE").is_ok() {
        return;
    }
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "sim::parking::tests::far_road_kerb_hash", "--ignored", "--nocapture", "--test-threads", "1"])
        .env("CAG_TEST_NETWORK_BEFORE", roads::FAR_ROAD)
        .output()
        .expect("the test binary runs again");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "the run with the far road failed: {text} {}", String::from_utf8_lossy(&out.stderr));
    // (libtest prints the test's name before what it prints, on the same line)
    let line = text.lines().find_map(|l| l.split("EDGES ").nth(1)).unwrap_or_else(|| panic!("the far road's run said nothing: {text}"));
    let (edges, kerb) = line.split_once(" KERB ").unwrap();
    let n = roads::net();
    assert!(edges.parse::<usize>().unwrap() > n.edges.len(), "the far road numbered the edges afresh");
    assert_eq!(kerb.trim(), format!("{:016x}", kerb_hash()), "a road 2.6 km off changed the cars at the kerbs");
}

/// Nobody leaves a car at the kerb of an unadopted estate road (Meadow Way, Lapwing Close).
#[test]
fn nobody_parks_on_an_unadopted_road() {
    let n = roads::net();
    let un: Vec<u32> = (0..n.edges.len() as u32).filter(|&e| n.edges[e as usize].unadopted).collect();
    assert!(!un.is_empty(), "no unadopted road on the map");
    for e in un {
        assert!(edge_spots(e).is_empty(), "cars at the kerb of {}", n.name(e));
    }
}

/// A car left on the pier rests on its deck: level on the planks out over the sea, nose up on
/// the ramp, at the height it is driven at there (it rested on the sands 3.2 m under them). A
/// hatchback gets there between the gateway's bollards, and no kerb spot is on it.
#[test]
fn a_car_left_on_the_pier_rests_on_its_deck() {
    use crate::town::{pier_z, PIER_HEAD, PIER_Y};
    use crate::world::BEACH0;
    let cz = pier_z().expect("a pier");
    let mut s = Sim::new(7);
    for kind in [CarKind::Hatch, CarKind::Van] {
        // (left there as a kerb car is left: asleep, as it was found)
        let mut left = |x: f32, z: f32, h: f32| {
            s.cars.clear();
            s.spawn_kerb_car(&KerbSpot { x, z, h, kind, color: 0, panel: 0, wreck: false, bricks: false, out: [0.0, 1.0], up: 0.0 });
            crate::render::car_frame(&s.cars[0])
        };
        let (at, q) = left(PIER_HEAD + 6.0, cz + 2.0, 0.4);
        assert!((at.y - PIER_Y).abs() < 1e-3 && (q * V3::y()).y > 0.9999, "{kind:?} on the pier's head rests at {:.3}, tipped {:.3}", at.y, (q * V3::y()).y.acos());
        // up the ramp, facing the sea: nose up, at the height it is driven at
        let x = BEACH0 + 14.0;
        let (at, q) = left(x, cz, PI / 2.0);
        let driven = footing::at(x, cz, Asker::Wheel, Hint::NONE).y;
        let nose = q * V3::z();
        assert!((at.y - driven).abs() < 1e-3 && nose.y > 0.08 && nose.y < 0.14 && nose.x > 0.98, "{kind:?} on the ramp rests at {:.3} (driven at {driven:.3}), its nose {nose:?}", at.y);
    }
    // it is driven on: a hatchback from the promenade, between the bollards and up the ramp
    s.cars.clear();
    s.humans.clear();
    (s.player.x, s.player.z) = (BEACH0 - 12.0, cz);
    s.world.ensure(BEACH0, cz, 10_000);
    s.absorb_fresh_cells();
    s.cars.clear();
    let id = s.spawn_car(CarKind::Hatch, BEACH0 - 12.0, cz, PI / 2.0, 0xffffff);
    let c = s.cars.last_mut().unwrap();
    (c.driver, c.hb) = (Driver::Player, false);
    s.player.car = Some(id);
    for _ in 0..(6.0 * 120.0) as usize {
        s.humans.clear();
        s.cars.retain(|c| c.id == id);
        s.step(&Input { fwd: 1.0, ..Default::default() }, 1.0 / 120.0);
    }
    let c = s.cars.iter().find(|c| c.id == id).unwrap();
    assert!(c.x > BEACH0 + 30.0 && (c.footing().y - PIER_Y).abs() < 0.01, "the hatchback got to x {:.1} at {:.2}", c.x, c.footing().y);
    // and nobody's car is left there by the town
    let n = roads::net();
    for e in 0..n.edges.len() as u32 {
        for sp in edge_spots(e) {
            assert!(crate::footing::at(sp.x, sp.z, Asker::Walker, Hint::NONE).kind != crate::footing::Kind::Pier, "a kerb spot on the pier at {:.1}, {:.1}", sp.x, sp.z);
        }
    }
}

/// A car left at the kerb does not move when somebody starts it. Asleep as it was found, and
/// awake as any driven car stands, it is in the same place and turned the same way, two wheels
/// up on the flags or all four on the road; and awake its wheels are still on what is drawn
/// under them. (Asleep it stood on the kerbs under its tyres, awake on the road with every kerb
/// pressed flat: getting in dropped the side on the flags a kerb's height into them.) The same
/// through the simulation: the first step after he gets in leaves it where it was.
#[test]
fn a_kerb_car_does_not_move_when_it_is_started() {
    let (mut n, mut up, mut worst) = (0, 0, (0.0f32, 0.0f32));
    let mut taken = false;
    for dist in ["Staithe Bank", "Kiln Garth", "Whinney Garth Estate", "Skelby Town Centre"] {
        let mut tiles: HashMap<(i32, i32), Drawn> = HashMap::new();
        // (a wreck's flat tyres are let down differently once it is moved: `render::model_set`)
        for (mut c, k) in district_cars(dist).into_iter().filter(|(c, _)| !c.wreck) {
            let (p0, q0) = crate::render::car_frame(&c);
            let rest = c.rest.expect("as it was left");
            (c.asleep, c.rest) = (false, None);
            let (p1, q1) = crate::render::car_frame(&c);
            let (d, a) = ((p1 - p0).norm(), q0.angle_to(&q1));
            assert!(d < 1e-4 && a < 1e-4, "{dist}: the {:?} at {:.1}, {:.1} moves {d:.4} m and turns {a:.4} rad when it wakes (it rested {rest:?})", c.kind, c.x, c.z);
            worst = (worst.0.max(d), worst.1.max(a));
            n += 1;
            up += usize::from(rest.up > 0.02);
            // awake, on what is drawn under each wheel
            let mut drawn = Drawn { tris: vec![] };
            for di in -1..=1 {
                for dj in -1..=1 {
                    let t = tiles.entry((k.0 + di, k.1 + dj)).or_insert_with(|| Drawn::of(k.0 + di, k.1 + dj));
                    drawn.tris.extend(t.near(c.x, c.z, 4.0).tris);
                }
            }
            for f in measure(&c, &drawn) {
                assert!(f.gap.abs() < 0.03, "{dist}: awake, a tread of the {:?} at {:.1}, {:.1} is {:+.3} m off what is drawn under it", c.kind, c.x, c.z, f.gap);
            }
        }
    }
    // and through the simulation: he gets into one that stands two wheels up, and the steps
    // after leave it where it was
    let mut s = Sim::new(7);
    s.stand(-200.0, -650.0, 0.0);
    run(&mut s, 0.5);
    for i in 0..s.cars.len() {
        let c = &s.cars[i];
        if !(c.kerb && c.asleep && !c.wreck && c.rest.is_some_and(|r| r.up > 0.02)) {
            continue;
        }
        taken = true;
        let (id, x, z) = (c.id, c.x, c.z);
        let (p0, q0) = crate::render::car_frame(c);
        (s.player.x, s.player.z) = (x, z);
        s.mount_nearest();
        assert_eq!(s.player.car, Some(id));
        for _ in 0..3 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        let c = s.cars.iter().find(|c| c.id == id).unwrap();
        assert!(!c.asleep && c.rest.is_none(), "it did not wake");
        let (p2, q2) = crate::render::car_frame(c);
        assert!((p2 - p0).norm() < 2e-3 && q0.angle_to(&q2) < 2e-3, "started, the {:?} at {x:.1}, {z:.1} moved {:.4} m and turned {:.4} rad", c.kind, (p2 - p0).norm(), q0.angle_to(&q2));
        break;
    }
    println!("{n} kerb cars, {up} of them up on a kerb: waking moves them {:.6} m and turns them {:.6} rad at most", worst.0, worst.1);
    assert!(n > 200 && up > 30 && taken, "{n} kerb cars tried, {up} up on a kerb");
}
