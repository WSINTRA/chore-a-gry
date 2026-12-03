//! Vehicles after him that are not the police's (`Systems::hunt`: whose they are is the
//! lister's to say): the traffic's driver chases with them as it does with a police car until
//! one is close and has him in sight, and then it boxes him in.
use super::*;

impl Sim {
    /// Whether the vehicle with this id is after him for somebody (`Systems::hunt`), and then
    /// from how near, in sight of him, it boxes him in (m).
    pub(super) fn hunt(&self, id: u32) -> Option<f32> {
        (self.systems.hunt)(self, id)
    }

    /// (`car_ai`, close to the player and in sight of him): a vehicle after him that is not the
    /// police's (`Systems::hunt`: one of Mallone's motors) does not ram. Each takes a place round
    /// him (the first gets ahead and slows, the second sits behind, the third alongside) and
    /// holds it, braking rather than touching. With the player on foot they pull up short of him
    /// and its men get out. Returns (throttle, steer, handbrake, the men get out).
    pub(super) fn box_in(&mut self, i: usize) -> (f32, f32, bool, bool) {
        let slot = self.cars[..i].iter().filter(|c| self.hunt(c.id).is_some() && !c.wreck).count();
        let (cx, cz, ch, vf, cvx, cvz) = {
            let c = &self.cars[i];
            (c.x, c.z, c.h, c.fwd(), c.vx, c.vz)
        };
        let (px, pz, pvx, pvz) = (self.player.x, self.player.z, self.player.vx, self.player.vz);
        let ps = pvx.hypot(pvz);
        let (sx, sz) = (px - cx, pz - cz);
        let sep = sx.hypot(sz).max(0.01);
        let steer_to = |tx: f32, tz: f32| (wrap_angle((tx - cx).atan2(tz - cz) - ch) * 2.4).clamp(-1.0, 1.0);
        let Some(pi) = self.player_car() else {
            // on foot: pull up eight or nine metres off, at a place of its own round him
            let a = slot as f32 * 2.2 + 0.8;
            let (tx, tz) = (px + a.sin() * 8.5, pz + a.cos() * 8.5);
            let d = (tx - cx).hypot(tz - cz);
            if d < 4.0 || sep < 9.0 {
                let stopped = vf.abs() < 1.5;
                return (if vf > 0.5 { -1.0 } else { 0.0 }, 0.0, stopped, stopped && self.cars[i].officers > 0);
            }
            let tgt = (d * 0.9).clamp(3.0, 14.0);
            return (if vf < tgt { 0.8 } else { -0.6 }, steer_to(tx, tz), false, false);
        };
        let ph = self.cars[pi].h;
        if ps < 3.0 {
            // he has stopped (or never got going): each pulls up across his car from where it
            // came, six or seven metres off, and stays there in his way
            let (ux, uz) = (sx / sep, sz / sep);
            let off = 6.5 + slot as f32 * 0.8;
            let (tx, tz) = (px - ux * off, pz - uz * off);
            let d = (tx - cx).hypot(tz - cz);
            if d < 3.5 || sep < 10.0 {
                let stopped = vf.abs() < 1.0;
                return (if vf > 0.5 { -1.0 } else { 0.0 }, 0.0, stopped, false);
            }
            let tgt = (d * 0.8).clamp(2.5, 13.0);
            return (if vf < tgt { 0.85 } else { -0.7 }, steer_to(tx, tz), false, false);
        }
        // the way he is going (the way he is pointing, at a standstill)
        let (fx, fz) = if ps > 2.0 { (pvx / ps, pvz / ps) } else { (ph.sin(), ph.cos()) };
        let (rx, rz) = (-fz, fx);
        // where this one wants to be, in his frame: metres ahead and to his right
        let (ahead, right) = [(13.0, 0.0), (-9.5, 0.0), (1.5, 3.4)][slot % 3];
        let (tx, tz) = (px + fx * ahead + rx * right, pz + fz * ahead + rz * right);
        // how far along his line this car is from its place (positive: it has to catch up)
        let along = (tx - cx) * fx + (tz - cz) * fz;
        let mine = -(sx * fx + sz * fz);
        let mut tgt = (ps + along * 0.9).clamp(0.0, 34.0);
        if slot % 3 == 0 && mine > 6.0 {
            // in front of him: slow down and make him stop
            tgt = tgt.min(ps * 0.6);
        }
        // never into him: this close and still closing, it brakes
        let closing = ((cvx - pvx) * sx + (cvz - pvz) * sz) / sep;
        let mut throttle: f32 = if vf < tgt { 1.0 } else if vf > tgt + 1.5 { -0.8 } else { 0.0 };
        if sep < 7.0 {
            tgt = tgt.min(ps + 1.0);
            throttle = if vf > tgt { -1.0 } else { throttle.min(0.4) };
            if closing > 1.2 {
                throttle = -1.0;
            }
        }
        let mut steer = steer_to(tx, tz);
        if sep < 4.6 {
            // and steers off him
            let side = if -sx * (ch.cos()) + sz * ch.sin() > 0.0 { 1.0 } else { -1.0 };
            steer = (steer + side * 0.5).clamp(-1.0, 1.0);
        }
        (throttle, steer, vf.abs() < 0.8 && ps < 1.0 && sep < 12.0, false)
    }
}
