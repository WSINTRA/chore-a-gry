//! Bridge to the page: input, HUD and synthesized audio live in JavaScript (see executor-wasm/main.js).
//! On native builds these are no-ops so the game still runs in the desktop executor.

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
        #[wasm_bindgen(js_namespace = hw)]
        pub fn audio(engine: f32, speed: f32, siren: f32, heli: f32, skid: f32, level: f32);
        /// Hoof beats and iron tyres for a horse and trap: its speed (m/s) and how loud (0..1).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn hooves(speed: f32, vol: f32);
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
        /// Job panel, board list and map markers as JSON (see `Sim::jobs_json`).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn job(s: &str);
        /// The plan's landmarks and main roads as JSON, once at start-up, for the map.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn places(s: &str);
        /// Stores progress in the browser (localStorage).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn save(s: &str);
        /// Saved progress, or "" when there is none.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn load() -> String;
        /// STORY HOOK: what the story shows (letterbox, subtitles, choices, titles, the wordbook)
        /// as JSON (`story::Director::ui`).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn story(s: &str);
        /// STORY HOOK: play a recorded take by its id if `voice/manifest.json` lists it.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn voice(take: &str);
        /// STORY HOOK: how loud the take that is playing is just now, 0..1 (the page follows its
        /// envelope); below zero when none is playing. The speaker's mouth moves with it.
        #[wasm_bindgen(js_namespace = hw, js_name = voiceLevel)]
        pub fn voice_level() -> f32;
        /// STORY HOOK: play a music file from `assets/music/` ("" stops the music).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn music(file: &str);
        /// BOXING HOOK: the fight panel, Mallone's threat and ground, the stop-and-search and the
        /// Gazette's headline, as JSON (`Sim::fight_json`, `gang_json`, `prej_json`).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn fight(s: &str);
        /// The car radio's files (a JSON list of paths under `assets/music/`), once at start-up.
        #[wasm_bindgen(js_namespace = hw, js_name = radioList)]
        pub fn radio_list(json: &str);
        /// The car radio, every frame: is he in a motor (1 or 0), and how near the open door of
        /// a pub (0..1).
        #[wasm_bindgen(js_namespace = hw)]
        pub fn radio(motor: f32, near: f32);
        /// Fixed-step mode (`?auto=test`): every frame is 1/60 s of game time (`App::fixed_step`).
        #[wasm_bindgen(js_namespace = hw, js_name = fixedStep)]
        pub fn fixed_step() -> bool;
        /// Every frame: the game clock (`App::clock`), which the harness's `wait` and `until` count.
        #[wasm_bindgen(js_namespace = hw)]
        pub fn clock(t: f64);
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    pub fn error(s: &str) {
        eprintln!("{s}");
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
    pub fn active() -> bool {
        true
    }
    pub fn hud(_s: &str) {}
    pub fn toast(_s: &str) {}
    pub fn big(_a: &str, _b: &str) {}
    pub fn hurt() {}
    pub fn sfx(_name: &str, _vol: f32) {}
    pub fn audio(_engine: f32, _speed: f32, _siren: f32, _heli: f32, _skid: f32, _level: f32) {}
    pub fn hooves(_speed: f32, _vol: f32) {}
    pub fn ready() {}
    pub fn loading(_p: f32) {}
    pub fn dbg(_i: u32) -> f32 {
        0.0
    }
    pub fn cmd() -> String {
        String::new()
    }
    pub fn snapshot(_s: &str) {}
    pub fn job(_s: &str) {}
    pub fn places(_s: &str) {}
    pub fn save(_s: &str) {}
    pub fn load() -> String {
        String::new()
    }
    pub fn story(_s: &str) {}
    pub fn voice(_take: &str) {}
    pub fn voice_level() -> f32 {
        -1.0
    }
    pub fn music(_file: &str) {}
    pub fn fight(_s: &str) {}
    pub fn radio_list(_json: &str) {}
    pub fn radio(_motor: f32, _near: f32) {}
    pub fn fixed_step() -> bool {
        false
    }
    pub fn clock(_t: f64) {}
}

pub use imp::*;

pub const K_W: u32 = 1;
pub const K_S: u32 = 2;
pub const K_A: u32 = 4;
pub const K_D: u32 = 8;
pub const K_SHIFT: u32 = 16;
pub const K_SPACE: u32 = 32;
pub const K_FIRE: u32 = 64;
pub const K_USE: u32 = 128;
pub const K_1: u32 = 256;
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
