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
    pub fn cue(&mut self, c: Cue<'_>) -> Reply {
        apply(self, c)
    }
}

/// What may be asked.
pub enum Cue<'a> {
    // ---- what he is shown and told
    /// Something to see or hear: a toast, a sound, flames, smoke (`Fx`).
    Show(Fx),
    /// The line for the use key this frame.
    Prompt(&'static str),
    /// The story's own state has moved (a flag, a word, a scene done, the day): what is
    /// offered him is worked out again.
    StoryMoved,

    // ---- his purse and his work
    /// Cash paid him (taken, if less than nothing).
    Pay(i64),
    /// His name with those who give work, up or down (never below nothing).
    Rep(i32),
    /// Both set outright: a scene jumped to has him with what playing up to it pays.
    Purse { cash: i64, rep: i32 },
    /// A job called, dropped or forgotten (`JobCue`).
    Job(JobCue<'a>),

    // ---- the town about a scene
    /// What the scene asks of the town round it: the police, the roads, the kerbs (`TownCue`).
    Town(TownCue<'a>),
    /// The horses on the greens (`HorseCue`).
    Horse(HorseCue<'a>),
}

/// What a scene asks of the town round it.
pub enum TownCue<'a> {
    /// The town's answer to him while a scene runs: the police and Mallone's lookouts stood
    /// down, him shielded (no hurt, no arrest, no hospital), and where he is put back if he
    /// goes down. All off: the town as ever. (`Asked`, the first three.)
    Hold { stand_down: bool, shield: bool, retry: Option<(f32, f32, f32)> },
    /// Where the scene's people, he and its camera are (x, z, radius): the loose horses keep
    /// out. All of them, each frame.
    KeepClear(Vec<(f32, f32, f32)>),
    /// The stretches of road the scene keeps clear (x, z, radius, traps only): no traffic or
    /// passers-by are sent through them. All of them: none opens every road again.
    Shut(Vec<(f32, f32, f32, bool)>),
    /// These as well (a cut scene's set).
    ShutToo(Vec<(f32, f32, f32, bool)>),
    /// The last so many shut are open again (the cut scene is over).
    Reopen(usize),
    /// The marks no car is left at the kerb on while the scene runs. None: any again.
    Kerbs(Vec<(f32, f32)>),
    /// The stray dogs go from the roads kept clear and from round these points: out of sight,
    /// or (`all`) at once.
    Strays { pts: &'a [(f32, f32)], r: f32, all: bool },
}

/// What is asked of the horses (`animals.rs`).
pub enum HorseCue<'a> {
    /// The cob and Maureen's mare are away from their tethers on The Green, or back.
    Away { cob: bool, mare: bool },
    /// The cob is put where the story has him, at once (the picture has changed).
    Settle,
    /// One of the scene's horses is led to a point. Replies whether there was one to lead.
    Lead { horse: &'a str, to: (f32, f32) },
    /// A bale has been put down here: a tethered horse by it goes to it and eats.
    Feed(f32, f32),
}

/// What is asked about the jobs (`jobs.rs`).
pub enum JobCue<'a> {
    /// One of the town's own begun, from its seed.
    Start(crate::jobs::JobKind, u32),
    /// The scene's own: be at a point (within `r`, on foot or driving, in `car` if it names
    /// one, for `dwell` seconds), under the scene's title with the stage's line.
    Story { title: &'a str, text: &'a str, at: (f32, f32), r: f32, mode: crate::jobs::Mode, car: Option<u32>, dwell: f32 },
    /// The one in hand is dropped.
    Cancel,
    /// How the last one ended is forgotten (a stage about to wait on another).
    Forget,
    /// He is put where the one in hand wants him next (the harness's `story goto`).
    Goto,
    /// What a finished one left standing about goes now, seen or not.
    Clear,
}

/// What a cue answers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reply {
    /// Nothing to say.
    Done,
    /// Whether it could be done.
    Yes(bool),
}

impl Reply {
    /// It was done (a cue that says it may not be).
    pub fn yes(self) -> bool {
        self == Reply::Yes(true)
    }
}

fn apply(s: &mut Sim, c: Cue) -> Reply {
    match c {
        Cue::Show(fx) => s.fx.push(fx),
        Cue::Prompt(text) => s.prompt = text,
        Cue::StoryMoved => s.jobs.dirty = true,
        Cue::Pay(n) => s.player.cash += n,
        Cue::Rep(n) => s.jobs.rep = (s.jobs.rep + n).max(0),
        Cue::Purse { cash, rep } => {
            s.player.cash = cash;
            s.jobs.rep = rep;
        }
        Cue::Job(j) => job(s, j),
        Cue::Town(t) => town(s, t),
        Cue::Horse(h) => return horse(s, h),
    }
    Reply::Done
}

fn town(s: &mut Sim, c: TownCue) {
    match c {
        TownCue::Hold { stand_down, shield, retry } => (s.story.stand_down, s.story.shield, s.story.retry) = (stand_down, shield, retry),
        TownCue::KeepClear(spots) => s.keep_clear = spots,
        TownCue::Shut(roads) => s.closed = roads,
        TownCue::ShutToo(roads) => s.closed.extend(roads),
        TownCue::Reopen(n) => {
            let keep = s.closed.len().saturating_sub(n);
            s.closed.truncate(keep);
        }
        TownCue::Kerbs(marks) => s.keep_marks_clear(marks),
        TownCue::Strays { pts, r, all } => s.strays_clear(pts, r, all),
    }
}

fn horse(s: &mut Sim, c: HorseCue) -> Reply {
    match c {
        HorseCue::Away { cob, mare } => (s.jobs.cob_away, s.jobs.mare_away) = (cob, mare),
        HorseCue::Settle => s.settle_cob(),
        HorseCue::Lead { horse, to } => return Reply::Yes(s.lead_horse(horse, to.0, to.1)),
        HorseCue::Feed(x, z) => s.feed_horses(x, z),
    }
    Reply::Done
}

fn job(s: &mut Sim, c: JobCue) {
    match c {
        JobCue::Start(kind, seed) => {
            s.job_start(kind, seed, None);
        }
        JobCue::Story { title, text, at, r, mode, car, dwell } => s.job_story(title, text, at.0, at.1, r, mode, car, dwell),
        JobCue::Cancel => s.job_cancel(),
        JobCue::Forget => s.jobs.last.clear(),
        JobCue::Goto => s.job_goto(),
        JobCue::Clear => s.job_leave_now(),
    }
}
