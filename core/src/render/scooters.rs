//! The mobility scooters (`sim/scooter.rs`): an old lad riding his along the pavement, sat
//! upright on it, his hands on its grips and his feet on its deck, the scooter under him (the
//! vehicle's own model, `car_surf(CarKind::Scooter)`, in his scooter's colour, its wheels
//! rolling as he goes); and the player sat on one the same way (`farm_rider`). One left behind
//! or ridden by him is a vehicle as any other (`render/cars.rs`). Either sits to what his
//! scooter does (`Life`, the rule `scootlife`): into a turn, against the pull and the brake,
//! jogged by the flags, his head and hands with it.
use super::cars::{roll_wheels, CarGfx};
use super::farmgfx::{astride, pose_parts};
use super::motos::{rider_gait, Astride};
use super::*;
use crate::sim::scooter;

/// The scooters the old lads ride, by the rider's id: its figure and the metres it has rolled;
/// how each rider sits to his (`Life`), and the player to his, by its vehicle's id.
#[derive(Default)]
pub(super) struct ScooterGfx {
    under: HashMap<u32, (CarGfx, f32)>,
    life: HashMap<u32, Life>,
    his: Option<(u32, Life)>,
    /// each old lad's scooter rolled out of his turn (`turnroll`), by his id
    roll: HashMap<u32, super::turnroll::Sit>,
}

// How a rider sits to what his scooter does (`Life`; the rule `scootlife` turns it all off).
// Tune these: each is one movement, and none moves him at all while the scooter stands.
/// Into a turn: the chest leaned to the inside, radians for each m/s^2 the turn puts across it
/// (its speed times its turn), and at most (the scooter's tightest flat out, 5 m/s^2, is the
/// most).
pub(super) const LEAN: f32 = 0.028;
pub(super) const LEAN_MOST: f32 = 0.14;
/// The same for the player with the rule `turnroll` (`render/turnroll.rs`): leaned in enough to
/// read against the scooter's own roll out of the turn (the chest's tilt shows over the hips as
/// a little over half of itself; more than this and his hands, already at full stretch on the
/// tiller in a turn, snap as the arm straightens).
pub(super) const LEAN_IN: f32 = 0.042;
pub(super) const LEAN_IN_MOST: f32 = 0.17;
/// Pulling away: the chest braced back, radians for each m/s^2 of its pull, and at most.
pub(super) const BRACE: f32 = 0.022;
pub(super) const BRACE_MOST: f32 = 0.07;
/// Braking: the chest thrown forward, radians for each m/s^2 it slows, and at most (the
/// electric brake off the throttle flat out slows it at some 30 m/s^2 at first).
pub(super) const PITCH: f32 = 0.011;
pub(super) const PITCH_MOST: f32 = 0.24;
/// How quickly the body follows (a critically damped spring's stiffness: most of the way in
/// about 4 / it seconds) and how quickly what it feels of the pull and the brake comes and goes.
pub(super) const BODY_OMEGA: f32 = 9.0;
pub(super) const FEEL_RATE: f32 = 10.0;
/// The head into a turn, radians for each radian a second it turns, and at most.
pub(super) const HEAD_INTO: f32 = 0.35;
pub(super) const HEAD_MOST: f32 = 0.42;
/// Cruising straight: now and then a look about to one side, radians, held about `GLANCE_FOR`
/// seconds once in every `GLANCE_EVERY`.
pub(super) const GLANCE: f32 = 0.32;
pub(super) const GLANCE_FOR: f32 = 1.6;
pub(super) const GLANCE_EVERY: f32 = 7.0;
pub(super) const HEAD_OMEGA: f32 = 6.0;
/// The flags under the wheels: his hips jogged on the seat, metres at 8 mph and over, and how
/// much of it nods the chest (radians a metre).
pub(super) const BUMP: f32 = 0.009;
pub(super) const BUMP_NOD: f32 = 2.5;
/// The tiller's turn at full lock, radians (`cars::roll_wheels` turns the tiller so far), which
/// his hands go round with.
pub(super) const TILLER: f32 = 0.52;

/// What a rider's body does for each thing his machine does (`Life::step_by`): the scooter's
/// (`SCOOTER`, the constants above) and the bike's (`render/motolife.rs`). Each is the constant
/// of the same name above, in its units.
#[derive(Clone, Copy, Debug)]
pub(super) struct Tune {
    pub(super) lean: f32,
    pub(super) lean_most: f32,
    pub(super) brace: f32,
    pub(super) brace_most: f32,
    pub(super) pitch: f32,
    pub(super) pitch_most: f32,
    pub(super) head_into: f32,
    pub(super) head_most: f32,
    pub(super) glance: f32,
    pub(super) bump: f32,
    pub(super) bump_nod: f32,
    /// The ground's two waves under the wheels, radians a metre rolled (the flags': 9.1, 23.7).
    pub(super) bump_k: (f32, f32),
}

/// The scooter's rider.
pub(super) const SCOOTER: Tune = Tune { lean: LEAN, lean_most: LEAN_MOST, brace: BRACE, brace_most: BRACE_MOST, pitch: PITCH, pitch_most: PITCH_MOST, head_into: HEAD_INTO, head_most: HEAD_MOST, glance: GLANCE, bump: BUMP, bump_nod: BUMP_NOD, bump_k: (9.1, 23.7) };

/// How he sits on top of the plain seat (`scooter_gait`), this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Sway {
    /// The chest to his left, and forward (radians).
    pub(super) tilt: f32,
    pub(super) duck: f32,
    /// The head turned (left positive) and tipped (up positive) on top of where he looks.
    pub(super) look: (f32, f32),
    /// The hips up off the seat, metres.
    pub(super) bob: f32,
}

/// A rider's body as it goes: what it was doing last frame and where the springs are.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Life {
    /// The speed ahead last frame (`None` before the first).
    was: Option<f32>,
    /// An old lad's heading last frame, for how fast he turns.
    heading: Option<f32>,
    /// The pull (+) or brake (-) it feels, m/s^2, eased.
    feel: f32,
    tilt: (f32, f32),
    duck: (f32, f32),
    look: (f32, f32),
    /// How far the tiller is over, -1 to 1 (left positive), for a rider whose steering is not
    /// known (an old lad's: from how he turns).
    pub(super) lock: f32,
    sway: Sway,
    /// Leans in as `LEAN_IN` has it with the rule `turnroll` on (the player's: an old lad's
    /// swerves round folk keep `LEAN`).
    pub(super) leans_in: bool,
}

impl Life {
    /// One frame of a scooter going `fwd` m/s ahead, turning `turn` radians a second (left
    /// positive), `odo` metres rolled, at the clock `t` (a rider's own: each looks about at his
    /// own times). Nothing at all while it stands and has stood.
    pub(super) fn step(&mut self, fwd: f32, turn: f32, odo: f32, t: f32, dt: f32) -> Sway {
        self.step_by(&SCOOTER, fwd, turn, odo, t, dt)
    }

    /// `step`, for a rider whose body does as `k` says (the bike's: `render/motolife.rs`).
    pub(super) fn step_by(&mut self, k: &Tune, fwd: f32, turn: f32, odo: f32, t: f32, dt: f32) -> Sway {
        if dt <= 0.0 {
            return self.sway;
        }
        let acc = (fwd - self.was.unwrap_or(fwd)) / dt * fwd.signum();
        self.was = Some(fwd);
        self.feel += (acc - self.feel) * (FEEL_RATE * dt).min(1.0);
        let speed = fwd.abs();
        // (into the turn as hard as the turn puts it across him, the speed ahead times the turn)
        let (lk, lmost) = if self.leans_in && super::turnroll::on() { (LEAN_IN, LEAN_IN_MOST) } else { (k.lean, k.lean_most) };
        let lean = (lk * fwd * turn).clamp(-lmost, lmost);
        let pitch = if self.feel >= 0.0 { -(k.brace * self.feel).min(k.brace_most) } else { (-k.pitch * self.feel).min(k.pitch_most) };
        blend::spring(&mut self.tilt.0, &mut self.tilt.1, lean, BODY_OMEGA, dt);
        blend::spring(&mut self.duck.0, &mut self.duck.1, pitch, BODY_OMEGA, dt);
        // the head: into the turn, or cruising straight, now and then a look about
        let into = (k.head_into * turn * fwd.signum()).clamp(-k.head_most, k.head_most);
        let cruise = smooth(speed, 1.0, 2.0) * (1.0 - smooth(turn.abs(), 0.05, 0.2));
        let n = (t / GLANCE_EVERY).floor();
        let u = t - n * GLANCE_EVERY;
        let side = if crate::math::hash(n as i32, 3, 4127) % 2 == 0 { 1.0 } else { -1.0 };
        let glance = if u < GLANCE_FOR { k.glance * side * (u / GLANCE_FOR * PI).sin() } else { 0.0 };
        blend::spring(&mut self.look.0, &mut self.look.1, into + glance * cruise, HEAD_OMEGA, dt);
        // the flags under the small hard wheels: by the ground covered, so the same at every frame rate
        let bob = k.bump * smooth(speed, 0.0, 3.6) * (0.6 * (odo * k.bump_k.0).sin() + 0.4 * (odo * k.bump_k.1 + 1.3).sin());
        self.sway = Sway { tilt: self.tilt.0, duck: self.duck.0 + bob * k.bump_nod, look: (self.look.0, 0.0), bob };
        self.sway
    }
}

/// Puts what `Sway` says on top of the plain seat.
pub(super) fn sway(g: &mut Gait, s: &Sway) {
    g.tilt += s.tilt;
    g.duck += s.duck;
    g.look.0 += s.look.0;
    g.look.1 += s.look.1;
    g.seat += s.bob;
}

/// The scooters' posing (`render::POSING`): with the street, after the people.
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Street, |r, cx| r.sync_scooters(cx.scene, cx.sim, cx.dt))];

/// Sat on a scooter: upright in the seat, knees together over the deck, a hand on each grip of
/// the tiller (`steer`, -1 to 1), turning with it as far as the tiller does (`TILLER`; the rule
/// `scootlife` off: a radian at full lock, as they were).
pub(super) fn scooter_gait(a: &Astride, frame: (V3, UnitQuaternion<f32>), steer: f32, t: f32) -> Gait {
    let lock = if crate::compare::on(crate::compare::Rule::Scootlife) { steer * TILLER } else { steer };
    let mut g = rider_gait(a, frame, lock, 0.0, t, [0.0; 2], 0.0);
    g.duck = 0.06;
    g
}

/// The scooter under a rider: its middle where he is, heading his way, on what he stands on.
fn rider_frame(h: &Human, y: f32) -> (V3, UnitQuaternion<f32>) {
    (v3(h.x, y, h.z), rot_y(h.heading))
}

impl ScooterGfx {
    /// The rider as the scooter he is on has him (`Gait` as it would be on foot given, its
    /// ground `y`): sat on it, keeping his face and what he looks at, and sat to how it goes
    /// (`Life`: from his speed and how his heading turns, the tiller as far over as takes that
    /// turn). Nobody else is changed.
    pub(super) fn seat_rider(&mut self, gait: &mut Gait, h: &Human, dt: f32) {
        if !scooter::rides(h.look) || h.dead {
            return;
        }
        let Some(a) = astride(CarKind::Scooter) else { return };
        // (TURNROLL: his scooter rolled out of his turn, and he with it, by his turn eased:
        // `render/turnroll.rs`; an old lad's heading is uneven from frame to frame as he goes
        // round folk)
        let roll = if super::turnroll::on() {
            let r = self.roll.entry(h.id).or_default();
            let turn = if dt > 0.0 { crate::math::wrap_angle(h.heading - r.heading.unwrap_or(h.heading)) / dt } else { 0.0 };
            r.heading = Some(h.heading);
            let eased = r.ease_turn(turn, dt);
            r.step(&super::turnroll::SCOOTER, h.speed, eased, dt).0
        } else {
            self.roll.clear();
            0.0
        };
        let life = crate::compare::on(crate::compare::Rule::Scootlife).then(|| {
            let l = self.life.entry(h.id).or_default();
            let turn = if dt > 0.0 { crate::math::wrap_angle(h.heading - l.heading.unwrap_or(h.heading)) / dt } else { 0.0 };
            l.heading = Some(h.heading);
            let odo = self.under.get(&h.id).map_or(0.0, |u| u.1);
            let s = l.step(h.speed, turn, odo, gait.t, dt);
            // (the tiller over as far as his turn takes at his speed: `scooter::drive`'s turn)
            let want = if h.speed > 0.3 { (turn * scooter::turn_r(h.speed) / h.speed).clamp(-1.0, 1.0) } else { 0.0 };
            l.lock += (want - l.lock) * (dt * 8.0).min(1.0);
            (s, l.lock)
        });
        let frame = super::turnroll::rolled(rider_frame(h, gait.y), roll);
        let mut g = scooter_gait(&a, frame, life.map_or(0.0, |l| l.1), gait.t);
        (g.perf, g.near, g.fast, g.look) = (gait.perf, gait.near, gait.fast, gait.look);
        g.perf.look = gait.perf.look;
        if let Some((s, _)) = life {
            sway(&mut g, &s);
        }
        *gait = g;
    }

    /// The player sat on his scooter (`car`) as it goes (`Life`); nothing with the rule
    /// `scootlife` off.
    pub(super) fn ride_his(&mut self, gait: &mut Gait, car: Option<&Car>, t: f32, dt: f32) {
        let Some(c) = car.filter(|_| crate::compare::on(crate::compare::Rule::Scootlife)) else {
            self.his = None;
            return;
        };
        if self.his.is_none_or(|h| h.0 != c.id) {
            self.his = Some((c.id, Life { leans_in: true, ..Default::default() }));
        }
        let l = &mut self.his.as_mut().unwrap().1;
        let s = l.step(c.fwd(), c.yaw_rate, c.odo, t, dt);
        sway(gait, &s);
    }
}

impl Render {
    /// The scooters under the old lads riding them: built as one comes into view, posed under
    /// him each frame, dropped once he is off it or gone.
    fn sync_scooters(&mut self, scene: &mut Scene, sim: &Sim, dt: f32) {
        let cam = sim.shot().pos;
        let mut seen = HashSet::new();
        for h in sim.posing().people.iter().filter(|h| scooter::rides(h.look) && !h.dead && h.rag.is_none()) {
            seen.insert(h.id);
            let near = (h.x - cam.x).hypot(h.z - cam.z);
            let detail = near < super::cars::DETAIL_VIEW;
            let y = h.y.max(footing::at(h.x, h.z, Asker::Feet, Hint::at(h.y)).y);
            let odo = self.scooters.under.get(&h.id).map_or(0.0, |u| u.1) + h.speed * dt;
            // (a vehicle as it would be, to draw: his scooter, its wheels as far round as he has gone)
            let steer = self.scooters.life.get(&h.id).filter(|_| crate::compare::on(crate::compare::Rule::Scootlife)).map_or(0.0, |l| l.lock);
            let c = Car { kind: CarKind::Scooter, x: h.x, z: h.z, h: h.heading, color: scooter::color_of(h.id), odo, id: h.id, burn: -1.0, steer, ..Default::default() };
            if self.scooters.under.get(&h.id).is_some_and(|u| u.0.detail != detail) {
                if let Some((old, _)) = self.scooters.under.remove(&h.id) {
                    scene.remove(old.root);
                }
            }
            if !self.scooters.under.contains_key(&h.id) {
                let g = self.build_car(scene, &c, detail);
                self.scooters.under.insert(h.id, (g, odo));
            }
            let roll = self.scooters.roll.get(&h.id).filter(|_| super::turnroll::on()).map_or(0.0, |r| r.roll());
            let frame = super::turnroll::rolled(rider_frame(h, y), roll);
            let s = self.car_surf.get(&CarKind::Scooter).cloned();
            let u = self.scooters.under.get_mut(&h.id).unwrap();
            u.1 = odo;
            set(scene, u.0.root, frame.0, frame.1);
            if detail {
                roll_wheels(scene, &mut u.0, &c, None, dt);
                if let Some(s) = s {
                    super::turnroll::keep_wheels(scene, &u.0, &s, roll);
                    pose_parts(scene, &u.0, &s, &c);
                }
            }
        }
        self.scooters.life.retain(|k, _| seen.contains(k));
        self.scooters.roll.retain(|k, _| seen.contains(k));
        let gone: Vec<u32> = self.scooters.under.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some((g, _)) = self.scooters.under.remove(&k) {
                scene.remove(g.root);
            }
        }
    }
}

/// For the animation audit (`render/animqa`, test builds only): the scooter drawn under an old
/// lad riding one, by his id. Read only.
#[cfg(test)]
impl ScooterGfx {
    pub(super) fn under(&self, rider: u32) -> Option<&CarGfx> {
        self.under.get(&rider).map(|u| &u.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sat on the scooter his hips are over its seat, his hands at its grips and his feet on its
    /// deck, below his hips and ahead of them.
    #[test]
    fn the_rider_sits_on_it() {
        let a = astride(CarKind::Scooter).expect("the scooter's notes");
        let g = scooter_gait(&a, (V3::zeros(), UnitQuaternion::identity()), 0.0, 0.0);
        assert_eq!(g.sit, [1.0, 1.0]);
        assert!((g.seat - a.seat.y).abs() < 1e-4);
        assert!(a.pegs.iter().all(|p| p.y < a.seat.y - 0.3 && p.z > a.seat.z + 0.2), "{:?} {:?}", a.pegs, a.seat);
        assert!(a.bars.iter().all(|b| b.z > a.seat.z + 0.3 && b.y > a.seat.y), "{:?}", a.bars);
        // left grip to his left
        assert!(a.bars[0].x * a.bars[1].x < 0.0);
    }

    /// A scooter run by its own drive (`scooter::drive`), throttle and tiller held for `secs`
    /// each in turn: what the rider's body does at each frame, with the scooter's speed (the
    /// player's, leaning in as `LEAN_IN` has it).
    fn ride(legs: &[(f32, f32, f32)]) -> Vec<(Sway, f32)> {
        let dt = 1.0 / 60.0;
        let mut c = Car { kind: CarKind::Scooter, hp: scooter::SPEC.hp, driver: Driver::Player, burn: -1.0, ..Default::default() };
        let (mut l, mut vf, mut odo, mut t, mut out) = (Life { leans_in: true, ..Default::default() }, 0.0f32, 0.0f32, 0.0f32, vec![]);
        for &(th, steer, secs) in legs {
            c.steer = steer;
            for _ in 0..(secs / dt) as usize {
                vf = scooter::drive(&mut c, th, vf, 0.0, false, dt).0;
                odo += vf * dt;
                t += dt;
                out.push((l.step(vf, c.yaw_rate, odo, t, dt), vf));
            }
        }
        out
    }

    /// Stood still, and stood still all along, he sits exactly as the plain seat has him,
    /// whatever the clock says (no look about, no jog, no lean); and so does a figure given
    /// that.
    #[test]
    fn stood_still_he_sits_still() {
        for (s, _) in ride(&[(0.0, 0.0, 20.0), (0.0, 1.0, 5.0), (0.0, -1.0, 5.0)]) {
            assert_eq!(s, Sway::default());
        }
        let a = astride(CarKind::Scooter).expect("the scooter's notes");
        let mut g = scooter_gait(&a, (V3::zeros(), UnitQuaternion::identity()), 0.0, 0.0);
        let was = (g.tilt, g.duck, g.look, g.seat);
        sway(&mut g, &Sway::default());
        assert_eq!((g.tilt, g.duck, g.look, g.seat), was);
    }

    /// Into a turn he leans to the inside, his head with it, the more the faster it goes round
    /// (left positive, as the tiller and the turn: to his left in a left turn), never past
    /// `LEAN_IN_MOST` (the rule `turnroll` on, as it is unless turned off); and his hands go
    /// round with the tiller as far as it turns.
    #[test]
    fn into_a_turn_he_leans_to_the_inside() {
        for side in [1.0f32, -1.0] {
            let run = ride(&[(1.0, 0.0, 6.0), (1.0, side, 2.0)]);
            let (s, v) = *run.last().unwrap();
            assert!(v > 7.0, "{v} m/s");
            assert!(s.tilt * side > 0.08 && s.tilt.abs() <= LEAN_IN_MOST + 1e-4, "side {side}: leaned {:.3}", s.tilt);
            assert!(s.look.0 * side > 0.1, "side {side}: head {:.3}", s.look.0);
            // (slower round the same tiller: less of a lean)
            let slow = ride(&[(0.3, side, 3.0)]);
            let (s2, v2) = *slow.last().unwrap();
            assert!(v2 < 3.0 && s2.tilt * side > 0.0 && s2.tilt.abs() < s.tilt.abs(), "side {side}: {:.3} at {v2} m/s against {:.3}", s2.tilt, s.tilt);
        }
        let a = astride(CarKind::Scooter).expect("the scooter's notes");
        let grip = |steer: f32| scooter_gait(&a, (V3::zeros(), UnitQuaternion::identity()), steer, 0.0).hands.unwrap().0[0];
        let (left, ahead) = (grip(1.0), grip(0.0));
        let turned = super::super::motos::turned_about;
        let swung = turned(a.fork_at, a.axis, TILLER, a.bars[0]) - turned(a.fork_at, a.axis, 0.0, a.bars[0]);
        assert!(((left - ahead) - swung).norm() < 1e-4, "the grip went {:?}, the tiller's {:?}", left - ahead, swung);
    }

    /// Pulling away he is braced back a little; the brake from flat out throws him forward,
    /// a tenth of a radian and more but no more than `PITCH_MOST`, and he settles back upright
    /// once it has stopped.
    #[test]
    fn the_pull_braces_him_and_the_brake_pitches_him() {
        let run = ride(&[(1.0, 0.0, 6.0), (0.0, 0.0, 3.0)]);
        let pull = run[..60].iter().map(|r| r.0.duck).fold(f32::MAX, f32::min);
        let stop = run[360..].iter().map(|r| r.0.duck).fold(f32::MIN, f32::max);
        let end = run.last().unwrap();
        eprintln!("braced back {pull:.3}, thrown forward {stop:.3}, at the end {:.4} at {:.3} m/s", end.0.duck, end.1);
        // (the flags' nod on top of either)
        let nod = BUMP * BUMP_NOD + 1e-4;
        assert!(pull < -0.03 && pull >= -BRACE_MOST - nod, "braced back {pull:.3}");
        assert!(stop > 0.1 && stop <= PITCH_MOST + nod, "thrown forward {stop:.3}");
        assert!(end.1 < 0.01 && end.0.duck.abs() < 0.01 && end.0.tilt.abs() < 1e-3, "not settled: {:?}", end.0);
    }

    /// Cruising straight on the flags he is jogged a little, by the ground covered (no draw
    /// from the game's random numbers: the same ride is the same jog), and looks about now and
    /// then, no further than `GLANCE`.
    #[test]
    fn cruising_he_is_jogged_and_looks_about() {
        let run = ride(&[(1.0, 0.0, 20.0)]);
        let again = ride(&[(1.0, 0.0, 20.0)]);
        assert!(run.iter().zip(&again).all(|(a, b)| a.0 == b.0));
        let bob = run[300..].iter().map(|r| r.0.bob.abs()).fold(0.0f32, f32::max);
        let look = run[300..].iter().map(|r| r.0.look.0.abs()).fold(0.0f32, f32::max);
        assert!(bob > BUMP * 0.5 && bob <= BUMP + 1e-5, "jogged {bob}");
        assert!(look > GLANCE * 0.5 && look <= GLANCE + 1e-3, "looked about {look}");
    }

    /// His scooter stands with its wheels on what is drawn under them: on the Front's
    /// promenade on its flags (it was on the land 10 cm under them, the wheels half sunk, on the
    /// Prom to the Pier), on the High Street's pavement on the flags there, on the road on the
    /// road. The model's wheels reach exactly down to its ground, so where its frame is put is
    /// where its tyres touch.
    #[test]
    fn his_scooter_stands_on_the_promenade() {
        let models = meshgen::car_models(CarKind::Scooter as usize);
        let low: Vec<f32> = models.iter().filter(|m| m.name.starts_with("wheel_")).map(|m| m.geo.v.iter().map(|v| v.position.y + m.pivot.y).fold(f32::MAX, f32::min)).collect();
        assert!(low.len() == 4 && low.iter().all(|y| y.abs() < 1e-3), "the wheels' lowest points {low:?}");
        let pi = std::f32::consts::PI;
        // (the Prom to the Pier's open stretch and its slalom, heading north; the High Street's
        // pavement and its carriageway, heading east)
        for (x, z, h) in [(172.75, 120.0, pi), (172.75, 60.0, pi), (181.75, 20.0, pi), (177.0, 37.5, pi - 0.5), (176.0, 100.0, pi * 0.5), (-744.9, -560.0, 1.572), (-744.9, -567.0, 1.572)] {
            let c = Car { kind: CarKind::Scooter, x, z, h, driver: Driver::Player, burn: -1.0, ..Default::default() };
            let at = super::super::cars::car_frame(&c).0;
            let drawn = footing::at(x, z, Asker::Feet, Hint::NONE);
            assert!((at.y - drawn.y).abs() < 0.01, "at {x}, {z} on {:?}: its wheels at {:.3}, the ground drawn at {:.3}", drawn.kind, at.y, drawn.y);
            assert!((c.y() - at.y).abs() < 1e-4, "where the simulation has it, {:.3}, and where it is drawn, {:.3}", c.y(), at.y);
        }
    }
}
