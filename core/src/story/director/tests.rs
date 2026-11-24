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
/// its job runs; it is not lost "the motor is gone" every time it is set up again.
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
    for _ in 0..10 {
        if field(&d, "story_stage_id") == "shops" {
            break;
        }
        d.skip(&mut sim);
        d.update(&mut sim, DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "shops", "{}", d.snapshot());
    run(&mut d, &mut sim, 7.0);
    let job_car = sim.jobs.active.as_ref().filter(|j| j.kind == JobKind::Story).and_then(|j| j.car);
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

/// A chase lost (he goes down, P43): the motors are called off at once, nothing is set up while
/// he is down, and once he is up it is set up again from where it began, in a motor of the kind
/// he had, with the motors after him again and the same stage, not counted.
#[test]
fn a_lost_chase_is_set_up_again_from_its_start() {
    let id = "11-the-road-back";
    let mut sim = Sim::new(20264);
    let mut d = Director::default();
    assert!(d.start(&mut sim, id, true), "{:?}", d.errors);
    // (as the scenario does: a hatch, and he is sat in it as the chase begins)
    d.update(&mut sim, DT);
    let (x0, z0, h0) = (sim.player.x, sim.player.z, sim.player.heading);
    sim.spawn_car(CarKind::Hatch, x0 + 3.0, z0, h0, 0);
    sim.mount_nearest();
    skip_to(&mut d, &mut sim, "chase");
    let n = num(&d, "story_n");
    let from = (sim.player.x, sim.player.z);
    assert!(sim.player.car.is_some());
    assert!(sim.gang.forced.is_some(), "the chase sends his motors");
    // far off, down and out: the job is lost
    let (fx, fz) = (from.0 + 300.0, from.1 + 200.0);
    let car = sim.player.car.unwrap();
    if let Some(c) = sim.cars.iter_mut().find(|c| c.id == car) {
        c.x = fx;
        c.z = fz;
    }
    sim.player.x = fx;
    sim.player.z = fz;
    sim.player.dead = true;
    sim.job_fail("You were in no state to finish it");
    d.update(&mut sim, DT);
    assert!(sim.gang.forced.is_none(), "his motors are not called off when he goes down");
    for _ in 0..120 {
        d.update(&mut sim, DT);
    }
    assert!(sim.jobs.active.is_none(), "set up again while he is down");
    assert!((sim.player.x - fx).hypot(sim.player.z - fz) < 1.0, "moved while he is down");
    // up again: set up from its start
    sim.player.dead = false;
    sim.player.car = None;
    d.update(&mut sim, DT);
    assert_eq!((field(&d, "story_stage_id"), num(&d, "story_n"), field(&d, "story_mode")), ("chase".into(), n, "chase".into()));
    assert!(sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story), "the chase's job is not running again");
    assert!(sim.gang.forced.is_some(), "no motors after him again");
    assert!((sim.player.x - from.0).hypot(sim.player.z - from.1) < 40.0, "not put back where the chase began: {:.0},{:.0} not {:.0},{:.0}", sim.player.x, sim.player.z, from.0, from.1);
    let i = sim.player_car().expect("not put back in a motor");
    assert_eq!(sim.cars[i].kind, CarKind::Hatch);
    assert!(d.ui(&sim).unwrap().contains("\"fade\":1.00"), "no fade up from black");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// In a conversation his lines are shot over the shoulder of whoever he is talking to, not of
/// somebody else in the scene (11's constable up Garth Road, P45).
#[test]
fn his_lines_in_a_talk_are_shot_over_the_shoulder_of_whom_he_talks_to() {
    let id = "11-the-road-back";
    let mut sim = Sim::new(20265);
    let mut d = Director::default();
    assert!(d.start(&mut sim, id, true), "{:?}", d.errors);
    for _ in 0..20 {
        if field(&d, "story_stage_id") == "hide" {
            break;
        }
        d.skip(&mut sim);
        d.update(&mut sim, DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "hide");
    d.goto(&mut sim);
    let mut shot = false;
    for _ in 0..400 {
        d.update(&mut sim, DT);
        let line = field(&d, "story_line");
        if line == "m4" || line == "m8" {
            let (cam, _, _) = d.camera.expect("a talk has its camera");
            let (mx, mz, _) = d.actor_pos(&sim, "maureen").unwrap();
            let (cx, cz, _) = d.actor_pos(&sim, "constable").unwrap();
            let to_m = (cam[0] - mx).hypot(cam[2] - mz);
            assert!(to_m < 3.0, "his line is shot {to_m:.0} m from Maureen ({:.0} m from the constable)", (cam[0] - cx).hypot(cam[2] - cz));
            shot = true;
        }
        if field(&d, "story_mode") == "talk" {
            d.next();
        }
    }
    assert!(shot, "never got to his line: {}", d.snapshot());
}

/// A scene that keeps a road clear (`clear`, the viaduct's deck in 11, P47): no traffic is sent
/// onto it while it runs, what is on it goes when a cut scene begins, and it is open again after.
#[test]
fn a_scene_keeps_its_road_clear_of_traffic() {
    let id = "11-the-viaduct";
    let mut sim = Sim::new(20266);
    let mut d = Director::default();
    assert!(d.start(&mut sim, id, true), "{:?}", d.errors);
    d.update(&mut sim, DT);
    assert_eq!(sim.closed.len(), 1);
    let (dx, dz, _) = d.mark("deck").unwrap();
    let on_deck = |sim: &Sim| sim.cars.iter().filter(|c| c.driver == Driver::Ai && sim.in_closed(c.x, c.z)).count() + sim.humans.iter().filter(|h| h.kind == HKind::Ped && !h.actor && sim.in_closed(h.x, h.z)).count();
    // something already on it (as when the scene follows on), gone at the first cut
    let car = sim.spawn_car(CarKind::Sedan, dx + 2.6, dz + 30.0, PI, 0);
    if let Some(c) = sim.cars.iter_mut().find(|c| c.id == car) {
        c.driver = Driver::Ai;
    }
    d.flush(&mut sim);
    assert_eq!(on_deck(&sim), 0, "traffic left on the deck at a cut");
    // nothing sent on to it (and, out of sight, none on the way to it)
    for _ in 0..40 {
        run(&mut d, &mut sim, 0.5);
    }
    look(&mut sim, (dx + 400.0, dz + 400.0), (dx + 800.0, dz + 800.0));
    d.unseen(&mut sim);
    let deck = crate::roads::net().nearest(dx, dz, 10.0).unwrap().edge;
    assert!(sim.closed_edge(deck));
    assert!(!sim.cars.iter().any(|c| c.driver == Driver::Ai && c.ai.as_ref().is_some_and(|ai| sim.closed_between(ai.fi, ai.ti) || sim.closed_between(ai.ti, ai.ni))), "a car is sent over the deck");
    d.stop(&mut sim);
    assert!(sim.closed.is_empty(), "the road is not opened again");
}
