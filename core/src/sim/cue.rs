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

/// The simulation as a director has it: read as `&Sim`, changed only by `cue`.
pub struct Cued<'a> {
    sim: &'a mut Sim,
}

impl std::ops::Deref for Cued<'_> {
    type Target = Sim;
    fn deref(&self) -> &Sim {
        self.sim
    }
}

impl Sim {
    /// The simulation for a director: to read, and to cue.
    pub fn cued(&mut self) -> Cued<'_> {
        Cued { sim: self }
    }
}

impl Cued<'_> {
    /// Asks this of the simulation, now. The reply is what the cue says it is (most have none).
    pub(crate) fn cue(&mut self, c: Cue<'_>) -> Reply {
        apply(self.sim, c)
    }
}

/// What may be asked.
pub(crate) enum Cue<'a> {
    // ---- what he is shown and told
    /// Something to see or hear: a toast, a sound, flames, smoke (`Fx`).
    Show(Fx),
    /// The line for the use key this frame.
    Prompt(&'static str),
    /// The story's own state has moved (a flag, a word, a scene done, the day): what is
    /// offered him is worked out again.
    StoryMoved,
    /// The toasts, sounds and headlines of this turn are dropped unseen and unheard (a dev
    /// jump has played stages out at once).
    Hush,
    /// A line said in passing is asked for: who says it and its key in the `barks` scene (as
    /// the lads on the recs and the trap's driver ask for theirs).
    Bark(&'static str, &'static str),
    /// The line in passing that was asked for, taken (`Reply::Bark`): the story says it.
    Barks,
    /// That line is not wanted after all, if it is still the one asked for and has not been
    /// taken (whoever was to say it has been left behind).
    BarkBack(&'static str, &'static str),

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

    // ---- fights, Mallone's lot, and a driver for him
    /// A fair fight, a street fight, a chase (`FightCue`).
    Fight(FightCue<'a>),
    /// Somebody else at the wheel with him beside them (`DriverCue`).
    Driver(DriverCue),

    // ---- him
    /// The player: put somewhere, sat in something, walked by the scene, played as somebody
    /// else (`HimCue`).
    Him(HimCue),

    // ---- the scene's people
    /// One of the scene's people, by their id: stood on a point, walked a step, given a face
    /// (`CastCue`).
    Cast(u32, CastCue),
    /// Somebody brought out for the scene at a point, on the ground there, facing a heading,
    /// and the scene's from the first (the town does not move them). Replies their id
    /// (`Reply::Id`).
    NewCast { kind: HKind, look: Look, at: (f32, f32), heading: f32 },

    // ---- the set
    /// One of the scene's props put down or taken up (`PropCue`).
    Prop(PropCue),
    /// One of the scene's vehicles, by its id: parked, driven by a cut scene, burnt (`CarCue`).
    Car(u32, CarCue),
    /// A vehicle brought out at a point, facing a heading, in a colour. Replies its id
    /// (`Reply::Id`).
    NewCar { kind: CarKind, at: (f32, f32), yaw: f32, colour: u32, role: CarRole },
    /// The ground round a point is made now (somewhere across town he is about to be shown,
    /// or a vehicle put): its tiles, and what stands on them.
    Ground(f32, f32),

    // ---- the picture
    /// Play's own camera is swung round him to look along this bearing, for when the picture
    /// is play's again (the story's own camera is the director's: `Director::camera`).
    CameraYaw(f32),
    /// The picture is handed back to play's camera, framed afresh where he is now (he may
    /// have been walked or put somewhere while the story had it).
    CameraBack,
}

/// What is asked of the player.
pub(crate) enum HimCue {
    /// On a point at once, on his feet, facing a heading: out of whatever he was in (a bus he
    /// rode keeps its driver) and up if he was down, play's camera behind him, the ground
    /// there made.
    Teleport { x: f32, z: f32, h: f32 },
    /// The player is this one of the cast from now, or (`None`) Ladjo again where he was.
    PlayAs(Option<CastId>),
    /// On to the nearest vehicle at once.
    Mount,
    /// He gets down from what he is in.
    GetDown,
    /// Sat in this vehicle at once, as it stands.
    Aboard(u32),
    /// Out of what he is in (left with its brake on) and sat in this one, its seat at the
    /// wheel empty for somebody else to drive (`DriverCue::Start`).
    Beside(u32),
    /// Down off a bus the scene held, on the ground at a point, still.
    Alight { x: f32, z: f32 },
    /// Where a scene's walking or its action has him this frame, on his feet: at a point on
    /// the ground, facing a heading, at a pace (his legs keep time with it over `dt`), and
    /// what of his own motion is stilled (`Still`).
    Step { x: f32, z: f32, heading: f32, speed: f32, dt: f32, still: Still },
    /// Back where he stood and faced when a cut scene began (the harness has sought in it).
    Back { x: f32, z: f32, heading: f32 },
    /// Turned to face a heading.
    Face(f32),
    /// Stopped in his tracks (a conversation that has him begins).
    Stop,
    /// What momentum his own moves had left him is gone (an action begins).
    Halt,
    /// His face, eyes, mouth, hands and gesture this frame (`gesture.rs`).
    Perf(crate::gesture::Perform),
    /// Whatever gesture he was held in, he is out of.
    NoGesture,
    /// A bale is in his arms, or is not.
    Carry(bool),
    /// He is whole again (a dev jump).
    Mend,
}

/// What of his own motion a step the scene gives him stills.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Still {
    /// Nothing (he is stood at the varder's steps, play his again).
    No,
    /// Any shove he had been given (walked as one of the scene's people).
    Shove,
    /// The momentum of his own moves (an action).
    Moves,
    /// That, and any fall (the walk to the varder's steps).
    MovesFall,
    /// That, and he is on the ground, in no move (in or out of bed).
    Abed,
}

/// What is asked of one of the scene's people. Somebody who has gone is asked nothing.
pub(crate) enum CastCue {
    /// Somebody already about (left standing by the last scene) is the scene's now: the
    /// town does not move them.
    Adopt,
    /// Taken back from a fight or a ride: the scene's again, calm, squared up to nobody, no
    /// longer signalling for Mallone.
    Mine,
    /// Put on a point (`h`: and facing a heading), `on` saying how.
    Put { x: f32, z: f32, h: Option<f32>, on: Put },
    /// Where the scene's walking has them this frame: at a point on the ground, facing a
    /// heading, at a pace (their legs keep time with it over `dt`), and how they stand and
    /// what they are doing with their hands when still. Calm.
    Step { x: f32, z: f32, heading: f32, speed: f32, dt: f32, pose: u8, gesture: u8 },
    /// How they stand and what they are doing, set outright (somebody put out on their mark).
    Pose { pose: u8, gesture: u8 },
    /// Their face, eyes, mouth and hands this frame (`gesture.rs`).
    Perf(crate::gesture::Perform),
    /// Knocked down, they stay down at least this many seconds more.
    StayDown(f32),
}

/// How somebody is put on a point.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Put {
    /// Moved there and nothing else (the height they had).
    Slid,
    /// Stood on the ground there.
    Ground,
    /// Stood on the ground there, up off the floor if they were knocked down, and still.
    Up,
}

/// What a vehicle brought out is to the scene.
pub(crate) enum CarRole {
    /// The scene's own: not the town's to clear away, nor a clean one off the line; a trap
    /// maybe with no horse in its shafts; the bus with its driver at the wheel, held for the
    /// scene (nobody else gets in, and it goes only where a cut scene drives it).
    Scene { unhitched: bool, bus: bool },
    /// A motor for him to take, with some miles on it (a chase set up again).
    Used,
    /// Any motor, as the town's are.
    Plain,
}

/// What is asked of one vehicle. A vehicle that has gone is asked nothing.
pub(crate) enum CarCue {
    /// It is the scene's now (one he brought, or left by the last scene): not the town's to
    /// clear away.
    Adopt,
    /// It is the town's again.
    Release,
    /// It goes, unless somebody has got in and driven it off since (the bus, held, goes).
    Clear,
    /// Stood at a point facing a heading, brake on; he with it if he is aboard.
    Park { x: f32, z: f32, h: f32 },
    /// Put at a point as it stands, stopped; he with it if he is aboard.
    Move { x: f32, z: f32 },
    /// Where a cut scene's drive has it this frame: at a point, facing a heading, moving at
    /// a velocity (its wheels turn with it) or stood with its brake on, hands off its
    /// controls; he in his seat if he is aboard.
    Drive { x: f32, z: f32, h: f32, v: (f32, f32), stood: bool },
    /// How far its door stands open, 0 to 1.
    Door(f32),
    /// Set alight by the scene: a trap is done for (and charred later, `Charred`), a motor is
    /// a wreck.
    Burnt,
    /// A trap the flames have had a while is charred.
    Charred,
}

/// What is asked about the scene's props.
pub(crate) enum PropCue {
    /// One put down on the ground at a point, kept while its block is not loaded. Replies its
    /// id (`Reply::Id`).
    Put { kind: PropKind, at: (f32, f32), yaw: f32 },
    /// This one is gone.
    Take(u32),
}

/// What is asked of the fights and of Mallone's lot (`fight.rs`, `gang.rs`).
pub(crate) enum FightCue<'a> {
    /// A fair fight with one of the scene's people at a point, the ring named for its `place`;
    /// `again`: one he lost, taken again now he has his breath back.
    Bout { man: u32, at: (f32, f32), place: &'a str, style: crate::boxing::Style, name: &'static str, again: bool },
    /// The fair fight under way is over, whoever had it.
    EndBout,
    /// One of the scene's people comes at him in the street: the story's own man (off his
    /// ground he does not walk away), with an angry face.
    Hostile { man: u32, style: crate::boxing::Style, name: &'static str },
    /// A street fight begins: his fists up, his times down counted from nothing, and the fight
    /// camera looking towards the scene's backdrop if it has one.
    Fists { backdrop: Option<(f32, f32)> },
    /// No backdrop for the fight camera any more (the scene is over).
    NoBackdrop,
    /// These men, who had left him on the floor, come at him again (those of them not out).
    Again(&'a [u32]),
    /// This one is done with him: nobody is squared up to him.
    Release(u32),
    /// So many of Mallone's motors are sent after him.
    Chase(u32),
    /// And they are called off.
    CallOff,
    /// His motors (but one the player is driving) and his lads go, at once.
    Disband,
}

/// What is asked for a ride beside a driver (`driven.rs`).
pub(crate) enum DriverCue {
    /// Somebody of this look drives this vehicle, with him in it, to a point by road. Replies
    /// whether there is a way there.
    Start { car: u32, to: (f32, f32), look: Look },
    /// The ride is over.
    End,
    /// Her face at the wheel this frame.
    Perf(crate::gesture::Perform),
}

/// What a scene asks of the town round it.
pub(crate) enum TownCue<'a> {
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
    /// The kerb round a point is cleared for a vehicle to be put there: what stands at it
    /// that nobody drives or owns goes.
    Kerb(f32, f32),
    /// These of the town's vehicles go (the traffic on a road kept clear).
    CarsGone(&'a [u32]),
    /// These of the town's people go (passers-by on a road kept clear, somebody stood on a
    /// mark), or of the scene's own when it is done with them.
    PeopleGone(&'a [u32]),
    /// Hours have gone by: what was on fire has burnt out and been towed (not what he is in,
    /// nor a scene's or a job's own).
    Tow,
    /// The stray dogs go from the roads kept clear and from round these points: out of sight,
    /// or (`all`) at once.
    Strays { pts: &'a [(f32, f32)], r: f32, all: bool },
}

/// What is asked of the horses (`animals.rs`).
pub(crate) enum HorseCue<'a> {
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
pub(crate) enum JobCue<'a> {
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
    /// The scene's own has its marker here now (whom he is to talk to has moved).
    Marker(f32, f32),
    /// What a finished one left standing about goes now, seen or not.
    Clear,
}

/// What a cue answers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Reply {
    /// Nothing to say.
    Done,
    /// Whether it could be done.
    Yes(bool),
    /// The id of what was made.
    Id(u32),
    /// The line in passing that was asked for, if one was: who, and its key.
    Bark(Option<(&'static str, &'static str)>),
}

impl Reply {
    /// It was done (a cue that says it may not be).
    pub(crate) fn yes(self) -> bool {
        self == Reply::Yes(true)
    }

    /// The id of what was made (0 from a cue that makes nothing: no id is 0).
    pub(crate) fn id(self) -> u32 {
        match self {
            Reply::Id(id) => id,
            _ => 0,
        }
    }

    /// The line in passing taken.
    pub(crate) fn bark(self) -> Option<(&'static str, &'static str)> {
        match self {
            Reply::Bark(b) => b,
            _ => None,
        }
    }
}

fn apply(s: &mut Sim, c: Cue) -> Reply {
    match c {
        Cue::Show(fx) => s.fx.push(fx),
        Cue::Prompt(text) => s.prompt = text,
        Cue::StoryMoved => s.jobs.dirty = true,
        Cue::Hush => s.fx.retain(|f| !matches!(f, Fx::Toast(_) | Fx::Sound { .. } | Fx::Big(..))),
        Cue::Bark(who, key) => s.bark_ask = Some((who, key)),
        Cue::Barks => return Reply::Bark(s.bark_ask.take()),
        Cue::BarkBack(who, key) => {
            if s.bark_ask == Some((who, key)) {
                s.bark_ask = None;
            }
        }
        Cue::Pay(n) => s.player.cash += n,
        Cue::Rep(n) => s.jobs.rep = (s.jobs.rep + n).max(0),
        Cue::Purse { cash, rep } => {
            s.player.cash = cash;
            s.jobs.rep = rep;
        }
        Cue::Job(j) => job(s, j),
        Cue::Town(t) => town(s, t),
        Cue::Horse(h) => return horse(s, h),
        Cue::Fight(f) => fight(s, f),
        Cue::Driver(d) => return driver(s, d),
        Cue::Him(h) => him(s, h),
        Cue::Cast(id, c) => cast(s, id, c),
        Cue::NewCast { kind, look, at: (x, z), heading } => {
            let i = s.spawn_human(kind, x, z);
            let h = &mut s.humans[i];
            h.look = look;
            h.heading = heading;
            h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
            h.actor = true;
            return Reply::Id(h.id);
        }
        Cue::Prop(p) => return prop(s, p),
        Cue::Car(id, c) => car(s, id, c),
        Cue::NewCar { kind, at, yaw, colour, role } => return Reply::Id(new_car(s, kind, at, yaw, colour, role)),
        Cue::Ground(x, z) => {
            s.world.ensure(x, z, 10_000);
            s.absorb_fresh_cells();
        }
        Cue::CameraYaw(yaw) => s.cam.yaw = yaw,
        Cue::CameraBack => s.camera_hand_back(),
    }
    Reply::Done
}

fn fight(s: &mut Sim, c: FightCue) {
    match c {
        FightCue::Bout { man, at, place, style, name, again } => {
            if again {
                s.boxing.me.daze = 0.0;
            }
            s.bout_with(man, at.0, at.1, place, style, name);
        }
        FightCue::EndBout => s.end_bout(),
        FightCue::Hostile { man, style, name } => {
            s.make_hostile(man, style, name);
            if let Some(f) = s.boxing.fighter_mut(man) {
                f.story = true;
            }
            if let Some(h) = s.humans.iter_mut().find(|h| h.id == man) {
                h.actor = false;
                let mut perf = crate::gesture::Perform::default();
                perf.face = crate::face::EXPRESSIONS.iter().position(|e| *e == "angry").unwrap_or(0) as u8;
                s.acting.set_perf(h.id, perf);
            }
        }
        FightCue::Fists { backdrop } => {
            s.boxing.me.downs = 0;
            s.boxing.fists = true;
            s.boxing.backdrop = backdrop;
        }
        FightCue::NoBackdrop => s.boxing.backdrop = None,
        FightCue::Again(men) => {
            for &id in men {
                if let Some(f) = s.humans.iter().find(|h| h.id == id).and_then(|h| s.boxing.fighter_mut(h.id)) {
                    if !f.out {
                        f.leave = false;
                        f.hostile = true;
                        f.calm = 0.0;
                    }
                }
            }
            s.boxing.me.downs = 0;
        }
        FightCue::Release(id) => s.boxing_release(id),
        FightCue::Chase(cars) => s.gang_chase(cars),
        FightCue::CallOff => s.gang_call_off(),
        FightCue::Disband => {
            let gone: Vec<u32> = s.cars.iter().filter(|c| s.gang.motor(c.id) != 0 && c.driver != Driver::Player).map(|c| c.id).collect();
            s.cars.retain(|c| !gone.contains(&c.id));
            let lads: Vec<u32> = s.humans.iter().filter(|h| !h.actor && s.boxing.fighter(h.id).is_some_and(|f| f.gang)).map(|h| h.id).collect();
            for id in &lads {
                s.boxing.set_fighter(*id, None);
            }
            s.humans.retain(|h| !lads.contains(&h.id));
        }
    }
}

fn him(s: &mut Sim, c: HimCue) {
    match c {
        HimCue::Teleport { x, z, h } => {
            // (out of whatever he is in; a bus he rode keeps its driver)
            if let Some(i) = s.player_car() {
                if s.cars[i].driver == Driver::Player {
                    s.cars[i].driver = Driver::None;
                }
                s.cars[i].hb = true;
            }
            let p = &mut s.player;
            p.car = None;
            p.rag = None;
            p.board = None;
            p.x = x;
            p.z = z;
            p.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
            p.heading = h;
            p.speed = 0.0;
            s.cam.yaw = h + PI;
            s.world.ensure(x, z, 10_000);
            s.absorb_fresh_cells();
        }
        HimCue::PlayAs(look) => s.play_as(look),
        HimCue::Mount => s.mount_nearest(),
        HimCue::GetDown => s.exit_car(),
        HimCue::Aboard(id) => {
            let Some(i) = s.car_index(id) else { return };
            let c = &s.cars[i];
            let (x, z, h, y) = (c.x, c.z, c.h, c.y());
            let p = &mut s.player;
            p.car = Some(id);
            p.board = None;
            p.rag = None;
            p.x = x;
            p.z = z;
            p.y = y;
            p.heading = h;
            p.speed = 0.0;
            p.vx = 0.0;
            p.vz = 0.0;
        }
        HimCue::Beside(id) => {
            if let Some(i) = s.player_car() {
                s.cars[i].driver = Driver::None;
                s.cars[i].hb = true;
            }
            s.player.board = None;
            s.player.rag = None;
            if let Some(c) = s.cars.iter_mut().find(|c| c.id == id) {
                c.driver = Driver::None;
                s.player.x = c.x;
                s.player.z = c.z;
            }
            s.player.car = Some(id);
        }
        HimCue::Alight { x, z } => {
            let p = &mut s.player;
            p.car = None;
            p.x = x;
            p.z = z;
            p.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
            p.speed = 0.0;
        }
        HimCue::Step { x, z, heading, speed, dt, still } => step(&mut s.player, (x, z), heading, speed, dt, still),
        HimCue::Back { x, z, heading } => {
            s.player.x = x;
            s.player.z = z;
            s.player.heading = heading;
        }
        HimCue::Face(h) => s.player.heading = h,
        HimCue::Stop => s.player.speed = 0.0,
        HimCue::Halt => {
            s.player.moves.vx = 0.0;
            s.player.moves.vz = 0.0;
        }
        HimCue::Perf(p) => s.player.perf = p,
        HimCue::NoGesture => s.player.perf.gesture = 0,
        HimCue::Carry(on) => s.player.carry = on,
        HimCue::Mend => s.player.hp = 100.0,
    }
}

/// A step a scene gives him (`HimCue::Step`).
fn step(p: &mut Player, (x, z): (f32, f32), heading: f32, speed: f32, dt: f32, still: Still) {
    p.x = x;
    p.z = z;
    p.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
    p.heading = heading;
    p.speed = speed;
    p.phase += speed * dt * gait_rate(speed);
    match still {
        Still::No => {}
        Still::Shove => {
            p.vx = 0.0;
            p.vz = 0.0;
        }
        Still::Moves | Still::MovesFall | Still::Abed => {
            p.moves.vx = 0.0;
            p.moves.vz = 0.0;
            if still != Still::Moves {
                p.vy = 0.0;
            }
            if still == Still::Abed {
                p.moves.state = moves::Move::Ground;
            }
        }
    }
}

fn cast(s: &mut Sim, id: u32, c: CastCue) {
    let Some(h) = s.humans.iter_mut().find(|h| h.id == id) else { return };
    match c {
        CastCue::Adopt => h.actor = true,
        CastCue::Mine => {
            s.boxing.set_fighter(id, None);
            h.actor = true;
            h.panic = 0.0;
            s.gang.set_signal(id, 0);
        }
        CastCue::Put { x, z, h: heading, on } => {
            h.x = x;
            h.z = z;
            if let Some(heading) = heading {
                h.heading = heading;
            }
            if on == Put::Up {
                h.rag = None;
            }
            if on != Put::Slid {
                h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
            }
            if on == Put::Up {
                h.vy = 0.0;
                h.kx = 0.0;
                h.kz = 0.0;
            }
        }
        CastCue::Step { x, z, heading, speed, dt, pose, gesture } => {
            h.x = x;
            h.z = z;
            h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
            h.heading = heading;
            h.speed = speed;
            h.phase += speed * dt * gait_rate(speed.max(0.01));
            h.pose = pose;
            h.gesture = gesture;
            h.panic = 0.0;
        }
        CastCue::Pose { pose, gesture } => {
            h.pose = pose;
            h.gesture = gesture;
        }
        CastCue::Perf(p) => s.acting.set_perf(id, p),
        CastCue::StayDown(secs) => {
            if let Some(rd) = h.rag.as_mut() {
                rd.t = rd.t.max(secs);
            }
        }
    }
}

fn new_car(s: &mut Sim, kind: CarKind, at: (f32, f32), yaw: f32, colour: u32, role: CarRole) -> u32 {
    let id = s.spawn_car(kind, at.0, at.1, yaw, colour);
    if let Some(c) = s.cars.iter_mut().find(|c| c.id == id) {
        match role {
            CarRole::Scene { unhitched, bus } => {
                c.pristine = false;
                c.job = true;
                c.unhitched = unhitched;
                if bus {
                    c.driver = Driver::Ai;
                    c.held = true;
                }
            }
            CarRole::Used => c.pristine = false,
            CarRole::Plain => {}
        }
    }
    id
}

fn car(s: &mut Sim, id: u32, c: CarCue) {
    // (he goes with the vehicle he is in, parked or moved)
    if let CarCue::Park { x, z, .. } | CarCue::Move { x, z } = c {
        if s.player.car == Some(id) {
            s.player.x = x;
            s.player.z = z;
        }
    }
    if let CarCue::Clear = c {
        s.cars.retain(|c| c.id != id || !(c.driver == Driver::None || c.held));
        return;
    }
    let Some(car) = s.cars.iter_mut().find(|q| q.id == id) else { return };
    match c {
        CarCue::Adopt => {
            car.job = true;
            car.pristine = false;
        }
        CarCue::Release => car.job = false,
        CarCue::Clear => {}
        CarCue::Park { x, z, h } => {
            car.x = x;
            car.z = z;
            car.h = h;
            car.vx = 0.0;
            car.vz = 0.0;
            car.hb = true;
        }
        CarCue::Move { x, z } => {
            car.x = x;
            car.z = z;
            car.vx = 0.0;
            car.vz = 0.0;
        }
        CarCue::Drive { x, z, h, v, stood } => {
            car.x = x;
            car.z = z;
            car.h = h;
            car.vx = v.0;
            car.vz = v.1;
            car.yaw_rate = 0.0;
            car.steer = 0.0;
            car.throttle = 0.0;
            car.hb = stood;
            let upper = car.upper;
            if s.player.car == Some(id) {
                s.player.x = x;
                s.player.z = z;
                s.player.y = footing::at(x, z, Asker::Wheel, Hint::on(upper.into())).y;
            }
        }
        CarCue::Door(k) => car.door = k,
        CarCue::Burnt => {
            if car.kind == CarKind::Trap {
                car.hp = 0.0;
                car.pristine = false;
            } else {
                car.wreck = true;
                car.hp = 0.0;
            }
        }
        CarCue::Charred => {
            if car.kind == CarKind::Trap {
                car.wreck = true;
            }
        }
    }
}

fn prop(s: &mut Sim, c: PropCue) -> Reply {
    match c {
        PropCue::Put { kind, at: (x, z), yaw } => {
            let id = s.id();
            s.props.push(Prop { id, kind, color: 0, x, y: footing::at(x, z, Asker::Walker, Hint::NONE).y, z, yaw, keep: true, ..Default::default() });
            Reply::Id(id)
        }
        PropCue::Take(id) => {
            s.props.retain(|p| p.id != id);
            Reply::Done
        }
    }
}

fn driver(s: &mut Sim, c: DriverCue) -> Reply {
    match c {
        DriverCue::Start { car, to, look } => return Reply::Yes(s.driven_start(car, to, look)),
        DriverCue::End => s.driven_end(),
        DriverCue::Perf(p) => {
            if let Some(dv) = s.driven.as_mut() {
                dv.perf = p;
            }
        }
    }
    Reply::Done
}

fn town(s: &mut Sim, c: TownCue) {
    match c {
        TownCue::Hold { stand_down, shield, retry } => (s.asked.stand_down, s.asked.shield, s.asked.retry) = (stand_down, shield, retry),
        TownCue::KeepClear(spots) => s.keep_clear = spots,
        TownCue::Shut(roads) => s.closed = roads,
        TownCue::ShutToo(roads) => s.closed.extend(roads),
        TownCue::Reopen(n) => {
            let keep = s.closed.len().saturating_sub(n);
            s.closed.truncate(keep);
        }
        TownCue::Kerbs(marks) => s.keep_marks_clear(marks),
        TownCue::Strays { pts, r, all } => s.strays_clear(pts, r, all),
        TownCue::Kerb(x, z) => s.cars.retain(|c| !(c.driver == Driver::None && s.jobs.own_of(c.id) == 0 && !c.job && (c.x - x).abs() < 5.0 && (c.z - z).abs() < 5.0)),
        TownCue::CarsGone(ids) => s.cars.retain(|c| !ids.contains(&c.id)),
        TownCue::PeopleGone(ids) => s.humans.retain(|h| !ids.contains(&h.id)),
        TownCue::Tow => {
            let pc = s.player.car;
            let towed: Vec<u32> = s.cars.iter().filter(|c| c.burn >= 0.0 && Some(c.id) != pc && !c.job && s.jobs.own_of(c.id) == 0).map(|c| c.id).collect();
            s.cars.retain(|c| !towed.contains(&c.id));
        }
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
        JobCue::Marker(x, z) => {
            if let Some(j) = s.jobs.active.as_mut() {
                if j.kind == crate::jobs::JobKind::Story {
                    if let Some(t) = j.stages.get_mut(0).and_then(|s| s.targets.get_mut(0)) {
                        t.x = x;
                        t.z = z;
                    }
                }
            }
        }
        JobCue::Clear => s.job_leave_now(),
    }
}
