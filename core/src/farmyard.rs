//! The farms' vehicles: the tractor, the trailer, the quad and the pickup that stand in every
//! farmyard (and a sheep farm's stock trailer by its pens) are real vehicles (`CarKind::Tractor`,
//! `Trailer`, `Quad`, `Pickup`: `sim/tractor.rs`, `sim/trailer.rs`, `sim/quad.rs`,
//! `sim/pickup.rs`), put where the farm's own plan has them (`town::farm_kit`: the same place,
//! paint and fittings each visit) once the yard's ground is made, and let go with it. One that
//! he has taken (sat on, driven off, hitched up) or wrecked is not there again: it is gone for
//! good, as a scrambler ridden off its spot is (`scramblers.rs`).
//!
//! Taking a farm's vehicle is taking a parked car, with one difference: the farm is somebody's
//! home. From six in the morning to ten at night the collie barks and the farmer sees him go
//! (a crime, as pulling a driver out of a car is); in the small hours nobody is up.
//!
//! Towing: a tractor backed up to a trailer's drawbar (the pin within `trailer::REACH` of the
//! ring, no faster than it backs) picks it up, and it follows (`trailer::follow`) until he drops it: the
//! handbrake held for a second at a standstill. The state of all this is here, not in `Sim`:
//! the shell holds it (`app::features::all`) and steps it after the simulation (`after_story`).
use crate::feature::{Cx, Feature, StoryView};
use crate::grid::cell_of;
use crate::math::wrap_angle;
use crate::sim::{door_local, dumper, quad, tractor, trailer, Car, CarKind, Driver, Fx, Sim};
use crate::town::{FarmKit, FarmKitSpot};

/// A farm's vehicles are looked to when he is this near it, metres.
const NEAR: f32 = 420.0;
/// The farmer is about from this hour to that.
const UP_FROM: f32 = 6.0;
const UP_TILL: f32 = 22.0;
/// A trailer is picked up by a tractor going no faster than this, m/s (it backs at 3.5).
const HITCH_PACE: f32 = 4.0;
/// The handbrake held this long at a standstill drops the trailer, seconds.
const DROP_HOLD: f32 = 1.0;
/// The quads' plastics and the tractors' tinwork for the harness's `farm ride` and `farm here`.
const DEMO_PAINT: u32 = 0xa8281e;

fn kind_of(k: FarmKit) -> CarKind {
    match k {
        FarmKit::Tractor => CarKind::Tractor,
        FarmKit::Trailer => CarKind::Trailer,
        FarmKit::Quad => CarKind::Quad,
        FarmKit::Pickup => CarKind::Pickup,
    }
}

/// A farm vehicle's kind by the harness's word for it.
fn kind_named(word: &str) -> Option<CarKind> {
    match word {
        "tractor" => Some(CarKind::Tractor),
        "trailer" => Some(CarKind::Trailer),
        "quad" => Some(CarKind::Quad),
        "pickup" => Some(CarKind::Pickup),
        _ => None,
    }
}

fn word_of(kind: CarKind) -> &'static str {
    match kind {
        CarKind::Tractor => "tractor",
        CarKind::Trailer => "trailer",
        CarKind::Quad => "quad",
        CarKind::Pickup => "pickup",
        _ => "",
    }
}

/// One vehicle of a farm: where it stands, the vehicle while it is there, and whether it has
/// been taken or wrecked (gone for good).
struct Slot {
    spot: FarmKitSpot,
    car: Option<u32>,
    gone: bool,
}

/// A farm and its vehicles.
struct Yard {
    name: String,
    x: f32,
    z: f32,
    slots: Vec<Slot>,
}

/// A trailer on a tractor: their numbers, and where the trailer was last put (the middle of its
/// bed and its heading). It follows the pin from there, not from where a step of the
/// simulation has carried it since (a vehicle with nobody in it, moved bodily with the tractor).
/// And the tractor as the last step left it: where it stood and how it was turned (it is put
/// back there when a wall stops the trailer), and its speed ahead (what it gains or loses of
/// that in a step is shared with the trailer's weight).
#[derive(Clone, Copy, PartialEq, Debug)]
struct Tow {
    tractor: u32,
    trailer: u32,
    at: (f32, f32),
    h: f32,
    from: (f32, f32, f32),
    vf: f32,
}

/// The farms' vehicles and the towing (`feature::Feature`).
#[derive(Default)]
pub(crate) struct Farmyard {
    yards: Vec<Yard>,
    /// What is towing what.
    tow: Option<Tow>,
    /// Seconds the handbrake has been held at a standstill with a trailer on.
    hold: f32,
    /// The trailer just dropped: not picked up again until the pin has pulled clear of it.
    dropped: Option<u32>,
    /// The simulation's clock when this last ran.
    last_t: f32,
    /// The harness's `farm weight 0`: a trailer weighs nothing on the tractor and goes through
    /// walls, as it did (to compare the two in play).
    weightless: bool,
    /// Vehicles taken from the farms (gone for good), and those of them the farmer saw go.
    taken: u32,
    thefts: u32,
}

/// Puts a farm vehicle down as its spot has it.
fn put(sim: &mut Sim, s: &FarmKitSpot) -> u32 {
    let kind = kind_of(s.kit);
    let id = sim.spawn_car(kind, s.x, s.z, s.h, s.color);
    if let Some(c) = sim.car_mut(id) {
        c.trim = match kind {
            CarKind::Tractor if s.cab => tractor::CAB,
            CarKind::Trailer => (if s.load { trailer::LOAD } else { 0 }) | (if s.stock { trailer::STOCK } else { 0 }),
            _ => 0,
        };
        // (nobody gets on a trailer: F passes it by)
        c.unhitched = kind == CarKind::Trailer;
    }
    id
}

impl Farmyard {
    /// Every farm's plan, once.
    fn plans(&mut self) {
        if !self.yards.is_empty() {
            return;
        }
        let n = crate::roads::net();
        self.yards = n
            .layout
            .places
            .iter()
            .filter(|pl| pl.kind == "farm")
            .map(|pl| Yard { name: pl.name.clone(), x: pl.x, z: pl.z, slots: crate::town::farm_kit(n, pl).into_iter().map(|spot| Slot { spot, car: None, gone: false }).collect() })
            .collect();
    }

    /// One step, after the simulation's: the farms' vehicles put down and let go, what he has
    /// taken, and the trailer following its tractor.
    pub(crate) fn tick(&mut self, sim: &mut Sim, hour: f32) {
        self.plans();
        let dt = (sim.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = sim.time;
        self.stand_kit(sim, hour);
        self.towing(sim, hour, dt);
    }

    /// The farms near him: each vehicle put on its spot when the ground there is made, forgotten
    /// when it has gone with its ground, and written off once he has taken or wrecked it.
    fn stand_kit(&mut self, sim: &mut Sim, hour: f32) {
        let (px, pz) = (sim.player.x, sim.player.z);
        let mut took: Vec<CarKind> = vec![];
        for y in self.yards.iter_mut().filter(|y| (y.x - px).hypot(y.z - pz) < NEAR) {
            for s in y.slots.iter_mut().filter(|s| !s.gone) {
                match s.car.map(|id| sim.car_index(id)) {
                    Some(Some(i)) => {
                        let c = &sim.cars[i];
                        if c.driver == Driver::Player {
                            s.gone = true;
                            took.push(c.kind);
                        } else if c.wreck || c.burn >= 0.0 {
                            s.gone = true;
                        }
                    }
                    // (let go with its ground: put back when he comes again)
                    Some(None) => s.car = None,
                    None => {
                        if sim.world.cells.contains_key(&cell_of(s.spot.x, s.spot.z)) {
                            s.car = Some(put(sim, &s.spot));
                        }
                    }
                }
            }
        }
        for kind in took {
            self.took(sim, kind, hour);
        }
    }

    /// He has taken one of a farm's vehicles: seen, by day.
    fn took(&mut self, sim: &mut Sim, kind: CarKind, hour: f32) {
        self.taken += 1;
        if (UP_FROM..UP_TILL).contains(&hour) && !sim.asked.stand_down {
            self.thefts += 1;
            sim.crime(10.0, 1);
            sim.fx.push(Fx::Toast(format!("THE FARMER SAW YOU TAKE THE {}", word_of(kind).to_uppercase())));
        }
    }

    /// The slot a vehicle stands in, if it is still a farm's.
    fn slot_of(&mut self, id: u32) -> Option<&mut Slot> {
        self.yards.iter_mut().flat_map(|y| y.slots.iter_mut()).find(|s| s.car == Some(id) && !s.gone)
    }

    /// Hitches trailer `r` to tractor `t` (their numbers).
    fn hitch(&mut self, sim: &mut Sim, t: u32, r: u32, hour: f32) {
        let Some((from, vf)) = sim.car_index(t).map(|i| &sim.cars[i]).map(|c| ((c.x, c.z, c.h), c.fwd())) else { return };
        let Some(c) = sim.car_mut(r) else { return };
        c.trim |= trailer::HITCHED;
        c.pristine = false;
        self.tow = Some(Tow { tractor: t, trailer: r, at: (c.x, c.z), h: c.h, from, vf });
        self.hold = 0.0;
        sim.fx.push(Fx::Sound { name: "latch", vol: 0.8 });
        sim.fx.push(Fx::Toast("TRAILER ON: HOLD THE HANDBRAKE, STOPPED, TO DROP IT".into()));
        // (a farm's trailer towed off is taken)
        if let Some(s) = self.slot_of(r) {
            s.gone = true;
            self.took(sim, CarKind::Trailer, hour);
        }
    }

    /// Drops the trailer where it is.
    fn unhitch(&mut self, sim: &mut Sim) {
        if let Some(w) = self.tow.take() {
            let r = w.trailer;
            if let Some(c) = sim.car_mut(r) {
                c.trim &= !trailer::HITCHED;
                c.vx = 0.0;
                c.vz = 0.0;
            }
            self.dropped = Some(r);
        }
        self.hold = 0.0;
    }

    /// The trailer: picked up by a tractor backed onto its drawbar, following it, dropped.
    fn towing(&mut self, sim: &mut Sim, hour: f32, dt: f32) {
        if let Some(w) = self.tow {
            let (Some(ti), Some(ri)) = (sim.car_index(w.tractor), sim.car_index(w.trailer)) else {
                self.unhitch(sim);
                self.dropped = None;
                return;
            };
            if sim.cars[ti].wreck || sim.cars[ri].wreck {
                return self.unhitch(sim);
            }
            let Some(pin) = trailer::pin_at(&sim.cars[ti]) else { return self.unhitch(sim) };
            let (at, h) = trailer::follow(pin, sim.cars[ti].h, w.at, w.h);
            if !self.weightless && trailer::fouls(&sim.world, at, h) && !trailer::fouls(&sim.world, w.at, w.h) {
                // a wall in the trailer's way (and it was clear of it): it stops where it was,
                // and the tractor with it, put back where the last step left it
                let tc = &mut sim.cars[ti];
                let hit = tc.speed();
                (tc.x, tc.z, tc.h) = w.from;
                (tc.vx, tc.vz, tc.yaw_rate) = (0.0, 0.0, 0.0);
                let rc = &mut sim.cars[ri];
                (rc.x, rc.z, rc.h) = (w.at.0, w.at.1, w.h);
                (rc.vx, rc.vz) = (0.0, 0.0);
                if hit > 1.5 {
                    sim.fx.push(Fx::Sound { name: "crash", vol: (hit / 12.0).min(1.0) });
                }
                self.tow = Some(Tow { vf: 0.0, ..w });
            } else {
                // the tractor feels its weight: what it has gained or lost of its speed ahead
                // this step is shared with the trailer (its pace flat out is its own)
                let tc = &mut sim.cars[ti];
                let (sh, ch) = (tc.h.sin(), tc.h.cos());
                let now = tc.fwd();
                let vf = w.vf + (now - w.vf) / (1.0 + if self.weightless { 0.0 } else { trailer::weight(sim.cars[ri].trim) });
                let tc = &mut sim.cars[ti];
                tc.vx += (vf - now) * sh;
                tc.vz += (vf - now) * ch;
                let (tv, from) = ((tc.vx, tc.vz), (tc.x, tc.z, tc.h));
                let rc = &mut sim.cars[ri];
                (rc.x, rc.z, rc.h) = (at.0, at.1, h);
                self.tow = Some(Tow { at, h, from, vf, ..w });
                (rc.vx, rc.vz) = tv;
                rc.odo += tv.0 * h.sin() * dt + tv.1 * h.cos() * dt;
            }
            let tc = &sim.cars[ti];
            let (mine, hb, slow) = (tc.driver == Driver::Player, tc.hb, tc.speed() < 0.3);
            // dropped: the handbrake held at a standstill
            self.hold = if mine && hb && slow { self.hold + dt } else { 0.0 };
            if self.hold >= DROP_HOLD {
                self.unhitch(sim);
                sim.fx.push(Fx::Sound { name: "latch", vol: 0.7 });
                sim.fx.push(Fx::Toast("TRAILER DROPPED".into()));
            }
            return;
        }
        // nothing on: a tractor he is driving, no faster than it backs, its pin at a trailer's ring
        let Some(ti) = sim.player_car().filter(|i| sim.cars[*i].speed() < HITCH_PACE) else { return };
        let tc = &sim.cars[ti];
        let Some(pin) = trailer::pin_at(tc) else { return };
        let (t, th) = (tc.id, tc.h);
        let near = sim
            .cars
            .iter()
            .filter(|c| c.kind == CarKind::Trailer && !c.wreck)
            .map(|c| {
                let ring = trailer::ring_at(c);
                (c.id, (ring.0 - pin.0).hypot(ring.1 - pin.1), wrap_angle(c.h - th).abs())
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some(d) = self.dropped {
            // (pulled clear of the one just dropped, it can be picked up again)
            if near.map_or(true, |n| n.0 != d || n.1 > 1.5) {
                self.dropped = None;
            }
        }
        if let Some((r, gap, bend)) = near {
            if gap < trailer::REACH && bend < trailer::MAX_BEND && self.dropped != Some(r) {
                self.hitch(sim, t, r, hour);
            }
        }
    }

    /// The harness's `farm ...` (harness/docs/farm.md).
    fn run(&mut self, sim: &mut Sim, hour: f32, args: &[&str]) {
        let (px, pz, ph) = (sim.player.x, sim.player.z, sim.player.heading);
        let nearest = |sim: &Sim, kind: CarKind, k: usize| {
            let mut by: Vec<(f32, u32)> = sim.cars.iter().filter(|c| c.kind == kind && !c.wreck && c.driver == Driver::None).map(|c| ((c.x - px).hypot(c.z - pz), c.id)).collect();
            by.sort_by(|a, b| a.0.total_cmp(&b.0));
            by.get(k).map(|b| b.1)
        };
        match args {
            // `farm by <kind> [k]`: him stood where he gets on or in the `k`th nearest (0) farm
            // vehicle of that kind with nobody on it (a trailer: beside its drawbar), facing it
            ["by", word, rest @ ..] => {
                let Some(kind) = kind_named(word) else { return crate::js::error("farm by: tractor, trailer, quad or pickup") };
                self.tick(sim, hour);
                let k = rest.first().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                let Some(i) = nearest(sim, kind, k).and_then(|id| sim.car_index(id)) else { return crate::js::error(&format!("farm by: no {word} here")) };
                let c = &sim.cars[i];
                let d = if kind == CarKind::Trailer { (1.6, trailer::ring_axle().0 - 0.6) } else { door_local(kind, 1.0) };
                let (x, z) = c.local(d.0 + 0.5, d.1);
                let h = (c.x - x).atan2(c.z - z);
                sim.stand(x, z, h);
                sim.cam.yaw = h;
            }
            // `farm here <kind>`: one 5 m in front of him, side on
            ["here", word] => {
                let Some(kind) = kind_named(word) else { return crate::js::error("farm here: tractor, trailer, quad or pickup") };
                put(sim, &FarmKitSpot { kit: kit_of(kind), x: px + ph.sin() * 5.0, z: pz + ph.cos() * 5.0, h: ph + 1.4, color: DEMO_PAINT, cab: false, load: false, stock: false });
            }
            // `farm ride <kind>`: one under him, facing his way, and him on or in it at once
            ["ride", word] => {
                let Some(kind) = kind_named(word).filter(|k| *k != CarKind::Trailer) else { return crate::js::error("farm ride: tractor, quad or pickup") };
                sim.stand(px, pz, ph);
                let id = put(sim, &FarmKitSpot { kit: kit_of(kind), x: px, z: pz, h: ph, color: DEMO_PAINT, cab: false, load: false, stock: false });
                if let Some(i) = sim.car_index(id) {
                    sim.cars[i].pristine = false;
                    sim.seat_player(i);
                    sim.cam.yaw = ph;
                }
            }
            // `farm hitch`: the nearest trailer put on the tractor he is on, at once, in line
            ["hitch"] => {
                let Some(ti) = sim.player_car().filter(|i| trailer::pin(sim.cars[*i].kind).is_some()) else { return crate::js::error("farm hitch: he is not on a tractor") };
                let Some(r) = nearest(sim, CarKind::Trailer, 0) else { return crate::js::error("farm hitch: no trailer here") };
                let (t, th) = (sim.cars[ti].id, sim.cars[ti].h);
                let pin = trailer::pin_at(&sim.cars[ti]).unwrap_or((px, pz));
                let ring = trailer::ring_axle().0;
                if let Some(c) = sim.car_mut(r) {
                    (c.x, c.z, c.h) = (pin.0 - ring * th.sin(), pin.1 - ring * th.cos(), th);
                }
                self.dropped = None;
                self.hitch(sim, t, r, hour);
            }
            // `farm drop`: the trailer dropped where it is
            ["drop"] => self.unhitch(sim),
            // `farm weight 0|1`: a towed trailer weightless and stopped by nothing, as it was
            // (0), or weighing on the tractor and stopped by walls (1, the game's way)
            ["weight", on] => self.weightless = matches!(*on, "0" | "off"),
            _ => crate::js::error("farm: by <kind> [k] | here <kind> | ride <kind> | hitch | drop | weight 0|1"),
        }
    }

    /// The snapshot fields (harness/docs/farm.md).
    fn fields(&self, sim: &Sim) -> String {
        let (px, pz) = (sim.player.x, sim.player.z);
        let yard = self.yards.iter().map(|y| (y, (y.x - px).hypot(y.z - pz))).min_by(|a, b| a.1.total_cmp(&b.1));
        let here = yard.filter(|y| y.1 < 300.0);
        let about = |kind: CarKind| sim.cars.iter().filter(|c| c.kind == kind && !c.wreck && (c.x - px).hypot(c.z - pz) < 250.0).count();
        let mine = sim.player_car().map(|i| &sim.cars[i]).filter(|c| !word_of(c.kind).is_empty());
        let tow = self.tow.and_then(|w| Some((&sim.cars[sim.car_index(w.tractor)?], &sim.cars[sim.car_index(w.trailer)?])));
        // (the nearest trailer's ring from the pin of the tractor he is on)
        let gap = match (tow, mine.and_then(trailer::pin_at)) {
            (Some(_), _) => 0.0,
            (None, Some(pin)) => sim.cars.iter().filter(|c| c.kind == CarKind::Trailer).map(|c| trailer::ring_at(c)).map(|r| (r.0 - pin.0).hypot(r.1 - pin.1)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m }),
            _ => -1.0,
        };
        format!(
            ",\"farm\":\"{}\",\"farm_dist\":{:.0},\"farm_kit\":{},\"farm_tractors\":{},\"farm_quads\":{},\"farm_pickups\":{},\"farm_trailers\":{},\"farm_taken\":{},\"farm_thefts\":{},\"farm_on\":\"{}\",\"farm_mph\":{:.1},\"tow\":{},\"tow_bend\":{:.0},\"tow_gap\":{:.2}",
            here.map_or("", |y| y.0.name.as_str()),
            yard.map_or(-1.0, |y| y.1),
            here.map_or(0, |y| y.0.slots.iter().filter(|s| !s.gone && s.car.is_some_and(|id| sim.car_index(id).is_some())).count()),
            about(CarKind::Tractor),
            about(CarKind::Quad),
            about(CarKind::Pickup),
            about(CarKind::Trailer),
            self.taken,
            self.thefts,
            mine.map_or("", |c| word_of(c.kind)),
            mine.map_or(0.0, |c| c.speed() * 2.23694),
            tow.is_some(),
            tow.map_or(0.0, |(t, r)| wrap_angle(r.h - t.h).to_degrees()),
            gap,
        )
    }
}

fn kit_of(kind: CarKind) -> FarmKit {
    match kind {
        CarKind::Tractor => FarmKit::Tractor,
        CarKind::Quad => FarmKit::Quad,
        CarKind::Pickup => FarmKit::Pickup,
        _ => FarmKit::Trailer,
    }
}

/// What the page's engine sounds are told of the machine he is on (`hw.farmEngine`): which (0
/// none, 1 the tractor's diesel, 2 the quad's single), how fast it goes as a share of flat out,
/// and the throttle.
fn engine(c: Option<&Car>) -> (u8, f32, f32) {
    match c.map(|c| (c.kind, c)) {
        Some((CarKind::Tractor, c)) => (1, (c.fwd().abs() / tractor::MAX).min(1.2), c.throttle.abs()),
        Some((CarKind::Quad, c)) => (2, (c.fwd().abs() / quad::MAX).min(1.2), c.throttle.max(0.0)),
        // (the building site's dumper has the same sort of diesel: `plant.rs`)
        Some((CarKind::Dumper, c)) => (1, (c.fwd().abs() / dumper::MAX).min(1.2), c.throttle.abs()),
        _ => (0, 0.0, 0.0),
    }
}

/// The snapshot fields the farms' vehicles add.
pub(crate) const SNAPSHOT_KEYS: &[&str] = &[
    "farm",
    "farm_dist",
    "farm_kit",
    "farm_tractors",
    "farm_quads",
    "farm_pickups",
    "farm_trailers",
    "farm_taken",
    "farm_thefts",
    "farm_on",
    "farm_mph",
    "tow",
    "tow_bend",
    "tow_gap",
];

impl Feature for Farmyard {
    fn name(&self) -> &'static str {
        "farmyard"
    }
    fn commands(&self) -> &'static [&'static str] {
        &["farm"]
    }
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        let hour = *cx.hour;
        self.run(cx.sim, hour, args);
    }
    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }
    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        self.fields(sim)
    }
    fn after_story(&mut self, cx: &mut Cx) {
        let hour = *cx.hour;
        self.tick(cx.sim, hour);
    }
    /// The tractor's diesel and the quad's single, when he is on one.
    fn frame(&mut self, cx: &mut Cx) {
        let s = &*cx.sim;
        let (which, pace, throttle) = engine(s.player_car().map(|i| &s.cars[i]).filter(|c| !c.wreck));
        crate::js::farm_engine(which as f32, pace, throttle);
    }
}

#[cfg(test)]
mod tests;
