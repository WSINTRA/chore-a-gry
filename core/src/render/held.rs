//! What a trotting match's gestures put in a man's hands (`gesture/matchday.rs`): a few
//! folded notes in either hand, a flat cap in the right. Built on a figure the first time a
//! gesture asks for them (anyone may be the third man), shown only while it does.
use super::*;

/// The notes in each hand (left, right) and the cap in the right, under the hands' nodes.
pub(super) struct HeldGfx {
    notes: [H; 2],
    cap: H,
}

/// A few notes folded once, about the palm's middle (the hand's node), along the fingers (its
/// -y) and across the palm: a tenner's brown, the folded edge paler.
fn notes_geo() -> Geo {
    let mut g = Geo::default();
    g.uv_fix = Some(crate::meshgen::pal_uv(0xd09a5e));
    g.cuboid(v3(0.0, -0.05, 0.014), v3(0.078, 0.125, 0.009));
    g.uv_fix = Some(crate::meshgen::pal_uv(0xeee2c4));
    g.cuboid(v3(0.0, -0.113, 0.014), v3(0.08, 0.005, 0.011));
    g
}

/// A flat cap held by its peak in the fingers: its crown below the hand, the peak in the grip.
fn cap_geo() -> Geo {
    let mut g = Geo::default();
    let tweed = crate::meshgen::pal_uv(0x5a5046);
    g.uv_fix = Some(tweed);
    let m = Matrix4::new_translation(&v3(0.0, -0.16, 0.02)) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), PI / 2.0).to_homogeneous();
    g.prism(&m, 0.105, 0.095, 0.045, 10, true);
    g.uv_fix = Some(crate::meshgen::pal_uv(0x4a4238));
    g.cuboid(v3(0.0, -0.05, 0.02), v3(0.15, 0.07, 0.012));
    g
}

/// Builds them under the figure's hands; `None` for a figure without both hand nodes.
fn build(scene: &mut Scene, g: &HumanGfx) -> Option<HeldGfx> {
    let hands = [g.fingers[0].as_ref().and_then(|f| f.hand)?, g.hand?];
    let solid = |scene: &mut Scene, geo: Geo, parent: H| {
        let h = mesh_node(scene, vec![(geo.build(), Mat::Solid)], true);
        scene.link(h, parent);
        scene.node(h).set_visibility(false);
        h
    };
    let notes = hands.map(|h| solid(scene, notes_geo(), h));
    let cap = solid(scene, cap_geo(), hands[1]);
    Some(HeldGfx { notes, cap })
}

/// Shows what the gesture has in his hands now (`act`, the body it asks for), building the things
/// the first time any are wanted.
pub(super) fn pose(scene: &mut Scene, g: &mut HumanGfx, act: &crate::gesture::Body) {
    let want = [act.notes[0], act.notes[1], act.cap];
    if g.held.is_none() {
        if !want.iter().any(|w| *w) {
            return;
        }
        g.held = build(scene, g);
    }
    let Some(h) = g.held.as_ref() else { return };
    for (node, on) in [h.notes[0], h.notes[1], h.cap].into_iter().zip(want) {
        if scene.get(node).is_some_and(|n| n.visible != on) {
            scene.node(node).set_visibility(on);
        }
    }
}
