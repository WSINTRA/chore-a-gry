//! Cues: what a director outside the simulation asks of it (docs/MAINTENANCE_REVIEW.md, M26b).
//!
//! The story (`story::Director`) stages its scenes in the town the simulation runs: it puts
//! its people out, walks them to their marks, sits him on a trap, calls a job, stands the
//! police down. It does none of that by writing the simulation's fields or calling its
//! methods. It is handed the simulation as `Cued`: everything can be read through it (it is a
//! `&Sim`), and the one way to change anything is `Cued::cue`, with a `Cue` that says what is
//! wanted in the story's terms (a person on a point, a vehicle brought, a road kept clear).
//! How that is done, which fields of which records it takes, is here and nowhere else.
//!
//! When: a cue is applied as it is given, in the order given, at the director's turn in the
//! frame, which is after the step (`App::frame`: `Sim::step`, then `Director::update`). It is
//! not kept for the next step: the director reads back what it has staged in the same turn
//! (the id of whom it put out, where he stands now, what the camera can see), and the scene
//! is posed and the snapshot written before the next step runs.
//!
//! The simulation owns the type, so that it does not depend on the story; a cue names only
//! what the simulation already has (`Fx`, `CarKind`, `HKind`, a look, a job's kind).
use super::*;

impl Sim {
    /// Asks this of the simulation, now. The reply is what the cue says it is (most have none).
    pub fn cue(&mut self, c: Cue) -> Reply {
        apply(self, c)
    }
}

/// What may be asked.
pub enum Cue {
    // ---- what he is shown and told
    /// Something to see or hear: a toast, a sound, flames, smoke (`Fx`).
    Show(Fx),
    /// The line for the use key this frame.
    Prompt(&'static str),
    /// The story's own state has moved (a flag, a word, a scene done, the day): what is
    /// offered him is worked out again.
    StoryMoved,
}

/// What a cue answers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reply {
    /// Nothing to say.
    Done,
}

fn apply(s: &mut Sim, c: Cue) -> Reply {
    match c {
        Cue::Show(fx) => s.fx.push(fx),
        Cue::Prompt(text) => s.prompt = text,
        Cue::StoryMoved => s.jobs.dirty = true,
    }
    Reply::Done
}
