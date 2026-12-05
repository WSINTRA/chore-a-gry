//! Trotting matches (`harness/tasks/horsemanship.md`, H11–H14): free play only, after scene 06
//! (the author's answers, 2026-12-05). In a match, and only there, his cob trots: Shift
//! lengthens the trot and can break it (`trotting/gait.rs`, the rule `trot`).
//!
//! Its state is its own, kept with the world (`sim::Parts`: `of`, `mine`) because its system
//! runs in the step, before the cars are moved: it hands the traps it holds to a pace to the
//! trap's paces as a `sim::TrapHeld`, and the simulation never names a match.
use crate::compare::{self, Rule};
use crate::feature::{Cx, Feature, StoryView};
use crate::sim::{Driver, Fx, Held, Input, Known, Phase, Sim, Step};

pub(crate) mod gait;
pub(crate) mod panda;
pub(crate) mod stake;
use gait::{Bottom, Stride};

/// The matches' own state.
#[derive(Default)]
pub(crate) struct Trotting {
    /// The match's trot for his trap with no match on (the harness's `trot practice`).
    practice: bool,
    /// His cob's stride in a match.
    stride: Stride,
    /// Seconds Shift has been held since he last let it go.
    pushed: f32,
}

/// To read (nothing has happened yet: none).
pub(crate) fn of(s: &dyn Known) -> &Trotting {
    static NONE: std::sync::OnceLock<Trotting> = std::sync::OnceLock::new();
    s.parts().get::<Trotting>().unwrap_or_else(|| NONE.get_or_init(Trotting::default))
}

/// To change: this file's, its commands' and the tests'.
pub(crate) fn mine(s: &mut Sim) -> &mut Trotting {
    s.parts.own()
}

/// The matches' system in the step (`app::systems::STEPS`): before the cars are moved, the
/// traps it holds to a pace.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Player, |s, inp, dt| step(s, inp, dt))];

impl Trotting {
    /// His trap goes by a match's trot now.
    fn trotting(&self) -> bool {
        self.practice
    }
}

/// The step's work: his cob's stride from his keys, handed to the trap.
fn step(s: &mut Sim, inp: &Input, dt: f32) {
    if s.parts().get::<Trotting>().is_none() {
        return;
    }
    s.trap_held().by.clear();
    if !compare::on(Rule::Trot) || !of(s).trotting() {
        return;
    }
    let Some((id, v)) = s.his_car().filter(|c| c.is_trap() && c.driver == Driver::Player).map(|c| (c.id, c.fwd())) else { return };
    let f = s.trap_feel();
    let bottom = Bottom { lasts: f.lasts, back: f.back };
    let t = mine(s);
    let was = t.stride.telling();
    let (pace, trot) = t.stride.step(inp.sprint, inp.jump, v, bottom, dt);
    t.pushed = if inp.sprint && !inp.jump { t.pushed + dt } else { 0.0 };
    let tell = t.stride.telling();
    s.trap_held().by.push(Held { id, pace, trot, tell });
    if tell && !was {
        s.show(Fx::Sound { name: "snort", vol: 0.8 });
    }
}

/// The shell's side of it.
#[derive(Default)]
pub(crate) struct Trot;

const SNAPSHOT_KEYS: &[&str] = &["trot_on", "trot_long", "trot_strain", "trot_tell", "trot_broken", "trot_breaks", "trot_pushed"];

impl Feature for Trot {
    fn name(&self) -> &'static str {
        "trot"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["trot"]
    }

    /// `trot practice on|off`: his trap trots as in a match, with no match on; `trot strain
    /// <v>`: his cob's strain set.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let s = &mut *cx.sim;
        match args {
            ["practice", on] => {
                let t = mine(s);
                t.practice = *on != "off" && *on != "0";
                t.stride = Stride::default();
            }
            ["strain", v] => mine(s).stride.strain = v.parse().unwrap_or(0.0),
            _ => crate::js::error("trot practice on|off, trot strain <v>"),
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        let t = of(sim);
        let on = compare::on(Rule::Trot) && t.trotting();
        format!(
            ",\"trot_on\":{},\"trot_long\":{:.2},\"trot_strain\":{:.2},\"trot_tell\":{},\"trot_broken\":{},\"trot_breaks\":{},\"trot_pushed\":{:.1}",
            on,
            t.stride.long,
            t.stride.strain,
            t.stride.telling(),
            t.stride.broken,
            t.stride.breaks,
            t.pushed,
        )
    }
}

#[cfg(test)]
mod tests;
