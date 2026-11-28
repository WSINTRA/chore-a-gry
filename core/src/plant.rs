//! The building site's dumpers (`CarKind::Dumper`, `sim/dumper.rs`; the model is
//! assets/plant.py's): stood where the map says the site keeps them (`town::dumper_spots`: the
//! plant pen, a plot being built) once the ground there is made, and let go with it, as a farm's
//! vehicles are (`farmyard.rs`). One that he has taken or wrecked is not there again. They are
//! never in the traffic and never at a kerb: nothing else makes one but the harness.
//!
//! The skip: T (the throw key, which does nothing in a vehicle) works the tip lever of the
//! dumper he is on: the skip goes over, and T again brings it back (`dumper::TIPPED`,
//! `Car::tip`). The state of all this is here and on the vehicle, not in `Sim`: the shell holds
//! the feature (`feature::all`) and steps it after the simulation (`after_story`).
use crate::feature::{Cx, Feature, StoryView};
use crate::grid::cell_of;
use crate::sim::{dumper, CarKind, Driver, Fx, Input, Sim};
use crate::town::DumperSpot;

/// The site's dumpers are looked to when he is this near their spot, metres.
const NEAR: f32 = 420.0;

/// One of the site's dumpers: where it stands, the vehicle while it is there, and whether it
/// has been taken or wrecked (gone for good).
struct Slot {
    spot: DumperSpot,
    car: Option<u32>,
    gone: bool,
}

/// The site's dumpers and their skips (`feature::Feature`).
#[derive(Default)]
pub(crate) struct Plant {
    /// The map's spots, once asked for.
    slots: Option<Vec<Slot>>,
    /// The simulation's clock when this last ran.
    last_t: f32,
    /// Dumpers taken from their spots (gone for good).
    taken: u32,
    /// He has been told which key the skip is on (once, the first time he is up on one).
    hinted: bool,
}

impl Sim {
    /// Stands a dumper at (`x`, `z`) on the map, heading `h`, parked: the handbrake on, nobody
    /// on it, not in the traffic. The ground there must be made (a spot of
    /// `town::dumper_spots` is stood when it is, by `Plant`). Returns the vehicle's number.
    pub(crate) fn park_dumper(&mut self, x: f32, z: f32, h: f32) -> u32 {
        // (its paint is baked into its model: no colour is the vehicle's own)
        self.spawn_car(CarKind::Dumper, x, z, h, 0xffffff)
    }

    /// Works the tip lever of the dumper he is on: the skip over, or back. False if he is not
    /// on one.
    pub(crate) fn tip_lever(&mut self) -> bool {
        let Some(i) = self.player_car().filter(|i| self.cars[*i].kind == CarKind::Dumper && !self.cars[*i].wreck) else { return false };
        self.cars[i].trim ^= dumper::TIPPED;
        self.fx.push(Fx::Sound { name: "latch", vol: 0.5 });
        true
    }
}

impl Plant {
    /// One step, after the simulation's: the site's dumpers put down and let go, and every
    /// dumper's skip moved.
    pub(crate) fn tick(&mut self, sim: &mut Sim) {
        let dt = (sim.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = sim.time;
        self.stand(sim);
        if !self.hinted && sim.player_car().is_some_and(|i| sim.cars[i].kind == CarKind::Dumper) {
            self.hinted = true;
            sim.fx.push(Fx::Toast("T TIPS THE SKIP".into()));
        }
        for c in sim.cars.iter_mut().filter(|c| c.kind == CarKind::Dumper) {
            dumper::tip(c, dt);
        }
    }

    /// The spots near him: a dumper put on each when the ground there is made, forgotten when
    /// it has gone with its ground, and written off once he has taken or wrecked it.
    fn stand(&mut self, sim: &mut Sim) {
        let slots = self.slots.get_or_insert_with(|| crate::town::dumper_spots().into_iter().map(|spot| Slot { spot, car: None, gone: false }).collect());
        let (px, pz) = (sim.player.x, sim.player.z);
        for s in slots.iter_mut().filter(|s| !s.gone && (s.spot.x - px).hypot(s.spot.z - pz) < NEAR) {
            match s.car.map(|id| sim.car_index(id)) {
                Some(Some(i)) => {
                    let c = &sim.cars[i];
                    if c.driver == Driver::Player {
                        s.gone = true;
                        self.taken += 1;
                    } else if c.wreck || c.burn >= 0.0 {
                        s.gone = true;
                    }
                }
                // (let go with its ground: put back when he comes again)
                Some(None) => s.car = None,
                None => {
                    if sim.world.cells.contains_key(&cell_of(s.spot.x, s.spot.z)) {
                        s.car = Some(sim.park_dumper(s.spot.x, s.spot.z, s.spot.h));
                    }
                }
            }
        }
    }

    /// The harness's `plant ...` (harness/docs/plant.md).
    fn run(&mut self, sim: &mut Sim, args: &[&str]) {
        let (px, pz, ph) = (sim.player.x, sim.player.z, sim.player.heading);
        match args {
            // `plant ride`: a dumper under him, facing his way, and him on it at once
            ["ride"] => {
                sim.stand(px, pz, ph);
                let id = sim.park_dumper(px, pz, ph);
                if let Some(i) = sim.car_index(id) {
                    sim.seat_player(i);
                    sim.cam.yaw = ph;
                }
            }
            // `plant park <x> <z> [heading, degrees]`: a dumper stood parked at a point of the map
            ["park", x, z, rest @ ..] => {
                let (Ok(x), Ok(z)) = (x.parse::<f32>(), z.parse::<f32>()) else { return crate::js::error("plant park <x> <z> [heading]") };
                let h = rest.first().and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0).to_radians();
                sim.park_dumper(x, z, h);
            }
            // `plant tip`: the tip lever worked, as the T key does
            ["tip"] => {
                if !sim.tip_lever() {
                    crate::js::error("plant tip: he is not on a dumper");
                }
            }
            _ => crate::js::error("plant: ride | park <x> <z> [heading] | tip"),
        }
    }

    /// The snapshot fields (harness/docs/plant.md).
    fn fields(&self, sim: &Sim) -> String {
        let (px, pz) = (sim.player.x, sim.player.z);
        let about = sim.cars.iter().filter(|c| c.kind == CarKind::Dumper && !c.wreck && (c.x - px).hypot(c.z - pz) < 250.0).count();
        let mine = sim.player_car().map(|i| &sim.cars[i]).filter(|c| c.kind == CarKind::Dumper);
        let stood = self.slots.as_ref().map_or(0, |s| s.iter().filter(|s| !s.gone && s.car.is_some_and(|id| sim.car_index(id).is_some())).count());
        format!(
            ",\"plant_on\":\"{}\",\"plant_mph\":{:.1},\"plant_tip\":{:.2},\"plant_dumpers\":{},\"plant_stood\":{},\"plant_taken\":{}",
            if mine.is_some() { "dumper" } else { "" },
            mine.map_or(0.0, |c| c.speed() * 2.23694),
            mine.map_or(0.0, |c| c.tip),
            about,
            stood,
            self.taken,
        )
    }
}

/// The snapshot fields the site's plant adds.
pub(crate) const SNAPSHOT_KEYS: &[&str] = &["plant_on", "plant_mph", "plant_tip", "plant_dumpers", "plant_stood", "plant_taken"];

impl Feature for Plant {
    fn name(&self) -> &'static str {
        "plant"
    }
    fn commands(&self) -> &'static [&'static str] {
        &["plant"]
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
    /// T on a dumper is its tip lever (on foot it throws a bolt: `stealth.rs`).
    fn input(&mut self, cx: &mut Cx, inp: &mut Input) {
        if inp.throw && cx.sim.tip_lever() {
            inp.throw = false;
        }
    }
    fn after_story(&mut self, cx: &mut Cx) {
        self.tick(cx.sim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A dumper is parked as asked, with nobody on it and out of the traffic; the lever does
    /// nothing from the ground, and on it the skip goes over and comes back; the snapshot says
    /// so; one driven off its spot is taken for good.
    #[test]
    fn a_parked_dumper_is_taken_and_its_skip_tipped() {
        let mut sim = Sim::new(7);
        let mut plant = Plant { slots: Some(vec![]), ..Default::default() };
        let (x, z) = (sim.player.x + 4.0, sim.player.z);
        let id = sim.park_dumper(x, z, 0.5);
        let i = sim.car_index(id).unwrap();
        assert!(sim.cars[i].kind == CarKind::Dumper && sim.cars[i].driver == Driver::None && sim.cars[i].ai.is_none() && sim.cars[i].hb);
        assert!(!sim.tip_lever(), "the lever worked from the ground");
        assert!(plant.fields(&sim).contains("\"plant_on\":\"\"") && plant.fields(&sim).contains("\"plant_dumpers\":1"));
        // a spot of the site's with this one stood on it
        plant.slots = Some(vec![Slot { spot: DumperSpot { x, z, h: 0.5 }, car: Some(id), gone: false }]);
        plant.tick(&mut sim);
        assert!(plant.fields(&sim).contains("\"plant_stood\":1") && plant.taken == 0);
        sim.seat_player(i);
        assert!(sim.tip_lever());
        for k in 0..120 {
            sim.time += 1.0 / 60.0;
            plant.tick(&mut sim);
            assert!(k < 100 || sim.cars[i].tip == 1.0);
        }
        let f = plant.fields(&sim);
        assert!(f.contains("\"plant_on\":\"dumper\"") && f.contains("\"plant_tip\":1.00") && f.contains("\"plant_stood\":0") && f.contains("\"plant_taken\":1"), "{f}");
        assert!(sim.tip_lever());
        for _ in 0..120 {
            sim.time += 1.0 / 60.0;
            plant.tick(&mut sim);
        }
        assert_eq!(sim.cars[i].tip, 0.0);
        // every snapshot key is written
        for k in SNAPSHOT_KEYS {
            assert!(f.contains(&format!("\"{k}\":")), "{k} is not in the snapshot");
        }
    }
}
