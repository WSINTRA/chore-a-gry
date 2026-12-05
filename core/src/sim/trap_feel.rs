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

    /// What a driver in the traffic (vehicle `id`, at `x`, `z` heading `h`) does about the traps
    /// a match holds this step (`TrapHeld`), if any are near: one coming the other way stands
    /// (0) until they are past, one behind them goes at the slower's pace and never by them
    /// (none: nothing of a match near, or it is in it). Nothing else on the road is changed.
    pub(crate) fn clear_of_match(&self, id: u32, x: f32, z: f32, h: f32) -> Option<f32> {
        if !crate::compare::on(crate::compare::Rule::Match) {
            return None;
        }
        let held = self.parts.get::<TrapHeld>().filter(|t| !t.by.is_empty())?;
        if held.by.iter().any(|b| b.id == id) {
            return None;
        }
        let (fx, fz) = (h.sin(), h.cos());
        let mut pace: Option<f32> = None;
        for b in &held.by {
            let Some(o) = self.cars.iter().find(|c| c.id == b.id) else { continue };
            let (rx, rz) = (o.x - x, o.z - z);
            let (ahead, lat) = (rx * fx + rz * fz, -rx * fz + rz * fx);
            let way = (o.h - h).cos();
            let p = if way < -0.3 && ahead > -2.0 && ahead < 90.0 && lat.abs() < 10.0 {
                // coming the other way: it stands where it is
                0.0
            } else if way > 0.3 && ahead > 0.0 && ahead < 70.0 && lat.abs() < 8.0 {
                // behind them: sat back at the pace of the slower, closer in slower still
                let v = o.fwd().max(0.0);
                if ahead < 9.0 { 0.0 } else if ahead < 16.0 { v * 0.8 } else { v }
            } else {
                continue;
            };
            pace = Some(pace.map_or(p, |q| q.min(p)));
        }
        pace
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
