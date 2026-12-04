//! The picture handed back to the follow camera when a story action is over (P68): scene 02
//! walked as a player walks it, the camera looked at every frame of its actions and of the two
//! seconds after each.
use super::super::*;
use crate::math::{v3, wrap_angle};

fn field(snap: &str, k: &str) -> String {
    snap.split(&format!("\"{k}\":")).nth(1).map(|r| r.split(',').next().unwrap().trim_matches('"').trim_matches('}').to_string()).unwrap_or_default()
}

/// Seconds he stands where a stage left him before walking on (the camera is judged meanwhile).
const STAND: f32 = 2.0;
/// The follow camera is at its own framing this long after an action ends.
const BACK_BY: f32 = 1.0;

/// 02-the-green walked from stage to stage with W and the mouse, through its five actions (the
/// wagon's door, the cob's tether, the fire, the bale lifted and put down). While he does each,
/// its camera is clear of his head and in nothing solid. When each is over the picture goes
/// back to the follow camera without a jump, and a second later it is the follow camera's own,
/// at its own framing: its full distance behind him (in the open, as all five are), looking
/// down on him by its 16 degrees, not lifted over him, in nothing solid; and it stays so while
/// he stands. (It was left against his shoulder after the door, and looking straight down on
/// him after the tether for as long as he stood there.)
#[test]
fn the_follow_camera_is_back_at_its_framing_a_second_after_every_action() {
    let mut a = App::new();
    a.fixed_step = true;
    for c in ["dev noheat 1", "dev god 1", "story start 02-the-green"] {
        a.command(c);
    }
    let (mut last_mode, mut since, mut t, mut walking) = (String::new(), 0.0f32, 0.0f32, 0.0f32);
    let (mut acts, mut act): (Vec<String>, String) = (vec![], String::new());
    let mut after: Option<f32> = None;
    let mut last_eye: Option<crate::math::V3> = None;
    while t < 400.0 {
        let snap = a.snapshot_json();
        let (mode, sid) = (field(&snap, "story_mode"), field(&snap, "story_stage_id"));
        if mode != last_mode {
            if last_mode == "act" {
                acts.push(act.clone());
                after = Some(0.0);
            }
            if mode == "act" {
                act = sid.clone();
            }
            last_mode = mode.clone();
            since = 0.0;
        }
        // (as far as the search for the cob: the last action is over, and its two seconds)
        if field(&snap, "story_scene") != "02-the-green" || (sid == "cob" && after.is_none()) {
            break;
        }
        (a.keys, a.mdx, a.pressed) = (0, 0.0, 0);
        let (px, pz) = (a.sim.him().x, a.sim.him().z);
        match mode.as_str() {
            // W walks the way the camera looks; the mouse turns it to the stage's target
            "job" | "approach" | "play" if since >= STAND => {
                let (tx, tz): (f32, f32) = (field(&snap, "job_tx").parse().unwrap_or(px), field(&snap, "job_tz").parse().unwrap_or(pz));
                let err = wrap_angle((tx - px).atan2(tz - pz) - a.sim.looks().yaw);
                a.mdx = (-err / 0.0024 * 0.18).clamp(-45.0, 45.0);
                if err.abs() < 1.1 {
                    a.keys = js::K_W;
                }
                walking += FIXED_DT;
                if walking > 60.0 {
                    a.command("story goto");
                    walking = 0.0;
                }
            }
            "talk" | "choose" | "cut" | "narrate" => {
                walking = 0.0;
                if (since * 60.0) as i32 % 30 == 0 {
                    a.command("story skip");
                }
            }
            _ => walking = 0.0,
        }
        a.frame(FIXED_DT);
        t += FIXED_DT;
        since += FIXED_DT;
        let (cam, p, (dist, lift)) = (a.camera(), &a.sim.posing().him, a.sim.follow_room());
        let head = v3(p.x, p.y + 1.65, p.z);
        let what = format!("{act} at {t:.2} s ({mode} +{since:.2})");
        if mode == "act" || after.is_some() {
            if let Some(prev) = last_eye {
                assert!((cam.pos - prev).norm() < 0.3, "{what}: the camera jumped {:.2} m in a frame", (cam.pos - prev).norm());
            }
            assert!(!a.sim.world().solid_at(cam.pos, 0.12), "{what}: the camera is inside something");
        }
        if mode == "act" && since > 1.2 {
            assert!((cam.pos - head).norm() > 1.5, "{what}: the action's camera is {:.2} m from his head", (cam.pos - head).norm());
        }
        if let Some(at) = after.as_mut() {
            *at += FIXED_DT;
            if *at >= BACK_BY {
                let d = cam.pos - cam.target;
                let down = (d.y / d.norm().max(1e-3)).asin().to_degrees();
                assert!(a.story.camera.is_none(), "{what}: the story still has the camera");
                assert!(
                    lift < 0.02 && dist > 4.5 && (4.5..5.4).contains(&(cam.pos - head).norm()) && (13.0..19.0).contains(&down),
                    "{what}: the follow camera is not at its framing: {:.2} m from his head, looking down {down:.0} degrees, dist {:.2}, lift {:.2}",
                    (cam.pos - head).norm(), dist, lift
                );
            }
            if *at >= STAND {
                after = None;
            }
        }
        last_eye = Some(cam.pos);
    }
    assert_eq!(acts, ["door", "tether", "fire", "hay", "feed"], "the actions of 02 played, at {t:.0} s");
}
