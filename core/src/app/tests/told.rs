//! The told golden by channel (`what_the_page_is_told_is_as_it_was`): every call to the page,
//! split into fields, each field in one channel; a channel is pinned by its own file in
//! `core/src/app/golden/` (its hash on the first line, then a compact dump of its fields, which
//! names the first frame and field that differ when the hash does not hold).
use std::collections::BTreeMap;
use std::fmt::Write;

/// Where the channels' files are.
pub(super) const DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/app/golden");

/// The shell's own snapshot fields (`app::SNAPSHOT_KEYS`) by group; the rest are `shell_town`.
const SHELL: &[(&str, &[&str])] = &[
    ("shell_player", &["t", "clock", "x", "y", "z", "heading", "speed", "phase", "hp", "armor", "cash", "weapon", "dead", "ragdoll"]),
    ("shell_car", &["in_car", "car_kmh", "car_mph", "car_hp", "car_upper", "car_y", "car_tilt", "car_wet"]),
    ("shell_camera", &["cam", "cam_yaw", "cam_pitch", "time_scale"]),
    ("shell_parked", &["parked", "parked_wrecks", "car_parked", "parked_seen", "cars_gone_in_sight"]),
    ("shell_pops", &["pops", "pop_last", "people_pops"]),
    ("shell_faces", &["mouth", "mouth_other", "lips", "lips_other"]),
    ("shell_ground", &["ground_rescues", "ground_rescue", "far_gap", "cam_ground", "hoof_sink"]),
    ("shell_blend", &["snap_max", "snap_joint", "snap_over", "snap_frames", "snap_now", "snap_npc", "snap_npc_joint", "snap_npc_over", "blends", "blend_cause", "blend_held", "blend_on", "drawn_off", "drawn_turn", "screen_edge", "rules_off"]),
    (
        "shell_animals",
        &[
            "bus_dist", "bus_wait", "bus_stop", "on_trap", "gait", "wind", "bolting", "car_broken", "boarding", "traps", "trap_dist", "horses", "horses_loose", "horse_dist", "horses_near", "trap_pops", "course", "course_runs", "course_gap", "hare_out", "dog_kmh", "sheep", "sheep_dist",
            "sheep_walking", "sheep_alert", "sheep_off",
        ],
    ),
];

/// The channel of every call that is not a snapshot or a panel.
fn call_channel(call: &str) -> &'static str {
    match call {
        "hud" => "hud",
        "audio" | "sfx" | "sfxAt" | "hooves" => "audio",
        // the farm's engines, with the farms' snapshot fields
        "farmEngine" => "feature_farmyard",
        // the story's own calls: its voices and music (its panel is `story_page` too)
        "voice" | "music" => "story_page",
        // toasts, banners, saves, the clock, the key table ...
        _ => "page",
    }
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
        let mut snap = BTreeMap::new();
        for (ch, keys) in SHELL {
            for k in *keys {
                snap.insert(*k, ch.to_string());
            }
        }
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
            let (ch, body) = match call {
                "snapshot" => ("", rest),
                "panel" => {
                    let (name, json) = rest.split_once(' ').unwrap_or((rest, ""));
                    let ch = if name == "story" { "story_page".to_string() } else { format!("panel_{name}") };
                    for (k, v) in fields(json).unwrap_or_else(|| vec![("", json)]) {
                        put(&ch, if k.is_empty() { name } else { k }, v);
                    }
                    continue;
                }
                _ => (call_channel(call), rest),
            };
            match fields(body) {
                Some(fs) if call == "snapshot" => {
                    for (k, v) in fs {
                        put(self.snap.get(k).map_or("shell_town", |c| c.as_str()), k, v);
                    }
                }
                Some(fs) => {
                    for (k, v) in fs {
                        put(ch, k, v);
                    }
                }
                None => put(if call == "snapshot" { "shell_town" } else { ch }, call, body),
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

fn fnv(h: &mut u64, b: &[u8]) {
    for x in b {
        *h = (*h ^ *x as u64).wrapping_mul(0x0100_0000_01b3);
    }
}

/// A channel over the run: field -> its value each frame (None: not told that frame).
#[derive(Default)]
pub(super) struct Track {
    pub(super) fields: BTreeMap<String, Vec<Option<String>>>,
}

/// The run's frames gathered by channel.
pub(super) fn tracks(frames: &[Frame]) -> BTreeMap<String, Track> {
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
    /// Every frame's fields and values, in order.
    pub(super) fn hash(&self, frames: usize) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        for f in 0..frames {
            fnv(&mut h, format!("{f}\n").as_bytes());
            for (k, vs) in &self.fields {
                if let Some(v) = &vs[f] {
                    fnv(&mut h, k.as_bytes());
                    fnv(&mut h, b"=");
                    fnv(&mut h, v.as_bytes());
                    fnv(&mut h, b"\n");
                }
            }
        }
        h
    }

    /// The compact dump: a line a field, `field` then `frame:value` each time the value told
    /// changes (a frame it is not told keeps the last), a long value as `#` and a hash of it.
    pub(super) fn dump(&self) -> String {
        let mut s = String::new();
        for (k, vs) in &self.fields {
            s.push_str(k);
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

/// A dump read back: field -> its changes, (frame, value).
fn parse(dump: &str) -> BTreeMap<&str, Vec<(usize, &str)>> {
    dump.lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let mut it = l.split('\t');
            let k = it.next().unwrap();
            (k, it.filter_map(|e| e.split_once(':')).map(|(f, v)| (f.parse().unwrap_or(0), v)).collect())
        })
        .collect()
}

/// The value a field's changes give at a frame (None: not yet told).
fn at<'a>(changes: &[(usize, &'a str)], f: usize) -> Option<&'a str> {
    changes.iter().take_while(|c| c.0 <= f).last().map(|c| c.1)
}

/// Where the dump `was` and the run's `now` first part: "frame F, field `k`: was .., now ..",
/// and how many fields differ.
pub(super) fn first_difference(was: &str, now: &Track, frames: usize) -> String {
    let (old, new_dump) = (parse(was), now.dump());
    let new = parse(&new_dump);
    let mut keys: Vec<&str> = old.keys().chain(new.keys()).copied().collect();
    keys.sort();
    keys.dedup();
    let mut first: Option<(usize, &str)> = None;
    let mut differ = vec![];
    for k in keys {
        let (o, n) = (old.get(k).map_or(&[][..], |v| v), new.get(k).map_or(&[][..], |v| v));
        if let Some(f) = (0..frames).find(|&f| at(o, f) != at(n, f)) {
            differ.push(k);
            if first.is_none_or(|q| f < q.0) {
                first = Some((f, k));
            }
        }
    }
    let Some((f, k)) = first else {
        return "the dump agrees: the difference is in which frames a field is told, or in a long value whose 32-bit hash the dump shares".into();
    };
    let (o, n) = (old.get(k).and_then(|c| at(c, f)), new.get(k).and_then(|c| at(c, f)));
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
