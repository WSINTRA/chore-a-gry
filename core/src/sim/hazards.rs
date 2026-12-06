//! What hurts: the weapons and their fire, ray casting, explosions, harm to the player and the
//! townspeople (knocked down, killed, nicked, patched up), rockets, pickups, and the loose props and
//! broken hydrants. Moved out of `sim.rs` as it was (AGILE.md 10.1).
use crate::footing::{self, Asker, Hint};
use super::*;

/// What hurt somebody.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Harm {
    Fists = 0,
    /// Run down by a vehicle he was driving.
    Motor = 1,
    Gun = 2,
    /// An explosion: a rocket, a car going up.
    Blast = 3,
}

pub(crate) struct Weapon {
    pub(crate) name: &'static str,
    pub(crate) snd: &'static str,
    pub(crate) dmg: f32,
    pub(crate) rate: f32,
    pub(crate) spread: f32,
    pub(crate) pellets: u32,
    pub(crate) auto: bool,
}

pub(crate) const WEAPONS: [Weapon; 4] = [
    Weapon { name: "Pistol", snd: "pistol", dmg: 26.0, rate: 0.28, spread: 0.008, pellets: 1, auto: false },
    Weapon { name: "SMG", snd: "smg", dmg: 15.0, rate: 0.075, spread: 0.022, pellets: 1, auto: true },
    Weapon { name: "Shotgun", snd: "shotgun", dmg: 14.0, rate: 0.75, spread: 0.06, pellets: 8, auto: false },
    Weapon { name: "Launcher", snd: "launcher", dmg: 160.0, rate: 1.1, spread: 0.0, pellets: 1, auto: false },
];

pub(crate) struct Rocket {
    pub(crate) id: u32,
    pub(crate) p: V3,
    pub(crate) d: V3,
    pub(crate) life: f32,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PickKind {
    Health,
    Armor,
    Ammo,
    Cash,
}

pub struct Pickup {
    pub(crate) id: u32,
    pub(crate) kind: PickKind,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) ttl: f32,
    pub(crate) amount: i64,
    /// 0 = an ordinary pickup. 1 = job marker, 2 = work board: markers only, never collected.
    pub(crate) tag: u8,
}

/// Loose street object that can be knocked over and thrown around.
#[derive(Default)]
pub struct Prop {
    pub(crate) id: u32,
    pub(crate) kind: PropKind,
    pub(crate) color: u32,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) z: f32,
    pub(crate) vx: f32,
    pub(crate) vy: f32,
    pub(crate) vz: f32,
    pub(crate) yaw: f32,
    pub(crate) tumble: f32,
    pub(crate) spin: f32,
    /// 0 standing, 1 airborne, 2 lying
    pub(crate) state: u8,
    /// STORY HOOK: a scene's own (`prop` in a scene, a seat put under someone sat): kept while
    /// the scene runs wherever he goes, not dropped with the map cell it stands in (a scene put
    /// out far off, as 12-home's bale at the camp while he is still on the moor road), and taken
    /// away by the director when the scene is done with it.
    pub(crate) keep: bool,
}

pub(super) enum Hit {
    None,
    Human(usize),
    Car(usize),
    Heli,
    World,
}

pub(super) fn ray_sphere(o: V3, d: V3, c: V3, r: f32) -> Option<f32> {
    let oc = o - c;
    let b = oc.dot(&d);
    let cc = oc.dot(&oc) - r * r;
    let disc = b * b - cc;
    if disc < 0.0 {
        return None;
    }
    let t = -b - disc.sqrt();
    (t > 0.0).then_some(t)
}

/// Going down: the screen goes black over the last this many seconds before he is back on his
/// feet (of the 4.5 s `end_run` gives), and comes back over `WAKE` seconds after (`down_fade`).
const DOWN_FADE: f32 = 1.5;
const WAKE: f32 = 1.4;

/// Knocked down in a street, he comes to on its pavement if it is within this many metres of
/// where he fell; further from any, where he fell.
pub(super) const COME_TO: f32 = 30.0;

/// The message when he goes down or is nicked (first-ten.md FT7): what happened, and where he
/// will be and what went. `story`: a scene has him back where its stage began; `(x, z)`: where
/// it happened; `cash`: what was taken of his money; `lost`: what else went (`Systems::lost`).
/// "FLOGGED · You came to on Tide Street · −£12, the job" / "NICKED · Let go with a caution ·
/// −£12, the job and £30 of stock"; "Nothing taken" when nothing was.
pub(crate) fn down_says(nicked: bool, story: bool, x: f32, z: f32, cash: i64, lost: &[String]) -> (&'static str, String) {
    let place = if nicked {
        "Let go with a caution".to_string()
    } else if story {
        "You came to where you set off from".to_string()
    } else if crate::compare::on(crate::compare::Rule::Cometo) {
        match crate::world::street_at(x, z) {
            Some(s) => format!("You came to on {s}"),
            None => "You came to where you fell".to_string(),
        }
    } else {
        "You came to a street away".to_string()
    };
    let mut went: Vec<String> = vec![];
    if cash > 0 {
        went.push(format!("\u{2212}\u{a3}{cash}"));
    }
    went.extend(lost.iter().cloned());
    let went = if went.is_empty() { "Nothing taken".to_string() } else { went.join(", ") };
    (if nicked { "NICKED" } else { "FLOGGED" }, format!("{place} \u{b7} {went}"))
}

impl Sim {
    pub(crate) fn hurt_player(&mut self, dmg: f32) {
        // STORY HOOK: nothing hurts him in a cut scene or a conversation (`Asked::shield`)
        // (nor when it is asked that nothing does: `Asked::unhurt`)
        if self.player.dead || self.asked.shield || self.asked.unhurt {
            return;
        }
        let a = self.player.armor.min(dmg);
        self.player.armor -= a;
        self.player.hp -= dmg - a;
        self.player.regen_t = 6.0;
        // being hit stops him getting in (he is left on his feet) and hurries him out
        self.player.board = None;
        self.fx.push(Fx::Hurt);
        if self.player.hp <= 0.0 {
            self.player.hp = 0.0;
            self.end_run(false);
        }
    }

    pub(crate) fn end_run(&mut self, busted: bool) {
        // STORY HOOK: never arrested or put in hospital in a cut scene or a conversation
        // (never put in hospital when nothing hurts him, never nicked with no police)
        if self.player.dead || self.asked.shield || (self.asked.unhurt && !busted) || (self.asked.no_police && busted) {
            return;
        }
        self.player.dead = true;
        self.busted = busted;
        // what else goes with it, asked before it goes (the job he was on: `Systems::lost`)
        let lost: Vec<String> = self.systems.lost.iter().filter_map(|f| f(self, busted)).collect();
        // (whoever keeps count of his arrests is told, and whoever had work for him)
        self.tell(Event::Out { nicked: busted });
        self.respawn_t = 4.5;
        self.player.board = None;
        if let Some(i) = self.player_car() {
            let c = &mut self.cars[i];
            c.driver = Driver::None;
            c.throttle = 0.0;
            c.hb = true;
            self.player.x = c.x + c.h.cos() * 2.0;
            self.player.z = c.z - c.h.sin() * 2.0;
            self.player.car = None;
        }
        if !busted && self.player.rag.is_none() {
            let p = &mut self.player;
            p.rag = Some(Box::new(Ragdoll::new(p.x, p.y, p.z, p.heading, v3(p.kx, p.vy.max(0.5), p.kz), &mut self.rngs.fx)));
        }
        // the fine or the bill is taken now, the sum the message says (not a tenth of whatever
        // he has by the time he is back on his feet)
        let loss = self.player.cash.max(0) / 10;
        self.player.cash -= loss;
        // the message says where he will be and what went (first-ten.md FT7)
        let (head, sub) = down_says(busted, self.asked.retry.is_some(), self.player.x, self.player.z, loss, &lost);
        self.fx.push(Fx::Big(head.into(), sub));
        self.fx.push(Fx::Sound { name: "fail", vol: 1.0 });
    }

    pub(super) fn respawn(&mut self) {
        // (out of any vehicle he was put in while down: the harness's `mount`)
        if let Some(i) = self.player_car() {
            self.cars[i].driver = Driver::None;
            self.player.car = None;
        }
        let retry = self.asked.retry;
        let p = &mut self.player;
        p.dead = false;
        p.rag = None;
        p.hp = 100.0;
        p.armor = 0.0;
        // STORY HOOK: in a scene, back where the stage he was on began (its retry point)
        if let Some((x, z, h)) = retry {
            p.x = x;
            p.z = z;
            p.heading = h;
        } else if !self.busted && crate::compare::on(crate::compare::Rule::Cometo) {
            // knocked down, he comes to where he fell: on the pavement beside it if it was in a
            // street (first-ten.md FT7, the rule `cometo`)
            let n = crate::roads::net();
            if let Some(sp) = n.spot_near([p.x, p.z], COME_TO) {
                let q = n.pave(sp);
                p.x = q[0];
                p.z = q[1];
            }
        } else {
            // on the pavement of a street a little way from where it ended (south of it when the
            // police took him, let go with a caution; north when he was knocked down and the
            // rule `cometo` is off)
            let n = crate::roads::net();
            let want = [p.x, p.z + if self.busted { 90.0 } else { -90.0 }];
            if let Some(sp) = n.spot_near(want, 2000.0) {
                let q = n.pave(sp);
                p.x = q[0];
                p.z = q[1];
            }
            p.heading = -PI / 2.0;
        }
        p.y = footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y;
        p.kx = 0.0;
        p.kz = 0.0;
        p.ammo = [-1, p.ammo[1].max(200), p.ammo[2].max(20), p.ammo[3].max(4)];
        self.cam.yaw = self.player.heading;
        self.clear_heat(None);
        // the police go (a story scene's own constable and police car stay: they are its cast)
        for h in self.humans.iter_mut() {
            if h.kind != HKind::Ped && !h.actor {
                h.remove = true;
            }
        }
        for c in self.cars.iter_mut() {
            if c.kind.is_cop() && !c.job {
                c.dead = true;
            }
        }
        self.heli.active = false;
        self.heli.down = false;
        self.heli.respawn = 0.0;
        self.wake_t = WAKE;
        self.fx.push(Fx::ClearBig);
    }

    /// How black the screen is for going down: it fades out over the last moments before he is
    /// put back on his feet and in again after, so the move is never seen.
    pub fn down_fade(&self) -> f32 {
        if self.player.dead && self.respawn_t > 0.0 {
            ((DOWN_FADE - self.respawn_t) / (DOWN_FADE - 0.3)).clamp(0.0, 1.0)
        } else {
            (self.wake_t / (WAKE - 0.4)).clamp(0.0, 1.0)
        }
    }

    /// `how`: what did it (for the run record, when it was him).
    pub(crate) fn hurt_human(&mut self, i: usize, dmg: f32, by_player: bool, kx: f32, kz: f32, how: Harm) {
        let (kind, x, y, z, dead_now, id);
        {
            let h = &mut self.humans[i];
            if h.dead {
                return;
            }
            h.hp -= dmg;
            h.kx += kx;
            h.kz += kz;
            kind = h.kind;
            x = h.x;
            y = h.y;
            z = h.z;
            id = h.id;
            if h.hp <= 0.0 {
                h.dead = true;
                h.dead_t = 0.0;
                h.aiming = false;
                dead_now = true;
                match h.rag.as_mut() {
                    Some(rd) => rd.impulse(v3(kx, 0.5, kz) * 0.5),
                    None => h.rag = Some(Box::new(Ragdoll::new(h.x, h.y, h.z, h.heading, v3(h.kx, h.vy.max(0.0), h.kz), &mut self.rngs.fx))),
                }
            } else {
                dead_now = false;
                if kind == HKind::Ped {
                    h.panic = 8.0;
                    h.threat = (self.player.x, self.player.z);
                }
            }
        }
        self.fx.push(Fx::Blood { p: v3(x, y + 1.2, z) });
        // (the town's people and police he hurt, and how: whoever keeps count is told)
        if by_player && !self.player.dead && !self.asked.stand_down {
            self.tell(Event::Harmed { id, police: kind != HKind::Ped, how, dead: dead_now });
        }
        // (nobody hurt or killed leaves him anything: no cash on the ground, nothing paid for
        // an officer)
        if by_player {
            // run down: it is seen and rung in, and a death on the road brings armed response
            let motor = how == Harm::Motor;
            if kind == HKind::Ped {
                self.crime(8.0, 1);
                if dead_now {
                    self.crime(14.0, if motor { 2 } else { 1 });
                }
            } else {
                self.crime(18.0, 2);
                if dead_now {
                    self.crime(35.0, 3);
                }
            }
            if motor {
                self.reported(if dead_now { REPORTED_KILLED } else { REPORTED_HURT });
            }
        }
    }

    /// Knocks a living character off their feet for a moment.
    pub(crate) fn knock_human(&mut self, i: usize, secs: f32) {
        let h = &mut self.humans[i];
        if h.dead || h.rag.is_some() {
            return;
        }
        let mut rd = Ragdoll::new(h.x, h.y, h.z, h.heading, v3(h.kx, h.vy.max(0.0), h.kz), &mut self.rngs.fx);
        rd.t = secs;
        h.rag = Some(Box::new(rd));
        h.aiming = false;
    }

    pub fn knock_player(&mut self, secs: f32) {
        if self.asked.shield {
            return;
        }
        self.player.board = None;
        let p = &mut self.player;
        if p.car.is_some() || p.rag.is_some() {
            return;
        }
        let mut rd = Ragdoll::new(p.x, p.y, p.z, p.heading, v3(p.kx, p.vy.max(0.0), p.kz), &mut self.rngs.fx);
        rd.t = secs;
        p.rag = Some(Box::new(rd));
    }

    pub(super) fn explode(&mut self, p: V3, radius: f32, dmg: f32, by_player: bool) {
        self.fx.push(Fx::Explosion { p, size: radius / 9.0 });
        self.snd("boom", p.x, p.z, 1.4);
        let dp = (p.x - self.player.x).hypot(p.z - self.player.z);
        self.cam.shake = self.cam.shake.max((1.0 - dp / 60.0).max(0.0) * 0.9);
        for i in 0..self.humans.len() {
            let (dx, dz) = (self.humans[i].x - p.x, self.humans[i].z - p.z);
            let d = dx.hypot(dz);
            if d < radius {
                let f = 1.0 - d / radius;
                let n = d.max(0.3);
                self.humans[i].vy = 4.0 + 5.0 * f;
                self.hurt_human(i, dmg * f, by_player, dx / n * 12.0 * f, dz / n * 12.0 * f, Harm::Blast);
                self.knock_human(i, 2.0);
            }
        }
        for pr in self.props.iter_mut() {
            let (dx, dz) = (pr.x - p.x, pr.z - p.z);
            let d = dx.hypot(dz);
            if d < radius + 1.0 {
                let f = 1.0 - d / (radius + 1.0);
                let n = d.max(0.3);
                pr.vx = dx / n * 16.0 * f;
                pr.vz = dz / n * 16.0 * f;
                pr.vy = 5.0 + 9.0 * f;
                pr.spin = 9.0;
                pr.state = 1;
            }
        }
        if self.player.car.is_none() && dp < radius {
            let f = 1.0 - dp / radius;
            let n = dp.max(0.3);
            self.player.kx += (self.player.x - p.x) / n * 10.0 * f;
            self.player.kz += (self.player.z - p.z) / n * 10.0 * f;
            self.player.vy = 3.0 + 3.0 * f;
            self.knock_player(1.4);
            self.hurt_player(dmg * f * 0.55);
        }
        for i in 0..self.cars.len() {
            let (dx, dz) = (self.cars[i].x - p.x, self.cars[i].z - p.z);
            let d = dx.hypot(dz);
            let r = radius + 2.0;
            if d < r && d > 0.01 {
                let f = 1.0 - d / r;
                let m = self.cars[i].kind.spec().mass;
                self.cars[i].vx += dx / d * 14.0 * f / m;
                self.cars[i].vz += dz / d * 14.0 * f / m;
                self.hurt_car(i, dmg * f * 0.9, by_player);
            }
        }
        if self.heli.active && !self.heli.down {
            let d = (v3(self.heli.x, self.heli.y, self.heli.z) - p).norm();
            if d < radius + 4.0 {
                self.heli.hp -= dmg * 1.5;
            }
        }
        self.scare(p.x, p.z, 70.0);
    }

    pub(super) fn ray_hit(&self, o: V3, d: V3, max_t: f32, min_t: f32, skip_car: Option<usize>) -> (f32, Hit) {
        let mut best = max_t;
        let mut hit = Hit::None;
        if let Some(t) = self.world.ray_boxes(o, d, best) {
            best = t;
            hit = Hit::World;
        }
        // the ground: march along the ray until it dips under the terrain, then bisect
        {
            let step = 2.5f32;
            let mut t0 = 0.0f32;
            while t0 < best {
                let t1 = (t0 + step).min(best);
                let p = o + d * t1;
                if p.y < ground_y(p.x, p.z) {
                    let (mut a, mut b) = (t0, t1);
                    for _ in 0..6 {
                        let m = (a + b) * 0.5;
                        let q = o + d * m;
                        if q.y < ground_y(q.x, q.z) {
                            b = m;
                        } else {
                            a = m;
                        }
                    }
                    if b > 0.0 && b < best {
                        best = b;
                        hit = Hit::World;
                    }
                    break;
                }
                t0 = t1;
            }
        }
        for (i, h) in self.humans.iter().enumerate() {
            if h.dead || (h.x - o.x).abs() > max_t || (h.z - o.z).abs() > max_t {
                continue;
            }
            for yy in [0.55, 1.35] {
                if let Some(t) = ray_sphere(o, d, v3(h.x, h.y + yy, h.z), 0.5) {
                    if t > min_t && t < best {
                        best = t;
                        hit = Hit::Human(i);
                    }
                }
            }
        }
        for (i, c) in self.cars.iter().enumerate() {
            if Some(i) == skip_car {
                continue;
            }
            let hh = c.kind.spec().h;
            if let Some(t) = ray_sphere(o, d, v3(c.x, ground_y(c.x, c.z) + 0.7 + hh * 0.3, c.z), 1.5 + hh * 0.3) {
                if t > min_t && t < best {
                    best = t;
                    hit = Hit::Car(i);
                }
            }
        }
        if self.heli.active {
            if let Some(t) = ray_sphere(o, d, v3(self.heli.x, self.heli.y, self.heli.z), 2.8) {
                if t > min_t && t < best {
                    best = t;
                    hit = Hit::Heli;
                }
            }
        }
        (best, hit)
    }

    pub(super) fn fire(&mut self) {
        let wi = self.player.weapon;
        let w = &WEAPONS[wi];
        if self.player.ammo[wi] == 0 {
            self.fx.push(Fx::Sound { name: "click", vol: 0.6 });
            self.player.weapon = 0;
            self.player.cd = 0.3;
            return;
        }
        if self.player.ammo[wi] > 0 {
            self.player.ammo[wi] -= 1;
        }
        self.player.cd = w.rate;
        // STEALTH HOOK: everybody in the warehouse hears a shot
        let (px, pz) = (self.player.x, self.player.z);
        self.tell(Event::Shot { x: px, z: pz });
        self.player.aim_t = 0.8;
        let car = self.player_car();
        let o = self.cam.pos;
        let dir = (self.cam.target - self.cam.pos).normalize();
        let min_t = self.cam.dist * 0.9;
        let fwd = v3(self.cam.yaw.sin(), 0.0, self.cam.yaw.cos());
        let muzzle = v3(self.player.x, self.player.y + if car.is_some() { 1.5 } else { 1.45 }, self.player.z) + fwd * 0.6;
        self.fx.push(Fx::Sound { name: w.snd, vol: 1.0 });
        if wi == 3 {
            let (t, _) = self.ray_hit(o, dir, 300.0, min_t, car);
            let aim = o + dir * t;
            let d = (aim - muzzle).normalize();
            let id = self.id();
            self.rockets.push(Rocket { id, p: muzzle + d * 1.2, d, life: 4.0 });
        } else {
            for _ in 0..w.pellets {
                let d = (dir + v3(self.rngs.fx.range(-1.0, 1.0), self.rngs.fx.range(-1.0, 1.0), self.rngs.fx.range(-1.0, 1.0)) * w.spread).normalize();
                let (t, hit) = self.ray_hit(o, d, 240.0, min_t, car);
                let pt = o + d * t;
                self.fx.push(Fx::Tracer { a: muzzle, b: pt, cop: false });
                match hit {
                    Hit::Human(i) => self.hurt_human(i, w.dmg, true, d.x * 2.0, d.z * 2.0, Harm::Gun),
                    Hit::Car(i) => {
                        self.fx.push(Fx::Spark { p: pt });
                        self.hurt_car(i, w.dmg * 0.55, true);
                        let cop = self.cars[i].kind.is_cop();
                        if cop {
                            self.crime(3.0, 2);
                        }
                        if let Some(ai) = self.cars[i].ai.as_mut() {
                            if !ai.chase {
                                ai.panic = 8.0;
                            }
                        }
                    }
                    Hit::Heli => {
                        self.fx.push(Fx::Spark { p: pt });
                        self.heli.hp -= w.dmg;
                    }
                    Hit::World => self.fx.push(Fx::Spark { p: pt }),
                    Hit::None => {}
                }
            }
        }
        self.cam.pitch -= 0.004;
        let (px, pz) = (self.player.x, self.player.z);
        self.scare(px, pz, 45.0);
        self.crime(1.5, 1);
    }

    pub(super) fn update_props(&mut self, dt: f32) {
        // broken hydrants
        let mut j = 0;
        while j < self.jets.len() {
            self.jets[j].2 -= dt;
            let (x, z, t) = self.jets[j];
            if (self.time * 30.0) as i32 % 2 == 0 {
                self.fx.push(Fx::Water { p: v3(x, ground_y(x, z) + 0.3, z) });
            }
            if t <= 0.0 {
                self.jets.swap_remove(j);
            } else {
                j += 1;
            }
        }
        let player_solid = self.player.car.is_none() && self.player.rag.is_none();
        for pi in 0..self.props.len() {
            let (r, _h) = self.props[pi].kind.size();
            // vehicles
            if self.props[pi].state != 1 {
                for ci in 0..self.cars.len() {
                    let (cx, cz, sh, ch, vx, vz, rad, off) = {
                        let c = &self.cars[ci];
                        if (c.x - self.props[pi].x).abs() > 5.0 || (c.z - self.props[pi].z).abs() > 5.0 {
                            continue;
                        }
                        (c.x, c.z, c.h.sin(), c.h.cos(), c.vx, c.vz, c.rad, c.off)
                    };
                    for s in [1.0f32, 0.0, -1.0] {
                        let (qx, qz) = (cx + sh * off * s, cz + ch * off * s);
                        let (dx, dz) = (self.props[pi].x - qx, self.props[pi].z - qz);
                        let d = dx.hypot(dz);
                        if d >= rad + r || d < 1e-4 {
                            continue;
                        }
                        let (nx, nz) = (dx / d, dz / d);
                        let vn = vx * nx + vz * nz;
                        if vn > 2.5 {
                            let spin_sign = self.rngs.fx.sign();
                            let pr = &mut self.props[pi];
                            let standing = pr.state == 0;
                            pr.state = 1;
                            pr.vx = vx * 1.05 + nx * 2.0;
                            pr.vz = vz * 1.05 + nz * 2.0;
                            pr.vy = 2.5 + vn * 0.14;
                            pr.spin = spin_sign * (5.0 + vn * 0.4);
                            pr.yaw = vx.atan2(vz);
                            let (kind, x, z) = (pr.kind, pr.x, pr.z);
                            let heavy = if kind == PropKind::Bench || kind == PropKind::Postbox { 0.93 } else { 0.985 };
                            self.cars[ci].vx *= heavy;
                            self.cars[ci].vz *= heavy;
                            self.snd("clank", x, z, 0.9);
                            let _ = standing;
                            if self.cars[ci].driver == Driver::Player {
                                self.cam.shake = self.cam.shake.max(0.12);
                            }
                        } else if self.props[pi].state == 0 {
                            // slow contact: the object is solid
                            let pen = rad + r - d;
                            let c = &mut self.cars[ci];
                            c.x -= nx * pen;
                            c.z -= nz * pen;
                            let cvn = c.vx * -nx + c.vz * -nz;
                            if cvn < 0.0 {
                                c.vx -= cvn * -nx;
                                c.vz -= cvn * -nz;
                            }
                        }
                        break;
                    }
                }
            }
            let pr = &mut self.props[pi];
            match pr.state {
                0 => {
                    // people walk around standing objects (but whoever is sat on a bench or a
                    // bale stays on it: `crowd.rs` `bench_seat`)
                    let seat = matches!(pr.kind, PropKind::Bench | PropKind::Bale);
                    for h in self.humans.iter_mut() {
                        if h.rag.is_some() || (seat && h.pose != 0 && h.speed < 0.1) {
                            continue;
                        }
                        let (dx, dz) = (h.x - pr.x, h.z - pr.z);
                        if dx.abs() > 1.2 || dz.abs() > 1.2 {
                            continue;
                        }
                        let d = dx.hypot(dz);
                        if d < r + 0.33 && d > 1e-4 {
                            h.x = pr.x + dx / d * (r + 0.33);
                            h.z = pr.z + dz / d * (r + 0.33);
                        }
                    }
                    if player_solid {
                        let (dx, dz) = (self.player.x - pr.x, self.player.z - pr.z);
                        let d = dx.hypot(dz);
                        if d < r + 0.36 && d > 1e-4 {
                            self.player.x = pr.x + dx / d * (r + 0.36);
                            self.player.z = pr.z + dz / d * (r + 0.36);
                        }
                    }
                }
                1 => {
                    pr.vy -= 20.0 * dt;
                    pr.x += pr.vx * dt;
                    pr.y += pr.vy * dt;
                    pr.z += pr.vz * dt;
                    pr.tumble += pr.spin * dt;
                    let (mut x, mut z) = (pr.x, pr.z);
                    if let Some((nx, nz)) = self.world.collide_circle(&mut x, &mut z, r) {
                        let vn = pr.vx * nx + pr.vz * nz;
                        if vn < 0.0 {
                            pr.vx -= 1.5 * vn * nx;
                            pr.vz -= 1.5 * vn * nz;
                        }
                        pr.x = x;
                        pr.z = z;
                    }
                    let gy = footing::at(pr.x, pr.z, Asker::Walker, Hint::NONE).y + r * 0.6;
                    if pr.y < gy {
                        pr.y = gy;
                        if pr.vy < -3.0 {
                            pr.vy = -pr.vy * 0.35;
                        } else {
                            pr.vy = 0.0;
                        }
                        pr.vx *= 0.72;
                        pr.vz *= 0.72;
                        pr.spin *= 0.7;
                        if pr.vx.hypot(pr.vz) < 0.8 && pr.vy == 0.0 {
                            pr.state = 2;
                            pr.vx = 0.0;
                            pr.vz = 0.0;
                            // settle lying on its side
                            let q = PI / 2.0;
                            let k = ((pr.tumble - q) / PI).round();
                            pr.tumble = q + k * PI;
                        }
                    }
                    pr.x = pr.x.min(footing::east_limit(pr.x, pr.z, 0.0));
                }
                _ => {}
            }
        }
    }

    pub(super) fn update_rockets(&mut self, dt: f32) {
        let car = self.player_car();
        let mut i = 0;
        while i < self.rockets.len() {
            let (p, d) = (self.rockets[i].p, self.rockets[i].d);
            let step = 70.0 * dt;
            let (t, hit) = self.ray_hit(p, d, step, 0.0, car);
            self.rockets[i].life -= dt;
            let done = !matches!(hit, Hit::None) || self.rockets[i].life <= 0.0;
            self.fx.push(Fx::Smoke { p, dark: false });
            if done {
                let at = p + d * t.min(step);
                self.rockets.swap_remove(i);
                self.explode(v3(at.x, at.y.max(ground_y(at.x, at.z) + 0.3), at.z), 9.5, 170.0, true);
            } else {
                self.rockets[i].p = p + d * step;
                i += 1;
            }
        }
    }

    pub(super) fn update_pickups(&mut self, dt: f32) {
        if self.player.dead {
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        let mut i = 0;
        while i < self.pickups.len() {
            let pk = &mut self.pickups[i];
            let mut gone = false;
            if pk.ttl > 0.0 {
                pk.ttl -= dt;
                gone = pk.ttl <= 0.0;
            }
            // (not while a cut scene or a conversation has him: he is not looking at the ground)
            if !gone && pk.tag == 0 && !self.asked.shield && (pk.x - px).abs() < 2.4 && (pk.z - pz).abs() < 2.4 {
                let p = &mut self.player;
                let msg = match pk.kind {
                    PickKind::Health if p.hp < 100.0 => {
                        p.hp = 100.0;
                        Some("HEALTH".to_string())
                    }
                    PickKind::Armor if p.armor < 100.0 => {
                        p.armor = 100.0;
                        Some("STAB VEST".to_string())
                    }
                    PickKind::Ammo => {
                        p.ammo[1] += 150;
                        p.ammo[2] += 16;
                        p.ammo[3] += 4;
                        // BOXING HOOK: a gun found is a gun carried (and drawn with the number keys)
                        let first = self.systems.fight.gun(self);
                        Some(if first { "A GUN. THE NUMBER KEYS DRAW IT, G PUTS IT AWAY".to_string() } else { "AMMO".to_string() })
                    }
                    PickKind::Cash => {
                        // (cash on the ground: "a few bar", bar a pound in Angloromani,
                        // story/words.txt; "KUSHTI" is for honest pay, `jobs/run.rs`. Nobody
                        // hurt or killed drops any now, `hurt_human`: nothing else puts it down)
                        p.cash += pk.amount;
                        Some(format!("A FEW BAR  +\u{a3}{}", pk.amount))
                    }
                    _ => None,
                };
                if let Some(m) = msg {
                    gone = true;
                    self.fx.push(Fx::Toast(m));
                    self.fx.push(Fx::Sound { name: "pickup", vol: 1.0 });
                }
            }
            if gone {
                self.pickups.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }
}
