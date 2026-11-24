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
