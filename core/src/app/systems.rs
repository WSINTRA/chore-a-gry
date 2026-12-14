//! The systems the simulation is made with (`Sim::with`): the declared order of play. The
//! simulation runs what it is handed and names none of them (`sim/systems.rs`); the list is
//! the shell's, as the list of features is (`app/features.rs`).
//!
//! A system of the step is a `(sim::Phase, fn(&mut Sim, &Input, dt))` in a `STEPS` list in
//! its own file (`gang.rs`: `(Phase::Features, |s, _, dt| with(s, |g, s| g.update(s, dt)))`), and a prompt
//! for the use key a `fn(&mut Sim) -> Option<&'static str>` in a `PROMPTS` list; a new feature
//! adds its lists to `STEPS` or `PROMPTS` below, at the end, and does not edit `Sim::step`.
//! Phases run in order and, within one, the systems in the order of these lists.
use crate::sim::{Handed, Hear, Kept, Keys, Lost, Phase, Prompt, Reply, Sim, Solid, Step, Stood, Systems, Use};

/// The whole game's systems.
pub(crate) static ALL: Systems = Systems { steps: STEPS, prompts: PROMPTS, uses: USES, hears: HEARS, cue, weigh: crate::prejudice::weigh, kept: KEPT, stood: STOOD, solid: SOLID, hunt: crate::gang::hunt, fight: &crate::fight::Hands, keys: KEYS, sought: crate::jobs::sought, lost: LOST };

/// The systems of the simulation's step (`Sim::step`), each file's own list, in registration
/// order. The step runs the phases in order (`sim::Phase::ALL`) and, within a phase, the systems
/// in this order: these lists one after another, each from its first entry. The told golden
/// (`app/tests.rs`) pins it: do not reorder; add a new list at the end and give its systems the
/// phase they belong to (a new phase in `sim::Phase` only where the order needs one).
const STEPS: &[&[(Phase, Step)]] = &[
    crate::sim::STEPS,
    crate::fight::STEPS,
    crate::gang::STEPS,
    crate::prejudice::STEPS,
    crate::driven::STEPS,
    crate::stealth::STEPS,
    crate::sim::carry::STEPS,
    crate::animals::STEPS,
    crate::jobs::STEPS,
    crate::scramblers::STEPS,
    crate::ride::STEPS,
    crate::strays::STEPS,
    crate::sim::horsebox::STEPS,
    crate::cob::STEPS,
    crate::trotting::STEPS,
    // (after the match's: his trap's held pace is handed on to the trap beside him)
    crate::trotshow::STEPS,
    crate::sim::scooter::STEPS,
    // the officers up to him fight with their truncheons (the rule `arms`)
    crate::truncheons::STEPS,
    // the stinger thrown across the road ahead of his car in a chase
    crate::stinger::STEPS,
];

/// The features' prompts for the use key (`Sim::prompt`), each file's own list: the first that
/// has one wins, over the vehicle's. A new list goes at the end, unless its prompt must win
/// over another's (say so beside it).
const PROMPTS: &[&[Prompt]] = &[
    // a fight to be had, before a door he could go in at
    crate::fight::PROMPTS,
    // a shop door
    crate::prejudice::PROMPTS,
    // the warehouse's doors and things
    crate::stealth::PROMPTS,
    // an old lad on his mobility scooter, to be tipped off it
    crate::sim::scooter::PROMPTS,
];

/// Who may take the use key when he presses it on foot, out of any vehicle (`sim::Use`),
/// each file's own list: the first that takes it has it, and only if none does is a vehicle
/// looked for. A new list goes at the end, unless it must have the key before another (say
/// so beside it).
const USES: &[&[Use]] = &[
    // a fair fight to be had at a venue
    crate::fight::USES,
    // a shop door
    crate::prejudice::USES,
    // the warehouse's doors and things
    crate::stealth::USES,
];

/// Whose each cue the simulation hands on is (`sim::Handed`, `Systems::cue`): a group to
/// its feature, which does it and answers. A new group is a line here.
fn cue(s: &mut Sim, c: Handed) -> Reply {
    match c {
        Handed::Job(c) => crate::jobs::cue(s, c),
        Handed::Horse(c) => crate::animals::cue(s, c),
        Handed::Fight(c) => crate::fight::cue(s, c),
        Handed::Gang(c) => crate::gang::cue(s, c),
        Handed::Driver(c) => crate::driven::cue(s, c),
        Handed::Strays { pts, r, all } => crate::strays::cue(s, pts, r, all),
    }
}

/// Who is told what happens in the middle of a step (`sim::Event`, `Sim::tell`): each, at
/// once, in this order. A new one goes at the end.
const HEARS: &[Hear] = &[
    crate::ride::hear,
    crate::scramblers::hear,
    crate::record::hear,
    crate::gang::hear,
    crate::prejudice::hear,
    crate::strays::hear,
    crate::stealth::hear,
    crate::fight::hear,
    // (before the animals: a tile's noticeboard takes its ids before the tile's horses and
    // sheep, as it always has; and after the record, which counts an arrest before the job
    // he was on is lost)
    crate::jobs::hear,
    crate::animals::hear,
    // the run of pub fights won (the arcade egg)
    crate::eggs::arcade::hear,
    // the bangers' knocks (the derby on The Green)
    crate::derby::hear,
    // the old lads come off their scooters
    crate::scooters::hear,
];

/// Who has a say in his keys before he is stepped (`sim::Keys`): each, in this order, is
/// handed the keys as the one before left them. A new one goes at the end.
const KEYS: &[Keys] = &[
    // a board's list has the number keys
    crate::jobs::keys,
    // the harness and the tests let him fight by himself
    crate::fight::keys,
    // and drive a trotting match by himself
    crate::trotting::keys,
];

/// Who else stands about beside the simulation's people and vehicles (`sim::Stood`): what
/// the traffic waits for and what is watched for coming and going in view. A new one goes at
/// the end.
const STOOD: &[Stood] = &[crate::animals::HORSES, crate::animals::SHEEP, crate::strays::STOOD];

/// What else is solid to him beside the map's own and the vehicles (`sim::Solid`). A new
/// one goes at the end.
const SOLID: &[Solid] = &[crate::stealth::doors];

/// What the features save with the game (`sim::Kept`, `Sim::extra_save`): each its own
/// `key=value`, in this order in the line (the order the save has always had: not sorted,
/// though a save is read by key). A new one goes at the end.
const KEPT: &[Kept] = &[
    crate::gang::KEPT,
    crate::fight::KEPT_WON,
    crate::fight::KEPT_LOST,
    crate::prejudice::KEPT,
    crate::fight::KEPT_KEYS,
    crate::fight::KEPT_GAP,
    crate::record::KEPT,
    crate::clocks::KEPT,
    crate::cob::KEPT,
    crate::firsts::KEPT,
    crate::firsts::KEPT_IN,
    crate::proficiency::KEPT,
];

/// What else he loses when he goes down or is nicked, said in the message (`sim::Lost`,
/// `Sim::end_run`): each in this order. A new one goes at the end.
const LOST: &[Lost] = &[crate::jobs::lost];
