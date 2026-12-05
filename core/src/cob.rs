//! Keeping the cob (`harness/tasks/horsemanship.md`, H6–H10): his own cob on the tether by the
//! varder, kept day to day by the game's clock (`cob/keep.rs`), and what that keeping earns.
//!
//! At the tether, on foot and with no scene under way, F does what the cob wants most (water from
//! the butt, hay from behind the varder, his peg moved to fresh grass, a brush over, his feet
//! picked out), each a few seconds of work with a pose; walking off leaves it undone. The
//! morning chores (`story/scenes/days-chores.txt`) fill his hay and water as they always did:
//! the hay they put down by him is counted here, the scene is not touched. Left alone he goes
//! "dull" and no further, and after two days with nothing from him Maureen sees to him, with no
//! line (`docs/STORY.md` rule 3; the author's answer to question 5).
//!
//! Its state is its own, kept with the world (`sim::Parts`: `of`, `mine`) so that the step can
//! count his work at a trot (`STEPS`), and saved (`KEPT`: `cb=`). Of the simulation it reads
//! `sim::Known` and the animals' own record of his cob; what it does to him goes in by `Cue`.
use crate::feature::{Cx, Feature, Page, StoryView};
use crate::gesture::{Perform, EXAMINE, SETDOWN};
use crate::sim::{Cue, HimCue, Input, Kept, Known, Phase, Sim, Step};

mod card;
mod feel;
mod keep;
pub(crate) use keep::{Act, Keep};

/// How near his cob he must stand for F to see to him, metres from its middle.
const REACH: f32 = 2.8;
/// Faster than this at the reins of his own trap is work (a trot is 5.6 m/s), m/s.
const WORKING: f32 = 4.5;
/// The gesture of a hand on the horse (`gesture::GESTURES`' "horse").
const HAND_ON: u8 = 12;

/// What each thing at the tether looks like and how long it takes: the gesture, its seconds,
/// whether a bale is in his arms for it, and the prompt for F.
fn how(a: Act) -> (u8, f32, bool, &'static str) {
    match a {
        Act::Water => (SETDOWN, 2.0, false, "F: WATER THE COB"),
        Act::Hay => (SETDOWN, 2.0, true, "F: HAY FOR THE COB"),
        Act::Peg => (EXAMINE, 4.8, false, "F: MOVE HIS PEG TO FRESH GRASS"),
        Act::Brush => (HAND_ON, 3.0, false, "F: BRUSH THE COB OVER"),
        Act::Feet => (EXAMINE, 4.8, false, "F: PICK OUT HIS FEET"),
    }
}

/// The keep, to read (nothing has happened yet: as a fresh game has it).
pub(crate) fn of(s: &dyn Known) -> &Keep {
    static FRESH: std::sync::OnceLock<Keep> = std::sync::OnceLock::new();
    s.parts().get::<Keep>().unwrap_or_else(|| FRESH.get_or_init(Keep::default))
}

/// The keep, to change: this file's, its commands' and the tests'.
pub(crate) fn mine(s: &mut Sim) -> &mut Keep {
    s.parts.own()
}

/// The keep in a save (`app::systems::KEPT`): `cb=`, once anything has happened to it.
pub(crate) const KEPT: Kept = Kept { key: "cb", save: |s| s.parts().get::<Keep>().map(Keep::save), load: |s, v| *mine(s) = Keep::load(v) };

/// The cob's system in the step (`app::systems::STEPS`): his work at the reins counted, and how
/// he goes in the shafts handed to the trap (`cob/feel.rs`).
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| work(s, dt))];

/// How his cob carries himself (H8, the rule `kept`; `beasts::HorseAnim::kept`): -1 to 1, by
/// where he stands on the scale and how far he trusts him; 0 in the middle, and with the rule
/// off (as every other horse).
pub(crate) fn carriage(s: &dyn Known) -> f32 {
    if !crate::compare::on(crate::compare::Rule::Kept) {
        return 0.0;
    }
    let k = of(s);
    (feel::level(k) * 0.5 + (k.trust - 0.5)).clamp(-1.0, 1.0)
}

/// His carriage at the floor of the scale (the least `carriage` gives).
#[cfg(test)]
pub(crate) const CARRIAGE_FLOOR: f32 = -0.5 + (keep::FIT_FLOOR - 0.5);

/// Seconds at a trot or faster at the reins of his own trap are the day's work.
fn work(s: &mut Sim, dt: f32) {
    let going = s.his_car().filter(|c| c.is_trap() && c.driver == crate::sim::Driver::Player).is_some_and(|c| c.fwd() > WORKING);
    if going {
        mine(s).worked += dt;
    }
    let feel = feel::of(of(s));
    *s.trap_feel_mut() = feel;
}

/// His cob where it stands on its tether, if it is there to be seen to: its place and heading,
/// and whether it has hay put down by it (the morning chores').
fn his_cob(s: &Sim) -> Option<(f32, f32, f32, bool)> {
    crate::animals::of(s).horses.iter().find(|h| h.spot.home && !h.away && h.led.is_none() && h.boxed.is_none()).map(|h| (h.x, h.z, h.h, h.feed.is_some()))
}

fn on_foot(s: &Sim) -> bool {
    let me = s.him();
    me.car.is_none() && !me.boarding && !me.dead && !me.down && !me.swim
}

/// The shell's side of it.
#[derive(Default)]
pub(crate) struct Cob {
    /// The hour last seen: its moves are the keep's hours.
    hour: Option<f32>,
    /// The game's time last seen (`Sim::time`), for the seconds of an act.
    last_t: f32,
    /// What he is doing at the tether, and for how long.
    act: Option<(Act, f32)>,
    /// What F would do now.
    offer: Option<Act>,
    /// The chores' hay by the cob has been counted.
    fed_seen: bool,
    /// Things done at the tether this game.
    count: u32,
    /// He was within `GREET` of his cob last frame; the keep's day the cob last nickered to him.
    near: bool,
    nickered: Option<u32>,
    /// The condition card up now and its seconds left; times it has come up this game.
    card: Option<(String, f32)>,
    cards: u32,
    /// He was at the tether last frame (within `CARD_NEAR`, until he is past `CARD_FAR`), up on
    /// his trap: each new arrival brings the card once.
    at_tether: bool,
    up: bool,
}

/// The card comes up when he comes within this of his cob, and again only once he has been
/// further than `CARD_FAR`.
const CARD_NEAR: f32 = 5.0;
const CARD_FAR: f32 = 10.0;

/// Walking up within this of his cob, the first time in a day, the cob nickers to him (H8).
const GREET: f32 = 6.0;

impl Cob {
    /// The keep's hours: the clock's move since the last frame, as long as it is the clock
    /// running (or a night's sleep, a ride on) and not a harness setting it back or far on.
    fn clock(&mut self, s: &mut Sim, hour: f32) {
        if let Some(was) = self.hour {
            let d = (hour - was).rem_euclid(24.0);
            if d > 0.0 && d < 12.0 {
                mine(s).pass(d);
            }
        }
        self.hour = Some(hour);
    }

    /// One frame of what he is doing at the tether: his pose, and the thing done at its end.
    fn acting(&mut self, s: &mut Sim, dt: f32) {
        let Some((a, t)) = self.act else { return };
        let (gesture, len, bale, _) = how(a);
        let t = t + dt;
        if his_cob(s).is_none() || !on_foot(s) {
            self.stop(s, bale);
            return;
        }
        if t >= len {
            mine(s).done(a);
            self.count += 1;
            self.stop(s, bale);
            return;
        }
        s.cued().cue(Cue::Him(HimCue::Perf(Perform { gesture, gesture_t: t, ..Default::default() })));
        self.act = Some((a, t));
    }

    fn start(&mut self, s: &mut Sim, a: Act) {
        let Some((x, z, ..)) = his_cob(s) else { return };
        let (gesture, _, bale, _) = how(a);
        let me = s.him();
        let mut c = s.cued();
        c.cue(Cue::Him(HimCue::Halt));
        c.cue(Cue::Him(HimCue::Face((x - me.x).atan2(z - me.z))));
        if bale {
            c.cue(Cue::Him(HimCue::Carry(true)));
        }
        c.cue(Cue::Him(HimCue::Perf(Perform { gesture, ..Default::default() })));
        self.act = Some((a, 0.0));
    }

    fn stop(&mut self, s: &mut Sim, bale: bool) {
        let mut c = s.cued();
        if bale {
            c.cue(Cue::Him(HimCue::Carry(false)));
        }
        c.cue(Cue::Him(HimCue::NoGesture));
        self.act = None;
    }

    /// The condition card (H10): up for `card::SHOWN` seconds on coming to the tether or getting
    /// up on his own trap, once each time, and never while a job's or the story's text is up.
    fn card(&mut self, s: &Sim, story: &dyn StoryView, dt: f32) {
        let me = s.him();
        let d = his_cob(s).map(|(x, z, ..)| (me.x - x).hypot(me.z - z));
        let at = on_foot(s) && d.is_some_and(|d| d < if self.at_tether { CARD_FAR } else { CARD_NEAR });
        let up = s.his_car().is_some_and(|c| c.is_trap() && c.driver == crate::sim::Driver::Player);
        let busy = story.active() || crate::jobs::on(s).is_some();
        if (at && !self.at_tether) || (up && !self.up) {
            if !busy {
                self.card = Some((card::words(of(s)), card::SHOWN));
                self.cards += 1;
            }
        }
        (self.at_tether, self.up) = (at, up);
        if let Some((_, t)) = self.card.as_mut() {
            *t -= dt;
        }
        if busy || self.card.as_ref().is_some_and(|c| c.1 <= 0.0) {
            self.card = None;
        }
    }

    /// Walking up to his cob, the first time in a day, the cob nickers to him (the rule `kept`).
    fn greet(&mut self, s: &mut Sim) {
        let me = s.him();
        let near = on_foot(s) && his_cob(s).is_some_and(|(x, z, ..)| (me.x - x).hypot(me.z - z) < GREET);
        let day = of(s).days;
        if near && !self.near && self.nickered != Some(day) && crate::compare::on(crate::compare::Rule::Kept) {
            self.nickered = Some(day);
            s.show(crate::sim::Fx::Sound { name: "nicker", vol: 0.8 });
        }
        self.near = near;
    }

    /// What F would do now: something the cob wants, him on foot by it, no scene under way.
    fn offered(&self, s: &Sim, story: &dyn StoryView) -> Option<Act> {
        if self.act.is_some() || story.active() || !on_foot(s) {
            return None;
        }
        let (x, z, ..) = his_cob(s)?;
        let me = s.him();
        ((me.x - x).hypot(me.z - z) < REACH).then(|| of(s).next()).flatten()
    }
}

/// The snapshot's fields (harness/docs/cob.md).
const SNAPSHOT_KEYS: &[&str] = &["cob_fed", "cob_water", "cob_grass", "cob_groomed", "cob_picked", "cob_feet_days", "cob_fit", "cob_trust", "cob_days", "cob_maureen", "cob_act", "cob_offer", "cob_done", "cob_dist", "cob_carriage", "cob_card", "cob_cards"];

impl Feature for Cob {
    fn name(&self) -> &'static str {
        "cob"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["cob"]
    }

    /// `cob <field> <v>` sets one (`fed water grass groomed picked fit trust feet_days
    /// worked`); `cob hours <h>`, `cob day [n]`: so many hours, or days, pass for the keep;
    /// `cob do <act>`: a thing at the tether done at once (`water hay peg brush feet`);
    /// `cob near [d]`: stood `d` m (1.8) from his cob, facing it; `cob reset`: as a fresh game.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let s = &mut *cx.sim;
        let num = |i: usize, d: f32| args.get(i).and_then(|v| v.parse::<f32>().ok()).unwrap_or(d);
        match args.first().copied().unwrap_or("") {
            "hours" => mine(s).pass(num(1, 1.0)),
            "day" => mine(s).pass(24.0 * num(1, 1.0)),
            "reset" => *mine(s) = Keep::default(),
            "do" => match args.get(1).and_then(|k| Act::by_key(k)) {
                Some(a) => mine(s).done(a),
                None => crate::js::error("cob do: water hay peg brush feet"),
            },
            "near" => {
                let Some((x, z, h, _)) = his_cob(s) else { return crate::js::error("cob near: his cob is not about") };
                let d = num(1, 1.8);
                // (at his shoulder, on the near side)
                let (px, pz) = (x + h.cos() * d, z - h.sin() * d);
                s.cued().cue(Cue::Him(HimCue::Teleport { x: px, z: pz, h: (x - px).atan2(z - pz) }));
            }
            f => {
                if !mine(s).set(f, num(1, 1.0)) {
                    crate::js::error(&format!("cob: no field {f}"));
                }
            }
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        let k = of(sim);
        let me = sim.him();
        let dist = his_cob(sim).map_or(-1.0, |(x, z, ..)| (me.x - x).hypot(me.z - z));
        format!(
            ",\"cob_fed\":{:.2},\"cob_water\":{:.2},\"cob_grass\":{:.2},\"cob_groomed\":{:.2},\"cob_picked\":{:.2},\"cob_feet_days\":{:.2},\"cob_fit\":{:.2},\"cob_trust\":{:.2},\"cob_days\":{},\"cob_maureen\":{},\"cob_act\":\"{}\",\"cob_offer\":\"{}\",\"cob_done\":{},\"cob_dist\":{:.1},\"cob_carriage\":{:.2},\"cob_card\":{},\"cob_cards\":{}",
            k.fed,
            k.water,
            k.grass,
            k.groomed,
            k.picked,
            k.feet_days,
            k.fit,
            k.trust,
            k.days,
            k.maureen,
            self.act.map_or("", |a| a.0.key()),
            self.offer.map_or("", |a| a.key()),
            self.count,
            dist,
            carriage(sim),
            crate::json::string(self.card.as_ref().map_or("", |c| c.0.as_str())),
            self.cards,
        )
    }

    /// The card (`cob` panel: its words, with the Romanes he knows, or empty).
    fn hud(&mut self, cx: &mut Cx, page: &mut Page) {
        let card = self.card.as_ref().map_or(String::new(), |c| cx.story().swap_hud(&c.0));
        page.panel("cob").str("card", &card);
    }

    fn input(&mut self, cx: &mut Cx, inp: &mut Input) {
        if self.act.is_some() {
            // at work: he stands to it; X leaves it
            if inp.cancel {
                let bale = self.act.is_some_and(|a| how(a.0).2);
                self.stop(cx.sim, bale);
                inp.cancel = false;
            }
            (inp.fwd, inp.strafe, inp.sprint, inp.jump, inp.use_pressed) = (0.0, 0.0, false, false, false);
            return;
        }
        if inp.use_pressed && on_foot(cx.sim) {
            if let Some(a) = self.offer {
                self.start(cx.sim, a);
                inp.use_pressed = false;
            }
        }
    }

    fn after_story(&mut self, cx: &mut Cx) {
        let dt = (cx.sim.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = cx.sim.time;
        let hour = *cx.hour;
        self.clock(cx.sim, hour);
        // the morning chores' hay and water put down by him
        let fed = his_cob(cx.sim).is_some_and(|c| c.3);
        if fed && !self.fed_seen {
            let k = mine(cx.sim);
            (k.fed, k.water) = (1.0, 1.0);
            k.cared();
        }
        self.fed_seen = fed;
        self.greet(cx.sim);
        self.acting(cx.sim, dt);
        let (story, sim) = cx.split();
        self.card(sim, story, dt);
        self.offer = self.offered(sim, story);
        if let Some(a) = self.offer {
            sim.prompt = how(a).3;
        }
    }
}

#[cfg(test)]
mod tests;
