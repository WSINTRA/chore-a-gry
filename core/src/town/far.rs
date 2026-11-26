//! The map seen from a long way off: for any cell, a cheap stand-in for what `gen_cell` will
//! build there, worked out from the same plan and rules without building the cell. Buildings
//! are plain boxes with a roof colour, a little smaller than the real thing so that they are
//! hidden inside it once the real cell is loaded; trees, woods and hedges are low blobs and
//! strips that the renderer leaves out wherever the real cell is drawn (`render.rs`,
//! `far_terrain`).
use super::*;
use crate::meshgen::Geo;

#[derive(Default)]
pub struct FarCell {
    /// Buildings and structures (palette colours). Safe to draw under the real cell.
    pub(crate) hard: Geo,
    /// Trees, woods, hedges and walls, and the low landmarks (whose boxes cannot be made to sit
    /// inside the real buildings). Only for cells that are not loaded.
    pub(crate) soft: Geo,
    /// What is lit after dark, as specks in palette colours drawn with the street lamps'
    /// material and shown only after dark: windows on the fronts of the houses' boxes and the
    /// warning lights on the stacks (safe to draw over the real cell: a window is inside the
    /// real house)...
    pub(crate) lit: Geo,
    /// ... and the street lamps and the illuminations along the Front (only where the real cell,
    /// which has its own, is not loaded).
    pub(crate) lit_soft: Geo,
    /// What the middle of the block is covered with (a tiling texture id).
    pub(crate) inner: usize,
    /// What lies between the block and the carriageway.
    pub verge: usize,
}

pub(super) fn col(g: &mut Geo, hex: u32) -> &mut Geo {
    g.uv_fix = Some(pal_uv(hex));
    g
}

/// A tree as a blob on the ground: broadleaf (a flattened ball) or, `pine`, a cone.
pub(super) fn blob(g: &mut Geo, x: f32, z: f32, h: f32, pine: bool, shade: u32) {
    let y = ground_y(x, z);
    let hex = if pine { [0x24402a, 0x1f3826, 0x2a4630][shade as usize % 3] } else { [0x35542b, 0x2f4a26, 0x3d5c2e, 0x2a4322][shade as usize % 4] };
    if pine {
        col(g, hex).prism(&tr(x, y + h * 0.18, z), h * 0.26, 0.05, h * 0.82, 6, false);
    } else {
        g.ball(v3(x, y + h * 0.62, z), v3(h * 0.42, h * 0.4, h * 0.42), 6, 4, pal_uv(hex));
    }
}

/// Kinds of named place that stand on the skyline: the tile each stands in is drawn by the
/// distant map from anywhere, beyond the far map's square (`skyline_cells`). Besides the hills,
/// Beck Lane Ground, whose stands and floodlit roofs are seen from across the town; a tall
/// landmark (the power station's cooling towers, the mast on Raven Howe) is one line here, its
/// stand-in being `graph::place_far`'s as ever.
pub(crate) const SKYLINE_KINDS: &[&str] = &["football"];

/// The skyline: the tiles the distant map draws wherever the camera is (`render::far`, its own
/// layer of nodes beside the square of tiles round the camera, so that the client culls it as a
/// whole when it is out of view): every tile a `hill` covers, and the tiles of the named places
/// of `SKYLINE_KINDS`. Their stand-ins are the ordinary far tiles (`far_cell`), which lie inside
/// or under the real things, so nothing pops or shows through when the real tiles load. Not the
/// camera's far plane: on WebGPU that only ever bounded the culling frustum, which Bevy tests
/// without its far plane, and the projection has none (`webgpu/src/sky.rs`).
pub fn skyline_cells() -> &'static Vec<(i32, i32)> {
    static C: std::sync::OnceLock<Vec<(i32, i32)>> = std::sync::OnceLock::new();
    C.get_or_init(|| skyline_of(crate::roads::net(), SKYLINE_KINDS))
}

/// The skyline of a network with these kinds of place on it (`skyline_cells`).
pub(crate) fn skyline_of(n: &crate::roads::Net, kinds: &[&str]) -> Vec<(i32, i32)> {
    let mut v = super::quarry::hill_cells(n);
    for pl in n.layout.places.iter().filter(|p| kinds.contains(&p.kind.as_str())) {
        // (a site reaches `half` either way from its point, and may lie across tiles)
        let r = pl.half.max(1.0);
        let (c0, c1) = (crate::grid::cell_of(pl.x - r, pl.z - r), crate::grid::cell_of(pl.x + r, pl.z + r));
        for cj in c0.1..=c1.1 {
            for ci in c0.0..=c1.0 {
                if !v.contains(&(ci, cj)) {
                    v.push((ci, cj));
                }
            }
        }
    }
    v
}

/// The stand-in for a cell. Cheap: a few height samples and a handful of boxes.
pub fn far_cell(ci: i32, cj: i32) -> FarCell {
    super::graph::far_tile(ci, cj)
}
