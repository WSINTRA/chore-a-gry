//! What the simulation is handed to run: the systems of its step, by whoever makes it.
//!
//! The simulation names no feature. The shell lists the systems (`app/systems.rs`: the
//! simulation's own first, then each feature's, in the order that is the game's behaviour)
//! and makes the simulation with the list (`Sim::with`); the step runs what it was given.
//! Plain data and function pointers: the step costs what a call by name did and keeps
//! nothing of its own for them.
use super::{DriverCue, Harm, Phase, Prompt, Reply, Sim, Step};

/// The systems a simulation runs (`Sim::with`).
pub(crate) struct Systems {
    /// The systems of the step (`Sim::step`), each file's own list: the phases run in order
    /// (`Phase::ALL`) and, within a phase, these lists one after another, each from its first
    /// entry.
    pub(crate) steps: &'static [&'static [(Phase, Step)]],
    /// The prompts for the use key (`Sim::prompt`), each file's own list: the first that has
    /// one wins, over the vehicle's.
    pub(crate) prompts: &'static [&'static [Prompt]],
    /// Who is told what happens in the middle of a step (`Sim::tell`): each, at once, in this
    /// order.
    pub(crate) hears: &'static [Hear],
    /// Who answers the story's cue for a driver beside him (`DriverCue`): one of the cues is
    /// not the simulation's own to do.
    pub(crate) driver: fn(&mut Sim, DriverCue) -> Reply,
    /// What is saved with the game beside the simulation's own (`Sim::kept_save`): each, in
    /// this order.
    pub(crate) kept: &'static [Kept],
}

/// Something of a feature's that is saved with the game: `;key=value` in the save, after
/// the simulation's own. A new one goes at the end (`Systems::kept`).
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
    /// He is nicked.
    Nicked,
    /// A vehicle he wrecked goes up (`cop`: one of the police's).
    Wrecked { cop: bool },
    /// The police's interest in him rises, from this level to that.
    Wanted { from: u8, to: u8 },
    /// A job of this kind (`JobKind::key`) is done and paid.
    Paid(&'static str),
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

    /// What the features keep with a save (`Systems::kept`), as it goes into one: `;key=value`
    /// for each that has something.
    pub(crate) fn kept_save(&self) -> String {
        let mut s = String::new();
        for k in self.systems.kept {
            if let Some(v) = (k.save)(self) {
                s.push_str(&format!(";{}={}", k.key, v));
            }
        }
        s
    }

    /// Takes in a `key=value` of a save if it is one of the features' (`Systems::kept`).
    pub(crate) fn kept_load(&mut self, key: &str, v: &str) {
        if let Some(k) = self.systems.kept.iter().find(|k| k.key == key) {
            (k.load)(self, v);
        }
    }
}
