//! The police about him kept to a few (the rule `cordon`, `compare.rs`; harness/docs/police.md,
//! scenario `cop-swarm`). Stood fighting on foot at four or five stars, the cars kept coming
//! (an emptied car was no longer counted, so another was sent for it), drove at him until they
//! met the pile, and their officers got out into the next car's doors and stood in a crowd of
//! thirty round him, most of them waiting. Now:
//!
//! - **Enough, not more.** A police car stood near him (`RESPONSE`) counts against the heat's
//!   number of cars as one chasing him does, and no car is sent once the heat's number of
//!   officers (`OFFICERS`) is out on foot near him; a car by him keeps its officers in while
//!   that many are out. Past those numbers, an emptied car or an officer well away from him and
//!   out of sight is taken away (`trim_response`).
//! - **Pulled up clear.** A car coming up to him on foot slows as it nears him and stops
//!   `PULL_UP` off (armed response further), or sooner where a vehicle or somebody is in its way
//!   (`way_blocked`), and its officers get out where there is room (`room_beside`). Nobody of
//!   the police stands inside a vehicle (`officers_clear_of_cars`).
//! - **Turns.** `AT_HIM` officers at the most square up to him (the fight has two of them at a
//!   time at him, the others waiting their turn by him: `fight.rs`, `box_turns`); the rest keep
//!   a ring `RING` off, moving round him and keeping apart, until one of those at him is down
//!   (`cordon`).
use super::*;
use crate::compare::{self, Rule};

/// Officers on foot near him the heat calls for, by stars.
pub(crate) const OFFICERS: [usize; 6] = [0, 2, 4, 5, 6, 6];
/// Armed response's team gets out on top of those (five stars).
const TEAM: usize = 4;
/// Within this of him a police car or an officer on foot is part of the answer to him, metres.
pub(crate) const RESPONSE: f32 = 120.0;
/// Officers who square up to him at once; the rest keep the ring.
pub(crate) const AT_HIM: usize = 4;
/// The ring the rest keep about him, metres (each at his own radius in it).
pub(crate) const RING: (f32, f32) = (6.0, 8.5);
/// How fast the ring goes round him, radians a second (each his own way, for a while).
const RING_TURN: f32 = 0.15;
/// A car coming up to him on foot stops this far from him at the nearest, metres (armed
/// response further: they get out to cover him).
const PULL_UP: f32 = 12.0;
const PULL_UP_TEAM: f32 = 20.0;
/// Within this of him a car held up by something in its way stops there and lets its officers
/// out, metres (as far as a car sees him to drive at him); further, it goes round.
const HELD_STOP: f32 = 55.0;
/// Room kept between an officer's middle and a vehicle's body, metres.
const CLEAR: f32 = 0.4;

/// Whether the rule is on.
pub(crate) fn on() -> bool {
    compare::on(Rule::Cordon)
}

/// Whether two boxes overlap: each a pose (x, z, heading) and a footprint in its own frame
/// (`doors::footprint`: right from, to, ahead from, to). By separating axes.
pub(crate) fn boxes_meet(a: (f32, f32, f32), fa: [f32; 4], b: (f32, f32, f32), fb: [f32; 4]) -> bool {
    // (does q's box stand clear of p's along one of p's axes?)
    let parted = |p: (f32, f32, f32), fp: [f32; 4], q: (f32, f32, f32), fq: [f32; 4]| {
        let (ps, pc) = p.2.sin_cos();
        let (qs, qc) = q.2.sin_cos();
        let corners = [(fq[0], fq[2]), (fq[1], fq[2]), (fq[0], fq[3]), (fq[1], fq[3])].map(|(r, f)| {
            // (q's frame to the world, `Car::to_local` undone; then into p's)
            let (x, z) = (q.0 - r * qc + f * qs, q.1 + r * qs + f * qc);
            let (dx, dz) = (x - p.0, z - p.1);
            (-dx * pc + dz * ps, dx * ps + dz * pc)
        });
        let (r0, r1) = corners.iter().fold((f32::MAX, f32::MIN), |m, k| (m.0.min(k.0), m.1.max(k.0)));
        let (f0, f1) = corners.iter().fold((f32::MAX, f32::MIN), |m, k| (m.0.min(k.1), m.1.max(k.1)));
        r1 <= fp[0] || r0 >= fp[1] || f1 <= fp[2] || f0 >= fp[3]
    };
    !parted(a, fa, b, fb) && !parted(b, fb, a, fa)
}

/// A footprint grown by `side` each side, `back` behind and `front` ahead (shrunk if negative).
pub(crate) fn grown(fp: [f32; 4], side: f32, back: f32, front: f32) -> [f32; 4] {
    [fp[0] - side, fp[1] + side, fp[2] - back, fp[3] + front]
}

/// Whether a point of the world is inside a vehicle's footprint grown by `r` all round.
fn inside(c: &Car, x: f32, z: f32, r: f32) -> bool {
    let fp = grown(doors::footprint(c), r, r, r);
    let (lr, lf) = c.to_local(x, z);
    lr > fp[0] && lr < fp[1] && lf > fp[2] && lf < fp[3]
}

/// A vehicle that has a body to stand clear of (not a bike, not gone).
fn solid(c: &Car) -> bool {
    !c.dead && !c.is_moto()
}

impl Sim {
    /// Police cars on the job: chasing him, or stood near him (`RESPONSE`) with nobody at the
    /// wheel (their officers got out).
    pub(super) fn response_cars(&self) -> usize {
        let (px, pz) = (self.player.x, self.player.z);
        self.cars
            .iter()
            .filter(|c| c.kind.is_cop() && !c.wreck && !c.dead)
            .filter(|c| (c.driver == Driver::Ai && c.ai.as_ref().is_some_and(|a| a.chase)) || (c.driver == Driver::None && (c.x - px).hypot(c.z - pz) < RESPONSE))
            .count()
    }

    /// Officers on foot near him (`RESPONSE`), on their feet or down but alive.
    pub(super) fn response_officers(&self) -> usize {
        let (px, pz) = (self.player.x, self.player.z);
        self.humans.iter().filter(|h| matches!(h.kind, HKind::Cop | HKind::Swat) && !h.dead && !h.actor && (h.x - px).hypot(h.z - pz) < RESPONSE).count()
    }

    /// Whether a car stood by him may let its `seats` officers out: with them, no more than the
    /// heat calls for are out near him (armed response's team on top of those). One more car is
    /// sent (`seats` 0) while fewer are.
    pub(super) fn may_deploy(&self, team: bool, seats: usize) -> bool {
        let cap = OFFICERS[self.heat.level.min(5) as usize] + if team { TEAM } else { 0 };
        let out = self.response_officers();
        if seats == 0 {
            out < cap
        } else {
            out + seats <= cap
        }
    }

    /// Past the heat's numbers, the police well away from him and out of sight are taken away:
    /// officers on foot (the furthest first) and emptied cars. With the rule on, from `dispatch`.
    pub(super) fn trim_response(&mut self, want: usize) {
        let lvl = self.heat.level.min(5) as usize;
        if lvl == 0 || self.player.dead {
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        let cap = OFFICERS[lvl] + if lvl >= 5 { TEAM } else { 0 };
        let mut on_foot: Vec<(f32, usize)> = self
            .humans
            .iter()
            .enumerate()
            .filter(|(_, h)| matches!(h.kind, HKind::Cop | HKind::Swat) && !h.dead && !h.actor && !h.posted && !h.remove)
            .map(|(i, h)| ((h.x - px).hypot(h.z - pz), i))
            .filter(|(d, _)| *d < RESPONSE)
            .collect();
        on_foot.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut over = on_foot.len().saturating_sub(cap);
        for (d, i) in on_foot {
            if over == 0 {
                break;
            }
            let h = &self.humans[i];
            if d > 30.0 && h.rag.is_none() && !self.in_sight(h.x, h.z, 1.0) {
                self.humans[i].remove = true;
                over -= 1;
            }
        }
        let mut stood: Vec<(f32, usize)> = self
            .cars
            .iter()
            .enumerate()
            .filter(|(_, c)| c.kind.is_cop() && !c.wreck && !c.dead && c.driver == Driver::None && c.officers == 0 && c.own == 0 && !c.job && !c.kept && !c.held)
            .map(|(i, c)| ((c.x - px).hypot(c.z - pz), i))
            .filter(|(d, _)| *d < RESPONSE)
            .collect();
        stood.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut over = self.response_cars().saturating_sub(want);
        for (d, i) in stood {
            if over == 0 {
                break;
            }
            let c = &self.cars[i];
            if d > 40.0 && Some(c.id) != self.player.car && !self.in_sight(c.x, c.z, c.kind.spec().len * 0.5) {
                self.cars[i].dead = true;
                over -= 1;
            }
        }
    }

    /// Whether something is in the way of car `i` within the room it needs to stop from `vf`
    /// (m/s): another vehicle's body, or somebody (him too). Which side of its line it is on
    /// (1 its right), if anything is.
    fn way_blocked(&self, i: usize, vf: f32) -> Option<f32> {
        let c = &self.cars[i];
        let fp = doors::footprint(c);
        let ahead = 1.2 + vf.max(0.0) * 0.6;
        let mine = grown(fp, 0.8, 0.0, ahead);
        let pose = (c.x, c.z, c.h);
        for (j, o) in self.cars.iter().enumerate() {
            if j == i || !solid(o) || (o.x - c.x).abs() > 14.0 || (o.z - c.z).abs() > 14.0 || o.upper != c.upper {
                continue;
            }
            if boxes_meet(pose, mine, (o.x, o.z, o.h), doors::footprint(o)) {
                return Some(c.to_local(o.x, o.z).0.signum());
            }
        }
        // people: a stride either side of it, and further ahead
        let lane = grown(fp, 0.9, 0.0, ahead + 2.0);
        let him = (self.player.car.is_none() && !self.player.dead).then_some((self.player.x, self.player.z));
        for (x, z) in self.humans.iter().filter(|h| !h.dead).map(|h| (h.x, h.z)).chain(him) {
            if (x - c.x).abs() > 12.0 || (z - c.z).abs() > 12.0 {
                continue;
            }
            let (r, f) = c.to_local(x, z);
            if f > fp[3] - 0.2 && r > lane[0] && r < lane[1] && f < lane[3] {
                return Some(r.signum());
            }
        }
        None
    }

    /// A police car near him on foot (`d` off), with a vehicle or somebody in its way: it
    /// brakes, and slow it stands there if it is close to him, else edges round on the side away
    /// from it (pinned, it backs off as any car does). (throttle, steer, handbrake); `None`: its
    /// way is clear.
    pub(super) fn give_way_near_him(&self, i: usize, vf: f32, d: f32) -> Option<(f32, f32, bool)> {
        let side = self.way_blocked(i, vf)?;
        Some(if vf > 1.5 { (-1.0, 0.0, false) } else if d < HELD_STOP { (if vf > 0.3 { -1.0 } else { 0.0 }, 0.0, vf.abs() < 0.5) } else { (0.6, -side, false) })
    }

    /// Police cars stood still near him are put out of each other's bodies and those of the
    /// vehicles about them, a little a step (a knock left them in each other, and the push of
    /// moving cars apart does not part two that stand). With the rule on, a step of the
    /// simulation's (`STEPS`).
    pub(super) fn police_cars_stand_clear(&mut self) {
        if !on() || self.heat.level == 0 {
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        let pcar = self.player.car;
        let still = |c: &Car| solid(c) && c.speed() < 1.0 && Some(c.id) != pcar && (c.x - px).hypot(c.z - pz) < 80.0;
        for a in 0..self.cars.len() {
            if !self.cars[a].kind.is_cop() || self.cars[a].wreck || !still(&self.cars[a]) {
                continue;
            }
            for b in 0..self.cars.len() {
                let (ca, cb) = (&self.cars[a], &self.cars[b]);
                if a == b || !still(cb) || ca.upper != cb.upper || (ca.x - cb.x).abs() > 7.0 || (ca.z - cb.z).abs() > 7.0 {
                    continue;
                }
                if !boxes_meet((ca.x, ca.z, ca.h), grown(doors::footprint(ca), 0.05, 0.05, 0.05), (cb.x, cb.z, cb.h), doors::footprint(cb)) {
                    continue;
                }
                let (dx, dz) = (ca.x - cb.x, ca.z - cb.z);
                let dd = dx.hypot(dz).max(1e-3);
                let (mut x, mut z) = (ca.x + dx / dd * 0.05, ca.z + dz / dd * 0.05);
                if self.world.blocked(x, z, ca.rad * 0.8) {
                    (x, z) = (ca.x, ca.z);
                }
                let c = &mut self.cars[a];
                (c.x, c.z) = (x, z);
            }
        }
    }

    /// A police car close to him and in sight of him, he on foot and slow: it comes up slowing,
    /// stops `PULL_UP` off or where its way is taken, and its officers get out if more are
    /// wanted. (throttle, steer, handbrake, deploy). `steer` is the way to him.
    pub(super) fn pull_up(&self, i: usize, d: f32, steer: f32, team: bool) -> (f32, f32, bool, bool) {
        let c = &self.cars[i];
        let vf = c.fwd();
        let stop = if team { PULL_UP_TEAM } else { PULL_UP };
        let blocked = self.way_blocked(i, vf);
        let halt = |deploy: bool| {
            let stopped = vf.abs() < 1.5;
            (if vf > 0.5 { -1.0 } else { 0.0 }, 0.0, vf.abs() < 1.0, deploy && stopped && self.may_deploy(team, c.officers.max(1) as usize))
        };
        if d < stop || (blocked.is_some() && d < HELD_STOP) {
            return halt(true);
        }
        if let Some(side) = blocked {
            // further off: round what is in its way, slowly
            let s = (-side * 0.8).clamp(-1.0, 1.0);
            return (if vf < 3.0 { 0.6 } else { -0.6 }, s, false, false);
        }
        let tgt = ((d - stop) * 0.8).clamp(3.0, c.kind.spec().max * 0.9);
        (if vf < tgt { 1.0 } else if vf > tgt + 2.0 { -0.8 } else { 0.0 }, steer, false, false)
    }

    /// Where the `k`th officer out of car `i` stands: by a door, else behind or in front of it,
    /// where there is no other vehicle, no wall and nobody already put. `None`: nowhere clear.
    pub(super) fn room_beside(&self, i: usize, k: usize, put: &[(f32, f32)]) -> Option<(f32, f32)> {
        let c = &self.cars[i];
        let fp = doors::footprint(c);
        let (s, co) = c.h.sin_cos();
        // (where they always got out, 1.9 m out from its middle, the first on the driver's side
        // and the second the other, if that is clear; else further back, behind it, in front)
        let side = (fp[1] + 1.05).max(1.9);
        let spots = [(-side, 0.0), (side, 0.0), (-side, -1.4), (side, -1.4), (0.6, fp[2] - 1.0), (-0.6, fp[2] - 1.0), (0.6, fp[3] + 1.0), (-0.6, fp[3] + 1.0)];
        let first = if k % 2 == 0 { 0 } else { 1 };
        (0..spots.len()).map(|n| spots[(n + first) % spots.len()]).map(|(r, f)| (c.x - r * co + f * s, c.z + r * s + f * co)).find(|&(x, z)| {
            !self.world.blocked(x, z, 0.35) && !self.cars.iter().any(|o| solid(o) && (o.x - x).abs() < 6.0 && (o.z - z).abs() < 6.0 && inside(o, x, z, CLEAR)) && put.iter().all(|p| (p.0 - x).hypot(p.1 - z) > 0.8)
        })
    }

    /// Nobody of the police stands inside a vehicle: an officer on his feet whose body is in
    /// one standing still is put out of it by the nearest side (twice over, for two vehicles side by side).
    /// A step of the simulation's, after people are set apart (`STEPS`).
    pub(super) fn officers_clear_of_cars(&mut self) {
        if !on() {
            return;
        }
        for hi in 0..self.humans.len() {
            let h = &self.humans[hi];
            if !matches!(h.kind, HKind::Cop | HKind::Swat) || h.dead || h.rag.is_some() || h.actor {
                continue;
            }
            let (mut x, mut z) = (h.x, h.z);
            for _ in 0..2 {
                // (stood ones: one on the move knocks people aside itself, `humans_vs_cars`)
                let Some(c) = self.cars.iter().find(|c| solid(c) && c.speed() < 0.5 && c.driver != Driver::Player && (c.x - x).abs() < 5.0 && (c.z - z).abs() < 5.0 && inside(c, x, z, CLEAR - 0.05)) else { break };
                let fp = grown(doors::footprint(c), CLEAR, CLEAR, CLEAR);
                let (r, f) = c.to_local(x, z);
                // (out by the nearest edge)
                let out = [(r - fp[0], (fp[0], f)), (fp[1] - r, (fp[1], f)), (f - fp[2], (r, fp[2])), (fp[3] - f, (r, fp[3]))];
                let (_, (r2, f2)) = out.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
                let (s, co) = c.h.sin_cos();
                (x, z) = (c.x - r2 * co + f2 * s, c.z + r2 * s + f2 * co);
                self.world.collide_circle(&mut x, &mut z, 0.35);
            }
            let h = &mut self.humans[hi];
            (h.x, h.z) = (x, z);
        }
    }

    /// An officer with his truncheon who is not one of the first `AT_HIM` up to him: he keeps
    /// the ring about him (`RING`), going round him slowly, kept apart from the others and
    /// facing him. Whether he is one of those (false: he goes in as before). With the rule on,
    /// from `cop_update`.
    pub(super) fn cordon(&mut self, h: &mut Human, d: f32, dt: f32) -> bool {
        let (px, pz) = (self.player.x, self.player.z);
        // (those nearer him than he is, up to the ring's far side: the ones at him and the ring)
        let reach = RING.1 + 1.5;
        let ahead = self.humans.iter().filter(|o| o.id != h.id && o.kind == HKind::Cop && !o.dead && o.rag.is_none() && !o.actor).map(|o| (o.x - px).hypot(o.z - pz)).filter(|od| *od < reach && *od < d).count();
        if ahead < AT_HIM {
            return false;
        }
        let r = RING.0 + (h.id % 6) as f32 * (RING.1 - RING.0) / 5.0;
        // each goes round his own way, and changes it now and then
        let way = self.rngs.key(h.id, (self.time / 7.0).floor(), 0xc0d0).sign();
        let a = (h.x - px).atan2(h.z - pz) + way * RING_TURN * 1.0;
        let (mut tx, mut tz) = (px + a.sin() * r, pz + a.cos() * r);
        // kept apart: a step away from anybody of the police too close
        for o in self.humans.iter().filter(|o| o.id != h.id && matches!(o.kind, HKind::Cop | HKind::Swat) && !o.dead) {
            let (ox, oz) = (h.x - o.x, h.z - o.z);
            let od = ox.hypot(oz);
            if od < 1.8 && od > 1e-3 {
                tx += ox / od * (1.8 - od);
                tz += oz / od * (1.8 - od);
            }
        }
        let (ex, ez) = (tx - h.x, tz - h.z);
        let e = ex.hypot(ez).max(1e-3);
        // a run in to the ring from far off; a walk round it
        let sp = if d > r + 4.0 { 5.6 } else { (e * 1.6).clamp(0.6, 2.2) };
        let (ux, uz) = if e > 1.0 { Self::steer_clear(&self.world, h, ex / e, ez / e, dt) } else { (ex / e, ez / e) };
        let was = h.heading;
        Self::move_human(&self.world, h, ux * sp, uz * sp, dt);
        if d < r + 4.0 {
            h.heading = lerp_angle(was, (px - h.x).atan2(pz - h.z), (8.0 * dt).min(1.0));
        }
        h.aiming = false;
        true
    }

    /// Whether he is in a fight with the police (the rule `cordon`: no use key's prompt for a
    /// vehicle then): his hands up to a man, or an officer at arm's length while he has heat.
    pub(super) fn in_police_fight(&self) -> bool {
        let (px, pz) = (self.player.x, self.player.z);
        self.systems.fight.frame(self).is_some() || (self.heat.level > 0 && self.humans.iter().any(|h| matches!(h.kind, HKind::Cop | HKind::Swat) && !h.dead && h.rag.is_none() && (h.x - px).hypot(h.z - pz) < 5.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two boxes side by side meet when they overlap and not when a gap parts them, whichever
    /// way they are turned.
    #[test]
    fn boxes_meet_by_their_bodies() {
        let fp = [-0.85, 0.85, -2.1, 2.1];
        assert!(boxes_meet((0.0, 0.0, 0.0), fp, (1.5, 0.0, 0.0), fp));
        assert!(!boxes_meet((0.0, 0.0, 0.0), fp, (1.8, 0.0, 0.0), fp));
        // a nose into a door, at right angles
        assert!(boxes_meet((0.0, 0.0, 0.0), fp, (2.5, 0.5, std::f32::consts::FRAC_PI_2), fp));
        assert!(!boxes_meet((0.0, 0.0, 0.0), fp, (3.2, 0.5, std::f32::consts::FRAC_PI_2), fp));
        // corner to corner at 45 degrees: their circles would say they meet, their bodies not
        assert!(!boxes_meet((0.0, 0.0, 0.0), fp, (2.4, 4.4, 0.785), fp));
    }

    /// Out of a fight with the police, the rule `cordon` on, the use key's prompt is up exactly
    /// when F would put him into a vehicle, whichever way he faces and wherever he stands about
    /// it: 2 m off a car's side with his back to it, the prompt is up and F gets him in.
    #[test]
    fn the_prompt_is_what_f_does_out_of_a_fight() {
        assert!(on(), "the rule `cordon` is on by default");
        let mut s = Sim::new(5);
        s.cars.clear();
        s.humans.clear();
        s.spawn_t = 1.0e9;
        let (x, z) = (s.player.x, s.player.z);
        let car = s.spawn_car(CarKind::Hatch, x, z, 0.0, 0xffffff);
        let i = s.car_index(car).unwrap();
        let (mut up, mut tried) = (0, 0);
        for k in 0..24 {
            for rad in [2.0f32, 2.9, 3.6, 4.2, 4.6] {
                for face in 0..4 {
                    let ang = k as f32 / 24.0 * std::f32::consts::TAU;
                    let (px, pz) = (x + ang.sin() * rad, z + ang.cos() * rad);
                    s.player.board = None;
                    s.player.car = None;
                    (s.player.x, s.player.z, s.player.y) = (px, pz, ground_y(px, pz));
                    s.player.heading = face as f32 * std::f32::consts::FRAC_PI_2;
                    s.step_prompts();
                    let prompt = s.prompt;
                    s.try_enter();
                    let enters = s.player.board.is_some();
                    assert_eq!(prompt == "Enter vehicle", enters, "at ({:.1}, {:.1}) facing {face}: prompt {prompt:?}, F gets him in: {enters}", px - x, pz - z);
                    tried += 1;
                    up += enters as usize;
                }
            }
        }
        assert!(up > 0 && up < tried, "some places by the car and some too far: {up} of {tried}");
        // 2 m off its side, his back to it: the prompt is up, as before the rule
        s.player.board = None;
        let fp = doors::footprint(&s.cars[i]);
        let (px, pz) = s.cars[i].local(fp[1] + 2.0, 0.0);
        let away = (px - x).atan2(pz - z);
        (s.player.x, s.player.z, s.player.y, s.player.heading) = (px, pz, ground_y(px, pz), away);
        s.step_prompts();
        assert_eq!(s.prompt, "Enter vehicle");
    }
}
