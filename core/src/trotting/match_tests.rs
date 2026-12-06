//! Matches in the whole simulation (H12–H14): his trap driven by a bot (`trot bot`) against a
//! man of a style on a course, with the town's traffic about or not.
use super::game::{Game, Stage};
use super::*;
use crate::sim::{Car, CarKind, Driver, Input, Known, Sim};

/// What a match came to.
#[derive(Debug)]
struct Played {
    /// How it ended (`game::End::key`), "" if it never did.
    end: &'static str,
    /// Seconds from the cap's drop to the end.
    secs: f32,
    /// Steps in which a motor vehicle was into either trap of the match.
    hits: u32,
    /// His cash after, less before, less what he was given for new ground on the way (£20 a
    /// district, `Sim::step`: never the stake's £15, nor a sum of it).
    cash: i64,
}

/// The stake a side in these matches: not a sum of the £20s he is given for new ground.
const STAKE: i64 = 15;

/// Of a change in his cash, what is not the £20s he is given for new ground (`Sim::step`'s
/// districts): a stake won, lost or neither, by what is left over the twenties (the three
/// differ by it); anything else as it is, to fail.
fn stake_part(d: i64) -> i64 {
    let t = match d.rem_euclid(20) {
        15 => STAKE,
        5 => -STAKE,
        0 => 0,
        _ => return d,
    };
    if d >= t { t } else { d }
}

/// Points along a vehicle's middle line, and half its width.
fn body(c: &Car) -> ([(f32, f32); 5], f32) {
    let sp = c.kind.spec();
    let half = sp.len * 0.5 - sp.w * 0.5;
    let p = |f: f32| c.local(0.0, f * half);
    ([p(-1.0), p(-0.5), p(0.0), p(0.5), p(1.0)], sp.w * 0.5)
}

/// Whether two vehicles are into each other (their middle lines nearer than their half widths).
fn into(a: &Car, b: &Car) -> bool {
    let ((pa, wa), (pb, wb)) = (body(a), body(b));
    pa.iter().any(|p| pb.iter().any(|q| (p.0 - q.0).hypot(p.1 - q.1) < wa + wb - 0.15))
}

/// A match on `course` against a man of `style` (as the seed draws him, then as `tune` has him),
/// his trap driven by `bot`, lined up at the start and the cap dropped; the town's traffic
/// about (and the police kept off the lanes: a panda car calls a match off, `panda_*`) or none.
fn play(seed: u32, course: &str, bot: Bot, style: Style, traffic: bool, tune: &dyn Fn(&mut rival::Rival)) -> Played {
    let mut s = Sim::new(seed);
    let k = course::find(course).expect("no such course");
    let co = &course::all()[k];
    let (p, h) = co.at(0.0, 0.0);
    (s.rig().him.x, s.rig().him.z) = (p[0], p[1]);
    s.make_town_at(p[0], p[1]);
    s.rig().vehicles.clear();
    if !traffic {
        s.spawn_t = 1.0e9;
    }
    s.dispatch_t = 1.0e9;
    let id = s.spawn_car(CarKind::Trap, p[0], p[1], h, 0);
    s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().driver = Driver::Player;
    s.rig().him.car = Some(id);
    s.rig().him.cash = 500;
    let mut g = Game::new(k, rival::Kind::Farmer, style, seed, true);
    g.bring_rival(&mut s);
    tune(g.rival.as_mut().unwrap());
    g.stake = stake::Stake::new(STAKE);
    g.stage = Stage::Lined;
    g.t = 10.0;
    let t = mine(&mut s);
    t.bot = bot;
    t.game = Some(g);
    let cash0 = s.him().cash;
    let rid = of(&s).game.as_ref().unwrap().rival.as_ref().unwrap().car.id();
    let dt = 1.0 / 30.0;
    let (mut hits, mut secs, mut time) = (0u32, 0.0f32, 0.0f32);
    loop {
        if traffic {
            // (no police on the lanes for these: they would call it off)
            s.rig().vehicles.retain(|c| !c.kind.is_cop());
        }
        s.step(&Input::default(), dt);
        time += dt;
        let Some(g) = of(&s).game.as_ref() else { break };
        if g.stage == Stage::On {
            secs = g.clock;
        }
        let ours: Vec<&Car> = s.cars().iter().filter(|c| c.id == id || c.id == rid).collect();
        hits += s.cars().iter().filter(|o| o.kind.motor_car() && ours.iter().any(|c| into(c, o))).count() as u32;
        if g.stage == Stage::Over || time > 600.0 {
            break;
        }
    }
    Played { end: of(&s).last, secs, hits, cash: stake_part(s.him().cash - cash0) }
}

/// Every course is 0.8–2 km on the lanes; a match over one, trotted feathered against a steady
/// man on an empty road, lasts two to three minutes a kilometre (120–170 s for 1 km).
#[test]
fn a_kilometre_match_lasts_two_to_three_minutes() {
    assert!(course::all().len() >= 2, "the courses: {:?}", course::all().iter().map(|c| c.key).collect::<Vec<_>>());
    for c in course::all() {
        println!("{}: {:.0} m, from ({:.0},{:.0}) to ({:.0},{:.0})", c.key, c.len, c.pts[0][0], c.pts[0][1], c.pts.last().unwrap()[0], c.pts.last().unwrap()[1]);
        assert!((800.0..=2000.0).contains(&c.len), "{} is {:.0} m", c.key, c.len);
        let m = play(3, c.key, Bot::Feather, Style::Steady, false, &|r| r.bottom = gait::Bottom { lasts: 1.0, back: 1.0 });
        let per_km = m.secs / c.len * 1000.0;
        println!("  {:?}: {:.0} s a km", m, per_km);
        assert!(m.end == "won" || m.end == "lost", "{}: {:?}", c.key, m);
        assert!((120.0..=170.0).contains(&per_km), "{}: {per_km:.0} s a km", c.key);
    }
}

/// Over 40 seeds, with the town's traffic about: a driver who feathers well beats a middling
/// man (a steady one, as the seed draws him and his cob) in 55–75% of them, one who holds
/// it flat out in under 20%; and no car or van is ever into a trap of the match. The stake moves
/// as the match ends: the stake won or lost, nothing if it is called off.
#[test]
fn feathering_beats_a_middling_man_and_flat_out_seldom_and_nothing_hits_a_trap() {
    let mut hits = 0;
    for (bot, lo, hi) in [(Bot::Feather, 0.55, 0.75), (Bot::Flat, 0.0, 0.199)] {
        let (mut won, mut n, mut ends) = (0, 0, std::collections::BTreeMap::new());
        for seed in 0..40 {
            let m = play(seed, ["raven-gill", "keld-lane"][seed as usize % 2], bot, Style::Steady, true, &|_| {});
            *ends.entry(m.end).or_insert(0) += 1;
            hits += m.hits;
            match m.end {
                "won" | "beat" => assert_eq!(m.cash, STAKE, "{m:?}"),
                "lost" | "out" => assert_eq!(m.cash, -STAKE, "{m:?}"),
                _ => assert_eq!(m.cash, 0, "{m:?}"),
            }
            if m.end == "won" || m.end == "beat" {
                won += 1;
            }
            n += 1;
        }
        let rate = won as f32 / n as f32;
        println!("{bot:?}: won {won} of {n} ({:.0}%), {ends:?}", rate * 100.0);
        assert!((lo..=hi).contains(&rate), "{bot:?} won {:.0}%", rate * 100.0);
    }
    println!("vehicles into a trap of the match: {hits} steps");
    assert_eq!(hits, 0);
}

/// A panda car that comes on a match: the match is called off and both stakes handed back, the
/// other man waved on (he trots on to the mark), the car sits in behind him until he pulls up,
/// and the constable books him: half as much again as the point it is for anybody on his name
/// with the police, no chase, the record told. Nobody is after him at any time.
#[test]
fn a_panda_car_books_him_and_waves_the_other_man_on() {
    let mut s = Sim::new(5);
    let k = course::find("keld-lane").unwrap();
    let co = &course::all()[k];
    let (p, h) = co.at(0.0, 0.0);
    (s.rig().him.x, s.rig().him.z) = (p[0], p[1]);
    s.make_town_at(p[0], p[1]);
    s.rig().vehicles.clear();
    s.spawn_t = 1.0e9;
    s.dispatch_t = 1.0e9;
    let id = s.spawn_car(CarKind::Trap, p[0], p[1], h, 0);
    s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().driver = Driver::Player;
    s.rig().him.car = Some(id);
    s.rig().him.cash = 500;
    let mut g = Game::new(k, rival::Kind::Romani, Style::Steady, 5, true);
    g.bring_rival(&mut s);
    g.stake = stake::Stake::new(STAKE);
    g.stage = Stage::Lined;
    g.t = 10.0;
    let t = mine(&mut s);
    t.bot = Bot::Feather;
    t.game = Some(g);
    let dt = 1.0 / 30.0;
    for _ in 0..(20.0 / dt) as usize {
        s.step(&Input::default(), dt);
    }
    assert_eq!(of(&s).game.as_ref().map(|g| g.stage), Some(Stage::On));
    assert_eq!(stake_part(s.him().cash - 500), -STAKE, "the stake with the man with the cap");
    // a panda car going about its business comes up behind
    let (x, z, hh) = s.his_car().map(|c| (c.x, c.z, c.h)).unwrap();
    let pid = s.spawn_car(CarKind::Police, x - hh.sin() * 40.0, z - hh.cos() * 40.0, hh, 0);
    if let Some(c) = s.rig().vehicles.iter_mut().find(|c| c.id == pid) {
        c.driver = Driver::Ai;
        c.hb = false;
        c.ai = Some(crate::sim::Ai::default());
    }
    let rival_at = of(&s).game.as_ref().unwrap().rival.as_ref().unwrap().s;
    let mut booked_at = None;
    for k in 0..(80.0 / dt) as usize {
        s.step(&Input::default(), dt);
        assert_eq!(s.wanted(), 0, "nobody is after him");
        if booked_at.is_none() && crate::record::of(&s).booked > 0 {
            booked_at = Some(k as f32 * dt);
        }
    }
    println!("booked {:?} s after the panda car came; last {}", booked_at, of(&s).last);
    assert_eq!(of(&s).last, "police");
    assert_eq!(stake_part(s.him().cash - 500), 0, "both stakes handed back");
    assert!(booked_at.is_some(), "never booked");
    assert_eq!(crate::record::of(&s).booked, 1);
    assert_eq!(crate::record::of(&s).matches, 0, "a match called off is no match");
    assert!((s.heat.points - panda::BOOK_PTS * crate::prejudice::BIAS).abs() < 0.01, "{} on his name", s.heat.points);
    assert!(of(&s).panda.is_none(), "the panda car is the traffic's again");
    let c = s.car(pid).expect("the panda car went");
    assert!(c.ai.is_some() && c.driver == Driver::Ai);
    // (and the other man trotted on, waved on, and is gone or well on)
    let g = of(&s).game.as_ref();
    assert!(g.map_or(true, |g| g.rival.as_ref().map_or(true, |r| r.s > rival_at + 50.0)), "the other man was not waved on");
}

/// A match decided is told to the record (`Event::Matched`), which counts it and keeps it in a
/// save; a booking likewise (`Event::Booked`).
#[test]
fn the_record_counts_matches_and_bookings() {
    let mut s = Sim::new(1);
    s.tell(crate::sim::Event::Matched { won: true });
    s.tell(crate::sim::Event::Matched { won: false });
    s.tell(crate::sim::Event::Booked);
    let r = crate::record::of(&s);
    assert_eq!((r.matches, r.match_wins, r.booked), (2, 1, 1));
    let back = crate::record::RunRecord::load(&r.save());
    assert_eq!((back.matches, back.match_wins, back.booked), (2, 1, 1));
}

/// A panda car sat by the start (the traffic held up behind the traps lined across the lane)
/// holds the take; 30 s of it and the men let the match go for the day, so neither waits on the
/// other for ever: the other man goes, nothing is staked, nothing on his name.
#[test]
fn a_panda_car_sat_by_the_start_lets_the_match_go() {
    let mut s = Sim::new(3);
    let k = course::find("keld-lane").unwrap();
    let co = &course::all()[k];
    let (p, h) = co.at(0.0, 0.0);
    (s.rig().him.x, s.rig().him.z) = (p[0], p[1]);
    s.make_town_at(p[0], p[1]);
    s.rig().vehicles.clear();
    s.spawn_t = 1.0e9;
    s.dispatch_t = 1.0e9;
    let id = s.spawn_car(CarKind::Trap, p[0], p[1], h, 0);
    s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().driver = Driver::Player;
    s.rig().him.car = Some(id);
    s.rig().him.cash = 500;
    let (q, _) = co.at(-15.0, 0.0);
    let pid = s.spawn_car(CarKind::Police, q[0], q[1], h, 0);
    s.rig().vehicles.iter_mut().find(|c| c.id == pid).unwrap().hb = true;
    let mut g = Game::new(k, rival::Kind::Farmer, Style::Steady, 3, true);
    g.bring_rival(&mut s);
    mine(&mut s).game = Some(g);
    let dt = 1.0 / 30.0;
    for _ in 0..(20.0 / dt) as usize {
        s.step(&Input::default(), dt);
    }
    assert_eq!(of(&s).game.as_ref().map(|g| g.stage), Some(Stage::Waiting), "held up, not taken on");
    for _ in 0..(15.0 / dt) as usize {
        s.step(&Input::default(), dt);
    }
    assert_eq!(of(&s).last, "watched");
    assert!(of(&s).game.as_ref().map_or(true, |g| g.stage == Stage::Over && g.rival.is_none()), "the other man goes");
    assert!(s.him().cash >= 500, "nothing staked (new ground found may pay)");
    assert_eq!(crate::record::of(&s).booked, 0);
}

/// (measurement, not a check: `cargo test --release -p chore_core panda_call_offs -- --ignored
/// --nocapture`) Over many seeds, a Keld Lane match taken on from the start the way a player
/// does (pulled up beside the man, stood), the town's traffic and its panda cars about: how
/// often a panda car calls it off, and when (before the off: held up or called off while lined;
/// after it, by seconds into the match). He comes up from 25 m off and pulls up at the start 7 s
/// later; with `AT_START=1` he is stood at the start from the first (as `trot-match`'s `cartp`).
#[test]
#[ignore]
fn panda_call_offs_measured() {
    let k = course::find("keld-lane").unwrap();
    let co = &course::all()[k];
    let (mut called, mut lined_off, mut first20, mut decided, mut held, mut n) = (0, 0, 0, 0, 0, 0);
    let mut when = Vec::new();
    for seed in 0..60u32 {
        let mut s = Sim::new(seed);
        // (he comes up from 25 m off, stood there 7 s, then pulls up at the start)
        let (p, h) = co.at(0.0, 0.0);
        let (q, _) = if std::env::var("AT_START").is_ok() { (p, h) } else { co.at(25.0, 0.0) };
        (s.rig().him.x, s.rig().him.z) = (q[0], q[1]);
        s.make_town_at(p[0], p[1]);
        s.rig().vehicles.clear();
        s.dispatch_t = 1.0e9;
        let id = s.spawn_car(CarKind::Trap, q[0], q[1], h, 0);
        s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().driver = Driver::Player;
        s.rig().him.car = Some(id);
        s.rig().him.cash = 500;
        let mut g = Game::new(k, rival::Kind::Farmer, Style::Steady, seed, true);
        g.bring_rival(&mut s);
        let t = mine(&mut s);
        t.bot = Bot::Feather;
        t.game = Some(g);
        let dt = 1.0 / 30.0;
        let (mut time, mut lined_at, mut on_at) = (0.0f32, None, None);
        let mut was_lined = false;
        loop {
            s.step(&Input::default(), dt);
            time += dt;
            if (time - 7.0).abs() < dt * 0.5 {
                let c = s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap();
                (c.x, c.z, c.vx, c.vz) = (p[0], p[1], 0.0, 0.0);
                (s.rig().him.x, s.rig().him.z) = (p[0], p[1]);
            }
            let Some(g) = of(&s).game.as_ref() else { break };
            if g.stage == Stage::Lined && lined_at.is_none() {
                lined_at = Some(time);
                was_lined = true;
            }
            if g.stage == Stage::On && on_at.is_none() {
                on_at = Some(time);
            }
            if g.stage == Stage::Over || time > 700.0 {
                break;
            }
        }
        n += 1;
        let last = of(&s).last;
        // (taken on later than the 2 s stood: a panda near the start held it up)
        if lined_at.is_some_and(|l| l > 9.6) {
            held += 1;
        }
        let secs = of(&s).game.as_ref().map_or(0.0, |g| g.clock);
        match (last, on_at) {
            ("police", None) if was_lined => lined_off += 1,
            ("police", Some(_)) => {
                called += 1;
                when.push(secs as i32);
                if secs < 20.0 {
                    first20 += 1;
                }
            }
            ("won" | "lost" | "out" | "beat", _) => decided += 1,
            _ => {}
        }
        println!("seed {seed}: {last} lined {lined_at:?} on {on_at:?} secs {secs:.0}");
        if lined_at.is_none() {
            for c in s.rig().vehicles.iter().filter(|c| c.kind.is_cop() && (c.x - p[0]).hypot(c.z - p[1]) < 160.0) {
                println!("  cop {} d {:.0} v {:.1} ai {} driver {:?} wreck {} stuck {:.1} officers {}", c.id, (c.x - p[0]).hypot(c.z - p[1]), c.vx.hypot(c.vz), c.ai.is_some(), c.driver, c.wreck, c.stuck, c.officers);
            }
        }
    }
    println!("KELD over {n} seeds: police before the off {lined_off}, police after the off {called} (of them in the first 20 s: {first20}; at {when:?} s), decided {decided}, take held up by a panda near the start {held}");
}
