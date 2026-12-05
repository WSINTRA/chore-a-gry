//! The police and a match (H14; the author's answer to question 3). Whether racing on the road is
//! even an offence is muddy (`harness/tasks/horsemanship.md`, "Research"), and the satire is in
//! that: a panda car that comes on a match does not chase horses at twenty miles an hour. It
//! sits in behind him with its blue light going until he pulls up; the constable gets out,
//! walks up and books him for "furious driving" under the Highway Act 1835, and the other driver
//! is waved on, whoever he is. It counts a point against him with the police, weighed as
//! everything of his is (`prejudice.rs`, through `Sim::booked`): no chase, no arrest. If he
//! never pulls up, he is booked all the same, by post. Only if he drives into the car (or does
//! anything else) is it the police as ever.
//!
//! The panda car is the match's while it sits behind him (`Sim::take_on`, as the stop and
//! search's is while its constable is out of it), and the traffic's again when it is done.
use crate::footing::{self, Asker, Hint};
use crate::math::lerp_angle;
use crate::sim::{Ai, Car, CarKind, Driver, Event, Fx, HKind, Human, Known, Look, Mine, Sim};

/// What the booking counts for, before it is weighed (the author: heat 1).
pub(crate) const BOOK_PTS: f32 = 1.0;
/// How near a panda car must come, with a clear sight of him, to come on the match; and how
/// clear of one a match must be to start.
pub(crate) const SEES: f32 = 70.0;
pub(crate) const CLEAR: f32 = 160.0;
/// Seconds it sits behind him before it books him by post.
const WAITS: f32 = 45.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    /// Sat in behind him, its light going.
    Behind,
    /// The constable out of it and walking up to him, then at him.
    Out,
    /// Done with him: back to the car.
    Back,
}

pub(crate) struct Panda {
    pub(crate) car: Mine<Car>,
    /// Its driver's way on, given back when it is done.
    ai: Option<Ai>,
    cop: Option<Mine<Human>>,
    pub(crate) stage: Stage,
    t: f32,
    /// Seconds the constable has stood at him.
    at: f32,
    /// Who was waved on, as the HUD says it.
    waved: &'static str,
}

/// A panda car going about its business near him with a clear sight of him: the one that
/// comes on the match, if any.
pub(crate) fn spot(s: &dyn Known, x: f32, z: f32, within: f32) -> Option<u32> {
    s.cars()
        .iter()
        .find(|c| c.kind == CarKind::Police && c.driver == Driver::Ai && !c.wreck && c.ai.as_ref().is_some_and(|a| !a.chase) && (c.x - x).hypot(c.z - z) < within && !s.world().los_blocked(c.x, c.z, x, z))
        .map(|c| c.id)
}

/// Whether a panda car is anywhere near a point (a match does not start in sight of one).
pub(crate) fn near(s: &dyn Known, x: f32, z: f32) -> bool {
    s.cars().iter().any(|c| c.kind.is_cop() && !c.wreck && (c.x - x).hypot(c.z - z) < CLEAR)
}

impl Panda {
    /// The panda car with this id comes on the match: it is the match's until it is done.
    pub(crate) fn come(s: &mut Sim, id: u32, waved: &'static str) -> Option<Panda> {
        let m = s.take_on::<Car>(id)?;
        let ai = s.mine(m).and_then(|c| c.ai.take());
        if let Some(c) = s.mine(m) {
            c.driver = Driver::Ai;
            c.hb = false;
        }
        s.show(Fx::Toast("A PANDA CAR BEHIND YOU, BLUE LIGHT GOING. THE MATCH IS OFF: PULL UP".into()));
        s.show(Fx::Sound { name: "heat", vol: 0.5 });
        Some(Panda { car: m, ai, cop: None, stage: Stage::Behind, t: 0.0, at: 0.0, waved })
    }

    /// One step: true when it is done with him and the car is the traffic's again.
    pub(crate) fn step(&mut self, s: &mut Sim, dt: f32) -> bool {
        self.t += dt;
        // (he drove into it, or worse: the police as ever, and this one with them)
        if s.wanted() > 0 || s.car(self.car.id()).is_none() {
            self.done(s);
            return true;
        }
        let me = s.his_car().map(|c| (c.x, c.z, c.h, c.fwd()));
        let (px, pz) = (s.him().x, s.him().z);
        match self.stage {
            Stage::Behind => {
                let Some((x, z, h, v)) = me else {
                    self.book(s, false);
                    return false;
                };
                // a car's length and a bit behind his trap, at his pace
                let (tx, tz) = (x - h.sin() * 11.0, z - h.cos() * 11.0);
                self.follow(s, tx, tz, v);
                let near = s.car(self.car.id()).is_some_and(|c| (c.x - x).hypot(c.z - z) < 18.0);
                if v.abs() < 0.6 && near {
                    self.stage = Stage::Out;
                    self.t = 0.0;
                    self.stand(s);
                    let Some(c) = s.car(self.car.id()) else { return false };
                    let (cx, cz) = (c.x + c.h.cos() * 1.9, c.z - c.h.sin() * 1.9);
                    let cop = s.bring_person(HKind::Cop, cx, cz);
                    if let Some(p) = s.mine(cop) {
                        p.actor = true;
                        p.look = Look::Bobby(0);
                        p.y = footing::at(cx, cz, Asker::Walker, Hint::NONE).y;
                    }
                    self.cop = Some(cop);
                } else if self.t > WAITS {
                    // he never pulled up: it comes in the post
                    self.book(s, false);
                }
            }
            Stage::Out => {
                self.stand(s);
                let Some(cop) = self.cop else { return false };
                let Some((cx, cz)) = s.person(cop.id()).map(|h| (h.x, h.z)) else {
                    self.done(s);
                    return true;
                };
                let d = (px - cx).hypot(pz - cz).max(0.01);
                if d > 2.0 && self.t < 20.0 {
                    walk(s, cop, px, pz, 2.4, dt);
                    if let Some(h) = s.mine(cop) {
                        h.gesture = 0;
                    }
                } else {
                    if let Some(h) = s.mine(cop) {
                        h.speed = 0.0;
                        h.heading = lerp_angle(h.heading, (px - cx).atan2(pz - cz), (8.0 * dt).min(1.0));
                        // (writing it down)
                        h.gesture = crate::gesture::EXAMINE;
                    }
                    if self.t > 20.0 || self.at > 4.0 {
                        self.book(s, true);
                    }
                }
                self.at = if d <= 2.0 { self.at + dt } else { 0.0 };
            }
            Stage::Back => {
                self.stand(s);
                let Some(cop) = self.cop else {
                    self.done(s);
                    return true;
                };
                let back = s.car(self.car.id()).map(|c| (c.x + c.h.cos() * 1.9, c.z - c.h.sin() * 1.9));
                let Some((cx, cz)) = s.person(cop.id()).map(|h| (h.x, h.z)) else {
                    self.done(s);
                    return true;
                };
                if let Some(h) = s.mine(cop) {
                    h.gesture = 0;
                }
                let (tx, tz) = back.unwrap_or((cx, cz));
                if (tx - cx).hypot(tz - cz) < 1.2 || self.t > 9.0 {
                    self.done(s);
                    return true;
                }
                walk(s, cop, tx, tz, 2.2, dt);
            }
        }
        false
    }

    /// He is booked: on the spot (`spoken`) or by post. Then back to the car.
    fn book(&mut self, s: &mut Sim, spoken: bool) {
        s.booked(BOOK_PTS);
        s.tell(Event::Booked);
        let how = if spoken { "BOOKED" } else { "A SUMMONS IN THE POST" };
        s.show(Fx::Toast(format!("{how}: \"FURIOUS DRIVING\", HIGHWAY ACT 1835. {} WAS WAVED ON", self.waved)));
        s.show(Fx::Sound { name: "fail", vol: 0.5 });
        self.stage = Stage::Back;
        self.t = 0.0;
    }

    /// Its driver drives it on to sit at a point at a pace, as the traffic would.
    fn follow(&self, s: &mut Sim, tx: f32, tz: f32, v: f32) {
        let Some(c) = s.mine(self.car) else { return };
        let (dx, dz) = (tx - c.x, tz - c.z);
        let d = dx.hypot(dz);
        let wrap = |a: f32| (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let err = wrap(dx.atan2(dz) - c.h);
        let ahead = dx * c.h.sin() + dz * c.h.cos();
        let want = if ahead < 0.0 { 0.0 } else { (v + ahead * 0.4).clamp(0.0, 14.0) };
        let vf = c.fwd();
        c.steer = if d > 2.0 { (err * 2.0).clamp(-1.0, 1.0) } else { 0.0 };
        c.throttle = if vf < want - 0.5 { 0.8 } else if vf > want + 0.5 { -0.8 } else { 0.0 };
        c.hb = want < 0.1 && vf.abs() < 0.5;
    }

    /// Stood where it is, its light going.
    fn stand(&self, s: &mut Sim) {
        if let Some(c) = s.mine(self.car) {
            c.throttle = if c.fwd() > 0.4 { -1.0 } else { 0.0 };
            c.steer = 0.0;
            c.hb = c.fwd().abs() < 0.5;
        }
    }

    /// The car the traffic's again, its driver's way on given back, the constable gone.
    fn done(&mut self, s: &mut Sim) {
        if let Some(cop) = self.cop.take() {
            s.send_off(cop);
        }
        let ai = self.ai.take();
        if let Some(c) = s.mine(self.car) {
            if c.driver == Driver::Ai && c.ai.is_none() {
                c.ai = ai;
                c.hb = false;
            }
        }
    }
}

/// The constable walks towards a point.
fn walk(s: &mut Sim, cop: Mine<Human>, tx: f32, tz: f32, sp: f32, dt: f32) {
    if let Some((h, town)) = s.mine_in_town(cop) {
        let (dx, dz) = (tx - h.x, tz - h.z);
        let l = dx.hypot(dz).max(0.01);
        Sim::move_human(town, h, dx / l * sp, dz / l * sp, dt);
    }
}
