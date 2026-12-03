//! The harness's cameras (`orbit`, `photo`, `placecam`, `aerial`, `watch` (a trap, the bus, a sheep, a stray), `course cam`,
//! `stealth cam`): where each puts the camera, every frame, in place of the follow camera.
use crate::footing::{self, Asker, Hint};
use super::*;

/// Camera override: Orbit(angle from the player's facing, distance, camera height, target height)
/// or Fixed(position, target), and the others below.
#[derive(Clone, Copy)]
pub(super) enum Photo {
    Off,
    Orbit(f32, f32, f32, f32),
    Fixed([f32; 3], [f32; 3]),
    /// Tracking shot of the nearest coursing field: beside the dog, looking at dog and hare.
    Course(f32, f32),
    /// Orbit round the nearest NPC horse and trap: angle from its heading, distance, height.
    Trap(f32, f32, f32),
    /// The same round the bus.
    Bus(f32, f32, f32),
    /// The same round a sheep (by id): angle from her heading, distance, height.
    Sheep(u32, f32, f32, f32),
    /// `watch ped`: round a person on foot by id, (angle from their front, distance, height)
    Ped(u32, f32, f32, f32),
    /// The same round a stray dog (by id).
    Stray(u32, f32, f32, f32),
    /// The same round a vehicle (by id): one of the lads' bikes (`watch moto`).
    Car(u32, f32, f32, f32),
    /// High over the player looking down at them: height, how far back, compass bearing looked along (degrees).
    Aerial(f32, f32, f32),
}

struct Pos {
    x: f32,
    z: f32,
}

impl App {
    /// Puts the camera where the harness's camera (`Photo`), if one is set, has it; after the
    /// simulation, before the story's shots.
    pub(super) fn harness_camera(&mut self) {
        self.sim.parking.sight = None;
        match self.photo {
            Photo::Off => {}
            Photo::Orbit(ang, dist, h, th) => {
                // angle 0 looks at the player's face; 90 at their left side; 180 from behind
                let p = self.sim.him();
                // (on a bridge's deck, in a vehicle or on foot: the deck, not the ground under it;
                // on foot where he is drawn, `render/people.rs`)
                let y = if p.car.is_some() { p.y } else { p.y.max(footing::at(p.x, p.z, Asker::Feet, Hint::at(p.y)).y) };
                let (base, a) = (Vector3::new(p.x, y, p.z), p.heading + ang);
                self.sim.cam.target = base + Vector3::new(0.0, th, 0.0);
                self.sim.cam.pos = base + Vector3::new(a.sin() * dist, h, a.cos() * dist);
            }
            Photo::Trap(ang, dist, h) => {
                let (px, pz) = (self.sim.him().x, self.sim.him().z);
                let near = self.sim.cars().iter().filter(|c| c.is_trap() && c.driver == Driver::Ai).min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz))).map(|c| (c.x, c.z, c.h));
                if let Some((x, z, heading)) = near {
                    let (a, gy) = (heading + ang, footing::at(x, z, Asker::Walker, Hint::NONE).y);
                    self.sim.cam.target = Vector3::new(x, gy + 1.1, z);
                    self.sim.cam.pos = Vector3::new(x + a.sin() * dist, gy + h, z + a.cos() * dist);
                }
            }
            Photo::Sheep(id, ang, dist, h) => {
                if let Some((x, z, heading, scale)) = crate::animals::of(&self.sim).sheep.iter().find(|q| q.id == id).map(|c| (c.x, c.z, c.h, c.spot.scale)) {
                    let (a, gy) = (heading + ang, footing::at(x, z, Asker::Walker, Hint::NONE).y);
                    self.sim.cam.target = Vector3::new(x, gy + 0.5 * scale, z);
                    self.sim.cam.pos = Vector3::new(x + a.sin() * dist, gy + h, z + a.cos() * dist);
                }
            }
            Photo::Ped(id, ang, dist, h) => {
                if let Some((x, z, heading)) = self.sim.person(id).map(|c| (c.x, c.z, c.heading)) {
                    let (a, gy) = (heading + ang, footing::at(x, z, Asker::Walker, Hint::NONE).y);
                    self.sim.cam.target = Vector3::new(x, gy + 1.15, z);
                    self.sim.cam.pos = Vector3::new(x + a.sin() * dist, gy + h, z + a.cos() * dist);
                }
            }
            Photo::Stray(id, ang, dist, h) => {
                let dog = crate::strays::of(&self.sim).dogs().find(|d| d.id == id).map(|d| (d.x, d.z, d.h, d.scale));
                if let Some((x, z, hd, scale)) = dog {
                    let (a, gy) = (hd + ang, footing::at(x, z, Asker::Walker, Hint::NONE).y);
                    self.sim.cam.target = Vector3::new(x, gy + 0.45 * scale, z);
                    self.sim.cam.pos = Vector3::new(x + a.sin() * dist, gy + h, z + a.cos() * dist);
                }
            }
            Photo::Car(id, ang, dist, h) => {
                if let Some((x, z, heading)) = self.sim.car(id).map(|c| (c.x, c.z, c.h)) {
                    let (a, gy) = (heading + ang, footing::at(x, z, Asker::Walker, Hint::NONE).y);
                    self.sim.cam.target = Vector3::new(x, gy + 1.0, z);
                    self.sim.cam.pos = Vector3::new(x + a.sin() * dist, gy + h, z + a.cos() * dist);
                }
            }
            Photo::Bus(ang, dist, h) => {
                if let Some((cx, cz, ch)) = self.sim.bus().map(|c| (c.x, c.z, c.h)) {
                    let c = Pos { x: cx, z: cz };
                    let (a, gy) = (ch + ang, footing::at(c.x, c.z, Asker::Walker, Hint::NONE).y);
                    self.sim.cam.target = Vector3::new(c.x, gy + 1.4, c.z);
                    self.sim.cam.pos = Vector3::new(c.x + a.sin() * dist, gy + h, c.z + a.cos() * dist);
                }
            }
            Photo::Course(side, height) => {
                if let Some(i) = crate::animals::of(&self.sim).nearest_course(&self.sim) {
                    let c = &crate::animals::of(&self.sim).courses[i];
                    let (dog, hare) = (&c.dog, if c.hare_out { &c.hare } else { &c.dog });
                    // beside the line of the run, a little behind the dog, looking at the pair
                    let (ux, uz) = (c.spot.yaw.sin(), c.spot.yaw.cos());
                    let (mx, mz) = ((dog.x * 0.6 + hare.x * 0.4), (dog.z * 0.6 + hare.z * 0.4));
                    let (cx, cz) = (dog.x - uz * side - ux * 1.5, dog.z + ux * side - uz * 1.5);
                    self.sim.cam.pos = Vector3::new(cx, footing::at(cx, cz, Asker::Walker, Hint::NONE).y + height, cz);
                    self.sim.cam.target = Vector3::new(mx, footing::at(mx, mz, Asker::Walker, Hint::NONE).y + 0.45, mz);
                }
            }
            Photo::Aerial(h, back, bearing) => {
                let p = self.sim.him();
                let gy = footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y;
                // bearing 0 looks north (-z), 90 east
                let b = bearing.to_radians();
                self.sim.cam.target = Vector3::new(p.x, gy, p.z);
                self.sim.cam.pos = Vector3::new(p.x - b.sin() * back, gy + h, p.z + b.cos() * back);
            }
            Photo::Fixed(p, t) => {
                // no car left at the kerb stands in front of the lens (`sim/parking.rs`)
                self.sim.parking.sight = Some([p[0], p[2], t[0], t[2]]);
                // heights are above the ground at each point, so shots keep working on hills
                self.sim.cam.pos = Vector3::new(p[0], p[1] + footing::at(p[0], p[2], Asker::Walker, Hint::NONE).y, p[2]);
                self.sim.cam.target = Vector3::new(t[0], t[1] + footing::at(t[0], t[2], Asker::Walker, Hint::NONE).y, t[2]);
            }
        }
    }
}
