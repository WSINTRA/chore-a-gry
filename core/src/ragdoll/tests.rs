//! Settling tests for the Verlet ragdoll: a body knocked over comes to rest on the ground in one
//! piece, the same way each time, and cars, walls and blows move it as the sim expects. The
//! posing of a settled body on the character skeleton (v2: the back in four pieces, collarbones,
//! feet) is tested beside the posing, in `render`'s tests.
use super::*;
use crate::footing::{self, Asker, Hint};

/// The floor a body lies on at a point.
fn floor(x: f32, z: f32) -> f32 {
    footing::at(x, z, Asker::Walker, Hint::NONE).y
}

const DT: f32 = 1.0 / 60.0;
/// Open ground, away from the town's walls (an empty `World` has no colliders anyway).
const AT: (f32, f32) = (30.0, -12.0);

fn knocked(heading: f32, vel: V3, seed: u32) -> Ragdoll {
    Ragdoll::new(AT.0, floor(AT.0, AT.1), AT.1, heading, vel, &mut Rng(seed))
}

/// Steps until the body has lain still `secs` (what the sim waits for before it freezes a dead
/// body: `rest > 2.5`), or `max` seconds go by. Returns the seconds it took.
fn settle(rd: &mut Ragdoll, world: &World, cars: &[CarSnap], secs: f32, max: f32) -> f32 {
    let mut t = 0.0;
    while t < max && rd.rest <= secs {
        rd.step(world, cars, DT);
        t += DT;
        check_whole(rd, t);
    }
    t
}

/// Nothing has gone through the ground or come apart.
fn check_whole(rd: &Ragdoll, t: f32) {
    for (i, p) in rd.p.iter().enumerate() {
        assert!(p.x.is_finite() && p.y.is_finite() && p.z.is_finite(), "{t:.2}s: point {i} is {p:?}");
        assert!(p.y > floor(p.x, p.z) + POINT_R - 0.05, "{t:.2}s: point {i} is in the ground at {p:?}");
    }
    for (k, (a, b)) in LINKS.iter().enumerate() {
        let l = (rd.p[*a] - rd.p[*b]).norm();
        assert!((l - rd.len[k]).abs() < rd.len[k] * 0.25, "{t:.2}s: link {a}-{b} is {l:.3}, made {:.3}", rd.len[k]);
    }
}

#[test]
fn a_new_body_stands_as_the_figure_did_facing_its_way() {
    for h in [0.0f32, 0.4, 1.7, -2.6] {
        let rd = knocked(h, V3::zeros(), 1);
        // raised as a whole (by what the ground under the lower foot asks, about 7 cm) so that
        // the feet, points of radius POINT_R, start on the ground and not in it
        let gy = floor(AT.0, AT.1);
        let lift = rd.hips().y - gy - 0.82;
        assert!((0.0..0.12).contains(&lift), "raised {lift}");
        assert!((rd.hips() - v3(AT.0, gy + lift + 0.82, AT.1)).norm() < 1e-4 && (rd.chest().y - gy - lift - 1.45).abs() < 1e-4);
        assert!(rd.p[6].y.min(rd.p[7].y) >= floor(rd.p[6].x, rd.p[6].z).min(floor(rd.p[7].x, rd.p[7].z)) + POINT_R - 1e-4);
        let d = crate::math::wrap_angle(rd.heading() - h);
        assert!(d.abs() < 1e-4, "made facing {h}, reads {}", rd.heading());
        for (k, (a, b)) in LINKS.iter().enumerate() {
            let l = LOCAL[*a].iter().zip(LOCAL[*b]).map(|(p, q)| (p - q) * (p - q)).sum::<f32>().sqrt();
            assert!((rd.len[k] - l).abs() < 1e-4, "link {a}-{b}");
        }
    }
}

/// Knocked over at a walk, a run and a car's speed, a body falls, slides and lies still for the
/// 2.5 s the sim waits before freezing it, well within the 9 s it would freeze it anyway; it ends
/// lying down, near where it fell, in one piece.
#[test]
fn a_body_knocked_over_settles_lying_on_the_ground() {
    let world = World::default();
    for (vel, seed, reach) in [(v3(1.5, 0.0, 0.0), 3, 3.0), (v3(-4.0, 1.0, 2.0), 4, 6.0), (v3(9.0, 4.0, 0.0), 5, 14.0)] {
        let mut rd = knocked(0.4, vel, seed);
        let t = settle(&mut rd, &world, &[], 2.5, 9.0);
        assert!(rd.rest > 2.5, "{vel:?}: still moving after {t:.1}s");
        assert!(t < 7.0, "{vel:?}: took {t:.1}s to settle");
        let gy = |p: V3| p.y - floor(p.x, p.z);
        // lying, not standing or kneeling: the shoulders are as low as the hips
        assert!(gy(rd.chest()) < 0.45 && gy(rd.hips()) < 0.45, "{vel:?}: chest {:.2}, hips {:.2} above the ground", gy(rd.chest()), gy(rd.hips()));
        for p in rd.p {
            assert!(gy(p) < 0.6, "{vel:?}: a point rests {:.2} up", gy(p));
        }
        let moved = (rd.hips() - v3(AT.0, 0.0, AT.1)).xz().norm();
        assert!(moved < reach, "{vel:?}: slid {moved:.1} m");
        // the limbs have not folded through the torso
        for (a, b, m) in MINS {
            assert!((rd.p[a] - rd.p[b]).norm() > m * 0.8, "{vel:?}: points {a} and {b} too close");
        }
        assert!(rd.heading().is_finite());
    }
}

/// The same knock gives the same fall to the last bit (the sim's replays and goldens depend on it),
/// and a different seed a different one.
#[test]
fn the_same_knock_falls_the_same_way() {
    let world = World::default();
    let run = |seed| {
        let mut rd = knocked(1.1, v3(3.0, 2.0, -1.0), seed);
        for _ in 0..240 {
            rd.step(&world, &[], DT);
        }
        rd.p.map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
    };
    assert_eq!(run(9), run(9));
    assert_ne!(run(9), run(10));
}

/// A blow to a body at rest wakes it (the rest count and the freeze go), and it settles again.
#[test]
fn a_blow_wakes_a_settled_body_and_it_settles_again() {
    let world = World::default();
    let mut rd = knocked(0.0, v3(2.0, 0.0, 0.0), 6);
    settle(&mut rd, &world, &[], 2.5, 9.0);
    rd.frozen = true;
    let before = rd.hips();
    rd.impulse(v3(0.0, 3.0, 5.0));
    assert!(rd.rest == 0.0 && !rd.frozen);
    rd.step(&world, &[], DT);
    assert!(rd.rest == 0.0, "a body just struck counts as moving");
    let t = settle(&mut rd, &world, &[], 2.5, 9.0);
    assert!(rd.rest > 2.5 && t < 7.0, "took {t:.1}s to settle again");
    let moved = rd.hips() - before;
    assert!(moved.z > 0.3, "the blow moved it {moved:?}");
}

fn car(x: f32, z: f32, vx: f32) -> CarSnap {
    // a car along x (heading +x: sin 1, cos 0), its three circles 1.3 m apart, 0.9 m round
    CarSnap { x, z, sh: 1.0, ch: 0.0, off: 1.3, rad: 0.9, vx, vz: 0.0, top: floor(x, z) + 2.2, hl: 2.2, hw: 0.8 }
}

/// A body lying across a car's path: a parked car only holds it off its sides; one driving into
/// it shoves it along the way it goes, faster than it walks, and it settles once the car stops.
#[test]
fn a_car_driving_into_a_body_shoves_it_along() {
    let world = World::default();
    let mut rd = knocked(0.0, v3(0.0, 0.0, 0.5), 7);
    settle(&mut rd, &world, &[], 1.0, 9.0);
    let start = rd.hips();
    // parked with its nose just short of the body: nothing moves it
    let parked = car(start.x - 3.2, start.z, 0.0);
    let mut held = rd.clone_for_test();
    for _ in 0..60 {
        held.step(&world, &[parked], DT);
    }
    assert!((held.hips() - start).xz().norm() < 0.3);
    for p in held.p {
        for s in [1.0f32, 0.0, -1.0] {
            let d = (p.x - (parked.x + parked.off * s)).hypot(p.z - parked.z);
            assert!(d > parked.rad + POINT_R - 0.05, "a point is inside the parked car");
        }
    }
    // driving at 6 m/s for a second, from 4 m back
    let mut x = start.x - 4.0;
    for _ in 0..60 {
        x += 6.0 * DT;
        rd.step(&world, &[car(x, start.z, 6.0)], DT);
        check_whole(&rd, 0.0);
    }
    let shoved = rd.hips() - start;
    assert!(shoved.x > 1.0 && shoved.x.abs() > 2.0 * shoved.z.abs(), "shoved {shoved:?}");
    for p in rd.p {
        assert!(p.x > x - 0.1 || (p.z - start.z).abs() > 0.8, "a point was run through: {p:?}, the car at {x:.2}");
    }
    let t = settle(&mut rd, &world, &[car(x, start.z, 0.0)], 2.5, 9.0);
    assert!(rd.rest > 2.5 && t < 7.0, "took {t:.1}s to settle after the car stopped");
}

/// Thrown at a wall, a body stops at it and lies at its foot, not through it.
#[test]
fn a_body_thrown_at_a_wall_stops_at_it() {
    use crate::world::{Cell, CellKind, Collider};
    let mut world = World::default();
    let (ci, cj) = crate::grid::cell_of(AT.0, AT.1);
    // a wall 2 m east of him, 0.3 m thick, 6 m long, 3 m high
    let wall = AT.0 + 2.0;
    let wall_box = Collider { min_x: wall, max_x: wall + 0.3, min_z: AT.1 - 3.0, max_z: AT.1 + 3.0, h: floor(AT.0, AT.1) + 3.0, los: false };
    let cell = Cell { horses: vec![], sheep: vec![], coursing: vec![], props: vec![], colliders: vec![wall_box], parked: vec![], pickups: vec![], kind: CellKind::Built, obbs: vec![], screens: vec![], keeps: vec![], spill: 0.0 };
    world.cells.insert((ci, cj), cell);
    let mut rd = knocked(0.0, v3(8.0, 1.0, 0.0), 8);
    let t = settle(&mut rd, &world, &[], 2.5, 9.0);
    assert!(rd.rest > 2.5 && t < 7.0, "took {t:.1}s to settle against the wall");
    for p in rd.p {
        assert!(p.x < wall - POINT_R + 0.06, "a point is through the wall: {p:?}");
    }
    assert!(rd.hips().x > wall - 1.6, "it stopped short of the wall at {:.2}", rd.hips().x);
}

impl Ragdoll {
    fn clone_for_test(&self) -> Ragdoll {
        Ragdoll { p: self.p, prev: self.prev, len: self.len, t: self.t, rest: self.rest, frozen: self.frozen, ldt: self.ldt, script: self.script }
    }
}

/// P37: a man knocked down where he stands goes over backwards; he is not flung feet first a
/// metre into the air (the feet began in the ground and were shot out of it).
#[test]
fn a_man_knocked_down_where_he_stands_is_not_thrown_up() {
    let world = World::default();
    for (h, seed) in [(0.0f32, 1), (1.2, 7), (-2.0, 19), (2.9, 33)] {
        // the fists' knockdown: backwards off his feet, a little up
        let back = v3(-h.sin(), 0.0, -h.cos());
        let mut rd = knocked(h, back * 2.2 + v3(0.0, 0.35, 0.0), seed);
        let gy = floor(AT.0, AT.1);
        let mut top_feet = 0.0f32;
        for _ in 0..90 {
            rd.step(&world, &[], DT);
            top_feet = top_feet.max(rd.p[6].y.min(rd.p[7].y) - gy);
        }
        assert!(top_feet < 0.18, "heading {h}: both feet went {top_feet:.2} m up");
    }
}
