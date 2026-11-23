//! Chore-A-Gry, everything that is not drawing: the simulation, the world and town generators,
//! procedural textures and meshes as plain data, the description of what must be drawn
//! (`gfx::Scene`, posed by `render`), and the application shell both clients run (`app::App`).
//! No engine types: vectors are `nalgebra` (the same version Fyrox re-exports).
pub mod animals;
pub mod app;
mod beasts;
pub mod boxing;
pub mod bus;
pub mod crowd;
pub mod docks;
pub mod driven;
pub mod face;
pub mod fight;
pub mod gang;
pub mod gesture;
pub mod fx;
pub mod gfx;
pub mod grid;
pub mod jobs;
pub mod js;
pub mod math;
pub mod meshgen;
pub mod models;
pub mod plan;
pub mod prejudice;
pub mod ragdoll;
pub mod render;
pub mod roads;
pub mod sim;
pub mod stealth;
pub mod story;
pub mod sun;
pub mod tex;
pub mod town;
pub mod world;

pub use nalgebra;
