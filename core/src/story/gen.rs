//! Steps (c) and (d) of the pipeline: the voice scripts and the harness scenarios, made from the
//! story alone (and, for the scripts, the list of takes already recorded). Everything is in a
//! fixed order, so the same story always gives the same files byte for byte.
use super::data::*;
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Audio file kinds a take may be recorded as.
pub const TAKE_EXT: [&str; 6] = ["wav", "ogg", "opus", "mp3", "m4a", "flac"];

/// The recorded file for a take, if one of `takes` (file names in `voice/takes/`) is it.
pub fn take_file<'a>(takes: &'a [String], id: &str) -> Option<&'a String> {
    takes.iter().find(|f| f.rsplit_once('.').is_some_and(|(stem, ext)| stem == id && TAKE_EXT.contains(&ext.to_lowercase().as_str())))
}

fn respellings(story: &Story, text: &str) -> Vec<String> {
    words_in(text).iter().filter_map(|w| story.word(w)).map(|w| format!("{} = {} ({})", w.spelling, w.respell, w.meaning)).collect()
}

/// How a line reads aloud: the Romanes words as spelled, no braces.
pub fn spoken(story: &Story, text: &str) -> String {
    segments(text)
        .into_iter()
        .map(|s| match s {
            Seg::Text(t) => t,
            Seg::Word { id, .. } => story.word(&id).map_or(id, |w| w.spelling.clone()),
        })
        .collect()
}

fn take_block(o: &mut String, story: &Story, sc: &Scene, l: &Line, takes: &[String], with_scene: bool) {
    let id = sc.take_id(&l.key);
    let who = story.cast(&l.speaker);
    let _ = writeln!(o, "take     {}", id);
    if with_scene {
        let _ = writeln!(o, "scene    {} \"{}\"", sc.id, sc.title);
    }
    let _ = writeln!(o, "speaker  {} ({})", who.map_or(l.speaker.as_str(), |k| k.name.as_str()), l.speaker);
    let _ = writeln!(o, "line     {}", spoken(story, &l.text));
    for r in respellings(story, &l.text) {
        let _ = writeln!(o, "romanes  {}", r);
    }
    if !l.note.is_empty() {
        let _ = writeln!(o, "note     {}", l.note);
    }
    if l.cond.is_some() {
        let _ = writeln!(o, "only     on one branch of a choice");
    }
    match take_file(takes, &id) {
        Some(f) => {
            let _ = writeln!(o, "file     voice/takes/{}  (recorded)", f);
        }
        None => {
            let _ = writeln!(o, "file     voice/takes/{}.wav  (not recorded yet)", id);
        }
    }
    o.push('\n');
}

/// `voice/scripts/<scene>.txt`: every take of a scene, in the order the lines are written.
pub fn voice_script(story: &Story, sc: &Scene, takes: &[String]) -> String {
    let lines = sc.lines();
    let done = lines.iter().filter(|l| take_file(takes, &sc.take_id(&l.key)).is_some()).count();
    let mut o = String::new();
    let _ = writeln!(o, "VOICE SCRIPT: {} \"{}\" (act {}, beat {}){}", sc.id, sc.title, sc.act, sc.beat, if sc.draft { "  [DRAFT: lines not final]" } else { "" });
    let _ = writeln!(o, "Made by the story pipeline from {}. Do not edit: edit the scene and run the pipeline.", sc.file);
    let _ = writeln!(o, "Record each take as one file named as its take (voice/takes/<take>.wav; .ogg .opus .mp3 .m4a .flac also do).");
    let _ = writeln!(o, "{} takes, {} recorded.", lines.len(), done);
    o.push('\n');
    for l in lines {
        take_block(&mut o, story, sc, l, takes, false);
    }
    o
}

/// `voice/scripts/_by_actor/<voice>.txt`: everything one voice records, across all scenes.
pub fn actor_scripts(story: &Story, takes: &[String]) -> BTreeMap<String, String> {
    let mut by: BTreeMap<String, Vec<(&Scene, &Line)>> = BTreeMap::new();
    for sc in &story.scenes {
        for l in sc.lines() {
            let voice = story.cast(&l.speaker).map_or(l.speaker.clone(), |k| k.voice.clone());
            by.entry(voice).or_default().push((sc, l));
        }
    }
    let mut out = BTreeMap::new();
    for (voice, v) in by {
        let mut parts: Vec<&str> = v.iter().map(|(_, l)| l.speaker.as_str()).collect();
        parts.sort();
        parts.dedup();
        let done = v.iter().filter(|(sc, l)| take_file(takes, &sc.take_id(&l.key)).is_some()).count();
        let mut o = String::new();
        let _ = writeln!(o, "VOICE: {} (parts: {})", voice, parts.iter().map(|p| story.cast(p).map_or(p.to_string(), |k| k.name.clone())).collect::<Vec<_>>().join(", "));
        let _ = writeln!(o, "Made by the story pipeline. Do not edit.");
        let _ = writeln!(o, "{} takes, {} recorded.", v.len(), done);
        o.push('\n');
        for (sc, l) in v {
            take_block(&mut o, story, sc, l, takes, true);
        }
        out.insert(voice, o);
    }
    out
}

/// `voice/manifest.json`: which takes are recorded and which music files are here, for the page
/// (it plays only what is listed, so nothing missing is ever asked for).
pub fn manifest(story: &Story, takes: &[String], music: &[String]) -> String {
    let mut o = String::from("{\n  \"takes\": {");
    let mut first = true;
    for sc in &story.scenes {
        for l in sc.lines() {
            let id = sc.take_id(&l.key);
            if let Some(f) = take_file(takes, &id) {
                let _ = write!(o, "{}\n    \"{}\": \"{}\"", if first { "" } else { "," }, id, f);
                first = false;
            }
        }
    }
    o.push_str(if first { "},\n  \"music\": [" } else { "\n  },\n  \"music\": [" });
    let mut m: Vec<&String> = story.music.iter().map(|c| &c.file).filter(|f| music.contains(f)).collect();
    m.sort();
    m.dedup();
    for (i, f) in m.iter().enumerate() {
        let _ = write!(o, "{}\"{}\"", if i > 0 { ", " } else { "" }, f.replace('"', "'"));
    }
    o.push_str("]\n}\n");
    o
}

// ---------------------------------------------------------------------------------------------
// Scenarios
// ---------------------------------------------------------------------------------------------

/// The way a scenario plays a scene: the first option of every choice, stages whose conditions
/// hold on that path, gotos followed. Returns (stage index, flags set by then) in order.
pub fn default_path(sc: &Scene) -> (Vec<usize>, Vec<String>, Vec<String>) {
    let mut flags: Vec<String> = vec![];
    let mut learned: Vec<String> = vec![];
    let mut path = vec![];
    let mut i = 0;
    let holds = |c: &Option<Cond>, flags: &Vec<String>| match c {
        None => true,
        Some(Cond::Flag(f)) => flags.contains(f),
        Some(Cond::Not(f)) => !flags.contains(f),
    };
    let mut guard = 0;
    while i < sc.stages.len() && guard < 400 {
        guard += 1;
        let st = &sc.stages[i];
        if !holds(&st.cond, &flags) {
            i += 1;
            continue;
        }
        path.push(i);
        let mut goto = None;
        let mut eff = |fx: &[Effect], flags: &mut Vec<String>, goto: &mut Option<usize>| {
            for e in fx {
                match e {
                    Effect::Flag(f) if !flags.contains(f) => flags.push(f.clone()),
                    Effect::Unflag(f) => flags.retain(|x| x != f),
                    Effect::Learn(w) if !learned.contains(w) => learned.push(w.clone()),
                    Effect::Goto(s) => *goto = sc.stage_index(s),
                    // (the scenario sets up a run with every page: `record demo chaotic`)
                    Effect::Gazette => {
                        for k in 1..=crate::record::MAX_PAGES {
                            let f = format!("gazette.{k}");
                            if !flags.contains(&f) {
                                flags.push(f);
                            }
                        }
                    }
                    _ => {}
                }
            }
        };
        eff(&st.start, &mut flags, &mut goto);
        let dlg = match &st.verb {
            Verb::Talk { dialogue, .. } | Verb::Say { dialogue } | Verb::Narrate { dialogue } => sc.dialogue(dialogue),
            Verb::Passenger { dialogue: Some(dialogue), .. } => sc.dialogue(dialogue),
            _ => None,
        };
        if let Some(d) = dlg {
            for it in &d.items {
                match it {
                    DItem::Line(l) if holds(&l.cond, &flags) => eff(&l.then, &mut flags, &mut goto),
                    DItem::Choose { options, .. } => {
                        if let Some(o) = options.first() {
                            let f = format!("{}.{}", d.id, o.key);
                            if !flags.contains(&f) {
                                flags.push(f);
                            }
                            eff(&o.then, &mut flags, &mut goto);
                        }
                    }
                    _ => {}
                }
            }
        }
        if let Verb::Cut { cut } = &st.verb {
            if let Some(c) = sc.cut(cut) {
                for e in &c.events {
                    match &e.ev {
                        Ev::Do(fx) => eff(fx, &mut flags, &mut goto),
                        Ev::Line { key } => {
                            if let Some(l) = sc.line_by_key(key) {
                                eff(&l.then, &mut flags, &mut goto);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        eff(&st.then, &mut flags, &mut goto);
        i = match &st.verb {
            Verb::Goto { stage } => sc.stage_index(stage).unwrap_or(i + 1),
            Verb::End => sc.stages.len(),
            _ => goto.unwrap_or(i + 1),
        };
    }
    eff_done(sc, &mut flags, &mut learned);
    (path, flags, learned)
}

fn eff_done(sc: &Scene, flags: &mut Vec<String>, learned: &mut Vec<String>) {
    for e in &sc.done {
        match e {
            Effect::Flag(f) if !flags.contains(f) => flags.push(f.clone()),
            // (a flag the scene sets for itself and lets go of at its end is not expected)
            Effect::Unflag(f) => flags.retain(|x| x != f),
            Effect::Learn(w) if !learned.contains(w) => learned.push(w.clone()),
            _ => {}
        }
    }
}

fn slug(s: &str) -> String {
    s.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect::<String>().split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-")
}

/// What the first line of every scenario the pipeline writes says, and the only sign it goes by
/// when it clears away the ones it wrote before: a `story-*.hw` written by hand (`story-actions.hw`)
/// does not say it, and is left alone.
pub const MADE: &str = "(made by the story pipeline from ";

/// Whether a scenario's text is one the pipeline wrote (`MADE` in its first line).
pub fn is_made(text: &str) -> bool {
    text.lines().next().is_some_and(|l| l.starts_with('#') && l.contains(MADE))
}

/// `harness/scenarios/story-<scene>.hw`: plays the scene from its start to its end with scripted
/// input, takes a shot of every cut-scene shot and every stage, and checks that the scene is done
/// and its flags and words are set.
pub fn scenario(story: &Story, sc: &Scene) -> String {
    let (path, flags, learned) = default_path(sc);
    let mut o = String::new();
    let _ = writeln!(o, "# Story scene {} \"{}\": played start to finish {MADE}{}; do not edit)", sc.id, sc.title, sc.file);
    let _ = writeln!(o, "story reset");
    // RECORD HOOK: a scene of the Gazette's pages plays a whole run's worth (six pages)
    if sc.stages.iter().any(|st| st.start.iter().chain(&st.then).any(|e| *e == Effect::Gazette)) {
        let _ = writeln!(o, "record demo chaotic");
    }
    let _ = writeln!(o, "story start {}", sc.id);
    let _ = writeln!(o, "until story_scene == {} 10", sc.id);
    // (played as somebody else: the player is them from the start)
    if let Some((who, _)) = &sc.play {
        let _ = writeln!(o, "expect story_me == {}", who);
    }
    let _ = writeln!(o, "wait 1.5");
    for (k, &i) in path.iter().enumerate() {
        let st = &sc.stages[i];
        let label = format!("{:02}-{}", k + 1, slug(&st.id));
        let _ = writeln!(o, "# stage {} ({} {})", st.id, st.verb.name(), k + 1);
        match &st.verb {
            Verb::Cut { cut } => cut_steps(&mut o, sc, &path, k, &label, cut),
            Verb::Talk { .. } | Verb::Say { .. } => talk_steps(&mut o, sc, st, &label),
            Verb::Narrate { .. } => {
                let _ = writeln!(o, "wait 1.0");
                let _ = writeln!(o, "shot {}-narration", label);
            }
            Verb::Go { .. } | Verb::Fetch { .. } | Verb::Deliver { .. } | Verb::Follow { .. } => {
                let _ = writeln!(o, "wait 0.5");
                let _ = writeln!(o, "shot {}-objective", label);
                let _ = writeln!(o, "story goto");
                // (arriving may start a cut scene, which may open by fading out: hold it on its
                // first frame so that the shot shows the place and not the fade)
                if path.get(k + 1).is_some_and(|n| matches!(sc.stages[*n].verb, Verb::Cut { .. })) {
                    let _ = writeln!(o, "until story_mode == cut 10");
                    let _ = writeln!(o, "story seek 0");
                    let _ = writeln!(o, "wait 0.3");
                    let _ = writeln!(o, "story seek 0");
                    let _ = writeln!(o, "wait 0.9");
                } else if st.act.is_some() {
                    // (what he does there: walked up to, done, and shot halfway through)
                    let _ = writeln!(o, "until story_mode == act 10");
                    let _ = writeln!(o, "wait 1.0");
                } else {
                    let _ = writeln!(o, "wait 1.2");
                }
                let _ = writeln!(o, "shot {}-there", label);
                if let Some((action, _, _)) = &st.act {
                    let _ = writeln!(o, "wait 1.8");
                    let _ = writeln!(o, "shot {}-{}", label, action);
                }
            }
            Verb::Drive { .. } => {
                let _ = writeln!(o, "spawn hatch");
                let _ = writeln!(o, "wait 0.3");
                let _ = writeln!(o, "mount");
                let _ = writeln!(o, "until in_car == true 4");
                let _ = writeln!(o, "story goto");
                let _ = writeln!(o, "wait 1.2");
                let _ = writeln!(o, "shot {}-there", label);
            }
            Verb::Ride { vehicle, .. } => {
                let _ = writeln!(o, "story mount {}", vehicle);
                let _ = writeln!(o, "until in_car == true 4");
                let _ = writeln!(o, "wait 0.6");
                let _ = writeln!(o, "shot {}-on-the-{}", label, slug(vehicle));
                let _ = writeln!(o, "story goto");
                let _ = writeln!(o, "wait 1.5");
                let _ = writeln!(o, "shot {}-there", label);
            }
            Verb::Job { kind, .. } => job_steps(&mut o, kind, &label),
            Verb::Work { n } => {
                for _ in 0..*n {
                    let _ = writeln!(o, "job start chippy 1");
                    let _ = writeln!(o, "until job == chippy 4");
                    for _ in 0..5 {
                        let _ = writeln!(o, "job goto");
                        let _ = writeln!(o, "wait 1.0");
                    }
                    let _ = writeln!(o, "until job_last == done:chippy 15");
                }
                let _ = writeln!(o, "shot {}-worked", label);
            }
            Verb::Fight { .. } => fight_steps(&mut o, k, &label),
            Verb::Bout { .. } => bout_steps(&mut o, &label),
            Verb::Chase { cars, .. } => {
                let _ = writeln!(o, "spawn hatch");
                let _ = writeln!(o, "wait 0.3");
                let _ = writeln!(o, "mount");
                let _ = writeln!(o, "until in_car == true 4");
                let _ = writeln!(o, "until gang_cars >= 1 15");
                // (his motors all come, and come up to him, in the picture: not round the block)
                let _ = writeln!(o, "until gang_cars >= {} 15", (*cars).clamp(1, 3));
                let _ = writeln!(o, "until gang_car_dist < 30 20");
                let _ = writeln!(o, "expect gang_car_dist >= 0");
                let _ = writeln!(o, "wait 0.5");
                let _ = writeln!(o, "shot {}-chased", label);
                let _ = writeln!(o, "story goto");
                let _ = writeln!(o, "wait 1.5");
                let _ = writeln!(o, "shot {}-there", label);
                let _ = writeln!(o, "until gang_cars == 0 20");
            }
            Verb::Passenger { vehicle, .. } => {
                let _ = writeln!(o, "until in_car == true 10");
                let _ = writeln!(o, "wait 2.5");
                let _ = writeln!(o, "shot {}-in-the-{}", label, slug(vehicle));
                let _ = writeln!(o, "until car_kmh > 15 30");
                let _ = writeln!(o, "wait 2");
                let _ = writeln!(o, "shot {}-on-the-road", label);
                let _ = writeln!(o, "story goto");
                let _ = writeln!(o, "until in_car == false 30");
                let _ = writeln!(o, "wait 1");
                let _ = writeln!(o, "shot {}-there", label);
            }
            Verb::Wait { .. } | Verb::Escape | Verb::Goto { .. } | Verb::End => {}
        }
        // (after the last stage the scene is over and the next one may begin: `story_done` says so)
        if k + 1 < path.len() {
            let _ = writeln!(o, "until story_n >= {} 60", k + 1);
        }
    }
    let _ = writeln!(o, "# the scene is done and has left its mark");
    let _ = writeln!(o, "until story_done ~ {} 20", sc.id);
    let _ = writeln!(o, "wait 1.0");
    let _ = writeln!(o, "shot {:02}-end", path.len() + 1);
    for f in &flags {
        let _ = writeln!(o, "expect story_flags ~ {}", f);
    }
    for w in &learned {
        let _ = writeln!(o, "expect story_known ~ {}", w);
    }
    let _ = writeln!(o, "expect story_errors == 0");
    if sc.play.is_some() {
        let _ = writeln!(o, "# and he is Ladjo again as the next scene begins, under its dip, where he was");
        let _ = writeln!(o, "until story_me == ladjo 20");
    }
    o
}

/// A cut-scene stage: a shot of every one of its shots (sought to its clearest moment), then
/// skipped the way a player skips it.
fn cut_steps(o: &mut String, sc: &Scene, path: &[usize], k: usize, label: &str, cut: &str) {
    let _ = writeln!(o, "until story_mode == cut 10");
    if let Some(c) = sc.cut(cut) {
        let mut n = 0;
        for e in &c.events {
            if let Ev::Shot(s) = &e.ev {
                n += 1;
                // somewhere past the middle of the shot, but not while the picture
                // is faded out: the clearest of a few moments in it
                let level = |t: f32| c.events.iter().filter(|f| f.t <= t).filter_map(|f| if let Ev::Fade { out, secs } = &f.ev { Some((f.t, *out, *secs)) } else { None }).last().map_or(0.0, |(t0, out, secs)| {
                    let k = ((t - t0) / secs.max(0.01)).clamp(0.0, 1.0);
                    if out { k } else { 1.0 - k }
                });
                let mid = [0.6f32, 0.5, 0.7, 0.4, 0.8, 0.3, 0.9, 0.2, 0.1].into_iter().map(|f| e.t + s.dur * f).min_by(|a, b| (level(*a).max(0.05)).total_cmp(&level(*b).max(0.05))).unwrap_or(e.t);
                // (sought twice: a cut scene that has only just begun can let the
                // first go by and play on into its fade)
                let _ = writeln!(o, "story seek {:.2}", mid);
                let _ = writeln!(o, "wait 0.3");
                let _ = writeln!(o, "story seek {:.2}", mid);
                let _ = writeln!(o, "wait 0.9");
                let _ = writeln!(o, "shot {}-{}-{:02}-{}-{}", label, slug(cut), n, s.framing, slug(&s.on.join("-")));
            }
        }
    }
    let _ = writeln!(o, "story play");
    let _ = writeln!(o, "wait 0.4");
    // skipped the way a player skips it
    let _ = writeln!(o, "tap space");
    // (a cut straight after a cut: the mode stays `cut`, the cut changes)
    match path.get(k + 1).map(|n| &sc.stages[*n].verb) {
        Some(Verb::Cut { cut: next }) if next != cut => {
            let _ = writeln!(o, "until story_cut == {} 5", next);
        }
        _ => {
            let _ = writeln!(o, "until story_mode != cut 5");
        }
    }
}

/// A talk or say stage: a shot of the talk, each line on, and the first option of every choice
/// taken (with a shot of it).
fn talk_steps(o: &mut String, sc: &Scene, st: &StageDef, label: &str) {
    if matches!(st.verb, Verb::Talk { .. }) {
        let _ = writeln!(o, "story goto");
    }
    let _ = writeln!(o, "until story_control == true 10");
    let _ = writeln!(o, "wait 0.9");
    let _ = writeln!(o, "shot {}-talk", label);
    let dlg = match &st.verb {
        Verb::Talk { dialogue, .. } | Verb::Say { dialogue } => sc.dialogue(dialogue),
        _ => None,
    };
    let mut choices = 0;
    if let Some(d) = dlg {
        for it in &d.items {
            if let DItem::Choose { .. } = it {
                choices += 1;
                let _ = writeln!(o, "until story_mode == choose 60");
                let _ = writeln!(o, "wait 0.5");
                let _ = writeln!(o, "shot {}-choice{}", label, choices);
                let _ = writeln!(o, "tap 1");
            } else {
                let _ = writeln!(o, "wait 0.7");
                let _ = writeln!(o, "story next");
            }
        }
    }
}

/// A job stage: the job done by going to each of its targets (a vehicle found and taken home,
/// a stall's sales) until it is done.
fn job_steps(o: &mut String, kind: &str, label: &str) {
    let _ = writeln!(o, "until job == {} 6", kind);
    let _ = writeln!(o, "wait 0.6");
    let _ = writeln!(o, "shot {}-job", label);
    if ["gry", "fetch", "fair"].contains(&kind) {
        // find the vehicle, get in, take it home
        let _ = writeln!(o, "job goto");
        let _ = writeln!(o, "wait 1.0");
        let _ = writeln!(o, "shot {}-found", label);
        let _ = writeln!(o, "tap f");
        let _ = writeln!(o, "until job_in_car == true 6");
        let _ = writeln!(o, "until job_stage == 1 4");
        let _ = writeln!(o, "job goto");
    } else if kind == "stall" {
        // behind the stall, a sale (three seconds stood there), a box from the van, and so on
        let _ = writeln!(o, "job goto");
        let _ = writeln!(o, "until job_stage == 1 6");
        let _ = writeln!(o, "until job_stage == 2 12");
        for st in [3, 4, 5] {
            let _ = writeln!(o, "job goto");
            let _ = writeln!(o, "until job_stage >= {} 12", st);
        }
        let _ = writeln!(o, "job goto");
    } else {
        for _ in 0..5 {
            let _ = writeln!(o, "job goto");
            let _ = writeln!(o, "wait 1.2");
        }
    }
    let _ = writeln!(o, "until job_last == done:{} {}", kind, if kind == "stall" { 40 } else { 20 });
    let _ = writeln!(o, "wait 0.8");
    let _ = writeln!(o, "shot {}-done", label);
}

/// A fight stage: he fights it out by himself (`box auto`), with a shot squared up, fighting and
/// of a man down.
fn fight_steps(o: &mut String, k: usize, label: &str) {
    // he fights it out by himself (`box auto`), a shade harder than a player would:
    // enough to win it, not so much that it is over in two punches
    let _ = writeln!(o, "box auto on");
    let _ = writeln!(o, "box edge 2");
    let _ = writeln!(o, "until box_lock == true 10");
    let _ = writeln!(o, "wait 1.5");
    let _ = writeln!(o, "shot {}-squared-up", label);
    let _ = writeln!(o, "until box_landed >= 3 30");
    let _ = writeln!(o, "shot {}-fight", label);
    let _ = writeln!(o, "until box_kos >= 1 60");
    let _ = writeln!(o, "wait 0.6");
    let _ = writeln!(o, "shot {}-down", label);
    let _ = writeln!(o, "until story_n >= {} 120", k + 1);
    let _ = writeln!(o, "box auto off");
    let _ = writeln!(o, "box edge 1");
    let _ = writeln!(o, "expect dead == false");
}

/// A bout stage: fought by himself, with a shot of the ring, a round, the count and the win.
fn bout_steps(o: &mut String, label: &str) {
    let _ = writeln!(o, "until bout ~ gather 10");
    let _ = writeln!(o, "wait 1.5");
    let _ = writeln!(o, "shot {}-ring", label);
    let _ = writeln!(o, "box auto on");
    let _ = writeln!(o, "box edge 4");
    let _ = writeln!(o, "until bout == round 10");
    let _ = writeln!(o, "wait 2.5");
    let _ = writeln!(o, "shot {}-round", label);
    let _ = writeln!(o, "until bout == count 90");
    let _ = writeln!(o, "wait 1.5");
    let _ = writeln!(o, "shot {}-count", label);
    let _ = writeln!(o, "until bout_result == won 120");
    let _ = writeln!(o, "wait 0.6");
    let _ = writeln!(o, "shot {}-won", label);
    let _ = writeln!(o, "box auto off");
    let _ = writeln!(o, "box edge 1");
}

/// Every file the pipeline writes from the story, as (path from the repository root, contents),
/// in a fixed order.
pub fn outputs(story: &Story, takes: &[String], music: &[String]) -> Vec<(String, String)> {
    let mut v = vec![];
    for sc in &story.scenes {
        v.push((format!("voice/scripts/{}.txt", sc.id), voice_script(story, sc, takes)));
    }
    for (voice, text) in actor_scripts(story, takes) {
        v.push((format!("voice/scripts/_by_actor/{}.txt", voice), text));
    }
    v.push(("voice/manifest.json".into(), manifest(story, takes, music)));
    // (barks are never played as a scene: no scenario)
    for sc in story.scenes.iter().filter(|s| !s.barks) {
        v.push((format!("harness/scenarios/story-{}.hw", sc.id), scenario(story, sc)));
    }
    v
}

/// What the status table needs from the story side, one line per scene:
/// `id<TAB>title<TAB>errors<TAB>warnings<TAB>takes<TAB>recorded<TAB>shots`.
pub fn status_lines(story: &Story, report: &super::check::Report, takes: &[String]) -> String {
    let mut o = String::new();
    for sc in &story.scenes {
        let lines = sc.lines();
        let rec = lines.iter().filter(|l| take_file(takes, &sc.take_id(&l.key)).is_some()).count();
        let errs = report.issues.iter().filter(|i| i.error && i.file == sc.file).count();
        let warns = report.issues.iter().filter(|i| !i.error && i.file == sc.file).count();
        let shots = scenario(story, sc).lines().filter(|l| l.starts_with("shot ")).count();
        let _ = writeln!(o, "{}\t{}\t{}\t{}\t{}\t{}\t{}", sc.id, sc.title, errs, warns, lines.len(), rec, shots);
    }
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    const CAST: &str = "ladjo \"Ladjo\" player ladjo #e8c070\nnarrator \"Narrator\" none narrator #ffffff\nabraham \"Abraham\" ped:4 abe #9fd0ff\nsophi \"Sophi\" person:sophi abe #ffc0c0\n";
    const WORDS: &str = "gry \"gry\" \"horse\" \"GRY\" animals \"horse\" docs\nyog \"yog\" \"fire\" \"YOG\" home \"fire\" docs\n";
    const MUSIC: &str = "out \"x/out.opus\"\nhome \"x/home.opus\"\n";

    /// A scene whose way through has a choice, a stage only on the other branch, a goto over a
    /// stage, a cut scene, and words learned on the way.
    const SCENE: &str = r#"scene 01-a
title "A"
start gate
place green "The Green"
mark gate green front 0 0
mark wagon green centre -20 -16
cast abraham at wagon
cast sophi at gate
stage walk go wagon
  text "Walk to the {gry}"
  then learn gry
stage chat talk abraham hello
stage no go gate
  if !hello.yes
  text "Back"
stage skip goto pic
stage never go gate
  text "Never"
stage pic cut look
stage last end
dialogue hello
  say h1 abraham "Where's your {gry}?" note "dry"
  choose pick
    option yes "Tell him" then flag told; flag tmp
    option no "Say nothing"
  say h2 sophi "By the {yog}." if told
dialogue more
  say h3 abraham "Late."
cut look
  0 shot 2 wide on wagon
  0 do unflag tmp; learn yog
  2 end
done flag 01-a.done
"#;

    fn story() -> Story {
        parse_story(CAST, WORDS, "", MUSIC, &[("story/scenes/01-a.txt", SCENE)])
    }

    /// A take is found by its id whatever kind of sound file it is, and only a sound file.
    #[test]
    fn a_take_is_its_id_in_a_sound_file() {
        let takes: Vec<String> = ["01-a.h1.WAV", "01-a.h2.txt", "01-a.h20.ogg", "01-a.h3.flac"].iter().map(|s| s.to_string()).collect();
        assert_eq!(take_file(&takes, "01-a.h1").map(|s| s.as_str()), Some("01-a.h1.WAV"));
        assert_eq!(take_file(&takes, "01-a.h2"), None);
        assert_eq!(take_file(&takes, "01-a.h3").map(|s| s.as_str()), Some("01-a.h3.flac"));
        assert_eq!(take_file(&takes, "01-a.h"), None);
        let s = story();
        assert_eq!(spoken(&s, "The {gry|cob}'s by the {yog} and {zzz}."), "The gry's by the yog and zzz.");
    }

    /// The way a scenario plays the scene: the first option of every choice, the stages whose
    /// conditions hold on it, a goto followed and an end obeyed; the flags set by then (less any
    /// let go of) and the words learned, the scene's `done` with them.
    #[test]
    fn the_default_path_takes_the_first_option_and_follows_gotos() {
        let s = story();
        let sc = &s.scenes[0];
        let (path, flags, learned) = default_path(sc);
        let ids: Vec<&str> = path.iter().map(|i| sc.stages[*i].id.as_str()).collect();
        assert_eq!(ids, vec!["walk", "chat", "skip", "pic", "last"]);
        assert_eq!(flags, vec!["hello.yes", "told", "01-a.done"]);
        assert_eq!(learned, vec!["gry", "yog"]);
    }

    /// The scenario starts the scene, takes a shot of each stage (and of each shot of its cut,
    /// and of its choice), and expects the flags and words of the way through.
    #[test]
    fn the_scenario_plays_the_way_through_and_expects_what_it_leaves() {
        let s = story();
        let o = scenario(&s, &s.scenes[0]);
        let lines: Vec<&str> = o.lines().collect();
        assert!(lines[0].starts_with("# Story scene 01-a \"A\""));
        assert_eq!(&lines[1..4], &["story reset", "story start 01-a", "until story_scene == 01-a 10"]);
        let shots: Vec<&str> = lines.iter().filter_map(|l| l.strip_prefix("shot ")).collect();
        assert_eq!(shots, vec!["01-walk-objective", "01-walk-there", "02-chat-talk", "02-chat-choice1", "04-pic-look-01-wide-wagon", "06-end"]);
        // the cut is held on its first frame when the stage before it arrives (none here) ...
        assert!(!o.contains("story seek 0\n"));
        for want in ["expect story_flags ~ hello.yes", "expect story_flags ~ told", "expect story_known ~ gry", "expect story_known ~ yog", "expect story_errors == 0", "until story_done ~ 01-a 20"] {
            assert!(lines.contains(&want), "no `{want}` in:\n{o}");
        }
        assert!(!o.contains("story_flags ~ tmp") && !o.contains("record demo"));
        // played as Sophi, it says so at both ends; with the Gazette's pages, it sets up a run
        let s2 = parse_story(CAST, WORDS, "", MUSIC, &[("story/scenes/01-a.txt", &SCENE.replace("start gate", "start gate\nplay sophi").replace("  then learn gry", "  then learn gry; gazette"))]);
        let o2 = scenario(&s2, &s2.scenes[0]);
        assert!(o2.contains("expect story_me == sophi\n") && o2.contains("until story_me == ladjo 20\n") && o2.contains("record demo chaotic\n"));
        assert!(o2.contains("expect story_flags ~ gazette.6"));
    }

    /// The voice scripts: a scene's every take in order with what to say and how, which are
    /// recorded; one script per voice across the scenes (Abraham and Sophi share a voice); the
    /// manifest lists only the takes and music there are.
    #[test]
    fn the_scripts_and_manifest_list_every_take_and_what_is_recorded() {
        let s = story();
        let takes = vec!["01-a.h2.ogg".to_string()];
        let v = voice_script(&s, &s.scenes[0], &takes);
        assert!(v.contains("3 takes, 1 recorded."), "{v}");
        let block = |id: &str| v.split("\n\n").find(|b| b.starts_with(&format!("take     01-a.{id}"))).unwrap().to_string();
        let h1 = block("h1");
        assert!(h1.contains("speaker  Abraham (abraham)\nline     Where's your gry?\nromanes  gry = GRY (horse)\nnote     dry\nfile     voice/takes/01-a.h1.wav  (not recorded yet)"), "{h1}");
        assert!(block("h2").contains("only     on one branch of a choice\nfile     voice/takes/01-a.h2.ogg  (recorded)"));
        assert!(v.find("take     01-a.h1").unwrap() < v.find("take     01-a.h2").unwrap() && v.find("take     01-a.h2").unwrap() < v.find("take     01-a.h3").unwrap());
        let by = actor_scripts(&s, &takes);
        assert_eq!(by.keys().collect::<Vec<_>>(), vec!["abe"]);
        assert!(by["abe"].starts_with("VOICE: abe (parts: Abraham, Sophi)\n") && by["abe"].contains("3 takes, 1 recorded.") && by["abe"].contains("scene    01-a \"A\""));
        let m = manifest(&s, &takes, &["x/home.opus".to_string(), "x/other.opus".to_string()]);
        assert_eq!(m, "{\n  \"takes\": {\n    \"01-a.h2\": \"01-a.h2.ogg\"\n  },\n  \"music\": [\"x/home.opus\"]\n}\n");
        assert_eq!(manifest(&s, &[], &[]), "{\n  \"takes\": {},\n  \"music\": []\n}\n");
        let paths: Vec<String> = outputs(&s, &takes, &[]).into_iter().map(|p| p.0).collect();
        assert_eq!(paths, vec!["voice/scripts/01-a.txt", "voice/scripts/_by_actor/abe.txt", "voice/manifest.json", "harness/scenarios/story-01-a.hw"]);
        let status = status_lines(&s, &super::super::check::check(&s), &takes);
        assert!(status.starts_with("01-a\tA\t") && status.trim_end().ends_with("\t3\t1\t6"), "{status}");
    }
}
