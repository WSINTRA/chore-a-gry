//! The automatic sliding doors of the map (the supermarkets' entrances, `town/superstore.rs`):
//! each leaf a node under its cell's, slid open while the player or anybody on foot is near the
//! doorway, and shut again a moment after they have gone.
use super::*;
use crate::meshgen::Slider;

/// Somebody within this many metres of the middle of the doorway opens it.
const REACH: f32 = 3.2;
/// How fast the leaves run: the share of their travel a second.
const SPEED: f32 = 1.4;

struct Leaf {
    h: H,
    at: V3,
    dir: V3,
    travel: f32,
    sense: V3,
    /// 0 shut .. 1 open
    open: f32,
}

#[derive(Default)]
pub(super) struct Doors {
    cells: HashMap<(i32, i32), Vec<Leaf>>,
}

/// The doors' posing (`render::POSING`): once the cells are in.
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Ground, |r, cx| r.doors.sync(cx.scene, cx.sim, cx.dt))];

impl Doors {
    /// A cell's leaves made into nodes under its own (`parent`), shut.
    pub(super) fn add(&mut self, scene: &mut Scene, mats: &Mats, k: (i32, i32), parent: H, sliders: Vec<Slider>) {
        let leaves = sliders
            .into_iter()
            .map(|s| {
                let h = parts_node(scene, mats, s.leaf, true);
                scene.link(h, parent);
                scene.node(h).set_position(s.at);
                Leaf { h, at: s.at, dir: s.dir, travel: s.travel, sense: s.sense, open: 0.0 }
            })
            .collect::<Vec<_>>();
        if leaves.is_empty() {
            self.cells.remove(&k);
        } else {
            self.cells.insert(k, leaves);
        }
    }

    /// A cell gone (its nodes went with its own).
    pub(super) fn drop_cell(&mut self, k: (i32, i32)) {
        self.cells.remove(&k);
    }

    /// Opens the doors somebody is at, shuts the rest.
    pub(super) fn sync(&mut self, scene: &mut Scene, sim: &Sim, dt: f32) {
        if self.cells.is_empty() {
            return;
        }
        let p = sim.posing().him;
        let near = |c: V3| {
            let close = |x: f32, z: f32| (x - c.x).powi(2) + (z - c.z).powi(2) < REACH * REACH;
            close(p.x, p.z) || sim.posing().people.iter().any(|h| !h.dead && close(h.x, h.z))
        };
        for leaf in self.cells.values_mut().flatten() {
            let want = if near(leaf.sense) { 1.0 } else { 0.0 };
            let step = SPEED * dt.min(0.1);
            let open = if want > leaf.open { (leaf.open + step).min(1.0) } else { (leaf.open - step).max(0.0) };
            if open != leaf.open {
                leaf.open = open;
                let eased = crate::math::smooth01(open);
                scene.node(leaf.h).set_position(leaf.at + leaf.dir * leaf.travel * eased);
            }
        }
    }
}
