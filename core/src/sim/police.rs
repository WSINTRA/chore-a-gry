//! The police: the heat a crime raises and how it cools, dispatching cars to the player, the
//! officers on foot and their shooting, and the helicopter. Moved out of `sim.rs` as it was
//! (AGILE.md 10.1).
use super::*;
use super::response;
use crate::compare::{self, Rule};

/// The room about a junction a police car is sent from that must be out of the camera's view,
/// metres: it comes on 10 m from it (`graph::leave`) and is itself some 5 m long.
const SPAWN_SEEN: f32 = 14.0;

/// Seconds the police know where he is after he has run somebody down and they got up again
/// (`Sim::reported`): long enough for the cars sent from out of sight to find him (the first
/// officer was on foot by him within 29 s at worst, `police_come_to_a_reported_crime_...`).
pub(crate) const REPORTED_HURT: f32 = 30.0;
/// The same when he killed them.
pub(crate) const REPORTED_KILLED: f32 = 60.0;
/// The same after he has taken a police car (`Sim::try_enter`): it is missed and called in.
pub(crate) const REPORTED_CAR: f32 = 30.0;

/// By the rule `arms` (`compare.rs`): an officer on foot has his truncheon out within this of
/// him, metres.
pub(crate) const DRAWN: f32 = 18.0;

/// By the rule `arms`: whether an officer of this kind fires at this heat. Only armed response,
/// and only at five stars.
pub(crate) fn fires(kind: HKind, level: u8) -> bool {
    kind == HKind::Swat && level >= 5
}

#[derive(Default)]
pub struct Heat {
    pub(crate) points: f32,
    pub(crate) level: u8,
    pub(crate) unseen: f32,
    pub(crate) seen: bool,
    /// Seconds the police still know where he is without seeing him (a reported crime; the
    /// harness's `heat <level> <secs>`).
    pub(crate) told: f32,
    pub(crate) bust_t: f32,
    pub(crate) busting: bool,
    /// Put on the floor by an officer (`floored_by_the_police`) and not up yet: while he lies
    /// there with one of the police within `NICK_REACH` of him he is being nicked, each step
    /// (`busting` is asked afresh every step; this is what keeps it asked for him).
    pub(crate) floored: bool,
}

/// How near an officer on his feet must be to a man the police put on the floor to nick him,
/// metres (the stick's fight is a step or two off; he slides a little as he falls).
pub(crate) const NICK_REACH: f32 = 3.0;

/// STORY HOOK: what is asked, from outside the simulation, of the town's answer to him, and
/// stays asked until it is taken back (a cue, `sim/cue.rs`, is asked once). The first three
/// a story scene under way asks, by a cue from the director every frame (`TownCue::Hold`,
/// `Director::hold`); the last three whoever holds the developer's switches (`dev.rs`, which
/// keeps them and hands them in here). All off, the police are as they always are.
#[derive(Default, Clone, Copy, Debug)]
pub struct Asked {
    /// The police (and Mallone's lookouts) are stood down: no heat is raised, any there was is
    /// let go. A scene's own stages bring them in (`escape`, `chase`).
    pub(crate) stand_down: bool,
    /// He cannot be hurt, knocked down, arrested or put in hospital (a cut scene, a conversation).
    pub(crate) shield: bool,
    /// Where he is put back when he goes down: where the stage he was on began.
    pub(crate) retry: Option<(f32, f32, f32)>,
    /// Nothing hurts him and he is never put in hospital; the game goes on as ever otherwise
    /// (`hurt_player`, `end_run`).
    pub(crate) unhurt: bool,
    /// No police: no heat is raised, any there is is let go, and he is never nicked (`crime`,
    /// the step, `end_run`); the story's people are as they were (`stand_down` quietens them).
    pub(crate) no_police: bool,
    /// The police after him cross grass at their road pace, as they did before they were made
    /// to bog down in it as he does (`sim/cars.rs`): to compare the two in play.
    pub(crate) cops_fly_grass: bool,
    /// Put down by the police he is not nicked for it (`nick_floored`): a test or harness run
    /// that stages a melee with them to measure something else (`dev nonick`).
    pub(crate) no_nick: bool,
}

#[derive(Default)]
pub(crate) struct Heli {
    pub(crate) active: bool,
    pub(crate) down: bool,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32,
    pub(crate) vy: f32,
    pub(crate) yaw: f32,
    pub(crate) hp: f32,
    pub(crate) ang: f32,
    pub(crate) fire_cd: f32,
    pub(crate) respawn: f32,
    pub(crate) spin: f32,
}

impl Sim {
    pub fn crime(&mut self, pts: f32, min_level: u8) {
        // STORY HOOK: stood down for a scene's beats (`Asked`)
        // (nor with no police asked for: `Asked::no_police`)
        if self.player.dead || self.asked.stand_down || self.asked.no_police {
            return;
        }
        // (the same act may count for more when it is him: whoever weighs it)
        let pts = self.weighed(pts);
        self.heat.points += pts;
        const T: [f32; 6] = [0.0, 1.0, 40.0, 110.0, 220.0, 380.0];
        let mut lvl = 0u8;
        for (i, t) in T.iter().enumerate() {
            if self.heat.points >= *t {
                lvl = i as u8;
            }
        }
        lvl = lvl.max(min_level).max(self.heat.level).min(5);
        if lvl > self.heat.level {
            // (a police chase begins, or gets worse: whoever keeps count is told)
            self.tell(Event::Wanted { from: self.heat.level, to: lvl });
            if self.heat.level == 0 {
                self.heat.unseen = 0.0;
                for c in self.cars.iter_mut() {
                    if c.kind.is_cop() && !c.wreck {
                        if let Some(ai) = c.ai.as_mut() {
                            ai.chase = true;
                        }
                    }
                }
            }
            self.heat.level = lvl;
            self.heat.points = self.heat.points.max(T[lvl as usize]);
            self.fx.push(Fx::Sound { name: "heat", vol: 1.0 });
            // (the police armed by the heat, the rule `arms`: the guns come only at five)
            let msg = if crate::compare::on(crate::compare::Rule::Arms) {
                ["", "HEAT x1 - MUSKRA'S CALLED", "HEAT x2 - TRUNCHEONS OUT", "HEAT x3 - EVERY PANDA IN TOWN", "HEAT x4 - CHOPPER UP", "HEAT x5 - ARMED RESPONSE"][lvl as usize]
            } else {
                ["", "HEAT x1 - MUSKRA'S CALLED", "HEAT x2 - ARMED RESPONSE", "HEAT x3 - EVERY PANDA IN TOWN", "HEAT x4 - CHOPPER UP", "HEAT x5 - RIOT VANS"][lvl as usize]
            };
            self.fx.push(Fx::Toast(msg.to_string()));
        }
    }

    /// A crime somebody saw and rang in: the police know where he is for `secs` without seeing
    /// him (unseen after that, the heat cools as ever). Nothing when no heat was raised for it
    /// (stood down, no police, he has gone down).
    pub(crate) fn reported(&mut self, secs: f32) {
        if self.heat.level > 0 && !self.asked.stand_down && !self.asked.no_police {
            self.heat.told = self.heat.told.max(secs);
        }
    }

    pub(super) fn clear_heat(&mut self, msg: Option<&str>) {
        if self.heat.level > 0 {
            if let Some(m) = msg {
                self.fx.push(Fx::Toast(m.to_string()));
                self.fx.push(Fx::Sound { name: "evade", vol: 1.0 });
            }
        }
        self.heat = Heat::default();
        for c in self.cars.iter_mut() {
            if let Some(ai) = c.ai.as_mut() {
                ai.chase = false;
                ai.direct = false;
            }
        }
    }

    pub(super) fn cop_shoot(&mut self, from: V3, dist: f32, acc: f32, dmg: f32) {
        let car = self.player_car();
        let ps = self.player.vx.hypot(self.player.vz);
        // MOVES HOOK: a dodge roll throws their aim
        let mut chance = (0.55 - dist / 110.0).clamp(0.08, 0.5) * acc * moves::hit_scale(&self.player.moves);
        chance *= if ps > 12.0 { 0.45 } else if ps > 5.0 { 0.7 } else { 1.0 };
        let target = v3(self.player.x, self.player.y + 1.1, self.player.z);
        self.snd("copshot", from.x, from.z, 0.7);
        if self.rngs.police.chance(chance) {
            self.fx.push(Fx::Tracer { a: from, b: target, cop: true });
            if let Some(ci) = car {
                self.hurt_car(ci, dmg * 0.6, false);
                self.hurt_player(dmg * 0.45);
            } else {
                self.hurt_player(dmg);
            }
        } else {
            let miss = target + v3(self.rngs.police.range(-1.5, 1.5), self.rngs.police.range(-0.8, 1.2), self.rngs.police.range(-1.5, 1.5));
            let d = (miss - from).normalize();
            self.fx.push(Fx::Tracer { a: from, b: from + d * (dist + 12.0), cop: true });
        }
    }

    pub(super) fn cop_update(&mut self, h: &mut Human, dt: f32) {
        let lvl = self.heat.level;
        if lvl == 0 || self.player.dead {
            h.aiming = false;
            h.armed = false;
            h.panic = 0.0;
            self.ped_update(h, dt);
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        let (dx, dz) = (px - h.x, pz - h.z);
        let d = dx.hypot(dz).max(0.01);
        h.los_t -= dt;
        if h.los_t <= 0.0 {
            h.los_t = 0.3;
            h.see = d < 75.0 && !self.world.los_blocked(h.x, h.z, px, pz);
        }
        if h.see {
            self.heat.seen = true;
        }
        // who carries what (`arms`): a pistol from two stars for every officer as before, or by
        // the rule `arms` a gun only for armed response at five, a truncheon for the rest,
        // drawn as he closes in (`truncheons.rs` has him fight with it when he is up to him)
        let (armed, drawn) = if compare::on(Rule::Arms) { (fires(h.kind, lvl), h.kind == HKind::Swat || d < DRAWN) } else { (lvl >= 2, true) };
        h.armed = drawn;
        // (the rule `cordon`: past the first few up to him, a truncheon keeps the ring)
        if !armed && h.kind == HKind::Cop && self.player.car.is_none() && response::on() && self.cordon(h, d, dt) {
            return;
        }
        let stop = if armed { if h.see { 13.0 } else { 0.0 } } else { 1.3 };
        h.stuck_t += dt;
        if h.stuck_t > 0.8 {
            h.stuck_t = 0.0;
            if d > stop && (h.x - h.lx).hypot(h.z - h.lz) < 0.4 {
                h.turn = self.rngs.key(h.id, self.time, 0x7a2e).sign();
                h.turn_t = 0.9;
            }
            h.lx = h.x;
            h.lz = h.z;
        }
        h.turn_t -= dt;
        if d > stop {
            let sp = if h.see { 5.6 } else { 6.8 };
            let (mut mx, mut mz) = (dx / d, dz / d);
            if h.turn_t > 0.0 {
                let (ox, oz) = (mx, mz);
                mx = -oz * h.turn;
                mz = ox * h.turn;
            }
            Self::move_human(&self.world, h, mx * sp, mz * sp, dt);
        } else {
            Self::move_human(&self.world, h, 0.0, 0.0, dt);
            h.heading = lerp_angle(h.heading, dx.atan2(dz), 10.0 * dt);
        }
        h.aiming = armed && h.see && d < 50.0;
        if h.aiming {
            if d <= stop + 2.0 {
                h.heading = lerp_angle(h.heading, dx.atan2(dz), 10.0 * dt);
            }
            h.fire_cd -= dt;
            if h.fire_cd <= 0.0 {
                let fast = lvl >= 4 || h.kind == HKind::Swat;
                h.fire_cd = if fast { 0.32 } else { 0.85 } + self.rngs.key(h.id, self.time, 0xf12e).range(0.0, 0.3);
                self.cop_shoot(v3(h.x, h.y + 1.45, h.z), d, 1.0, if h.kind == HKind::Swat { 9.0 } else { 7.0 });
            }
        }
        // arrest when cornered at low heat (and by the rule `arms`, a man put down by an
        // officer's truncheon: `floored_by_the_police`)
        if lvl == 1 && d < 2.4 && self.player.vx.hypot(self.player.vz) < 2.5 && self.player.rag.is_none() {
            self.heat.busting = true;
        }
    }

    /// By the rule `arms`: an officer's truncheon put him on the floor, and he is nicked, at
    /// any heat (`fight.rs`, `player_down`, for a blow of a fighter of the law's:
    /// `truncheons.rs`). Not for a fall of any other kind with the police about: a crash, a
    /// fall from a bike, a blow of somebody else's are as they were.
    pub(crate) fn floored_by_the_police(&mut self) {
        if self.heat.level == 0 || self.player.dead || self.player.car.is_some() || !compare::on(Rule::Arms) {
            return;
        }
        self.heat.floored = true;
        self.heat.busting = true;
    }

    /// Each step (`step_heat`): still on the floor where the police put him, with an officer on
    /// his feet by him, he is being nicked; up again (or out of it), the police must put him
    /// down again for it.
    pub(super) fn nick_floored(&mut self) {
        let no_nick = self.asked.no_nick;
        let h = &mut self.heat;
        h.floored &= !no_nick && h.level > 0 && !self.player.dead && self.player.rag.is_some() && self.player.car.is_none();
        if !h.floored {
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        if self.humans.iter().any(|o| matches!(o.kind, HKind::Cop | HKind::Swat) && !o.dead && o.rag.is_none() && (o.x - px).hypot(o.z - pz) < NICK_REACH) {
            self.heat.busting = true;
        }
    }

    pub(super) fn update_heli(&mut self, dt: f32) {
        let lvl = self.heat.level;
        let (px, pz) = (self.player.x, self.player.z);
        let hl = &mut self.heli;
        hl.respawn -= dt;
        hl.spin += dt * 28.0;
        if !hl.active {
            if lvl >= 4 && hl.respawn <= 0.0 && !self.player.dead {
                *hl = Heli { active: true, x: px - 160.0, y: 70.0, z: pz + 160.0, hp: 320.0, fire_cd: 3.0, ..Default::default() };
                self.fx.push(Fx::Toast("POLICE CHOPPER INBOUND".into()));
            }
            return;
        }
        if hl.down {
            hl.vy -= 12.0 * dt;
            hl.y += hl.vy * dt;
            hl.yaw += dt * 7.0;
            let p = v3(hl.x, hl.y, hl.z);
            self.fx.push(Fx::Smoke { p, dark: true });
            if hl.y <= ground_y(hl.x, hl.z) + 1.2 {
                hl.active = false;
                hl.down = false;
                hl.respawn = 30.0;
                let pos = v3(hl.x, ground_y(hl.x, hl.z) + 1.0, hl.z);
                self.explode(pos, 13.0, 200.0, true);
                if !self.player.dead {
                    self.crime(60.0, 5);
                    self.player.cash += 2000;
                    self.fx.push(Fx::Toast("POLICE CHOPPER DOWN  +\u{a3}2000".into()));
                }
            }
            return;
        }
        if hl.hp <= 0.0 {
            hl.down = true;
            hl.vy = 0.0;
            let p = v3(hl.x, hl.y, hl.z);
            self.fx.push(Fx::Explosion { p, size: 0.8 });
            self.snd("boom", p.x, p.z, 1.0);
            return;
        }
        if lvl == 0 {
            hl.y += 14.0 * dt;
            hl.x -= 20.0 * dt;
            if hl.y > ground_y(hl.x, hl.z) + 130.0 {
                hl.active = false;
            }
            return;
        }
        hl.ang += dt * 0.35;
        let roof = self.world.max_height(hl.x, hl.z, 14.0).max(self.world.max_height(px + hl.ang.cos() * 22.0, pz + hl.ang.sin() * 22.0, 14.0));
        let (tx, ty, tz) = (px + hl.ang.cos() * 22.0, (roof + 9.0).max(ground_y(px, pz) + 27.0), pz + hl.ang.sin() * 22.0);
        let (dx, dy, dz) = (tx - hl.x, ty - hl.y, tz - hl.z);
        let d = (dx * dx + dy * dy + dz * dz).sqrt().max(0.01);
        let sp = (d * 1.4).min(48.0);
        hl.x += dx / d * sp * dt;
        hl.y += dy / d * sp * dt;
        hl.z += dz / d * sp * dt;
        hl.yaw = lerp_angle(hl.yaw, (px - hl.x).atan2(pz - hl.z), 3.0 * dt);
        let hd = (px - hl.x).hypot(pz - hl.z);
        if hd < 90.0 {
            self.heat.seen = true;
        }
        hl.fire_cd -= dt;
        // (the police chopper watches and does not shoot: the rule `arms`)
        if hl.fire_cd <= 0.0 && hd < 48.0 && !compare::on(Rule::Arms) {
            hl.fire_cd = if lvl >= 5 { 1.1 } else { 1.7 };
            let from = v3(hl.x, hl.y - 1.0, hl.z);
            let dist = (from - v3(px, ground_y(px, pz) + 1.0, pz)).norm();
            for _ in 0..3 {
                self.cop_shoot(from, dist, 0.55, 6.0);
            }
        }
    }

    pub(super) fn dispatch(&mut self) {
        let lvl = self.heat.level as usize;
        if lvl == 0 || self.player.dead {
            return;
        }
        let active = self.cars.iter().filter(|c| !c.wreck && c.driver == Driver::Ai && c.ai.as_ref().map_or(false, |a| a.chase)).count();
        let (px, pz) = (self.player.x, self.player.z);
        // (at five, by the rule `arms`, armed response is sent whenever none is near him or out
        // on foot: one car over the others' number if need be; a car of theirs lost in the
        // streets far off does not keep them away)
        let team_out = self.cars.iter().any(|c| c.kind == CarKind::Swat && !c.wreck && c.ai.as_ref().is_some_and(|a| a.chase && (a.see || (c.x - px).hypot(c.z - pz) < 120.0))) || self.humans.iter().any(|h| h.kind == HKind::Swat && !h.dead);
        let team = lvl >= 5 && compare::on(Rule::Arms) && !team_out;
        let want = [0, 2, 3, 4, 5, 6][lvl] + team as usize;
        // (the rule `cordon`, `sim/response.rs`: the cars stood by him count, no car is sent
        // once the heat's officers are out near him, and the extras out of sight go)
        let active = if response::on() {
            self.trim_response(want);
            self.response_cars()
        } else {
            active
        };
        if active >= want || (response::on() && !team && !self.may_deploy(false, 0)) {
            return;
        }
        // a junction 90 to 210 m off, out of sight (else a road, `road_in`)
        let n = crate::roads::net();
        let mut cand: Vec<u32> = vec![];
        n.nodes_near(px, pz, 210.0, |k| {
            let nd = &n.nodes[k as usize];
            let d = (nd.x - px).hypot(nd.z - pz);
            if (90.0..=210.0).contains(&d) && neighbors(k as i32, 0).1 > 0 && n.nodes[k as usize].out.iter().any(|o| n.edges[o.0 as usize].class.traffic()) {
                cand.push(k);
            }
        });
        // (by their keys, not their numbers, `Net::nkey`)
        cand.sort_by_key(|k| (n.nkey(*k), *k));
        let mut pick = None;
        for _ in 0..14 {
            if cand.is_empty() {
                break;
            }
            let k = cand[self.rngs.police.idx(cand.len())];
            let (x, z) = node_pos(k as i32, 0);
            if self.cars.iter().any(|c| !c.asleep && (c.x - x).abs() < 10.0 && (c.z - z).abs() < 10.0) {
                continue;
            }
            // (never where he or the camera can see it: a car does not pop into the road in front
            // of him, any more than the traffic does, `Sim::in_sight`; none such, none sent yet)
            if !self.world.los_blocked(x, z, px, pz) || self.in_sight(x, z, SPAWN_SEEN) {
                continue;
            }
            pick = Some(k as i32);
            break;
        }
        // (the dice for armed response are thrown as before whatever the team, so the rest of the
        // chase goes as it did)
        let (ai, p, hd, roll) = match pick {
            Some(i) => {
                let mut ai = Ai { chase: true, fi: i, fj: 0, ti: i, tj: 0, ..Default::default() };
                let t = self.pick_next(&ai, true);
                ai.ti = t.0;
                ai.tj = t.1;
                if ai.ti == ai.fi {
                    return;
                }
                let n2 = self.pick_next(&ai, true);
                ai.ni = n2.0;
                ai.nj = n2.1;
                let roll = lvl >= 5 && self.rngs.police.chance(0.45);
                let (p, hd) = graph::leave(ai.fi as u32, ai.ti as u32, 10.0);
                if !self.world.los_blocked(p[0], p[1], px, pz) || self.in_sight(p[0], p[1], 3.0) {
                    return;
                }
                (ai, p, hd, roll)
            }
            // (no junction hidden from him and the camera: on a long open road the only ones near
            // may be in the picture. Then out of the camera's view along a road, as the traffic
            // comes on, `road_in`)
            None => match self.road_in() {
                Some((ai, p, hd)) => (ai, p, hd, lvl >= 5 && self.rngs.police.chance(0.45)),
                None => return,
            },
        };
        let kind = if team || roll { CarKind::Swat } else { CarKind::Police };
        let id = self.spawn_car(kind, p[0], p[1], hd, 0);
        let c = self.car_mut(id).unwrap();
        c.driver = Driver::Ai;
        c.hb = false;
        c.pristine = false;
        c.officers = if kind == CarKind::Swat { 4 } else { 2 };
        c.vx = hd.sin() * 15.0;
        c.vz = hd.cos() * 15.0;
        c.ai = Some(ai);
    }

    /// Where a police car sent after him comes on when no junction will do (`dispatch`): a lane
    /// of a road the traffic uses, 90 to 210 m from him and out of the camera's view, as the
    /// traffic comes on (`Sim::in_sight`), facing the way along it that brings it nearer him.
    /// The car's way on, where and which way it faces; none such found, `None`.
    fn road_in(&mut self) -> Option<(Ai, [f32; 2], f32)> {
        let n = crate::roads::net();
        let (px, pz) = (self.player.x, self.player.z);
        // (by their keys, not their numbers, `Net::ekey`)
        let mut near = n.edges_in(px - 210.0, pz - 210.0, px + 210.0, pz + 210.0);
        near.retain(|e| {
            let ed = &n.edges[*e as usize];
            ed.class.traffic() && !ed.unadopted && ed.len - ed.ta - ed.tb >= 24.0 && !self.closed_edge(*e)
        });
        near.sort_by_key(|e| (n.ekey(*e), *e));
        for _ in 0..14 {
            if near.is_empty() {
                return None;
            }
            let e = near[self.rngs.police.idx(near.len())];
            let ed = &n.edges[e as usize];
            let s = self.rngs.police.range(ed.ta + 8.0, ed.len - ed.tb - 8.0);
            let off = |q: [f32; 2]| (q[0] - px).hypot(q[1] - pz);
            let fwd = off(ed.at(s + 5.0).0) < off(ed.at(s - 5.0).0);
            if ed.oneway && !fwd {
                continue;
            }
            let (p, hd) = n.lane(e, s, fwd);
            if !(90.0..=210.0).contains(&off(p)) || self.in_sight(p[0], p[1], SPAWN_SEEN) {
                continue;
            }
            if self.cars.iter().any(|c| !c.asleep && (c.x - p[0]).abs() < 12.0 && (c.z - p[1]).abs() < 12.0) {
                continue;
            }
            let (from, to) = if fwd { (ed.a, ed.b) } else { (ed.b, ed.a) };
            let mut ai = Ai { chase: true, fi: from as i32, fj: 0, ti: to as i32, tj: 0, ..Default::default() };
            let next = self.pick_next(&ai, true);
            ai.ni = next.0;
            ai.nj = next.1;
            return Some((ai, p, hd));
        }
        None
    }
}
