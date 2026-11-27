//! The quality presets, for weaker machines (harness/tasks/performance.md, PF11). The page
//! chooses one (`executor-wasm/quality.js`: the menu's "Graphics" button, `?quality=`, the
//! browser's saved choice, else `high`) and tells the client through `set_quality`, before the
//! engine starts and again whenever the player changes it.
//!
//! - `high`: the look as signed off.
//! - `medium`: no screen-space ambient occlusion; sun shadows in 3 cascades to 140 m and small
//!   things' shadows to 45 m; no contact shadows from near lamps; fewer lamps become lights; the
//!   far map to 1.6 km (`FAR_R` 20 cells, `chore_core`'s `render/far.rs`).
//! - `low`: also drawn at 0.75 of the pixels each way (temporal anti-aliasing kept, which hides
//!   it); 2 cascades to 80 m, small things' shadows to 30 m; no headlamp, fire or contact shadows;
//!   fewest lights; no heat haze over fires; the far map to 1.3 km (16 cells); and, from the next
//!   reload, no wet-road reflections and puddles and plain open water (`surfaces.rs`). The grass
//!   tufts stay at every preset.
//!
//! All of it applies at once, but the wet roads and the water, which are made once at start-up:
//! they follow the preset the page started on (`Quality::boot`) until it is reloaded, and the
//! page says so. Each setting is one of `sky::Tune`'s, so `gfx <name> <value>` still overrides
//! it, until the preset is changed again.
use crate::sky::Tune;
use crate::{Client, Level, Quality};
use bevy::{pbr::ContactShadows, prelude::*};
use std::sync::atomic::{AtomicU8, Ordering};
use wasm_bindgen::prelude::*;

/// The preset the page asked for last (a `Level` as a number).
static WANT: AtomicU8 = AtomicU8::new(Level::High as u8);

fn level(n: u8) -> Level {
    match n {
        0 => Level::Low,
        1 => Level::Medium,
        _ => Level::High,
    }
}

/// The page's choice of preset: "low", "medium" or "high" (false for anything else, which is
/// ignored). Before `boot` it is the preset the game starts on; after, a change while it runs.
#[wasm_bindgen]
pub fn set_quality(name: &str) -> bool {
    let l = match name {
        "low" => Level::Low,
        "medium" => Level::Medium,
        "high" => Level::High,
        _ => return false,
    };
    WANT.store(l as u8, Ordering::Relaxed);
    true
}

/// The preset to start on.
pub fn at_boot() -> Quality {
    let l = level(WANT.load(Ordering::Relaxed));
    Quality { level: l, boot: l }
}

/// How far the far map reaches at a preset, cells each way from its middle (`chore_core`'s
/// `App::set_far_reach`; 80 m a cell).
fn far_reach(l: Level) -> i32 {
    match l {
        Level::High => 24,
        Level::Medium => 20,
        Level::Low => 16,
    }
}

impl Quality {
    /// Sets the renderer settings the preset decides (the rest of `tune` is left as it is).
    pub fn tune(&self, t: &mut Tune) {
        let d = Tune::default();
        let (ssao, cascades, far, near, small, dpr) = match self.level {
            Level::High => (d.ssao, d.shadow_n, d.shadow_far, d.shadow_near, d.shadow_small, d.dpr),
            Level::Medium => (0.0, 3.0, 140.0, d.shadow_near, 45.0, d.dpr),
            Level::Low => (0.0, 2.0, 80.0, 12.0, 30.0, 0.75 * crate::screen::page_ratio()),
        };
        (t.ssao, t.shadow_n, t.shadow_far, t.shadow_near, t.shadow_small, t.dpr) = (ssao, cascades, far, near, small, dpr);
    }
}

/// Applies a preset the page has asked for since the last frame, and gives the far map its
/// reach as soon as the game exists (before its first frame, so it is built once).
pub fn apply(mut c: NonSendMut<Client>, mut q: ResMut<Quality>, mut tune: ResMut<Tune>, mut commands: Commands, cam: Query<Entity, With<Camera3d>>, mut far: Local<i32>) {
    let want = level(WANT.load(Ordering::Relaxed));
    if want != q.level {
        q.level = want;
        q.tune(&mut tune);
        for e in &cam {
            if q.high() {
                commands.entity(e).insert(ContactShadows::default());
            } else {
                commands.entity(e).remove::<ContactShadows>();
            }
        }
        info!("quality: {want:?}");
    }
    if let Some(game) = c.game.as_mut() {
        let r = far_reach(q.level);
        if *far != r {
            *far = r;
            game.set_far_reach(r);
        }
    }
}
