//! Seven vans on The Green: a demolition derby. A hidden egg (the second, after the arcade's in
//! `eggs/arcade.rs`), a send-up of the genre by way of the real thing: the bangers of a late-90s
//! stock-car oval and a county-show demolition derby, not anybody's game.
//!
//! The trigger (`tally.rs`): he drives seven different panel vans (`CarKind::Van`; not the
//! farms' pickups, not the police's carriers, not a van of his own or a job's) onto The Green, the
//! estate green by the camp. A van counts as soon as he drives it on, and goes on counting while
//! it stands there; driven off, towed (the town tidies away a knocked one he has left once he is
//! far off, as it always has), set alight or wrecked, it counts no more until it is back. The
//! same van twice is one. When the seventh rolls on, the derby starts, and the seven are the
//! field: him in the seventh, the other six taken over by drivers. Nothing on the page says any
//! of it is being counted, and the count is the session's (not saved: the vans themselves are
//! not saved either).
//!
//! The round (`round.rs`): the town's own vans made bangers (`Car::stripped`: glass out, a tank
//! with a splash in it, sprayed numbers, a roof in a grade's colour, mismatched doors), lined up
//! round an oval of tyres marked out on the green (`arena.rs`) with a crowd behind a rope, a
//! flag marshal and an announcer on a crackly PA (the `barks` scene `derby`, subtitled). A
//! count of three, the green flag, and the last van still moving wins: a van is out when it is
//! wrecked (its health gone: a banger never burns) or when it has stood still for `STALL`
//! seconds, and he is out if he gets out. The drivers go for each other and him, and back into
//! whoever they can to save their radiators. A card at the end, win or knocked out, and it is
//! normal play again: he is out of his van, and every van of the field is a burnt-out shell where
//! it stopped (`Sim::burn_out`: blackened, no glass, nobody can drive it, no banger's rules, and
//! nothing the police mind), a reminder of the derby with its numbers and dents charred. They
//! stand until the next round starts, which clears them off the green first; the town lets go
//! of them only if it lets go of The Green itself (he has gone far enough for its tiles to be
//! unloaded), and they are not saved, as the vans are not.
//!
//! What is the feature's: the count and the round (`Derby`, held by the shell's list); what is
//! kept with the world: the knocks a banger takes in the middle of a step (`Knocks`, heard as
//! `Event::Knocked`). It holds the vans of the field and the crowd it brings by `sim::Mine`, and
//! asks the town for the rest by cues (`TownCue::Hold`: the police stood down while it runs, as
//! a scene's; `PeopleGone`: passers-by off the arena at the start; `KeepClear`: the loose horses
//! out of it). Normal driving is untouched: everything a banger does differently is behind
//! `Car::stripped`, which nothing but this sets, to its rules (`arena::BANGER`).
use crate::feature::{Cx, Feature, Page, StoryView};
use crate::sim::{Event, Input, Known, Sim};

pub(crate) mod arena;
pub(crate) mod round;
pub(crate) mod tally;

#[cfg(test)]
mod tests;

pub(crate) use round::{Phase, Round};
pub(crate) use tally::Tally;

/// A banger's knock, as the step told it (`Event::Knocked`): the banger, who hit it, the end it
/// was hit on (1 its nose, 0 its side, -1 its tail), and how hard (m/s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Knock {
    pub(crate) id: u32,
    pub(crate) by: u32,
    pub(crate) end: i8,
    pub(crate) hard: f32,
}

/// The bangers' knocks since the round last looked (kept with the world: `sim::Parts`).
#[derive(Default)]
pub(crate) struct Knocks(pub(crate) Vec<Knock>);

/// A banger has been knocked (`app::systems::HEARS`): kept for the round to see.
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    if let Event::Knocked { id, by, end, hard } = *ev {
        let k = s.parts.own::<Knocks>();
        // (a few dozen at most in a frame of seven vans; more is a pile-up nobody reads)
        if k.0.len() < 64 {
            k.0.push(Knock { id, by, end, hard });
        }
    }
}

/// The knocks since last asked, taken.
pub(crate) fn take_knocks(s: &mut Sim) -> Vec<Knock> {
    std::mem::take(&mut s.parts.own::<Knocks>().0)
}

/// One banger as the renderer draws it (`render/derby.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct Banger {
    pub id: u32,
    /// Its race number, sprayed on its sides and on the board on its roof.
    pub num: u8,
    /// Its roof's colour (a grade's: white, yellow, blue, red).
    pub roof: u32,
    /// How bent it is at its nose, its tail and its sides, 0..1.
    pub dents: [f32; 3],
    /// Out of the round.
    pub out: bool,
    /// The round is over and it is a burnt-out shell (`Round::end`): its marks charred.
    pub burnt: bool,
}

/// A bit knocked off a banger, lying where it fell (`render/derby.rs`): where, which way it
/// lies, how far it has fallen (0 just off, 1 on the ground), what it is, and its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bit {
    pub at: [f32; 3],
    pub yaw: f32,
    pub fall: f32,
    pub kind: BitKind,
    pub color: u32,
}

/// What came off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BitKind {
    /// A bumper (the front one: the back ones are off before the start, by the rules).
    Bumper,
    /// A panel: a wing, a bit of door skin.
    Panel,
    /// A hubcap.
    Hubcap,
}

/// Which flag the marshal has up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Flag {
    #[default]
    None,
    /// Held up still: the line-up and the count.
    Red,
    /// Waved: go.
    Green,
    /// Waved at a van that is out.
    Black,
    /// Waved: it is over.
    Chequered,
}

/// What the derby hands the renderer each frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Show {
    /// The arena is marked out on the green (from the start until he has gone off a way after).
    pub arena: bool,
    /// The bangers, still about (after the round, their burnt-out shells, until the next one,
    /// with or without the arena).
    pub vans: Vec<Banger>,
    /// What has come off them.
    pub bits: Vec<Bit>,
    /// The marshal's flag, and seconds since it went up.
    pub flag: (Flag, f32),
    /// Where the marshal stands (and the flag is), on the ground.
    pub marshal: [f32; 3],
}

/// The feature: the count and the round.
#[derive(Default)]
pub(crate) struct Derby {
    pub(crate) tally: Tally,
    pub(crate) round: Round,
}

impl Feature for Derby {
    fn name(&self) -> &'static str {
        "derby"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["derby"]
    }

    /// `derby vans <n>`: `n` vans (0 to 6) stood on The Green as if he had brought them, and
    /// counted (any counted before forgotten); `derby van [dist]`: a van stood `dist` metres (8) off
    /// the green's edge, him by its door, to drive on; `derby fire`: the round now, with the
    /// vans counted and as many more as it needs, him in the seventh; `derby off`: it is over now
    /// (the wrecks left); `derby wreck`: him stood by the driver's door of a wreck of the last
    /// round (to try to get in); `derby auto on|off`: his van drives itself as the drivers do (the
    /// harness and the play-through test).
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let n = |i: usize, d: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
        match args.first().copied() {
            Some("vans") => {
                let want = (n(1, 0.0).max(0.0) as usize).min(tally::FIELD - 1);
                self.tally.vans.clear();
                for k in 0..want {
                    let id = tally::stand_van(cx.sim, k);
                    self.tally.vans.push(id);
                }
            }
            Some("van") => tally::van_to_drive_on(cx.sim, n(1, 8.0)),
            Some("fire") => {
                let mut k = self.tally.vans.len();
                while self.tally.vans.len() < tally::FIELD - 1 {
                    let id = tally::stand_van(cx.sim, k);
                    self.tally.vans.push(id);
                    k += 1;
                }
                let his = tally::sit_him_in_a_van(cx.sim, &self.tally.vans);
                let mut field = std::mem::take(&mut self.tally.vans);
                field.truncate(tally::FIELD - 1);
                field.push(his);
                self.round.begin(cx.sim, &field);
            }
            Some("off") => self.round.end(cx.sim, false),
            Some("wreck") => {
                let at = self.round.vans.iter().filter_map(|v| cx.sim.car(v.car.id())).find(|c| c.wreck).map(|c| (c.local(1.9, 0.3), c.h));
                if let Some(((x, z), h)) = at {
                    cx.sim.stand(x, z, h);
                }
            }
            Some("auto") => self.round.auto = args.get(1).copied() != Some("off"),
            _ => crate::js::error("derby: vans <n> | van [dist] | fire | off | wreck | auto on|off"),
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["derby", "derby_vans", "derby_left", "derby_hp", "derby_out", "derby_won", "derby_played", "derby_bits", "derby_wrecks", "derby_bangers"]
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        let r = &self.round;
        format!(
            ",\"derby\":\"{}\",\"derby_vans\":{},\"derby_left\":{},\"derby_hp\":{:.2},\"derby_out\":\"{}\",\"derby_won\":\"{}\",\"derby_played\":{},\"derby_bits\":{},\"derby_wrecks\":{},\"derby_bangers\":{}",
            r.phase.key(),
            self.tally.vans.len(),
            r.left(),
            r.his_health(sim),
            r.his_out(),
            r.result,
            r.played,
            r.bits.len(),
            r.wrecks(sim),
            sim.cars().iter().filter(|c| c.stripped.is_some()).count()
        )
    }

    fn input(&mut self, cx: &mut Cx, inp: &mut Input) {
        self.round.keys(cx.sim, inp);
    }

    fn after_story(&mut self, cx: &mut Cx) {
        let (story, sim) = cx.split();
        if self.round.phase == Phase::Idle {
            if self.tally.tick(&*sim) && round::may_begin(sim, story) {
                let field = std::mem::take(&mut self.tally.vans);
                self.round.begin(sim, &field);
            }
        } else {
            // (the count is not kept while a round runs: the vans are the round's)
            self.tally.vans.clear();
        }
        self.round.tick(sim, story);
    }

    fn hud(&mut self, cx: &mut Cx, page: &mut Page) {
        self.round.hud(cx.sim, page);
    }

    fn pose(&mut self, handed: &mut crate::feature::Handed) {
        handed.put(self.round.show());
    }
}
