//! His varder's doors and lamp (`crate::varder`; the story's director says what they do,
//! `story/director/bed.rs`): the pair of leaves hung in its open front with a planted frame
//! either side, swung open as he goes in or comes out; the lamp lit behind the glass of the doors
//! and the back window, with its light spilling out after dark; him not drawn while he is inside;
//! and the small marker at the foot of its steps once the evening has come in the days before
//! the fair.
use crate::footing::{self, Asker, Hint};
use super::*;
use crate::varder::{Home, Show, FRONT, HINGE_X, HINGE_Y, KNOB, KNOB_Z, LEAF_BOTTOM, LEAF_T, LEAF_TOP, LEAF_W, PANE_AT, PANE_W, PANE_Z, SILL, WINDOW, WINDOW_SIZE};

/// Built within this many metres of the camera, taken away beyond the second.
const NEAR: (f32, f32) = (240.0, 300.0);
/// How fast the lamp comes up and goes out (its share a second).
const LAMP_RATE: f32 = 3.0;

/// The varder's paint, as near as the palette has it (assets/vardo.py `maroon red yellow`, the
/// brass) and the glass, dark, and lit.
const MAROON: u32 = 0x8e2a2e;
const RED: u32 = 0xc4402f;
const YELLOW: u32 = 0xe8c24a;
const BRASS: u32 = 0xc8963a;
const GLASS: u32 = 0x1c2a33;
const LIT: u32 = 0xffbc66;

struct Built {
    /// The frame either side of the doors, the two leaves (hinged at their nodes), the glow of
    /// each leaf's glass and of the back window, the marker and its beacon.
    frame: H,
    leaves: [H; 2],
    glows: [H; 3],
    marker: H,
    beacon: H,
}

#[derive(Default)]
pub(crate) struct VarderGfx {
    built: Option<Built>,
    /// The lamp as it is drawn, 0..1 (it comes up and goes out over a moment).
    lamp: f32,
    /// He is not drawn (he is inside).
    hid: bool,
}

/// The varder's posing (`render::POSING`): after the player's, whom it may hide.
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Player, |r, cx| {
    let show = r.varder_show;
    let beacon = r.beacon_surf.clone();
    let root = r.player.root;
    r.varder.sync(cx.scene, cx.sim, &r.mats, beacon, root, show, r.time, cx.dt)
})];

/// A box in one palette colour, in the world's axes about a model point's place.
fn boxed(g: &mut Geo, hex: u32, c: V3, s: V3) {
    g.uv_fix = Some(meshgen::pal_uv(hex));
    g.cuboid(c, s);
}

/// One leaf, its hinge at the node's origin, running along +z (`side` 1) or -z (-1) from it,
/// its face outwards (+x): a maroon leaf with a yellow frame, a red panel below and glass above,
/// and the knob. Returns the leaf and its glass's glow.
fn leaf(scene: &mut Scene, mats: &Mats, side: f32) -> (H, H) {
    let h = LEAF_TOP - LEAF_BOTTOM;
    let (t, w) = (LEAF_T, LEAF_W);
    let z = |along: f32| side * along;
    let mut g = Geo::default();
    boxed(&mut g, MAROON, v3(t * 0.5, h * 0.5, z(w * 0.5)), v3(t, h, w - 0.006));
    // the frame: stiles at the edges, rails at the foot, the middle and the head
    let f = 0.012;
    for along in [0.028, w - 0.028] {
        boxed(&mut g, YELLOW, v3(t + f * 0.5, h * 0.5, z(along)), v3(f, h, 0.05));
    }
    let mid = PANE_Z.0 - LEAF_BOTTOM - 0.05;
    for y in [0.028, mid, h - 0.028] {
        boxed(&mut g, YELLOW, v3(t + f * 0.5, y, z(w * 0.5)), v3(f, 0.05, w - 0.06));
    }
    // the panel below, picked out in red, with a gilt bead round it
    let (p0, p1) = (0.1, mid - 0.07);
    boxed(&mut g, RED, v3(t + 0.004, (p0 + p1) * 0.5, z(w * 0.5)), v3(0.008, p1 - p0, w - 0.16));
    boxed(&mut g, YELLOW, v3(t + 0.007, (p0 + p1) * 0.5, z(w * 0.5)), v3(0.004, p1 - p0 - 0.05, 0.012));
    // the knob
    boxed(&mut g, BRASS, v3(t + 0.03, KNOB_Z - LEAF_BOTTOM, z(KNOB)), v3(0.05, 0.035, 0.035));
    let mut glass = Geo::default();
    let (g0, g1) = (PANE_Z.0 - LEAF_BOTTOM, PANE_Z.1 - LEAF_BOTTOM);
    boxed(&mut glass, GLASS, v3(t + 0.003, (g0 + g1) * 0.5, z(PANE_AT)), v3(0.006, g1 - g0, PANE_W));
    let node = mesh_node(scene, vec![(g.build(), mats.solid.clone()), (glass.build(), mats.gloss.clone())], true);
    let mut lit = Geo::default();
    boxed(&mut lit, LIT, v3(t + 0.0075, (g0 + g1) * 0.5, z(PANE_AT)), v3(0.003, g1 - g0 - 0.01, PANE_W - 0.01));
    let glow = mesh_node(scene, vec![(lit.build(), mats.glow.clone())], false);
    scene.link(glow, node);
    scene.node(glow).set_visibility(false);
    (node, glow)
}

impl VarderGfx {
    /// Builds the doors and the rest at the varder.
    fn build(scene: &mut Scene, mats: &Mats, home: &Home, beacon_surf: Mesh) -> Built {
        // (the model's points in the world's axes about its origin: x on, z = -y, y = z)
        let m = |x: f32, y: f32, z: f32| v3(x, z, -y);
        let mut g = Geo::default();
        g.uv_fix = Some(meshgen::pal_uv(MAROON));
        // the frame planted across the front either side of the doors, from the sill up under
        // the crown board, out to the wing boards (which lean out with the sides)
        let x = FRONT + 0.012;
        for s in [-1.0f32, 1.0] {
            let p = |y: f32, z: f32| m(x, s * y, z);
            let (a, b) = (HINGE_Y - 0.004, 0.71);
            g.quad2([p(a, SILL), p(0.57, SILL), p(b, 1.80), p(a, 1.80)], [(0.0, 0.0); 4]);
            g.quad2([p(a, 1.80), p(b, 1.80), p(b, 2.50), p(a, LEAF_TOP + 0.01)], [(0.0, 0.0); 4]);
        }
        // and a yellow fillet down each side of the doorway
        for s in [-1.0f32, 1.0] {
            boxed(&mut g, YELLOW, m(x + 0.008, s * (HINGE_Y + 0.02), (SILL + LEAF_TOP) * 0.5), v3(0.016, LEAF_TOP - SILL, 0.03));
        }
        let frame = mesh_node(scene, vec![(g.build(), mats.solid.clone())], true);
        scene.node(frame).set_position(home.at(0.0, 0.0, 0.0));
        // the leaves, hinged at the wing boards: the one on the wagon's left (y > 0, the world's
        // -z) runs along +z from its hinge
        let mut leaves = [H::default(); 2];
        let mut glows = [H::default(); 3];
        for (k, s) in [1.0f32, -1.0].into_iter().enumerate() {
            let (l, glow) = leaf(scene, mats, s);
            scene.node(l).set_position(home.at(HINGE_X, s * HINGE_Y, LEAF_BOTTOM));
            leaves[k] = l;
            glows[k] = glow;
        }
        // the back window lit: just outside its glass, behind the bars of its frame
        let mut lit = Geo::default();
        boxed(&mut lit, LIT, m(WINDOW.0 - 0.009, 0.0, WINDOW.1), v3(0.004, WINDOW_SIZE.1, WINDOW_SIZE.0));
        let back = mesh_node(scene, vec![(lit.build(), mats.glow.clone())], false);
        scene.node(back).set_position(home.at(0.0, 0.0, 0.0)).set_visibility(false);
        glows[2] = back;
        // the marker: a small beacon of the jobs' amber
        let marker = pivot(scene);
        let beacon = mesh_node(scene, vec![(beacon_surf, Mat::Glow)], false);
        scene.link(beacon, marker);
        scene.node(beacon).set_scale(v3(0.6, 0.6, 0.6));
        scene.node(marker).set_visibility(false);
        Built { frame, leaves, glows, marker, beacon }
    }

    #[allow(clippy::too_many_arguments)]
    fn sync(&mut self, scene: &mut Scene, sim: &Sim, mats: &Mats, beacon_surf: Mesh, player: H, show: Show, time: f32, dt: f32) {
        // him, inside
        if show.hidden != self.hid {
            self.hid = show.hidden;
            scene.node(player).set_visibility(!show.hidden);
        }
        let Some(home) = crate::varder::home() else { return };
        let cam = sim.cam.pos;
        let d = (cam.x - home.ox).hypot(cam.z - home.oz);
        if d > NEAR.1 {
            if let Some(b) = self.built.take() {
                for h in [b.frame, b.leaves[0], b.leaves[1], b.glows[2], b.marker] {
                    scene.remove(h);
                }
            }
            return;
        }
        if self.built.is_none() {
            if d > NEAR.0 {
                return;
            }
            self.built = Some(Self::build(scene, mats, &home, beacon_surf));
        }
        let Some(b) = self.built.as_ref() else { return };
        // the doors: open outwards over the footboard, the left-hand leaf turning one way and the
        // other the other
        let a = show.door.clamp(0.0, crate::varder::OPEN);
        scene.node(b.leaves[0]).set_rotation(rot_y(a));
        scene.node(b.leaves[1]).set_rotation(rot_y(-a));
        // the lamp
        let want = if show.lamp { 1.0 } else { 0.0 };
        self.lamp += (want - self.lamp).clamp(-LAMP_RATE * dt, LAMP_RATE * dt);
        let on = self.lamp > 0.5;
        for g in b.glows {
            scene.node(g).set_visibility(on);
        }
        if self.lamp > 0.01 {
            let flick = 1.0 - 0.06 * ((time * 7.3).sin() * (time * 3.1).sin()).abs();
            let k = self.lamp * flick;
            scene.lights.push(Light { kind: LightKind::Spill, pos: home.at(WINDOW.0 - 0.35, 0.0, WINDOW.1 - 0.1), dir: v3(-1.0, -0.35, 0.0).normalize(), color: LIT, power: 0.55 * k });
            if a < 0.3 {
                scene.lights.push(Light { kind: LightKind::Spill, pos: home.at(FRONT + 0.4, 0.0, 2.2), dir: v3(1.0, -0.45, 0.0).normalize(), color: LIT, power: 0.45 * k });
            }
        }
        // the marker, bobbing a little over the foot of the steps
        match show.marker {
            Some((x, z)) => {
                let y = footing::at(x, z, Asker::Feet, Hint::NONE).y + 1.5 + 0.06 * (time * 2.2).sin();
                scene.node(b.marker).set_position(v3(x, y, z)).set_visibility(true);
                scene.node(b.beacon).set_rotation(rot_y(time * 0.8));
            }
            None => {
                scene.node(b.marker).set_visibility(false);
            }
        }
    }
}
