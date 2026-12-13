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
pub const KNEE: f32 = 0.42;
/// Knee to the underside of the sole.
pub const FOOT: f32 = 0.40;
pub const SHOULDER_Y: f32 = 1.385;
pub const SHOULDER_X: f32 = 0.196;
pub const ELBOW: f32 = 0.31;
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

/// The police's own, after the receiver (`core/src/truncheons.rs`; docs/research/uk-police-arms.md):
/// a beat officer's wooden truncheon, and armed response's carbine. Only the police models
/// carry them (`Render::person`).
pub const TRUNCHEON: usize = RECEIVER + 1;
pub const CARBINE: usize = RECEIVER + 2;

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

/// STORY HOOK: the things of the gesture `tab` (`gesture::tab`, `render/people.rs`). A tab: a
/// cigarette along +z from its filter end at the origin, 7.5 cm long.
pub const TAB_LONG: f32 = 0.075;
pub fn tab_geo() -> Geo {
    let mut g = Geo::default();
    g.uv_fix = Some(pal_uv(0xc08048));
    g.prism(&rx(std::f32::consts::FRAC_PI_2), 0.0042, 0.0042, 0.021, 6, true);
    g.uv_fix = Some(pal_uv(0xece8de));
    g.prism(&(tr(0.0, 0.0, 0.021) * rx(std::f32::consts::FRAC_PI_2)), 0.0042, 0.0042, TAB_LONG - 0.023, 6, true);
    // a little ash at the end
    g.uv_fix = Some(pal_uv(0x6e6862));
    g.prism(&(tr(0.0, 0.0, TAB_LONG - 0.002) * rx(std::f32::consts::FRAC_PI_2)), 0.004, 0.0036, 0.002, 6, true);
    g
}

/// The lit end of a tab, about the origin (drawn glowing).
pub fn ember_geo() -> Geo {
    let mut g = Geo::default();
    g.uv_fix = Some(pal_uv(0xff5a1c));
    g.prism(&(tr(0.0, 0.0, -0.002) * rx(std::f32::consts::FRAC_PI_2)), 0.0043, 0.0034, 0.004, 6, true);
    g
}

/// A plastic throwaway lighter standing on its base, its top at `LIGHTER_TOP` up +y.
pub const LIGHTER_TOP: f32 = 0.038;
pub fn lighter_geo() -> Geo {
    let mut g = Geo::default();
    g.uv_fix = Some(pal_uv(0x2b62a8));
    g.cuboid(v3(0.0, -0.006, 0.0), v3(0.024, 0.064, 0.012));
    // the metal hood and the wheel
    g.uv_fix = Some(pal_uv(0x8e9094));
    g.cuboid(v3(0.0, 0.031, 0.0), v3(0.022, 0.014, 0.011));
    g.uv_fix = Some(pal_uv(0x3a3a3c));
    g.cuboid(v3(0.005, 0.036, 0.0), v3(0.007, 0.006, 0.008));
    g
}

/// A lighter's flame standing up +y from its base at the origin (drawn glowing): a small bulb
/// and a tongue 2.6 cm tall.
pub fn flame_geo() -> Geo {
    let mut g = Geo::default();
    g.uv_fix = Some(pal_uv(0xffb444));
    g.prism(&Matrix4::identity(), 0.0015, 0.0055, 0.007, 7, false);
    g.prism(&tr(0.0, 0.007, 0.0), 0.0055, 0.0, 0.019, 7, false);
    g.uv_fix = Some(pal_uv(0xfff2c8));
    g.prism(&tr(0.0, 0.001, 0.0), 0.001, 0.0028, 0.005, 5, false);
    g.prism(&tr(0.0, 0.006, 0.0), 0.0028, 0.0, 0.009, 5, false);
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
        // the truncheon: a plain turned stick of dark wood, 38 cm, out past the fingers along
        // the line the barrels take; a ringed grip in the fist and a leather strap looped from
        // its butt round the wrist
        TRUNCHEON => {
            let (wood_dk, leather) = (pal_uv(0x3b2414), pal_uv(0x1c1410));
            g.uv_fix = Some(wood_dk);
            g.prism(&(tr(0.0, 0.05, 0.0) * rx(std::f32::consts::PI)), 0.016, 0.016, 0.12, 8, true);
            g.prism(&(tr(0.0, -0.07, 0.0) * rx(std::f32::consts::PI)), 0.017, 0.019, 0.26, 8, true);
            g.prism(&(tr(0.0, -0.33, 0.0) * rx(std::f32::consts::PI)), 0.019, 0.012, 0.012, 8, true);
            for y in [0.0f32, 0.025] {
                bx(&mut g, leather, (0.0, y, 0.0), (0.036, 0.006, 0.036));
            }
            // the strap: a thin loop hanging back from the butt over the wrist
            bx(&mut g, leather, (0.0, 0.10, 0.022), (0.012, 0.09, 0.004));
            bx(&mut g, leather, (0.0, 0.10, -0.022), (0.012, 0.09, 0.004));
            bx(&mut g, leather, (0.0, 0.147, 0.0), (0.012, 0.006, 0.048));
        }
        // the carbine: a slim receiver, a short barrel under a fore-end, a curved magazine
        // ahead of the grip, a drum sight and a sliding stock (no maker's look: a 90s police
        // semi-automatic carbine in outline)
        CARBINE => {
            bx(&mut g, dark, (0.0, -0.07, 0.05), (0.034, 0.26, 0.05));
            bx(&mut g, dark, (0.0, -0.24, 0.042), (0.04, 0.13, 0.048));
            g.uv_fix = Some(steel);
            g.prism(&(tr(0.0, -0.30, 0.055) * rx(std::f32::consts::PI)), 0.009, 0.009, 0.08, 8, true);
            g.uv_fix = Some(dark);
            g.cuboid_m(&(tr(0.0, -0.10, -0.03) * rx(-0.22)), v3(0.02, 0.035, 0.13), (1.0, 1.0, 1.0));
            g.cuboid_m(&(tr(0.0, -0.075, -0.1) * rx(-0.5)), v3(0.02, 0.035, 0.06), (1.0, 1.0, 1.0));
            bx(&mut g, steel, (0.0, -0.02, 0.09), (0.014, 0.03, 0.02));
            bx(&mut g, steel, (0.0, -0.17, 0.08), (0.01, 0.01, 0.014));
            // the stock's two rails and butt plate, slid out
            bx(&mut g, steel, (0.016, 0.15, 0.05), (0.006, 0.2, 0.006));
            bx(&mut g, steel, (-0.016, 0.15, 0.05), (0.006, 0.2, 0.006));
            bx(&mut g, dark, (0.0, 0.255, 0.04), (0.04, 0.012, 0.08));
            grip(&mut g, dark);
        }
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
        1 | CARBINE => (0.15, -0.035),
        2 => (0.36, 0.0),
        3 => (0.26, -0.03),
        _ => (0.0, 0.0),
    }
}

fn rz(a: f32) -> Matrix4<f32> {
    UnitQuaternion::from_axis_angle(&Vector3::z_axis(), a).to_homogeneous()
}
fn ry(a: f32) -> Matrix4<f32> {
    UnitQuaternion::from_axis_angle(&Vector3::y_axis(), a).to_homogeneous()
}

/// STORY HOOK: the few loose things a scene's lines are about that the game has no Blender model
/// of (`prop <id> <kind> at <mark>`): built here, small and plain.
///
/// An allotment brazier: a rusted oil drum on bricks, holed round the bottom, coals glowing in
/// its top under a grid with a black kettle on it.
pub fn brazier_parts() -> Parts {
    let mut p = Parts::default();
    for (x, z) in [(-0.16f32, 0.0f32), (0.16, 0.0)] {
        p.col(0x8a3e2a).cuboid(v3(x, 0.05, z), v3(0.2, 0.1, 0.42));
    }
    p.col(0x5a3422).prism(&tr(0.0, 0.1, 0.0), 0.27, 0.27, 0.52, 14, true);
    p.col(0x3a2418).prism(&tr(0.0, 0.62, 0.0), 0.285, 0.285, 0.04, 14, false);
    // the draught holes, lit from inside
    for k in 0..7 {
        let a = k as f32 / 7.0 * std::f32::consts::TAU;
        p.glow(0xff7a20).cuboid(v3(a.sin() * 0.272, 0.2, a.cos() * 0.272), v3(0.06, 0.05, 0.06));
    }
    p.glow(0xff5a10).prism(&tr(0.0, 0.6, 0.0), 0.25, 0.22, 0.04, 14, true);
    for k in -2..=2 {
        p.col(0x1c1c1e).cuboid(v3(k as f32 * 0.1, 0.665, 0.0), v3(0.015, 0.012, 0.5));
    }
    // the kettle: body, lid, spout and the bail handle
    p.col(0x1a1a1c).prism(&tr(0.0, 0.67, 0.0), 0.13, 0.1, 0.17, 12, true);
    p.col(0x1a1a1c).prism(&tr(0.0, 0.84, 0.0), 0.05, 0.02, 0.04, 8, true);
    p.col(0x1a1a1c).prism(&(tr(0.1, 0.72, 0.0) * rz(-0.9)), 0.022, 0.012, 0.16, 6, false);
    for k in 0..7 {
        let a = k as f32 / 6.0 * std::f32::consts::PI;
        p.col(0x2a2a2c).cuboid(v3(0.0, 0.86 + a.sin() * 0.1, a.cos() * 0.1), v3(0.012, 0.03, 0.03));
    }
    p
}

/// On the building site (`PropKind::Cylinder`): a copper hot-water cylinder, new, stood on its
/// end: the drum, its domed top with the outlet boss, the bosses for the coil and the immerser
/// on its side, the maker's paper band round it (blank).
pub fn cylinder_parts() -> Parts {
    let mut p = Parts::default();
    let copper = 0xb8703a;
    p.col(copper).prism(&tr(0.0, 0.0, 0.0), 0.225, 0.225, 0.78, 18, true);
    p.col(copper).prism(&tr(0.0, 0.78, 0.0), 0.225, 0.11, 0.1, 18, false);
    p.col(copper).prism(&tr(0.0, 0.88, 0.0), 0.11, 0.035, 0.04, 12, true);
    p.col(0xc9a24a).prism(&tr(0.0, 0.92, 0.0), 0.025, 0.025, 0.03, 8, true);
    // the paper band, and the bosses down one side
    p.col(0xe6e0cc).prism(&tr(0.0, 0.42, 0.0), 0.228, 0.228, 0.12, 18, false);
    for y in [0.14f32, 0.3, 0.62] {
        p.col(0xc9a24a).cuboid(v3(0.0, y, 0.228), v3(0.05, 0.05, 0.03));
    }
    p
}

/// On the building site (`PropKind::CableDrum`): a drum of twin-and-earth lying on one
/// flange: two plywood flanges, the grey cable wound between them, the hole through its core.
pub fn cable_drum_parts() -> Parts {
    let mut p = Parts::default();
    let ply = 0xb89a64;
    p.col(ply).prism(&tr(0.0, 0.0, 0.0), 0.3, 0.3, 0.025, 18, true);
    p.col(0x8f8f8a).prism(&tr(0.0, 0.025, 0.0), 0.245, 0.245, 0.26, 18, false);
    p.col(ply).prism(&tr(0.0, 0.285, 0.0), 0.3, 0.3, 0.025, 18, true);
    p.col(0x2a2622).prism(&tr(0.0, 0.31, 0.0), 0.05, 0.05, 0.004, 10, true);
    // the cable's end, taped down across the top
    p.col(0x8f8f8a).cuboid(v3(0.12, 0.315, 0.0), v3(0.2, 0.012, 0.02));
    p
}

/// A water butt: a green barrel on two blocks, a lid, a tap near the bottom.
pub fn butt_parts() -> Parts {
    let mut p = Parts::default();
    for z in [-0.18f32, 0.18] {
        p.col(0x9a968c).cuboid(v3(0.0, 0.1, z), v3(0.44, 0.2, 0.2));
    }
    p.col(0x2e5a34).prism(&tr(0.0, 0.2, 0.0), 0.3, 0.33, 0.85, 16, false);
    p.col(0x234a2a).prism(&tr(0.0, 1.05, 0.0), 0.35, 0.33, 0.04, 16, true);
    p.col(0x234a2a).prism(&tr(0.0, 0.2, 0.0), 0.31, 0.31, 0.02, 16, true);
    p.col(0xb08a3a).cuboid(v3(0.0, 0.34, 0.32), v3(0.04, 0.04, 0.08));
    p
}

/// A patrin: the trail-sign Travellers leave, here hazel sticks laid on the ground in a cross with
/// the long arm the way to go (+z), and a stick stuck up beside it with a strip of red rag tied
/// round it, so that it can be seen from the road.
pub fn patrin_parts() -> Parts {
    let mut p = Parts::default();
    p.col(0x6a5034).cuboid(v3(0.0, 0.02, 0.1), v3(0.035, 0.035, 0.9));
    p.col(0x6a5034).cuboid(v3(0.0, 0.025, -0.05), v3(0.45, 0.035, 0.035));
    // a tuft of grass tied at the head
    for k in -2..=2 {
        p.col(0x8a9a4a).prism(&(tr(k as f32 * 0.03, 0.02, 0.55) * rx(1.2 + k as f32 * 0.1)), 0.012, 0.0, 0.22, 4, false);
    }
    p.col(0x6a5034).prism(&(tr(-0.3, 0.0, 0.0) * rz(0.12)), 0.018, 0.012, 0.95, 6, true);
    p.col(0xb4231e).cuboid(v3(-0.25, 0.8, 0.0), v3(0.06, 0.06, 0.06));
    p.col(0xb4231e).quad2([v3(-0.23, 0.82, 0.0), v3(-0.23, 0.82, 0.0), v3(-0.05, 0.5, 0.04), v3(-0.09, 0.5, -0.03)], [(0.0, 0.0); 4]);
    p.col(0xb4231e).quad2([v3(-0.09, 0.5, -0.03), v3(-0.05, 0.5, 0.04), v3(-0.23, 0.82, 0.0), v3(-0.23, 0.82, 0.0)], [(0.0, 0.0); 4]);
    p
}

/// A camp fire: three logs drawn in to a heap of embers (the flames and smoke over it are the
/// director's, `Director::burn`).
pub fn campfire_parts() -> Parts {
    let mut p = Parts::default();
    p.glow(0xff5a10).prism(&tr(0.0, 0.0, 0.0), 0.42, 0.2, 0.12, 12, true);
    p.glow(0xffb040).prism(&tr(0.0, 0.0, 0.0), 0.18, 0.05, 0.18, 8, true);
    for k in 0..3 {
        let a = k as f32 / 3.0 * std::f32::consts::TAU + 0.4;
        // (from outside the embers in to the middle, rising over them)
        p.col(0x3a2a1e).prism(&(tr(a.sin() * 0.85, 0.05, a.cos() * 0.85) * ry(a + std::f32::consts::PI) * rx(std::f32::consts::FRAC_PI_2 - 0.25)), 0.07, 0.06, 0.75, 7, true);
    }
    p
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

#[cfg(test)]
mod tests {
    use super::*;

    /// (min, max) of a mesh's points along an axis.
    fn extent(g: &Geo, k: usize) -> (f32, f32) {
        g.v.iter().fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v.position[k]), b.max(v.position[k])))
    }

    /// The skeleton: each joint once, the left side the mirror of the right, the knee a thigh
    /// below the hip, the elbow an upper arm below the shoulder, the hand a forearm below that,
    /// the neck over the shoulders.
    #[test]
    fn the_rest_skeleton_is_a_mirrored_chain_of_its_lengths() {
        let j = rest_joints();
        let get = |n: &str| j.iter().find(|x| x.0 == n).unwrap_or_else(|| panic!("no joint {n}")).1;
        let mut names: Vec<&str> = j.iter().map(|x| x.0).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), j.len());
        for part in ["thigh", "shin", "upper", "fore"] {
            let (l, r) = (get(&format!("{part}_l")), get(&format!("{part}_r")));
            assert_eq!([l[0], l[1], l[2]], [-r[0], r[1], r[2]], "{part}");
            assert!(l[0] > 0.0, "{part}: +x is the left");
        }
        let near = |a: f32, b: f32| (a - b).abs() < 1e-5;
        assert!(near(get("thigh_l")[1] - get("shin_l")[1], KNEE));
        assert!(near(get("upper_r")[1] - get("fore_r")[1], ELBOW));
        assert!(near(get("fore_r")[1] - get("hand_r")[1], HAND));
        assert!(get("head")[1] > get("upper_l")[1] && get("upper_l")[1] > get("thigh_l")[1]);
        // a figure stands on its soles: the hip is a thigh and a shin-and-foot up
        assert!(near(HIP_Y, KNEE + FOOT));
    }

    /// Each weapon is its own shape held at the palm, its barrel forward along -y and its top up
    /// +z, the pistol shortest, the SMG next, the long guns longest; the left hand's place on it is on it.
    #[test]
    fn the_weapons_lie_along_the_forearm_and_the_fore_hand_is_on_them() {
        let len: Vec<f32> = (0..WEAPON_SHAPES)
            .map(|w| {
                let g = weapon_geo(w);
                assert!(!g.v.is_empty() && g.t.len() * 3 >= g.v.len() / 2, "weapon {w} has no mesh");
                let (y, z) = (extent(&g, 1), extent(&g, 2));
                assert!(y.0 < -0.12, "weapon {w}: nothing forward of the hand");
                assert!(z.1 > 0.04, "weapon {w}: nothing over the hand");
                assert!(g.v.iter().any(|v| v.position.norm() < 0.06), "weapon {w}: no grip at the palm");
                let (d, _) = weapon_fore_hand(w);
                assert!(-d >= y.0 && -d <= y.1, "weapon {w}: the left hand {d} m forward is off it ({:?})", y);
                y.1 - y.0
            })
            .collect();
        assert!(len[0] < len[1] && len[1] < len[2] && len[1] < len[3], "lengths {:?}", len);
        assert_eq!(weapon_fore_hand(0), (0.0, 0.0));
        for (n, g) in [("receiver", receiver_geo()), ("tab", tab_geo()), ("ember", ember_geo()), ("lighter", lighter_geo()), ("flame", flame_geo())] {
            assert!(!g.v.is_empty(), "{n} is empty");
        }
    }

    /// The scene props built in code stand on the ground at their size: the windbreak 3 m of
    /// poles, its panels in the colour asked for.
    #[test]
    fn the_props_built_in_code_stand_on_the_ground() {
        for (n, p) in [("brazier", brazier_parts()), ("butt", butt_parts()), ("patrin", patrin_parts()), ("campfire", campfire_parts()), ("windbreak", windbreak_parts(0x2050a0)), ("cylinder", cylinder_parts()), ("cable drum", cable_drum_parts())] {
            let g = &p.solid;
            assert!(!g.v.is_empty(), "{n} is empty");
            let y = extent(g, 1);
            assert!(y.0 > -0.05 && y.0 < 0.1 && y.1 < 2.0, "{n} stands from {} to {}", y.0, y.1);
        }
        let wb = windbreak_parts(0x2050a0).solid;
        let x = extent(&wb, 0);
        assert!((x.0 + 1.53).abs() < 0.05 && (x.1 - 1.53).abs() < 0.05, "{:?}", x);
        let uvs = |c: u32| windbreak_parts(c).solid.v.iter().map(|v| (v.tex_coord.x * 1e4) as i64).collect::<Vec<_>>();
        assert_ne!(uvs(0x2050a0), uvs(0xa02020));
    }
}
