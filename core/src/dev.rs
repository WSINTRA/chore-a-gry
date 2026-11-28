//! The developer's switches, for the page's dev menu (`executor-wasm/dev.js`, `?dev=1`): nothing
//! hurts him (`god`), and the police never come (`noheat`). Off unless the menu turns them on; a
//! public player never sees them. The jumps to a scene or a stage are the story's own commands
//! (`story jump`, `story tp`, `story list`: `core/src/story/director/jump.rs`).
use crate::feature::{Cx, Feature, StoryView};
use crate::sim::Sim;

/// What the dev menu has switched on (`Sim::dev`).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DevHold {
    /// Nothing hurts him, and he never goes down (`Sim::hurt_player`, `Sim::end_run`).
    pub(crate) god: bool,
    /// No heat is raised, and any there is let go (`Sim::crime`, the step): no police.
    pub(crate) no_heat: bool,
    /// The police after him cross grass at their road pace, as they did before they were made
    /// to bog down in it as he does (`sim/cars.rs`): to compare the two in play.
    pub(crate) cops_fly_grass: bool,
}

/// The `dev` commands and the `dev_*` snapshot fields (harness/docs/dev.md).
pub(crate) struct Dev;

impl Feature for Dev {
    fn name(&self) -> &'static str {
        "dev"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["dev"]
    }

    /// `dev god 1|0`, `dev noheat 1|0`, `dev save` (the save written out now, `hw.save`).
    fn command(&mut self, cx: &mut Cx, line: &str, args: &[&str]) {
        let on = args.get(1).map_or(true, |v| *v != "0" && *v != "off");
        let s = &mut cx.sim;
        match args.first().copied().unwrap_or("") {
            "god" => {
                s.dev.god = on;
                if on {
                    s.player.hp = 100.0;
                }
            }
            "noheat" => s.dev.no_heat = on,
            // `dev copgrass 0`: the police after him are not slowed by grass (as before); `1`
            // (the game's way): they bog down in it as he does
            "copgrass" => s.dev.cops_fly_grass = !on,
            "save" => s.jobs.dirty = true,
            _ => crate::js::error(&format!("dev: \"{line}\" (dev god|noheat|copgrass 1|0, dev save)")),
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["dev_god", "dev_noheat"]
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        format!(",\"dev_god\":{},\"dev_noheat\":{}", sim.dev.god, sim.dev.no_heat)
    }

    /// Invulnerable, he is kept at full health (a blow is not taken off at all: `hurt_player`).
    fn after_story(&mut self, cx: &mut Cx) {
        if cx.sim.dev.god && !cx.sim.player.dead {
            cx.sim.player.hp = cx.sim.player.hp.max(100.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// With `god` nothing hurts him or puts him down; with `noheat` a crime raises no heat.
    #[test]
    fn god_and_no_heat_keep_him_up_and_the_police_away() {
        let mut s = Sim::new(12);
        s.dev.god = true;
        s.hurt_player(500.0);
        s.end_run(false);
        assert!(!s.player.dead && s.player.hp == 100.0);
        s.dev.no_heat = true;
        s.crime(500.0, 3);
        assert_eq!(s.heat.level, 0);
        s.dev = DevHold::default();
        s.crime(500.0, 3);
        assert!(s.heat.level >= 3);
        s.hurt_player(500.0);
        assert!(s.player.dead);
    }
}
