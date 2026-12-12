//! Chore-A-Gry's map, below the simulation: the plan of the land (`plan`, `terrain`), the road
//! network (`roads`), the world's cells (`world`) and the town built tile by tile on them
//! (`town`), the procedural textures (`tex`) and meshes (`meshgen`, `models`) as plain data, and
//! the description of what must be drawn (`gfx::Scene`). Nothing here knows the simulation:
//! `chore_core` uses it and re-exports its modules at the same paths (but `plan` and `signfont`).
//! No engine types: vectors are `nalgebra`.
pub mod coats;
pub mod courses;
pub mod docks;
pub mod footing;
pub mod gfx;
pub mod grid;
pub mod look;
pub mod math;
pub mod meshgen;
pub mod models;
pub mod plan;
pub mod roads;
pub mod signfont;
pub mod sun;
mod terrain;
pub mod tex;
pub mod town;
pub mod world;

pub use nalgebra;
