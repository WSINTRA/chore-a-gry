//! Scene nodes and animation for the Blender-built animals: the cob (standing, grazing, walk, trot
//! and canter), the sheep (grazing, looking up, walking, trotting off), the running dog and the
//! hare. Each is a set of rigid parts hinged at pivots.
use crate::footing::{self, Asker, Hint, Level};
use crate::gfx::Mats;
use crate::meshgen::{Model, Parts};
use crate::math::{V3, v3};
use crate::render::{blend, mesh_node, parts_surfaces, pivot, set, Surfs, H};
use crate::math::{rot_x, rot_y, rot_z, smooth, wrap_angle};
use crate::gfx::{Mat, Mesh, Scene};
use nalgebra::{Matrix4, UnitQuaternion};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

pub(crate) mod hooves;
pub(crate) mod tended;

pub(crate) type RigSurf = Vec<(String, Mesh, V3)>;

pub(crate) fn rig_surf(models: &[Model]) -> RigSurf {
    models.iter().map(|m| (m.name.clone(), m.geo.clone().build(), m.pivot)).collect()
}

/// A model in rigid parts: every part is a node positioned at its pivot under its parent.
pub(crate) struct Rig {
    pub(crate) root: H,
    pub(crate) parts: HashMap<String, H>,
}

impl Rig {
    /// A point of a part (in the part's own space) as it is drawn, in the world: through the
    /// parts it hangs from and the root. `None` for a part the model has not.
    pub(crate) fn point(&self, scene: &Scene, part: &str, local: V3) -> Option<V3> {
        let mut p = local;
        let mut name = Some(part);
        while let Some(n) = name {
            let node = scene.get(*self.parts.get(n)?)?;
            p = node.pos + node.rot * node.scale.component_mul(&p);
            name = quadruped_parent(n);
        }
        let r = scene.get(self.root)?;
        Some(r.pos + r.rot * r.scale.component_mul(&p))
    }

    /// The soles of a quadruped's four feet as drawn, in the world (near hind, near fore, off
    /// hind, off fore): `fore` and `hind` are the sole in the lower piece of a fore and of a
    /// hind leg (x ahead, y up).
    pub(crate) fn soles(&self, scene: &Scene, fore: (f32, f32), hind: (f32, f32)) -> Option<[V3; 4]> {
        let at = |part: &str, s: (f32, f32)| self.point(scene, part, v3(s.0, s.1, 0.0));
        Some([at("hl_l", hind)?, at("fl_l", fore)?, at("hr_l", hind)?, at("fr_l", fore)?])
    }

    pub fn turn(&self, scene: &mut Scene, name: &str, q: UnitQuaternion<f32>) {
        if let Some(h) = self.parts.get(name) {
            scene.node(*h).set_rotation(q);
        }
    }
}

/// Legs hang off the body in two pieces; the head hangs off the neck; ears off the head.
fn quadruped_parent(name: &str) -> Option<&'static str> {
    match name {
        "body" => None,
        "head" => Some("neck"),
        "ear_l" | "ear_r" | "horns" => Some("head"),
        n if n.ends_with("_l") && n.len() == 4 => Some(match &n[..2] {
            "fl" => "fl_u",
            "fr" => "fr_u",
            "hl" => "hl_u",
            _ => "hr_u",
        }),
        _ => Some("body"),
    }
}

pub(crate) fn build_rig(scene: &mut Scene, mat: &Mat, surf: &RigSurf, shadows: bool) -> Rig {
    build_rig_by(scene, |_| mat.clone(), surf, shadows)
}

/// `build_rig` with a material for each part, by its name.
pub(crate) fn build_rig_by(scene: &mut Scene, mat_of: impl Fn(&str) -> Mat, surf: &RigSurf, shadows: bool) -> Rig {
    let root = pivot(scene);
    let pivot_of = |name: &str| surf.iter().find(|s| s.0 == name).map_or(v3(0.0, 0.0, 0.0), |s| s.2);
    let mut parts: HashMap<String, H> = HashMap::new();
    for (name, s, _) in surf {
        let h = mesh_node(scene, vec![(s.clone(), mat_of(name))], shadows);
        parts.insert(name.clone(), h);
    }
    for (name, _, pv) in surf {
        let h = parts[name];
        match quadruped_parent(name) {
            Some(p) if parts.contains_key(p) => {
                scene.node(h).set_position(*pv - pivot_of(p));
                scene.link(h, parts[p]);
            }
            _ => {
                scene.node(h).set_position(*pv);
                scene.link(h, root);
            }
        }
    }
    Rig { root, parts }
}

/// Height of a hoof or paw above the model's ground for a two-piece leg: `py` is the height of the
/// top pivot, `knee` the offset from it to the middle joint and `foot` from there to the sole
/// (x forward, y up), `th` the swing of the upper piece and `fl` the bend of the lower against it.
/// Where a beast on four legs stands, and how it is turned: on what is drawn under its middle
/// (the road, a pavement, the grass: `footing`'s `Asker::Feet`, on the `level` it is on: a cob
/// in the shafts of a trap up on a bridge), pitched to the lie of it between its fore and hind
/// feet (`fore`, `hind` metres ahead of and behind its middle), so that on a hillside its
/// hooves are on the ground and not half under it at one end and in the air at the other (it
/// was stood level on the point under its middle).
pub(crate) fn stance(x: f32, z: f32, heading: f32, fore: f32, hind: f32, level: Level) -> (V3, UnitQuaternion<f32>) {
    let (sh, ch) = heading.sin_cos();
    let yf = footing::at(x + sh * fore, z + ch * fore, Asker::Feet, Hint::on(level)).y;
    let yh = footing::at(x - sh * hind, z - ch * hind, Asker::Feet, Hint::on(level)).y;
    let pitch = ((yf - yh) / (fore + hind)).atan();
    (v3(x, yh + (yf - yh) * hind / (fore + hind), z), rot_y(heading - PI / 2.0) * rot_z(pitch))
}

/// How far the cob's fore and hind hooves stand ahead of and behind its middle, and a ewe's.
const HORSE_FORE: f32 = 0.56;
const HORSE_HIND: f32 = 0.64;
const SHEEP_FORE: f32 = 0.32;
const SHEEP_HIND: f32 = 0.34;

fn foot_y(py: f32, knee: (f32, f32), foot: (f32, f32), th: f32, fl: f32) -> f32 {
    let (s1, c1) = th.sin_cos();
    let (s2, c2) = (th + fl).sin_cos();
    py + knee.0 * s1 + knee.1 * c1 + foot.0 * s2 + foot.1 * c2
}

// ---------------------------------------------------------------------------------------------
// The cob
// ---------------------------------------------------------------------------------------------

pub(crate) struct HorseGfx {
    pub(crate) rig: Rig,
    seed: f32,
    /// eased speed and gait (1 walk, 2 trot, 3 canter) so the legs never snap between paces
    sp: f32,
    gait: f32,
    pub(crate) scale: f32,
    /// the hooves that are down, where they came down (`hooves.rs`)
    pub(crate) hooves: hooves::Hooves,
    /// how far he is by, eased, and the turn of the head to him (`tended.rs`)
    tend: tended::Eased,
}

/// What a horse is doing this frame.
pub(crate) struct HorseAnim {
    pub(crate) x: f32,
    pub(crate) z: f32,
    /// on the ground, or up on a bridge's deck (in the shafts of a trap that is)
    pub(crate) level: Level,
    pub(crate) heading: f32,
    /// ground speed, m/s, and the stride count (`sim::horse_stride`)
    pub(crate) speed: f32,
    pub(crate) stride: f32,
    /// how far it goes in a stride at this speed, metres (`sim::horse_stride`: what `stride`
    /// is counted by)
    pub(crate) stride_m: f32,
    pub(crate) t: f32,
    /// in the shafts: head carried up, never grazing
    pub(crate) harness: bool,
    /// turning, radians a second (left positive): the neck bends into it
    pub(crate) turn: f32,
    /// STORY HOOK: at hay put down for it (`Horse::feed`): head down in it, pulling at it and
    /// chewing, now and then lifting its head to chew a mouthful
    pub(crate) feed: bool,
    /// How he carries himself, kept as he is (`cob::carriage`: his own cob only, -1 dull to 1
    /// well kept and trusting, 0 as every other horse): the neck carried higher and the ears
    /// forward the better he is kept, a little lower the worse
    pub(crate) kept: f32,
    /// held to a trot whatever the pace (a match's lengthened trot, `sim::trot_stride`): the
    /// legs never go into a canter
    pub(crate) trot: bool,
    /// His own cob while he sees to it (the rule `tended`, `tended.rs`): the head turned to
    /// him, a leg rested, a forefoot given to his hand, a drink from the bucket; `None` for
    /// every other horse
    pub(crate) tended: Option<tended::Tended>,
}

/// Points on the horse in world space that the reins run through.
#[derive(Clone)]
pub(crate) struct HorsePoints {
    pub(crate) bit: [V3; 2],
    pub(crate) terret: [V3; 2],
    /// the soles of the hooves: near hind, near fore, off hind, off fore
    pub(crate) hooves: [V3; 4],
}

/// Collar, hames and driving pad for a horse in the shafts, in the horse model's space.
pub(crate) fn harness_surfs(mats: &Mats) -> Surfs {
    use crate::meshgen::pal_uv;
    let mut p = Parts::default();
    let (leather, brass) = (pal_uv(0x17110c), pal_uv(0xb08a2e));
    // collar round the base of the neck, with brass hames
    let m = Matrix4::new_translation(&v3(0.635, 1.30, 0.0)) * rot_z(-0.74).to_homogeneous();
    p.solid.tube(&m, &[(-0.07, 0.32, 0.23, 0.0), (-0.04, 0.395, 0.295, 0.0), (0.0, 0.41, 0.305, 0.0), (0.02, 0.425, 0.315, 0.0), (0.04, 0.41, 0.305, 0.0), (0.07, 0.33, 0.24, 0.0)], 18, |s, _| Some(if s == 3 { brass } else { leather }), (None, None));
    // driving pad and girth behind the withers
    let m = Matrix4::new_translation(&v3(0.25, 1.135, 0.0)) * rot_z(-PI / 2.0).to_homogeneous();
    p.solid.tube(&m, &[(0.0, 0.39, 0.32, 0.0), (0.012, 0.432, 0.358, 0.0), (0.098, 0.432, 0.358, 0.0), (0.11, 0.39, 0.32, 0.0)], 18, |_, _| Some(leather), (None, None));
    // terrets on the pad and tugs down to the shafts
    for sz in [-1.0f32, 1.0] {
        p.col(0xb08a2e).cuboid(v3(0.30, 1.585, sz * 0.13), v3(0.03, 0.07, 0.03));
        p.col(0x17110c).cuboid(v3(0.30, 0.99, sz * 0.43), v3(0.07, 0.12, 0.2));
    }
    // breeching round the quarters and the strap over the loins that carries it
    let m = Matrix4::new_translation(&v3(-0.9, 1.02, 0.0)) * rot_z(-PI / 2.0).to_homogeneous();
    p.solid.tube(&m, &[(0.0, 0.02, 0.2, 0.0), (0.06, 0.05, 0.33, 0.0), (0.3, 0.05, 0.405, 0.0), (0.62, 0.05, 0.40, 0.0)], 14, |_, _| Some(leather), (None, None));
    parts_surfaces(mats, p)
}

/// A cob in one of the coats (`coats`), with its markings laid over the coat part by part.
pub(crate) fn build_horse(scene: &mut Scene, coat: u8, marks: crate::coats::Marks, surf: &RigSurf, scale: f32, seed: f32, harness: Option<&Surfs>) -> HorseGfx {
    let t = crate::tex::HORSE_COATS[crate::coats::clamp(coat as u32) as usize];
    let marks = marks.of(coat);
    let mat_of = |part: &str| match (marks.level(part) * 255.0).round() as u8 {
        0 => Mat::Tex(t),
        l => Mat::Marked(t, l),
    };
    let rig = build_rig_by(scene, mat_of, surf, true);
    scene.node(rig.root).set_scale(v3(scale, scale, scale));
    if let (Some(s), Some(body)) = (harness, rig.parts.get("body")) {
        let h = mesh_node(scene, s.clone(), true);
        scene.link(h, *body);
    }
    HorseGfx { rig, seed: seed.rem_euclid(26.0), sp: 0.0, gait: 1.0, scale, hooves: Default::default(), tend: Default::default() }
}

/// How much higher the neck is carried at the top of `HorseAnim::kept` (and lower at the
/// bottom), radians.
const KEPT_LIFT: f32 = 0.1;

const NECK_P: (f32, f32) = (0.70, 1.30);
const POLL_P: (f32, f32) = (1.18, 1.84);

/// Standing and grazing (head down, looking about, shifting a leg, swishing the tail, flicking
/// ears) blended by speed into a four-beat walk, a two-beat trot on diagonal pairs and a
/// three-beat canter, with the body riding on whichever hooves are down.
pub(crate) fn animate_horse(scene: &mut Scene, g: &mut HorseGfx, a: &HorseAnim, dt: f32) -> HorsePoints {
    let t = a.t + g.seed;
    g.sp += (a.speed - g.sp) * (dt * 8.0).min(1.0);
    let sp = g.sp;
    let gt = 1.0 + smooth(sp, 2.3, 3.4) + if a.trot { 0.0 } else { smooth(sp, 6.3, 7.6) };
    g.gait += (gt - g.gait) * (dt * 5.0).min(1.0);
    let (ww, wt, wc) = ((2.0 - g.gait).clamp(0.0, 1.0), 1.0 - (g.gait - 2.0).abs().min(1.0), (g.gait - 2.0).clamp(0.0, 1.0));
    let mv = smooth(sp, 0.1, 0.8);
    let mix = |w: f32, t: f32, c: f32| ww * w + wt * t + wc * c;
    let ph = a.stride.rem_euclid(1.0);

    // ---- standing: 0 = head down grazing, 1 = head up and alert
    let cyc = t % 26.0;
    let (up, graze) = if a.harness {
        (1.0, 0.0)
    } else if a.feed {
        // (a mouthful pulled, then the head half up to chew it, every eight seconds or so)
        let c = t % 8.3;
        let up = 0.32 * (smooth(c, 5.2, 5.8) - smooth(c, 7.4, 8.1));
        (up, 1.0 - up)
    } else {
        let up = smooth(cyc, 13.0, 14.6) - smooth(cyc, 20.0, 21.8);
        (up, 1.0 - up)
    };
    let reach = 0.06 * (t * 0.31).sin();
    let look = up * if a.harness { 0.22 * (t * 0.23).sin() + 0.1 * (t * 0.61).sin() } else { 0.5 * ((cyc - 14.0) * 0.8).sin() };
    // (kept well, the neck carried higher; dull, a little lower: `HorseAnim::kept`)
    let held = KEPT_LIFT * a.kept;
    let neck_idle = rot_y(look + graze * 0.12 * (t * 0.23).sin()) * rot_z(-1.72 * graze + 0.1 * up + reach * graze + held);
    let tear = graze * (0.07 * (t * 5.5).sin().max(0.0) + 0.04 * (t * 1.3).sin());
    // (chewing: the head working with the jaw)
    let chew = if a.feed { 0.035 * (t * 9.0).sin() * (0.4 + up * 2.0) } else { 0.0 };
    let head_idle = rot_y(look * 0.6) * rot_z(0.82 * graze - 0.12 * up + tear + chew);
    // a foreleg steps forward every so often while grazing; a hind leg rests when settled
    let step_i = ((t / 6.5) as i32).rem_euclid(2);
    let sph = (t % 6.5) / 1.1;
    let step = if sph < 1.0 { (sph * PI).sin() * graze } else { 0.0 };
    let rest = smooth(cyc, 3.0, 4.5) - smooth(cyc, 10.5, 12.0);
    let still = 1.0 - mv;
    // (seen to by him: the near hind rested while he is by, `tended.rs`)
    let by = tended::by(&mut g.tend, a.tended.as_ref(), dt);
    let rested = by * a.tended.map_or(0.0, |t| t.rest);

    // ---- going: touchdown times of the near hind, near fore, off hind, off fore within a stride
    let td = [0.0, mix(0.25, 0.5, 0.22), mix(0.5, 0.5, 0.22), mix(0.75, 1.0, 0.45)];
    let duty = mix(0.62, 0.44, 0.34);
    let flex = mix(0.6, 1.05, 1.2) * mv;
    let knee_up = mix(0.06, 0.3, 0.24) * mv;
    // standing habits: a foreleg stepped forward, a hind leg rested
    let habit: [(f32, f32); 4] = std::array::from_fn(|i| match i {
        1 | 3 => {
            let k = if (i == 1) == (step_i == 0) { step } else { 0.0 } * still;
            (0.32 * k, -0.75 * k)
        }
        2 if rested > 0.0 => {
            let k = rest * still * graze * (1.0 - rested);
            (0.16 * k, -0.42 * k)
        }
        2 => (0.16 * rest * still * graze, -0.42 * rest * still * graze),
        0 if rested > 0.0 => (0.16 * rested * still, -0.42 * rested * still),
        _ => (0.0, 0.0),
    });
    // (lifted through the moment of suspension at the canter)
    let air = (((ph - 0.80) / 0.2).clamp(0.0, 1.0) * PI).sin();
    let lift = wc * mv * 0.05 * air;
    let rock = wc * mv * 0.055 * (TAU * (ph - 0.12)).sin();
    let body_q = if rested > 0.0 { rot_z(rock) * rot_x(-0.03 * rest * still * graze * (1.0 - rested) + 0.03 * rested * still) } else { rot_z(rock) * rot_x(-0.03 * rest * still * graze) };
    let s = g.scale;
    let (base, root_q) = stance(a.x, a.z, a.heading, HORSE_FORE * s, HORSE_HIND * s, a.level);
    let (mut pose, at, body_q) = if crate::compare::on(crate::compare::Rule::Plant) {
        // hooves planted (`hooves.rs`): a hoof down stays where it came down
        let stride = hooves::Stride { ph, td, duty, mv, flex, knee_up, reach: mix(0.36, 0.30, 0.30), slide: mix(0.12, 0.11, 0.12), len: a.stride_m / s, body: body_q, lift, habit, dt, level: a.level };
        hooves::plant(&mut g.hooves, &stride, (base, root_q, s))
    } else {
        // as before there was any planting: the legs swung by the stride alone
        let amp = mix(0.36, 0.48, 0.58) * mv;
        let slide = mix(0.06, 0.09, 0.10) * mv;
        let mut low = f32::MAX;
        let pose: [hooves::LegPose; 4] = std::array::from_fn(|i| {
            let leg = &hooves::LEGS[i];
            let f = (ph - td[i]).rem_euclid(1.0);
            let (mut th, mut fl, sx);
            if f < duty {
                // on the ground: the hoof stays put and the body passes over it
                let u = f / duty;
                th = amp * (1.0 - 2.0 * u);
                fl = if leg.fore { 0.0 } else { -0.05 * mv * (u * PI).sin() };
                sx = slide * (1.0 - 2.0 * u);
            } else {
                // in the air: folds up as it leaves the ground and reaches forward to land
                let s = (f - duty) / (1.0 - duty);
                let e = s * s * (3.0 - 2.0 * s);
                th = -amp + 2.0 * amp * e;
                fl = -flex * (s.powf(0.72) * PI).sin();
                if leg.fore {
                    th += knee_up * (s * PI).sin();
                } else {
                    th += 0.12 * mv * (s * PI).sin();
                    fl *= 0.8;
                }
                sx = -slide + 2.0 * slide * e;
            }
            let p = hooves::LegPose::of(leg, th + habit[i].0, fl + habit[i].1, (sx, 0.0), 0.0);
            low = low.min(p.sole.y);
            p
        });
        // the body rides on the lowest hoof (not all the way: a little give in the pasterns)
        (pose, v3(0.0, -low.min(0.05) * 0.7 + lift, 0.0), body_q)
    };
    // (the near forefoot up in his hand)
    if let Some((hoof, w)) = a.tended.and_then(|t| t.hoof) {
        let i = tended::NEAR_FORE;
        pose[i] = tended::lift(&hooves::LEGS[i], pose[i], tended::to_body(hoof, (base, root_q, s), at, body_q), w);
    }
    let breath = 1.0 + 0.01 * (t * 1.7).sin() * still;
    if let Some(h) = g.rig.parts.get("body") {
        scene.node(*h).set_position(at).set_rotation(body_q).set_scale(v3(1.0, breath, breath));
    }
    for (leg, p) in hooves::LEGS.iter().zip(&pose) {
        if let Some(h) = g.rig.parts.get(&format!("{}_u", leg.name)) {
            scene.node(*h).set_position(p.at).set_rotation(p.turn);
        }
        g.rig.turn(scene, &format!("{}_l", leg.name), rot_z(p.bend));
    }

    // ---- neck and head: nods at the walk (twice a stride), steady at the trot, rocks at the canter
    let nod = ww * 0.075 * (2.0 * TAU * ph + 0.8).sin() + wt * 0.02 * (2.0 * TAU * ph).sin() + wc * 0.10 * (TAU * (ph - 0.1)).sin();
    let carriage = if a.harness { 0.10 } else { -0.12 } + wt * 0.06 - wc * 0.12;
    let bend = (a.turn * 0.45).clamp(-0.4, 0.4);
    let neck_go = rot_y(bend) * rot_z(carriage + nod + held);
    let head_go = rot_y(bend * 0.6) * rot_z(-0.1 - nod * 0.7 - if a.harness { 0.16 } else { 0.0 });
    let qn = blend(neck_idle, neck_go, mv);
    let qh = blend(head_idle, head_go, mv);
    // (turned to him, down in his bucket: `tended.rs`)
    let (qn, qh) = match &a.tended {
        Some(tt) => tended::neck(&mut g.tend, tt, by, held, still, t, |w| tended::to_body(w, (base, root_q, s), at, body_q), (qn, qh), dt),
        None => (qn, qh),
    };
    g.rig.turn(scene, "neck", qn);
    g.rig.turn(scene, "head", qh);
    // ears: pricked when alert, the odd flick, laid back a little at the canter
    let flick = |p: f32| ((t * 0.9 + p).sin().max(0.0)).powi(12);
    // (and pricked further forward the better he is kept and the more he trusts: `kept`)
    let back = -0.35 * wc * mv - 0.2 * a.kept.clamp(0.0, 1.0) - if by > 0.0 { 0.15 * by * still } else { 0.0 };
    g.rig.turn(scene, "ear_l", rot_z(-0.25 * up * still + 0.5 * flick(0.0) + back) * rot_x(-0.2 * graze * still));
    g.rig.turn(scene, "ear_r", rot_z(-0.25 * up * still + 0.5 * flick(2.1) + back) * rot_x(0.2 * graze * still));
    // tail: lazy swishes standing; carried and streaming behind when going
    let burst = 0.25 + 0.75 * (t * 0.37).sin().max(0.0).powi(4);
    let tail_idle = if by > 0.0 {
        // (by him: quieter, and a swish now and then)
        rot_x(0.42 * (t * 2.6).sin() * burst * (1.0 - 0.6 * by) + by * tended::swish(t)) * rot_z(0.06 * (t * 1.9).sin() * burst)
    } else {
        rot_x(0.42 * (t * 2.6).sin() * burst) * rot_z(0.06 * (t * 1.9).sin() * burst)
    };
    let tail_go = rot_x(mix(0.10, 0.16, 0.12) * (2.0 * TAU * ph).sin()) * rot_z(-mix(0.06, 0.3, 0.55) + 0.06 * (TAU * ph).sin());
    g.rig.turn(scene, "tail", blend(tail_idle, tail_go, mv));

    set(scene, g.rig.root, base, root_q);
    // where the bit rings and the pad terrets are, for the reins
    let world = |p: V3| base + root_q * ((at + body_q * p) * s);
    let neck_p = v3(NECK_P.0, NECK_P.1, 0.0);
    let to_poll = v3(POLL_P.0 - NECK_P.0, POLL_P.1 - NECK_P.1, 0.0);
    let bit = |sz: f32| world(neck_p + qn * (to_poll + qh * v3(0.38, -0.27, sz * 0.085)));
    // and the soles of the hooves
    let hooves = pose.map(|p| world(p.sole));
    HorsePoints { bit: [bit(-1.0), bit(1.0)], terret: [world(v3(0.30, 1.63, -0.13)), world(v3(0.30, 1.63, 0.13))], hooves }
}

// ---------------------------------------------------------------------------------------------
// The sheep
// ---------------------------------------------------------------------------------------------

/// Where the sheep's neck hinges and how she holds it and her head grazing: the neck swung right
/// down, the head turned up on it so the nose is at the grass (assets/sheep.py).
const SHEEP_GRAZE: (f32, f32) = (-1.45, 0.36);

/// A sheep's nodes: for further off the whole sheep as one mesh standing or grazing (a flock in
/// the distance is many sheep, and one node each is all it needs), and her rig for near by, made
/// the first time she is.
pub(crate) struct SheepGfx {
    pub(crate) rig: Option<Rig>,
    pub(crate) far: [H; 2],
    mat: Mat,
    horns: bool,
    seed: f32,
    /// eased speed, and how far her head is down grazing (0..1)
    sp: f32,
    graze: f32,
    pub(crate) scale: f32,
}

/// The whole sheep as single meshes, posed: standing and grazing, without and with the horns.
pub(crate) struct SheepWhole {
    pub(crate) mesh: [[crate::gfx::Mesh; 2]; 2],
}

/// The parts of a rig put together in one mesh, each part turned by `pose` about its pivot (and
/// its children with it), leaving out the parts `skip` names.
fn whole(models: &[Model], pose: &dyn Fn(&str) -> UnitQuaternion<f32>, skip: &[&str]) -> crate::gfx::Mesh {
    whole_at(models, pose, skip, Matrix4::identity())
}

/// `whole`, the root part (and so everything) moved by `root` first.
fn whole_at(models: &[Model], pose: &dyn Fn(&str) -> UnitQuaternion<f32>, skip: &[&str], root: Matrix4<f32>) -> crate::gfx::Mesh {
    let pivot_of = |name: &str| models.iter().find(|m| m.name == name).map_or(v3(0.0, 0.0, 0.0), |m| m.pivot);
    fn at(models: &[Model], name: &str, pose: &dyn Fn(&str) -> UnitQuaternion<f32>, pivot_of: &dyn Fn(&str) -> V3, root: &Matrix4<f32>) -> Matrix4<f32> {
        let here = pivot_of(name);
        let (up, from) = match quadruped_parent(name) {
            Some(p) if models.iter().any(|m| m.name == p) => (at(models, p, pose, pivot_of, root), pivot_of(p)),
            _ => (*root, v3(0.0, 0.0, 0.0)),
        };
        up * Matrix4::new_translation(&(here - from)) * pose(name).to_homogeneous()
    }
    let mut g = crate::meshgen::Geo::default();
    for m in models.iter().filter(|m| !skip.contains(&m.name.as_str())) {
        let t = at(models, &m.name, pose, &pivot_of, &root);
        let b = g.v.len() as u32;
        for v in &m.geo.v {
            let mut v = *v;
            v.position = t.transform_point(&nalgebra::Point3::from(v.position)).coords;
            v.normal = t.transform_vector(&v.normal).normalize();
            let tg = t.transform_vector(&v.tangent.xyz());
            v.tangent = nalgebra::Vector4::new(tg.x, tg.y, tg.z, v.tangent.w);
            g.v.push(v);
        }
        for tri in &m.geo.t {
            g.t.push(crate::meshgen::TriangleDefinition([tri.0[0] + b, tri.0[1] + b, tri.0[2] + b]));
        }
    }
    g.build()
}

pub(crate) fn sheep_whole(models: &[Model]) -> SheepWhole {
    let stand = |_: &str| UnitQuaternion::identity();
    let graze = |n: &str| match n {
        "neck" => rot_z(SHEEP_GRAZE.0),
        "head" => rot_z(SHEEP_GRAZE.1),
        _ => UnitQuaternion::identity(),
    };
    let m = |pose: &dyn Fn(&str) -> UnitQuaternion<f32>, horns: bool| {
        let skip: &[&str] = if horns { &[] } else { &["horns"] };
        whole(models, pose, skip)
    };
    SheepWhole { mesh: [[m(&stand, false), m(&stand, true)], [m(&graze, false), m(&graze, true)]] }
}

/// A sheep's nodes; `horns` for a Swaledale.
pub(crate) fn build_sheep(scene: &mut Scene, mat: &Mat, whole: &SheepWhole, horns: bool, scale: f32, seed: f32) -> SheepGfx {
    let far = [0, 1].map(|k| mesh_node(scene, vec![(whole.mesh[k][horns as usize].clone(), mat.clone())], true));
    SheepGfx { rig: None, far, mat: mat.clone(), horns, seed: seed.rem_euclid(40.0), sp: 0.0, graze: 1.0, scale }
}

/// What a sheep is doing this frame.
pub(crate) struct SheepAnim {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) heading: f32,
    pub(crate) speed: f32,
    pub(crate) stride: f32,
    /// head up, watching: the bearing (world) of whatever she is looking at
    pub(crate) watch: Option<f32>,
    pub(crate) t: f32,
    /// near enough to be posed part by part; otherwise the one-mesh sheep
    pub(crate) near: bool,
}

/// Grazing (head down, cropping, now and then lifting her head to look about and chew), looking
/// up at whoever comes near, an ear flicked at the flies, a walk on lateral pairs that becomes a
/// trot when she hurries, the tail swung as she goes. The legs are one piece each: a leg off the
/// ground is drawn up a little shorter, so the hoof clears the grass.
pub(crate) fn animate_sheep(scene: &mut Scene, g: &mut SheepGfx, surf: &RigSurf, a: &SheepAnim, dt: f32) {
    let t = a.t + g.seed;
    g.sp += (a.speed - g.sp) * (dt * 6.0).min(1.0);
    let sp = g.sp;
    let mv = smooth(sp, 0.06, 0.35);
    let trot = smooth(sp, 1.1, 1.9);
    // grazing, or head up: looking about every so often, and whenever somebody is near
    let cyc = t % 19.0;
    let look_about = smooth(cyc, 12.0, 12.8) - smooth(cyc, 15.5, 16.4);
    let up = if a.watch.is_some() { 1.0 } else { look_about };
    let want = (1.0 - up) * (1.0 - mv);
    g.graze += (want - g.graze) * (dt * 2.5).min(1.0);
    let gz = g.graze;
    let (base, root_q) = stance(a.x, a.z, a.heading, SHEEP_FORE * g.scale, SHEEP_HIND * g.scale, Level::Ground);
    // far off: the one mesh, standing or grazing, whichever she is nearer
    let far = !a.near;
    if let Some(r) = &g.rig {
        scene.node(r.root).set_visibility(!far);
    }
    let pick = (gz > 0.5) as usize;
    for (k, h) in g.far.iter().enumerate() {
        scene.node(*h).set_visibility(far && k == pick);
    }
    if far {
        let h = g.far[pick];
        set(scene, h, base, root_q);
        scene.node(h).set_scale(v3(g.scale, g.scale, g.scale));
        return;
    }
    if g.rig.is_none() {
        let rig = build_rig(scene, &g.mat, surf, true);
        if let Some(h) = rig.parts.get("horns") {
            scene.node(*h).set_visibility(g.horns);
        }
        g.rig = Some(rig);
    }
    let rig = g.rig.as_ref().unwrap();
    set(scene, rig.root, base, root_q);
    scene.node(rig.root).set_scale(v3(g.scale, g.scale, g.scale));

    // ---- legs: lateral walk (near hind, near fore, off hind, off fore), diagonal trot
    let ph = a.stride.rem_euclid(1.0);
    let td_walk = [0.0, 0.25, 0.5, 0.75];
    let td_trot = [0.0, 0.5, 0.5, 0.0];
    let duty = 0.62 - 0.17 * trot;
    let amp = (0.30 + 0.12 * trot) * mv;
    let legs = [("hl", false), ("fl", true), ("hr", false), ("fr", true)];
    for (i, (name, fore)) in legs.iter().enumerate() {
        let td = td_walk[i] * (1.0 - trot) + td_trot[i] * trot;
        let f = (ph - td).rem_euclid(1.0);
        let (th, lift) = if f < duty {
            let u = f / duty;
            (amp * (1.0 - 2.0 * u), 0.0)
        } else {
            let s = (f - duty) / (1.0 - duty);
            let e = s * s * (3.0 - 2.0 * s);
            (-amp + 2.0 * amp * e, (s * PI).sin() * mv)
        };
        // grazing, the forelegs stand a little forward under the lowered neck
        let th = th + if *fore { 0.08 * gz * (1.0 - mv) } else { 0.0 };
        if let Some(h) = rig.parts.get(*name) {
            scene.node(*h).set_rotation(rot_z(th)).set_scale(v3(1.0, 1.0 - 0.13 * lift, 1.0));
        }
    }
    // ---- body: a little bob at each footfall, a breath standing
    let bob = mv * (0.008 + 0.014 * trot) * (4.0 * PI * ph).cos();
    let breath = 1.0 + 0.012 * (t * 1.9).sin() * (1.0 - mv);
    if let Some(h) = rig.parts.get("body") {
        scene.node(*h).set_position(v3(0.0, bob - 0.01 * gz, 0.0)).set_rotation(rot_z(-0.03 * gz)).set_scale(v3(1.0, breath, breath));
    }
    // ---- neck and head
    let crop = gz * (0.06 * (t * 4.3).sin().max(0.0) + 0.03 * (t * 1.1).sin());
    let side = gz * 0.15 * (t * 0.21).sin();
    let look = a.watch.map_or(0.45 * ((cyc - 12.0) * 0.9).sin() * look_about, |b| wrap_angle(b - a.heading).clamp(-0.9, 0.9) * 0.7);
    let chew = (1.0 - gz) * (1.0 - mv) * 0.02 * (t * 7.0).sin();
    let nod = mv * (0.05 + 0.03 * trot) * (4.0 * PI * ph + 0.6).sin();
    let neck_graze = rot_y(side) * rot_z(SHEEP_GRAZE.0 + crop);
    let neck_up = rot_y(look * 0.6) * rot_z(0.08 * up + chew);
    let neck_walk = rot_z(-0.32 - 0.1 * trot + nod);
    let qn = blend(blend(neck_up, neck_graze, gz), neck_walk, mv * (1.0 - up * 0.6));
    let qh = blend(blend(rot_y(look * 0.4) * rot_z(-0.05 * up), rot_z(SHEEP_GRAZE.1 - crop * 0.5), gz), rot_z(-0.08 - nod * 0.5), mv);
    rig.turn(scene, "neck", qn);
    rig.turn(scene, "head", qh);
    // ---- ears: out to the side, pricked forward watching, flicked at the flies now and then
    let flick = |p: f32| ((t * 0.83 + p).sin().max(0.0)).powi(20);
    rig.turn(scene, "ear_l", rot_x(-0.5 * flick(0.0) + 0.15 * up) * rot_y(0.3 * up));
    rig.turn(scene, "ear_r", rot_x(0.5 * flick(1.9) - 0.15 * up) * rot_y(0.3 * up));
    // ---- tail: still standing, flicked now and then, swung walking
    let swish = (t * 0.6).sin().max(0.0).powi(8);
    rig.turn(scene, "tail", rot_x(0.35 * swish * (t * 9.0).sin() + mv * 0.12 * (2.0 * PI * ph).sin()) * rot_z(0.15 * trot));
}

// ---------------------------------------------------------------------------------------------
// The running dog and the hare
// ---------------------------------------------------------------------------------------------

/// What the dog is at.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum DogMood {
    /// standing on the slip
    Held,
    /// held, with a hare in view: leaning into the collar
    Straining,
    /// nose down at the hedge
    Casting,
    /// free: trot or gallop by speed
    Loose,
}

/// Double-suspension gallop: the hind legs come forward together under the body while the fore
/// legs are back (all four gathered and off the ground), then fling back as the fore legs reach
/// (stretched out and off the ground again). Slower than that it trots on diagonals.
/// A running dog's legs at a place in its stride and a speed: each leg's (upper, lower) swing
/// (near fore, off fore, near hind, off hind), and how far the lowest foot is off the ground.
struct DogLegs {
    legs: [(f32, f32); 4],
    low: f32,
    ph: f32,
    gal: f32,
    trot: f32,
    still: f32,
}

fn dog_legs(speed: f32, stride: f32, mood: DogMood) -> DogLegs {
    let ph = stride.rem_euclid(1.0) * TAU;
    let gal = smooth(speed, 5.0, 9.0);
    let trot = smooth(speed, 0.3, 1.5) * (1.0 - gal);
    let still = 1.0 - smooth(speed, 0.2, 1.0);
    let mut low = f32::MAX;
    let mut legs = [(0.0f32, 0.0f32); 4];
    // near fore, off fore, near hind, off hind
    for (i, (fore, lead)) in [(true, 0.0f32), (true, 0.45), (false, 0.0), (false, 0.4)].iter().enumerate() {
        // gallop: fore and hind pairs half a stride apart, the legs of a pair a touch out of step
        let p = ph + lead - if *fore { PI } else { 0.0 };
        let (gth, gfl) = if *fore { (-0.05 + 0.95 * p.sin(), -1.15 * p.cos().max(0.0)) } else { (0.2 + 0.9 * p.sin(), -0.95 * p.cos().max(0.0) - 0.25 * (-p.sin()).max(0.0)) };
        // trot: diagonal pairs
        let q = ph + if (i == 0) || (i == 3) { 0.0 } else { PI };
        let (tth, tfl) = (0.42 * q.sin(), -0.7 * q.cos().max(0.0));
        let lean = if mood == DogMood::Straining && !*fore { -0.22 * still } else { 0.0 };
        let (th, fl) = (gal * gth + trot * tth + lean, gal * gfl + trot * tfl);
        legs[i] = (th, fl);
        let y = if *fore { foot_y(0.52, (0.0, -0.25), (0.045, -0.262), th, fl) } else { foot_y(0.60, (-0.10, -0.35), (0.075, -0.24), th, fl) };
        low = low.min(y);
    }
    DogLegs { legs, low, ph, gal, trot, still }
}

pub(crate) fn animate_dog(scene: &mut Scene, rig: &Rig, x: f32, z: f32, heading: f32, speed: f32, stride: f32, mood: DogMood, t: f32) {
    let DogLegs { legs, low, ph, gal, trot, still } = dog_legs(speed, stride, mood);
    let dy = -low.min(0.12) * (1.0 - 0.45 * gal) + gal * 0.03;
    // the back cannot bend, so the whole dog pitches: nose down as the forelegs reach and land
    let strain = if mood == DogMood::Straining { 1.0 } else { 0.0 } * still;
    let pitch = gal * 0.13 * (ph + 0.5).cos() + strain * 0.10 - if mood == DogMood::Casting { 0.12 * still } else { 0.0 };
    let root_q = rot_y(heading - PI / 2.0);
    // (on what is laid where it is: a pavement, the road)
    set(scene, rig.root, v3(x, footing::at(x, z, Asker::Feet, Hint::NONE).y, z), root_q);
    if let Some(h) = rig.parts.get("body") {
        // pitch about the middle of the dog, not its feet
        let c = v3(0.0, 0.62, 0.0);
        let q = rot_z(pitch);
        scene.node(*h).set_position(v3(0.0, dy, 0.0) + c - q * c).set_rotation(q);
    }
    for (i, name) in ["fl", "fr", "hl", "hr"].iter().enumerate() {
        rig.turn(scene, &format!("{name}_u"), rot_z(legs[i].0));
        rig.turn(scene, &format!("{name}_l"), rot_z(legs[i].1));
    }
    // neck out and low at the gallop, up and watching on the slip, down when casting about
    let cast = if mood == DogMood::Casting { still } else { 0.0 };
    let wag = (t * 9.0).sin();
    let neck = -0.55 * gal - 0.15 * trot + 0.12 * still * (1.0 - cast) + strain * -0.25 - 1.15 * cast + 0.05 * cast * (t * 3.0).sin();
    rig.turn(scene, "neck", rot_y(cast * 0.5 * (t * 1.3).sin()) * rot_z(neck - pitch * 0.5));
    rig.turn(scene, "head", rot_z(0.32 * gal + 0.1 * trot + 0.35 * cast - 0.05 * strain));
    // tail: a rudder at the gallop, wagging when held or back with the men
    let tail = rot_y((0.5 * strain + 0.35 * cast) * wag + 0.08 * gal * ph.sin()) * rot_z(-0.75 * gal - 0.25 * trot + 0.15 * still);
    rig.turn(scene, "tail", tail);
}

/// The sole in the lower piece of a dog's fore and hind leg, and of a cob's (`Rig::soles`).
pub(crate) const DOG_SOLES: ((f32, f32), (f32, f32)) = ((0.045, -0.262), (0.075, -0.24));
pub(crate) const HORSE_SOLES: ((f32, f32), (f32, f32)) = ((0.035, -0.50), (0.085, -0.55));

/// A bounding run: the long hind legs drive and tuck, the body rocks, ears laid back.
pub(crate) fn animate_hare(scene: &mut Scene, rig: &Rig, x: f32, z: f32, heading: f32, speed: f32, stride: f32, scale: f32) {
    let ph = stride.rem_euclid(1.0) * TAU;
    let go = smooth(speed, 0.5, 4.0);
    let hop = go * (0.03 + 0.10 * ph.sin().abs());
    let root_q = rot_y(heading - PI / 2.0);
    set(scene, rig.root, v3(x, footing::at(x, z, Asker::Feet, Hint::NONE).y, z), root_q);
    scene.node(rig.root).set_scale(v3(scale, scale, scale));
    if let Some(h) = rig.parts.get("body") {
        let c = v3(0.0, 0.15, 0.0);
        let q = rot_z(go * 0.26 * (ph + 0.4).cos());
        scene.node(*h).set_position(v3(0.0, hop, 0.0) + c - q * c).set_rotation(q);
    }
    for name in ["hl", "hr"] {
        rig.turn(scene, name, rot_z(go * (0.25 + 1.0 * ph.sin())));
    }
    for name in ["fl", "fr"] {
        rig.turn(scene, name, rot_z(go * (-0.1 - 0.8 * ph.sin())));
    }
    rig.turn(scene, "head", rot_z(-0.28 * go - go * 0.2 * (ph + 0.4).cos()));
}

// ---------------------------------------------------------------------------------------------
// The stray dogs (`strays.rs`): the running dog's mesh in other coats
// ---------------------------------------------------------------------------------------------

/// What a stray is doing, for its pose.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum StrayPose {
    /// standing, trotting, running: by its speed
    Go,
    /// nose down
    Sniff,
    Sit,
    /// sat, a hind foot going at an ear
    Scratch,
    /// sat up watching
    Alert,
    /// flat out on its side
    Lie,
    Bark,
}

/// Where the hip and the middle of the trunk are (assets/hound.py), for sitting and lying.
const DOG_HIP: (f32, f32) = (-0.33, 0.60);
const DOG_MID: f32 = 0.62;
/// Sat: the trunk pitched up this much about the hip, the hip this high; the legs (upper, lower).
const SIT_PITCH: f32 = 0.62;
const SIT_HIP: f32 = 0.20;
const SIT_FORE: (f32, f32) = (-0.62, 0.0);
const SIT_HIND: (f32, f32) = (-1.32, 2.06);
/// Lying on its side: rolled this far, the middle of the trunk this high; the legs out loose.
const LIE_ROLL: f32 = 1.2;
const LIE_MID: f32 = 0.17;
const LIE_FORE: (f32, f32) = (0.45, -0.25);
const LIE_HIND: (f32, f32) = (0.3, -0.15);

/// A stray's neck (evenly) and head (x along the muzzle, y up, z across) against the running
/// dog's, near by (`animate_stray`).
const STRAY_NECK: f32 = 0.78;
const STRAY_HEAD: [f32; 3] = [0.62, 1.3, 1.3];

/// A stray's nodes: far off one mesh standing, mid-stride or lying (`DogWhole`), and the rig for
/// near by, made the first time it is.
pub(crate) struct StrayGfx {
    pub(crate) rig: Option<Rig>,
    pub(crate) far: [H; 3],
    mat: Mat,
    scale: V3,
    seed: f32,
    sp: f32,
    /// eased weights: sat, lying, sniffing, scratching, barking
    w: [f32; 5],
}

/// The whole dog as single meshes: standing, at the trot with a diagonal pair forward, and
/// lying on its side.
pub(crate) struct DogWhole {
    pub(crate) mesh: [Mesh; 3],
}

fn leg_pose(name: &str, legs: &[(f32, f32); 4]) -> Option<UnitQuaternion<f32>> {
    let i = ["fl", "fr", "hl", "hr"].iter().position(|l| name.starts_with(l))?;
    Some(rot_z(if name.ends_with("_u") { legs[i].0 } else { legs[i].1 }))
}

pub(crate) fn dog_whole(models: &[Model]) -> DogWhole {
    let stand = whole(models, &|_| UnitQuaternion::identity(), &[]);
    let trot = dog_legs(2.0, 0.25, DogMood::Loose).legs;
    let stride = whole(models, &|n| leg_pose(n, &trot).unwrap_or_else(|| if n == "tail" { rot_z(-0.25) } else { UnitQuaternion::identity() }), &[]);
    let lie_legs = [LIE_FORE, LIE_FORE, LIE_HIND, LIE_HIND];
    let root = Matrix4::new_translation(&v3(0.0, LIE_MID, 0.0)) * rot_x(LIE_ROLL).to_homogeneous() * Matrix4::new_translation(&v3(0.0, -DOG_MID, 0.0));
    let lie = whole_at(models, &|n| leg_pose(n, &lie_legs).unwrap_or_else(|| if n == "tail" { rot_z(-0.6) } else { UnitQuaternion::identity() }), &[], root);
    DogWhole { mesh: [stand, stride, lie] }
}

/// A stray's nodes; `scale` (x along it, y up, z across) makes the terrier short and stocky.
pub(crate) fn build_stray(scene: &mut Scene, mat: &Mat, whole: &DogWhole, scale: V3, seed: f32) -> StrayGfx {
    let far = [0, 1, 2].map(|k| mesh_node(scene, vec![(whole.mesh[k].clone(), mat.clone())], true));
    StrayGfx { rig: None, far, mat: mat.clone(), scale, seed: seed.rem_euclid(40.0), sp: 0.0, w: [0.0; 5] }
}

/// What a stray is doing this frame.
pub(crate) struct StrayAnim {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) heading: f32,
    pub(crate) speed: f32,
    pub(crate) stride: f32,
    pub(crate) pose: StrayPose,
    /// the bearing (world) of what it is looking at
    pub(crate) look: Option<f32>,
    /// seconds since it last barked
    pub(crate) since_bark: f32,
    pub(crate) t: f32,
    /// near enough to be posed part by part
    pub(crate) near: bool,
}

/// Trotting on diagonals (galloping when it runs), sniffing with its nose down and its head
/// swinging, sitting on its haunches, scratching an ear with a hind foot, flat out on its side
/// in the sun, barking with its head up and its tail stiff, head turned to what it watches.
pub(crate) fn animate_stray(scene: &mut Scene, g: &mut StrayGfx, surf: &RigSurf, a: &StrayAnim, dt: f32) {
    let t = a.t + g.seed;
    g.sp += (a.speed - g.sp) * (dt * 8.0).min(1.0);
    let k = (dt * 5.0).min(1.0);
    let want = [
        matches!(a.pose, StrayPose::Sit | StrayPose::Scratch | StrayPose::Alert) as u8 as f32,
        (a.pose == StrayPose::Lie) as u8 as f32,
        (a.pose == StrayPose::Sniff) as u8 as f32,
        (a.pose == StrayPose::Scratch) as u8 as f32,
        (a.pose == StrayPose::Bark) as u8 as f32,
    ];
    for i in 0..5 {
        g.w[i] += (want[i] - g.w[i]) * k;
    }
    let DogLegs { legs, low, ph, gal, trot, still } = dog_legs(g.sp, a.stride, DogMood::Loose);
    // sitting and lying only once it has stopped
    let ws = g.w[0] * still;
    let wl = (g.w[1] * still).min(1.0 - ws);
    let w0 = 1.0 - ws - wl;
    let root_q = rot_y(a.heading - PI / 2.0);
    let base = v3(a.x, footing::at(a.x, a.z, Asker::Feet, Hint::NONE).y, a.z);
    let far = !a.near;
    if let Some(r) = &g.rig {
        scene.node(r.root).set_visibility(!far);
    }
    let pick = if wl > 0.5 { 2 } else if g.sp > 0.3 && ph > PI { 1 } else { 0 };
    for (i, h) in g.far.iter().enumerate() {
        scene.node(*h).set_visibility(far && i == pick);
    }
    if far {
        let h = g.far[pick];
        set(scene, h, base, root_q);
        scene.node(h).set_scale(g.scale);
        return;
    }
    if g.rig.is_none() {
        let rig = build_rig(scene, &g.mat, surf, true);
        // a mongrel's head, not the running dog's: the neck shorter and the head shorter in the
        // muzzle, deeper and broader in the skull (V49: nose down sniffing, the greyhound's long
        // thin snout on its long neck read as an anteater). The neck is scaled evenly, so the
        // head under it is not sheared as the neck turns
        if let Some(h) = rig.parts.get("neck") {
            scene.node(*h).set_scale(v3(STRAY_NECK, STRAY_NECK, STRAY_NECK));
        }
        if let Some(h) = rig.parts.get("head") {
            scene.node(*h).set_scale(v3(STRAY_HEAD[0], STRAY_HEAD[1], STRAY_HEAD[2]) / STRAY_NECK);
        }
        g.rig = Some(rig);
    }
    let rig = g.rig.as_ref().unwrap();
    set(scene, rig.root, base, root_q);
    scene.node(rig.root).set_scale(g.scale);

    // ---- the trunk: pitching with the stride, sat up about the hip, or rolled on its side
    let bark = g.w[4] * (-a.since_bark * 9.0).exp();
    let dy = -low.min(0.12) * (1.0 - 0.45 * gal) + gal * 0.03;
    let pitch = gal * 0.13 * (ph + 0.5).cos() - 0.12 * g.w[2] * still - 0.06 * bark;
    let mid = v3(0.0, DOG_MID, 0.0);
    let q0 = rot_z(pitch);
    let p0 = v3(0.0, dy, 0.0) + mid - q0 * mid;
    let hip = v3(DOG_HIP.0, DOG_HIP.1, 0.0);
    let qs = rot_z(SIT_PITCH);
    let ps = v3(0.0, SIT_HIP - DOG_HIP.1, 0.0) + hip - qs * hip;
    let ql = rot_x(LIE_ROLL);
    let pl = v3(0.0, LIE_MID, 0.0) - ql * mid;
    let breath = 1.0 + (0.01 + 0.02 * wl) * (t * if wl > 0.5 { 1.4 } else { 2.6 }).sin();
    if let Some(h) = rig.parts.get("body") {
        let q = blend(blend(q0, qs, if w0 + ws > 1e-3 { ws / (w0 + ws) } else { 1.0 }), ql, wl);
        scene.node(*h).set_position(p0 * w0 + ps * ws + pl * wl).set_rotation(q).set_scale(v3(1.0, breath, breath));
    }
    // ---- legs
    let scratch = g.w[3] * still;
    for (i, name) in ["fl", "fr", "hl", "hr"].iter().enumerate() {
        let fore = i < 2;
        let (sit, lie) = if fore { (SIT_FORE, LIE_FORE) } else { (SIT_HIND, LIE_HIND) };
        // lying, a paw paddles now and then as it dreams
        let dream = if i == 0 { 0.15 * ((t * 0.37).sin().max(0.0)).powi(6) * (t * 11.0).sin() } else { 0.0 };
        let mut th = legs[i].0 * w0 + sit.0 * ws + (lie.0 + dream) * wl;
        let mut fl = legs[i].1 * w0 + sit.1 * ws + lie.1 * wl;
        if i == 3 && scratch > 0.0 {
            // the off hind foot up at the ear, going like the clappers
            th += (0.95 + 0.22 * (t * 21.0).sin() - SIT_HIND.0) * scratch;
            fl += (-0.8 - SIT_HIND.1) * scratch;
        }
        rig.turn(scene, &format!("{name}_u"), rot_z(th));
        rig.turn(scene, &format!("{name}_l"), rot_z(fl));
    }
    // ---- neck and head: low at the run, nose down sniffing, up barking, turned to what it watches
    let sniff = g.w[2];
    let look = a.look.map_or(0.0, |b| wrap_angle(b - a.heading).clamp(-1.1, 1.1));
    let neck = (-0.55 * gal - 0.15 * trot + 0.12 * still) * (1.0 - sniff) - 1.1 * sniff + 0.05 * sniff * (t * 7.0).sin()
        - SIT_PITCH * 0.75 * ws
        + 0.15 * wl
        + (0.04 + 0.12 * bark) * g.w[4]
        - 0.35 * scratch;
    let yaw = look * 0.75 * (1.0 - sniff) + sniff * 0.45 * (t * 1.3).sin() - 0.5 * scratch;
    rig.turn(scene, "neck", rot_y(yaw) * rot_z(neck - pitch * 0.5));
    rig.turn(scene, "head", rot_y(look * 0.35) * rot_z(0.32 * gal + 0.1 * trot + 0.35 * sniff - 0.18 * bark - 0.1 * wl + 0.25 * scratch));
    // ---- tail: wagging at the trot, stiff up barking, down sat or lying
    let wag = (t * 8.5).sin();
    let tail = rot_y(0.3 * wag * (1.0 - gal) * (1.0 - ws - wl) + 0.25 * g.w[4] * (t * 14.0).sin()) * rot_z(-0.75 * gal - 0.2 * trot + 0.1 * still + 0.55 * g.w[4] - 0.8 * ws - 0.5 * wl);
    rig.turn(scene, "tail", tail);
}

#[cfg(test)]
mod tests {
    use crate::world::ground_y;
    use super::*;
    use crate::gfx::H;

    const DT: f32 = 1.0 / 30.0;

    /// Every node of the scene has a finite place, turn and size, and a unit turn.
    fn all_finite(scene: &Scene, what: &str) {
        for i in 0..scene.len() as u32 {
            let n = scene.get(H(i)).unwrap();
            let q = n.rot.quaternion().coords;
            assert!(n.pos.iter().chain(q.iter()).chain(n.scale.iter()).all(|x| x.is_finite()), "{what}: node {i} {:?} {:?} {:?}", n.pos, n.rot, n.scale);
            assert!((q.norm() - 1.0).abs() < 1e-3, "{what}: node {i} turn {:?}", q);
        }
    }

    /// The signed turn about z of a rig part (every leg joint is a hinge about z), and how far it
    /// is turned in all.
    fn hinge(scene: &mut Scene, rig: &Rig, part: &str) -> (f32, f32) {
        let q = scene.node(rig.parts[part]).rot;
        (q.scaled_axis().z, q.angle())
    }

    /// A cob standing, grazing, at the walk, trot and canter, loose and in the shafts: nothing is
    /// NaN, the knees and hocks only fold one way and no further than a leg can, the swing of
    /// each leg and the turn of the neck stay within reach, and once it is going the lowest hoof
    /// is on what is drawn under it and none goes into it.
    #[test]
    fn the_cob_is_posed_within_its_joints_at_every_gait() {
        let surf = rig_surf(crate::meshgen::horse_models());
        let (x, z) = (12.0, -30.0);
        for harness in [false, true] {
            for speed in [0.0f32, 1.4, 3.0, 4.6, 8.0] {
                let mut scene = Scene::new();
                let mut g = build_horse(&mut scene, 0, crate::coats::Marks::NONE, &surf, 1.0, 5.0, None);
                let mut stride = 0.0;
                let what = format!("speed {speed} harness {harness}");
                for f in 0..(30.0 / DT) as usize {
                    let t = f as f32 * DT;
                    let len = 1.7 + 0.3 * speed;
                    stride += speed * DT / len;
                    // (going along as fast as its legs: back and forth over 60 m of the same ground)
                    let d = (speed * t).rem_euclid(120.0);
                    let (d, heading) = if d < 60.0 { (d, 0.7f32) } else { (120.0 - d, 0.7 + PI) };
                    let (x, z) = (x + 0.7f32.sin() * d, z + 0.7f32.cos() * d);
                    let a = HorseAnim { x, z, level: Level::Ground, heading, speed, stride, stride_m: len, t, harness, turn: 0.3 * (t * 0.5).sin(), feed: false, kept: 0.0, trot: false, tended: None };
                    let pts = animate_horse(&mut scene, &mut g, &a, DT);
                    all_finite(&scene, &what);
                    for leg in ["fl", "fr", "hl", "hr"] {
                        let (th, _) = hinge(&mut scene, &g.rig, &format!("{leg}_u"));
                        let (fl, _) = hinge(&mut scene, &g.rig, &format!("{leg}_l"));
                        assert!(th.abs() < 1.0, "{what} t {t}: {leg} swings {th}");
                        assert!((-1.6..=1e-3).contains(&fl), "{what} t {t}: {leg} bends {fl}");
                    }
                    for part in ["neck", "head", "tail", "ear_l", "ear_r"] {
                        let (_, ang) = hinge(&mut scene, &g.rig, part);
                        assert!(ang < 2.0, "{what} t {t}: {part} turned {ang}");
                    }
                    // (over what is drawn there: a pavement is a hand above the land)
                    let above: Vec<f32> = pts.hooves.iter().map(|h| h.y - footing::at(h.x, h.z, Asker::Feet, Hint::NONE).y).collect();
                    assert!(pts.hooves.iter().chain(&pts.bit).chain(&pts.terret).all(|p| p.iter().all(|c| c.is_finite())), "{what}");
                    let low = above.iter().cloned().fold(f32::MAX, f32::min);
                    assert!(low > -0.06, "{what} t {t}: a hoof {low} m into the ground");
                    // (the canter has a moment of suspension, all four off the ground)
                    if t > 2.0 && speed > 0.0 {
                        assert!(low < if speed > 6.3 { 0.15 } else { 0.06 },"{what} t {t}: no hoof on the ground (lowest {low} m up)");
                    }
                }
            }
        }
    }

    /// A cob going straight over flat ground at a walk, a trot and a canter, by `plant`: how far
    /// the worst hoof slides while it is down (metres a stance), how far the worst goes under the
    /// ground, the highest the lowest hoof gets, and how far the body rises and falls.
    fn going(speed: f32, plant: bool, dt: f32) -> (f32, f32, f32, f32) {
        let g = going_by(speed, plant, dt, false);
        (g.0, g.1, g.2, g.3)
    }

    /// `going`, held to a trot whatever the pace if `trot` (a match's lengthened trot: the
    /// stride `sim::trot_stride`), and the most seconds between the two hooves of a diagonal
    /// pair coming down (near hind with off fore, near fore with off hind).
    fn going_by(speed: f32, plant: bool, dt: f32, trot: bool) -> (f32, f32, f32, f32, f32) {
        // (down: within this of the ground, metres)
        const DOWN: f32 = 0.03;
        let surf = rig_surf(crate::meshgen::horse_models());
        let mut scene = Scene::new();
        let mut g = build_horse(&mut scene, 0, crate::coats::Marks::NONE, &surf, 1.0, 5.0, None);
        crate::compare::set(crate::compare::Rule::Plant, plant);
        // (the sands below the Front: flat, as `app/tests/feel.rs` has them)
        let (x0, z0, heading) = (205.0f32, -230.0f32, 0.0f32);
        let len = if trot { crate::sim::trot_stride(speed) } else { crate::sim::horse_stride(speed) };
        let (mut stride, mut t, mut d) = (0.0f32, 0.0f32, 0.0f32);
        // (when each hoof last came down, and the worst gap within a pair)
        let mut landed = [f32::NAN; 4];
        let mut pair = 0.0f32;
        let (mut slide, mut sink, mut up) = (0.0f32, 0.0f32, 0.0f32);
        let (mut lo, mut hi) = (f32::MAX, f32::MIN);
        let mut down: [Option<(V3, f32)>; 4] = [None; 4];
        let mut k = 0;
        while t < 12.0 {
            // (frames of uneven length, if asked: the pose is of the stride, not of the clock)
            let step = if dt > 0.0 { dt } else { (1.0 / 60.0) * (0.7 + 0.9 * (crate::math::hash(k, 3, 0x51f1) as f32 / u32::MAX as f32)) };
            k += 1;
            t += step;
            d += speed * step;
            stride += speed * step / len;
            let a = HorseAnim { x: x0 + heading.sin() * d, z: z0 + heading.cos() * d, level: Level::Ground, heading, speed, stride, stride_m: len, t, harness: true, turn: 0.0, feed: false, kept: 0.0, trot, tended: None };
            let pts = animate_horse(&mut scene, &mut g, &a, step);
            let body = scene.node(g.rig.parts["body"]).pos.y;
            if t < 3.0 {
                continue;
            }
            (lo, hi) = (lo.min(body), hi.max(body));
            let above: Vec<f32> = pts.hooves.iter().map(|h| h.y - footing::at(h.x, h.z, Asker::Feet, Hint::NONE).y).collect();
            sink = sink.max(-above.iter().cloned().fold(f32::MAX, f32::min));
            up = up.max(above.iter().cloned().fold(f32::MAX, f32::min));
            for i in 0..4 {
                // (down, as the movement-quality harness has it: near the ground and not swinging
                // through, going forward faster than the horse does; its slide is added up while
                // it is)
                let still = down[i].map_or(true, |(was, _)| (pts.hooves[i].x - was.x).hypot(pts.hooves[i].z - was.z) < 1.15 * speed * step + 0.0015);
                match (above[i] < DOWN && still, down[i]) {
                    (true, Some((was, far))) => {
                        let far = far + (pts.hooves[i].x - was.x).hypot(pts.hooves[i].z - was.z);
                        slide = slide.max(far);
                        down[i] = Some((pts.hooves[i], far));
                    }
                    (true, None) => {
                        down[i] = Some((pts.hooves[i], 0.0));
                        landed[i] = t;
                        // (its pair came down within half a stride of it, or comes down next)
                        let other = landed[3 - i];
                        if other.is_finite() && t - other < 0.5 * len / speed {
                            pair = pair.max(t - other);
                        }
                    }
                    // (a frame in the air or on its way: the next one down begins a stance)
                    (false, Some(_)) => down[i] = None,
                    (false, None) => {}
                }
            }
        }
        crate::compare::set(crate::compare::Rule::Plant, true);
        (slide, sink, up, hi - lo, pair)
    }

    /// H11: a match's lengthened trot at its top, 30 km/h (`trotting::gait::TOP`), as the
    /// movement-quality harness's foot checks have a horse: a hoof down stays where it came down,
    /// none goes under the ground, the diagonal pairs come down together, and the body rises and
    /// falls no more than a hand; with frames of even and of uneven length.
    #[test]
    fn the_long_trot_at_thirty_keeps_its_feet() {
        for dt in [1.0 / 60.0, 1.0 / 30.0, 0.0] {
            let (slide, sink, _, bob, pair) = going_by(crate::trotting::gait::TOP, true, dt, true);
            assert!(slide < 0.03, "dt {dt}: a hoof slid {:.1} cm while down", slide * 100.0);
            assert!(sink < 0.01, "dt {dt}: a hoof {:.1} cm under the ground", sink * 100.0);
            assert!(pair < 0.05, "dt {dt}: a diagonal pair came down {:.0} ms apart", pair * 1000.0);
            assert!(bob < 0.09, "dt {dt}: the body rises and falls {:.1} cm", bob * 100.0);
        }
    }

    /// AN16: at a steady walk, trot and canter a hoof that is down stays where it came down (it
    /// slid a fifth of a metre a step, swung by the stride alone: the second half of this test
    /// holds that the switch gives that back), no hoof goes under the ground, there is a hoof
    /// on the ground at the walk and the trot, and the body rises and falls no more than a hand;
    /// with frames of even and of uneven length.
    #[test]
    fn a_hoof_that_is_down_stays_where_it_came_down() {
        for dt in [1.0 / 60.0, 1.0 / 30.0, 0.0] {
            for speed in [1.5f32, 3.0, 4.5, 5.6, 8.0] {
                let (slide, sink, up, bob) = going(speed, true, dt);
                assert!(slide < 0.03, "speed {speed} dt {dt}: a hoof slid {:.1} cm while down", slide * 100.0);
                assert!(sink < 0.01, "speed {speed} dt {dt}: a hoof {:.1} cm under the ground", sink * 100.0);
                assert!(up < if speed > 6.3 { 0.2 } else { 0.08 }, "speed {speed} dt {dt}: no hoof nearer the ground than {:.1} cm", up * 100.0);
                assert!(bob < 0.09, "speed {speed} dt {dt}: the body rises and falls {:.1} cm", bob * 100.0);
            }
        }
        let (slide, ..) = going(4.5, false, 1.0 / 60.0);
        assert!(slide > 0.04, "with the planting off the trot slides as it did: {:.1} cm", slide * 100.0);
    }

    /// With the planting on, a horse that turns as it goes, speeds up through the paces and
    /// stops keeps every joint finite and within what the leg can do, and its hooves out of
    /// the ground; a hoof on the ground never jumps (out of reach it takes a step, lifted); and
    /// stopped, its hooves do not move at all.
    #[test]
    fn planted_hooves_hold_through_a_turn_a_change_of_pace_and_a_stop() {
        let surf = rig_surf(crate::meshgen::horse_models());
        let mut scene = Scene::new();
        let mut g = build_horse(&mut scene, 0, crate::coats::Marks::NONE, &surf, 1.0, 5.0, None);
        let (mut x, mut z, mut heading, mut stride, mut worst) = (205.0f32, -230.0f32, 0.0f32, 0.0f32, 0.0f32);
        let mut was: Option<[V3; 4]> = None;
        for f in 0..(40.0 / DT) as usize {
            let t = f as f32 * DT;
            // up to a canter and down to a stand, twice, turning one way and then the other;
            // then pulled up from a canter in three and a half seconds
            let speed = (4.5 - 4.5 * (t * 0.31).cos()).max(0.0) * (1.0 - smooth(t, 31.0, 34.5));
            // (it turns as it goes, not on the spot)
            let turn = 0.5 * (t * 0.4).sin() * speed.min(1.0);
            heading += turn * DT;
            x += heading.sin() * speed * DT;
            z += heading.cos() * speed * DT;
            let len = crate::sim::horse_stride(speed);
            stride += speed * DT / len;
            let a = HorseAnim { x, z, level: Level::Ground, heading, speed, stride, stride_m: len, t, harness: true, turn, feed: false, kept: 0.0, trot: false, tended: None };
            let pts = animate_horse(&mut scene, &mut g, &a, DT);
            all_finite(&scene, "planted");
            for leg in ["fl", "fr", "hl", "hr"] {
                let (th, _) = hinge(&mut scene, &g.rig, &format!("{leg}_u"));
                let (fl, _) = hinge(&mut scene, &g.rig, &format!("{leg}_l"));
                assert!(th.abs() < 1.0 && (-1.6..=1e-3).contains(&fl), "t {t}: {leg} swings {th}, bends {fl}");
            }
            worst = worst.max(pts.hooves.iter().map(|h| footing::at(h.x, h.z, Asker::Feet, Hint::NONE).y - h.y).fold(f32::MIN, f32::max));
            if let Some(w) = was {
                for i in 0..4 {
                    let on = |p: V3| p.y - footing::at(p.x, p.z, Asker::Feet, Hint::NONE).y < 0.01;
                    let went = (pts.hooves[i] - w[i]).norm();
                    assert!(!(on(w[i]) && on(pts.hooves[i])) || went < 0.12, "t {t}: hoof {i} went {:.0} cm along the ground in a frame", went * 100.0);
                    // (stood a second and more)
                    assert!(t < 36.5 || went < 1e-4, "t {t}: stopped, hoof {i} moved {:.1} cm", went * 100.0);
                }
            }
            was = Some(pts.hooves);
        }
        assert!(worst < 0.015, "a hoof {:.1} cm under the ground", worst * 100.0);
    }

    /// A cob stood on a street's carriageway and on its pavement has its hooves on what is drawn
    /// there, as on the grass: they were on the land, 4 cm into the tarmac and a kerb's height
    /// into the flags.
    #[test]
    fn the_cob_stands_on_the_road_as_it_is_drawn() {
        use crate::roads::{left, Class};
        let surf = rig_surf(crate::meshgen::horse_models());
        let n = crate::roads::net();
        let feet = |x: f32, z: f32| footing::at(x, z, Asker::Feet, Hint::NONE);
        // how far the lowest hoof of a cob stood there a while is over what is drawn under it
        let low = |x: f32, z: f32, heading: f32| {
            let mut scene = Scene::new();
            let mut g = build_horse(&mut scene, 0, crate::coats::Marks::NONE, &surf, 1.0, 5.0, None);
            let mut low = 0.0;
            for f in 0..(3.0 / DT) as usize {
                let a = HorseAnim { x, z, level: Level::Ground, heading, speed: 0.0, stride: 0.0, stride_m: crate::sim::horse_stride(0.0), t: f as f32 * DT, harness: true, turn: 0.0, feed: false, kept: 0.0, trot: false, tended: None };
                let pts = animate_horse(&mut scene, &mut g, &a, DT);
                low = pts.hooves.iter().map(|h| h.y - feet(h.x, h.z).y).fold(f32::MAX, f32::min);
            }
            low
        };
        let level = |p: [f32; 2], d: [f32; 2]| (-3..=3).all(|k| (feet(p[0] + d[0] * k as f32, p[1] + d[1] * k as f32).y - feet(p[0], p[1]).y).abs() < 0.02);
        let (mut roads, mut flags) = (0, 0);
        for e in n.edges.iter().filter(|e| e.class == Class::Street && e.len > 60.0) {
            let (p, d) = e.at(e.len * 0.5);
            let heading = d[0].atan2(d[1]);
            let at = |o: f32| [p[0] + left(d)[0] * o, p[1] + left(d)[1] * o];
            let (lane, pave) = (at(1.3), at((e.class.half() + e.class.corridor()) * 0.5));
            if !level(lane, d) || !level(pave, d) {
                continue;
            }
            // on the grass: the nearest level place off the roads
            let Some(grass) = (30..200).map(|k| at(k as f32)).find(|q| feet(q[0], q[1]).kind == footing::Kind::Ground && level(*q, d)) else { continue };
            let on_grass = low(grass[0], grass[1], heading);
            for (q, kind, over, seen) in [(lane, footing::Kind::Carriageway, 0.02, &mut roads), (pave, footing::Kind::Pavement, 0.1, &mut flags)] {
                let f = feet(q[0], q[1]);
                if f.kind != kind {
                    continue;
                }
                assert!(f.y - ground_y(q[0], q[1]) > over, "the {kind:?} at {q:?} is drawn no higher than the land");
                let here = low(q[0], q[1], heading);
                assert!((here - on_grass).abs() < 0.01, "on the {kind:?} at {q:?} the cob's lowest hoof is {here:.3} m over what is drawn; on the grass {on_grass:.3}");
                *seen += 1;
            }
            if roads >= 5 && flags >= 5 {
                break;
            }
        }
        assert!(roads >= 5 && flags >= 5, "{roads} carriageways and {flags} pavements tried");
    }

    /// How he carries himself kept (`HorseAnim::kept`, `cob::carriage`; harness/tasks/
    /// horsemanship.md H8): stood with his head up, the line from his pad to the bit is 6–12
    /// degrees higher at the top of the scale than at the floor; at 0 he is posed as before.
    #[test]
    fn a_well_kept_cob_carries_his_head_higher() {
        let surf = rig_surf(crate::meshgen::horse_models());
        let pitch = |kept: f32| {
            let mut scene = Scene::new();
            let mut g = build_horse(&mut scene, 0, crate::coats::Marks::NONE, &surf, 1.0, 0.0, None);
            let mut out = 0.0;
            // (sixteen seconds into the grazing cycle he stands with his head up)
            for f in 0..60 {
                let a = HorseAnim { x: 205.0, z: -230.0, level: Level::Ground, heading: 0.0, speed: 0.0, stride: 0.0, stride_m: crate::sim::horse_stride(0.0), t: 16.0 + f as f32 * DT, harness: false, turn: 0.0, feed: false, kept, trot: false, tended: None };
                let pts = animate_horse(&mut scene, &mut g, &a, DT);
                let pad = (pts.terret[0] + pts.terret[1]) * 0.5;
                let bit = (pts.bit[0] + pts.bit[1]) * 0.5;
                let d = bit - pad;
                out = d.y.atan2(d.x.hypot(d.z)).to_degrees();
            }
            out
        };
        let (floor, mid, top) = (pitch(crate::cob::CARRIAGE_FLOOR), pitch(0.0), pitch(1.0));
        println!("the head's line: floor {floor:.1}°, middle {mid:.1}°, top {top:.1}°");
        assert!((6.0..=12.0).contains(&(top - floor)), "top {top:.1}° against the floor {floor:.1}°");
        assert!(top > mid && mid > floor);
    }

    /// A ewe near by at every pace, grazing, looking up and watching somebody, and far off as one
    /// mesh: nothing is NaN, the legs swing within reach and are drawn up no shorter than the
    /// hoof needs, and far off exactly one of her two whole meshes shows.
    #[test]
    fn the_sheep_is_posed_within_its_joints_at_every_pace() {
        let models = crate::meshgen::sheep_models();
        let (surf, whole) = (rig_surf(models), sheep_whole(models));
        for speed in [0.0f32, 0.3, 1.0, 2.5] {
            for watch in [None, Some(2.0)] {
                let mut scene = Scene::new();
                let mut g = build_sheep(&mut scene, &Mat::Tex(0), &whole, true, 0.9, 3.0, );
                let mut stride = 0.0;
                let what = format!("speed {speed} watch {watch:?}");
                for f in 0..(40.0 / DT) as usize {
                    let t = f as f32 * DT;
                    stride += speed * DT / 0.9;
                    let near = (f / 200) % 2 == 0;
                    let a = SheepAnim { x: -40.0, z: 25.0, heading: -1.1, speed, stride, watch, t, near };
                    animate_sheep(&mut scene, &mut g, &surf, &a, DT);
                    all_finite(&scene, &what);
                    let shown = g.far.iter().filter(|h| scene.get(**h).unwrap().visible).count();
                    assert_eq!(shown, !near as usize, "{what} t {t}");
                    let Some(rig) = g.rig.as_ref() else { continue };
                    assert_eq!(scene.get(rig.root).unwrap().visible, near);
                    if !near {
                        continue;
                    }
                    for leg in ["fl", "fr", "hl", "hr"] {
                        let (th, _) = hinge(&mut scene, rig, leg);
                        let sy = scene.get(rig.parts[leg]).unwrap().scale.y;
                        assert!(th.abs() < 0.6, "{what} t {t}: {leg} swings {th}");
                        assert!((0.85..=1.0).contains(&sy), "{what} t {t}: {leg} drawn up to {sy}");
                    }
                    for part in ["neck", "head", "tail"] {
                        let (_, ang) = hinge(&mut scene, rig, part);
                        assert!(ang < 1.8, "{what} t {t}: {part} turned {ang}");
                    }
                }
            }
        }
    }

    /// The running dog's legs through a stride at every speed and mood: the lower legs only fold
    /// one way, the upper swing within reach, and the lowest foot is never further from the
    /// ground than the body can make up.
    #[test]
    fn the_running_dog_folds_its_legs_one_way_through_every_stride() {
        for mood in [DogMood::Held, DogMood::Straining, DogMood::Casting, DogMood::Loose] {
            for speed in [0.0f32, 0.6, 2.0, 5.0, 7.0, 12.0] {
                for k in 0..100 {
                    let stride = k as f32 / 100.0 + 3.0;
                    let d = dog_legs(speed, stride, mood);
                    for (i, (th, fl)) in d.legs.iter().enumerate() {
                        assert!(th.is_finite() && fl.is_finite(), "{speed} {k}");
                        assert!(th.abs() < 1.3, "speed {speed} stride {stride}: leg {i} swings {th}");
                        assert!((-1.3..=1e-3).contains(fl), "speed {speed} stride {stride}: leg {i} bends {fl}");
                    }
                    assert!(d.low.is_finite() && d.low > -0.1 && d.low < 0.35, "speed {speed} stride {stride}: lowest foot {}", d.low);
                    assert!((0.0..=1.0).contains(&(d.gal + d.trot)) && (0.0..=1.0).contains(&d.still), "{speed}");
                }
            }
        }
        // and posed on its rig, a hare beside it: nothing NaN
        let mut scene = Scene::new();
        let dog = build_rig(&mut scene, &Mat::Tex(0), &rig_surf(crate::meshgen::hound_models()), false);
        let hare = build_rig(&mut scene, &Mat::Tex(0), &rig_surf(crate::meshgen::hare_models()), false);
        for f in 0..300 {
            let t = f as f32 * DT;
            for (i, mood) in [DogMood::Held, DogMood::Straining, DogMood::Casting, DogMood::Loose].into_iter().enumerate() {
                animate_dog(&mut scene, &dog, 5.0, 5.0, 1.0, i as f32 * 4.0, t * 2.0, mood, t);
                all_finite(&scene, "dog");
            }
            for speed in [0.0, 3.0, 14.0] {
                animate_hare(&mut scene, &hare, 6.0, 6.0, -0.5, speed, t * 3.0, 0.8);
                all_finite(&scene, "hare");
                for leg in ["fl", "fr", "hl", "hr"] {
                    let (a, _) = hinge(&mut scene, &hare, leg);
                    assert!(a.abs() < 1.3, "hare at {speed}, t {t}: {leg} at {a}");
                }
            }
        }
    }

    /// A stray in every pose and at every speed, near and far: nothing is NaN, the joints stay
    /// within a dog's reach (a sat dog's hocks are folded right under it, the most there is), and
    /// far off one whole mesh shows.
    #[test]
    fn a_stray_is_posed_within_its_joints_in_every_pose() {
        let models = crate::meshgen::hound_models();
        let (surf, whole) = (rig_surf(models), dog_whole(models));
        let poses = [StrayPose::Go, StrayPose::Sniff, StrayPose::Sit, StrayPose::Scratch, StrayPose::Alert, StrayPose::Lie, StrayPose::Bark];
        for speed in [0.0f32, 1.2, 6.0] {
            let mut scene = Scene::new();
            let mut g = build_stray(&mut scene, &Mat::Tex(0), &whole, v3(0.8, 0.9, 1.1), 7.0);
            let mut stride = 0.0;
            for (pi, pose) in poses.iter().enumerate() {
                for f in 0..120 {
                    let t = (pi * 120 + f) as f32 * DT;
                    stride += speed * DT / 1.3;
                    let near = f % 40 < 30;
                    let a = StrayAnim { x: 3.0, z: -8.0, heading: 2.0, speed, stride, pose: *pose, look: Some(1.0), since_bark: (f % 20) as f32 * DT, t, near };
                    animate_stray(&mut scene, &mut g, &surf, &a, DT);
                    let what = format!("{pose:?} at {speed}, t {t}");
                    all_finite(&scene, &what);
                    assert_eq!(g.far.iter().filter(|h| scene.get(**h).unwrap().visible).count(), !near as usize, "{what}");
                    let Some(rig) = g.rig.as_ref() else { continue };
                    if !near {
                        continue;
                    }
                    for leg in ["fl", "fr", "hl", "hr"] {
                        let (th, _) = hinge(&mut scene, rig, &format!("{leg}_u"));
                        let (fl, _) = hinge(&mut scene, rig, &format!("{leg}_l"));
                        assert!(th.abs() < 1.45, "{what}: {leg} swings {th}");
                        assert!(fl.abs() < 2.2, "{what}: {leg} bends {fl}");
                    }
                }
            }
        }
    }
}
