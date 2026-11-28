//! Things to nick off the building site (`harness/tasks/building-site.md` NB10; the sign on the
//! gate says no materials of value are left on this site overnight). Copper hot-water cylinders
//! and a drum of cable stand in front of the houses being roofed (`town::site_spots::loot`),
//! real things: props of the simulation (`PropKind::Cylinder`, `PropKind::CableDrum`) that a
//! vehicle knocks over like any other.
//!
//! - **Picked up.** F by one, on foot with his hands free, takes it up in his arms
//!   (`Player::carry`: he walks, he does not run). The first time one is lifted off its spot it
//!   is nicked: the run record has it (`RunRecord::theft`), it is not put back, and whoever is
//!   about has something to see: by day the workmen (the police are called, as when a farmer
//!   sees his tractor go), by night the watchman hears it clank (`super::Site`).
//! - **Put down, or in a motor.** F again puts it down at his feet, a prop once more; by a
//!   vehicle it goes aboard (and stays with that vehicle; a wreck's is lost).
//! - **Weighed in** at the scrap man's gate, where the scrap round weighs in (`jobs::weigh_in`):
//!   pulled up there with it aboard, or stood there with it in his arms, with no police after
//!   him, for a moment. He pays scrap money: a good deal less than it is worth.
//! - **Too heavy.** The pallets of bricks and blocks by the plots can be tried (the prompt says
//!   what comes of it).
//!
//! Held by the site's feature (`super::Site`), not by `Sim`.
use crate::footing::{self, Asker, Hint};
use crate::grid::cell_of;
use crate::sim::{Driver, Fx, Prop, Sim};
use crate::town::site_spots::{self as spots, SiteSpot};
use crate::world::PropKind;

/// How near he stands to a thing to pick it up, and to a pallet to try it, metres.
const REACH: f32 = 1.5;
/// How far beyond a vehicle's side he may stand to put something aboard.
const STOW: f32 = 1.6;
/// The things are put on their spots when he is this near the site's gate.
const NEAR: f32 = 230.0;
/// How near the scrap man's gate a load is weighed in, and how long it takes.
const WEIGH_R: f32 = 10.0;
const WEIGH_S: f32 = 1.5;
/// By day, a workman this near sees a thing lifted.
const SEEN_BY: f32 = 40.0;
/// The first id a prop of the loot's gets (the site's people count up from 12,000,000): none
/// of the simulation's own are taken.
const PROP_BASE: u32 = 12_500_000;
/// How far the clank of one being lifted carries (a thrown bolt's: `stealth::NoiseKind::Throw`).
pub(super) const CLANK: crate::stealth::NoiseKind = crate::stealth::NoiseKind::Throw;

/// Is this one of the site's things to nick?
fn lootable(kind: PropKind) -> bool {
    matches!(kind, PropKind::Cylinder | PropKind::CableDrum)
}

/// What the scrap man gives for one, pounds (new, a cylinder is eighty and the drum sixty).
fn scrap_price(kind: PropKind) -> i64 {
    match kind {
        PropKind::Cylinder => 12,
        PropKind::CableDrum => 9,
        _ => 0,
    }
}

/// The harness's word for a thing.
fn word(kind: PropKind) -> &'static str {
    match kind {
        PropKind::Cylinder => "cylinder",
        PropKind::CableDrum => "drum",
        _ => "",
    }
}

/// One of the site's things on its spot: the prop while it stands there, and whether it has
/// been lifted (nicked: not put back).
struct Item {
    spot: SiteSpot,
    kind: PropKind,
    prop: Option<u32>,
    taken: bool,
}

/// What F would do where he stands.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Offer {
    /// Pick up this prop.
    Lift(u32, PropKind),
    /// Put what he carries in this vehicle.
    Stow(u32),
    PutDown,
    /// A pallet: too heavy.
    Pallet,
}

/// What happened this step that the site's people may notice.
#[derive(Clone, Copy, Default)]
pub(super) struct Seen {
    /// One of the site's things was lifted off its spot, here.
    pub(super) lifted: Option<(f32, f32)>,
}

#[derive(Default)]
pub(super) struct Loot {
    items: Option<Vec<Item>>,
    pallets: Vec<[f32; 2]>,
    /// What he has in his arms.
    carried: Option<PropKind>,
    /// What is aboard which vehicle (`Car::id`).
    aboard: Vec<(u32, PropKind)>,
    /// Seconds stood or pulled up at the scrap man's gate with something to weigh in.
    dwell: f32,
    /// Things lifted off their spots, things weighed in, and what was paid for them all told.
    nicked: u32,
    weighed: u32,
    paid: i64,
    /// Props made so far (their ids count up from `PROP_BASE`).
    made: u32,
    /// He has been told what F does with it (once).
    hinted: bool,
    /// What this step's lifting gave the site's people to notice.
    seen: Seen,
}

/// On his feet with his hands his own (no cut scene or conversation on).
fn on_foot(s: &Sim) -> bool {
    let p = &s.player;
    !p.dead && p.car.is_none() && p.board.is_none() && p.rag.is_none() && !s.story.shield && !p.moves.swim
}

impl Loot {
    /// What he carries, for the renderer (`Render::carry_kind`).
    pub(super) fn carried(&self) -> Option<PropKind> {
        self.carried
    }

    /// What this step's lifting gave the site's people to notice (taken: asked once).
    pub(super) fn noticed(&mut self) -> Seen {
        std::mem::take(&mut self.seen)
    }

    fn prop_id(&mut self) -> u32 {
        self.made += 1;
        PROP_BASE + self.made
    }

    fn items(&mut self) -> &mut Vec<Item> {
        if self.items.is_none() {
            self.pallets = spots::pallets();
        }
        self.items.get_or_insert_with(|| spots::loot().into_iter().map(|(spot, drum)| Item { spot, kind: if drum { PropKind::CableDrum } else { PropKind::Cylinder }, prop: None, taken: false }).collect())
    }

    /// What F would do where he stands, if it is the loot's.
    fn offer(&self, sim: &Sim) -> Option<Offer> {
        if !on_foot(sim) {
            return None;
        }
        let (px, pz) = (sim.player.x, sim.player.z);
        if self.carried.is_some() {
            let car = sim.cars.iter().filter(|c| !c.wreck && c.burn < 0.0 && !c.is_moto()).map(|c| (c.id, (c.x - px).hypot(c.z - pz) - c.kind.spec().w * 0.5)).filter(|c| c.1 < STOW).min_by(|a, b| a.1.total_cmp(&b.1));
            return Some(car.map_or(Offer::PutDown, |c| Offer::Stow(c.0)));
        }
        // (his arms are full of something else: a bale)
        if sim.player.carry {
            return None;
        }
        let near = sim.props.iter().filter(|p| lootable(p.kind) && p.state != 1).map(|p| (p, (p.x - px).hypot(p.z - pz))).filter(|p| p.1 < REACH).min_by(|a, b| a.1.total_cmp(&b.1));
        if let Some((p, _)) = near {
            return Some(Offer::Lift(p.id, p.kind));
        }
        self.pallets.iter().any(|q| (q[0] - px).hypot(q[1] - pz) < REACH).then_some(Offer::Pallet)
    }

    /// F, before the simulation has it: taken here when it is the loot's. `open`: the works are
    /// open (the workmen are about).
    pub(super) fn press(&mut self, sim: &mut Sim, open: bool) -> bool {
        let Some(offer) = self.offer(sim) else { return false };
        let (px, pz, ph) = (sim.player.x, sim.player.z, sim.player.heading);
        match offer {
            Offer::Lift(id, kind) => {
                sim.props.retain(|p| p.id != id);
                self.carried = Some(kind);
                sim.player.carry = true;
                sim.fx.push(Fx::Sound { name: "clank", vol: 0.6 });
                // off its spot: nicked
                if let Some(k) = self.items().iter().position(|it| it.prop == Some(id) && !it.taken) {
                    let it = &mut self.items()[k];
                    it.taken = true;
                    it.prop = None;
                    self.nicked += 1;
                    // RECORD HOOK: a thing taken off the building site
                    sim.record.theft();
                    self.seen.lifted = Some((px, pz));
                    // by day a workman near enough sees it go
                    let watched = open && sim.humans.iter().any(|h| !h.dead && h.rag.is_none() && sim.crowd.stay(h.id).is_some() && (h.x - px).hypot(h.z - pz) < SEEN_BY && !sim.world.los_blocked(h.x, h.z, px, pz));
                    if watched {
                        sim.crime(10.0, 1);
                        sim.fx.push(Fx::Sound { name: "heat", vol: 0.8 });
                    }
                }
                if !self.hinted {
                    self.hinted = true;
                    sim.fx.push(Fx::Toast("F PUTS IT DOWN, OR IN A MOTOR: THE SCRAPYARD WEIGHS IT IN".into()));
                }
            }
            Offer::Stow(car) => {
                if let Some(kind) = self.carried.take() {
                    self.aboard.push((car, kind));
                    sim.player.carry = false;
                    sim.fx.push(Fx::Sound { name: "door", vol: 0.8 });
                }
            }
            Offer::PutDown => self.put_down(sim, px + ph.sin() * 0.75, pz + ph.cos() * 0.75, ph),
            // (he tries it, and it does not move)
            Offer::Pallet => sim.fx.push(Fx::Sound { name: "thud", vol: 0.4 }),
        }
        true
    }

    /// What he carries put down at a point: a prop again.
    fn put_down(&mut self, sim: &mut Sim, x: f32, z: f32, yaw: f32) {
        let Some(kind) = self.carried.take() else { return };
        sim.player.carry = false;
        let (mut x, mut z) = (x, z);
        sim.world.collide_circle(&mut x, &mut z, kind.size().0);
        let id = self.prop_id();
        sim.props.push(Prop { id, kind, color: 0, x, y: footing::at(x, z, Asker::Walker, Hint::NONE).y, z, yaw, ..Default::default() });
        sim.fx.push(Fx::Sound { name: "thud", vol: 0.6 });
    }

    /// One step, after the simulation's: the things put on their spots, what he carries kept or
    /// dropped, the weigh-in, and the prompt for F over the simulation's own. `gate`: the site's
    /// gate.
    pub(super) fn tick(&mut self, sim: &mut Sim, gate: (f32, f32), dt: f32) {
        let (px, pz, ph) = (sim.player.x, sim.player.z, sim.player.heading);
        // the site's things on their spots, while its ground is made
        if (px - gate.0).hypot(pz - gate.1) < NEAR {
            let mut put = vec![];
            for (k, it) in self.items().iter_mut().enumerate() {
                if it.taken {
                    continue;
                }
                // (gone with its ground: put back when he comes again)
                if it.prop.is_some_and(|id| !sim.props.iter().any(|p| p.id == id)) {
                    it.prop = None;
                }
                if it.prop.is_none() && sim.world.cells.contains_key(&cell_of(it.spot.x, it.spot.z)) {
                    put.push(k);
                }
            }
            for k in put {
                let id = self.prop_id();
                let it = &mut self.items()[k];
                let s = it.spot;
                sim.props.push(Prop { id, kind: it.kind, color: 0, x: s.x, y: footing::at(s.x, s.z, Asker::Walker, Hint::NONE).y, z: s.z, yaw: s.h, ..Default::default() });
                it.prop = Some(id);
            }
        }
        // in his arms: his while he is on his feet (and nothing else has taken his arms)
        if self.carried.is_some() {
            if !sim.player.carry && on_foot(sim) {
                // (something else emptied his arms: the story's own setting down)
                self.carried = None;
            } else if !on_foot(sim) {
                self.put_down(sim, px + ph.cos() * 0.6, pz - ph.sin() * 0.6, ph);
            }
        }
        // what was aboard a vehicle that is gone or wrecked is lost
        self.aboard.retain(|(id, _)| sim.cars.iter().any(|c| c.id == *id && !c.wreck));
        self.weigh(sim, dt);
        // the prompt for F
        match self.offer(sim) {
            Some(Offer::Lift(_, PropKind::CableDrum)) => sim.prompt = "Pick up the cable drum",
            Some(Offer::Lift(..)) => sim.prompt = "Pick up the cylinder",
            Some(Offer::Stow(_)) => sim.prompt = "Put it in the motor",
            Some(Offer::PutDown) => sim.prompt = "Put it down",
            Some(Offer::Pallet) => sim.prompt = "Too heavy to lift",
            None => {}
        }
    }

    /// The weigh-in at the scrap man's gate: what he carries, or what is aboard the vehicle he
    /// has pulled up in, paid for once he has been there a moment with no police after him.
    fn weigh(&mut self, sim: &mut Sim, dt: f32) {
        let load: Vec<PropKind> = match sim.player_car() {
            Some(i) if sim.cars[i].driver == Driver::Player && sim.player.speed < 2.5 => {
                let id = sim.cars[i].id;
                self.aboard.iter().filter(|a| a.0 == id).map(|a| a.1).collect()
            }
            None if on_foot(sim) => self.carried.into_iter().collect(),
            _ => vec![],
        };
        let at = (!load.is_empty()).then(crate::jobs::weigh_in).flatten().is_some_and(|w| (w.0 - sim.player.x).hypot(w.1 - sim.player.z) < WEIGH_R);
        if !at || sim.heat.level > 0 {
            self.dwell = 0.0;
            return;
        }
        self.dwell += dt;
        if self.dwell < WEIGH_S {
            return;
        }
        self.dwell = 0.0;
        let pay: i64 = load.iter().map(|k| scrap_price(*k)).sum();
        match sim.player_car().map(|i| sim.cars[i].id) {
            Some(id) => self.aboard.retain(|a| a.0 != id),
            None => {
                self.carried = None;
                sim.player.carry = false;
            }
        }
        self.weighed += load.len() as u32;
        self.paid += pay;
        sim.player.cash += pay;
        sim.fx.push(Fx::Toast(format!("WEIGHED IN  +\u{a3}{}", pay)));
        sim.fx.push(Fx::Sound { name: "pickup", vol: 1.0 });
    }

    /// The harness's `site loot ...` and `site at loot|pallet|yard` (harness/docs/site.md).
    /// False when the words are not the loot's.
    pub(super) fn run(&mut self, sim: &mut Sim, args: &[&str]) -> bool {
        let n = |i: usize, d: f32| args.get(i).and_then(|a| a.parse::<f32>().ok()).unwrap_or(d);
        let stand = |sim: &mut Sim, x: f32, z: f32, h: f32, back: f32| {
            sim.stand(x - h.sin() * back, z - h.cos() * back, h);
            sim.cam.yaw = h;
        };
        match args {
            // `site at loot [k]`: him stood by thing `k` of the site's (0), within reach, facing it
            ["at", "loot", ..] => match self.items().get(n(2, 0.0) as usize).map(|it| it.spot) {
                Some(s) => stand(sim, s.x, s.z, s.h, 1.1),
                None => crate::js::error("site at loot: no such thing"),
            },
            // `site at pallet [k]`: by pallet `k` (0)
            ["at", "pallet", ..] => {
                self.items();
                match self.pallets.get(n(2, 0.0) as usize).copied() {
                    Some(p) => {
                        // (on the side of it the road is: its plot's front)
                        let h = spots::gate().map_or(0.0, |g| (p[0] - g[0]).atan2(p[1] - g[1]));
                        let (mut x, mut z) = (p[0] - h.sin() * 1.2, p[1] - h.cos() * 1.2);
                        sim.stand(x, z, h);
                        sim.world.collide_circle(&mut x, &mut z, 0.4);
                        stand(sim, x, z, (p[0] - x).atan2(p[1] - z), 0.0);
                    }
                    None => crate::js::error("site at pallet: no such pallet"),
                }
            }
            // `site at yard`: at the scrap man's gate, where things are weighed in
            ["at", "yard"] => match crate::jobs::weigh_in() {
                Some(w) => stand(sim, w.0, w.1, 0.0, 0.0),
                None => crate::js::error("site at yard: the map has no scrapyard"),
            },
            _ => return false,
        }
        true
    }

    /// The snapshot fields (harness/docs/site.md).
    pub(super) fn fields(&self, sim: &Sim) -> String {
        let (px, pz) = (sim.player.x, sim.player.z);
        let near = sim.props.iter().filter(|p| lootable(p.kind)).map(|p| (p.x - px).hypot(p.z - pz)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m });
        let mine = sim.player_car().map(|i| sim.cars[i].id);
        format!(
            ",\"loot_carried\":\"{}\",\"loot_near\":{:.1},\"loot_left\":{},\"loot_aboard\":{},\"loot_nicked\":{},\"loot_weighed\":{},\"loot_paid\":{}",
            self.carried.map_or("", word),
            near,
            self.items.as_ref().map_or(0, |v| v.iter().filter(|it| !it.taken).count()),
            self.aboard.iter().filter(|a| mine.is_none() || Some(a.0) == mine).count(),
            self.nicked,
            self.weighed,
            self.paid,
        )
    }
}
