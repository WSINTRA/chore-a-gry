//! The told golden by channel (`what_the_page_is_told_is_as_it_was`): every call to the page,
//! split into fields, each field in one channel named here (a snapshot field or a call with no
//! channel fails the test, which names it). A channel is pinned by its own file in
//! `core/src/app/golden/`: a line a field, the frames it is told in and those its value
//! changed at (`Track::dump`). The file is the whole golden, with no hash over it, so that two
//! branches that move different fields merge; `against_goldens` compares it field by field and
//! names the first frame and field that differ.
use std::collections::BTreeMap;
use std::fmt::Write;

/// Where the channels' files are.
const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/app/golden");

/// The shell's own snapshot fields (`app::SNAPSHOT_KEYS`) by group: every one but `fps` in
/// exactly one. A new field joins the group of what it is about, or opens a group, in the commit
/// that adds it; the counts that any visible change moves are apart in `shell_counts`.
const SHELL: &[(&str, &[&str])] = &[
    ("shell_player", &["t", "clock", "x", "y", "z", "heading", "speed", "phase", "hp", "armor", "cash", "weapon", "dead", "ragdoll"]),
    ("shell_car", &["in_car", "car_kmh", "car_mph", "car_hp", "car_upper", "car_y", "car_tilt", "car_wet"]),
    ("shell_camera", &["cam", "cam_yaw", "cam_pitch", "time_scale"]),
    ("shell_town", &["heat", "cops", "humans_in_walls", "in_wall", "district", "place", "street", "prompt"]),
    ("shell_counts", &["nodes", "cells", "props", "humans", "cars"]),
    ("shell_clock", &["hour", "clock_run", "clock_held", "clock_speed", "clock_min", "clock_text", "day_hint", "lamps_on"]),
    ("shell_parked", &["parked", "parked_wrecks", "car_parked", "parked_seen", "cars_gone_in_sight"]),
    ("shell_pops", &["pops", "pop_last", "people_pops"]),
    ("shell_faces", &["mouth", "mouth_other", "lips", "lips_other"]),
    ("shell_ground", &["ground_rescues", "ground_rescue", "far_gap", "cam_ground", "hoof_sink"]),
    ("shell_camhead", &["cam_head", "cam_head_min"]),
    ("shell_horsebox", &["ramp", "boxed", "ramp_frames", "ramp_sink", "ramp_float"]),
    ("shell_board", &["board_in", "board_out", "board_by"]),
    ("shell_police", &["chasers", "heat_told", "cash_drops"]),
    ("shell_animq", &["aq"]),
    ("shell_blend", &["snap_max", "snap_joint", "snap_over", "snap_frames", "snap_now", "snap_npc", "snap_npc_joint", "snap_npc_over", "blends", "blend_cause", "blend_held", "blend_on", "drawn_off", "drawn_turn", "screen_edge", "rules_off"]),
    (
        "shell_animals",
        &[
            "bus_dist", "bus_wait", "bus_stop", "on_trap", "gait", "wind", "bolting", "car_broken", "boarding", "traps", "trap_dist", "horses", "horses_loose", "horse_dist", "horses_near", "trap_pops", "course", "course_runs", "course_gap", "hare_out", "dog_kmh", "sheep", "sheep_dist",
            "sheep_walking", "sheep_alert", "sheep_off",
        ],
    ),
    ("shell_pickups", &["pickup_glow", "pickups_lit"]),
    ("shell_ride", &["riding", "ride_ai", "ride_m", "ride_hold", "ride_last", "ride_bark", "rides"]),
];

/// Each shell snapshot field's group, from `SHELL`. Panics, naming the field, on one of
/// `SNAPSHOT_KEYS` in no group, on one in two, and on a group's field the snapshot no longer has.
fn shell_groups() -> BTreeMap<&'static str, String> {
    let mut snap = BTreeMap::new();
    for (ch, keys) in SHELL {
        for k in *keys {
            assert!(super::SNAPSHOT_KEYS.contains(k), "told::SHELL's `{ch}` lists `{k}`, which is not in SNAPSHOT_KEYS: take it out");
            assert!(snap.insert(*k, ch.to_string()).is_none(), "the snapshot field `{k}` is in two of told::SHELL's groups");
        }
    }
    for k in super::SNAPSHOT_KEYS.iter().filter(|k| **k != "fps") {
        assert!(snap.contains_key(k), "the snapshot field `{k}` is in no told group: add it to the group of `told::SHELL` it belongs with, or to a new one");
    }
    snap
}

/// Every shell snapshot field is in one told group (`shell_groups` names the one that is not).
#[test]
fn every_shell_field_has_a_told_group() {
    shell_groups();
}

/// The channel of a call that is not a snapshot or a panel. A new call is named here, in a
/// channel of its own subsystem if it has one.
fn call_channel(call: &str) -> &'static str {
    match call {
        "hud" => "hud",
        "audio" | "sfx" | "sfxAt" | "hooves" => "audio",
        // a feature's own calls, with its snapshot fields: the farm's engines, the bikes'
        "farmEngine" => "feature_farmyard",
        "motos" => "feature_scramblers",
        // the story's own calls: its voices and music (its panel is `story_page` too)
        "voice" | "music" => "story_page",
        // the map as the page is sent it, once
        "places" => "page_map",
        // what else the page is told: toasts, banners, saves, the clock, the key table
        "toast" | "big" | "hurt" | "save" | "clock" | "keyTable" | "error" | "ready" | "loading" | "perf" => "page",
        _ => panic!("the call `{call}` has no told channel: name one for it in `told::call_channel`"),
    }
}

/// The field a call without fields of its own is kept as: its name, but for the bikes' engines
/// (`feature_scramblers` has a snapshot field `motos`, their count).
fn call_field(call: &str) -> &str {
    if call == "motos" { "motos_engine" } else { call }
}

/// A frame's fields by channel: channel -> field -> value (several calls of a field in a
/// frame joined, in the order of their text).
pub(super) type Frame = BTreeMap<String, BTreeMap<String, String>>;

/// Splits what was told into channels.
pub(super) struct Channels {
    /// snapshot field -> channel
    snap: BTreeMap<&'static str, String>,
}

impl Channels {
    pub(super) fn new(a: &super::App) -> Self {
        let mut snap = shell_groups();
        for f in a.features.iter() {
            for k in f.snapshot_keys() {
                snap.insert(*k, format!("feature_{}", f.name()));
            }
        }
        Channels { snap }
    }

    /// One frame's calls (each `name args`), by channel and field.
    pub(super) fn frame(&self, lines: &[String]) -> Frame {
        let mut out = Frame::new();
        let mut put = |ch: &str, field: &str, v: &str| {
            let f = out.entry(ch.to_string()).or_default().entry(field.to_string()).or_default();
            if !f.is_empty() {
                f.push_str(" | ");
            }
            f.push_str(v);
        };
        for l in lines {
            let (call, rest) = l.split_once(' ').unwrap_or((l, ""));
            match call {
                "snapshot" => {
                    for (k, v) in fields(rest).expect("a snapshot that is not a JSON object") {
                        let ch = self.snap.get(k).unwrap_or_else(|| panic!("the snapshot field `{k}` is in no told channel: list it in SNAPSHOT_KEYS and `told::SHELL`, or in its feature's `snapshot_keys`"));
                        put(ch, k, v);
                    }
                }
                "panel" => {
                    let (name, json) = rest.split_once(' ').unwrap_or((rest, ""));
                    let ch = if name == "story" { "story_page".to_string() } else { format!("panel_{name}") };
                    for (k, v) in fields(json).unwrap_or_else(|| vec![("", json)]) {
                        put(&ch, if k.is_empty() { name } else { k }, v);
                    }
                }
                _ => {
                    let ch = call_channel(call);
                    match fields(rest) {
                        Some(fs) => fs.into_iter().for_each(|(k, v)| put(ch, k, v)),
                        None => put(ch, call_field(call), rest),
                    }
                }
            }
        }
        out
    }
}

/// The top-level fields of a JSON object, `(key, value text)`, or None if it is not one.
fn fields(s: &str) -> Option<Vec<(&str, &str)>> {
    let body = s.strip_prefix('{')?.strip_suffix('}')?;
    let (mut out, mut parts, mut depth, mut in_str, mut esc, mut from) = (vec![], vec![], 0, false, false, 0);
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
    if !body.is_empty() {
        parts.push(&body[from..]);
    }
    for p in parts {
        out.push(p.strip_prefix('"').and_then(|p| p.split_once("\":"))?);
    }
    Some(out)
}

/// A channel over the run: field -> its value each frame (None: not told that frame).
#[derive(Default)]
struct Track {
    fields: BTreeMap<String, Vec<Option<String>>>,
}

/// The run's frames gathered by channel.
fn tracks(frames: &[Frame]) -> BTreeMap<String, Track> {
    let mut out: BTreeMap<String, Track> = BTreeMap::new();
    for (i, f) in frames.iter().enumerate() {
        for (ch, fs) in f {
            let t = out.entry(ch.clone()).or_default();
            for (k, v) in fs {
                t.fields.entry(k.clone()).or_insert_with(|| vec![None; frames.len()])[i] = Some(v.clone());
            }
        }
    }
    out
}

impl Track {
    /// The channel's file: a line a field, tabs between: `field`; then, unless it is told every
    /// frame, `@` and the frames it is told in (`told_in`); then `frame:value` each time the
    /// value told changes, a long value as `#` and a hash of it. Every frame's fields and
    /// values can be read back from it (`parse`), the long ones to their hash.
    fn dump(&self) -> String {
        let mut s = String::new();
        for (k, vs) in &self.fields {
            s.push_str(k);
            if vs.iter().any(|v| v.is_none()) {
                let _ = write!(s, "\t@{}", told_in(vs));
            }
            let mut last: Option<String> = None;
            for (f, v) in vs.iter().enumerate() {
                let Some(v) = v else { continue };
                let e = short(v);
                if last.as_ref() != Some(&e) {
                    let _ = write!(s, "\t{f}:{e}");
                    last = Some(e);
                }
            }
            s.push('\n');
        }
        s
    }
}

/// The frames a field is told in, comma between: `a-b` for every frame from a to b, `a-b/n`
/// for every nth (three or more), else the frame alone.
fn told_in(vs: &[Option<String>]) -> String {
    let at: Vec<usize> = (0..vs.len()).filter(|f| vs[*f].is_some()).collect();
    let (mut out, mut i) = (vec![], 0);
    while i < at.len() {
        let step = at.get(i + 1).map_or(1, |n| n - at[i]);
        let mut j = i;
        while j + 1 < at.len() && at[j + 1] - at[j] == step {
            j += 1;
        }
        match (j - i >= 2, step) {
            (true, 1) => out.push(format!("{}-{}", at[i], at[j])),
            (true, _) => out.push(format!("{}-{}/{step}", at[i], at[j])),
            _ => j = i,
        }
        if j == i {
            out.push(at[i].to_string());
        }
        i = j + 1;
    }
    out.join(",")
}

fn fnv(h: &mut u64, b: &[u8]) {
    for x in b {
        *h = (*h ^ *x as u64).wrapping_mul(0x0100_0000_01b3);
    }
}

/// A value as the dump keeps it: itself when short, else `#` and 32 bits of its hash.
fn short(v: &str) -> String {
    if v.len() <= 16 && !v.contains(['\t', '\n']) {
        v.to_string()
    } else {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        fnv(&mut h, v.as_bytes());
        format!("#{:08x}", (h ^ (h >> 32)) as u32)
    }
}

/// A dump read back: field -> its value each of the run's frames (None: not told that frame).
fn parse(dump: &str, frames: usize) -> BTreeMap<&str, Vec<Option<&str>>> {
    /// The frames of `told_in`'s text.
    fn frames_of(runs: &str, frames: usize) -> Vec<bool> {
        let mut out = vec![false; frames];
        for run in runs.split(',') {
            let (span, step) = run.split_once('/').unwrap_or((run, "1"));
            let (a, b) = span.split_once('-').unwrap_or((span, span));
            if let (Ok(a), Ok(b), Ok(step)) = (a.parse::<usize>(), b.parse::<usize>(), step.parse::<usize>()) {
                (a..=b.min(frames.saturating_sub(1))).step_by(step.max(1)).for_each(|f| out[f] = true);
            }
        }
        out
    }
    dump.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let mut it = l.split('\t').peekable();
            let k = it.next().unwrap();
            let told = it.next_if(|e| e.starts_with('@')).map_or(vec![true; frames], |e| frames_of(&e[1..], frames));
            let mut vs = vec![None; frames];
            let mut changes = it.filter_map(|e| e.split_once(':')).filter_map(|(f, v)| Some((f.parse::<usize>().ok()?, v))).peekable();
            let mut now = None;
            for f in 0..frames {
                while let Some((_, v)) = changes.next_if(|c| c.0 <= f) {
                    now = Some(v);
                }
                if told[f] {
                    vs[f] = now;
                }
            }
            (k, vs)
        })
        .collect()
}

/// Where the file `was` and the run's `now` first part: "frame F, field `k`: was .., now ..",
/// and how many fields differ.
fn first_difference(was: &str, now: &Track, frames: usize) -> String {
    let (old, new_dump) = (parse(was, frames), now.dump());
    let new = parse(&new_dump, frames);
    let mut keys: Vec<&str> = old.keys().chain(new.keys()).copied().collect();
    keys.sort();
    keys.dedup();
    let none = vec![None; frames];
    let mut first: Option<(usize, &str)> = None;
    let mut differ = vec![];
    for k in keys {
        let (o, n) = (old.get(k).unwrap_or(&none), new.get(k).unwrap_or(&none));
        if let Some(f) = (0..frames).find(|&f| o[f] != n[f]) {
            differ.push(k);
            if first.is_none_or(|q| f < q.0) {
                first = Some((f, k));
            }
        }
    }
    let Some((f, k)) = first else {
        return "the same fields and values, written another way (a file edited by hand, or left by a merge): re-bless".into();
    };
    let (o, n) = (old.get(k).and_then(|c| c[f]), new.get(k).and_then(|c| c[f]));
    let full = now.fields.get(k).and_then(|vs| vs[f].as_deref()).unwrap_or("(not told)");
    format!(
        "first at frame {f}, field `{k}`: was {}, now {} (told: {}); {} field(s) differ: {}",
        o.unwrap_or("(not told)"),
        n.unwrap_or("(not told)"),
        full.chars().take(200).collect::<String>(),
        differ.len(),
        differ.iter().take(12).copied().collect::<Vec<_>>().join(" ")
    )
}

/// The dump can be read back whole: which frames a field is told in, and its value in each.
#[test]
fn a_dump_reads_back_as_the_frames_it_was_made_from() {
    let told = |s: &str| -> Vec<Option<String>> { s.split(' ').map(|v| (v != ".").then(|| v.to_string())).collect() };
    let mut t = Track::default();
    for (k, vs) in [("always", "a a b b b b c c c c c c"), ("thirds", "a . . a . . b . . b . ."), ("twice", ". a . . . a . . . . . ."), ("mixed", "a b . . c c c . d . d d"), ("late", ". . . . a a a a a b b b")] {
        t.fields.insert(k.to_string(), told(vs));
    }
    let dump = t.dump();
    assert_eq!(dump, "always\t0:a\t2:b\t6:c\nlate\t@4-11\t4:a\t9:b\nmixed\t@0,1,4-6,8,10,11\t0:a\t1:b\t4:c\t8:d\nthirds\t@0-9/3\t0:a\t6:b\ntwice\t@1,5\t1:a\n");
    let back = parse(&dump, 12);
    for (k, vs) in &t.fields {
        assert_eq!(back[k.as_str()], vs.iter().map(|v| v.as_deref()).collect::<Vec<_>>(), "{k}");
    }
    // a file that differs is told apart by frame and field
    let was = dump.replace("@1,5", "@1,6");
    assert!(first_difference(&was, &t, 12).starts_with("first at frame 5, field `twice`: was (not told), now a"), "{}", first_difference(&was, &t, 12));
}

/// The run's frames against the channels' files: what is wrong, a line a channel (its first
/// differing frame and field; a channel with no file; a file told nothing). With `TOLD_BLESS`
/// set, rewrites the files that differ instead, removes those told nothing, and prints which.
pub(super) fn against_goldens(frames: &[Frame]) -> Vec<String> {
    let tracks = tracks(frames);
    let bless = std::env::var("TOLD_BLESS").is_ok();
    let mut wrong = vec![];
    for (ch, t) in &tracks {
        let path = format!("{DIR}/{ch}.told");
        let was = std::fs::read_to_string(&path).unwrap_or_default();
        let now = t.dump();
        if was == now {
            continue;
        }
        if bless {
            std::fs::create_dir_all(DIR).unwrap();
            std::fs::write(&path, now).unwrap();
            println!("told: re-blessed {ch}");
        } else if was.is_empty() {
            wrong.push(format!("{ch}: new, no golden/{ch}.told"));
        } else {
            wrong.push(format!("{ch}: {}", first_difference(&was, t, frames.len())));
        }
    }
    let on_disk = std::fs::read_dir(DIR).map_or(vec![], |d| d.filter_map(|e| e.ok()?.file_name().to_str()?.strip_suffix(".told").map(String::from)).collect::<Vec<_>>());
    for ch in on_disk.iter().filter(|c| !tracks.contains_key(c.as_str())) {
        if bless {
            std::fs::remove_file(format!("{DIR}/{ch}.told")).unwrap();
            println!("told: removed {ch}");
        } else {
            wrong.push(format!("{ch}: told nothing this run"));
        }
    }
    wrong
}
