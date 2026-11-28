//! The bag of white dust. Tucked away at the edge of the Market Place (`bag`) lies a small sack
//! with a little white dust spilt by it. Taken (F), Ladjo is the Genie (`CastId::Genie`,
//! assets/people.py `genie`): bald, a strongman's trunk and arms the colour of kiln ash, and
//! from the waist down no legs but a small twister of chimney smoke that carries him along
//! (`render/eggs.rs`). Dream logic: nothing is shown of the dust but the bag being taken.
//!
//! As the Genie he goes where he went and does what he did on foot (his fists, F at doors and
//! boards and people), but he gets into nothing and up on nothing: there is nothing of him to sit
//! down with (`refuses`). It ends the moment he is flogged or nicked (`Player::dead`), or a cut
//! scene or a conversation of the story takes him (`StoryHold::shield`): he is Ladjo again. It
//! is not saved: a game loaded is Ladjo's.
use crate::look::CastId;
use crate::sim::{Fx, Sim};

/// Where the bag lies, from the middle of the Market Place: east and south, metres.
const BAG_AT: (f32, f32) = (29.0, 27.5);
/// He takes it from this near.
const REACH: f32 = 1.7;
/// The bag is back once he is Ladjo again and this far from it (never put back in his sight).
const BACK: f32 = 30.0;
pub(crate) const PROMPT: &str = "Take the bag";

/// The corner of the square the bag is in.
fn corner() -> Option<(f32, f32)> {
    let m = crate::roads::net().layout.place("Market Place")?;
    Some((m.x + BAG_AT.0, m.z + BAG_AT.1))
}

#[derive(Default)]
pub(crate) struct Genie {
    /// He is the Genie.
    pub(crate) on: bool,
    /// The bag has been taken and is not back yet.
    gone: bool,
    /// Where the bag was found to lie, against the nearest wall (`settle`).
    at: Option<(f32, f32)>,
}

impl Genie {
    /// Where the bag of dust lies: at the foot of the wall nearest its corner of the square once
    /// the town there has been built (`settle`), till then at the corner itself.
    pub(crate) fn bag(&self) -> Option<(f32, f32)> {
        self.at.or_else(corner)
    }

    /// Tucks the bag in against the nearest wall to its corner of the square, once, when the
    /// town there is built: the same place every game, as the town is.
    fn settle(&mut self, sim: &Sim) {
        let Some((x, z)) = corner() else { return };
        if self.at.is_some() || !sim.world.cells.contains_key(&crate::grid::cell_of(x, z)) {
            return;
        }
        let mut best: Option<(f32, f32, f32)> = None;
        for k in 0..32 {
            let a = k as f32 / 32.0 * std::f32::consts::TAU;
            let mut d = 0.5;
            while d < 16.0 && !sim.world.inside_solid(x + a.sin() * d, z + a.cos() * d, 0.0) {
                d += 0.2;
            }
            // (a wall, with room to stand in front of it)
            if d < 16.0 && d > 1.5 && best.is_none_or(|b| d < b.2) {
                best = Some((x + a.sin() * (d - 0.45), z + a.cos() * (d - 0.45), d));
            }
        }
        self.at = Some(best.map_or((x, z), |b| (b.0, b.1)));
    }

    /// Stands him `d` metres from the bag where it lies, facing it, clear of the wall it is
    /// against (the harness's `eggs bag`).
    pub(crate) fn stand_by(&mut self, sim: &mut Sim, d: f32) {
        let Some((x, z)) = self.bag() else { return };
        sim.stand(x, z, 0.0);
        self.settle(sim);
        let (x, z) = self.bag().unwrap_or((x, z));
        let a = (0..16).map(|k| k as f32 * 0.3927).find(|a| !sim.world.inside_solid(x + a.sin() * d, z + a.cos() * d, 0.3)).unwrap_or(0.0);
        let (px, pz) = (x + a.sin() * d, z + a.cos() * d);
        sim.stand(px, pz, (x - px).atan2(z - pz));
    }

    /// The bag lies where it is left.
    pub(crate) fn bag_there(&self) -> bool {
        !self.gone && !self.on
    }

    /// The bag within reach, and he Ladjo.
    pub(crate) fn offered(&self, sim: &Sim) -> bool {
        self.bag_there() && sim.player.look.is_none() && self.bag().is_some_and(|(x, z)| (x - sim.player.x).hypot(z - sim.player.z) < REACH)
    }

    /// He takes the bag (or the harness says so): the Genie, in a puff of smoke.
    pub(crate) fn begin(&mut self, sim: &mut Sim) {
        if self.on || sim.player.look.is_some() || sim.player.dead || sim.player.car.is_some() {
            return;
        }
        self.on = true;
        self.gone = true;
        sim.player.look = Some(CastId::Genie);
        puff(sim);
        sim.fx.push(Fx::Sound { name: "discover", vol: 0.6 });
    }

    /// He is Ladjo again.
    pub(crate) fn end(&mut self, sim: &mut Sim) {
        if !self.on {
            return;
        }
        self.on = false;
        if sim.player.look == Some(CastId::Genie) {
            sim.player.look = None;
            puff(sim);
        }
    }

    /// As the Genie, F at a motor, a bike or a trap: he gets into nothing (and the key goes no
    /// further).
    pub(crate) fn refuses(&self, sim: &mut Sim) -> bool {
        let vehicle = matches!(sim.prompt, "Enter vehicle" | "Get on the trap" | "Get on the bike" | "Get up beside him" | "Get up beside her");
        if self.on && vehicle {
            sim.fx.push(Fx::Toast("NOTHING TO SIT DOWN WITH".into()));
        }
        self.on && vehicle
    }

    /// Every frame: flogged, nicked, or taken by the story, and it is over; the bag back when
    /// he has gone.
    pub(crate) fn tick(&mut self, sim: &mut Sim) {
        self.settle(sim);
        if self.on && (sim.player.dead || sim.story.shield || sim.player.look != Some(CastId::Genie)) {
            self.end(sim);
        }
        if self.gone && !self.on && self.bag().is_none_or(|(x, z)| (x - sim.player.x).hypot(z - sim.player.z) > BACK) {
            self.gone = false;
        }
    }
}

/// A puff of pale smoke where he stands.
fn puff(sim: &mut Sim) {
    let p = &sim.player;
    for (dx, dy, dz) in [(0.0, 0.5, 0.0), (0.25, 1.0, 0.1), (-0.2, 1.4, -0.15), (0.05, 1.8, 0.2)] {
        sim.fx.push(Fx::Smoke { p: crate::math::v3(p.x + dx, p.y + dy, p.z + dz), dark: false });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at_bag(g: &mut Genie, s: &mut Sim) {
        g.stand_by(s, 1.0);
    }

    /// The bag is by the Market Place, tucked away from its middle, where he can stand.
    #[test]
    fn the_bag_is_tucked_away_by_the_market_place() {
        let mut s = Sim::new(5);
        let mut g = Genie::default();
        at_bag(&mut g, &mut s);
        let (x, z) = g.bag().unwrap();
        let m = crate::roads::net().layout.place("Market Place").unwrap();
        let d = (x - m.x).hypot(z - m.z);
        assert!(d > 25.0 && d < 60.0, "{d:.0} m from the middle");
        assert!(!s.world.inside_solid(x, z, 0.05), "the bag is inside something");
        // against a wall
        assert!((0..32).map(|k| (k as f32 * 0.19635).sin_cos()).map(|(sn, cs)| (x + sn * 0.8, z + cs * 0.8)).any(|(qx, qz)| s.world.inside_solid(qx, qz, 0.0)), "the bag lies out in the open");
        assert!((s.player.x - x).hypot(s.player.z - z) < REACH);
    }

    /// Taken, he is the Genie; flogged he is Ladjo again at once, and nicked likewise; the bag
    /// is back when he has gone away.
    #[test]
    fn the_genie_ends_flogged_or_nicked() {
        for busted in [false, true] {
            let mut s = Sim::new(5);
            let mut g = Genie::default();
            s.stand(0.0, 0.0, 0.0);
            assert!(!g.offered(&s));
            at_bag(&mut g, &mut s);
            assert!(g.offered(&s) && g.bag_there());
            g.begin(&mut s);
            assert!(g.on && s.player.look == Some(CastId::Genie) && !g.bag_there() && !g.offered(&s));
            g.tick(&mut s);
            assert!(g.on);
            s.end_run(busted);
            assert!(s.player.dead);
            g.tick(&mut s);
            assert!(!g.on && s.player.look.is_none(), "Ladjo again (busted: {busted})");
            // not to be had again until he has been away
            assert!(!g.bag_there());
            s.player.dead = false;
            s.player.x += 2.0 * BACK;
            g.tick(&mut s);
            assert!(g.bag_there());
        }
    }

    /// The Genie gets into nothing; Ladjo does. A cut scene or a conversation ends it.
    #[test]
    fn the_genie_drives_nothing_and_the_story_ends_it() {
        let mut s = Sim::new(5);
        let mut g = Genie::default();
        s.prompt = "Enter vehicle";
        assert!(!g.refuses(&mut s));
        at_bag(&mut g, &mut s);
        g.begin(&mut s);
        for p in ["Enter vehicle", "Get on the trap", "Get on the bike", "Get up beside her"] {
            s.prompt = p;
            assert!(g.refuses(&mut s), "{p}");
        }
        assert!(s.fx.iter().any(|f| matches!(f, Fx::Toast(t) if t == "NOTHING TO SIT DOWN WITH")));
        s.prompt = "";
        assert!(!g.refuses(&mut s));
        s.story.shield = true;
        g.tick(&mut s);
        assert!(!g.on && s.player.look.is_none());
    }
}
