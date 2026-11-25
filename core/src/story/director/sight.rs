//! Nothing of a scene pops in or out in front of the player. A scene that follows on from the
//! last one (he is where it left him, so the picture does not change) puts out only what he cannot
//! see; the rest waits until its mark is out of sight, and someone a stage needs before then walks
//! in from out of sight. What a finished scene leaves in view stays until it is not. A `put` of
//! someone in view is a walk, finished out of sight. A cut scene or a jump changes the picture
//! anyway, so everything waiting is put out then. (`Sim::in_sight`, animals.rs, says what may be
//! in the picture.)
use super::*;

/// Something of the scene still to be put out: its index in the scene's cast, props or vehicles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Waiting {
    Cast(usize),
    Prop(usize),
    Vehicle(usize),
}

/// What a finished scene left in view, to be cleared once out of sight.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Left {
    Human,
    Prop,
    Car,
}

/// Someone of the scene, or something he left: where it is now.
fn left_at(sim: &Sim, k: Left, id: u32) -> Option<(f32, f32)> {
    match k {
        Left::Human => sim.humans.iter().find(|h| h.id == id).map(|h| (h.x, h.z)),
        Left::Prop => sim.props.iter().find(|p| p.id == id).map(|p| (p.x, p.z)),
        Left::Car => sim.cars.iter().find(|c| c.id == id && (c.driver == Driver::None || c.held) && sim.player.car != Some(c.id)).map(|c| (c.x, c.z)),
    }
}

fn left_size(k: Left) -> f32 {
    match k {
        Left::Human => 1.0,
        Left::Prop => 1.5,
        Left::Car => 3.0,
    }
}

pub(super) fn clear(sim: &mut Sim, k: Left, id: u32) {
    match k {
        Left::Human => sim.humans.retain(|h| h.id != id),
        Left::Prop => sim.props.retain(|p| p.id != id),
        Left::Car => sim.cars.retain(|c| c.id != id || !(c.driver == Driver::None || c.held)),
    }
}

/// A spot near (`x`, `z`) the camera cannot see, for someone to walk in from.
fn out_of_sight(sim: &Sim, x: f32, z: f32) -> (f32, f32) {
    for r in [30.0f32, 45.0, 60.0, 90.0, 140.0] {
        for i in 0..16 {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            let (qx, qz) = (x + a.sin() * r, z + a.cos() * r);
            if !sim.in_sight(qx, qz, 1.0) {
                return (qx, qz);
            }
        }
    }
    (x, z)
}

/// Puts one of the scene's people out: on their mark, walking to it from `from`, or (`adopt`)
/// someone the last scene left standing about, who walks over to it.
pub(super) fn put_cast(run: &mut Run, sim: &mut Sim, k: usize, adopt: Option<u32>, from: Option<(f32, f32)>) {
    let sc = &story().scenes[run.sc];
    let p = &sc.cast[k];
    let Some(&(x, z, h)) = run.marks.get(&p.mark) else { return };
    let Some(kc) = story().cast(&p.cast) else { return };
    let hd = face_heading(run, sim, &p.face, (x, z), h);
    let i = match adopt.and_then(|id| sim.humans.iter().position(|q| q.id == id)) {
        Some(i) => i,
        None => {
            let (kind, look) = match kc.look {
                Look::Cop(l) => (HKind::Cop, l),
                Look::Ped(l) => (HKind::Ped, l),
                _ => (HKind::Ped, 0),
            };
            let (sx, sz) = from.unwrap_or((x, z));
            let i = sim.spawn_human(kind, sx, sz);
            let hm = &mut sim.humans[i];
            hm.look = look;
            hm.heading = if from.is_some() { (x - sx).atan2(z - sz) } else { hd };
            hm.y = ground_y(sx, sz);
            i
        }
    };
    let hm = &mut sim.humans[i];
    hm.actor = true;
    let there = (hm.x - x).hypot(hm.z - z) < 0.1;
    if there {
        hm.pose = p.pose.code();
        hm.gesture = gesture_code(&p.gesture);
    }
    // (a held gesture is already taken up when the scene opens)
    run.actors.push(Actor { pose: p.pose, gesture: gesture_code(&p.gesture), base: gesture_code(&p.gesture), gesture_t: 10.0, expr: expr_code(&p.expr), hands: [hand_code(&p.hand); 2], ..Actor::new(&p.cast, hm.id, (x, z), p.face.clone()) });
}

/// Puts one of the scene's props down on its mark.
pub(super) fn put_prop(run: &mut Run, sim: &mut Sim, k: usize) {
    let pr = &story().scenes[run.sc].props[k];
    let Some(&(x, z, h)) = run.marks.get(&pr.mark) else { return };
    use crate::world::PropKind as K;
    let kind = match pr.kind.as_str() {
        "bin" => K::Bin,
        "postbox" => K::Postbox,
        "cone" => K::Cone,
        "bench" => K::Bench,
        "trolley" => K::Trolley,
        "fridge" => K::Fridge,
        "washer" => K::Washer,
        "cooker" => K::Cooker,
        "stall" => K::Stall,
        _ => K::Bale,
    };
    let yaw = face_heading(run, sim, &pr.face, (x, z), h);
    let id = sim.id();
    sim.props.push(crate::sim::Prop { id, kind, color: 0, x, y: ground_y(x, z), z, yaw, ..Default::default() });
    run.props.push(id);
}

fn vehicle_kind(kind: &str) -> CarKind {
    use CarKind::*;
    match kind {
        "hatch" => Hatch,
        "mini" => Mini,
        "sedan" => Sedan,
        "sports" => Sports,
        "jeep" => Jeep,
        "van" => Van,
        "police" => Police,
        "swat" => Swat,
        "bus" => Bus,
        _ => Trap,
    }
}

/// The scene's vehicle is already there: he is sat on (or has just left) one of its kind on or
/// by its mark, brought there by the last scene (06's mare driven home to the very spot where 07
/// keeps her). That one is the scene's: nothing is put out beside it, and nothing is cleared.
pub(super) fn adopt_vehicle(run: &mut Run, sim: &mut Sim, k: usize) -> bool {
    let v = &story().scenes[run.sc].vehicles[k];
    let Some(&(x, z, _)) = run.marks.get(&v.mark) else { return false };
    let kind = vehicle_kind(&v.kind);
    let pc = sim.player.car;
    let near = |c: &crate::sim::Car| c.kind == kind && !c.wreck && c.burn < 0.0 && !c.broken() && !c.job && sim.jobs.own_of(c.id) == 0 && (c.x - x).hypot(c.z - z) < 8.0;
    let pick = sim.cars.iter().filter(|c| near(c) && (Some(c.id) == pc || c.driver == Driver::None)).min_by_key(|c| (Some(c.id) != pc, ((c.x - x).hypot(c.z - z) * 10.0) as i32)).map(|c| c.id);
    let Some(id) = pick else { return false };
    if run.vehicles.iter().any(|q| q.1 == id) {
        return false;
    }
    if let Some(c) = sim.cars.iter_mut().find(|c| c.id == id) {
        c.job = true;
        c.pristine = false;
    }
    match run.vehicles.iter_mut().find(|q| q.0 == v.id) {
        Some(q) => q.1 = id,
        None => run.vehicles.push((v.id.clone(), id)),
    }
    true
}

/// Puts one of the scene's vehicles on its mark (the kerb cleared for it). A `bus` is the town's
/// bus (`bus.rs`: the 12, a midibus in Arrayva's livery) with its driver at the wheel, held for
/// the scene: nobody else gets in, and it goes only where a cut scene drives it (`drive`).
pub(super) fn put_vehicle(run: &mut Run, sim: &mut Sim, k: usize) {
    put_vehicle_at(run, sim, k, None);
}

/// The same, on a point facing a heading instead of on its mark.
fn put_vehicle_at(run: &mut Run, sim: &mut Sim, k: usize, at: Option<(f32, f32, f32)>) {
    let v = &story().scenes[run.sc].vehicles[k];
    let Some(&(mx, mz, mh)) = run.marks.get(&v.mark) else { return };
    let (x, z) = at.map_or((mx, mz), |a| (a.0, a.1));
    // (a stage that needed it may have put it out already: `ready_vehicle`)
    if run.vehicles.iter().any(|q| q.0 == v.id && q.1 != 0 && sim.cars.iter().any(|c| c.id == q.1)) {
        return;
    }
    // (or the last scene brought one there: `adopt_vehicle`)
    if at.is_none() && adopt_vehicle(run, sim, k) {
        return;
    }
    let kind = vehicle_kind(&v.kind);
    use CarKind::*;
    let bus = v.kind == "bus";
    sim.world.ensure(x, z, 10_000);
    sim.absorb_fresh_cells();
    // clear the kerb for it
    sim.cars.retain(|c| !(c.driver == Driver::None && sim.jobs.own_of(c.id) == 0 && !c.job && (c.x - x).abs() < 5.0 && (c.z - z).abs() < 5.0));
    let yaw = at.map_or_else(|| face_heading(run, sim, &v.face, (x, z), mh), |a| a.2);
    let colour = if kind == Trap { v.colour } else if bus { crate::bus::BUS_COLOR } else { crate::sim::CAR_COLORS[(v.colour as usize) % 12] };
    let id = sim.spawn_car(kind, x, z, yaw, colour);
    if let Some(c) = sim.cars.iter_mut().find(|c| c.id == id) {
        c.pristine = false;
        c.job = true;
        if bus {
            c.driver = Driver::Ai;
            c.held = true;
        }
    }
    match run.vehicles.iter_mut().find(|q| q.0 == v.id) {
        Some(q) => q.1 = id,
        None => run.vehicles.push((v.id.clone(), id)),
    }
}

impl Director {
    /// Each frame: what a finished scene left is cleared once out of sight; what the scene is
    /// still to put out goes out once its mark is; a `put` of someone in view is finished.
    pub(super) fn unseen(&mut self, sim: &mut Sim) {
        let mut gone = vec![];
        self.leftovers.retain(|&(k, id, _)| match left_at(sim, k, id) {
            None => false,
            Some((x, z)) if sim.in_sight(x, z, left_size(k)) => true,
            Some(_) => {
                gone.push((k, id));
                false
            }
        });
        for (k, id) in gone {
            clear(sim, k, id);
        }
        let Some(mut run) = self.run.take() else { return };
        clear_set(&run, sim, false);
        let waiting = std::mem::take(&mut run.waiting);
        for w in waiting {
            let sc = &story().scenes[run.sc];
            let (mark, r) = match w {
                Waiting::Cast(k) => (&sc.cast[k].mark, 1.0),
                Waiting::Prop(k) => (&sc.props[k].mark, 1.5),
                Waiting::Vehicle(k) => (&sc.vehicles[k].mark, 3.0),
            };
            match run.marks.get(mark) {
                Some(&(x, z, _)) if sim.in_sight(x, z, r) => run.waiting.push(w),
                _ => put_waiting(&mut run, sim, w),
            }
        }
        let puts = std::mem::take(&mut run.puts);
        for (cast, x, z) in puts {
            let Some(a) = run.actors.iter().find(|a| a.cast == cast) else { continue };
            let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) else { continue };
            if (h.x - x).hypot(h.z - z) < 0.1 {
                continue;
            }
            // (he walks there meanwhile: `Actor::to`)
            let seen = (h.x, h.z);
            if sim.in_sight(seen.0, seen.1, 1.0) || sim.in_sight(x, z, 1.0) {
                run.puts.push((cast, x, z));
            } else if let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) {
                h.x = x;
                h.z = z;
                h.y = ground_y(x, z);
            }
        }
        self.run = Some(run);
    }

    /// The picture changes (a cut scene, a jump): everything still waiting is put out, every
    /// `put` is done, and the cob is where the story says.
    pub(super) fn flush(&mut self, sim: &mut Sim) {
        self.settle = true;
        let Some(mut run) = self.run.take() else { return };
        clear_set(&run, sim, true);
        for w in std::mem::take(&mut run.waiting) {
            put_waiting(&mut run, sim, w);
        }
        for (cast, x, z) in std::mem::take(&mut run.puts) {
            let Some(a) = run.actors.iter().find(|a| a.cast == cast) else { continue };
            if let Some(h) = sim.humans.iter_mut().find(|h| h.id == a.id) {
                h.x = x;
                h.z = z;
                h.y = ground_y(x, z);
            }
        }
        self.run = Some(run);
    }

    /// A stage needs one of the scene's people who has not been put out yet (their mark has been
    /// in view all along): they walk in from somewhere out of sight.
    pub(super) fn call_in(&mut self, sim: &mut Sim, cast: &str) {
        let Some(run) = self.run.as_mut() else { return };
        let sc = &story().scenes[run.sc];
        let Some(i) = run.waiting.iter().position(|w| matches!(w, Waiting::Cast(k) if sc.cast[*k].cast == cast)) else { return };
        let Waiting::Cast(k) = run.waiting.remove(i) else { return };
        let Some(&(x, z, _)) = run.marks.get(&sc.cast[k].mark) else { return };
        let from = out_of_sight(sim, x, z);
        put_cast(run, sim, k, None, Some(from));
    }

    /// A cut scene drives one of the scene's vehicles: one not out yet (a bus comes on only now,
    /// or one still waiting) is put out on `at` (or its own mark). Its car, if it has one.
    pub(super) fn bring_vehicle(&mut self, sim: &mut Sim, id: &str, at: Option<(f32, f32, f32)>) -> Option<u32> {
        let have = self.vehicle(id).filter(|v| *v != 0 && sim.cars.iter().any(|c| c.id == *v));
        if have.is_some() {
            return have;
        }
        let run = self.run.as_mut()?;
        let sc = &story().scenes[run.sc];
        let k = sc.vehicles.iter().position(|v| v.id == id)?;
        run.waiting.retain(|w| *w != Waiting::Vehicle(k));
        put_vehicle_at(run, sim, k, at);
        self.vehicle(id).filter(|v| *v != 0)
    }

    /// A stage needs one of the scene's vehicles that is still waiting: it is put out now (with
    /// `unseen`, only if its mark is out of sight: a `ride` stage waits for it, `ready_vehicle`).
    fn need_vehicle(&mut self, sim: &mut Sim, id: &str, unseen: bool) {
        let Some(run) = self.run.as_mut() else { return };
        let sc = &story().scenes[run.sc];
        let Some(i) = run.waiting.iter().position(|w| matches!(w, Waiting::Vehicle(k) if sc.vehicles[*k].id == id)) else { return };
        let Waiting::Vehicle(k) = run.waiting[i] else { return };
        if unseen && run.marks.get(&sc.vehicles[k].mark).is_some_and(|m| sim.in_sight(m.0, m.1, 3.0)) {
            return;
        }
        let w = run.waiting.remove(i);
        put_waiting(run, sim, w);
    }

    /// The scene's people a stage needs, called in if they are still waiting.
    pub(super) fn call_in_for(&mut self, sim: &mut Sim, st: &StageDef) {
        match &st.verb {
            Verb::Talk { cast, .. } | Verb::Follow { cast, .. } | Verb::Bout { cast, .. } => self.call_in(sim, cast),
            Verb::Passenger { driver, vehicle, .. } => {
                self.call_in(sim, driver);
                self.need_vehicle(sim, vehicle, false);
            }
            Verb::Ride { vehicle, .. } => self.need_vehicle(sim, vehicle, true),
            Verb::Fight { who } => {
                for (cast, _) in who {
                    self.call_in(sim, cast);
                }
            }
            Verb::Say { .. } | Verb::Narrate { .. } => {
                // whoever speaks in it
                let sc = &story().scenes[self.run.as_ref().map_or(0, |r| r.sc)];
                let casts: Vec<String> = sc.cast.iter().map(|p| p.cast.clone()).collect();
                for c in casts {
                    if self.talk_has(st, &c) {
                        self.call_in(sim, &c);
                    }
                }
            }
            _ => {}
        }
    }

    /// Whether someone has a line in the stage's dialogue.
    fn talk_has(&self, st: &StageDef, cast: &str) -> bool {
        let Some(run) = self.run.as_ref() else { return false };
        let sc = &story().scenes[run.sc];
        let d = match &st.verb {
            Verb::Say { dialogue } | Verb::Narrate { dialogue } => dialogue,
            _ => return false,
        };
        sc.dialogues.iter().find(|q| &q.id == d).is_some_and(|q| q.items.iter().any(|i| matches!(i, DItem::Line(l) if l.speaker == cast)))
    }

    /// A finished scene's people, props and vehicles: those in view stay until they are not
    /// (`linger`), the rest go now.
    pub(super) fn leave_behind(&mut self, sim: &mut Sim, run: &Run, linger: bool) {
        let mut keep = |sim: &Sim, k: Left, id: u32, cast: &str| -> bool {
            match left_at(sim, k, id) {
                Some((x, z)) if linger && sim.in_sight(x, z, left_size(k)) => {
                    self.leftovers.push((k, id, cast.to_string()));
                    true
                }
                _ => false,
            }
        };
        let mut drop: Vec<(Left, u32)> = vec![];
        for a in run.actors.iter().filter(|a| a.id != 0) {
            if !keep(sim, Left::Human, a.id, &a.cast) {
                drop.push((Left::Human, a.id));
            }
        }
        for &id in &run.props {
            if !keep(sim, Left::Prop, id, "") {
                drop.push((Left::Prop, id));
            }
        }
        // (still aboard a bus the scene held: he gets off it, on its nearside)
        if let Some(i) = sim.player_car().filter(|i| sim.cars[*i].held) {
            let c = &sim.cars[i];
            let d = crate::sim::door_local(c.kind, -1.0);
            let (x, z) = c.local(d.0, d.1);
            let p = &mut sim.player;
            p.car = None;
            p.x = x;
            p.z = z;
            p.y = ground_y(x, z);
            p.speed = 0.0;
        }
        let pc = sim.player.car;
        for (_, id) in &run.vehicles {
            if Some(*id) == pc {
                if let Some(c) = sim.cars.iter_mut().find(|c| c.id == *id) {
                    c.job = false;
                }
            } else if !keep(sim, Left::Car, *id, "") {
                drop.push((Left::Car, *id));
            }
        }
        for (k, id) in drop {
            clear(sim, k, id);
        }
    }
}

/// The road a scene keeps clear (`clear <mark> <radius>`, `Sim::closed`): the traffic, traps and
/// passers-by on it go, out of sight (`all`: at once, the picture has changed): the cars and
/// traps the town drives, and the people walking. The scene's own people and vehicles, whatever
/// he has driven there and left, the cars at the kerbs, anybody fighting and the police on foot
/// stay. A road kept clear of traps only (`clear <mark> <radius> traps`) loses only its traps.
pub(super) fn clear_set(run: &Run, sim: &mut Sim, all: bool) {
    if sim.closed.is_empty() {
        return;
    }
    let mine: Vec<u32> = run.vehicles.iter().map(|v| v.1).chain(sim.player.car).chain(sim.driven_car().map(|d| d.0)).collect();
    let cars: Vec<u32> = sim
        .cars
        .iter()
        // (on it, or on the way on to it where there is no other way: a bend before the deck)
        // (a horse and trap also off a road kept clear of traps only: `clear ... traps`)
        .filter(|c| {
            let t = c.is_trap();
            !mine.contains(&c.id) && c.driver == Driver::Ai && !c.job && sim.jobs.own_of(c.id) == 0 && (sim.in_closed_to(c.x, c.z, t) || c.ai.as_ref().is_some_and(|ai| sim.closed_between_to(ai.fi, ai.ti, t) || sim.closed_between_to(ai.ti, ai.ni, t))) && (all || !sim.in_sight(c.x, c.z, 3.0))
        })
        .map(|c| c.id)
        .collect();
    sim.cars.retain(|c| !cars.contains(&c.id));
    let people: Vec<u32> = sim
        .humans
        .iter()
        .filter(|h| h.kind == HKind::Ped && !h.actor && sim.boxing.fighter(h.id).is_none() && !run.actors.iter().any(|a| a.id == h.id) && sim.in_closed(h.x, h.z) && (all || !sim.in_sight(h.x, h.z, 1.0)))
        .map(|h| h.id)
        .collect();
    sim.humans.retain(|h| !people.contains(&h.id));
}

fn put_waiting(run: &mut Run, sim: &mut Sim, w: Waiting) {
    match w {
        Waiting::Cast(k) => put_cast(run, sim, k, None, None),
        Waiting::Prop(k) => put_prop(run, sim, k),
        Waiting::Vehicle(k) => put_vehicle(run, sim, k),
    }
}
