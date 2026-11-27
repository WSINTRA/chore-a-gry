//! What the actions of a story stage (`act`, docs/story/actions.md) are done at, shared by the
//! director that has him do them (`story/director/act.rs`) and the renderer that draws the
//! things they are done to (`render.rs`): a tether's rope, as it lies and as it is taken up. (The
//! stake it is knotted to is the town's, by his cob's spot on The Green: `town.rs` `horse`.)
use crate::math::{v3, V3};

/// The rope from the knot at the stake's ring to its cut end, metres.
pub const ROPE_LEN: f32 = 1.05;
/// The knot's height over the ground: the stake's ring (assets/props.py `tether`).
pub const KNOT_Y: f32 = 0.26;
/// Where the cut end lies, out along the prop's facing from the stake.
pub const REST_END: f32 = 0.86;
/// How many points the rope is drawn through.
pub const ROPE_POINTS: usize = 12;

/// The way the rope lies from a stake turned `yaw`: (x, z).
pub fn rope_dir(yaw: f32) -> (f32, f32) {
    (yaw.sin(), yaw.cos())
}

/// Where a tether's cut end lies on the ground, for a stake at (`x`, `z`) turned `yaw`.
pub fn tether_end(x: f32, z: f32, yaw: f32) -> (f32, f32) {
    let (dx, dz) = rope_dir(yaw);
    (x + dx * REST_END, z + dz * REST_END)
}

/// The rope through `ROPE_POINTS` points from the knot to the end, in the world: lying (falling
/// from the knot to the grass a hand's breadth out, then along it to the end), or as far as
/// `held` (0..1) taken up with its end in a hand at `hand`, hanging from the knot between. `y0`
/// is the ground under the stake, `ground` the ground under any point.
pub fn rope_points(stake: (f32, f32), y0: f32, yaw: f32, hand: Option<V3>, held: f32, ground: impl Fn(f32, f32) -> f32) -> Vec<V3> {
    let (dx, dz) = rope_dir(yaw);
    let knot = v3(stake.0 + dx * 0.035, y0 + KNOT_Y, stake.1 + dz * 0.035);
    let (ex, ez) = tether_end(stake.0, stake.1, yaw);
    let rest_end = v3(ex, ground(ex, ez) + 0.022, ez);
    let rest_mid = v3(stake.0 + dx * 0.16, y0 + 0.02, stake.1 + dz * 0.16);
    let held = if hand.is_some() { held.clamp(0.0, 1.0) } else { 0.0 };
    let hand = hand.unwrap_or(rest_end);
    let end = rest_end + (hand - rest_end) * held;
    // held: the rope hangs from the knot to the hand, sagging as much as it is longer than the
    // gap between them
    let gap = (end - knot).norm();
    let sag = (ROPE_LEN - gap).max(0.0) * 0.55;
    let mid_h = {
        let m = (knot + end) * 0.5;
        let y = (knot.y.min(end.y) - sag).max(ground(m.x, m.z) + 0.02);
        v3(m.x, y, m.z)
    };
    let mid = rest_mid + (mid_h - rest_mid) * held;
    (0..ROPE_POINTS)
        .map(|i| {
            let u = i as f32 / (ROPE_POINTS - 1) as f32;
            let p = knot * ((1.0 - u) * (1.0 - u)) + mid * (2.0 * u * (1.0 - u)) + end * (u * u);
            // (never under the grass)
            let g = ground(p.x, p.z) + 0.018;
            v3(p.x, p.y.max(g), p.z)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rope lies on flat ground from the knot to its end, and taken up its end is in the hand.
    #[test]
    fn the_rope_lies_and_is_taken_up() {
        let flat = |_: f32, _: f32| 0.0;
        let lying = rope_points((0.0, 0.0), 0.0, 0.0, None, 0.0, flat);
        assert_eq!(lying.len(), ROPE_POINTS);
        assert!((lying[0].y - KNOT_Y).abs() < 1e-4);
        let end = lying[ROPE_POINTS - 1];
        assert!((end.z - REST_END).abs() < 1e-3 && end.y < 0.03, "{end:?}");
        assert!(lying.iter().all(|p| p.y >= 0.018 - 1e-4));
        let hand = v3(0.1, 0.8, 1.2);
        let held = rope_points((0.0, 0.0), 0.0, 0.0, Some(hand), 1.0, flat);
        assert!((held[ROPE_POINTS - 1] - hand).norm() < 1e-4);
    }
}
