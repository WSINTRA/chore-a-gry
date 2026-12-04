//! The bag of white dust. Tucked away at the edge of the Market Place (`bag`) lies a small sack
//! with a little white dust spilt by it. Taken (F), Ladjo is the Genie (`CastId::Genie`,
//! assets/people.py `genie`): bald, a strongman's trunk and arms the colour of kiln ash, and
//! from the waist down no legs but a small twister of chimney smoke that carries him along
//! (`render/eggs.rs`). Dream logic: nothing is shown of the dust but the bag being taken.
//!
//! As the Genie he goes where he went and does what he did on foot (his fists, F at doors and
//! boards and people), but he gets into nothing and up on nothing: there is nothing of him to sit
//! down with (`refuses`). Should he come to be steering something all the same (the farms'
//! tractor and quad have prompts of their own that `refuses` does not know, and a job can seat
//! him), the police are after him at once with everything they have and stay so while he steers
//! it (`at_the_wheel`, `TOP_HEAT`). It ends the moment he is flogged or nicked (`Player::dead`), or a cut
//! scene or a conversation of the story takes him (`Asked::shield`): he is Ladjo again. It
//! is not saved: a game loaded is Ladjo's.
use crate::look::CastId;
use crate::sim::{Fx, Known, Sim};

/// Where the bag lies, from the middle of the Market Place: east and south, metres.
const BAG_AT: (f32, f32) = (29.0, 27.5);
/// He takes it from this near.
const REACH: f32 = 1.7;
/// The bag is back once he is Ladjo again and this far from it (never put back in his sight).
const BACK: f32 = 30.0;
pub(crate) const PROMPT: &str = "Take the bag";
/// The heat the Genie has while he steers anything: the most there is (`Sim::crime`'s scale,
/// 0 to 5).
pub(crate) const TOP_HEAT: u8 = 5;

/// He is steering a vehicle himself: in the seat of anything with the wheel, the bars or the
/// reins his, not up beside a trap's own driver (`ride.rs`) nor driven by one of the story's
/// people (`driven.rs`), and not yet while he is still getting in.
fn at_the_wheel(sim: &Sim) -> bool {
    sim.mount().steers().is_some()
}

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
        if self.at.is_some() || !sim.world().cells.contains_key(&crate::grid::cell_of(x, z)) {
            return;
        }
        let mut best: Option<(f32, f32, f32)> = None;
        for k in 0..32 {
            let a = k as f32 / 32.0 * std::f32::consts::TAU;
            let mut d = 0.5;
            while d < 16.0 && !sim.world().inside_solid(x + a.sin() * d, z + a.cos() * d, 0.0) {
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
        let a = (0..16).map(|k| k as f32 * 0.3927).find(|a| !sim.world().inside_solid(x + a.sin() * d, z + a.cos() * d, 0.3)).unwrap_or(0.0);
        let (px, pz) = (x + a.sin() * d, z + a.cos() * d);
        sim.stand(px, pz, (x - px).atan2(z - pz));
    }

    /// The bag lies where it is left.
    pub(crate) fn bag_there(&self) -> bool {
        !self.gone && !self.on
    }

    /// The bag within reach, and he Ladjo.
    pub(crate) fn offered(&self, sim: &Sim) -> bool {
        self.bag_there() && sim.him().look.is_none() && self.bag().is_some_and(|(x, z)| (x - sim.him().x).hypot(z - sim.him().z) < REACH)
    }

    /// He takes the bag (or the harness says so): the Genie, in a puff of smoke.
    pub(crate) fn begin(&mut self, sim: &mut Sim) {
        if self.on || sim.him().look.is_some() || sim.him().dead || sim.him().car.is_some() {
            return;
        }
        self.on = true;
        self.gone = true;
        sim.played_as(Some(CastId::Genie));
        puff(sim);
        sim.show(Fx::Sound { name: "discover", vol: 0.6 });
    }

    /// He is Ladjo again.
    pub(crate) fn end(&mut self, sim: &mut Sim) {
        if !self.on {
            return;
        }
        self.on = false;
        if sim.him().look == Some(CastId::Genie) {
            sim.played_as(None);
            puff(sim);
        }
    }

    /// As the Genie, F at a motor, a bike or a trap: he gets into nothing (and the key goes no
    /// further).
    pub(crate) fn refuses(&self, sim: &mut Sim) -> bool {
        let vehicle = matches!(sim.prompt, "Enter vehicle" | "Get on the trap" | "Get on the bike" | "Get up beside him" | "Get up beside her");
        if self.on && vehicle {
            sim.show(Fx::Toast("NOTHING TO SIT DOWN WITH".into()));
        }
        self.on && vehicle
    }

    /// Every frame: flogged, nicked, or taken by the story, and it is over; the bag back when
    /// he has gone.
    pub(crate) fn tick(&mut self, sim: &mut Sim) {
        self.settle(sim);
        if self.on && (sim.him().dead || sim.asked.shield || sim.him().look != Some(CastId::Genie)) {
            self.end(sim);
        }
        // nothing treads: he floats, so the steps the walk under him made this frame are not
        // heard (the frame's sounds are played after this, `App::frame`)
        if self.on {
            sim.unshow(|f| matches!(f, Fx::Sound { name: "step", .. }));
        }
        // the Genie at the wheel: the most heat there is, at once, and never lost while he
        // steers (raised the ordinary way, `Sim::crime`: not where the story or the dev menu
        // has stood the police down)
        if self.on && at_the_wheel(sim) {
            if sim.heat.level < TOP_HEAT {
                sim.crime(0.0, TOP_HEAT);
            }
            sim.heat.unseen = 0.0;
        }
        if self.gone && !self.on && self.bag().is_none_or(|(x, z)| (x - sim.him().x).hypot(z - sim.him().z) > BACK) {
            self.gone = false;
        }
    }
}

/// A puff of pale smoke where he stands.
fn puff(sim: &mut Sim) {
    let (x, y, z) = (sim.him().x, sim.him().y, sim.him().z);
    for (dx, dy, dz) in [(0.0, 0.5, 0.0), (0.25, 1.0, 0.1), (-0.2, 1.4, -0.15), (0.05, 1.8, 0.2)] {
        sim.show(Fx::Smoke { p: crate::math::v3(x + dx, y + dy, z + dz), dark: false });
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
        assert!(!s.world().inside_solid(x, z, 0.05), "the bag is inside something");
        // against a wall
        assert!((0..32).map(|k| (k as f32 * 0.19635).sin_cos()).map(|(sn, cs)| (x + sn * 0.8, z + cs * 0.8)).any(|(qx, qz)| s.world().inside_solid(qx, qz, 0.0)), "the bag lies out in the open");
        assert!((s.him().x - x).hypot(s.him().z - z) < REACH);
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
            assert!(g.on && s.him().look == Some(CastId::Genie) && !g.bag_there() && !g.offered(&s));
            g.tick(&mut s);
            assert!(g.on);
            s.end_run(busted);
            assert!(s.him().dead);
            g.tick(&mut s);
            assert!(!g.on && s.him().look.is_none(), "Ladjo again (busted: {busted})");
            // not to be had again until he has been away
            assert!(!g.bag_there());
            s.rig().him.dead = false;
            s.rig().him.x += 2.0 * BACK;
            g.tick(&mut s);
            assert!(g.bag_there());
        }
    }

    /// Three seconds' walk and three at a run over The Green, as the Genie or as Ladjo: the
    /// steps the simulation made, the steps left to be heard once the egg has had the frame,
    /// and every other sound left.
    fn walked(genie: bool) -> (usize, usize, Vec<&'static str>) {
        let mut s = Sim::new(5);
        let mut g = Genie::default();
        s.rig().vehicles.clear();
        s.rig().people.clear();
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        let open = crate::roads::named::find("The Green").expect("no Green");
        s.stand(open.cx, open.cz, 0.0);
        if genie {
            g.begin(&mut s);
        }
        s.take_shown();
        let step = |f: &Fx| matches!(f, Fx::Sound { name: "step", .. });
        let (mut made, mut heard, mut others) = (0, 0, vec![]);
        for k in 0..360 {
            s.step(&crate::sim::Input { fwd: 1.0, sprint: k >= 180, ..Default::default() }, 1.0 / 60.0);
            s.rig().people.clear();
            made += s.shown().iter().filter(|f| step(f)).count();
            g.tick(&mut s);
            heard += s.shown().iter().filter(|f| step(f)).count();
            others.extend(s.take_shown().into_iter().filter_map(|f| match f {
                Fx::Sound { name, .. } if name != "step" => Some(name),
                _ => None,
            }));
        }
        assert_eq!(g.on, genie);
        (made, heard, others)
    }

    /// The Genie floats: none of the steps the walk under him makes is heard, walking or at a
    /// run. Ladjo's are all heard, as many as were made, and no other sound of either is taken.
    #[test]
    fn nothing_treads_under_the_genie_and_ladjos_steps_are_all_heard() {
        let (made, heard, ladjo) = walked(false);
        assert!(made >= 6, "Ladjo made {made} steps in six seconds");
        assert_eq!(heard, made, "Ladjo's steps");
        let (made_g, heard_g, genie) = walked(true);
        assert_eq!(made_g, made, "the walk under the Genie is Ladjo's own");
        assert_eq!(heard_g, 0, "the Genie's steps are heard");
        assert_eq!(genie, ladjo, "another sound was taken with the steps");
    }

    /// A quiet world, him the Genie (or not) in the driving seat of a fresh vehicle of `kind`.
    fn seated(kind: crate::sim::CarKind, genie: bool) -> (Sim, Genie) {
        let mut s = Sim::new(5);
        let mut g = Genie::default();
        s.rig().vehicles.clear();
        s.rig().people.clear();
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        if genie {
            g.begin(&mut s);
        }
        let id = s.spawn_car(kind, s.him().x, s.him().z, 0.0, 0xffffff);
        let i = s.car_index(id).unwrap();
        s.seat_player(i);
        (s, g)
    }

    /// The Genie in the driving seat of a car or a van, on the bike, with a trap's reins, on
    /// the tractor or the quad: the most heat there is the same frame, and it is not lost while
    /// he steers, however long nobody sees him. Out of the seat nothing holds it up.
    #[test]
    fn the_genie_at_the_wheel_has_the_most_heat_there_is() {
        use crate::sim::CarKind;
        for kind in [CarKind::Hatch, CarKind::Van, CarKind::Moto, CarKind::Trap, CarKind::Tractor, CarKind::Quad] {
            let (mut s, mut g) = seated(kind, true);
            assert_eq!(s.heat.level, 0, "{kind:?}: heat before the frame's tick");
            g.tick(&mut s);
            assert!(g.on, "{kind:?}");
            assert_eq!(s.heat.level, TOP_HEAT, "{kind:?}: at once");
            assert!(s.shown().iter().any(|f| matches!(f, Fx::Toast(t) if t.starts_with("HEAT x5"))), "{kind:?}: no toast");
            // unseen for half a minute: it would have been lost by then (`Sim::step`, 22 s)
            s.asked.unhurt = true;
            for k in 0..1800 {
                s.step(&crate::sim::Input::default(), 1.0 / 60.0);
                s.rig().people.clear();
                g.tick(&mut s);
                assert!(g.on && s.him().car.is_some(), "{kind:?}: out of the seat at frame {k}");
                assert_eq!(s.heat.level, TOP_HEAT, "{kind:?}: frame {k}");
            }
            // let go by something else: back at the top the next frame
            s.heat = Default::default();
            g.tick(&mut s);
            assert_eq!(s.heat.level, TOP_HEAT, "{kind:?}: after being let go");
            // out of the seat the rule no longer holds it up
            s.rig().him.car = None;
            s.heat = Default::default();
            g.tick(&mut s);
            assert_eq!(s.heat.level, 0, "{kind:?}: on foot");
        }
    }

    /// Ladjo himself in the same seats: no heat for it. Nor the Genie on foot, nor where the
    /// police are stood down.
    #[test]
    fn ladjo_at_the_wheel_and_the_genie_on_foot_have_no_heat_for_it() {
        use crate::sim::CarKind;
        for kind in [CarKind::Hatch, CarKind::Moto, CarKind::Trap] {
            let (mut s, mut g) = seated(kind, false);
            for _ in 0..120 {
                s.step(&crate::sim::Input::default(), 1.0 / 60.0);
                s.rig().people.clear();
                g.tick(&mut s);
            }
            assert!(!g.on && s.heat.level == 0, "{kind:?}: heat {} for Ladjo", s.heat.level);
        }
        let mut s = Sim::new(5);
        let mut g = Genie::default();
        g.begin(&mut s);
        g.tick(&mut s);
        assert!(g.on && s.heat.level == 0, "the Genie on foot");
        let (mut s, mut g) = seated(CarKind::Hatch, true);
        s.asked.no_police = true;
        g.tick(&mut s);
        assert_eq!(s.heat.level, 0, "the dev menu's no-police switch");
    }

    /// Up beside a trap's own driver (a ride, `ride.rs`) the Genie is a passenger: no heat for
    /// it. With the reins his own it is.
    #[test]
    fn the_genie_riding_as_a_passenger_has_no_heat_for_it() {
        use crate::sim::{CarKind, Driver};
        let mut s = Sim::new(5);
        let mut g = Genie::default();
        s.rig().vehicles.clear();
        s.rig().people.clear();
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        g.begin(&mut s);
        let id = s.spawn_car(CarKind::Trap, s.him().x, s.him().z, 0.0, 0);
        let i = s.car_index(id).unwrap();
        s.rig().vehicles[i].driver = Driver::Ai;
        crate::ride::up(&mut s, i);
        assert_eq!(s.mount(), crate::sim::Mount::Riding(id));
        for _ in 0..60 {
            g.tick(&mut s);
        }
        assert!(g.on && s.heat.level == 0, "up beside the driver: heat {}", s.heat.level);
        crate::ride::forget(&mut s);
        g.tick(&mut s);
        assert_eq!(s.heat.level, TOP_HEAT, "the reins his own");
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
        assert!(s.shown().iter().any(|f| matches!(f, Fx::Toast(t) if t == "NOTHING TO SIT DOWN WITH")));
        s.prompt = "";
        assert!(!g.refuses(&mut s));
        s.asked.shield = true;
        g.tick(&mut s);
        assert!(!g.on && s.him().look.is_none());
    }
}
