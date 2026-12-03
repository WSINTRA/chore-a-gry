//! Skin and Bone Mallone's organisation (docs/STORY.md, section 6 item 6): his ground (Beckfoot,
//! the docks, two estates), lookouts on its corners who phone ahead, a threat level of its own
//! (nothing to do with police heat) that brings his lads on foot and his motors, which follow on
//! the road graph and box a driver in rather than ram him; named lieutenants; and his
//! respectable fronts as places. They back off when the player leaves their ground or the
//! police arrive. Hooks in `sim.rs` are marked `GANG HOOK`.
//!
//! The lieutenants' names are placeholders: docs/STORY.md leaves them to the author (open
//! question 3).
use crate::footing::{self, Asker, Hint};
use crate::boxing::{Fighter, Style};
use crate::sim::crowd::{Act, Spot, Stay};
use crate::roads::P;
use crate::sim::{Ai, Car, CarKind, Driver, Event, Fx, GangCue, HKind, Human, Kept, Known, Look, Mine, Phase, Reply, Sim, Step, CAR_COLORS};
use crate::world::*;
use std::f32::consts::PI;
use std::fmt::Write as _;
use crate::grid::cell_of;
use crate::math::{hash, wrap_angle};

/// A piece of the town that is Mallone's.
pub(crate) struct Turf {
    pub(crate) key: &'static str,
    pub(crate) name: &'static str,
    /// The lieutenant who runs it, how he fights and what he looks like.
    pub(crate) boss: &'static str,
    pub(crate) style: Style,
    pub(crate) look: Look,
    pub(crate) polys: Vec<Vec<P>>,
    pub(crate) bb: (f32, f32, f32, f32),
    /// Corners a lookout stands on: where, and the heading he faces.
    pub(crate) corners: Vec<(f32, f32, f32)>,
}

impl Turf {
    pub fn contains(&self, x: f32, z: f32) -> bool {
        x >= self.bb.0 && x <= self.bb.2 && z >= self.bb.1 && z <= self.bb.3 && self.polys.iter().any(|p| crate::roads::poly_contains(p, [x, z]))
    }
    pub fn centre(&self) -> (f32, f32) {
        self.corners.first().map_or(((self.bb.0 + self.bb.2) * 0.5, (self.bb.1 + self.bb.3) * 0.5), |c| (c.0, c.1))
    }
}

/// One of Mallone's respectable businesses.
pub struct Front {
    pub(crate) key: &'static str,
    pub(crate) name: &'static str,
    /// What its board says under the name.
    pub(crate) line: &'static str,
    /// The pavement in front of it, and the way its board faces (a unit vector, towards the road).
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) face: P,
    pub(crate) turf: usize,
}

const DEFS: [(&str, &str, &str, Style, Look, &[&str]); 4] = [
    ("beckfoot", "Beckfoot", "Nev Raistrick", Style::Boxer, Look::town(3, 1), &["Beckfoot Works"]),
    ("docks", "The Docks", "Col Hebden", Style::BigLad, Look::town(7, 4), &["The Staithe", "Fish Quay"]),
    ("howe", "Howe Bank", "Daz Peart", Style::Brawler, Look::town(8, 2), &["Howe Bank Estate"]),
    ("carr", "Carr Lane", "Stu Lowther", Style::Brawler, Look::town(1, 3), &["Carr Lane Estate"]),
];

/// Mallone's ground, from the road network's districts and areas of those names.
pub(crate) fn turfs() -> &'static Vec<Turf> {
    static T: std::sync::OnceLock<Vec<Turf>> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let n = crate::roads::net();
        DEFS.iter()
            .map(|&(key, name, boss, style, look, parts)| {
                let mut polys: Vec<Vec<P>> = vec![];
                for d in n.layout.districts.iter().filter(|d| parts.contains(&d.name.as_str())) {
                    polys.push(d.poly.clone());
                }
                for a in n.layout.areas.iter().filter(|a| parts.contains(&a.name.as_str())) {
                    polys.push(a.poly.clone());
                }
                let all: Vec<P> = polys.iter().flatten().copied().collect();
                let bb = if all.is_empty() { (0.0, 0.0, 0.0, 0.0) } else { crate::roads::bbox(&all) };
                let mut t = Turf { key, name, boss, style, look, polys, bb, corners: vec![] };
                // lookouts: on the pavement at some of the junctions inside it, looking at the junction
                let mut nodes = n.nodes_in(bb.0, bb.1, bb.2, bb.3);
                nodes.sort();
                // every third junction first; then any, if that left the ground with fewer than three
                for pass in 0..2 {
                for &k in &nodes {
                    let nd = &n.nodes[k as usize];
                    if nd.out.len() < 3 - pass || !t.contains(nd.x, nd.z) || (pass == 0 && hash(n.nkey(k), 3, 911) % 3 != 0) {
                        continue;
                    }
                    let Some(&(e, at_b)) = nd.out.iter().find(|o| n.edges[o.0 as usize].class.pavement() > 0.0 || pass == 1) else { continue };
                    let ed = &n.edges[e as usize];
                    if ed.len - ed.ta - ed.tb < if pass == 0 { 8.0 } else { 5.5 } {
                        continue;
                    }
                    let s = if at_b { ed.len - ed.tb - 2.5 } else { ed.ta + 2.5 };
                    let p = n.pave(crate::roads::spots::Spot { e, s, side: if hash(n.nkey(k), 4, 911) % 2 == 0 { 1.0 } else { -1.0 } });
                    if t.corners.iter().any(|c| (c.0 - p[0]).hypot(c.1 - p[1]) < 60.0) {
                        continue;
                    }
                    t.corners.push((p[0], p[1], (nd.x - p[0]).atan2(nd.z - p[1])));
                    if t.corners.len() >= 12 {
                        break;
                    }
                }
                if t.corners.len() >= 3 {
                    break;
                }
                }
                // ground with no junctions of its own (a quay): the pavements nearest its corners
                if t.corners.is_empty() {
                    for p in t.polys.clone().iter().flatten() {
                        let Some(sp) = n.spot_near(*p, 90.0) else { continue };
                        let q = n.pave(sp);
                        if t.corners.iter().any(|c| (c.0 - q[0]).hypot(c.1 - q[1]) < 50.0) {
                            continue;
                        }
                        let road = n.out(sp, 0.0);
                        t.corners.push((q[0], q[1], (road[0] - q[0]).atan2(road[1] - q[1])));
                    }
                }
                t
            })
            .collect()
    })
}

/// His fronts: the skip hire yard and the boxing club, on roads of Beckfoot.
pub fn fronts() -> &'static Vec<Front> {
    static F: std::sync::OnceLock<Vec<Front>> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        let n = crate::roads::net();
        let mut v = vec![];
        for (key, name, line, at) in [("skip", "MALLONE SKIP HIRE", "SKIPS  SCRAP  CLEARANCES", [-380.0f32, -1070.0f32]), ("club", "BECKFOOT BOXING CLUB", "BOYS AND MEN  PROP S MALLONE", [-610.0, -1095.0])] {
            // the nearest stretch of a works road with room to stand a board beside it
            let hit = n.nearest_where(at[0], at[1], 400.0, |_, e| e.class.traffic() && e.class.pavement() > 0.0 && e.len - e.ta - e.tb > 30.0 && e.class != crate::roads::Class::Dual);
            let Some(hit) = hit else { continue };
            let ed = &n.edges[hit.edge as usize];
            let sp = crate::roads::spots::Spot { e: hit.edge, s: hit.s.clamp(ed.ta + 8.0, ed.len - ed.tb - 8.0), side: if hit.off >= 0.0 { 1.0 } else { -1.0 } };
            let p = n.pave(sp);
            let road = n.out(sp, 0.0);
            let face = crate::roads::unit(crate::roads::sub(road, p));
            let turf = turfs().iter().position(|t| t.contains(p[0], p[1])).unwrap_or(0);
            v.push(Front { key, name, line, x: p[0], z: p[1], face, turf });
        }
        v
    })
}

struct Lookout {
    turf: usize,
    corner: usize,
    /// The lad: Mallone's own.
    man: Mine<Human>,
    /// How far through his call he is, seconds; and how long before he may make another.
    call: f32,
    cd: f32,
    los_t: f32,
    sees: bool,
}

/// The organisation's state (`of`): this file's own, kept with the world (`sim::Parts`).
pub struct Gang {
    /// 0..5: how much of Mallone's attention the player has. Its whole part is the level.
    pub(crate) threat: f32,
    /// Turfs the player knows are his (bit per turf): shown on the map.
    pub(crate) known: u8,
    pub(crate) on_turf: Option<usize>,
    /// Seconds since he was last on Mallone's ground, and since a lookout last had sight of him.
    pub(crate) off_t: f32,
    pub(crate) unseen: f32,
    lookouts: Vec<Lookout>,
    corner_cd: std::collections::HashMap<(usize, usize), f32>,
    /// A lookout has him in sight and is on the phone.
    pub(crate) seen: bool,
    spawn_t: f32,
    /// Lads sent and beaten since the threat last rose from nothing.
    sent: u32,
    beaten: u32,
    cool: f32,
    /// They are letting him go (off their ground, or the police are here).
    pub(crate) backing: bool,
    back_said: bool,
    /// A story scene's chase: this many of his motors come whatever ground it is.
    pub(crate) forced: Option<u32>,
    /// Seconds the player's vehicle has been boxed in at a standstill.
    boxed: f32,
    /// Lieutenants put on the floor: seconds until each is about again.
    pub(crate) boss_down: [f32; 4],
    pub(crate) calls: u32,
    pub(crate) last: String,
    /// The map needs telling again what is known.
    pub(crate) dirty: bool,
    /// Seconds his motors have all been well off without getting nearer (lost in the streets).
    lost_t: f32,
    /// Mallone's motors, by car id (`motor`): asked by car, never walked. Each his own, with
    /// what it is doing.
    motors: std::collections::BTreeMap<u32, (Mine<Car>, u8)>,
    /// His lookouts' phones, by human id (`signal`: 1 on the phone, ringing ahead).
    signals: std::collections::BTreeMap<u32, u8>,
    /// STEALTH HOOK: somebody else's men hold him and watch for him themselves (the
    /// warehouse's guards), with their alarm up or not (`watched_elsewhere`).
    elsewhere: Option<bool>,
}

impl Default for Gang {
    fn default() -> Self {
        Gang {
            threat: 0.0, known: 0, on_turf: None, off_t: 99.0, unseen: 99.0, lookouts: vec![],
            corner_cd: Default::default(), seen: false, spawn_t: 0.0, sent: 0, beaten: 0, cool: 0.0, backing: false,
            back_said: false, forced: None, boxed: 0.0, boss_down: [0.0; 4], calls: 0, last: String::new(),
            dirty: true, lost_t: 0.0, motors: Default::default(), signals: Default::default(), elsewhere: None
        }
    }
}

impl Gang {
    /// Whether car `id` is one of Mallone's motors: 1 after the player, 2 called off (ordinary
    /// traffic again), 0 not his.
    pub(crate) fn motor(&self, id: u32) -> u8 {
        self.motors.get(&id).map_or(0, |m| m.1)
    }

    /// One of his motors (already his) is after the player (1) or called off (2).
    fn set_motor(&mut self, id: u32, m: u8) {
        if let Some(e) = self.motors.get_mut(&id) {
            e.1 = m;
        }
    }

    /// Person `id` on the phone (1), a lookout ringing ahead, or not (0).
    pub(crate) fn signal(&self, id: u32) -> u8 {
        self.signals.get(&id).copied().unwrap_or(0)
    }

    pub(crate) fn set_signal(&mut self, id: u32, s: u8) {
        self.signals.insert(id, s);
    }

    /// Raises the threat to at least `level` (from nothing, his lads are counted afresh), and
    /// learns `turf` is his. Says whether that ground is newly known.
    fn alert(&mut self, level: f32, turf: Option<usize>) -> bool {
        if self.threat < 1.0 && level >= 1.0 {
            self.sent = 0;
            self.beaten = 0;
            self.cool = 0.0;
        }
        self.threat = self.threat.max(level).min(5.0);
        self.back_said = false;
        if let Some(t) = turf {
            if self.known & (1 << t) == 0 {
                self.known |= 1 << t;
                self.dirty = true;
                return true;
            }
        }
        false
    }

    /// A story scene's chase: `cars` of his motors, until called off.
    fn chase(&mut self, cars: u32) {
        self.forced = Some(cars.clamp(1, 3));
        self.alert(2.0, None);
        self.backing = false;
        self.spawn_t = 0.0;
    }

    /// The chase called off and the threat gone (his men are then told to back off).
    fn call_off(&mut self) {
        self.forced = None;
        self.threat = 0.0;
    }

    /// Says, once, that his lot have backed off. Whether it is to be said now.
    fn say_backed_off(&mut self) -> bool {
        if self.back_said {
            return false;
        }
        self.back_said = true;
        self.last = "backed-off".into();
        true
    }

    /// The boss of turf `t` put down: he is off his ground for a while.
    fn boss_beaten(&mut self, t: usize) {
        self.boss_down[t] = 600.0;
        self.last = format!("boss:{}", turfs()[t].key);
    }

    /// Every one of the lads sent dealt with: that is the end of it, for a while.
    fn seen_off(&mut self) {
        self.threat = (self.threat - 2.0).max(0.0);
        self.cool = 40.0;
        self.last = "seen-off".into();
    }

    /// The clocks run: which turf he is on (`on`), how long off it, unseen, cooling off, and
    /// the bosses who are down.
    fn clocks(&mut self, on: Option<usize>, dt: f32) {
        self.on_turf = on;
        self.off_t = if on.is_some() { 0.0 } else { self.off_t + dt };
        self.unseen += dt;
        self.cool = (self.cool - dt).max(0.0);
        for b in self.boss_down.iter_mut() {
            *b = (*b - dt).max(0.0);
        }
    }

    /// He is held at the warehouse: the guards watch for him, and unless they have raised the
    /// alarm the threat is nothing.
    fn held(&mut self, alarm: bool) {
        self.lookouts.clear();
        // (nobody is left on the phone)
        self.signals.clear();
        if !alarm {
            self.threat = 0.0;
        }
    }

    /// The threat wears off: quickly off his ground, slowly on it when nobody has eyes on him.
    fn wear_off(&mut self, on: Option<usize>, dt: f32) {
        if self.forced.is_none() {
            let fall = if on.is_none() { 1.0 / 12.0 } else if self.unseen > 30.0 { 1.0 / 45.0 } else { 0.0 };
            self.threat = (self.threat - fall * dt).max(0.0);
        }
    }

    /// Whether it is time to send somebody (every 1.6 s).
    fn send_due(&mut self, dt: f32) -> bool {
        self.spawn_t -= dt;
        if self.spawn_t <= 0.0 {
            self.spawn_t = 1.6;
            return true;
        }
        false
    }

    /// His motors all well off and getting no nearer (`lost`) or not: whether it is time to call
    /// one back (after 12 s lost; a story's chase, which lasts a short drive, after 4 s).
    fn lost(&mut self, lost: bool, dt: f32) -> bool {
        if !lost {
            self.lost_t = 0.0;
            return false;
        }
        self.lost_t += dt;
        if self.lost_t > if self.forced.is_some() { 4.0 } else { 12.0 } {
            self.lost_t = 0.0;
            return true;
        }
        false
    }

    /// A lookout's call got through from turf `t`.
    fn rang(&mut self, t: usize) {
        self.calls += 1;
        self.last = format!("call:{}", turfs()[t].key);
    }

    /// Boxed in at a standstill (`stuck`) or not, by his motors: how long, so far.
    fn boxing_in(&mut self, stuck: bool, dt: f32) -> f32 {
        if stuck {
            self.boxed += dt;
        } else {
            self.boxed = (self.boxed - dt).max(0.0);
        }
        self.boxed
    }

    /// They have had him out of the seat.
    fn dragged_out(&mut self) {
        self.boxed = 0.0;
        self.last = "dragged-out".into();
    }

    pub fn level(&self) -> u8 {
        self.threat.floor().clamp(0.0, 5.0) as u8
    }
}

/// What a scene asks of Mallone's lot (`sim::GangCue`: the simulation hands it on,
/// `app::systems`).
pub(crate) fn cue(s: &mut Sim, c: GangCue) -> Reply {
    match c {
        GangCue::Chase(cars) => chase(s, cars),
        GangCue::CallOff => call_off(s),
        GangCue::Disband => {
            let gone: Vec<u32> = s.cars().iter().filter(|c| of(s).motor(c.id) != 0 && c.driver != Driver::Player).map(|c| c.id).collect();
            s.clear_cars(&gone);
            let lads: Vec<u32> = s.people().iter().filter(|h| !h.actor && crate::fight::of(s).fighter(h.id).is_some_and(|f| f.gang)).map(|h| h.id).collect();
            for id in &lads {
                crate::fight::mine(s).set_fighter(*id, None);
            }
            s.clear_people(&lads);
        }
    }
    Reply::Done
}

/// STEALTH HOOK: he is held by somebody else's men (the warehouse's guards), who watch for
/// him themselves, with their alarm up or not; or (`None`) is not.
pub(crate) fn watched_elsewhere(s: &mut Sim, alarm: Option<bool>) {
    mine(s).elsewhere = alarm;
}

/// GANG's system in the step (`app::systems::STEPS`): Mallone's lookouts and lads.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| with(s, |g, s| g.update(s, dt)))];

/// To read (nothing has happened yet: as a game starts).
pub(crate) fn of(s: &dyn Known) -> &Gang {
    static EMPTY: std::sync::OnceLock<Gang> = std::sync::OnceLock::new();
    s.parts().get::<Gang>().unwrap_or_else(|| EMPTY.get_or_init(Gang::default))
}

/// To write: this file's and its tests'.
fn mine(s: &mut Sim) -> &mut Gang {
    s.parts.own()
}

/// Taken out for as long as `f` works on it beside the simulation, and put back.
fn with<R>(s: &mut Sim, f: impl FnOnce(&mut Gang, &mut Sim) -> R) -> R {
    let mut g = s.parts.lend::<Gang>();
    let r = f(&mut g, s);
    s.parts.back(g);
    r
}

/// Raises the threat to at least a level (a lookout's call, the warehouse's alarm, the
/// harness).
pub(crate) fn alert(s: &mut Sim, level: f32, turf: Option<usize>) {
    with(s, |g, s| g.raise(s, level, turf));
}

/// A story scene's chase: `cars` of his motors come for the player wherever he is, until
/// `call_off`.
pub(crate) fn chase(s: &mut Sim, cars: u32) {
    mine(s).chase(cars);
}

/// They are called off: his motors are motors on the road again, his lads walk away.
pub(crate) fn call_off(s: &mut Sim) {
    with(s, |g, s| g.stand_off(s));
}

/// GANG HOOK (`Systems::hunt`, asked by `car_ai`): whether the vehicle with this id is one of
/// his motors after the player, and from how near, in sight, it boxes him in (in a story's
/// chase from further off: it is to be seen on his tail, not round the block).
pub(crate) fn hunt(s: &Sim, id: u32) -> Option<f32> {
    let g = of(s);
    (g.motor(id) == 1).then(|| if g.forced.is_some() { 75.0 } else { 48.0 })
}

impl Gang {
    fn lads(&self, sim: &Sim) -> usize {
        sim.people().iter().filter(|h| !h.dead && h.rag.is_none() && crate::fight::of(sim).fighter(h.id).is_some_and(|f| f.gang && f.hostile && !f.out && !f.leave)).count()
    }

    fn motors_out(&self, sim: &Sim) -> Vec<usize> {
        (0..sim.cars().len()).filter(|i| self.motor(sim.cars()[*i].id) == 1 && !sim.cars()[*i].wreck).collect()
    }

    /// Raises the threat to at least a level (`alert`).
    fn raise(&mut self, sim: &mut Sim, level: f32, turf: Option<usize>) {
        if self.alert(level, turf) {
            sim.progress.stale();
        }
    }

    /// They are called off (`call_off`).
    fn stand_off(&mut self, sim: &mut Sim) {
        self.call_off();
        self.back_off(sim, "");
    }

    fn back_off(&mut self, sim: &mut Sim, why: &str) {
        self.backing = true;
        let out: Vec<Mine<Car>> = self.motors.values().filter(|m| m.1 == 1).map(|m| m.0).collect();
        for m in out {
            let Some(c) = sim.mine(m) else { continue };
            // back to being a motor on the road: it drives off and is tidied away
            self.set_motor(m.id(), 2);
            if let Some(ai) = c.ai.as_mut() {
                ai.chase = false;
                ai.direct = false;
                ai.ignore = 2.0;
            }
        }
        crate::fight::with(sim, |b, s| {
            for h in s.people() {
                if let Some(f) = b.fighter_mut(h.id).filter(|f| f.gang && f.hostile && !f.bout) {
                    f.leave = true;
                }
            }
        });
        if !why.is_empty() && self.say_backed_off() {
            sim.show(Fx::Toast(why.to_string()));
        }
    }

    /// GANG HOOK (`Event::ManDown`, told by `fight::knock_down`): one of his has been put on
    /// the floor for good.
    fn lad_beaten(&mut self, sim: &mut Sim, i: usize) {
        self.beaten += 1;
        let name = crate::fight::of(sim).fighter(sim.people()[i].id).map_or("", |f| f.name);
        if let Some(t) = turfs().iter().position(|t| !name.is_empty() && t.boss == name) {
            self.boss_beaten(t);
            sim.progress.rep += 2;
            sim.progress.stale();
            sim.show(Fx::Toast(format!("{} WON'T FORGET THAT. NOR WILL {}", name.to_uppercase(), turfs()[t].name.to_uppercase())));
        }
        // every one of them dealt with: that is the end of it, for a while
        if self.beaten >= self.sent && self.sent > 0 && self.lads(sim) == 0 && self.forced.is_none() {
            self.seen_off();
            sim.show(Fx::Toast("THAT'S HIS LADS SEEN OFF. FOR NOW".into()));
        }
    }

    /// GANG HOOK (`step`): where the player is on Mallone's map, the lookouts and their calls,
    /// the threat rising and wearing off, who is sent, and when they let him go.
    pub(crate) fn update(&mut self, sim: &mut Sim, dt: f32) {
        let (px, pz) = (sim.him().x, sim.him().z);
        let on = turfs().iter().position(|t| t.contains(px, pz));
        self.clocks(on, dt);
        // STEALTH HOOK: while he is held at the warehouse it is the guards who watch for him, and
        // the threat is theirs to raise (`stealth.rs`, the alarm)
        if let Some(alarm) = self.elsewhere {
            self.held(alarm);
        } else if sim.asked.stand_down && self.forced.is_none() {
            // STORY HOOK: a scene's beats (a walk onto his ground for the exchange): no lookout
            // rings ahead and nobody is sent; a scene brings his men in itself (`chase`, its cast)
            self.held(false);
        } else {
            self.look_out(sim, dt);
        }

        // the threat wears off: quickly off his ground, slowly on it when nobody has eyes on him
        self.wear_off(on, dt);
        let lvl = self.level() as usize;

        // letting him go: off their ground a few seconds, or the police have come
        let law = sim.heat.level > 0 && (sim.cars().iter().any(|c| c.kind.is_cop() && c.driver == Driver::Ai && (c.x - px).hypot(c.z - pz) < 70.0) || sim.people().iter().any(|h| h.kind != HKind::Ped && !h.dead && (h.x - px).hypot(h.z - pz) < 50.0));
        let away = on.is_none() && self.off_t > 5.0 && self.forced.is_none();
        let about = self.lads(sim) > 0 || !self.motors_out(sim).is_empty();
        if (away || law) && (about || !self.backing) {
            let why = if !about { "" } else if law { "THE POLICE: MALLONE'S LOT MELT AWAY. NOBODY STOPS THEM" } else { "OFF HIS GROUND. THEY LET YOU GO, THIS TIME" };
            self.back_off(sim, why);
        } else if !(away || law) {
            self.backing = false;
        }
        if self.backing || lvl == 0 || sim.him().dead || self.cool > 0.0 {
            self.boxed = 0.0;
            return;
        }

        // who is sent: lads on foot first, then his motors
        let want_lads = [0, 2, 2, 3, 4, 4][lvl];
        let want_cars = self.forced.map_or([0, 0, 1, 2, 3, 3][lvl], |c| c as usize);
        if self.send_due(dt) {
            let cars = self.motors_out(sim);
            if cars.len() < want_cars {
                self.send_car(sim, cars.len());
            } else if self.forced.is_none() && self.lads(sim) < want_lads && (self.sent as usize) < want_lads + 2 && sim.him().car.is_none() {
                self.send_lad(sim, on, lvl);
            }
        }
        // a motor that has lost its way in the estates is called back and another sent (in a
        // story's chase, one left behind out of the picture: a fresh one comes up behind him, so
        // that they are on his tail for the short drive the chase lasts, not circling a block)
        let cars = self.motors_out(sim);
        let forced = self.forced.is_some();
        let far = cars.iter().map(|i| (*i, (sim.cars()[*i].x - px).hypot(sim.cars()[*i].z - pz))).filter(|f| !forced || !sim.in_sight(sim.cars()[f.0].x, sim.cars()[f.0].z, 3.0)).max_by(|a, b| a.1.total_cmp(&b.1));
        let lost = if forced { far.is_some_and(|f| f.1 > 60.0) } else { far.is_some_and(|f| f.1 > 70.0) && cars.iter().all(|i| (sim.cars()[*i].x - px).hypot(sim.cars()[*i].z - pz) > 50.0) };
        if self.lost(lost, dt) {
            if let Some((i, _)) = far {
                let id = sim.cars()[i].id;
                if let Some(m) = self.motors.get(&id) {
                    sim.send_off(m.0);
                }
                self.set_motor(id, 2);
            }
        }
        self.box_him(sim, dt);
    }

    /// Lookouts: a lad on some of the corners of Mallone's ground near the player. One who has
    /// sight of him gets his phone out, and if he finishes the call the threat goes up a level
    /// and the ground is known for what it is. Out of his sight, or with him on the floor, the
    /// call is not made.
    fn look_out(&mut self, sim: &mut Sim, dt: f32) {
        let (px, pz) = (sim.him().x, sim.him().z);
        for v in self.corner_cd.values_mut() {
            *v -= dt;
        }
        // those who have gone (tidied away with their block)
        self.lookouts.retain(|l| sim.person(l.man.id()).is_some());
        // put them on the corners that have come near
        for (ti, t) in turfs().iter().enumerate() {
            if self.boss_down[ti] > 0.0 || px < t.bb.0 - 130.0 || px > t.bb.2 + 130.0 || pz < t.bb.1 - 130.0 || pz > t.bb.3 + 130.0 {
                continue;
            }
            for (ci, c) in t.corners.iter().enumerate() {
                let d = (c.0 - px).hypot(c.1 - pz);
                if d > 120.0 || d < 30.0 || self.lookouts.len() >= 5 || self.lookouts.iter().any(|l| l.turf == ti && l.corner == ci) || self.corner_cd.get(&(ti, ci)).is_some_and(|v| *v > 0.0) || !sim.world.cells.contains_key(&cell_of(c.0, c.1)) {
                    continue;
                }
                let man = sim.bring_person(HKind::Ped, c.0, c.1);
                if let Some(h) = sim.mine(man) {
                    h.look = if hash(ti as i32, ci as i32, 912) % 2 == 0 { Look::town(8, 0) } else { Look::town(0, 2) }.taller(ci as u32 % 3);
                    h.heading = c.2;
                    h.y = footing::at(c.0, c.1, Asker::Walker, Hint::NONE).y;
                }
                sim.crowd.set_stay(man.id(), Some(Stay { cell: cell_of(c.0, c.1), idx: u16::MAX - 1, spot: Spot { x: c.0, z: c.1, face: c.2, act: Act::Lean, r: 1.0, when: 15, kit: crate::sim::crowd::Kit::Plain }, to: (c.0, c.1), t: 2.0, dodge: 0.0, dodge_dir: (0.0, 0.0) }));
                self.lookouts.push(Lookout { turf: ti, corner: ci, man, call: 0.0, cd: 0.0, los_t: 0.0, sees: false });
                self.corner_cd.insert((ti, ci), 90.0);
            }
        }
        let in_car = sim.him().car.is_some();
        let mut seen = false;
        let mut rang: Option<usize> = None;
        let mut louts = std::mem::take(&mut self.lookouts);
        for l in louts.iter_mut() {
            let Some(h) = sim.person(l.man.id()) else { continue };
            l.cd -= dt;
            let (hx, hz, fit) = {
                (h.x, h.z, !h.dead && h.rag.is_none() && h.panic <= 0.0 && crate::fight::of(sim).fighter(h.id).map_or(true, |f| !f.out && f.daze < 0.3))
            };
            let d = (hx - px).hypot(hz - pz);
            l.los_t -= dt;
            if l.los_t <= 0.0 {
                l.los_t = 0.3;
                l.sees = fit && d < if in_car { 24.0 } else { 38.0 } && !sim.world.los_blocked(hx, hz, px, pz);
            }
            let calling = l.sees && fit && l.cd <= 0.0 && !sim.him().dead;
            if calling {
                l.call += dt;
                seen = true;
                self.unseen = 0.0;
                if let Some(h) = sim.mine(l.man) {
                    h.heading = crate::math::lerp_angle(h.heading, (px - hx).atan2(pz - hz), (3.0 * dt).min(1.0));
                }
                if l.call > 2.6 {
                    l.call = 0.0;
                    l.cd = 40.0;
                    rang = Some(l.turf);
                }
            } else {
                l.call = (l.call - dt * 0.7).max(0.0);
            }
            self.set_signal(l.man.id(), if calling || l.call > 0.3 { 1 } else { 0 });
        }
        self.lookouts = louts;
        self.seen = seen;
        if let Some(t) = rang {
            let new = self.known & (1 << t) == 0;
            let to = (self.threat.floor() + 1.0).min(5.0);
            self.raise(sim, to, Some(t));
            self.rang(t);
            let tf = &turfs()[t];
            sim.show(Fx::Toast(if new { format!("{}: MALLONE'S GROUND. A LOOKOUT'S RUNG AHEAD", tf.name.to_uppercase()) } else { format!("A LOOKOUT'S RUNG AHEAD. {}'S LADS ARE COMING", tf.boss.to_uppercase()) }));
            sim.show(Fx::Sound { name: "heat", vol: 0.5 });
        }
    }

    /// A lad (at the higher levels the turf's lieutenant himself) comes round a corner.
    fn send_lad(&mut self, sim: &mut Sim, turf: Option<usize>, lvl: usize) {
        let (px, pz) = (sim.him().x, sim.him().z);
        let n = crate::roads::net();
        // a pavement 22 to 40 m off, out of sight if there is one
        let mut pick = None;
        for attempt in 0..12 {
            let a = sim.rngs.gang.range(0.0, 2.0 * PI);
            let r = sim.rngs.gang.range(22.0, 40.0);
            let Some(sp) = n.spot_near([px + a.sin() * r, pz + a.cos() * r], 40.0) else { continue };
            let p = n.pave(sp);
            let d = (p[0] - px).hypot(p[1] - pz);
            if d < 16.0 || d > 60.0 || !sim.world.cells.contains_key(&cell_of(p[0], p[1])) {
                continue;
            }
            if attempt < 8 && !sim.world.los_blocked(p[0], p[1], px, pz) {
                continue;
            }
            pick = Some(p);
            break;
        }
        let Some(p) = pick else { return };
        let boss = turf.filter(|t| lvl >= 3 && self.boss_down[*t] <= 0.0 && !sim.people().iter().any(|h| crate::fight::of(sim).fighter(h.id).is_some_and(|f| f.name == turfs()[*t].boss)));
        let style = match boss {
            Some(t) => turfs()[t].style,
            None => [Style::Brawler, Style::Brawler, Style::Boxer, Style::Coward, Style::BigLad][(self.sent as usize + sim.rngs.gang.idx(2)) % 5],
        };
        let i = crate::fight::with(sim, |b, s| b.spawn_fighter(s, style, p[0], p[1]));
        crate::fight::with(sim, |b, s| {
            // (the lad the fight stood there for him is Mallone's own)
            let id = s.people()[i].id;
            let f = b.fighter_mut(id).unwrap();
            f.gang = true;
            let Some(m) = s.take_on::<Human>(id) else { return };
            let Some(h) = s.mine(m) else { return };
            if let Some(t) = boss {
                f.name = turfs()[t].boss;
                h.look = turfs()[t].look;
            } else {
                h.look = Look::Town([8, 0, 18, 9, 30][(h.id % 5) as usize]);
            }
        });
        self.sent += 1;
    }

    /// One of his motors sets off from a junction a street or two away.
    fn send_car(&mut self, sim: &mut Sim, slot: usize) {
        let (px, pz) = (sim.him().x, sim.him().z);
        let n = crate::roads::net();
        let mut cand: Vec<u32> = vec![];
        // a story's chase starts close by, behind him; otherwise they come from further off
        let forced = self.forced.is_some();
        let (near0, far0) = if forced { (30.0, 120.0) } else { (70.0, 200.0) };
        // (and from further off too where the junctions are far apart and none is that close:
        // `beyond`, used only if `cand` comes up empty)
        let mut beyond: Vec<u32> = vec![];
        n.nodes_near(px, pz, 200.0, |k| {
            let nd = &n.nodes[k as usize];
            let d = (nd.x - px).hypot(nd.z - pz);
            if (near0..=200.0).contains(&d) && neighbors(k as i32, 0).1 > 0 && nd.out.iter().any(|o| n.edges[o.0 as usize].class.traffic()) {
                if d <= far0 { &mut cand } else { &mut beyond }.push(k);
            }
        });
        if cand.is_empty() {
            cand = beyond;
        }
        let mut pick = None;
        if forced {
            pick = self.chase_start(sim, &cand);
        }
        for attempt in 0..if pick.is_some() { 0 } else { 14 } {
            if cand.is_empty() {
                break;
            }
            let k = cand[sim.rngs.gang.idx(cand.len())];
            let (x, z) = node_pos(k as i32, 0);
            if sim.cars().iter().any(|c| !c.asleep && (c.x - x).abs() < 10.0 && (c.z - z).abs() < 10.0) || !sim.world.cells.contains_key(&cell_of(x, z)) {
                continue;
            }
            if attempt < 9 && !sim.world.los_blocked(x, z, px, pz) {
                continue;
            }
            pick = Some(k as i32);
            break;
        }
        let Some(i) = pick else { return };
        let mut ai = Ai { chase: true, fi: i, fj: 0, ti: i, tj: 0, ..Default::default() };
        let t = sim.pick_next(&ai, true);
        ai.ti = t.0;
        ai.tj = t.1;
        if ai.ti == ai.fi {
            return;
        }
        let n2 = sim.pick_next(&ai, true);
        ai.ni = n2.0;
        ai.nj = n2.1;
        // the white van first (two lads in a white van have been asking after him), then dark saloons
        let (kind, col) = [(CarKind::Van, CAR_COLORS[1]), (CarKind::Sedan, CAR_COLORS[8]), (CarKind::Jeep, CAR_COLORS[8])][slot % 3];
        let (p, hd) = crate::sim::graph::leave(ai.fi as u32, ai.ti as u32, 10.0);
        let motor = sim.bring_car(kind, p[0], p[1], hd, col);
        let id = motor.id();
        let c = sim.mine(motor).unwrap();
        c.driver = Driver::Ai;
        c.hb = false;
        c.pristine = false;
        c.officers = 2;
        c.vx = hd.sin() * 12.0;
        c.vz = hd.cos() * 12.0;
        c.ai = Some(ai);
        self.motors.insert(id, (motor, 1));
    }

    /// A story's chase: the junction a motor sets off from, of `cand`: the one most nearly
    /// behind him (the way he is going, or facing), with nothing parked on it, where the camera
    /// is not looking (it comes up after him, not out of thin air in front of him). None if no
    /// junction will do.
    fn chase_start(&self, sim: &Sim, cand: &[u32]) -> Option<i32> {
        let (px, pz) = (sim.him().x, sim.him().z);
        let (vx, vz) = (sim.him().vx, sim.him().vz);
        let sp = vx.hypot(vz);
        let h = sim.his_car().map_or(sim.him().heading, |c| c.h);
        let (fx, fz) = if sp > 2.0 { (vx / sp, vz / sp) } else { (h.sin(), h.cos()) };
        let mut best: Option<(f32, i32)> = None;
        for &k in cand {
            let (x, z) = node_pos(k as i32, 0);
            if sim.cars().iter().any(|c| !c.asleep && (c.x - x).abs() < 10.0 && (c.z - z).abs() < 10.0) || !sim.world.cells.contains_key(&cell_of(x, z)) || sim.in_sight(x, z, 3.0) {
                continue;
            }
            let d = (x - px).hypot(z - pz).max(0.1);
            // behind him first, then nearer
            let score = ((x - px) * fx + (z - pz) * fz) / d + d / 240.0;
            if best.is_none_or(|b| score < b.0) {
                best = Some((score, k as i32));
            }
        }
        best.map(|b| b.1)
    }

    /// GANG HOOK (`car_ai`): the lads get out of a motor that has pulled up. It stays where it
    /// stopped, in his way.
    pub(crate) fn deploy(&mut self, sim: &mut Sim, i: usize) {
        let Some(motor) = self.motors.get(&sim.cars()[i].id).map(|m| m.0) else { return };
        let (x, z, h, n) = {
            let Some(c) = sim.mine(motor) else { return };
            let r = (c.x, c.z, c.h, c.officers);
            c.officers = 0;
            c.throttle = 0.0;
            c.hb = true;
            r
        };
        let (lx, lz) = (h.cos(), -h.sin());
        for k in 0..n {
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            let style = [Style::Brawler, Style::Boxer, Style::BigLad][(self.sent as usize) % 3];
            let j = crate::fight::with(sim, |b, s| b.spawn_fighter(s, style, x + lx * 2.0 * side, z + lz * 2.0 * side));
            // (the lad the fight stood there for him is Mallone's own)
            let lad = sim.people()[j].id;
            if let Some(m) = sim.take_on::<Human>(lad) {
                if let Some(hm) = sim.mine(m) {
                    hm.look = Look::Town([8, 0, 18, 9, 30][(hm.id % 5) as usize]);
                }
            }
            crate::fight::mine(sim).fighter_mut(lad).unwrap().gang = true;
            self.sent += 1;
        }
        sim.snd("door", x, z, 0.8);
    }

    /// Boxed in at a standstill: after a moment the lads get out, and if he sits there they
    /// have him out of the seat. Then it is fists.
    fn box_him(&mut self, sim: &mut Sim, dt: f32) {
        // (in what counts as his: not a trap he rides along on, `Mount::drives`)
        let Some(pi) = sim.mount().drives().and_then(|id| sim.car_index(id)) else {
            self.boxed = 0.0;
            return;
        };
        let (px, pz) = (sim.cars()[pi].x, sim.cars()[pi].z);
        let near: Vec<usize> = self.motors_out(sim).into_iter().filter(|i| (sim.cars()[*i].x - px).hypot(sim.cars()[*i].z - pz) < 15.0).collect();
        let boxed = self.boxing_in(sim.cars()[pi].speed() < 2.0 && !near.is_empty(), dt);
        if boxed > 2.0 {
            for i in near {
                if sim.cars()[i].officers > 0 && sim.cars()[i].speed() < 3.0 {
                    self.deploy(sim, i);
                }
            }
        }
        if self.boxed > 5.0 && sim.people().iter().any(|h| h.rag.is_none() && crate::fight::of(sim).fighter(h.id).is_some_and(|f| f.gang && f.hostile && !f.out) && (h.x - px).hypot(h.z - pz) < 4.5) {
            self.dragged_out();
            sim.show(Fx::Toast("THEY HAVE YOU OUT OF THE SEAT".into()));
            sim.haul_him_out();
        }
    }

    // ------------------------------------------------------------------ the page, saves, the harness

    /// What the page shows of Mallone (its `fight` panel, `hw.panel`): the threat, whose ground this is, whether a
    /// lookout is on the phone, and (when it has changed) the turfs and fronts the player knows
    /// for the map. A JSON fragment (no braces).
    pub fn json(&mut self) -> String {
        let g = &*self;
        let mut o = String::new();
        let turf = g.on_turf.filter(|t| g.known & (1 << *t) != 0).map_or("", |t| turfs()[t].name);
        let _ = write!(o, "\"threat\":{},\"turf\":\"{}\",\"seen\":{},\"backing\":{}", g.level(), turf, g.seen, g.backing && g.threat >= 1.0);
        if g.dirty {
            o.push_str(",\"turfs\":[");
            let mut first = true;
            for (k, t) in turfs().iter().enumerate() {
                if g.known & (1 << k) == 0 {
                    continue;
                }
                for p in &t.polys {
                    let _ = write!(o, "{}[\"{}\",[", if first { "" } else { "," }, t.name);
                    first = false;
                    for (j, q) in p.iter().enumerate() {
                        let _ = write!(o, "{}{:.0},{:.0}", if j == 0 { "" } else { "," }, q[0], q[1]);
                    }
                    o.push_str("]]");
                }
            }
            o.push_str("],\"fronts\":[");
            let mut first = true;
            for f in fronts().iter().filter(|f| g.known & (1 << f.turf) != 0) {
                let _ = write!(o, "{}[{:.0},{:.0},\"{}\"]", if first { "" } else { "," }, f.x, f.z, f.name);
                first = false;
            }
            o.push(']');
            self.dirty = false;
        }
        o
    }

    pub fn snapshot(&self, sim: &Sim) -> String {
        let g = &self;
        let (px, pz) = (sim.him().x, sim.him().z);
        let cars = self.motors_out(sim);
        let near = cars.iter().map(|i| (sim.cars()[*i].x - px).hypot(sim.cars()[*i].z - pz)).fold(-1.0f32, |m, d| if m < 0.0 || d < m { d } else { m });
        let known: Vec<&str> = turfs().iter().enumerate().filter(|(k, _)| g.known & (1 << k) != 0).map(|(_, t)| t.key).collect();
        let front = fronts().iter().find(|f| (f.x - px).hypot(f.z - pz) < 30.0).map_or("", |f| f.name);
        format!(
            ",\"gang_threat\":{},\"gang_threat_f\":{:.2},\"gang_turf\":\"{}\",\"gang_known\":\"{}\",\"gang_cars\":{},\"gang_car_dist\":{:.0},\"gang_lads\":{},\"gang_lookouts\":{},\"gang_seen\":{},\"gang_backing\":{},\"gang_calls\":{},\"gang_last\":\"{}\",\"gang_front\":\"{}\"",
            g.level(),
            g.threat,
            g.on_turf.map_or("", |t| turfs()[t].key),
            known.join(","),
            cars.len(),
            near,
            self.lads(sim),
            g.lookouts.len(),
            g.seen,
            g.backing && g.threat > 0.0,
            g.calls,
            g.last,
            front
        )
    }

    /// Harness: `gang threat <n>`, `gang known all|<turf>`, `gang goto <turf>|skip|club`,
    /// `gang chase <cars>`, `gang off`, `gang lookout` (one in front of the player).
    pub fn command(&mut self, sim: &mut Sim, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        match a(0) {
            "threat" => {
                let v = a(1).parse::<f32>().unwrap_or(1.0).clamp(0.0, 5.0);
                if v < self.threat {
                    self.threat = v;
                } else {
                    let on = self.on_turf;
                    self.raise(sim, v, on);
                }
                self.cool = 0.0;
                self.spawn_t = 0.0;
            }
            "known" => {
                for (k, t) in turfs().iter().enumerate() {
                    if a(1) == "all" || a(1) == t.key {
                        self.known |= 1 << k;
                    }
                }
                self.dirty = true;
            }
            "chase" => self.chase(a(1).parse().unwrap_or(2)),
            // a lookout on the pavement 14 m in front of the player, looking at him
            "lookout" => {
                let (px, pz, h) = (sim.him().x, sim.him().z, sim.him().heading);
                let (x, z) = (px + h.sin() * 14.0, pz + h.cos() * 14.0);
                let turf = self.on_turf.unwrap_or(0);
                let man = sim.bring_person(HKind::Ped, x, z);
                let face = (px - x).atan2(pz - z);
                if let Some(hm) = sim.mine(man) {
                    hm.look = Look::town(8, 0);
                    hm.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                    hm.heading = face;
                }
                sim.crowd.set_stay(man.id(), Some(Stay { cell: cell_of(x, z), idx: u16::MAX - 1, spot: Spot { x, z, face, act: Act::Stand, r: 1.0, when: 15, kit: crate::sim::crowd::Kit::Plain }, to: (x, z), t: 2.0, dodge: 0.0, dodge_dir: (0.0, 0.0) }));
                self.lookouts.push(Lookout { turf, corner: usize::MAX, man, call: 0.0, cd: 0.0, los_t: 0.0, sees: false });
            }
            "off" => self.stand_off(sim),
            "goto" => {
                let spot = fronts().iter().find(|f| f.key == a(1)).map(|f| (f.x + f.face[0] * 7.5, f.z + f.face[1] * 7.5, (-f.face[0]).atan2(-f.face[1]))).or_else(|| turfs().iter().find(|t| t.key == a(1)).map(|t| (t.centre().0, t.centre().1, 0.0)));
                if let Some((x, z, h)) = spot {
                    if let Some(i) = sim.player_car() {
                        let c = &mut sim.rig().vehicles[i];
                        c.driver = Driver::None;
                        c.hb = true;
                    }
                    let p = sim.rig().him;
                    p.car = None;
                    p.rag = None;
                    p.board = None;
                    p.x = x;
                    p.z = z;
                    p.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                    p.heading = h;
                    sim.cam.yaw = h + PI;
                    sim.world.ensure(x, z, 10_000);
                    sim.absorb_fresh_cells();
                }
            }
            _ => {}
        }
    }

}

/// What a save keeps of Mallone's (`app::systems::KEPT`): the ground he knows.
pub(crate) const KEPT: Kept = Kept { key: "gk", save: |s| Some(of(s).known.to_string()), load: |s, v| mine(s).known = v.parse().unwrap_or(0) };

/// What the simulation says that is Mallone's to hear (`app::systems::HEARS`): a game
/// loaded, and what the page is told of him is told again; one of his motors pulled up by
/// the player, and the lads get out; one of his put on the floor for good; the player left
/// on the floor, and that is enough for now; somebody a scene takes back is off the phone.
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    match *ev {
        Event::Loaded => mine(s).dirty = true,
        Event::HuntOut(i) => with(s, |g, s| g.deploy(s, i)),
        Event::ManDown(i) => with(s, |g, s| g.lad_beaten(s, i)),
        Event::LeftOnFloor => {
            let g = mine(s);
            g.threat = (g.threat - 2.0).max(0.0);
        }
        Event::CastTaken(id) => mine(s).set_signal(id, 0),
        _ => {}
    }
}

/// A fighter of Mallone's for a story scene: the scene's man, made one of his.
pub fn mark_gang(f: &mut Fighter) {
    f.gang = true;
}

/// Mallone's organisation in the app shell (`feature::Feature`): the `gang` commands, the
/// `gang_*` snapshot fields, his threat, ground and fronts in the fight panel (its `fight` panel, `hw.panel`).
pub(crate) struct Mallone;

/// The snapshot fields of `Gang::snapshot` (harness/docs/gang.md).
const SNAPSHOT_KEYS: &[&str] = &["gang_threat", "gang_threat_f", "gang_turf", "gang_known", "gang_cars", "gang_car_dist", "gang_lads", "gang_lookouts", "gang_seen", "gang_backing", "gang_calls", "gang_last", "gang_front"];

impl crate::feature::Feature for Mallone {
    fn name(&self) -> &'static str {
        "gang"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["gang"]
    }

    fn command(&mut self, cx: &mut crate::feature::Cx, _line: &str, args: &[&str]) {
        with(cx.sim, |g, s| g.command(s, args));
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        of(sim).snapshot(sim)
    }

    fn hud(&mut self, cx: &mut crate::feature::Cx, page: &mut crate::feature::Page) {
        page.panel("fight").fields(&mine(cx.sim).json());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;

    fn at(s: &mut Sim, x: f32, z: f32) {
        s.rig().him.x = x;
        s.rig().him.z = z;
        s.rig().him.y = ground_y(x, z);
        s.world.ensure(x, z, 10_000);
        s.absorb_fresh_cells();
    }

    fn run(s: &mut Sim, secs: f32) {
        for _ in 0..(secs * 30.0) as u32 {
            s.step(&Input::default(), 1.0 / 30.0);
        }
    }

    #[test]
    fn mallones_ground_is_four_turfs_with_corners_and_two_fronts() {
        let t = turfs();
        assert_eq!(t.len(), 4);
        for q in t {
            assert!(!q.polys.is_empty(), "{} has ground", q.name);
            assert!(!q.corners.is_empty(), "{} has a corner for a lookout", q.name);
            assert!(!q.boss.is_empty());
        }
        assert!(t.iter().filter(|q| q.key == "howe" || q.key == "carr").count() == 2, "two estates");
        // home is not his
        assert!(!t.iter().any(|q| q.contains(-40.0, -40.0)), "The Green is nobody's turf");
        let f = fronts();
        assert_eq!(f.len(), 2, "the skip hire and the boxing club");
        assert!(f.iter().all(|f| t[f.turf].key == "beckfoot"), "both in Beckfoot");
    }

    #[test]
    fn threat_decays() {
        let mut s = Sim::new(3);
        // at home, off his ground: it wears off in well under a minute
        alert(&mut s, 3.0, None);
        assert_eq!(of(&s).level(), 3);
        run(&mut s, 50.0);
        assert_eq!(of(&s).level(), 0, "fifty seconds off his ground: {}", of(&s).threat);
        // on his ground with nobody watching it goes too, but slowly
        let c = turfs()[2].centre();
        at(&mut s, c.0, c.1);
        alert(&mut s, 2.0, Some(2));
        mine(&mut s).unseen = 100.0;
        mine(&mut s).cool = 1.0e6;
        let before = of(&s).threat;
        for _ in 0..(20 * 30) {
            s.step(&Input::default(), 1.0 / 30.0);
            mine(&mut s).unseen = 100.0;
            s.rig().people.clear();
        }
        assert!(of(&s).threat < before && of(&s).threat > before - 1.0, "twenty seconds on it, unseen: {} from {}", of(&s).threat, before);
    }

    #[test]
    fn the_gang_comes_on_its_ground_and_backs_off_outside_it() {
        let mut s = Sim::new(5);
        let t = &turfs()[2];
        let c = t.centre();
        at(&mut s, c.0 + 6.0, c.1);
        assert_eq!(of(&s).known, 0);
        alert(&mut s, 3.0, Some(2));
        assert!(of(&s).known & 4 != 0, "the ground is known once they have come for him on it");
        let mut lads = 0;
        for _ in 0..(25 * 30) {
            s.step(&Input::default(), 1.0 / 30.0);
            mine(&mut s).threat = of(&s).threat.max(3.0);
            crate::fight::mine(&mut s).me.daze = 0.0;
            // (nor a police car passing in the traffic and seeing the fight: that lets him go too,
            // and it is the ground this is about)
            (s.heat.points, s.heat.level) = (0.0, 0);
            lads = lads.max(of(&s).lads(&s));
        }
        assert!(lads >= 2, "lads come on foot: {lads}");
        assert!(!of(&s).backing);
        // he gets himself off their ground
        at(&mut s, -40.0, -40.0);
        mine(&mut s).threat = 3.0;
        run(&mut s, 8.0);
        assert!(of(&s).backing, "off his ground they let him go");
        assert_eq!(of(&s).lads(&s), 0, "the lads have turned back");
        assert!(of(&s).motors_out(&s).is_empty(), "and the motors are just motors again");
        assert!(!s.him().dead);
    }

    #[test]
    fn they_back_off_when_the_police_arrive() {
        let mut s = Sim::new(5);
        let c = turfs()[0].centre();
        at(&mut s, c.0 + 5.0, c.1);
        alert(&mut s, 2.0, Some(0));
        for _ in 0..(15 * 30) {
            s.step(&Input::default(), 1.0 / 30.0);
            mine(&mut s).threat = of(&s).threat.max(2.0);
            crate::fight::mine(&mut s).me.daze = 0.0;
        }
        assert!(of(&s).lads(&s) > 0);
        s.crime(0.0, 1);
        let (x, z) = (s.him().x, s.him().z);
        s.spawn_human(HKind::Cop, x + 12.0, z);
        run(&mut s, 2.0);
        assert!(of(&s).backing && of(&s).lads(&s) == 0, "the police are here: Mallone's lot melt away");
    }

    #[test]
    fn his_motors_follow_and_box_in_without_ramming() {
        let mut s = Sim::new(9);
        // the player in a car on Moor Road, driving steadily
        let n = crate::roads::net();
        let e = *n.named_edges("high street").first().expect("High Street");
        let ed = &n.edges[e as usize];
        let (p, hd) = n.lane(e, ed.len * 0.5, true);
        at(&mut s, p[0], p[1]);
        s.rig().vehicles.clear();
        // (nothing else on the road, and no traffic made only to be cleared away: what the town's
        // traffic draws from the dice is not this test's business)
        s.spawn_t = 1.0e9;
        let id = s.spawn_car(CarKind::Sedan, p[0], p[1], hd, 0);
        s.mount_nearest();
        let hp = s.cars().iter().find(|c| c.id == id).unwrap().hp;
        chase(&mut s, 2);
        let mut most = 0;
        let mut nearest = f32::MAX;
        // what the player's car lost while one of his was within a car's length of it
        let mut touched = 0.0f32;
        let mut inp = Input::default();
        inp.fwd = 0.45;
        for k in 0..(60 * 30) {
            // (he holds the road by steering for the lane ahead)
            if let Some(i) = s.player_car() {
                let c = &s.cars()[i];
                if let Some(hit) = n.nearest_where(c.x, c.z, 60.0, |_, e| e.class.traffic()) {
                    let ed = &n.edges[hit.edge as usize];
                    let fwd = { let d = ed.at(hit.s).1; d[0] * c.h.sin() + d[1] * c.h.cos() >= 0.0 };
                    let ahead = if fwd { (hit.s + 12.0).min(ed.len) } else { (hit.s - 12.0).max(0.0) };
                    let (q, _) = n.lane(hit.edge, ahead, fwd);
                    inp.strafe = -(wrap_angle((q[0] - c.x).atan2(q[1] - c.z) - c.h) * 2.0).clamp(-1.0, 1.0);
                }
                inp.fwd = if c.speed() < 11.0 { 0.6 } else { 0.0 };
            }
            let hp0 = s.cars().iter().find(|c| c.id == id).map_or(0.0, |c| c.hp);
            s.step(&inp, 1.0 / 30.0);
            // (nothing else on the road)
            let his: Vec<u32> = s.cars().iter().filter(|c| of(&s).motor(c.id) > 0).map(|c| c.id).collect();
            s.rig().vehicles.retain(|c| c.id == id || his.contains(&c.id));
            crate::fight::with(&mut s, |b, s| s.rig().people.retain(|h| b.fighter(h.id).is_some()));
            let cars = of(&s).motors_out(&s);
            let (hp1, me) = s.cars().iter().find(|c| c.id == id).map_or((0.0, (0.0, 0.0)), |c| (c.hp, (c.x, c.z)));
            if cars.iter().any(|i| (s.cars()[*i].x - me.0).hypot(s.cars()[*i].z - me.1) < 6.5) {
                touched += (hp0 - hp1).max(0.0);
            }
            most = most.max(cars.len());
            if k > 150 {
                for i in cars {
                    nearest = nearest.min((s.cars()[i].x - s.him().x).hypot(s.cars()[i].z - s.him().z));
                }
            }
        }
        assert!(most >= 2, "two of his motors came: {most}");
        assert!(nearest < 30.0, "and got up with him: the nearest was {nearest} m off");
        assert!(touched < hp * 0.2, "they do not ram: the player's car lost {touched} of {hp} with one of them alongside");
        // called off, they are ordinary traffic again
        call_off(&mut s);
        assert!(of(&s).motors_out(&s).is_empty());
    }

    #[test]
    fn a_chase_comes_where_no_junction_is_close_by() {
        let mut s = Sim::new(9);
        // sat in a car in the middle of Howe Bank, where no junction is 30 to 120 m off
        with(&mut s, |g, s| g.command(s, &["goto", "howe"]));
        run(&mut s, 2.0);
        let (px, pz, h) = (s.him().x, s.him().z, s.him().heading);
        s.spawn_car(CarKind::Sedan, px + h.sin() * 5.0, pz + h.cos() * 5.0, h + 1.2, 0);
        s.mount_nearest();
        run(&mut s, 1.0);
        assert!(s.him().car.is_some());
        let (px, pz) = (s.him().x, s.him().z);
        let n = crate::roads::net();
        let mut close = 0;
        n.nodes_near(px, pz, 120.0, |k| {
            let d = (n.nodes[k as usize].x - px).hypot(n.nodes[k as usize].z - pz);
            close += ((30.0..=120.0).contains(&d)) as u32;
        });
        assert_eq!(close, 0, "(a junction has come within 30 to 120 m: sit him somewhere else)");
        chase(&mut s, 2);
        let mut most = 0;
        let mut nearest = f32::MAX;
        for _ in 0..(30 * 70) {
            s.step(&Input::default(), 1.0 / 30.0);
            let cars = of(&s).motors_out(&s);
            most = most.max(cars.len());
            for i in cars {
                nearest = nearest.min((s.cars()[i].x - s.him().x).hypot(s.cars()[i].z - s.him().z));
            }
            if s.him().car.is_none() {
                break;
            }
        }
        assert!(most >= 2, "two of his motors came: {most}");
        assert!(nearest < 25.0, "and got up with him: the nearest was {nearest} m off");
        assert!(s.him().car.is_none(), "and the lads had him out of the seat");
    }
}
