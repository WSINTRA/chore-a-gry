//! STEALTH: what of the warehouse moves (`stealth.rs`, `docks.rs`): the store room's door, which
//! swings open once it is unlocked; the gate of the kennel's run; the guard dogs; and the light
//! of a fire he has started.
use super::*;
use crate::docks;

#[derive(Default)]
pub(crate) struct StealthGfx {
    door: Option<H>,
    gate: Option<H>,
    dogs: Vec<Rig>,
    gate_open: f32,
}

/// STEALTH's posing (`render::POSING`).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Around, |r, cx| {
    let hound_mat = r.mats.tex[crate::tex::T_HOUND].clone();
    r.stealth.sync(cx.scene, cx.sim, &r.mats, &r.hound_surf, &hound_mat, r.time, cx.dt)
})];

/// A leaf hinged at its local origin, `w` wide along +z and `h` high, in one colour.
fn leaf(scene: &mut Scene, mats: &Mats, w: f32, h: f32, t: f32, hex: u32, handle: bool) -> H {
    let mut g = Geo::default();
    g.uv_fix = Some(meshgen::pal_uv(hex));
    g.cuboid(v3(0.0, h * 0.5, w * 0.5), v3(t, h, w - 0.04));
    if handle {
        g.uv_fix = Some(meshgen::pal_uv(0xb8b8b0));
        for s in [-1.0f32, 1.0] {
            g.cuboid(v3(s * (t * 0.5 + 0.04), 1.0, w - 0.12), v3(0.04, 0.03, 0.14));
        }
    }
    mesh_node(scene, vec![(g.build(), mats.solid.clone())], true)
}

impl StealthGfx {
    /// The guard dogs' rigs (for the movement-quality probe).
    pub(super) fn dogs(&self) -> &[Rig] {
        &self.dogs
    }

    pub fn sync(&mut self, scene: &mut Scene, sim: &Sim, mats: &Mats, hound: &RigSurf, hound_mat: &Mat, time: f32, dt: f32) {
        let Some((_, _, floor)) = docks::origin() else { return };
        let (ox, oz, _) = docks::origin().unwrap();
        // only near the docks
        let near = (sim.posing().him.x - ox).hypot(sim.posing().him.z - oz) < 260.0;
        // the store room's door, hinged at its north post on the floor's side
        if near && self.door.is_none() {
            let d = leaf(scene, mats, docks::STORE_DOOR.1 - docks::STORE_DOOR.0, 2.15, 0.07, 0x4a5258, true);
            let (x, z) = docks::world(docks::EAST_X - 0.06, docks::STORE_DOOR.0);
            scene.node(d).set_position(v3(x, floor, z));
            self.door = Some(d);
            let gate = leaf(scene, mats, 1.6, 1.8, 0.05, 0x8a9096, false);
            let (x, z) = docks::world(docks::KENNEL.0, docks::KENNEL.3);
            // hinged at the run's corner, closing along +x
            scene.node(gate).set_position(v3(x, floor, z));
            self.gate = Some(gate);
        }
        if !near {
            for h in [self.door.take(), self.gate.take()].into_iter().flatten() {
                scene.remove(h);
            }
            for r in self.dogs.drain(..) {
                scene.remove(r.root);
            }
            return;
        }
        if let Some(d) = self.door {
            // swung out onto the floor (a quarter turn and a bit)
            let open = if crate::stealth::of(sim).active() { crate::stealth::of(sim).door } else { 1.0 };
            scene.node(d).set_rotation(rot_y(-1.6 * open));
        }
        if let Some(g) = self.gate {
            let want = if crate::stealth::of(sim).dogs.iter().any(|d| d.free) || crate::stealth::of(sim).dogs.is_empty() { 1.0 } else { 0.0 };
            self.gate_open += (want - self.gate_open).clamp(-dt * 2.0, dt * 2.0);
            // shut it lies along +x; open it swings out of the run
            scene.node(g).set_rotation(rot_y(PI * 0.5 - 1.4 * self.gate_open));
        }
        // the dogs
        while self.dogs.len() < crate::stealth::of(sim).dogs.len() {
            self.dogs.push(build_rig(scene, hound_mat, hound, true));
        }
        while self.dogs.len() > crate::stealth::of(sim).dogs.len() {
            if let Some(r) = self.dogs.pop() {
                scene.remove(r.root);
            }
        }
        for (k, d) in crate::stealth::of(sim).dogs.iter().enumerate() {
            animate_dog(scene, &self.dogs[k], d.x, d.z, d.h, d.speed, d.stride, if d.speed < 0.3 && !d.free { DogMood::Held } else { DogMood::Loose }, time + k as f32 * 1.3);
        }
    }

    /// The fire's light, for a client that lights the world (`gfx::LightKind::Fire`).
    pub fn lights(sim: &Sim, scene: &mut Scene, time: f32) {
        for f in &crate::stealth::of(sim).fires {
            let k = (f.left / 70.0).clamp(0.3, 1.0);
            let flick = 0.85 + 0.15 * (time * 13.0).sin() * (time * 7.3).cos();
            scene.lights.push(Light { kind: LightKind::Fire, pos: v3(f.x, ground_y(f.x, f.z) + 1.2, f.z), dir: v3(0.0, 1.0, 0.0), color: 0xff8a3a, power: 0.7 * k * flick });
        }
    }
}
