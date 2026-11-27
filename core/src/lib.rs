//! Chore-A-Gry, everything that is not drawing: the simulation, the world and town generators,
//! procedural textures and meshes as plain data, the description of what must be drawn
//! (`gfx::Scene`, posed by `render`), and the application shell both clients run (`app::App`).
//! No engine types: vectors are `nalgebra`.
pub mod animals;
pub mod app;
mod beasts;
pub mod boxing;
pub mod bus;
pub mod coats;
pub mod crowd;
pub mod docks;
pub mod driven;
mod feature;
pub mod face;
pub mod fight;
pub mod gang;
/// A pub's beer garden and the match on its outdoor screen.
mod garden;
pub mod gesture;
pub mod fx;
pub mod gfx;
pub mod grid;
pub mod jobs;
pub mod look;
pub mod js;
mod json;
pub mod math;
pub mod meshgen;
pub mod models;
pub mod plan;
pub mod prejudice;
mod radio;
/// The busker's tune, heard near him in the market place.
mod busker;
mod clocks;
pub mod ragdoll;
pub mod record;
pub mod render;
pub mod roads;
pub mod signfont;
pub mod sim;
pub mod signals;
pub mod stealth;
pub mod story;
pub mod strays;
pub mod sun;
pub mod tex;
mod terrain;
pub mod weather;
pub mod town;
pub mod world;

pub use nalgebra;
