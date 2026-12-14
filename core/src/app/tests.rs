//! Tests of the app shell: fixed steps and seeds, the contracts with the harness and the page
//! (commands, snapshot fields, the HUD), and a golden of everything the page is told.
use crate::sun::sun_at;
use super::*;

mod chase;
mod crowdcam;
mod feel;
mod firsts;
mod handback;
mod mirror;
mod save;
mod tiles;
mod told;

#[test]
fn default_hour_puts_the_sun_where_the_painted_sky_has_it() {
    // at the opening hour the sun is just up, on the painted sky's bearing (the painted sun stands
    // higher: it is the WebGL client's one fixed morning)
    let (a, b) = (sun_at(DEFAULT_HOUR), crate::tex::sun_dir());
    let bearing = |v: [f32; 3]| v[0].atan2(-v[2]).to_degrees();
    assert!((bearing(a) - bearing(b)).abs() < 2.0, "sun {a:?} is on bearing {}, the painted one on {}", bearing(a), bearing(b));
    let el = |h: f32| sun_at(h)[1].asin().to_degrees();
    assert!((2.0..10.0).contains(&el(DEFAULT_HOUR)), "sun {} degrees up at the opening hour", el(DEFAULT_HOUR));
    // up at noon, night at 03:00 (not a twilight), first light at 05:00, just up at 06:00, setting
    // in the evening
    assert!(el(13.0) > 45.0 && el(0.0) < -15.0 && el(3.0) < -12.0);
    assert!((-6.0..0.0).contains(&el(5.0)) && (0.0..8.0).contains(&el(6.0)));
    assert!(el(20.0) > 0.0 && el(21.5) < 0.0);
}

/// The snapshot without `fps`, the one field that follows the wall clock.
fn without_fps(s: &str) -> String {
    let a = s.find("\"fps\":").expect("fps in the snapshot");
    let b = a + s[a..].find(',').unwrap();
    format!("{}{}", &s[..a], &s[b + 1..])
}

/// Fixed-step mode: the same frames give the same game, whatever the frames really took.
#[test]
fn fixed_step_runs_the_same_whatever_the_frame_rate() {
    let run = |dts: &[f32]| {
        let mut a = App::new();
        a.fixed_step = true;
        for k in 0..240 {
            // he walks for two seconds, then sprints
            a.keys = js::K_W | if k >= 120 { js::K_SHIFT } else { 0 };
            a.frame(dts[k % dts.len()]);
        }
        without_fps(&a.snapshot_json())
    };
    let steady = run(&[1.0 / 60.0]);
    let ragged = run(&[0.004, 0.05, 0.033, 0.1, 0.011]);
    assert_eq!(steady, ragged);
    assert!(steady.starts_with("{\"t\":4.00,"), "four seconds of game time in 240 frames: {steady}");
}

/// The hit-pause in fixed-step mode (`?auto=test`): a heavy blow's three frames hold the world
/// exactly three frames, whatever the frames really took, and the fourth steps it again; under
/// `speed` it holds as much longer; and a real fight's blows set it: with the rule `weight`
/// (`boxing/weight.rs`) a clean one 2 to 7 frames by how hard it was, a knockdown 8, one on a
/// guard 1; with it off a clean one 2 to 4 and one on a guard none.
#[test]
fn the_hit_pause_holds_the_world_for_its_frames() {
    use crate::compare::{self, Rule};
    let mut a = App::new();
    a.fixed_step = true;
    for _ in 0..3 {
        a.frame(1.0 / 60.0);
    }
    let held = |a: &mut App, frames: usize, dt: f32| {
        crate::fight::mine(&mut a.sim).hitstop = 3.0 * crate::fight::HITSTOP_FRAME;
        let t0 = a.sim.time;
        let mut still = 0;
        for _ in 0..frames {
            let t = a.sim.time;
            a.frame(dt);
            if a.sim.time == t {
                still += 1;
            }
        }
        assert!(a.sim.time > t0);
        still
    };
    assert_eq!(held(&mut a, 6, 1.0 / 60.0), 3);
    assert_eq!(held(&mut a, 6, 0.1), 3, "fixed step: the frame's real length does not matter");
    a.time_scale = 0.25;
    assert_eq!(held(&mut a, 20, 1.0 / 60.0), 12, "a quarter speed holds it four times as many frames");
    a.time_scale = 1.0;
    // a fight: every clean blow landed or taken holds it, and a blow on a guard as the rule says
    let fight = |weight: bool| {
        compare::set(Rule::Weight, weight);
        let mut a = App::new();
        a.fixed_step = true;
        for _ in 0..3 {
            a.frame(1.0 / 60.0);
        }
        a.command("box spar brawler 1");
        a.command("box auto on");
        a.command("box edge 2");
        let (mut most, mut held_frames, mut blows, mut guarded) = (0.0f32, 0, 0, None::<f32>);
        let mut last = (0, 0);
        let mut said = String::new();
        let mut before = 0.0;
        for _ in 0..(60 * 25) {
            a.frame(1.0 / 60.0);
            let b = crate::fight::of(&a.sim);
            most = most.max(b.hitstop);
            let now = (b.landed, b.taken);
            if now != last {
                blows += 1;
                last = now;
            }
            if b.last != said {
                said = b.last.clone();
                // (a guard's hold, not what is left of a clean blow's before it)
                if said.ends_with("blocked") && before == 0.0 {
                    guarded = Some(guarded.unwrap_or(0.0).max(b.hitstop));
                }
            }
            before = b.hitstop;
            if b.hitstop > 0.0 {
                held_frames += 1;
            }
        }
        compare::set(Rule::Weight, true);
        assert!(blows >= 3, "{blows} clean blows in 25 s");
        assert!(held_frames >= blows, "{held_frames} frames held for {blows} blows");
        (most / crate::fight::HITSTOP_FRAME, guarded.map(|g| g / crate::fight::HITSTOP_FRAME))
    };
    let (most, guarded) = fight(false);
    assert!((2.0 - 1e-3..=4.0 + 1e-3).contains(&most), "the rule off: the longest pause {most} frames");
    assert!(guarded.map_or(true, |g| g < 1e-3), "the rule off: none on a guard ({guarded:?})");
    let (most, guarded) = fight(true);
    assert!((2.0 - 1e-3..=8.0 + 1e-3).contains(&most), "the longest pause {most} frames");
    assert!(guarded.map_or(true, |g| (g - 1.0).abs() < 1e-3 || (g - 2.0).abs() < 1e-3), "a frame on a guard, two broken ({guarded:?})");
}

/// A press is remembered (the rule `buffer`, `boxing/buffer.rs`): a jab pressed in the last
/// frames of a slip is thrown as the slip ends, and a cross pressed while the picture is held on
/// a blow, the key let go before it moves again, is thrown when his hand is back; with the rule
/// off neither is, as before it.
#[test]
fn a_press_he_cannot_act_on_yet_is_thrown_when_he_is_free() {
    use crate::boxing::Move;
    use crate::compare::{self, Rule};
    let run = |rule: bool| -> (bool, bool) {
        compare::set(Rule::Buffer, rule);
        let mut a = App::new();
        a.fixed_step = true;
        for c in ["dev noheat 1", "dev god 1", "time 11", "tp -40 -30 0", "box spar brawler 1"] {
            a.command(c);
        }
        for _ in 0..20 {
            a.frame(1.0 / 60.0);
        }
        a.command("box lock");
        a.command("box foe near 30 1.0");
        for _ in 0..30 {
            a.frame(1.0 / 60.0);
        }
        let mv = |a: &App| crate::fight::of(&a.sim).me.mv;
        // a slip, and a jab pressed (and let go) six frames before it is over
        a.pressed = js::K_SLIP;
        a.frame(1.0 / 60.0);
        assert!(crate::fight::of(&a.sim).me.slip != 0);
        let mut jab = false;
        for k in 0..45 {
            a.keys = if (20..23).contains(&k) { js::K_FIRE } else { 0 };
            a.frame(1.0 / 60.0);
            assert!(mv(&a).is_none() || crate::fight::of(&a.sim).me.slip == 0, "nothing is thrown before the slip is over");
            jab |= mv(&a) == Some(Move::Jab);
        }
        for _ in 0..60 {
            a.frame(1.0 / 60.0);
        }
        // a jab; five frames before his hand is back the picture is held eight frames, and in
        // the first of them he taps for a cross
        a.command("box wind 1");
        a.keys = js::K_FIRE;
        a.frame(1.0 / 60.0);
        a.keys = 0;
        assert_eq!(mv(&a), Some(Move::Jab));
        let total = Move::Jab.spec().total;
        let mut cross = false;
        let mut tapped = false;
        for _ in 0..80 {
            let me = &crate::fight::of(&a.sim).me;
            if !tapped && me.mv == Some(Move::Jab) && (total - me.mv_t) * me.mv_slow <= 5.0 / 60.0 {
                // (as long as the longest hold, a knockdown's: `boxing/weight.rs`)
                crate::fight::mine(&mut a.sim).hitstop = 8.0 * crate::fight::HITSTOP_FRAME;
                a.keys = js::K_ALT;
                tapped = true;
            } else {
                a.keys = 0;
                if !tapped {
                    // (the jab's own pause is not what is looked at here)
                    crate::fight::mine(&mut a.sim).hitstop = 0.0;
                }
            }
            a.frame(1.0 / 60.0);
            cross |= mv(&a) == Some(Move::Cross);
        }
        assert!(tapped);
        compare::set(Rule::Buffer, true);
        (jab, cross)
    };
    assert_eq!(run(true), (true, true), "kept, and thrown when he is free");
    assert_eq!(run(false), (false, false), "with the rule off both are lost, as they were");
}

/// The harness's runners: each passes a step to the game when the game names it a command
/// (`hw.commands`), unless it is one of the runner's own steps (a `case '...'` of its own).
const RUNNERS: &[(&str, &str)] = &[
    ("hw.mjs", include_str!("../../../harness/hw.mjs")),
    ("cutscenes.mjs", include_str!("../../../harness/cutscenes.mjs")),
    ("playthrough.mjs", include_str!("../../../harness/playthrough.mjs")),
];

/// The harness's reference, one file per subsystem (`harness/docs/*.md`): (file, text).
fn harness_docs() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../harness/docs");
    let mut out: Vec<(String, String)> = std::fs::read_dir(dir)
        .expect("harness/docs")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "md"))
        .map(|p| (p.file_name().unwrap().to_string_lossy().into_owned(), std::fs::read_to_string(&p).unwrap()))
        .collect();
    out.sort();
    assert!(out.len() >= 5, "harness/docs has only {} files", out.len());
    out
}

/// The sections headed `head` (`## Commands`, `## Snapshot fields`) of every file of
/// harness/docs, each to the next `## `.
fn docs_sections(head: &str) -> String {
    let mut all = String::new();
    for (name, text) in harness_docs() {
        let a = text.find(&format!("\n{head}\n")).unwrap_or_else(|| panic!("no \"{head}\" in harness/docs/{name}"));
        let s = &text[a + 1..];
        all.push_str(&s[..s[1..].find("\n## ").map_or(s.len(), |e| e + 1)]);
        all.push('\n');
    }
    all
}

/// The command list (`App::commands`, which the page hands the runners) and the tables of game
/// commands in harness/docs name the same commands, every one of them has an arm in
/// `App::command`, and no runner's own step hides one.
#[test]
fn the_command_list_agrees_with_its_readme() {
    use std::collections::BTreeSet;
    let all = App::new().commands();
    let ours: BTreeSet<&str> = all.iter().copied().collect();
    assert_eq!(ours.len(), all.len(), "a command is in COMMANDS, or a feature's, twice");
    for (name, src) in RUNNERS {
        for step in src.split("case '").skip(1).map(|c| &c[..c.find('\'').unwrap()]) {
            assert!(!ours.contains(step), "harness/{name} runs `{step}` itself, so the game's command `{step}` never reaches the game");
        }
    }
    let table = docs_sections("## Commands");
    let doc: BTreeSet<&str> = table
        .lines()
        .filter_map(|l| l.strip_prefix("| `"))
        .map(|l| &l[..l.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(l.len())])
        .collect();
    assert_eq!(ours, doc, "the commands (COMMANDS in core/src/app.rs and the features') and the game commands in harness/docs/*.md differ");
    let src = include_str!("commands.rs");
    for c in COMMANDS {
        let q = format!("\"{c}\"");
        assert!([" =>", " if ", " |"].iter().any(|t| src.contains(&format!("{q}{t}"))) || src.contains(&format!("| {q}")), "no arm for `{c}` in App::command");
    }
}

/// The top-level field names of a snapshot.
fn snapshot_fields(json: &str) -> Vec<String> {
    let (mut out, mut depth, mut in_str, mut esc, mut start, mut key) = (vec![], 0, false, false, 0, false);
    for (i, c) in json.char_indices() {
        if in_str {
            if esc {
                esc = false;
            } else if c == '\\' {
                esc = true;
            } else if c == '"' {
                in_str = false;
                if key {
                    out.push(json[start..i].to_string());
                }
            }
            continue;
        }
        match c {
            '"' => {
                in_str = true;
                start = i + 1;
                // a key is a string right after `{` or `,` at the top level
                let before = json[..i].trim_end().chars().last();
                key = depth == 1 && matches!(before, Some('{') | Some(','));
            }
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            _ => {}
        }
    }
    out
}

/// Every field a snapshot carries is in `SNAPSHOT_KEYS`, every one of those turns up in
/// some snapshot, and harness/docs/*.md document each.
#[test]
fn every_snapshot_field_is_listed_and_documented() {
    use std::collections::BTreeSet;
    let mut a = App::new();
    let all: Vec<&str> = SNAPSHOT_KEYS.iter().copied().chain(a.features.iter().flat_map(|f| f.snapshot_keys().iter().copied())).collect();
    let listed: BTreeSet<&str> = all.iter().copied().collect();
    assert_eq!(listed.len(), all.len(), "a field is in SNAPSHOT_KEYS, or a feature's, twice");
    a.fixed_step = true;
    let mut seen = BTreeSet::new();
    let look = |a: &App, seen: &mut BTreeSet<String>| {
        for k in snapshot_fields(&a.snapshot_json()) {
            assert!(listed.contains(k.as_str()), "the snapshot field `{k}` is not in SNAPSHOT_KEYS");
            seen.insert(k);
        }
    };
    look(&a, &mut seen);
    // a job on, men squared up to him, held in the warehouse with its guards about
    for c in ["job start tarmac 2", "box spar brawler 1", "box lock", "stealth captive"] {
        a.command(c);
        for _ in 0..30 {
            a.frame(FIXED_DT);
        }
        look(&a, &mut seen);
    }
    let never: Vec<&str> = all.iter().copied().filter(|k| !seen.contains(*k)).collect();
    assert!(never.is_empty(), "in SNAPSHOT_KEYS but in no snapshot: {never:?}");
    // documented: a snapshot section of harness/docs names each (the guards' fields as `g0_*`)
    let text = docs_sections("## Snapshot fields");
    let doc: BTreeSet<&str> = text
        .split('`')
        .skip(1)
        .step_by(2)
        .flat_map(|t| t.split_whitespace())
        .map(|w| w.trim_end_matches("[3]"))
        .collect();
    for k in &all {
        let k0 = match k.as_bytes() {
            [b'g', b'0'..=b'3', b'_', ..] => format!("g0{}", &k[2..]),
            _ => k.to_string(),
        };
        assert!(doc.contains(k0.as_str()), "the snapshot field `{k}` is not documented in harness/docs/*.md");
    }
}

/// Every HUD field executor-wasm/main.js reads (`h.<name>` in `hw.hud`) is one the game
/// writes, in a car and on foot, and no field is read by position.
#[test]
fn the_page_reads_the_hud_by_names_it_has() {
    let js = include_str!("../../../executor-wasm/main.js");
    let body = js.split("  hud: (s) => {").nth(1).expect("hw.hud in main.js");
    let body = &body[..body.find("\n  },").unwrap()];
    assert!(!body.contains("f["), "main.js reads the HUD by position");
    // `h.name`, not `Math.max`
    let read: std::collections::BTreeSet<&str> = body
        .match_indices("h.")
        .filter(|(i, _)| *i == 0 || !body[..*i].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_' || c == '.'))
        .map(|(i, _)| &body[i + 2..])
        .map(|t| &t[..t.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(t.len())])
        .collect();
    assert!(read.len() > 10, "found only {read:?}");
    let mut a = App::new();
    for k in 0..2 {
        let json = a.hud_json();
        let fields = snapshot_fields(&json);
        assert!(json.starts_with('{') && json.ends_with('}'), "{json}");
        for f in &read {
            assert!(fields.iter().any(|x| x == f), "main.js reads the HUD's `{f}`, which the game does not write: {json}");
        }
        if k == 0 {
            a.command("mount");
        }
    }
}

/// A hash of the snapshot (without `fps`) and of where every vehicle and person is.
fn state_hash(a: &App) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |b: &[u8]| {
        for x in b {
            h = (h ^ *x as u64).wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(without_fps(&a.snapshot_json()).as_bytes());
    for c in a.sim.cars() {
        for v in [c.x, c.z, c.h] {
            eat(&v.to_bits().to_le_bytes());
        }
    }
    for p in a.sim.people() {
        for v in [p.x, p.z] {
            eat(&v.to_bits().to_le_bytes());
        }
    }
    h
}

/// A call to the page with the top-level fields of its JSON object, if it is one, in order
/// of their text.
fn sorted_fields(line: &str) -> String {
    let Some(at) = line.find(" {").filter(|_| line.ends_with('}')) else { return line.to_string() };
    let body = &line[at + 2..line.len() - 1];
    let (mut parts, mut depth, mut in_str, mut esc, mut from) = (vec![], 0, false, false, 0);
    for (i, c) in body.char_indices() {
        match c {
            _ if esc => esc = false,
            '\\' if in_str => esc = true,
            '"' => in_str = !in_str,
            '{' | '[' if !in_str => depth += 1,
            '}' | ']' if !in_str => depth -= 1,
            ',' if !in_str && depth == 0 => {
                parts.push(&body[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&body[from..]);
    parts.sort();
    format!("{} {{{}}}", &line[..at], parts.join(","))
}

/// Everything the game tells the page and the harness (the snapshot without `fps`, the HUD,
/// the panels, the radio, sounds, toasts, saves, the story's page), over a run that wakes
/// every feature, by channel (`told.rs`: a feature's snapshot fields, a group of the shell's,
/// the HUD, a panel, audio, the story's page ...), one file each in `core/src/app/golden/`, a
/// line a field; App::new's calls count as the first frame's. A channel that differs names its
/// first differing frame and field. To re-bless: run it with `TOLD_BLESS=1`, which rewrites the
/// files, check only the fields meant to change did, and say why in the commit.
#[test]
fn what_the_page_is_told_is_as_it_was() {
    js::record(true);
    let mut a = App::new();
    a.fixed_step = true;
    // (as under the harness: the time of day stopped until a scenario runs it)
    a.day.running = false;
    let channels = told::Channels::new(&a);
    // (frame, command): a pub door at night for the radio, a job, a fight squared up, the
    // gang and the constable, a motor, the warehouse, the moves, a scene of the story
    let script: &[(usize, &str)] = &[
        (0, "time 21"),
        (0, "place drovers"),
        (40, "job start tarmac 2"),
        (90, "box spar brawler 1"),
        (100, "box lock"),
        (160, "gang threat 3"),
        (165, "gang lookout"),
        (200, "prej search"),
        (260, "job cancel"),
        (262, "mount"),
        (330, "tp -40 -44 0"),
        (340, "stealth captive"),
        (420, "stealth noise run"),
        (460, "stealth off"),
        (470, "goto open"),
        (530, "story start 01-out"),
        (580, "story skip"),
    ];
    const FRAMES: usize = 640;
    let (mut lines, mut frames) = (vec![], vec![]);
    for f in 0..FRAMES {
        for (_, c) in script.iter().filter(|s| s.0 == f) {
            a.command(c);
        }
        a.keys = match f {
            262..=320 => js::K_W,
            470..=500 => js::K_W | js::K_SHIFT,
            501..=505 => js::K_SPACE,
            _ => 0,
        };
        a.pressed = if f == 510 { js::K_ROLL_L } else { 0 };
        a.frame(FIXED_DT);
        // (in which order the page hears of things within a frame does not matter to it)
        // nor in which order an object's fields come
        let mut frame: Vec<String> = js::told().into_iter().map(|l| if l.starts_with("snapshot ") { without_fps(&l) } else { l }).map(|l| sorted_fields(&l)).collect();
        frame.sort();
        frames.push(channels.frame(&frame));
        lines.extend(frame);
    }
    js::record(false);
    for want in ["panel radioList ", "panel radio {\"motor\":0,\"near\":0.", "panel job {", "panel fight {", "panel story {", "keyTable "] {
        assert!(lines.iter().any(|l| l.starts_with(want)), "nothing told as `{want}`");
    }
    let wrong = told::against_goldens(&frames);
    assert!(wrong.is_empty(), "the page and the harness are told something else (TOLD_BLESS=1 re-blesses):\n  {}", wrong.join("\n  "));
}

/// Seeded randomness: 600 frames from the same seed come out the same, traffic, the
/// police sent after him and the people about included; another seed does not.
#[test]
fn the_same_seed_gives_the_same_game() {
    let run = |seed: u32| {
        let mut a = App::new();
        a.fixed_step = true;
        a.command(&format!("seed {seed}"));
        a.command("heat 2");
        for k in 0..600 {
            a.keys = if k < 300 { js::K_W } else { js::K_D | js::K_SHIFT };
            a.frame(0.02);
        }
        state_hash(&a)
    };
    let first = run(7);
    assert_eq!(first, run(7), "the same seed, a different game");
    assert_ne!(first, run(8), "the seed changes nothing");
}

/// `smoke`'s end, whatever state the town is in: on The Green with a gun out, `heat 2 45` (a
/// reported crime), an officer is on foot within 45 s. The town's state when the heat goes up
/// hangs on how many frames ran before, which in a browser run hangs on real time (the page's
/// load, the harness's round trips), so this sweeps it. Without the report, the heat went cold in
/// 3 of 86 states before anyone came (a car saw him, lost him, 13 s unseen). Slow: run with
/// `--ignored`.
#[test]
#[ignore]
fn police_come_to_a_reported_crime_whatever_the_town_state() {
    let mut slow = vec![];
    let mut worst = 0usize;
    for pre in (0..600).step_by(7) {
        let mut a = App::new();
        a.fixed_step = true;
        for _ in 0..pre {
            a.frame(FIXED_DT);
        }
        a.command("tp -40 -44 0");
        a.frame(FIXED_DT);
        a.command("weapon 1");
        for _ in 0..5 {
            a.frame(FIXED_DT);
        }
        a.command("heat 2 45");
        let f = (0..60 * 45).find(|_| {
            a.frame(FIXED_DT);
            a.sim.people().iter().any(|h| h.kind != HKind::Ped)
        });
        match f {
            Some(f) => worst = worst.max(f),
            None => slow.push((pre, a.sim.heat.level)),
        }
    }
    println!("the first officer on foot after {:.1} s at worst", worst as f32 * FIXED_DT);
    assert!(slow.is_empty(), "no officer within 45 s (frames run before, heat left): {slow:?}");
}

/// A story scene's generated scenario (`harness/scenarios/<scen>.hw`) played headless as the
/// harness plays it under `?auto=test`, one fixed step a frame, up to the end of its fight
/// (`box auto off`). The frames between its steps vary as they do in the browser (the page's
/// latency between calls, a screenshot taking a while), drawn from `run`: so many runs are many
/// different fights. Returns how long the fight ran on after the first man went down (its
/// `until story_n >= <n> 120`), or the step that timed out and what the fighters were doing.
fn replay_fight(scen: &str, run: u32) -> Result<f32, String> {
    let src = std::fs::read_to_string(format!("{}/../harness/scenarios/{scen}.hw", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut rng = crate::math::Rng(0x9e37_79b9 ^ run.wrapping_mul(2_654_435_761));
    let mut a = App::new();
    a.fixed_step = true;
    let field = |a: &App, k: &str| -> String {
        let s = a.snapshot_json();
        let Some(r) = s.split(&format!("\"{k}\":")).nth(1) else { return String::new() };
        r[..r.find(",\"").unwrap_or(r.len())].trim_matches(|c| c == '"' || c == '}').to_string()
    };
    let frames = |a: &mut App, n: usize| {
        for _ in 0..n {
            a.frame(FIXED_DT);
        }
    };
    let jit = |rng: &mut crate::math::Rng, k: f32| (rng.f() * k) as usize;
    frames(&mut a, 36);
    let mut fight = 0usize;
    for line in src.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        let w: Vec<&str> = l.split_whitespace().collect();
        match w[0] {
            "wait" => {
                let n = (w[1].parse::<f32>().unwrap() * 60.0).round() as usize + jit(&mut rng, 3.0);
                frames(&mut a, n);
            }
            "shot" => {
                let n = jit(&mut rng, 40.0);
                frames(&mut a, n);
            }
            "tap" => {
                a.pressed |= js::K_SPACE;
                frames(&mut a, 8 + jit(&mut rng, 3.0));
            }
            "until" => {
                let limit = (w[4].parse::<f32>().unwrap() * 60.0) as usize;
                let ok = |a: &App| {
                    let v = field(a, w[1]);
                    match w[2] {
                        "==" => v == w[3],
                        "!=" => v != w[3],
                        ">=" => v.parse::<f64>().is_ok_and(|x| x >= w[3].parse::<f64>().unwrap()),
                        "~" => v.contains(w[3]),
                        op => panic!("{op} in {l}"),
                    }
                };
                let mut k = 0;
                while !ok(&a) && k < limit {
                    a.frame(FIXED_DT);
                    k += 1;
                }
                if l.starts_with("until story_n") && l.ends_with(" 120") {
                    fight = k;
                }
                if !ok(&a) {
                    let s = &a.sim;
                    let (px, pz) = (s.him().x, s.him().z);
                    let men: Vec<String> = s
                        .people()
                        .iter()
                        .filter_map(|h| crate::fight::of(s).fighter(h.id).filter(|f| f.story).map(|f| (h, f)))
                        .map(|(h, f)| format!("{:?} out {} leave {} downs {} daze {:.2} wind {:.2} {} m off{}", f.style, f.out, f.leave, f.downs, f.daze, f.stamina, (h.x - px).hypot(h.z - pz) as i32, if h.rag.is_some() { ", down" } else { "" }))
                        .collect();
                    return Err(format!("{l}: landed {} taken {} kos {}, his wind {:.2}; {}", crate::fight::of(s).landed, crate::fight::of(s).taken, crate::fight::of(s).kos, crate::fight::of(s).me.stamina, men.join("; ")));
                }
                let n = jit(&mut rng, 4.0);
                frames(&mut a, n);
            }
            "expect" => {}
            "box" if w[1] == "auto" && w[2] == "off" => break,
            _ => {
                a.command(l);
                let n = 5 + jit(&mut rng, 3.0);
                frames(&mut a, n);
            }
        }
    }
    Ok(fight as f32 * FIXED_DT)
}

/// story-05's street fight (`fight lad-one:brawler lad-two:coward`) comes to its end however
/// the harness's frames fall, and in good time: it is over within a minute of the first man
/// going down. These runs (of `replay_fight`'s endless variations) are ones where it did not
/// end in the scenario's two minutes, or ever: the brawler, up again after his first knockdown,
/// stood one side of a bench on The Green with Ladjo the other, each walking into it at the
/// other (now a man coming in goes round what is in his way: `steer_clear`); and the harness's
/// fighter, throwing whenever he had a breath left, fought on tired, every blow at six tenths,
/// and never put the brawler down again (now he gets his wind back first, `box_auto`).
#[test]
fn story_05s_fight_ends_however_the_frames_fall() {
    let mut long = vec![];
    for run in [35, 61, 62, 66, 77] {
        match replay_fight("story-05-crossing-over", run) {
            Ok(t) if t <= 60.0 => {}
            Ok(t) => long.push(format!("run {run}: {t:.0} s")),
            Err(e) => long.push(format!("run {run}: {e}")),
        }
    }
    assert!(long.is_empty(), "{long:#?}");
}

/// Many more of them, for any story fight's scenario: `SCEN=<scenario> FROM=0 RUNS=120 cargo
/// test -p chore_core --release --lib story_fights_end -- --ignored --nocapture`. Prints each
/// run's time after the first man went down, and fails on any that did not end.
#[test]
#[ignore]
fn story_fights_end_however_the_frames_fall() {
    let var = |k: &str, d: u32| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let scen = std::env::var("SCEN").unwrap_or("story-05-crossing-over".into());
    let mut stuck = vec![];
    for run in var("FROM", 0)..var("RUNS", 40) {
        let r = replay_fight(&scen, run);
        eprintln!("run {run}: {}", r.as_ref().map_or_else(|e| format!("STUCK {e}"), |t| format!("ok {t:.1} s")));
        if r.is_err() {
            stuck.push(run);
        }
    }
    assert!(stuck.is_empty(), "{scen}: the fight did not end in runs {stuck:?}");
}

/// Prints the named places of the town with where they are, where `place <name>` stands you,
/// and the named roads with their lengths. Run with:
/// `cargo test -p chore_core --release map_overview -- --ignored --nocapture`
#[test]
#[ignore]
fn map_overview() {
    let n = crate::roads::net();
    println!("named places (kind, x, z, height, where `place` stands you):");
    for p in &n.layout.places {
        let s = super::commands::place_stand(&p.name).map_or(String::from("-"), |q| format!("{:.0}, {:.0}", q.0, q.1));
        println!("  {:12} {:7.0} {:7.0} {:6.1}  {:30} stand {}", p.kind, p.x, p.z, crate::world::ground_y(p.x, p.z), p.name, s);
    }
    println!("\nnamed roads (class, total length, from, to):");
    let mut seen: Vec<&str> = vec![];
    for e in 0..n.edges.len() as u32 {
        let name = n.name(e);
        if name.is_empty() || seen.contains(&name) {
            continue;
        }
        seen.push(name);
        let edges = n.named_edges(name);
        let len: f32 = edges.iter().map(|k| n.edges[*k as usize].len).sum();
        let (a, b) = (n.edges[edges[0] as usize].pts[0], *n.edges[edges[0] as usize].pts.last().unwrap());
        println!("  {:7} {:6.0} m  {:6.0},{:6.0} .. {:6.0},{:6.0}  {}", n.edges[e as usize].class.key(), len, a[0], a[1], b[0], b[1], name);
    }
}
