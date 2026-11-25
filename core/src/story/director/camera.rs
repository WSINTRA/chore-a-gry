//! The story's camera: a lens as a field of view, the subject of a shot, and where the camera is
//! for a cut scene's shot and for a talk. Moved out of `director.rs` as it was (AGILE.md 10.3).
use super::*;

/// Vertical field of view of a lens on a 35 mm frame (24 mm tall).
pub(crate) fn lens_fov(mm: f32) -> f32 {
    2.0 * (12.0 / mm.clamp(8.0, 400.0)).atan()
}

/// The game's own camera: 58 degrees.
pub const GAME_FOV: f32 = 58.0 * PI / 180.0;

impl Director {
    /// Where a subject is: (x, z, heading, height of its middle above the ground).
    pub(super) fn subject(&self, sim: &Sim, id: &str) -> Option<(f32, f32, f32, f32)> {
        if id == "ladjo" {
            if let Some(i) = sim.player_car() {
                // where he sits
                let c = &sim.cars[i];
                // (at the wheel, or a passenger: beside the driver, or on a bus in the saloon)
                let s = if c.driver == crate::sim::Driver::Player { crate::sim::seat_local(c.kind) } else { crate::sim::passenger_local(c.kind) };
                let (x, z) = c.local(s.0, s.1);
                return Some((x, z, c.h, s.2 + 0.1));
            }
            return Some((sim.player.x, sim.player.z, sim.player.heading, 1.0));
        }
        if let Some((x, z, h)) = self.actor_pos(sim, id) {
            let pose = self.run.as_ref().and_then(|r| r.actors.iter().find(|a| a.cast == id)).map(|a| a.pose);
            // (sat on the ground his middle is lower still than on a seat)
            let mid = match pose {
                Some(Pose::SitGround) => 0.42,
                Some(p) if p.sat() => 0.75,
                _ => 1.0,
            };
            return Some((x, z, h, mid));
        }
        if let Some(vid) = self.vehicle(id) {
            if let Some(c) = sim.cars.iter().find(|c| c.id == vid) {
                return Some((c.x, c.z, c.h, 1.0));
            }
        }
        self.mark(id).map(|(x, z, h)| (x, z, h, 1.0))
    }

    pub(super) fn cut_camera(&mut self, sim: &Sim, c: &CutRun) {
        let Some((t0, s)) = &c.shot else { return };
        let k = ease((c.t - t0) / s.dur.max(0.01));
        self.camera = self.shot_camera(sim, s, k);
    }

    /// The camera of a shot, `k` of the way through its move.
    pub(crate) fn shot_camera(&self, sim: &Sim, s: &Shot, k: f32) -> Option<([f32; 3], [f32; 3], f32)> {
        let subs: Vec<(f32, f32, f32, f32)> = s.on.iter().filter_map(|o| self.subject(sim, o)).collect();
        if subs.is_empty() {
            return None;
        }
        let n = subs.len() as f32;
        let (tx, tz) = (subs.iter().map(|q| q.0).sum::<f32>() / n, subs.iter().map(|q| q.1).sum::<f32>() / n);
        let mid = subs.iter().map(|q| q.3).sum::<f32>() / n;
        let size = FRAMINGS.iter().find(|f| f.0 == s.framing).map_or(2.0, |f| f.1);
        // what is framed: a face is high on the figure, a wide shot is about the place
        let look_h = match s.framing.as_str() {
            "xclose" | "close" => mid + 0.62,
            "mclose" => mid + 0.5,
            "medium" => mid + 0.35,
            "full" => mid,
            "wide" => 1.3,
            _ => 2.0,
        };
        let fov = lens_fov(s.lens);
        let mut h = size;
        let mut facing = subs[0].2;
        if subs.len() > 1 {
            // a two-shot: from the side of the line between them that the first faces
            let (dx, dz) = (subs[1].0 - subs[0].0, subs[1].1 - subs[0].1);
            let sep = dx.hypot(dz);
            h = h.max((sep + 1.4) / 1.6);
            let mut perp = (dz, -dx);
            if perp.0 * subs[0].2.sin() + perp.1 * subs[0].2.cos() < 0.0 {
                perp = (-perp.0, -perp.1);
            }
            facing = perp.0.atan2(perp.1);
        }
        let gy = ground_y(tx, tz);
        let target = [tx, gy + look_h, tz];
        let (mut dist, mut angle, mut height) = (h / (2.0 * (fov / 2.0).tan()), s.angle.to_radians(), s.height);
        match s.mv {
            CamMove::Push(m) => dist -= m * k,
            CamMove::Pull(m) => dist += m * k,
            CamMove::Pan(deg) => angle += deg.to_radians() * k,
            CamMove::Rise(m) => height = if height < 0.0 { look_h } else { height } + m * k,
            CamMove::Still => {}
        }
        if height < 0.0 {
            height = match s.framing.as_str() {
                "wide" => 2.2,
                "xwide" => 9.0,
                "full" => 1.5,
                _ => look_h,
            };
        }
        if let Some(m) = &s.from {
            let (mx, mz, _) = self.mark(m)?;
            let (dx, dz) = (tx - mx, tz - mz);
            let d = dx.hypot(dz).max(0.01);
            let (push, side) = match s.mv {
                CamMove::Push(v) => (v * k, 0.0),
                CamMove::Pull(v) => (-v * k, 0.0),
                CamMove::Pan(deg) => (0.0, deg * k * 0.05),
                _ => (0.0, 0.0),
            };
            let (px, pz) = (mx + dx / d * push + dz / d * side, mz + dz / d * push - dx / d * side);
            let h = if s.height < 0.0 { 1.6 } else { height };
            return Some(([px, ground_y(px, pz) + h, pz], target, fov));
        }
        let a = facing + angle;
        let (mut px, mut pz) = (tx + a.sin() * dist, tz + a.cos() * dist);
        // keep the camera out of buildings: come in along the line to the subject
        let dir = crate::math::v3(px - tx, 0.0, pz - tz);
        if let Some(n) = dir.try_normalize(1e-4) {
            let from = crate::math::v3(tx, gy + height.max(0.6), tz);
            if let Some(hit) = sim.world.ray_boxes(from, n, dist + 0.3) {
                let d2 = (hit - 0.35).max(0.8);
                px = tx + n.x * d2;
                pz = tz + n.z * d2;
            }
        }
        let cy = (ground_y(px, pz) + height).max(ground_y(px, pz) + 0.4);
        Some(([px, cy, pz], target, fov))
    }

    /// In a conversation the camera looks at whoever is speaking over the other one's shoulder.
    pub(super) fn talk_camera(&mut self, sim: &Sim, t: &Talk) {
        if !t.control {
            return;
        }
        let Some(run) = self.run.as_ref() else { return };
        // whom he is talking with: one of those who speak in this conversation (the last of them
        // to speak, else the nearest), not just anybody in the scene (a constable up the road)
        let sc = &story().scenes[run.sc];
        let speaks = |cast: &str| sc.dialogues[t.dlg].items.iter().any(|i| matches!(i, DItem::Line(l) if l.speaker == cast));
        let (px, pz) = (sim.player.x, sim.player.z);
        let dist = |cast: &str| self.actor_pos(sim, cast).map_or(f32::MAX, |p| (p.0 - px).hypot(p.1 - pz));
        let nearest = |want: &dyn Fn(&str) -> bool| run.actors.iter().filter(|a| a.cast != "ladjo" && want(&a.cast)).map(|a| (dist(&a.cast), a.cast.clone())).min_by(|a, b| a.0.total_cmp(&b.0)).map(|q| q.1);
        let other = run.spoke.clone().filter(|s| speaks(s) && run.actors.iter().any(|a| &a.cast == s)).or_else(|| nearest(&|c| speaks(c))).or_else(|| nearest(&|_| true));
        let speaker = t.line.as_ref().map(|l| l.0.clone()).filter(|s| s != "narrator");
        let (from, to) = match (speaker.as_deref(), other) {
            (Some("ladjo"), Some(o)) => (o, "ladjo".to_string()),
            (Some(s), _) if s != "ladjo" => ("ladjo".to_string(), s.to_string()),
            (_, Some(o)) => ("ladjo".to_string(), o),
            _ => return,
        };
        let (Some(a), Some(b)) = (self.subject(sim, &from), self.subject(sim, &to)) else { return };
        let (dx, dz) = (b.0 - a.0, b.1 - a.1);
        let d = dx.hypot(dz).max(0.3);
        let (ux, uz) = (dx / d, dz / d);
        // behind the listener's shoulder, a little to the side (further back and higher when he
        // is sat up on a trap, so that he does not fill the frame)
        let up = a.3 > 1.2;
        let (back, side) = if up { (2.3, 1.0) } else { (1.5, 0.55) };
        let cam_h = if up { a.3 + 1.05 } else { 1.72 };
        // (not inside a house behind the listener, stood at a door: the other shoulder, or
        // in along the line to him)
        let wall = |side: f32| -> (f32, f32, f32) {
            let (qx, qz) = (-ux * back - uz * side, -uz * back + ux * side);
            let l = qx.hypot(qz);
            let dir = crate::math::v3(qx / l, 0.0, qz / l);
            let from = crate::math::v3(a.0, ground_y(a.0, a.1) + cam_h, a.1);
            let k = sim.world.ray_boxes(from, dir, l + 0.35).map_or(1.0, |hit| ((hit - 0.35) / l).clamp(0.3, 1.0));
            (a.0 + qx * k, a.1 + qz * k, k)
        };
        let (mut px, mut pz, k) = wall(side);
        if k < 1.0 {
            let (ox, oz, ok) = wall(-side);
            if ok > k {
                (px, pz) = (ox, oz);
            }
        }
        let eye = if b.3 > 1.2 { b.3 + 0.45 } else { b.3 + 0.62 };
        self.camera = Some(([px, ground_y(px, pz) + cam_h, pz], [b.0, ground_y(b.0, b.1) + eye, b.1], lens_fov(40.0)));
    }
}
