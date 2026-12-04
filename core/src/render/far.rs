//! The map beyond the loaded cells, at low detail: tiles of the cells' stand-ins round the camera,
//! kept out of the way of the real cells. Moved out of `render.rs` as it was (AGILE.md 10.2).
//!
//! It is drawn in chunks of `FAR_CHUNK` × `FAR_CHUNK` cells, each kept while it is in the square
//! (PF7, `harness/tasks/performance/`). When the square moves only the chunks it changes are
//! built, a few a frame (`FAR_BUDGET`), out of sight; the map drawn stays as it was until the last
//! of them is made, and then the new chunks take the place of the old in one frame, so the far map
//! never shows a hole or a cell twice. Built whole in one frame the far map was a 35–56 MB upload
//! and a 140–150 ms frame every re-centring.
use super::*;
use std::collections::BTreeMap;

/// The distant map is centred on a tile of this many cells...
pub(super) const FAR_TILE: i32 = 4;

/// ...and is centred again only once the player is this many cells past the edge of the tile it
/// is centred on, either way (a dead band of 2 × 160 m about every tile line): the High Street
/// runs along the line z = −560 and a car wandering a few metres either side of it rebuilt the
/// whole distant map every few seconds (`harness/tasks/performance/`, PF1). When it is centred
/// again it is on the tile he is in, so the square is never more than `FAR_TILE / 2 + FAR_SLACK`
/// cells (320 m) off-centre.
pub(super) const FAR_SLACK: i32 = 2;

/// ...and reaches this many cells each way from the middle of the tile (1.9 km; beyond it only
/// the skyline, `town::skyline_cells`), or fewer when the client asks (`Far::set_reach`).
pub(super) const FAR_R: i32 = 24;

/// Every cell that can be loaded (`world::LOAD_R` + 1 round the player's cell) is this near the
/// middle of the tile while the map is centred where it is (`FAR_TILE / 2 + FAR_SLACK` from it):
/// the far map never reaches less than a tile past it (`Far::set_reach`).
pub(super) const FAR_NEAR: i32 = 10;

/// The far map is drawn in square chunks of this many cells a side...
pub(super) const FAR_CHUNK: i32 = 8;

/// ...on a grid offset by this many cells, so that its lines fall on the square's edges (on the
/// square of every other tile: on the rest the chunks along two edges are cut in half by it).
const FAR_CHUNK_AT: i32 = (FAR_TILE / 2 - FAR_R).rem_euclid(FAR_CHUNK);

/// The far map's work in a frame while the square moves: a cell put into a chunk is one unit
/// (two whole chunks a frame: ~2–4 MB to upload, under the 8 MB a frame PF7 allows), a cell new
/// to the square, whose stand-in and ground are made first, `FAR_NEW` (out in the country its
/// ground was ~0.6 ms a cell, and a frame making a chunk of new cells took 83 ms). A budget counted
/// in work, never in time, so that what the game tells is the same on any machine. A chunk whose
/// cells are all made is begun if any of the budget is left, so a frame may go over by part of one.
const FAR_BUDGET: usize = 128;

/// The units of `FAR_BUDGET` making a new cell takes: at most 16 a frame.
const FAR_NEW: usize = 8;

/// Frames the chunks still to make wait at most for one in which no cells are loaded or dropped.
const FAR_WAIT: u32 = 30;

/// Metres between two frames beyond which he jumped rather than went (a teleport, a story's cut,
/// the start): the far map is then built whole in that frame, as the tiles are (`Sim::stream_tiles`).
const FAR_JUMP: f32 = 30.0;

/// How far under the true ground the distant land lies, so loaded cells always cover it.
pub(crate) const FAR_SINK: f32 = 1.6;

/// The cells of a chunk: x0..x1 by z0..z1.
pub(super) type Rect = [i32; 4];

/// The map beyond the loaded cells, at low detail but from the same plan and rules: land in
/// its own textures with the roads between the blocks, buildings as boxes, woods and hedges.
#[derive(Default)]
pub(super) struct Far {
    /// The tile the map is centred on (or is being centred on, while `todo` is not empty).
    pub(super) tile: Option<(i32, i32)>,
    /// The chunks drawn, by their place on the chunk grid.
    pub(super) chunks: BTreeMap<(i32, i32), Chunk>,
    /// The chunks of the map round `tile` made but not drawn yet.
    pub(super) next: BTreeMap<(i32, i32), Chunk>,
    /// The chunks of the map round `tile` still to make.
    pub(super) todo: Vec<((i32, i32), Rect)>,
    /// The new map is to take the place of the old when `todo` is done.
    swap: bool,
    /// The skyline beyond the square (`town::skyline_cells`): its ground, and its buildings, rock
    /// and woods.
    pub(super) sky: [Option<H>; 2],
    /// Are the night's specks shown?
    pub(super) lit: bool,
    /// Each cell's stand-in and its low-detail ground (`far_ground`), made once when the cell
    /// comes into the square and kept while it is in it (PF2: a re-centring brings 192 new cells
    /// of 2,304, and the ground was most of the time it took).
    pub(super) cells: HashMap<(i32, i32), Kept>,
    /// Loaded cells changed since the chunks' trees were last checked.
    pub(super) stale: bool,
    /// How many times the distant map has been centred on a new tile (a harness and test count).
    pub(super) builds: u32,
    /// Chunks made (whole, or their trees again) so far: the frame-time overlay names a frame that
    /// made any (`app/perf.rs`).
    pub(super) made: u32,
    /// How far it reaches, cells each way from the middle of its tile, when the client asks for
    /// less than `FAR_R` (its quality preset: `App::set_far_reach`; 0 = `FAR_R`).
    pub(super) reach: i32,
    /// Where he was at the last frame.
    at: Option<(f32, f32)>,
    /// Frames the chunks still to make have waited for a frame with no cells built.
    waited: u32,
    /// EGGS HOOK: the woods' stand-ins are drawn in the clock trees' colours (`render/eggs.rs`
    /// sets it; the drawn chunks' trees are made again for it a few a frame).
    pub(super) soft: bool,
}

/// A chunk of the far map as drawn.
pub(super) struct Chunk {
    pub(super) rect: Rect,
    /// Ground and buildings; lit windows; trees and hedges; their lamps after dark.
    pub(super) nodes: [Option<H>; 4],
    /// Its cells that were loaded when its trees were made: theirs are left out, as the real cell
    /// shows its own.
    loaded: Vec<(i32, i32)>,
    /// EGGS HOOK: its trees were made in the clock trees' colours.
    pub(super) soft: bool,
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

/// The middle of the square round `tile` (a cell corner).
fn mid_of(tile: (i32, i32)) -> (i32, i32) {
    (tile.0 * FAR_TILE + FAR_TILE / 2, tile.1 * FAR_TILE + FAR_TILE / 2)
}

/// The chunks of the square reaching `far_r` cells round `mid` and the cells of each in it, in
/// grid order.
pub(super) fn chunks_round(mid: (i32, i32), far_r: i32) -> Vec<((i32, i32), Rect)> {
    let (lo, hi) = ((mid.0 - far_r, mid.1 - far_r), (mid.0 + far_r, mid.1 + far_r));
    let k = |c: i32| (c - FAR_CHUNK_AT).div_euclid(FAR_CHUNK);
    let mut v = vec![];
    for kz in k(lo.1)..=k(hi.1 - 1) {
        for kx in k(lo.0)..=k(hi.0 - 1) {
            let (x0, z0) = (kx * FAR_CHUNK + FAR_CHUNK_AT, kz * FAR_CHUNK + FAR_CHUNK_AT);
            v.push(((kx, kz), [x0.max(lo.0), z0.max(lo.1), (x0 + FAR_CHUNK).min(hi.0), (z0 + FAR_CHUNK).min(hi.1)]));
        }
    }
    v
}

fn cells_of(r: Rect) -> impl Iterator<Item = (i32, i32)> {
    (r[1]..r[3]).flat_map(move |cj| (r[0]..r[2]).map(move |ci| (ci, cj)))
}

fn area(r: Rect) -> usize {
    ((r[2] - r[0]) * (r[3] - r[1])) as usize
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

/// A node of one surface, or none for nothing.
fn geo_node(scene: &mut Scene, mut g: Geo, mat: Mat) -> Option<H> {
    g.uv_fix = None;
    (!g.is_empty()).then(|| mesh_node(scene, vec![(g.build(), mat)], false))
}

fn kept(cells: &mut HashMap<(i32, i32), Kept>, k: (i32, i32)) -> &Kept {
    cells.entry(k).or_insert_with(|| Kept::new(k.0, k.1))
}

impl Chunk {
    /// Makes the chunk of these cells, drawn (`Some(lamps on)`) or not yet (`None`).
    fn new(cells: &mut HashMap<(i32, i32), Kept>, scene: &mut Scene, mats: &Mats, sim: &Sim, rect: Rect, shown: Option<bool>, soft: bool) -> Chunk {
        let mut ground = Parts::default();
        let mut lit = Geo::default();
        for k in cells_of(rect) {
            let k = kept(cells, k);
            add_ground(&mut ground, &k.ground);
            // the buildings with the ground: the same palette as `mats.solid`
            extend(&mut ground.solid, &k.cell.hard);
            extend(&mut lit, &k.cell.lit);
        }
        ground.solid.uv_fix = None;
        let ground = (!ground.is_empty()).then(|| parts_node(scene, mats, ground, false));
        let lit = geo_node(scene, lit, mats.lamp);
        let mut c = Chunk { rect, nodes: [ground, lit, None, None], loaded: vec![], soft };
        c.trees(cells, scene, mats, sim_loaded(sim, rect), soft);
        c.show(scene, shown);
        c
    }

    /// (Re)makes the chunk's trees and hedges, but for those of the cells loaded (`loaded`).
    fn trees(&mut self, cells: &mut HashMap<(i32, i32), Kept>, scene: &mut Scene, mats: &Mats, loaded: Vec<(i32, i32)>, soft_hour: bool) {
        let (mut soft, mut lit_soft) = (Geo::default(), Geo::default());
        for k in cells_of(self.rect).filter(|k| !loaded.contains(k)) {
            let k = kept(cells, k);
            extend(&mut soft, &k.cell.soft);
            extend(&mut lit_soft, &k.cell.lit_soft);
        }
        if soft_hour {
            super::eggs::soften(&mut soft);
        }
        self.soft = soft_hour;
        for h in [self.nodes[2].take(), self.nodes[3].take()].into_iter().flatten() {
            scene.remove(h);
        }
        self.nodes[2] = geo_node(scene, soft, mats.solid);
        self.nodes[3] = geo_node(scene, lit_soft, mats.lamp);
        self.loaded = loaded;
    }

    /// Shows the chunk (with its lamps if they are on), or hides it.
    fn show(&self, scene: &mut Scene, shown: Option<bool>) {
        for (i, h) in self.nodes.iter().enumerate() {
            if let Some(h) = h {
                let lamp = i % 2 == 1;
                scene.node(*h).set_visibility(shown.is_some_and(|on| on || !lamp));
            }
        }
    }

    fn remove(self, scene: &mut Scene) {
        for h in self.nodes.into_iter().flatten() {
            scene.remove(h);
        }
    }
}

/// The loaded cells of a chunk.
fn sim_loaded(sim: &Sim, r: Rect) -> Vec<(i32, i32)> {
    cells_of(r).filter(|k| sim.world().cells.contains_key(k)).collect()
}

/// The far map's posing (`render::POSING`).
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Far, |r, cx| r.far.sync(cx.scene, &r.mats, cx.sim, cx.moved, cx.lamps_on))];

impl Far {
    /// How far the square reaches, cells each way from the middle of its tile.
    pub(super) fn far_r(&self) -> i32 {
        if self.reach > 0 { self.reach } else { FAR_R }
    }

    /// Asks for the square to reach `r` cells each way (at least past the cells that can be
    /// loaded, at most `FAR_R`): if that changes it, built again from the next frame, a few
    /// chunks a frame as for a re-centring.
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
        let (x, z) = (sim.posing().him.x, sim.posing().him.z);
        let jumped = self.at.is_none_or(|(ax, az)| (x - ax).hypot(z - az) > FAR_JUMP);
        self.at = Some((x, z));
        let tile = far_tile_for(self.tile, crate::grid::cell_of(x, z));
        let far_r = self.far_r();
        self.stale |= moved;
        // (none in a frame that loaded or dropped cells, unless the chunks have waited long: the
        // two in one frame were the far map's frames still over 50 ms)
        let mut budget = if jumped {
            usize::MAX
        } else if moved && self.waited < FAR_WAIT {
            self.waited += !self.todo.is_empty() as u32;
            0
        } else {
            FAR_BUDGET
        };
        if self.tile != Some(tile) {
            self.tile = Some(tile);
            self.builds += 1;
            let mid = mid_of(tile);
            let sky = crate::town::skyline_cells();
            self.cells.retain(|k, _| ((k.0 - mid.0).abs() <= far_r + FAR_TILE && (k.1 - mid.1).abs() <= far_r + FAR_TILE) || sky.contains(k));
            // what is new or cut differently in the new square is made; the rest is kept
            let want = chunks_round(mid, far_r);
            let has = |m: &BTreeMap<(i32, i32), Chunk>, k: &(i32, i32), r: &Rect| m.get(k).is_some_and(|c| c.rect == *r);
            for (k, c) in std::mem::take(&mut self.next) {
                if want.iter().any(|(w, r)| *w == k && c.rect == *r) {
                    self.next.insert(k, c);
                } else {
                    c.remove(scene);
                }
            }
            self.todo = want.into_iter().filter(|(k, r)| !has(&self.chunks, k, r) && !has(&self.next, k, r)).rev().collect();
            self.swap = true;
        }
        // trees and hedges only where the real cell is not there to show its own: the chunks
        // where cells were loaded or dropped have theirs made again, on the first frame with no
        // cell change (a row of cells loads over several frames)
        if self.stale && !moved {
            self.stale = false;
            for c in self.chunks.values_mut() {
                let loaded = sim_loaded(sim, c.rect);
                if loaded != c.loaded {
                    c.trees(&mut self.cells, scene, mats, loaded, self.soft);
                    c.show(scene, Some(lamps_on));
                    budget = budget.saturating_sub(area(c.rect));
                    self.made += 1;
                }
            }
        }
        // EGGS HOOK: the soft hour come or gone: the drawn chunks' woods in its colours or their
        // own again, a few chunks a frame (never the whole map in one)
        if !moved {
            let soft = self.soft;
            for c in self.chunks.values_mut().filter(|c| c.soft != soft).take(super::eggs::FAR_CHUNKS) {
                let loaded = c.loaded.clone();
                c.trees(&mut self.cells, scene, mats, loaded, soft);
                c.show(scene, Some(lamps_on));
                self.made += 1;
            }
        }
        // a few chunks a frame, out of sight (all of them after a jump)
        if budget > 0 {
            self.waited = 0;
        }
        while budget > 0 {
            let Some(&(k, rect)) = self.todo.last() else { break };
            // its new cells first, a few a frame
            for c in cells_of(rect).filter(|c| !self.cells.contains_key(c)).collect::<Vec<_>>() {
                if budget < FAR_NEW {
                    break;
                }
                self.cells.insert(c, Kept::new(c.0, c.1));
                budget -= FAR_NEW;
            }
            if budget == 0 || cells_of(rect).any(|c| !self.cells.contains_key(&c)) {
                break;
            }
            self.todo.pop();
            let c = Chunk::new(&mut self.cells, scene, mats, sim, rect, None, self.soft);
            budget = budget.saturating_sub(area(rect));
            self.made += 1;
            if let Some(old) = self.next.insert(k, c) {
                old.remove(scene);
            }
        }
        // the last made: the new map in place of the old, all in one frame
        if self.swap && self.todo.is_empty() {
            self.swap = false;
            let mid = mid_of(tile);
            for (k, c) in std::mem::take(&mut self.next) {
                c.show(scene, Some(lamps_on));
                if let Some(old) = self.chunks.insert(k, c) {
                    old.remove(scene);
                }
            }
            let want = chunks_round(mid, far_r);
            let gone: Vec<_> = self.chunks.keys().filter(|k| !want.iter().any(|(w, _)| w == *k)).copied().collect();
            for k in gone {
                self.chunks.remove(&k).expect("a chunk drawn").remove(scene);
            }
            self.skyline(scene, mats, mid, far_r);
            // its new chunks' trees were made for the cells loaded then
            self.stale = true;
        }
        if self.lit != lamps_on {
            self.lit = lamps_on;
            for c in self.chunks.values() {
                c.show(scene, Some(lamps_on));
            }
        }
    }

    /// The skyline beyond the square round `mid` (`town::skyline_cells`: The Quarry, 2.3 km off
    /// from the pier, and whatever else is listed there), a layer of its own: its ground and what
    /// stands on it, by day (it is too far off for its lamps to count).
    fn skyline(&mut self, scene: &mut Scene, mats: &Mats, mid: (i32, i32), far_r: i32) {
        let (mut sky_ground, mut sky_geo) = (Parts::default(), Geo::default());
        for &(ci, cj) in crate::town::skyline_cells() {
            if (ci - mid.0).abs() < far_r && (cj - mid.1).abs() < far_r {
                continue;
            }
            let k = kept(&mut self.cells, (ci, cj));
            add_ground(&mut sky_ground, &k.ground);
            extend(&mut sky_geo, &k.cell.hard);
            extend(&mut sky_geo, &k.cell.soft);
        }
        let nodes = [(!sky_ground.is_empty()).then(|| parts_node(scene, mats, sky_ground, false)), geo_node(scene, sky_geo, mats.solid)];
        for (slot, node) in self.sky.iter_mut().zip(nodes) {
            if let Some(old) = std::mem::replace(slot, node) {
                scene.remove(old);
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
        // = 5 from his) is within `FAR_NEAR`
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
            s.rig().him.x = x;
            s.rig().him.z = z;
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

    /// The bytes a client uploads for the nodes made since the last call (48 a vertex, 4 an index).
    fn uploaded(scene: &mut Scene) -> usize {
        let made = scene.take_changes().created;
        made.iter().filter_map(|h| scene.get(*h)).flat_map(|n| n.surfs.iter()).map(|(m, _)| m.v.len() * 48 + m.t.len() * 12).sum()
    }

    /// The square's chunks, as drawn: each chunk's rectangle and the sizes of its meshes.
    fn drawn(scene: &Scene, far: &Far) -> Vec<((i32, i32), Rect, Vec<(usize, usize)>)> {
        let size = |h: &Option<H>| h.and_then(|h| scene.get(h)).map(|n| n.surfs.iter().map(|(m, _)| (m.v.len(), m.t.len())).collect::<Vec<_>>()).unwrap_or_default();
        far.chunks.iter().map(|(k, c)| (*k, c.rect, c.nodes.iter().flat_map(|h| size(h)).collect())).collect()
    }

    /// The far map in chunks (PF7): driving at 120 km/h across far-tile lines, out of town and
    /// through the centre, no frame makes more than 8 MB of far map; the map drawn is the old
    /// square, whole and shown, until every chunk of the new is made, and then the new, the same
    /// as one made at once there. The chunks tile the square, cut by it where it is off the grid.
    #[test]
    fn the_far_map_is_built_a_few_chunks_a_frame_and_shown_whole() {
        for tile in [(0, 0), (1, 0), (0, 1), (-3, -5)] {
            let mid = mid_of(tile);
            for far_r in [FAR_R, 21, 16, FAR_NEAR + FAR_TILE] {
                let ch = chunks_round(mid, far_r);
                assert_eq!(ch.iter().map(|(_, r)| area(*r)).sum::<usize>(), (2 * far_r * 2 * far_r) as usize);
                assert!(ch.iter().all(|(_, r)| r[0] >= mid.0 - far_r && r[2] <= mid.0 + far_r && r[1] >= mid.1 - far_r && r[3] <= mid.1 + far_r && r[0] < r[2] && r[1] < r[3]));
            }
        }
        let mut scene = Scene::new();
        let mut r = Render::new(&mut scene);
        let mut s = Sim::new(27);
        // Whinney Lane up Garth Road and on along the High Street to the east: 33 m/s at 60 fps
        let route = [(-74.0f32, 300.0f32), (-74.0, -560.0), (400.0, -560.0)];
        let (mut worst, mut frames_building, mut recentred) = (0usize, 0, 0);
        s.rig().him.x = route[0].0;
        s.rig().him.z = route[0].1;
        r.far.sync(&mut scene, &r.mats, &s, false, false);
        // the start: the whole square at once
        assert!(r.far.todo.is_empty() && r.far.next.is_empty() && r.far.chunks.len() >= 36);
        uploaded(&mut scene);
        let mut before = drawn(&scene, &r.far);
        for leg in route.windows(2) {
            let (a, b) = (leg[0], leg[1]);
            let n = ((b.0 - a.0).hypot(b.1 - a.1) / (33.3 / 60.0)) as usize;
            for i in 1..=n {
                let t = i as f32 / n as f32;
                s.rig().him.x = a.0 + (b.0 - a.0) * t;
                s.rig().him.z = a.1 + (b.1 - a.1) * t;
                let builds = r.far.builds;
                r.far.sync(&mut scene, &r.mats, &s, false, false);
                worst = worst.max(uploaded(&mut scene));
                recentred += (r.far.builds != builds) as usize;
                let now = drawn(&scene, &r.far);
                if !r.far.todo.is_empty() || !r.far.next.is_empty() {
                    frames_building += 1;
                    // the old square is still drawn, whole, and nothing of the new shows
                    assert!(now == before, "the old map changed before the new was ready");
                    for c in r.far.next.values() {
                        assert!(c.nodes.iter().flatten().all(|h| !scene.get(*h).unwrap().visible), "a chunk shown before the rest");
                    }
                }
                before = now;
            }
        }
        assert!(recentred >= 3, "the drive crosses far tiles ({recentred} times)");
        assert!(frames_building >= 2 * recentred, "each re-centring took a few frames ({frames_building} frames for {recentred})");
        assert!(worst <= 8 << 20, "a frame made {:.1} MB of far map", worst as f64 / 1048576.0);
        // what was built a chunk at a time is what is built at once, standing in the middle of
        // the same tile
        let tile = r.far.tile.unwrap();
        let mid = mid_of(tile);
        // (the cell just past the middle's corner)
        s.rig().him.x = mid.0 as f32 * crate::grid::CELL - 240.0 + 1.0;
        s.rig().him.z = mid.1 as f32 * crate::grid::CELL - 240.0 + 1.0;
        assert_eq!(crate::grid::cell_of(s.him().x, s.him().z), mid);
        let mut whole_scene = Scene::new();
        let mut whole = Render::new(&mut whole_scene);
        whole.far.sync(&mut whole_scene, &whole.mats, &s, false, false);
        assert_eq!(whole.far.tile, Some(tile));
        assert!(drawn(&whole_scene, &whole.far) == drawn(&scene, &r.far), "the far map made in chunks differs from the one made at once");
        // shown, but for the lamps by day (a chunk all out at sea may have nothing)
        for c in r.far.chunks.values() {
            assert!([c.nodes[0], c.nodes[2]].into_iter().flatten().all(|h| scene.get(h).unwrap().visible) && [c.nodes[1], c.nodes[3]].into_iter().flatten().all(|h| !scene.get(h).unwrap().visible));
        }
        // (east of the town the square is out at sea: those chunks have nothing)
        let grounds = r.far.chunks.values().filter(|c| c.nodes[0].is_some()).count();
        assert!(grounds >= 20, "{grounds} of {} chunks have ground", r.far.chunks.len());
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
