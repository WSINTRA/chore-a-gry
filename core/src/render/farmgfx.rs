//! The farm's vehicles (`farmyard.rs`; assets/tractor.py, quad.py, trailer.py): they are drawn
//! with the cars (`render/cars.rs`), which hands the parts only they have to this file: the
//! tractor's steering wheel and the quad's handlebars turned about their own axes, the roll bar
//! or the cab a tractor has, a trailer's load or stock box, and its leg (down while it stands
//! unhitched). Whoever is up on the tractor or astride the quad is posed here too, by the
//! bike's astride rider (`motos::rider_gait`): hips on the seat, feet on the footplates or the
//! foot rests, hands on the wheel's rim or the grips, which turn under them.
//!
//! The building site's dumper (`plant.rs`; assets/plant.py) is drawn the same way: its steering
//! wheel, its skip tipped forward about the cross tube at its pivot (`Car::tip`), its back
//! wheels the ones that steer (`steers_behind`), and whoever is on it sat as on the tractor.
use super::cars::{CarGfx, CarSurf};
use super::motos::{rider_gait, Astride};
use super::*;
use crate::sim::{dumper, horsebox, tractor, trailer};

/// The tractor's steering wheel goes round this many times as far as its front wheels turn; his
/// hands go with it no further than `HANDS`, radians, and then feed it through.
const WHEEL_GEAR: f32 = 6.0;
const HANDS: f32 = 0.7;

/// Is this optional part (`opt_...`) of a vehicle's model fitted (`Car::trim`)? Any other part
/// is always there.
pub(super) fn part_shown(c: &Car, name: &str) -> bool {
    match (c.kind, name) {
        (CarKind::Tractor, "opt_cab") => c.trim & tractor::CAB != 0,
        (CarKind::Tractor, "opt_rops") => c.trim & tractor::CAB == 0,
        (CarKind::Trailer, "opt_load") => c.trim & trailer::LOAD != 0,
        (CarKind::Trailer, "opt_stock") => c.trim & trailer::STOCK != 0,
        (CarKind::Trailer, "opt_jack") => c.trim & trailer::HITCHED == 0,
        _ => true,
    }
}

/// Drawn in full at any distance (their optional parts are not in the coarse far form, and a
/// cab or a stock box coming and going at 55 m would show; a horsebox's ramp is its back).
pub(super) fn whole_always(kind: CarKind) -> bool {
    matches!(kind, CarKind::Tractor | CarKind::Trailer | CarKind::Dumper | CarKind::Horsebox)
}

/// Steers with its back wheels, turned the other way to a car's front ones: the dumper.
pub(super) fn steers_behind(kind: CarKind) -> bool {
    kind == CarKind::Dumper
}

/// The steering's axis of a farm vehicle, upwards, in the model's frame (+x ahead, +y up, +z its
/// right): the `.json`'s points down it, in the vehicle's.
fn steer_axis(kind: CarKind) -> Vector3<f32> {
    meshgen::car_info(kind as usize).and_then(|n| n.steer_axis).map_or(Vector3::y(), |a| -Vector3::new(a.z, a.y, -a.x)).normalize()
}

/// Poses a farm vehicle's own parts: the steering wheel or the bars turned as its front wheels
/// are (`CarGfx::steer`), and the parts that come and go while it stands (a trailer's leg).
pub(super) fn pose_parts(scene: &mut Scene, g: &CarGfx, s: &CarSurf, c: &Car) {
    for (k, h) in &g.extras {
        let name = s.extras[*k].0.as_str();
        match name {
            "steer" | "handlebar" => {
                let gear = if name == "steer" { WHEEL_GEAR } else { 1.0 };
                let axis = nalgebra::Unit::new_normalize(steer_axis(c.kind));
                scene.node(*h).set_rotation(UnitQuaternion::from_axis_angle(&axis, g.steer * gear));
            }
            // (the dumper's skip: forward about its axle-wise pivot, as a wheel rolls forward)
            "skip" => {
                scene.node(*h).set_rotation(rot_z(-c.tip * dumper::TIP_ANGLE));
            }
            // (a horsebox's ramp: let down backwards about its hinge at the floor)
            "ramp" | "ramp_paint" => {
                scene.node(*h).set_rotation(rot_z(horsebox::ramp_angle(c)));
            }
            _ if name.starts_with("opt_") => {
                let shown = part_shown(c, name);
                if scene.get(*h).is_some_and(|n| n.visible != shown) {
                    scene.node(*h).set_visibility(shown);
                }
            }
            _ => {}
        }
    }
}

/// What the rider of a farm vehicle is posed by: its seat, where the hands and feet go (the
/// `.json`'s `bars` and `pegs`) and the steering they turn about (the `steer` or `handlebar` part).
pub(super) fn astride(kind: CarKind) -> Option<Astride> {
    let i = kind as usize;
    let info = meshgen::car_info(i)?;
    let fork_at = meshgen::car_models(i).iter().find(|m| m.name == "steer" || m.name == "handlebar")?.pivot;
    let two = |v: &[V3]| (v.len() >= 2).then(|| [v[0], v[1]]);
    Some(Astride { seat: info.seat, bars: two(&info.bars)?, pegs: two(&info.pegs)?, fork_at, axis: steer_axis(kind) })
}

/// The player up on the tractor (`tractor_gait`) or astride the quad (`quad_gait`); sat as in a
/// car if the model's notes are not to hand.
impl Render {
    pub(super) fn farm_rider(&self, kind: CarKind, frame: (V3, UnitQuaternion<f32>), steer: f32) -> Gait {
        match (kind, astride(kind)) {
            (CarKind::Tractor | CarKind::Dumper, Some(a)) => tractor_gait(&a, frame, steer, self.time),
            // (SCOOTERS: sat up on the mobility scooter, `render/scooters.rs`)
            (CarKind::Scooter, Some(a)) => super::scooters::scooter_gait(&a, frame, steer, self.time),
            (_, Some(a)) => quad_gait(&a, frame, steer, self.time),
            _ => seated_gait(seat_local(kind), Some(steer), frame, self.time),
        }
    }
}

/// Astride the quad, as on the bike: forward over the bars a little less, knees out round the
/// tank, the grips turning under his hands.
pub(super) fn quad_gait(a: &Astride, frame: (V3, UnitQuaternion<f32>), steer: f32, t: f32) -> Gait {
    let mut g = rider_gait(a, frame, steer, 0.0, t, [0.0; 2], 0.0);
    g.duck = 0.26;
    g.splay = 0.24;
    g
}

/// Up on the tractor: sat upright on the pan seat, feet flat on the footplates, a hand each
/// side of the big wheel, going round with it a little way.
pub(super) fn tractor_gait(a: &Astride, frame: (V3, UnitQuaternion<f32>), steer: f32, t: f32) -> Gait {
    let turn = (steer * WHEEL_GEAR).clamp(-HANDS, HANDS);
    let mut g = rider_gait(a, frame, turn, 0.0, t, [0.0; 2], 0.0);
    g.duck = 0.05;
    g.splay = 0.2;
    g.look = (steer * 0.4, 0.0);
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rider's poses: on both machines his hands are on what steers it (within his reach
    /// from the shoulder, left hand to the left) and his feet below his hips; on the tractor
    /// he sits upright, on the quad he leans in; the wheel and the bars turn about an axis that
    /// leans back from upright, and the models have the parts the game shows and hides.
    #[test]
    fn the_riders_sit_as_the_models_have_them() {
        let frame = (V3::zeros(), UnitQuaternion::identity());
        for kind in [CarKind::Tractor, CarKind::Quad, CarKind::Dumper] {
            let a = astride(kind).unwrap_or_else(|| panic!("{kind:?}: no seat, bars and pegs in its notes"));
            let g = if kind != CarKind::Quad { tractor_gait(&a, frame, 0.3, 0.0) } else { quad_gait(&a, frame, 0.3, 0.0) };
            let (hands, w) = g.hands.expect("no hands");
            assert_eq!(w, [1.0, 1.0]);
            assert!(hands[0].x > 0.05 && hands[1].x < -0.05, "{kind:?}: hands {:?}", hands);
            for h in hands {
                let reach = (h - v3(h.x.signum() * SHOULDER_X, SHOULDER_Y, 0.0)).norm();
                assert!(reach < ELBOW + HAND + 0.2, "{kind:?}: a hand {reach} m from its shoulder");
                assert!(h.z > 0.1, "{kind:?}: a hand behind him");
            }
            assert!(a.pegs[0].y < a.seat.y - 0.3 && a.pegs[0].x > 0.15 && a.pegs[1].x < -0.15);
            assert!(g.sit == [1.0, 1.0] && g.seat > 0.7);
            let ax = steer_axis(kind);
            assert!(ax.y > 0.7 && ax.x < -0.1 && ax.z.abs() < 1e-3, "{kind:?}: steering axis {ax:?}");
        }
        let up = tractor_gait(&astride(CarKind::Tractor).unwrap(), frame, 0.0, 0.0);
        let on = quad_gait(&astride(CarKind::Quad).unwrap(), frame, 0.0, 0.0);
        assert!(up.duck < 0.1 && on.duck > up.duck + 0.1, "upright on the tractor ({}), leaning in on the quad ({})", up.duck, on.duck);
        let has = |kind: CarKind, part: &str| meshgen::car_models(kind as usize).iter().any(|m| m.name == part);
        for (kind, parts) in [
            (CarKind::Tractor, &["body", "body_paint", "wheel_fl", "wheel_fr", "wheel_rl", "wheel_rr", "steer", "opt_cab", "opt_rops"][..]),
            (CarKind::Quad, &["body", "body_paint", "wheel_fl", "wheel_fr", "wheel_rl", "wheel_rr", "handlebar"][..]),
            (CarKind::Pickup, &["body", "body_paint", "door_fl", "door_fr", "wheel_fl", "wheel_fr", "wheel_rl", "wheel_rr"][..]),
            (CarKind::Trailer, &["body", "body_paint", "wheel_rl", "wheel_rr", "opt_jack", "opt_load", "opt_stock"][..]),
            (CarKind::Dumper, &["body", "wheel_fl", "wheel_fr", "wheel_rl", "wheel_rr", "steer", "skip"][..]),
        ] {
            for p in parts {
                assert!(has(kind, p), "{kind:?} has no {p}");
            }
        }
        // a tractor has a cab or a roll bar, never both; a trailer's leg is up while it is towed
        let c = |kind: CarKind, trim: u8| Car { kind, trim, ..Default::default() };
        assert!(part_shown(&c(CarKind::Tractor, 0), "opt_rops") && !part_shown(&c(CarKind::Tractor, 0), "opt_cab"));
        assert!(!part_shown(&c(CarKind::Tractor, tractor::CAB), "opt_rops") && part_shown(&c(CarKind::Tractor, tractor::CAB), "opt_cab"));
        assert!(part_shown(&c(CarKind::Trailer, 0), "opt_jack") && !part_shown(&c(CarKind::Trailer, trailer::HITCHED), "opt_jack"));
        assert!(!part_shown(&c(CarKind::Trailer, 0), "opt_stock") && part_shown(&c(CarKind::Trailer, trailer::STOCK), "opt_stock"));
        assert!(part_shown(&c(CarKind::Quad, 0), "handlebar"));
    }
}
