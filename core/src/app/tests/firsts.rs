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
