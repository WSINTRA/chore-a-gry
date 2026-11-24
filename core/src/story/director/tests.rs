//! Tests of the story director as a state machine, on the real story: stages advance, are
//! skipped, fail and are set up again; scenes stop and the story is reset.
use super::*;

/// A field of the director's snapshot, as text.
fn field(d: &Director, k: &str) -> String {
    let snap = d.snapshot();
    let r = snap.split(&format!("\"{k}\":")).nth(1).unwrap_or_else(|| panic!("no {k} in {snap}"));
    r[..r.find(",\"").unwrap_or(r.len())].trim_matches('"').to_string()
}

fn num(d: &Director, k: &str) -> i32 {
    field(d, k).parse().unwrap()
}

const DT: f32 = 1.0 / 30.0;

/// Runs the director (and the game under it) for `secs` with no input.
fn run(d: &mut Director, sim: &mut Sim, secs: f32) {
    for _ in 0..(secs / DT).round() as usize {
        sim.step(&Input::default(), DT);
        d.update(sim, DT);
    }
}

/// Skips until the scene is in a stage of the given mode.
fn skip_to(d: &mut Director, sim: &mut Sim, mode: &str) {
    for _ in 0..40 {
        d.update(sim, DT);
        if field(d, "story_mode") == mode {
            return;
        }
        d.skip(sim);
    }
    panic!("no {mode} stage: {}", d.snapshot());
}

/// `story skip` ends the stage the scene is on, counts it, and goes on to the next; skipped
/// all the way, a scene comes to its end and is marked done.
#[test]
fn skipping_moves_a_scene_on_a_stage_at_a_time_to_its_end() {
    let id = "04-the-old-man";
    let sc = story().scene(id).unwrap();
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim, id, true), "{:?}", d.errors);
    let mut seen: Vec<String> = vec![];
    let mut skips = 0;
    for _ in 0..80 {
        d.update(&mut sim, DT);
        if d.st.done.contains(id) {
            break;
        }
        assert_eq!(field(&d, "story_scene"), id);
        let (sid, n, mode) = (field(&d, "story_stage_id"), num(&d, "story_n"), field(&d, "story_mode"));
        assert!(sc.stages.iter().any(|s| s.id == sid), "an unknown stage {sid}");
        if seen.last() != Some(&sid) {
            seen.push(sid.clone());
        }
        d.skip(&mut sim);
        skips += 1;
        if mode != "cut" {
            // (a cut scene is skipped to its end, which ends the stage on the next frame)
            assert_eq!(num(&d, "story_n"), n + 1, "skipping {sid} ({mode}) did not count it");
            assert_ne!(field(&d, "story_stage_id"), sid, "skipping {sid} ({mode}) stayed on it");
        }
    }
    assert!(d.st.done.contains(id), "not done after {skips} skips, at {seen:?}");
    // the stages came in the scene's order
    let order: Vec<usize> = seen.iter().map(|s| sc.stages.iter().position(|t| &t.id == s).unwrap()).collect();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "stages out of order: {seen:?}");
    assert!(seen.len() >= 4, "{seen:?}");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// A stage played as a job: dropped or failed, it is set up again after a moment, on the
/// same stage and without counting; done, the scene moves on.
#[test]
fn a_failed_stage_is_set_up_again_and_a_finished_one_moves_on() {
    let id = "04-the-old-man";
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim, id, true), "{:?}", d.errors);
    skip_to(&mut d, &mut sim, "job");
    let (sid, n) = (field(&d, "story_stage_id"), num(&d, "story_n"));
    let story_job = |sim: &Sim| sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story);
    assert!(story_job(&sim), "a job stage sets a story job going");
    // fail it, and walk off, so that the job set up again is not done at once
    sim.job_cancel();
    sim.player.x += 120.0;
    sim.player.y = ground_y(sim.player.x, sim.player.z);
    assert!(!story_job(&sim));
    run(&mut d, &mut sim, 1.0);
    assert_eq!((field(&d, "story_stage_id"), num(&d, "story_n"), field(&d, "story_mode")), (sid.clone(), n, "job".into()), "still on the stage while it waits");
    assert!(!story_job(&sim), "set up again too soon");
    // retry
    run(&mut d, &mut sim, 1.5);
    assert!(story_job(&sim), "the stage's job was not set up again: last {:?}, {}", sim.jobs.last, d.snapshot());
    assert_eq!((field(&d, "story_stage_id"), num(&d, "story_n")), (sid.clone(), n), "a retry is the same stage, not counted");
    // finish it: there, and on through the stage
    let mut moved = false;
    for _ in 0..40 {
        d.goto(&mut sim);
        run(&mut d, &mut sim, 0.25);
        if field(&d, "story_stage_id") != sid {
            moved = true;
            break;
        }
    }
    assert!(moved, "the stage did not end when its job was done: {}", d.snapshot());
    assert!(num(&d, "story_n") > n);
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// `story stop` drops a scene without finishing it and leaves what was learned;
/// `story reset` forgets everything; an unknown scene does not start.
#[test]
fn stopping_and_resetting_the_story() {
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(!d.start(&mut sim, "99-nowhere", true));
    assert_eq!(d.errors.len(), 1);
    d.errors.clear();
    d.st.done.insert("01-out".into());
    assert!(d.start(&mut sim, "04-the-old-man", true));
    skip_to(&mut d, &mut sim, "job");
    assert!(d.active() && sim.jobs.active.is_some());
    d.stop(&mut sim);
    assert!(!d.active() && sim.jobs.active.is_none(), "the scene's job goes with it");
    assert_eq!((field(&d, "story_scene"), field(&d, "story_mode"), num(&d, "story_stage")), (String::new(), "none".into(), -1));
    assert!(!d.st.done.contains("04-the-old-man") && d.st.done.contains("01-out"));
    d.reset(&mut sim);
    assert!(d.st.done.is_empty() && d.st.flags.is_empty() && d.st.scene.is_none());
}

/// A stage ridden on one of the scene's vehicles, with that vehicle gone (taken off on a job
/// and cleared away): the stage is set up with the scene's vehicle put back on its mark, and
/// its job runs; it is not lost "the motor is gone" every time it is set up again. It is put
/// back only once he is not looking at the mark (nothing pops in), and the stage's job first
/// asks him to get up on it.
#[test]
fn a_ride_stage_whose_vehicle_has_gone_gets_it_back_and_does_not_fail_over_and_over() {
    let id = "03-graft";
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim, id, true), "{:?}", d.errors);
    d.update(&mut sim, DT);
    let cart = d.vehicle("cart").expect("03-graft has a cart");
    sim.cars.retain(|c| c.id != cart);
    sim.jobs.rep = 40;
    // (he is looking at the cart's mark as the stage begins)
    let mark = d.mark("kerbgreen").unwrap();
    look(&mut sim, (mark.0 + 12.0, mark.1 + 12.0), (mark.0, mark.1));
    for _ in 0..10 {
        if field(&d, "story_stage_id") == "shops" {
            break;
        }
        d.skip(&mut sim);
        d.update(&mut sim, DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "shops", "{}", d.snapshot());
    // looking at the cart's mark: it is not put back in front of him
    let watch = |d: &mut Director, sim: &mut Sim, from: (f32, f32), at: (f32, f32), secs: f32| {
        for _ in 0..(secs / DT).round() as usize {
            sim.step(&Input::default(), DT);
            look(sim, from, at);
            d.update(sim, DT);
        }
    };
    watch(&mut d, &mut sim, (mark.0 + 12.0, mark.1 + 12.0), (mark.0, mark.1), 4.0);
    assert!(!sim.cars.iter().any(|c| c.is_trap() && (c.x - mark.0).hypot(c.z - mark.1) < 2.0), "the cart popped back onto its mark in view");
    assert!(!sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story), "the ride was set up without its cart");
    // he looks away: it is put back, and the stage is set up on it
    watch(&mut d, &mut sim, (mark.0 + 300.0, mark.1 + 300.0), (mark.0 + 600.0, mark.1 + 600.0), 3.0);
    let job_car = sim.jobs.active.as_ref().filter(|j| j.kind == JobKind::Story).and_then(|j| j.car);
    let first = sim.jobs.active.as_ref().map(|j| j.stages[0].text.clone()).unwrap_or_default();
    assert_eq!(first, "Get up on the trap", "the ride does not ask him to get on the trap first");
    assert!(job_car.is_some_and(|c| sim.cars.iter().any(|v| v.id == c && !v.wreck)), "the ride's job is not running on a live vehicle: last {:?}", sim.jobs.last);
    assert_ne!(sim.jobs.last, "failed:story");
    assert_eq!(sim.jobs.rep, 40, "the stage failed {} times", (40 - sim.jobs.rep) / 2);
    assert_eq!(field(&d, "story_stage_id"), "shops");
}

/// Points the game's camera from `from` at `at` (as the follow camera would be).
fn look(sim: &mut Sim, from: (f32, f32), at: (f32, f32)) {
    sim.cam.pos = crate::math::v3(from.0, ground_y(from.0, from.1) + 1.7, from.1);
    sim.cam.target = crate::math::v3(at.0, ground_y(at.0, at.1) + 1.0, at.1);
}

/// Nothing pops in or out in view: walking home at the end of 01 the cob is already off his
/// tether (the flag is set as the scene begins, at the prison); 02 following on puts out Maureen
/// and the bale only once he is not looking at their marks, and Maureen walks in from out of
/// sight if he is still looking when she is needed.
#[test]
fn scenes_following_on_put_nothing_out_in_view() {
    let mut sim = Sim::new(20262);
    let mut d = Director::default();
    assert!(d.start(&mut sim, "01-out", true));
    // (the game's hour, as the shell tells it, is near 02's: it follows on without a dip)
    d.hour = 9.4;
    run(&mut d, &mut sim, 0.2);
    assert!(d.st.flags.contains("cob.gone"), "the cob is gone from the start");
    // he is at the prison: the cob goes at once, nobody sees it
    run(&mut d, &mut sim, 0.2);
    assert!(sim.horses.iter().filter(|h| h.spot.home).all(|h| h.away), "the cob is still on his tether");
    // to the walk home, and home, looking up The Green at the wagon and the mare
    for _ in 0..12 {
        if field(&d, "story_stage_id") == "home" {
            break;
        }
        d.skip(&mut sim);
        d.update(&mut sim, DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "home");
    d.goto(&mut sim);
    let eye = |sim: &Sim| (sim.player.x - 6.0, sim.player.z + 4.0);
    for _ in 0..60 {
        sim.step(&Input::default(), DT);
        let e = eye(&sim);
        look(&mut sim, e, (-21.0, -60.0));
        d.update(&mut sim, DT);
        if d.scene_id() == Some("02-the-green") {
            break;
        }
    }
    assert_eq!(d.scene_id(), Some("02-the-green"));
    // Maureen and the bale are in view: not put out yet
    let waiting = d.run.as_ref().unwrap().waiting.clone();
    assert!(waiting.iter().any(|w| matches!(w, Waiting::Prop(_))), "the bale popped in: {waiting:?}");
    assert!(waiting.iter().any(|w| matches!(w, Waiting::Cast(_))), "Maureen popped in: {waiting:?}");
    assert!(d.actor_pos(&sim, "maureen").is_none());
    // he looks away (south, down The Green): they are put out
    let (px, pz) = (sim.player.x, sim.player.z);
    look(&mut sim, (px + 5.0, pz + 5.0), (px + 5.0, pz + 60.0));
    d.update(&mut sim, DT);
    assert!(d.run.as_ref().unwrap().waiting.is_empty());
    assert!(d.actor_pos(&sim, "maureen").is_some());
}

/// A `put` of someone in view is a walk, finished once out of sight; Maureen needed while still
/// waiting walks in from out of sight.
#[test]
fn people_needed_in_view_walk_in_and_a_put_in_view_walks() {
    let mut sim = Sim::new(20263);
    let mut d = Director::default();
    assert!(d.start(&mut sim, "02-the-green", true));
    d.update(&mut sim, DT);
    let maureen = d.mark("maureen").unwrap();
    // Maureen held back as if she had been in view when the scene began
    {
        let run = d.run.as_mut().unwrap();
        let k = story().scene("02-the-green").unwrap().cast.iter().position(|p| p.cast == "maureen").unwrap();
        let a = run.actors.iter().position(|a| a.cast == "maureen").unwrap();
        let id = run.actors.remove(a).id;
        sim.humans.retain(|h| h.id != id);
        run.waiting.push(Waiting::Cast(k));
    }
    look(&mut sim, (maureen.0 - 20.0, maureen.1 + 10.0), (maureen.0, maureen.1));
    d.call_in(&mut sim, "maureen");
    let (x, z, _) = d.actor_pos(&sim, "maureen").expect("she is called in");
    assert!((x - maureen.0).hypot(z - maureen.1) > 20.0, "she popped in on her mark");
    assert!(!sim.in_sight(x, z, 1.0), "she popped in in view");
    // put her on the hearth while he watches: she walks
    let hearth = d.mark("hearth").unwrap();
    look(&mut sim, (hearth.0 - 10.0, hearth.1 - 10.0), (x, z));
    let before = d.actor_pos(&sim, "maureen").unwrap();
    d.apply(&mut sim, &Effect::Put("maureen".into(), "hearth".into()));
    let after = d.actor_pos(&sim, "maureen").unwrap();
    assert_eq!((before.0, before.1), (after.0, after.1), "she jumped in view");
    assert_eq!(d.run.as_ref().unwrap().puts.len(), 1);
    // out of sight: done
    look(&mut sim, (hearth.0 + 300.0, hearth.1 + 300.0), (hearth.0 + 600.0, hearth.1 + 600.0));
    d.unseen(&mut sim);
    let (x, z, _) = d.actor_pos(&sim, "maureen").unwrap();
    assert!((x - hearth.0).hypot(z - hearth.1) < 0.1);
}

/// The hour never changes in view: a scene following on at another time of day begins under a
/// dip to black. Until the picture is black nothing changes (no hour, no new scene); at black the
/// hour is set and the new scene's people and props are put out at once; then it fades in.
#[test]
fn a_scene_at_another_hour_follows_on_under_a_dip_to_black() {
    let mut sim = Sim::new(20262);
    let mut d = Director::default();
    assert!(d.start(&mut sim, "01-out", true));
    d.hour = 8.5;
    for _ in 0..12 {
        if field(&d, "story_stage_id") == "home" {
            break;
        }
        d.skip(&mut sim);
        d.update(&mut sim, DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "home");
    d.goto(&mut sim);
    let eye = |sim: &Sim| (sim.player.x - 6.0, sim.player.z + 4.0);
    let step = |d: &mut Director, sim: &mut Sim| {
        sim.step(&Input::default(), DT);
        let e = eye(sim);
        look(sim, e, (-21.0, -60.0));
        d.update(sim, DT);
    };
    for _ in 0..60 {
        step(&mut d, &mut sim);
        if d.st.done.contains("01-out") {
            break;
        }
    }
    assert!(d.st.done.contains("01-out"));
    d.out.clear();
    let fade = |d: &mut Director, sim: &Sim| -> f32 {
        let u = d.ui(sim).unwrap_or_else(|| d.ui_last.clone());
        let f = u.split("\"fade\":").nth(1).unwrap().to_string();
        f[..f.find(',').unwrap()].parse().unwrap()
    };
    // fading out: the old picture, the old hour
    let mut last = 0.0;
    for _ in 0..25 {
        step(&mut d, &mut sim);
        assert_eq!(d.scene_id(), None, "02 began before the picture was black");
        assert!(!d.out.iter().any(|o| matches!(o, Out::Hour(_) | Out::Clock(_))), "the hour changed in view");
        let f = fade(&mut d, &sim);
        assert!(f >= last, "the fade went back: {f} after {last}");
        last = f;
    }
    assert!(last > 0.5, "not fading out: {last}");
    // black: 02 begins at its hour, everything put out at once
    for _ in 0..10 {
        step(&mut d, &mut sim);
    }
    assert_eq!(d.scene_id(), Some("02-the-green"));
    assert!(d.out.iter().any(|o| matches!(o, Out::Hour(h) if (*h - 9.5).abs() < 1e-3)), "02's hour was not set: {:?}", d.out);
    assert!(fade(&mut d, &sim) > 0.99);
    assert!(d.run.as_ref().unwrap().waiting.is_empty(), "something still waits to be put out under the black");
    assert!(d.actor_pos(&sim, "maureen").is_some());
    // and it fades in
    run(&mut d, &mut sim, 2.5);
    assert!(fade(&mut d, &sim) < 0.01);
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// Pulled up on a trap by someone he is to talk to, he gets down of his own accord and the talk
/// begins once he is down; a cut scene that walks him somewhere stands him down off the trap.
#[test]
fn he_gets_down_off_a_trap_to_talk() {
    let id = "04-the-old-man";
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim, id, true), "{:?}", d.errors);
    for _ in 0..10 {
        if field(&d, "story_stage_id") == "arrive" {
            break;
        }
        d.skip(&mut sim);
        d.update(&mut sim, DT);
    }
    let seat = |sim: &mut Sim, x: f32, z: f32| {
        let t = sim.spawn_car(CarKind::Trap, x, z, 0.0, 0);
        let c = sim.cars.iter_mut().find(|c| c.id == t).unwrap();
        c.driver = Driver::Player;
        c.hb = false;
        sim.player.car = Some(t);
        sim.player.x = x;
        sim.player.z = z;
    };
    // on a trap at the gate as the lesson begins
    assert_eq!(field(&d, "story_stage_id"), "arrive");
    let gate = d.mark("gate").unwrap();
    seat(&mut sim, gate.0, gate.1);
    d.skip(&mut sim);
    d.update(&mut sim, DT);
    assert_eq!((field(&d, "story_stage_id"), field(&d, "story_mode")), ("lesson".to_string(), "cut".to_string()));
    assert!(sim.player.car.is_none(), "the lesson walks him to Abraham with him sat on the trap");
    // the talk: he comes back up to Abraham on a trap, and pulls up a few metres off
    d.skip(&mut sim);
    let (ax, az, _) = d.actor_pos(&sim, "abraham").unwrap();
    sim.player.x = ax + 25.0;
    sim.player.z = az;
    for _ in 0..4 {
        d.update(&mut sim, DT);
        if field(&d, "story_mode") == "approach" {
            break;
        }
    }
    assert_eq!((field(&d, "story_stage_id"), field(&d, "story_mode")), ("words".to_string(), "approach".to_string()));
    seat(&mut sim, ax + 5.0, az + 3.0);
    let mut talked = false;
    for _ in 0..(5.0 / DT) as usize {
        sim.step(&Input::default(), DT);
        d.update(&mut sim, DT);
        if field(&d, "story_mode") == "talk" {
            talked = true;
            break;
        }
    }
    assert!(talked, "the talk never began with him pulled up on the trap: {}", d.snapshot());
    assert!(sim.player.car.is_none() && sim.player.board.is_none(), "he talks from the trap");
}

/// What a scene leaves about does not outlast the hand-over: 03 ends with Garbo leaning on the
/// trap beside him in view; 04, four hours later, begins under a dip, and he is gone at black,
/// not before (in view) and not after (popping off the trap later). He is still on his trap.
#[test]
fn the_last_scenes_people_go_under_the_dip() {
    let mut sim = Sim::new(20264);
    let mut d = Director::default();
    d.st.done.extend(["01-out".to_string(), "02-the-green".to_string()]);
    assert!(d.start(&mut sim, "03-graft", true));
    d.hour = 13.0;
    for _ in 0..12 {
        if field(&d, "story_stage_id") == "shops" {
            break;
        }
        d.skip(&mut sim);
        d.update(&mut sim, DT);
    }
    d.mount(&mut sim, "cart");
    let garbo = d.run.as_ref().unwrap().actors.iter().find(|a| a.cast == "garbo").map(|a| a.id).expect("garbo");
    // through the stages to the end, looking at Garbo
    let watch = |d: &mut Director, sim: &mut Sim| {
        sim.step(&Input::default(), DT);
        if let Some(h) = sim.humans.iter().find(|h| h.id == garbo) {
            let at = (h.x, h.z);
            look(sim, (at.0 + 6.0, at.1 + 6.0), at);
        }
        d.update(sim, DT);
    };
    for _ in 0..40 {
        if d.st.done.contains("03-graft") {
            break;
        }
        d.goto(&mut sim);
        d.skip(&mut sim);
        for _ in 0..3 {
            watch(&mut d, &mut sim);
        }
    }
    assert!(d.st.done.contains("03-graft"), "{}", d.snapshot());
    assert!(sim.humans.iter().any(|h| h.id == garbo), "Garbo vanished in view as 03 ended");
    for _ in 0..60 {
        watch(&mut d, &mut sim);
        if d.scene_id().is_some() {
            break;
        }
        assert!(sim.humans.iter().any(|h| h.id == garbo), "Garbo vanished in view before the black");
    }
    assert_eq!(d.scene_id(), Some("04-the-old-man"));
    assert!(!sim.humans.iter().any(|h| h.id == garbo), "Garbo outlasts the hand-over");
    assert!(sim.player.car.is_some(), "he was taken off his trap");
}

/// A scene whose vehicle he has brought with him: 06 ends with the mare driven home to the very
/// spot where 07 keeps her. Following on, 07 takes the one he is sat on as its own (no second
/// trap put out on top of it), and its ride asks for that one.
#[test]
fn a_scene_takes_the_vehicle_he_brought_as_its_own() {
    let mut sim = Sim::new(20265);
    let mut d = Director::default();
    assert!(d.start(&mut sim, "07-the-approach", true));
    let spot = d.mark("trapspot").unwrap();
    d.stop(&mut sim);
    sim.cars.retain(|c| !c.is_trap());
    let t = sim.spawn_car(CarKind::Trap, spot.0 + 1.5, spot.1, 0.0, 1);
    sim.cars.iter_mut().find(|c| c.id == t).unwrap().driver = Driver::Player;
    sim.player.car = Some(t);
    sim.player.x = spot.0 + 1.5;
    sim.player.z = spot.1;
    assert!(d.start(&mut sim, "07-the-approach", false));
    assert_eq!(d.vehicle("mare"), Some(t), "07 put out a mare of its own");
    assert_eq!(sim.cars.iter().filter(|c| c.is_trap() && (c.x - spot.0).hypot(c.z - spot.1) < 10.0).count(), 1, "two traps on the one spot");
}
