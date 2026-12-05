//! What he keeps his cob with, in his hands and on the ground (`gesture/tend.rs`, the rule
//! `tend`; assets/props.py `tack`): the bucket carried by its bail and left by the cob's head,
//! the mallet and the tether pin, the body brush and the hoof pick. Each is put where his hand
//! is as he was drawn this frame, turned to what it is used on; what he leaves on the ground
//! stays there until he is a way off. And what of it his cob sees (`tended`: `beasts/tended.rs`).
use super::*;
use crate::footing::{self, Asker, Hint};
use crate::gesture::tend::{self, Pin, BAIL, BRUSH, BUCKET_AT, FEET, PEG, WATER};

/// What he leaves on the ground is taken up once he is this far from it, metres.
const LEAVE: f32 = 20.0;
/// His cob turns to him within this of it (`cob.rs`' greeting), metres.
const BY: f32 = 6.0;
/// The water in the bucket over its bottom (assets/props.py `tack`).
const WATER_Y: f32 = 0.20;

struct Built {
    bucket: H,
    brush: H,
    pick: H,
    mallet: H,
    /// the pin in his hand, and the pin in the ground
    pin: H,
    pin_down: H,
}

#[derive(Default)]
pub(crate) struct Tack {
    built: Option<Built>,
    /// The bucket he set down: where (its bottom), turned how, and how long ago.
    bucket: Option<(V3, f32, f32)>,
    /// The pin he drove in: where (on the ground), turned how.
    pin: Option<(V3, f32)>,
}

/// The tack's posing (`render::POSING`): after the player's, whose hands it goes in.
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Player, |r, cx| {
    let hands = hand_frames(cx.scene, &r.player);
    r.tack.sync(cx.scene, cx.sim, hands, cx.dt)
})];

/// The middle of the fingers of each hand (left, right), and the way along the line of the
/// knuckles, in the world.
fn hand_frames(scene: &Scene, g: &HumanGfx) -> Option<[(V3, V3); 2]> {
    scene.get(g.root)?;
    let left = g.fingers[0].as_ref().and_then(|f| f.hand);
    let at = |h: Option<H>, k: usize| -> (V3, V3) {
        let (h, local) = match h {
            Some(h) => (h, v3(0.0, -0.05, 0.02)),
            None => (g.fore[k], v3(0.0, -crate::models::HAND, 0.0)),
        };
        let p = world_point(scene, h, g.root, local);
        let across = world_point(scene, h, g.root, local + v3(0.0, 0.0, 0.1)) - p;
        (p, across)
    };
    Some([at(left, 0), at(g.hand, 1)])
}

fn ground(x: f32, z: f32, y: f32) -> f32 {
    footing::at(x, z, Asker::Feet, Hint::at(y)).y
}

/// A turn that puts a tool's +z along `dir` with its +y as near `up` as it goes.
fn aim(dir: V3, up: V3) -> UnitQuaternion<f32> {
    let up = if dir.normalize().cross(&up).norm() < 0.1 { v3(1.0, 0.0, 0.0) } else { up };
    UnitQuaternion::face_towards(&dir, &up)
}

fn show(scene: &mut Scene, h: H, on: bool) {
    if scene.get(h).is_some_and(|n| n.visible != on) {
        scene.node(h).set_visibility(on);
    }
}

impl Tack {
    fn build(scene: &mut Scene) -> Built {
        let part = |scene: &mut Scene, m: PropModel, name: &str| {
            let h = mesh_node(scene, model_part_surfs(m, name), true);
            scene.node(h).set_visibility(false);
            h
        };
        Built {
            bucket: part(scene, PropModel::Tack, "bucket"),
            brush: part(scene, PropModel::Tack, "brush"),
            pick: part(scene, PropModel::Tack, "pick"),
            mallet: part(scene, PropModel::Tack, "mallet"),
            pin: part(scene, PropModel::Tether, "stake"),
            pin_down: part(scene, PropModel::Tether, "stake"),
        }
    }

    fn sync(&mut self, scene: &mut Scene, sim: &Sim, hands: Option<[(V3, V3); 2]>, dt: f32) {
        let p = sim.posing().him;
        let on = p.car.is_none() && p.rag.is_none() && !p.dead && crate::compare::on(crate::compare::Rule::Tend);
        let (g, t) = (p.perf.gesture, p.perf.gesture_t);
        let doing = |want: u8| on && g == want && hands.is_some();
        if self.built.is_none() && (on && tend::is(g) || self.bucket.is_some()) {
            self.built = Some(Tack::build(scene));
        }
        let Some(b) = self.built.as_ref() else { return };
        let [(l, _), (r, across_r)] = hands.unwrap_or([(V3::zeros(), V3::x()); 2]);
        // (where he stands to it and the way he faces, on the ground: the walk there ends on it)
        let stand = |g: u8| crate::cob::stand_for(sim, g).map(|(x, z, h)| (v3(x, ground(x, z, p.y), z), h));
        let fwd_of = |h: f32| v3(h.sin(), 0.0, h.cos());

        // the bucket: in his right hand by its bail (hanging, the bail across his hand), then on
        // the ground by the cob's head, left there
        let held = doing(WATER) && tend::bucket_held(t);
        if doing(WATER) && !held && t < 1.5 {
            let at = tend::world(v3(p.x, 0.0, p.z), p.heading, BUCKET_AT);
            let fresh = self.bucket.is_none_or(|(w, _, since)| (w.x - at.x).hypot(w.z - at.z) > 0.05 || since > t);
            if fresh {
                self.bucket = Some((v3(at.x, ground(at.x, at.z, p.y), at.z), p.heading, t - tend::BUCKET_LET));
            }
        }
        if held {
            let yaw = (-across_r.z).atan2(across_r.x);
            scene.node(b.bucket).set_position(r - v3(0.0, BAIL, 0.0)).set_rotation(rot_y(yaw));
        } else if let Some((at, h, since)) = self.bucket.as_mut() {
            *since += dt;
            scene.node(b.bucket).set_position(*at).set_rotation(rot_y(*h + PI / 2.0));
            if (p.x - at.x).hypot(p.z - at.z) > LEAVE {
                self.bucket = None;
            }
        }
        show(scene, b.bucket, held || self.bucket.is_some());

        // the mallet in his right hand, its head where the peg has it (or hanging)
        let peg = doing(PEG);
        if peg {
            let drawn = v3(p.x, ground(p.x, p.z, p.y), p.z) + fwd_of(p.heading) * tend::PEG_STEP * smooth(t, 2.15, 2.95);
            let dir = tend::mallet_head(t).map_or(v3(0.0, -1.0, 0.0) + fwd_of(p.heading) * 0.15, |h| tend::world(drawn, p.heading, h) - r);
            scene.node(b.mallet).set_position(r).set_rotation(aim(dir, v3(0.0, 1.0, 0.0)));
        }
        show(scene, b.mallet, peg);

        // the tether pin: in the grass, in his left hand, driven in a step on (and left there)
        let pin = if peg { stand(PEG).map(|s| (s, tend::pin(t))) } else { None };
        match pin {
            Some(((at, h), Pin::Ground(f))) => {
                let w = tend::world(v3(at.x, 0.0, at.z), h, v3(f.x, 0.0, f.z));
                let y = ground(w.x, w.z, at.y) + f.y;
                scene.node(b.pin_down).set_position(v3(w.x, y, w.z)).set_rotation(rot_y(h));
                if t > 3.4 {
                    self.pin = Some((v3(w.x, y - f.y, w.z), h));
                }
            }
            Some(((_, h), Pin::Held)) => {
                scene.node(b.pin).set_position(l - v3(0.0, 0.20, 0.0)).set_rotation(rot_y(h));
            }
            None => {
                if let Some((at, h)) = self.pin {
                    scene.node(b.pin_down).set_position(at).set_rotation(rot_y(h));
                    if (p.x - at.x).hypot(p.z - at.z) > LEAVE {
                        self.pin = None;
                    }
                }
            }
        }
        show(scene, b.pin, matches!(pin, Some((_, Pin::Held))));
        show(scene, b.pin_down, matches!(pin, Some((_, Pin::Ground(_)))) || pin.is_none() && self.pin.is_some());

        // the body brush in his right hand, its bristles to the cob and its length along the
        // stroke, until it goes in his pocket
        let brush = doing(BRUSH) && t < tend::BRUSH_AWAY;
        if brush {
            let f = fwd_of(p.heading);
            let right = v3(-p.heading.cos(), 0.0, p.heading.sin());
            scene.node(b.brush).set_position(r + f * 0.035).set_rotation(aim(right, -f));
        }
        show(scene, b.brush, brush);

        // the hoof pick out of his back pocket, its hook to the hoof he holds
        let pick = doing(FEET) && (tend::PICK_OUT.0..tend::PICK_OUT.1).contains(&t);
        if pick {
            let hoof = tend::hoof(t).map_or(l, |(h, _)| tend::world(v3(p.x, ground(p.x, p.z, p.y), p.z), p.heading, h));
            scene.node(b.pick).set_position(r).set_rotation(aim(hoof - r, v3(0.0, 1.0, 0.0)));
        }
        show(scene, b.pick, pick);
    }

    /// What his cob sees of him (`beasts/tended.rs`; the rule `tended`): him by it, the hoof
    /// in his hand, the bucket he left.
    pub(crate) fn tended(&self, sim: &Sim, cob: (f32, f32)) -> Option<crate::beasts::tended::Tended> {
        if !crate::compare::on(crate::compare::Rule::Tended) {
            return None;
        }
        let p = sim.posing().him;
        let by = p.car.is_none() && p.rag.is_none() && !p.dead && (p.x - cob.0).hypot(p.z - cob.1) < BY;
        let feet = p.perf.gesture == FEET;
        let t = p.perf.gesture_t;
        let at = v3(p.x, ground(p.x, p.z, p.y), p.z);
        Some(crate::beasts::tended::Tended {
            look: by.then(|| v3(p.x, p.y + 1.6, p.z)),
            // (not with a forefoot up: he stands on the other three)
            rest: if feet { 1.0 - smooth(t, 0.0, 0.8) * (1.0 - smooth(t, 4.4, 5.2)) } else { 1.0 },
            hoof: if feet && by { tend::hoof(t).map(|(h, w)| (tend::world(at, p.heading, h), w)) } else { None },
            bucket: self.bucket.map(|(w, _, since)| (w + v3(0.0, WATER_Y, 0.0), since)),
        })
    }
}
