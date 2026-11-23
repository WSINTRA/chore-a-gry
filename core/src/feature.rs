//! The app shell's features: each gameplay feature wires itself into the shell (`app::App`)
//! here, in one place, instead of in the shell's command arms and frame. A feature says which
//! harness commands it answers and runs them, and tells the page what it needs to at the start
//! and on every frame. Its state stays where it is (mostly in `Sim`); a `Feature` is the
//! shell's handle on it.
use crate::sim::Sim;

/// What a feature may reach while it runs.
pub(crate) struct Cx<'a> {
    pub sim: &'a mut Sim,
    /// Hour of the day, 0-24 (`App::hour`).
    pub hour: f32,
}

pub(crate) trait Feature {
    /// Its name: what the page knows it by.
    fn name(&self) -> &'static str;

    /// The harness commands it answers, by their first word. With the shell's own
    /// (`app::COMMANDS`) these are every command there is (`App::commands`).
    fn commands(&self) -> &'static [&'static str] {
        &[]
    }

    /// Runs one of `commands`: `line` whole, `args` its words after the first.
    fn command(&mut self, _cx: &mut Cx, _line: &str, _args: &[&str]) {}

    /// Once, when the game is made: what the page needs from the start.
    fn start(&mut self, _cx: &mut Cx) {}

    /// Every frame, after the simulation and the story have run.
    fn frame(&mut self, _cx: &mut Cx) {}
}

/// Every feature, in the order the shell asks them.
pub(crate) fn all() -> Vec<Box<dyn Feature>> {
    vec![Box::new(crate::radio::Radio)]
}
