//! "On home": a scene's long walk need not be walked (first-ten.md FT5, the author's answer to
//! its question 5). On a `go` stage he walks to with the controls (01's walk home from the bus
//! station, 1.26 km), when it was more than `LONG` metres off when he set off and he has been at it
//! `AFTER` seconds, the page offers it: stood still, Space held for `HOLD` seconds, the picture
//! dips to black (the story's own dip, `story/director/dip.rs`, as "ride on" has it), the clock
//! moves on by what the rest of the walk takes, and it comes back with him at the stage's mark,
//! where the scene goes on as if he had walked it. The scene's text, marks, lines and order are
//! as they were: only the walking is left out.
//!
//! Not offered in a vehicle or on a horse, with the police after him, within `NEAR` metres of
//! the mark, or with the rule `onhome` off (`compare.rs`; `?onhome=0`). While it is offered and
//! he stands still, Space does not jump him (it is the hold).
//!
//! Its state is its own, held here; it reads the story's stage by `StoryView::walk_to` and moves
//! him by `Cued::cue`, as a scene's own moves do.
use crate::feature::{Cx, Feature, Page, StoryView};
use crate::sim::{Cue, HimCue, Input, Known, Sim};

/// A walk this long when he sets off, metres as the crow flies, is offered (01's walk home is
/// 736 m so, 1.26 km by the streets; the plan's "over 800 m" was by the streets).
pub(crate) const LONG: f32 = 600.0;
/// Seconds into the walk before it is offered.
pub(crate) const AFTER: f32 = 30.0;
/// Seconds Space is held, stood still, before it goes.
pub(crate) const HOLD: f32 = 1.5;
/// Not offered this near the mark, metres.
const NEAR: f32 = 150.0;
/// Stood still: slower than this, m/s.
const STOOD: f32 = 0.4;
/// What the rest of the walk is reckoned at on the clock: his walk, m/s.
const WALK: f32 = 4.2;
/// Seconds the page says how, each time it comes to be offered (and whenever he stands still).
const SAY: f32 = 14.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Going {
    No,
    /// The picture is going out: at black he is put at this mark, facing this way.
    Out(f32, f32, f32),
    /// Put there: the picture is coming back.
    In,
}

/// The feature.
pub(crate) struct OnHome {
    /// The walk under way: its mark, how far it was when he set off, seconds at it.
    walk: Option<((f32, f32), f32, f32)>,
    /// Offered now: the metres left.
    offer: Option<f32>,
    held: f32,
    offered_t: f32,
    last_t: f32,
    going: Going,
    /// How many times it has taken him on.
    count: u32,
}

impl Default for OnHome {
    fn default() -> Self {
        OnHome { walk: None, offer: None, held: 0.0, offered_t: 0.0, last_t: 0.0, going: Going::No, count: 0 }
    }
}

impl OnHome {
    /// The walk he is on, counted on; offered if it is long, under way long enough and not done.
    fn look(&mut self, sim: &dyn Known, story: &dyn StoryView, dt: f32) -> Option<f32> {
        let Some((x, z, _)) = story.walk_to() else {
            self.walk = None;
            return None;
        };
        let him = sim.him();
        let left = (x - him.x).hypot(z - him.z);
        match &mut self.walk {
            Some((m, _, t)) if (m.0 - x).abs() < 0.5 && (m.1 - z).abs() < 0.5 => *t += dt,
            w => *w = Some(((x, z), left, 0.0)),
        }
        let (_, from, t) = self.walk?;
        let free = !him.dead && him.car.is_none() && matches!(sim.mount(), crate::sim::Mount::Foot) && sim.wanted() == 0 && !sim.shielded();
        (crate::compare::on(crate::compare::Rule::Onhome) && free && story.dip_black().is_none() && from > LONG && t >= AFTER && left > NEAR).then_some(left)
    }
}

impl Feature for OnHome {
    fn name(&self) -> &'static str {
        "onhome"
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["on_home", "on_home_hold", "on_homes"]
    }

    /// `on_home`: metres left of the walk it is offered on (0: not offered); `on_home_hold`: how
    /// far the hold has got, 0 to 1 (1 while it is taking him); `on_homes`: times it has.
    fn snapshot(&self, _sim: &Sim, _story: &dyn StoryView) -> String {
        let hold = if self.going == Going::No { (self.held / HOLD).min(1.0) } else { 1.0 };
        format!(",\"on_home\":{:.0},\"on_home_hold\":{:.2},\"on_homes\":{}", self.offer.unwrap_or(0.0), hold, self.count)
    }

    fn hud(&mut self, _cx: &mut Cx, page: &mut Page) {
        let say = match (self.going, self.offer) {
            (Going::No, Some(_)) if self.offered_t < SAY || self.held > 0.0 => "STAND STILL AND HOLD SPACE: ON HOME".to_string(),
            _ => String::new(),
        };
        let hold = if self.going == Going::No { (self.held / HOLD).min(1.0) } else { 0.0 };
        page.panel("onhome").str("say", &say).raw("hold", &format!("{hold:.2}"));
    }

    fn input(&mut self, cx: &mut Cx, inp: &mut Input) {
        let dt = (cx.sim.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = cx.sim.time;
        if self.going != Going::No {
            // (in the dark he does not walk off)
            (inp.fwd, inp.strafe, inp.sprint, inp.jump, inp.use_pressed, inp.fire) = (0.0, 0.0, false, false, false, false);
            return;
        }
        let (story, sim) = cx.split();
        let walk = story.walk_to();
        self.offer = self.look(sim, story, dt);
        let (Some(left), Some((x, z, _))) = (self.offer, walk) else {
            (self.held, self.offered_t) = (0.0, 0.0);
            return;
        };
        self.offered_t += dt;
        let stood = sim.him().speed < STOOD && inp.fwd.abs() < 0.1 && inp.strafe.abs() < 0.1;
        if !stood {
            self.held = 0.0;
            return;
        }
        // (stood with it offered, Space is the hold, not a jump; and it is said again)
        self.offered_t = self.offered_t.min(SAY - 4.0);
        let held = inp.jump;
        inp.jump = false;
        if !held {
            self.held = 0.0;
            return;
        }
        self.held += dt;
        if self.held >= HOLD {
            let hours = left / WALK / (60.0 * crate::daytime::MINUTES_PER_HOUR);
            if cx.dip(hours) {
                let (hx, hz) = (cx.sim.him().x, cx.sim.him().z);
                self.going = Going::Out(x, z, (x - hx).atan2(z - hz));
            }
            self.held = 0.0;
        }
    }

    fn after_story(&mut self, cx: &mut Cx) {
        match (self.going, cx.story().dip_black()) {
            (Going::Out(x, z, h), Some(true)) => {
                let mut sim = cx.sim.cued();
                sim.cue(Cue::Him(HimCue::Teleport { x, z, h }));
                sim.cue(Cue::Ground(x, z));
                sim.cue(Cue::CameraYaw(h));
                sim.cue(Cue::CameraBack);
                self.count += 1;
                self.offer = None;
                self.walk = None;
                self.going = Going::In;
            }
            // (the dip was cancelled, or is over)
            (Going::Out(..), None) | (Going::In, None) => self.going = Going::No,
            _ => {}
        }
    }
}
