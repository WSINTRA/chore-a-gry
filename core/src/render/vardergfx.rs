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
        let cam = sim.shot().pos;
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::varder::{FOOT_DOWN, OPEN};

    const DT: f32 = 1.0 / 60.0;

    /// The renderer, the camera a few paces from the foot of the varder's steps.
    fn at_the_varder() -> (Sim, Scene, Render, Home) {
        let home = crate::varder::home().expect("The Green has his varder");
        let mut sim = Sim::new(20282);
        let (x, z) = home.plan(FOOT_DOWN + 5.0, 0.0);
        sim.frame(sim.shot().aimed(v3(x, home.gy + 1.7, z), home.at(0.0, 0.0, 1.5)));
        let mut scene = Scene::new();
        let r = Render::new(&mut scene);
        (sim, scene, r, home)
    }

    /// The lamp's light spilling out this frame: (power, height over the ground, the length of
    /// its direction) of each.
    fn spills(scene: &Scene, home: &Home) -> Vec<(f32, f32, f32)> {
        let lamp = |l: &&Light| matches!(l.kind, LightKind::Spill) && l.color == LIT && (l.pos.x - home.ox).hypot(l.pos.z - home.oz) < 4.0;
        scene.lights.iter().filter(lamp).map(|l| (l.power, l.pos.y - home.gy, l.dir.norm())).collect()
    }

    /// The leaves turn about their hinges by what the story says, never past wide open nor
    /// inwards whatever it says, the one the mirror of the other.
    #[test]
    fn the_doors_turn_within_their_hinges() {
        let (mut sim, mut scene, mut r, home) = at_the_varder();
        // (shut, they meet in the middle of the doorway)
        assert!(LEAF_W <= HINGE_Y && HINGE_Y - LEAF_W < 0.03);
        for door in [0.0, 0.4, 1.0, OPEN, -1.0, 9.0, 0.0] {
            r.varder_show.door = door;
            r.sync(&mut scene, &mut sim, DT);
            let b = r.varder.built.as_ref().expect("built near the camera");
            let at = |h: H| {
                let n = scene.get(h).expect("a leaf");
                (n.pos, n.rot)
            };
            let ((lp, lr), (rp, rr)) = (at(b.leaves[0]), at(b.leaves[1]));
            let want = door.clamp(0.0, OPEN);
            assert!((lr.angle() - want).abs() < 1e-4 && (rr.angle() - want).abs() < 1e-4, "asked {door}: the leaves at {} and {}", lr.angle(), rr.angle());
            assert!((lr * rr).angle() < 1e-4, "asked {door}: the leaves do not mirror each other");
            assert!(lr.axis().is_none_or(|a| a.y.abs() > 0.999), "asked {door}: the hinge is not upright");
            // hung either side of the middle, at one height
            assert!((lp.x - rp.x).abs() < 1e-4 && (lp.y - rp.y).abs() < 1e-4 && ((lp.z + rp.z) * 0.5 - home.oz).abs() < 1e-4);
            assert!(((lp.z - rp.z).abs() - 2.0 * HINGE_Y).abs() < 1e-4);
        }
    }

    /// The lamp comes up over a moment and goes out over one: its glass glows and its light
    /// spills from the back window, and from the doors while they are to, only while it is lit.
    #[test]
    fn the_lamp_comes_up_and_goes_out() {
        let (mut sim, mut scene, mut r, home) = at_the_varder();
        r.sync(&mut scene, &mut sim, DT);
        let glows = r.varder.built.as_ref().unwrap().glows;
        let lit = |scene: &Scene| glows.map(|g| scene.get(g).unwrap().visible);
        assert_eq!((r.varder.lamp, lit(&scene), spills(&scene, &home).len()), (0.0, [false; 3], 0), "dark until it is lit");
        r.varder_show.lamp = true;
        let mut last = 0.0;
        for _ in 0..60 {
            r.sync(&mut scene, &mut sim, DT);
            let k = r.varder.lamp;
            assert!((0.0..=1.0).contains(&k) && k >= last && k - last <= LAMP_RATE * DT + 1e-5, "the lamp from {last} to {k}");
            assert_eq!(lit(&scene), [k > 0.5; 3]);
            for (power, up, dir) in spills(&scene, &home) {
                assert!(power.is_finite() && power > 0.0 && power <= 0.55 && up > 1.5 && (dir - 1.0).abs() < 1e-4, "a spill of {power} at {up} m, its direction {dir} long");
            }
            last = k;
        }
        assert!((last - 1.0).abs() < 1e-5 && spills(&scene, &home).len() == 2, "lit: out of the back window and the doors' glass");
        // (the doors open: nothing from behind their glass)
        r.varder_show.door = OPEN;
        r.sync(&mut scene, &mut sim, DT);
        assert_eq!(spills(&scene, &home).len(), 1);
        r.varder_show.lamp = false;
        for _ in 0..60 {
            r.sync(&mut scene, &mut sim, DT);
            assert!(r.varder.lamp <= last);
            last = r.varder.lamp;
        }
        assert_eq!((last, lit(&scene), spills(&scene, &home).len()), (0.0, [false; 3], 0), "out");
    }

    /// Inside he is not drawn, and is again when he comes out; the marker stands over the foot
    /// of the steps when the story wants it; far from the camera none of it is kept.
    #[test]
    fn he_is_hidden_inside_the_marker_shows_and_far_off_it_is_gone() {
        let (mut sim, mut scene, mut r, home) = at_the_varder();
        let root = r.player.root;
        for hidden in [true, true, false, true, false] {
            r.varder_show.hidden = hidden;
            r.sync(&mut scene, &mut sim, DT);
            assert_eq!(scene.get(root).unwrap().visible, !hidden);
        }
        let b = r.varder.built.as_ref().unwrap();
        let (marker, leaves, frame) = (b.marker, b.leaves, b.frame);
        assert!(!scene.get(marker).unwrap().visible, "no marker unasked");
        let (x, z) = home.plan(FOOT_DOWN, 0.0);
        r.varder_show.marker = Some((x, z));
        for _ in 0..90 {
            r.sync(&mut scene, &mut sim, DT);
            let m = scene.get(marker).unwrap();
            let over = m.pos.y - footing::at(x, z, Asker::Feet, Hint::NONE).y;
            assert!(m.visible && (m.pos.x, m.pos.z) == (x, z) && (1.44 - 1e-4..=1.56 + 1e-4).contains(&over), "the marker {over} m over the foot of the steps");
        }
        r.varder_show.marker = None;
        r.sync(&mut scene, &mut sim, DT);
        assert!(!scene.get(marker).unwrap().visible);
        // far off: taken away, and built again when he is back
        let mut far = sim.shot();
        far.pos.x += NEAR.1 + 50.0;
        sim.frame(far);
        r.sync(&mut scene, &mut sim, DT);
        assert!(r.varder.built.is_none() && [frame, leaves[0], leaves[1], marker].iter().all(|h| scene.get(*h).is_none()));
        far.pos.x -= NEAR.1 + 50.0;
        sim.frame(far);
        r.sync(&mut scene, &mut sim, DT);
        assert!(r.varder.built.is_some());
    }
}
