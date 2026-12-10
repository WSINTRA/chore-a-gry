//! What the simulation is handed to run: the systems of its step, by whoever makes it.
//!
//! The simulation names no feature. The shell lists the systems (`app/systems.rs`: the
//! simulation's own first, then each feature's, in the order that is the game's behaviour)
//! and makes the simulation with the list (`Sim::with`); the step runs what it was given.
//! Plain data and function pointers: the step costs what a call by name did and keeps
//! nothing of its own for them.
use super::{Handed, Harm, Human, Input, Phase, Prompt, Reply, Sim, Step, Use};

/// The systems a simulation runs (`Sim::with`).
pub(crate) struct Systems {
    /// The systems of the step (`Sim::step`), each file's own list: the phases run in order
    /// (`Phase::ALL`) and, within a phase, these lists one after another, each from its first
    /// entry.
    pub(crate) steps: &'static [&'static [(Phase, Step)]],
    /// The prompts for the use key (`Sim::prompt`), each file's own list: the first that has
    /// one wins, over the vehicle's.
    pub(crate) prompts: &'static [&'static [Prompt]],
    /// Who may take the use key when he presses it on foot (`Use`), each file's own list: the
    /// first that does has it, and no vehicle is looked for.
    pub(crate) uses: &'static [&'static [Use]],
    /// Who is told what happens in the middle of a step (`Sim::tell`): each, at once, in this
    /// order.
    pub(crate) hears: &'static [Hear],
    /// Who does a cue that is a feature's (`Handed`: a job called, a horse led, a fight, a
    /// driver beside him), and answers it: one way out for all of them, whose each is being
    /// the lister's to say.
    pub(crate) cue: fn(&mut Sim, Handed) -> Reply,
    /// What an act counts for with the police when it is his (`Sim::crime`): the points it
    /// would be for anybody, and the points it is.
    pub(crate) weigh: fn(&mut Sim, f32) -> f32,
    /// What is saved with the game beside the simulation's own (`Sim::extra_save`): each,
    /// in this order.
    pub(crate) kept: &'static [Kept],
    /// Who else stands about that is neither a person nor a vehicle of the simulation's
    /// (`Stood`: the horses, the sheep, the stray dogs): each says where its own are, in this
    /// order.
    pub(crate) stood: &'static [Stood],
    /// What else he cannot walk through beside the map's own and the vehicles (`Solid`: the
    /// warehouse's store room door): each, in this order.
    pub(crate) solid: &'static [Solid],
    /// Whose a vehicle after him is when it is not the police's (Mallone's motors): whether
    /// the one with this id is after him, and then from how near, in sight of him, it stops
    /// chasing as a police car does and boxes him in (`Sim::box_in`), metres.
    pub(crate) hunt: fn(&Sim, u32) -> Option<f32>,
    /// Who has the fighting with fists (`Fighting`): his hands when no gun is in them, and
    /// anybody squared up to him.
    pub(crate) fight: &'static dyn Fighting,
    /// Who has his keys before he is stepped (`Keys`): each in this order is handed them as
    /// the one before left them.
    pub(crate) keys: &'static [Keys],
    /// The vehicle he has been set to get into, if any (the one a job wants him in): F takes
    /// it over another as near.
    pub(crate) sought: fn(&Sim) -> Option<u32>,
    /// What else he loses when he goes down or is nicked (`Lost`), for the message that says
    /// so (`Sim::end_run`): each, in this order.
    pub(crate) lost: &'static [Lost],
}

/// What a feature takes off him when he is out of the game (`Sim::end_run`), in a few words
/// for the message ("the job and \u{a3}30 of stock"): asked before he is told he is out, so
/// before it is taken (`Event::Out`). `nicked`: the police took him.
pub(crate) type Lost = fn(&Sim, bool) -> Option<String>;

/// Somebody with a say in his keys as he is about to be stepped: the keys as they are, or
/// some taken from him (a list open in front of him has the number keys), or pressed for him
/// (the harness and the tests let him fight by himself).
pub(crate) type Keys = fn(&mut Sim, &Input) -> Input;

/// The fighting with fists, as the step meets it in its middle: what his keys and his feet
/// are for while his hands are up, and who of the people is a fighter's to move. One answer
/// each, by whoever the shell listed (`Systems::fight`); what the fights are told (a slip, a
/// man taken back by a scene) goes by `Event` like the rest.
pub(crate) trait Fighting: Sync {
    /// What the keys ask of his hands this step, on foot or not: a gun drawn only if he has
    /// one, squaring up, his guard, a punch. Whether the fire button is his fists' and not a
    /// gun's.
    fn hands(&self, s: &mut Sim, inp: &Input, dt: f32) -> bool;
    /// Squared up to a man on foot: the heading that is forward for him (towards the man,
    /// not the camera's way).
    fn frame(&self, s: &Sim) -> Option<f32>;
    /// How fast he may move on foot, of `sp`, with his hands as they are (rocked or getting
    /// up: not at all).
    fn top(&self, s: &Sim, sp: f32, sprint: bool) -> f32;
    /// Of his velocity on foot `v`, what he may have where he stands (a fair fight's ring holds
    /// him by how he moves, never by where he is put).
    fn edge(&self, s: &Sim, v: (f32, f32)) -> (f32, f32);
    /// A gun found is a gun carried. Whether it is his first.
    fn gun(&self, s: &mut Sim) -> bool;
    /// One step of this person, if they are a fighter in a fight just now (in place of what
    /// they would do in the street); false: they are not, and carry on as anybody.
    fn moves(&self, s: &mut Sim, h: &mut Human, dt: f32) -> bool;
}

/// Something solid to a walker that the map does not have (a door shut on him): the point
/// of a circle of this radius is pushed out of it.
pub(crate) type Solid = fn(&Sim, &mut f32, &mut f32, f32);

/// Somebody whose own stand about in the town beside the simulation's people and vehicles.
pub(crate) struct Stood {
    /// What one of them is called where something comes or goes in view (`pops`).
    pub(crate) kind: &'static str,
    /// Whether the traffic's driver waits for one in its way, as for a person.
    pub(crate) halts: bool,
    /// Where each stands now: its id and place, one call each.
    pub(crate) each: fn(&Sim, &mut dyn FnMut(u32, f32, f32)),
}

/// Something of a feature's that is saved with the game: `key=value` in the save, after
/// the simulation's own and the story's. A new one goes at the end (`Systems::kept`).
pub(crate) struct Kept {
    /// Its key in the save: two letters, like the rest.
    pub(crate) key: &'static str,
    /// Its value now (no `;` or `=` in it), or nothing to save yet.
    pub(crate) save: fn(&Sim) -> Option<String>,
    /// Its value from a save, taken in.
    pub(crate) load: fn(&mut Sim, &str),
}

/// What happens to him or a vehicle in the middle of a step (or of a cue, or a harness
/// command) that is not the simulation's to settle: it says so (`Sim::tell`) in its own terms,
/// and whoever was listed to hear it (`Systems::hears`) acts on it there and then, before the
/// simulation goes on. A new one goes at the end.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Event {
    /// He has climbed up and sat down beside the driver of the vehicle at this index (the end
    /// of getting on `How::Beside`).
    SatBeside(usize),
    /// The use key, sat beside a driver (`Mount::Riding`).
    GuestUse,
    /// The rider of the bike at this index (`Car::rider`: one of somebody's people, not the
    /// traffic's) comes off it: knocked off by a hit (`thrown`), or pulled off it; and whether
    /// it was his doing.
    RiderOff { car: usize, thrown: bool, by_player: bool },
    /// Somebody (by id; `police`: not one of the townspeople) is hurt by him, by what, and
    /// whether it killed them. Not while a scene has the police stood down, nor once he is
    /// dead himself.
    Harmed { id: u32, police: bool, how: Harm, dead: bool },
    /// He is out of the game for a while: nicked, or in no state to go on.
    Out { nicked: bool },
    /// A vehicle he wrecked goes up (`cop`: one of the police's).
    Wrecked { cop: bool },
    /// The police's interest in him rises, from this level to that.
    Wanted { from: u8, to: u8 },
    /// A job of this kind (`JobKind::key`) is done and paid.
    Paid(&'static str),
    /// A saved game has been taken in (`Sim::extra_load`).
    Loaded,
    /// He has won a fair fight that was not a scene's: his name goes round.
    FairWon,
    /// He has hit somebody who was doing nothing to him.
    Mayhem,
    /// The game's dice are thrown again from this seed (`Sim::reseed`).
    Seeded(u32),
    /// He has fired a shot from here.
    Shot { x: f32, z: f32 },
    /// A vehicle after him that is not the police's (`Systems::hunt`), at this index, has
    /// pulled up by him: its men get out.
    HuntOut(usize),
    /// One of somebody's men (`Fighter::gang`), the person at this index, is put on the floor
    /// by him and stays there.
    ManDown(usize),
    /// Those who had him down have left him on the floor.
    LeftOnFloor,
    /// Somebody (by id) is taken back by a scene from a fight or a ride (`CastCue::Mine`).
    CastTaken(u32),
    /// A tile of the map (its cell) has come in, or come in again: what lives on it can be
    /// brought to life.
    Fresh((i32, i32)),
    /// Squared up to a man he rolled or ducked: a slip (1 to his left, 2 to his right, 3 a
    /// duck).
    Slipped(u8),
    /// A trotting match he drove has been decided at the line (or by a break that put a man
    /// out): whether he won it.
    Matched { won: bool },
    /// He has been booked by a constable for something that brings no chase ("furious
    /// driving": `Sim::booked`).
    Booked,
    /// A fair fight that was not a scene's is over and settled (the result stood a while and the
    /// ring has gone): whether he won it, and whether it was in a pub's yard (not the Fair Field).
    BoutSettled { won: bool, yard: bool },
    /// A stripped car (`Car::stripped`, by id) has been knocked by another vehicle (by id), at
    /// this end of it (1 its nose, 0 its side, -1 its tail), this hard (m/s into each other).
    Knocked { id: u32, by: u32, end: i8, hard: f32 },
    /// An old lad has come off his mobility scooter (`sim/scooter.rs`), and it is left where he
    /// was: tipped off it by him (`by_player`), or knocked down by anything.
    ScooterOff { by_player: bool },
}

/// Somebody told of an `Event`.
pub(crate) type Hear = fn(&mut Sim, &Event);

impl Sim {
    /// Tells whoever listens what has just happened (`Systems::hears`), at once and in order.
    pub(crate) fn tell(&mut self, ev: Event) {
        for hear in self.systems.hears {
            hear(self, &ev);
        }
    }

    /// Whether anybody else's that a driver waits for (`Stood::halts`) stands where `check`
    /// says.
    pub(super) fn others_in(&self, check: impl Fn(f32, f32) -> bool) -> bool {
        let mut any = false;
        for stood in self.systems.stood.iter().filter(|s| s.halts) {
            (stood.each)(self, &mut |_, x, z| any = any || check(x, z));
        }
        any
    }

    /// A walker of radius `r` at this point is put out of what else is solid
    /// (`Systems::solid`).
    pub(super) fn kept_out(&self, x: &mut f32, z: &mut f32, r: f32) {
        for solid in self.systems.solid {
            solid(self, x, z, r);
        }
    }

    /// Everybody else's (`Systems::stood`) about now, a list for each lister in the list's
    /// order: id and place.
    pub(super) fn others(&self) -> impl Iterator<Item = Vec<(u32, f32, f32)>> + '_ {
        self.systems.stood.iter().map(|stood| {
            let mut all = vec![];
            (stood.each)(self, &mut |id, x, z| all.push((id, x, z)));
            all
        })
    }

    /// His keys as he is about to be stepped, after everybody with a say in them
    /// (`Systems::keys`).
    pub(super) fn keys_for(&mut self, inp: &Input) -> Input {
        let keys = self.systems.keys;
        keys.iter().fold(*inp, |pin, k| k(self, &pin))
    }

    /// F on foot: whether one of the listed takes it (`Systems::uses`), the first that does.
    pub(super) fn use_taken(&mut self) -> bool {
        let uses = self.systems.uses;
        uses.iter().flat_map(|l| l.iter()).any(|u| u(self))
    }

    /// What `pts` of an act count for when it is his (`Systems::weigh`).
    pub(super) fn weighed(&mut self, pts: f32) -> f32 {
        (self.systems.weigh)(self, pts)
    }

    /// What a save keeps of the features (`Systems::kept`: the ground he knows of Mallone's,
    /// his fair-fight record, the run record, the secrets he has found): `key=value` for each
    /// that has something, `;` between, in the list's order.
    pub fn extra_save(&self) -> String {
        let each = self.systems.kept.iter().filter_map(|k| (k.save)(self).map(|v| format!("{}={}", k.key, v)));
        each.collect::<Vec<_>>().join(";")
    }

    /// Takes a save in: each `key=value` that is one of the features', by whoever keeps it
    /// (anything else in the line is somebody else's), and then all are told (`Event::Loaded`).
    pub fn extra_load(&mut self, s: &str) {
        for kv in s.split(';') {
            let Some((key, v)) = kv.split_once('=') else { continue };
            if let Some(k) = self.systems.kept.iter().find(|k| k.key == key) {
                (k.load)(self, v);
            }
        }
        self.tell(Event::Loaded);
    }
}
