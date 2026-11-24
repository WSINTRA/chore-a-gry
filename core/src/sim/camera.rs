//! The follow camera: where it sits behind the player, on foot or driving. Moved out of `sim.rs` as
//! it was (AGILE.md 10.1).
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
}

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
            target = v3(c.x, road_y(c.x, c.z, c.upper) + 1.5 + c.kind.spec().h * 0.5, c.z);
            if cam.idle > 1.2 && vf > 3.0 {
                cam.yaw = lerp_angle(cam.yaw, c.h, 2.6 * dt);
                cam.pitch += (0.26 - cam.pitch) * (1.5 * dt).min(1.0);
            }
        }
        if !in_car && self.player.rag.is_none() {
            // over the shoulder
            target += v3(-cam.yaw.cos(), 0.0, cam.yaw.sin()) * 0.55;
        }
        // STEALTH HOOK: under a roof (the warehouse, `docks.rs`) the camera comes in closer and
        // stays under the ceiling
        let roof = if in_car { None } else { crate::docks::ceiling(target.x, target.z).map(|c| ground_y(target.x, target.z) + c - 0.35) };
        if roof.is_some() {
            want = want.min(3.6);
        }
        let dir = v3(-cam.yaw.sin() * cam.pitch.cos(), cam.pitch.sin(), -cam.yaw.cos() * cam.pitch.cos());
        let mut dist = want;
        if let Some(t) = self.world.ray_boxes(target, dir, want + 0.4) {
            dist = (t - 0.4).max(0.8);
        }
        if let Some(top) = roof {
            if dir.y > 1e-3 && target.y + dir.y * dist > top {
                dist = ((top - target.y) / dir.y).max(0.6);
            }
        }
        let mut pos = target + dir * dist;
        let floor = ground_y(pos.x, pos.z) + 0.35;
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
}
