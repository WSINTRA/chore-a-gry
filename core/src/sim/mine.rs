//! A feature's own people and vehicles: the handle it holds them by.
//!
//! The rule (docs/MAINTENANCE_REVIEW.md, M34 (j)): a feature keeps direct hold of the people and
//! vehicles it itself brings in; everybody and everything else it reads by a question
//! (`sim::Known`) and changes by a verb (`sim/verbs.rs`). This is the one mechanism for "its
//! own". The call that lets somebody or something into the town answers with a `Mine`, and a
//! `Mine` is the right to change that one and no other: `Sim::mine` hands the record itself.
//! A feature keeps the handle where it would have kept an id; it says its `id()` for whatever
//! goes by id (a question, the fights' table, a snapshot). It cannot be made outside `sim/`:
//! there is no handle on somebody the feature did not bring in or take on (`Sim::take_on`,
//! the one word to look for when a feature makes its own what was about already).
//!
//! The one or the thing is found by id each time, as the features did themselves: no table is
//! kept, and a handle whose person has gone answers `None`.
use super::*;
use std::marker::PhantomData;

/// The right to change one person or vehicle of the simulation's. See the module.
pub(crate) struct Mine<T> {
    id: u32,
    of: PhantomData<fn() -> T>,
}

impl<T> Clone for Mine<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Mine<T> {}
impl<T> PartialEq for Mine<T> {
    fn eq(&self, o: &Self) -> bool {
        self.id == o.id
    }
}
impl<T> std::fmt::Debug for Mine<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Mine({})", self.id)
    }
}

impl<T> Mine<T> {
    /// Who or what it is, for whatever goes by id.
    pub(crate) fn id(self) -> u32 {
        self.id
    }
}

/// What a feature can bring in and hold: a person, a vehicle.
pub(crate) trait Held: Sized {
    /// Its id.
    fn held_id(&self) -> u32;
    /// The simulation's list of these.
    fn list(sim: &mut Sim) -> &mut Vec<Self>;
    /// Marked to go: taken out of the town at its next tidy-up.
    fn go(&mut self);
    /// Whether it is marked to go.
    fn going(&self) -> bool;
}

impl Held for Human {
    fn held_id(&self) -> u32 {
        self.id
    }
    fn list(sim: &mut Sim) -> &mut Vec<Human> {
        &mut sim.humans
    }
    fn go(&mut self) {
        self.remove = true;
    }
    fn going(&self) -> bool {
        self.remove
    }
}

impl Held for Car {
    fn held_id(&self) -> u32 {
        self.id
    }
    fn list(sim: &mut Sim) -> &mut Vec<Car> {
        &mut sim.cars
    }
    fn go(&mut self) {
        self.dead = true;
    }
    fn going(&self) -> bool {
        self.dead
    }
}

impl Sim {
    /// Somebody, or a vehicle, the caller has made up itself is let into the town as it is
    /// (the id is the caller's to have chosen, or `Sim::id`), last in the list: the caller's own.
    pub(crate) fn bring<T: Held>(&mut self, it: T) -> Mine<T> {
        let id = it.held_id();
        T::list(self).push(it);
        Mine { id, of: PhantomData }
    }

    /// Somebody new of a kind stood at a point, dressed and given their dice as anybody the
    /// town makes is (`spawn_human`): the caller's own.
    pub(crate) fn bring_person(&mut self, kind: HKind, x: f32, z: f32) -> Mine<Human> {
        let i = self.spawn_human(kind, x, z);
        Mine { id: self.humans[i].id, of: PhantomData }
    }

    /// A new vehicle of a kind stood at a point facing a heading, in a colour, as any the town
    /// stands is (`spawn_car`: nobody in it, its brake on): the caller's own.
    pub(crate) fn bring_car(&mut self, kind: CarKind, x: f32, z: f32, h: f32, color: u32) -> Mine<Car> {
        let id = self.spawn_car(kind, x, z, h, color);
        Mine { id, of: PhantomData }
    }

    /// Somebody or something already about becomes the caller's own (a panda car while its
    /// constable is out of it, a man handed over), if still about.
    pub(crate) fn take_on<T: Held>(&mut self, id: u32) -> Option<Mine<T>> {
        T::list(self).iter().any(|t| t.held_id() == id).then_some(Mine { id, of: PhantomData })
    }

    /// The caller's own, to change, if still about.
    pub(crate) fn mine<T: Held>(&mut self, m: Mine<T>) -> Option<&mut T> {
        T::list(self).iter_mut().find(|t| t.held_id() == m.id)
    }

    /// The caller's own is sent off: gone from the town at its next tidy-up (a person at the end
    /// of the step, a vehicle when the dead ones are next cleared), if still about.
    pub(crate) fn send_off<T: Held>(&mut self, m: Mine<T>) {
        if let Some(t) = self.mine(m) {
            t.go();
        }
    }

    /// The caller's own are out of the town at once, with the tidy-up of their kind done now and
    /// not waited for (so whoever else was already marked to go has gone too): for a feature
    /// that sets its people or vehicles out again in the same breath.
    pub(crate) fn send_off_now<T: Held>(&mut self, ms: &[Mine<T>]) {
        for t in T::list(self).iter_mut() {
            if ms.iter().any(|m| m.id == t.held_id()) {
                t.go();
            }
        }
        T::list(self).retain(|t| !t.going());
    }

    /// The caller's own person with the town they walk in, to move them against its walls
    /// (`Sim::move_human`).
    pub(crate) fn mine_in_town(&mut self, m: Mine<Human>) -> Option<(&mut Human, &World)> {
        let h = self.humans.iter_mut().find(|h| h.id == m.id)?;
        Some((h, &self.world))
    }
}
