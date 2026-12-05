//! How the player's own cob goes in the shafts (`TrapFeel`), beside the trap's paces in
//! `cars.rs`: a plain struct the simulation defines and reads each step, and whoever keeps the
//! cob fills (`cob/feel.rs`, from how he is kept). The simulation never names who fills it: it
//! is kept with the world (`sim::Parts`) under its own type, and read as its default (the trap as
//! it always was) when nobody has. Nobody else's trap reads it.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TrapFeel {
    /// His wind at a canter lasts this many times as long as the paces give (`WIND`, the
    /// feed bought for him: they multiply).
    pub(crate) lasts: f32,
    /// It comes back this many times as fast (and the new harness's: they multiply).
    pub(crate) back: f32,
    /// His trot, times `TRAP_TROT`.
    pub(crate) trot: f32,
    /// A fright's bolt lasts this many times as long.
    pub(crate) startle: f32,
}

impl Default for TrapFeel {
    fn default() -> Self {
        TrapFeel { lasts: 1.0, back: 1.0, trot: 1.0, startle: 1.0 }
    }
}

/// Traps a trotting match holds to a pace of its own this step (`trotting/gait.rs`: the
/// lengthened trot, and the canter of a break), his and the rivals' alike, in place of the trot
/// and the canter of the paces (`Held`). Filled by the
/// match each step before the cars are moved; empty, every trap goes as it always has.
#[derive(Default)]
pub(crate) struct TrapHeld {
    pub(crate) by: Vec<Held>,
}

/// One trap held to a match's pace.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Held {
    pub(crate) id: u32,
    /// The pace, m/s.
    pub(crate) pace: f32,
    /// A trot (else the canter of a break): its legs keep to a trot at any pace.
    pub(crate) trot: bool,
    /// His stride short, a break a moment off (the head flung up).
    pub(crate) tell: bool,
}

/// What the drivers of other men's traps do up on the box (`gesture::on_box`: the winner's arm,
/// the loser's nod), by the trap: filled by whoever cues it (a match at its line) and read by the
/// renderer; empty, every driver drives. (His own is his `Perform`, `HimCue::Perf`.)
#[derive(Default)]
pub(crate) struct BoxActs {
    pub(crate) by: Vec<BoxAct>,
}

/// One trap's driver acting on the box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BoxAct {
    /// The trap.
    pub(crate) id: u32,
    /// The gesture (`gesture::GESTURES`, one `on_box`) and the seconds since it was asked for.
    pub(crate) gesture: u8,
    pub(crate) t: f32,
}

impl Sim {
    /// What the drivers of other men's traps do on the box, to fill (`BoxActs`).
    pub(crate) fn box_acts(&mut self) -> &mut BoxActs {
        self.parts.own()
    }

    /// The traps a match holds to a pace this step, to fill (`TrapHeld`).
    pub(crate) fn trap_held(&mut self) -> &mut TrapHeld {
        self.parts.own()
    }

    /// How the cob goes this step (`TrapFeel`): as it always has if nobody says otherwise.
    pub(crate) fn trap_feel(&self) -> TrapFeel {
        self.parts.get::<TrapFeel>().copied().unwrap_or_default()
    }

    /// How the cob goes, to fill (`TrapFeel`): for whoever keeps the cob.
    pub(crate) fn trap_feel_mut(&mut self) -> &mut TrapFeel {
        self.parts.own()
    }
}
