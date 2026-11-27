//! The 80 m grid the map is cut into: cells are loaded, built and dropped whole, and the old
//! street lattice ran along its lines. A leaf: it depends on nothing else in the crate.

/// The side of a cell, in metres.
pub const CELL: f32 = 80.0;

/// The x of the `i`th line of the grid.
pub fn road_x(i: i32) -> f32 {
    -240.0 + CELL * i as f32
}
/// The z of the `j`th line of the grid.
pub fn road_z(j: i32) -> f32 {
    -240.0 + CELL * j as f32
}
/// The cell a point is in.
pub fn cell_of(x: f32, z: f32) -> (i32, i32) {
    (((x + 240.0) / CELL).floor() as i32, ((z + 240.0) / CELL).floor() as i32)
}

/// The middle of block (`bi`, `bj`) of the old lattice, which the plan and the districts are
/// still counted in.
pub(crate) fn block_center(bi: i32, bj: i32) -> (f32, f32) {
    (-200.0 + CELL * bi as f32, -200.0 + CELL * bj as f32)
}
