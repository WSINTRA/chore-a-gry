//! The mobility scooter (`CarKind::Scooter`, assets/scooter.py): a Class 3 pavement scooter,
//! souped up. Ridden by him it is a vehicle as any other, but slow (flat out at 8 mph), light,
//! with a tight turn on its tiller and an electric brake that stops it the moment the throttle
//! is let go; it bogs on grass. Its own drive function; no other kind's handling is touched,
//! and it is never in the traffic or at a kerb.
//!
//! Old lads ride them along the pavements (`rider_look`: a passer-by turned, now and then, into
//! `Look::Folk(FolkId::Scooter, ..)`, by `compare::Rule::Scooters`): a rider is somebody on foot
//! as a mum with a pram is (the pavement's way, the scooter's room on the ground as her pram's:
//! `carry::SCOOTER`), at about 4 mph (`look::SCOOTER_PACE`), drawn sat on one
//! (`render/folk.rs`). Knocked down, he comes off it and it is left where he was, a vehicle with
//! nobody on it (`riders_down`); F beside him (nearer than any vehicle) tips him off it and takes
//! it, as a car is taken from its driver, with the same heat (`tip_off_near`).
use super::*;

/// Top speed, m/s (3.6 is 8 mph: a Class 3 with its governor taken off), and the pull, m/s^2.
pub const MAX: f32 = 3.6;
pub const ACC: f32 = 1.6;
/// Backwards, m/s.
pub const REVERSE: f32 = 1.2;
/// What grass, a field or the moor leave it of its top speed.
pub const SOFT: f32 = 0.6;
/// The tightest circle it turns, metres of radius (the dumper 4.2, a car about 3).
pub const TURN_R: f32 = 1.5;
/// How fast the tiller follows the keys (a share of full lock a second; a car's wheel 5).
pub(crate) const STEER_RATE: f32 = 3.5;
/// The electric brake off the throttle (a share of its speed a second), and rolling on it.
const BRAKE: f32 = 4.0;
const ROLLING: f32 = 0.08;
/// Where he stands to get on: beside the seat (metres out to the side, metres ahead of its
/// middle).
pub(crate) const STEP: (f32, f32) = (0.62, -0.30);
/// How fast a rider goes frightened, m/s: flat out at the pavement's 4 mph and a bit.
pub(crate) const FLEE: f32 = 2.2;
/// How near (metres, from him to the rider) F tips a rider off.
const REACH: f32 = 2.6;
/// What taking one off its rider brings, as a car taken from its driver (`try_enter`).
const HEAT: (f32, u8) = (10.0, 1);

pub(crate) const SPEC: Spec = Spec { len: 1.54, w: 0.60, h: 0.3, max: MAX, acc: ACC, hp: 40.0, mass: 0.12 };

/// The shrouds' colours: burgundy, post-box red, navy, silver, bottle green, sky blue.
pub const COLORS: [u32; 6] = [0x6a1420, 0x9a1a1a, 0x1c2a5a, 0xa8adb2, 0x1e4a34, 0x3f74b0];

/// The colour of the scooter rider `id` rides (and leaves behind).
pub fn color_of(id: u32) -> u32 {
    COLORS[(crate::math::hash(id as i32, 7, 4113) % COLORS.len() as u32) as usize]
}

/// One step of a scooter's going (inside `Sim::car_physics`): its speed ahead and across (`vf`,
/// `vl`, in its own frame) after the throttle `th`, the brakes and the turn; its turn is set on
/// it.
pub(crate) fn drive(c: &mut Car, th: f32, mut vf: f32, mut vl: f32, sand: bool, dt: f32) -> (f32, f32) {
    let max = MAX * (1.0 + c.boost) * if c.hp < 15.0 { 0.6 } else { 1.0 } * if c.soft { SOFT } else { 1.0 } * if sand { 0.5 } else { 1.0 };
    if th > 0.0 {
        if vf < 0.0 {
            vf += th * 5.0 * dt;
        } else if vf < max {
            // (the controller holds the pull right up to its pace)
            vf = (vf + th * ACC * dt).min(max.max(vf));
        } else {
            vf -= (vf - max) * 2.0 * dt;
        }
    } else if th < 0.0 {
        if vf > 0.3 {
            vf += th * 5.0 * dt;
        } else if vf > -REVERSE {
            vf += th * ACC * 0.6 * dt;
        }
    }
    vf -= vf * if th == 0.0 { BRAKE } else { ROLLING } * dt;
    if c.hb {
        vf -= vf.signum() * vf.abs().min(6.0 * dt);
    }
    // (small hard tyres, no sliding)
    vl *= (-12.0 * dt).exp();
    // the turn: the same tight circle at any pace
    c.yaw_rate = c.steer * vf / TURN_R;
    c.h += c.yaw_rate * dt;
    (vf, vl)
}

/// Who rides a scooter along the pavement: now and then a passer-by (`Look::Town`) where the
/// old folk get about (the centre and the Front most, the terraces, closes and villages, less
/// on the estates; never at the docks or the works) is an old lad on his scooter. Decided by
/// the look itself, as `folk_look` is (no draw from the game's random numbers), and only while
/// `compare::Rule::Scooters` is on; anyone else is left as they are.
pub fn rider_look(look: Look, x: f32, z: f32) -> Look {
    use crate::roads::layout::Pattern;
    let Look::Town(n) = look else { return look };
    if !crate::compare::on(crate::compare::Rule::Scooters) {
        return look;
    }
    let lay = &crate::roads::net().layout;
    let docks = lay.areas.iter().any(|a| matches!(a.kind.as_str(), "docks" | "quay" | "works") && (crate::roads::poly_contains(&a.poly, [x, z]) || crate::roads::poly_dist(&a.poly, [x, z]) < 60.0));
    if docks {
        return look;
    }
    // (chance out of 256 that a passer-by here rides one: `RIDERS`)
    let chance = match lay.district_at([x, z]).map(|d| lay.districts[d].pattern) {
        Some(Pattern::Centre | Pattern::Front) => RIDERS[0],
        Some(Pattern::Terraces | Pattern::Closes | Pattern::Village) => RIDERS[1],
        Some(Pattern::Estate | Pattern::Avenues | Pattern::Towers) => RIDERS[2],
        _ => 0,
    };
    // (other bits of the look than `folk_look` rolls with)
    let roll = (n.wrapping_mul(0x85eb_ca6b) >> 23) & 0xff;
    if roll < chance {
        // (at the height he was given)
        Look::Folk(FolkId::Scooter, ((n / 10) % 8) as u8)
    } else {
        look
    }
}

/// How many passers-by in 256 ride a scooter: in the centre and on the Front, on the terraces,
/// closes and in the villages, on the estates.
pub const RIDERS: [u32; 3] = [14, 10, 6];

/// The old lad off his scooter: the passer-by in the old lad's model, at his height.
pub fn afoot(look: Look) -> Look {
    match look {
        Look::Folk(FolkId::Scooter, h) => Look::town(4, (h % 8) as u32),
        l => l,
    }
}

/// Is this somebody riding a scooter along the pavement?
pub fn rides(look: Look) -> bool {
    look.folk() == Some(FolkId::Scooter)
}

/// The scooters' systems in the step: riders knocked down come off theirs, after the people
/// have been stepped and struck.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Settle, |s, _, _| s.riders_down())];

impl Sim {
    /// Rider `i` comes off his scooter: it is left where he was, heading his way, a vehicle with
    /// nobody on it, in its colour (`color_of`); he is on his feet as the passer-by he is
    /// (`afoot`). Pushed off by somebody at `from`, he goes over away from them. Returns the
    /// scooter's place among the vehicles.
    pub(crate) fn off_scooter(&mut self, i: usize, from: Option<(f32, f32)>) -> usize {
        let (x, z, hd, id, look) = {
            let h = &self.humans[i];
            (h.x, h.z, h.heading, h.id, h.look)
        };
        let car = self.spawn_car(CarKind::Scooter, x, z, hd, color_of(id));
        let ci = self.cars.len() - 1;
        debug_assert_eq!(self.cars[ci].id, car);
        // (not kept for ever where it was left: it goes as a left car goes, `manage`)
        self.cars[ci].pristine = false;
        self.humans[i].look = afoot(look);
        self.tell(Event::ScooterOff { by_player: from.is_some() });
        if let Some((fx, fz)) = from {
            let h = &mut self.humans[i];
            let (dx, dz) = (h.x - fx, h.z - fz);
            let d = dx.hypot(dz).max(0.1);
            // off the side of it away from him, and over; but not into a wall or a shop front
            // beside the pavement: then off the other side
            let (sx, sz) = (hd.cos(), -hd.sin());
            let mut side = if dx * sx + dz * sz >= 0.0 { 1.0 } else { -1.0 };
            let walled = |k: f32| (1..=3).any(|n| self.world.inside_solid(x + sx * k * 0.5 * n as f32, z + sz * k * 0.5 * n as f32, 0.0));
            if walled(side) && !walled(-side) {
                side = -side;
            }
            let h = &mut self.humans[i];
            h.x += sx * side * 0.3;
            h.z += sz * side * 0.3;
            h.kx = sx * side * 1.6 + dx / d * 0.6;
            h.kz = sz * side * 1.6 + dz / d * 0.6;
            h.vy = 1.4;
            self.knock_human(i, 2.2);
            let h = &mut self.humans[i];
            h.panic = 9.0;
            h.threat = (fx, fz);
            h.node = None;
            self.snd("thud", x, z, 0.7);
        }
        ci
    }

    /// SCOOTER HOOK (`try_enter`): F on foot with a rider within reach of him, nearer than the
    /// nearest vehicle (`car_d` away): he is tipped off his scooter and it is the one taken, as
    /// a vehicle is taken from its driver, with the heat that brings. Returns the scooter's
    /// place among the vehicles.
    pub(crate) fn tip_off_near(&mut self, px: f32, pz: f32, car_d: f32) -> Option<usize> {
        let i = (0..self.humans.len())
            .filter(|i| {
                let h = &self.humans[*i];
                rides(h.look) && h.kind == HKind::Ped && !h.dead && h.rag.is_none() && !h.actor && !h.posted
            })
            .map(|i| (i, (self.humans[i].x - px).hypot(self.humans[i].z - pz)))
            .filter(|(_, d)| *d < REACH && *d < car_d)
            .min_by(|a, b| a.1.total_cmp(&b.1))?
            .0;
        let ci = self.off_scooter(i, Some((px, pz)));
        self.crime(HEAT.0, HEAT.1);
        Some(ci)
    }

    /// The rider within reach of him that F would tip off, if any (for the prompt).
    pub(crate) fn rider_in_reach(&self) -> bool {
        let (px, pz) = (self.player.x, self.player.z);
        let car_d = self.cars.iter().filter(|c| !c.wreck && c.burn < 0.0 && !c.unhitched).map(|c| (c.x - px).hypot(c.z - pz)).fold(4.4f32, f32::min);
        self.humans.iter().any(|h| rides(h.look) && h.kind == HKind::Ped && !h.dead && h.rag.is_none() && !h.actor && !h.posted && {
            let d = (h.x - px).hypot(h.z - pz);
            d < REACH && d < car_d
        })
    }

    /// Riders knocked down (run down, hit, shot) come off their scooters, which are left where
    /// they fell (`off_scooter`).
    pub(crate) fn riders_down(&mut self) {
        for i in 0..self.humans.len() {
            let h = &self.humans[i];
            if rides(h.look) && (h.rag.is_some() || h.dead) {
                self.off_scooter(i, None);
            }
        }
    }
}

/// The scooters' prompt for the use key: beside a rider, before the vehicle's.
pub(crate) const PROMPTS: &[Prompt] = &[|s| s.rider_in_reach().then_some("Tip him off his scooter")];

/// Stands a scooter at (`x`, `z`) on the map, heading `h`, parked: nobody on it, the brake on,
/// in colour `color`. Returns the vehicle's number.
pub(crate) fn park(sim: &mut Sim, x: f32, z: f32, h: f32, color: u32) -> u32 {
    sim.spawn_car(CarKind::Scooter, x, z, h, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scooter(soft: bool) -> Car {
        Car { kind: CarKind::Scooter, hp: SPEC.hp, driver: Driver::Player, soft, burn: -1.0, ..Default::default() }
    }

    /// Runs it for `t` seconds with the throttle and steering held; returns its speed ahead.
    fn run(c: &mut Car, th: f32, steer: f32, t: f32) -> f32 {
        let dt = 1.0 / 60.0;
        let mut vf = c.vx;
        c.steer = steer;
        for _ in 0..(t / dt) as usize {
            vf = drive(c, th, vf, 0.0, false, dt).0;
        }
        c.vx = vf;
        vf
    }

    /// The basics: flat out at about 8 mph in a few seconds, slower than the dumper, slower on
    /// grass, stopped by its brake in about a second off the throttle, slow backwards, and
    /// light (lighter than the bike).
    #[test]
    fn it_is_slow_light_and_stops_at_once() {
        let (mut road, mut grass) = (scooter(false), scooter(true));
        let v2 = run(&mut road, 1.0, 0.0, 2.5);
        assert!(v2 > MAX * 0.95, "{v2} m/s after two and a half seconds");
        let top = run(&mut road, 1.0, 0.0, 10.0);
        let mph = top * 2.23694;
        assert!((7.5..8.5).contains(&mph), "flat out at {mph} mph");
        assert!(top < dumper::MAX * 0.6);
        let soft = run(&mut grass, 1.0, 0.0, 10.0);
        assert!(soft < top * 0.7, "{soft} m/s on grass against {top} on the road");
        let after = run(&mut road, 0.0, 0.0, 1.2);
        assert!(after < 0.1, "still doing {after} m/s 1.2 s off the throttle");
        let back = run(&mut road, -1.0, 0.0, 4.0);
        assert!(back < -1.0 && back > -REVERSE - 0.05, "backwards at {back} m/s");
        assert!(SPEC.mass < CarKind::Moto.spec().mass);
    }

    /// It turns a tight circle on its tiller: `TURN_R` at a crawl and flat out, tighter than
    /// the dumper's.
    #[test]
    fn it_turns_a_tight_circle() {
        for (th, t) in [(0.3f32, 2.0f32), (1.0, 8.0)] {
            let mut c = scooter(false);
            let v = run(&mut c, th, 1.0, t);
            let r = v / c.yaw_rate;
            assert!((r - TURN_R).abs() < 0.05, "a circle of {r} m at {v} m/s");
        }
        assert!(TURN_R < dumper::TURN_R);
    }

    /// The rider's look: off his scooter he is the old lad he is, at his height; and nobody
    /// else is changed by it.
    #[test]
    fn off_it_he_is_the_old_lad() {
        for h in 0..8u8 {
            let on = Look::Folk(FolkId::Scooter, h);
            assert!(rides(on));
            let off = afoot(on);
            assert_eq!(off.town_model(), Some(4));
            assert_eq!(off.person(), on.person());
            assert!((off.size() - on.size()).abs() < 1e-6);
            assert!(!rides(off));
        }
        assert_eq!(afoot(Look::Folk(FolkId::Mum, 3)), Look::Folk(FolkId::Mum, 3));
        assert!(Look::Folk(FolkId::Scooter, 0).pace() * 1.5 > 1.5 && Look::Folk(FolkId::Scooter, 0).pace() * 1.98 < 2.1);
    }

    /// With the rule off nobody rides one; with it on, some passers-by do in the centre (and
    /// only passers-by), and the same look in the same place always does or does not.
    #[test]
    fn some_passers_by_ride_one_by_the_rule() {
        let n = crate::roads::net();
        let lay = &n.layout;
        let centre = (0..lay.districts.len()).find(|d| matches!(lay.districts[*d].pattern, crate::roads::layout::Pattern::Centre)).expect("a centre");
        let p = (0..n.edges.len()).map(|e| n.edges[e].at(n.edges[e].len * 0.5).0).find(|p| lay.district_at(*p) == Some(centre)).expect("a road in the centre");
        let looks: Vec<Look> = (0..4000u32).map(|k| Look::Town(k * 37 + 5)).collect();
        crate::compare::set(crate::compare::Rule::Scooters, false);
        assert!(looks.iter().all(|l| rider_look(*l, p[0], p[1]) == *l));
        crate::compare::set(crate::compare::Rule::Scooters, true);
        let riders = looks.iter().filter(|l| rides(rider_look(**l, p[0], p[1]))).count();
        let share = riders as f32 / looks.len() as f32;
        assert!((0.03..0.08).contains(&share), "{riders} of {} ride one", looks.len());
        assert_eq!(rider_look(Look::Folk(FolkId::Mum, 2), p[0], p[1]), Look::Folk(FolkId::Mum, 2));
        assert!(looks.iter().all(|l| rider_look(*l, p[0], p[1]) == rider_look(*l, p[0], p[1])));
    }
}
