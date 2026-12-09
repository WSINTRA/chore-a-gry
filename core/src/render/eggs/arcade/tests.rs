//! What the arcade egg's posing makes of a given `Show`: the lightning and its flashes, the
//! yard's light, the ball of light and their moves over a figure; and, from the set piece's own
//! state played through, that each is drawn only in its part. The posing is handed the state
//! directly (`ArcadeGfx::pose`), not through the feature, so how the feature hands it over is
//! none of these tests' business.
use super::*;
use crate::eggs::arcade::{Arcade, Phase};
use crate::look::{CastId, Look};
use crate::models::{ELBOW, HAND, KNEE};
use crate::story::Director;
use crate::world::ground_y;

const DT: f32 = 1.0 / 60.0;

/// The lights and the sprites are made afresh each frame (`Render::sync` empties them first).
fn frame(g: &mut ArcadeGfx, scene: &mut Scene, show: &Show, t: f32) {
    scene.lights.clear();
    scene.sprites.clear();
    g.pose(scene, &Mats::new(), &HashMap::new(), show, t);
}

fn lights_of(scene: &Scene, color: u32) -> Vec<&Light> {
    scene.lights.iter().filter(|l| l.color == color).collect()
}

/// Nothing is drawn while the egg is idle; and once something has been, an idle show takes it
/// all away again.
#[test]
fn nothing_is_drawn_when_the_egg_is_idle() {
    let mut scene = Scene::new();
    let mut g = ArcadeGfx::default();
    frame(&mut g, &mut scene, &Show::default(), 0.0);
    assert_eq!((scene.len(), scene.lights.len(), scene.sprites.len()), (0, 0, 0));
    let busy = Show { bolt: Some(([1.0, 0.0, 2.0], 1, 0.0)), ball: Some([0.0, 1.2, 0.0]), lamp: Some(([0.0, 3.2, 0.0], 1.0)), men: vec![] };
    frame(&mut g, &mut scene, &busy, 0.0);
    assert_eq!(scene.len(), 2, "the bolt and the ball");
    frame(&mut g, &mut scene, &Show::default(), 0.1);
    assert_eq!((scene.len(), scene.lights.len(), scene.sprites.len()), (0, 0, 0));
    assert!(g.bolt.is_none() && g.orb.is_none());
}

/// The lightning: its foot where it came down, reaching `BOLT_UP` into the sky; seen in two
/// flashes with a flicker between (`flash`) and gone as it fades, its hard white light at its
/// foot until it has faded right out, sparks off the ground for the first third of a second.
/// The same strike keeps its bolt; a new strike has a new one, of its own shape.
#[test]
fn the_lightning_flashes_twice_and_fades() {
    let mut scene = Scene::new();
    let mut g = ArcadeGfx::default();
    let at = [3.0f32, 1.5, -4.0];
    let mut seen = vec![];
    let mut first = None;
    for (age, visible, lit, sparks) in [(0.0, true, true, true), (0.1, false, true, true), (0.2, true, true, true), (0.5, true, true, false), (0.75, false, true, false), (0.85, false, false, false)] {
        frame(&mut g, &mut scene, &Show { bolt: Some((at, 1, age)), ..Show::default() }, 0.0);
        let (h, n) = g.bolt.expect("a bolt");
        assert_eq!(n, 1);
        first.get_or_insert(h);
        assert_eq!(Some(h), first, "the same strike's bolt");
        let node = scene.get(h).unwrap();
        assert!((node.pos - v3(at[0], at[1], at[2])).norm() < 1e-5, "its foot where it came down");
        assert_eq!(node.visible, visible, "seen at {age} s");
        let light = lights_of(&scene, 0xdfe8ff);
        assert_eq!(!light.is_empty(), lit, "lit at {age} s");
        if let Some(l) = light.first() {
            assert!((l.pos.x - at[0]).abs() < 1e-5 && (l.pos.z - at[2]).abs() < 1e-5 && l.pos.y > at[1]);
            seen.push(l.power);
        }
        assert_eq!(scene.sprites.iter().any(|s| matches!(s.kind, SpriteKind::Spark)), sparks, "sparks at {age} s");
    }
    assert!(seen[0] > seen[1] && seen[2] > seen[1] && seen[2] > seen[4], "two flashes and a fade: {seen:?}");
    // its shape: from the ground to the sky, and each strike its own
    let p = bolt_parts(1);
    let ys: Vec<f32> = p.lamp.v.iter().map(|v| v.position.y).collect();
    let (lo, hi) = (ys.iter().cloned().fold(f32::MAX, f32::min), ys.iter().cloned().fold(f32::MIN, f32::max));
    assert!(lo < 0.5 && (hi - BOLT_UP).abs() < 1.0, "from {lo} to {hi}");
    let other = bolt_parts(2);
    assert!(p.lamp.v.iter().zip(&other.lamp.v).any(|(a, b)| (a.position - b.position).norm() > 0.1), "each strike its own shape");
    // a second strike
    frame(&mut g, &mut scene, &Show { bolt: Some((at, 2, 0.0)), ..Show::default() }, 0.0);
    let (h2, n2) = g.bolt.unwrap();
    assert_eq!(n2, 2);
    assert!(scene.get(first.unwrap()).is_none() && scene.get(h2).is_some(), "the first bolt gone, a new one drawn");
}

/// The ball of light: a glowing ball where the show has it, with its own light there and a
/// trail of embers about it; moved, not made again, as it flies.
#[test]
fn the_ball_of_light_is_where_it_is() {
    let mut scene = Scene::new();
    let mut g = ArcadeGfx::default();
    let mut h = None;
    for k in 0..5 {
        let at = [1.0 + k as f32 * 0.15, 1.2, -2.0];
        frame(&mut g, &mut scene, &Show { ball: Some(at), ..Show::default() }, k as f32 * DT);
        let orb = g.orb.expect("the ball");
        assert_eq!(*h.get_or_insert(orb), orb, "the same ball, moved");
        let p = v3(at[0], at[1], at[2]);
        assert!((scene.get(orb).unwrap().pos - p).norm() < 1e-5);
        let light = lights_of(&scene, 0x8fd8ff);
        assert!(light.len() == 1 && (light[0].pos - p).norm() < 1e-5, "its light");
        let embers: Vec<&Sprite> = scene.sprites.iter().filter(|s| matches!(s.kind, SpriteKind::Ember)).collect();
        assert_eq!(embers.len(), 8);
        assert!(embers.iter().all(|e| (e.pos - p).norm() < 0.15), "about it");
    }
    assert_eq!(scene.len(), 1);
}

/// The yard's light: lit when the show says so, dark when not.
#[test]
fn the_yards_light_goes_on_and_off() {
    let mut scene = Scene::new();
    let mut g = ArcadeGfx::default();
    frame(&mut g, &mut scene, &Show { lamp: Some(([0.0, 3.2, 0.0], 1.0)), ..Show::default() }, 0.0);
    assert_eq!(lights_of(&scene, 0xffc98a).len(), 1);
    frame(&mut g, &mut scene, &Show { lamp: Some(([0.0, 3.2, 0.0], 0.0)), ..Show::default() }, 0.0);
    assert!(lights_of(&scene, 0xffc98a).is_empty());
    assert_eq!(scene.len(), 0);
}

/// An open bit of The Green with nobody else about (as the egg's own tests have it).
fn sim() -> Sim {
    let mut s = Sim::new(7);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s.rig().him.x = -30.0;
    s.rig().him.z = -45.0;
    s.rig().him.y = ground_y(-30.0, -45.0);
    s.rig().him.heading = 0.0;
    s.step(&Input::default(), DT);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s.hour = 14.0;
    s
}

/// The set piece played through (his corner fighting for him, as in the egg's own test), its
/// show posed every frame: the yard's light only while it flickers; the lightning only in the
/// second after each strike (the start of the intro, and as they go); the ball only in the
/// fight, drawn where the set piece has it, each throw flying straight and level from Ben's
/// hands at him, at the ball's speed; and nothing left drawn after.
#[test]
fn each_thing_is_drawn_only_in_its_part_and_the_ball_flies_along_its_throw() {
    let mut s = sim();
    let d = Director::new("");
    let mut a = Arcade::default();
    crate::fight::mine(&mut s).auto = true;
    crate::fight::mine(&mut s).edge = 2.5;
    a.begin(&mut s);
    let mut scene = Scene::new();
    let mut g = ArcadeGfx::default();
    let (mut part, mut since) = (a.phase, 0.0f32);
    let (mut bolts, mut lamps) = (vec![], vec![]);
    // each throw: Ben and him as it was thrown, and where the ball was drawn
    let mut throws: Vec<((f32, f32), (f32, f32), Vec<V3>)> = vec![];
    for k in 0..(60 * 60) {
        s.step(&Input::default(), DT);
        a.tick(&mut s, &d);
        if a.phase != part {
            (part, since) = (a.phase, 0.0);
        } else {
            since += DT;
        }
        let show = a.show();
        frame(&mut g, &mut scene, &show, s.time);
        if g.bolt.is_some() {
            bolts.push((part, since));
        }
        if !lights_of(&scene, 0xffc98a).is_empty() {
            lamps.push(part);
        }
        match (g.orb, show.ball) {
            (Some(h), Some(b)) => {
                assert_eq!(part, Phase::Fight, "the ball only in the fight");
                let p = scene.get(h).unwrap().pos;
                assert!((p - v3(b[0], b[1], b[2])).norm() < 1e-5, "drawn where it is");
                if g.orb.is_some() && throws.last().is_none_or(|t| t.2.last().is_none_or(|q| (q - p).norm() > 0.5)) {
                    let ben = s.people().iter().find(|h| h.look == Look::Cast(CastId::Ben)).map(|h| (h.x, h.z)).expect("Ben");
                    throws.push((ben, (s.him().x, s.him().z), vec![]));
                }
                throws.last_mut().unwrap().2.push(p);
            }
            (None, None) => {}
            other => panic!("the ball drawn and the show at odds: {other:?}"),
        }
        if a.phase == Phase::Idle && k > 10 {
            break;
        }
    }
    assert_eq!(a.phase, Phase::Idle, "it played through");
    // the yard's light
    assert!(!lamps.is_empty() && lamps.iter().all(|p| *p == Phase::Flicker), "the yard's light only as it flickers: {lamps:?}");
    // the lightning: at the intro's start and as they go, a second each, and never else
    assert!(bolts.iter().all(|(p, t)| matches!(p, Phase::Intro | Phase::Gone) && *t < 1.0 + DT), "the lightning out of its part: {:?}", bolts.iter().find(|(p, t)| !matches!(p, Phase::Intro | Phase::Gone) || *t >= 1.0 + DT));
    assert!(bolts.iter().any(|b| b.0 == Phase::Intro) && bolts.iter().any(|b| b.0 == Phase::Gone), "both strikes drawn");
    // the ball: thrown (twice in the fight's script), straight and level from Ben at him
    assert!(!throws.is_empty(), "the ball was thrown");
    for (ben, him, at) in &throws {
        assert!(at.len() >= 2, "seen flying");
        let way = (him.0 - ben.0, him.1 - ben.1);
        let l = way.0.hypot(way.1);
        let way = (way.0 / l, way.1 / l);
        let first = at[0];
        let off = (first.x - ben.0, first.z - ben.1);
        assert!((off.0 * way.0 + off.1 * way.1) > 0.4 && (off.0 * way.1 - off.1 * way.0).abs() < 0.2, "from Ben's hands toward him: {off:?} along {way:?}");
        for w in at.windows(2) {
            let step = w[1] - w[0];
            assert!((step.y).abs() < 1e-5, "level");
            assert!(((step.x.hypot(step.z)) - 9.0 * DT).abs() < 0.02, "at the ball's speed: {}", step.x.hypot(step.z));
            assert!((step.x * way.1 - step.z * way.0).abs() < 1e-3, "straight at where he was");
        }
    }
    assert_eq!(scene.len(), 0, "nothing left drawn");
}

// ---------------------------------------------------------------------------------------------
// Their moves over a figure
// ---------------------------------------------------------------------------------------------

/// A figure as the renderer builds one (the synthetic skinned file the renderer's tests use),
/// stood at the origin facing +z.
fn figure(scene: &mut Scene) -> HumanGfx {
    let f = meshgen::parse_hwm_file(&meshgen::synthetic_hwm3());
    let hs = person_surf(&f.models, &f.bones, Mat::Solid, vec![]);
    build_human(scene, &hs, 1.0)
}

/// A node's transform in the world: every parent's, scale included.
fn world(scene: &Scene, h: H) -> Matrix4<f32> {
    let n = scene.get(h).unwrap();
    let m = Matrix4::new_translation(&n.pos) * n.rot.to_homogeneous() * Matrix4::new_nonuniform_scaling(&n.scale);
    n.parent.map_or(m, |p| world(scene, p) * m)
}

fn point(scene: &Scene, h: H, local: V3) -> V3 {
    (world(scene, h) * local.push(1.0)).xyz()
}

/// Shoulder and fist, left and right.
fn arms(scene: &Scene, g: &HumanGfx) -> ([V3; 2], [V3; 2]) {
    let sh = [0, 1].map(|s| point(scene, g.arm[s], V3::zeros()));
    let fist = [0, 1].map(|s| point(scene, g.fore[s], v3(0.0, -HAND, 0.0)));
    (sh, fist)
}

/// Ben's throw: wound up, both hands drawn back together low by his side; thrown, both arms
/// straight out in front at shoulder height.
///
/// FOUND (not fixed here): the doc of `pose_move` and of the egg say the ball is thrown with
/// "the heels of the hands together", but thrown, the hands are as far apart as his shoulders
/// (the arms' inward turn, `rot_z(±0.12)`, is about their own length once they are raised, so
/// it does nothing). This pins what it does now: fix the pose, then this line.
#[test]
fn the_throw_winds_up_low_and_goes_out_in_front() {
    let mut scene = Scene::new();
    let g = figure(&mut scene);
    pose_move(&mut scene, &g, Act::Throw(0.9), 0.0);
    let (sh, fist) = arms(&scene, &g);
    let apart = |p: [V3; 2]| (p[0] - p[1]).norm();
    assert!(fist.iter().zip(&sh).all(|(f, s)| f.y < s.y - 0.1), "wound up low: {fist:?}");
    assert!(apart(fist) < apart(sh) * 0.75, "hands drawn together: {} against shoulders {}", apart(fist), apart(sh));
    let g = figure(&mut scene);
    pose_move(&mut scene, &g, Act::Throw(1.0), 0.0);
    let (sh, fist) = arms(&scene, &g);
    for s in 0..2 {
        let out = fist[s] - sh[s];
        assert!(out.z > 0.8 * (ELBOW + HAND), "arm {s} straight out in front: {out:?}");
        assert!(out.y.abs() < 0.2, "at shoulder height: {out:?}");
    }
    // FOUND: the heels of the hands not together (see above): shoulder width apart
    assert!(apart(fist) > apart(sh) * 0.9, "the hands now {} apart, the shoulders {}", apart(fist), apart(sh));
}

/// The spin kick: the figure turned round by the move's angle, the left leg straight out to the
/// side at about hip height, the right standing.
#[test]
fn the_spin_kick_turns_him_round_on_one_leg() {
    let mut scene = Scene::new();
    for a in [0.7f32, 2.5, 5.0] {
        let g = figure(&mut scene);
        pose_move(&mut scene, &g, Act::Spin(a), 0.0);
        let r = scene.get(g.root).unwrap();
        assert!(r.rot.angle_to(&rot_y(a)) < 1e-4, "turned round {a}");
        let knee = [0, 1].map(|s| point(&scene, g.shin[s], V3::zeros()));
        assert!(knee[0].y > knee[1].y + 0.5 * KNEE, "the left leg up: {knee:?}");
        let hip = point(&scene, g.leg[0], V3::zeros());
        let side = rot_y(a) * V3::x();
        assert!((knee[0] - hip).dot(&side) > 0.8 * KNEE, "out to the side");
    }
}

/// The rising fist: the right fist up over his head, the left knee up.
///
/// (How far off the ground he goes is the known defect "the rising fist floats", left to be
/// fixed and so not pinned here.)
#[test]
fn the_rising_fist_goes_up_over_his_head() {
    let mut scene = Scene::new();
    let g = figure(&mut scene);
    pose_move(&mut scene, &g, Act::Rise(1.0), 0.0);
    let (_, fist) = arms(&scene, &g);
    let head = point(&scene, g.head.expect("a head"), V3::zeros());
    assert!(fist[1].y > head.y + 0.2, "the right fist over his head: {fist:?} {head:?}");
    assert!(fist[0].y < fist[1].y - 0.4, "the left lower");
    let knee = [0, 1].map(|s| point(&scene, g.shin[s], V3::zeros()));
    assert!(knee[0].y > knee[1].y + 0.4 * KNEE, "the left knee up: {knee:?}");
    // none of it at the start of the move (but the arm, held up from the first)
    let g = figure(&mut scene);
    let before = [0, 1].map(|s| point(&scene, g.shin[s], V3::zeros()));
    pose_move(&mut scene, &g, Act::Rise(0.0), 0.0);
    let knee = [0, 1].map(|s| point(&scene, g.shin[s], V3::zeros()));
    assert!((knee[0] - before[0]).norm() < 1e-4 && (knee[1] - before[1]).norm() < 1e-4, "his legs as they were");
}
