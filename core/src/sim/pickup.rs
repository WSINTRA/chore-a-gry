//! The farm pickup (`CarKind::Pickup`, assets/cars.py `pickup`): a small late-90s single-cab
//! pickup with a dropside back. It is driven as a car is (`Sim::car_physics`: it has doors, a
//! cab, an ordinary engine and a radio); what is its own is here: a little slower and heavier
//! than a saloon, and on its tall tyres it keeps most of its pace on grass, a field or the moor
//! (`SOFT`: a car keeps 55%, the 4x4 85%).
use super::*;

/// Top speed, m/s (29 is 65 mph), and the pull, m/s^2.
pub const MAX: f32 = 29.0;
pub const ACC: f32 = 12.5;
/// What it keeps of its top speed off the road, and the drag on it there (a share of its speed
/// a second; a car's: 0.6, which holds a car well under its share, the 4x4 too).
pub const SOFT: f32 = 0.8;
pub const SOFT_DRAG: f32 = 0.2;

pub(crate) const SPEC: Spec = Spec { len: 4.3, w: 1.66, h: 0.75, max: MAX, acc: ACC, hp: 150.0, mass: 1.3 };

#[cfg(test)]
mod tests {
    use super::*;

    /// The basics: between the van and the saloon for pace, heavier than the saloon, and off
    /// the road between a car and the 4x4.
    #[test]
    fn it_is_a_small_truck_that_copes_off_the_road() {
        let (van, sedan, jeep) = (CarKind::Van.spec(), CarKind::Sedan.spec(), CarKind::Jeep.spec());
        assert!(SPEC.max > van.max && SPEC.max < sedan.max, "top speed {} m/s", SPEC.max);
        assert!(SPEC.mass > sedan.mass && SPEC.mass < jeep.mass);
        assert!(moto::soft_car(CarKind::Pickup) > moto::soft_car(CarKind::Sedan) && moto::soft_car(CarKind::Pickup) < moto::soft_car(CarKind::Jeep));
        assert!(CarKind::Pickup.motor_car() && !CarKind::Pickup.climbed());
        let mph = SPEC.max * 2.23694;
        assert!((60.0..70.0).contains(&mph), "{mph} mph");
        // flat out in a field it is its share of its top speed that holds it, not the drag
        // (the pull against the drag on and off the throttle would carry it faster)
        assert!(SPEC.acc / (0.25 + moto::soft_drag(CarKind::Pickup)) > SPEC.max * SOFT, "the grass's drag holds it under {} m/s", SPEC.max * SOFT);
        assert_eq!(moto::soft_drag(CarKind::Hatch), moto::SOFT_DRAG);
    }
}
