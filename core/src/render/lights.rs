//! The light sources the client is given each frame: the lamps, shop fronts and windows of the
//! loaded cells near the camera (and the warehouse's), a police car's lit roof light, and the
//! headlamps and tail lamps of the cars. Moved out of `render.rs` (AGILE.md 10.2).
use super::*;

/// Light sources further from the camera than this (along x or z) are not passed to the client.
pub(super) const LIGHT_VIEW: f32 = 260.0;

/// A police car's roof light that is lit this instant (`flash` picks the side), as a light on
/// the street; the car stands at `frame` and its roof is at `roof`.
pub(super) fn roof_light(scene: &mut Scene, frame: (V3, UnitQuaternion<f32>), roof: f32, flash: bool) {
    // the roof light that is lit this instant, as a light on the street
    let side = if flash { 0.45 } else { -0.45 };
    scene.lights.push(Light { kind: LightKind::Blue, pos: frame.0 + frame.1 * v3(side, roof + 0.35, 0.0), dir: v3(0.0, -1.0, 0.0), color: 0x2a6bff, power: 1.0 });
}

/// A car's headlamps and tail lamps as lights on the street, from its lamps at `head` and `tail`
/// (in the car's own frame); the player's headlamps are brighter.
pub(super) fn beam_lights(scene: &mut Scene, frame: (V3, UnitQuaternion<f32>), head: V3, tail: V3, player: bool) {
    let ahead = frame.1 * v3(0.0, -0.07, 1.0).normalize();
    scene.lights.push(Light { kind: LightKind::Head, pos: frame.0 + frame.1 * (head + v3(0.0, 0.0, 0.12)), dir: ahead, color: 0xfff0cc, power: if player { 1.3 } else { 1.0 } });
    scene.lights.push(Light { kind: LightKind::Tail, pos: frame.0 + frame.1 * (tail + v3(0.0, 0.0, -0.3)), dir: -ahead, color: 0xff2a1a, power: 1.0 });
}

impl Render {
    /// The light sources the client is given this frame: the loaded cells' near the camera, and the
    /// warehouse's.
    pub(super) fn sync_lights(&mut self, scene: &mut Scene, sim: &Sim) {
        scene.lights.clear();
        if self.caps.lights {
            let cam = sim.cam.pos;
            // (STEALTH HOOK: the warehouse floor's strips go out with the fuse; the office lamp,
            // a strip of power under 1, does not)
            let off = sim.stealth.lights_off;
            for l in self.cell_lights.values().flatten().filter(|l| (l.pos.x - cam.x).abs() < LIGHT_VIEW && (l.pos.z - cam.z).abs() < LIGHT_VIEW) {
                if off && l.kind == LightKind::Strip && l.power >= 0.9 {
                    continue;
                }
                scene.lights.push(*l);
            }
            stealthgfx::StealthGfx::lights(sim, scene, self.time);
        }
    }
}
