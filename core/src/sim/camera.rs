//! The follow camera: where it sits behind the player, on foot or driving. Moved out of `sim.rs` as
//! it was (AGILE.md 10.1).
//!
//! It frames him by rule (`Framing`, harness/tasks/animation.md AN15; the conventions of
//! docs/animation/research/techniques.md, section 12), each of them an offset of what it looks at
//! from where he is, never a lag behind him: on foot it looks a little ahead of him the way he is
//! going, more the faster he goes; it comes down and in when he crouches; it does not go up and
//! down with a hop; and what it looks at is never further from him than a cap, which shrinks
//! as the camera is pushed in on him (against a wall he stayed in the picture's middle no
//! longer: the look over his shoulder was the same half metre from a metre away). Driving, it sits
//! closer while the motor stands or crawls and is where it always was at speed (`chase`). With
//! the rule off (`compare::Rule::Camera`: `rule camera 0`, `?camera=0`) it is fixed to him as it
//! was, to compare in play.
use crate::footing::{self, Asker, Hint};
use super::*;

impl Sim {
    /// The follow camera is pointed along a heading, and goes on from there by itself: he
    /// has been put somewhere, or turned to something.
    pub(crate) fn look_along(&mut self, yaw: f32) {
        self.cam.yaw = yaw;
    }

    /// The follow camera looks down by this much (radians), and goes on from there by itself.
    pub(crate) fn tilt(&mut self, pitch: f32) {
        self.cam.pitch = pitch;
    }

    /// How far behind him the follow camera sits, metres, and how much higher than its tilt it
    /// looks down from for want of room there: what the tests of its framing judge.
    #[cfg(test)]
    pub(crate) fn follow_room(&self) -> (f32, f32) {
        (self.cam.dist, self.cam.lift)
    }

    /// The middle of his head, about: over his feet on foot (lower crouched), above his
    /// shoulders along his trunk knocked down; none in a vehicle. How near the picture is taken
    /// to it is the snapshot's `cam_head`.
    pub(crate) fn head(&self) -> Option<V3> {
        let p = &self.player;
        if p.car.is_some() {
            return None;
        }
        Some(match p.rag.as_ref() {
            Some(rd) => {
                let (chest, hips) = (rd.chest(), rd.hips());
                let up = chest - hips;
                chest + up / up.norm().max(1e-3) * 0.2
            }
            None => v3(p.x, p.y + if p.moves.crouch { 1.15 } else { 1.62 }, p.z),
        })
    }

    /// The camera is shaken at least this hard, dying away as any shake does.
    pub(crate) fn shake(&mut self, k: f32) {
        self.cam.shake = self.cam.shake.max(k);
    }

    /// The picture is taken from here until the camera is next moved (by the follow camera in
    /// the next step, if nobody gives another): whoever has the picture for the frame says
    /// where from, at what and through what lens. The last to say in a frame has it.
    pub(crate) fn frame(&mut self, shot: Shot) {
        self.cam.pos = shot.pos;
        self.cam.target = shot.target;
        self.cam.fov = shot.fov;
    }
}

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
    /// What the framing rules keep from frame to frame.
    pub(crate) framing: Framing,
}

/// The framing rules on foot (the module's notes): what they keep from frame to frame.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Framing {
    /// how far ahead of him, over the ground, the camera looks (metres: x, z)
    lead: (f32, f32),
    /// how far it has come down and in for a crouch, 0..1
    low: f32,
    /// the height it takes him to stand at (in a hop: where he left the ground)
    floor: Option<f32>,
    /// he has been off the ground, and it has not yet come to where he landed
    hop: bool,
}

/// It looks this many seconds of his travel ahead of him, `LEAD_MOST` metres at most, and takes
/// up a change of his travel at this rate (the share of it a second).
const LEAD_S: f32 = 0.1;
const LEAD_MOST: f32 = 0.8;
const LEAD_RATE: f32 = 4.0;
/// Crouched it looks this much lower and sits this much closer, there in this many seconds.
const LOW_DOWN: f32 = 0.4;
const LOW_IN: f32 = 1.0;
const LOW_T: f32 = 0.4;
/// In the air he may be this far above and this far below the height it has him at before it
/// follows; landed, it comes to where he stands at this rate (the share of what is left a second).
const HOP: (f32, f32) = (1.3, 0.4);
const HOP_RATE: f32 = 10.0;
/// What it looks at is never further from him over the ground than this, metres, with the
/// camera all the way out; nearer, than the same share of that (`update_camera`). A camera
/// nearer him than `CLOSE.1` m begins to look lower, by `CLOSE_DOWN` at `CLOSE.0` m and nearer:
/// from there his head and his hips are not both in a picture that looks at his head.
const CAP: f32 = 1.1;
const CLOSE: (f32, f32) = (1.2, 3.0);
const CLOSE_DOWN: f32 = 0.35;

impl Framing {
    /// On foot this frame: how much higher or lower than his own height it looks, how much
    /// closer it sits, and how far ahead of him over the ground it looks (x, z).
    fn on_foot(&mut self, p: &Player, dt: f32) -> (f32, f32, (f32, f32)) {
        let m = &p.moves;
        // a hop: the height it has him at stays where he left the ground, within `HOP`; landed,
        // it comes to where he stands. On the ground otherwise it is where his feet are, exactly
        let mut floor = self.floor.filter(|f| (f - p.y).abs() < 6.0).unwrap_or(p.y);
        if m.state == moves::Move::Air && !m.swim {
            self.hop = true;
            floor = floor.clamp(p.y - HOP.0, p.y + HOP.1);
        } else if self.hop && !m.swim {
            floor += (p.y - floor) * (1.0 - (-dt * HOP_RATE).exp());
            if (p.y - floor).abs() < 0.01 {
                (floor, self.hop) = (p.y, false);
            }
        } else {
            (floor, self.hop) = (p.y, false);
        }
        self.floor = Some(floor);
        // crouched: down and in, eased over `LOW_T` and back
        let to = if m.crouch && !m.swim { 1.0 } else { 0.0 };
        self.low += (to - self.low).clamp(-dt / LOW_T, dt / LOW_T);
        let low = crate::math::smooth01(self.low);
        // ahead of him the way he is going (the ground velocity he carries), more the faster
        let v = m.vx.hypot(m.vz);
        let k = if v > 0.3 { (LEAD_S * v).min(LEAD_MOST) / v } else { 0.0 };
        let take = 1.0 - (-dt * LEAD_RATE).exp();
        self.lead.0 += (m.vx * k - self.lead.0) * take;
        self.lead.1 += (m.vz * k - self.lead.1) * take;
        (floor - p.y - LOW_DOWN * low, LOW_IN * low, self.lead)
    }
}

/// How far behind a motor the camera sits: `h` its height (`Spec::h`), `speed` m/s. With the
/// framing rules it is three quarters as far while the motor stands or crawls (he is a sixth
/// of the picture's height getting in and out, not an eighth) and where it always was from
/// 12 m/s up.
pub(crate) fn chase(h: f32, speed: f32, rules: bool) -> f32 {
    let far = 8.5 + h * 1.5 + speed * 0.07;
    if rules {
        far * (0.76 + 0.24 * crate::math::smooth(speed, 3.0, 12.0))
    } else {
        far
    }
}

/// How far the follow camera keeps from anything solid (the reach of its near plane, and a
/// little), and how close it may come to what it looks at.
const CAM_R: f32 = 0.3;
const CAM_MIN: f32 = 0.6;
/// With the rule `crowdcam`: the room it wants clear of people behind what it looks at before it
/// will look from no higher (else it goes up and over them), metres; and the least it looks down
/// on him knocked down (radians: from lower it looked up from under his chin).
const CROWD_ROOM: f32 = 2.2;
const DOWN_PITCH: f32 = 0.3;

impl Sim {
    pub(super) fn update_camera(&mut self, inp: &Input, dt: f32) {
        let cam = &mut self.cam;
        cam.yaw = wrap_angle(cam.yaw - inp.mdx * 0.0024);
        cam.pitch = (cam.pitch + inp.mdy * 0.0020).clamp(-0.25, 1.25);
        cam.idle = if inp.mdx.abs() + inp.mdy.abs() > 0.5 { 0.0 } else { cam.idle + dt };
        cam.shake = (cam.shake - dt * 1.6).max(0.0);
        let p = &self.player;
        let rules = crate::compare::on(crate::compare::Rule::Camera);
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
            want = chase(c.kind.spec().h, c.speed(), rules);
            target = v3(c.x, c.y() + 1.5 + c.kind.spec().h * 0.5, c.z);
            if cam.idle > 1.2 && vf > 3.0 {
                cam.yaw = lerp_angle(cam.yaw, c.h, 2.6 * dt);
                cam.pitch += (0.26 - cam.pitch) * (1.5 * dt).min(1.0);
            }
        }
        let on_foot = !in_car && self.player.rag.is_none();
        let (mut lead, mut far) = (V3::zeros(), 0.0);
        if on_foot && rules {
            // the framing rules on foot (`Framing`): the height it has him at, a crouch, and a
            // lead the way he is going
            let (up, closer, ahead) = cam.framing.on_foot(p, dt);
            target.y += up;
            want -= closer;
            far = ahead.0.hypot(ahead.1);
            if far > 0.02 {
                lead = v3(ahead.0 / far, 0.0, ahead.1 / far);
            }
        } else {
            cam.framing = Framing::default();
        }
        let crowd = crate::compare::on(crate::compare::Rule::Crowdcam);
        let (yaw, mut pitch, dist_was) = (cam.yaw, cam.pitch, cam.dist);
        if crowd && p.rag.is_some() && !in_car {
            // (knocked down, it looks down on him: what it looks at is low over the ground, and
            // a level camera sat on the grass under his chin)
            pitch = pitch.max(DOWN_PITCH);
        }
        // What it looks at on foot, for a camera `near` of its full distance from him (1: all
        // the way out): from his own point, ahead of him as far as there is room that way, and
        // over the shoulder as far as there is room beside him (against a wall on that side
        // the point looked at came inside it, and the camera with it). The cap: he is to sit
        // no further from the middle of the picture than he does with the camera all the way
        // out, so those offsets are no more than `near` of what they are then (and of `CAP`),
        // and a camera too close to have his head and his hips both in the picture looks lower.
        let him = target;
        let aim = |near: f32, want: f32, rules: bool| {
            let mut t = him;
            let k = if rules { near } else { 1.0 };
            if rules {
                t.y -= CLOSE_DOWN * (1.0 - crate::math::smooth(near * want, CLOSE.0, CLOSE.1));
                if far > 0.02 {
                    let room = self.world.cast_sphere(t, lead, far * k + CAM_R, CAM_R).map_or(far * k, |x| (x - 0.05).clamp(0.0, far * k));
                    t += lead * room;
                }
            }
            let side = v3(-yaw.cos(), 0.0, yaw.sin());
            let room = self.world.cast_sphere(t, side, 0.55 * k + CAM_R, CAM_R).map_or(0.55 * k, |x| (x - 0.05).clamp(0.0, 0.55 * k));
            t += side * room;
            if rules {
                let (ox, oz) = (t.x - him.x, t.z - him.z);
                let off = ox.hypot(oz);
                if off > CAP * k {
                    (t.x, t.z) = (him.x + ox * CAP * k / off, him.z + oz * CAP * k / off);
                }
            }
            t
        };
        if on_foot {
            target = aim(1.0, want, rules);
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
        let at = |pitch: f32| v3(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos());
        // How the camera fits behind what it looks at: how much higher it must look from
        // (after `lift_was`), which way it is from there, and how far.
        let fit = |target: V3, lift_was: f32| {
            // (and of the ground: on the moor's steep sides the hillside behind or beside him
            // rose between the camera and him, and the camera, kept above the ground where it
            // stood, looked at him through the slope)
            let cast = |d: V3| self.world.cast_sphere(target, d, want, CAM_R).unwrap_or(want).min(ground_cast(target, d, want));
            // (and of the people about: a constable walking him in stood in the lens. How far
            // along `dir` it may go, up to `upto`, short of anyone standing in the way)
            let people = |dir: V3, upto: f32| {
                let mut dist = upto;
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
                dist
            };
            const LIFTS: [f32; 5] = [0.0, 0.3, 0.6, 0.9, 1.2];
            let room = |lift: f32| cast(at((pitch + lift).min(1.45)));
            // with the rule `crowdcam` people are not walls: it looks from as much higher as
            // leaves `CROWD_ROOM` (or what the walls leave, if less) clear of them, up and over
            // a crowd at his back; if no height does, from the highest the walls allow
            let clear = |lift: f32| {
                let r = room(lift);
                r >= CAM_MIN && (!crowd || people(at((pitch + lift).min(1.45)), r) >= r.min(CROWD_ROOM))
            };
            let need = LIFTS.into_iter().find(|l| clear(*l)).or_else(|| if crowd { LIFTS.into_iter().rev().find(|l| room(*l) >= CAM_MIN) } else { None }).unwrap_or(0.0);
            let lift = if need >= lift_was { need } else { lift_was + (need - lift_was) * (1.5 * dt).min(1.0) };
            let dir = at((pitch + lift).min(1.45));
            // (people bring it in no nearer than `CROWD_ROOM` with the rule: there, it has gone
            // up as far as it may, and is over their heads)
            let w = cast(dir).max(0.15);
            let dist = if crowd { people(dir, w).max(w.min(CROWD_ROOM)) } else { people(dir, w) };
            // (in at once, back out gently)
            let dist = if dist < dist_was || dist_was <= 0.0 { dist } else { dist_was + (dist - dist_was) * (2.5 * dt).min(1.0) };
            (lift, dir, dist)
        };
        let (mut lift, mut dir, mut dist) = fit(target, cam.lift);
        if on_foot && rules && dist < 0.9 * want {
            // (closer than all the way out: what it looks at is fitted to that, and the camera
            // behind that. Where there is no room for the camera at all, or it would have to
            // look down from higher to fit, it looks at what it always did, with no lead: an
            // offset a metre long is no use to a camera half a metre away)
            let nearer = aim(dist / want, want, true);
            let again = fit(nearer, cam.lift);
            if dist >= CAM_MIN && again.0 <= lift + 1e-3 && again.2 >= CAM_MIN {
                target = nearer;
                (lift, dir, dist) = again;
            } else {
                target = aim(1.0, want, false);
                (lift, dir, dist) = fit(target, cam.lift);
            }
        }
        cam.lift = lift;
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

/// A camera as `Sim::in_sight` reads it.
struct Seen {
    pos: crate::math::V3,
    target: crate::math::V3,
    fov: f32,
}

/// How far off anything is drawn, metres (the horses' `render::traps::HORSE_VIEW`, the people's
/// a little more): beyond it nothing pops in or out in view.
const SIGHT: f32 = 230.0;

impl Sim {
    /// Whether something at (`x`, `z`), `r` metres about, may be in the picture: within drawing
    /// distance and ahead of the camera (with room for a wide screen), or so close to it that a
    /// turn would show it. Walls are not counted: behind a house is still in sight. Things that
    /// should not pop in or out in view (the cob going off his tether, a scene's people and props
    /// coming and going) wait until this is false.
    pub(crate) fn in_sight(&self, x: f32, z: f32, r: f32) -> bool {
        // (the camera the last frame was drawn from: a story shot's, or the follow camera as it
        // was then, not as a later sub-step of the simulation has moved it)
        let (pos, target, fov) = self.view.unwrap_or((self.cam.pos, self.cam.target, self.cam.fov));
        let c = Seen { pos, target, fov };
        let (dx, dz) = (x - c.pos.x, z - c.pos.z);
        let d = dx.hypot(dz);
        if d < r + 8.0 {
            return true;
        }
        if d > SIGHT + r {
            return false;
        }
        let f = c.target - c.pos;
        let flat = f.x.hypot(f.z);
        // looking (nearly) straight down, everything round about is in the picture
        if flat < 0.5 * f.norm() {
            return true;
        }
        // half the width of the picture at its widest (21:9), plus the thing's own size and a margin
        let half = ((c.fov * 0.5).tan() * 2.4).atan() + (r / d).min(1.0).asin() + 0.15;
        let cos = (dx * f.x + dz * f.z) / (d * flat);
        half >= PI || cos > half.cos()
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

    /// Behind a motor the camera is where it always was from 12 m/s up, and three quarters as
    /// far while it stands; with the rule off, where it always was at every speed.
    #[test]
    fn behind_a_motor_the_camera_is_closer_only_while_it_stands_or_crawls() {
        for h in [0.52f32, 0.56, 0.75, 0.9, 1.14] {
            for v in [12.0f32, 20.0, 31.0, 45.0] {
                assert_eq!(chase(h, v, true), chase(h, v, false), "height {h} at {v} m/s");
                assert_eq!(chase(h, v, false), 8.5 + h * 1.5 + v * 0.07);
            }
            assert!((chase(h, 0.0, true) / chase(h, 0.0, false) - 0.76).abs() < 1e-6);
            // (no step in it as it gathers speed)
            let mut was = chase(h, 0.0, true);
            for k in 1..=120 {
                let d = chase(h, k as f32 * 0.1, true);
                assert!(d >= was && d - was < 0.08, "height {h} at {} m/s: {was} to {d}", k as f32 * 0.1);
                was = d;
            }
        }
    }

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
        let lamp = s.world.cells.values().flat_map(|c| c.colliders.iter())
            .filter(|k| (k.max_x - k.min_x - 0.32).abs() < 0.01 && k.h - ground_y(k.min_x, k.min_z) > 6.0)
            .map(|k| ((k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5))
            .min_by(|a, b| (a.0 + 496.0).hypot(a.1 + 573.0).total_cmp(&(b.0 + 496.0).hypot(b.1 + 573.0)))
            .unwrap();
        let wall = s.world.cells.values().flat_map(|c| c.obbs.iter())
            .filter(|o| o.hx > 4.0 && o.hz > 3.0 && o.h - ground_y(o.cx, o.cz) > 6.0)
            .min_by(|a, b| (a.cx + 496.0).hypot(a.cz + 573.0).total_cmp(&(b.cx + 496.0).hypot(b.cz + 573.0)))
            .map(|o| (o.cx + o.az * (o.hz + 0.45), o.cz - o.ax * (o.hz + 0.45)))
            .unwrap();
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
        let wall = s.world.cells.values().flat_map(|c| c.obbs.iter())
            .filter(|o| o.hx > 4.0 && o.hz > 3.0 && o.h - ground_y(o.cx, o.cz) > 6.0)
            .min_by(|a, b| (a.cx + 496.0).hypot(a.cz + 573.0).total_cmp(&(b.cx + 496.0).hypot(b.cz + 573.0)))
            .map(|o| (o.cx + o.az * (o.hz + 0.45), o.cz - o.ax * (o.hz + 0.45)))
            .unwrap();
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
