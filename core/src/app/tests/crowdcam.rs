//! The camera in a melee with the police on The Green (the author's recording): how near the
//! picture is taken to his head, on his feet among them and knocked down beside a car.
use super::super::*;

fn run(seed: u32, swing: f32, yaw: f32, on: bool) -> (f32, f32, Vec<String>) {
    let mut a = App::new();
    a.fixed_step = true;
    // (`dev nonick`: put down among them he is not nicked, so the melee and the knock at 20 s
    // stay among the police on The Green)
    for c in ["dev god 1", "dev nonick 1", "time 12", &format!("seed {seed}"), &format!("rule crowdcam {}", on as u8), "place the green"] {
        a.command(c);
    }
    for _ in 0..120 {
        a.frame(FIXED_DT);
    }
    // police cars close round him, officers in front
    let h0 = a.sim.him().heading;
    for k in 0..3 {
        a.command(&format!("face {}", h0 + 1.2 + k as f32 * 2.1));
        a.command("spawn police");
    }
    a.command(&format!("face {h0}"));
    for _ in 0..6 {
        a.command("ped cop");
    }
    a.command("heat 2 60");
    a.command(&format!("look {}", h0 + yaw));
    a.command("camhead");
    let mut log = vec![];
    let (mut stand, mut down) = (f32::MAX, f32::MAX);
    for f in 0..(60 * 30) {
        a.mdx = (f as f32 * 0.02).sin() * swing;
        if f == 60 * 20 {
            a.command("knock 3 0 2");
        }
        a.frame(FIXED_DT);
        let d = a.cam_head.0;
        if d < 0.0 {
            continue;
        }
        let rag = a.sim.posing().him.rag.is_some();
        if rag { down = down.min(d) } else { stand = stand.min(d) }
        if d < 1.4 && log.len() < 20 {
            let s = a.sim.shot();
            let h = a.sim.head().unwrap();
            let (fd, fl) = a.sim.follow_room();
            let tg = s.target;
            log.push(format!("f{f} d{d:.2} rag{rag} follow({fd:.2},{fl:.2}) pitch{:.2} tgt({:.2},{:.2},{:.2}) cam({:.2},{:.2},{:.2}) head({:.2},{:.2},{:.2}) cops{}", a.sim.looks().pitch, tg.x, tg.y, tg.z, s.pos.x, s.pos.y, s.pos.z, h.x, h.y, h.z, a.sim.people().iter().filter(|p| p.kind == crate::sim::HKind::Cop && (p.x - h.x).hypot(p.z - h.z) < 4.0).count()));
        }
    }
    (stand, down, log)
}

/// In a melee on The Green (three police cars close round him, six officers, two stars, the
/// camera still and swung round him; then knocked down among them) the picture is never taken
/// from nearer the middle of his head than 1.4 m, on his feet or down. With the rule `crowdcam`
/// off it is, as in the author's recording: an officer behind him pulled the follow camera in to
/// 0.6 m of what it looks at, and the fight camera in to his head.
#[test]
fn in_a_crowd_of_police_the_camera_keeps_off_his_head() {
    for (seed, swing, yaw) in [(1u32, 0.0f32, 0.0f32), (1, 30.0, 0.0), (2, 30.0, 0.0), (3, 30.0, 0.0), (1, 0.0, 1.6), (1, 0.0, 3.1), (2, 0.0, 4.7)] {
        let (stand, down, log) = run(seed, swing, yaw, true);
        assert!(stand >= 1.4 && down >= 1.4, "seed {seed} swing {swing} yaw {yaw}: {stand:.2} m from his head standing, {down:.2} down\n{}", log.join("\n"));
    }
    let (stand, down, _) = run(1, 30.0, 0.0, false);
    crate::compare::set(crate::compare::Rule::Crowdcam, true);
    assert!(stand.min(down) < 1.0, "with the rule off: {stand:.2} standing, {down:.2} down");
}

