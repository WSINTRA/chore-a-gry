//! Bridge to the page: input, HUD and synthesized audio live in JavaScript (see executor-wasm/main.js).
//! On native builds these are no-ops, so the game still runs in the unit tests.

#[cfg(target_arch = "wasm32")]
mod imp {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        /// `console.error`: the harness fails a run that logs one (an unknown harness command).
        #[wasm_bindgen(js_namespace = console, js_name = error)]
        pub fn error(s: &str);
        #[wasm_bindgen(js_namespace = hw)]
        pub fn keys() -> u32;
        #[wasm_bindgen(js_namespace = hw)]
        pub fn pressed() -> u32;
        #[wasm_bindgen(js_namespace = hw)]
        pub fn mdx() -> f32;
        #[wasm_bindgen(js_namespace = hw)]
        pub fn mdy() -> f32;
        #[wasm_bindgen(js_namespace = hw)]
        pub fn wheel() -> i32;
        /// An analogue axis from a controller (executor-wasm/gamepad.js), -1..1, 0 with none:
        /// `AXIS_FWD` (on foot the left stick up, in a vehicle the right trigger less the left)
        /// or `AXIS_STRAFE` (the left stick across: walking sideways, steering). Added to the
        /// keys' -1/0/1 and clamped, so the game does not know which it came from.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn axis(i: u32) -> f32;
        #[wasm_bindgen(js_namespace = hw)]
        pub fn active() -> bool;
        #[wasm_bindgen(js_namespace = hw)]
        pub fn hud(s: &str);
        #[wasm_bindgen(js_namespace = hw)]
        pub fn toast(s: &str);
        #[wasm_bindgen(js_namespace = hw)]
        pub fn big(a: &str, b: &str);
        #[wasm_bindgen(js_namespace = hw)]
        pub fn hurt();
        #[wasm_bindgen(js_namespace = hw)]
        pub fn sfx(name: &str, vol: f32);
        /// A sound from one side: `pan` -1 (left of the camera) to 1 (right).
        #[wasm_bindgen(js_namespace = hw, js_name = sfxAt)]
        pub fn sfx_at(name: &str, vol: f32, pan: f32);
        #[wasm_bindgen(js_namespace = hw)]
        pub fn audio(engine: f32, speed: f32, siren: f32, heli: f32, skid: f32, level: f32);
        /// Hoof beats and iron tyres for a horse and trap: its speed (m/s) and how loud (0..1).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn hooves(speed: f32, vol: f32);
        /// Two-stroke engines (`scramblers.rs`): the bike he is on (speed m/s, throttle 0..1, 1 when
        /// he is on one) and the loudest of the others (speed, throttle, how loud 0..1).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn motos(speed: f32, throttle: f32, on: f32, their_speed: f32, their_throttle: f32, their_vol: f32);
        /// The farm's engines (`farmyard.rs`): which he is on (0 none, 1 the tractor's diesel, 2
        /// the quad's single), its pace as a share of flat out, and the throttle 0..1.
        #[wasm_bindgen(js_namespace = hw, js_name = farmEngine)]
        pub fn farm_engine(which: f32, pace: f32, throttle: f32);
        #[wasm_bindgen(js_namespace = hw)]
        pub fn ready();
        /// How far a client that downloads its assets has got, 0..1 (1 = play can start; below 0 = failed).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn loading(p: f32);
        /// Debug start override: [enabled, x, z, camera yaw].
        #[wasm_bindgen(js_namespace = hw)]
        pub fn dbg(i: u32) -> f32;
        /// Next queued harness command ("" when the queue is empty). See harness/README.md.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn cmd() -> String;
        /// Publishes a JSON snapshot of the simulation for the harness.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn snapshot(s: &str);
        /// One of the features' panels on the page, by name, as JSON (`feature::Page`): `job`
        /// (the job panel, the board's list, the map's markers), `fight` (the fists, Mallone,
        /// the constable, the warehouse), `story` (letterbox, subtitles, choices, the wordbook),
        /// `radio` (every frame: in a motor, near a pub door) and `radioList` (the station's
        /// files, at the start). main.js draws each with its own function (`PANELS`).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn panel(name: &str, json: &str);
        /// The plan's landmarks and main roads as JSON, once at start-up, for the map.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn places(s: &str);
        /// Stores progress in the browser (localStorage).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn save(s: &str);
        /// Saved progress, or "" when there is none.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn load() -> String;
        /// STORY HOOK: play a recorded take by its id if `voice/manifest.json` lists it.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn voice(take: &str);
        /// STORY HOOK: how far into take `take` the page is (its `currentTime`, seconds); below
        /// zero when that take is not playing. The speaker's mouth follows its track from there.
        #[wasm_bindgen(js_namespace = hw, js_name = voicePos)]
        pub fn voice_pos(take: &str) -> f32;
        /// STORY HOOK: play a music file from `assets/music/` ("" stops the music).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn music(file: &str);
        /// Fixed-step mode (`?auto=test`): every frame is 1/60 s of game time (`App::fixed_step`).
        #[wasm_bindgen(js_namespace = hw, js_name = fixedStep)]
        pub fn fixed_step() -> bool;
        /// Every frame: the game clock (`App::clock`), which the harness's `wait` and `until` count.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn clock(t: f64);
        /// The key table (`KEYS` as JSON, name to bit), once at start-up.
        #[wasm_bindgen(js_namespace = hw, js_name = keyTable)]
        pub fn key_table(json: &str);
        /// Every harness command the game knows (`App::commands`) as a JSON array of names, once
        /// at start-up. The runners pass any scenario step named in it to the game
        /// (`hwTest.commands`), so they keep no list of their own.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn commands(json: &str);
        /// The page's clock (`performance.now()`, ms): only for the frame-time overlay's timings.
        #[wasm_bindgen(js_namespace = performance, js_name = now)]
        pub fn now() -> f64;
        /// The frame-time overlay (`?perf=1`), every frame while it is on (`app/perf.rs`): the
        /// core's ms up to posing (commands, input, the simulation, tiles built) and posing (the
        /// far map), how many map tiles were built and whether the far map was rebuilt.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn perf(step_ms: f32, pose_ms: f32, tiles: u32, far: bool);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    #[cfg(test)]
    thread_local! {
        /// What the game has told the page on this thread since `record(true)`, a call a line.
        static TOLD: std::cell::RefCell<Option<Vec<String>>> = const { std::cell::RefCell::new(None) };
    }

    /// Under a test that records (`record`), keeps one call to the page.
    #[inline]
    fn tell(_line: impl FnOnce() -> String) {
        #[cfg(test)]
        TOLD.with(|t| {
            if let Some(v) = t.borrow_mut().as_mut() {
                v.push(_line());
            }
        });
    }

    /// Starts keeping every call the game makes to the page on this thread (or stops and forgets).
    #[cfg(test)]
    pub(crate) fn record(on: bool) {
        TOLD.with(|t| *t.borrow_mut() = on.then(Vec::new));
    }

    /// The calls kept since the last time, as `name args`.
    #[cfg(test)]
    pub(crate) fn told() -> Vec<String> {
        TOLD.with(|t| t.borrow_mut().as_mut().map(std::mem::take).unwrap_or_default())
    }

    pub fn error(s: &str) {
        eprintln!("{s}");
        tell(|| format!("error {s}"));
    }
    pub fn keys() -> u32 {
        0
    }
    pub fn pressed() -> u32 {
        0
    }
    pub fn mdx() -> f32 {
        0.0
    }
    pub fn mdy() -> f32 {
        0.0
    }
    pub fn wheel() -> i32 {
        0
    }
    pub fn axis(_i: u32) -> f32 {
        0.0
    }
    pub fn active() -> bool {
        true
    }
    pub fn hud(s: &str) {
        tell(|| format!("hud {s}"));
    }
    pub fn toast(s: &str) {
        tell(|| format!("toast {s}"));
    }
    pub fn big(a: &str, b: &str) {
        tell(|| format!("big {a}|{b}"));
    }
    pub fn hurt() {
        tell(|| "hurt".into());
    }
    pub fn sfx(name: &str, vol: f32) {
        tell(|| format!("sfx {name} {vol}"));
    }
    pub fn sfx_at(name: &str, vol: f32, pan: f32) {
        tell(|| format!("sfxAt {name} {vol} {pan}"));
    }
    pub fn audio(engine: f32, speed: f32, siren: f32, heli: f32, skid: f32, level: f32) {
        tell(|| format!("audio {engine} {speed} {siren} {heli} {skid} {level}"));
    }
    pub fn hooves(speed: f32, vol: f32) {
        tell(|| format!("hooves {speed} {vol}"));
    }
    pub fn motos(speed: f32, throttle: f32, on: f32, their_speed: f32, their_throttle: f32, their_vol: f32) {
        tell(|| format!("motos {speed} {throttle} {on} {their_speed} {their_throttle} {their_vol}"));
    }
    pub fn farm_engine(which: f32, pace: f32, throttle: f32) {
        tell(|| format!("farmEngine {which} {pace} {throttle}"));
    }
    pub fn ready() {
        tell(|| "ready".into());
    }
    pub fn loading(p: f32) {
        tell(|| format!("loading {p}"));
    }
    pub fn dbg(_i: u32) -> f32 {
        0.0
    }
    pub fn cmd() -> String {
        String::new()
    }
    pub fn snapshot(s: &str) {
        tell(|| format!("snapshot {s}"));
    }
    pub fn panel(name: &str, json: &str) {
        tell(|| format!("panel {name} {json}"));
    }
    pub fn places(s: &str) {
        tell(|| format!("places {s}"));
    }
    pub fn save(s: &str) {
        tell(|| format!("save {s}"));
    }
    pub fn load() -> String {
        String::new()
    }
    pub fn voice(take: &str) {
        tell(|| format!("voice {take}"));
    }
    pub fn voice_pos(_take: &str) -> f32 {
        -1.0
    }
    pub fn music(file: &str) {
        tell(|| format!("music {file}"));
    }
    pub fn fixed_step() -> bool {
        false
    }
    pub fn clock(t: f64) {
        tell(|| format!("clock {t}"));
    }
    pub fn key_table(json: &str) {
        tell(|| format!("keyTable {json}"));
    }
    /// (not told: a fixed list, which the told golden need not pin)
    pub fn commands(_json: &str) {}
    pub fn now() -> f64 {
        0.0
    }
    pub fn perf(step_ms: f32, pose_ms: f32, tiles: u32, far: bool) {
        tell(|| format!("perf {step_ms} {pose_ms} {tiles} {far}"));
    }
}

pub use imp::*;

/// The analogue axes the page hands over (`axis`): forward and back, and across.
pub const AXIS_FWD: u32 = 0;
pub const AXIS_STRAFE: u32 = 1;

pub const K_W: u32 = 1;
pub const K_S: u32 = 2;
pub const K_A: u32 = 4;
pub const K_D: u32 = 8;
pub const K_SHIFT: u32 = 16;
pub const K_SPACE: u32 = 32;
pub const K_FIRE: u32 = 64;
pub const K_USE: u32 = 128;
pub const K_1: u32 = 256;
pub const K_2: u32 = 512;
pub const K_3: u32 = 1024;
pub const K_4: u32 = 2048;
pub const K_CANCEL: u32 = 4096;
/// MOVES: Z rolls (the way he is steering: A left, D right, else forward). `K_ROLL_L` and
/// `K_ROLL_R` are a roll left or right outright (the harness; in play a double tap of A or D).
pub const K_ROLL_L: u32 = 8192;
pub const K_ROLL_R: u32 = 16384;
pub const K_ROLL_F: u32 = 32768;
// BOXING HOOK: the fighting keys
pub const K_ALT: u32 = 262144;
pub const K_LOCK: u32 = 524288;
pub const K_SLIP: u32 = 1048576;
pub const K_SHOVE: u32 = 2097152;
pub const K_HOLSTER: u32 = 4194304;
/// STEALTH: T throws a bolt where he looks (`stealth.rs`); C crouches when his hands are down.
pub const K_THROW: u32 = 8388608;

/// Every key bit the game reads, by the name the harness gives it (`key`, `hold`, `tap`). The
/// page builds its keyboard map and `hwTest.bits` from this table (`hw.keyTable`).
pub(crate) const KEYS: &[(&str, u32)] = &[
    ("w", K_W), ("s", K_S), ("a", K_A), ("d", K_D), ("shift", K_SHIFT), ("space", K_SPACE), ("fire", K_FIRE), ("f", K_USE),
    ("1", K_1), ("2", K_2), ("3", K_3), ("4", K_4), ("x", K_CANCEL), ("z", K_ROLL_F), ("rollleft", K_ROLL_L), ("rollright", K_ROLL_R),
    ("alt", K_ALT), ("q", K_LOCK), ("c", K_SLIP), ("v", K_SHOVE), ("g", K_HOLSTER), ("t", K_THROW),
];

/// `KEYS` as a JSON object, name to bit.
pub fn keys_json() -> String {
    let v: Vec<String> = KEYS.iter().map(|(n, b)| format!("\"{n}\":{b}")).collect();
    format!("{{{}}}", v.join(","))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    /// The names Rust imports from `window.hw` (the `js_name` where one is given).
    fn imported() -> BTreeSet<String> {
        let src = include_str!("js.rs");
        let block = &src[src.find("extern \"C\"").unwrap()..src.find("#[cfg(not(target_arch").unwrap()];
        let mut out = BTreeSet::new();
        let mut js_name: Option<Option<String>> = None;
        for l in block.lines().map(str::trim) {
            if let Some(attr) = l.strip_prefix("#[wasm_bindgen(") {
                js_name = attr.contains("js_namespace = hw").then(|| attr.split("js_name = ").nth(1).map(|n| n.trim_end_matches(")]").to_string()));
            } else if let (Some(f), Some(name)) = (l.strip_prefix("pub fn "), js_name.take()) {
                out.insert(name.unwrap_or_else(|| f[..f.find('(').unwrap()].to_string()));
            }
        }
        out
    }

    /// The functions main.js puts on `window.hw`: the keys of its object literal.
    fn defined() -> BTreeSet<String> {
        let src = include_str!("../../executor-wasm/main.js");
        let head = "window.hw = {";
        let body = &src[src.find(head).expect("window.hw in main.js") + head.len()..];
        let mut depth = 1;
        let end = body.char_indices().find(|&(_, c)| {
            depth += (c == '{') as i32 - (c == '}') as i32;
            depth == 0
        });
        let name = |l: &str| l[..l.find(|c: char| !c.is_ascii_alphanumeric() && c != '_').unwrap_or(l.len())].to_string();
        let mut out: BTreeSet<String> = body[..end.unwrap().0].lines().filter_map(|l| l.strip_prefix("  ")).filter(|l| l.starts_with(|c: char| c.is_ascii_alphabetic())).map(name).collect();
        // and those set one at a time: `window.hw.loading = ...`
        out.extend(src.lines().filter_map(|l| l.strip_prefix("window.hw.")).filter(|l| l.contains(" = ")).map(name));
        out
    }

    /// The key table covers every `K_` constant once, and every key the page maps (`KEYNAMES`
    /// in main.js) is named in it.
    #[test]
    fn the_key_table_covers_every_key() {
        let src = include_str!("js.rs");
        let consts: BTreeSet<&str> = src.lines().filter_map(|l| l.strip_prefix("pub const K_")).map(|l| &l[..l.find(':').unwrap()]).collect();
        assert_eq!(consts.len(), super::KEYS.len(), "{} K_ constants, {} rows in KEYS", consts.len(), super::KEYS.len());
        let bits: BTreeSet<u32> = super::KEYS.iter().map(|k| k.1).collect();
        assert_eq!(bits.len(), super::KEYS.len(), "a bit is in KEYS twice");
        let js = include_str!("../../executor-wasm/main.js");
        let map = js.split("const KEYNAMES = {").nth(1).expect("KEYNAMES in main.js");
        let map: String = map[..map.find("\n}").unwrap()].lines().filter(|l| !l.trim_start().starts_with("//")).collect();
        for name in map.split('\'').skip(1).step_by(2) {
            assert!(super::KEYS.iter().any(|k| k.0 == name), "main.js maps a key to `{name}`, which is not in js::KEYS");
        }
    }

    /// Every function js.rs imports from `window.hw` is defined in executor-wasm/main.js, and
    /// main.js defines nothing there that the game does not call.
    #[test]
    fn the_page_bridge_agrees_with_main_js() {
        let (rust, page) = (imported(), defined());
        assert!(rust.len() > 20, "found only {rust:?} in js.rs");
        let missing: Vec<_> = rust.difference(&page).collect();
        let extra: Vec<_> = page.difference(&rust).collect();
        assert!(missing.is_empty(), "js.rs imports from window.hw what main.js does not define: {missing:?}");
        assert!(extra.is_empty(), "main.js defines on window.hw what js.rs does not import: {extra:?}");
    }
}
