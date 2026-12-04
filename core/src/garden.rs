//! A pub's beer garden (`town/pubs.rs` builds it on every pub's site; `sim/crowd.rs` puts its
//! drinkers in it): picnic benches under parasols, an ashtray and the empties on the tables, and
//! drinkers with pints (`sim::crowd::Act::Drink`, `Act::DrinkSat`; the pint is `render/folk.rs`'s)
//! who stay at their tables rather than wander through. Where the pub has an outdoor screen
//! (`SCREENS`: the Drovers Arms) it stands under a lean-to at the back fence with the match on:
//! an original pitch seen from on high, two made-up sides of the town's own villages, the
//! players running after the ball and a score bug in the corner (`telly`; drawn by
//! `render/telly.rs`), lit from within so that it reads at dusk; the drinkers face it, drink now
//! and then, and cheer or groan when a goal goes in, and its sound (the crowd and the
//! commentary, faint, and a cheer on a goal) is heard within `RANGE` metres (the page's `garden`
//! in executor-wasm/main.js, quiet and under dialogue like the busker). The match is on in the
//! afternoon and the evening, when the garden is busy; in the morning it is shut and empty.
use crate::feature::{Cx, Feature};
use crate::matchday::{on, screens, RANGE};
use crate::sim::{Known, Sim};

/// The screen nearest the player that is on, if any is within `RANGE`: how far off it is, how
/// loud, and its side in the camera's view (-1 left .. 1 right).
pub(crate) fn heard(s: &Sim) -> Option<(f32, f32, f32)> {
    if !on(s.hour) {
        return None;
    }
    let (px, pz) = (s.him().x, s.him().z);
    let sc = screens().iter().min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)))?;
    let d = (sc.x - px).hypot(sc.z - pz);
    if d > RANGE {
        return None;
    }
    let (c, t) = (s.shot().pos, s.shot().target);
    let (fx, fz) = (t.x - c.x, t.z - c.z);
    let f = fx.hypot(fz).max(1e-4);
    let (rx, rz) = (-fz / f, fx / f);
    let (dx, dz) = (sc.x - c.x, sc.z - c.z);
    let pan = ((dx * rx + dz * rz) / dx.hypot(dz).max(1.0)).clamp(-1.0, 1.0);
    Some((d, (1.0 - d / RANGE).clamp(0.0, 1.0).powf(1.6), pan))
}

/// The beer garden's feature, and the one thing of the match that is not the clock's: a goal
/// the harness asked for (`garden goal`), and when. It is kept here; the simulation, whose
/// drinkers cheer it, is told of it on the crowd it is for (`hand`).
#[derive(Default)]
pub(crate) struct Garden {
    forced: Option<f32>,
}

impl Garden {
    /// Tells the simulation of the goal asked for (`sim::crowd::Crowd::goal`): when it is asked, and
    /// before every step.
    fn hand(&self, sim: &mut Sim) {
        sim.crowd.goal = self.forced;
    }
}

impl Feature for Garden {
    fn name(&self) -> &'static str {
        "garden"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["garden"]
    }

    /// `garden [deg] [dist]`: stand in the Drovers Arms' beer garden `dist` metres (9) from the
    /// screen, `deg` round from straight in front of it, looking at it. `garden goal`: a goal for
    /// the home side now.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        if args.first() == Some(&"goal") {
            self.forced = Some(cx.sim.time);
            self.hand(cx.sim);
            return;
        }
        let n = |i: usize, d: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
        if let Some(s) = screens().first() {
            let (a, d) = (n(0, 0.0).to_radians(), n(1, 9.0));
            let (fx, fz) = (s.face[0], s.face[1]);
            let (ux, uz) = (fx * a.cos() - fz * a.sin(), fz * a.cos() + fx * a.sin());
            let (x, z) = (s.x + ux * d, s.z + uz * d);
            cx.sim.stand(x, z, (s.x - x).atan2(s.z - z));
        }
    }

    fn input(&mut self, cx: &mut Cx, _inp: &mut crate::sim::Input) {
        self.hand(cx.sim);
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["garden_d", "garden_vol", "garden_pan", "garden_on", "garden_score", "garden_goals", "garden_drinkers", "garden_cheer"]
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        let (d, v, p) = heard(sim).unwrap_or((-1.0, 0.0, 0.0));
        let tv = sim.crowd.showing(sim.time);
        let drink = |h: &&crate::sim::Human| sim.crowd.stay(h.id).is_some_and(|s| matches!(s.spot.act, crate::sim::crowd::Act::Drink | crate::sim::crowd::Act::DrinkSat));
        let drinkers = sim.people().iter().filter(drink).count();
        let cheer = sim.people().iter().filter(drink).filter(|h| h.gesture == crate::gesture::CHEER || h.gesture == crate::gesture::GROAN).count();
        format!(
            ",\"garden_d\":{d:.1},\"garden_vol\":{v:.3},\"garden_pan\":{p:.2},\"garden_on\":{},\"garden_score\":\"{} {}-{} {} {}'\",\"garden_goals\":{},\"garden_drinkers\":{drinkers},\"garden_cheer\":{cheer}",
            on(sim.hour),
            tv.sides[0],
            tv.score[0],
            tv.score[1],
            tv.sides[1],
            tv.minute,
            tv.goals
        )
    }

    fn frame(&mut self, cx: &mut Cx) {
        let (_, v, p) = heard(cx.sim).unwrap_or((-1.0, 0.0, 0.0));
        let tv = cx.sim.crowd.showing(cx.sim.time);
        crate::js::panel("garden", &format!("{{\"vol\":{v:.3},\"pan\":{p:.2},\"goals\":{},\"since\":{:.2}}}", tv.goals, tv.since_goal.min(999.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Drovers Arms' beer garden of an afternoon: drinkers at the tables and stood round,
    /// mostly men, every one with a pint and staying in the garden; a goal on the screen and
    /// those for a side cheer or groan; in the morning the garden is empty.
    #[test]
    fn the_drovers_beer_garden_drinks_and_watches() {
        use crate::sim::Input;
        let pl = crate::roads::net().layout.place("The Drovers Arms").unwrap();
        let (gx, gz) = crate::matchday::at(pl, -21.5, -10.0);
        let mut s = Sim::new(5);
        s.hour = 15.0;
        s.stand(gx - 30.0, gz, 0.0);
        let inp = Input::default();
        for _ in 0..(12 * 30) {
            s.step(&inp, 1.0 / 30.0);
        }
        let drinkers = |s: &Sim| -> Vec<(u32, u8, f32, f32, Option<u32>)> {
            s.people()
                .iter()
                .filter(|h| s.crowd.stay(h.id).is_some_and(|q| matches!(q.spot.act, crate::sim::crowd::Act::Drink | crate::sim::crowd::Act::DrinkSat)))
                .filter(|h| !h.dead)
                .map(|h| (h.id, h.gesture, h.x, h.z, h.look.town_model()))
                .collect()
        };
        let d = drinkers(&s);
        assert!(d.len() >= 8, "{} drinkers in the afternoon", d.len());
        let women = d.iter().filter(|q| matches!(q.4, Some(5 | 6))).count();
        assert!(women * 2 < d.len(), "{women} of {} drinkers are women", d.len());
        let g = crate::town::GARDEN;
        for q in &d {
            assert!(crate::gesture::holds_pint(q.1), "a drinker without a pint (gesture {})", q.1);
            // (in the garden: its fence is GARDEN, in the site's frame)
            let (dx, dz) = (q.2 - pl.x, q.3 - pl.z);
            let (lx, lz) = (-dx * pl.face[1] + dz * pl.face[0], -(dx * pl.face[0] + dz * pl.face[1]));
            assert!(lx > g.0 - 0.5 && lx < g.2 + 0.5 && lz > g.1 - 1.5 && lz < g.3 + 0.5, "a drinker out of the garden at {lx:.1}, {lz:.1}");
        }
        // a goal: a cheer or a groan from those for a side
        s.crowd.goal = Some(s.time);
        for _ in 0..30 {
            s.step(&inp, 1.0 / 30.0);
        }
        let d2 = drinkers(&s);
        let up = d2.iter().filter(|q| q.1 == crate::gesture::CHEER || q.1 == crate::gesture::GROAN).count();
        assert!(up >= d2.len() / 3, "only {up} of {} take the goal in", d2.len());
        // the morning: nobody
        s.hour = 9.0;
        for _ in 0..(3 * 30) {
            s.step(&inp, 1.0 / 30.0);
        }
        assert_eq!(drinkers(&s).len(), 0, "drinkers in the morning");
    }
}
