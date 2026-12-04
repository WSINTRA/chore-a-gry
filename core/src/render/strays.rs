//! The stray dogs of the terraces (`strays.rs`): the running dog's mesh in their coats, posed
//! part by part near the camera and drawn as one mesh further off (`beasts::animate_stray`).
use super::*;
use crate::beasts::{animate_stray, build_stray, dog_whole, DogWhole, StrayAnim, StrayGfx, StrayPose};
use crate::strays::{Act, COAT_TERRIER};

/// Strays further off than this are not drawn; nearer than `NEAR` each is posed part by part.
const VIEW: f32 = 170.0;
const NEAR: f32 = 55.0;

pub(crate) struct StraysGfx {
    dogs: HashMap<u32, StrayGfx>,
    whole: DogWhole,
}

/// The strays' posing (`render::POSING`).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Around, |r, cx| r.strays.sync(cx.scene, cx.sim, &r.mats, &r.hound_surf, cx.sim.shot().pos, r.time, cx.dt))];

impl Default for StraysGfx {
    fn default() -> Self {
        StraysGfx { dogs: HashMap::new(), whole: dog_whole(crate::meshgen::hound_models()) }
    }
}

fn pose(a: Act) -> StrayPose {
    match a {
        Act::Sniff => StrayPose::Sniff,
        Act::Sit => StrayPose::Sit,
        Act::Scratch => StrayPose::Scratch,
        Act::Wait | Act::Hide => StrayPose::Alert,
        Act::Lie => StrayPose::Lie,
        Act::Bark => StrayPose::Bark,
        Act::Trot | Act::Scatter | Act::Chase | Act::Back => StrayPose::Go,
    }
}

impl StraysGfx {
    /// The rigs of the strays posed part by part, by id (for the movement-quality probe).
    pub(super) fn rigs(&self) -> Vec<(u32, &Rig)> {
        let mut v: Vec<(u32, &Rig)> = self.dogs.iter().filter_map(|(id, g)| g.rig.as_ref().map(|r| (*id, r))).collect();
        v.sort_by_key(|x| x.0);
        v
    }

    pub(super) fn sync(&mut self, scene: &mut Scene, sim: &Sim, mats: &Mats, surf: &RigSurf, cam: V3, time: f32, dt: f32) {
        let mut seen = std::collections::HashSet::new();
        for d in crate::strays::of(sim).dogs() {
            seen.insert(d.id);
            let dist = (d.x - cam.x).hypot(d.z - cam.z);
            if dist > VIEW {
                if let Some(g) = self.dogs.get(&d.id) {
                    if let Some(r) = &g.rig {
                        scene.node(r.root).set_visibility(false);
                    }
                    for h in g.far {
                        scene.node(h).set_visibility(false);
                    }
                }
                continue;
            }
            let g = self.dogs.entry(d.id).or_insert_with(|| {
                let mat = &mats.tex[crate::tex::STRAY_COATS[(d.coat as usize).min(2)]];
                // the terrier cross: short in the leg and stocky; the others shorter in the
                // back and a little broader than the running dog they are built on (V49)
                let s = d.scale;
                let scale = if d.coat == COAT_TERRIER { v3(s * 0.95, s * 0.88, s * 1.15) } else { v3(s * 0.92, s, s * 1.08) };
                build_stray(scene, mat, &self.whole, scale, d.x * 0.61 + d.z * 0.43)
            });
            let anim = StrayAnim {
                x: d.x,
                z: d.z,
                heading: d.h,
                speed: d.speed,
                stride: d.stride,
                pose: pose(d.act),
                look: d.look.map(|(x, z)| (x - d.x).atan2(z - d.z)),
                since_bark: d.since_bark,
                t: time,
                near: dist < NEAR,
            };
            animate_stray(scene, g, surf, &anim, dt);
        }
        let gone: Vec<u32> = self.dogs.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.dogs.remove(&k) {
                if let Some(r) = g.rig {
                    scene.remove(r.root);
                }
                for h in g.far {
                    scene.remove(h);
                }
            }
        }
    }
}
