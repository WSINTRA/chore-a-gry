//! How many pixels the game draws. A Retina screen has two device pixels to a CSS pixel each
//! way, so a window that is 1280 x 720 on the page is 2560 x 1440 to the GPU: four times the
//! shading for a picture the eye can hardly tell from one drawn at half that and scaled up, and
//! on a laptop's integrated GPU the difference between smooth and not (harness/tasks/gpu.md, GP2).
//!
//! The canvas is sized by winit, from what the browser's ResizeObserver says its size is in
//! device pixels, and neither Bevy nor winit has a setting for drawing at fewer pixels than
//! that. (Measured: the harness's headless Chromium reported CSS pixels there on a window of
//! ratio 2, so the game drew at 1280 x 720 there; a browser that reports device pixels draws
//! four times that.) So the page's `devicePixelRatio` is capped here before the engine starts,
//! and winit is made to size the canvas from it (the CSS size times the ratio) rather than from
//! the observer's device pixels: the canvas has the pixels the cap allows, whatever the browser,
//! and the browser scales it up to fill its place (smoothly, as it does any image). The HUD is
//! the page's own HTML and stays sharp.
//!
//! The cap: at most `ratio` device pixels to a CSS pixel, and at most `mpix` million pixels in all
//! (a big window on a Retina screen is drawn nearer 1080p than 4K), but never fewer device pixels
//! than CSS pixels (a 4K window on a screen without Retina is drawn at 4K; `?dpr=` below 1 asks
//! for less). Set by `?dpr=<ratio>` and `?mpix=<millions>` in the page's address, and while the
//! game runs by `gfx dpr <ratio>` and `gfx mpix <millions>` (0 = the default), which is how the
//! `low` preset draws at 0.75 of it (`quality.rs`).
use wasm_bindgen::prelude::*;

/// At most this many device pixels to a CSS pixel (1: a Retina window is drawn at its size on
/// the page, as the game drew on one before there was a cap, and costs what the same window
/// costs on any other screen; the MacBook Air the game is judged on has no frame time to spare
/// for more, harness/tasks/gpu.md GP1)...
pub const RATIO: f32 = 1.0;
/// ... and at most this many million pixels (1920 x 1080 is 2.07).
pub const MPIX: f32 = 2.1;

fn param(search: &str, key: &str) -> Option<f32> {
    search.trim_start_matches('?').split('&').find_map(|kv| kv.strip_prefix(key)?.strip_prefix('=')?.parse().ok())
}

fn search() -> String {
    web_sys::window().and_then(|w| w.location().search().ok()).unwrap_or_default()
}

/// The cap on the ratio the page starts with: `?dpr=`, else the page's own for a phone or tablet
/// (`window.__cagAutoRatio`, set by `executor-wasm/mobile.js` before the game is loaded: a small
/// screen held close is drawn at a little more than its CSS size, still well under its own
/// ratio), else `RATIO` (the `low` preset draws at three quarters of it, `quality.rs`).
pub fn page_ratio() -> f32 {
    param(&search(), "dpr").or_else(auto_ratio).unwrap_or(RATIO)
}

fn auto_ratio() -> Option<f32> {
    let w = web_sys::window()?;
    let v = js_sys::Reflect::get(&w, &JsValue::from_str("__cagAutoRatio")).ok()?.as_f64()?;
    (v.is_finite() && v > 0.0).then_some(v as f32)
}

/// Caps the page's device pixel ratio. Call before the engine makes its window.
pub fn install() {
    let ratio = page_ratio();
    let mpix = param(&search(), "mpix").unwrap_or(MPIX);
    let code = format!(
        r#"
        const w = window;
        if (w.__cagCap) return;
        const own = Object.getOwnPropertyDescriptor(w, 'devicePixelRatio') || Object.getOwnPropertyDescriptor(Window.prototype, 'devicePixelRatio');
        if (!own || !own.configurable) return;
        const real = () => (own.get ? own.get.call(w) : own.value);
        const cap = (w.__cagCap = {{ ratio: {ratio}, mpix: {mpix}, base: {{ ratio: {ratio}, mpix: {mpix} }} }});
        Object.defineProperty(w, '__cagRealDpr', {{ configurable: true, get: real }});
        Object.defineProperty(w, 'devicePixelRatio', {{
            configurable: true,
            get() {{
                const d = real();
                let r = Math.min(d, cap.ratio);
                if (cap.mpix > 0) r = Math.min(r, Math.sqrt((cap.mpix * 1e6) / Math.max(1, w.innerWidth * w.innerHeight)));
                return Math.max(r, Math.min(1, d, cap.ratio));
            }},
        }});
        // winit takes the canvas's size in device pixels from the ResizeObserver's
        // devicePixelContentBoxSize where the browser has one (the screen's own pixels); without it
        // it multiplies the CSS size by devicePixelRatio, the capped one
        if (w.ResizeObserverEntry) delete w.ResizeObserverEntry.prototype.devicePixelContentBoxSize;
        "#
    );
    if let Err(e) = js_sys::Function::new_no_args(&code).call0(&JsValue::NULL) {
        bevy::log::warn!("could not cap the device pixel ratio: {e:?}");
    }
}

/// Changes the cap while the game runs (`gfx dpr`, `gfx mpix`; 0 = what the page started with).
pub fn set(ratio: f32, mpix: f32) {
    let code = format!(
        r#"
        const cap = window.__cagCap;
        if (!cap) return;
        cap.ratio = {ratio} > 0 ? {ratio} : cap.base.ratio;
        cap.mpix = {mpix} > 0 ? {mpix} : cap.base.mpix;
        // the canvas is measured again only when its size on the page changes: nudge it
        // (winit's canvas carries the raw window handle; the page has other canvases)
        const c = document.querySelector('canvas[data-raw-handle]') || [...document.querySelectorAll('canvas')].sort((a, b) => b.width * b.height - a.width * a.height)[0];
        if (!c) return;
        // (the page's stylesheet sizes the canvas with !important, so the nudge must be too)
        const was = c.style.getPropertyValue('width'), pri = c.style.getPropertyPriority('width');
        c.style.setProperty('width', 'calc(100vw - 1px)', 'important');
        requestAnimationFrame(() => requestAnimationFrame(() => {{ c.style.setProperty('width', was, pri); }}));
        "#
    );
    let _ = js_sys::Function::new_no_args(&code).call0(&JsValue::NULL);
}
