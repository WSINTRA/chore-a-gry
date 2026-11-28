//! The developer's jumps (the page's dev menu, `executor-wasm/dev.js`; harness `story jump`): any
//! scene started from its beginning, or from one of its stages, as a playthrough would reach it.
//!
//! What a scene needs is worked out from the story files, not from a table: the scenes it
//! `needs` (and theirs), the scene that first sets each flag one of them waits on, and the
//! calendar of the week before the fair (`days.rs`) as far as their `needs flag:today.<d>`,
//! `evening.<d>` or `days.out` say. Those scenes are replayed in story order along the way a
//! scenario plays them (`gen::default_path`: the first answer to every question, a stage's `if`
//! read on the flags so far, its gotos followed), every effect on the story's state applied:
//! flags set and let go, words learned (and heard in the lines, met over things), standing,
//! items, money, reputation. The errands of the days are optional and are not replayed, unless a
//! flag waited on is set only by one. A stage is reached by starting the scene and playing the
//! stages before it out at once: each entered as the director enters it (its `start` effects,
//! its people and props), a conversation played to its end, a cut scene skipped to its end (its
//! moves and effects done), and Ladjo put where it would leave him (`story goto`).
use crate::footing::{self, Asker, Hint};
use super::*;

/// A day of the calendar: (the day, `DAYS` index or `DAYS.len()` once they have run out; its
/// evening has come).
type Day = (usize, bool);

/// The story's state as a playthrough would have it as a scene begins.
pub(crate) struct Before {
    pub(crate) st: State,
    /// What the replayed scenes paid him (a new game starts with nothing).
    pub(crate) cash: i64,
    pub(crate) rep: i32,
    /// The scenes replayed, in story order.
    pub(crate) scenes: Vec<String>,
    /// Flags waited on that nothing in the story sets (the checker allows none: empty).
    pub(crate) unmet: Vec<String>,
}

/// A calendar flag's day (`days.rs`): `today.<d>`, `evening.<d>`, `days.out`.
fn calendar_day(f: &str) -> Option<Day> {
    if f == OUT {
        return Some((DAYS.len(), true));
    }
    let (kind, d) = f.split_once('.')?;
    let i = DAYS.iter().position(|x| x.0 == d)?;
    match kind {
        "today" => Some((i, false)),
        "evening" => Some((i, true)),
        _ => None,
    }
}

/// The latest day a scene's `needs` wait on.
fn day_needed(sc: &Scene) -> Option<Day> {
    sc.needs.iter().filter_map(|(n, _)| if let Need::Flag(f) = n { calendar_day(f) } else { None }).max()
}

/// The calendar's flags on that day, as living the days up to it leaves them (`Director::night`).
fn set_calendar(st: &mut State, (d, evening): Day) {
    st.flags.retain(|f| !f.starts_with("today.") && !f.starts_with("evening.") && f != OUT);
    st.flags.insert(ON.to_string());
    for (k, x) in DAYS.iter().enumerate() {
        if k < d || (k == d && evening) {
            st.flags.insert(format!("evening.{}", x.0));
        }
    }
    match DAYS.get(d) {
        Some(x) => {
            st.flags.insert(format!("today.{}", x.0));
        }
        None => {
            st.flags.insert(OUT.to_string());
        }
    }
}

/// What a playthrough has done by the time scene `target` begins (`pages`: the Gazette's front
/// pages this run has, for `gazette`).
pub(crate) fn before(target: usize, pages: usize) -> Before {
    let s = story();
    let mut want: BTreeSet<usize> = BTreeSet::new();
    let mut unmet = vec![];
    let mut stack = vec![target];
    while let Some(i) = stack.pop() {
        for (n, _) in &s.scenes[i].needs {
            let dep = match n {
                Need::Scene(id) => s.scene_index(id),
                Need::Flag(f) if calendar_day(f).is_some() => None,
                // the first scene that sets it (an errand only when nothing else does)
                Need::Flag(f) => {
                    let sets = |k: &usize| *k != target && !s.scenes[*k].barks && crate::story::gen::default_path(&s.scenes[*k]).1.contains(f);
                    let found = (0..s.scenes.len()).filter(|k| !s.scenes[*k].errand).find(sets).or_else(|| (0..s.scenes.len()).find(sets));
                    if found.is_none() && !unmet.contains(f) {
                        unmet.push(f.clone());
                    }
                    found
                }
            };
            if let Some(d) = dep.filter(|d| *d != target) {
                if want.insert(d) {
                    stack.push(d);
                }
            }
        }
    }
    let mut b = Before { st: State::default(), cash: 0, rep: 0, scenes: vec![], unmet };
    let mut day: Option<Day> = None;
    let mut calendar = |st: &mut State, sc: &Scene| {
        if let Some(d) = day_needed(sc).filter(|d| Some(*d) > day) {
            set_calendar(st, d);
            day = Some(d);
        }
    };
    for i in want {
        let sc = &s.scenes[i];
        calendar(&mut b.st, sc);
        replay(&mut b, sc, pages);
        b.st.done.insert(sc.id.clone());
        b.scenes.push(sc.id.clone());
    }
    calendar(&mut b.st, &s.scenes[target]);
    b
}

/// One scene played through along the scenario's way, its effects on the story's state applied.
fn replay(b: &mut Before, sc: &Scene, pages: usize) {
    let mut i = 0;
    let mut guard = 0;
    while i < sc.stages.len() && guard < 400 {
        guard += 1;
        let st = &sc.stages[i];
        if !b.st.holds(&st.cond) {
            i += 1;
            continue;
        }
        let mut goto = None;
        effects(b, sc, &st.start, &mut goto, pages);
        let dlg = match &st.verb {
            Verb::Talk { dialogue, .. } | Verb::Say { dialogue } | Verb::Narrate { dialogue } => sc.dialogue(dialogue),
            Verb::Passenger { dialogue: Some(dialogue), .. } => sc.dialogue(dialogue),
            _ => None,
        };
        if let Some(d) = dlg {
            for it in &d.items {
                match it {
                    DItem::Line(l) if b.st.holds(&l.cond) => line(b, sc, l, &mut goto, pages),
                    DItem::Choose { options, .. } => {
                        if let Some(o) = options.first() {
                            b.st.flags.insert(format!("{}.{}", d.id, o.key));
                            effects(b, sc, &o.then, &mut goto, pages);
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Verb::Cut { cut } = &st.verb {
            for e in sc.cut(cut).map_or(&[][..], |c| &c.events[..]) {
                match &e.ev {
                    Ev::Do(fx) => effects(b, sc, fx, &mut goto, pages),
                    Ev::Line { key } => {
                        if let Some(l) = sc.line_by_key(key) {
                            line(b, sc, l, &mut goto, pages);
                        }
                    }
                    _ => {}
                }
            }
        }
        // (a fire its action lit is kept alight: `act.rs`)
        if let Some((_, mark, _)) = st.act.as_ref().filter(|a| a.0 == "kindle") {
            b.st.flags.insert(super::act::lit_flag(&sc.id, mark));
        }
        effects(b, sc, &st.then, &mut goto, pages);
        i = match &st.verb {
            Verb::Goto { stage } => sc.stage_index(stage).unwrap_or(i + 1),
            Verb::End => sc.stages.len(),
            _ => goto.unwrap_or(i + 1),
        };
    }
    let mut none = None;
    effects(b, sc, &sc.done, &mut none, pages);
}

/// A line heard: its Romanes words heard, its effects.
fn line(b: &mut Before, sc: &Scene, l: &Line, goto: &mut Option<usize>, pages: usize) {
    for w in words_in(&l.text) {
        hear(&mut b.st, &w, HEARD);
    }
    effects(b, sc, &l.then, goto, pages);
}

fn hear(st: &mut State, w: &str, level: u8) {
    let had = st.words.get(w).copied().unwrap_or(0);
    st.words.insert(w.to_string(), had.max(level));
}

/// The effects on the story's state (`Director::apply`'s, without the world's).
fn effects(b: &mut Before, sc: &Scene, fx: &[Effect], goto: &mut Option<usize>, pages: usize) {
    for e in fx {
        match e {
            Effect::Flag(f) => {
                b.st.flags.insert(f.clone());
            }
            Effect::Unflag(f) => {
                b.st.flags.remove(f);
            }
            Effect::Learn(w) => hear(&mut b.st, w, KNOWN),
            Effect::Hear(w) => hear(&mut b.st, w, HEARD),
            Effect::Label(w, _, _) => hear(&mut b.st, w, MET),
            Effect::Standing(who, n) => *b.st.standing.entry(who.clone()).or_insert(0) += n,
            Effect::Item(it, n) => *b.st.items.entry(it.clone()).or_insert(0) += n,
            Effect::Unlock(u) => {
                b.st.flags.insert(format!("unlock:{}", u));
            }
            Effect::Cash(n) => b.cash += n,
            Effect::Rep(n) => b.rep = (b.rep + n).max(0),
            Effect::Goto(s) => *goto = sc.stage_index(s),
            Effect::Gazette => {
                for k in 1..=crate::record::MAX_PAGES {
                    let f = format!("gazette.{k}");
                    if k <= pages {
                        b.st.flags.insert(f);
                    } else {
                        b.st.flags.remove(&f);
                    }
                }
            }
            _ => {}
        }
    }
}

impl Director {
    /// `story jump <scene> [stage]`: the story as a playthrough leaves it when that scene begins
    /// (`before`: the earlier scenes' flags, words, standing, items, money; the calendar), the
    /// scene started from its start mark at its hour, and with a stage, the stages before it
    /// played out at once (`fast_forward`). Whatever was going on (a scene, a job, the heat) goes.
    /// `keep` (a dev save loaded back mid-scene): the story as it stands is kept, as it was when
    /// that stage began, and only the world is set up again: the scene started and the stages
    /// before it played out, their effects on the story's state let go again.
    pub fn jump(&mut self, sim: &mut Sim, id: &str, stage: Option<&str>, keep: bool) -> bool {
        let Some(si) = story().scene_index(id) else {
            self.errors.push(format!("story jump: no scene {id}"));
            return false;
        };
        let sc = &story().scenes[si];
        if sc.barks {
            self.errors.push(format!("story jump: {id} is lines said in passing, never played"));
            return false;
        }
        let target = match stage.filter(|s| !s.is_empty() && *s != "-") {
            Some(s) => match sc.stage_index(s) {
                Some(k) => Some(k),
                None => {
                    self.errors.push(format!("story jump: {id} has no stage {s}"));
                    return false;
                }
            },
            None => None,
        };
        let kept = keep.then(|| (self.st.clone(), sim.player.cash, sim.jobs.rep));
        if keep {
            self.stop(sim);
        } else {
            let b = before(si, sim.record.pages().len());
            // (forgets the scene under way and the story with it; Ladjo himself again)
            self.reset(sim);
            self.st = b.st;
            sim.player.cash = b.cash;
            sim.jobs.rep = b.rep;
        }
        self.days = Days::default();
        sim.player.hp = 100.0;
        if sim.jobs.active.is_some() {
            sim.job_cancel();
        }
        sim.jobs.last.clear();
        // an errand with no hour of its own is begun in the morning of its hours
        if let (None, Some((from, to))) = (sc.hour, sc.hours) {
            self.out.push(Out::Hour(WAKE.clamp(from, to)));
        }
        if !self.start(sim, id, true) {
            return false;
        }
        if let Some(k) = target {
            self.fast_forward(sim, k);
        }
        // (what playing the stages out said and played is not heard: the jump is a new picture)
        self.out.retain(|o| !matches!(o, Out::Voice(_) | Out::Sound(_)));
        sim.fx.retain(|f| !matches!(f, Fx::Toast(_) | Fx::Sound { .. } | Fx::Big(..)));
        if let Some((st, cash, rep)) = kept {
            let scene = self.st.scene.take();
            self.st = st;
            self.st.scene = scene;
            sim.player.cash = cash;
            sim.jobs.rep = rep;
        }
        let clock = std::mem::take(&mut self.clock);
        if clock != 0.0 {
            self.out.push(Out::Clock(clock));
        }
        self.settle = true;
        sim.jobs.dirty = true;
        true
    }

    /// Plays the scene's stages out at once until stage `target` is next.
    fn fast_forward(&mut self, sim: &mut Sim, target: usize) {
        for _ in 0..600 {
            let Some(run) = self.run.as_ref() else { break };
            if run.stage >= story().scenes[run.sc].stages.len() {
                break;
            }
            if matches!(run.phase, Phase::Enter) {
                if run.stage == target {
                    break;
                }
                // (entered as the director enters it; one whose `if` does not hold is passed over)
                self.step(sim, 0.0);
                continue;
            }
            self.pass_stage(sim);
        }
        // a chase played out leaves Mallone's motors and lads behind: they go
        let gone: Vec<u32> = sim.cars.iter().filter(|c| sim.gang.motor(c.id) != 0 && c.driver != Driver::Player).map(|c| c.id).collect();
        sim.cars.retain(|c| !gone.contains(&c.id));
        let lads: Vec<u32> = sim.humans.iter().filter(|h| !h.actor && sim.boxing.fighter(h.id).is_some_and(|f| f.gang)).map(|h| h.id).collect();
        for id in &lads {
            sim.boxing.set_fighter(*id, None);
        }
        sim.humans.retain(|h| !lads.contains(&h.id));
        // the stage he lands on: on the scene's vehicle for a ride, in a motor for a drive or a
        // chase (as the scenarios and the playthrough take one)
        let Some(run) = self.run.as_ref() else { return };
        let Some(st) = story().scenes[run.sc].stages.get(run.stage) else { return };
        match &st.verb {
            Verb::Ride { vehicle, .. } if sim.player.car.is_none() => self.mount(sim, vehicle),
            Verb::Drive { .. } | Verb::Chase { .. } if sim.player.car.is_none() => {
                let (x, z, h) = (sim.player.x, sim.player.z, sim.player.heading);
                let col = crate::sim::CAR_COLORS[(sim.cars.len() * 5 + 3) % 12];
                sim.spawn_car(CarKind::Hatch, x + h.cos() * 2.6, z - h.sin() * 2.6, h, col);
                sim.mount_nearest();
            }
            _ => {}
        }
        self.camera = None;
        self.control = false;
    }

    /// The stage under way played out at once: a conversation to its end (the first answer to
    /// every question), Ladjo where it would leave him, then done as `story skip` does it.
    fn pass_stage(&mut self, sim: &mut Sim) {
        let Some(run) = self.run.as_ref() else { return };
        let st = &story().scenes[run.sc].stages[run.stage];
        if matches!(run.phase, Phase::Approach { .. }) {
            if sim.jobs.active.as_ref().is_some_and(|j| j.kind == JobKind::Story) {
                sim.job_cancel();
            }
            let ph = self.talk(sim, st, true);
            if let Some(run) = self.run.as_mut() {
                run.phase = ph;
            }
        }
        self.talk_out(sim);
        match &st.verb {
            Verb::Ride { vehicle, .. } if sim.player.car.is_none() => self.mount(sim, vehicle),
            // whom he follows is where they were going
            Verb::Follow { cast, mark } => {
                if let (Some((x, z, _)), Some(run)) = (self.mark(mark), self.run.as_mut()) {
                    if let Some(a) = run.actors.iter_mut().find(|a| &a.cast == cast) {
                        a.to = (x, z);
                        if let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) {
                            h.x = x;
                            h.z = z;
                            h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                        }
                    }
                }
            }
            _ => {}
        }
        // (a cut scene puts him where it leaves him itself; a job is the game's, not a mark)
        if !matches!(st.verb, Verb::Cut { .. } | Verb::Job { .. } | Verb::Work { .. }) {
            self.goto(sim);
        }
        self.skip(sim);
        if matches!(st.verb, Verb::Job { .. }) && sim.jobs.active.is_some() {
            sim.job_cancel();
        }
        sim.jobs.last.clear();
    }

    /// A conversation under way (or the one over a ride) played to its end at once.
    fn talk_out(&mut self, sim: &mut Sim) {
        let Some(run) = self.run.as_ref() else { return };
        let sc = &story().scenes[run.sc];
        let mut t = match &run.phase {
            Phase::Talk(t) | Phase::Ride { talk: Some(t), .. } => t.clone(),
            _ => return,
        };
        for _ in 0..400 {
            if let Some(ci) = t.choosing {
                if let DItem::Choose { options, .. } = &sc.dialogues[t.dlg].items[ci] {
                    if let Some(o) = options.first() {
                        self.st.flags.insert(format!("{}.{}", sc.dialogues[t.dlg].id, o.key));
                        for e in o.then.clone() {
                            self.apply(sim, &e);
                        }
                    }
                }
            }
            if !self.talk_next(sim, sc, &mut t, true) {
                break;
            }
        }
        if let Some(run) = self.run.as_mut() {
            match &mut run.phase {
                Phase::Talk(old) | Phase::Ride { talk: Some(old), .. } => *old = t,
                _ => {}
            }
        }
    }

    /// `story tp <mark>`: Ladjo on one of the scene's marks (out of anything he is in).
    pub fn tp_mark(&mut self, sim: &mut Sim, mark: &str) {
        match self.mark(mark) {
            Some((x, z, h)) => teleport(sim, x, z, h),
            None => self.errors.push(format!("story tp: no mark {mark} in the scene under way")),
        }
    }

    /// `story list`: the dev menu's list (the `dev` panel, `executor-wasm/dev.js`): every scene in
    /// story order with its act, beat, title, whether it is a draft, an errand of the days or
    /// lines in passing, whether its needs are met by the story as it stands and whether it is
    /// done, its stages, marks and places; and the scene and stage under way, with where its marks
    /// are.
    pub fn dev_list(&self) -> String {
        use crate::json::{string, strings, Obj};
        let mut scenes = vec![];
        for sc in &story().scenes {
            let mut o = Obj::default();
            let kind = if sc.barks {
                "barks"
            } else if sc.errand {
                "errand"
            } else {
                "story"
            };
            let needs: Vec<String> = sc.needs.iter().map(|(n, _)| match n {
                Need::Scene(s) => s.clone(),
                Need::Flag(f) => format!("flag:{f}"),
            }).collect();
            let stages: Vec<String> = sc.stages.iter().map(|st| format!("[{},{},{}]", string(&st.id), string(st.verb.name()), string(&self.render_hud(&st.text)))).collect();
            let mut places: Vec<&str> = vec![];
            for p in &sc.places {
                if !places.contains(&p.name.as_str()) {
                    places.push(&p.name);
                }
            }
            o.str("id", &sc.id)
                .str("title", &sc.title)
                .raw("act", &sc.act.to_string())
                .raw("beat", &sc.beat.to_string())
                .raw("draft", &sc.draft.to_string())
                .str("kind", kind)
                .raw("met", &self.needs_met(sc).to_string())
                .raw("done", &self.st.done.contains(&sc.id).to_string())
                .raw("time", &sc.hour.map_or("null".to_string(), |h| format!("{h}")))
                .raw("needs", &strings(needs.iter().map(|s| s.as_str())))
                .raw("stages", &format!("[{}]", stages.join(",")))
                .raw("marks", &strings(sc.marks.iter().map(|m| m.id.as_str())))
                .raw("places", &strings(places));
            scenes.push(o.done());
        }
        let mut o = Obj::default();
        let (scene, stage) = match self.run.as_ref() {
            Some(r) => {
                let sc = &story().scenes[r.sc];
                (sc.id.as_str(), sc.stages.get(r.stage).map_or("", |s| s.id.as_str()))
            }
            None => ("", ""),
        };
        // where the marks of the scene under way are (x, z), to stand on and to measure by
        let at: Vec<String> = self.run.as_ref().map_or(vec![], |r| r.marks.iter().map(|(k, m)| format!("{}:[{:.1},{:.1}]", string(k), m.0, m.1)).collect());
        o.str("scene", scene).str("stage", stage).raw("at", &format!("{{{}}}", at.join(","))).raw("scenes", &format!("[{}]", scenes.join(",")));
        o.done()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The scenes a jump replays first, and the calendar they leave: 02 has 01 done; 05 waits on
    /// Wednesday's evening; 06-market-day on the days run out; the last scene has every story
    /// scene before it done and their flags, words and standing.
    #[test]
    fn what_a_scene_needs_is_replayed_from_the_scenes_before_it() {
        let s = story();
        let at = |id: &str| s.scene_index(id).unwrap();
        let b = before(at("02-the-green"), 0);
        assert_eq!(b.scenes, vec!["01-out"]);
        assert!(b.st.flags.contains("out.home") && b.st.flags.iter().any(|f| f.starts_with("search.")), "{:?}", b.st.flags);
        let b = before(at("05-crossing-over"), 0);
        assert_eq!(b.scenes, vec!["01-out", "02-the-green", "03-graft", "04-the-old-man"]);
        assert!(b.st.flags.contains("today.wed") && b.st.flags.contains("evening.wed") && b.st.flags.contains("evening.mon") && b.st.flags.contains("days.on"), "{:?}", b.st.flags);
        let b = before(at("06-market-day"), 0);
        assert!(b.st.flags.contains(OUT) && !b.st.flags.iter().any(|f| f.starts_with("today.")), "{:?}", b.st.flags);
        let last = s.scenes.iter().rposition(|sc| !sc.errand && !sc.barks).unwrap();
        let b = before(last, 6);
        let earlier: Vec<String> = s.scenes[..last].iter().filter(|sc| !sc.errand && !sc.barks).map(|sc| sc.id.clone()).collect();
        assert_eq!(b.scenes, earlier, "every story scene before the last is replayed, in order");
        assert!(b.unmet.is_empty(), "{:?}", b.unmet);
        assert!(b.st.words.values().filter(|v| **v >= KNOWN).count() >= 10, "{:?}", b.st.words);
        assert!(!b.st.standing.is_empty() && b.st.items.contains_key("key") && b.st.flags.contains("exchange.key"), "{:?} {:?}", b.st.standing, b.st.items);
    }

    /// Every scene that can be played can be jumped to, from its start and from each of its
    /// stages, one after another in one game: it is under way at that stage, its needs met, with
    /// no error from the director.
    #[test]
    fn every_scene_and_stage_can_be_jumped_to_with_its_needs_met() {
        let mut sim = Sim::new(20261);
        let mut d = Director::default();
        d.hour = 12.0;
        let s = story();
        for sc in s.scenes.iter().filter(|sc| !sc.barks) {
            assert!(d.jump(&mut sim, &sc.id, None, false), "{}: {:?}", sc.id, d.errors);
            assert!(d.needs_met(sc), "{}: needs not met by the jump: {:?} {:?}", sc.id, sc.needs.iter().map(|n| format!("{:?}", n.0)).collect::<Vec<_>>(), d.st.flags);
            assert_eq!(d.scene_id(), Some(sc.id.as_str()));
            assert_eq!(d.run.as_ref().unwrap().stage, 0, "{}", sc.id);
            let (path, _, _) = crate::story::gen::default_path(sc);
            for (k, st) in sc.stages.iter().enumerate() {
                assert!(d.jump(&mut sim, &sc.id, Some(&st.id), false), "{} {}: {:?}", sc.id, st.id, d.errors);
                let run = d.run.as_ref().unwrap_or_else(|| panic!("{} {}: no scene under way", sc.id, st.id));
                assert_eq!(run.sc, s.scene_index(&sc.id).unwrap());
                // every stage on the scenario's way is reached (one it passes over, or one with
                // an `if` on what this run has, may not be: the jump stops on the next it comes to)
                if path.contains(&k) && st.cond.is_none() {
                    assert_eq!(run.stage, k, "{} {}: not reached", sc.id, st.id);
                    assert!(matches!(run.phase, Phase::Enter), "{} {}: begun already", sc.id, st.id);
                }
                // a frame on: it begins without trouble
                d.update(&mut sim, 1.0 / 30.0);
                assert!(d.errors.is_empty(), "{} {}: {:?}", sc.id, st.id, d.errors);
            }
            d.update(&mut sim, 1.0 / 30.0);
            assert!(d.errors.is_empty(), "{}: {:?}", sc.id, d.errors);
        }
    }

    /// A jump to a stage plays the earlier stages out: their flags and words are set, the scene
    /// is under way at that stage with as many stages done, and he stands where the stage before
    /// left him.
    #[test]
    fn a_jump_to_a_stage_plays_the_stages_before_it_out() {
        let mut sim = Sim::new(20261);
        let mut d = Director::default();
        let sc = story().scene("04-the-old-man").unwrap();
        let (path, _, _) = crate::story::gen::default_path(sc);
        let k = path[path.len() / 2];
        assert!(d.jump(&mut sim, &sc.id, Some(&sc.stages[k].id), false), "{:?}", d.errors);
        let run = d.run.as_ref().unwrap();
        assert_eq!(run.stage, k);
        assert_eq!(run.n as usize, path.iter().position(|i| *i == k).unwrap(), "stages done");
        assert!(d.st.done.contains("03-graft") && !d.st.done.contains("04-the-old-man"));
        assert!(d.errors.is_empty(), "{:?}", d.errors);
    }
}
