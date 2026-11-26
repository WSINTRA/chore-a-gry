//! Tests of the app shell: fixed steps and seeds, the contracts with the harness and the page
//! (commands, snapshot fields, the HUD), and a golden of everything the page is told.
use crate::sun::sun_at;
use super::*;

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
        let mut a = App::new(Caps::FULL);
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
/// `speed` it holds as much longer; and a real fight's clean blows set it (2 to 4 frames).
#[test]
fn the_hit_pause_holds_the_world_for_its_frames() {
    let mut a = App::new(Caps::FULL);
    a.fixed_step = true;
    for _ in 0..3 {
        a.frame(1.0 / 60.0);
    }
    let held = |a: &mut App, frames: usize, dt: f32| {
        a.sim.boxing.hitstop = 3.0 * crate::fight::HITSTOP_FRAME;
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
    // a fight: every clean blow landed or taken holds it, none longer than four frames
    a.command("box spar brawler 1");
    a.command("box auto on");
    a.command("box edge 2");
    let (mut most, mut held_frames, mut blows) = (0.0f32, 0, 0);
    let mut last = (0, 0);
    for _ in 0..(60 * 25) {
        a.frame(1.0 / 60.0);
        most = most.max(a.sim.boxing.hitstop);
        let now = (a.sim.boxing.landed, a.sim.boxing.taken);
        if now != last {
            blows += 1;
            last = now;
        }
        if a.sim.boxing.hitstop > 0.0 {
            held_frames += 1;
        }
    }
    assert!(blows >= 3, "{blows} clean blows in 25 s");
    assert!(held_frames >= blows, "{held_frames} frames held for {blows} blows");
    assert!(most <= 4.0 * crate::fight::HITSTOP_FRAME + 1e-6 && most >= 2.0 * crate::fight::HITSTOP_FRAME - 1e-6, "the longest pause {} frames", most / crate::fight::HITSTOP_FRAME);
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
    let all = App::new(Caps::FULL).commands();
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
    let mut a = App::new(Caps::FULL);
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
    let mut a = App::new(Caps::FULL);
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
    for c in &a.sim.cars {
        for v in [c.x, c.z, c.h] {
            eat(&v.to_bits().to_le_bytes());
        }
    }
    for p in &a.sim.humans {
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
/// every feature, as one hash. It pins what the app shell sends while its features move
/// onto `feature::Feature` (AGILE.md, epic 9); App::new's calls count as the first frame's.
/// Set `TOLD_GOLDEN` to print the hash, and
/// `TOLD_DUMP=<file>` to write what was told, a call a line, to compare two versions.
#[test]
fn what_the_page_is_told_is_as_it_was() {
    // (V17/V14: the scene has 3 nodes fewer at the start, field hedges and their trees and the
    // street lamps being placed anew; nothing else told changes. 01-out now sets `cob.gone` as it
    // begins, so `story_flags` and the save's `sf=` carry it from the scene's start; V24: the
    // snapshot's new `humans_in_walls`. Kerb parking in the simulation: the snapshot's new
    // `parked`, `parked_wrecks`, `car_parked`; the tiles' old kerb cars are gone (207 cars at
    // the first frame, now 156) and with them their random draws on cell load, so traffic,
    // traps and people differ from there on. HMP North Sands' gatehouse: 01-out starts him at
    // the wicket in its arch, so from the story's start at frame 530 on where he is, what is
    // ahead of him, the cut's camera and what follows differ; the 530 frames before are told as
    // they were. P42's stand-down: from the scene's second frame (532) the heat of 1 is let go
    // and the lookouts are held (`heat`, `heat_points`, `gang_lookouts`, the HUD's `level` and
    // `cool`, the fight panel's `bias`, the siren in `audio`), so the police and the gang lad
    // they would have sent never come (`humans`, `cars`, `nodes`) and the traffic drawn after
    // that differs (a horse and trap at frame 610: `traps`, `trap_dist`, `hooves`); frames
    // before the scene are told as they were. 01-out keeps the prison road clear of traps
    // (`clear kerb 250 traps`): that trap, drawn 202 m from him on the Coast Road, is a car
    // instead (the same draws: `cars` as before; `traps`, `trap_dist`, `hooves`, `nodes`))
    // + the fights and travel merge: the snapshot's new `way` field (empty all run); with it taken out the stream is byte-identical
    // + the Arrayva bus: one node fewer with a route bus about (no van roof rack) and `bus_dist` as the longer bus looks further ahead to brake; nothing else
    // + the lip-sync assessment: the snapshot's read-only `mouth` and `mouth_other` fields; nothing else
    // + P33/P37: the snapshot's new `fx_stand_ins` (0 all run); diffing TOLD_DUMP against the last golden's stream, that field is the only change (the knockdown, shop and hat changes tell nothing here)
    // + V27/V28 kerb cars (`fit_line` leaves one spot by him empty, none taken away in view): the
    // snapshot's new `parked_seen` and `cars_gone_in_sight` (0 all run); `parked` 32 -> 31 and
    // `cars` one fewer at the start, one node fewer, and the random draws after differ: a trap
    // fewer from frame 253 (`traps`, `trap_dist`, `hooves`), a person fewer from 379 (`humans`),
    // the HUD's `blips`, the audio's mix. The branch's own TOLD_DUMP against its base differs in
    // exactly these fields, and this stream without main's `fx_stand_ins`, `mouth`,
    // `mouth_other` is byte-identical to the branch's
    // + P24/P26/P28/P29 town (sites cleared of the roads, traffic out of dead ends, bends
    // curved, the follow camera's ball): the map's sites (`places` lm/net), the job boards and the
    // job's place, `props`, `parked` 31 -> 40 with `parked_seen` and `cars` (kerb spots by the
    // moved sites), `gang_lookouts`, the camera (`cam`, `cam_yaw`, `heading`, `x`, `z`, `y`,
    // `ahead`), the fight there (`box_*`, `onlookers`, the fight panel) and the traffic's draws
    // after (`humans`, `nodes`, `traps`, `trap_dist`, `bus_dist`, `g*_dist`, `sheep_dist`,
    // `horse_dist`, HUD `blips`, audio, radio). The branch's own TOLD_DUMP against its base
    // differs in the same 45 fields; only `parked_seen` (the kerb cars' field) is new here
    // + the hand-overs (P10: once under way, traffic comes on only out of sight; the snapshot's
    // new `trap_pops`, 0 all run): from frame 22 one car fewer comes on (`cars`, `nodes`), a trap
    // later (`traps`, `trap_dist`, `hooves`), and the random draws after differ: the spar goes
    // otherwise (`box_*`, the fight panel, `hurt`, `sfx` thud, `onlookers`), the camera and his
    // position by hundredths, the people and the traffic about (`humans`, `g*_dist`,
    // `horse_dist`, `sheep_dist`, `bus_dist`, `parked_seen`, HUD `blips`, audio, radio). The
    // branch's own TOLD_DUMP against its base differs in the same kinds of field (38; the extra
    // here are main's `sheep_dist`, `bus_dist`, `parked_seen` and more of the spar's)
    // + cut staging P13-P21: `nodes` one more all run (the call box's receiver under Ladjo's
    // palm, shown only with the `phone` gesture); 01's release cut closes its set (P13), so
    // from frame 547 the car that came on by the prison road does not (`cars`), and the draws
    // after put out a passer-by more from 589 (`humans`). The branch's own TOLD_DUMP against
    // its base (e48a39c) differs in exactly these three fields (its note that it was
    // byte-identical was wrong)
    // + HUD and sound P38-P41 (no free-play toasts in a story scene, the stand-down set as the
    // scene begins): 01-out begins (frame 530) with him in Marshby Bank, no longer found then
    // (no NEW PATCH toast and no district toasts: `toast` 13 -> 10, no `sfx discover`, the
    // `audio` call's last value 0, `cash` 60 not 80 in the HUD, snapshot and save's `disc=`);
    // the heat and lookouts are let go a frame sooner (`heat`, `heat_points`,
    // `gang_lookouts` at 531); two map `blips` a metre off. The branch's own TOLD_DUMP against
    // its base differs in exactly these fields
    // + continuity P22-P50: no townsperson's random look carries the named-cast bit any more,
    // so the cast models' extra parts are gone from the people who wore them: `nodes` only,
    // 2 to 19 fewer from frame 1 as such people come and go; nothing else told changes. The
    // branch's own TOLD_DUMP against its base differs in `nodes` only too
    // + the mouth rig M4-M6 (skeleton v3: `lip_u`, `lip_d`, `tongue`): `nodes` only, 3 more for
    // every skinned figure in every frame (the diff is 3 x (`humans` + him) throughout);
    // nothing else told changes
    // + the story panel's `"staged":1` through a cut, a conversation or narration (the radio is
    // silent under it, P53): 3 story panels in 01-out's opening cut carry it; with the field
    // taken out of the dump the hash is the one before (0xf65fda438a5dd64c)
    // + the run record (`record.rs`, the two narrators): the snapshot's new `record`,
    // `gazette_n`, `gazette_pages`, `gazette_answers`, and the save's new `;rr=` (the record);
    // and one save more, at frame 262, when his heat first rises from nothing (a police chase is
    // recorded, and a change to the record is saved). With those four fields and `;rr=` taken out
    // and that save not made, the stream hashes to the last golden (0xf65fda438a5dd64c) exactly;
    // nothing else told changes
    // + integration D, the two merged: with P53's `staged` the stream is the run record's plus
    // that field (diffing TOLD_DUMP against P53's: the four snapshot fields, `;rr=` and the save
    // at 262, nothing else)
    // + fight readability (harness/tasks: the creative review's #15): the 530 frames up to the
    // spar at frame 90 are told as they were; from frame 91 the fight camera is the new, closer
    // one (`cam`, `cam_yaw`), the snapshot's new `box_foe_move box_foe_wind box_hitstop box_keys
    // box_keys_shown box_story box_set` and the fight panel's `keys story set` are there all run,
    // the cross and body shot wind up longer and a clean blow holds the world for 2-4 frames (so
    // the snapshot's `t` runs that much behind the clock from the first one landed), the spar goes
    // otherwise (`box_*`, the fight panel's `foe` and `gd`, `sfx` gains `punch` and `block`), the
    // first fight's key strip marks the save dirty once more (`save` 5 -> 6, each with the new
    // `bk=` and `bg=`), and the random draws after differ (`humans`, `cars`, `nodes`, `traps`,
    // `trap_dist`, `parked_seen`, `bus_dist`, HUD `blips`, audio, radio, hooves). Compared
    // field by field against the base's TOLD_DUMP: nothing differs before frame 91
    // + integration D, fights over P53 and the run record: TOLD_DUMP against the run record
    // merge's differs in exactly the fields the fights branch's own dump differs in against its
    // base (from frame 91; the saves carry `bk=`, `bg=` and `rr=`, 6 -> 7 with the record's)
    // + the ending's camp (the Raven Gill fold, the intake moved 8 m west up the ridge): the
    // map's `places` outline of "Raven Gill Intake" only. The branch's own TOLD_DUMP against
    // its base differs in that one line, frame 1's `places`; nothing else told changes
    // + integration D, the camp over the fights: TOLD_DUMP against the fights merge's differs in
    // that one `places` outline only
    // + re-blessed on the polish branch (M10-M12, bench sitting): the merged base it starts from
    // (integration B and the GPU quick wins) already told this; the branch's own TOLD_DUMP is
    // byte for byte its base's (3,884 calls), so nothing here changes what is told
    // (that note is wrong: the branch's TOLD_DUMP against its base 164e4be differs in the
    // snapshot's new `story_mouth_px`, 0.0 all run, and in nothing else)
    // + integration D, polish over the camp: TOLD_DUMP against the camp merge's differs in that
    // `story_mouth_px` field only
    // + townsfolk and the busker: the page is told a new `busker` panel every frame (`vol` 0,
    // `pan` 0: nobody is busking where this run goes) and the snapshot carries `busker_d` (-1),
    // `busker_vol`, `busker_pan`; passers-by and people at places are now and then one of the
    // townsfolk of their district (`sim::folk_look`: their look, no random draw), so `nodes`
    // differs (a pram, a trolley or a guitar on some), and the pensioners and mums walk slower
    // (`sim::walk_pace`), so from the first such walker the people's places, the traffic that
    // waits for them and the draws after differ (`humans`, `cars`, `traps`, the HUD's `blips`,
    // the audio). The V29 fix (a pushing car stops for a kerb car square ahead) tells nothing new
    // here: the hash is the same with and without it
    // + integration D, the townsfolk over the shop fronts and Mallone's cast (the townsfolk's
    // person models offset past the cast's, `PERSON_FOLK`; the V29 kerb-car rule kept as the
    // traffic fix's own, every car right ahead stopping a pushing car): TOLD_DUMP against the shop
    // merge's differs in the fields the branch's own differs in against its base (`busker` panel,
    // `busker_*`, `nodes`, `cars`, `humans`, `blips`) and, as its note says, the audio: the siren's
    // loudness for 14 frames from 316, the chasing police car held otherwise by the slower walkers
    // + the stray dogs (`strays.rs`): the snapshot's twelve new fields (`strays`, `stray_dist`,
    // `strays_off`, `strays_hit`, `stray_pops`, `stray_act`, `strays_barking`, `strays_chasing`,
    // `strays_moving`, `stray_barks`, `stray_scatters`, `stray_chases`); no pack's haunt is near
    // where this run goes, so they read 0 (-1, "") all run. TOLD_DUMP against its base (164e4be),
    // line by line and field by field, differs in exactly these fields: `nodes`, the traffic and
    // the people are byte-identical (the strays' own ids and dice draw nothing from theirs)
    // + integration D, the strays over the townsfolk: TOLD_DUMP against the townsfolk merge's
    // differs in the twelve new stray fields only, as the branch's own does against its base
    // + visemes M3/M8: the snapshot's new read-only `lips` and `lips_other` (the gap between the
    // middles of the lips, mm); with those two taken out of the snapshot the stream hashes to
    // the last golden (0xf65fda438a5dd64c), so nothing else told changes (no take plays here)
    // + integration D, the visemes over the tellings: TOLD_DUMP against the tellings merge's
    // differs in the two new fields `lips` and `lips_other` only, as the branch's own does
    // + play-as (09-the-horsebox, Sophi): the snapshot's new `story_me` ("ladjo" all run); the
    // TOLD_DUMP against its base differs in that field only, in each of the 640 snapshots
    // + integration D, the horsebox over the visemes: TOLD_DUMP against the visemes merge's
    // differs in the new `story_me` ("ladjo" all run) only, as the branch's own does
    // + "Till the fair" (story/director/days.rs, G7, G8): the snapshot's new `story_day
    // story_daytext story_offer story_offers story_want story_want_x story_want_z story_bark`
    // (empty or 0 all run) and `kit` (0); the save's new `kit=0`; the story panel's new `day`
    // (""); the lent van's toast no longer names a giver ("HOT LOAD: A VAN LENT FOR 30% OF THE
    // TAKE"). TOLD_DUMP against its base differs in exactly these and nothing else
    // + integration D, the days over the horsebox: TOLD_DUMP against the horsebox merge's differs
    // in the fields the branch's own differs in against its base (the snapshot's `story_day
    // story_daytext story_offer story_offers story_want story_want_x story_want_z story_bark kit`,
    // the story panel's `day`, the saves' `kit=`, the lent van's toast) and nothing else
    // + The Quarry (harness/tasks/roseberry.md): frame 1's `places` (the hill's places, paths,
    // car park and terrace; the farms moved; the lanes kept off the hill), and five authored
    // roads more renumber the network's edges, on whose numbers the kerb cars, the traffic's
    // routes and the lamps hang, so the run's draws differ from the first frames: the traffic
    // and people about (`cars`, `nodes`, `humans`, `g*_dist`, `horse_dist`, `sheep_dist`,
    // `bus_dist`, `parked_seen`, HUD `blips`, audio, `hooves`, radio), the spar (`box_*`, the
    // fight panel, `sfx` thud and step) and one call more (3884). The branch's TOLD_DUMP against
    // its base differs in those kinds of field
    // + integration D, The Quarry over the rest: five authored roads more renumber the network's
    // edges, as the branch says, and with them frame 1's `places` (lm, areas, net, names) and the
    // draws hung on edge numbers (`props`, `parked`, `cars`, `humans`, `nodes`, blips, traffic and
    // people after). On the merged line the same renumbering also moves the stray packs' haunts
    // (one now near the Drovers: the `stray*` fields from frame 1) and, through the people and the
    // spar, the hit-pause clock `t`, `box_*`, the gang's call and a constable later on: features
    // the branch's base did not have. Every other field differs as in the branch's own TOLD_DUMP
    // against its base (the ending's 97b4005)
    // + stable placement keys (harness/tasks/map.md M16: what is placed along a road, at a
    // junction, on a plot or at a place draws on where it is, not its number; traffic and the
    // police choose among the roads and junctions about by their keys): frame 1's `places`
    // (the map's `net` bounds, its squares now on a lattice of their own), and from frame 0
    // the kerb cars (`parked`, `parked_seen`), the props, the traffic's draws (`cars`,
    // `traps`, `trap_dist`, `horses`, `horse_dist`, `hooves`, `nodes`), so the run after:
    // the gang's lookouts, the spar (`box_*`, the fight panel, `hurt` 3 calls not 1, `sfx` one
    // more), his position and the camera by hundredths, the job's place, the people about
    // (`humans`, `g*_dist`, `sheep_dist`, `bus_dist`, `light`, `onlookers`), HUD `blips`,
    // audio, radio (3887 calls). (The Quarry's own value above did not match its own tree:
    // 0x878992ee1dc6a72f at 30ff12e; this is against that)
    // + integration D, stable placement keys over the rest (the shop fronts' row pick and the
    // strays' haunts keyed by place too, `plot_key` and `ekey`): the hash its author computed in a
    // scratch merge, 0x817cc2714ddf67a3 over 4529 calls, regenerated here and the same
    // + Ladjo's tab (gesture `tab`: the tab in his hand and in his lips, their lit ends, the
    // lighter and its flame are six nodes more on his figure): `nodes` is the only field that
    // differs from the last golden's TOLD_DUMP
    // + integration E, the tab over stable placement keys: TOLD_DUMP against the scrap yard
    // merge's differs in `nodes` only, six more in every one of the 640 snapshots, exactly as the
    // branch's own TOLD_DUMP against its base (ffcc81b -> 4138b38)
    // + the site paving and the pubs (visual.md V35): the run is at the Drovers Arms. The page is
    // told the beer garden's new `garden` panel every frame (640 calls more, 5167 in all) and the
    // snapshot's `garden_*` fields; the pubs' garden benches are no longer props (`props` 128 ->
    // 122, two pubs loaded) and the match on the screen and the drinkers' pints are nodes
    // (`nodes`); from frame 37 the evening's drinkers come into the Drovers Arms' garden (`humans`
    // 22 -> 30), and the random draws after differ: the traffic (`traps`, `trap_dist`, `hooves`,
    // `cars`), the spar (`box_*`, the fight panel, `hurt` 1 call not 2, `sfx` one fewer), his
    // position and the camera by hundredths, the kerb cars (`parked`, `parked_seen`), the car he
    // mounts (`car_*`), HUD `blips`, audio, radio. Every other line is told as it was (TOLD_DUMP
    // against the merge's own, field by field)
    // + integration E, the site paving over the tab: TOLD_DUMP against the supermarkets merge's
    // differs in exactly the fields the branch's own TOLD_DUMP differs in against its base
    // (9b3952e -> f843d76: the `garden` panel, 640 calls more, 5167 in all, the `garden_*`
    // fields, `props`, `nodes`, the drinkers in `humans` and the draws after), the same set
    // field for field; the tab's six nodes are carried in `nodes` as before
    // + the snapshot's `gear_*` fields (sim/carry.rs: prams take room): only those are new; with
    // them taken out of the dump (TOLD_DUMP) the lines hash to 0x817cc2714ddf67a3 as before
    // (the branch's value was 0x6ee9272de78a7e83)
    // + integration E, the prams over the site paving: TOLD_DUMP against the site paving merge's
    // differs in the branch's seven new `gear_*` fields (as its own TOLD_DUMP against its base,
    // 50bf108 -> 0a51520) and in `nodes`, one fewer in 182 snapshots (frames 369 to 550): one of
    // the people at the Drovers Arms, a townsperson with a trolley or a pram on the site paving
    // branch, is given a plain look under the prams branch's rule (no pram or trolley at a place
    // with no room for it, or in a queue: `crowd.rs`), so the thing carried is not drawn. With
    // that rule as before the stream is the site paving merge's plus `gear_*` exactly. The wall
    // push-out of `separate_humans` (site paving), now in `carry.rs`'s `separate`, tells nothing
    // + Beck Lane Ground rebuilt (docs/STADIUM.md): frame 1's `places` only, its `areas` with the
    // car park (`area carpark`) and its `lm` with the ground's point where its larger site stands
    // (-770, -1013, was -774, -1036). The car park takes works plots, which renumbered the plots
    // after them, and the hot-load job's cones (`catalog::lot_spot`) and the jobs' choice among
    // plots (`find_plots`) were drawn on the plot's number: now on `plot_key`, so this run is
    // otherwise as it was (checked against the base with TOLD_DUMP: the base with that change
    // alone tells the same as before, and adding the car park changes only `places`)
    // (the branch's value was 0xbde2f96396b65a7d)
    // + integration E, the stadium over the prams: TOLD_DUMP against the prams merge's differs in
    // frame 1's `places` `areas` and `lm` only, exactly as the branch's own TOLD_DUMP against its
    // base (2de5d66 -> 173e6eb)
    // + the soft clocks (`clocks.rs`): the snapshot's four new fields (`clocks_d`, `clocks_vol`,
    // `clocks_tick`, `clocks_found`) and nothing else: TOLD_DUMP with those fields taken out of
    // every snapshot hashes to the value before (0xe42393a1813990a6); the run never comes near
    // the clearing, and the map's `lm` leaves the clocks out
    // + V48, the speedo in mph: the HUD's `kmh` is now `mph` and the snapshot carries `car_mph`
    //   beside `car_kmh`; TOLD_DUMP against the base, with those three fields taken out, is the
    //   same in all 5167 calls
    // + integration F, the mph speedo over the soft clocks: TOLD_DUMP against the clocks merge's
    // differs in the HUD's `kmh` -> `mph` and the snapshot's new `car_mph` only, as the branch's own
    // does against its base
    // + V31 (no wood on the railway): TOLD_DUMP against the base differs only in the snapshots'
    // `nodes` (3 fewer: far stand-ins along the line whose only content was the wood over it,
    // now empty and not made)
    // + integration F, the map leftovers over the mph speedo: TOLD_DUMP against the mph merge's
    // differs in the snapshot's `nodes` only, 109 snapshots from #531, 3 fewer, exactly as the
    // branch's own TOLD_DUMP against its base (175c09a -> 82c78c2)
    // + the ground stood on is the ground drawn (`roads/tests_height.rs`): every snapshot gains
    // `ground_rescues ground_rescue far_gap cam_ground hoof_sink`, and the heights it tells
    // (`y`, `car_y`, `car_tilt`, `cam`) move by up to a few centimetres in town, the ground now
    // being the lattice's two flat triangles a square and not the smooth surface through them
    // (the base's value was 0xe42393a1813990a6)
    // (checked in integration F: the branch's TOLD_DUMP against its base 175c09a, field by field,
    // differs in those five new fields, `y` in 4 snapshots, `cam` in 3, `car_y` and `car_tilt` in
    // 1 each, all by a centimetre or a tenth of a degree, and also in the job panel's marker
    // height `mk` (7 calls, a centimetre: it stands on the ground); nothing else)
    // + integration F, the ground over the map leftovers: TOLD_DUMP against that merge's differs
    // in exactly the same fields and lines as the branch's own against its base
    // + the signals and level crossings' snapshot fields (`signals::Lights`: `signal`,
    // `signal_dist`, `crossing`, `crossing_dist`, `crossing_boom`, `crossings_closed_cars`):
    // TOLD_DUMP against the base differs in those fields only
    // + integration F, the signals over the cobs: TOLD_DUMP against the cobs merge's differs in
    // the six new snapshot fields only (`signal signal_dist crossing crossing_dist crossing_boom
    // crossings_closed_cars`), exactly as the branch's own TOLD_DUMP against its base
    // + pops (playthrough.md P57, P58: `sim/pops.rs`, what comes, goes or jumps within 80 m of
    // the camera in sight): the snapshot's new `pops` (0 all run), `pop_last`, `people_pops` (1
    // from frame 166, the lad `gang lookout` puts down 16 m off; 6 from 461, where `stealth off`
    // lets the docks' people back) and `horses_near` (0, 2 for the nine frames at The Green).
    // TOLD_DUMP against its base (175c09a, 0xe42393a1813990a6) differs in those four fields
    // only, in each of the 640 snapshots; with them taken out the lines are the same. (The
    // crowd's wait for the camera to be off a spot when the day turns draws nothing and does
    // not happen here: the hour is set once, at frame 0)
    // + integration F, the pop watcher over the farms: TOLD_DUMP against the farms merge's
    // differs in the four new snapshot fields only (`pops pop_last people_pops horses_near`, 0 or
    // "" all run), exactly as the branch's own TOLD_DUMP against its base
    // + the field hedges (`town/hedge.rs`): TOLD_DUMP against the base differs in the snapshots'
    // `sheep` (one to three fewer wherever the player is, e.g. 134 -> 132: put down clear of the
    // hedges' reach, `graze_ok`) and `nodes` (a few dozen more, e.g. 1054 -> 1075: the hedges' levels
    // of detail are nodes of the cells' planting) only
    // + integration F, the hedgerows over the fight fix: TOLD_DUMP against that merge's differs in
    // the snapshot's `sheep` (640, two fewer: kept clear of the hedges' reach) and `nodes` (639)
    // only, the same fields and lines as the branch's own TOLD_DUMP against its base
    const GOLDEN: u64 = 0x94a392756fdbcc22;
    js::record(true);
    let mut a = App::new(Caps::FULL);
    a.fixed_step = true;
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
    let mut lines = vec![];
    for f in 0..640 {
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
        lines.extend(frame);
    }
    js::record(false);
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in lines.iter().flat_map(|l| l.bytes().chain([b'\n'])) {
        h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    if let Ok(f) = std::env::var("TOLD_DUMP") {
        std::fs::write(f, lines.join("\n")).unwrap();
    }
    if std::env::var("TOLD_GOLDEN").is_ok() {
        println!("const GOLDEN: u64 = 0x{h:016x}; ({} calls)", lines.len());
    }
    for want in ["panel radioList ", "panel radio {\"motor\":0,\"near\":0.", "panel job {", "panel fight {", "panel story {", "keyTable "] {
        assert!(lines.iter().any(|l| l.starts_with(want)), "nothing told as `{want}`");
    }
    assert_eq!(h, GOLDEN, "the page and the harness are told something else (TOLD_DUMP writes it out)");
}

/// Seeded randomness: 600 frames from the same seed come out the same, traffic, the
/// police sent after him and the people about included; another seed does not.
#[test]
fn the_same_seed_gives_the_same_game() {
    let run = |seed: u32| {
        let mut a = App::new(Caps::FULL);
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
        let mut a = App::new(Caps::FULL);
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
            a.sim.humans.iter().any(|h| h.kind != HKind::Ped)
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
    let mut a = App::new(Caps::FULL);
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
                    let (px, pz) = (s.player.x, s.player.z);
                    let men: Vec<String> = s
                        .humans
                        .iter()
                        .filter_map(|h| s.boxing.fighter(h.id).filter(|f| f.story).map(|f| (h, f)))
                        .map(|(h, f)| format!("{:?} out {} leave {} downs {} daze {:.2} wind {:.2} {} m off{}", f.style, f.out, f.leave, f.downs, f.daze, f.stamina, (h.x - px).hypot(h.z - pz) as i32, if h.rag.is_some() { ", down" } else { "" }))
                        .collect();
                    return Err(format!("{l}: landed {} taken {} kos {}, his wind {:.2}; {}", s.boxing.landed, s.boxing.taken, s.boxing.kos, s.boxing.me.stamina, men.join("; ")));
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
