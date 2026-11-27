//! What the frame-time overlay (`?perf=1`, `executor-wasm/main.js`) is told of each frame, so
//! that it can name a hitch's cause: the core's time up to posing (commands, input, the
//! simulation, and the map tiles it built) and in posing (where the far map is rebuilt), how many
//! tiles were built (`World::new_geo`, before posing takes them) and whether the far map was
//! rebuilt (its tile changed). Only read: nothing here changes what the frame does. Off (the
//! default; the page sends `perf 1` while the overlay is up) nothing is timed or told.
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

/// The overlay is up (`perf 1|0`). One switch for the page, as there is one page.
static ON: AtomicBool = AtomicBool::new(false);

pub(crate) fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

/// One frame's timings, from the top of `App::frame`.
pub(crate) struct Probe {
    t0: f64,
    t1: f64,
    far: Option<(i32, i32)>,
    tiles: usize,
}

impl Probe {
    /// At the top of the frame; `None` when the overlay is off.
    pub(crate) fn start(render: &render::Render) -> Option<Probe> {
        ON.load(Ordering::Relaxed).then(|| Probe { t0: js::now(), t1: 0.0, far: render.far_tile(), tiles: 0 })
    }

    /// Just before posing (which takes the new tiles' geometry).
    pub(crate) fn posing(&mut self, sim: &Sim) {
        self.t1 = js::now();
        self.tiles = sim.world.new_geo.len();
    }

    /// After posing: tells the page.
    pub(crate) fn end(self, render: &render::Render) {
        let t2 = js::now();
        js::perf((self.t1 - self.t0) as f32, (t2 - self.t1) as f32, self.tiles as u32, render.far_tile() != self.far);
    }
}
