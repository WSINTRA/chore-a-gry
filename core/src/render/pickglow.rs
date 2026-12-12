//! The pickups' glow after dark, so that the heart, the hoody and the tin read at night (they are
//! placed and moved by `sync_pickups`): a soft halo behind each, turned to the camera so that the
//! thing itself stands out against it, and a faint pool of the same light on the ground under it,
//! both `Mat::Halo` in the pickup's colour, which the client brings up through dusk with
//! `daytime::dark`. By day nothing of it is drawn (the nodes are hidden). The halo breathes a
//! little in size.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Darker than this, the glow is drawn (`daytime::dark`: 0 by day, 1 at night).
const ON: f32 = 0.02;
/// The glow's colour for the heart, the hoody and the tin: the heart's red, a cool blue that a
/// black hoody stands out against, and for the olive tin a bright lime, which stands out from
/// the orange of the sodium lamps on the paving (an amber was lost in it).
const COLOUR: [u32; 3] = [0xff2a22, 0x4f8cff, 0xc4f53a];
/// The halo's radius for each, metres (the heart 0.65 m across, the hoody 0.76, the tin 0.64);
/// the tin's a little wider, to be seen down a street.
const HALO: [f32; 3] = [0.7, 0.75, 0.85];
/// The pool's radius on the ground, metres.
const POOL: f32 = 1.25;
/// How far behind the pickup's middle, away from the camera, the halo stands, metres.
const BEHIND: f32 = 0.45;
/// Past this distance from the camera (metres) the halo grows with the distance, up to `GROW`
/// times its size, so that it keeps more of its size on the screen down a street.
const FAR: f32 = 10.0;
const GROW: f32 = 2.6;
/// How much the halo breathes (a fraction of its size), and how fast (radians a second).
const BREATHE: (f32, f32) = (0.06, 2.2);

#[derive(Default)]
pub(super) struct PickGlow {
    /// each glowing pickup's halo and pool, by the pickup's id
    nodes: HashMap<u32, (H, H)>,
    /// the halo and pool of each colour, made when first wanted
    surfs: Option<[(Surfs, Surfs); 3]>,
    /// the darkness the glow was posed at, and how many pickups were glowing (the snapshot's
    /// `pickup_glow`, `pickups_lit`)
    level: f32,
    lit: usize,
}

/// A flat disc in the x-y plane, facing +z, of radius `r`: v `peak` in the middle, `mid` half
/// way out, 0 at the rim (the client's falloff is v squared).
fn disc(r: f32, peak: f32, mid: f32) -> Geo {
    let mut g = Geo::default();
    let n = 20;
    let rings = [(0.0, peak), (0.5, mid), (1.0, 0.0)];
    for k in 0..n {
        let (a0, a1) = (k as f32 / n as f32 * TAU, (k + 1) as f32 / n as f32 * TAU);
        for w in rings.windows(2) {
            let ((r0, v0), (r1, v1)) = (w[0], w[1]);
            let p = |rr: f32, a: f32| v3(rr * r * a.cos(), rr * r * a.sin(), 0.0);
            g.quad_n([p(r0, a0), p(r1, a0), p(r1, a1), p(r0, a1)], [(0.5, v0), (0.5, v1), (0.5, v1), (0.5, v0)], [Vector3::z(); 4]);
        }
    }
    g
}

pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Player, |r, cx| r.sync_pickglow(cx.scene, cx.sim))];

impl Render {
    /// Puts the glow behind and under each of the town's pickups after dark (after
    /// `sync_pickups`, whose nodes it follows), and takes away the glow of those gone.
    fn sync_pickglow(&mut self, scene: &mut Scene, sim: &Sim) {
        let level = crate::daytime::dark(self.hour);
        let on = level > ON && !sim.asked.shield;
        let g = &mut self.pickglow;
        g.level = level;
        g.lit = 0;
        let surfs = g.surfs.get_or_insert_with(|| {
            std::array::from_fn(|i| {
                // (the tin's fuller in the middle, to carry down a street)
                let halo = disc(HALO[i], 1.0, if i == 2 { 0.85 } else { 0.72 }).build();
                // (the pool lies flat, and is fainter: its brightest is (0.8)^2 of the halo's)
                let mut pool = Geo::default();
                pool.append(&disc(POOL, 0.8, 0.35), &Matrix4::from_euler_angles(-FRAC_PI_2, 0.0, 0.0));
                (vec![(halo, Mat::Halo(COLOUR[i]))], vec![(pool.build(), Mat::Halo(COLOUR[i]))])
            })
        });
        let cam = sim.shot().pos;
        let mut seen: HashSet<u32> = HashSet::new();
        for pk in &sim.pickups {
            let i = match (pk.tag, pk.kind) {
                (0, PickKind::Health) => 0,
                (0, PickKind::Armor) => 1,
                (0, PickKind::Ammo) => 2,
                _ => continue,
            };
            let Some(&body) = self.pickups.get(&pk.id) else { continue };
            seen.insert(pk.id);
            let (halo, pool) = *g.nodes.entry(pk.id).or_insert_with(|| (mesh_node(scene, surfs[i].0.clone(), false), mesh_node(scene, surfs[i].1.clone(), false)));
            scene.node(halo).set_visibility(on);
            scene.node(pool).set_visibility(on);
            if !on {
                continue;
            }
            g.lit += 1;
            let mid = scene.node(body).pos;
            // the halo stands behind the pickup, square to the line from the camera
            let to_cam = (cam - mid).try_normalize(1e-4).unwrap_or(Vector3::z());
            let turn = UnitQuaternion::rotation_between(&Vector3::z(), &to_cam).unwrap_or_else(|| UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI));
            let far = ((cam - mid).norm() / FAR).clamp(1.0, GROW);
            let k = far * (1.0 + BREATHE.0 * (self.time * BREATHE.1 + pk.id as f32).sin());
            set(scene, halo, mid - to_cam * BEHIND, turn);
            scene.node(halo).set_scale(v3(k, k, k));
            let ground = footing::at(pk.x, pk.z, Asker::Feet, Hint::NONE).y;
            set(scene, pool, v3(pk.x, ground + 0.04, pk.z), UnitQuaternion::identity());
        }
        let gone: Vec<u32> = g.nodes.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some((a, b)) = g.nodes.remove(&k) {
                scene.remove(a);
                scene.remove(b);
            }
        }
    }

    /// The pickups' glow for the snapshot: how dark it is for it (0 by day, 1 at night), and how
    /// many pickups glow.
    pub(crate) fn pickglow_snapshot(&self) -> String {
        format!(",\"pickup_glow\":{:.2},\"pickups_lit\":{}", self.pickglow.level, self.pickglow.lit)
    }
}
