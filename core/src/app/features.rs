//! The features the shell holds: every one, in the order it asks them. A new feature is one
//! line here, at the end. (Apart from `feature.rs`, which every feature uses and whose step
//! lists the simulation reads: a list that names every feature there would tie each of them,
//! and the story, into one cycle of modules with the simulation: tools/maint/knot.py.)
use crate::feature::Features;

/// Every feature, in the order the shell asks them.
///
/// The order matters: the shell runs them one after another in this order (`start`, each
/// frame's `frame` and `after_story`, the HUD's panels, the snapshot's fields), so a later one
/// sees what an earlier one did, and the told golden (`app/tests.rs`) pins it. Do not sort or
/// reorder; add a new feature at the end unless it must come before another, and say why
/// beside it.
pub(crate) fn all() -> Features {
    vec![
        Box::new(crate::radio::Radio),
        Box::new(crate::busker::Busker),
        Box::new(crate::garden::Garden::default()),
        Box::new(crate::jobs::Work),
        Box::new(crate::fight::Fists),
        Box::new(crate::gang::Mallone),
        Box::new(crate::prejudice::Prej),
        Box::new(crate::record::Record),
        Box::new(crate::stealth::Warehouse),
        Box::new(crate::moveset::Moveset::default()),
        Box::new(crate::carrying::Carrying::default()),
        Box::new(crate::story::Scenes),
        Box::new(crate::strays::StrayDogs),
        Box::new(crate::clocks::Clocks),
        Box::new(crate::signals::Lights),
        Box::new(crate::scramblers::Scramblers),
        // three more secrets (`eggs.rs`): their state is the feature's own
        Box::new(crate::eggs::Eggs::default()),
        // the farms' vehicles (`farmyard.rs`): their state is the feature's own
        Box::new(crate::farmyard::Farmyard::default()),
        // the building site's dumpers (`plant.rs`): their state is the feature's own
        Box::new(crate::plant::Plant::default()),
        // the building site's people (`site.rs`): their state is the feature's own
        Box::new(crate::site::Site::default()),
        // a journey made before, not driven again (`ride_on.rs`): its state is the feature's own
        Box::new(crate::ride_on::RideOn::default()),
        // keeping the cob (`cob.rs`): its state is kept with the world, its shell side here
        Box::new(crate::cob::Cob::default()),
        // trotting matches (`trotting.rs`): its state is kept with the world, its shell side here
        Box::new(crate::trotting::Trot),
        // a control told the first time it is needed (`firsts.rs`): its state kept with the world
        Box::new(crate::firsts::Teach),
        // a scene's long walk skipped by holding Space (`onhome.rs`)
        Box::new(crate::onhome::OnHome::default()),
        // the cattle grid's rattle and the cob that will not cross it (`cattle_grid.rs`): its
        // state is the feature's own
        Box::new(crate::cattle_grid::CattleGrid::default()),
        // the harness's show of a match's animations without a match (`trotshow.rs`)
        Box::new(crate::trotshow::Show),
        // seven vans on The Green: a demolition derby (`derby.rs`): its state is the feature's own
        Box::new(crate::derby::Derby::default()),
        // old lads on mobility scooters on the pavements (`scooters.rs`; the simulation's own
        // part is `sim/scooter.rs`): its count kept with the world
        Box::new(crate::scooters::Scooters),
        // the Pavement Proficiency: a cone course for the scooter, off unless asked for
        // (`proficiency.rs`): its state is the feature's own
        Box::new(crate::proficiency::Proficiency::default()),
        // the scooter races' routes, opened by the Pavement Proficiency (`races.rs`; the routes
        // themselves are the map's, `courses.rs`): its state is the feature's own
        Box::new(crate::races::Races::default()),
        // the stinger thrown across the road ahead of his car in a chase (`stinger.rs`): its state
        // kept with the world, its shell side here
        Box::new(crate::stinger::Stingers),
        // the police armed by the heat (`truncheons.rs`): its snapshot fields
        Box::new(crate::truncheons::Arms),
        // (the dev menu's switches, `dev.rs`, come after all of these: `App::new` adds them)
    ]
}
