//! Step (a) of the pipeline: everything that can be wrong with a story that a machine can see,
//! each with its file and line. Errors stop the pipeline; warnings are printed.
use super::data::*;
use std::collections::{BTreeMap, BTreeSet};

/// Names of every place the town knows: the road network's places (`map/data/network.txt`).
pub(crate) fn known_places() -> Vec<String> {
    let mut v: Vec<String> = network_places();
    v.sort();
    v.dedup();
    v
}

/// The `place <kind> "<name>" x,z` lines of the road network file.
pub(crate) fn network_places() -> Vec<String> {
    let mut v = vec![];
    for l in include_str!("../../../map/data/network.txt").lines() {
        if let Some(rest) = l.trim_start().strip_prefix("place ") {
            if let Some(a) = rest.find('"') {
                if let Some(b) = rest[a + 1..].find('"') {
                    v.push(rest[a + 1..a + 1 + b].to_string());
                }
            }
        }
    }
    v
}

/// Does a name find a place the way `place <name>` looks it up (any part of the name, any case)?
pub(crate) fn place_known(name: &str, known: &[String]) -> bool {
    let want = name.to_lowercase();
    known.iter().any(|k| k.to_lowercase().contains(&want))
}

/// A place a scene needs that a town does not have yet, with what stands in for it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Needed {
    pub(crate) scene: String,
    pub(crate) name: String,
    pub(crate) fallback: String,
    /// Which town lacks it: "lattice", "network" or "both".
    pub(crate) missing_in: String,
}

pub struct Report {
    pub(crate) issues: Vec<Issue>,
    pub needed: Vec<Needed>,
}

impl Report {
    pub fn errors(&self) -> usize {
        self.issues.iter().filter(|i| i.error).count()
    }
    pub fn errors_in(&self, file: &str) -> usize {
        self.issues.iter().filter(|i| i.error && i.file == file).count()
    }
}

struct C<'a> {
    story: &'a Story,
    issues: Vec<Issue>,
}

impl C<'_> {
    fn err(&mut self, file: &str, line: usize, msg: impl Into<String>) {
        self.issues.push(Issue { file: file.to_string(), line, error: true, msg: msg.into() });
    }
    fn warn(&mut self, file: &str, line: usize, msg: impl Into<String>) {
        self.issues.push(Issue { file: file.to_string(), line, error: false, msg: msg.into() });
    }

    /// The lower-case words of a text, for the word lists.
    fn plain_words(text: &str) -> Vec<String> {
        text.to_lowercase().split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '-')).filter(|w| !w.is_empty()).map(|w| w.to_string()).collect()
    }

    /// Representation rules and Romanes markup for a text. `hud`: narration or HUD text, where
    /// the banned list applies.
    fn text(&mut self, file: &str, line: usize, text: &str, hud: bool) {
        let words = Self::plain_words(text);
        if hud {
            for b in &self.story.rules.ban_text {
                if words.iter().any(|w| w.starts_with(b.as_str())) {
                    self.err(file, line, format!("\"{}\" may not be used in narration or HUD text (story/rules.txt; docs/STORY.md, representation rule 2)", b));
                }
            }
        }
        for b in &self.story.rules.warn_all {
            if words.iter().any(|w| w.starts_with(b.as_str())) {
                self.warn(file, line, format!("\"{}\": check this against the representation rules (no mysticism or fortune-telling as plot machinery)", b));
            }
        }
        for seg in segments(text) {
            match seg {
                Seg::Word { id, .. } => {
                    if self.story.word(&id).is_none() {
                        self.err(file, line, format!("unknown word {{{}}}: Romanes only from story/words.txt", id));
                    }
                }
                Seg::Text(t) => {
                    let pw = Self::plain_words(&t);
                    for w in &self.story.words {
                        let sp = w.spelling.to_lowercase();
                        if sp.contains(' ') {
                            continue;
                        }
                        if pw.iter().any(|x| x == &sp || x.trim_end_matches("'s") == sp) && !ENGLISH_TOO.contains(&sp.as_str()) {
                            self.warn(file, line, format!("\"{}\" looks like the Romanes word: mark it {{{}}} so it is highlighted, glossed and learned", w.spelling, w.id));
                        }
                    }
                }
            }
        }
    }

    fn effects(&mut self, sc: &Scene, line: usize, fx: &[Effect]) {
        let f = sc.file.as_str();
        for e in fx {
            match e {
                Effect::Learn(w) | Effect::Hear(w) if self.story.word(w).is_none() => self.err(f, line, format!("unknown word \"{}\"", w)),
                Effect::Goto(s) if sc.stage_index(s).is_none() => self.err(f, line, format!("goto: no stage \"{}\" in this scene", s)),
                Effect::Music(c) if c != "stop" && self.story.cue(c).is_none() => self.err(f, line, format!("unknown music cue \"{}\" (story/music.txt)", c)),
                Effect::Toast(t) => self.text(f, line, t, true),
                Effect::Teleport(m) if sc.mark(m).is_none() => self.err(f, line, format!("unknown mark \"{}\"", m)),
                Effect::Put(c, m) => {
                    self.placed(sc, line, c);
                    if sc.mark(m).is_none() {
                        self.err(f, line, format!("unknown mark \"{}\"", m));
                    }
                }
                Effect::Park(v, m, _) => {
                    if !sc.vehicles.iter().any(|x| &x.id == v) {
                        self.err(f, line, format!("unknown vehicle \"{}\"", v));
                    }
                    if sc.mark(m).is_none() {
                        self.err(f, line, format!("unknown mark \"{}\"", m));
                    }
                }
                Effect::Label(w, on, _) => {
                    if self.story.word(w).is_none() {
                        self.err(f, line, format!("unknown word \"{}\"", w));
                    }
                    self.subject(sc, line, on);
                }
                Effect::Burn(on, ..) => self.subject(sc, line, on),
                Effect::Board(v) => self.vehicle(sc, line, v),
                Effect::Play(who) => self.playable(f, line, who),
                Effect::Lead(horse, m) => {
                    if !["cob", "mare"].contains(&horse.as_str()) {
                        self.err(f, line, format!("lead: a horse of The Green is `cob` or `mare`, not \"{}\"", horse));
                    }
                    if sc.mark(m).is_none() {
                        self.err(f, line, format!("unknown mark \"{}\"", m));
                    }
                }
                _ => {}
            }
        }
    }

    /// PLAY-AS HOOK: someone the player can be: Ladjo, or a cast member with a model of their own
    /// (`person:<name>`), who is on the shared rig and moves as he does.
    fn playable(&mut self, file: &str, line: usize, id: &str) {
        match self.story.cast(id).map(|k| &k.look) {
            Some(Look::Player) => {}
            Some(Look::Wears(l)) if l.cast().is_some() => {}
            Some(_) => self.err(file, line, format!("play: \"{}\" has no model of their own to play as (a `person:<name>` look in story/cast.txt)", id)),
            None => self.err(file, line, format!("play: unknown character \"{}\" (story/cast.txt)", id)),
        }
    }

    /// One of the scene's vehicles.
    fn vehicle(&mut self, sc: &Scene, line: usize, id: &str) {
        if !sc.vehicles.iter().any(|x| x.id == id) {
            self.err(&sc.file, line, format!("unknown vehicle \"{}\"", id));
        }
    }

    /// A cast member who must be in the scene (placed on a mark); Ladjo always is, and so is
    /// whoever the scene is played as (`play`).
    fn placed(&mut self, sc: &Scene, line: usize, id: &str) {
        if id == "ladjo" || id == sc.me() {
            return;
        }
        if self.story.cast(id).is_none() {
            self.err(&sc.file, line, format!("unknown character \"{}\" (story/cast.txt)", id));
        } else if !sc.barks && !sc.cast.iter().any(|p| p.cast == id) {
            self.err(&sc.file, line, format!("\"{}\" is not in this scene: add a `cast {} at <mark>` line", id, id));
        }
    }

    /// Something a shot or a label can be on: a character in the scene, a mark or a vehicle.
    fn subject(&mut self, sc: &Scene, line: usize, id: &str) {
        let ok = id == "ladjo" || id == sc.me() || sc.cast.iter().any(|p| p.cast == id) || sc.mark(id).is_some() || sc.vehicles.iter().any(|v| v.id == id);
        if !ok {
            self.err(&sc.file, line, format!("\"{}\" is not a character in the scene, a mark or a vehicle", id));
        }
    }

    fn face(&mut self, sc: &Scene, line: usize, f: &Face) {
        if let Face::To(t) = f {
            self.subject(sc, line, t);
        }
    }
}

/// Romanes spellings that are also everyday English words: no warning when they are unmarked.
const ENGLISH_TOO: [&str; 4] = ["kin", "trash", "tem", "jin"];

/// Flags any scene can set: `flag` effects and the `<dialogue>.<option>` flag of every choice.
pub(crate) fn flags_set(story: &Story) -> BTreeSet<String> {
    let mut v = BTreeSet::new();
    let mut add = |fx: &[Effect]| {
        for e in fx {
            match e {
                Effect::Flag(f) => {
                    v.insert(f.clone());
                }
                // (as many as the run has front pages: any of them)
                Effect::Gazette => v.extend((1..=crate::record::MAX_PAGES).map(|k| format!("gazette.{k}"))),
                _ => {}
            }
        }
    };
    for sc in &story.scenes {
        add(&sc.done);
        for st in &sc.stages {
            add(&st.start);
            add(&st.then);
        }
        for d in &sc.dialogues {
            for it in &d.items {
                match it {
                    DItem::Line(l) => add(&l.then),
                    DItem::Choose { options, .. } => {
                        for o in options {
                            add(&o.then);
                        }
                    }
                }
            }
        }
        for c in &sc.cuts {
            for e in &c.events {
                if let Ev::Do(fx) = &e.ev {
                    add(fx);
                }
            }
        }
    }
    // (and the calendar of the week before the fair sets its own: `director/days.rs`)
    v.extend(super::director::calendar_flags());
    for sc in &story.scenes {
        for d in &sc.dialogues {
            for it in &d.items {
                if let DItem::Choose { options, .. } = it {
                    for o in options {
                        v.insert(format!("{}.{}", d.id, o.key));
                    }
                }
            }
        }
    }
    v
}

/// Which stages can be reached from the first: each leads to the next unless it is an
/// unconditional `goto` or `end`; `goto` effects anywhere in the stage lead where they say.
pub(crate) fn reachable(sc: &Scene) -> Vec<bool> {
    let n = sc.stages.len();
    let mut seen = vec![false; n];
    let mut todo = if n > 0 { vec![0usize] } else { vec![] };
    let gotos = |fx: &[Effect]| fx.iter().filter_map(|e| if let Effect::Goto(s) = e { sc.stage_index(s) } else { None }).collect::<Vec<_>>();
    while let Some(i) = todo.pop() {
        if seen[i] {
            continue;
        }
        seen[i] = true;
        let st = &sc.stages[i];
        let mut next = vec![];
        let falls = match &st.verb {
            Verb::Goto { stage } => {
                if let Some(j) = sc.stage_index(stage) {
                    next.push(j);
                }
                st.cond.is_some()
            }
            Verb::End => st.cond.is_some(),
            _ => true,
        };
        if falls && i + 1 < n {
            next.push(i + 1);
        }
        next.extend(gotos(&st.start));
        next.extend(gotos(&st.then));
        // a dialogue or cut the stage plays may jump too
        let dlg = match &st.verb {
            Verb::Talk { dialogue, .. } | Verb::Say { dialogue } | Verb::Narrate { dialogue } => sc.dialogue(dialogue),
            _ => None,
        };
        if let Some(d) = dlg {
            for it in &d.items {
                match it {
                    DItem::Line(l) => next.extend(gotos(&l.then)),
                    DItem::Choose { options, .. } => {
                        for o in options {
                            next.extend(gotos(&o.then));
                        }
                    }
                }
            }
        }
        if let Verb::Cut { cut } = &st.verb {
            if let Some(c) = sc.cut(cut) {
                for e in &c.events {
                    if let Ev::Do(fx) = &e.ev {
                        next.extend(gotos(fx));
                    }
                }
            }
        }
        todo.extend(next.into_iter().filter(|j| !seen[*j]));
    }
    seen
}

pub fn check(story: &Story) -> Report {
    let mut c = C { story, issues: story.issues.clone() };
    let known = known_places();
    let net = network_places();
    let mut needed = vec![];
    let flags = flags_set(story);

    check_words(&mut c);
    check_cast_list(&mut c);
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    for (si, sc) in story.scenes.iter().enumerate() {
        check_scene_head(&mut c, &mut ids, si, sc, &flags);
        check_places(&mut c, sc, &known, &net, &mut needed);
        check_marks(&mut c, sc);
        check_vehicles_and_props(&mut c, sc);
        check_scene_cast(&mut c, sc);
        check_dialogues(&mut c, sc, &flags);
        let used_lines = check_cuts(&mut c, sc);
        let (used_d, used_c) = check_stages(&mut c, sc, &flags);
        check_unused(&mut c, sc, &used_lines, &used_d, &used_c);
        c.effects(sc, sc.line, &sc.done);
    }
    let mut issues = c.issues;
    issues.sort();
    issues.dedup();
    needed.sort();
    needed.dedup();
    Report { issues, needed }
}

/// Every word in the wordbook has a spelling, a meaning and a respelling.
fn check_words(c: &mut C) {
    let story = c.story;
    for w in &story.words {
        if w.spelling.is_empty() || w.meaning.is_empty() || w.respell.is_empty() {
            c.err("story/words.txt", w.line, format!("\"{}\" needs a spelling, a meaning and a respelling", w.id));
        }
    }
}

/// Cast colours are `#rrggbb`, and the player and the narrator are in the cast.
fn check_cast_list(c: &mut C) {
    let story = c.story;
    for k in &story.cast {
        if !k.colour.starts_with('#') || k.colour.len() != 7 {
            c.err("story/cast.txt", k.line, format!("colour \"{}\" is #rrggbb", k.colour));
        }
    }
    if story.cast("ladjo").is_none() || story.cast("narrator").is_none() {
        c.err("story/cast.txt", 1, "the cast must have `ladjo` (the player) and `narrator`");
    }
}

/// A scene's id, file name, title, needs, music, who it is played as and where it starts.
fn check_scene_head(c: &mut C, ids: &mut BTreeMap<String, usize>, si: usize, sc: &Scene, flags: &BTreeSet<String>) {
    let story = c.story;
    let f = sc.file.as_str();
    if let Some(prev) = ids.insert(sc.id.clone(), si) {
        c.err(f, sc.line, format!("scene id \"{}\" is also used by {}", sc.id, story.scenes[prev].file));
    }
    let stem = f.rsplit('/').next().unwrap_or(f).trim_end_matches(".txt");
    if stem != sc.id {
        c.err(f, sc.line, format!("the scene id \"{}\" must match the file name \"{}\"", sc.id, stem));
    }
    if sc.title.is_empty() {
        c.err(f, sc.line, "the scene has no title");
    }
    c.text(f, sc.title_line, &sc.title, true);
    for (need, line) in &sc.needs {
        match need {
            Need::Scene(id) => match story.scene_index(id) {
                None => c.err(f, *line, format!("needs the scene \"{}\", which does not exist", id)),
                Some(j) if j >= si => c.err(f, *line, format!("needs \"{}\", which comes later in the story (or is this scene)", id)),
                _ => {}
            },
            Need::Flag(fl) if !flags.contains(fl) => c.err(f, *line, format!("needs the flag \"{}\", which no scene sets", fl)),
            _ => {}
        }
    }
    if let Some(m) = &sc.music {
        if story.cue(m).is_none() {
            c.err(f, sc.line, format!("unknown music cue \"{}\"", m));
        }
    }
    if let Some((who, line)) = &sc.play {
        c.playable(f, *line, who);
    }
    match &sc.start {
        Some(Start::At(m) | Start::Teleport(m)) if sc.mark(m).is_none() => c.err(f, sc.line, format!("start: unknown mark \"{}\"", m)),
        None if !sc.barks => c.err(f, sc.line, "the scene needs a `start <mark>` line"),
        _ => {}
    }
}

/// Place aliases are unique and every place is on the map, or falls back to one that is.
fn check_places(c: &mut C, sc: &Scene, known: &[String], net: &[String], needed: &mut Vec<Needed>) {
    let f = sc.file.as_str();
    let mut aliases = BTreeSet::new();
    for p in &sc.places {
        if !aliases.insert(p.alias.clone()) {
            c.err(f, p.line, format!("the place alias \"{}\" is used twice", p.alias));
        }
        if !place_known(&p.name, net) {
            match &p.fallback {
                Some(fb) if place_known(fb, known) => needed.push(Needed { scene: sc.id.clone(), name: p.name.clone(), fallback: fb.clone(), missing_in: "network".into() }),
                Some(fb) => c.err(f, p.line, format!("the fallback place \"{}\" is not on the map either", fb)),
                None => c.err(f, p.line, format!("unknown place \"{}\": use a place name from map/data/network.txt or give it a `fallback \"<place>\"`", p.name)),
            }
        }
    }
}

/// Marks are unique and each is on one of the scene's places.
fn check_marks(c: &mut C, sc: &Scene) {
    let f = sc.file.as_str();
    let mut marks = BTreeSet::new();
    for m in &sc.marks {
        if !marks.insert(m.id.clone()) {
            c.err(f, m.line, format!("the mark \"{}\" is defined twice", m.id));
        }
        if sc.place(&m.place).is_none() {
            c.err(f, m.line, format!("the mark \"{}\" is on \"{}\", which is not a `place` of this scene", m.id, m.place));
        }
    }
}

/// Vehicles, props, the backdrop and the cleared ground: known kinds on known marks.
fn check_vehicles_and_props(c: &mut C, sc: &Scene) {
    let f = sc.file.as_str();
    for v in &sc.vehicles {
        if !["hatch", "mini", "sedan", "sports", "jeep", "van", "police", "swat", "trap", "bus", "horsebox"].contains(&v.kind.as_str()) {
            c.err(f, v.line, format!("unknown vehicle kind \"{}\"", v.kind));
        }
        if sc.mark(&v.mark).is_none() {
            c.err(f, v.line, format!("unknown mark \"{}\"", v.mark));
        }
        c.face(sc, v.line, &v.face);
    }
    for pr in &sc.props {
        if !PROP_KINDS.contains(&pr.kind.as_str()) {
            c.err(f, pr.line, format!("unknown prop kind \"{}\" ({})", pr.kind, PROP_KINDS.join(" ")));
        }
        if sc.mark(&pr.mark).is_none() {
            c.err(f, pr.line, format!("unknown mark \"{}\"", pr.mark));
        }
        c.face(sc, pr.line, &pr.face);
    }
    if let Some((m, line)) = &sc.backdrop {
        if sc.mark(m).is_none() {
            c.err(f, *line, format!("unknown mark \"{}\"", m));
        }
        if !sc.stages.iter().any(|st| matches!(st.verb, Verb::Fight { .. } | Verb::Bout { .. })) {
            c.warn(f, *line, "`backdrop` is for a scene's fight, and this scene has none".to_string());
        }
    }
    for (m, r, _, line) in &sc.clear {
        if sc.mark(m).is_none() {
            c.err(f, *line, format!("unknown mark \"{}\"", m));
        }
        if !(*r > 0.0 && *r <= 400.0) {
            c.err(f, *line, format!("`clear` wants a mark and a radius in metres (0 to 400), not {}", r));
        }
    }
}

/// The scene's cast: seen characters on known marks, with known gestures, hands and vehicles.
fn check_scene_cast(c: &mut C, sc: &Scene) {
    let story = c.story;
    let f = sc.file.as_str();
    for p in &sc.cast {
        match story.cast(&p.cast) {
            None => c.err(f, p.line, format!("unknown character \"{}\" (story/cast.txt)", p.cast)),
            Some(k) if k.look == Look::None => c.err(f, p.line, format!("\"{}\" is heard, not seen: it cannot stand on a mark", p.cast)),
            _ => {}
        }
        if sc.mark(&p.mark).is_none() {
            c.err(f, p.line, format!("unknown mark \"{}\"", p.mark));
        }
        if !GESTURES.contains(&p.gesture.as_str()) {
            c.err(f, p.line, format!("unknown gesture \"{}\" ({})", p.gesture, GESTURES.join(" ")));
        }
        if !HANDS.contains(&p.hand.as_str()) {
            c.err(f, p.line, format!("unknown hand pose \"{}\" ({})", p.hand, HANDS.join(" ")));
        }
        if EXPRESSIONS.contains(&p.mark.as_str()) || EXPRESSIONS.contains(&p.cast.as_str()) {
            c.err(f, p.line, format!("\"{}\" is the name of an expression: `face` could not tell it from one", p.mark));
        }
        c.face(sc, p.line, &p.face);
        if let Some(v) = &p.on {
            if p.cast != "ladjo" && p.cast != sc.me() {
                c.err(f, p.line, "only the player (Ladjo, or whom the scene is played as) can be sat on a vehicle (`on`)");
            }
            if !sc.vehicles.iter().any(|x| &x.id == v) {
                c.err(f, p.line, format!("unknown vehicle \"{}\"", v));
            }
        }
    }
}

/// Dialogues: unique ids, not empty, unique line keys, and every line and choice sound.
fn check_dialogues(c: &mut C, sc: &Scene, flags: &BTreeSet<String>) {
    let f = sc.file.as_str();
    let mut keys: BTreeMap<String, usize> = BTreeMap::new();
    let mut dids = BTreeSet::new();
    for d in &sc.dialogues {
        if !dids.insert(d.id.clone()) {
            c.err(f, d.line, format!("the dialogue \"{}\" is defined twice", d.id));
        }
        if d.items.is_empty() {
            c.err(f, d.line, format!("the dialogue \"{}\" has no lines", d.id));
        }
        for it in &d.items {
            match it {
                DItem::Line(l) => check_line(c, sc, l, &mut keys, flags),
                DItem::Choose { options, line, .. } => check_choice(c, sc, options, *line),
            }
        }
    }
}

/// One line of dialogue: its key, expression, gesture, speaker, text, condition and effects.
fn check_line(c: &mut C, sc: &Scene, l: &Line, keys: &mut BTreeMap<String, usize>, flags: &BTreeSet<String>) {
    let story = c.story;
    let f = sc.file.as_str();
    if let Some(prev) = keys.insert(l.key.clone(), l.line) {
        c.err(f, l.line, format!("the line key \"{}\" is also used on line {} (keys name the takes: they must be unique in a scene)", l.key, prev));
    }
    if !l.key.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_') {
        c.err(f, l.line, format!("line key \"{}\": letters, digits, - and _ only (it is part of a file name)", l.key));
    }
    if let Some(e) = l.expr.as_ref().filter(|e| !EXPRESSIONS.contains(&e.as_str())) {
        c.err(f, l.line, format!("unknown expression \"{}\" ({})", e, EXPRESSIONS.join(" ")));
    }
    if let Some(g) = l.gesture.as_ref().filter(|g| !GESTURES.contains(&g.as_str())) {
        c.err(f, l.line, format!("unknown gesture \"{}\" ({})", g, GESTURES.join(" ")));
    }
    match story.cast(&l.speaker) {
        None => c.err(f, l.line, format!("unknown speaker \"{}\" (story/cast.txt)", l.speaker)),
        Some(k) if k.look != Look::None => c.placed(sc, l.line, &l.speaker),
        _ => {}
    }
    if l.text.trim().is_empty() {
        c.err(f, l.line, "an empty line");
    }
    let narr = story.cast(&l.speaker).is_some_and(|k| k.look == Look::None);
    c.text(f, l.line, &l.text, narr);
    if let Some(Cond::Flag(fl) | Cond::Not(fl)) = &l.cond {
        if !flags.contains(fl) {
            c.err(f, l.line, format!("if: no scene sets the flag \"{}\"", fl));
        }
    }
    c.effects(sc, l.line, &l.then);
}

/// A choice: two to four options, each with a sound label and effects.
fn check_choice(c: &mut C, sc: &Scene, options: &[Opt], line: usize) {
    let f = sc.file.as_str();
    if options.len() < 2 {
        c.err(f, line, "a choice needs at least two options");
    }
    if options.len() > 4 {
        c.err(f, line, "a choice has at most four options (keys 1-4)");
    }
    for o in options {
        c.text(f, o.line, &o.label, true);
        c.effects(sc, o.line, &o.then);
    }
}

/// Cut scenes: every event sound and the shots end to end. Returns the line keys the cuts play.
fn check_cuts(c: &mut C, sc: &Scene) -> BTreeSet<String> {
    let f = sc.file.as_str();
    let mut used_lines = BTreeSet::new();
    for cut in &sc.cuts {
        if cut.end <= 0.0 {
            c.err(f, cut.line, format!("the timeline \"{}\" has no `<t> end` line", cut.id));
            continue;
        }
        let mut shots: Vec<(f32, f32, usize)> = vec![];
        for e in &cut.events {
            check_cut_event(c, sc, cut, e, &mut shots, &mut used_lines);
        }
        check_shots(c, sc, cut, shots);
    }
    used_lines
}

/// One event of a cut scene's timeline. A shot is added to `shots`, a line played to `used_lines`.
fn check_cut_event(c: &mut C, sc: &Scene, cut: &Cut, e: &CutEv, shots: &mut Vec<(f32, f32, usize)>, used_lines: &mut BTreeSet<String>) {
    let story = c.story;
    let f = sc.file.as_str();
    if e.t < 0.0 || e.t > cut.end + 1e-3 {
        c.err(f, e.line, format!("at {}s, outside the timeline (0 to {}s)", e.t, cut.end));
    }
    match &e.ev {
        Ev::Shot(s) => {
            shots.push((e.t, e.t + s.dur, e.line));
            for on in &s.on {
                c.subject(sc, e.line, on);
            }
            if let Some(m) = &s.from {
                if sc.mark(m).is_none() {
                    c.err(f, e.line, format!("unknown mark \"{}\"", m));
                }
            }
            if !(8.0..=400.0).contains(&s.lens) {
                c.err(f, e.line, "lens is a focal length in mm, 8 to 400");
            }
        }
        Ev::Move { cast, mark, .. } => {
            c.placed(sc, e.line, cast);
            if sc.mark(mark).is_none() {
                c.err(f, e.line, format!("unknown mark \"{}\"", mark));
            }
        }
        Ev::Face { cast, face } => {
            c.placed(sc, e.line, cast);
            c.face(sc, e.line, face);
        }
        Ev::Pose { cast, .. } => c.placed(sc, e.line, cast),
        Ev::Expr { cast, .. } => c.placed(sc, e.line, cast),
        Ev::Hand { cast, pose, side } => {
            c.placed(sc, e.line, cast);
            if !HANDS.contains(&pose.as_str()) {
                c.err(f, e.line, format!("unknown hand pose \"{}\" ({})", pose, HANDS.join(" ")));
            }
            if hand_sides(side).is_none() {
                c.err(f, e.line, format!("a hand line ends with left, right or nothing, not \"{}\"", side));
            }
        }
        Ev::Look { cast, at } => {
            c.placed(sc, e.line, cast);
            if at != "auto" && at != "ahead" {
                c.subject(sc, e.line, at);
            }
        }
        Ev::Gesture { cast, gesture } => {
            c.placed(sc, e.line, cast);
            if !GESTURES.contains(&gesture.as_str()) {
                c.err(f, e.line, format!("unknown gesture \"{}\" ({})", gesture, GESTURES.join(" ")));
            }
        }
        Ev::Line { key } => match sc.line_by_key(key) {
            None => c.err(f, e.line, format!("no line with the key \"{}\" in this scene's dialogues", key)),
            Some(_) => {
                used_lines.insert(key.clone());
            }
        },
        Ev::Music { cue } if cue != "stop" && story.cue(cue).is_none() => c.err(f, e.line, format!("unknown music cue \"{}\"", cue)),
        Ev::Title { a, b, .. } => {
            c.text(f, e.line, a, true);
            c.text(f, e.line, b, true);
        }
        // RECORD HOOK: the run's front pages and Abraham's answers (`record.rs`):
        // every answer a page may call for must be a line of the scene
        Ev::Gazette { n, secs } if !(1..=crate::record::MAX_PAGES).contains(n) || *secs <= 0.0 => {
            c.err(f, e.line, format!("gazette <n> <secs>: n is a page from 1 to {}, secs more than 0", crate::record::MAX_PAGES))
        }
        Ev::Answer { n } if !(1..=crate::record::MAX_PAGES).contains(n) => c.err(f, e.line, format!("answer <n>: n is a page from 1 to {}", crate::record::MAX_PAGES)),
        Ev::Answer { .. } => {
            for key in crate::record::ANSWER_KEYS {
                match sc.line_by_key(key) {
                    None => c.err(f, e.line, format!("answer: the Gazette's pages may call for the line \"{}\", which this scene does not have (record::ANSWER_KEYS)", key)),
                    Some(l) => {
                        if !l.then.is_empty() || l.cond.is_some() {
                            c.err(f, l.line, format!("the answer \"{}\" has an `if` or `then`: an answer is chosen by the run, not the story", key));
                        }
                        used_lines.insert(key.to_string());
                    }
                }
            }
        }
        Ev::Drive { vehicle, from, to, .. } => {
            c.vehicle(sc, e.line, vehicle);
            for m in from.iter().chain(std::iter::once(to)) {
                if sc.mark(m).is_none() {
                    c.err(f, e.line, format!("unknown mark \"{}\"", m));
                }
            }
        }
        Ev::Door { vehicle, .. } => c.vehicle(sc, e.line, vehicle),
        Ev::Ramp { vehicle, .. } => {
            c.vehicle(sc, e.line, vehicle);
            if sc.vehicles.iter().any(|v| &v.id == vehicle && v.kind != "horsebox") {
                c.err(f, e.line, format!("\"{}\" has no ramp: only a horsebox has", vehicle));
            }
        }
        Ev::Do(fx) => c.effects(sc, e.line, fx),
        _ => {}
    }
}

/// The camera has to be somewhere all the way through a cut: shots end to end, no gaps.
fn check_shots(c: &mut C, sc: &Scene, cut: &Cut, mut shots: Vec<(f32, f32, usize)>) {
    let f = sc.file.as_str();
    shots.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut at = 0.0f32;
    for (a, b, line) in &shots {
        if *a > at + 0.01 {
            c.err(f, *line, format!("timeline \"{}\": no shot from {:.2}s to {:.2}s", cut.id, at, a));
        } else if *a < at - 0.01 {
            c.err(f, *line, format!("timeline \"{}\": this shot starts at {:.2}s, before the last one ends ({:.2}s)", cut.id, a, at));
        }
        at = at.max(*b);
    }
    if shots.is_empty() {
        c.err(f, cut.line, format!("timeline \"{}\" has no shots", cut.id));
    } else if (at - cut.end).abs() > 0.01 {
        c.err(f, cut.line, format!("timeline \"{}\": the shots end at {:.2}s but the timeline ends at {:.2}s", cut.id, at, cut.end));
    }
}

/// Stages: unique, each sound, and all reachable. Returns the dialogues and cuts they play.
fn check_stages(c: &mut C, sc: &Scene, flags: &BTreeSet<String>) -> (BTreeSet<String>, BTreeSet<String>) {
    let f = sc.file.as_str();
    let mut sids = BTreeSet::new();
    let mut used_d = BTreeSet::new();
    let mut used_c = BTreeSet::new();
    if sc.stages.is_empty() && !sc.barks {
        c.err(f, sc.line, "the scene has no stages");
    }
    for st in &sc.stages {
        if !sids.insert(st.id.clone()) {
            c.err(f, st.line, format!("the stage \"{}\" is defined twice", st.id));
        }
        check_stage_verb(c, sc, st, &mut used_d, &mut used_c);
        let needs_text = !matches!(st.verb, Verb::Cut { .. } | Verb::Talk { .. } | Verb::Say { .. } | Verb::Narrate { .. } | Verb::Goto { .. } | Verb::End | Verb::Wait { .. });
        if needs_text && st.text.is_empty() {
            c.err(f, st.line, format!("the stage \"{}\" needs a `text` line: the objective the HUD shows", st.id));
        }
        c.text(f, st.text_line, &st.text, true);
        if let Some(Cond::Flag(fl) | Cond::Not(fl)) = &st.cond {
            if !flags.contains(fl) {
                c.err(f, st.line, format!("if: no scene sets the flag \"{}\"", fl));
            }
        }
        c.effects(sc, st.line, &st.start);
        c.effects(sc, st.line, &st.then);
        // (what he does when he gets there: docs/story/actions.md)
        if let Some((action, m, line)) = &st.act {
            if !ACTIONS.contains(&action.as_str()) {
                c.err(f, *line, format!("unknown action \"{}\" ({})", action, ACTIONS.join(" ")));
            }
            if sc.mark(m).is_none() {
                c.err(f, *line, format!("unknown mark \"{}\"", m));
            }
            if !matches!(st.verb, Verb::Go { .. } | Verb::Fetch { .. } | Verb::Deliver { .. }) {
                c.err(f, *line, format!("act: only a stage that ends at a place (go, fetch, deliver) has him do something there, not {}", st.verb.name()));
            }
        }
    }
    for (i, ok) in reachable(sc).iter().enumerate() {
        if !ok {
            c.err(f, sc.stages[i].line, format!("the stage \"{}\" can never be reached", sc.stages[i].id));
        }
    }
    (used_d, used_c)
}

/// A stage's verb: its marks, cast, vehicles, dialogue, cut, fighting style, job and goto.
fn check_stage_verb(c: &mut C, sc: &Scene, st: &StageDef, used_d: &mut BTreeSet<String>, used_c: &mut BTreeSet<String>) {
    let f = sc.file.as_str();
    let mark = |c: &mut C, m: &str| {
        if sc.mark(m).is_none() {
            c.err(f, st.line, format!("unknown mark \"{}\"", m));
        }
    };
    let dlg = |c: &mut C, d: &str, used: &mut BTreeSet<String>| {
        if sc.dialogue(d).is_none() {
            c.err(f, st.line, format!("no dialogue \"{}\" in this scene", d));
        }
        used.insert(d.to_string());
    };
    match &st.verb {
        Verb::Go { mark: m, .. } | Verb::Drive { mark: m, .. } | Verb::Fetch { mark: m, .. } | Verb::Deliver { mark: m, .. } => mark(c, m),
        Verb::Ride { vehicle, mark: m, .. } => {
            mark(c, m);
            match sc.vehicles.iter().find(|v| &v.id == vehicle) {
                None => c.err(f, st.line, format!("unknown vehicle \"{}\"", vehicle)),
                Some(v) if v.unhitched => c.err(f, st.line, format!("ride: \"{}\" is unhitched, with no horse in its shafts to pull it", vehicle)),
                Some(_) => {}
            }
        }
        Verb::Talk { cast, dialogue } => {
            c.placed(sc, st.line, cast);
            dlg(c, dialogue, used_d);
        }
        Verb::Say { dialogue } | Verb::Narrate { dialogue } => dlg(c, dialogue, used_d),
        Verb::Cut { cut } => {
            if sc.cut(cut).is_none() {
                c.err(f, st.line, format!("no cut \"{}\" in this scene", cut));
            }
            used_c.insert(cut.clone());
        }
        Verb::Follow { cast, mark: m } => {
            c.placed(sc, st.line, cast);
            mark(c, m);
        }
        Verb::Fight { who } => {
            for (cast, style) in who {
                c.placed(sc, st.line, cast);
                if crate::boxing::Style::from_key(style).is_none() {
                    c.err(f, st.line, format!("fight: \"{}\" is not a way of fighting (brawler, boxer, big, coward)", style));
                }
            }
        }
        Verb::Bout { cast, style, mark: m } => {
            c.placed(sc, st.line, cast);
            mark(c, m);
            if crate::boxing::Style::from_key(style).is_none() {
                c.err(f, st.line, format!("bout: \"{}\" is not a way of fighting (brawler, boxer, big, coward)", style));
            }
        }
        Verb::Chase { mark: m, .. } => mark(c, m),
        Verb::Passenger { vehicle, driver, mark: m, dialogue } => {
            mark(c, m);
            c.placed(sc, st.line, driver);
            if !sc.vehicles.iter().any(|v| &v.id == vehicle) {
                c.err(f, st.line, format!("unknown vehicle \"{}\"", vehicle));
            }
            if let Some(d) = dialogue {
                dlg(c, d, used_d);
            }
        }
        Verb::Job { kind, .. } if crate::jobs::JobKind::from_key(kind).is_none() => c.err(f, st.line, format!("unknown job kind \"{}\"", kind)),
        Verb::Goto { stage } if sc.stage_index(stage).is_none() => c.err(f, st.line, format!("goto: no stage \"{}\"", stage)),
        _ => {}
    }
}

/// Dialogues and cuts nothing plays (warnings), and barks named after who says them.
fn check_unused(c: &mut C, sc: &Scene, used_lines: &BTreeSet<String>, used_d: &BTreeSet<String>, used_c: &BTreeSet<String>) {
    let story = c.story;
    let f = sc.file.as_str();
    for d in &sc.dialogues {
        let in_cut = d.items.iter().all(|it| matches!(it, DItem::Line(l) if used_lines.contains(&l.key)));
        if sc.barks {
            // (a bark is said by the one it is named after: `director/days.rs`)
            if story.cast(&d.id).is_none() {
                c.err(f, d.line, format!("barks: the dialogue \"{}\" must be named after who says it (story/cast.txt)", d.id));
            }
        } else if !used_d.contains(&d.id) && !in_cut {
            c.warn(f, d.line, format!("the dialogue \"{}\" is not played by any stage or cut", d.id));
        }
    }
    for cut in &sc.cuts {
        if !used_c.contains(&cut.id) {
            c.warn(f, cut.line, format!("the cut \"{}\" is not played by any stage", cut.id));
        }
    }
}

/// The length in seconds of a recorded take, read from the file itself: an Ogg Opus stream's last
/// page gives its end (48000 positions a second, less the encoder's pre-skip). Other formats:
/// `None` (the timing check passes them over).
pub(crate) fn take_secs(bytes: &[u8]) -> Option<f32> {
    let page = |i: usize| bytes.get(i..i + 4) == Some(b"OggS".as_slice());
    let last = (0..bytes.len().saturating_sub(27)).rev().find(|&i| page(i))?;
    let granule = u64::from_le_bytes(bytes[last + 6..last + 14].try_into().ok()?);
    let head = bytes.windows(8).position(|w| w == b"OpusHead")?;
    let pre_skip = u16::from_le_bytes(bytes.get(head + 10..head + 12)?.try_into().ok()?) as u64;
    (granule > pre_skip && granule < 48000 * 3600).then(|| (granule - pre_skip) as f32 / 48000.0)
}

/// Step (a), with the takes: a cut scene's line whose recorded take is still playing when the
/// timeline's next line begins is cut off by it (the director starts a line on its time, and a
/// take stops when the next begins). `lens`: take id to seconds, for the takes there are. A cut
/// that ends while its last take plays is not an issue: the director holds the last picture
/// until the take is done.
pub fn take_timing(story: &Story, lens: &BTreeMap<String, f32>) -> Vec<Issue> {
    let mut out = vec![];
    for sc in &story.scenes {
        for cut in &sc.cuts {
            let lines: Vec<(f32, &str, usize)> = cut
                .events
                .iter()
                .filter_map(|e| match &e.ev {
                    Ev::Line { key } => Some((e.t, key.as_str(), e.line)),
                    _ => None,
                })
                .collect();
            for w in lines.windows(2) {
                let ((t, key, _), (t2, next, line2)) = (w[0], w[1]);
                let Some(d) = lens.get(&sc.take_id(key)) else { continue };
                if t + d > t2 + 0.05 {
                    let msg = format!("in the cut \"{}\", line {} at {}s cuts off the take of {} (at {}s, {:.1} s long): start it at {:.1}s or later", cut.id, next, t2, key, t, d, t + d + 0.1);
                    out.push(Issue { file: sc.file.clone(), line: line2, error: false, msg });
                }
            }
        }
    }
    out
}

/// The lengths of the recorded takes in `dir` (file names as `takes` lists them), by take id.
pub fn take_lengths(dir: &std::path::Path, takes: &[String]) -> BTreeMap<String, f32> {
    let mut m = BTreeMap::new();
    for f in takes {
        let Some((stem, _)) = f.rsplit_once('.') else { continue };
        if let Some(s) = std::fs::read(dir.join(f)).ok().and_then(|b| take_secs(&b)) {
            m.insert(stem.to_string(), s);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAST: &str = "ladjo \"Ladjo\" player ladjo #e8c070\nnarrator \"Narrator\" none narrator #ffffff\nabraham \"Abraham\" ped:4 abraham #9fd0ff\nsophi \"Sophi\" person:sophi sophi #ffc0c0\n";
    const WORDS: &str = "gry \"gry\" \"horse\" \"GRY\" animals \"horse\" docs\nyog \"yog\" \"fire\" \"YOG\" home \"fire\" docs\n";
    const RULES: &str = "ban-in-narration-and-hud badword\nwarn-anywhere fortune\n";
    const MUSIC: &str = "out \"x/out.opus\"\n";

    /// A scene with nothing wrong in it.
    const GOOD: &str = r#"scene 01-a
title "A"
start gate
place green "The Green"
mark gate green front 0 0
mark wagon green centre -20 -16
cast abraham at wagon face ladjo
vehicle trap trap at gate
stage walk go wagon
  text "Walk to the {gry}"
stage chat talk abraham hello
stage pic cut look
dialogue hello
  say h1 abraham "Where's your {gry}?"
  choose pick
    option yes "Tell him" then flag told
    option no "Say nothing"
  say h2 ladjo "Gone." if hello.no
cut look
  0 shot 2 wide on wagon
  0 line h1
  2 shot 1.5 close on abraham lens 85
  3.5 end
"#;

    fn story_of(cast: &str, words: &str, scene: &str) -> Story {
        parse_story(cast, words, RULES, MUSIC, &[("story/scenes/01-a.txt", scene)])
    }

    fn issues(s: &Story) -> Vec<String> {
        check(s).issues.iter().map(|i| i.to_string()).collect()
    }

    #[test]
    fn a_good_scene_has_nothing_wrong() {
        let got = issues(&story_of(CAST, WORDS, GOOD));
        assert!(got.is_empty(), "{:#?}", got);
    }

    /// Each rule, broken once in an otherwise good scene, is an error (or a warning, `!`) on the
    /// line that breaks it, saying what is wrong.
    #[test]
    fn each_rule_broken_is_reported_on_its_line() {
        // (replace, with, the line it is on (found by this text in the bad scene), what is said)
        let cases: &[(&str, &str, &str, &str)] = &[
            // the scene's head
            ("scene 01-a", "scene 01-b", "scene 01-b", "must match the file name"),
            ("title \"A\"", "title \"\"", "scene 01-a", "the scene has no title"),
            ("title \"A\"", "title \"A badword\"", "title", "\"badword\" may not be used"),
            ("start gate", "start nowhere", "scene 01-a", "start: unknown mark \"nowhere\""),
            ("start gate\n", "", "scene 01-a", "needs a `start <mark>` line"),
            ("start gate", "start gate\nmusic nope", "scene 01-a", "unknown music cue \"nope\""),
            ("start gate", "start gate\nneeds 09-z", "needs 09-z", "needs the scene \"09-z\""),
            ("start gate", "start gate\nneeds 01-a", "needs 01-a", "comes later in the story (or is this scene)"),
            ("start gate", "start gate\nneeds flag:never", "needs flag", "needs the flag \"never\""),
            ("start gate", "start gate\nplay abraham", "play abraham", "has no model of their own"),
            ("start gate", "start gate\nplay nobody", "play nobody", "play: unknown character"),
            // places and marks
            ("place green \"The Green\"", "place green \"The Green\"\nplace green \"The Green\"", "place green#2", "alias \"green\" is used twice"),
            ("place green \"The Green\"", "place green \"The Green\"\nplace moon \"The Moon\"", "place moon", "unknown place \"The Moon\""),
            ("place green \"The Green\"", "place green \"The Green\"\nplace moon \"The Moon\" fallback \"Mars\"", "place moon", "fallback place \"Mars\" is not on the map"),
            ("mark gate green front 0 0", "mark gate green front 0 0\nmark gate green front 1 1", "mark gate green front 1", "the mark \"gate\" is defined twice"),
            ("mark gate green front 0 0", "mark gate green front 0 0\nmark pit yard front 1 1", "mark pit", "which is not a `place` of this scene"),
            // vehicles, props, the set
            ("vehicle trap trap at gate", "vehicle trap rocket at gate", "vehicle", "unknown vehicle kind \"rocket\""),
            ("vehicle trap trap at gate", "vehicle trap trap at moon", "vehicle", "unknown mark \"moon\""),
            ("vehicle trap trap at gate", "vehicle trap trap at gate face nobody", "vehicle", "\"nobody\" is not a character in the scene"),
            ("vehicle trap trap at gate", "vehicle trap trap at gate\nprop p sofa at gate", "prop p", "unknown prop kind \"sofa\""),
            ("vehicle trap trap at gate", "vehicle trap trap at gate\nprop p bale at moon", "prop p", "unknown mark \"moon\""),
            ("vehicle trap trap at gate", "vehicle trap trap at gate\nclear gate 0", "clear gate", "`clear` wants a mark and a radius"),
            ("vehicle trap trap at gate", "vehicle trap trap at gate\nclear moon 10", "clear moon", "unknown mark \"moon\""),
            ("vehicle trap trap at gate", "vehicle trap trap at gate\nbackdrop gate", "backdrop", "!`backdrop` is for a scene's fight"),
            // the cast on the set
            ("cast abraham at wagon face ladjo", "cast abraham at wagon face ladjo\ncast nobody at wagon", "cast nobody", "unknown character \"nobody\""),
            ("cast abraham at wagon face ladjo", "cast abraham at wagon face ladjo\ncast narrator at wagon", "cast narrator", "is heard, not seen"),
            ("cast abraham at wagon face ladjo", "cast abraham at moon", "cast abraham", "unknown mark \"moon\""),
            ("cast abraham at wagon face ladjo", "cast abraham at wagon gesture juggle", "cast abraham", "unknown gesture \"juggle\""),
            ("cast abraham at wagon face ladjo", "cast abraham at wagon hand claw", "cast abraham", "unknown hand pose \"claw\""),
            ("cast abraham at wagon face ladjo", "cast abraham at wagon on trap", "cast abraham", "only the player"),
            ("cast abraham at wagon face ladjo", "cast abraham at wagon\ncast ladjo at gate on van", "cast ladjo", "unknown vehicle \"van\""),
            ("mark wagon green centre -20 -16", "mark wagon green centre -20 -16\nmark warm green centre 1 1\ncast sophi at warm", "cast sophi", "\"warm\" is the name of an expression"),
            // dialogue
            ("\ncut look\n", "\ndialogue hello\n  say h9 ladjo \"Hi.\"\ncut look\n", "dialogue hello#2", "the dialogue \"hello\" is defined twice"),
            ("\ncut look\n", "\ndialogue empty\ncut look\n", "dialogue empty", "the dialogue \"empty\" has no lines"),
            ("  say h2 ladjo", "  say h1 ladjo \"Again.\"\n  say h2 ladjo", "say h1 ladjo", "the line key \"h1\" is also used"),
            ("  say h2 ladjo", "  say h.3 ladjo \"Dot.\"\n  say h2 ladjo", "say h.3", "letters, digits, - and _ only"),
            ("  say h2 ladjo", "  say h3 ladjo \"Hm.\" face smug\n  say h2 ladjo", "say h3", "unknown expression \"smug\""),
            ("  say h2 ladjo", "  say h3 ladjo \"Hm.\" gesture juggle\n  say h2 ladjo", "say h3", "unknown gesture \"juggle\""),
            ("  say h2 ladjo", "  say h3 nobody \"Hm.\"\n  say h2 ladjo", "say h3", "unknown speaker \"nobody\""),
            ("  say h2 ladjo", "  say h3 sophi \"Hm.\"\n  say h2 ladjo", "say h3", "\"sophi\" is not in this scene"),
            ("  say h2 ladjo", "  say h3 ladjo \"\"\n  say h2 ladjo", "say h3", "an empty line"),
            ("  say h2 ladjo", "  say h3 narrator \"A badword.\"\n  say h2 ladjo", "say h3", "\"badword\" may not be used"),
            ("  say h2 ladjo", "  say h3 ladjo \"Hm, gry.\"\n  say h2 ladjo", "say h3", "!looks like the Romanes word"),
            ("  say h2 ladjo", "  say h3 ladjo \"A {gryy}.\"\n  say h2 ladjo", "say h3", "unknown word {gryy}"),
            ("  say h2 ladjo", "  say h3 ladjo \"Hm.\" if never\n  say h2 ladjo", "say h3", "if: no scene sets the flag \"never\""),
            ("    option no \"Say nothing\"\n", "", "choose pick", "a choice needs at least two options"),
            ("    option no \"Say nothing\"", "    option no \"Say nothing\"\n    option a \"A\"\n    option b \"B\"\n    option c \"C\"", "choose pick", "at most four options"),
            ("option yes \"Tell him\" then flag told", "option yes \"Tell him\" then learn zzz", "option yes", "unknown word \"zzz\""),
            // cut scenes
            ("  3.5 end", "  3 sound x", "cut look", "has no `<t> end` line"),
            ("  0 line h1", "  0 line h1\n  9 sound x", "9 sound", "outside the timeline"),
            ("0 shot 2 wide on wagon", "0 shot 2 wide on moon", "0 shot", "\"moon\" is not a character in the scene"),
            ("0 shot 2 wide on wagon", "0 shot 2 wide on wagon from moon", "0 shot", "unknown mark \"moon\""),
            ("lens 85", "lens 2", "2 shot", "lens is a focal length in mm"),
            ("  0 line h1", "  0 line h1\n  1 move abraham to moon", "1 move", "unknown mark \"moon\""),
            ("  0 line h1", "  0 line h1\n  1 move sophi to gate", "1 move", "\"sophi\" is not in this scene"),
            ("  0 line h1", "  0 line h1\n  1 hand abraham claw", "1 hand", "unknown hand pose \"claw\""),
            ("  0 line h1", "  0 line h1\n  1 hand abraham fist up", "1 hand", "ends with left, right or nothing"),
            ("  0 line h1", "  0 line h1\n  1 look abraham moon", "1 look", "\"moon\" is not a character"),
            ("  0 line h1", "  0 line h1\n  1 gesture abraham juggle", "1 gesture", "unknown gesture \"juggle\""),
            ("  0 line h1", "  0 line h9", "0 line", "no line with the key \"h9\""),
            ("  0 line h1", "  0 line h1\n  1 music nope", "1 music", "unknown music cue \"nope\""),
            ("  0 line h1", "  0 line h1\n  1 title \"A badword\" 2", "1 title", "\"badword\" may not be used"),
            ("  0 line h1", "  0 line h1\n  1 gazette 9 2", "1 gazette", "gazette <n> <secs>"),
            ("  0 line h1", "  0 line h1\n  1 answer 0", "1 answer", "answer <n>: n is a page"),
            ("  0 line h1", "  0 line h1\n  1 answer 1", "1 answer", "which this scene does not have (record::ANSWER_KEYS)"),
            ("  0 line h1", "  0 line h1\n  1 drive van to gate 2", "1 drive", "unknown vehicle \"van\""),
            ("  0 line h1", "  0 line h1\n  1 drive trap to moon 2", "1 drive", "unknown mark \"moon\""),
            ("  0 line h1", "  0 line h1\n  1 door van open", "1 door", "unknown vehicle \"van\""),
            ("  0 line h1", "  0 line h1\n  1 do teleport moon", "1 do", "unknown mark \"moon\""),
            ("2 shot 1.5 close", "2.5 shot 1 close", "2.5 shot", "no shot from 2.00s to 2.50s"),
            ("2 shot 1.5 close", "1.5 shot 2 close", "1.5 shot", "before the last one ends"),
            ("  3.5 end", "  4 end", "cut look", "the shots end at 3.50s but the timeline ends at 4.00s"),
            ("  0 shot 2 wide on wagon\n  0 line h1\n  2 shot 1.5 close on abraham lens 85\n", "  0 line h1\n", "cut look", "has no shots"),
            // stages
            ("stage pic cut look", "stage pic cut look\nstage pic wait 1", "stage pic wait", "the stage \"pic\" is defined twice"),
            ("stage walk go wagon", "stage walk go moon", "stage walk", "unknown mark \"moon\""),
            ("stage pic cut look", "stage pic cut look\nstage r ride van gate\n  text \"Ride\"", "stage r", "unknown vehicle \"van\""),
            ("stage chat talk abraham hello", "stage chat talk abraham hullo", "stage chat", "no dialogue \"hullo\""),
            ("stage chat talk abraham hello", "stage chat talk sophi hello", "stage chat", "\"sophi\" is not in this scene"),
            ("stage pic cut look", "stage pic cut lok", "stage pic", "no cut \"lok\""),
            ("stage pic cut look", "stage pic cut look\nstage f fight abraham:ninja\n  text \"Fight\"", "stage f", "\"ninja\" is not a way of fighting"),
            ("stage pic cut look", "stage pic cut look\nstage b bout abraham ninja gate\n  text \"Box\"", "stage b", "\"ninja\" is not a way of fighting"),
            ("stage pic cut look", "stage pic cut look\nstage j job juggling\n  text \"Job\"", "stage j", "unknown job kind \"juggling\""),
            ("stage pic cut look", "stage pic cut look\nstage g goto nowhere", "stage g", "goto: no stage \"nowhere\""),
            ("stage pic cut look", "stage pic cut look\nstage d go gate", "stage d", "needs a `text` line"),
            ("stage pic cut look", "stage pic cut look\n  if never", "stage pic", "if: no scene sets the flag \"never\""),
            ("stage pic cut look", "stage pic cut look\nstage e end\nstage lost wait 1", "stage lost", "can never be reached"),
            ("stage pic cut look", "stage pic cut look\n  then lead pony gate", "stage pic", "a horse of The Green is `cob` or `mare`"),
            ("stage pic cut look", "stage pic cut look\n  then goto nowhere", "stage pic", "goto: no stage \"nowhere\""),
            ("stage walk go wagon\n  text \"Walk to the {gry}\"\nstage chat talk abraham hello\nstage pic cut look\n", "", "scene 01-a", "the scene has no stages"),
            // what nothing plays
            ("stage pic cut look", "stage pic wait 1", "cut look", "!the cut \"look\" is not played by any stage"),
            ("stage chat talk abraham hello", "stage chat wait 1", "dialogue hello", "!the dialogue \"hello\" is not played by any stage or cut"),
            ("title \"A\"", "title \"A\"\nbarks", "dialogue hello", "must be named after who says it"),
        ];
        for (from, to, at, msg) in cases {
            assert_eq!(GOOD.matches(from).count(), 1, "`{from}` is not in the good scene once");
            let bad = GOOD.replacen(from, to, 1);
            // the line (the n-th, `#n`) that starts with `at`
            let (at, nth) = at.split_once('#').map_or((*at, 1), |(a, n)| (a, n.parse().unwrap()));
            let line = bad.lines().enumerate().filter(|(_, l)| l.trim_start().starts_with(at)).nth(nth - 1).map(|(i, _)| i + 1).unwrap_or_else(|| panic!("`{at}` not in the bad scene"));
            let (warn, msg) = match msg.strip_prefix('!') {
                Some(m) => (true, m),
                None => (false, *msg),
            };
            let want = format!("story/scenes/01-a.txt:{}: {}: ", line, if warn { "warning" } else { "error" });
            let got = issues(&story_of(CAST, WORDS, &bad));
            assert!(got.iter().any(|i| i.starts_with(&want) && i.contains(msg)), "`{to}`: expected `{want}` ... {msg} in:\n{}", got.join("\n"));
        }
    }

    /// The word list and the cast list are checked too, and the same scene id twice.
    #[test]
    fn the_word_and_cast_lists_and_scene_ids_are_checked() {
        let got = issues(&story_of(CAST, &format!("{WORDS}rom \"rom\" \"man\" \"\" people \"-\" docs\n"), GOOD));
        assert!(got.iter().any(|i| i.starts_with("story/words.txt:3: error: ") && i.contains("needs a spelling, a meaning and a respelling")), "{:#?}", got);
        let got = issues(&story_of(&CAST.replace("#9fd0ff", "#9fd"), WORDS, GOOD));
        assert!(got.iter().any(|i| i.starts_with("story/cast.txt:3: error: ") && i.contains("colour \"#9fd\" is #rrggbb")), "{:#?}", got);
        let got = issues(&story_of(&CAST.replace("narrator \"Narrator\" none narrator #ffffff\n", ""), WORDS, GOOD));
        assert!(got.iter().any(|i| i.starts_with("story/cast.txt:1: error: ") && i.contains("must have `ladjo` (the player) and `narrator`")), "{:#?}", got);
        let two = parse_story(CAST, WORDS, RULES, MUSIC, &[("story/scenes/01-a.txt", GOOD), ("story/scenes/x/01-a.txt", GOOD)]);
        let got = issues(&two);
        assert!(got.iter().any(|i| i.starts_with("story/scenes/x/01-a.txt:1: error: ") && i.contains("scene id \"01-a\" is also used by story/scenes/01-a.txt")), "{:#?}", got);
        // a fallback the map has: not an error, but the place is listed as needed
        let r = check(&story_of(CAST, WORDS, &GOOD.replace("place green \"The Green\"", "place green \"The Green\"\nplace moon \"The Moon\" fallback \"The Green\"")));
        assert_eq!(r.errors(), 0);
        assert_eq!(r.needed.iter().map(|n| (n.name.as_str(), n.fallback.as_str())).collect::<Vec<_>>(), vec![("The Moon", "The Green")]);
    }
}
