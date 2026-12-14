//! The story pipeline and its runtime. `docs/STORY_PIPELINE.md` is the guide.
//!
//! - `data`: the story files (`story/`) read into scenes, stages, dialogue and timelines.
//! - `check`: step (a), everything wrong with them, by file and line.
//! - `gen`: steps (c) and (d), the voice scripts and the harness scenarios.
//! - `places`: places by name at run time (the harness's `place` lookup).
//! - `director`: the scenes played in the game.
//! - `mouth`: the takes' loudness tracks the speakers' jaws follow (made with step (c)).
//!
//! `cargo test -p chore_core --release --lib story_pipeline -- --ignored --nocapture` runs steps
//! (a), (c) and (d) on the files on disk (`node harness/story.mjs` runs it on the build machine).
pub mod check;
pub mod data;
pub mod director;
pub mod gen;
pub mod mouth;
/// Places by name (`roads::named`, in the map crate: it reads only the road network).
pub use crate::roads::named as places;

pub use director::Director;

use crate::sim::{Cue, Cued, Known, Sim};

/// A harness command `story ...` (see harness/docs/story.md). Returns false when it is not one.
pub fn command(d: &mut Director, sim: &mut Cued, args: &[&str]) -> bool {
    let a = |i: usize| args.get(i).copied().unwrap_or("");
    match a(0) {
        "start" => {
            // jumping to a scene: what it needs is taken as done
            let mut todo = vec![a(1).to_string()];
            while let Some(id) = todo.pop() {
                if let Some(sc) = data::story().scene(&id) {
                    for (n, _) in &sc.needs {
                        if let data::Need::Scene(s) = n {
                            if d.st.done.insert(s.clone()) {
                                todo.push(s.clone());
                            }
                        }
                    }
                }
            }
            d.start(sim, a(1), true);
        }
        "reset" => d.reset(sim),
        "stop" => d.stop(sim),
        "flag" => {
            if a(2) == "0" {
                d.st.flags.remove(a(1));
            } else {
                d.st.flags.insert(a(1).to_string());
            }
            sim.cue(Cue::StoryMoved);
        }
        "learn" => d.apply(sim, &data::Effect::Learn(a(1).to_string())),
        "skip" => d.skip(sim),
        "seek" => d.seek(sim, a(1).parse().unwrap_or(0.0)),
        "play" => d.play(),
        "next" => d.next(),
        "choose" => d.choose(a(1).parse().unwrap_or(1)),
        "goto" => d.goto(sim),
        "mount" => d.mount(sim, a(1)),
        "book" => d.book = a(1) != "off",
        "linedur" => d.take_length(a(1), a(2).parse().unwrap_or(0.0)),
        // the week before the fair (director/days.rs): the calendar on a day, an errand begun or
        // the night slept where he stands (as F at its place does), where `story goto` goes
        "days" => d.set_day(sim, a(1)),
        "errand" => match data::story().scene_index(a(1)).filter(|i| data::story().scenes[*i].errand) {
            Some(i) => d.begin_errand(sim, i),
            None => d.errors.push(format!("story errand: no errand {}", a(1))),
        },
        "sleep" => d.sleep(),
        // the dev menu (`?dev=1`, executor-wasm/dev.js; director/jump.rs): a scene, or a stage of
        // one, as a playthrough reaches it; Ladjo on a mark of the scene; the scenes for the menu
        "jump" => {
            d.jump(sim, a(1), args.get(2).copied(), a(3) == "keep");
        }
        "tp" => d.tp_mark(sim, a(1)),
        "list" => crate::js::panel("dev", &d.dev_list()),
        "want" => d.set_want(&**sim, a(1)),
        _ => return false,
    }
    true
}

/// The story in the app shell (`feature::Feature`): the `story` commands, the `story_*`
/// snapshot fields, what the director asks of the page (takes, music, sounds) and of the hour,
/// and its page (the `story` panel, `hw.panel`: letterbox, subtitles, choices, the wordbook). The shell still runs
/// the director each frame, gives it the input and takes its camera.
pub(crate) struct Scenes;

/// The snapshot fields of `Director::snapshot` (harness/docs/story.md).
const SNAPSHOT_KEYS: &[&str] = &[
    "story_scene", "story_stage", "story_stage_id", "story_n", "story_mode", "story_cut", "story_shot",
    "story_line", "story_text", "story_flags", "story_known", "story_words", "story_done", "story_control",
    "story_errors", "story_mouth_px", "story_me", "story_day", "story_daytext", "story_offer", "story_offers",
    "story_want", "story_want_x", "story_want_z", "story_bark", "story_bed", "story_door", "story_inside",
    "story_lamp", "story_bed_marker"
];

/// What the features see of the story (`feature::Cx::story`).
impl crate::feature::StoryView for Director {
    fn active(&self) -> bool {
        Director::active(self)
    }
    fn flag(&self, flag: &str) -> bool {
        self.st.flags.contains(flag)
    }
    fn done(&self, scene: &str) -> bool {
        self.st.done.contains(scene)
    }
    fn standing(&self, group: &str) -> i32 {
        self.st.standing.get(group).copied().unwrap_or(0)
    }
    fn swap_hud(&self, text: &str) -> String {
        Director::swap_hud(self, text)
    }
    fn snapshot(&self) -> String {
        Director::snapshot(self)
    }
    fn dip_black(&self) -> Option<bool> {
        Director::dip_black(self)
    }
    fn speaking(&self) -> bool {
        Director::holds_the_floor(self)
    }
    fn walk_to(&self) -> Option<(f32, f32, f32)> {
        Director::walk_to(self)
    }
    fn dip(&mut self, hours: f32) -> bool {
        self.dip_for(hours)
    }
    fn any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

/// The director, the simulation and the hour, for the story's own feature.
fn parts<'a>(cx: &'a mut crate::feature::Cx) -> (&'a mut Director, &'a mut Sim, &'a mut f32) {
    let (story, sim, hour) = cx.director();
    (story.downcast_mut().expect("the story the shell holds is a Director"), sim, hour)
}

impl crate::feature::Feature for Scenes {
    fn name(&self) -> &'static str {
        "story"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["story"]
    }

    fn command(&mut self, cx: &mut crate::feature::Cx, _line: &str, args: &[&str]) {
        let (story, sim, _) = parts(cx);
        command(story, &mut sim.cued(), args);
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, story: &dyn crate::feature::StoryView) -> String {
        // (PLAY-AS HOOK: whom the player is: the cast member with his look, Ladjo by default)
        let me = sim.him().look.and_then(|l| data::story().cast.iter().find(|c| c.look == data::Look::Wears(crate::look::Look::Cast(l)))).map_or("ladjo", |c| c.id.as_str());
        format!("{},\"story_me\":\"{}\"", story.snapshot(), me)
    }

    /// What the director asked for this frame: the hour, a take, music, a sound.
    fn after_story(&mut self, cx: &mut crate::feature::Cx) {
        let (story, _, hour) = parts(cx);
        for o in std::mem::take(&mut story.out) {
            use director::Out;
            match o {
                Out::Hour(h) => *hour = h.rem_euclid(24.0),
                Out::Clock(h) => *hour = (*hour + h).rem_euclid(24.0),
                Out::Voice(id) => crate::js::voice(&id),
                Out::Music(f) => crate::js::music(&f),
                Out::Sound(n) => crate::js::sfx(n, 0.8),
            }
        }
        // (the director changes the hour only under a fade or a cut: it needs to know it)
        story.hour = *hour;
    }

    /// Its page, when something on it has changed.
    fn frame(&mut self, cx: &mut crate::feature::Cx) {
        let (story, sim, _) = parts(cx);
        if let Some(u) = story.ui(sim) {
            crate::js::panel("story", &u);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::data::*;
    use super::director::{Director, KNOWN};
    use super::*;
    use crate::sim::Input;

    const CAST: &str = "ladjo \"Ladjo\" player ladjo #e8c070\nnarrator \"Narrator\" none narrator #ffffff\nabraham \"Abraham\" ped:4 abraham #9fd0ff\n";
    const WORDS: &str = "gry \"gry\" \"horse\" \"GRY\" animals \"horse\" docs\nyog \"yog\" \"fire\" \"YOG\" home \"fire\" docs\n";
    const RULES: &str = "ban-in-narration-and-hud badword\nwarn-anywhere fortune\n";
    const MUSIC: &str = "out \"x/out.opus\"\n";

    fn scene(text: &str) -> Story {
        parse_story(CAST, WORDS, RULES, MUSIC, &[("story/scenes/01-a.txt", text)])
    }

    const GOOD: &str = r#"
scene 01-a
title "A"
act 1
beat 1
start gate
place green "The Green"
mark gate green front 0 0
mark wagon green centre -20 -16
cast abraham at wagon face ladjo
stage walk go wagon
  text "Walk to the {varder|wagon}"
stage chat talk abraham hello
stage pic cut look
dialogue hello
  say h1 abraham "Where's your {gry}?" note "dry"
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

    fn errors(s: &Story) -> Vec<String> {
        check::check(s).issues.into_iter().filter(|i| i.error).map(|i| i.to_string()).collect()
    }

    #[test]
    fn tokens_quotes_comments_and_effects() {
        assert_eq!(tokens("say k1 ladjo \"Now then.\" # a comment").unwrap(), vec!["say", "k1", "ladjo", "Now then."]);
        assert_eq!(tokens("then flag a; learn gry").unwrap(), vec!["then", "flag", "a", ";", "learn", "gry"]);
        assert_eq!(tokens("x \"\" y").unwrap(), vec!["x", "", "y"]);
        assert!(tokens("say \"unclosed").is_err());
        assert_eq!(segments("the {gry|cob}'s off"), vec![Seg::Text("the ".into()), Seg::Word { id: "gry".into(), english: Some("cob".into()) }, Seg::Text("'s off".into())]);
        assert_eq!(words_in("{gry} and {yog} and {gry}"), vec!["gry", "yog"]);
    }

    #[test]
    fn a_good_scene_parses_into_its_parts() {
        let s = scene(GOOD);
        let sc = &s.scenes[0];
        assert_eq!(sc.id, "01-a");
        assert_eq!(sc.stages.len(), 3);
        assert_eq!(sc.stages[0].verb, Verb::Go { mark: "wagon".into(), r: 4.0 });
        assert_eq!(sc.lines().len(), 2);
        assert_eq!(sc.cuts[0].end, 3.5);
        assert_eq!(sc.marks[1].frame, Frame::Centre);
        let errs = errors(&s);
        // only `varder` is unknown here (this test's word list has two words)
        assert_eq!(errs.len(), 1, "{:?}", errs);
        assert!(errs[0].starts_with("story/scenes/01-a.txt:12:") && errs[0].contains("{varder}"), "{}", errs[0]);
    }

    #[test]
    fn the_checker_names_file_and_line_for_each_mistake() {
        let bad = GOOD
            .replace("cast abraham at wagon face ladjo", "cast abraham at wagon face ladjo\ncast nobody at wagon")
            .replace("place green \"The Green\"", "place green \"The Green\"\nplace moon \"The Moon\"")
            .replace("Where's your {gry}?", "Where's your {gryy}?")
            .replace("stage pic cut look", "stage pic cut look\nstage away goto walk\nstage lost wait 1")
            .replace("  say h2 ladjo", "  say h3 sophi \"Hello.\"\n  say h2 ladjo")
            .replace("2 shot 1.5 close", "2.5 shot 1 close")
            .replace("title \"A\"", "title \"A badword\"\nneeds 09-z flag:never");
        let s = scene(&bad);
        let errs = errors(&s).join("\n");
        let line_of = |needle: &str| bad.lines().position(|l| l.contains(needle)).unwrap() + 1;
        for (needle, msg) in [
            ("cast nobody", "unknown character \"nobody\""),
            ("place moon", "unknown place \"The Moon\""),
            ("{gryy}", "unknown word {gryy}"),
            ("stage lost", "can never be reached"),
            ("needs 09-z", "needs the scene \"09-z\""),
            ("needs 09-z", "needs the flag \"never\""),
            ("say h3 sophi", "unknown speaker \"sophi\""),
            ("2.5 shot", "no shot from 2.00s to 2.50s"),
            ("title \"A badword", "\"badword\" may not be used"),
        ] {
            let want = format!("story/scenes/01-a.txt:{}: error: ", line_of(needle));
            assert!(errs.lines().any(|e| e.starts_with(&want) && e.contains(msg)), "expected `{}` ... {} in:\n{}", want, msg, errs);
        }
        // a character in the cast file who is not in the scene
        let absent = GOOD.replace("  say h2 ladjo \"Gone.\"", "  say h2 abraham \"Gone.\"").replace("cast abraham at wagon face ladjo", "");
        let errs = errors(&scene(&absent)).join("\n");
        assert!(errs.contains("\"abraham\" is not in this scene"), "{}", errs);
        // a fortune teller draws a warning, not an error
        let warn = check::check(&scene(&GOOD.replace("Gone.", "Gone, like the fortune said."))).issues;
        assert!(warn.iter().any(|i| !i.error && i.msg.contains("fortune")));
    }

    #[test]
    fn take_ids_come_from_keys_and_survive_new_lines() {
        let s = scene(GOOD);
        let before = gen::voice_script(&s, &s.scenes[0], &[]);
        assert!(before.contains("take     01-a.h1") && before.contains("take     01-a.h2"));
        assert!(before.contains("romanes  gry = GRY (horse)"));
        // a line written in above them changes nothing for the others
        let more = scene(&GOOD.replace("  say h1 abraham", "  say h0 abraham \"Now then.\"\n  say h1 abraham"));
        let after = gen::voice_script(&more, &more.scenes[0], &[]);
        let ids = |t: &str| t.lines().filter(|l| l.starts_with("take ")).map(|l| l.to_string()).collect::<Vec<_>>();
        assert_eq!(ids(&after), vec!["take     01-a.h0", "take     01-a.h1", "take     01-a.h2"]);
        let block = |t: &str, id: &str| t.split("\n\n").find(|b| b.starts_with(&format!("take     {}", id))).unwrap().to_string();
        assert_eq!(block(&before, "01-a.h1"), block(&after, "01-a.h1"));
        // a recorded take is found by its id, whatever the kind of file
        let rec = gen::voice_script(&s, &s.scenes[0], &["01-a.h1.ogg".to_string(), "notes.txt".to_string()]);
        assert!(rec.contains("voice/takes/01-a.h1.ogg  (recorded)") && rec.contains("1 recorded"));
    }

    #[test]
    fn the_pipeline_output_is_the_same_every_time() {
        use embedded::*;
        let a = parse_story(CAST, WORDS, RULES, MUSIC, SCENES);
        let b = parse_story(CAST, WORDS, RULES, MUSIC, SCENES);
        let takes = vec!["01-out.gate1.wav".to_string()];
        let (oa, ob) = (gen::outputs(&a, &takes, &[]), gen::outputs(&b, &takes, &[]));
        assert_eq!(oa, ob);
        assert!(oa.iter().any(|(p, _)| p == "harness/scenarios/story-01-out.hw"));
        assert!(oa.iter().any(|(p, _)| p == "voice/scripts/_by_actor/ladjo.txt"));
        // and nothing in it depends on the order the scenes were read in
        let mut rev: Vec<(&str, &str)> = SCENES.to_vec();
        rev.reverse();
        let c = parse_story(CAST, WORDS, RULES, MUSIC, &rev);
        let oc = gen::outputs(&c, &takes, &[]);
        let find = |o: &Vec<(String, String)>, p: &str| o.iter().find(|q| q.0 == p).unwrap().1.clone();
        assert_eq!(find(&oa, "voice/scripts/02-the-green.txt"), find(&oc, "voice/scripts/02-the-green.txt"));
        assert_eq!(find(&oa, "harness/scenarios/story-03-graft.hw"), find(&oc, "harness/scenarios/story-03-graft.hw"));
    }

    #[test]
    fn the_story_in_the_build_is_clean() {
        let s = data::story();
        let r = check::check(s);
        let errs: Vec<String> = r.issues.iter().filter(|i| i.error).map(|i| i.to_string()).collect();
        assert!(errs.is_empty(), "story errors:\n{}", errs.join("\n"));
        assert!(s.scenes.len() >= 4);
        // the slice teaches about ten words and makes the player choose at least once
        let learned: std::collections::BTreeSet<String> = s.scenes.iter().take(4).flat_map(|sc| gen::default_path(sc).2).collect();
        assert!(learned.len() >= 10, "{:?}", learned);
    }

    #[test]
    fn state_survives_a_save() {
        let mut st = super::director::State::default();
        st.flags.insert("offer.quiet".into());
        st.words.insert("gry".into(), KNOWN);
        st.done.insert("01-out".into());
        st.standing.insert("estate".into(), -2);
        st.scene = Some("02-the-green".into());
        let saved = format!("v1;cash=5;{}", st.save());
        assert_eq!(super::director::State::load(&saved), st);
    }

    /// Plays a scene of the real story in the simulation, doing what each stage asks.
    fn play(scene: &str, max_s: f32) -> (Director, crate::sim::Sim, Vec<String>) {
        let mut sim = crate::sim::Sim::new(20261);
        let mut d = Director::default();
        assert!(d.start(&mut sim.cued(), scene, true), "{:?}", d.errors);
        let dt = 1.0 / 30.0;
        let mut seen: Vec<String> = vec![];
        let mut t = 0.0;
        while t < max_s && !d.st.done.contains(scene) {
            let snap = d.snapshot();
            let field = |k: &str| snap.split(&format!("\"{}\":", k)).nth(1).map(|r| r.split(',').next().unwrap().trim_matches('"').to_string()).unwrap_or_default();
            let (mode, sid) = (field("story_mode"), field("story_stage_id"));
            if seen.last() != Some(&sid) && !sid.is_empty() && field("story_scene") == scene {
                seen.push(sid.clone());
            }
            let mut inp = Input::default();
            let mut pressed = 0;
            match mode.as_str() {
                "cut" => pressed = crate::js::K_SPACE,
                "choose" => inp.weapon = Some(0),
                "talk" => inp.use_pressed = (t * 2.0) as i32 % 2 == 0,
                "job" | "approach" => {
                    if (t * 4.0) as i32 % 8 == 0 {
                        d.goto(&mut sim.cued());
                    }
                }
                _ => {}
            }
            d.input(&mut inp, pressed);
            sim.step(&inp, dt);
            d.update(&mut sim.cued(), dt);
            // a gry job: on to the trap and home
            if crate::jobs::on(&sim).is_some_and(|j| j.kind == crate::jobs::JobKind::Gry) && (t * 4.0) as i32 % 8 == 0 {
                if sim.him().car.is_none() {
                    crate::jobs::with(&mut sim, |j, s| j.job_goto(s));
                    sim.mount_nearest();
                } else {
                    crate::jobs::with(&mut sim, |j, s| j.job_goto(s));
                }
            }
            t += dt;
        }
        (d, sim, seen)
    }

    #[test]
    fn the_director_plays_the_first_lesson_through_its_stages() {
        let (d, _sim, seen) = play("04-the-old-man", 400.0);
        eprintln!("04 stages: {:?}", seen);
        assert!(d.st.done.contains("04-the-old-man"), "stuck after {:?}: {}", seen, d.snapshot());
        let sc = data::story().scene("04-the-old-man").unwrap();
        let (path, flags, learned) = gen::default_path(sc);
        let want: Vec<String> = path.iter().map(|i| sc.stages[*i].id.clone()).filter(|id| seen.contains(id)).collect();
        assert_eq!(seen, want, "stages out of order");
        assert!(seen.len() >= path.len() - 1, "{:?} vs {:?}", seen, path);
        for f in flags {
            assert!(d.st.flags.contains(&f), "flag {} not set", f);
        }
        for w in learned {
            assert!(d.st.known(&w), "word {} not learned", w);
        }
        assert!(d.errors.is_empty(), "{:?}", d.errors);
    }

    #[test]
    fn the_director_plays_the_release_with_its_cut_scene_and_choice() {
        let (d, _sim, seen) = play("01-out", 500.0);
        assert!(d.st.done.contains("01-out"), "stuck after {:?}: {}", seen, d.snapshot());
        assert!(d.st.flags.iter().any(|f| f.starts_with("search.")), "{:?}", d.st.flags);
    }

    #[test]
    fn known_words_change_the_hud() {
        let mut d = Director::default();
        assert_eq!(d.swap_hud("THE WAGON \u{b7} WORK"), "THE WAGON \u{b7} WORK");
        d.st.words.insert("varder".into(), KNOWN);
        d.st.words.insert("gry".into(), KNOWN);
        assert_eq!(d.swap_hud("THE WAGON \u{b7} WORK"), "THE VARDER \u{b7} WORK");
        assert_eq!(d.swap_hud("Get the horse home"), "Get the gry home");
        assert_eq!(d.swap_hud("Horses"), "Horses");
        assert_eq!(d.render_hud("Feed the {gry|cob}"), "Feed the gry");
        d.st.words.clear();
        assert_eq!(d.render_hud("Feed the {gry|cob}"), "Feed the cob");
        // a plural's ending goes on the word and on its gloss, inside the highlight
        assert_eq!(d.render_sub("The {gry}s, all of them."), "The [[grys|horses]], all of them.");
        assert_eq!(d.render_sub("A {gry}."), "A [[gry|horse]].");
        d.st.words.insert("gry".into(), KNOWN);
        assert_eq!(d.render_sub("The {gry}s"), "The [[grys|]]");
    }

    /// A take's length is read from the Ogg Opus file; a cut's line that starts while the last
    /// take still plays is a warning, with the time it should start at.
    #[test]
    fn a_cut_line_that_cuts_off_a_take_is_a_warning() {
        // an Ogg Opus file in outline: the header page with OpusHead (pre-skip 312), and a last
        // page whose granule position is 312 + 3 s
        let mut b = vec![];
        b.extend_from_slice(b"OggS\0\x02");
        b.extend_from_slice(&0u64.to_le_bytes());
        b.extend_from_slice(&[0; 13]);
        b.extend_from_slice(b"OpusHead\x01\x01");
        b.extend_from_slice(&312u16.to_le_bytes());
        b.extend_from_slice(&[0; 40]);
        b.extend_from_slice(b"OggS\0\x04");
        b.extend_from_slice(&(312u64 + 3 * 48000).to_le_bytes());
        b.extend_from_slice(&[0; 30]);
        assert!((check::take_secs(&b).unwrap() - 3.0).abs() < 1e-3);
        let story = data::story();
        let sc = story.scenes.iter().find(|s| s.cuts.iter().any(|c| c.events.iter().filter(|e| matches!(e.ev, Ev::Line { .. })).count() >= 2)).unwrap();
        let cut = sc.cuts.iter().find(|c| c.events.iter().filter(|e| matches!(e.ev, Ev::Line { .. })).count() >= 2).unwrap();
        let lines: Vec<(f32, String)> = cut.events.iter().filter_map(|e| if let Ev::Line { key } = &e.ev { Some((e.t, key.clone())) } else { None }).collect();
        let gap = lines[1].0 - lines[0].0;
        let mut lens = std::collections::BTreeMap::new();
        lens.insert(sc.take_id(&lines[0].1), gap - 0.5);
        assert!(check::take_timing(story, &lens).is_empty(), "a take that ends in time is fine");
        lens.insert(sc.take_id(&lines[0].1), gap + 1.0);
        let w = check::take_timing(story, &lens);
        assert!(w.iter().any(|i| !i.error && i.file == sc.file && i.msg.contains(&format!("cuts off the take of {} ", lines[0].1))), "{:?}", w);
    }

    /// Clears what the pipeline wrote before it writes again, so that the generated places hold
    /// nothing but what the story makes: the voice scripts' folder, and each
    /// `harness/scenarios/story-*.hw` that says it was made by the pipeline (`gen::is_made`); a
    /// scenario written by hand under the same prefix (`story-actions.hw`) is kept.
    fn clear_made(root: &std::path::Path) {
        use std::fs;
        let _ = fs::remove_dir_all(root.join("voice/scripts"));
        for e in fs::read_dir(root.join("harness/scenarios")).unwrap().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with("story-") && n.ends_with(".hw") && fs::read_to_string(e.path()).is_ok_and(|t| gen::is_made(&t)) {
                fs::remove_file(e.path()).unwrap();
            }
        }
    }

    /// The pipeline's clearing keeps a hand-written `story-*.hw` (the real `story-actions.hw`)
    /// and every other scenario, and takes away the ones it made (as `gen::scenario` writes them)
    /// and the voice scripts.
    #[test]
    fn clearing_keeps_hand_written_scenarios() {
        use std::fs;
        let root = std::env::temp_dir().join(format!("chore-story-clear-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("harness/scenarios")).unwrap();
        fs::create_dir_all(root.join("voice/scripts")).unwrap();
        fs::write(root.join("voice/scripts/01-out.txt"), "a script\n").unwrap();
        let actions = include_str!("../../harness/scenarios/story-actions.hw");
        fs::write(root.join("harness/scenarios/story-actions.hw"), actions).unwrap();
        fs::write(root.join("harness/scenarios/smoke.hw"), "# not the story's\n").unwrap();
        let story = data::story();
        let sc = &story.scenes[0];
        let made = format!("story-{}.hw", sc.id);
        fs::write(root.join("harness/scenarios").join(&made), gen::scenario(story, sc)).unwrap();
        clear_made(&root);
        let left = |n: &str| root.join("harness/scenarios").join(n).exists();
        assert!(left("story-actions.hw"), "the hand-written story-actions.hw was deleted");
        assert_eq!(fs::read_to_string(root.join("harness/scenarios/story-actions.hw")).unwrap(), actions);
        assert!(left("smoke.hw"));
        assert!(!left(&made), "{made}, made by the pipeline, was not cleared");
        assert!(!root.join("voice/scripts").exists());
        let _ = fs::remove_dir_all(&root);
    }

    /// Steps (a), (c) and (d) on the story files on disk: check them, and if they are clean,
    /// write the voice scripts, the manifest and the scenarios; and the facts the status table
    /// needs into harness/out/story/. Fails (non-zero exit) on any error, listing each with its
    /// file and line.
    #[test]
    #[ignore]
    fn story_pipeline() {
        use std::fs;
        use std::path::Path;
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
        let read = |p: &str| fs::read_to_string(root.join(p)).unwrap_or_default();
        let mut files: Vec<String> = fs::read_dir(root.join("story/scenes")).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string()).filter(|f| f.ends_with(".txt")).map(|f| format!("story/scenes/{}", f)).collect();
        files.sort();
        let texts: Vec<(String, String)> = files.iter().map(|f| (f.clone(), read(f))).collect();
        let refs: Vec<(&str, &str)> = texts.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        let story = parse_story(&read("story/cast.txt"), &read("story/words.txt"), &read("story/rules.txt"), &read("story/music.txt"), &refs);
        let mut report = check::check(&story);
        // every scene file must be compiled in
        let listed: Vec<&str> = embedded::SCENES.iter().map(|s| s.0).collect();
        for f in &files {
            if !listed.contains(&f.as_str()) {
                report.issues.push(Issue { file: f.clone(), line: 1, error: true, msg: "this scene is not compiled in: add it to `embedded::SCENES` in core/src/story/data.rs".into() });
            }
        }
        let list = |dir: &str| -> Vec<String> {
            let mut v = vec![];
            let mut stack = vec![root.join(dir)];
            while let Some(d) = stack.pop() {
                for e in fs::read_dir(&d).into_iter().flatten().flatten() {
                    let p = e.path();
                    if p.is_dir() {
                        stack.push(p);
                    } else {
                        v.push(p.strip_prefix(root.join(dir)).unwrap().to_string_lossy().to_string());
                    }
                }
            }
            v.sort();
            v
        };
        let takes = list("voice/takes");
        let music = list("assets/music");
        // a cut's lines against the real lengths of their takes
        report.issues.extend(check::take_timing(&story, &check::take_lengths(&root.join("voice/takes"), &takes)));
        for i in &report.issues {
            println!("{}", i);
        }
        // the staged walks on the town as built that are blocked or have no way (warnings:
        // `director::tests::every_staged_walk_has_a_clear_way` holds them to its list)
        for w in director::walks::staged_walks(&[]) {
            println!("warning: {w}");
        }
        let out = root.join("harness/out/story");
        fs::create_dir_all(&out).unwrap();
        fs::write(out.join("check.txt"), report.issues.iter().map(|i| format!("{}\n", i)).collect::<String>()).unwrap();
        fs::write(out.join("scenes.tsv"), gen::status_lines(&story, &report, &takes)).unwrap();
        fs::write(out.join("needed-places.txt"), report.needed.iter().map(|n| format!("{}\t{}\t{}\t{}\n", n.scene, n.name, n.fallback, n.missing_in)).collect::<String>()).unwrap();
        let errors = report.errors();
        if errors > 0 {
            panic!("{} errors in the story files: nothing was generated", errors);
        }
        clear_made(&root);
        let outputs = gen::outputs(&story, &takes, &music);
        for (p, text) in &outputs {
            let full = root.join(p);
            fs::create_dir_all(full.parent().unwrap()).unwrap();
            fs::write(&full, text).unwrap();
        }
        // the mouth tracks, from the takes (mouth.rs)
        match mouth::make(&root, &takes) {
            Ok(n) => println!("mouth tracks: {n} takes -> story/mouth/tracks.txt"),
            Err(e) => println!("mouth tracks not made ({e}): story/mouth/tracks.txt left as it was"),
        }
        // the viseme tracks are made by Rhubarb (harness/remote.sh lipsync), not here: say which takes lack one
        let ids: Vec<&str> = takes.iter().filter_map(|f| f.rsplit_once('.')).filter(|(id, ext)| !id.contains('/') && ["wav", "ogg", "opus", "mp3", "m4a", "flac"].contains(ext)).map(|p| p.0).collect();
        let missing: Vec<&&str> = ids.iter().filter(|id| !mouth::has_visemes(id)).collect();
        println!("viseme tracks: {} of {} takes{}", ids.len() - missing.len(), ids.len(), if missing.is_empty() { String::new() } else { format!(" (run harness/remote.sh lipsync for {})", missing.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(" ")) });
        println!("story: {} scenes, {} lines, {} takes recorded, {} files written, {} warnings", story.scenes.len(), story.scenes.iter().map(|s| s.lines().len()).sum::<usize>(), takes.len(), outputs.len(), report.issues.len());
    }
}
