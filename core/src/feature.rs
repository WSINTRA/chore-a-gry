//! The app shell's features: each gameplay feature wires itself into the shell (`app::App`)
//! through `Feature`, instead of in the shell's command arms, snapshot and HUD (the list of
//! them all is the shell's: `app/features.rs`). A feature says
//! which harness commands it answers and runs them, writes its snapshot fields, puts its part of
//! the page's panels, and tells the page what it needs to at the start and on every frame. Its
//! state stays where it is (mostly in `Sim`); a `Feature` is the shell's handle on it.
//!
//! The order of play (the step's systems and the prompts for the use key) is declared in
//! `app/systems.rs`, and the simulation is handed it. Posing is the same, with
//! `render::Pass` and a `POSES` list in the feature's `render/` file, listed in
//! `render::POSING` beside the field of `Render` that holds its state; `Render::sync` is not
//! edited.
use crate::json::Obj;
use crate::sim::Sim;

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
    /// Somebody in the story is saying a line, or a cut scene is playing (`firsts.rs` tells
    /// nothing over one).
    fn speaking(&self) -> bool {
        false
    }
    /// Where a scene's stage wants him to walk to, if it is a `go` on foot he has the
    /// controls for: its mark and its radius (`onhome.rs`).
    fn walk_to(&self) -> Option<(f32, f32, f32)> {
        None
    }
    /// How a dip to black stands (`story/director/dip.rs`): none under way, or whether the
    /// picture has gone black yet (it has from the frame the dip's work is done).
    fn dip_black(&self) -> Option<bool> {
        None
    }
    /// Asks for a dip to black of a feature's own, the clock moved on `hours` at black (not
    /// where the story holds the hour for a scene); false when it cannot be now (one is under
    /// way, a cut scene or a conversation is on). The feature does its own work the frame
    /// `dip_black` turns true (`ride_on.rs`).
    fn dip(&mut self, _hours: f32) -> bool {
        false
    }
    /// Itself, for the story's own feature to have its director back (`story::Scenes`): this
    /// file does not know the director's type, so that nothing which uses a `Feature` (every
    /// feature) depends on the story.
    fn any(&mut self) -> &mut dyn std::any::Any;
}

/// What a feature may reach while it runs.
pub(crate) struct Cx<'a> {
    pub(crate) sim: &'a mut Sim,
    /// The director: a feature sees it through `story`, the story's own feature
    /// (`story::Scenes`) through `director`.
    story: &'a mut dyn StoryView,
    /// Hour of the day, 0-24 (`App::hour`).
    pub(crate) hour: &'a mut f32,
    /// Set by a command to fix the harness's camera at a point looking at a point, each y a
    /// height above the ground there (as `photo` does).
    pub(crate) camera: Option<([f32; 3], [f32; 3])>,
}

impl<'a> Cx<'a> {
    pub(crate) fn new(sim: &'a mut Sim, story: &'a mut dyn StoryView, hour: &'a mut f32) -> Self {
        Cx { sim, story, hour, camera: None }
    }

    /// What the story has done, for a feature.
    pub(crate) fn story(&self) -> &dyn StoryView {
        &*self.story
    }

    /// Asks the story for a dip to black (`StoryView::dip`).
    pub(crate) fn dip(&mut self, hours: f32) -> bool {
        self.story.dip(hours)
    }

    /// What the story has done, beside the simulation to change.
    pub(crate) fn split(&mut self) -> (&dyn StoryView, &mut Sim) {
        (&*self.story, &mut *self.sim)
    }

    /// The director itself (as `StoryView::any`), with the simulation and the hour: for the
    /// story's own feature (`story::Scenes`) only.
    pub(crate) fn director(&mut self) -> (&mut dyn std::any::Any, &mut Sim, &mut f32) {
        (self.story.any(), &mut *self.sim, &mut *self.hour)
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
    /// renderer (and hears back from it), through `Handed`, so that the feature does not depend
    /// on the renderer, which reads every feature.
    fn pose(&mut self, _handed: &mut Handed) {}
}

/// What the features hand the renderer each frame, and what it hands back (`Feature::pose`):
/// one value of each type, the feature's own (`derby::Show`), put by one side and taken by the
/// other. The renderer holds it (`Render::handed`) and its posing of the feature takes what the
/// feature put (`render/derby.rs`), so neither names the other's insides: the feature names
/// only its own types and this.
#[derive(Default)]
pub(crate) struct Handed {
    of: std::collections::HashMap<std::any::TypeId, Box<dyn std::any::Any>>,
}

impl Handed {
    /// Hands over `t`, in place of any `T` not yet taken.
    pub(crate) fn put<T: 'static>(&mut self, t: T) {
        self.of.insert(std::any::TypeId::of::<T>(), Box::new(t));
    }

    /// The `T` handed over, taken: none if none has been put since it was last taken.
    pub(crate) fn take<T: 'static>(&mut self) -> Option<T> {
        self.of.remove(&std::any::TypeId::of::<T>()).map(|b| *b.downcast().expect("a value is handed under its own type"))
    }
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

/// The features the shell holds.
pub(crate) type Features = Vec<Box<dyn Feature>>;
