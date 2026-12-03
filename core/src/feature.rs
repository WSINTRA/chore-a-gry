//! The app shell's features: each gameplay feature wires itself into the shell (`app::App`)
//! here, in one place, instead of in the shell's command arms, snapshot and HUD. A feature says
//! which harness commands it answers and runs them, writes its snapshot fields, puts its part of
//! the page's panels, and tells the page what it needs to at the start and on every frame. Its
//! state stays where it is (mostly in `Sim`); a `Feature` is the shell's handle on it.
//!
//! The order of play is declared here too. A system of the step is a
//! `(sim::Phase, fn(&mut Sim, &Input, dt))` in a `STEPS` list in its own file (`gang.rs`:
//! `(Phase::Features, |s, _, dt| s.update_gang(dt))`), and a prompt for the use key a
//! `fn(&mut Sim) -> Option<&'static str>` in a `PROMPTS` list; a new feature adds its lists to
//! `STEPS` or `PROMPTS` below, at the end, and does not edit `Sim::step`. Phases run in order
//! and, within one, the systems in the order of these lists. Posing is the same, with
//! `render::Pass` and a `POSES` list in the feature's `render/` file, listed in
//! `render::POSING` beside the field of `Render` that holds its state; `Render::sync` is not
//! edited.
use crate::json::Obj;
use crate::sim::Sim;
use crate::story::Director;

/// What a feature may know of the story (`Cx::story`, `Feature::snapshot`): a narrow view of
/// the director, which implements it, so that a feature reads what the story has done through
/// these and not the director's insides.
pub(crate) trait StoryView {
    /// A scene is under way.
    fn active(&self) -> bool;
    /// The story has set this flag.
    fn flag(&self, flag: &str) -> bool;
    /// This scene has been played through.
    fn done(&self, scene: &str) -> bool;
    /// The player's standing with a group (0 if it has none).
    fn standing(&self, group: &str) -> i32;
    /// The HUD's text with the Romanes words he knows in place of the English ones.
    fn swap_hud(&self, text: &str) -> String;
    /// The story's own snapshot fields (harness/docs/story.md).
    fn snapshot(&self) -> String;
}

/// What a feature may reach while it runs.
pub(crate) struct Cx<'a> {
    pub(crate) sim: &'a mut Sim,
    /// The director: a feature sees it through `story`, the story's own feature
    /// (`story::Scenes`) through `director`.
    story: &'a mut Director,
    /// Hour of the day, 0-24 (`App::hour`).
    pub(crate) hour: &'a mut f32,
    /// Set by a command to fix the harness's camera at a point looking at a point, each y a
    /// height above the ground there (as `photo` does).
    pub(crate) camera: Option<([f32; 3], [f32; 3])>,
}

impl<'a> Cx<'a> {
    pub(crate) fn new(sim: &'a mut Sim, story: &'a mut Director, hour: &'a mut f32) -> Self {
        Cx { sim, story, hour, camera: None }
    }

    /// What the story has done, for a feature.
    pub(crate) fn story(&self) -> &dyn StoryView {
        &*self.story
    }

    /// What the story has done, beside the simulation to change.
    pub(crate) fn split(&mut self) -> (&dyn StoryView, &mut Sim) {
        (&*self.story, &mut *self.sim)
    }

    /// The director itself, with the simulation and the hour: for the story's own feature
    /// (`story::Scenes`) only.
    pub(crate) fn director(&mut self) -> (&mut Director, &mut Sim, &mut f32) {
        (&mut *self.story, &mut *self.sim, &mut *self.hour)
    }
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

    /// Every field it adds to the harness's snapshot (`app::SNAPSHOT_KEYS` is the shell's own).
    fn snapshot_keys(&self) -> &'static [&'static str] {
        &[]
    }

    /// Its snapshot fields, as JSON fields after a comma (`,"a":1,"b":2`).
    fn snapshot(&self, _sim: &Sim, _story: &dyn StoryView) -> String {
        String::new()
    }

    /// At the HUD's rate (twenty times a second): its part of the page's panels.
    fn hud(&mut self, _cx: &mut Cx, _page: &mut Page) {}

    /// Once, when the game is made: what the page needs from the start.
    fn start(&mut self, _cx: &mut Cx) {}

    /// Every frame, once the simulation and the story have run and before the scene is posed.
    fn after_story(&mut self, _cx: &mut Cx) {}

    /// Every frame, last: what it tells the page.
    fn frame(&mut self, _cx: &mut Cx) {}

    /// Every frame, the keys as the simulation is about to be given them (after the story has
    /// had its own): a feature whose state is its own, not `Sim`'s, takes a press here and
    /// clears it so that it goes no further (`eggs.rs`).
    fn input(&mut self, _cx: &mut Cx, _inp: &mut crate::sim::Input) {}

    /// Every frame, before the scene is posed: what a feature whose state is its own hands the
    /// renderer (and hears back from it).
    fn pose(&mut self, _render: &mut crate::render::Render) {}
}

/// The page's panels being written, by name (`fight`, `job` ...: `hw.panel`); several features may
/// write fields into one.
#[derive(Default)]
pub(crate) struct Page {
    panels: Vec<(&'static str, Obj)>,
}

impl Page {
    /// The panel of this name, made empty the first time.
    pub(crate) fn panel(&mut self, name: &'static str) -> &mut Obj {
        let k = match self.panels.iter().position(|p| p.0 == name) {
            Some(k) => k,
            None => {
                self.panels.push((name, Obj::default()));
                self.panels.len() - 1
            }
        };
        &mut self.panels[k].1
    }

    /// Hands every panel written to the page (`hw.panel`).
    pub(crate) fn send(&self) {
        for (name, o) in &self.panels {
            crate::js::panel(name, &o.done());
        }
    }
}

/// The systems of the simulation's step (`Sim::step`), each file's own list, in registration
/// order. The step runs the phases in order (`sim::Phase::ALL`) and, within a phase, the systems
/// in this order: these lists one after another, each from its first entry. The told golden
/// (`app/tests.rs`) pins it: do not reorder; add a new list at the end and give its systems the
/// phase they belong to (a new phase in `sim::Phase` only where the order needs one).
pub(crate) const STEPS: &[&[(crate::sim::Phase, crate::sim::Step)]] = &[
    crate::sim::STEPS,
    crate::fight::STEPS,
    crate::gang::STEPS,
    crate::prejudice::STEPS,
    crate::driven::STEPS,
    crate::stealth::STEPS,
    crate::sim::carry::STEPS,
    crate::animals::STEPS,
    crate::jobs::STEPS,
    crate::scramblers::STEPS,
    crate::ride::STEPS,
];

/// The features' prompts for the use key (`Sim::prompt`), each file's own list: the first that
/// has one wins, over the vehicle's. A new list goes at the end, unless its prompt must win
/// over another's (say so beside it).
pub(crate) const PROMPTS: &[&[crate::sim::Prompt]] = &[
    // a fight to be had, before a door he could go in at
    crate::fight::PROMPTS,
    // a shop door
    crate::prejudice::PROMPTS,
    // the warehouse's doors and things
    crate::stealth::PROMPTS,
];

/// The features the shell holds.
pub(crate) type Features = Vec<Box<dyn Feature>>;

/// Every feature, in the order the shell asks them.
///
/// The order matters: the shell runs them one after another in this order (`start`, each
/// frame's `frame` and `after_story`, the HUD's panels, the snapshot's fields), so a later one
/// sees what an earlier one did, and the told golden (`app/tests.rs`) pins it. Do not sort or
/// reorder; add a new feature at the end unless it must come before another, and say why
/// beside it.
pub(crate) fn all() -> Features {
    vec![
        Box::new(crate::radio::Radio),
        Box::new(crate::busker::Busker),
        Box::new(crate::garden::Garden),
        Box::new(crate::jobs::Work),
        Box::new(crate::fight::Fists),
        Box::new(crate::gang::Mallone),
        Box::new(crate::prejudice::Prej),
        Box::new(crate::record::Record),
        Box::new(crate::stealth::Warehouse),
        Box::new(crate::sim::moves::Moveset::default()),
        Box::new(crate::sim::carry::Carrying::default()),
        Box::new(crate::story::Scenes),
        Box::new(crate::strays::StrayDogs),
        Box::new(crate::clocks::Clocks),
        Box::new(crate::signals::Lights),
        Box::new(crate::scramblers::Scramblers),
        // three more secrets (`eggs.rs`): their state is the feature's own
        Box::new(crate::eggs::Eggs::default()),
        // the farms' vehicles (`farmyard.rs`): their state is the feature's own
        Box::new(crate::farmyard::Farmyard::default()),
        // the building site's dumpers (`plant.rs`): their state is the feature's own
        Box::new(crate::plant::Plant::default()),
        // the building site's people (`site.rs`): their state is the feature's own
        Box::new(crate::site::Site::default()),
        // (the dev menu's switches, `dev.rs`, come after all of these and are the shell's to
        // add (`App::new`): named here they would be in the cycle of modules the simulation is
        // in, which reads the lists above: tools/maint/knot.py)
    ]
}
