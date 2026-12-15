//! A car goes up and down a kerb on its springs (the rule `kerbspring`): the lift, pitch and roll
//! the kerbs under its tyres give it (`Car::lift`, `sim/parking.rs` `kerb_lift`) are followed by a
//! stiff, critically damped spring, not taken in the frame they change. Each wheel is asked at its
//! middle, so a car driven along a kerb's line (pulled away straight from where it was parked)
//! had a wheel on the kerb for a frame and off the next as the line wandered a centimetre under
//! it: the whole car, and whoever sat in it, jumped up and back in two frames. Up a kerb it now
//! rises over a few frames, and a strip of kerb crossed in one frame is a small bump. A car asleep
//! at the kerb is drawn as it was left, and one first seen is drawn where it stands: nothing
//! moves until the kerbs under it change. The rule off: the lift taken as it comes, as before.
use super::*;
use crate::sim::parking::Rest;

/// How quickly the springs follow (a critically damped spring's stiffness: most of the way in
/// about 4 / it seconds, some 0.13 s).
pub(super) const OMEGA: f32 = 30.0;
/// Moved further than this in a frame (put somewhere), it is drawn where it is at once.
const JUMP: f32 = 3.0;

/// One car's lift as drawn, with the springs' rates.
#[derive(Clone, Copy, Debug, Default)]
struct Sprung {
    at: Rest,
    rate: Rest,
    /// Where it was last frame, on the ground.
    was: (f32, f32),
}

/// The cars' lifts as drawn, by id.
#[derive(Default)]
pub(super) struct KerbSprings {
    by: HashMap<u32, Sprung>,
}

impl KerbSprings {
    /// Where the car `c` is drawn this frame (`cars::car_frame`, its lift on the springs), the
    /// springs stepped `dt` on.
    pub(super) fn frame(&mut self, c: &Car, dt: f32) -> (V3, UnitQuaternion<f32>) {
        if !crate::compare::on(crate::compare::Rule::Kerbspring) {
            self.by.clear();
            return car_frame(c);
        }
        let want = c.lift();
        let s = self.by.entry(c.id).or_insert(Sprung { at: want, rate: Rest::default(), was: (c.x, c.z) });
        if (c.x - s.was.0).hypot(c.z - s.was.1) > JUMP || c.rest.is_some() {
            (s.at, s.rate) = (want, Rest::default());
        } else if dt > 0.0 {
            blend::spring(&mut s.at.up, &mut s.rate.up, want.up, OMEGA, dt);
            blend::spring(&mut s.at.pitch, &mut s.rate.pitch, want.pitch, OMEGA, dt);
            blend::spring(&mut s.at.roll, &mut s.rate.roll, want.roll, OMEGA, dt);
        }
        s.was = (c.x, c.z);
        car_frame_lifted(c, s.at)
    }

    /// Where the car `c` was drawn this frame (its lift as `frame` last left it), for what is
    /// posed in it after it.
    pub(super) fn drawn(&self, c: &Car) -> (V3, UnitQuaternion<f32>) {
        match self.by.get(&c.id) {
            Some(s) if crate::compare::on(crate::compare::Rule::Kerbspring) => car_frame_lifted(c, s.at),
            _ => car_frame(c),
        }
    }

    /// Forgets the cars not in `seen`.
    pub(super) fn keep(&mut self, seen: &HashSet<u32>) {
        self.by.retain(|k, _| seen.contains(k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A car whose lift steps up for one frame and back (a wheel on a kerb's line for a frame)
    /// is drawn lifted a fifth of that at the most; held up, it is drawn all the way up within a
    /// fifth of a second.
    #[test]
    fn a_flick_is_a_bump() {
        let dt = 1.0 / 60.0;
        let (mut k, mut s) = (Sprung::default(), 0.0f32);
        let mut most = 0.0f32;
        for f in 0..30 {
            let want = if f == 5 { 0.025 } else { 0.0 };
            blend::spring(&mut k.at.up, &mut k.rate.up, want, OMEGA, dt);
            most = most.max(k.at.up);
        }
        assert!(most < 0.005 && most > 0.0, "one frame's flick drawn {most:.4}");
        k = Sprung::default();
        for _ in 0..12 {
            blend::spring(&mut k.at.up, &mut k.rate.up, 0.025, OMEGA, dt);
            s = k.at.up;
        }
        assert!((s - 0.025).abs() < 0.0025, "up a kerb in a fifth of a second: {s:.4}");
    }
}
