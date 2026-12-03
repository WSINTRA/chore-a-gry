//! The traffic left to itself: minutes of it from many seeds, and every car of it that is hurt
//! told with what it and whatever it met were doing the moment before.
//!
//! What the sweep found by the Post Office (32 seeds of three minutes: 40 cars hurt, 12 of them
//! within 90 m of him, in 6 seeds), and what mends each (`sim/cars.rs`, `sim/graph.rs`):
//! - a car held up six seconds "pushed on" at full speed past every car the traffic drove, into
//!   the car it had waited behind (most of them, at the dead ends of Chapel Street and Backhouse
//!   Street and on the High Street into a police car stood with nobody in it): it now creeps at
//!   3 m/s and still stops for anything right in front, and the newer of two cars nose to nose
//!   backs off a little;
//! - two cars that came to a crossroads of roads of a rank together went in together: first
//!   come first served at every junction (`Sim::gives_way`);
//! - cars were set off into dead ends (`spawn_traffic_graph` took any way on) and turned round at
//!   their ends into the walls, and round the hairpin from Seam Row on to Bank Top north over the
//!   wedge of houses between them: they keep to roads that go somewhere and off hairpins
//!   (`graph::hairpin`);
//! - a car backing out of trouble went at nearly 8 m/s into the wall behind: now 3 m/s;
//! - a car that was hit "panicked" at 24 m/s past everything into the next: it now hurries a
//!   few m/s over the road's speed and still brakes and gives way.
//! After: none in 96 seeds, with the swing boards solid or not, with a town list of fifteen or
//! sixteen, and none watched from Bank Top or the High Street's west end either, the traffic on
//! the move as much of the time as before (94%).
use super::*;

/// What a car was doing the step before it was hurt.
#[derive(Clone)]
pub(super) struct Was {
    id: u32,
    kind: CarKind,
    driver: Driver,
    x: f32,
    z: f32,
    h: f32,
    fwd: f32,
    speed: f32,
    hp: f32,
    doing: String,
}

fn was(s: &Sim, i: usize) -> Was {
    let c = &s.cars[i];
    let mut doing = vec![];
    if c.asleep {
        doing.push("asleep at the kerb".to_string());
    }
    if c.rev > 0.0 {
        doing.push(format!("reversing ({:.1}s left)", c.rev));
    }
    if c.stuck > 0.0 {
        doing.push(format!("stuck {:.1}s", c.stuck));
    }
    if let Some(ai) = &c.ai {
        if ai.chase {
            doing.push("chasing".into());
        }
        if ai.panic > 0.0 {
            doing.push(format!("PANIC {:.1}s", ai.panic));
        }
        if ai.ignore > 0.0 {
            doing.push(format!("PUSHING ON {:.1}s", ai.ignore));
        }
        if ai.blocked_t > 0.0 {
            doing.push(format!("held up {:.1}s", ai.blocked_t));
        }
        if s.gives_way(i, ai) {
            doing.push("giving way".into());
        }
        let n = crate::roads::net();
        if (ai.ti as usize) < n.nodes.len() {
            let nd = &n.nodes[ai.ti as usize];
            let d = (nd.x - c.x).hypot(nd.z - c.z);
            if d < 25.0 {
                doing.push(format!("{d:.0} m from junction {} ({} arms)", ai.ti, nd.out.len()));
            }
        }
        let (fx, fz) = (c.h.sin(), c.h.cos());
        if s.humans.iter().any(|h| {
            let (rx, rz) = (h.x - c.x, h.z - c.z);
            let (a, l) = (rx * fx + rz * fz, -rx * fz + rz * fx);
            !h.dead && a > 0.0 && a < 14.0 && l.abs() < 2.5
        }) {
            doing.push("somebody in the road ahead".into());
        }
        for o in s.cars.iter().filter(|o| o.id != c.id && graph::in_front_of(c, o)) {
            doing.push(format!("#{} in front", o.id));
        }
        if s.cars.iter().any(|o| o.asleep && (o.x - c.x).hypot(o.z - c.z) < 7.0) {
            doing.push("passing kerb cars".into());
        }
        if c.throttle < 0.0 {
            doing.push("braking".into());
        }
        if let Some(hit) = n.nearest_where(c.x, c.z, 30.0, |_, _| true) {
            let ed = &n.edges[hit.edge as usize];
            doing.push(format!("edge {} ({:?}, half {:.1}) s {:.0}/{:.0} off {:+.1}; fi {} ti {} ni {}", hit.edge, ed.class, ed.class.half(), hit.s, ed.len, hit.off, ai.fi, ai.ti, ai.ni));
        }
    } else if c.driver == Driver::Ai {
        doing.push("no ai".into());
    }
    Was { id: c.id, kind: c.kind, driver: c.driver, x: c.x, z: c.z, h: c.h, fwd: c.fwd(), speed: c.speed(), hp: c.hp, doing: doing.join(", ") }
}

impl std::fmt::Display for Was {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "#{} {:?} {:?} at {:.1},{:.1} h {:.0}° fwd {:.1} speed {:.1} hp {:.0} [{}]", self.id, self.kind, self.driver, self.x, self.z, self.h.to_degrees(), self.fwd, self.speed, self.hp, self.doing)
    }
}

/// One car of the traffic hurt.
pub(super) struct Crash {
    pub(super) seed: u32,
    pub(super) t: f32,
    pub(super) x: f32,
    pub(super) z: f32,
    pub(super) near: bool,
    pub(super) kerb: bool,
    pub(super) car: Was,
    pub(super) other: Option<Was>,
    /// For a wall: which way it pushed the car's nose, middle and tail out.
    pub(super) wall: String,
}

impl std::fmt::Display for Crash {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        writeln!(f, "seed {} t {:.1}s at {:.1}, {:.1} on {:?}{}{}", self.seed, self.t, self.x, self.z, crate::world::street_at(self.x, self.z), if self.near { "" } else { " (far)" }, if self.kerb { " KERB" } else { "" })?;
        writeln!(f, "    hurt: {}", self.car)?;
        match &self.other {
            Some(o) => write!(f, "    by:   {o}"),
            None => write!(f, "    by:   a wall {}", self.wall),
        }
    }
}

/// `secs` of traffic from `seed`, the player standing at (`x`, `z`): every AI car hurt, with
/// what it and the car nearest it were doing the step before. `near` is within 90 m of him.
pub(super) fn traffic_run(seed: u32, x: f32, z: f32, secs: u32) -> Vec<Crash> {
    traffic_run_stats(seed, x, z, secs).0
}

/// How the traffic flowed: the AI car-seconds, those of them on the move (over 1 m/s), the sum
/// of their speeds, and the longest any one car stood (seconds).
#[derive(Default, Clone)]
pub(super) struct Flow {
    pub(super) car_s: f32,
    pub(super) moving_s: f32,
    pub(super) speed_s: f32,
    pub(super) longest_stand: f32,
    /// What that car was doing when it had stood longest.
    pub(super) stand_what: Option<Was>,
    /// And what was round it: the cars within 12 m and the people within 8.
    pub(super) stand_round: Vec<String>,
}

pub(super) fn traffic_run_stats(seed: u32, x: f32, z: f32, secs: u32) -> (Vec<Crash>, Flow) {
    let mut flow = Flow::default();
    let mut stood: std::collections::HashMap<u32, f32> = Default::default();
    let mut s = Sim::new(seed);
    s.stand(x, z, 0.0);
    let inp = Input::default();
    let mut out: Vec<Crash> = vec![];
    let mut seen: Vec<u32> = vec![];
    for step in 0..secs * 60 {
        let before: Vec<(Was, f32, f32, f32)> = (0..s.cars.len()).map(|i| (was(&s, i), s.cars[i].hp, s.cars[i].rad, s.cars[i].off)).collect();
        s.step(&inp, 1.0 / 60.0);
        let mut longest = None;
        for (ci, c) in s.cars.iter().enumerate().filter(|(_, c)| c.driver == Driver::Ai && !c.wreck && c.burn < 0.0 && !c.held) {
            let dt = 1.0 / 60.0;
            flow.car_s += dt;
            flow.speed_s += c.speed() * dt;
            let t = stood.entry(c.id).or_insert(0.0);
            if c.speed() > 1.0 {
                flow.moving_s += dt;
                *t = 0.0;
            } else {
                *t += dt;
                if *t > flow.longest_stand {
                    flow.longest_stand = *t;
                    longest = Some(ci);
                }
            }
        }
        if let Some(ci) = longest {
            flow.stand_what = Some(was(&s, ci));
            let (x0, z0) = (s.cars[ci].x, s.cars[ci].z);
            flow.stand_round = (0..s.cars.len()).filter(|&k| k != ci && (s.cars[k].x - x0).hypot(s.cars[k].z - z0) < 12.0).map(|k| format!("{}", was(&s, k))).collect();
            flow.stand_round.extend(s.humans.iter().filter(|h| !h.dead && (h.x - x0).hypot(h.z - z0) < 8.0).map(|h| format!("person at {:.1},{:.1} panic {:.1}", h.x, h.z, h.panic)));
        }
        for c in s.cars.iter().filter(|c| c.driver == Driver::Ai || c.ai.is_none() && !c.asleep) {
            let hurt = c.hp < c.kind.spec().hp - 0.5 || c.burn >= 0.0 || c.wreck;
            if !hurt || seen.contains(&c.id) {
                continue;
            }
            // (only those that were the traffic: an AI car before the step)
            let Some(b) = before.iter().find(|b| b.0.id == c.id) else { continue };
            if b.0.driver != Driver::Ai {
                continue;
            }
            seen.push(c.id);
            let other = before
                .iter()
                .filter(|o| o.0.id != c.id)
                .map(|o| ((o.0.x - b.0.x).hypot(o.0.z - b.0.z) - o.2 - o.3 - b.2 - b.3, o))
                .filter(|(d, _)| *d < 1.5)
                .min_by(|p, q| p.0.total_cmp(&q.0))
                .map(|(_, o)| o.0.clone());
            let kerb = other.as_ref().is_some_and(|o| o.doing.contains("asleep"));
            let mut wall = String::new();
            if other.is_none() {
                for k in [1.0f32, 0.0, -1.0] {
                    let (mut px, mut pz) = (c.x + c.h.sin() * c.off * k, c.z + c.h.cos() * c.off * k);
                    let (x0, z0) = (px, pz);
                    if let Some((nx, nz)) = s.world.collide_circle(&mut px, &mut pz, c.rad + 0.3) {
                        wall += &format!("[{k:+} at {x0:.1},{z0:.1} pushed {:.2} normal {nx:.2},{nz:.2}] ", (px - x0).hypot(pz - z0));
                    }
                }
            }
            out.push(Crash { seed, t: step as f32 / 60.0, x: c.x, z: c.z, near: (c.x - x).hypot(c.z - z) < 90.0, kerb, car: b.0.clone(), other, wall });
        }
    }
    (out, flow)
}

/// By the Post Office, where he walks by in 08's search.
pub(super) const POST_OFFICE: (f32, f32) = (-496.0, -573.0);

/// Thirty-two seeds of three minutes by the Post Office, every crash told, and how well the
/// traffic flowed (run by hand: `cargo test -p chore_core --release traffic_sweep -- --ignored
/// --nocapture`; CAG_SEEDS, CAG_SECS and CAG_AT="x,z" change how many, how long and where).
#[test]
#[ignore]
fn traffic_sweep() {
    let seeds: u32 = std::env::var("CAG_SEEDS").ok().and_then(|v| v.parse().ok()).unwrap_or(32);
    let secs: u32 = std::env::var("CAG_SECS").ok().and_then(|v| v.parse().ok()).unwrap_or(180);
    // (CAG_AT="x,z" watches somewhere else)
    let at = std::env::var("CAG_AT").ok().and_then(|v| {
        let (a, b) = v.split_once(',')?;
        Some((a.trim().parse::<f32>().ok()?, b.trim().parse::<f32>().ok()?))
    });
    let (x, z) = at.unwrap_or(POST_OFFICE);
    let runs: Vec<(Vec<Crash>, Flow)> = std::thread::scope(|sc| {
        let hs: Vec<_> = (0..seeds).map(|k| sc.spawn(move || traffic_run_stats(k * 7 + 1, x, z, secs))).collect();
        hs.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let f = runs.iter().fold(Flow::default(), |a, r| Flow { car_s: a.car_s + r.1.car_s, moving_s: a.moving_s + r.1.moving_s, speed_s: a.speed_s + r.1.speed_s, longest_stand: a.longest_stand.max(r.1.longest_stand), stand_what: None, stand_round: vec![] });
    for r in runs.iter().filter(|r| r.1.longest_stand > 30.0) {
        if let Some(w) = &r.1.stand_what {
            println!("STAND {:.0}s: {w}", r.1.longest_stand);
            for o in &r.1.stand_round {
                println!("      round: {o}");
            }
        }
    }
    let stands: Vec<u32> = runs.iter().map(|r| r.1.longest_stand as u32).collect();
    println!("FLOW moving {:.0}% of the time, mean speed {:.2} m/s, longest stand {:.0}s; per seed {stands:?}", 100.0 * f.moving_s / f.car_s, f.speed_s / f.car_s, f.longest_stand);
    let all: Vec<Crash> = runs.into_iter().flat_map(|r| r.0).collect();
    for c in &all {
        println!("{c}");
    }
    let near = all.iter().filter(|c| c.near && !c.kerb).count();
    let kerb = all.iter().filter(|c| c.kerb).count();
    let wall = all.iter().filter(|c| c.other.is_none()).count();
    let bad_seeds = {
        let mut v: Vec<u32> = all.iter().filter(|c| c.near && !c.kerb).map(|c| c.seed).collect();
        v.dedup();
        v
    };
    println!("SWEEP {seeds} seeds x {secs}s: {} hurt ({near} near not kerb, {kerb} kerb, {wall} wall); seeds with a near crash: {bad_seeds:?}", all.len());
}

/// The traffic keeps to the signals (V36): at High Street x Carr Lane x Church Street, over two
/// minutes from three seeds, no car goes over its stop line into the junction on a red that has
/// been showing a second or more (amber and the first moment of red are let go, as a driver too
/// near to stop goes on), cars do go through on the greens, and some stand at the line on a red.
#[test]
fn the_traffic_stops_at_red_and_goes_on_green() {
    use crate::signals::{arm_aspect, Aspect};
    let n = crate::roads::net();
    let j = (0..n.nodes.len() as u32).find(|&k| n.nodes[k as usize].kind == crate::roads::NodeKind::Signals && (n.nodes[k as usize].x + 640.0).hypot(n.nodes[k as usize].z + 556.0) < 10.0).expect("the signals at High Street x Carr Lane");
    let (jx, jz) = (n.nodes[j as usize].x, n.nodes[j as usize].z);
    let (mut through, mut stood, mut ran) = (0, 0, vec![]);
    for seed in [3u32, 11, 29] {
        let mut s = Sim::new(seed);
        s.stand(jx + 30.0, jz + 6.0, 0.0);
        let inp = Input::default();
        // each car's way into the junction: (its arm, metres short of its stop line)
        let mut last: std::collections::HashMap<u32, (u32, f32)> = Default::default();
        let mut stood_ids = std::collections::HashSet::new();
        for step in 0..120 * 60 {
            s.step(&inp, 1.0 / 60.0);
            for c in s.cars.iter().filter(|c| c.driver == Driver::Ai) {
                let Some(ai) = c.ai.as_ref().filter(|a| a.ti as u32 == j && !a.chase && a.panic <= 0.0) else { continue };
                let Some(e) = n.edge_between(ai.fi as u32, j) else { continue };
                let ed = &n.edges[e as usize];
                let fwd = ed.b == j;
                let mouth = if fwd { ed.len - ed.tb } else { ed.len - ed.ta };
                let Some(hit) = n.nearest_where(c.x, c.z, 30.0, |k, _| k == e) else { continue };
                let short = mouth - 1.2 - if fwd { hit.s } else { ed.len - hit.s };
                let a = arm_aspect(j, e, s.time).unwrap();
                let a1 = arm_aspect(j, e, s.time - 1.0).unwrap();
                if let Some(&(pe, ps)) = last.get(&c.id) {
                    if pe == e && ps > 0.0 && short <= 0.0 {
                        if a == Aspect::Green || a == Aspect::Amber {
                            through += 1;
                        } else if a == Aspect::Red && a1 == Aspect::Red {
                            ran.push(format!("seed {seed} t {:.1}: car {} over the line on red at {:.1}, {:.1}", step as f32 / 60.0, c.id, c.x, c.z));
                        }
                    }
                }
                if a == Aspect::Red && short > 0.0 && short < 8.0 && c.speed() < 0.3 && stood_ids.insert(c.id) {
                    stood += 1;
                }
                last.insert(c.id, (e, short));
            }
        }
    }
    for r in &ran {
        println!("{r}");
    }
    println!("{through} cars through on green or amber, {stood} stood at a red, {} ran a red", ran.len());
    assert!(ran.is_empty(), "{} cars ran a red", ran.len());
    assert!(through >= 3, "cars go through on the greens ({through})");
    assert!(stood >= 2, "cars stand at the line on red ({stood})");
}

/// The traffic takes a speed hump at fifteen miles an hour (`roads::humps`, `graph::hump_ahead`):
/// watched on Gorse Avenue and Beck Drive, no car that is not frightened is over its middle at
/// more than `humps::SPEED` and a little, cars do go over them, and they are quicker between.
#[test]
fn the_traffic_slows_for_the_speed_humps() {
    use crate::roads::humps;
    let n = crate::roads::net();
    let (mut over, mut fastest, mut between) = (0usize, 0.0f32, 0.0f32);
    let mut seen: std::collections::HashSet<(u32, u32, usize)> = Default::default();
    for (seed, x, z) in [(3u32, -5.0f32, 95.0f32), (4, -5.0, 95.0), (5, -220.0, -190.0), (6, -220.0, -190.0)] {
        let mut s = Sim::new(seed);
        s.stand(x, z, 0.0);
        // (a car is put into the traffic already going, wherever that is: counted once it has
        // been driving five seconds)
        let mut since: std::collections::HashMap<u32, u32> = Default::default();
        for step in 0..90 * 60 {
            s.step(&Input::default(), 1.0 / 60.0);
            for c in s.cars.iter().filter(|c| c.driver == Driver::Ai && !c.wreck && !c.is_trap() && c.ai.as_ref().is_some_and(|a| a.panic <= 0.0)) {
                if step - *since.entry(c.id).or_insert(step) < 300 {
                    continue;
                }
                let Some(hit) = n.nearest_where(c.x, c.z, 4.0, |e, _| !humps::on(e).is_empty()) else { continue };
                match humps::on(hit.edge).iter().position(|h| (h.s - hit.s).abs() < 0.6) {
                    Some(k) => {
                        if seen.insert((seed, c.id, k)) {
                            over += 1;
                        }
                        fastest = fastest.max(c.speed());
                    }
                    None if humps::on(hit.edge).iter().all(|h| (h.s - hit.s).abs() > 25.0) => between = between.max(c.speed()),
                    None => {}
                }
            }
        }
    }
    println!("{over} cars over a hump, the fastest at {fastest:.1} m/s; between them up to {between:.1} m/s");
    assert!(over >= 4, "only {over} cars went over a hump");
    assert!(fastest < humps::SPEED + 0.8, "a car took a hump at {fastest:.1} m/s");
    assert!(between > humps::SPEED + 1.0, "the traffic is no quicker between the humps: {between:.1} m/s");
}
