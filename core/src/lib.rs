//! Chore-A-Gry, everything that is not drawing: the simulation, its features and the story, the
//! posing of the scene (`render`), and the application shell the client runs (`app::App`), over
//! the map crate `chore_map` (the plan, roads, world and town generators, procedural textures and
//! meshes as plain data, and the description of what must be drawn, `gfx::Scene`).
//! No engine types: vectors are `nalgebra`.
//!
//! The modules are in alphabetical order (the order of `mod` lines means nothing): a new one
//! goes in its place in the alphabet, not at the end.
pub mod act;
pub mod animals;
pub mod app;
mod beasts;
pub mod boxing;
/// The busker's tune, heard near him in the market place.
mod busker;
mod carrying;
/// The cattle grid: its rattle, and the cob that will not cross it.
mod cattle_grid;
mod clocks;
mod cob;
/// Switches to compare a change to how something moves with how it moved before (`rule`).
mod compare;
/// The time of day moving on by itself (`App::day`).
pub mod daytime;
mod derby;
mod dev;
pub mod driven;
mod eggs;
pub mod face;
mod farmyard;
mod feature;
pub mod fight;
// the first time a control is needed, it is told (first-ten.md FT1)
mod firsts;
pub mod fx;
pub mod gang;
/// A pub's beer garden and the match on its outdoor screen.
mod garden;
pub mod gesture;
pub mod jobs;
pub mod js;
mod json;
/// The match on the pubs' outdoor screens: worked out from the time, under the simulation.
mod matchday;
mod moveset;
// a scene's long walk skipped behind a dip (first-ten.md FT5)
mod onhome;
mod plant;
mod puppets;
pub mod prejudice;
mod proficiency;
mod radio;
/// The scooter races' routes opened, one shown, and the harness's bot that rides it.
mod races;
pub mod ragdoll;
pub mod record;
pub mod render;
pub mod ride;
mod ride_on;
/// The mobility scooters: old lads riding them on the pavements, one tipped off and taken.
mod scooters;
/// The scramblers: motocross bikes left about, and the lads riding them on the estates' recs.
pub mod scramblers;
pub mod signals;
pub mod sim;
/// The building site's people and its hours: workmen, the sales negotiator, the night watchman.
mod site;
pub mod stealth;
/// The stinger: thrown across the road ahead of his car in a chase, its tyres let down.
mod stinger;
pub mod story;
pub mod strays;
/// The harness's show of a trotting match's animations without a match.
mod trotshow;
mod trotting;
/// The police armed by the heat: truncheons to four stars, guns only at five.
mod truncheons;
/// His varder on The Green: its steps, doors and windows (going to bed, getting up).
pub mod varder;
pub mod weather;

/// The map crate's modules, at the paths they had before the split (`crate::town::...` here,
/// `chore_core::tex::...` in the client).
pub use chore_map::{coats, courses, docks, footing, gfx, grid, look, math, meshgen, models, roads, sun, tex, town, world};

pub use nalgebra;
