//! The first time a control is needed, it is told (first-ten.md FT1, the author's answer to its
//! question 1: in-world prompts, not a tutorial). One line a control, in the HUD's toast, once
//! a game, at the moment it is first of use, and never in a cut scene, a line or a dip:
//!
//! - the map (M), the first time a place to get to is more than `FAR` metres off;
//! - the run (Shift), after `WALKED` seconds of walking to one that far off (01's walk home);
//! - the mouse, if the marker of a place within `FAR` metres has been behind the camera for
//!   `BEHIND` seconds while he is on foot.
//!
//! F at a parked car is not told here: its own prompt says it as he passes every car, and the
//! author left the cars takeable on the walk home (question 7) without asking for more. That
//! prompt, "Enter vehicle", is learnt in its turn: once he has got into a vehicle with F
//! `LEARNT` times it is no longer shown (the rule `learnt`; `shown`). F works as ever, the
//! simulation's `prompt` (what F would do) is unchanged, and every other prompt is shown as before.
//!
//! What has been told is saved with the game (`KEPT`: `ft=`, only once something has), so that
//! after a reload nothing is told twice. The page's "Hints" switch turns them off (first-ten.md
//! FT2; it sends `firsts hints off`): then nothing is told, nor counted as told. Its state is its own, kept with
//! the world (`sim::Parts`, as `record.rs`), read with `of`.
use crate::feature::{Cx, Feature, StoryView};
use crate::sim::{Fx, Kept, Known, Sim};

/// A place to get to this far off, metres, is a long way: the map and the run are told.
pub(crate) const FAR: f32 = 300.0;
/// Seconds of walking to such a place before the run is told.
pub(crate) const WALKED: f32 = 20.0;
/// Seconds the marker has been behind the camera before the mouse is told.
pub(crate) const BEHIND: f32 = 3.0;
/// Behind: further than this off the camera's look, radians (110 degrees).
const BEHIND_ANGLE: f32 = 1.92;
/// The map is told this many seconds into the first long way, not the frame it comes up.
const MAP_AFTER: f32 = 2.0;
/// Got into a vehicle with F this many times, the use key is learnt: the generic "Enter vehicle"
/// prompt is shown no more (the rule `learnt`).
pub(crate) const LEARNT: u32 = 3;

/// The controls told, a bit each, and what each says (the HUD's own words; `gp.words` on the
/// page puts the pad's button in place of the key).
pub(crate) const MAP: u32 = 1;
pub(crate) const RUN: u32 = 2;
pub(crate) const LOOK: u32 = 4;
const HINTS: [(u32, &str, &str); 3] = [
    (MAP, "map", "M SHOWS THE MAP OF SKELBY"),
    (RUN, "run", "SHIFT RUNS, WHILE YOUR BREATH LASTS"),
    (LOOK, "look", "THE MOUSE LOOKS ROUND: WHERE YOU'RE GOING IS BEHIND YOU"),
];

#[derive(Default)]
pub(crate) struct Firsts {
    /// The controls told this game (`MAP`, `RUN`, `LOOK`).
    pub(crate) told: u32,
    /// Seconds of walking to a far place, of a long way under way, of the marker behind him.
    walked: f32,
    far: f32,
    behind: f32,
    /// The last told, and how many in this visit, for the harness (`first_hint`, `firsts_new`).
    last: String,
    new: u32,
    /// The game's time when last looked.
    last_t: f32,
    /// The page's switch is off (not saved: the page keeps it, and says so at every start).
    off: bool,
    /// The times he has got into a vehicle with F, this game (saved: `fi=`), and whether he was
    /// on his way in last frame.
    pub(crate) got_in: u32,
    getting_in: bool,
}

/// What has been told, to read (nothing yet: an empty one).
pub(crate) fn of(s: &dyn Known) -> &Firsts {
    static EMPTY: std::sync::OnceLock<Firsts> = std::sync::OnceLock::new();
    s.parts().get::<Firsts>().unwrap_or_else(|| EMPTY.get_or_init(Firsts::default))
}

fn mine(s: &mut Sim) -> &mut Firsts {
    s.parts.own()
}

/// What has been told, in a save (`app::systems::KEPT`): `ft=`, only once something has been
/// (a game without is saved as it always was).
pub(crate) const KEPT: Kept = Kept { key: "ft", save: |s| (of(s).told != 0).then(|| of(s).told.to_string()), load: |s, v| mine(s).told = v.parse().unwrap_or(0) };

/// The times he has got into a vehicle with F, in a save: `fi=`, only once he has.
pub(crate) const KEPT_IN: Kept = Kept { key: "fi", save: |s| (of(s).got_in != 0).then(|| of(s).got_in.to_string()), load: |s, v| mine(s).got_in = v.parse().unwrap_or(0) };

/// The use key's prompt as the HUD shows it: the simulation's `prompt` (what F would do), but
/// not the generic "Enter vehicle" once he has got in `LEARNT` times, nor with the page's Hints
/// switch off (the rule `learnt`).
pub(crate) fn shown(s: &dyn Known, prompt: &'static str) -> &'static str {
    if prompt == crate::sim::ENTER_VEHICLE && (of(s).got_in >= LEARNT || of(s).off) && crate::compare::on(crate::compare::Rule::Learnt) {
        ""
    } else {
        prompt
    }
}

impl Firsts {
    /// One frame: what is going on, and a control told if this is its moment.
    fn look(&mut self, sim: &Sim, story: &dyn StoryView, dt: f32) -> Option<u32> {
        // (never over a cut scene, a line, a dip to black or him down; nor in a vehicle)
        let busy = sim.shielded() || story.speaking() || story.dip_black().is_some() || sim.him().dead || sim.down_fade() > 0.0;
        let to = crate::jobs::heading_to(sim).filter(|_| sim.him().car.is_none() && !busy);
        let Some((x, z, d)) = to else {
            (self.walked, self.behind) = (0.0, 0.0);
            // (a cut or a line holds the long way's count; no place to go ends it)
            if !busy {
                self.far = 0.0;
            }
            return None;
        };
        let far = d > FAR;
        self.far = if far { self.far + dt } else { 0.0 };
        let walking = (1.0..5.0).contains(&sim.him().speed);
        if far && walking {
            self.walked += dt;
        }
        let off = crate::math::wrap_angle((x - sim.him().x).atan2(z - sim.him().z) - sim.looks().yaw).abs();
        // (a near place only: on a long way the streets may lead off from it a while, and the
        // map and its line are the help there)
        self.behind = if d > 8.0 && !far && off > BEHIND_ANGLE { self.behind + dt } else { 0.0 };
        let due = [(MAP, self.far >= MAP_AFTER), (RUN, self.walked >= WALKED), (LOOK, self.behind >= BEHIND)];
        due.into_iter().find(|(bit, now)| *now && self.told & bit == 0).map(|(bit, _)| bit)
    }
}

/// The feature: the toasts, the `firsts` command, the snapshot fields.
pub(crate) struct Teach;

impl Feature for Teach {
    fn name(&self) -> &'static str {
        "firsts"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["firsts"]
    }

    /// `firsts reset`: nothing has been told (as a new game); `firsts hints on|off`: the page's
    /// switch; `firsts in <n>`: he has got into a vehicle with F `n` times.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        match args {
            ["reset", ..] => {
                let off = mine(cx.sim).off;
                *mine(cx.sim) = Firsts { off, ..Firsts::default() };
            }
            ["hints", v, ..] => mine(cx.sim).off = matches!(*v, "off" | "0"),
            ["in", n, ..] => mine(cx.sim).got_in = n.parse().unwrap_or(0),
            _ => {}
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["firsts", "first_hint", "firsts_new", "hints", "firsts_in"]
    }

    /// `firsts`: the controls told this game (`map,run,look`); `first_hint`: the last told;
    /// `firsts_new`: how many were told in this visit (not saved); `hints`: the page's switch;
    /// `firsts_in`: the times he has got into a vehicle with F.
    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        let f = of(sim);
        let told: Vec<&str> = HINTS.iter().filter(|h| f.told & h.0 != 0).map(|h| h.1).collect();
        format!(",\"firsts\":\"{}\",\"first_hint\":\"{}\",\"firsts_new\":{},\"hints\":{},\"firsts_in\":{}", told.join(","), f.last.replace('"', "'"), f.new, !f.off, f.got_in)
    }

    fn after_story(&mut self, cx: &mut Cx) {
        let (story, sim) = cx.split();
        let mut f = sim.parts.lend::<Firsts>();
        let dt = (sim.time - f.last_t).clamp(0.0, 0.1);
        f.last_t = sim.time;
        // (got in: on his way in with F last frame, sat in it now; a vehicle a scene or a
        // command puts him in is not counted)
        let him = sim.him();
        if f.getting_in && him.car.is_some() {
            f.got_in = f.got_in.saturating_add(1);
            if f.got_in <= LEARNT {
                // (saved soon: the count, and the prompt learnt, kept over a reload)
                sim.progress.stale();
            }
        }
        f.getting_in = him.boarding && him.car.is_none();
        if !f.off {
            if let Some(bit) = f.look(sim, story, dt) {
                let say = HINTS.iter().find(|h| h.0 == bit).map_or("", |h| h.2);
                f.told |= bit;
                f.last = say.to_string();
                f.new += 1;
                sim.show(Fx::Toast(say.to_string()));
                // (saved soon: it is not told again after a reload)
                sim.progress.stale();
            }
        }
        sim.parts.back(f);
    }
}
