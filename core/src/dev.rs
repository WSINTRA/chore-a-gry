//! The developer's switches, for the page's dev menu (`executor-wasm/dev.js`, `?dev=1`): nothing
//! hurts him (`god`), and the police never come (`noheat`). Off unless the menu turns them on; a
//! public player never sees them. The jumps to a scene or a stage are the story's own commands
//! (`story jump`, `story tp`, `story list`: `core/src/story/director/jump.rs`).
use crate::feature::{Cx, Feature, StoryView};
use crate::sim::Sim;

/// What the dev menu has switched on, the `dev` commands and the `dev_*` snapshot fields
/// (harness/docs/dev.md). The switches are kept here, by the shell (`App::new` adds this after
/// the game's features), and the simulation knows nothing of a dev menu: it is told what is
/// asked of it (`hand`), as the story's director tells it what a scene asks.
#[derive(Default)]
pub(crate) struct Dev {
    /// Nothing hurts him, and he never goes down.
    god: bool,
    /// No heat is raised, and any there is let go: no police.
    no_heat: bool,
    /// The police after him cross grass at their road pace, as they did before they were made
    /// to bog down in it as he does (`sim/cars.rs`): to compare the two in play.
    cops_fly_grass: bool,
    /// Put down by the police, he is not nicked for it.
    no_nick: bool,
}

impl Dev {
    /// Tells the simulation what the switches ask of it (`sim::Asked`): when one is
    /// thrown, and before every step.
    fn hand(&self, sim: &mut Sim) {
        sim.asked.unhurt = self.god;
        sim.asked.no_police = self.no_heat;
        sim.asked.cops_fly_grass = self.cops_fly_grass;
        sim.asked.no_nick = self.no_nick;
    }
}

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
                self.god = on;
                if on {
                    s.rig().him.hp = 100.0;
                }
            }
            "noheat" => self.no_heat = on,
            // `dev nonick 1`: put down by the police he is not nicked for it (a melee staged to
            // measure something else)
            "nonick" => self.no_nick = on,
            // `dev copgrass 0`: the police after him are not slowed by grass (as before); `1`
            // (the game's way): they bog down in it as he does
            "copgrass" => self.cops_fly_grass = !on,
            "save" => s.progress.stale(),
            _ => crate::js::error(&format!("dev: \"{line}\" (dev god|noheat|copgrass|nonick 1|0, dev save)")),
        }
        self.hand(s);
    }

    fn input(&mut self, cx: &mut Cx, _inp: &mut crate::sim::Input) {
        self.hand(cx.sim);
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["dev_god", "dev_noheat"]
    }

    fn snapshot(&self, _sim: &Sim, _story: &dyn StoryView) -> String {
        format!(",\"dev_god\":{},\"dev_noheat\":{}", self.god, self.no_heat)
    }

    /// Invulnerable, he is kept at full health (a blow is not taken off at all: `hurt_player`).
    fn after_story(&mut self, cx: &mut Cx) {
        if self.god && !cx.sim.rig().him.dead {
            cx.sim.rig().him.hp = cx.sim.rig().him.hp.max(100.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Known;

    /// Runs a `dev` command as the shell does.
    fn cmd(d: &mut Dev, s: &mut Sim, line: &str) {
        let mut story = crate::story::Director::default();
        let mut hour = 12.0;
        let args: Vec<&str> = line.split_whitespace().skip(1).collect();
        d.command(&mut Cx::new(s, &mut story, &mut hour), line, &args);
    }

    /// With `god` nothing hurts him or puts him down; with `noheat` a crime raises no heat.
    #[test]
    fn god_and_no_heat_keep_him_up_and_the_police_away() {
        let mut s = Sim::new(12);
        let mut d = Dev::default();
        cmd(&mut d, &mut s, "dev god 1");
        s.hurt_player(500.0);
        s.end_run(false);
        assert!(!s.him().dead && s.posing().him.hp == 100.0);
        cmd(&mut d, &mut s, "dev noheat 1");
        s.crime(500.0, 3);
        assert_eq!(s.heat.level, 0);
        s.end_run(true);
        assert!(!s.him().dead, "nicked with no police");
        cmd(&mut d, &mut s, "dev god 0");
        cmd(&mut d, &mut s, "dev noheat 0");
        s.crime(500.0, 3);
        assert!(s.heat.level >= 3);
        s.hurt_player(500.0);
        assert!(s.him().dead);
    }

    /// The switches are the menu's, not the story's: a scene's director setting what it asks of
    /// the town every frame leaves them as they were thrown, and they are handed in again
    /// before every step whatever has been done to the simulation's copy.
    #[test]
    fn the_switches_outlast_the_story_and_are_handed_in_every_step() {
        let mut s = Sim::new(12);
        let mut d = Dev::default();
        let mut story = crate::story::Director::default();
        cmd(&mut d, &mut s, "dev god 1");
        cmd(&mut d, &mut s, "dev noheat 1");
        cmd(&mut d, &mut s, "dev copgrass 0");
        story.update(&mut s.cued(), 1.0 / 60.0);
        assert!(s.asked.unhurt && s.asked.no_police && s.asked.cops_fly_grass, "{:?}", s.asked);
        assert_eq!(d.snapshot(&s, &story), ",\"dev_god\":true,\"dev_noheat\":true");
        s.asked = Default::default();
        let (mut hour, mut inp) = (12.0, crate::sim::Input::default());
        d.input(&mut Cx::new(&mut s, &mut story, &mut hour), &mut inp);
        assert!(s.asked.unhurt && s.asked.no_police && s.asked.cops_fly_grass, "{:?}", s.asked);
        cmd(&mut d, &mut s, "dev copgrass 1");
        assert!(!s.asked.cops_fly_grass);
    }
}
