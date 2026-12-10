//! The mobility scooters (`sim/scooter.rs`): an old lad riding his along the pavement, sat
//! upright on it, his hands on its grips and his feet on its deck, the scooter under him (the
//! vehicle's own model, `car_surf(CarKind::Scooter)`, in his scooter's colour, its wheels
//! rolling as he goes); and the player sat on one the same way (`farm_rider`). One left behind
//! or ridden by him is a vehicle as any other (`render/cars.rs`).
use super::cars::{roll_wheels, CarGfx};
use super::farmgfx::{astride, pose_parts};
use super::motos::{rider_gait, Astride};
use super::*;
use crate::sim::scooter;

/// The scooters the old lads ride, by the rider's id: its figure and the metres it has rolled.
#[derive(Default)]
pub(super) struct ScooterGfx {
    under: HashMap<u32, (CarGfx, f32)>,
}

/// The scooters' posing (`render::POSING`): with the street, after the people.
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Street, |r, cx| r.sync_scooters(cx.scene, cx.sim, cx.dt))];

/// Sat on a scooter: upright in the seat, knees together over the deck, a hand on each grip of
/// the tiller, turning with it.
pub(super) fn scooter_gait(a: &Astride, frame: (V3, UnitQuaternion<f32>), steer: f32, t: f32) -> Gait {
    let mut g = rider_gait(a, frame, steer, 0.0, t, [0.0; 2], 0.0);
    g.duck = 0.06;
    g.splay = 0.08;
    g
}

/// The scooter under a rider: its middle where he is, heading his way, on what he stands on.
fn rider_frame(h: &Human, y: f32) -> (V3, UnitQuaternion<f32>) {
    (v3(h.x, y, h.z), rot_y(h.heading))
}

/// The rider as the scooter he is on has him (`Gait` as it would be on foot given, its ground
/// `y`): sat on it, keeping his face and what he looks at. Nobody else is changed.
pub(super) fn seat_rider(gait: &mut Gait, h: &Human) {
    if !scooter::rides(h.look) || h.dead {
        return;
    }
    let Some(a) = astride(CarKind::Scooter) else { return };
    let mut g = scooter_gait(&a, rider_frame(h, gait.y), 0.0, gait.t);
    (g.perf, g.near, g.fast, g.look) = (gait.perf, gait.near, gait.fast, gait.look);
    g.perf.look = gait.perf.look;
    *gait = g;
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
            let c = Car { kind: CarKind::Scooter, x: h.x, z: h.z, h: h.heading, color: scooter::color_of(h.id), odo, id: h.id, burn: -1.0, ..Default::default() };
            if self.scooters.under.get(&h.id).is_some_and(|u| u.0.detail != detail) {
                if let Some((old, _)) = self.scooters.under.remove(&h.id) {
                    scene.remove(old.root);
                }
            }
            if !self.scooters.under.contains_key(&h.id) {
                let g = self.build_car(scene, &c, detail);
                self.scooters.under.insert(h.id, (g, odo));
            }
            let frame = rider_frame(h, y);
            let s = self.car_surf.get(&CarKind::Scooter).cloned();
            let u = self.scooters.under.get_mut(&h.id).unwrap();
            u.1 = odo;
            set(scene, u.0.root, frame.0, frame.1);
            if detail {
                roll_wheels(scene, &mut u.0, &c, None, dt);
                if let Some(s) = s {
                    pose_parts(scene, &u.0, &s, &c);
                }
            }
        }
        let gone: Vec<u32> = self.scooters.under.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some((g, _)) = self.scooters.under.remove(&k) {
                scene.remove(g.root);
            }
        }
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
}
