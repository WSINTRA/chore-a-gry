//! The stinger (the rule `arms`, `compare.rs`; docs/research/uk-police-arms.md): in a chase at
//! three stars or more, while he drives anything with tyres, an officer is put on the nearside
//! verge of the road well ahead of him (`LAY_AHEAD`, in sight), his panda parked on the verge short
//! of it with its blue lights going, to be seen by (`panda_spot`). As he comes on, the officer
//! throws the folded strip of hollow spikes out across the road from the verge (`THROW_T`),
//! over most of the carriageway but not all of it (`GAP`: there is a way past for a driver who
//! sees it in time), and once he is over it or gone by, pulls it back in by its cord (`PULL_T`).
//! He pulls it back for anybody else coming as well (`clear_for`), in time, and does not throw it
//! with anybody else near it: the traffic and his own side's cars never go over it. Whatever goes over it has the tyres it went over holed, and they go down
//! over seconds, not at once (`sim/tyres.rs`): a car or a motorbike loses grip and pace and pulls
//! to one side, and can still be driven, badly. A horse and trap or a mobility scooter is not
//! hurt by it (`Sim::puncture`).
//!
//! Its state is kept with the world (`sim::Parts`, read with `of`), so that the strip and the
//! officer can be drawn (`render/stingergfx.rs`); what it does to the simulation goes through
//! the verb `Sim::puncture` and the officer it brought in (`Mine`), stood at his post.
use crate::compare::{self, Rule};
use crate::feature::{Cx, Feature, StoryView};
use crate::footing::{self, Asker, Hint};
use crate::roads::{self, P};
use crate::sim::{Car, CarKind, Driver, HKind, Human, Known, Mine, Phase, Sim, Step};
use std::collections::HashMap;

/// The least heat a stinger is laid at.
pub(crate) const HEAT: u8 = 3;
/// He must be going this fast, m/s, for one to be laid ahead of him.
const LAY_PACE: f32 = 10.0;
/// How far ahead of him it is laid, metres (the nearest of these that is a straight stretch of
/// road his way, in sight). Within the 130 m an officer on foot is kept about him (`Sim::step`'s
/// tidy-up); at chase pace that is five seconds and more before he is on it.
const LAY_AHEAD: [f32; 5] = [115.0, 105.0, 122.0, 95.0, 125.0];
/// Seconds after one is taken up before the next is laid.
const COOL: f32 = 25.0;
/// It is thrown when he is this many seconds off, but never nearer than `THROW_NEAR` (a fair
/// sight of it) nor further than `THROW_FAR`, metres.
const THROW_SECS: f32 = 3.0;
const THROW_NEAR: f32 = 30.0;
const THROW_FAR: f32 = 90.0;
/// Seconds to throw it out across the road, and to pull it back in.
pub(crate) const THROW_T: f32 = 0.6;
pub(crate) const PULL_T: f32 = 0.7;
/// How much of the carriageway is left open on the far side, metres, and the longest it is.
pub(crate) const GAP: f32 = 2.4;
pub(crate) const LONGEST: f32 = 7.2;
/// How far out from the kerb the officer stands, metres.
const VERGE: f32 = 1.1;
/// It is pulled in for another vehicle that would reach it within this many seconds more than
/// it takes to pull it in, or that is this near it, metres.
const CLEAR_LEAD: f32 = 0.7;
const CLEAR_NEAR: f32 = 6.0;
/// Left down with him nowhere near it this long, seconds, it is pulled in.
const DOWN_IDLE: f32 = 12.0;
/// How far short of it, along the road, its panda may be parked (the first that has room),
/// metres, and how far off the kerb its near side is.
const PANDA_BACK: [f32; 5] = [9.0, 12.0, 15.0, 6.0, 19.0];
const PANDA_KERB: f32 = 0.4;
/// He has left it behind, this far off and going away: the officer goes (he would be gone from
/// the town past 130 m anyway).
const LEAVE: f32 = 125.0;

/// Where it is in its throw.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Stage {
    /// Folded at the officer's feet on the verge.
    #[default]
    Up,
    /// Going out across the road.
    Throwing,
    /// Across the road.
    Down,
    /// Coming back in.
    Pulling,
}

impl Stage {
    fn key(self) -> &'static str {
        match self {
            Stage::Up => "up",
            Stage::Throwing => "throwing",
            Stage::Down => "down",
            Stage::Pulling => "pulling",
        }
    }
}

/// One laid on a road.
#[derive(Clone, Debug)]
pub(crate) struct Laid {
    /// The officer who throws it.
    officer: Option<Mine<Human>>,
    /// Where its near end lies: at the kerb on the officer's side.
    pub(crate) from: P,
    /// Across the road from there (a unit vector), and along the road the way he was coming.
    pub(crate) across: P,
    pub(crate) along: P,
    /// Its whole length across the road, metres, and how much of it is out (0..1).
    pub(crate) len: f32,
    pub(crate) out: f32,
    pub(crate) stage: Stage,
    /// Seconds in this stage.
    t: f32,
    /// The road's height under it, at its two ends.
    pub(crate) y: [f32; 2],
    /// Laid by the harness (`stinger lay`): kept down and thrown again, him or not.
    held: bool,
    /// The officer's panda, parked on the verge short of it with its blue lights going: what
    /// is seen of it from far enough off to swerve (`PANDA_BACK`).
    pub(crate) panda: Option<Mine<Car>>,
}

impl Laid {
    /// Its two ends as it is out now.
    pub(crate) fn ends(&self) -> (P, P) {
        (self.from, roads::add(self.from, roads::mul(self.across, self.len * self.out)))
    }

    /// Where a point is to it: metres along the road from its line (the way he was coming:
    /// below nothing, short of it) and metres across from its near end.
    fn place(&self, x: f32, z: f32) -> (f32, f32) {
        let d = roads::sub([x, z], self.from);
        (roads::dot(d, self.along), roads::dot(d, self.across))
    }

    /// Where the officer stands.
    fn post(&self) -> P {
        roads::sub(self.from, roads::mul(self.across, VERGE))
    }
}

/// The stinger's state (`sim::Parts`).
#[derive(Default)]
pub(crate) struct Stinger {
    pub(crate) laid: Option<Laid>,
    cool: f32,
    /// Each vehicle's wheels where they were last step (by id), near it.
    wheels: HashMap<u32, [P; 4]>,
    /// Since the start: laid, thrown, pulled in, pulled in for somebody else, tyres holed (his,
    /// and anybody else's).
    pub(crate) lays: u32,
    pub(crate) throws: u32,
    pub(crate) pulls: u32,
    pub(crate) pulls_for: u32,
    pub(crate) hits: u32,
    pub(crate) hits_other: u32,
}

pub(crate) fn of(s: &dyn Known) -> &Stinger {
    static NONE: std::sync::OnceLock<Stinger> = std::sync::OnceLock::new();
    s.parts().get::<Stinger>().unwrap_or_else(|| NONE.get_or_init(Stinger::default))
}

fn with<R>(s: &mut Sim, f: impl FnOnce(&mut Stinger, &mut Sim) -> R) -> R {
    let mut st = s.parts.lend::<Stinger>();
    let r = f(&mut st, s);
    s.parts.back(st);
    r
}

pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| with(s, |st, s| st.step(s, dt)))];

/// Where the wheels of a vehicle are: front left, front right, rear left, rear right (a bike's
/// two at its middle, each counted on both sides).
fn wheels_of(c: &crate::sim::Car) -> [P; 4] {
    let sp = c.kind.spec();
    let (axle, track) = if c.is_moto() { (0.65, 0.0) } else { ((sp.len * 0.5 - 0.85).max(0.4), (sp.w * 0.5 - 0.2).max(0.3)) };
    let w = |right: f32, fwd: f32| {
        let (x, z) = c.local(right, fwd);
        [x, z]
    };
    [w(-track, axle), w(track, axle), w(-track, -axle), w(track, -axle)]
}

/// Whether he is driving something a stinger is laid for: anything with tyres on it but a
/// mobility scooter.
fn on_tyres(s: &Sim) -> Option<&crate::sim::Car> {
    s.his_car().filter(|c| !c.wreck && !matches!(c.kind, CarKind::Trap | CarKind::Scooter) && c.driver == Driver::Player)
}

impl Stinger {
    fn step(&mut self, s: &mut Sim, dt: f32) {
        self.cool = (self.cool - dt).max(0.0);
        let on = compare::on(Rule::Arms);
        if self.laid.as_ref().is_some_and(|l| !l.held) && (!on || s.wanted() < HEAT || s.him().dead) {
            self.take_up(s);
            return;
        }
        if self.laid.is_none() {
            if on && s.wanted() >= HEAT && self.cool <= 0.0 && !s.shielded() {
                self.lay_ahead(s, &LAY_AHEAD, false);
            }
            return;
        }
        self.work(s, dt);
        self.spikes(s);
    }

    /// Lays one on the road ahead of him, at the first of `ahead` (metres) that is a straight
    /// stretch his way: for the chase only when he is driving fast enough and it is in his
    /// sight; for the harness (`held`) wherever the road ahead is.
    fn lay_ahead(&mut self, s: &mut Sim, ahead: &[f32], held: bool) -> bool {
        let him = s.him();
        let (way, pace) = match on_tyres(s) {
            Some(c) => {
                let v = c.speed();
                (if v > 1.0 { [c.vx / v, c.vz / v] } else { [c.h.sin(), c.h.cos()] }, v)
            }
            None if held => ([him.heading.sin(), him.heading.cos()], 0.0),
            None => return false,
        };
        if !held && pace < LAY_PACE {
            return false;
        }
        let n = roads::net();
        for &d in ahead {
            let (x, z) = (him.x + way[0] * d, him.z + way[1] * d);
            let Some(hit) = n.nearest_where(x, z, 14.0, |_, e| e.class.traffic() && !e.unadopted) else { continue };
            let ed = &n.edges[hit.edge as usize];
            // (a straight bit, clear of the junctions at its ends)
            if hit.s < ed.ta + 8.0 || hit.s > ed.len - ed.tb - 8.0 {
                continue;
            }
            let (mid, dir) = ed.at(hit.s);
            let (_, dir2) = ed.at((hit.s + 10.0).min(ed.len));
            let (_, dir0) = ed.at((hit.s - 10.0).max(0.0));
            let along = if roads::dot(dir, way) >= 0.0 { dir } else { roads::mul(dir, -1.0) };
            if roads::dot(along, way).abs() < 0.8 || roads::dot(dir0, dir2) < 0.97 {
                continue;
            }
            // (his carriageway: a one-way road's traffic going his way, and him on it or its
            // pavement, not the other carriageway of a dual road beside it)
            let half = ed.class.half();
            let beside = roads::dot(roads::sub([him.x, him.z], mid), roads::left(along));
            if ed.oneway && roads::dot(dir, way) < 0.0 || beside.abs() > half + 3.5 {
                continue;
            }
            if !held && s.world().los_blocked(him.x, him.z, mid[0], mid[1]) {
                continue;
            }
            // on the nearside: the left of the way he comes
            let left = roads::left(along);
            let from = roads::add(mid, roads::mul(left, half));
            let across = roads::mul(left, -1.0);
            let len = (2.0 * half - GAP).clamp(2.5, LONGEST);
            let end = roads::add(from, roads::mul(across, len));
            // (on the carriageway, both ends: `footing`)
            let at = |p: P| footing::at(p[0], p[1], Asker::Wheel, Hint::NONE);
            let (fa, fb) = (at(roads::add(from, roads::mul(across, 0.3))), at(end));
            if !matches!(fa.kind, footing::Kind::Carriageway | footing::Kind::Road) || !matches!(fb.kind, footing::Kind::Carriageway | footing::Kind::Road) {
                continue;
            }
            let mut l = Laid { officer: None, from, across, along, len, out: 0.0, stage: Stage::Up, t: 0.0, y: [fa.road(), fb.road()], held, panda: None };
            // (not where a car is left at the kerb over it, or anything stands on it)
            if s.cars().iter().any(|c| {
                let (a, x) = l.place(c.x, c.z);
                a.abs() < c.kind.spec().len * 0.5 + 3.0 && x > -1.5 && x < l.len + 1.0
            }) {
                continue;
            }
            // its panda on the verge short of it, off the road (`footing`): none to be had,
            // not here
            let Some((px, pz)) = Self::panda_spot(s, &l) else { continue };
            let panda = s.bring_car(CarKind::Police, px, pz, along[0].atan2(along[1]), 0);
            if let Some(c) = s.mine(panda) {
                c.blues = true;
            }
            l.panda = Some(panda);
            let post = l.post();
            let man = s.bring_person(HKind::Cop, post[0], post[1]);
            if let Some(h) = s.mine(man) {
                h.posted = true;
                h.node = None;
                h.armed = false;
                h.heading = across[0].atan2(across[1]);
                h.look = crate::look::Look::Bobby(0);
            }
            l.officer = Some(man);
            self.laid = Some(l);
            self.lays += 1;
            self.wheels.clear();
            return true;
        }
        false
    }

    /// The officer goes, with it.
    fn take_up(&mut self, s: &mut Sim) {
        let Some(l) = self.laid.take() else { return };
        if let Some(man) = l.officer {
            if let Some(h) = s.mine(man) {
                h.posted = false;
                h.gesture = 0;
            }
            s.send_off(man);
        }
        if let Some(panda) = l.panda {
            s.send_off(panda);
        }
        self.cool = COOL;
        self.wheels.clear();
    }

    /// Where its panda is parked: on the verge (or the pavement) just off the road's edge,
    /// `PANDA_BACK` metres short of it, the whole of it off the carriageway (`footing`) and clear of any
    /// other vehicle; the nearest of a few places back from it that is.
    fn panda_spot(s: &Sim, l: &Laid) -> Option<(f32, f32)> {
        let sp = CarKind::Police.spec();
        // (for a wheel a kerbed pavement is the road's, stood up by its kerb)
        let off = |p: P| {
            let f = footing::at(p[0], p[1], Asker::Wheel, Hint::NONE);
            match f.kind {
                footing::Kind::Road => f.kerb > 0.0,
                k => matches!(k, footing::Kind::Ground | footing::Kind::Verge | footing::Kind::Pavement | footing::Kind::Paving),
            }
        };
        let out = roads::mul(l.across, -1.0);
        PANDA_BACK.iter().find_map(|&back| {
            // (where the road's surface ends that way: a country road's shoulder is wider than
            // its lanes, a town's kerb is at the lanes)
            let kerb = roads::sub(l.from, roads::mul(l.along, back));
            let edge = (0..=20).map(|k| k as f32 * 0.25).find(|&e| off(roads::add(kerb, roads::mul(out, e))))?;
            let c = roads::add(kerb, roads::mul(out, edge + sp.w * 0.5 + PANDA_KERB));
            let corners = [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0), (0.0, 0.0)];
            let clear = corners.iter().all(|&(a, b)| off(roads::add(c, roads::add(roads::mul(l.along, a * sp.len * 0.5), roads::mul(out, b * sp.w * 0.5)))));
            let room = !s.cars().iter().any(|o| (o.x - c[0]).hypot(o.z - c[1]) < sp.len + 1.0);
            (clear && room).then_some((c[0], c[1]))
        })
    }

    /// Seconds until a vehicle reaches the strip's line (`f32::MAX`: it is not coming at it),
    /// how far off it is along the road, and how fast it comes at it (below nothing: going
    /// away), if it is in line with the strip at all.
    fn coming(l: &Laid, c: &crate::sim::Car) -> Option<(f32, f32, f32)> {
        let (a, x) = l.place(c.x, c.z);
        // (in line with it: its wheels over the strip's length, with a hand's breadth to spare;
        // turned across the road, its length)
        let sp = c.kind.spec();
        let turned = roads::dot([c.h.sin(), c.h.cos()], l.across).abs();
        let side = (sp.w * 0.5 - 0.2).max(0.3) * (1.0 - turned) + sp.len * 0.5 * turned + 0.15;
        if x + side < 0.0 || x - side > l.len {
            return None;
        }
        let half = sp.len * 0.5 * (1.0 - turned) + sp.w * 0.5 * turned;
        let gap = (a.abs() - half).max(0.0);
        let v = roads::dot([c.vx, c.vz], l.along) * -a.signum();
        Some((if v > 0.2 { gap / v } else { f32::MAX }, gap, v))
    }

    /// Whether anybody but him would be on it before it could be pulled in, is stood by it
    /// waiting to go on, or is still astride its line going away from it.
    fn clear_for(&self, s: &Sim, l: &Laid) -> bool {
        let his = s.him().car;
        s.cars().iter().any(|c| {
            Some(c.id) != his && !c.wreck && !c.asleep && c.driver != Driver::None && Self::coming(l, c).is_some_and(|(t, gap, v)| t < PULL_T + CLEAR_LEAD || gap < CLEAR_NEAR && v > -0.2 || gap < 1.0)
        })
    }

    fn work(&mut self, s: &mut Sim, dt: f32) {
        let mine_car = on_tyres(s).map(|c| c.id);
        let him = s.him();
        let others = self.laid.as_ref().is_some_and(|l| self.clear_for(s, l));
        let Some(l) = self.laid.as_mut() else { return };
        l.t += dt;
        // him to it: along the road (short of it, below nothing), and when he will be on it
        let (ha, _) = l.place(him.x, him.z);
        let his = mine_car.and_then(|id| s.car(id)).and_then(|c| Self::coming(l, c)).filter(|(t, ..)| *t < f32::MAX);
        let gone = ha > 6.0;
        let far = (him.x - l.from[0]).hypot(him.z - l.from[1]);
        let officer = l.officer.and_then(|m| s.person(m.id()));
        let officer_up = officer.is_some_and(|h| !h.dead && h.rag.is_none());
        let officer_gone = officer.is_none();
        match l.stage {
            Stage::Up => {
                l.out = 0.0;
                let throw = match his {
                    Some((t, gap, _)) => !gone && gap >= THROW_NEAR && gap <= THROW_FAR && (t <= THROW_SECS || gap <= 45.0),
                    None => false,
                } || l.held && l.t > 1.5;
                if throw && officer_up && !others {
                    l.stage = Stage::Throwing;
                    l.t = 0.0;
                    self.throws += 1;
                    s.snd("stinger", l.from[0], l.from[1], 0.8);
                }
            }
            Stage::Throwing => {
                // (somebody else come up while it goes out: it comes straight back in)
                if others && officer_up {
                    l.stage = Stage::Pulling;
                    l.t = PULL_T * (1.0 - l.out);
                    self.pulls += 1;
                    self.pulls_for += 1;
                } else {
                    l.out = (l.t / THROW_T).min(1.0);
                    if l.out >= 1.0 {
                        l.stage = Stage::Down;
                        l.t = 0.0;
                    }
                }
            }
            Stage::Down => {
                l.out = 1.0;
                let idle = !l.held && his.is_none() && l.t > DOWN_IDLE;
                let past = !l.held && (gone || his.is_none() && l.t > 1.0 && far > 40.0);
                if officer_up && (others || past || idle) {
                    l.stage = Stage::Pulling;
                    l.t = 0.0;
                    self.pulls += 1;
                    if others {
                        self.pulls_for += 1;
                    }
                }
            }
            Stage::Pulling => {
                l.out = (1.0 - l.t / PULL_T).max(0.0);
                if l.out <= 0.0 {
                    l.stage = Stage::Up;
                    l.t = 0.0;
                }
            }
        }
        // the officer: facing across the road, his arm out to it while it goes out or comes in
        let (stage, post, across) = (l.stage, l.post(), l.across);
        if let Some(h) = l.officer.and_then(|m| s.mine(m)) {
            if h.rag.is_none() && !h.dead {
                h.x = post[0];
                h.z = post[1];
                h.heading = across[0].atan2(across[1]);
                h.gesture = if matches!(stage, Stage::Throwing | Stage::Pulling | Stage::Down) { 5 } else { 0 };
            }
        }
        // left behind: he is gone well past it, or far off; or its officer is gone from the
        // town (and it with him: nobody throws or pulls it)
        if officer_gone || !l.held && l.stage == Stage::Up && (gone && far > 60.0 || far > LEAVE) {
            self.take_up(s);
        }
    }

    /// Whatever wheel crossed the strip since last step has its tyre holed.
    fn spikes(&mut self, s: &mut Sim) {
        let Some(l) = self.laid.as_ref() else { return };
        let (a, b) = l.ends();
        let out = l.out;
        let mut now = HashMap::new();
        let mut holed = vec![];
        let his = s.him().car;
        for c in s.cars().iter().filter(|c| !c.wreck && !c.unhitched) {
            if (c.x - l.from[0]).hypot(c.z - l.from[1]) > 40.0 {
                continue;
            }
            let w = wheels_of(c);
            if let (Some(was), true) = (self.wheels.get(&c.id), out > 0.05) {
                let mut hit = [false; 4];
                for k in 0..4 {
                    hit[k] = roads::seg_x(was[k], w[k], a, b).is_some();
                }
                if c.is_moto() {
                    // (a bike's front and rear, each both sides of `Tyres`)
                    hit = [hit[0] || hit[1], hit[0] || hit[1], hit[2] || hit[3], hit[2] || hit[3]];
                }
                if hit.iter().any(|h| *h) {
                    holed.push((c.id, hit, Some(c.id) == his));
                }
            }
            now.insert(c.id, w);
        }
        self.wheels = now;
        for (id, hit, him) in holed {
            if s.puncture(id, hit) {
                self.hits += 1;
                if him {
                    s.show(crate::sim::Fx::Sound { name: "stinger", vol: 1.0 });
                    s.show(crate::sim::Fx::Toast("STINGER! YOUR TYRES ARE GOING DOWN".into()));
                } else {
                    self.hits_other += 1;
                }
            }
        }
    }

    /// The harness's `stinger lay [m]` (one laid `m` ahead of him on the road he faces, kept
    /// down for him or not), `stinger throw`, `stinger pull`, `stinger clear`, `stinger hole`
    /// (his own tyres holed, all four).
    fn command(&mut self, s: &mut Sim, args: &[&str]) {
        match args.first().copied() {
            Some("lay") => {
                self.take_up(s);
                self.cool = 0.0;
                let d: f32 = args.get(1).and_then(|v| v.parse().ok()).unwrap_or(120.0);
                let ahead = [d, d - 10.0, d + 10.0, d - 20.0, d + 20.0];
                if !self.lay_ahead(s, &ahead, true) {
                    s.show(crate::sim::Fx::Toast("NO ROAD AHEAD FOR A STINGER".into()));
                }
            }
            Some("chase") => {
                // one laid for the chase as the heat would, but now and whatever the cool
                self.take_up(s);
                self.cool = 0.0;
                self.lay_ahead(s, &LAY_AHEAD, false);
            }
            Some("throw") => {
                if let Some(l) = self.laid.as_mut().filter(|l| l.stage == Stage::Up) {
                    l.stage = Stage::Throwing;
                    l.t = 0.0;
                    self.throws += 1;
                }
            }
            Some("pull") => {
                if let Some(l) = self.laid.as_mut().filter(|l| matches!(l.stage, Stage::Down | Stage::Throwing)) {
                    l.stage = Stage::Pulling;
                    l.t = 0.0;
                    l.held = false;
                    self.pulls += 1;
                }
            }
            Some("clear") => {
                self.take_up(s);
                self.cool = 0.0;
            }
            Some("hole") => {
                if let Some(id) = s.him().car {
                    s.puncture(id, [true; 4]);
                }
            }
            _ => {}
        }
    }

    fn fields(&self, s: &Sim) -> String {
        let him = s.him();
        let (stage, dist, out) = match self.laid.as_ref() {
            Some(l) => (l.stage.key(), (him.x - l.from[0]).hypot(him.z - l.from[1]), l.out),
            None => ("none", -1.0, 0.0),
        };
        let (flat, holed) = s.his_car().map_or((0.0, 0), |c| (c.tyres.flat(), c.tyres.holed.iter().filter(|h| **h).count()));
        format!(
            ",\"stinger\":\"{}\",\"stinger_dist\":{:.0},\"stinger_out\":{:.2},\"stinger_lays\":{},\"stinger_throws\":{},\"stinger_pulls\":{},\"stinger_pulls_for\":{},\"stinger_hits\":{},\"stinger_hits_other\":{},\"tyres_flat\":{:.2},\"tyres_holed\":{}",
            stage, dist, out, self.lays, self.throws, self.pulls, self.pulls_for, self.hits, self.hits_other, flat, holed
        )
    }
}

/// The shell's handle on it: the harness's `stinger` command and its snapshot fields.
pub(crate) struct Stingers;

impl Feature for Stingers {
    fn name(&self) -> &'static str {
        "stinger"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["stinger"]
    }

    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        with(cx.sim, |st, s| st.command(s, args));
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["stinger", "stinger_dist", "stinger_out", "stinger_lays", "stinger_throws", "stinger_pulls", "stinger_pulls_for", "stinger_hits", "stinger_hits_other", "tyres_flat", "tyres_holed"]
    }

    /// `stinger`: none, up (folded on the verge), throwing, down, pulling; `stinger_dist`: him
    /// to its near end, metres (-1: none); `stinger_out`: how much of it is across the road;
    /// the counts since the start (`stinger_pulls_for`: pulled in for somebody else coming;
    /// `stinger_hits_other`: anybody's tyres but his); `tyres_flat`: how far his vehicle's tyres
    /// are down (0..0.9), `tyres_holed`: how many are holed.
    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        of(sim).fields(sim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;

    /// A stinger laid has its officer's panda parked short of it on the verge, every corner of
    /// it off the carriageway, nobody in it, its blue lights going; and it goes when the
    /// stinger is taken up.
    #[test]
    fn a_laid_stinger_has_its_lit_panda_on_the_verge() {
        let mut s = Sim::new(3);
        s.step(&Input::default(), 1.0 / 60.0);
        let n = roads::net();
        let him = s.him();
        let hit = n.nearest_where(him.x, him.z, 300.0, |_, e| e.class.traffic() && !e.unadopted && !e.oneway && e.len - e.ta - e.tb > 60.0).expect("a road near him");
        let ed = &n.edges[hit.edge as usize];
        let sm = (ed.ta + ed.len - ed.tb) * 0.5;
        let (p, dir) = ed.at(sm - 40.0);
        let side = roads::add(p, roads::mul(roads::left(dir), ed.class.half() + 2.5));
        s.rig().him.x = side[0];
        s.rig().him.z = side[1];
        s.rig().him.heading = dir[0].atan2(dir[1]);
        s.step(&Input::default(), 1.0 / 60.0);
        with(&mut s, |st, s| st.command(s, &["lay", "40"]));
        let l = of(&s).laid.clone().expect("it is laid");
        let id = l.panda.expect("with its panda").id();
        let c = s.car(id).expect("the panda is about").clone();
        assert_eq!(c.kind, CarKind::Police);
        assert!(c.blues && c.driver == Driver::None, "parked, its lights going");
        let (a, x) = l.place(c.x, c.z);
        assert!(a < -3.0 && a > -25.0, "short of it, along the road ({a})");
        assert!(x < -0.5, "off the kerb, not in the road ({x})");
        let sp = c.kind.spec();
        for (u, v) in [(-1.0f32, -1.0f32), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let (wx, wz) = c.local(v * sp.w * 0.5, u * sp.len * 0.5);
            let f = footing::at(wx, wz, Asker::Wheel, Hint::NONE);
            assert!(!matches!(f.kind, footing::Kind::Carriageway | footing::Kind::Median) && (f.kind != footing::Kind::Road || f.kerb > 0.0), "a corner on the carriageway: {:?}", f.kind);
        }
        // a minute on, him stood well back: still there, lit
        for _ in 0..60 * 60 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert!(s.car(id).is_some_and(|c| c.blues), "still there");
        with(&mut s, |st, s| st.command(s, &["clear"]));
        for _ in 0..120 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert!(s.car(id).is_none(), "gone with it");
    }

    /// A stinger laid by the harness on a road with its traffic, kept down and thrown again
    /// whenever the officer may: over three minutes the traffic comes along it, and no vehicle
    /// but his has a wheel go over it while any of it is out; it is pulled in for them, and they
    /// go by over where it lay once it is in.
    #[test]
    fn traffic_does_not_drive_over_a_deployed_stinger() {
        let mut s = Sim::new(3);
        s.step(&Input::default(), 1.0 / 60.0);
        // a straight stretch of a busy road near him, him stood on its pavement facing along it
        let n = roads::net();
        let him = s.him();
        let hit = n.nearest_where(him.x, him.z, 300.0, |_, e| e.class.traffic() && !e.unadopted && !e.oneway && e.len - e.ta - e.tb > 60.0).expect("a road near him");
        let ed = &n.edges[hit.edge as usize];
        let sm = (ed.ta + ed.len - ed.tb) * 0.5;
        // (facing the way the traffic here goes, so that the lane it covers is the one they use)
        let (p, dir) = ed.at(sm + 40.0);
        let dir = roads::mul(dir, -1.0);
        let side = roads::add(p, roads::mul(roads::left(dir), ed.class.half() + 2.5));
        s.rig().him.x = side[0];
        s.rig().him.z = side[1];
        s.rig().him.heading = dir[0].atan2(dir[1]);
        s.step(&Input::default(), 1.0 / 60.0);
        with(&mut s, |st, s| st.command(s, &["lay", "40"]));
        assert!(of(&s).laid.is_some(), "it is laid");
        let mut came = 0;
        let mut over_after = 0;
        let mut by = 0;
        let mut seen_out = false;
        let mut wheels: HashMap<u32, [P; 4]> = HashMap::new();
        for _ in 0..60 * 180 {
            s.step(&Input::default(), 1.0 / 60.0);
            let l = of(&s).laid.clone().expect("still laid");
            seen_out |= l.out >= 1.0;
            let full = (l.from, roads::add(l.from, roads::mul(l.across, l.len)));
            // (the whole road across where it lies, the gap beside it too)
            let road = (l.from, roads::add(l.from, roads::mul(l.across, l.len + GAP)));
            let (a, b) = l.ends();
            for c in s.cars().iter().filter(|c| !c.wreck) {
                let w = wheels_of(c);
                if let Some(was) = wheels.get(&c.id) {
                    for k in 0..4 {
                        if l.out > 0.0 && roads::seg_x(was[k], w[k], a, b).is_some() {
                            panic!("vehicle {} ({:?}) went over the stinger while it was {:.0}% out", c.id, c.kind, l.out * 100.0);
                        }
                        if l.out == 0.0 && roads::seg_x(was[k], w[k], full.0, full.1).is_some() {
                            over_after += 1;
                        }
                        if roads::seg_x(was[k], w[k], road.0, road.1).is_some() {
                            by += 1;
                        }
                    }
                }
                if Stinger::coming(&l, c).is_some_and(|(_, gap, _)| gap < 25.0) {
                    came += 1;
                }
                wheels.insert(c.id, w);
            }
        }
        assert!(seen_out, "it was thrown right across");
        assert!(came > 0, "the traffic came along it");
        assert!(by > 0, "and they went by along the road");
        // (pulled in for those coming over where it lies, they went on over it once it was in)
        assert!(of(&s).pulls_for > 0 && over_after > 0, "pulled in for them ({}), they went on over where it lay ({over_after})", of(&s).pulls_for);
        assert_eq!(of(&s).hits_other, 0);
    }
}
