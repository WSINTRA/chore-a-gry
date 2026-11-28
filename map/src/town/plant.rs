//! The building site's plant (`harness/tasks/building-site.md`, NB7): the 360 tracked excavator
//! stood on the ground as scenery, its arm posed. The model is Blender-built
//! (`PropModel::Excavator`, `assets/plant.py kind=excavator`): its parts hang one on another by
//! their pivots (the undercarriage `body`; the `house` and its `glass`, slewing about the
//! upright; the `boom`, the `dipper` and the `bucket`, each pitching about the cross pin at its
//! pivot), built with the arm stretched out level, so a pose is four angles. The hydraulic rams
//! are drawn here, between the lugs the model has for them, since their length is the pose's.
//!
//! The site's builder (`newbuild/yard.rs`) calls `excavator`. The dumper is a vehicle
//! (`CarKind::Dumper`), not scenery: `dumper_spots` says where the site keeps its own.
use super::*;

/// A pose of the excavator, degrees: the house slewed to its left of the tracks' line, the boom
/// lifted from level, the dipper from the boom's line, the bucket from the dipper's.
#[derive(Clone, Copy)]
struct Pose {
    slew: f32,
    boom: f32,
    dipper: f32,
    bucket: f32,
}

/// Parked: the arm folded, the bucket curled and stood on the ground in front of the tracks.
const PARKED: Pose = Pose { slew: 0.0, boom: 17.0, dipper: -135.0, bucket: 94.0 };
/// Dug in: the house slewed a little, the arm out, the bucket half a metre into the ground.
const DUG_IN: Pose = Pose { slew: 28.0, boom: 8.3, dipper: -80.0, bucket: 9.7 };

/// The rams' ends, each in its own part as the model is built (`assets/plant.py` `RAMS`, the
/// file's axes: +x ahead, +y up, +z its right): the boom's ram from the house, the dipper's
/// along the top of the boom, the bucket's along the top of the dipper.
const RAMS: [((&str, [f32; 3]), (&str, [f32; 3])); 3] =
    [(("house", [1.08, 1.12, 0.15]), ("boom", [2.30, 1.72, 0.15])), (("boom", [2.55, 2.30, 0.15]), ("dipper", [3.90, 1.76, 0.15])), (("dipper", [4.55, 1.72, 0.15]), ("bucket", [6.00, 1.60, 0.15]))];
/// A ram's barrel is this share of its length in a pose; the rod is the rest.
const BARREL: f32 = 0.58;

/// The undercarriage: half its length over the blade and half its width over the tracks, the
/// blade's reach ahead of the middle counted in (so the box's middle is `TRACKS.2` ahead), and
/// the height of the tracks' tops.
const TRACKS: (f32, f32, f32, f32) = (1.68, 1.09, 0.18, 0.80);
/// The house: half its length and width, its middle behind the slew ring, the cab roof.
const HOUSE: (f32, f32, f32, f32) = (1.47, 1.02, -0.21, 2.76);

/// Where one of the site's dumpers stands when nobody has it out: a point of the map and its
/// heading (0 looks along +z, as a vehicle's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DumperSpot {
    pub x: f32,
    pub z: f32,
    pub h: f32,
}

/// Where the site keeps its dumpers (the plant pen, a plot being built): the game stands a real
/// one on each when the ground there is made (`chore_core`'s `plant.rs`). Keep them off the
/// roads and clear of anything solid: `newbuild::dumpers` says where.
pub fn dumper_spots() -> Vec<DumperSpot> {
    super::newbuild::dumpers().into_iter().map(|(p, h)| DumperSpot { x: p[0], z: p[1], h }).collect()
}

fn about(p: V3, turn: Matrix4<f32>) -> Matrix4<f32> {
    tr(p.x, p.y, p.z) * turn * tr(-p.x, -p.y, -p.z)
}

fn turn(axis: nalgebra::Unit<Vector3<f32>>, deg: f32) -> Matrix4<f32> {
    UnitQuaternion::from_axis_angle(&axis, deg.to_radians()).to_homogeneous()
}

/// Where each part of the model is in a pose, in the model's own frame (+x ahead, +y up): the
/// matrix that moves the part as built (the arm out level) to where the pose has it.
fn posed(pose: Pose) -> Vec<(&'static str, Matrix4<f32>)> {
    let parts = crate::meshgen::prop_models(PropModel::Excavator);
    let pivot = |name: &str| parts.iter().find(|p| p.name == name).map_or(V3::zeros(), |p| p.pivot);
    let house = about(pivot("house"), turn(Vector3::y_axis(), pose.slew));
    let boom = house * about(pivot("boom"), turn(Vector3::z_axis(), pose.boom));
    let dipper = boom * about(pivot("dipper"), turn(Vector3::z_axis(), pose.dipper));
    let bucket = dipper * about(pivot("bucket"), turn(Vector3::z_axis(), pose.bucket));
    vec![("body", Matrix4::identity()), ("house", house), ("glass", house), ("boom", boom), ("dipper", dipper), ("bucket", bucket)]
}

/// The excavator stood on the ground at (`x`, `z`) on the map, its tracks pointing along the
/// heading `yaw` (as a vehicle's: 0 looks along +z), parked (the arm folded, the bucket on the
/// ground) or `dug_in` (slewed a little, the arm out, the bucket in the ground). Solid: the
/// tracks, the house (which hides what is behind it) and the bucket's end of the arm.
pub(super) fn excavator(g: &mut Gen, x: f32, z: f32, yaw: f32, dug_in: bool) {
    let base = ground_y(x, z);
    g.lifted(base, |g| excavator0(g, x, z, yaw, if dug_in { DUG_IN } else { PARKED }));
}

fn excavator0(g: &mut Gen, x: f32, z: f32, yaw: f32, pose: Pose) {
    // (the model looks along its +x: a quarter turn puts that on the heading)
    let world = tr(x, 0.0, z) * turn(Vector3::y_axis(), (yaw - PI / 2.0).to_degrees());
    let mats = posed(pose);
    let of = |name: &str| mats.iter().find(|m| m.0 == name).map_or(Matrix4::identity(), |m| m.1);
    let t = crate::meshgen::prop_tex(PropModel::Excavator);
    for part in crate::meshgen::prop_models(PropModel::Excavator) {
        let m = world * of(&part.name) * tr(part.pivot.x, part.pivot.y, part.pivot.z);
        let geo = if part.name == "glass" { g.p.glass(t) } else { g.p.tex(t) };
        geo.append(&part.geo, &m);
    }
    // the rams: a dark barrel from the first lug, a bright rod on to the second
    for ((pa, a), (pb, b)) in RAMS {
        let a = (world * of(pa)).transform_point(&nalgebra::Point3::new(a[0], a[1], a[2])).coords;
        let b = (world * of(pb)).transform_point(&nalgebra::Point3::new(b[0], b[1], b[2])).coords;
        let len = (b - a).norm();
        let d = (b - a) / len;
        let rot = UnitQuaternion::rotation_between(&Vector3::y(), &d).unwrap_or_else(UnitQuaternion::identity).to_homogeneous();
        g.p.col(0x26282c).prism(&(tr(a.x, a.y, a.z) * rot), 0.07, 0.07, len * BARREL, 8, true);
        let r = a + d * (len * BARREL);
        g.p.gloss(0xb6b8ba).prism(&(tr(r.x, r.y, r.z) * rot), 0.035, 0.035, len * (1.0 - BARREL), 6, true);
    }
    // solid: the tracks along the heading, the house along its own, the bucket's end of the arm
    let (dx, dz) = (yaw.sin(), yaw.cos());
    let slewed = yaw + pose.slew.to_radians();
    let (hx, hz) = (slewed.sin(), slewed.cos());
    g.c.obbs.push(Obb { cx: x + dx * TRACKS.2, cz: z + dz * TRACKS.2, ax: dx, az: dz, hx: TRACKS.0, hz: TRACKS.1, h: TRACKS.3, los: false });
    g.c.obbs.push(Obb { cx: x + hx * HOUSE.2, cz: z + hz * HOUSE.2, ax: hx, az: hz, hx: HOUSE.0, hz: HOUSE.1, h: HOUSE.3, los: true });
    let pin = crate::meshgen::prop_models(PropModel::Excavator).iter().find(|p| p.name == "bucket").map_or(V3::zeros(), |p| p.pivot);
    let pin = (world * of("bucket")).transform_point(&nalgebra::Point3::from(pin)).coords;
    g.c.obbs.push(Obb { cx: pin.x, cz: pin.z, ax: hx, az: hz, hx: 0.65, hz: 0.42, h: (pin.y + 0.45).max(1.0), los: false });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lowest and highest point of a part of the model in a pose, and its middle ahead.
    fn span(pose: Pose, name: &str) -> (f32, f32, f32) {
        let m = posed(pose).into_iter().find(|m| m.0 == name).unwrap().1;
        let part = crate::meshgen::prop_models(PropModel::Excavator).iter().find(|p| p.name == name).unwrap_or_else(|| panic!("prop_excavator has no {name}"));
        let m = m * tr(part.pivot.x, part.pivot.y, part.pivot.z);
        let pts: Vec<V3> = part.geo.v.iter().map(|v| m.transform_point(&nalgebra::Point3::from(v.position)).coords).collect();
        let (lo, hi) = pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
        (lo, hi, pts.iter().map(|p| p.x).sum::<f32>() / pts.len() as f32)
    }

    /// The model has the parts the poses hang on one another, and the two poses are what they
    /// say: parked, the bucket stands on the ground in front of the tracks with the arm folded
    /// over it; dug in, the bucket is in the ground further out; the rest of the arm is clear of
    /// the ground and the machine stands on it.
    #[test]
    fn the_excavators_arm_is_posed_parked_and_dug_in() {
        for name in ["body", "house", "glass", "boom", "dipper", "bucket"] {
            assert!(crate::meshgen::prop_models(PropModel::Excavator).iter().any(|p| p.name == name), "prop_excavator has no {name}");
        }
        let (low, _, _) = span(PARKED, "body");
        assert!(low.abs() < 0.02, "the tracks' lowest point at {low}");
        let (parked, _, px) = span(PARKED, "bucket");
        assert!(parked.abs() < 0.08, "parked, the bucket's lowest point at {parked}");
        assert!(px > 2.0 && px < 4.2, "parked, the bucket {px} m ahead");
        let (dug, top, dx) = span(DUG_IN, "bucket");
        assert!(dug < -0.3 && dug > -0.8 && top > 0.0, "dug in, the bucket from {dug} to {top}");
        assert!(dx > px + 0.8, "dug in, the bucket {dx} m out against {px} parked");
        for pose in [PARKED, DUG_IN] {
            assert!(span(pose, "boom").0 > 1.0, "the boom's lowest point at {}", span(pose, "boom").0);
            assert!(span(pose, "house").1 < HOUSE.3 + 0.2);
        }
        // folded: the dipper comes back under the boom, its end lower than its heel
        assert!(span(PARKED, "dipper").2 < span(DUG_IN, "dipper").2);
    }

    /// Placed, it is on the model's atlas with its panes apart, its rams drawn, and solid: the
    /// tracks, the house (which hides what is behind it) and the bucket's end, on the ground
    /// there, turned with the heading.
    #[test]
    fn a_placed_excavator_is_drawn_and_solid() {
        let (x, z, yaw) = (-60.0f32, 262.0f32, 0.7f32);
        for dug_in in [false, true] {
            let mut g = new_gen(0, 0, CellKind::Place);
            excavator(&mut g, x, z, yaw, dug_in);
            let t = crate::meshgen::prop_tex(PropModel::Excavator);
            let drawn = g.p.tex.iter().find(|w| w.0 == t).map_or(0, |w| w.1.v.len());
            assert!(drawn > 2000, "{drawn} vertices on its atlas");
            assert!(g.p.glass.iter().any(|w| w.0 == t && !w.1.v.is_empty()), "no panes");
            assert!(!g.p.solid.v.is_empty() && !g.p.gloss.v.is_empty(), "no rams");
            let base = ground_y(x, z);
            let low = g.p.tex.iter().find(|w| w.0 == t).unwrap().1.v.iter().map(|v| v.position.y).fold(f32::MAX, f32::min);
            assert!(if dug_in { low < base - 0.3 } else { (low - base).abs() < 0.1 }, "its lowest point {low} on ground at {base}");
            assert_eq!(g.c.obbs.len(), 3);
            let (tracks, house, bucket) = (g.c.obbs[0], g.c.obbs[1], g.c.obbs[2]);
            assert!(!tracks.los && house.los && !bucket.los);
            assert!((tracks.h - base - TRACKS.3).abs() < 1e-3 && (house.h - base - HOUSE.3).abs() < 1e-3);
            assert!((tracks.ax - yaw.sin()).abs() < 1e-5 && (tracks.az - yaw.cos()).abs() < 1e-5);
            // the bucket is out ahead along the house's line, further when dug in
            let out = (bucket.cx - x) * house.ax + (bucket.cz - z) * house.az;
            assert!(if dug_in { out > 4.0 } else { out > 2.0 && out < 4.2 }, "the bucket {out} m out");
            // and the model's nose (its blade) is ahead on the heading
            let ahead = g.p.tex.iter().find(|w| w.0 == t).unwrap().1.v.iter().map(|v| (v.position.x - x) * yaw.sin() + (v.position.z - z) * yaw.cos()).fold(f32::MIN, f32::max);
            assert!(ahead > 3.0, "nothing of it more than {ahead} m ahead");
        }
    }
}
