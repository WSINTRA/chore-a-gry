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

/// The stand-in for a cell. Cheap: a few height samples and a handful of boxes.
pub fn far_cell(ci: i32, cj: i32) -> FarCell {
    super::graph::far_tile(ci, cj)
}
