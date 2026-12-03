//! "Till the fair": the days between Garbo's offer (03, "You've got till the fair") and the horse
//! fair (06), lived one at a time. A calendar (Monday, the day of the offer, to Thursday, the
//! fair on Friday) shown on the HUD ("Tuesday, three days till the fair"); each day offers three
//! things in any order or none: the morning's chores at the varder, a day's graft from the boards
//! (the game's own jobs), and an evening with Abraham (a lesson). It moves on when he sleeps at
//! the varder: F at the back of the wagon, a dip to black, the next morning.
//!
//! The hour runs on by itself (`daytime.rs`), so the day also moves on its own:
//! - At 17:00 the evening comes (`evening.<day>`), as going to bed does: 05 follows on Wednesday's.
//! - From 02:00 (`TIRED`) he is tired: the HUD says to get some sleep at the varder.
//! - At 05:00 (`DOZE`) the calendar turns, whatever he is doing (`calendar`, `turn_day`): it is
//!   the next day, its errands are offered, and nothing of his is touched. If he is on his own
//!   time he also dozes off where he is: a dip to black, and he wakes at the varder at seven,
//!   as if he had gone to bed; once the picture is back the narrator says a line (`days-night`,
//!   `dozed`). If he is not (in a scene, on a job, with the police after him, or down) he nods
//!   off as soon as he is, if that is before seven; after seven he has simply been up all night.
//!   A scene the calendar has made ready (05, 06) waits for a job in hand to end.
//! - The clock holds still for the story (`holds_clock`): a cut scene, a conversation, an `act`,
//!   a dip, and the whole of a scene that has a `time` (it is played at its hour; a scene with no
//!   `time` lets the day run on under it).
//!
//! The days are scenes and flags, no more:
//! - `days.on` (set when 04 is done) starts the calendar; `today.<day>` says which day it is (one
//!   at a time), `evening.<day>` that its evening has come (the hour has reached 17, or he has
//!   gone to bed), `days.out` that the days have run out (he has slept the last of them). Scenes
//!   wait on them with `needs`: 05 on Wednesday's evening, 06 for the days to run out.
//! - The things a day offers are `errand` scenes (`story/scenes/days-*.txt`): never begun on
//!   their own, offered while their `needs` hold (once a day: an errand done today is offered
//!   again tomorrow), within their `hours`, and begun with F on their `start` mark. One at a later
//!   hour (the evening with Abraham) begins under a dip to that hour.
//! - Hooks for what other scenes add: a scene that `needs` a flag the days set follows on as soon
//!   as it is set, with no scene playing (an evening's errand sets `hook.<...>` as it ends: a
//!   telling written as its own scene slots in after it with `needs flag:hook.<...>`).
//!
//! The regulars at the boards (G8): the board's neighbour greets him once a day with a line of
//! the `barks` scene (`days-neighbours`), said in passing as narration is (subtitles, the take
//! if it is recorded).
use super::*;

/// The days before the fair: (flag word, name, what the HUD says after the name).
pub(crate) const DAYS: [(&str, &str, &str); 4] = [
    ("mon", "Monday", "four days till the fair"),
    ("tue", "Tuesday", "three days till the fair"),
    ("wed", "Wednesday", "two days till the fair"),
    ("thu", "Thursday", "the fair's tomorrow"),
];

/// The day of the fair, once the days have run out.
const FAIR_DAY: &str = "Friday, the day of the fair";

/// The calendar has begun (04 sets it) and has run out (he slept the last day).
pub(super) const ON: &str = "days.on";
pub(super) const OUT: &str = "days.out";

/// The hour he wakes at; the hour the evening begins.
pub(super) const WAKE: f32 = 7.0;
const EVENING: f32 = 17.0;

/// The small hours: from `TIRED` he is told to get some sleep; still up at `DOZE`, he nods off.
pub(crate) const TIRED: f32 = 2.0;
pub(crate) const DOZE: f32 = 5.0;

/// What the HUD says under the clock (in the HUD's words: "wagon" is "varder" once he knows it).
const HINT_EVENING: &str = "Abraham's expecting you at the allotments";
const HINT_BED: &str = "Time to turn in at the wagon";
const HINT_TIRED: &str = "Get some sleep at the wagon";

/// The narrator's line when he wakes after nodding off (a `barks` scene's line: who, key).
const DOZED: (&str, &str) = ("narrator", "dozed");

/// How near, in metres, he stands to an errand's start, or to the bed, for F to begin it.
const REACH: f32 = 2.4;

/// Where he sleeps: a mark of the chores' scene (the foot of the varder's steps: `bed.rs`).
const BED: (&str, &str) = ("days-chores", "bed");

/// He can nod off where he is: on his own time, not on a job, not with the police after him, not
/// down (else he stays up until he is).
fn can_doze(sim: &dyn Known) -> bool {
    let p = sim.him();
    crate::jobs::on(sim).is_none() && sim.wanted() == 0 && !p.dead && !p.down
}

/// The flags the calendar sets (the checker counts them as set: `check::flags_set`).
pub(crate) fn calendar_flags() -> Vec<String> {
    let mut v = vec![OUT.to_string()];
    for (d, _, _) in DAYS {
        v.push(format!("today.{d}"));
        v.push(format!("evening.{d}"));
    }
    v
}

/// What F does where he stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Offer {
    /// Begin the errand (a scene index).
    Errand(usize),
    Bed,
}

/// The days' own state from frame to frame (what persists is in the story flags).
pub(super) struct Days {
    /// What F would do this frame.
    pub(super) at: Option<Offer>,
    /// F was pressed (taken from the input before the simulation saw it).
    press: bool,
    /// Harness `story want <errand|bed|board>`: where `story goto` takes him with no scene on.
    pub(super) want: Option<String>,
    /// ... and where that is.
    pub(super) want_at: Option<(f32, f32)>,
    /// A regular's greeting being said: (scene, line key, seconds left).
    bark: Option<(usize, String, f32)>,
    /// The regulars who have greeted him today.
    greeted: BTreeSet<String>,
    /// The board he stood at last frame.
    board: Option<usize>,
    /// Start marks worked out once: (scene, mark) to (x, z, heading).
    marks: BTreeMap<(usize, String), Option<(f32, f32, f32)>>,
    /// The hour as the calendar last saw it (below zero: not yet).
    seen: f32,
    /// The calendar turned at `DOZE` with him still up, and it is not yet `WAKE`: he nods off as
    /// soon as he can, and sleep now is the rest of this night (it does not turn the day again).
    unslept: bool,
    /// The clock ran the days out (`OUT`) with him still up: the fair's first scene follows on
    /// once he is free, though the days are over.
    fair: bool,
    /// He nodded off: the narrator's line is said once the picture is back.
    dozed: bool,
}

impl Default for Days {
    fn default() -> Self {
        Days { at: None, press: false, want: None, want_at: None, bark: None, greeted: BTreeSet::new(), board: None, marks: BTreeMap::new(), seen: -1.0, unslept: false, fair: false, dozed: false }
    }
}

impl Director {
    /// The days are being lived: after 04, before the days run out.
    pub(super) fn days_on(&self) -> bool {
        self.st.flags.contains(ON) && !self.st.flags.contains(OUT)
    }

    /// Which day it is (an index into `DAYS`).
    pub(super) fn today(&self) -> Option<usize> {
        DAYS.iter().position(|d| self.st.flags.contains(&format!("today.{}", d.0)))
    }

    /// The HUD's line: "Tuesday, three days till the fair" (none outside the days and once the
    /// fair is over).
    pub(crate) fn day_text(&self) -> Option<String> {
        if !self.st.flags.contains(ON) || self.st.done.contains("06-the-horse-fair") {
            return None;
        }
        if self.st.flags.contains(OUT) {
            return Some(FAIR_DAY.to_string());
        }
        self.today().map(|d| format!("{}, {}", DAYS[d].1, DAYS[d].2))
    }

    /// The story holds the time of day still: a cut scene, a conversation or an `act` has the
    /// controls, a dip is under way, or a scene with a `time` of its own is being played (it keeps
    /// its hour through its stages, however long they take). A scene with no `time` lets it run.
    pub(crate) fn holds_clock(&self) -> bool {
        self.control || self.dip.is_some() || self.run.as_ref().is_some_and(|r| story().scenes[r.sc].hour.is_some())
    }

    /// The line under the clock on the HUD, in play during the days: the evening's errand is
    /// waiting (Abraham), or it is evening and nothing is, so bed; in the small hours, sleep.
    pub(crate) fn day_hint(&self) -> Option<&'static str> {
        if !self.days_on() || self.run.is_some() || self.dip.is_some() || self.hour < 0.0 {
            return None;
        }
        let h = self.hour;
        if (TIRED..WAKE).contains(&h) {
            return Some(HINT_TIRED);
        }
        if h >= EVENING || h < TIRED {
            let abraham = (0..story().scenes.len()).any(|si| self.offered(si) && story().scenes[si].hour.is_some_and(|x| x >= EVENING));
            return Some(if abraham { HINT_EVENING } else { HINT_BED });
        }
        None
    }

    /// Whether a scene's `needs` all hold.
    pub(super) fn needs_met(&self, s: &Scene) -> bool {
        s.needs.iter().all(|(n, _)| match n {
            Need::Scene(id) => self.st.done.contains(id),
            Need::Flag(f) => self.st.flags.contains(f),
        })
    }

    /// An errand is offered now: its needs hold, not done today, within its hours.
    pub(super) fn offered(&self, si: usize) -> bool {
        let sc = &story().scenes[si];
        let hours = sc.hours.map_or(true, |(a, b)| self.hour < 0.0 || (self.hour >= a && self.hour < b));
        sc.errand && !self.st.done.contains(&sc.id) && hours && self.needs_met(sc)
    }

    /// A mark of a scene, in the world (worked out once).
    fn days_mark(&mut self, si: usize, mark: &str) -> Option<(f32, f32, f32)> {
        let key = (si, mark.to_string());
        if let Some(m) = self.days.marks.get(&key) {
            return *m;
        }
        let sc = &story().scenes[si];
        let m = sc.mark(mark).and_then(|m| {
            let p = sc.place(&m.place)?;
            let spot = places::find(&p.name).or_else(|| p.fallback.as_deref().and_then(places::find))?;
            let (x, z) = match m.frame {
                Frame::Front => spot.front(m.a, m.b),
                Frame::Centre => (spot.cx + m.a, spot.cz + m.b),
            };
            Some((x, z, spot.heading()))
        });
        self.days.marks.insert(key, m);
        m
    }

    fn errand_start(&mut self, si: usize) -> Option<(f32, f32, f32)> {
        let m = match &story().scenes[si].start {
            Some(Start::At(m) | Start::Teleport(m)) => m.clone(),
            None => return None,
        };
        self.days_mark(si, &m)
    }

    fn bed(&mut self) -> Option<(f32, f32, f32)> {
        let si = story().scene_index(BED.0)?;
        self.days_mark(si, BED.1)
    }

    /// Before the simulation: F at an errand's place or the bed is theirs, not the board's or
    /// the trap's.
    pub(super) fn days_input(&mut self, inp: &mut Input) {
        self.days.press = false;
        if !self.control && self.run.is_none() && self.days.at.is_some() && inp.use_pressed {
            self.days.press = true;
            inp.use_pressed = false;
        }
    }

    /// Every frame, whatever the story is doing: the calendar turns when the clock comes to
    /// `DOZE` (05:00), so a day can never be lost to what he happened to be at. Only the clock's
    /// own running counts (a step of an hour at most): an hour set by a scene, a dip or the
    /// harness is not the night passing, and the night he sleeps through turns it itself (`night`).
    pub(super) fn calendar(&mut self, sim: &mut Cued) {
        let was = std::mem::replace(&mut self.days.seen, self.hour);
        if self.run.is_some() {
            self.days.fair = false;
        }
        if !(DOZE..WAKE).contains(&self.hour) {
            self.days.unslept = false;
        }
        if self.days_on() && was >= 0.0 && was < DOZE && self.hour >= DOZE && self.hour - was <= 1.0 && self.today().is_some() {
            self.turn_day(sim);
            self.days.unslept = true;
            self.days.fair = self.st.flags.contains(OUT);
        }
    }

    /// The calendar moves on a day: the evening of the day that is over has come (for whatever
    /// waits on it), today is the next day, or the days have run out; the errands are offered
    /// again and the regulars greet him again. Nothing else is touched: where he is, the hour,
    /// a job in hand.
    fn turn_day(&mut self, sim: &mut Cued) {
        let Some(d) = self.today() else { return };
        self.st.flags.insert(format!("evening.{}", DAYS[d].0));
        self.st.flags.remove(&format!("today.{}", DAYS[d].0));
        match DAYS.get(d + 1) {
            Some(next) => {
                self.st.flags.insert(format!("today.{}", next.0));
            }
            None => {
                self.st.flags.insert(OUT.to_string());
            }
        }
        let errands: Vec<String> = story().scenes.iter().filter(|s| s.errand).map(|s| s.id.clone()).collect();
        for id in errands {
            self.st.done.remove(&id);
        }
        self.days.greeted.clear();
        sim.cue(Cue::StoryMoved);
    }

    /// Each frame with no scene playing: the evening, what is offered where he stands, F, a
    /// scene the day has made ready, nodding off, the regulars' greetings.
    pub(super) fn days_tick(&mut self, sim: &mut Cued, dt: f32) {
        self.bark_tick(sim, dt);
        let press = std::mem::take(&mut self.days.press);
        self.days.at = None;
        if self.days.dozed && self.dip.is_none() && self.run.is_none() {
            // (awake at the varder, the picture back: the narrator's line, said in passing)
            self.days.dozed = false;
            sim.cue(Cue::Bark(DOZED.0, DOZED.1));
        }
        let on = self.days_on();
        if !(on || self.days.fair) || self.dip.is_some() || self.run.is_some() {
            return;
        }
        if on {
            // the first day is the day of the offer
            if self.today().is_none() {
                self.st.flags.insert(format!("today.{}", DAYS[0].0));
                sim.cue(Cue::StoryMoved);
            }
            let d = self.today().unwrap_or(0);
            if self.hour >= EVENING || (0.0..4.0).contains(&self.hour) {
                if self.st.flags.insert(format!("evening.{}", DAYS[d].0)) {
                    sim.cue(Cue::StoryMoved);
                }
            }
        }
        // still up when the calendar turned at `DOZE`, and on his own time: he nods off where he
        // is (no going up into the varder; he wakes there, and a scene the new day has made
        // ready begins under the same dip: `night`)
        if self.days.unslept && can_doze(&**sim) {
            self.days.dozed = true;
            self.dip_to(None, true);
            return;
        }
        // a scene the day has made ready (05 on its evening; a telling after a lesson; 06 when
        // the days have run out): once a job in hand is done, never across it
        if crate::jobs::on(&**sim).is_none() {
            if let Some(s) = self.next_scene() {
                let id = s.id.clone();
                self.days.fair = false;
                self.follow_on(sim, &id);
                return;
            }
        }
        if !on {
            return;
        }
        // F where he stands: an errand's start, or the bed
        let p = sim.him();
        if p.car.is_some() || p.dead || p.down || crate::jobs::on(&**sim).is_some() {
            return;
        }
        let (px, pz) = (p.x, p.z);
        let near = |m: Option<(f32, f32, f32)>| m.is_some_and(|m| (m.0 - px).hypot(m.1 - pz) < REACH);
        for si in 0..story().scenes.len() {
            if self.offered(si) && near(self.errand_start(si)) {
                self.days.at = Some(Offer::Errand(si));
                break;
            }
        }
        if self.days.at.is_none() && near(self.bed()) {
            self.days.at = Some(Offer::Bed);
        }
        match self.days.at {
            Some(Offer::Errand(si)) => {
                sim.cue(Cue::Prompt(story().scenes[si].title.as_str()));
            }
            Some(Offer::Bed) => {
                sim.cue(Cue::Prompt(if self.hour >= EVENING || self.hour < 4.0 || self.days.unslept { "Turn in for the night" } else { "Turn in early: on to tomorrow" }));
            }
            None => {}
        }
        if press {
            match self.days.at {
                Some(Offer::Errand(si)) => self.begin_errand(sim, si),
                Some(Offer::Bed) => self.sleep(),
                None => {}
            }
        }
    }

    /// Begins an errand where he stands: at once, or under a dip when it is at a later hour
    /// (the evening with Abraham). Never back to an earlier hour.
    pub(crate) fn begin_errand(&mut self, sim: &mut Cued, si: usize) {
        let sc = &story().scenes[si];
        let later = sc.hour.is_some_and(|h| self.hour >= 0.0 && h - self.hour > 0.25);
        if later {
            self.dip_to(Some(sc.id.clone()), false);
        } else {
            let id = sc.id.clone();
            self.start(sim, &id, false);
        }
    }

    /// He goes to bed: up into the varder (`bed.rs`), then a dip to black, and the night passes
    /// under it (`night`).
    pub(crate) fn sleep(&mut self) {
        if self.days_on() && self.dip.is_none() && self.run.is_none() && !self.in_bed() {
            self.turn_in();
        }
    }

    /// At black, asleep: the evening comes first if a scene waits on it (05 on Wednesday);
    /// otherwise it is the next morning, at the varder, with the day's errands offered again,
    /// or, the days run out, the fair (06). Asleep after the calendar has already turned at
    /// `DOZE` (`unslept`), it is the rest of that night: the morning of the day it already is.
    pub(super) fn night(&mut self, sim: &mut Cued) {
        if !std::mem::take(&mut self.days.unslept) {
            let Some(d) = self.today() else { return };
            self.st.flags.insert(format!("evening.{}", DAYS[d].0));
            if let Some(s) = self.next_scene() {
                let id = s.id.clone();
                self.start_at(sim, &id, false, true);
                return;
            }
            self.turn_day(sim);
        }
        self.days.fair = false;
        self.out.push(Out::Hour(WAKE));
        self.hour = WAKE;
        // out of the varder and down its steps, facing the green (`bed.rs`)
        self.wake_at_varder(sim);
        sim.cue(Cue::StoryMoved);
        if let Some(s) = self.next_scene() {
            let id = s.id.clone();
            self.start_at(sim, &id, false, true);
        }
    }

    /// `story days <day>` (harness): the calendar on that day, in the morning at the varder,
    /// with 01 to 04 done as if played.
    pub(crate) fn set_day(&mut self, sim: &mut Cued, day: &str) {
        let Some(d) = DAYS.iter().position(|x| x.0 == day) else {
            self.errors.push(format!("no day {day}"));
            return;
        };
        self.stop(sim);
        for id in ["01-out", "02-the-green", "03-graft", "04-the-old-man"] {
            if let Some(sc) = story().scene(id) {
                if self.st.done.insert(id.to_string()) {
                    for e in sc.done.clone() {
                        self.apply(sim, &e);
                    }
                }
            }
        }
        self.st.flags.retain(|f| !f.starts_with("today.") && f != OUT);
        self.st.flags.insert(ON.to_string());
        self.st.flags.insert(format!("today.{day}"));
        for (k, x) in DAYS.iter().enumerate() {
            if k < d {
                self.st.flags.insert(format!("evening.{}", x.0));
            } else {
                self.st.flags.remove(&format!("evening.{}", x.0));
            }
        }
        self.out.push(Out::Hour(WAKE));
        self.hour = WAKE;
        (self.days.unslept, self.days.fair, self.days.dozed, self.days.seen) = (false, false, false, -1.0);
        if let Some((x, z, h)) = self.bed() {
            teleport(sim, x, z, h);
        }
        self.settle = true;
        sim.cue(Cue::StoryMoved);
    }

    /// `story want <errand|bed|board>` (the harness): where `story goto` takes him with no
    /// scene on (the playthrough walks there and presses F, as a player would).
    pub(crate) fn set_want(&mut self, sim: &dyn Known, w: &str) {
        let at = match w {
            "" | "none" => None,
            "bed" => self.bed().map(|m| (m.0, m.1)),
            "board" => Some(crate::jobs::nearest_board(sim)),
            id => story().scene_index(id).and_then(|si| self.errand_start(si)).map(|m| (m.0, m.1)),
        };
        if at.is_none() && !matches!(w, "" | "none") {
            self.errors.push(format!("story want: nowhere called {w}"));
        }
        self.days.want = at.map(|_| w.to_string());
        self.days.want_at = at;
    }

    // ------------------------------------------------------------------ the regulars

    /// A board he has just stepped up to: its regular greets him, once a day.
    fn bark_tick(&mut self, sim: &mut Cued, dt: f32) {
        if let Some(b) = self.days.bark.as_mut() {
            b.2 -= dt;
            if b.2 <= 0.0 {
                self.days.bark = None;
            }
        }
        // somebody in the world asking to say a line in passing (the lads on the recs,
        // `scramblers.rs`): the line of that key in the `barks` scene with their dialogue
        if let Some((who, key)) = sim.cue(Cue::Barks).bark() {
            if self.run.is_none() && self.dip.is_none() && self.days.bark.is_none() {
                let found = story().scenes.iter().enumerate().filter(|(_, s)| s.barks).find_map(|(si, s)| {
                    let dl = s.dialogue(who)?;
                    dl.items.iter().find_map(|it| match it {
                        DItem::Line(l) if l.key == key => Some((si, l)),
                        _ => None,
                    })
                });
                if let Some((si, l)) = found {
                    let take = story().scenes[si].take_id(&l.key);
                    let secs = self.takes.get(&take).copied().unwrap_or_else(|| line_secs(&l.text));
                    self.out.push(Out::Voice(take));
                    self.days.bark = Some((si, l.key.clone(), secs));
                }
            }
        }
        let at = crate::jobs::of(&**sim).at_board;
        if at == self.days.board {
            return;
        }
        self.days.board = at;
        let Some(k) = at else { return };
        if self.run.is_some() || self.dip.is_some() || self.days.bark.is_some() {
            return;
        }
        let Some(who) = crate::jobs::regular(k) else { return };
        if !self.days.greeted.insert(who.to_string()) {
            return;
        }
        // (the `barks` scene that has their dialogue: the regulars' is `days-neighbours`)
        let Some((si, dl)) = story().scenes.iter().enumerate().filter(|(_, s)| s.barks).find_map(|(si, s)| s.dialogue(who).map(|d| (si, d))) else { return };
        let sc = &story().scenes[si];
        let line = dl.items.iter().find_map(|it| match it {
            DItem::Line(l) if self.st.holds(&l.cond) => Some(l),
            _ => None,
        });
        let Some(l) = line else { return };
        let take = sc.take_id(&l.key);
        let secs = self.takes.get(&take).copied().unwrap_or_else(|| line_secs(&l.text));
        self.out.push(Out::Voice(take));
        self.days.bark = Some((si, l.key.clone(), secs));
    }

    /// The greeting being said, for the page: (speaker, text).
    pub(super) fn bark_line(&self) -> Option<&'static Line> {
        let (si, key, _) = self.days.bark.as_ref()?;
        story().scenes[*si].line_by_key(key)
    }

    /// The days' snapshot fields (a JSON fragment starting with a comma).
    pub(super) fn days_snapshot(&self) -> String {
        let esc = |s: &str| s.replace('\\', "").replace('"', "'");
        let day = if self.st.flags.contains(OUT) { "fair".to_string() } else { self.today().filter(|_| self.st.flags.contains(ON)).map(|d| DAYS[d].0.to_string()).unwrap_or_default() };
        let offer = match self.days.at {
            Some(Offer::Errand(si)) => story().scenes[si].id.clone(),
            Some(Offer::Bed) => "bed".into(),
            None => String::new(),
        };
        let offers: Vec<&str> = if self.days_on() { (0..story().scenes.len()).filter(|si| self.offered(*si)).map(|si| story().scenes[si].id.as_str()).collect() } else { vec![] };
        format!(
            ",\"story_day\":\"{}\",\"story_daytext\":\"{}\",\"story_offer\":\"{}\",\"story_offers\":\"{}\",\"story_want\":\"{}\",\"story_want_x\":{:.1},\"story_want_z\":{:.1},\"story_bark\":\"{}\"",
            day,
            esc(&self.day_text().unwrap_or_default()),
            offer,
            offers.join(","),
            self.days.want.clone().unwrap_or_default(),
            self.days.want_at.map_or(0.0, |w| w.0),
            self.days.want_at.map_or(0.0, |w| w.1),
            self.days.bark.as_ref().map(|b| b.1.clone()).unwrap_or_default()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daytime::DayClock;

    fn with(flags: &[&str]) -> Director {
        let mut d = Director::default();
        d.st.flags.extend(flags.iter().map(|f| f.to_string()));
        d
    }

    /// The HUD's day: nothing before the days begin, the day and how long till the fair while
    /// they run, the fair's own day once they are out, nothing once the fair is over; and the
    /// checker knows every flag the calendar sets.
    #[test]
    fn the_hud_says_the_day_and_how_long_till_the_fair() {
        assert_eq!(with(&["today.tue"]).day_text(), None);
        assert_eq!(with(&[ON, "today.tue"]).day_text().as_deref(), Some("Tuesday, three days till the fair"));
        assert_eq!(with(&[ON, "today.mon"]).day_text().as_deref(), Some("Monday, four days till the fair"));
        assert_eq!(with(&[ON, OUT, "today.thu"]).day_text().as_deref(), Some(FAIR_DAY));
        let mut over = with(&[ON, OUT]);
        over.st.done.insert("06-the-horse-fair".into());
        assert_eq!(over.day_text(), None);
        assert!(with(&[ON]).days_on() && !with(&[ON, OUT]).days_on() && !with(&[]).days_on());
        assert_eq!(with(&[ON, "today.wed"]).today(), Some(2));
        let cal = calendar_flags();
        for (d, _, _) in DAYS {
            assert!(cal.contains(&format!("today.{d}")) && cal.contains(&format!("evening.{d}")));
        }
        assert!(cal.contains(&OUT.to_string()));
    }

    /// The story's errands are offered while their needs hold, once a day, within their hours;
    /// each starts on a mark the town has, and so does the bed.
    #[test]
    fn the_errands_are_offered_on_their_days_and_start_on_the_map() {
        let s = story();
        let si = |id: &str| s.scene_index(id).unwrap();
        let mut d = with(&[ON, "today.tue"]);
        d.st.done.insert("04-the-old-man".into());
        d.hour = 10.0;
        assert!(d.offered(si("days-tue")) && !d.offered(si("days-wed")) && d.offered(si("days-chores")));
        d.hour = 18.0;
        assert!(!d.offered(si("days-chores")), "the chores offered after their hours");
        d.st.done.insert("days-tue".into());
        assert!(!d.offered(si("days-tue")), "an errand done today offered again");
        assert!(!d.offered(si("days-neighbours")) && !d.offered(si("04-the-old-man")), "not an errand");
        let errands: Vec<usize> = (0..s.scenes.len()).filter(|i| s.scenes[*i].errand).collect();
        assert!(errands.len() >= 4);
        for i in errands {
            assert!(d.errand_start(i).is_some(), "errand {} starts off the map", s.scenes[i].id);
        }
        assert!(d.bed().is_some(), "no bed");
        // to bed (up into the varder, then a dip), but only while the days run
        let mut idle = with(&[]);
        idle.sleep();
        assert!(idle.dip.is_none() && !idle.in_bed());
        let mut tired = with(&[ON, "today.mon"]);
        tired.sleep();
        assert!(tired.in_bed());
    }

    const DT: f32 = 1.0 / 30.0;

    /// Runs the director and the game with the time of day running as the shell runs it
    /// (`App::frame`): held while the story holds it, a scene's hour taken after it.
    fn clocked(d: &mut Director, sim: &mut Sim, clock: DayClock, secs: f32) {
        for _ in 0..(secs / DT).round() as usize {
            sim.step(&Input::default(), DT);
            d.update(&mut sim.cued(), DT);
            d.hour = DayClock { held: d.holds_clock(), ..clock }.advance(d.hour, DT);
            for o in std::mem::take(&mut d.out) {
                match o {
                    Out::Hour(h) => d.hour = h.rem_euclid(24.0),
                    Out::Clock(h) => d.hour = (d.hour + h).rem_euclid(24.0),
                    _ => {}
                }
            }
        }
    }

    /// Runs until `done` holds, or panics after `secs`.
    fn clocked_until(d: &mut Director, sim: &mut Sim, clock: DayClock, secs: f32, what: &str, done: impl Fn(&Director) -> bool) {
        for _ in 0..(secs / 0.1) as usize {
            if done(d) {
                return;
            }
            clocked(d, sim, clock, 0.1);
        }
        panic!("{what}: not in {secs} s, at {:.2}: {}", d.hour, d.snapshot());
    }

    /// The day moves on by the clock alone (x60: an hour every two seconds): the evening comes at
    /// 17:00 (the HUD says bed, with no evening's errand on a Monday); on Wednesday it brings 05,
    /// whose hour the clock holds while it plays; in the small hours he is told to sleep, and
    /// still up at 05:00 he nods off and wakes at the varder at 07:00 the next day, the
    /// narrator's line said once the picture is back.
    #[test]
    fn the_clock_brings_the_evening_the_small_hours_and_the_next_morning() {
        let fast = DayClock { speed: 60.0, ..Default::default() };
        let mut sim = Sim::new(20269);
        let mut d = with(&[]);
        d.hour = 12.0;
        d.set_day(&mut sim.cued(), "mon");
        clocked(&mut d, &mut sim, DayClock { running: false, ..fast }, 0.2);
        assert_eq!(d.hour, WAKE, "the clock ran while stopped");
        assert_eq!(d.day_hint(), None, "a hint in the morning");
        // Monday: to the evening by the clock
        d.hour = 16.8;
        clocked_until(&mut d, &mut sim, fast, 2.0, "Monday's evening", |d| d.st.flags.contains("evening.mon"));
        assert!(d.hour >= EVENING && d.hour < EVENING + 0.1, "the evening came at {}", d.hour);
        assert_eq!(d.day_hint(), Some(HINT_BED));
        // Tuesday: the evening's errand waits (Abraham), and the small hours
        d.set_day(&mut sim.cued(), "tue");
        // (the morning the jump set, taken as the shell takes it, before the hour is set again)
        clocked(&mut d, &mut sim, fast, DT);
        d.hour = 17.5;
        clocked(&mut d, &mut sim, fast, 0.2);
        assert_eq!(d.day_hint(), Some(HINT_EVENING), "at {}: {}", d.hour, d.snapshot());
        d.hour = 1.8;
        clocked_until(&mut d, &mut sim, fast, 2.0, "tired", |d| d.day_hint() == Some(HINT_TIRED));
        assert!(d.today() == Some(1) && d.dip.is_none(), "asleep before five");
        clocked_until(&mut d, &mut sim, fast, 8.0, "nodding off", |d| d.dip.is_some());
        assert!((DOZE..DOZE + 0.1).contains(&d.hour), "nodded off at {}", d.hour);
        clocked_until(&mut d, &mut sim, fast, 6.0, "the next morning", |d| d.dip.is_none());
        assert_eq!(d.today(), Some(2), "not Wednesday after nodding off");
        assert!((d.hour - WAKE).abs() < 0.05, "woke at {}", d.hour);
        let bed = d.bed().unwrap();
        assert!((sim.him().x - bed.0).hypot(sim.him().z - bed.1) < 1.0, "not at the varder");
        // (out of the varder and down its steps first: `bed.rs`)
        clocked_until(&mut d, &mut sim, fast, 8.0, "up and out", |d| !d.in_bed());
        clocked(&mut d, &mut sim, fast, 0.2);
        assert_eq!(field(&d, "story_bark"), DOZED.1, "no narration on waking: {}", d.snapshot());
        // Wednesday's evening by the clock brings 05, at its hour, which holds while it plays
        d.hour = 16.9;
        clocked_until(&mut d, &mut sim, fast, 10.0, "05 on Wednesday's evening", |d| d.scene_id() == Some("05-crossing-over"));
        let at = d.hour;
        clocked(&mut d, &mut sim, fast, 2.0);
        assert!(d.holds_clock() && d.hour == at, "05's hour moved from {at} to {}", d.hour);
        assert!(d.errors.is_empty(), "{:?}", d.errors);
    }

    /// A Monday in the days, at the varder, the clock about to come to five in the morning.
    fn before_five(day: &str) -> (Sim, Director) {
        let mut sim = Sim::new(20269);
        let mut d = with(&[]);
        d.hour = 12.0;
        d.set_day(&mut sim.cued(), day);
        // (Thursday: Wednesday's evening has been, and 05 with it)
        if day == "thu" {
            d.st.done.insert("05-crossing-over".into());
        }
        clocked(&mut d, &mut sim, DayClock { running: false, ..Default::default() }, 0.2);
        d.hour = DOZE - 0.1;
        (sim, d)
    }

    /// It is the day after `was`, with that day's errands offered (the morning's chores, and the
    /// evening with Abraham when the day has one).
    fn the_next_day_is_offered(d: &Director, was: usize, what: &str) {
        assert_eq!(d.today(), Some(was + 1), "{what}: the calendar did not turn: {}", d.snapshot());
        assert!(d.st.flags.contains(&format!("evening.{}", DAYS[was].0)), "{what}: the day turned without its evening");
        let offers = field(d, "story_offers");
        assert!(offers.contains(&format!("days-{}", DAYS[was + 1].0)), "{what}: {}'s evening not offered: {offers}", DAYS[was + 1].1);
        if (5.0..17.0).contains(&d.hour) {
            assert!(offers.contains("days-chores"), "{what}: the chores not offered at {}: {offers}", d.hour);
        }
    }

    /// P64: the calendar turns at five whatever he is doing. On a job across 05:00 the day
    /// turns there and then, the job is left alone (no dip, he is not moved) and the new day's
    /// errands are offered; when the job ends before seven he nods off and wakes at the varder
    /// the same day (not a day on); when it ends after seven he has simply been up all night,
    /// and going to bed in between is the rest of that night, not another day.
    #[test]
    fn on_a_job_at_five_the_day_turns_and_the_job_goes_on() {
        let fast = DayClock { speed: 60.0, ..Default::default() };
        // the job ends at half past five: he nods off then
        let (mut sim, mut d) = before_five("mon");
        assert!(crate::jobs::with(&mut sim, |j, s| j.job_start(s, JobKind::Hay, 1, None)), "no hay job");
        let at = (sim.him().x, sim.him().z);
        clocked_until(&mut d, &mut sim, fast, 2.0, "five on a job", |d| d.hour >= DOZE);
        clocked(&mut d, &mut sim, fast, 0.5);
        the_next_day_is_offered(&d, 0, "on a job");
        assert!(d.dip.is_none() && crate::jobs::of(&sim).active.is_some(), "the job was cut short at five");
        assert!((sim.him().x - at.0).hypot(sim.him().z - at.1) < 1.0, "he was moved off his job");
        assert_eq!(field(&d, "story_offer"), "", "something offered him in the middle of a job");
        crate::jobs::with(&mut sim, |j, s| j.job_cancel(s));
        clocked_until(&mut d, &mut sim, fast, 2.0, "nodding off once the job is over", |d| d.dip.is_some());
        clocked_until(&mut d, &mut sim, fast, 6.0, "the morning", |d| d.dip.is_none());
        assert!((d.hour - WAKE).abs() < 0.05, "woke at {}", d.hour);
        the_next_day_is_offered(&d, 0, "after the doze");
        let bed = d.bed().unwrap();
        assert!((sim.him().x - bed.0).hypot(sim.him().z - bed.1) < 1.0, "not at the varder");
        // the job ends at nine: no doze, Tuesday all the same, and Tuesday's night brings Wednesday
        let (mut sim, mut d) = before_five("mon");
        assert!(crate::jobs::with(&mut sim, |j, s| j.job_start(s, JobKind::Hay, 1, None)));
        clocked_until(&mut d, &mut sim, fast, 10.0, "nine on a job", |d| d.hour >= 9.0);
        assert!(d.dip.is_none() && crate::jobs::of(&sim).active.is_some());
        crate::jobs::with(&mut sim, |j, s| j.job_cancel(s));
        clocked(&mut d, &mut sim, fast, 1.0);
        assert!(d.dip.is_none() && !d.in_bed(), "put to bed at {}", d.hour);
        the_next_day_is_offered(&d, 0, "up all night on a job");
        d.hour = DOZE - 0.1;
        clocked_until(&mut d, &mut sim, fast, 12.0, "Wednesday morning", |d| d.today() == Some(2) && d.dip.is_none() && !d.in_bed());
        // to bed at six with the day already turned at five: the rest of that night, not Wednesday
        let (mut sim, mut d) = before_five("mon");
        assert!(crate::jobs::with(&mut sim, |j, s| j.job_start(s, JobKind::Hay, 1, None)));
        clocked_until(&mut d, &mut sim, fast, 2.0, "five on a job", |d| d.hour >= DOZE + 0.2);
        // (wanted, so that he does not nod off of himself when the job ends)
        sim.heat.level = 1;
        crate::jobs::with(&mut sim, |j, s| j.job_cancel(s));
        d.sleep();
        sim.heat.level = 0;
        clocked_until(&mut d, &mut sim, fast, 14.0, "up again", |d| d.dip.is_none() && !d.in_bed() && (d.hour - WAKE).abs() < 0.5);
        the_next_day_is_offered(&d, 0, "to bed after five");
        assert!(d.errors.is_empty(), "{:?}", d.errors);
    }

    /// P64: awake all night on foot, or sat in a motor, he nods off at five where he is and
    /// wakes on his feet at the varder at seven the next day; wanted or down at five the day
    /// turns all the same, and he sleeps when he can.
    #[test]
    fn awake_all_night_on_foot_or_in_a_motor_the_next_day_comes() {
        let fast = DayClock { speed: 60.0, ..Default::default() };
        for how in ["on foot", "in a motor", "wanted", "down"] {
            let (mut sim, mut d) = before_five("tue");
            match how {
                "in a motor" => {
                    let (x, z, h) = (sim.him().x, sim.him().z, sim.him().heading);
                    sim.spawn_car(CarKind::Hatch, x + 3.0, z, h, 0);
                    sim.mount_nearest();
                    assert!(sim.him().car.is_some());
                }
                "wanted" => sim.heat.level = 2,
                "down" => sim.rig().him.dead = true,
                _ => {}
            }
            clocked_until(&mut d, &mut sim, fast, 2.0, how, |d| d.hour >= DOZE);
            clocked(&mut d, &mut sim, fast, 0.2);
            the_next_day_is_offered(&d, 1, how);
            if matches!(how, "wanted" | "down") {
                assert!(d.dip.is_none(), "{how}: he nodded off");
                sim.heat.level = 0;
                sim.rig().him.dead = false;
            }
            clocked_until(&mut d, &mut sim, fast, 3.0, how, |d| d.dip.is_some());
            clocked_until(&mut d, &mut sim, fast, 14.0, how, |d| d.dip.is_none() && !d.in_bed());
            assert!((d.hour - WAKE).abs() < 0.3, "{how}: up at {}", d.hour);
            the_next_day_is_offered(&d, 1, how);
            let bed = d.bed().unwrap();
            assert!(sim.him().car.is_none() && (sim.him().x - bed.0).hypot(sim.him().z - bed.1) < 3.0, "{how}: not on his feet at the varder");
            assert!(d.errors.is_empty(), "{how}: {:?}", d.errors);
        }
    }

    /// P64: a conversation holds the clock (it cannot come to five while he talks), and the day
    /// turns as soon as it lets go; a line said over play (the chores' last, the clock running)
    /// does not hold it, and the day turns in the middle of the line, the scene playing on.
    #[test]
    fn in_the_middle_of_a_line_the_day_turns() {
        let fast = DayClock { speed: 60.0, ..Default::default() };
        // the chores' narration, spoken over play, across five o'clock
        let (mut sim, mut d) = before_five("mon");
        assert!(d.start(&mut sim.cued(), "days-chores", false), "{:?}", d.errors);
        for _ in 0..40 {
            if field(&d, "story_mode") == "narrate" {
                break;
            }
            d.skip(&mut sim.cued());
            d.update(&mut sim.cued(), DT);
        }
        assert_eq!(field(&d, "story_mode"), "narrate", "{}", d.snapshot());
        d.hour = DOZE - 0.02;
        clocked(&mut d, &mut sim, fast, 0.2);
        assert_eq!(d.scene_id(), Some("days-chores"), "the scene was cut short");
        assert!(d.hour >= DOZE && d.today() == Some(1), "the day did not turn in the middle of a line: {}", d.snapshot());
        assert!(d.dip.is_none(), "he nodded off in the middle of a scene");
        clocked_until(&mut d, &mut sim, fast, 30.0, "the chores over and the night's doze", |d| d.scene_id().is_none() && d.dip.is_none() && !d.in_bed() && d.hour >= WAKE);
        assert!(field(&d, "story_offers").contains("days-tue"), "Tuesday's evening not offered: {}", d.snapshot());
        assert_eq!(d.today(), Some(1));
        // a conversation has the controls: the clock is held at a minute to five through it
        let (mut sim, mut d) = before_five("mon");
        d.hour = DOZE - 0.02;
        d.control = true;
        assert!(d.holds_clock());
        let at = d.hour;
        // (the shell's clock, held: the director is not run, so that nothing lets go of it)
        for _ in 0..60 {
            d.hour = DayClock { held: d.holds_clock(), ..fast }.advance(d.hour, DT);
        }
        assert_eq!(d.hour, at, "the clock ran through a conversation");
        d.control = false;
        clocked_until(&mut d, &mut sim, fast, 2.0, "five after the conversation", |d| d.today() == Some(1));
        the_next_day_is_offered(&d, 0, "after a conversation");
        assert!(d.errors.is_empty(), "{:?}", d.errors);
    }

    /// A scene the calendar brings waits for a job in hand: on a job at five on Thursday's
    /// night the days run out there and then, and the fair's morning (06) begins when the job
    /// is over, not across it; on a job at 17:00 on Wednesday, 05 likewise.
    #[test]
    fn a_scene_the_calendar_brings_waits_for_the_job_in_hand() {
        let fast = DayClock { speed: 60.0, ..Default::default() };
        let (mut sim, mut d) = before_five("thu");
        assert!(crate::jobs::with(&mut sim, |j, s| j.job_start(s, JobKind::Hay, 1, None)));
        clocked_until(&mut d, &mut sim, fast, 2.0, "five on a job", |d| d.hour >= DOZE);
        clocked(&mut d, &mut sim, fast, 5.0);
        assert!(d.st.flags.contains(OUT), "the days did not run out: {}", d.snapshot());
        assert_eq!(d.day_text().as_deref(), Some(FAIR_DAY));
        assert!(d.scene_id().is_none() && d.dip.is_none() && crate::jobs::of(&sim).active.is_some(), "06 began across his job: {}", d.snapshot());
        crate::jobs::with(&mut sim, |j, s| j.job_cancel(s));
        clocked_until(&mut d, &mut sim, fast, 8.0, "06 once the job is over", |d| d.scene_id() == Some("06-market-day"));
        // Wednesday at 17:00 on a job: 05 waits for it
        let (mut sim, mut d) = before_five("wed");
        d.hour = 16.9;
        assert!(crate::jobs::with(&mut sim, |j, s| j.job_start(s, JobKind::Hay, 1, None)));
        clocked(&mut d, &mut sim, fast, 1.5);
        assert!(d.st.flags.contains("evening.wed") && d.scene_id().is_none() && d.dip.is_none() && crate::jobs::of(&sim).active.is_some(), "05 began across his job: {}", d.snapshot());
        crate::jobs::with(&mut sim, |j, s| j.job_cancel(s));
        clocked_until(&mut d, &mut sim, fast, 8.0, "05 once the job is over", |d| d.scene_id() == Some("05-crossing-over"));
        assert!(d.errors.is_empty(), "{:?}", d.errors);
    }

    /// The days' own snapshot field, as text.
    fn field(d: &Director, k: &str) -> String {
        let snap = d.snapshot();
        let r = snap.split(&format!("\"{k}\":")).nth(1).unwrap_or_else(|| panic!("no {k} in {snap}"));
        r[..r.find(",\"").unwrap_or(r.len())].trim_matches('"').to_string()
    }
}
