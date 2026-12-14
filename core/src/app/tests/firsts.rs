//! The first time a control is needed it is told, once a game (`firsts.rs`, first-ten.md FT1):
//! 01's walk home played with W.
use super::super::*;

fn field(snap: &str, k: &str) -> String {
    snap.split(&format!("\"{k}\":")).nth(1).map(|r| r.split(",\"").next().unwrap().trim_matches('"').trim_matches('}').to_string()).unwrap_or_default()
}

/// 01 begun and skipped on to the walk home, the story's own toasts let go.
fn at_the_walk() -> App {
    let mut a = App::new();
    a.fixed_step = true;
    for c in ["dev noheat 1", "story start 01-out"] {
        a.command(c);
    }
    for _ in 0..40 {
        a.frame(FIXED_DT);
        let snap = a.snapshot_json();
        if field(&snap, "story_stage_id") == "walk" && field(&snap, "story_mode") == "job" {
            return a;
        }
        a.command("story skip");
    }
    panic!("never on the walk home: {}", a.snapshot_json());
}

/// On 01's walk home (1.26 km): stood, the map is told within a few seconds and nothing else;
/// walking with W (the camera faces the way: FT6), the run is told after 20 s of it, once;
/// neither in the release or the bus. Saved (`ft=`) and taken back into a new game on the same
/// walk, neither is told again.
#[test]
fn a_control_is_told_once_when_first_needed() {
    let mut a = at_the_walk();
    assert_eq!(field(&a.snapshot_json(), "firsts"), "", "told in a cut scene");
    for _ in 0..(4.0 / FIXED_DT) as usize {
        a.frame(FIXED_DT);
    }
    let snap = a.snapshot_json();
    assert_eq!(field(&snap, "firsts"), "map", "{snap}");
    assert!(field(&snap, "first_hint").contains("MAP"));
    let mut told_at = None;
    for k in 0..(30.0 / FIXED_DT) as usize {
        a.keys = js::K_W;
        a.frame(FIXED_DT);
        if told_at.is_none() && field(&a.snapshot_json(), "firsts") == "map,run" {
            told_at = Some(k as f32 * FIXED_DT);
        }
    }
    let at = told_at.unwrap_or_else(|| panic!("the run never told: {}", a.snapshot_json()));
    assert!((crate::firsts::WALKED - 0.5..crate::firsts::WALKED + 3.0).contains(&at), "the run told {at:.1} s into the walk");
    assert!(field(&a.snapshot_json(), "first_hint").contains("SHIFT"));
    let kept = a.sim.extra_save();
    assert!(kept.contains("ft=3"), "{kept}");
    // a new game with that save, on the same walk: nothing told again
    let mut b = at_the_walk();
    b.sim.extra_load(&kept);
    for _ in 0..(26.0 / FIXED_DT) as usize {
        b.keys = js::K_W;
        b.frame(FIXED_DT);
    }
    let snap = b.snapshot_json();
    assert_eq!((field(&snap, "firsts"), field(&snap, "first_hint")), ("map,run".to_string(), String::new()), "told again after a reload");
}

/// With the page's "Hints" switch off (`firsts hints off`, FT2) nothing is told on the same walk,
/// nor counted as told.
#[test]
fn with_the_hints_off_nothing_is_told() {
    let mut a = at_the_walk();
    a.command("firsts hints off");
    for _ in 0..(26.0 / FIXED_DT) as usize {
        a.keys = js::K_W;
        a.frame(FIXED_DT);
    }
    let snap = a.snapshot_json();
    assert_eq!((field(&snap, "firsts"), field(&snap, "firsts_new"), field(&snap, "hints")), (String::new(), "0".to_string(), "false".to_string()), "{snap}");
}

/// FT5: on 01's walk home, "on home" is not offered for the first 30 s; then, stood still with
/// Space held 1.5 s, a dip puts him at the walk's end, and the stop and search follows within
/// 45 s of the bus (here, of the walk's start). Walking, it is never taken.
#[test]
fn holding_space_on_the_long_walk_takes_him_on_home() {
    let mut a = at_the_walk();
    let snap = a.snapshot_json();
    let first = field(&snap, "on_home");
    assert_eq!(first, "0", "offered at once: {snap}");
    let mut t = 0.0;
    while t < crate::onhome::AFTER + 0.5 {
        a.frame(FIXED_DT);
        t += FIXED_DT;
    }
    let offered: f32 = field(&a.snapshot_json(), "on_home").parse().unwrap();
    let s = a.snapshot_json();
    assert!(offered > crate::onhome::LONG, "not offered after 30 s: {:?}", ["on_home", "on_home_hold", "story_stage_id", "story_mode", "story_control", "in_car", "heat", "rules_off"].map(|k| (k, field(&s, k))));
    let mut searched = None;
    while t < 45.0 {
        a.keys = js::K_SPACE;
        a.frame(FIXED_DT);
        t += FIXED_DT;
        if field(&a.snapshot_json(), "story_stage_id") == "search" {
            searched = Some(t);
            break;
        }
    }
    let at = searched.unwrap_or_else(|| panic!("not at the search by 45 s: {}", a.snapshot_json()));
    assert_eq!(field(&a.snapshot_json(), "on_homes"), "1");
    println!("the search began {at:.1} s into the walk");
}

/// The mouse is told for a near place behind him, not on a long way (where the streets may lead
/// off from the marker a while): on 01's walk home, stood facing away for 5 s, nothing.
#[test]
fn the_mouse_is_told_for_a_near_place_behind_him_only() {
    let mut a = at_the_walk();
    a.command("firsts reset");
    let yaw = a.sim.looks().yaw;
    a.sim.look_along(yaw + std::f32::consts::PI);
    for _ in 0..(5.0 / FIXED_DT) as usize {
        a.frame(FIXED_DT);
    }
    assert!(!field(&a.snapshot_json(), "firsts").contains("look"), "{}", field(&a.snapshot_json(), "firsts"));
}

/// Plays frames for up to `secs`; whether `done` came.
fn until(a: &mut App, secs: f32, done: impl Fn(&App) -> bool) -> bool {
    for _ in 0..(secs / FIXED_DT) as usize {
        a.frame(FIXED_DT);
        if done(a) {
            return true;
        }
    }
    false
}

/// A day's open ground with a sedan in it, and him stood off its driver's door.
fn by_a_car() -> App {
    let mut a = App::new();
    a.fixed_step = true;
    for c in ["dev noheat 1", "dev god 1", "time 12", "goto open 16", "spawn sedan"] {
        a.command(c);
    }
    until(&mut a, 1.0, |_| false);
    a.command("goto round 2");
    until(&mut a, 0.5, |_| false);
    a
}

/// The use key's "Enter vehicle" is shown by a car for his first `LEARNT` times in with F and
/// not after (the rule `learnt`): F still gets him in, the snapshot's `prompt` is still what F
/// would do, and the count is saved (`fi=`) and taken back. With the rule off it is shown.
#[test]
fn the_enter_vehicle_prompt_goes_once_learnt() {
    let mut a = by_a_car();
    for n in 0..=crate::firsts::LEARNT {
        a.command("goto round 2");
        until(&mut a, 0.5, |_| false);
        let (snap, hud) = (a.snapshot_json(), a.hud_json());
        assert_eq!(field(&snap, "prompt"), crate::sim::ENTER_VEHICLE, "what F would do, time {n}: {snap}");
        assert_eq!(field(&snap, "firsts_in"), n.to_string());
        let shown = if n < crate::firsts::LEARNT { crate::sim::ENTER_VEHICLE } else { "" };
        assert_eq!(field(&hud, "prompt"), shown, "the HUD's prompt before time {n} in");
        a.pressed |= js::K_USE;
        assert!(until(&mut a, 8.0, |a| a.sim.him().car.is_some()), "F got him in, time {n}");
        until(&mut a, 1.0, |_| false);
        a.pressed |= js::K_USE;
        assert!(until(&mut a, 8.0, |a| a.sim.him().car.is_none() && !a.sim.him().boarding), "F got him out, time {n}");
        until(&mut a, 0.5, |_| false);
    }
    let n = crate::firsts::LEARNT + 1;
    assert_eq!(field(&a.snapshot_json(), "firsts_in"), n.to_string());
    let kept = a.sim.extra_save();
    assert!(kept.contains(&format!("fi={n}")), "{kept}");
    // by the car again: not shown, unless the rule is off
    a.command("goto round 2");
    until(&mut a, 0.5, |_| false);
    assert_eq!(field(&a.hud_json(), "prompt"), "");
    crate::compare::set(crate::compare::Rule::Learnt, false);
    let off = field(&a.hud_json(), "prompt");
    crate::compare::set(crate::compare::Rule::Learnt, true);
    assert_eq!(off, crate::sim::ENTER_VEHICLE, "with the rule off");
    // a new game: shown; that save taken in: not
    let mut b = by_a_car();
    assert_eq!(field(&b.hud_json(), "prompt"), crate::sim::ENTER_VEHICLE, "a new game");
    // a new game with the Hints switch off: not shown from the start, and F still gets him in
    b.command("firsts hints off");
    assert_eq!(field(&b.hud_json(), "prompt"), "", "a new game with hints off");
    assert_eq!(field(&b.snapshot_json(), "prompt"), crate::sim::ENTER_VEHICLE, "what F does, hints off");
    b.command("firsts hints on");
    b.sim.extra_load(&kept);
    assert_eq!(field(&b.hud_json(), "prompt"), "", "after a reload of a game that has learnt it");
}
