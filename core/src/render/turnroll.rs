//! Four wheels in a turn (the rule `turnroll`): the tractor, the quad and the mobility scooter
//! do not bank as a bike does. The machine rolls a little *out* of the turn on its tyres and its
//! springs, as a car does (the sim's own roll, `Car::roll`, is only its slide across, which
//! these hardly do), and whoever is on it leans *into* the turn against that, his chest over to
//! the inside: on the quad as a rider hangs his weight in, on the tractor a little, braced on
//! its wheel. The scooter's rider's lean is its own (`render/scooters.rs`, `Life`), made to
//! read by this rule too (`scooters::LEAN_IN`).
//!
//! Both are by how hard the turn pulls across (its speed ahead times its turn, m/s^2), on a
//! critically damped spring, and nothing at all while it goes straight or stands. The rule off:
//! upright on its wheels and the rider sat square, as before.
use super::*;

/// How one machine sits in a turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Feel {
    /// The machine rolled out of the turn, radians for each m/s^2 across, and at most.
    pub(super) roll: f32,
    pub(super) roll_most: f32,
    /// The rider's chest leaned into it (`Gait::tilt`), radians for each m/s^2, and at most.
    pub(super) lean: f32,
    pub(super) lean_most: f32,
}

// Tune these. A car rolls some 3 to 6 degrees for each g across (0.005 to 0.011 rad per m/s^2);
// these are at the soft end, to be seen. The quad's sim roll (its slide, `Car::roll`) already
// rolls it out some 0.007 rad per m/s^2, so its own is the smaller.
/// The tractor: tall tyres and no springs (about 3.4 degrees a g, 3 at most, on top of its
/// slide's); he sits upright on its pan seat and leans in a little, braced on the wheel.
pub(super) const TRACTOR: Feel = Feel { roll: 0.006, roll_most: 0.05, lean: 0.035, lean_most: 0.18 };
/// The quad: long soft springs (with its slide, about 6 degrees a g; its own 2.3 at most); he
/// hangs his weight into the turn as a quad is ridden.
pub(super) const QUAD: Feel = Feel { roll: 0.004, roll_most: 0.04, lean: 0.06, lean_most: 0.34 };
/// The mobility scooter: small springs under the seat (about 3 degrees a g, 2 at most); its
/// rider's lean is `scooters::Life`'s.
pub(super) const SCOOTER: Feel = Feel { roll: 0.006, roll_most: 0.035, lean: 0.0, lean_most: 0.0 };
/// How quickly the body takes up the turn (a critically damped spring's stiffness: most of the
/// way in about 4 / it seconds): the machine on its springs, the rider a little slower.
pub(super) const ROLL_OMEGA: f32 = 10.0;
pub(super) const LEAN_OMEGA: f32 = 8.0;
/// How quickly a turn known only from the heading (an old lad's) is taken up, a share a second.
pub(super) const TURN_RATE: f32 = 10.0;

/// How this kind sits in a turn, if it is one of these.
pub(super) fn feel(kind: CarKind) -> Option<Feel> {
    match kind {
        CarKind::Tractor => Some(TRACTOR),
        CarKind::Quad => Some(QUAD),
        CarKind::Scooter => Some(SCOOTER),
        _ => None,
    }
}

/// Whether the rule is on.
pub(super) fn on() -> bool {
    crate::compare::on(crate::compare::Rule::Turnroll)
}

/// One machine's roll and its rider's lean as they go, on their springs (left positive for the
/// lean, as `Gait::tilt`; the roll about its forward axis as `car_frame`'s, its right side down
/// positive). `heading` is kept for one whose turn is not known (an old lad's scooter).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Sit {
    roll: (f32, f32),
    lean: (f32, f32),
    pub(super) heading: Option<f32>,
    /// the turn eased (`ease_turn`), radians a second
    turn: f32,
}

impl Sit {
    /// One frame of going `fwd` m/s ahead and turning `turn` radians a second (left positive):
    /// (the roll, the lean).
    pub(super) fn step(&mut self, f: &Feel, fwd: f32, turn: f32, dt: f32) -> (f32, f32) {
        if dt > 0.0 {
            // (across: the speed ahead times the turn, left positive; out of a left turn is to
            // the right, the roll's positive)
            let across = fwd * turn;
            let roll = (f.roll * across).clamp(-f.roll_most, f.roll_most);
            let lean = (f.lean * across).clamp(-f.lean_most, f.lean_most);
            blend::spring(&mut self.roll.0, &mut self.roll.1, roll, ROLL_OMEGA, dt);
            blend::spring(&mut self.lean.0, &mut self.lean.1, lean, LEAN_OMEGA, dt);
        }
        (self.roll.0, self.lean.0)
    }

    /// A turn known only from how the heading went this frame (an old lad's), eased over about
    /// a tenth of a second (`TURN_RATE`): the turn to go by.
    pub(super) fn ease_turn(&mut self, turn: f32, dt: f32) -> f32 {
        self.turn += (turn - self.turn) * (TURN_RATE * dt).min(1.0);
        self.turn
    }

    pub(super) fn roll(&self) -> f32 {
        self.roll.0
    }

    pub(super) fn lean(&self) -> f32 {
        self.lean.0
    }
}

/// A frame (`car_frame`'s, `scooters::rider_frame`'s) rolled about its own forward axis.
pub(super) fn rolled(frame: (V3, UnitQuaternion<f32>), roll: f32) -> (V3, UnitQuaternion<f32>) {
    if roll == 0.0 {
        return frame;
    }
    (frame.0, frame.1 * rot_z(roll))
}

/// Its wheels kept where they stand on the ground while the body rolls over them (a body rolls
/// on its springs and tyres; the wheels do not swing out with it): each wheel of `g` put back
/// against its frame so that it is where it would be unrolled. `s` is its kind's, `roll` the
/// roll its root was given (`TurnRolls::frame`); with none, the wheels are where the model has
/// them.
pub(super) fn keep_wheels(scene: &mut Scene, g: &super::cars::CarGfx, s: &super::cars::CarSurf, roll: f32) {
    if g.wheels.len() != s.wheels.len() {
        return;
    }
    let Some((at, turn)) = scene.get(g.frame).map(|n| (n.pos, n.rot)) else { return };
    let back = rot_z(-roll);
    for ((h, _), (_, p, _)) in g.wheels.iter().zip(&s.wheels) {
        // (under the root: the frame's place and turn, then the wheel's place in the model)
        let want = turn.inverse() * (back * (at + turn * p) - at);
        if scene.get(*h).is_some_and(|n| (n.pos - want).norm() > 1e-5) {
            scene.node(*h).set_position(want);
        }
    }
}

/// The machines' and their riders', by the vehicle's id (`Render::turnroll`).
#[derive(Default)]
pub(super) struct TurnRolls {
    by: HashMap<u32, Sit>,
}

impl TurnRolls {
    /// A vehicle's frame (`car_frame`) as this frame's roll has it, its spring stepped; as it
    /// is for any other kind, or with the rule off.
    pub(super) fn frame(&mut self, c: &Car, frame: (V3, UnitQuaternion<f32>), dt: f32) -> (V3, UnitQuaternion<f32>) {
        let Some(f) = feel(c.kind).filter(|_| on()) else {
            self.by.remove(&c.id);
            return frame;
        };
        let s = self.by.entry(c.id).or_default();
        let (roll, _) = s.step(&f, c.fwd(), c.yaw_rate, dt);
        rolled(frame, roll)
    }

    /// The roll of the vehicle `id`, as `frame` last stepped it (0 with the rule off).
    pub(super) fn roll(&self, id: u32) -> f32 {
        self.by.get(&id).map_or(0.0, |s| s.roll())
    }

    /// The lean into the turn of whoever is on the vehicle `id`, as `frame` last stepped it.
    pub(super) fn lean(&self, id: u32) -> f32 {
        self.by.get(&id).map_or(0.0, |s| s.lean())
    }

    /// Forgets the vehicles not in `seen`.
    pub(super) fn keep(&mut self, seen: &HashSet<u32>) {
        self.by.retain(|k, _| seen.contains(k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run straight, and stood, nothing rolls or leans at all; round a left turn the machine
    /// rolls out (right side down, positive) and the rider leans in (to his left, positive), the
    /// more the harder the turn, never past their most; a right turn the same the other way.
    #[test]
    fn out_with_the_machine_in_with_the_rider() {
        let dt = 1.0 / 60.0;
        for f in [TRACTOR, QUAD, SCOOTER] {
            let mut s = Sit::default();
            for _ in 0..300 {
                assert_eq!(s.step(&f, 8.0, 0.0, dt), (0.0, 0.0));
                assert_eq!(s.step(&f, 0.0, 1.0, dt), (0.0, 0.0));
            }
            for side in [1.0f32, -1.0] {
                let mut soft = Sit::default();
                let mut hard = Sit::default();
                let (mut a, mut b) = ((0.0, 0.0), (0.0, 0.0));
                for _ in 0..120 {
                    a = soft.step(&f, 4.0, 0.3 * side, dt);
                    b = hard.step(&f, 8.0, 0.6 * side, dt);
                }
                assert!(a.0 * side > 0.0 && b.0 * side > a.0 * side && b.0.abs() <= f.roll_most + 1e-4, "{f:?} side {side}: rolled {a:?} {b:?}");
                if f.lean > 0.0 {
                    assert!(a.1 * side > 0.0 && b.1 * side > a.1 * side && b.1.abs() <= f.lean_most + 1e-4, "{f:?} side {side}: leaned {a:?} {b:?}");
                }
            }
        }
        assert!(feel(CarKind::Moto).is_none() && feel(CarKind::Hatch).is_none());
    }

    /// Rolled by a positive roll, a frame's up goes over to its right (its -x: +x is its left),
    /// out of a left turn.
    #[test]
    fn a_positive_roll_is_out_of_a_left_turn() {
        let (_, q) = rolled((V3::zeros(), rot_y(0.7)), 0.05);
        let up = q * V3::y();
        let left = rot_y(0.7) * V3::x();
        assert!(up.dot(&left) < -0.04, "{up:?}");
        assert_eq!(rolled((V3::zeros(), rot_y(0.7)), 0.0).1, rot_y(0.7));
    }
}
