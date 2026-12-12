//! The arcade egg's things (`eggs/arcade.rs`; what to draw is `Show::arcade`, handed over by the
//! feature each frame):
//!
//! - the lightning: a jagged white-hot line down out of the sky to the ground by them, made
//!   afresh for each strike (its own seed), forking once, there for a third of a second in two
//!   flashes, with a hard white light at its foot and sparks thrown off the ground;
//! - the yard's light going on and off as the set piece begins;
//! - Ben's ball of light: a glowing ball, pale blue, with a trail of embers and its own light;
//! - their moves, over the figures as posed (after them, as the Genie's arms are: nothing of the
//!   fight's posing is changed): the ball wound up at his hip and thrown from both hands; the
//!   kick spun round on one foot with the other leg straight out; the fist up off the ground.
use super::*;
use crate::eggs::arcade::{Act, Show};
use crate::gfx::{Sprite, SpriteKind};

/// The bolt: white-blue, and how thick.
const BOLT: u32 = 0xe9f0ff;
const BOLT_R: f32 = 0.11;
/// How high the bolt comes from, metres.
const BOLT_UP: f32 = 46.0;
/// The ball: its colour and size.
const ORB: u32 = 0x9fe6ff;
const ORB_R: f32 = 0.24;
/// How far each arm is turned in, thrown, for the heels of the hands to meet (radians: about
/// half the shoulders' width over the arm's length).
const THROW_IN: f32 = 0.3;
/// How high the rising fist takes him off the ground at its top, metres: a jump, not a float.
const RISE_UP: f32 = 0.4;

#[derive(Default)]
pub(crate) struct ArcadeGfx {
    /// The bolt drawn, and which strike it was made for.
    bolt: Option<(H, u32)>,
    orb: Option<H>,
}

/// How bright the strike is `age` seconds after it came down: a flash, a flicker, a second flash
/// and its fading.
fn flash(age: f32) -> f32 {
    if age < 0.08 {
        1.0
    } else if age < 0.15 {
        0.25
    } else if age < 0.3 {
        0.9
    } else {
        (0.9 * (1.0 - (age - 0.3) / 0.5)).max(0.0)
    }
}

/// The bolt, its foot at the origin: a line down from `BOLT_UP` that jinks side to side as it
/// comes, by the strike's seed, with a fork off it part of the way down.
fn bolt_parts(seed: u32) -> Parts {
    let mut p = Parts::default();
    let r = |k: usize| (crate::math::hash(seed as i32, k as i32, 4471) % 1000) as f32 / 1000.0 - 0.5;
    let mut pts = vec![v3(0.0, 0.0, 0.0)];
    let n = 16;
    for i in 1..=n {
        let y = BOLT_UP * (i as f32 / n as f32).powf(1.2);
        let w = 0.6 + 2.2 * i as f32 / n as f32;
        pts.push(v3(r(i * 2) * w, y, r(i * 2 + 1) * w));
    }
    let fork = {
        let mut f = vec![pts[9]];
        for i in 1..=5 {
            let last = f[i - 1];
            f.push(last + v3(1.4 + r(100 + i) * 0.8, -2.2 - r(120 + i).abs() * 1.5, r(140 + i) * 1.2));
        }
        f
    };
    let g = p.lamp(BOLT);
    for (line, rad) in [(&pts, BOLT_R), (&fork, BOLT_R * 0.6)] {
        for w in line.windows(2) {
            let (a, b) = (w[0], w[1]);
            let d = b - a;
            let rot = UnitQuaternion::rotation_between(&V3::y(), &d).unwrap_or_else(UnitQuaternion::identity);
            g.prism(&(Matrix4::new_translation(&a) * rot.to_homogeneous()), rad, rad, d.norm(), 6, false);
        }
    }
    p
}

impl ArcadeGfx {
    /// The lightning, the yard's light, the ball, their moves (`render/eggs.rs`'s posing).
    pub(super) fn pose(&mut self, scene: &mut Scene, mats: &Mats, humans: &HashMap<u32, HumanGfx>, show: &Show, t: f32) {
        // the bolt
        match (show.bolt, self.bolt) {
            (Some((at, n, age)), had) => {
                let h = match had {
                    Some((h, m)) if m == n => h,
                    _ => {
                        if let Some((h, _)) = had {
                            scene.remove(h);
                        }
                        let h = parts_node(scene, mats, bolt_parts(n), false);
                        set(scene, h, v3(at[0], at[1], at[2]), UnitQuaternion::identity());
                        self.bolt = Some((h, n));
                        h
                    }
                };
                let k = flash(age);
                scene.node(h).set_visibility(k > 0.3);
                if k > 0.0 {
                    scene.lights.push(Light { kind: LightKind::Fire, pos: v3(at[0], at[1] + 5.0, at[2]), dir: v3(0.0, -1.0, 0.0), color: 0xdfe8ff, power: 30.0 * k });
                }
                if age < 0.35 {
                    for s in 0..10 {
                        let a = s as f32 * 2.39 + n as f32;
                        let up = 1.0 + (s % 3) as f32;
                        scene.sprites.push(Sprite {
                            kind: SpriteKind::Spark,
                            pos: v3(at[0] + a.cos() * age * 6.0, at[1] + 0.1 + age * up * 4.0, at[2] + a.sin() * age * 6.0),
                            axis: v3(a.cos(), up * 0.6, a.sin()) * 0.25,
                            size: 0.08,
                            rot: 0.0,
                            age: age / 0.35,
                            seed: s as f32 / 10.0,
                            color: [0.85, 0.92, 1.0, 1.0 - age / 0.35],
                            glow: [0.0; 4],
                        });
                    }
                }
            }
            (None, Some((h, _))) => {
                scene.remove(h);
                self.bolt = None;
            }
            (None, None) => {}
        }
        // the yard's light
        if let Some((at, lit)) = show.lamp {
            if lit > 0.0 {
                scene.lights.push(Light { kind: LightKind::Fire, pos: v3(at[0], at[1], at[2]), dir: v3(0.0, -1.0, 0.0), color: 0xffc98a, power: 1.6 * lit });
            }
        }
        // the ball of light
        match (show.ball, self.orb) {
            (Some(at), had) => {
                let h = *self.orb.get_or_insert_with(|| {
                    let mut p = Parts::default();
                    p.lamp(ORB).ball(V3::zeros(), v3(ORB_R, ORB_R, ORB_R), 12, 8, meshgen::pal_uv(ORB));
                    parts_node(scene, mats, p, false)
                });
                let _ = had;
                let pulse = 1.0 + 0.15 * (t * 31.0).sin();
                set(scene, h, v3(at[0], at[1], at[2]), rot_y(t * 9.0));
                scene.node(h).scale = v3(pulse, pulse, pulse);
                scene.lights.push(Light { kind: LightKind::Fire, pos: v3(at[0], at[1], at[2]), dir: v3(0.0, -1.0, 0.0), color: 0x8fd8ff, power: 2.5 });
                for s in 0..8 {
                    let f = (t * 3.0 + s as f32 / 8.0).fract();
                    let a = s as f32 * 2.1 + t * 12.0;
                    scene.sprites.push(Sprite {
                        kind: SpriteKind::Ember,
                        pos: v3(at[0] + a.cos() * 0.12 * f, at[1] + a.sin() * 0.12 * f, at[2]) - v3(0.0, 0.0, 0.0),
                        axis: V3::zeros(),
                        size: 0.18 * (1.0 - f) + 0.04,
                        rot: a,
                        age: f,
                        seed: s as f32 / 8.0,
                        color: [0.55, 0.88, 1.0, 1.0 - f],
                        glow: [0.0; 4],
                    });
                }
            }
            (None, Some(h)) => {
                scene.remove(h);
                self.orb = None;
            }
            (None, None) => {}
        }
        // their moves, over their figures
        for &(id, act) in &show.men {
            let Some(g) = humans.get(&id) else { continue };
            pose_move(scene, g, act, t);
        }
    }
}

/// One of their moves over his figure as posed.
fn pose_move(scene: &mut Scene, g: &HumanGfx, act: Act, _t: f32) {
    let put = |scene: &mut Scene, h: H, q: UnitQuaternion<f32>| {
        let n = scene.node(h);
        n.rot = q;
    };
    match act {
        Act::Throw(k) => {
            if k < 1.0 {
                // wound up: both hands drawn back together at his right hip, the ball between them
                let w = (k * 1.6).min(1.0);
                for s in 0..2 {
                    let sx = if s == 0 { 1.0 } else { -1.0 };
                    put(scene, g.arm[s], rot_z(-sx * 0.25 * w) * rot_x(0.55 * w));
                    put(scene, g.fore[s], rot_x(-1.7 * w));
                }
                let n = scene.node(g.root);
                n.rot *= rot_y(-0.5 * w);
            } else {
                // thrown: both arms straight out at him, the heels of the hands together (each
                // arm, raised, turned in about the upright: a turn about the way it points does
                // nothing)
                for s in 0..2 {
                    let sx = if s == 0 { 1.0 } else { -1.0 };
                    put(scene, g.arm[s], rot_y(-sx * THROW_IN) * rot_x(-1.5));
                    put(scene, g.fore[s], rot_x(-0.1));
                }
                let n = scene.node(g.root);
                n.rot *= rot_y(0.2);
            }
        }
        Act::Spin(a) => {
            // round on one foot, the other leg straight out, the arms out for balance
            {
                let n = scene.node(g.root);
                n.rot *= rot_y(a);
                n.pos.y += 0.12 * (a * 0.5).sin().abs();
            }
            put(scene, g.leg[0], rot_z(1.25) * rot_x(-0.25));
            put(scene, g.shin[0], rot_x(0.05));
            for s in 0..2 {
                let sx = if s == 0 { 1.0 } else { -1.0 };
                put(scene, g.arm[s], rot_z(sx * 1.2));
                put(scene, g.fore[s], rot_x(-0.3));
            }
        }
        Act::Rise(k) => {
            // an uppercut that takes him up off the ground and lets him down again (`k` rises and
            // falls with the move): a hop of no more than `RISE_UP`, the body turned into the
            // punch and leant back a little off it, his right fist up over his head, the left
            // knee driven up and the standing leg bent under him
            {
                let n = scene.node(g.root);
                n.pos.y += RISE_UP * k;
                n.rot *= rot_y(0.6 * k) * rot_x(-0.12 * k);
            }
            put(scene, g.arm[1], rot_z(-0.15) * rot_x(-2.9 * k.max(0.4)));
            put(scene, g.fore[1], rot_x(-0.25 * (1.0 - k) - 0.1));
            put(scene, g.arm[0], rot_x(-0.4));
            put(scene, g.fore[0], rot_x(-1.9));
            put(scene, g.leg[0], rot_x(-1.3 * k));
            put(scene, g.shin[0], rot_x(1.7 * k));
            put(scene, g.leg[1], rot_x(-0.25 * k));
            put(scene, g.shin[1], rot_x(0.55 * k));
        }
    }
    pose_helpers(scene, g);
}

#[cfg(test)]
mod tests;
