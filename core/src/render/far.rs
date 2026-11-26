//! The map beyond the loaded cells, at low detail: tiles of the cells' stand-ins round the camera,
//! kept out of the way of the real cells. Moved out of `render.rs` as it was (AGILE.md 10.2).
use super::*;

/// The distant map is rebuilt when the player crosses into another tile of this many cells...
pub(super) const FAR_TILE: i32 = 4;

/// ...and reaches this many cells each way from the middle of the tile (the camera sees 2.4 km).
pub(super) const FAR_R: i32 = 24;

/// Cells this near the middle of the tile have their trees and hedges in a mesh of their own,
/// rebuilt whenever cells load or drop, so that stand-ins never show among the real things.
pub(super) const FAR_NEAR: i32 = 8;

/// How far under the true ground the distant land lies, so loaded cells always cover it.
pub(super) const FAR_SINK: f32 = 1.6;

/// The map beyond the loaded cells, at low detail but from the same plan and rules: land in
/// its own textures with the roads between the blocks, buildings as boxes, woods and hedges.
#[derive(Default)]
pub(super) struct Far {
    pub(super) tile: Option<(i32, i32)>,
    /// Ground; buildings; distant trees and hedges; near trees and hedges; after dark, the lit
    /// windows, the distant lamps and the near lamps of cells that are not loaded.
    pub(super) nodes: [Option<H>; 7],
    /// Are the night's specks shown?
    pub(super) lit: bool,
    pub(super) cells: HashMap<(i32, i32), crate::town::FarCell>,
    /// Loaded cells changed since the near vegetation was last built.
    pub(super) stale: bool,
}

/// The low-detail ground of one cell: the carriageways on its four sides and the block between
/// them split in four, every corner at the true height less `FAR_SINK`.
pub(super) fn far_ground(p: &mut Parts, ci: i32, cj: i32, _inner: usize) {
    crate::town::far_ground_graph(p, ci, cj, FAR_SINK);
}

impl Far {
    /// Brings the distant map up to date with where the player is and which cells are loaded.
    /// `moved`: cells were loaded or dropped this frame.
    pub(super) fn sync(&mut self, scene: &mut Scene, mats: &Mats, sim: &Sim, moved: bool, lamps_on: bool) {
        let pc = crate::grid::cell_of(sim.player.x, sim.player.z);
        let tile = (pc.0.div_euclid(FAR_TILE), pc.1.div_euclid(FAR_TILE));
        let mid = (tile.0 * FAR_TILE + FAR_TILE / 2, tile.1 * FAR_TILE + FAR_TILE / 2);
        let near = |k: (i32, i32)| (k.0 - mid.0).abs() <= FAR_NEAR && (k.1 - mid.1).abs() <= FAR_NEAR;
        self.stale |= moved;
        let fresh = self.tile != Some(tile);
        if fresh {
            self.tile = Some(tile);
            self.cells.retain(|k, _| ((k.0 - mid.0).abs() <= FAR_R + FAR_TILE && (k.1 - mid.1).abs() <= FAR_R + FAR_TILE) || crate::town::hill_cells().contains(k));
            let mut ground = Parts::default();
            let (mut hard, mut soft, mut lit, mut lit_soft) = (Geo::default(), Geo::default(), Geo::default(), Geo::default());
            let id = Matrix4::identity();
            for cj in mid.1 - FAR_R..mid.1 + FAR_R {
                for ci in mid.0 - FAR_R..mid.0 + FAR_R {
                    let c = self.cells.entry((ci, cj)).or_insert_with(|| crate::town::far_cell(ci, cj));
                    far_ground(&mut ground, ci, cj, c.inner);
                    hard.append(&c.hard, &id);
                    lit.append(&c.lit, &id);
                    if !near((ci, cj)) {
                        soft.append(&c.soft, &id);
                        lit_soft.append(&c.lit_soft, &id);
                    }
                }
            }
            // the hills beyond the square (`town::hill_cells`): their ground and their rock, so
            // that The Quarry stands on the skyline from anywhere in town (from the pier it is
            // 2.3 km off)
            for &(ci, cj) in crate::town::hill_cells() {
                if (ci - mid.0).abs() < FAR_R && (cj - mid.1).abs() < FAR_R {
                    continue;
                }
                let c = self.cells.entry((ci, cj)).or_insert_with(|| crate::town::far_cell(ci, cj));
                far_ground(&mut ground, ci, cj, c.inner);
                hard.append(&c.hard, &id);
                soft.append(&c.soft, &id);
            }
            for g in [&mut hard, &mut soft, &mut lit, &mut lit_soft] {
                g.uv_fix = None;
            }
            for (k, node) in [(0, parts_node(scene, mats, ground, false)), (1, mesh_node(scene, vec![(hard.build(), mats.solid.clone())], false)), (2, mesh_node(scene, vec![(soft.build(), mats.solid.clone())], false)), (4, mesh_node(scene, vec![(lit.build(), mats.lamp.clone())], false)), (5, mesh_node(scene, vec![(lit_soft.build(), mats.lamp.clone())], false))] {
                if let Some(old) = self.nodes[k].replace(node) {
                    scene.remove(old);
                }
            }
            for k in [4, 5] {
                if let Some(h) = self.nodes[k] {
                    scene.node(h).set_visibility(lamps_on);
                }
            }
        }
        // trees and hedges close by: only where the real cell is not there to show its own
        if fresh || (self.stale && !moved) {
            self.stale = false;
            let (mut soft, mut lit_soft) = (Geo::default(), Geo::default());
            let id = Matrix4::identity();
            for (_, c) in self.cells.iter().filter(|(k, _)| near(**k) && !sim.world.cells.contains_key(*k)) {
                soft.append(&c.soft, &id);
                lit_soft.append(&c.lit_soft, &id);
            }
            soft.uv_fix = None;
            lit_soft.uv_fix = None;
            let node = (!soft.is_empty()).then(|| mesh_node(scene, vec![(soft.build(), mats.solid.clone())], false));
            if let Some(old) = std::mem::replace(&mut self.nodes[3], node) {
                scene.remove(old);
            }
            let node = (!lit_soft.is_empty()).then(|| mesh_node(scene, vec![(lit_soft.build(), mats.lamp.clone())], false));
            if let Some(h) = node {
                scene.node(h).set_visibility(lamps_on);
            }
            if let Some(old) = std::mem::replace(&mut self.nodes[6], node) {
                scene.remove(old);
            }
        }
        if self.lit != lamps_on {
            self.lit = lamps_on;
            for h in [self.nodes[4], self.nodes[5], self.nodes[6]].into_iter().flatten() {
                scene.node(h).set_visibility(lamps_on);
            }
        }
    }
}
