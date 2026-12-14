//! Verlet ragdoll: eight points (shoulders, hips, hands, feet) joined by distance constraints.
//! Used when a character is knocked down or killed, so bodies tumble, slide off cars and settle
//! against walls instead of playing a canned animation.
use crate::footing::{self, Asker, Hint};
use crate::math::{V3, v3};
use crate::world::World;
use crate::math::Rng;

pub mod fall;

pub const S_L: usize = 0;
pub(crate) const S_R: usize = 1;
pub(crate) const H_L: usize = 2;
pub(crate) const H_R: usize = 3;
pub(crate) const HAND_L: usize = 4;
pub(crate) const HAND_R: usize = 5;
pub(crate) const FOOT_L: usize = 6;
pub(crate) const FOOT_R: usize = 7;

/// Standing pose in model space (x = left, y = up, z = forward).
const LOCAL: [[f32; 3]; 8] = [
    [0.30, 1.45, 0.0],
    [-0.30, 1.45, 0.0],
    [0.13, 0.82, 0.0],
    [-0.13, 0.82, 0.0],
    [0.38, 0.80, 0.05],
    [-0.38, 0.80, 0.05],
    [0.13, 0.03, 0.0],
    [-0.13, 0.03, 0.0],
];
const LINKS: [(usize, usize); 10] = [(0, 1), (2, 3), (0, 2), (1, 3), (0, 3), (1, 2), (0, 4), (1, 5), (2, 6), (3, 7)];
/// Pairs that may not get closer than the given distance (keeps limbs from folding through the torso).
const MINS: [(usize, usize, f32); 6] = [(6, 7, 0.22), (0, 6, 0.95), (1, 7, 0.95), (4, 2, 0.22), (5, 3, 0.22), (4, 5, 0.25)];
const POINT_R: f32 = 0.1;

/// What a ragdoll needs to know about a vehicle.
#[derive(Clone, Copy)]
pub struct CarSnap {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) sh: f32,
    pub(crate) ch: f32,
    pub(crate) off: f32,
    pub(crate) rad: f32,
    pub(crate) vx: f32,
    pub(crate) vz: f32,
    pub(crate) top: f32,
    /// Half its length and half its width: its footprint, a rectangle about its middle (the
    /// three circles leave its corners open).
    pub(crate) hl: f32,
    pub(crate) hw: f32,
}

impl CarSnap {
    /// The push that puts a point of radius `r` at `p` out of the car's footprint, if it is in
    /// it and under its roof: out through the nearest side or end.
    fn out_of(&self, p: V3, r: f32) -> Option<(f32, f32)> {
        if p.y > self.top {
            return None;
        }
        let (dx, dz) = (p.x - self.x, p.z - self.z);
        let (f, l) = (dx * self.sh + dz * self.ch, dx * self.ch - dz * self.sh);
        let (pf, pl) = (self.hl + r - f.abs(), self.hw + r - l.abs());
        if pf <= 0.0 || pl <= 0.0 {
            return None;
        }
        // (along its length is (sh, ch); across it, to its left in `l`, is (ch, -sh))
        Some(if pf < pl { (self.sh * pf * f.signum(), self.ch * pf * f.signum()) } else { (self.ch * pl * l.signum(), -self.sh * pl * l.signum()) })
    }
}

/// Where the head is drawn on a body: along the trunk from the hips (`render::pose_ragdoll`),
/// its middle this far out; and how big it is to walls and cars.
const HEAD: f32 = 0.78;
const HEAD_R: f32 = 0.12;

pub struct Ragdoll {
    pub(crate) p: [V3; 8],
    prev: [V3; 8],
    len: [f32; 10],
    /// Minimum time left before the character may get back up.
    pub(crate) t: f32,
    /// How long the body has been lying still.
    pub(crate) rest: f32,
    pub(crate) frozen: bool,
    ldt: f32,
    /// A knockdown by fists, played as a pose (`fall.rs`): while it is set the points are put
    /// where the pose has him, not left to the physics. A car, or a blow to him lying there
    /// (`impulse`), hands him back to the physics.
    pub(crate) script: Option<fall::Fall>,
}

impl Ragdoll {
    pub fn new(x: f32, y: f32, z: f32, heading: f32, vel: V3, rng: &mut Rng) -> Self {
        let (s, c) = (heading.sin(), heading.cos());
        let mut p = [v3(0.0, 0.0, 0.0); 8];
        for (i, l) in LOCAL.iter().enumerate() {
            // model +x (left) maps to world (cos, 0, -sin); +z (forward) to (sin, 0, cos)
            p[i] = v3(x + l[0] * c + l[2] * s, y + l[1], z - l[0] * s + l[2] * c);
        }
        // no point starts in the ground: the feet (3 cm up, their radius 10 cm) were pushed out of
        // it on the first step with nothing taken off their speed, which the integration read as
        // 4 m/s upwards, and a man punched down was flung feet first a metre into the air (P37,
        // the dealer at the horse fair). The whole body is raised, so its proportions hold.
        let lift = p.iter().map(|q| footing::at(q.x, q.z, Asker::Walker, Hint::NONE).y + POINT_R - q.y).fold(0.0f32, f32::max);
        for q in p.iter_mut() {
            q.y += lift;
        }
        let mut len = [0.0; 10];
        for (k, (a, b)) in LINKS.iter().enumerate() {
            len[k] = (p[*a] - p[*b]).norm();
        }
        let dt = 1.0 / 60.0;
        let mut prev = p;
        let sp = vel.norm();
        for i in 0..8 {
            // upper body leads, feet drag: gives a tumble instead of a rigid slide
            let k = match i {
                S_L | S_R => 1.25,
                HAND_L | HAND_R => 1.4,
                H_L | H_R => 1.0,
                _ => 0.65,
            };
            let jitter = v3(rng.range(-1.0, 1.0), rng.range(-0.3, 1.0), rng.range(-1.0, 1.0)) * (0.9 + sp * 0.12);
            prev[i] = p[i] - (vel * k + jitter) * dt;
        }
        Self { p, prev, len, t: 0.0, rest: 0.0, frozen: false, ldt: dt, script: None }
    }

    pub fn hips(&self) -> V3 {
        (self.p[H_L] + self.p[H_R]) * 0.5
    }

    pub fn chest(&self) -> V3 {
        (self.p[S_L] + self.p[S_R]) * 0.5
    }

    /// The middle of the head as it is drawn: along the trunk from the hips.
    fn head(p: &[V3; 8]) -> V3 {
        let hips = (p[H_L] + p[H_R]) * 0.5;
        let up = ((p[S_L] + p[S_R]) * 0.5 - hips).try_normalize(1e-5).unwrap_or_else(V3::y);
        hips + up * HEAD
    }

    /// The push that puts the head out of walls and vehicles, if it is in one.
    fn head_out(p: &[V3; 8], world: &World, cars: &[CarSnap]) -> Option<(f32, f32)> {
        let h = Self::head(p);
        let (mut x, mut z) = (h.x, h.z);
        world.collide_circle_at(&mut x, &mut z, HEAD_R, h.y - HEAD_R);
        for c in cars {
            if let Some((dx, dz)) = c.out_of(v3(x, h.y, z), HEAD_R) {
                x += dx;
                z += dz;
            }
        }
        let d = (x - h.x, z - h.z);
        (d.0.hypot(d.1) > 1e-4).then_some(d)
    }

    /// Whether a vehicle stands over any of it (a body left lying is woken by one that comes
    /// onto it, to be put out from under it).
    pub fn under(&self, cars: &[CarSnap]) -> bool {
        cars.iter().any(|c| (c.x - self.p[H_L].x).abs() < 5.0 && (c.z - self.p[H_L].z).abs() < 5.0 && self.p.iter().chain(std::iter::once(&Self::head(&self.p))).any(|q| c.out_of(*q, POINT_R).is_some()))
    }

    /// Facing direction recovered from the torso, used when the character stands back up.
    pub fn heading(&self) -> f32 {
        let up = self.chest() - self.hips();
        let left = self.p[S_L] - self.p[S_R];
        let mut f = left.cross(&up);
        if f.x.hypot(f.z) < 0.05 {
            // lying flat: face where the head points
            f = up;
        }
        f.x.atan2(f.z)
    }

    /// One step of a knockdown played as a pose: the points go where the pose has him, his hips
    /// kept out of walls. Says false (and lets the physics have him from where he is) when a
    /// car comes into him.
    fn scripted(&mut self, world: &World, cars: &[CarSnap], dt: f32) -> bool {
        let Some(mut f) = self.script else { return false };
        f.age += dt;
        let body = f.body(self.t);
        let (mut x, mut z) = f.hips_at(&body);
        let (x0, z0) = (x, z);
        if world.collide_circle(&mut x, &mut z, 0.3).is_some() {
            f.push.0 += x - x0;
            f.push.1 += z - z0;
        }
        let gy = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        let mut pts = f.points(&body, gy);
        // and the rest of him, his head and shoulders above all: lying back against a wall, they
        // were in it (the hips alone were kept out). The whole figure is moved by the deepest
        // push any part of it needs, a few times over for a corner
        for _ in 0..3 {
            let mut push = Self::head_out(&pts, world, &[]).unwrap_or((0.0, 0.0));
            for q in &pts {
                let (mut qx, mut qz) = (q.x, q.z);
                world.collide_circle_at(&mut qx, &mut qz, POINT_R, q.y - POINT_R);
                if (qx - q.x).hypot(qz - q.z) > push.0.hypot(push.1) {
                    push = (qx - q.x, qz - q.z);
                }
            }
            if push.0.hypot(push.1) < 1e-4 {
                break;
            }
            f.push.0 += push.0;
            f.push.1 += push.1;
            let (x, z) = f.hips_at(&body);
            pts = f.points(&body, footing::at(x, z, Asker::Walker, Hint::NONE).y);
        }
        let hit = cars.iter().any(|c| {
            c.vx.hypot(c.vz) > 1.0
                && pts.iter().any(|p| p.y < c.top && [1.0f32, 0.0, -1.0].iter().any(|s| (p.x - c.x - c.sh * c.off * s).hypot(p.z - c.z - c.ch * c.off * s) < c.rad + POINT_R))
        });
        self.ldt = dt;
        if hit {
            self.script = None;
            self.prev = self.p;
            return false;
        }
        self.p = pts;
        self.prev = pts;
        // (he gets up when his time is up, not when he has stopped moving)
        self.rest = 1.0;
        self.script = Some(f);
        true
    }

    pub fn impulse(&mut self, v: V3) {
        self.script = None;
        for i in 0..8 {
            self.prev[i] -= v * self.ldt;
        }
        self.rest = 0.0;
        self.frozen = false;
    }

    pub fn step(&mut self, world: &World, cars: &[CarSnap], dt: f32) {
        if self.script.is_some() && self.scripted(world, cars, dt) {
            return;
        }
        let ratio = (dt / self.ldt).clamp(0.4, 2.5);
        self.ldt = dt;
        let g = v3(0.0, -19.0, 0.0) * dt * dt;
        for i in 0..8 {
            let v = (self.p[i] - self.prev[i]) * ratio * 0.992;
            self.prev[i] = self.p[i];
            self.p[i] += v + g;
        }
        for _ in 0..6 {
            for (k, (a, b)) in LINKS.iter().enumerate() {
                let d = self.p[*b] - self.p[*a];
                let l = d.norm().max(1e-5);
                let c = d * ((l - self.len[k]) / l * 0.5);
                self.p[*a] += c;
                self.p[*b] -= c;
            }
            for (a, b, m) in MINS.iter() {
                let d = self.p[*b] - self.p[*a];
                let l = d.norm().max(1e-5);
                if l < *m {
                    let c = d * ((l - *m) / l * 0.5);
                    self.p[*a] += c;
                    self.p[*b] -= c;
                }
            }
            for i in 0..8 {
                let gy = footing::at(self.p[i].x, self.p[i].z, Asker::Walker, Hint::NONE).y + POINT_R;
                if self.p[i].y < gy {
                    self.p[i].y = gy;
                }
            }
        }
        let mut energy = 0.0;
        for i in 0..8 {
            let gy = footing::at(self.p[i].x, self.p[i].z, Asker::Walker, Hint::NONE).y + POINT_R;
            if self.p[i].y <= gy + 0.002 {
                // ground friction and a little bounce loss
                self.prev[i].x = self.p[i].x - (self.p[i].x - self.prev[i].x) * 0.82;
                self.prev[i].z = self.p[i].z - (self.p[i].z - self.prev[i].z) * 0.82;
                if self.prev[i].y > self.p[i].y {
                    self.prev[i].y = self.p[i].y + (self.prev[i].y - self.p[i].y) * 0.25;
                }
            }
            // walls, trees, lamp posts
            let (mut x, mut z) = (self.p[i].x, self.p[i].z);
            if world.collide_circle(&mut x, &mut z, POINT_R + 0.04).is_some() {
                self.prev[i].x = x - (self.p[i].x - self.prev[i].x) * -0.2;
                self.prev[i].z = z - (self.p[i].z - self.prev[i].z) * -0.2;
                self.p[i].x = x;
                self.p[i].z = z;
            }
            // vehicles shove the body along
            for c in cars {
                if self.p[i].y > c.top || (c.x - self.p[i].x).abs() > 5.0 || (c.z - self.p[i].z).abs() > 5.0 {
                    continue;
                }
                for s in [1.0f32, 0.0, -1.0] {
                    let (qx, qz) = (c.x + c.sh * c.off * s, c.z + c.ch * c.off * s);
                    let (dx, dz) = (self.p[i].x - qx, self.p[i].z - qz);
                    let d = dx.hypot(dz);
                    let r = c.rad + POINT_R;
                    if d < r && d > 1e-4 {
                        self.p[i].x = qx + dx / d * r;
                        self.p[i].z = qz + dz / d * r;
                        let vn = c.vx * dx / d + c.vz * dz / d;
                        if vn > 0.0 {
                            self.prev[i].x = self.p[i].x - c.vx * dt * 1.02;
                            self.prev[i].z = self.p[i].z - c.vz * dt * 1.02;
                            if vn > 4.0 {
                                self.prev[i].y = self.p[i].y - (1.5 + vn * 0.1) * dt;
                            }
                        }
                    }
                }
                // and, from one stood still, out of the corners of its footprint, which the
                // circles leave open (a body lay half in a panda car's bonnet); one moving shoves
                // it along by its circles, as before
                if let Some((dx, dz)) = c.out_of(self.p[i], POINT_R).filter(|_| c.vx.hypot(c.vz) < 1.0) {
                    self.p[i].x += dx;
                    self.p[i].z += dz;
                    self.prev[i].x += dx;
                    self.prev[i].z += dz;
                }
            }
            energy += (self.p[i] - self.prev[i]).norm();
        }
        // the head, which is no point of its own: out of walls and vehicles with the shoulders
        // it hangs from (it lay in the wall of a house he was knocked down against)
        if let Some((dx, dz)) = Self::head_out(&self.p, world, cars) {
            for i in [S_L, S_R] {
                self.p[i].x += dx;
                self.p[i].z += dz;
                self.prev[i].x += dx;
                self.prev[i].z += dz;
            }
        }
        if energy / dt.max(1e-4) < 2.4 {
            self.rest += dt;
        } else {
            self.rest = 0.0;
        }
    }
}

#[cfg(test)]
mod tests;
