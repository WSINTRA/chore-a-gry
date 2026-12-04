//! The tiles round him as he goes: one built a frame, those ahead first, and never a hole near
//! him or the camera at a vehicle's top speed (`Sim::stream_tiles`).
use super::*;
use std::collections::HashSet;

/// Drives a straight line at `mps` metres a second, `fps` frames a second, the player put along it
/// before each frame (as `drive.mjs` puts the car along its route); returns how many frames built
/// more than one tile, and the first frame with a tile missing within three rings of his (out to
/// 240 m and more), if any.
fn drive(from: (f32, f32), to: (f32, f32), mps: f32, fps: f32) -> (usize, Option<String>) {
    let mut a = App::new();
    a.fixed_step = fps == 60.0;
    let (dx, dz) = (to.0 - from.0, to.1 - from.1);
    let len = dx.hypot(dz);
    let h = dx.atan2(dz);
    a.command(&format!("tp {} {} {h}", from.0, from.1));
    a.frame(1.0 / fps);
    let (mut over, mut hole) = (0, None);
    let mut d = 0.0;
    let mut f = 0;
    while d < len {
        d += mps / fps;
        let t = d.min(len) / len;
        let (x, z) = (from.0 + dx * t, from.1 + dz * t);
        a.command(&format!("tp {x} {z} {h}"));
        let before: HashSet<(i32, i32)> = a.sim.world().cells.keys().copied().collect();
        a.frame(1.0 / fps);
        f += 1;
        if a.sim.world().cells.keys().filter(|k| !before.contains(k)).count() > 1 {
            over += 1;
        }
        let (ci, cj) = crate::grid::cell_of(a.sim.him().x, a.sim.him().z);
        if hole.is_none() {
            for (i, j) in (-3..=3).flat_map(|i| (-3..=3).map(move |j| (i, j))) {
                if !a.sim.world().cells.contains_key(&(ci + i, cj + j)) {
                    hole = Some(format!("frame {f} at ({x:.0}, {z:.0}): tile {},{} missing", ci + i, cj + j));
                    break;
                }
            }
        }
    }
    (over, hole)
}

/// At 49 m/s (110 mph, flat out in a car or on the scrambler) and at 60 m/s, at 60 frames a
/// second and at 15, along and across the grid and diagonally (seventeen new tiles a cell), no
/// frame builds more than one tile and none is ever missing within three rings of his own cell:
/// the one a frame keeps more than a ring ahead of him, and the rings `World::ensure` builds
/// whatever its budget never have to.
#[test]
fn one_tile_a_frame_keeps_ahead_at_top_speed() {
    let runs = [
        // (short of the sea: on foot he is kept out of it, `MAX_X`)
        ("east along the grid at 110 mph", (-1700.0, -100.0), (250.0, -100.0), 49.0, 60.0),
        ("diagonally at 110 mph", (-1250.0, -1150.0), (250.0, 350.0), 49.0, 60.0),
        ("diagonally at 110 mph, 15 fps", (250.0, 350.0), (-1250.0, -1150.0), 49.0, 15.0),
        ("north at 135 mph", (-80.0, 900.0), (-80.0, -1100.0), 60.0, 60.0),
    ];
    let mut bad = vec![];
    for (what, from, to, mps, fps) in runs {
        let (over, hole) = drive(from, to, mps, fps);
        if over > 0 {
            bad.push(format!("{what}: {over} frames built more than one tile"));
        }
        if let Some(h) = hole {
            bad.push(format!("{what}: {h}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}
