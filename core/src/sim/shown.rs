//! What the town asks to be shown and heard this frame: the effects' letter box.
//!
//! Anything that happens in the world and should be seen or heard (a toast, a sound, flames,
//! a spark: `Fx`) is asked for with `Sim::show`, by the simulation and every feature alike;
//! the renderer reads what was asked (`shown`) and the shell takes it all at the end of the
//! frame for the page (`take_shown`). Nobody outside the simulation holds the list: the order
//! things are asked in is the order they are shown.
use super::{Fx, Sim};

impl Sim {
    /// Asks for this to be seen or heard this frame.
    pub(crate) fn show(&mut self, fx: Fx) {
        self.fx.push(fx);
    }

    /// What has been asked for since it was last taken, in the order asked.
    pub(crate) fn shown(&self) -> &[Fx] {
        &self.fx
    }

    /// Everything asked for, taken: the frame's end (or a test starting from nothing).
    pub(crate) fn take_shown(&mut self) -> Vec<Fx> {
        std::mem::take(&mut self.fx)
    }

    /// What was asked for and matches is not shown after all.
    pub(crate) fn unshow(&mut self, which: impl Fn(&Fx) -> bool) {
        self.fx.retain(|f| !which(f));
    }
}
