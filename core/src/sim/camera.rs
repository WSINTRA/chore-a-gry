//! The follow camera: where it sits behind the player, on foot or driving. Moved out of `sim.rs` as
//! it was (AGILE.md 10.1).
use crate::footing::{self, Asker, Hint};
use super::*;

pub struct Cam {
    pub(crate) yaw: f32,
    pub(crate) pitch: f32,
    pub(crate) pos: V3,
    pub(crate) target: V3,
    pub(crate) dist: f32,
    pub(crate) idle: f32,
    pub(crate) shake: f32,
    /// Vertical field of view, radians (the game's 58 degrees; a story shot's lens changes it).
    pub(crate) fov: f32,
    /// How much higher than `pitch` the follow camera looks down from, for want of room behind
    /// him (`update_camera`).
    pub(crate) lift: f32,
}

/// How far the follow camera keeps from anything solid (the reach of its near plane, and a
/// little), and how close it may come to what it looks at.
const CAM_R: f32 = 0.3;
const CAM_MIN: f32 = 0.6;

impl Sim {
    pub(super) fn update_camera(&mut self, inp: &Input, dt: f32) {
        let cam = &mut self.cam;
        cam.yaw = wrap_angle(cam.yaw - inp.mdx * 0.0024);
        cam.pitch = (cam.pitch + inp.mdy * 0.0020).clamp(-0.25, 1.25);
        cam.idle = if inp.mdx.abs() + inp.mdy.abs() > 0.5 { 0.0 } else { cam.idle + dt };
        cam.shake = (cam.shake - dt * 1.6).max(0.0);
        let p = &self.player;
        let mut in_car = false;
        let mut want = 5.2;
        let mut target = match p.rag.as_ref() {
            Some(rd) => rd.hips() + v3(0.0, 0.7, 0.0),
            // MOVES HOOK: the camera dips with a roll or a hard landing and beats with a sprint
            None => v3(p.x, p.y + 1.65 + moves::cam_dip(p), p.z),
        };
        if let Some(ci) = self.player.car.and_then(|id| self.cars.iter().position(|c| c.id == id)) {
            let c = &self.cars[ci];
            in_car = true;
            let vf = c.fwd();
            want = 8.5 + c.kind.spec().h * 1.5 + c.speed() * 0.07;
            target = v3(c.x, c.y() + 1.5 + c.kind.spec().h * 0.5, c.z);
            if cam.idle > 1.2 && vf > 3.0 {
                cam.yaw = lerp_angle(cam.yaw, c.h, 2.6 * dt);
                cam.pitch += (0.26 - cam.pitch) * (1.5 * dt).min(1.0);
            }
        }
        if !in_car && self.player.rag.is_none() {
            // over the shoulder, as far as there is room beside him (against a wall on that
            // side the point looked at came inside it, and the camera with it)
            let side = v3(-cam.yaw.cos(), 0.0, cam.yaw.sin());
            let room = self.world.cast_sphere(target, side, 0.55 + CAM_R, CAM_R).map_or(0.55, |t| (t - 0.05).clamp(0.0, 0.55));
            target += side * room;
        }
        // STEALTH HOOK: under a roof (the warehouse, `docks.rs`) the camera comes in closer and
        // stays under the ceiling
        let roof = if in_car { None } else { crate::docks::ceiling(target.x, target.z).map(|c| footing::at(target.x, target.z, Asker::Walker, Hint::NONE).y + c - 0.35) };
        if roof.is_some() {
            want = want.min(3.6);
        }
        // a ball the size of the lens's near reach sent back from what it looks at: it stops
        // short of anything solid, the thinnest post included (a ray slipped past a fingerpost
        // or a lamp column by a hand's breadth and left the camera inside it), and of what only
        // the camera keeps out of (a fingerpost's arms). Where that leaves no room at all (he
        // stands with his back to a post) it looks down from higher over him instead. It comes
        // in at once and goes back out gently, so that a post passing behind him does not make
        // it jump in and out.
        let at = |pitch: f32| v3(-cam.yaw.sin() * pitch.cos(), pitch.sin(), -cam.yaw.cos() * pitch.cos());
        // (and of the ground: on the moor's steep sides the hillside behind or beside him rose
        // between the camera and him, and the camera, kept above the ground where it stood,
        // looked at him through the slope)
        let cast = |d: V3| self.world.cast_sphere(target, d, want, CAM_R).unwrap_or(want).min(ground_cast(target, d, want));
        let need = [0.0f32, 0.3, 0.6, 0.9, 1.2].into_iter().find(|lift| cast(at((cam.pitch + lift).min(1.45))) >= CAM_MIN).unwrap_or(0.0);
        cam.lift = if need >= cam.lift { need } else { cam.lift + (need - cam.lift) * (1.5 * dt).min(1.0) };
        let dir = at((cam.pitch + cam.lift).min(1.45));
        let mut dist = cast(dir).max(0.15);
        // (and of the people about: a constable walking him in stood in the lens)
        for h in self.humans.iter().filter(|h| !h.dead && h.rag.is_none()) {
            let rel = v3(h.x, 0.0, h.z) - v3(target.x, 0.0, target.z);
            let along = rel.x * dir.x + rel.z * dir.z;
            let flat = (dir.x * dir.x + dir.z * dir.z).max(1e-4);
            let t = along / flat;
            if t <= 0.3 || t >= dist {
                continue;
            }
            let p = target + dir * t;
            let gy = footing::at(h.x, h.z, Asker::Walker, Hint::NONE).y;
            if (p.x - h.x).hypot(p.z - h.z) < 0.35 + CAM_R && p.y < gy + 1.9 + CAM_R {
                dist = (t - 0.35 - CAM_R).max(CAM_MIN);
            }
        }
        dist = if dist < cam.dist || cam.dist <= 0.0 { dist } else { cam.dist + (dist - cam.dist) * (2.5 * dt).min(1.0) };
        if let Some(top) = roof {
            if dir.y > 1e-3 && target.y + dir.y * dist > top {
                dist = ((top - target.y) / dir.y).max(0.6);
            }
        }
        let mut pos = target + dir * dist;
        let floor = footing::at(pos.x, pos.z, Asker::Walker, Hint::at(pos.y)).y + 0.35;
        if pos.y < floor {
            pos.y = floor;
        }
        if cam.shake > 0.0 {
            let t = self.time * 47.0;
            pos += v3(t.sin(), (t * 1.7).cos(), (t * 1.3).sin()) * cam.shake * 0.5;
        }
        cam.dist = dist;
        cam.pos = pos;
        cam.target = target;
    }

    /// The picture is handed back to the follow camera (a story action or a cut scene had it,
    /// and he may have been turned or put somewhere meanwhile): it is at once where it would
    /// settle, carrying nothing over of how far out or how high it last followed him, and if
    /// that is not its own framing (`HAND_BACK_ROOM` clear behind him, no looking down from
    /// higher for want of room) it is turned the least, either way round him, that gives it; if
    /// nowhere does, to where it has most room. Judged by `update_camera` itself, so what counts
    /// as room here is what the camera will have. In a vehicle it is left as it is.
    pub(crate) fn camera_hand_back(&mut self) {
        if self.player.car.is_some() {
            return;
        }
        let yaw0 = self.cam.yaw;
        // (the camera settled at a yaw: whether that is its own framing, and its room)
        let settle = |s: &mut Sim, yaw: f32| -> (bool, f32) {
            s.cam.yaw = wrap_angle(yaw);
            s.cam.dist = 0.0;
            s.cam.lift = 0.0;
            s.update_camera(&Input::default(), 0.0);
            (s.cam.lift == 0.0 && s.cam.dist >= HAND_BACK_ROOM, if s.cam.lift == 0.0 { s.cam.dist } else { 0.0 })
        };
        if settle(self, yaw0).0 {
            return;
        }
        let mut best = (yaw0, -1.0f32);
        for k in (1..=12).flat_map(|k| [k as f32, -(k as f32)]) {
            let yaw = yaw0 + k * PI / 12.0;
            let (ok, room) = settle(self, yaw);
            if ok {
                return;
            }
            if room > best.1 {
                best = (yaw, room);
            }
        }
        settle(self, best.0);
    }
}

/// The room behind him, metres, with which the follow camera takes the picture back where it is.
const HAND_BACK_ROOM: f32 = 3.0;

/// How far a ray from `from` along `d` goes, up to `max`, before it comes within the lens's
/// reach of the ground (`world::ground_y`, the ground that is drawn).
fn ground_cast(from: V3, d: V3, max: f32) -> f32 {
    const STEP: f32 = 0.4;
    let clear = 0.35;
    let mut t = STEP;
    while t <= max {
        let q = from + d * t;
        if q.y < footing::at(q.x, q.z, Asker::Walker, Hint::at(q.y)).y + clear {
            return (t - STEP).max(0.0);
        }
        t += STEP;
    }
    max
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The follow camera never ends up inside anything: stood a step from the fingerpost at the
    /// foot of Staithe Bank, from a lamp column and with his back to a shop's wall, it is turned
    /// all the way round him at three pitches and is never within a hand's breadth of anything
    /// solid or of the fingerpost's arms; and turned slowly it never jumps back out more than
    /// a few centimetres a frame (P29: in `03-graft` it sat inside the fingerpost's arms and in
    /// lamp posts).
    #[test]
    fn the_follow_camera_keeps_out_of_posts_arms_and_walls() {
        let n = crate::roads::net();
        let ni = n.nearest_node(-125.0, -559.0, 20.0).unwrap();
        let (fp, _) = crate::town::fingerpost_at(ni).unwrap();
        let mut s = Sim::new(5);
        // a lamp column and a big wall near the Post Office
        s.stand(-496.0, -573.0, 0.0);
        s.world.ensure(-496.0, -573.0, 10_000);
        let lamp = s.world.cells.values().flat_map(|c| c.colliders.iter()).filter(|k| (k.max_x - k.min_x - 0.32).abs() < 0.01 && k.h - ground_y(k.min_x, k.min_z) > 6.0).map(|k| ((k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5)).min_by(|a, b| (a.0 + 496.0).hypot(a.1 + 573.0).total_cmp(&(b.0 + 496.0).hypot(b.1 + 573.0))).unwrap();
        let wall = s.world.cells.values().flat_map(|c| c.obbs.iter()).filter(|o| o.hx > 4.0 && o.hz > 3.0 && o.h - ground_y(o.cx, o.cz) > 6.0).min_by(|a, b| (a.cx + 496.0).hypot(a.cz + 573.0).total_cmp(&(b.cx + 496.0).hypot(b.cz + 573.0))).map(|o| (o.cx + o.az * (o.hz + 0.45), o.cz - o.ax * (o.hz + 0.45))).unwrap();
        let mut checked = 0;
        for (what, (x, z)) in [("the fingerpost", (fp[0] + 0.9, fp[1] + 0.3)), ("the fingerpost", (fp[0] - 0.4, fp[1] - 0.9)), ("a lamp", (lamp.0 + 0.8, lamp.1)), ("a shop's wall", wall)] {
            s.stand(x, z, 0.0);
            s.world.ensure(x, z, 10_000);
            for pitch in [0.05f32, 0.3, 0.7] {
                s.cam.pitch = pitch;
                s.cam.dist = 0.0;
                let mut last = 0.0f32;
                for k in 0..360 {
                    s.cam.yaw = k as f32 * std::f32::consts::TAU / 360.0;
                    s.update_camera(&Input::default(), 1.0 / 60.0);
                    assert!(!s.world.solid_at(s.cam.pos, 0.12), "by {what} at yaw {k} pitch {pitch}: the camera at {:.2}, {:.2}, {:.2} is inside something", s.cam.pos.x, s.cam.pos.y, s.cam.pos.z);
                    if k > 0 {
                        assert!(s.cam.dist - last < 0.25, "by {what} at yaw {k}: the camera jumped out {:.2} m in a frame", s.cam.dist - last);
                    }
                    last = s.cam.dist;
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 4 * 3 * 360);
    }

    /// Handed the picture back, the follow camera is at its own framing at once. In the open it
    /// stays on the side of him it was, at its full distance, whatever distance and lift it
    /// was left with. With his back to a shop's wall and the camera turned into the wall
    /// (where, left to itself, it sits against his shoulder or looks down on him from
    /// overhead) it is turned to where it has room: three metres or more behind him, not lifted,
    /// in nothing solid. In a vehicle it is left alone.
    #[test]
    fn handed_the_picture_back_the_follow_camera_has_room() {
        let mut s = Sim::new(5);
        let dt = 1.0 / 60.0;
        // in the open, on the sands
        s.stand(205.0, -230.0, 0.0);
        s.world.ensure(205.0, -230.0, 10_000);
        for yaw in [0.0f32, 1.3, -2.4] {
            (s.cam.yaw, s.cam.dist, s.cam.lift) = (yaw, 0.7, 1.2);
            s.camera_hand_back();
            assert!((s.cam.yaw - yaw).abs() < 1e-6 && (s.cam.dist - 5.2).abs() < 1e-3 && s.cam.lift == 0.0, "in the open at yaw {yaw}: yaw {:.2} dist {:.2} lift {:.2}", s.cam.yaw, s.cam.dist, s.cam.lift);
            let was = (s.cam.pos, s.cam.target);
            s.update_camera(&Input::default(), dt);
            assert!((s.cam.pos - was.0).norm() < 1e-4 && (s.cam.target - was.1).norm() < 1e-4, "the camera moved on after the hand-back");
        }
        // a step from a shop's wall near the Post Office, the camera turned every way
        s.stand(-496.0, -573.0, 0.0);
        s.world.ensure(-496.0, -573.0, 10_000);
        let wall = s.world.cells.values().flat_map(|c| c.obbs.iter()).filter(|o| o.hx > 4.0 && o.hz > 3.0 && o.h - ground_y(o.cx, o.cz) > 6.0).min_by(|a, b| (a.cx + 496.0).hypot(a.cz + 573.0).total_cmp(&(b.cx + 496.0).hypot(b.cz + 573.0))).map(|o| (o.cx + o.az * (o.hz + 0.45), o.cz - o.ax * (o.hz + 0.45))).unwrap();
        s.stand(wall.0, wall.1, 0.0);
        s.world.ensure(wall.0, wall.1, 10_000);
        let (mut cramped, mut turned) = (0, 0);
        for k in 0..24 {
            let yaw = wrap_angle(k as f32 * PI / 12.0);
            // (left to itself at this yaw)
            (s.cam.yaw, s.cam.dist, s.cam.lift) = (yaw, 0.0, 0.0);
            s.update_camera(&Input::default(), 0.0);
            if s.cam.lift > 0.0 || s.cam.dist < HAND_BACK_ROOM {
                cramped += 1;
            }
            (s.cam.yaw, s.cam.dist, s.cam.lift) = (yaw, 0.7, 1.2);
            s.camera_hand_back();
            assert!(s.cam.lift == 0.0 && s.cam.dist >= HAND_BACK_ROOM, "by the wall from yaw {k}: dist {:.2} lift {:.2}", s.cam.dist, s.cam.lift);
            assert!(!s.world.solid_at(s.cam.pos, 0.12), "by the wall from yaw {k}: the camera is inside something");
            if wrap_angle(s.cam.yaw - yaw).abs() > 1e-3 {
                turned += 1;
            }
            s.update_camera(&Input::default(), dt);
            assert!(s.cam.lift == 0.0 && s.cam.dist >= HAND_BACK_ROOM, "by the wall from yaw {k}: it did not stay there");
        }
        assert!(cramped >= 4 && turned == cramped, "{cramped} yaws cramped by the wall, {turned} turned");
        // in a motor: left as it is
        let (x, z) = (205.0, -230.0);
        s.stand(x, z, 0.0);
        s.spawn_car(CarKind::Hatch, x + 3.0, z, 0.0, 0);
        s.mount_nearest();
        (s.cam.yaw, s.cam.dist, s.cam.lift) = (1.0, 2.0, 0.3);
        s.camera_hand_back();
        assert_eq!((s.cam.yaw, s.cam.dist, s.cam.lift), (1.0, 2.0, 0.3));
    }
}
