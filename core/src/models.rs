//! The skeleton every character shares, and the few things that are still built in code: the
//! weapons in a hand and the windbreak on the sands. Cars, people and street props are models
//! built in Blender (`meshgen::car_models`, `person_models`, `prop_models`).
use crate::meshgen::{pal_uv, Geo, Parts};
use crate::math::v3;
use nalgebra::{Matrix4, UnitQuaternion, Vector3};

fn tr(x: f32, y: f32, z: f32) -> Matrix4<f32> {
    Matrix4::new_translation(&v3(x, y, z))
}
fn rx(a: f32) -> Matrix4<f32> {
    UnitQuaternion::from_axis_angle(&Vector3::x_axis(), a).to_homogeneous()
}

// The joints of the Blender-built figures (assets/player.py, assets/person_kit.py): every part's
// pivot is one of these, so one set of poses drives them all.
pub const HIP_Y: f32 = 0.82;
/// Each hip joint is this far to its side of the middle.
pub const HIP_X: f32 = 0.1;
pub(crate) const KNEE: f32 = 0.42;
/// Knee to the underside of the sole.
pub const FOOT: f32 = 0.40;
pub(crate) const SHOULDER_Y: f32 = 1.385;
pub(crate) const SHOULDER_X: f32 = 0.196;
pub(crate) const ELBOW: f32 = 0.31;
/// Elbow to the middle of the palm, where a pistol grip sits.
pub const HAND: f32 = 0.335;

/// Where the head turns on the neck (x, y, z), in the shipped figures.
pub const NECK: (f32, f32, f32) = (0.0, 1.545, -0.012);

/// The joints as a skinned figure's file names them (`meshgen::Bone`, kind 0): the bone of each
/// part the game poses and where it turns in the rest pose (standing, arms down; +x is the
/// figure's left). `render::build_human` hangs the parts at these, so a file must agree.
pub fn rest_joints() -> [(&'static str, [f32; 3]); 11] {
    [
        ("body", [0.0, 0.0, 0.0]),
        ("head", [NECK.0, NECK.1, NECK.2]),
        ("thigh_l", [HIP_X, HIP_Y, 0.0]),
        ("thigh_r", [-HIP_X, HIP_Y, 0.0]),
        ("shin_l", [HIP_X, HIP_Y - KNEE, 0.0]),
        ("shin_r", [-HIP_X, HIP_Y - KNEE, 0.0]),
        ("upper_l", [SHOULDER_X, SHOULDER_Y, 0.0]),
        ("upper_r", [-SHOULDER_X, SHOULDER_Y, 0.0]),
        ("fore_l", [SHOULDER_X, SHOULDER_Y - ELBOW, 0.0]),
        ("fore_r", [-SHOULDER_X, SHOULDER_Y - ELBOW, 0.0]),
        ("hand_r", [-SHOULDER_X, SHOULDER_Y - ELBOW - HAND, 0.0]),
    ]
}

/// How many weapons have a shape: `sim::WEAPONS` order (pistol, SMG, shotgun, launcher).
pub const WEAPON_SHAPES: usize = 4;

/// STORY HOOK: the shape after the weapons is a telephone receiver, held to the ear with the
/// gesture `phone` (`gesture.rs`); only Ladjo has it (`render/people.rs`).
pub const RECEIVER: usize = WEAPON_SHAPES;

/// The receiver of a call-box telephone in the right hand, held to the ear: it lies along the
/// forearm (y), the ear piece just past the fingers at the ear and the mouth piece back towards
/// the elbow at the mouth, with a stub of its cord.
pub fn receiver_geo() -> Geo {
    let mut g = Geo::default();
    g.uv_fix = Some(pal_uv(0x141416));
    g.cuboid(v3(0.0, 0.03, 0.0), v3(0.034, 0.17, 0.036));
    for y in [-0.065f32, 0.125] {
        g.cuboid(v3(0.0, y, 0.0), v3(0.06, 0.05, 0.055));
    }
    g.prism(&tr(0.0, 0.15, 0.0), 0.006, 0.006, 0.08, 5, false);
    g
}

/// A weapon as held in the right hand: the origin is the middle of the palm, the barrel runs
/// along -y (the forearm's own axis, which the aim pose lays along the line of fire) and the top
/// of the weapon is +z. Simple distinct shapes, no model: a pistol, a stubby SMG with a long
/// magazine and a wire stock, a long shotgun with a wooden stock and pump, a fat launcher tube
/// that sits on the shoulder.
pub fn weapon_geo(w: usize) -> Geo {
    let mut g = Geo::default();
    let (steel, dark, wood, olive) = (pal_uv(0x18181b), pal_uv(0x2a2c30), pal_uv(0x5a3a1c), pal_uv(0x4a5238));
    let bx = |g: &mut Geo, col: (f32, f32), c: (f32, f32, f32), s: (f32, f32, f32)| {
        g.uv_fix = Some(col);
        g.cuboid(v3(c.0, c.1, c.2), v3(s.0, s.1, s.2));
    };
    // the grip every one of them is held by
    let grip = |g: &mut Geo, col: (f32, f32)| {
        g.uv_fix = Some(col);
        g.cuboid_m(&(tr(0.0, 0.014, -0.022) * rx(0.22)), v3(0.027, 0.038, 0.1), (1.0, 1.0, 1.0));
    };
    match w {
        // SMG: boxy receiver, short barrel, long straight magazine ahead of the grip, wire stock
        1 => {
            bx(&mut g, steel, (0.0, -0.08, 0.05), (0.036, 0.30, 0.055));
            bx(&mut g, dark, (0.0, -0.27, 0.052), (0.018, 0.10, 0.018));
            bx(&mut g, dark, (0.0, -0.14, -0.045), (0.022, 0.034, 0.16));
            bx(&mut g, dark, (0.0, 0.17, 0.062), (0.008, 0.22, 0.008));
            bx(&mut g, dark, (0.0, 0.17, 0.02), (0.008, 0.22, 0.008));
            bx(&mut g, dark, (0.0, 0.28, 0.04), (0.012, 0.012, 0.07));
            bx(&mut g, steel, (0.0, -0.20, 0.084), (0.006, 0.012, 0.012));
            grip(&mut g, dark);
        }
        // shotgun: long barrel over a magazine tube, wooden pump and stock
        2 => {
            bx(&mut g, steel, (0.0, -0.05, 0.05), (0.034, 0.22, 0.05));
            g.uv_fix = Some(steel);
            g.prism(&(tr(0.0, -0.16, 0.062) * rx(std::f32::consts::PI)), 0.013, 0.013, 0.56, 8, true);
            g.uv_fix = Some(dark);
            g.prism(&(tr(0.0, -0.16, 0.034) * rx(std::f32::consts::PI)), 0.012, 0.012, 0.40, 8, true);
            bx(&mut g, wood, (0.0, -0.36, 0.032), (0.04, 0.17, 0.04));
            g.uv_fix = Some(wood);
            g.cuboid_m(&(tr(0.0, 0.20, 0.022) * rx(-0.13)), v3(0.032, 0.30, 0.075), (1.0, 1.0, 1.0));
            bx(&mut g, dark, (0.0, 0.352, 0.0), (0.034, 0.012, 0.1));
            grip(&mut g, wood);
        }
        // launcher: a fat tube carried on the shoulder, flared at the back, with a sight and a
        // forward handle
        3 => {
            g.uv_fix = Some(olive);
            g.prism(&(tr(0.0, 0.42, 0.11) * rx(std::f32::consts::PI)), 0.05, 0.05, 0.92, 10, true);
            g.uv_fix = Some(dark);
            g.prism(&(tr(0.0, 0.52, 0.11) * rx(std::f32::consts::PI)), 0.075, 0.05, 0.11, 10, true);
            g.prism(&(tr(0.0, -0.47, 0.11) * rx(std::f32::consts::PI)), 0.056, 0.062, 0.05, 10, true);
            bx(&mut g, dark, (0.0, -0.02, 0.045), (0.03, 0.14, 0.04));
            bx(&mut g, dark, (0.0, -0.26, 0.02), (0.026, 0.03, 0.12));
            bx(&mut g, steel, (0.028, -0.12, 0.19), (0.012, 0.07, 0.05));
            grip(&mut g, dark);
        }
        // pistol
        _ => {
            bx(&mut g, steel, (0.0, -0.06, 0.052), (0.026, 0.2, 0.03));
            bx(&mut g, steel, (0.0, -0.07, 0.031), (0.022, 0.13, 0.016));
            bx(&mut g, steel, (0.0, -0.05, 0.008), (0.008, 0.05, 0.006));
            bx(&mut g, steel, (0.0, -0.152, 0.071), (0.006, 0.01, 0.008));
            grip(&mut g, pal_uv(0x3a2818));
        }
    }
    g
}

/// Where the left hand goes on a weapon held at the aim, as a distance forward of the grip along
/// the line of fire and a height above it (pistol: beside the right hand).
pub fn weapon_fore_hand(w: usize) -> (f32, f32) {
    match w {
        1 => (0.15, -0.035),
        2 => (0.36, 0.0),
        3 => (0.26, -0.03),
        _ => (0.0, 0.0),
    }
}

/// Striped windbreak on the sands: four poles and three panels in `color` and white. There is no
/// Blender model of one.
pub fn windbreak_parts(color: u32) -> Parts {
    let mut p = Parts::default();
    for k in 0..4 {
        p.col(0xb89a6a).prism(&tr(-1.5 + k as f32, 0.0, 0.0), 0.025, 0.025, 1.25, 5, false);
        if k < 3 {
            for s in 0..4 {
                let c = if s % 2 == 0 { color } else { 0xf2f2ee };
                let (x0, x1) = (-1.5 + k as f32 + s as f32 * 0.25, -1.5 + k as f32 + (s + 1) as f32 * 0.25);
                p.col(c).quad2([v3(x0, 0.15, 0.0), v3(x1, 0.15, 0.0), v3(x1, 1.15, 0.0), v3(x0, 1.15, 0.0)], [(0.0, 0.0); 4]);
            }
        }
    }
    p
}
