//! The mushroom. Here and there on the floor of the woods (`town::mushrooms::spots`: the same
//! places every game) a small pale mushroom grows, its cap a little watch face gone soft. Picked
//! (F), every tree in the world is a clock tree, as the dead oak in the soft clocks' clearing
//! is: its bark gone silver and soft watches hanging where its leaves were (`render/eggs.rs`).
//! It lasts `LASTS_HOURS` hours of the game's clock and then the trees are trees again; so a
//! night's sleep, which moves the clock on, ends it too. While it lasts there are no mushrooms
//! to be found. Dream logic: nothing is eaten, nothing is said of it but a toast.
use crate::roads::P;
use crate::sim::{Fx, Known, Sim};
use crate::town::mushrooms::spots;

/// How long the clock trees last, in hours of the game's clock (`App::hour`): six minutes of
/// play at the usual two minutes to the hour (`daytime::MINUTES_PER_HOUR`). Change it here.
pub(crate) const LASTS_HOURS: f32 = 3.0;
/// He picks one from this near, metres.
const REACH: f32 = 1.7;
/// `Sim::finds`: a mushroom picked once.
pub(crate) const FOUND: u32 = 2;
pub(crate) const PROMPT: &str = "Pick the mushroom";

/// A mushroom's name: where it grows, to the decimetre.
pub(crate) fn key(p: P) -> (i32, i32) {
    ((p[0] * 10.0).round() as i32, (p[1] * 10.0).round() as i32)
}

#[derive(Default)]
pub(crate) struct Mushroom {
    /// Hours of the game's clock the clock trees have left (0: the trees are trees).
    pub(crate) left: f32,
    /// The hour when it was last counted down.
    last: Option<f32>,
    /// The ones picked this game: they do not grow back.
    pub(crate) picked: Vec<(i32, i32)>,
}

impl Mushroom {
    /// The trees are clock trees.
    pub(crate) fn soft(&self) -> bool {
        self.left > 0.0
    }

    /// The mushrooms growing in the tiles round a point that have not been picked.
    fn about(&self, x: f32, z: f32, r: i32) -> impl Iterator<Item = P> + '_ {
        let (ci, cj) = crate::grid::cell_of(x, z);
        (cj - r..=cj + r).flat_map(move |j| (ci - r..=ci + r).flat_map(move |i| spots(i, j))).filter(|p| !self.picked.contains(&key(*p)))
    }

    /// The nearest one in the tiles round him, and how far.
    fn nearest(&self, x: f32, z: f32) -> Option<(P, f32)> {
        self.about(x, z, 1).map(|p| (p, (p[0] - x).hypot(p[1] - z))).min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// How far the nearest is (-1: none about, or none to be had).
    pub(crate) fn near_d(&self, x: f32, z: f32) -> f32 {
        if self.soft() { -1.0 } else { self.nearest(x, z).map_or(-1.0, |n| n.1) }
    }

    /// The nearest one anywhere within a few kilometres (the harness's `eggs mushroom`).
    pub(crate) fn search(&self, x: f32, z: f32) -> Option<P> {
        (1..=45).step_by(4).find_map(|r| self.about(x, z, r).min_by(|a, b| (a[0] - x).hypot(a[1] - z).total_cmp(&(b[0] - x).hypot(b[1] - z))))
    }

    /// One within reach, to be picked.
    pub(crate) fn offered(&self, sim: &Sim) -> bool {
        !self.soft() && self.nearest(sim.him().x, sim.him().z).is_some_and(|n| n.1 < REACH)
    }

    /// He picks it: the soft hour comes over the trees.
    pub(crate) fn pick(&mut self, sim: &mut Sim) {
        let Some((p, _)) = self.nearest(sim.him().x, sim.him().z) else { return };
        self.picked.push(key(p));
        self.left = LASTS_HOURS;
        self.last = None;
        sim.show(Fx::Sound { name: "discover", vol: 0.6 });
        if sim.finds & FOUND == 0 {
            sim.finds |= FOUND;
            sim.show(Fx::Toast("TIME'S GONE SOFT ALL OVER".into()));
            sim.progress.stale();
        }
    }

    /// The game's clock moves on (however it moves: by itself, by a night's sleep): the hours
    /// left go down with it.
    pub(crate) fn tick(&mut self, hour: f32) {
        if self.left <= 0.0 {
            self.last = None;
            return;
        }
        if let Some(was) = self.last {
            self.left = (self.left - (hour - was).rem_euclid(24.0)).max(0.0);
        }
        self.last = Some(hour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Somewhere a mushroom grows; stood by it he is offered it, picked it is gone and the trees
    /// are clock trees for `LASTS_HOURS` of the clock, however the clock gets there; then they
    /// are trees again, and that one does not grow back.
    #[test]
    fn picked_the_trees_go_soft_for_a_while_and_come_back() {
        let mut m = Mushroom::default();
        let l = crate::clocks::layout().unwrap();
        let p = m.search(l.c[0], l.c[1]).expect("a mushroom within reach of the clearing's woods");
        let mut s = Sim::new(5);
        s.stand(p[0] + 30.0, p[1], 0.0);
        assert!(!m.offered(&s) && !m.soft());
        s.stand(p[0], p[1] + 1.0, 0.0);
        assert!(m.offered(&s));
        s.take_shown();
        m.pick(&mut s);
        assert!(m.soft() && !m.offered(&s) && m.picked == vec![key(p)]);
        assert!(s.shown().iter().any(|f| matches!(f, Fx::Toast(t) if t == "TIME'S GONE SOFT ALL OVER")) && s.finds & FOUND != 0);
        assert_eq!(m.near_d(s.player.x, s.player.z), -1.0);
        // the clock running: an hour gone, two left; over midnight too
        m.tick(22.0);
        m.tick(23.0);
        assert!((m.left - (LASTS_HOURS - 1.0)).abs() < 1e-4 && m.soft());
        m.tick(0.5);
        assert!((m.left - (LASTS_HOURS - 2.5)).abs() < 1e-4);
        // a night's sleep: the clock put on to the morning
        m.tick(7.0);
        assert!(!m.soft());
        assert!(!m.offered(&s), "it does not grow back");
        // another, picked later, tells him nothing new
        s.take_shown();
        if let Some(q) = m.search(p[0], p[1]) {
            s.stand(q[0], q[1] + 1.0, 0.0);
            m.pick(&mut s);
            assert!(m.soft() && !s.shown().iter().any(|f| matches!(f, Fx::Toast(_))));
        }
    }
}
