//! The lit lamps of the traffic signals and the level crossings, and the crossings' booms
//! (`signals.rs` says what each shows). The heads and the light units are the tile's, with dark
//! lenses (`town/furniture.rs`, `town/graph/lxing.rs`); near the camera each lens gets a lit face
//! of its own just in front of it, shown while that lamp is on, and each barrier its boom, turned
//! up or down about its hub.
use super::*;
use crate::signals::{self, crossings, heads, BOOM_Y, LX_AMBER_Y, LX_LAMP_OUT, LX_RED_X, LX_RED_Y};
use crate::town::{SIGNAL_LENS, SIGNAL_LENS_OUT};

/// Nearer than this a signal head's lamps are drawn, and a crossing's.
const NEAR: f32 = 260.0;

/// The lit colours: a signal's red, amber and green; a crossing's red and amber.
const LIT: [u32; 3] = [0xff2414, 0xffa416, 0x2cf0a0];

struct CrossingGfx {
    booms: [H; 2],
    /// each light unit's left red, right red, amber
    lamps: [[H; 3]; 4],
}

#[derive(Default)]
pub(super) struct SignalsGfx {
    heads: HashMap<usize, [H; 3]>,
    crossings: HashMap<usize, CrossingGfx>,
    /// the lit faces (one mesh a colour and size) and the boom, made the first time
    discs: Vec<Mesh>,
    boom: Option<Surfs>,
}

/// A flat round face of radius `r` in the xy plane, facing +z (and seen from behind as well).
fn disc(r: f32) -> impl FnOnce(&mut Geo) {
    move |g: &mut Geo| {
        for k in 0..12 {
            let (a, b) = (k as f32 * std::f32::consts::TAU / 12.0, (k + 1) as f32 * std::f32::consts::TAU / 12.0);
            let (o, p, q) = (v3(0.0, 0.0, 0.0), v3(a.cos() * r, a.sin() * r, 0.0), v3(b.cos() * r, b.sin() * r, 0.0));
            g.quad_n([o, p, q, q], [(0.0, 0.0); 4], [Vector3::z(); 4]);
            g.quad_n([o, q, p, p], [(0.0, 0.0); 4], [-Vector3::z(); 4]);
        }
    }
}

/// A barrier's boom, `len` long along +x from its hub: square, banded red and white, the hub's
/// counterweight behind it, and the three red lamps along its top (dark: unlit).
fn boom_surfs(mats: &Mats, len: f32) -> Surfs {
    let mut g = Geo::default();
    let band = 0.6;
    let mut x = 0.12;
    let mut k = 0;
    while x < len {
        let x1 = (x + band).min(len);
        g.uv_fix = Some(meshgen::pal_uv(if k % 2 == 0 { 0xc8241c } else { 0xeeeee8 }));
        g.cuboid(v3((x + x1) * 0.5, 0.0, 0.0), v3(x1 - x, 0.11, 0.08));
        x = x1;
        k += 1;
    }
    g.uv_fix = Some(meshgen::pal_uv(0x1e1e1e));
    g.cuboid(v3(-0.25, 0.0, 0.0), v3(0.5, 0.2, 0.14));
    g.cuboid(v3(0.06, 0.0, 0.0), v3(0.12, 0.16, 0.12));
    for f in [0.3f32, 0.65, 0.97] {
        g.uv_fix = Some(meshgen::pal_uv(0x5a1410));
        g.cuboid(v3(len * f, 0.085, 0.0), v3(0.07, 0.06, 0.07));
    }
    vec![(g.build(), mats.solid.clone())]
}

/// The signals' posing (`render::POSING`).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Street, |r, cx| r.signals.sync(cx.scene, &r.mats, cx.sim, cx.sim.shot().pos))];

impl SignalsGfx {
    pub(super) fn sync(&mut self, scene: &mut Scene, mats: &Mats, sim: &Sim, cam: V3) {
        if self.discs.is_empty() {
            for hex in LIT {
                self.discs.push(glow_surface(hex, disc(0.105)));
            }
            self.discs.push(glow_surface(LIT[0], disc(0.11)));
            self.discs.push(glow_surface(LIT[1], disc(0.08)));
        }
        let n = crate::roads::net();
        let t = sim.time;
        let near = |p: [f32; 2]| (p[0] - cam.x).hypot(p[1] - cam.z) < NEAR;
        // the signal heads: three lit faces each, one or two of them shown
        for (i, h) in heads().iter().enumerate() {
            if !near(h.q) {
                if let Some(hs) = self.heads.remove(&i) {
                    for k in hs {
                        scene.remove(k);
                    }
                }
                continue;
            }
            let discs = &self.discs;
            let hs = *self.heads.entry(i).or_insert_with(|| {
                let gy = ground_y(h.q[0], h.q[1]);
                let c = [h.q[0] + h.d[0] * (SIGNAL_LENS_OUT + 0.006), h.q[1] + h.d[1] * (SIGNAL_LENS_OUT + 0.006)];
                std::array::from_fn(|k| {
                    let node = mesh_node(scene, vec![(discs[k].clone(), mats.glow.clone())], false);
                    set(scene, node, v3(c[0], gy + SIGNAL_LENS[k], c[1]), rot_y(h.d[0].atan2(h.d[1])));
                    node
                })
            });
            let lit = signals::aspect(n, h.node, h.group, t).lit();
            for k in 0..3 {
                scene.node(hs[k]).set_visibility(lit[k]);
            }
        }
        // the level crossings: the booms and the light units' lamps
        for (i, c) in crossings().iter().enumerate() {
            if !near(c.at) {
                if let Some(x) = self.crossings.remove(&i) {
                    for h in x.booms.into_iter().chain(x.lamps.into_iter().flatten()) {
                        scene.remove(h);
                    }
                }
                continue;
            }
            let aps = c.approaches();
            if !self.crossings.contains_key(&i) {
                let boom = self.boom.get_or_insert_with(|| boom_surfs(mats, aps[0].boom_len)).clone();
                let booms = std::array::from_fn(|k| {
                    let a = &aps[k];
                    // (a boom of its own length where the two approaches' differ)
                    let s = if (a.boom_len - aps[0].boom_len).abs() < 0.05 { boom.clone() } else { boom_surfs(mats, a.boom_len) };
                    mesh_node(scene, s, true)
                });
                let lamps = std::array::from_fn(|u| {
                    let a = &aps[u / 2];
                    let p = a.posts[u % 2];
                    let face = [-a.travel[0], -a.travel[1]];
                    // the viewer's right, looking at the unit
                    let right = [-a.travel[1], a.travel[0]];
                    let gy = ground_y(p[0], p[1]);
                    let at = |du: f32, v: f32| v3(p[0] + right[0] * du + face[0] * (LX_LAMP_OUT + 0.004), gy + v, p[1] + right[1] * du + face[1] * (LX_LAMP_OUT + 0.004));
                    let spots = [(at(-LX_RED_X, LX_RED_Y), 3), (at(LX_RED_X, LX_RED_Y), 3), (at(0.0, LX_AMBER_Y), 4)];
                    spots.map(|(pos, m)| {
                        let node = mesh_node(scene, vec![(self.discs[m].clone(), mats.glow.clone())], false);
                        set(scene, node, pos, rot_y(face[0].atan2(face[1])));
                        node
                    })
                });
                self.crossings.insert(i, CrossingGfx { booms, lamps });
            }
            let x = &self.crossings[&i];
            let ph = sim.closings.phase(i, t);
            for (k, a) in aps.iter().enumerate() {
                let h = a.hinge;
                let yaw = (-a.boom_dir[1]).atan2(a.boom_dir[0]);
                let up = std::f32::consts::FRAC_PI_2 * (1.0 - ph.boom);
                set(scene, x.booms[k], v3(h[0], ground_y(h[0], h[1]) + BOOM_Y, h[1]), rot_y(yaw) * rot_z(up));
            }
            let (l, r) = ph.reds.unwrap_or((false, false));
            for unit in &x.lamps {
                scene.node(unit[0]).set_visibility(l);
                scene.node(unit[1]).set_visibility(r);
                scene.node(unit[2]).set_visibility(ph.amber);
            }
        }
    }
}
