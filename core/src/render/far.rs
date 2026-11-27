//! The map beyond the loaded cells, at low detail: tiles of the cells' stand-ins round the camera,
//! kept out of the way of the real cells. Moved out of `render.rs` as it was (AGILE.md 10.2).
use super::*;

/// The distant map is centred on a tile of this many cells...
pub(super) const FAR_TILE: i32 = 4;

/// ...and is centred again only once the player is this many cells past the edge of the tile it
/// is centred on, either way (a dead band of 2 × 160 m about every tile line): the High Street
/// runs along the line z = −560 and a car wandering a few metres either side of it rebuilt the
/// whole distant map every few seconds (`harness/tasks/performance.md`, PF1). When it is centred
/// again it is on the tile he is in, so the square is never more than `FAR_TILE / 2 + FAR_SLACK`
/// cells (320 m) off-centre.
pub(super) const FAR_SLACK: i32 = 2;

/// ...and reaches this many cells each way from the middle of the tile (1.9 km; beyond it only
/// the skyline, `town::skyline_cells`), or fewer when the client asks (`Far::set_reach`).
pub(super) const FAR_R: i32 = 24;

/// Cells this near the middle of the tile have their trees and hedges in a mesh of their own,
/// rebuilt whenever cells load or drop, so that stand-ins never show among the real things: every
/// cell that can be loaded (`world::LOAD_R` + 1 round the player's cell) while the map is centred
/// where it is (`FAR_TILE / 2 + FAR_SLACK` from the middle).
pub(super) const FAR_NEAR: i32 = 10;

/// How far under the true ground the distant land lies, so loaded cells always cover it.
pub(crate) const FAR_SINK: f32 = 1.6;

/// The map beyond the loaded cells, at low detail but from the same plan and rules: land in
/// its own textures with the roads between the blocks, buildings as boxes, woods and hedges.
#[derive(Default)]
pub(super) struct Far {
    pub(super) tile: Option<(i32, i32)>,
    /// Ground; buildings; distant trees and hedges; near trees and hedges; after dark, the lit
    /// windows, the distant lamps and the near lamps of cells that are not loaded; the skyline
    /// beyond the square (its ground, and its buildings, rock and woods).
    pub(super) nodes: [Option<H>; 9],
    /// Are the night's specks shown?
    pub(super) lit: bool,
    /// Each cell's stand-in and its low-detail ground (`far_ground`), made once when the cell
    /// comes into the square and kept while it is in it (PF2: a re-centring brings 192 new cells
    /// of 2,304, and the ground was most of the time it took).
    pub(super) cells: HashMap<(i32, i32), Kept>,
    /// Loaded cells changed since the near vegetation was last built.
    pub(super) stale: bool,
    /// How many times the whole distant map has been built (a harness and test count).
    pub(super) builds: u32,
    /// How far it reaches, cells each way from the middle of its tile, when the client asks for
    /// less than `FAR_R` (its quality preset: `App::set_far_reach`; 0 = `FAR_R`).
    pub(super) reach: i32,
}

/// A far cell as kept: its stand-in and its ground.
pub(super) struct Kept {
    pub(super) cell: crate::town::FarCell,
    pub(super) ground: Parts,
}

impl Kept {
    fn new(ci: i32, cj: i32) -> Kept {
        let mut ground = Parts::default();
        far_ground(&mut ground, ci, cj);
        Kept { cell: crate::town::far_cell(ci, cj), ground }
    }
}

/// The low-detail ground of one cell: the carriageways on its four sides and the block between
/// them split in four, every corner at the true height less `FAR_SINK`.
pub(super) fn far_ground(p: &mut Parts, ci: i32, cj: i32) {
    crate::town::far_ground_graph(p, ci, cj, FAR_SINK);
}

/// The tile the distant map is centred on, with the player in cell `pc`, when it was centred on
/// `held`: `held` while he is within `FAR_SLACK` cells of it, else the tile he is in.
pub(super) fn far_tile_for(held: Option<(i32, i32)>, pc: (i32, i32)) -> (i32, i32) {
    let within = |t: i32, c: i32| c >= t * FAR_TILE - FAR_SLACK && c < (t + 1) * FAR_TILE + FAR_SLACK;
    match held {
        Some(t) if within(t.0, pc.0) && within(t.1, pc.1) => t,
        _ => (pc.0.div_euclid(FAR_TILE), pc.1.div_euclid(FAR_TILE)),
    }
}

/// Adds `src` to `dst` as it is (no transform: `Geo::append` with the identity, without the cost).
fn extend(dst: &mut Geo, src: &Geo) {
    let b = dst.v.len() as u32;
    dst.v.extend_from_slice(&src.v);
    dst.t.extend(src.t.iter().map(|t| meshgen::TriangleDefinition([t.0[0] + b, t.0[1] + b, t.0[2] + b])));
}

/// Adds a cell's far ground to the layer's (`far_ground_graph` draws only on tiling textures and
/// water), in the order the cells come, as if it had been drawn into it.
fn add_ground(dst: &mut Parts, src: &Parts) {
    debug_assert!(src.solid.is_empty() && src.glow.is_empty() && src.gloss.is_empty() && src.lamp.is_empty() && src.glass.is_empty() && src.near.is_empty());
    for (id, g) in &src.tex {
        extend(dst.tex(*id), g);
    }
    for (k, g) in &src.water {
        extend(dst.water(*k), g);
    }
}

/// The far map's posing (`render::POSING`).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Far, |r, cx| r.far.sync(cx.scene, &r.mats, cx.sim, cx.moved, cx.lamps_on))];

impl Far {
    /// How far the square reaches, cells each way from the middle of its tile.
    pub(super) fn far_r(&self) -> i32 {
        if self.reach > 0 { self.reach } else { FAR_R }
    }

    /// Asks for the square to reach `r` cells each way (at least past the cells that can be
    /// loaded, at most `FAR_R`): built again on the next frame if that changes it.
    pub(super) fn set_reach(&mut self, r: i32) {
        let r = r.clamp(FAR_NEAR + FAR_TILE, FAR_R);
        if r != self.far_r() {
            self.reach = r;
            self.tile = None;
        }
    }

    /// Brings the distant map up to date with where the player is and which cells are loaded.
    /// `moved`: cells were loaded or dropped this frame.
    pub(super) fn sync(&mut self, scene: &mut Scene, mats: &Mats, sim: &Sim, moved: bool, lamps_on: bool) {
        let pc = crate::grid::cell_of(sim.player.x, sim.player.z);
        let tile = far_tile_for(self.tile, pc);
        let mid = (tile.0 * FAR_TILE + FAR_TILE / 2, tile.1 * FAR_TILE + FAR_TILE / 2);
        let near = |k: (i32, i32)| (k.0 - mid.0).abs() <= FAR_NEAR && (k.1 - mid.1).abs() <= FAR_NEAR;
        let far_r = self.far_r();
        self.stale |= moved;
        let fresh = self.tile != Some(tile);
        if fresh {
            self.tile = Some(tile);
            self.builds += 1;
            let sky = crate::town::skyline_cells();
            self.cells.retain(|k, _| ((k.0 - mid.0).abs() <= far_r + FAR_TILE && (k.1 - mid.1).abs() <= far_r + FAR_TILE) || sky.contains(k));
            let mut ground = Parts::default();
            let (mut hard, mut soft, mut lit, mut lit_soft) = (Geo::default(), Geo::default(), Geo::default(), Geo::default());
            for cj in mid.1 - far_r..mid.1 + far_r {
                for ci in mid.0 - far_r..mid.0 + far_r {
                    let k = self.cells.entry((ci, cj)).or_insert_with(|| Kept::new(ci, cj));
                    add_ground(&mut ground, &k.ground);
                    let c = &k.cell;
                    extend(&mut hard, &c.hard);
                    extend(&mut lit, &c.lit);
                    if !near((ci, cj)) {
                        extend(&mut soft, &c.soft);
                        extend(&mut lit_soft, &c.lit_soft);
                    }
                }
            }
            // the skyline beyond the square (`town::skyline_cells`: The Quarry, 2.3 km off from
            // the pier, and whatever else is listed there), a layer of its own: its ground and
            // what stands on it, by day (it is too far off for its lamps to count)
            let (mut sky_ground, mut sky_geo) = (Parts::default(), Geo::default());
            for &(ci, cj) in sky {
                if (ci - mid.0).abs() < far_r && (cj - mid.1).abs() < far_r {
                    continue;
                }
                let k = self.cells.entry((ci, cj)).or_insert_with(|| Kept::new(ci, cj));
                add_ground(&mut sky_ground, &k.ground);
                extend(&mut sky_geo, &k.cell.hard);
                extend(&mut sky_geo, &k.cell.soft);
            }
            sky_geo.uv_fix = None;
            for (k, node) in [(7, (!sky_ground.is_empty()).then(|| parts_node(scene, mats, sky_ground, false))), (8, (!sky_geo.is_empty()).then(|| mesh_node(scene, vec![(sky_geo.build(), mats.solid.clone())], false)))] {
                if let Some(old) = std::mem::replace(&mut self.nodes[k], node) {
                    scene.remove(old);
                }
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
            for (_, k) in self.cells.iter().filter(|(k, _)| near(**k) && !sim.world.cells.contains_key(*k)) {
                extend(&mut soft, &k.cell.soft);
                extend(&mut lit_soft, &k.cell.lit_soft);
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

#[cfg(test)]
mod tests {
    use super::*;

    /// The dead band (PF1): the map keeps its tile until the player is `FAR_SLACK` cells past
    /// its edge, either way, and is then centred on the tile he is in.
    #[test]
    fn the_far_map_keeps_its_tile_until_he_is_well_past_its_edge() {
        let t = Some((-1, -1));
        // the tile is cells -4..=-1 each way
        for c in [-6, -5, -4, -1, 0, 1] {
            assert_eq!(far_tile_for(t, (c, -2)), (-1, -1), "cell {c} is within the dead band");
            assert_eq!(far_tile_for(t, (-2, c)), (-1, -1));
        }
        assert_eq!(far_tile_for(t, (-7, -2)), (-2, -1));
        assert_eq!(far_tile_for(t, (2, -2)), (0, -1));
        assert_eq!(far_tile_for(t, (-2, 2)), (-1, 0));
        // when it moves, it is centred on his tile in both directions
        assert_eq!(far_tile_for(t, (2, -5)), (0, -2));
        assert_eq!(far_tile_for(None, (-5, 3)), (-2, 0));
        // every cell that can be loaded while it is held (cells stay loaded to `world::LOAD_R` + 1
        // = 5 from his) has its near trees in the near layer
        let reach = FAR_TILE / 2 + FAR_SLACK + 5;
        assert!(reach <= FAR_NEAR, "loaded cells reach {reach} cells from the middle, past FAR_NEAR");
    }

    /// Driving along the High Street, which lies on the far-tile line z = −560, wandering either
    /// side of it, does not rebuild the distant map; going well past the line does, once.
    #[test]
    fn driving_along_a_far_tile_line_does_not_rebuild_the_far_map() {
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene);
        let mut s = Sim::new(27);
        let line = crate::grid::road_z(-4);
        assert_eq!(line, -560.0);
        let mut step = |r: &mut Render, scene: &mut Scene, x: f32, z: f32| {
            s.player.x = x;
            s.player.z = z;
            r.far.sync(scene, &r.mats, &s, false, false);
        };
        for k in 0..60 {
            let x = -860.0 + k as f32 * 4.5;
            step(&mut r, &mut scene, x, line + 12.0 * (k as f32 * 0.7).sin());
        }
        assert_eq!(r.far.builds, 1, "built once, however he wanders over the line");
        // up to 2 cells past the far side of the tile: still the same map
        step(&mut r, &mut scene, -600.0, line - 2.0 * 80.0 + 10.0);
        assert_eq!(r.far.builds, 1);
        // beyond: centred again, on his tile, keeping what it had of the cells still in the square
        let before = r.far.cells.len();
        step(&mut r, &mut scene, -600.0, line - 2.0 * 80.0 - 10.0);
        assert_eq!((r.far.builds, r.far.tile), (2, Some((-2, -2))));
        assert!(r.far.cells.len() >= before, "the cells round the new square are kept, not made again");
    }

    /// A cell's far ground kept and added to the layer (PF2) is what drawing every cell into the
    /// layer in turn made: the same textures in the same order, the same vertices and triangles.
    #[test]
    fn far_ground_kept_per_cell_is_the_ground_drawn_whole() {
        let key = |p: &Parts| {
            let geo = |g: &Geo| (g.v.iter().map(|v| [v.position.x, v.position.y, v.position.z, v.tex_coord.x, v.tex_coord.y].map(f32::to_bits)).collect::<Vec<_>>(), g.t.iter().map(|t| t.0).collect::<Vec<_>>());
            (p.tex.iter().map(|(id, g)| (*id, geo(g))).collect::<Vec<_>>(), p.water.iter().map(|(k, g)| (format!("{k:?}"), geo(g))).collect::<Vec<_>>())
        };
        // the town centre, the harbour (its water), and the moor's becks and bridges
        for (x, z) in [(-560.0f32, -560.0f32), (150.0, -440.0), (-1000.0, 0.0)] {
            let (ci, cj) = crate::grid::cell_of(x, z);
            let (mut whole, mut kept) = (Parts::default(), Parts::default());
            for cj in cj - 3..cj + 3 {
                for ci in ci - 3..ci + 3 {
                    far_ground(&mut whole, ci, cj);
                    add_ground(&mut kept, &Kept::new(ci, cj).ground);
                }
            }
            assert!(!whole.tex.is_empty());
            assert!(key(&whole) == key(&kept), "the kept ground differs about ({x}, {z})");
        }
    }
}
