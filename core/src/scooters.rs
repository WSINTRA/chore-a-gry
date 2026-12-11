//! The mobility scooters in the shell (`sim/scooter.rs` is the simulation's own: how one goes,
//! who rides one along the pavement, a rider tipped off): the harness's handle on them
//! (`scooter ...`), the `scoot_*` snapshot fields, and the count of riders come off theirs,
//! kept with the world (`Tally`, told by `sim::Event::ScooterOff`). Its electric whine is the
//! farm's engines' voice (`farmyard.rs` `engine`, `hw.farmEngine` 3).
use crate::feature::{Cx, Feature, StoryView};
use crate::footing::{self, Asker, Hint};
use crate::look;
use crate::sim::{scooter, CarKind, Driver, Event, FolkId, HKind, Known, Look, Sim};

/// How many old lads have come off their scooters, and how many of those he tipped off.
#[derive(Default)]
pub(crate) struct Tally {
    off: u32,
    taken: u32,
}

/// What the simulation says has happened that is the scooters' (`app::systems::HEARS`).
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    if let Event::ScooterOff { by_player } = *ev {
        let t: &mut Tally = s.parts.own();
        t.off += 1;
        t.taken += by_player as u32;
    }
}

/// The harness's side of the scooters (harness/docs/scooters.md).
pub(crate) struct Scooters;

/// Who is counted about him, metres.
const ABOUT: f32 = 120.0;

/// The snapshot fields the scooters add.
pub(crate) const SNAPSHOT_KEYS: &[&str] = &["scoot_on", "scoot_mph", "scoot_turn_r", "scoot_riders", "scoot_rider_d", "scoot_rider_mph", "scoot_rider_pace", "scoot_parked", "scoot_off", "scoot_taken"];

impl Scooters {
    /// The harness's `scooter ...` (harness/docs/scooters.md).
    fn run(&mut self, sim: &mut Sim, args: &[&str]) {
        let (px, pz, ph) = (sim.him().x, sim.him().z, sim.him().heading);
        let a: Vec<f32> = args.iter().skip(1).filter_map(|v| v.parse().ok()).collect();
        let g = |i: usize, d: f32| a.get(i).copied().unwrap_or(d);
        // (a point `ahead` m in front of him and `right` m to his right, by his heading)
        let at = |ahead: f32, right: f32| (px + ph.sin() * ahead - ph.cos() * right, pz + ph.cos() * ahead + ph.sin() * right);
        match args.first().copied() {
            // `scooter ride`: a scooter under him, facing his way, and him on it at once
            Some("ride") => {
                sim.stand(px, pz, ph);
                let id = scooter::park(sim, px, pz, ph, scooter::COLORS[0]);
                if let Some(i) = sim.car_index(id) {
                    sim.seat_player(i);
                    sim.look_along(ph);
                }
            }
            // `scooter park [ahead] [right] [turn, degrees]`: one stood parked by him, nobody on it
            Some("park") => {
                let (x, z) = at(g(0, 3.0), g(1, 0.0));
                scooter::park(sim, x, z, ph + g(2, 90.0).to_radians(), scooter::COLORS[sim.cars().len() % scooter::COLORS.len()]);
            }
            // `scooter rider [ahead] [right] [turn, degrees] [mph]`: an old lad on his scooter put
            // down by him, facing that way from his, and then on his own way along the pavement,
            // at his pace (4 to 8 mph; else one of his own, from who he is, as a town rider's)
            Some("rider") => {
                let (x, z) = at(g(0, 6.0), g(1, 0.0));
                let i = sim.spawn_human(HKind::Ped, x, z);
                let w = &mut sim.rig().people[i];
                let (lo, hi) = look::SCOOTER_MPH;
                let pace = match a.get(3) {
                    Some(mph) => ((mph - lo) / (hi - lo) * 31.0).round().clamp(0.0, 31.0) as u8,
                    None => (crate::math::hash(w.id as i32, 11, 4113) >> 27) as u8,
                };
                w.look = Look::Folk(FolkId::Scooter, look::scooter_rider(3, pace));
                w.heading = ph + g(2, 0.0).to_radians();
                w.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                w.node = None;
                (w.tx, w.tz) = (x + w.heading.sin() * 20.0, z + w.heading.cos() * 20.0);
            }
            _ => crate::js::error("scooter: ride | park [ahead] [right] [turn] | rider [ahead] [right] [turn] [mph]"),
        }
    }

    /// The snapshot fields (harness/docs/scooters.md).
    fn fields(&self, sim: &Sim) -> String {
        let (px, pz) = (sim.him().x, sim.him().z);
        let near = |x: f32, z: f32| (x - px).hypot(z - pz);
        let mine = sim.his_car().filter(|c| c.kind == CarKind::Scooter);
        let riders: Vec<_> = sim.people().iter().filter(|h| scooter::rides(h.look) && !h.dead && near(h.x, h.z) < ABOUT).collect();
        let nearest = riders.iter().min_by(|a, b| near(a.x, a.z).total_cmp(&near(b.x, b.z)));
        let parked = sim.cars().iter().filter(|c| c.kind == CarKind::Scooter && c.driver == Driver::None && !c.wreck && near(c.x, c.z) < ABOUT).count();
        let t = sim.parts().get::<Tally>();
        format!(
            ",\"scoot_on\":{},\"scoot_mph\":{:.1},\"scoot_turn_r\":{:.1},\"scoot_riders\":{},\"scoot_rider_d\":{:.1},\"scoot_rider_mph\":{:.1},\"scoot_rider_pace\":{:.1},\"scoot_parked\":{},\"scoot_off\":{},\"scoot_taken\":{}",
            mine.is_some(),
            mine.map_or(0.0, |c| c.speed() * 2.23694),
            // (the circle it is turning: its speed over its turn, 0 going straight)
            mine.filter(|c| c.yaw_rate.abs() > 0.05).map_or(0.0, |c| c.speed() / c.yaw_rate.abs()),
            riders.len(),
            nearest.map_or(-1.0, |h| near(h.x, h.z)),
            nearest.map_or(0.0, |h| h.speed * 2.23694),
            nearest.map_or(0.0, |h| scooter::pace(h.look) * 2.23694),
            parked,
            t.map_or(0, |t| t.off),
            t.map_or(0, |t| t.taken),
        )
    }
}

impl Feature for Scooters {
    fn name(&self) -> &'static str {
        "scooters"
    }
    fn commands(&self) -> &'static [&'static str] {
        &["scooter"]
    }
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        self.run(cx.sim, args);
    }
    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }
    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        self.fields(sim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;

    /// A rider within reach is tipped off his scooter by F and it is the one he gets on, with
    /// three stars of heat; the old lad is down and then on his feet,
    /// no longer on one; the snapshot counts it. A rider run down comes off his and leaves it
    /// where he fell.
    #[test]
    fn a_rider_is_tipped_off_and_his_scooter_taken() {
        let mut sim = Sim::new(7);
        sim.rig().vehicles.clear();
        let mut f = Scooters;
        let (px, pz) = (sim.him().x, sim.him().z);
        f.run(&mut sim, &["rider", "1.6", "0", "90"]);
        let id = sim.people().last().unwrap().id;
        let who = |s: &Sim| s.people().iter().find(|h| h.id == id).map(|h| (h.look, h.rag.is_some()));
        assert!(scooter::rides(who(&sim).unwrap().0));
        assert!(f.fields(&sim).contains("\"scoot_riders\":1"));
        let ci = sim.tip_off_near(px, pz, 4.4).expect("a rider in reach");
        assert_eq!(sim.cars()[ci].kind, CarKind::Scooter);
        assert_eq!(sim.cars()[ci].driver, Driver::None);
        let (look, down) = who(&sim).unwrap();
        assert!(!scooter::rides(look) && down, "{look:?} down {down}");
        assert_eq!(sim.wanted(), 3, "the heat for it");
        let fs = f.fields(&sim);
        assert!(fs.contains("\"scoot_taken\":1") && fs.contains("\"scoot_off\":1") && fs.contains("\"scoot_riders\":0") && fs.contains("\"scoot_parked\":1"), "{fs}");
        // nobody else is near to be tipped off
        assert!(sim.tip_off_near(px, pz, 4.4).is_none());
        // one run down (put on the floor by anything) leaves his where he fell
        f.run(&mut sim, &["rider", "20", "0", "0"]);
        let j = sim.people().len() - 1;
        sim.knock_human(j, 2.0);
        sim.step(&Input::default(), 1.0 / 60.0);
        let fs = f.fields(&sim);
        assert!(fs.contains("\"scoot_off\":2") && fs.contains("\"scoot_taken\":1") && fs.contains("\"scoot_parked\":2"), "{fs}");
        for k in SNAPSHOT_KEYS {
            assert!(fs.contains(&format!("\"{k}\":")), "{k} is not in the snapshot");
        }
    }
}
