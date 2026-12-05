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
        d.update(&mut sim.cued(), DT);
    }
}

/// Skips until the scene is in a stage of the given mode.
fn skip_to(d: &mut Director, sim: &mut Sim, mode: &str) {
    for _ in 0..40 {
        d.update(&mut sim.cued(), DT);
        if field(d, "story_mode") == mode {
            return;
        }
        d.skip(&mut sim.cued());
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
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    let mut seen: Vec<String> = vec![];
    let mut skips = 0;
    for _ in 0..80 {
        d.update(&mut sim.cued(), DT);
        if d.st.done.contains(id) {
            break;
        }
        assert_eq!(field(&d, "story_scene"), id);
        let (sid, n, mode) = (field(&d, "story_stage_id"), num(&d, "story_n"), field(&d, "story_mode"));
        assert!(sc.stages.iter().any(|s| s.id == sid), "an unknown stage {sid}");
        if seen.last() != Some(&sid) {
            seen.push(sid.clone());
        }
        d.skip(&mut sim.cued());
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
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    skip_to(&mut d, &mut sim, "job");
    let (sid, n) = (field(&d, "story_stage_id"), num(&d, "story_n"));
    let story_job = |sim: &Sim| crate::jobs::on(sim).is_some_and(|j| j.kind == JobKind::Story);
    assert!(story_job(&sim), "a job stage sets a story job going");
    // fail it, and walk off, so that the job set up again is not done at once
    crate::jobs::with(&mut sim, |j, s| j.job_cancel(s));
    sim.rig().him.x += 120.0;
    sim.rig().him.y = ground_y(sim.him().x, sim.him().z);
    assert!(!story_job(&sim));
    run(&mut d, &mut sim, 1.0);
    assert_eq!((field(&d, "story_stage_id"), num(&d, "story_n"), field(&d, "story_mode")), (sid.clone(), n, "job".into()), "still on the stage while it waits");
    assert!(!story_job(&sim), "set up again too soon");
    // retry
    run(&mut d, &mut sim, 1.5);
    assert!(story_job(&sim), "the stage's job was not set up again: last {:?}, {}", crate::jobs::of(&sim).last, d.snapshot());
    assert_eq!((field(&d, "story_stage_id"), num(&d, "story_n")), (sid.clone(), n), "a retry is the same stage, not counted");
    // finish it: there, and on through the stage
    let mut moved = false;
    for _ in 0..40 {
        d.goto(&mut sim.cued());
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
    assert!(!d.start(&mut sim.cued(), "99-nowhere", true));
    assert_eq!(d.errors.len(), 1);
    d.errors.clear();
    d.st.done.insert("01-out".into());
    assert!(d.start(&mut sim.cued(), "04-the-old-man", true));
    skip_to(&mut d, &mut sim, "job");
    assert!(d.active() && crate::jobs::of(&sim).active.is_some());
    d.stop(&mut sim.cued());
    assert!(!d.active() && crate::jobs::of(&sim).active.is_none(), "the scene's job goes with it");
    assert_eq!((field(&d, "story_scene"), field(&d, "story_mode"), num(&d, "story_stage")), (String::new(), "none".into(), -1));
    assert!(!d.st.done.contains("04-the-old-man") && d.st.done.contains("01-out"));
    d.reset(&mut sim.cued());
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
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    d.update(&mut sim.cued(), DT);
    let cart = d.vehicle("cart").expect("03-graft has a cart");
    sim.rig().vehicles.retain(|c| c.id != cart);
    sim.progress.rep = 40;
    // (he is looking at the cart's mark as the stage begins)
    let mark = d.mark("kerbgreen").unwrap();
    look(&mut sim, (mark.0 + 12.0, mark.1 + 12.0), (mark.0, mark.1));
    for _ in 0..10 {
        if field(&d, "story_stage_id") == "shops" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "shops", "{}", d.snapshot());
    // looking at the cart's mark: it is not put back in front of him
    let watch = |d: &mut Director, sim: &mut Sim, from: (f32, f32), at: (f32, f32), secs: f32| {
        for _ in 0..(secs / DT).round() as usize {
            sim.step(&Input::default(), DT);
            look(sim, from, at);
            d.update(&mut sim.cued(), DT);
        }
    };
    watch(&mut d, &mut sim, (mark.0 + 12.0, mark.1 + 12.0), (mark.0, mark.1), 4.0);
    assert!(!sim.cars().iter().any(|c| c.is_trap() && (c.x - mark.0).hypot(c.z - mark.1) < 2.0), "the cart popped back onto its mark in view");
    assert!(!crate::jobs::on(&sim).is_some_and(|j| j.kind == JobKind::Story), "the ride was set up without its cart");
    // he looks away: it is put back, and the stage is set up on it
    watch(&mut d, &mut sim, (mark.0 + 300.0, mark.1 + 300.0), (mark.0 + 600.0, mark.1 + 600.0), 3.0);
    let job_car = crate::jobs::on(&sim).filter(|j| j.kind == JobKind::Story).and_then(|j| j.car);
    let first = crate::jobs::on(&sim).map(|j| j.stages[0].text.clone()).unwrap_or_default();
    assert_eq!(first, "Get up on the trap", "the ride does not ask him to get on the trap first");
    assert!(job_car.is_some_and(|c| sim.cars().iter().any(|v| v.id == c && !v.wreck)), "the ride's job is not running on a live vehicle: last {:?}", crate::jobs::of(&sim).last);
    assert_ne!(crate::jobs::of(&sim).last, "failed:story");
    assert_eq!(sim.progress.rep, 40, "the stage failed {} times", (40 - sim.progress.rep) / 2);
    assert_eq!(field(&d, "story_stage_id"), "shops");
}

/// Points the game's camera from `from` at `at` (as the follow camera would be).
fn look(sim: &mut Sim, from: (f32, f32), at: (f32, f32)) {
    sim.frame(sim.shot().aimed(crate::math::v3(from.0, ground_y(from.0, from.1) + 1.7, from.1), crate::math::v3(at.0, ground_y(at.0, at.1) + 1.0, at.1)));
}

/// Nothing pops in or out in view: walking home at the end of 01 the cob is already off his
/// tether (the flag is set as the scene begins, at the prison); 02 following on puts out Maureen
/// and the bale only once he is not looking at their marks, and Maureen walks in from out of
/// sight if he is still looking when she is needed.
#[test]
fn scenes_following_on_put_nothing_out_in_view() {
    let mut sim = Sim::new(20262);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "01-out", true));
    // (the game's hour, as the shell tells it, is near 02's: it follows on without a dip)
    d.hour = 9.4;
    run(&mut d, &mut sim, 0.2);
    assert!(d.st.flags.contains("cob.gone"), "the cob is gone from the start");
    // he is at the prison: the cob goes at once, nobody sees it
    run(&mut d, &mut sim, 0.2);
    assert!(crate::animals::of(&sim).horses.iter().filter(|h| h.spot.home).all(|h| h.away), "the cob is still on his tether");
    // to the walk home, and home, looking up The Green at the wagon and the mare
    for _ in 0..12 {
        if field(&d, "story_stage_id") == "home" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "home");
    d.goto(&mut sim.cued());
    let eye = |sim: &Sim| (sim.him().x - 6.0, sim.him().z + 4.0);
    for _ in 0..60 {
        sim.step(&Input::default(), DT);
        let e = eye(&sim);
        look(&mut sim, e, (-21.0, -60.0));
        d.update(&mut sim.cued(), DT);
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
    let (px, pz) = (sim.him().x, sim.him().z);
    look(&mut sim, (px + 5.0, pz + 5.0), (px + 5.0, pz + 60.0));
    d.update(&mut sim.cued(), DT);
    assert!(d.actor_pos(&sim, "maureen").is_some());
    // (and the cob's cut rope by his stake, once that is behind him too)
    let (tx, tz, _) = d.mark("tether").unwrap();
    let (ax, az) = ((px - tx) / (px - tx).hypot(pz - tz), (pz - tz) / (px - tx).hypot(pz - tz));
    look(&mut sim, (tx + ax * 20.0, tz + az * 20.0), (tx + ax * 80.0, tz + az * 80.0));
    d.update(&mut sim.cued(), DT);
    assert!(d.run.as_ref().unwrap().waiting.is_empty(), "{:?}", d.run.as_ref().unwrap().waiting);
}

/// A `put` of someone in view is a walk, finished once out of sight; Maureen needed while still
/// waiting walks in from out of sight.
#[test]
fn people_needed_in_view_walk_in_and_a_put_in_view_walks() {
    let mut sim = Sim::new(20263);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "02-the-green", true));
    d.update(&mut sim.cued(), DT);
    let maureen = d.mark("maureen").unwrap();
    // Maureen held back as if she had been in view when the scene began
    {
        let run = d.run.as_mut().unwrap();
        let k = story().scene("02-the-green").unwrap().cast.iter().position(|p| p.cast == "maureen").unwrap();
        let a = run.actors.iter().position(|a| a.cast == "maureen").unwrap();
        let id = run.actors.remove(a).id;
        sim.rig().people.retain(|h| h.id != id);
        run.waiting.push(Waiting::Cast(k));
    }
    look(&mut sim, (maureen.0 - 20.0, maureen.1 + 10.0), (maureen.0, maureen.1));
    d.call_in(&mut sim.cued(), "maureen");
    let (x, z, _) = d.actor_pos(&sim, "maureen").expect("she is called in");
    assert!((x - maureen.0).hypot(z - maureen.1) > 20.0, "she popped in on her mark");
    assert!(!sim.in_sight(x, z, 1.0), "she popped in in view");
    // put her on the hearth while he watches: she walks
    let hearth = d.mark("hearth").unwrap();
    look(&mut sim, (hearth.0 - 10.0, hearth.1 - 10.0), (x, z));
    let before = d.actor_pos(&sim, "maureen").unwrap();
    d.apply(&mut sim.cued(), &Effect::Put("maureen".into(), "hearth".into()));
    let after = d.actor_pos(&sim, "maureen").unwrap();
    assert_eq!((before.0, before.1), (after.0, after.1), "she jumped in view");
    assert_eq!(d.run.as_ref().unwrap().puts.len(), 1);
    // out of sight: done
    look(&mut sim, (hearth.0 + 300.0, hearth.1 + 300.0), (hearth.0 + 600.0, hearth.1 + 600.0));
    d.unseen(&mut sim.cued());
    let (x, z, _) = d.actor_pos(&sim, "maureen").unwrap();
    assert!((x - hearth.0).hypot(z - hearth.1) < 0.1);
}

/// 10's getaway (P1, P42, P44): the police are stood down for the scene's beats, so a knock on
/// the way raises no heat; and with the van wrecked under him he goes down behind a fade and
/// comes back where the stage began, the stage set up again with the van back on its mark, his
/// cash only down by the bill.
#[test]
fn a_wrecked_getaway_goes_down_and_retries_the_stage_with_the_police_stood_down() {
    let id = "10-the-warehouse";
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    d.update(&mut sim.cued(), DT);
    for _ in 0..20 {
        if field(&d, "story_stage_id") == "away" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "away", "{}", d.snapshot());
    run(&mut d, &mut sim, 0.5);
    let start = (sim.him().x, sim.him().z);
    d.mount(&mut sim.cued(), "getaway");
    run(&mut d, &mut sim, 1.0);
    assert!(sim.him().car.is_some(), "not on the van");
    // what would have called them: running someone down, ramming a police car
    sim.crime(40.0, 3);
    run(&mut d, &mut sim, 0.5);
    assert_eq!(sim.heat.level, 0, "the police came for a story beat");
    sim.rig().him.cash = 129;
    let van = sim.him().car.unwrap();
    let vi = sim.cars().iter().position(|c| c.id == van).unwrap();
    sim.explode_car(vi);
    assert!(sim.him().dead, "the van blew up and he was fine");
    let paid = sim.him().cash;
    assert!(paid <= 129, "cash went up to {paid} going down");
    let mut fade: f32 = 0.0;
    for _ in 0..(8.0 / DT) as usize {
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        fade = fade.max(sim.down_fade());
        if let Some(u) = d.ui(&sim) {
            if sim.down_fade() > 0.5 {
                assert!(!u.contains("\"fade\":0.00"), "the page is not told to fade: {u}");
            }
        }
    }
    assert!(fade > 0.99, "no fade going down");
    assert!(!sim.him().dead);
    assert!((sim.him().x - start.0).hypot(sim.him().z - start.1) < 1.0, "not back where the stage began");
    assert_eq!(field(&d, "story_stage_id"), "away", "the stage moved on");
    let job_car = crate::jobs::on(&sim).filter(|j| j.kind == JobKind::Story).and_then(|j| j.car);
    assert!(job_car.is_some_and(|c| c != van && sim.cars().iter().any(|v| v.id == c && !v.wreck && v.burn < 0.0)), "the stage is not set up again on a sound van: {:?}", crate::jobs::of(&sim).last);
    assert!(sim.him().cash <= paid, "cash went up after going down");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// A cut scene shields him (P2): an arrest or a beating in it does not happen, and after the
/// scene the police are as ever.
#[test]
fn a_cut_scene_shields_him_and_a_finished_scene_lets_the_police_back() {
    let id = "09-the-exchange";
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    skip_to(&mut d, &mut sim, "cut");
    d.update(&mut sim.cued(), DT);
    assert!(sim.asked.shield && sim.asked.stand_down);
    sim.heat.level = 1;
    sim.heat.busting = true;
    sim.heat.bust_t = 5.0;
    sim.hurt_player(500.0);
    run(&mut d, &mut sim, 1.0);
    assert!(!sim.him().dead, "nicked or flogged in a cut scene");
    assert_eq!(sim.heat.level, 0);
    d.stop(&mut sim.cued());
    d.update(&mut sim.cued(), DT);
    assert!(!sim.asked.shield && !sim.asked.stand_down && sim.asked.retry.is_none());
    sim.crime(0.0, 1);
    assert_eq!(sim.heat.level, 1, "outside a scene a crime calls them");
}

/// A chase lost (he goes down, P43): the motors are called off at once, nothing is set up while
/// he is down, and once he is up it is set up again from where it began, in a motor of the kind
/// he had, with the motors after him again and the same stage, not counted.
#[test]
fn a_lost_chase_is_set_up_again_from_its_start() {
    let id = "11-the-road-back";
    let mut sim = Sim::new(20264);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    // (as the scenario does: a hatch, and he is sat in it as the chase begins)
    d.update(&mut sim.cued(), DT);
    let (x0, z0, h0) = (sim.him().x, sim.him().z, sim.him().heading);
    sim.spawn_car(CarKind::Hatch, x0 + 3.0, z0, h0, 0);
    sim.mount_nearest();
    skip_to(&mut d, &mut sim, "chase");
    let n = num(&d, "story_n");
    let from = (sim.him().x, sim.him().z);
    assert!(sim.him().car.is_some());
    assert!(crate::gang::of(&sim).forced.is_some(), "the chase sends his motors");
    // far off, down and out: the job is lost
    let (fx, fz) = (from.0 + 300.0, from.1 + 200.0);
    let car = sim.him().car.unwrap();
    if let Some(c) = sim.rig().vehicles.iter_mut().find(|c| c.id == car) {
        c.x = fx;
        c.z = fz;
    }
    sim.rig().him.x = fx;
    sim.rig().him.z = fz;
    sim.rig().him.dead = true;
    crate::jobs::with(&mut sim, |j, s| j.job_fail(s, "You were in no state to finish it"));
    d.update(&mut sim.cued(), DT);
    assert!(crate::gang::of(&sim).forced.is_none(), "his motors are not called off when he goes down");
    for _ in 0..120 {
        d.update(&mut sim.cued(), DT);
    }
    assert!(crate::jobs::of(&sim).active.is_none(), "set up again while he is down");
    assert!((sim.him().x - fx).hypot(sim.him().z - fz) < 1.0, "moved while he is down");
    // up again: set up from its start
    sim.rig().him.dead = false;
    sim.rig().him.car = None;
    d.update(&mut sim.cued(), DT);
    assert_eq!((field(&d, "story_stage_id"), num(&d, "story_n"), field(&d, "story_mode")), ("chase".into(), n, "chase".into()));
    assert!(crate::jobs::on(&sim).is_some_and(|j| j.kind == JobKind::Story), "the chase's job is not running again");
    assert!(crate::gang::of(&sim).forced.is_some(), "no motors after him again");
    assert!((sim.him().x - from.0).hypot(sim.him().z - from.1) < 40.0, "not put back where the chase began: {:.0},{:.0} not {:.0},{:.0}", sim.him().x, sim.him().z, from.0, from.1);
    let i = sim.player_car().expect("not put back in a motor");
    assert_eq!(sim.cars()[i].kind, CarKind::Hatch);
    assert!(d.ui(&sim).unwrap().contains("\"fade\":1.00"), "no fade up from black");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// A chase lost by going down, the game running as it does in play (P43 with P44): the screen
/// goes to black once and comes up once, he is moved once (by `Sim::respawn`, straight to where
/// the chase is set up again, beside a fresh motor of his kind), the chase is called again on the
/// same stage, and his cash is down by the bill and nothing more.
#[test]
fn a_chase_lost_by_going_down_wakes_once_behind_one_fade_and_runs_again() {
    let id = "11-the-road-back";
    let mut sim = Sim::new(20264);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    d.update(&mut sim.cued(), DT);
    let (x0, z0, h0) = (sim.him().x, sim.him().z, sim.him().heading);
    sim.spawn_car(CarKind::Hatch, x0 + 3.0, z0, h0, 0);
    sim.mount_nearest();
    skip_to(&mut d, &mut sim, "chase");
    let n = num(&d, "story_n");
    let from = (sim.him().x, sim.him().z);
    assert!(crate::gang::of(&sim).forced.is_some(), "the chase sends his motors");
    assert!(sim.asked.stand_down && !sim.asked.shield);
    run(&mut d, &mut sim, 0.5);
    // his motor blows up under him
    sim.rig().him.cash = 1000;
    let car = sim.him().car.expect("not in his motor");
    let ci = sim.cars().iter().position(|c| c.id == car).unwrap();
    sim.explode_car(ci);
    assert!(sim.him().dead, "the motor blew up and he was fine");
    let billed = sim.him().cash;
    assert!(billed < 1000, "no bill");
    let (mut jumps, mut last) = (0, (sim.him().x, sim.him().z));
    let (mut fade, mut peak, mut rises_after_peak) = (0.0f32, 0.0f32, 0);
    let mut again = None;
    for f in 0..(9.0 / DT) as usize {
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        let p = (sim.him().x, sim.him().z);
        if (p.0 - last.0).hypot(p.1 - last.1) > 4.0 {
            jumps += 1;
        }
        last = p;
        if let Some(u) = d.ui(&sim) {
            let v: f32 = u.split("\"fade\":").nth(1).and_then(|r| r[..r.find(',').unwrap()].parse().ok()).unwrap();
            if peak > 0.99 && v > fade + 0.01 {
                rises_after_peak += 1;
            }
            fade = v;
            peak = peak.max(v);
        }
        if again.is_none() && !sim.him().dead && crate::jobs::on(&sim).is_some_and(|j| j.kind == JobKind::Story) {
            again = Some(f);
        }
    }
    assert!(again.is_some(), "the chase was not called again: {}", d.snapshot());
    assert!(peak > 0.99, "never went to black");
    assert_eq!(rises_after_peak, 0, "a second fade after the wake");
    assert_eq!(jumps, 1, "moved {jumps} times");
    assert_eq!((field(&d, "story_stage_id"), num(&d, "story_n"), field(&d, "story_mode")), ("chase".into(), n, "chase".into()));
    assert!(crate::gang::of(&sim).forced.is_some(), "no motors after him again");
    assert!((sim.him().x - from.0).hypot(sim.him().z - from.1) < 40.0, "not put back where the chase began");
    let i = sim.player_car().expect("not put back in a motor");
    assert_eq!(sim.cars()[i].kind, CarKind::Hatch);
    assert_ne!(sim.cars()[i].id, car, "back in the burnt-out wreck");
    assert!(sim.him().cash <= billed, "cash went up from {billed} to {} going down", sim.him().cash);
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// In a conversation his lines are shot over the shoulder of whoever he is talking to, not of
/// somebody else in the scene (11's constable up Garth Road, P45).
#[test]
fn his_lines_in_a_talk_are_shot_over_the_shoulder_of_whom_he_talks_to() {
    let id = "11-the-road-back";
    let mut sim = Sim::new(20265);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    for _ in 0..20 {
        if field(&d, "story_stage_id") == "hide" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "hide");
    d.goto(&mut sim.cued());
    let mut shot = false;
    for _ in 0..400 {
        d.update(&mut sim.cued(), DT);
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

/// M12, "closer on lines": a conversation opens on its wider shot, then each line is a medium
/// close-up of the speaker over the other's shoulder, long enough a lens for the mouth to read
/// (a full speech opening 20 px or more of a 720-line picture), and a choice goes wide again.
#[test]
fn a_talk_goes_in_close_on_whoever_speaks() {
    let id = "11-the-road-back";
    let mut sim = Sim::new(20265);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    for _ in 0..20 {
        if field(&d, "story_stage_id") == "hide" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    d.goto(&mut sim.cued());
    let (mut opening, mut close, mut lines) = (false, 0, std::collections::BTreeSet::new());
    let (mut since, mut last, mut first) = (0.0, String::new(), None::<String>);
    for _ in 0..900 {
        d.update(&mut sim.cued(), DT);
        if field(&d, "story_mode") != "talk" {
            continue;
        }
        let line = field(&d, "story_line");
        if line.is_empty() {
            continue;
        }
        since = if line == last { since + DT } else { 0.0 };
        last = line.clone();
        let first = first.get_or_insert_with(|| line.clone()).clone();
        let Some((_, _, fov)) = d.camera else { continue };
        let px: f32 = field(&d, "story_mouth_px").parse().unwrap();
        if line == first && since < 1.0 {
            assert!((fov - lens_fov(40.0)).abs() < 1e-3, "the talk opens wide");
            opening = true;
        }
        if line != first && since > 0.3 {
            assert!(fov < lens_fov(40.0) - 1e-3, "line {line} is not shot closer");
            assert!(px >= 20.0, "line {line}: the mouth is {px:.0} px");
            close += 1;
            lines.insert(line);
        }
        if since > 1.5 {
            d.next();
        }
    }
    assert!(opening && close > 30 && lines.len() >= 3, "opening {opening}, {close} close frames over {} lines", lines.len());
}

/// A scene that keeps a road clear (`clear`, the viaduct's deck in 11, P47): no traffic is sent
/// onto it while it runs, what is on it goes when a cut scene begins, and it is open again after.
#[test]
fn a_scene_keeps_its_road_clear_of_traffic() {
    let id = "11-the-viaduct";
    let mut sim = Sim::new(20266);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    d.update(&mut sim.cued(), DT);
    assert_eq!(sim.closed.len(), 1);
    let (dx, dz, _) = d.mark("deck").unwrap();
    let on_deck = |sim: &Sim| sim.cars().iter().filter(|c| c.driver == Driver::Ai && sim.in_closed(c.x, c.z)).count() + sim.people().iter().filter(|h| h.kind == HKind::Ped && !h.actor && sim.in_closed(h.x, h.z)).count();
    // something already on it (as when the scene follows on), gone at the first cut
    let car = sim.spawn_car(CarKind::Sedan, dx + 2.6, dz + 30.0, PI, 0);
    if let Some(c) = sim.rig().vehicles.iter_mut().find(|c| c.id == car) {
        c.driver = Driver::Ai;
    }
    d.flush(&mut sim.cued());
    assert_eq!(on_deck(&sim), 0, "traffic left on the deck at a cut");
    // nothing sent on to it (and, out of sight, none on the way to it)
    for _ in 0..40 {
        run(&mut d, &mut sim, 0.5);
    }
    look(&mut sim, (dx + 400.0, dz + 400.0), (dx + 800.0, dz + 800.0));
    d.unseen(&mut sim.cued());
    let deck = crate::roads::net().nearest(dx, dz, 10.0).unwrap().edge;
    assert!(sim.closed_edge(deck));
    assert!(!sim.cars().iter().any(|c| c.driver == Driver::Ai && c.ai.as_ref().is_some_and(|ai| sim.closed_between(ai.fi, ai.ti) || sim.closed_between(ai.ti, ai.ni))), "a car is sent over the deck");
    d.stop(&mut sim.cued());
    assert!(sim.closed.is_empty(), "the road is not opened again");
}

/// A road kept clear of traps only (`clear <mark> <radius> traps`, 01-out's prison road): a
/// horse and trap on it goes at the cut, a car stays, and the traffic sent there is cars.
#[test]
fn a_road_kept_clear_of_traps_keeps_its_cars() {
    let id = "01-out";
    let mut sim = Sim::new(20267);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    d.update(&mut sim.cued(), DT);
    // (past the release cut, whose set is closed to everything while it plays)
    while field(&d, "story_mode") == "cut" {
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    assert!(!sim.closed.is_empty() && sim.closed.iter().all(|c| c.3), "not closed to traps only: {:?}", sim.closed);
    let (kx, kz, _) = d.mark("kerb").unwrap();
    let e = crate::roads::net().nearest(kx, kz, 30.0).unwrap().edge;
    assert!(sim.closed_edge_to(e, true) && !sim.closed_edge(e), "the prison road is closed to cars too");
    let trap = sim.spawn_car(CarKind::Trap, kx + 20.0, kz, 0.0, 0);
    let car = sim.spawn_car(CarKind::Sedan, kx - 20.0, kz, 0.0, 0);
    for c in sim.rig().vehicles.iter_mut().filter(|c| c.id == trap || c.id == car) {
        c.driver = Driver::Ai;
    }
    d.flush(&mut sim.cued());
    assert!(!sim.cars().iter().any(|c| c.id == trap), "the trap is left on the prison road");
    assert!(sim.cars().iter().any(|c| c.id == car), "a car went with the traps");
    // traffic keeps coming, none of it traps on the prison road
    let mut cars = 0;
    for _ in 0..60 {
        run(&mut d, &mut sim, 0.5);
        assert!(!sim.cars().iter().any(|c| c.is_trap() && c.driver == Driver::Ai && sim.in_closed_to(c.x, c.z, true)), "a trap on the prison road");
        cars = cars.max(sim.cars().iter().filter(|c| !c.is_trap() && c.driver == Driver::Ai && sim.in_closed_to(c.x, c.z, true)).count());
    }
    assert!(cars > 0, "no cars on the prison road");
    d.stop(&mut sim.cued());
    assert!(sim.closed.is_empty());
}

/// Beat 5's street fight (`fight lad-one:brawler lad-two:coward`), fought by the harness's
/// fighter a shade harder than a player (`box edge 2`, as the scene's scenario has it): it
/// runs to several exchanges, both lads have a go, and when they have had enough the stage ends
/// and they let him be: not squared up to, walking off or on the floor, never stood on him.
#[test]
fn a_story_fight_has_exchanges_and_the_losers_leave_him_be() {
    let id = "05-crossing-over";
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    skip_to(&mut d, &mut sim, "fight");
    let men: Vec<u32> = match &d.run.as_ref().unwrap().phase {
        Phase::Fight { men, .. } => men.iter().map(|a| a.id).collect(),
        _ => unreachable!(),
    };
    assert_eq!(men.len(), 2);
    crate::fight::mine(&mut sim).auto = true;
    crate::fight::mine(&mut sim).edge = 2.0;
    let n = num(&d, "story_n");
    let (mut t, mut hit) = (0.0, std::collections::BTreeSet::new());
    while num(&d, "story_n") == n && t < 150.0 {
        let before: Vec<f32> = men.iter().map(|m| crate::fight::of(&sim).fighter(*m).map_or(0.0, |f| f.daze)).collect();
        run(&mut d, &mut sim, DT);
        for (k, m) in men.iter().enumerate() {
            if crate::fight::of(&sim).fighter(*m).is_some_and(|f| f.daze > before[k] + 0.02) {
                hit.insert(*m);
            }
        }
        t += DT;
    }
    assert!(num(&d, "story_n") > n, "the fight did not end in {t:.0} s: landed {} taken {}", crate::fight::of(&sim).landed, crate::fight::of(&sim).taken);
    eprintln!("the fight: {t:.1} s, {} landed, {} taken, {} down", crate::fight::of(&sim).landed, crate::fight::of(&sim).taken, crate::fight::of(&sim).kos);
    assert!(t > 8.0, "over in {t:.1} s");
    assert!(crate::fight::of(&sim).landed >= 6, "only {} punches landed in {t:.0} s", crate::fight::of(&sim).landed);
    assert_eq!(hit.len(), 2, "one of them was never touched");
    // it is over for them: he is not squared up, and they go off or stay down
    run(&mut d, &mut sim, 1.5);
    assert!(!crate::fight::of(&sim).lock, "still squared up to {}", crate::fight::of(&sim).target);
    let (px, pz) = (sim.him().x, sim.him().z);
    let at = |sim: &Sim| men.iter().map(|m| sim.people().iter().find(|h| h.id == *m).map(|h| ((h.x - px).hypot(h.z - pz), h.rag.is_some()))).collect::<Vec<_>>();
    let a0 = at(&sim);
    for _ in 0..30 {
        run(&mut d, &mut sim, 0.5);
        for (k, q) in at(&sim).iter().enumerate() {
            if let Some((dist, _)) = q {
                assert!(*dist > 1.2, "a lad is on him {:.1} m away", dist);
                assert!(crate::fight::of(&sim).fighter(men[k]).is_none_or(|f| !f.hostile || f.out), "a lad is still after him");
            }
        }
    }
    for (k, q) in at(&sim).iter().enumerate() {
        if let (Some((d1, down)), Some((d0, _))) = (q, a0[k]) {
            // (one who ran off is already well away)
            assert!(*down || d0 > 30.0 || *d1 > d0 + 6.0, "lad {k} stood his ground: {d0:.1} m then {d1:.1} m");
        }
    }
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// 01's bus cut: the bus is nowhere until the cut drives it up to the stop; Ladjo rides in it
/// into town; it pulls onto its stand at the bus station and he is left on the platform, not in
/// the road. The bus has its driver and nobody else gets in; it goes when the scene does.
#[test]
fn the_bus_cut_takes_him_into_town_on_the_bus() {
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "01-out", true), "{:?}", d.errors);
    let held = |sim: &Sim| sim.cars().iter().filter(|c| c.held).map(|c| c.id).collect::<Vec<_>>();
    assert!(held(&sim).is_empty(), "the bus is out before the cut");
    for _ in 0..10 {
        d.update(&mut sim.cued(), DT);
        if field(&d, "story_stage_id") == "bus" && field(&d, "story_mode") == "cut" {
            break;
        }
        d.skip(&mut sim.cued());
    }
    assert_eq!(field(&d, "story_stage_id"), "bus", "{}", d.snapshot());
    // pulling in at the stop: on the road, slowing, with its driver
    d.seek(&mut sim.cued(), 5.0);
    let bus = held(&sim);
    assert_eq!(bus.len(), 1, "one bus");
    let c = sim.cars().iter().find(|c| c.id == bus[0]).unwrap();
    assert_eq!((c.kind, c.driver), (CarKind::Bus, Driver::Ai));
    let (sx, sz, _) = d.mark("busstop").unwrap();
    assert!((c.x - sx).hypot(c.z - sz) < 6.0 && c.speed() > 0.5, "at ({:.1},{:.1}) going {:.1}", c.x, c.z, c.speed());
    // on the road into town: he is aboard
    d.seek(&mut sim.cued(), 13.0);
    assert_eq!(sim.him().car, Some(bus[0]), "he is not on the bus");
    let c = sim.cars().iter().find(|c| c.id == bus[0]).unwrap();
    assert!((sim.him().x - c.x).hypot(sim.him().z - c.z) < 0.1);
    let (ax, az, _) = d.mark("road1").unwrap();
    let (bx, bz, _) = d.mark("road2").unwrap();
    assert!((c.x - ax).hypot(c.z - az) > 10.0 && (c.x - bx).hypot(c.z - bz) > 10.0 && c.speed() > 8.0, "the bus is not on its way along the road");
    // played out: it stands on its stand, door shut, and he is up on the platform
    d.skip(&mut sim.cued());
    d.update(&mut sim.cued(), DT);
    assert_ne!(field(&d, "story_stage_id"), "bus");
    let c = sim.cars().iter().find(|c| c.id == bus[0]).unwrap();
    let (tx, tz, _) = d.mark("stand").unwrap();
    assert!((c.x - tx).hypot(c.z - tz) < 0.2 && c.speed() < 0.01 && c.door == 0.0 && c.driver == Driver::Ai);
    assert_eq!(sim.him().car, None);
    let st = places::find("Skelby Bus Station").unwrap();
    let up = (sim.him().x - st.x) * st.fx + (sim.him().z - st.z) * st.fz;
    assert!(up > 32.3 && up < 39.7, "he is {up:.1} m into the bus station, not on the platform (32-40)");
    // F beside it does not get him in
    let (bx, bz) = c.local(-1.6, 1.0);
    sim.rig().him.x = bx;
    sim.rig().him.z = bz;
    sim.step(&Input { use_pressed: true, ..Default::default() }, DT);
    run(&mut d, &mut sim, 1.5);
    assert!(sim.him().car.is_none() && sim.posing().him.board.is_none(), "he got into the bus");
    // the scene over, it goes
    d.stop(&mut sim.cued());
    assert!(held(&sim).is_empty(), "the bus was left about");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}


/// The hour never changes in view: a scene following on at another time of day begins under a
/// dip to black. Until the picture is black nothing changes (no hour, no new scene); at black the
/// hour is set and the new scene's people and props are put out at once; then it fades in.
#[test]
fn a_scene_at_another_hour_follows_on_under_a_dip_to_black() {
    let mut sim = Sim::new(20262);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "01-out", true));
    d.hour = 8.5;
    for _ in 0..12 {
        if field(&d, "story_stage_id") == "home" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    assert_eq!(field(&d, "story_stage_id"), "home");
    d.goto(&mut sim.cued());
    let eye = |sim: &Sim| (sim.him().x - 6.0, sim.him().z + 4.0);
    let step = |d: &mut Director, sim: &mut Sim| {
        sim.step(&Input::default(), DT);
        let e = eye(sim);
        look(sim, e, (-21.0, -60.0));
        d.update(&mut sim.cued(), DT);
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
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    for _ in 0..10 {
        if field(&d, "story_stage_id") == "arrive" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    let seat = |sim: &mut Sim, x: f32, z: f32| {
        let t = sim.spawn_car(CarKind::Trap, x, z, 0.0, 0);
        let c = sim.rig().vehicles.iter_mut().find(|c| c.id == t).unwrap();
        c.driver = Driver::Player;
        c.hb = false;
        sim.rig().him.car = Some(t);
        sim.rig().him.x = x;
        sim.rig().him.z = z;
    };
    // on a trap at the gate as the lesson begins
    assert_eq!(field(&d, "story_stage_id"), "arrive");
    let gate = d.mark("gate").unwrap();
    seat(&mut sim, gate.0, gate.1);
    d.skip(&mut sim.cued());
    d.update(&mut sim.cued(), DT);
    assert_eq!((field(&d, "story_stage_id"), field(&d, "story_mode")), ("lesson".to_string(), "cut".to_string()));
    assert!(sim.him().car.is_none(), "the lesson walks him to Abraham with him sat on the trap");
    // the talk: he comes back up to Abraham on a trap, and pulls up a few metres off
    d.skip(&mut sim.cued());
    let (ax, az, _) = d.actor_pos(&sim, "abraham").unwrap();
    sim.rig().him.x = ax + 25.0;
    sim.rig().him.z = az;
    for _ in 0..4 {
        d.update(&mut sim.cued(), DT);
        if field(&d, "story_mode") == "approach" {
            break;
        }
    }
    assert_eq!((field(&d, "story_stage_id"), field(&d, "story_mode")), ("words".to_string(), "approach".to_string()));
    seat(&mut sim, ax + 5.0, az + 3.0);
    let mut talked = false;
    for _ in 0..(5.0 / DT) as usize {
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        if field(&d, "story_mode") == "talk" {
            talked = true;
            break;
        }
    }
    assert!(talked, "the talk never began with him pulled up on the trap: {}", d.snapshot());
    assert!(sim.him().car.is_none() && sim.posing().him.board.is_none(), "he talks from the trap");
}

/// What a scene leaves about does not outlast the hand-over: 03 ends with Garbo leaning on the
/// trap beside him in view; 04, four hours later, begins under a dip, and he is gone at black,
/// not before (in view) and not after (popping off the trap later). He is still on his trap.
#[test]
fn the_last_scenes_people_go_under_the_dip() {
    let mut sim = Sim::new(20264);
    let mut d = Director::default();
    d.st.done.extend(["01-out".to_string(), "02-the-green".to_string()]);
    assert!(d.start(&mut sim.cued(), "03-graft", true));
    d.hour = 13.0;
    for _ in 0..12 {
        if field(&d, "story_stage_id") == "shops" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    d.mount(&mut sim.cued(), "cart");
    let garbo = d.run.as_ref().unwrap().actors.iter().find(|a| a.cast == "garbo").map(|a| a.id).expect("garbo");
    // through the stages to the end, looking at Garbo
    let watch = |d: &mut Director, sim: &mut Sim| {
        sim.step(&Input::default(), DT);
        if let Some(h) = sim.people().iter().find(|h| h.id == garbo) {
            let at = (h.x, h.z);
            look(sim, (at.0 + 6.0, at.1 + 6.0), at);
        }
        d.update(&mut sim.cued(), DT);
    };
    for _ in 0..40 {
        if d.st.done.contains("03-graft") {
            break;
        }
        d.goto(&mut sim.cued());
        d.skip(&mut sim.cued());
        for _ in 0..3 {
            watch(&mut d, &mut sim);
        }
    }
    assert!(d.st.done.contains("03-graft"), "{}", d.snapshot());
    assert!(sim.people().iter().any(|h| h.id == garbo), "Garbo vanished in view as 03 ended");
    for _ in 0..60 {
        watch(&mut d, &mut sim);
        if d.scene_id().is_some() {
            break;
        }
        assert!(sim.people().iter().any(|h| h.id == garbo), "Garbo vanished in view before the black");
    }
    assert_eq!(d.scene_id(), Some("04-the-old-man"));
    assert!(!sim.people().iter().any(|h| h.id == garbo), "Garbo outlasts the hand-over");
    assert!(sim.him().car.is_some(), "he was taken off his trap");
}

/// A scene whose vehicle he has brought with him: 06 ends with the mare driven home to the very
/// spot where 07 keeps her. Following on, 07 takes the one he is sat on as its own (no second
/// trap put out on top of it), and its ride asks for that one.
#[test]
fn a_scene_takes_the_vehicle_he_brought_as_its_own() {
    let mut sim = Sim::new(20265);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "07-the-approach", true));
    let spot = d.mark("trapspot").unwrap();
    d.stop(&mut sim.cued());
    sim.rig().vehicles.retain(|c| !c.is_trap());
    let t = sim.spawn_car(CarKind::Trap, spot.0 + 1.5, spot.1, 0.0, 1);
    sim.rig().vehicles.iter_mut().find(|c| c.id == t).unwrap().driver = Driver::Player;
    sim.rig().him.car = Some(t);
    sim.rig().him.x = spot.0 + 1.5;
    sim.rig().him.z = spot.1;
    assert!(d.start(&mut sim.cued(), "07-the-approach", false));
    assert_eq!(d.vehicle("mare"), Some(t), "07 put out a mare of its own");
    assert_eq!(sim.cars().iter().filter(|c| c.is_trap() && (c.x - spot.0).hypot(c.z - spot.1) < 10.0).count(), 1, "two traps on the one spot");
}


/// 08's silent cut (P13): Abraham is in it even if he was lost on the way (run down and taken
/// away), nobody else stands at the call box, the road there is closed while it plays and open
/// again when it is over.
#[test]
fn a_cut_scene_has_its_cast_and_its_set_to_itself() {
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "08-the-ordeal", true), "{:?}", d.errors);
    for _ in 0..30 {
        d.update(&mut sim.cued(), DT);
        if field(&d, "story_stage_id") == "found" {
            break;
        }
        d.skip(&mut sim.cued());
    }
    assert_eq!(field(&d, "story_stage_id"), "found", "{}", d.snapshot());
    // Abraham is lost, and a stranger stands at the box
    let id = d.run.as_ref().unwrap().actors.iter().find(|a| a.cast == "abraham").unwrap().id;
    sim.rig().people.retain(|h| h.id != id);
    let (bx, bz, _) = d.mark("box").unwrap();
    let i = sim.spawn_human(HKind::Ped, bx + 0.8, bz + 1.2);
    let stranger = sim.people()[i].id;
    let closed = sim.closed.len();
    d.skip(&mut sim.cued());
    d.update(&mut sim.cued(), DT);
    assert_eq!((field(&d, "story_stage_id"), field(&d, "story_mode")), ("silent".into(), "cut".into()), "{}", d.snapshot());
    d.seek(&mut sim.cued(), 8.0);
    let (ox, oz, _) = d.mark("oldman").unwrap();
    let (ax, az, _) = d.actor_pos(&sim, "abraham").expect("no Abraham in the cut");
    assert!((ax - ox).hypot(az - oz) < 0.5, "Abraham is {:.1} m from his mark", (ax - ox).hypot(az - oz));
    assert!(!sim.people().iter().any(|h| h.id == stranger), "a stranger stands at the box");
    assert!(sim.closed.len() > closed, "the street is not closed for the cut");
    // "close on abraham" looks at Abraham, not at Ladjo
    let cam = d.camera.unwrap();
    assert!((cam.1[0] - ax).hypot(cam.1[2] - az) < 0.3, "the close shot looks at {:?}, not at Abraham", cam.1);
    d.skip(&mut sim.cued());
    d.update(&mut sim.cued(), DT);
    assert_ne!(field(&d, "story_stage_id"), "silent");
    assert_eq!(sim.closed.len(), closed, "the street is not opened again");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// The camera's line of sight (P15, P18, P19): a van parked between it and a face blocks it,
/// somebody standing there does, and a clear line does not.
#[test]
fn the_camera_sees_past_nothing_in_the_way() {
    let mut sim = Sim::new(20261);
    let (x0, z0) = (sim.him().x, sim.him().z);
    sim.rig().vehicles.clear();
    sim.rig().people.clear();
    crate::animals::mine(&mut sim).horses.clear();
    // looking along +x at a face 6 m off, over open ground (no walls there)
    let open = |x: f32, z: f32| sim.world().ray_boxes(crate::math::v3(x, ground_y(x, z) + 1.6, z), crate::math::v3(1.0, 0.0, 0.0), 6.5).is_none();
    let (x, z) = (0..80).map(|k| (x0 + (k % 9) as f32 * 4.0, z0 + (k / 9) as f32 * 4.0)).find(|&(x, z)| open(x, z)).expect("no open ground");
    let gy = ground_y(x, z);
    let (eye, face) = ([x, gy + 1.6, z], [x + 6.0, gy + 1.6, z]);
    assert!(clear_view(&sim, eye, face, &[], &[]));
    let van = sim.spawn_car(CarKind::Van, x + 3.0, z, 0.0, 0);
    assert!(!clear_view(&sim, eye, face, &[], &[]), "seen through a van");
    assert!(clear_view(&sim, eye, face, &[], &[van]), "its own vehicle is in the way");
    sim.rig().vehicles.clear();
    let i = sim.spawn_human(HKind::Ped, x + 2.5, z + 0.1);
    sim.rig().people[i].y = ground_y(x + 2.5, z + 0.1);
    let id = sim.people()[i].id;
    assert!(!clear_view(&sim, eye, face, &[], &[]), "seen through somebody");
    assert!(clear_view(&sim, eye, face, &[id], &[]));
}

/// P68: when a cut scene is over the game's camera has the picture back at its own framing, at
/// once: at the phone box in 08 (where it came back a step from his head looking down on the
/// road, and then with the box's frame across a third of the picture), after each of the two
/// cuts there it has three metres or more of room behind him, is not lifted over him and is in
/// nothing solid, whichever way it was turned when the cut began.
#[test]
fn after_a_cut_the_games_camera_has_room_behind_him() {
    for turn in 0..8 {
        let mut sim = Sim::new(20266);
        let mut d = Director::default();
        assert!(d.start(&mut sim.cued(), "08-the-ordeal", true), "{:?}", d.errors);
        for _ in 0..40 {
            if field(&d, "story_stage_id") == "phone" {
                break;
            }
            d.skip(&mut sim.cued());
            d.update(&mut sim.cued(), DT);
        }
        assert_eq!(field(&d, "story_stage_id"), "phone", "{}", d.snapshot());
        d.goto(&mut sim.cued());
        sim.look_along(crate::math::wrap_angle(turn as f32 * PI / 4.0));
        let mut seen = vec![];
        for _ in 0..(180.0 / DT) as usize {
            let before = field(&d, "story_mode");
            sim.step(&Input::default(), DT);
            d.update(&mut sim.cued(), DT);
            let stage = field(&d, "story_stage_id");
            if before == "cut" && field(&d, "story_mode") != "cut" {
                // (the frame after: the camera as the simulation has it, following him)
                sim.step(&Input::default(), DT);
                let ((dist, lift), at) = (sim.follow_room(), sim.shot());
                assert!(lift == 0.0 && dist >= 3.0, "turned {turn}, after the cut before {stage}: the camera {:.2} m behind him, lifted {:.2}", dist, lift);
                assert!(!sim.world().solid_at(at.pos, 0.12), "turned {turn}, after the cut before {stage}: the camera is inside something");
                seen.push(stage.clone());
            }
            if stage == "after" || d.scene_id().is_none() {
                break;
            }
            if field(&d, "story_mode") == "narrate" {
                d.skip(&mut sim.cued());
            }
        }
        assert_eq!(seen, ["found", "after"], "turned {turn}: {}", d.snapshot());
        assert!(d.errors.is_empty(), "{:?}", d.errors);
    }
}

/// A scene's props stay while it runs (P17, P21): 07's bale at the camp, put out at The Green
/// when the scene begins, is still there when he is far off across town; its patrin and camp
/// fire are out; and 04's brazier and water butt are on their marks.
#[test]
fn a_scenes_props_are_kept_and_its_lines_things_are_there() {
    use crate::world::PropKind;
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "07-the-approach", true), "{:?}", d.errors);
    let (sx, sz, _) = d.mark("abseat").unwrap();
    let bale = |sim: &Sim| sim.props.iter().any(|p| p.kind == PropKind::Bale && (p.x - sx).hypot(p.z - sz) < 0.5);
    assert!(bale(&sim), "no bale at the camp");
    for kind in [PropKind::Patrin, PropKind::Campfire] {
        assert!(sim.props.iter().any(|p| p.kind == kind), "no {kind:?}");
    }
    // he goes off across town, and the camp's ground is dropped
    let (ex, ez, _) = d.mark("edge").unwrap();
    sim.rig().him.x = ex + 400.0;
    sim.rig().him.z = ez;
    sim.rig().him.y = ground_y(sim.him().x, sim.him().z);
    run(&mut d, &mut sim, 3.0);
    assert!(bale(&sim), "the bale went with the map");
    d.stop(&mut sim.cued());
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "04-the-old-man", true), "{:?}", d.errors);
    for (m, kind) in [("brazier", PropKind::Brazier), ("butt", PropKind::Butt)] {
        let (x, z, _) = d.mark(m).unwrap();
        assert!(sim.props.iter().any(|p| p.kind == kind && (p.x - x).hypot(p.z - z) < 0.2), "no {kind:?} at {m}");
    }
}

/// 12-home: the camp is staged though he starts 750 m off on the moor road: the bale Abraham sits
/// on is still there when he gets down to it (a scene's props are kept while their block is not
/// loaded), the camp's cobs graze in Raven Gill Intake (the horses on the skyline), not about the
/// fire, and the fire is lit.
#[test]
fn the_homecoming_has_its_bale_its_fire_and_the_cobs_out_in_the_intake() {
    let mut sim = Sim::new(20268);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "12-home", true), "{:?}", d.errors);
    run(&mut d, &mut sim, 1.0);
    let (bx, bz, _) = d.mark("abseat").unwrap();
    assert!(sim.props.iter().any(|p| (p.x - bx).hypot(p.z - bz) < 0.1), "no bale on its mark");
    // the cut at the lane end played, and the drive under way, up on the moor
    skip_to(&mut d, &mut sim, "job");
    run(&mut d, &mut sim, 20.0);
    assert!(sim.props.iter().any(|p| (p.x - bx).hypot(p.z - bz) < 0.1), "the bale went while he was away");
    sim.take_shown();
    run(&mut d, &mut sim, 0.5);
    assert!(sim.shown().iter().any(|f| matches!(f, Fx::Hearth { .. })), "the fire is not lit");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
    // and at the camp (12-the-papers begins there), the cobs out in the intake
    let mut sim = Sim::new(20268);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "12-the-papers", true), "{:?}", d.errors);
    run(&mut d, &mut sim, 40.0);
    let (fx, fz, _) = d.mark("fire").unwrap();
    let (hx, hz, _) = d.mark("horses").unwrap();
    // the loose cobs stay up on the ridge by their mark; the tethered ones graze the pitch's
    // edges, clear of the fire
    let loose: Vec<(f32, f32)> = crate::animals::of(&sim).horses.iter().filter(|h| (h.x - fx).hypot(h.z - fz) < 120.0 && h.spot.roam > 0.0).map(|h| (h.x, h.z)).collect();
    assert!(loose.len() >= 2, "no cobs out on the ridge: {loose:?}");
    for (x, z) in loose {
        assert!((x - hx).hypot(z - hz) < 25.0, "a loose cob {:.0} m from its mark, {:.0} m from the fire", (x - hx).hypot(z - hz), (x - fx).hypot(z - fz));
    }
    let tethered: Vec<(f32, f32)> = crate::animals::of(&sim).horses.iter().filter(|h| (h.x - fx).hypot(h.z - fz) < 120.0 && h.spot.roam == 0.0).map(|h| (h.x, h.z)).collect();
    assert!(!tethered.is_empty(), "no cobs on their tethers at the camp");
    for (x, z) in tethered {
        assert!((x - fx).hypot(z - fz) > 4.0, "a tethered cob {:.1} m from the fire", (x - fx).hypot(z - fz));
    }
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// 05: the cob is with Maureen's mare while his trap burns, not on his tether by the fire, nor
/// in the trap's shafts: it stands unhitched, nobody can get up on it, and no horse is by it.
#[test]
fn the_cob_is_off_the_green_while_the_trap_burns() {
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "05-crossing-over", true), "{:?}", d.errors);
    run(&mut d, &mut sim, 0.5);
    assert!(crate::animals::of(&sim).horses.iter().filter(|h| h.spot.home).all(|h| h.away), "the cob is on his tether");
    assert!(no_horse_by_the_burning_trap(&d, &sim), "05's trap was not put out");
    // he walks up to it: nothing to get on
    let t = d.vehicle("cart").and_then(|id| sim.cars().iter().find(|c| c.id == id)).map(|c| c.local(1.4, -0.7)).unwrap();
    (sim.rig().him.x, sim.rig().him.z) = t;
    sim.step(&Input::default(), DT);
    assert_ne!(sim.prompt, "Get on the trap");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// 05's trap, if it is out yet: unhitched, and no horse, loose or in shafts, stands by it. True
/// if it is out.
fn no_horse_by_the_burning_trap(d: &Director, sim: &Sim) -> bool {
    let Some(c) = d.vehicle("cart").and_then(|id| sim.cars().iter().find(|c| c.id == id)) else { return false };
    assert!(c.is_trap() && c.unhitched, "05's trap has a horse in its shafts");
    let near = |x: f32, z: f32| (x - c.x).hypot(z - c.z) < 8.0;
    assert!(!crate::animals::of(sim).horses.iter().any(|h| !h.away && near(h.x, h.z)), "a horse stands by the burning trap");
    assert!(!sim.cars().iter().any(|o| o.id != c.id && o.is_trap() && !o.unhitched && near(o.x, o.z)), "a horse and trap stands by the burning trap");
    true
}

/// Where a take is loudest (seconds), to stand the page's clock there.
fn loudest(take: &str) -> f32 {
    let lv = |s: f32| crate::story::mouth::level(take, s + crate::story::mouth::LEAD).unwrap_or(0.0);
    (0..600).map(|i| i as f32 / 100.0).max_by(|a, b| lv(*a).total_cmp(&lv(*b))).unwrap()
}

/// A recorded line moves the speaker's mouth by the take's own clock and only while it plays:
/// shut before the page starts it, open where the take is loud, shut once it has ended (lip
/// sync, harness/tasks/mouth.md M1, M7).
#[test]
fn a_recorded_line_moves_the_mouth_only_while_its_take_plays() {
    let id = "06-market-day";
    let mut sim = Sim::new(20267);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    d.goto(&mut sim.cued());
    for _ in 0..600 {
        d.update(&mut sim.cued(), DT);
        if field(&d, "story_line") == "s1" {
            break;
        }
    }
    let take = d.speaking_take().unwrap_or_else(|| panic!("nobody speaks: {}", d.snapshot()));
    assert_eq!(take, "06-market-day.s1");
    assert!(crate::story::mouth::has(&take), "no track for {take}");
    let sophi = d.run.as_ref().unwrap().actors.iter().find(|a| a.cast == "sophi").unwrap().id;
    let perf = |d: &mut Director, sim: &mut Sim, pos: f32| {
        d.voice = (take.clone(), pos);
        d.update(&mut sim.cued(), DT);
        assert_eq!(field(d, "story_line"), "s1");
        sim.acting.perf(sophi)
    };
    let talk = |d: &mut Director, sim: &mut Sim, pos: f32| opening(&perf(d, sim, pos));
    assert_eq!(talk(&mut d, &mut sim, -1.0), 0.0, "shut before the take plays");
    assert!((0..80).any(|i| talk(&mut d, &mut sim, i as f32 * 0.05) > 0.35), "open (5 degrees or more) in the take");
    // the take's shapes (M8): where Rhubarb heard an m, b or p the lips are pressed together
    use crate::story::mouth;
    assert!(mouth::has_visemes(&take));
    let a = (0..600).map(|i| i as f32 / 100.0).find(|t| mouth::viseme(&take, t + mouth::LEAD).unwrap().press == 1.0).expect("an m, b or p in the take");
    let p = perf(&mut d, &mut sim, a);
    assert!(p.mouth.press == 1.0 && p.talk == 0.0, "{:?}", p.mouth);
    assert_eq!(talk(&mut d, &mut sim, 30.0), 0.0, "shut after it has ended");
    assert_eq!(perf(&mut d, &mut sim, 30.0).mouth, Default::default());
    // the page playing some other take says nothing of this one
    d.voice = ("06-market-day.l1".into(), loudest(&take));
    d.update(&mut sim.cued(), DT);
    assert_eq!(opening(&sim.acting.perf(sophi)), 0.0);
}

/// How far speech has a mouth open: by loudness or by the shape of a viseme.
fn opening(p: &crate::gesture::Perform) -> f32 {
    p.talk.max(p.mouth.jaw)
}

/// The lines of a conversation over a ride move the mouths too: hers at the wheel, his in the
/// passenger seat (06's ride to the market, harness/tasks/mouth.md M9).
#[test]
fn whoever_speaks_on_a_ride_moves_their_mouth() {
    let id = "06-market-day";
    let mut sim = Sim::new(20268);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    skip_to(&mut d, &mut sim, "ride");
    let mut seen = vec![];
    for _ in 0..3000 {
        let line = field(&d, "story_line");
        if let Some(take) = d.speaking_take().filter(|_| !seen.contains(&line)) {
            let mut talk = 0.0f32;
            for i in 0..30 {
                d.voice = (take.clone(), i as f32 * 0.05);
                d.update(&mut sim.cued(), DT);
                talk = talk.max(opening(&if line.starts_with("r2") || line.starts_with("r5") { sim.posing().him.perf } else { sim.cars().iter().find_map(|c| c.driven.as_ref()).expect("she is driving").perf }));
            }
            assert!(talk > 0.25, "{take}: the mouth no more than {talk} open in its first 1.5 s");
            seen.push(line);
        }
        d.voice = (String::new(), -1.0);
        d.update(&mut sim.cued(), DT);
        if seen.len() == 6 {
            break;
        }
    }
    assert_eq!(seen, ["r1", "r2", "r3", "r4", "r5", "r6"], "{}", d.snapshot());
}

/// A cut scene whose last take runs on past its end holds its last picture for that take, but
/// never more than TAKE_HOLD: 04's lesson ends at 46 s with k9 (4.3 s) said from 42.2 s, and
/// once held there for good (its timeline stops at its end, so the time held was never counted).
#[test]
fn a_cut_held_for_its_last_take_ends_when_the_take_does() {
    let id = "04-the-old-man";
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    for _ in 0..10 {
        if field(&d, "story_stage_id") == "lesson" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    assert_eq!((field(&d, "story_stage_id"), field(&d, "story_mode")), ("lesson".to_string(), "cut".to_string()));
    let take = format!("{id}.k9");
    d.take_length(&take, 4.3);
    let mut t = 0.0;
    while field(&d, "story_stage_id") == "lesson" && t < 120.0 {
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        t += DT;
    }
    assert_ne!(field(&d, "story_stage_id"), "lesson", "the lesson is still held after {t:.0} s: {}", d.snapshot());
    // (it ran its 46 s and held about half a second more for k9: at most TAKE_HOLD)
    assert!((46.3..50.5).contains(&t), "the lesson took {t:.1} s");
}

/// PLAY-AS: the horsebox is played as Sophi, on her own model with his controls; Ladjo is kept
/// (his money, his guns, where he was) and is himself again, as he was, when it is over.
#[test]
fn the_horsebox_is_played_as_sophi_and_ladjo_comes_back_as_he_was() {
    let mut sim = Sim::new(20261);
    let (x0, z0) = (sim.him().x, sim.him().z);
    sim.rig().him.cash = 55;
    sim.rig().him.weapon = 2;
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "09-the-horsebox", true), "{:?}", d.errors);
    assert_eq!(d.me(), "sophi");
    let sophi = look_of("sophi");
    assert!(sophi.is_some());
    assert_eq!(sim.him().look, sophi, "not played as Sophi");
    assert_eq!((sim.him().cash, sim.posing().him.weapon), (0, 0), "she has his money or his gun");
    assert!((sim.him().x - x0).hypot(sim.him().z - z0) > 500.0, "not at Gill Head");
    // stopped, he is Ladjo where he was
    d.stop(&mut sim.cued());
    assert_eq!(sim.him().look, None);
    assert_eq!((sim.him().cash, sim.posing().him.weapon), (55, 2));
    assert!((sim.him().x - x0).hypot(sim.him().z - z0) < 0.01, "not back where he was");
    // played through, the horses are off The Green and the next scene has him back under its dip
    // (what comes before it taken as done, as `story start` does)
    for sc in story().scenes.iter().take_while(|s| s.id != "09-the-horsebox") {
        d.st.done.insert(sc.id.clone());
    }
    assert!(d.start(&mut sim.cued(), "09-the-horsebox", true));
    for _ in 0..80 {
        if d.st.done.contains("09-the-horsebox") {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    assert!(d.st.done.contains("09-the-horsebox"), "{}", d.snapshot());
    assert_eq!(sim.him().look, sophi, "Ladjo came back before the dip");
    for _ in 0..200 {
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        if d.scene_id() == Some("10-the-warehouse") {
            break;
        }
    }
    assert_eq!(d.scene_id(), Some("10-the-warehouse"));
    assert_eq!(sim.him().look, None, "still Sophi in the store room");
    assert_eq!(d.me(), "ladjo");
    assert_eq!((sim.him().cash, sim.posing().him.weapon), (55, 2));
    assert!(d.st.flags.contains("cob.gone") && d.st.flags.contains("mare.gone"));
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// `lead`: the cob walks off his tether up to the horsebox at a walk and is shut in, and stays
/// away with `cob.gone`.
#[test]
fn a_led_horse_walks_up_into_the_box_and_stays_away() {
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "09-the-horsebox", true), "{:?}", d.errors);
    for _ in 0..40 {
        if field(&d, "story_stage_id") == "cob" {
            break;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
    }
    // (on The Green, by his tether)
    d.goto(&mut sim.cued());
    for _ in 0..90 {
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        if field(&d, "story_stage_id") == "loadcob" {
            break;
        }
    }
    assert_eq!(field(&d, "story_stage_id"), "loadcob");
    let cob = |sim: &Sim| crate::animals::of(sim).horses.iter().find(|h| h.spot.home).map(|h| (h.x, h.z, h.away, h.speed)).unwrap();
    let (x0, z0, away0, _) = cob(&sim);
    assert!(!away0, "the cob is not on his tether to begin with");
    let (bx, bz, _) = d.mark("boxin").unwrap();
    let mut top = 0.0f32;
    for _ in 0..(30.0 / DT) as usize {
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        let (_, _, away, speed) = cob(&sim);
        top = top.max(speed);
        if away {
            break;
        }
    }
    let (x, z, away, _) = cob(&sim);
    assert!(away, "the cob never got into the box");
    assert!((x - bx).hypot(z - bz) < 0.6 && (x - x0).hypot(z - z0) > 10.0, "he was shut in at {x:.1},{z:.1}, not at the box");
    assert!(top > 0.8 && top < 2.0, "not a walk: {top}");
    run(&mut d, &mut sim, 3.0);
    assert!(cob(&sim).2, "the cob came back out");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// A recorded take that runs on past the end of its cut scene holds the last picture for a few
/// seconds at most: the timeline's clock stops at its end, and the hold has its own (09's last
/// line, the narrator's, outlasted the cut and held it for ever in a playthrough).
#[test]
fn a_take_longer_than_its_cut_holds_it_a_few_seconds_only() {
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "09-the-exchange", true), "{:?}", d.errors);
    for _ in 0..20 {
        if field(&d, "story_mode") == "cut" {
            break;
        }
        d.goto(&mut sim.cued());
        run(&mut d, &mut sim, 1.0);
        if field(&d, "story_mode") != "cut" {
            d.skip(&mut sim.cued());
            d.update(&mut sim.cued(), DT);
        }
    }
    assert_eq!(field(&d, "story_mode"), "cut", "{}", d.snapshot());
    d.take_length("09-the-exchange.n3", 30.0);
    d.seek(&mut sim.cued(), 80.0);
    d.play();
    run(&mut d, &mut sim, 8.0 + 4.0 + 1.0);
    assert!(d.st.done.contains("09-the-exchange"), "the cut is still held: {}", d.snapshot());
}

/// The game's hour as the shell keeps it: what the director asks for (`Out::Hour`, `Out::Clock`)
/// told back to it, as `story::Scenes::after_story` does.
fn shell_hour(d: &mut Director) {
    for o in std::mem::take(&mut d.out) {
        match o {
            Out::Hour(h) => d.hour = h.rem_euclid(24.0),
            Out::Clock(h) => d.hour = (d.hour + h).rem_euclid(24.0),
            _ => {}
        }
    }
}

/// Runs the director and the game, the hour kept as the shell keeps it.
fn live(d: &mut Director, sim: &mut Sim, secs: f32) {
    for _ in 0..(secs / DT).round() as usize {
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        shell_hour(d);
    }
}

/// Skips the scene under way to its end.
fn skip_out(d: &mut Director, sim: &mut Sim, id: &str) {
    for _ in 0..120 {
        if d.st.done.contains(id) {
            return;
        }
        d.skip(&mut sim.cued());
        d.update(&mut sim.cued(), DT);
        shell_hour(d);
    }
    panic!("{id} not done: {}", d.snapshot());
}

/// "Till the fair" (days.rs): the calendar from the day of the offer to the fair, a day moved on
/// only by sleeping at the varder; each day's errands offered (chores of a morning, the evening
/// with Abraham on its day) and begun with F where they start; 05 on Wednesday's evening (after
/// the lesson, or when he turns in without it); 06 once the days have run out; the wagon's
/// regular greets him at her board once a day.
#[test]
fn the_days_before_the_fair_pass_by_sleeping_and_hold_the_scenes_to_their_days() {
    let mut sim = Sim::new(20269);
    let mut d = Director::default();
    d.hour = 12.0;
    d.set_day(&mut sim.cued(), "mon");
    shell_hour(&mut d);
    live(&mut d, &mut sim, 0.2);
    assert_eq!(d.day_text().as_deref(), Some("Monday, four days till the fair"));
    assert_eq!(field(&d, "story_day"), "mon");
    assert!(d.ui(&sim).unwrap_or_else(|| d.ui_last.clone()).contains("\"day\":\"Monday, four days till the fair\""));
    // no scene waits on a Monday: 05 and 06 hold to their days
    assert_eq!(d.scene_id(), None);
    assert!(field(&d, "story_offers").contains("days-chores") && !field(&d, "story_offers").contains("days-tue"));
    // Maureen greets him at the wagon's board, once a day
    teleport(&mut sim.cued(), crate::jobs::CAMP_BOARD.0, crate::jobs::CAMP_BOARD.1 - 1.0, 0.0);
    d.out.clear();
    live(&mut d, &mut sim, 0.3);
    assert_eq!(field(&d, "story_bark"), "g-maureen", "{}", d.snapshot());
    assert!(d.ui(&sim).unwrap_or_else(|| d.ui_last.clone()).contains("Maureen"));
    // F at the hearth begins the morning's chores; done, they are not offered again today
    d.set_want(&sim, "days-chores");
    d.goto(&mut sim.cued());
    live(&mut d, &mut sim, 0.2);
    assert_eq!(field(&d, "story_offer"), "days-chores", "{}", d.snapshot());
    assert_eq!(sim.prompt, "Morning chores");
    let mut f = Input { use_pressed: true, ..Default::default() };
    d.input(&mut f, 0);
    assert!(!f.use_pressed, "F went to the game as well");
    sim.step(&f, DT);
    d.update(&mut sim.cued(), DT);
    assert_eq!(d.scene_id(), Some("days-chores"));
    let standing = d.st.standing.get("estate").copied().unwrap_or(0);
    skip_out(&mut d, &mut sim, "days-chores");
    assert_eq!(d.st.standing.get("estate").copied().unwrap_or(0), standing + 1);
    live(&mut d, &mut sim, 0.2);
    assert!(!field(&d, "story_offers").contains("days-chores"));
    // the bed: F at the foot of the varder's steps; up and in, the night passes under a dip, and
    // it is Tuesday morning, out at the varder, the chores offered again and Tuesday's evening
    // with Abraham
    d.set_want(&sim, "bed");
    d.goto(&mut sim.cued());
    live(&mut d, &mut sim, 0.2);
    assert_eq!(field(&d, "story_offer"), "bed");
    d.sleep();
    live(&mut d, &mut sim, 12.5);
    assert_eq!(d.day_text().as_deref(), Some("Tuesday, three days till the fair"));
    assert!((d.hour - 7.0).abs() < 1e-3, "woke at {}", d.hour);
    assert!(d.st.flags.contains("evening.mon"));
    let offers = field(&d, "story_offers");
    assert!(offers.contains("days-chores") && offers.contains("days-tue"), "{offers}");
    // the evening with Abraham begins under a dip to its hour, and teaches its word
    d.begin_errand(&mut sim.cued(), story().scene_index("days-tue").unwrap());
    assert_eq!(d.scene_id(), None, "the evening began in front of him");
    live(&mut d, &mut sim, 1.5);
    assert_eq!(d.scene_id(), Some("days-tue"));
    assert!((d.hour - 18.5).abs() < 1e-3);
    // (played, not skipped: the word is learned on a line)
    for _ in 0..400 {
        if d.st.done.contains("days-tue") {
            break;
        }
        d.goto(&mut sim.cued());
        d.next();
        live(&mut d, &mut sim, 0.1);
    }
    assert!(d.st.known("diklo") && d.st.flags.contains("hook.evening-tue"));
    live(&mut d, &mut sim, 0.2);
    assert!(!field(&d, "story_offers").contains("days-chores"), "chores offered in the evening");
    d.sleep();
    live(&mut d, &mut sim, 12.5);
    assert_eq!(field(&d, "story_day"), "wed");
    // Wednesday: turning in early brings the evening, and with it 05, under the same dip (up
    // into the varder first)
    d.sleep();
    live(&mut d, &mut sim, 10.0);
    assert_eq!(d.scene_id(), Some("05-crossing-over"), "{}", d.snapshot());
    assert_eq!(field(&d, "story_day"), "wed");
    // (reached by playing, the trap is as unhitched as on a jump, once it is out)
    no_horse_by_the_burning_trap(&d, &sim);
    skip_out(&mut d, &mut sim, "05-crossing-over");
    live(&mut d, &mut sim, 0.5);
    assert_eq!(d.scene_id(), None, "something followed 05 before the fair");
    d.sleep();
    live(&mut d, &mut sim, 12.5);
    assert_eq!(d.day_text().as_deref(), Some("Thursday, the fair's tomorrow"));
    // Thursday night: the days run out, and the fair's day begins with 06
    d.sleep();
    live(&mut d, &mut sim, 8.5);
    assert_eq!(d.scene_id(), Some("06-market-day"), "{}", d.snapshot());
    assert_eq!(d.day_text().as_deref(), Some("Friday, the day of the fair"));
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// Plays a scene through as a player would (its rides ridden there, its other stages gone to and
/// skipped when they do not end of themselves, its cut scenes and conversations at their own
/// pace, the first answer to each choice) and looks through the story's camera at every frame of
/// its cut scenes and conversations: whoever a cut's shot is on has their head in the picture
/// (inside the letterbox), as has whoever is speaking while the shot is on no one in particular
/// (a fire, a kettle, a vehicle); a conversation's camera, on the speaker, has the speaker's.
/// Returns how many heads it looked for, and each shot or line where a head was out of the
/// picture for more than a tenth of it.
fn heads_in_picture(id: &str, seed: u32) -> (usize, Vec<String>) {
    let mut sim = Sim::new(seed);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
    let verbose = std::env::var("HEADS").is_ok_and(|v| id.contains(v.as_str()));
    let (mut looked, mut stuck, mut held) = (0usize, (usize::MAX, 0.0f32), (String::new(), 0.0f32));
    // (what, frames, frames out, the worst seen)
    let mut tally: Vec<(String, usize, usize, String)> = vec![];
    for _ in 0..(30 * 1200) {
        let Some(run) = d.run.as_ref() else { break };
        if story().scenes[run.sc].id != id {
            break;
        }
        let stage = run.stage;
        let Some(st) = story().scenes[run.sc].stages.get(stage) else { break };
        stuck = if stuck.0 == stage { (stage, stuck.1 + DT) } else { (stage, 0.0) };
        let mode = field(&d, "story_mode");
        let line = field(&d, "story_line");
        held = if held.0 == line { (line.clone(), held.1 + DT) } else { (line.clone(), 0.0) };
        match mode.as_str() {
            "cut" => {}
            "talk" | "narrate" => {
                if held.1 > line_secs(story().scenes[run.sc].line_by_key(&line).map_or("", |l| l.text.as_str())).max(1.5) + 0.5 {
                    d.next();
                }
            }
            "choose" => d.choose(1),
            "ride" if !line.is_empty() => {}
            _ => {
                if stuck.1 == 0.0 || (stuck.1 - 1.0).abs() < DT * 0.5 {
                    if let Verb::Ride { vehicle, .. } = &st.verb {
                        if sim.him().car.is_none() {
                            d.mount(&mut sim.cued(), vehicle);
                        }
                    }
                    d.goto(&mut sim.cued());
                } else if stuck.1 > 4.0 {
                    d.skip(&mut sim.cued());
                    stuck.1 = 0.0;
                }
            }
        }
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        // (the picture on its way back to play's camera after an action is not a story shot)
        if d.back.is_some() {
            continue;
        }
        let (Some(cam), Some(run)) = (d.camera, d.run.as_ref()) else { continue };
        let speaker = d.speaking().map(|(l, _)| l.speaker.clone()).filter(|s| s != "narrator");
        // (a close shot at the height the framing gives it looks at the face, near level: not
        // down over it at the ground behind)
        let (what, want, level): (String, Vec<String>, bool) = match &run.phase {
            Phase::Cut(c) => {
                let Some((t0, s)) = &c.shot else { continue };
                let people: Vec<String> = s.on.iter().filter(|o| d.person_id(o).is_some()).cloned().collect();
                let level = people.len() == 1 && s.height < 0.0 && s.from.is_none() && matches!(s.framing.as_str(), "xclose" | "close" | "mclose");
                let want = if people.is_empty() { speaker.into_iter().collect() } else { people };
                (format!("{id} cut {} shot at {t0} {} on {}", story().scenes[run.sc].cuts[c.cut].id, s.framing, s.on.join("+")), want, level)
            }
            Phase::Talk(t) if t.control => (format!("{id} talk line {line}"), speaker.into_iter().collect(), false),
            _ => continue,
        };
        for who in want {
            let Some(e) = d.eyes(&sim, &who) else { continue };
            looked += 1;
            let crown = [e[0], e[1] + 0.13, e[2]];
            let (pe, pc) = (in_picture(cam, e), in_picture(cam, crown));
            let down = (cam.0[1] - e[1]).atan2((cam.0[0] - e[0]).hypot(cam.0[2] - e[2])).to_degrees();
            let inside = matches!((pe, pc), (Some((x, y)), Some((_, yc))) if x.abs() < 0.97 && y.abs() < PIC_Y && yc < PIC_Y + 0.12) && (!level || down < 15.0);
            let key = format!("{what}: {who}");
            let seen = format!("{who}'s eyes at {pe:?}, crown {pc:?}, looked down on at {down:.0} degrees, camera {:?} at {:?}", cam.0, cam.1);
            if verbose {
                eprintln!("{key} {seen}");
            }
            match tally.iter_mut().find(|q| q.0 == key) {
                Some(q) => {
                    q.1 += 1;
                    if !inside {
                        q.2 += 1;
                        q.3 = seen;
                    }
                }
                None => tally.push((key, 1, usize::from(!inside), if inside { String::new() } else { seen })),
            }
        }
    }
    let bad = tally.into_iter().filter(|q| q.2 * 10 > q.1).map(|q| format!("{} out of the picture (or looked down on) {}/{} frames ({})", q.0, q.2, q.1, q.3)).collect();
    (looked, bad)
}

/// The story's cameras show the people they are on (the author's report from 03, Garbo's offer
/// shot on the paving; 04's telling on a brazier with Abraham out of it): from 02 to 08, every
/// shot of a cut scene has the heads of those it is on in the picture, a shot on a thing has the
/// speaker's, and a conversation's camera has the speaker's.
#[test]
fn the_story_cameras_have_their_peoples_heads_in_the_picture() {
    let mut bad = vec![];
    for id in ["02-the-green", "03-graft", "04-the-old-man", "05-crossing-over", "06-the-horse-fair", "07-the-approach", "08-the-ordeal"] {
        let (looked, b) = heads_in_picture(id, 20265);
        eprintln!("{id}: looked for {looked} heads, {} shots or lines out", b.len());
        assert!(looked > 100, "{id}: hardly a head looked for ({looked})");
        bad.extend(b);
    }
    assert!(bad.is_empty(), "heads out of the picture:\n{}", bad.join("\n"));
}

/// P58: nobody stands inside a wall, a stall or a house through 08's first stages on the market
/// and 07's first at The Green (`humans_in_walls` stayed at 1 for minutes in a playthrough:
/// Brenda in her stall's table, Abraham sat in the wagon), nor once 07's talk is over and
/// Abraham gets up and walks off for the camp (he walked into the wagon).
#[test]
fn nobody_stands_in_a_wall_on_the_market_or_the_green() {
    let mut bad = vec![];
    for id in ["08-the-ordeal", "07-the-approach"] {
        let mut sim = Sim::new(20261);
        let mut d = Director::default();
        assert!(d.start(&mut sim.cued(), id, true), "{:?}", d.errors);
        for f in 0..(80.0 / DT) as usize {
            if f == (60.0 / DT) as usize {
                d.skip(&mut sim.cued());
            }
            sim.step(&Input::default(), DT);
            // (07: the camera on Abraham from across The Green, so that he walks off for his
            // next mark rather than being put there out of sight)
            if id == "07-the-approach" && f + 1 >= (60.0 / DT) as usize {
                if let Some((ax, az, _)) = d.actor_pos(&sim, "abraham") {
                    look(&mut sim, (ax + 14.0, az + 3.0), (ax, az));
                }
            }
            d.update(&mut sim.cued(), DT);
            if f % 15 == 0 {
                for h in sim.in_walls() {
                    let who = format!("{id} {}: {}", field(&d, "story_stage_id"), sim.who(h));
                    if !bad.iter().any(|b: &String| b.starts_with(&who)) {
                        bad.push(format!("{who} at {:.2}, {:.2} in {:?}", h.x, h.z, sim.world().solids_at(h.x, h.z)));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "inside a wall: {bad:?}");
}

/// P58, for every scene: its people, where each scene puts them at its start, stand clear of
/// walls, stalls and houses.
#[test]
fn no_scene_starts_its_people_in_a_wall() {
    let mut bad = vec![];
    for sc in story().scenes.iter() {
        let mut sim = Sim::new(20261);
        let mut d = Director::default();
        if !d.start(&mut sim.cued(), &sc.id, true) {
            continue;
        }
        run(&mut d, &mut sim, 1.0);
        for h in sim.in_walls().filter(|h| h.actor) {
            bad.push(format!("{}: {} at {:.2}, {:.2} in {:?}", sc.id, sim.who(h), h.x, h.z, sim.world().solids_at(h.x, h.z)));
        }
    }
    assert!(bad.is_empty(), "inside a wall:\n{}", bad.join("\n"));
}

/// P27: Sophi's van in 06 is her own, put at the kerb along the road, and she drives it off and
/// to the market on the carriageway, never a wheel over the kerb (a kerb van two wheels up on the
/// flags by the shops was taken for hers, and she drove off along the pavement in it).
#[test]
fn sophis_van_is_her_own_and_keeps_to_the_carriageway() {
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "06-market-day", true), "{:?}", d.errors);
    for _ in 0..20 {
        d.update(&mut sim.cued(), DT);
        if field(&d, "story_stage_id") == "ride" {
            break;
        }
        d.skip(&mut sim.cued());
    }
    assert_eq!(field(&d, "story_stage_id"), "ride");
    let id = crate::driven::car(&sim).expect("she is not driving").0;
    let c = sim.cars().iter().find(|c| c.id == id).unwrap();
    assert!(!c.kerb, "a car left at the kerb was taken for her van");
    let mut off = vec![];
    for f in 0..(40.0 / DT) as usize {
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        let Some(c) = sim.cars().iter().find(|c| c.id == id) else { break };
        let (w, l) = (c.kind.spec().w * 0.5, c.kind.spec().len * 0.5 - 0.2);
        for (r, a) in [(w, l), (-w, l), (w, -l), (-w, -l)] {
            let (x, z) = c.local(r, a);
            if !crate::roads::on_carriageway(x, z) && off.len() < 5 {
                off.push(format!("{:.1} s at {:.1}, {:.1} ({:.0} km/h): a corner at {x:.1}, {z:.1}", f as f32 * DT, c.x, c.z, c.speed() * 3.6));
            }
        }
    }
    assert!(off.is_empty(), "her van off the carriageway: {off:?}");
}

/// 05's chase: Mallone's two motors come, jumped to as played, and stay on his tail all the way
/// up to the allotments, in his sight, rather than circling a block out of it (the author saw
/// none), the dev menu's "no police" on or not. He is driven along the roads at a steady 14 m/s.
#[test]
fn the_chase_up_to_the_allotments_has_his_motors_on_his_tail() {
    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    // (as the author played it: the dev menu's "no police" on, which is the police's, not his)
    sim.asked.no_police = true;
    assert!(d.jump(&mut sim.cued(), "05-crossing-over", Some("chase"), false), "{:?}", d.errors);
    run(&mut d, &mut sim, 0.2);
    let safe = d.mark("safe").unwrap();
    let n = crate::roads::net();
    let route = n.route(n.nearest_junction(sim.him().x, sim.him().z), n.nearest_junction(safe.0, safe.1)).unwrap();
    // (along the roads' own lines from junction to junction, not straight between them: Garth
    // Road curves round Whinney Ings, and a straight line from Meadow Way's junction to the
    // allotments' gate took him, and the motors after him, off the road and through the corner
    // of the building site, where its hoarding stops them)
    let mut pts: Vec<(f32, f32)> = vec![(sim.him().x, sim.him().z)];
    for w in route.windows(2) {
        let via = n.nodes[w[0] as usize].out.iter().map(|&(e, at_b)| (&n.edges[e as usize], at_b)).find(|(ed, at_b)| (if *at_b { ed.a } else { ed.b }) == w[1]);
        match via {
            Some((ed, at_b)) => {
                let mut line: Vec<(f32, f32)> = ed.pts.iter().map(|q| (q[0], q[1])).collect();
                if at_b {
                    line.reverse();
                }
                pts.extend(line);
            }
            None => pts.push((n.nodes[w[1] as usize].x, n.nodes[w[1] as usize].z)),
        }
    }
    if route.len() == 1 {
        pts.push((n.nodes[route[0] as usize].x, n.nodes[route[0] as usize].z));
    }
    // (and on from the last junction along the mark's road to the point of it nearest the mark)
    if let (Some(&last), Some(h)) = (route.last(), n.nearest(safe.0, safe.1, 30.0)) {
        let ed = &n.edges[h.edge as usize];
        let on = |k: usize| (ed.pts[k][0], ed.pts[k][1]);
        if ed.a == last {
            pts.extend((0..ed.pts.len()).filter(|&k| ed.cum[k] < h.s).map(on));
        } else if ed.b == last {
            pts.extend((0..ed.pts.len()).rev().filter(|&k| ed.cum[k] > h.s).map(on));
        }
    }
    pts.push((safe.0, safe.1));
    let (mut seg, mut along, mut t) = (0usize, 0.0f32, 0.0f32);
    // (the furthest the nearest of them was off him, once they have had a few seconds to come)
    let (mut most, mut worst) = (0, 0.0f32);
    while seg + 1 < pts.len() && t < 90.0 && field(&d, "story_stage_id") == "chase" {
        let (p0, p1) = (pts[seg], pts[seg + 1]);
        let len = (p1.0 - p0.0).hypot(p1.1 - p0.1).max(0.01);
        along += 14.0 * DT;
        if along > len {
            along -= len;
            seg += 1;
            continue;
        }
        let h = (p1.0 - p0.0).atan2(p1.1 - p0.1);
        if let Some(i) = sim.player_car() {
            let c = &mut sim.rig().vehicles[i];
            (c.x, c.z, c.h, c.vx, c.vz) = (p0.0 + (p1.0 - p0.0) * along / len, p0.1 + (p1.1 - p0.1) * along / len, h, h.sin() * 14.0, h.cos() * 14.0);
        }
        sim.step(&Input::default(), DT);
        d.update(&mut sim.cued(), DT);
        t += DT;
        let (px, pz) = (sim.him().x, sim.him().z);
        let motors: Vec<f32> = sim.cars().iter().filter(|c| crate::gang::of(&sim).motor(c.id) == 1).map(|c| (c.x - px).hypot(c.z - pz)).collect();
        most = most.max(motors.len());
        if t > 8.0 {
            worst = worst.max(motors.iter().copied().fold(f32::MAX, f32::min));
        }
    }
    assert!(t > 20.0, "the drive was over in {t} s");
    assert_eq!(most, 2, "two of his motors came");
    assert!(worst < 40.0, "the nearest of them fell {worst:.0} m behind him");
    assert!(d.errors.is_empty(), "{:?}", d.errors);
}

/// The rules on the story's state, an effect at a time (`State::apply`): what it changes, and
/// whether there is more to it than the state. Played (`Director::apply`), an effect leaves the
/// same state and the rest is done: his money and name, the word told him, the label shown.
#[test]
fn an_effect_changes_the_storys_state_by_one_set_of_rules() {
    let s = |x: &str| x.to_string();
    let fx = [
        (Effect::Flag(s("met")), false),
        (Effect::Unlock(s("yard")), false),
        (Effect::Standing(s("estate"), 2), false),
        (Effect::Standing(s("estate"), -1), false),
        (Effect::Item(s("hay"), 1), false),
        (Effect::Hear(s("gry")), false),
        (Effect::Label(s("yog"), s("ring"), 3.0), true),
        (Effect::Learn(s("gry")), true),
        (Effect::Hear(s("gry")), false),
        (Effect::Gazette, false),
        (Effect::Cash(40), true),
        (Effect::Rep(2), true),
        (Effect::Toast(s("x")), true),
        (Effect::Flag(s("gone")), false),
        (Effect::Unflag(s("gone")), false),
    ];
    let mut st = State::default();
    for (e, outside) in &fx {
        assert_eq!(st.apply(e, || 2), *outside, "{e:?}");
    }
    assert_eq!(st.flags.iter().map(String::as_str).collect::<Vec<_>>(), ["gazette.1", "gazette.2", "met", "unlock:yard"]);
    assert_eq!((st.standing["estate"], st.items["hay"]), (1, 1));
    // (a word only ever comes to be better known)
    assert_eq!((st.words["gry"], st.words["yog"]), (KNOWN, MET));
    assert!(st.known("gry") && !st.known("yog"));
    // (fewer pages: the flags of those there no longer are go)
    st.apply(&Effect::Gazette, || 1);
    assert!(st.flags.contains("gazette.1") && !st.flags.contains("gazette.2"));

    let mut sim = Sim::new(20261);
    let mut d = Director::default();
    let (cash, rep) = (sim.him().cash, sim.progress.rep);
    for (e, _) in &fx {
        d.apply(&mut sim.cued(), e);
    }
    let (mut want, pages) = (State::default(), crate::record::of(&sim).pages().len());
    for (e, _) in &fx {
        want.apply(e, || pages);
    }
    assert_eq!(d.st, want);
    assert_eq!((sim.him().cash - cash, sim.progress.rep - rep), (40, 2));
    assert_eq!(sim.shown().iter().filter(|f| matches!(f, Fx::Toast(t) if t.starts_with(NEW_WORD))).count(), 1, "a word learnt is told him, once");
    assert_eq!(d.labels.len(), 1, "a word met is shown over the thing");
}

/// Every staged walk (a cut's `move`) on the town as built (`walks.rs`): from where that cast
/// member stands as the cut begins, or where their last `move` sent them, to its mark, either the
/// straight line is clear for a walker or something solid lies across it (`blocked`: the walker
/// of a cut steps straight at the mark and treads on the spot against it), or there is no way at
/// all (`unroutable`). Held to `walks.txt` beside this file, a line a walk, which only shrinks;
/// re-bless with `WALKS_BLESS=1`.
#[test]
fn every_staged_walk_has_a_clear_way() {
    let walks = walks::staged_walks(&[]);
    for w in &walks {
        println!("{w}");
    }
    let key = |w: &walks::Walk| {
        let s = w.to_string();
        s.split(" (").next().unwrap().to_string()
    };
    let found: BTreeSet<String> = walks.iter().map(key).collect();
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/story/director/walks.txt");
    if std::env::var("WALKS_BLESS").is_ok() {
        let head = "# staged walks that are blocked or have no way (every_staged_walk_has_a_clear_way); only ever shrinks\n";
        std::fs::write(&path, head.to_string() + &found.iter().map(|l| format!("{l}\n")).collect::<String>()).unwrap();
        return;
    }
    let known: BTreeSet<String> = std::fs::read_to_string(&path).unwrap_or_default().lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(str::to_string).collect();
    let new: Vec<&String> = found.difference(&known).collect();
    let gone: Vec<&String> = known.difference(&found).collect();
    assert!(new.is_empty() && gone.is_empty(), "staged walks against walks.txt:\nnew:\n  {}\nno longer found (take them off):\n  {}", new.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n  "), gone.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n  "));
}

/// Skips the scene under way on until the stage `id` has begun.
fn skip_until(d: &mut Director, sim: &mut Sim, id: &str) {
    for _ in 0..60 {
        d.update(&mut sim.cued(), DT);
        if field(d, "story_stage_id") == id && field(d, "story_mode") != "none" {
            return;
        }
        d.skip(&mut sim.cued());
    }
    panic!("never at {id}: {}", d.snapshot());
}

/// FT3 (first-ten.md): a save made on a stage that can be begun cold resumes the scene there,
/// with him where it began and the story's state as saved: 02 at the fire (the bale not yet
/// fetched, the words of the stages before known), 01 on the walk home (at the bus station,
/// not the prison gate, and the hour the save's). A save from before (no `sn=`), or one made
/// in a cut scene, begins the scene from its beginning.
#[test]
fn a_reload_resumes_the_scene_at_the_stage_it_was_on() {
    // 02 at the fire
    let mut sim = Sim::new(20268);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "02-the-green", true), "{:?}", d.errors);
    skip_until(&mut d, &mut sim, "fire");
    let at = (sim.him().x, sim.him().z);
    let saved = d.st.save();
    assert!(saved.contains(";sc=02-the-green;sn=3,"), "{saved}");
    let mut sim2 = Sim::new(20268);
    let mut d2 = Director::new(&saved);
    assert!(d2.resume(&mut sim2.cued(), "02-the-green"), "{:?}", d2.errors);
    d2.update(&mut sim2.cued(), DT);
    assert_eq!(field(&d2, "story_stage_id"), "fire", "{}", d2.snapshot());
    assert!((sim2.him().x - at.0).hypot(sim2.him().z - at.1) < 1.0, "not put back where the stage began");
    assert!(d2.st.known("varder") && d2.st.known("gry") && !d2.st.known("yog"), "{:?}", d2.st.words);
    assert_eq!(d2.st.items.get("hay").copied().unwrap_or(0), 0, "the bale is not fetched yet");
    assert!(d2.errors.is_empty(), "{:?}", d2.errors);
    // the same save from before FT3: from the beginning
    let old: String = saved.split(';').filter(|kv| !kv.starts_with("sn=")).collect::<Vec<_>>().join(";");
    let mut sim3 = Sim::new(20268);
    let mut d3 = Director::new(&old);
    assert!(d3.resume(&mut sim3.cued(), "02-the-green"));
    d3.update(&mut sim3.cued(), DT);
    assert_eq!(field(&d3, "story_stage_id"), "door", "{}", d3.snapshot());

    // 01 on the walk home
    let mut sim = Sim::new(20269);
    let mut d = Director::default();
    assert!(d.start(&mut sim.cued(), "01-out", true), "{:?}", d.errors);
    // (in the release: nothing to resume at)
    d.update(&mut sim.cued(), DT);
    assert!(!d.st.save().contains("sn="), "{}", d.st.save());
    skip_until(&mut d, &mut sim, "walk");
    let at = (sim.him().x, sim.him().z);
    let saved = d.st.save();
    let mut sim2 = Sim::new(20269);
    let mut d2 = Director::new(&saved);
    d2.hour = 8.5;
    assert!(d2.resume(&mut sim2.cued(), "01-out"), "{:?}", d2.errors);
    assert!(!d2.out.iter().any(|o| matches!(o, Out::Hour(_) | Out::Clock(_))), "the scene's hour over the save's: {:?}", d2.out);
    d2.update(&mut sim2.cued(), DT);
    assert_eq!(field(&d2, "story_stage_id"), "walk", "{}", d2.snapshot());
    assert_eq!(field(&d2, "story_text"), "Walk home to Whinney Garth");
    let station = d2.mark("busdoor").unwrap();
    assert!((sim2.him().x - at.0).hypot(sim2.him().z - at.1) < 1.0 && (sim2.him().x - station.0).hypot(sim2.him().z - station.1) < 15.0, "not at the bus station");
    assert!(d2.errors.is_empty(), "{:?}", d2.errors);
}

/// FT4 (first-ten.md): the save says where he is in the story in words, for the title screen
/// (the scene's title and the stage's objective), and nothing out of a scene.
#[test]
fn the_save_says_where_he_is_in_the_story() {
    let mut sim = Sim::new(20270);
    let mut d = Director::default();
    assert_eq!(d.save_note(), "");
    assert!(d.start(&mut sim.cued(), "01-out", true), "{:?}", d.errors);
    // (in the bus's cut, which has no objective: the stage a reload would begin at)
    skip_until(&mut d, &mut sim, "bus");
    assert_eq!(d.save_note(), ";sx=Out|The bus stop, down the road");
    skip_until(&mut d, &mut sim, "walk");
    assert_eq!(d.save_note(), ";sx=Out|Walk home to Whinney Garth");
    d.stop(&mut sim.cued());
    assert_eq!(d.save_note(), "");
}

/// How far off the follow camera's look a point is, radians (0: dead ahead).
fn off_look(sim: &Sim, (x, z): (f32, f32)) -> f32 {
    crate::math::wrap_angle((x - sim.him().x).atan2(z - sim.him().z) - sim.looks().yaw).abs()
}

/// FT6 (first-ten.md): when a cut scene hands the picture back and the next place to reach is
/// on foot, play's camera looks the way to it, whichever way it was turned before: in 01 at the
/// stop after the release and at the corner after the bus (past the stage that waits). With the
/// rule `facegoal` off it is left as it was.
#[test]
fn control_comes_back_facing_the_next_place_to_go() {
    for (turn, rule) in [(0, true), (3, true), (6, true), (3, false)] {
        crate::compare::set(crate::compare::Rule::Facegoal, rule);
        let mut sim = Sim::new(20267);
        let mut d = Director::default();
        assert!(d.start(&mut sim.cued(), "01-out", true), "{:?}", d.errors);
        d.update(&mut sim.cued(), DT);
        for (stage, mark) in [("tostop", "stop"), ("arrive", "corner")] {
            sim.look_along(crate::math::wrap_angle(turn as f32 * PI / 4.0 + 1.0));
            let before = sim.looks().yaw;
            assert_eq!(field(&d, "story_mode"), "cut", "{}", d.snapshot());
            d.skip(&mut sim.cued());
            d.update(&mut sim.cued(), DT);
            assert_eq!(field(&d, "story_stage_id"), stage, "{}", d.snapshot());
            let to = d.mark(mark).map(|m| (m.0, m.1)).unwrap();
            if rule {
                assert!(off_look(&sim, to) < 0.6, "turned {turn}: after the cut before {stage} the camera looks {:.0} degrees off {mark}", off_look(&sim, to).to_degrees());
            } else if stage == "tostop" {
                // (the release ends where he was turned; only the hand-back's own look for room)
                assert!(crate::math::wrap_angle(sim.looks().yaw - before).abs() < 1.6, "the rule off: the camera was turned at {stage}");
            }
            if stage == "tostop" {
                d.goto(&mut sim.cued());
                for _ in 0..90 {
                    sim.step(&Input::default(), DT);
                    d.update(&mut sim.cued(), DT);
                    if field(&d, "story_mode") == "cut" {
                        break;
                    }
                }
            }
        }
    }
    crate::compare::set(crate::compare::Rule::Facegoal, true);
}
