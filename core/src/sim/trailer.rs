//! The farm trailer (`CarKind::Trailer`, assets/trailer.py): a single-axle tipping trailer.
//! Nobody gets on it and it has no engine (`Car::unhitched` is always set on it, so F passes it
//! by); stood by itself it is a vehicle with nobody in it: shoved about by whatever runs into
//! it, never set alight. Hitched (`farmyard.rs` says to what: a tractor backed up to its
//! drawbar), it follows the tractor's pin on its own axle: `follow` is the whole of the towing,
//! a pivot at the pin and wheels that do not slide sideways, bent no further than `MAX_BEND`
//! (past that it is dragged round: backing it is as awkward as backing a trailer is).
use super::*;

/// Its optional parts (`Car::trim`): two round bales on the deck, a slatted stock box on it
/// (the sheep farms'), and hitched to something (its leg is up).
pub const LOAD: u8 = 1;
pub const STOCK: u8 = 2;
pub const HITCHED: u8 = 0x80;

/// The drawbar's ring ahead of the middle of the bed, and the axle (behind it: negative), in
/// metres, when the model's notes are not to hand (`car_trailer.json`: `hitch`, `axle_rear`).
const RING: f32 = 3.05;
const AXLE: f32 = -0.30;
/// As far as it bends at the pin, radians either way.
pub const MAX_BEND: f32 = 1.35;
/// The ring drops over a pin this near it, metres.
pub const REACH: f32 = 0.75;

pub(crate) const SPEC: Spec = Spec { len: 3.7, w: 1.95, h: 0.6, max: 0.0, acc: 0.0, hp: 200.0, mass: 0.7 };

/// Its weight on the drawbar as a share of the tractor's own, empty and with its bales on: what
/// the tractor gains or loses of its speed in a step is shared out over both (`farmyard.rs`).
pub const WEIGHT: (f32, f32) = (0.35, 0.8);

/// Its weight on the drawbar (`WEIGHT`), by its load (`Car::trim`).
pub fn weight(trim: u8) -> f32 {
    if trim & LOAD != 0 { WEIGHT.1 } else { WEIGHT.0 }
}

/// Would its bed, its middle at `at` and heading `h`, be in something solid (a wall, a
/// building, a gatepost)? Two circles along the bed, a little inside its corners.
pub fn fouls(world: &crate::world::World, at: (f32, f32), h: f32) -> bool {
    let r = SPEC.w * 0.5 - 0.15;
    [SPEC.len * 0.5 - r, -(SPEC.len * 0.5 - r)].into_iter().any(|d| world.blocked(at.0 + d * h.sin(), at.1 + d * h.cos(), r))
}

/// The ring and the axle, metres ahead of the middle of the bed.
pub fn ring_axle() -> (f32, f32) {
    match crate::meshgen::car_info(CarKind::Trailer as usize) {
        Some(i) => (i.hitch.map_or(RING, |h| h.z), if i.axle_rear != 0.0 { i.axle_rear } else { AXLE }),
        None => (RING, AXLE),
    }
}

/// Where a towing vehicle's pin is, metres ahead of its middle (behind it: negative), if it has
/// one a farm trailer goes on: the tractor's drawbar.
pub fn pin(kind: CarKind) -> Option<f32> {
    if kind != CarKind::Tractor {
        return None;
    }
    Some(crate::meshgen::car_info(kind as usize).and_then(|i| i.hitch).map_or(-1.42, |h| h.z))
}

/// Where a trailer's ring is in the world.
pub fn ring_at(t: &Car) -> (f32, f32) {
    t.local(0.0, ring_axle().0)
}

/// Where a towing vehicle's pin is in the world.
pub fn pin_at(c: &Car) -> Option<(f32, f32)> {
    pin(c.kind).map(|p| c.local(0.0, p))
}

/// A hitched trailer's place this step: its ring on the pin (`pin`, the tower heading `tow_h`),
/// its axle trailing from where it was (`at`: the middle of its bed, `h`: its heading), bent at
/// the pin no more than `MAX_BEND`. Returns the middle of its bed and its heading.
pub fn follow(pin: (f32, f32), tow_h: f32, at: (f32, f32), h: f32) -> ((f32, f32), f32) {
    let (ring, axle) = ring_axle();
    // the axle as it stands, and the way from it to the pin
    let (ax, az) = (at.0 + axle * h.sin(), at.1 + axle * h.cos());
    let (dx, dz) = (pin.0 - ax, pin.1 - az);
    let want = if dx.hypot(dz) > 1e-3 { dx.atan2(dz) } else { tow_h };
    let bend = wrap_angle(want - tow_h).clamp(-MAX_BEND, MAX_BEND);
    let nh = tow_h + bend;
    ((pin.0 - ring * nh.sin(), pin.1 - ring * nh.cos()), nh)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Towed straight, it comes into line behind the tractor and stays a drawbar's length
    /// behind the pin; towed round a circle it settles at a steady bend inside the limit; pushed
    /// back hard over it never bends past the limit.
    #[test]
    fn a_towed_trailer_trails_its_pin_and_bends_no_further_than_it_can() {
        let (ring, axle) = ring_axle();
        assert!(ring > 2.5 && axle < 0.0 && ring - axle > 3.0, "ring {ring}, axle {axle}");
        // off to one side behind a pin that moves north at 5 m/s
        let (mut at, mut h) = ((2.0f32, -4.0f32), 0.6f32);
        let dt = 1.0 / 60.0;
        for k in 0..600 {
            let p = (0.0, k as f32 * 5.0 * dt);
            (at, h) = follow(p, 0.0, at, h);
            let r = (at.0 + ring * h.sin(), at.1 + ring * h.cos());
            assert!((r.0 - p.0).hypot(r.1 - p.1) < 1e-3, "the ring left the pin");
        }
        assert!(h.abs() < 0.02 && at.0.abs() < 0.05, "not in line after 50 m: heading {h}, {} m off", at.0);
        // round a circle of 8 m: a steady bend
        let (mut at, mut h, mut th) = ((0.0f32, -ring), 0.0f32, 0.0f32);
        let mut p = (0.0f32, 0.0f32);
        let mut bends = vec![];
        for _ in 0..1200 {
            th += 5.0 / 8.0 * dt;
            p = (p.0 + th.sin() * 5.0 * dt, p.1 + th.cos() * 5.0 * dt);
            (at, h) = follow(p, th, at, h);
            bends.push(wrap_angle(h - th));
        }
        let (a, b) = (bends[900], bends[1199]);
        assert!((a - b).abs() < 0.01 && a.abs() > 0.1 && a.abs() < 0.6, "bend {a} then {b}");
        // backed with the trailer already off line: it folds to the limit and no further
        let (mut at, mut h) = ((0.6f32, -ring), 0.3f32);
        for k in 0..600 {
            let p = (0.0, -(k as f32) * 2.0 * dt);
            (at, h) = follow(p, 0.0, at, h);
            assert!(wrap_angle(h).abs() <= MAX_BEND + 1e-4, "bent {h}");
        }
        assert!(pin(CarKind::Tractor).is_some_and(|p| p < -1.0) && pin(CarKind::Hatch).is_none());
    }
}
