//! How his movement looks and where the camera has him: plain standing, walking and running are
//! drawn exactly as they are posed, where the simulation has him and facing as it does, and in
//! the middle of the screen, whatever the pose blending (`render/blend.rs`) does elsewhere and
//! however the frames fall; and the walk and the run swing as far as they did before there was
//! any blending. `feel_record` writes every frame of a longer script to a file, to compare two
//! builds (harness/docs/blend.md).
use super::super::*;
use crate::math::{wrap_angle_euclid, V3};
use crate::render::Drawn;
use std::fmt::Write;

/// A stretch of a script: keys held, the mouse turning, keys tapped.
struct Seg {
    name: &'static str,
    secs: f32,
    keys: u32,
    /// the mouse, pixels a second
    mouse: f32,
    /// keys tapped, and how many seconds in
    taps: &'static [(u32, f32)],
    /// stood back where the script starts first, and left a second and a half
    reset: bool,
}

const fn seg(name: &'static str, secs: f32, keys: u32, mouse: f32, reset: bool) -> Seg {
    Seg { name, secs, keys, mouse, taps: &[], reset }
}

/// Where the scripts are played, as "x z": the sands below the Front, flat, with a hundred metres
/// clear to the north (The Green's railings stop a run after 20 m).
const OPEN: &str = "205 -230";

const W: u32 = js::K_W;
const RUN: u32 = js::K_W | js::K_SHIFT;

/// Standing, walking, running, both in a circle, sharp turns and steps to the side.
const PLAIN: &[Seg] = &[
    seg("stand", 1.5, 0, 0.0, true),
    seg("walk", 4.0, W, 0.0, false),
    seg("walk-stop", 1.0, 0, 0.0, false),
    seg("run", 5.0, RUN, 0.0, true),
    seg("run-stop", 1.0, 0, 0.0, false),
    seg("run-circle", 4.0, RUN, 360.0, true),
    seg("walk-circle", 3.0, W, 360.0, true),
    seg("turn-back", 1.5, js::K_S | js::K_SHIFT, 0.0, false),
    seg("turn-left", 1.5, js::K_A | js::K_SHIFT, 0.0, false),
    seg("turn-on", 1.5, RUN, 0.0, false),
    seg("side-left", 1.5, js::K_A, 0.0, false),
    seg("side-right", 1.5, js::K_D, 0.0, false),
    seg("stop", 1.0, 0, 0.0, false),
];

/// One frame of a script played.
struct Frame {
    seg: &'static str,
    k: usize,
    t: f32,
    dt: f32,
    /// where the simulation has him, which way he faces, his speed and the walk cycle
    at: V3,
    heading: f32,
    speed: f32,
    phase: f32,
    drawn: Drawn,
    cam: Camera,
    /// the inertial blends his figure has started, and the joint-frames held
    blends: u32,
    held: u32,
    /// in a roll (or coming out of one: `Move::Roll`, `Move::RollOut`)
    rolling: bool,
    /// the people near him: id, where, heading, speed, as drawn
    people: Vec<(u32, V3, f32, f32, Drawn)>,
}

fn blends(a: &App) -> (u32, u32) {
    let b = a.render.player_blends();
    (b.0, b.2)
}

/// The frames' lengths: `fixed` (the harness's 1/60 s), `real` (a browser's: about 1/60 s, a
/// little ragged, now and then one or two missed) or `slow` (30 to 45 frames a second, ragged).
fn step(mode: &str, rng: &mut crate::math::Rng) -> f32 {
    match mode {
        "fixed" => FIXED_DT,
        "real" => {
            let r = rng.f();
            let base = (1.0 / 60.0) * (0.85 + 0.3 * rng.f());
            if r < 0.03 {
                base * 2.0
            } else if r < 0.036 {
                base * 3.0
            } else {
                base
            }
        }
        _ => 1.0 / (30.0 + 15.0 * rng.f()),
    }
}

/// Plays a script at `at` ("x z": `OPEN`) with the blending on or off, and gives every frame
/// of it.
fn play(mode: &str, blend: bool, at: &str, script: &[Seg], people: bool) -> Vec<Frame> {
    play_with(mode, &[if blend { "blend 1" } else { "blend 0" }], at, script, people)
}

/// `play`, with harness commands given first (`eggs genie on`: the script played as the Genie).
fn play_as(mode: &str, blend: bool, at: &str, script: &[Seg], people: bool, first: &[&str]) -> Vec<Frame> {
    let mut cmds = vec![if blend { "blend 1" } else { "blend 0" }];
    cmds.extend_from_slice(first);
    play_with(mode, &cmds, at, script, people)
}

/// Plays a script after these commands (`blend 0`, `rule turn 0`: what is turned off is turned
/// back on afterwards), and gives every frame of it.
fn play_with(mode: &str, cmds: &[&str], at: &str, script: &[Seg], people: bool) -> Vec<Frame> {
    let mut a = App::new();
    a.fixed_step = mode == "fixed";
    let mut rng = crate::math::Rng(0x51f1_5eed);
    for c in ["dev noheat 1", "dev god 1", "time 11"].iter().chain(cmds) {
        a.command(c);
    }
    let (mut out, mut t, mut last_dt) = (vec![], 0.0f32, FIXED_DT);
    for s in script {
        if s.reset {
            a.keys = 0;
            a.command(&format!("tp {at} 0"));
            a.command("look 0 0.28");
            for _ in 0..90 {
                a.frame(step(mode, &mut rng));
            }
        }
        let (mut st, mut k) = (0.0f32, 0);
        let mut tapped = vec![false; s.taps.len()];
        while st < s.secs {
            a.keys = s.keys;
            for (i, (key, when)) in s.taps.iter().enumerate() {
                if st >= *when && !tapped[i] {
                    tapped[i] = true;
                    a.pressed |= key;
                }
                // (a jump is a key held: for a tenth of a second)
                if *key == js::K_SPACE && st >= *when && st < when + 0.1 {
                    a.keys |= key;
                }
            }
            // (the mouse moves by the time the last frame took)
            a.mdx = s.mouse * last_dt;
            let dt = step(mode, &mut rng);
            a.frame(dt);
            last_dt = dt;
            st += dt;
            t += dt;
            let p = &a.sim.posing().him;
            let near = |h: &&crate::sim::Human| people && !h.dead && h.rag.is_none() && (h.x - p.x).hypot(h.z - p.z) < 45.0;
            let people = a.sim.people().iter().filter(near).filter_map(|h| Some((h.id, V3::new(h.x, h.y, h.z), h.heading, h.speed, a.render.drawn(&a.scene, Some(h.id))?))).collect();
            let (blends, held) = blends(&a);
            out.push(Frame {
                seg: s.name, k, t, dt, at: V3::new(p.x, p.y, p.z), heading: p.heading, speed: p.speed,
                phase: p.phase, drawn: a.render.drawn(&a.scene, None).unwrap(), cam: a.camera(), blends, held,
                rolling: matches!(p.moves.state, crate::sim::moves::Move::Roll | crate::sim::moves::Move::RollOut),
                people
            });
            k += 1;
        }
    }
    crate::render::blend::set_on(true);
    for c in cmds {
        if let Some(rule) = c.strip_prefix("rule ").and_then(|r| r.split(' ').next()) {
            a.command(&format!("rule {rule} 1"));
        }
    }
    out
}

/// The heading a figure is drawn at.
fn yaw(d: &Drawn) -> f32 {
    let f = d.turn * V3::z();
    f.x.atan2(f.z)
}

/// Where a point is on a 16:9 screen: across and up from its middle, 1 at the edges.
fn on_screen(c: &Camera, p: V3) -> (f32, f32) {
    let fwd = (c.target - c.pos).normalize();
    let right = fwd.cross(&V3::y()).normalize();
    let up = right.cross(&fwd);
    let d = p - c.pos;
    let (z, t) = (d.dot(&fwd), (c.fov * 0.5).tan());
    if z < 0.05 {
        return (9.0, 9.0);
    }
    (d.dot(&right) / (z * t * 16.0 / 9.0), d.dot(&up) / (z * t))
}

/// The most two drawings of a figure differ: a joint's turn (degrees, and which), the root's
/// place (metres) and its turn (degrees).
fn differ(a: &Drawn, b: &Drawn) -> (f32, &'static str, f32, f32) {
    let (mut worst, mut joint) = (0.0f32, "");
    for ((n, qa), (_, qb)) in a.joints.iter().zip(&b.joints) {
        let d = qa.angle_to(qb).to_degrees();
        if d > worst {
            (worst, joint) = (d, n);
        }
    }
    (worst, joint, (a.at - b.at).norm(), a.turn.angle_to(&b.turn).to_degrees())
}

/// Plain standing, walking and running (straight, in a circle, turning sharply, to the side) are
/// drawn with the blending on exactly as with it off: no joint softened or late, no blend
/// started, the root where it is posed; at the harness's fixed step and with frames as ragged
/// as a browser's and as a slow machine's.
#[test]
fn plain_walking_and_running_are_drawn_as_posed_with_the_blending_on() {
    for mode in ["fixed", "real", "slow"] {
        let (off, on) = (play(mode, false, OPEN, PLAIN, false), play(mode, true, OPEN, PLAIN, false));
        assert_eq!(off.len(), on.len());
        assert!(off.iter().any(|f| f.seg == "run" && f.speed > 8.0) && off.iter().any(|f| f.seg == "walk" && f.speed > 4.0), "he walks and runs");
        for (x, y) in off.iter().zip(&on) {
            assert!((x.at - y.at).norm() < 1e-6, "{mode} {} {}: the simulation is the same", x.seg, x.k);
            let (deg, joint, root, turn) = differ(&x.drawn, &y.drawn);
            assert!(deg < 0.5 && root < 0.001 && turn < 0.5, "{mode} {} frame {}: {joint} {deg:.1} degrees off, the root {:.1} cm and {turn:.1} degrees", x.seg, x.k, root * 100.0);
        }
        let (first, last) = (on.first().unwrap(), on.last().unwrap());
        assert_eq!((last.blends - first.blends, last.held - first.held), (0, 0), "{mode}: blends started and joints held while plainly walking and running");
    }
}

/// On foot he is drawn where the simulation has him (within a centimetre over the ground) and
/// facing as it has him (within a degree), every frame of standing, walking, running, turning
/// and stopping, however the frames fall.
#[test]
fn he_is_drawn_where_he_is_and_facing_as_he_does() {
    for mode in ["fixed", "real", "slow"] {
        for f in play(mode, true, OPEN, PLAIN, false) {
            let off = (f.drawn.at.x - f.at.x).hypot(f.drawn.at.z - f.at.z);
            let turn = wrap_angle_euclid(yaw(&f.drawn) - f.heading).abs().to_degrees();
            assert!(off < 0.01 && turn < 1.0, "{mode} {} frame {}: drawn {:.1} cm from where he is and {turn:.1} degrees off his heading", f.seg, f.k, off * 100.0);
        }
    }
}

/// The follow camera keeps him in the middle of the screen as he is drawn, running forward,
/// turning and stopping: his head within a quarter of the way to the screen's edges of where it
/// is when he stands (two fifths, through a jump and the roll out of its landing), and his feet on
/// the screen.
#[test]
fn the_camera_keeps_him_in_the_middle_of_the_screen() {
    const JUMP: &[Seg] = &[Seg { name: "run-jump", secs: 3.0, keys: RUN, mouse: 0.0, taps: &[(js::K_SPACE, 1.2)], reset: true }, seg("land-stop", 1.0, 0, 0.0, false)];
    for mode in ["fixed", "real", "slow"] {
        let frames: Vec<Frame> = play(mode, true, OPEN, PLAIN, false).into_iter().chain(play(mode, true, OPEN, JUMP, false)).collect();
        let stood = on_screen(&frames[0].cam, frames[0].drawn.head);
        assert!(stood.0.abs() < 0.2 && stood.1.abs() < 0.2, "stood, his head is at {stood:?}");
        for f in &frames {
            let (head, feet) = (on_screen(&f.cam, f.drawn.head), on_screen(&f.cam, f.drawn.at));
            // (AN15: it does not go up with a jump until he is 1.3 m up, so he is higher on the
            // screen in one; running it looks ahead of him, so he is a little back from the middle)
            let most = if f.seg == "run-jump" || f.seg == "land-stop" { 0.6 } else { 0.3 };
            assert!((head.0 - stood.0).abs() < most && (head.1 - stood.1).abs() < most, "{mode} {} frame {}: his head at {head:?} on the screen (stood: {stood:?})", f.seg, f.k);
            assert!(feet.0.abs() < 0.5 && feet.1 > -0.9 && feet.1 < 0.2, "{mode} {} frame {}: his feet at {feet:?} on the screen", f.seg, f.k);
        }
    }
}

/// How fast a heading turns between two frames, degrees a second.
fn turn_rate(a: &Frame, b: &Frame) -> f32 {
    wrap_angle_euclid(b.heading - a.heading).abs().to_degrees() / b.dt
}

/// AN3: a sharp turn is made at a body's pace, the head and shoulders ahead of the hips. Turning
/// a quarter turn from a stand, about at a walk and about at a sprint: his whole body never
/// turns faster than 540 degrees a second (it turned at over 1,000), it is nine tenths of the way
/// round in 0.1 to 0.4 s, he is drawn facing as the simulation has him throughout, his head
/// goes ahead of his hips into the turn (10 to 30 degrees) and is back when it is made; where
/// he goes is not changed at all. With the rule off (`rule turn 0`) it is as it was: over 900
/// degrees a second, the head not ahead. However the frames fall.
#[test]
fn a_sharp_turn_is_made_at_a_bodys_pace_with_the_head_ahead() {
    const TURNS: &[Seg] = &[
        seg("stood", 1.0, 0, 0.0, true),
        seg("left", 1.2, js::K_A, 0.0, false),
        seg("about", 1.2, js::K_D, 0.0, false),
        seg("sprint", 1.5, RUN, 0.0, true),
        seg("sprint-about", 1.2, js::K_S | js::K_SHIFT, 0.0, false),
        seg("stop", 1.0, 0, 0.0, false),
        // (a tap of the key that turns him about, and then nothing)
        seg("tap", 0.12, js::K_S, 0.0, true),
        seg("tapped", 1.0, 0, 0.0, false),
    ];
    for mode in ["fixed", "real", "slow"] {
        let (on, off) = (play(mode, true, OPEN, TURNS, false), play_with(mode, &["blend 1", "rule turn 0"], OPEN, TURNS, false));
        assert_eq!(on.len(), off.len());
        for (x, y) in on.iter().zip(&off) {
            assert!((x.at - y.at).norm() < 1e-6, "{mode} {} {}: where he goes is the same", x.seg, x.k);
            let turn = wrap_angle_euclid(yaw(&x.drawn) - x.heading).abs().to_degrees();
            assert!(turn < 1.0, "{mode} {} frame {}: drawn {turn:.1} degrees off his heading", x.seg, x.k);
        }
        for (name, head, deg) in [("left", true, 90.0f32), ("about", false, 180.0), ("sprint-about", false, 180.0)] {
            // (from the frame before the key goes down)
            let from = on.iter().position(|f| f.seg == name).unwrap() - 1;
            let n = on.iter().filter(|f| f.seg == name).count();
            let (f, g): (Vec<&Frame>, Vec<&Frame>) = (on[from..=from + n].iter().collect(), off[from..=from + n].iter().collect());
            let (start, end) = (f[0].heading, f[f.len() - 1].heading);
            let turned = wrap_angle_euclid(end - start).abs().to_degrees();
            assert!((turned - deg).abs() < 12.0 || (turned - (360.0 - deg)).abs() < 12.0, "{mode} {name}: he turns {turned:.0} degrees");
            // at a body's pace, and not late
            let peak = f.windows(2).map(|w| turn_rate(w[0], w[1])).fold(0.0, f32::max);
            let was = g.windows(2).map(|w| turn_rate(w[0], w[1])).fold(0.0, f32::max);
            assert!(peak < 540.0, "{mode} {name}: his body turns at {peak:.0} degrees a second");
            assert!(was > 900.0, "{mode} {name}: with the rule off it turns as it did ({was:.0} degrees a second)");
            let gone = |x: &Frame| wrap_angle_euclid(x.heading - start).abs() / wrap_angle_euclid(end - start).abs().max(1e-3);
            let t90: f32 = f.iter().skip(1).take_while(|x| gone(x) < 0.9).map(|x| x.dt).sum();
            assert!((0.1..=0.42).contains(&t90), "{mode} {name}: nine tenths of the way round in {t90:.2} s");
            let first: f32 = f.iter().skip(1).take_while(|x| wrap_angle_euclid(x.heading - start).abs().to_degrees() < 1.0).map(|x| x.dt).sum();
            assert!(first < 0.07, "{mode} {name}: his heading has not moved for {first:.2} s");
            // the head ahead of the hips into it, and back when it is made (looked for in the
            // turn from a stand: turning about he was already looking over his shoulder to where
            // the camera looks, which is the way he turns)
            if head {
                let way = wrap_angle_euclid(f[5].heading - start).signum();
                let ahead = f.iter().map(|x| x.drawn.head_yaw * way).fold(f32::MIN, f32::max).to_degrees();
                let old = g.iter().skip(1).take(12).map(|x| x.drawn.head_yaw * way).fold(f32::MIN, f32::max).to_degrees();
                assert!((10.0..30.0).contains(&ahead), "{mode} {name}: his head is at most {ahead:.0} degrees ahead of his hips");
                assert!(old < 8.0, "{mode} {name}: with the rule off his head is not ahead, but for its idle drift ({old:.0} degrees)");
            }
        }
        // a turn the keys let go of part way is finished (it took a sixth of a second, and a tap
        // made most of it: at a body's pace a tap would leave him side on)
        let tapped = |f: &[Frame]| wrap_angle_euclid(f.last().unwrap().heading - f.iter().find(|x| x.seg == "tap").unwrap().heading).abs().to_degrees();
        assert!(tapped(&on) > 170.0, "{mode}: a tap turns him {:.0} degrees about", tapped(&on));
        assert!((90.0..170.0).contains(&tapped(&off)), "{mode}: with the rule off a tap turned him {:.0} degrees", tapped(&off));
        // made, the turn leaves him as he is drawn with the rule off
        let (x, y) = (on.iter().rfind(|f| f.seg == "stop").unwrap(), off.iter().rfind(|f| f.seg == "stop").unwrap());
        let (deg, joint, root, turn) = differ(&x.drawn, &y.drawn);
        assert!(deg < 0.5 && root < 0.001 && turn < 0.5, "{mode}: a second after the turns {joint} is {deg:.1} degrees off what it was");
    }
}

/// AN3: nothing of it is on plain standing, walking or running straight: with the rule on he
/// is drawn in every frame exactly as with it off, the simulation the same to the bit; and in
/// a circle the simulation is the same to the bit (his heading follows the keys as it always
/// did: only a sharp turn is slowed), his legs and hips drawn the same, his head a little into
/// the circle.
#[test]
fn the_turn_rule_leaves_straight_lines_and_circles_as_they_were() {
    for mode in ["fixed", "real", "slow"] {
        let (on, off) = (play(mode, true, OPEN, PLAIN, false), play_with(mode, &["blend 1", "rule turn 0"], OPEN, PLAIN, false));
        for (x, y) in on.iter().zip(&off) {
            assert!((x.at - y.at).norm() == 0.0 && x.phase == y.phase, "{mode} {} {}: the simulation is the same", x.seg, x.k);
            let (deg, joint, root, turn) = differ(&x.drawn, &y.drawn);
            match x.seg {
                "stand" | "walk" | "walk-stop" | "run" | "run-stop" => {
                    assert!(x.heading == y.heading && deg < 0.01 && root == 0.0 && turn < 0.01, "{mode} {} frame {}: {joint} {deg} degrees off, the root {root} m and {turn} degrees", x.seg, x.k);
                }
                "run-circle" | "walk-circle" => {
                    assert!(x.heading == y.heading, "{mode} {} frame {}: his heading in a circle is as it was", x.seg, x.k);
                    let legs = x.drawn.joints.iter().zip(&y.drawn.joints).filter(|((n, _), _)| n.starts_with("thigh") || n.starts_with("shin") || n.starts_with("foot") || *n == "pelvis").map(|((_, a), (_, b))| a.angle_to(b)).fold(0.0, f32::max);
                    assert!(legs < 1e-4 && root == 0.0 && turn < 0.01, "{mode} {} frame {}: his legs are {legs} off", x.seg, x.k);
                    assert!(deg < 13.0, "{mode} {} frame {}: {joint} {deg:.1} degrees off", x.seg, x.k);
                }
                _ => {}
            }
        }
    }
}

/// AN4: up from a knock-down and out of a roll (from a stand and at a run) his feet are not
/// drawn under the ground he stands on (they went 29 cm and 13 cm under it), however the frames
/// fall; a second after either he is drawn exactly as posed again (as with the blending off),
/// where the simulation has him; and plain running before it is not touched.
#[test]
fn up_from_a_knock_down_and_out_of_a_roll_his_feet_stay_out_of_the_ground() {
    const ROLLS: &[Seg] = &[
        Seg { name: "roll", secs: 2.2, keys: 0, mouse: 0.0, taps: &[(js::K_ROLL_F, 0.3)], reset: true },
        Seg { name: "run-roll", secs: 2.6, keys: RUN, mouse: 0.0, taps: &[(js::K_ROLL_F, 1.0)], reset: true },
        seg("roll-stop", 1.5, 0, 0.0, false),
    ];
    for mode in ["fixed", "real", "slow"] {
        // the rolls: from the frame the roll is over
        let (off, on) = (play(mode, false, OPEN, ROLLS, false), play(mode, true, OPEN, ROLLS, false));
        assert!(on.iter().any(|f| f.rolling), "{mode}: he rolls");
        let mut after = 0.0;
        for (k, f) in on.iter().enumerate() {
            after = if f.rolling { 0.0 } else { after + f.dt };
            if !f.rolling {
                // (no further under it than the pose itself has them, the blending off: a
                // running foot dips a centimetre or two)
                let floor = f.at.y.min(off[k].drawn.sole);
                assert!(f.drawn.sole > floor - 0.01, "{mode} {} frame {}: a sole {:.1} cm under the ground ({:.1} cm as posed)", f.seg, f.k, (f.at.y - f.drawn.sole) * 100.0, (f.at.y - off[k].drawn.sole) * 100.0);
            }
            // (before the first roll, and from a second after one: as posed, where he is)
            if f.seg == "roll-stop" && after > 1.0 || f.seg == "run-roll" && f.k < 20 {
                let (deg, joint, root, turn) = differ(&off[k].drawn, &f.drawn);
                assert!(deg < 0.5 && root < 0.001 && turn < 0.5, "{mode} {} frame {}: {joint} {deg:.1} degrees off, the root {:.1} cm and {turn:.1} degrees", f.seg, f.k, root * 100.0);
            }
        }
        // the knock-down: from the frame he is no longer a ragdoll
        let mut a = App::new();
        a.fixed_step = mode == "fixed";
        let mut rng = crate::math::Rng(0x51f1_5eed);
        for c in ["dev noheat 1", "dev god 1", "time 11", "blend 1", &format!("tp {OPEN} 0"), "look 0 0.28"] {
            a.command(c);
        }
        for _ in 0..60 {
            a.frame(step(mode, &mut rng));
        }
        a.command("knock 3 0 2");
        let (mut down, mut up, mut before) = (false, 0.0, 0);
        for k in 0..1500 {
            let dt = step(mode, &mut rng);
            a.frame(dt);
            let p = &a.sim.posing().him;
            if p.rag.is_some() {
                down = true;
                before = blends(&a).0;
                continue;
            }
            if !down {
                continue;
            }
            up += dt;
            let d = a.render.drawn(&a.scene, None).unwrap();
            assert!(d.sole > p.y - 0.01, "{mode} frame {k}, {up:.2} s after the knock-down: a sole {:.1} cm under the ground", (p.y - d.sole) * 100.0);
            if up > 1.2 {
                // (blended out of the ragdoll, and over: where the simulation has him, upright)
                assert!(blends(&a).0 > before, "{mode}: a blend out of the ragdoll");
                let off = (d.at.x - p.x).hypot(d.at.z - p.z);
                assert!(off < 0.01 && wrap_angle_euclid(yaw(&d) - p.heading).abs() < 0.02, "{mode}: drawn {:.1} cm from where he is, a second after he is up", off * 100.0);
                break;
            }
        }
        assert!(down && up > 1.2, "{mode}: he went down and got up");
        crate::render::blend::set_on(true);
    }
}

/// AN15: the follow camera frames him by rule, each rule an offset from where he is and none a
/// lag behind him. Stood, it is exactly where it was. Running, it looks ahead of him the way he
/// goes (0.6 to 0.8 m at a sprint) and that is fixed to him: the same from frame to frame to a
/// millimetre. In a jump it does not go up with him until he is 1.3 m up, and a second after he
/// lands it is where it was. Crouched it looks 0.4 m lower from 1 m closer, and is back when he
/// stands. He is in the middle of the picture throughout, and where he goes is not changed.
/// With the rule off (`rule camera 0`) it is fixed to him as it was. However the frames fall.
#[test]
fn the_camera_frames_him_by_rule() {
    const TAP_C: &[(u32, f32)] = &[(js::K_SLIP, 0.2)];
    const TAP_J: &[(u32, f32)] = &[(js::K_SPACE, 0.3)];
    let script = [
        seg("stand", 1.5, 0, 0.0, true),
        seg("run", 4.0, RUN, 0.0, false),
        seg("run-stop", 1.5, 0, 0.0, false),
        Seg { taps: TAP_J, ..seg("jump", 3.5, 0, 0.0, true) },
        Seg { taps: TAP_C, ..seg("crouch", 2.0, 0, 0.0, true) },
        seg("crouch-walk", 2.0, W, 0.0, false),
        Seg { taps: TAP_C, ..seg("uncrouch", 2.5, 0, 0.0, false) },
    ];
    for mode in ["fixed", "real", "slow"] {
        let (on, off) = (play(mode, true, OPEN, &script, false), play_with(mode, &["blend 1", "rule camera 0"], OPEN, &script, false));
        assert_eq!(on.len(), off.len());
        let last = |name: &str, n: usize| -> Vec<(&Frame, &Frame)> {
            let f: Vec<(&Frame, &Frame)> = on.iter().zip(&off).filter(|(x, _)| x.seg == name).collect();
            f[f.len() - n.min(f.len())..].to_vec()
        };
        for (x, y) in on.iter().zip(&off) {
            assert!((x.at - y.at).norm() < 1e-6 && x.heading == y.heading, "{mode} {} {}: where he goes is the same", x.seg, x.k);
            let head = on_screen(&x.cam, x.drawn.head);
            assert!(head.0.abs() < 0.5 && head.1 > -0.9 && head.1 < 0.8, "{mode} {} frame {}: his head at {head:?} on the screen", x.seg, x.k);
            if x.seg == "stand" {
                assert!((x.cam.pos - y.cam.pos).norm() < 1e-6 && (x.cam.target - y.cam.target).norm() < 1e-6, "{mode} stand frame {}: stood, the camera is where it was", x.k);
            }
        }
        // running: ahead of him, and fixed to him
        let run = last("run", 30);
        let mut was: Option<V3> = None;
        for (x, y) in &run {
            let lead = x.cam.target - y.cam.target;
            let ahead = lead.x * x.heading.sin() + lead.z * x.heading.cos();
            assert!((0.6..=0.82).contains(&ahead) && (lead.norm() - ahead).abs() < 0.02 && lead.y.abs() < 1e-4, "{mode} run frame {}: it looks {ahead:.2} m ahead of him ({lead:?})", x.k);
            let to = x.cam.target - x.at;
            if let Some(w) = was {
                // (but for the beat of his stride, which the camera always had: `cam_dip`)
                assert!((to.x - w.x).hypot(to.z - w.z) < 0.001, "{mode} run frame {}: what it looks at moved {:.1} mm against him", x.k, (to - w).norm() * 1000.0);
            }
            was = Some(to);
        }
        // a jump: not up with him at once, less far up than it went, and back
        let jump: Vec<(&Frame, &Frame)> = on.iter().zip(&off).filter(|(x, _)| x.seg == "jump").collect();
        let (y0, t0) = (jump[0].0.at.y, jump[0].0.cam.target.y);
        let (mut rose, mut rose_was, mut top) = (0.0f32, 0.0f32, 0.0f32);
        for (x, y) in &jump {
            // (on his way up)
            let rising = x.at.y - y0 > top;
            top = top.max(x.at.y - y0);
            (rose, rose_was) = (rose.max(x.cam.target.y - t0), rose_was.max(y.cam.target.y - t0));
            if rising && x.at.y - y0 > 0.3 && x.at.y - y0 < 1.2 {
                assert!(x.cam.target.y - t0 < 0.05, "{mode} jump frame {}: he is {:.2} m up and it has gone up {:.2} m", x.k, x.at.y - y0, x.cam.target.y - t0);
            }
        }
        assert!(top > 1.8 && rose_was > 1.8 && rose < rose_was - 1.0, "{mode}: he jumps {top:.1} m; it went up {rose_was:.1} m and now {rose:.1} m");
        let (x, y) = jump[jump.len() - 1];
        assert!((x.cam.target - y.cam.target).norm() < 0.01 && (x.cam.pos - y.cam.pos).norm() < 0.01, "{mode}: landed, it is where it was");
        // crouched: lower and closer; stood again: where it was
        let (x, y) = last("crouch", 1)[0];
        let (down, closer) = (y.cam.target.y - x.cam.target.y, (y.cam.pos - y.cam.target).norm() - (x.cam.pos - x.cam.target).norm());
        assert!((0.37..=0.43).contains(&down) && (0.9..=1.05).contains(&closer), "{mode}: crouched it looks {down:.2} m lower from {closer:.2} m closer");
        let (x, y) = last("uncrouch", 1)[0];
        assert!((x.cam.target - y.cam.target).norm() < 0.01 && (x.cam.pos - y.cam.pos).norm() < 0.01, "{mode}: stood again, it is where it was");
    }
}

/// How far a joint swings forward and back over some frames, degrees (its turn about its own
/// axis across him).
fn swing(frames: &[&Frame], joint: &str) -> f32 {
    let at = |f: &&Frame| f.drawn.joints.iter().find(|(n, _)| *n == joint).map_or(0.0, |(_, q)| 2.0 * q.i.atan2(q.w).to_degrees());
    let (lo, hi) = frames.iter().map(at).fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
    hi - lo
}

/// The swing of the left thigh, shin, upper arm and forearm (degrees) and the rise and fall of
/// the hips (cm) over the last three fifths of a stretch of the script.
fn gait(frames: &[Frame], name: &str) -> [f32; 5] {
    let f: Vec<&Frame> = frames.iter().filter(|f| f.seg == name).collect();
    let f = &f[f.len() * 2 / 5..];
    let (lo, hi) = f.iter().map(|f| f.drawn.at.y - f.at.y).fold((f32::MAX, f32::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
    [swing(f, "thigh_l"), swing(f, "shin_l"), swing(f, "upper_l"), swing(f, "fore_l"), (hi - lo) * 100.0]
}

/// The walk and the run swing as far as they did before there was any blending (the build of
/// 93a66e1, measured by this test's own script): thigh, shin, upper arm and forearm within a
/// degree, the hips' rise and fall within half a centimetre. To re-bless after a change to the
/// gait itself: `cargo test -p chore_core --release --lib swing_as_far -- --nocapture` prints
/// the numbers.
#[test]
fn the_walk_and_the_run_swing_as_far_as_they_did() {
    const WAS: [(&str, [f32; 5]); 2] = [("walk", [48.89, 59.36, 29.54, 9.17, 3.91]), ("run", [87.10, 96.64, 98.35, 30.05, 24.92])];
    let frames = play("fixed", true, OPEN, PLAIN, false);
    for (name, _) in WAS {
        eprintln!("(\"{name}\", {:?})", gait(&frames, name));
    }
    for (name, was) in WAS {
        let now = gait(&frames, name);
        for k in 0..5 {
            assert!((now[k] - was[k]).abs() < if k == 4 { 0.5 } else { 1.0 }, "{name}: {now:?}, was {was:?} (thigh, shin, upper arm, forearm in degrees; hips in cm)");
        }
    }
}

/// EGGS: the Genie's arms hang where a walker's swing (`render/eggs.rs`, `arms`): walking and
/// at a run his upper arms and forearms move only a few degrees (their drift), where Ladjo's
/// swing to his stride. The walk under him is Ladjo's own: he is where Ladjo would be, every
/// frame, and his legs swing as Ladjo's do.
#[test]
fn the_genies_arms_hang_where_ladjos_swing() {
    let ladjo = play("fixed", true, OPEN, PLAIN, false);
    let genie = play_as("fixed", true, OPEN, PLAIN, false, &["eggs genie on"]);
    assert_eq!(ladjo.len(), genie.len());
    for (l, g) in ladjo.iter().zip(&genie) {
        assert!((l.at - g.at).norm() < 1e-6 && (l.phase - g.phase).abs() < 1e-6, "{} frame {}: the Genie is not where Ladjo would be", l.seg, l.k);
    }
    for (name, least) in [("walk", 20.0), ("run", 60.0)] {
        let (l, g) = (gait(&ladjo, name), gait(&genie, name));
        eprintln!("{name}: Ladjo {l:?}, the Genie {g:?}");
        assert!(l[2] > least, "{name}: Ladjo's upper arm swings {:.1} degrees", l[2]);
        assert!(g[2] < 8.0 && g[3] < 8.0, "{name}: the Genie's upper arm swings {:.1} degrees and his forearm {:.1}", g[2], g[3]);
        assert!((g[0] - l[0]).abs() < 0.01 && (g[1] - l[1]).abs() < 0.01, "{name}: the legs under him: {g:?}, Ladjo's {l:?}");
    }
}

/// Every frame of a longer script (standing, walking, running, circles, sharp turns, to the side,
/// a jump from a run, crouching and crouch-walking), to compare two builds with: the player's
/// joints, his root as drawn and where the simulation has him, his feet and head, the camera;
/// and the same of the people near him. `FEEL_OUT=<folder> [FEEL_AT="x z"] [FEEL_BLEND=0] cargo
/// test -p chore_core --release --lib feel_record -- --ignored` writes `fixed.csv`, `real.csv`
/// and `slow.csv` (and `*-npc.csv`) there.
#[test]
#[ignore]
fn feel_record() {
    const TAP_JUMP: &[(u32, f32)] = &[(js::K_SPACE, 1.5)];
    const TAP_CROUCH: &[(u32, f32)] = &[(js::K_SLIP, 0.2)];
    let s = seg;
    let script = [
        s("stand", 3.0, 0, 0.0, true),
        s("walk", 5.0, W, 0.0, false),
        s("walk-stop", 1.5, 0, 0.0, false),
        s("run", 8.0, RUN, 0.0, true),
        s("run-stop", 1.5, 0, 0.0, false),
        s("run-circle", 8.0, RUN, 360.0, true),
        s("circle-stop", 1.5, 0, 0.0, false),
        s("walk-circle", 6.0, W, 360.0, true),
        s("wcircle-stop", 1.0, 0, 0.0, false),
        s("sharp-a", 2.0, RUN, 0.0, true),
        s("sharp-b", 2.0, js::K_S | js::K_SHIFT, 0.0, false),
        s("sharp-c", 2.0, js::K_A | js::K_SHIFT, 0.0, false),
        s("sharp-d", 2.0, RUN, 0.0, false),
        s("sharp-stop", 1.5, 0, 0.0, false),
        s("strafe-l", 3.0, js::K_A, 0.0, true),
        s("strafe-r", 3.0, js::K_D, 0.0, false),
        s("strafe-stop", 1.0, 0, 0.0, false),
        Seg { taps: TAP_JUMP, ..s("run-jump", 4.0, RUN, 0.0, true) },
        s("jump-stop", 1.5, 0, 0.0, false),
        Seg { taps: TAP_CROUCH, ..s("crouch", 2.0, 0, 0.0, true) },
        s("crouch-walk", 4.0, W, 0.0, false),
        s("crouch-stop", 1.5, 0, 0.0, false),
        Seg { taps: TAP_CROUCH, ..s("uncrouch", 2.0, 0, 0.0, false) },
    ];
    let out = std::env::var("FEEL_OUT").unwrap_or("/tmp/feel".into());
    let at = std::env::var("FEEL_AT").unwrap_or(OPEN.into());
    let blend = std::env::var("FEEL_BLEND").map_or(true, |v| v != "0");
    std::fs::create_dir_all(&out).unwrap();
    let v = |o: &mut String, v: V3| write!(o, ",{:.5},{:.5},{:.5}", v.x, v.y, v.z).unwrap();
    let fig = |o: &mut String, d: &Drawn| {
        v(o, d.at);
        for q in std::iter::once(&d.turn).chain(d.joints.iter().map(|(_, q)| q)) {
            write!(o, ",{:.6},{:.6},{:.6},{:.6}", q.i, q.j, q.k, q.w).unwrap();
        }
    };
    for mode in ["fixed", "real", "slow"] {
        let frames = play(mode, blend, &at, &script, true);
        let j: Vec<String> = frames[0].drawn.joints.iter().flat_map(|(n, _)| ["i", "j", "k", "w"].map(|c| format!("{n}.{c}"))).collect();
        let mut rows = format!("seg,k,t,dt,sx,sy,sz,sh,speed,phase,rx,ry,rz,root.i,root.j,root.k,root.w,{},flx,fly,flz,frx,fry,frz,hx,hy,hz,cx,cy,cz,tx,ty,tz,fov,blends,held\n", j.join(","));
        let mut npc = format!("seg,k,id,sx,sy,sz,sh,speed,rx,ry,rz,root.i,root.j,root.k,root.w,{}\n", j.join(","));
        for f in &frames {
            write!(rows, "{},{},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{:.4},{:.4}", f.seg, f.k, f.t, f.dt, f.at.x, f.at.y, f.at.z, f.heading, f.speed, f.phase).unwrap();
            fig(&mut rows, &f.drawn);
            for p in [f.drawn.feet[0], f.drawn.feet[1], f.drawn.head, f.cam.pos, f.cam.target] {
                v(&mut rows, p);
            }
            writeln!(rows, ",{:.5},{},{}", f.cam.fov, f.blends, f.held).unwrap();
            for (id, at, heading, speed, d) in f.people.iter().filter(|p| p.4.joints.len() == f.drawn.joints.len()) {
                write!(npc, "{},{},{id},{:.5},{:.5},{:.5},{heading:.5},{speed:.4}", f.seg, f.k, at.x, at.y, at.z).unwrap();
                fig(&mut npc, d);
                npc.push('\n');
            }
        }
        std::fs::write(format!("{out}/{mode}.csv"), rows).unwrap();
        std::fs::write(format!("{out}/{mode}-npc.csv"), npc).unwrap();
        eprintln!("{mode}: {} frames written to {out}", frames.len());
    }
}

/// The follow camera, every frame, of walking, running, turning, jumping and stopping on the open
/// sands and in a street, and of a hatchback and a trap driven off, round both ways, braked and
/// left standing: to compare two builds with (the steady-state camera must not move when the
/// camera's code is changed for something else: P68). `CAM_OUT=<folder> cargo test -p chore_core
/// --release --lib camera_record -- --ignored` writes `foot-<where>-<mode>.csv` and
/// `drive-<kind>-<where>-<mode>.csv` there: the eye, what it looks at, the field of view, and
/// (driving) the camera's own yaw, pitch, distance and lift.
#[test]
#[ignore]
fn camera_record() {
    const JUMP: &[Seg] = &[Seg { name: "run-jump", secs: 3.0, keys: RUN, mouse: 0.0, taps: &[(js::K_SPACE, 1.2)], reset: true }, seg("land-stop", 1.0, 0, 0.0, false)];
    const DRIVE: &[(&str, f32, u32)] = &[("off", 6.0, W), ("right", 3.0, W | js::K_D), ("left", 3.0, W | js::K_A), ("on", 4.0, W), ("brake", 2.5, js::K_S), ("stood", 2.0, 0)];
    const WHERE: [(&str, &str); 2] = [("sands", OPEN), ("town", "-40 -30")];
    let out = std::env::var("CAM_OUT").unwrap_or("/tmp/cam".into());
    std::fs::create_dir_all(&out).unwrap();
    let head = "seg,k,dt,px,py,pz,ex,ey,ez,tx,ty,tz,fov,yaw,pitch,dist,lift\n";
    for mode in ["fixed", "real", "slow"] {
        for (name, at) in WHERE {
            let mut rows = head.to_string();
            for f in play(mode, true, at, PLAIN, false).into_iter().chain(play(mode, true, at, JUMP, false)) {
                writeln!(rows, "{},{},{:.5},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.5},,,,", f.seg, f.k, f.dt, f.at.x, f.at.y, f.at.z, f.cam.pos.x, f.cam.pos.y, f.cam.pos.z, f.cam.target.x, f.cam.target.y, f.cam.target.z, f.cam.fov).unwrap();
            }
            std::fs::write(format!("{out}/foot-{name}-{mode}.csv"), rows).unwrap();
            for kind in ["hatch", "trap"] {
                let mut a = App::new();
                a.fixed_step = mode == "fixed";
                let mut rng = crate::math::Rng(0x51f1_5eed);
                for c in ["dev noheat 1", "dev god 1", "time 11", &format!("tp {at} 0"), "look 0 0.28", &format!("spawn {kind}"), "mount"] {
                    a.command(c);
                }
                for _ in 0..60 {
                    a.frame(step(mode, &mut rng));
                }
                let mut rows = head.to_string();
                for (seg, secs, keys) in DRIVE {
                    let (mut st, mut k) = (0.0f32, 0);
                    while st < *secs {
                        a.keys = *keys;
                        let dt = step(mode, &mut rng);
                        a.frame(dt);
                        st += dt;
                        let (p, c, l, (dist, lift)) = (&a.sim.posing().him, a.sim.shot(), a.sim.looks(), a.sim.follow_room());
                        writeln!(rows, "{seg},{k},{dt:.5},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.5},{:.5},{:.5},{:.4},{:.4}", p.x, p.y, p.z, c.pos.x, c.pos.y, c.pos.z, c.target.x, c.target.y, c.target.z, c.fov, l.yaw, l.pitch, dist, lift).unwrap();
                        k += 1;
                    }
                }
                assert!(a.sim.him().car.is_some(), "{kind} at {name}: he is not driving");
                std::fs::write(format!("{out}/drive-{kind}-{name}-{mode}.csv"), rows).unwrap();
            }
        }
        eprintln!("{mode}: written to {out}");
    }
}
