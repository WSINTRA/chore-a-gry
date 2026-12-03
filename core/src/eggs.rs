//! Three more secrets in the soft clocks' vein (`clocks.rs`), none on the map, each in its own
//! file:
//!
//! - `mushroom.rs`: a mushroom, here and there in the woods; picked (F), every tree is a clock
//!   tree for a while;
//! - `genie.rs`: a bag of white dust near the Market Place; taken (F), he is the Genie until he
//!   is flogged or nicked;
//! - `yardman.rs`: a man stood by Hartwell's Yard with one thing to say.
//!
//! Their state is their own, held here in the feature (`Eggs`) and not in `Sim`: the shell
//! hands the feature the frame's input before the simulation has it (`Feature::input`: F taken
//! at an egg goes no further) and the feature hands the renderer what to draw
//! (`Feature::pose`, `Show`; `render/eggs.rs`). They step nothing in `Sim::step`, so they have
//! no `STEPS`; their prompt for F depends on that state, so it is put over the simulation's
//! own once the step is done (`after_story`), not asked through `PROMPTS`. Of the simulation
//! they use what was there: `Sim::finds` (found once, saved), `Player::look` (whom he is drawn
//! as), `Cue::Bark` (a line in passing). None of the three is saved: a game loaded is
//! Ladjo's, under ordinary trees.
use crate::feature::{Cx, Feature, StoryView};
use crate::sim::{Input, Sim};

pub(crate) mod genie;
pub(crate) mod mushroom;
pub(crate) mod yardman;

/// What the eggs hand the renderer each frame (`Render::eggs_show`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Show {
    /// The trees are clock trees.
    pub soft: bool,
    /// The mushrooms picked (`mushroom::key`): not drawn.
    pub picked: Vec<(i32, i32)>,
    /// The bag of dust, where it lies (none: taken).
    pub bag: Option<(f32, f32)>,
    /// He is the Genie: the funnel under him turns.
    pub genie: bool,
}

/// What the renderer says back (`render/eggs.rs`): how many map cells' trees are drawn as clock
/// trees, and how many chunks of the far map's woods.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drawn {
    pub cells: u32,
    pub chunks: u32,
}

/// On his feet, with his hands free for an egg (and no cut scene or conversation on).
fn on_foot(s: &Sim) -> bool {
    let p = &s.player;
    !p.dead && s.mount() == crate::sim::Mount::Foot && p.rag.is_none() && !s.asked.shield
}

/// The feature: the three eggs.
#[derive(Default)]
pub(crate) struct Eggs {
    mushroom: mushroom::Mushroom,
    genie: genie::Genie,
    yard: yardman::YardMan,
    drawn: Drawn,
}

impl Eggs {
    fn show(&self) -> Show {
        Show { soft: self.mushroom.soft(), picked: self.mushroom.picked.clone(), bag: self.genie.bag().filter(|_| self.genie.bag_there()), genie: self.genie.on }
    }
}

impl Feature for Eggs {
    fn name(&self) -> &'static str {
        "eggs"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["eggs"]
    }

    /// `eggs mushroom [dist]`: stand `dist` metres (1) from the nearest mushroom not picked.
    /// `eggs soft <hours>`: the clock trees for that long (0 ends them). `eggs bag [dist]`:
    /// stand by the bag of dust. `eggs genie on|off`. `eggs yard [dist]`: stand `dist` metres
    /// (6) in front of the man at Hartwell's Yard. `eggs flog`, `eggs nick`: he goes down, or is
    /// arrested, as in play.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let n = |i: usize, d: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
        match args.first().copied() {
            Some("mushroom") => {
                if let Some(p) = self.mushroom.search(cx.sim.player.x, cx.sim.player.z) {
                    cx.sim.stand(p[0], p[1] + n(1, 1.0), std::f32::consts::PI);
                }
            }
            Some("soft") => self.mushroom.left = n(1, mushroom::LASTS_HOURS).max(0.0),
            Some("bag") => self.genie.stand_by(cx.sim, n(1, 1.0)),
            Some("genie") => match args.get(1).copied() {
                Some("off") => self.genie.end(cx.sim),
                _ => self.genie.begin(cx.sim),
            },
            Some("yard") => {
                if let Some((x, z, h)) = yardman::spot() {
                    let d = n(1, 6.0);
                    let (px, pz) = (x + h.sin() * d, z + h.cos() * d);
                    cx.sim.stand(px, pz, (x - px).atan2(z - pz));
                    // (the camera behind him: W walks him up to the man)
                    cx.sim.cam.yaw = (x - px).atan2(z - pz);
                }
            }
            // (he goes down as he does in play, `Sim::end_run`: flogged, or nicked)
            Some("flog") => cx.sim.end_run(false),
            Some("nick") => cx.sim.end_run(true),
            _ => crate::js::error("eggs: mushroom [dist] | soft <hours> | bag [dist] | genie on|off | flog | nick | yard [dist]"),
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["eggs_soft", "eggs_trees", "eggs_far", "eggs_mush_d", "eggs_picked", "eggs_genie", "eggs_bag", "eggs_bag_d", "eggs_yard_d", "eggs_yard_said"]
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        let (px, pz) = (sim.player.x, sim.player.z);
        let bag_d = self.genie.bag().map_or(-1.0, |(x, z)| (x - px).hypot(z - pz));
        let yard_d = yardman::spot().map_or(-1.0, |(x, z, _)| (x - px).hypot(z - pz));
        format!(
            ",\"eggs_soft\":{:.2},\"eggs_trees\":{},\"eggs_far\":{},\"eggs_mush_d\":{:.1},\"eggs_picked\":{},\"eggs_genie\":{},\"eggs_bag\":{},\"eggs_bag_d\":{bag_d:.1},\"eggs_yard_d\":{yard_d:.1},\"eggs_yard_said\":{}",
            self.mushroom.left,
            self.drawn.cells,
            self.drawn.chunks,
            self.mushroom.near_d(px, pz),
            self.mushroom.picked.len(),
            self.genie.on,
            self.genie.bag_there(),
            self.yard.said
        )
    }

    fn input(&mut self, cx: &mut Cx, inp: &mut Input) {
        if !inp.use_pressed || !on_foot(cx.sim) {
            return;
        }
        if self.mushroom.offered(cx.sim) {
            self.mushroom.pick(cx.sim);
            inp.use_pressed = false;
        } else if self.genie.offered(cx.sim) {
            self.genie.begin(cx.sim);
            inp.use_pressed = false;
        } else if self.genie.refuses(cx.sim) {
            inp.use_pressed = false;
        }
    }

    fn after_story(&mut self, cx: &mut Cx) {
        self.mushroom.tick(*cx.hour);
        self.genie.tick(cx.sim);
        let (story, sim) = cx.split();
        self.yard.tick(sim, story);
        // the prompt for F, over the simulation's own
        if on_foot(cx.sim) {
            if self.mushroom.offered(cx.sim) {
                cx.sim.prompt = mushroom::PROMPT;
            } else if self.genie.offered(cx.sim) {
                cx.sim.prompt = genie::PROMPT;
            }
        }
    }

    fn pose(&mut self, render: &mut dyn std::any::Any) {
        let Some(render) = render.downcast_mut::<crate::render::Render>() else { return };
        render.eggs_show = self.show();
        self.drawn = render.eggs_drawn();
    }
}
