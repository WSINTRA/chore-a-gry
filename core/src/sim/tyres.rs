//! Tyres let down: what a stinger's hollow spikes do (`stinger.rs`; docs/research/uk-police-arms.md).
//! A spike left in a tyre lets the air out steadily, not at once: each punctured tyre goes down
//! over `DEFLATE` seconds to `FLAT` and stays there. As they go the vehicle loses grip (it slides
//! more and turns less), its top speed and its pull, and it is pulled towards the side that is
//! lower; it can still be driven, badly. Drawn sat down on its rims (`render/cars.rs`,
//! `model_set`).
use super::*;

/// How long a punctured tyre takes to go down, seconds.
pub(crate) const DEFLATE: f32 = 9.0;
/// How far down a punctured tyre goes (1: no air at all; the spike's hole holds a little).
pub(crate) const FLAT: f32 = 0.9;
/// With all four down: the share of the top speed and the pull lost, of the grip lost, and the
/// steer it pulls with towards the lower side when one side is down more than the other (and a
/// little either way when all four are, as no two go down quite alike).
pub(crate) const SPEED_LOST: f32 = 0.55;
pub(crate) const GRIP_LOST: f32 = 0.6;
pub(crate) const PULL: f32 = 0.35;

/// A vehicle's tyres: how far each is down (front left, front right, rear left, rear right;
/// a bike's are its front and rear, the first two), and whether it has been holed.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Tyres {
    pub(crate) down: [f32; 4],
    pub(crate) holed: [bool; 4],
}

impl Tyres {
    /// How far down they are on the whole, 0..1.
    pub(crate) fn flat(&self) -> f32 {
        self.down.iter().sum::<f32>() / 4.0
    }

    /// How much lower the left side is than the right, -1..1.
    pub(crate) fn lean(&self) -> f32 {
        (self.down[0] + self.down[2] - self.down[1] - self.down[3]) / 2.0
    }

    /// The air goes out of the holed ones.
    fn leak(&mut self, dt: f32) {
        for k in 0..4 {
            if self.holed[k] {
                self.down[k] = (self.down[k] + FLAT * dt / DEFLATE).min(FLAT);
            }
        }
    }

    /// What is left of the top speed and pull, as a factor.
    pub(crate) fn speed(&self) -> f32 {
        1.0 - SPEED_LOST * self.flat() / FLAT
    }

    /// What is left of the grip, as a factor.
    pub(crate) fn grip(&self) -> f32 {
        1.0 - GRIP_LOST * self.flat() / FLAT
    }

    /// The steer the tyres pull it with (left positive), for a vehicle numbered `id`.
    fn pull(&self, id: u32) -> f32 {
        let wander = if id % 2 == 0 { 0.12 } else { -0.12 } * self.flat();
        (self.lean() + wander) * PULL
    }
}

impl Sim {
    /// A stinger's spikes in the tyres of vehicle `id`: those of `wheels` (as `Tyres::down`)
    /// are holed, and go down from now. Nothing for a wreck, a horse and trap or a mobility
    /// scooter (solid tyres), or a tyre already holed. True when a tyre was holed.
    pub(crate) fn puncture(&mut self, id: u32, wheels: [bool; 4]) -> bool {
        let Some(c) = self.cars.iter_mut().find(|c| c.id == id) else { return false };
        if c.wreck || matches!(c.kind, CarKind::Trap | CarKind::Scooter) {
            return false;
        }
        let mut any = false;
        for k in 0..4 {
            if wheels[k] && !c.tyres.holed[k] {
                c.tyres.holed[k] = true;
                any = true;
            }
        }
        if any {
            c.pristine = false;
        }
        any
    }

    /// Each step, before it is moved (`car_physics`): the air goes out of its holed tyres, and
    /// as they go the vehicle is held to the pace they let it make and pulled to one side.
    pub(super) fn on_flat_tyres(c: &mut Car, dt: f32) {
        if !c.tyres.holed.iter().any(|h| *h) {
            return;
        }
        c.tyres.leak(dt);
        let pull = c.tyres.pull(c.id);
        c.steer = (c.steer + pull).clamp(-1.0, 1.0);
    }

    /// After it is moved: what its tyres leave of its speed and grip (`vf` along it, `vl`
    /// across it, m/s; `top` the top speed they let it make, `car_physics`' `max`, which the
    /// engine pulls it no faster than: going faster than that, it is dragged down to it).
    pub(super) fn flat_tyres_hold(c: &Car, vf: &mut f32, vl: &mut f32, top: f32, dt: f32) {
        if c.tyres.flat() <= 0.0 {
            return;
        }
        if *vf > top {
            *vf -= (*vf - top).min(8.0 * dt);
        }
        // (it slides: what the grip would have taken out of its sideways speed, less)
        *vl *= 1.0 + (1.0 - c.tyres.grip()) * 3.0 * dt;
        // (and drags: the extra rolling of a tyre on its rim)
        *vf -= *vf * 0.25 * c.tyres.flat() * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A car driven flat out down a straight: its top speed on good tyres, and then with all
    /// four holed: they go down over `DEFLATE` seconds (half way at half the time), the car's
    /// speed falls to what they let it make and it slides more in a turn, and it still goes.
    #[test]
    fn a_stinger_deflates_tyres_and_cuts_grip_and_speed() {
        // (driven flat out on the Green, put back where it started each step: the speed and
        // the slide are the car's own physics', `car_physics`)
        let run = |holed: bool| -> (f32, f32, Tyres, f32) {
            let mut s = Sim::new(5);
            s.rig().vehicles.clear();
            s.rig().people.clear();
            let (x0, z0) = (-30.0, -45.0);
            let id = s.spawn_car(CarKind::Sedan, x0, z0, 0.0, 0);
            let i = s.cars.iter().position(|c| c.id == id).unwrap();
            s.cars[i].driver = Driver::Player;
            s.cars[i].pristine = false;
            s.cars[i].asleep = false;
            s.cars[i].hb = false;
            if holed {
                assert!(s.puncture(id, [true; 4]));
                assert!(!s.puncture(id, [true; 4]), "a tyre holed once is holed");
            }
            let mut half = Tyres::default();
            for k in 0..(DEFLATE * 1.5 * 60.0) as u32 {
                let c = &mut s.cars[i];
                (c.throttle, c.steer, c.hb, c.h) = (1.0, 0.0, false, 0.0);
                (c.x, c.z) = (x0, z0);
                c.vx = 0.0;
                s.car_physics(i, 1.0 / 60.0);
                if k == (DEFLATE * 0.5 * 60.0) as u32 {
                    half = s.cars[i].tyres;
                }
            }
            let top = s.cars[i].speed();
            // a turn's slide: sideways speed left a second after it is thrown sideways at 5 m/s
            let c = &mut s.cars[i];
            (c.x, c.z, c.vx) = (x0, z0, 5.0);
            for _ in 0..60 {
                let c = &mut s.cars[i];
                (c.x, c.z, c.throttle, c.steer) = (x0, z0, 0.0, 0.0);
                s.car_physics(i, 1.0 / 60.0);
            }
            (top, s.cars[i].vx.abs(), half, s.cars[i].tyres.flat())
        };
        let (good, slide_good, _, flat_good) = run(false);
        let (flat, slide_flat, half, flat_end) = run(true);
        assert_eq!(flat_good, 0.0);
        assert!((half.flat() - FLAT * 0.5).abs() < 0.05, "half down at half the time: {:.2}", half.flat());
        assert!((flat_end - FLAT).abs() < 1e-3, "all the way down: {flat_end:.2}");
        assert!(flat < good * 0.55 && flat > good * 0.3, "its top speed cut, still going: {flat:.1} m/s of {good:.1}");
        assert!(slide_flat > slide_good * 2.0, "it slides more: {slide_flat:.3} against {slide_good:.3}");
        // one side down pulls it that way
        let mut t = Tyres::default();
        t.holed = [true, false, true, false];
        t.down = [FLAT, 0.0, FLAT, 0.0];
        assert!(t.pull(1) > 0.1, "left side down pulls left");
    }
}
