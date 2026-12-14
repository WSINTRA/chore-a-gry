//! The features' own things, kept with the world for them.
//!
//! A feature whose systems run inside the step (`Systems::steps`: a ride beside a trap's
//! driver, the lads on the recs) cannot keep its state in the shell as the eggs and the farms'
//! vehicles do: the step reaches only the simulation, and the rest of the step calls the
//! feature in the middle of itself (F at a trap, the traffic's driver asking whether to pull
//! up). So the simulation keeps the feature's state for it without knowing what it is: one
//! value of each type, the feature's own struct, private to the feature's file, made when it
//! is first asked for. The simulation has no field and no method named for the feature, and
//! cannot see into what it keeps; the feature's file is the only one that can name the type.
//!
//! ```ignore
//! fn rides(s: &mut Sim) -> &mut Rides { s.parts.own() }
//! ```
//!
//! A feature with more than a line or two to do takes its state out for as long as it works
//! on it beside the simulation, and puts it back (`lend`, `back`: `scramblers.rs`'s `with`):
//! its code is then methods of its own type that are handed the simulation, not methods of
//! the simulation. Asking for a part while it is out is a mistake in the feature: the tests and a
//! debug build stop there (`kept`); the game as shipped does not stop for it, and the asker
//! is given an empty one that is dropped when the real one comes back, as when a feature's
//! state was a field taken out with `mem::take`.
//!
//! Nothing here is saved: a game loaded starts each of them afresh, as before.
use std::any::{Any, TypeId};
use std::collections::HashMap;

/// What the features keep with the world (`Sim::parts`).
#[derive(Default)]
pub struct Parts {
    of: HashMap<TypeId, Box<dyn Any>>,
    /// The types taken out (`lend`) and not yet put back.
    out: Vec<TypeId>,
}

impl Parts {
    /// The feature's own `T`, to change: made (`Default`) the first time it is asked for.
    pub(crate) fn own<T: Default + 'static>(&mut self) -> &mut T {
        self.kept::<T>();
        self.of.entry(TypeId::of::<T>()).or_insert_with(|| Box::new(T::default())).downcast_mut().expect("a part is kept under its own type")
    }

    /// The feature's own `T`, to read: none if it has not been made yet (nothing has happened
    /// in it: read it as `T::default()`).
    pub(crate) fn get<T: 'static>(&self) -> Option<&T> {
        self.kept::<T>();
        self.of.get(&TypeId::of::<T>()).and_then(|b| b.downcast_ref())
    }

    /// The feature's own `T` taken out (made if it was not there), for the feature to work on
    /// beside the simulation; `back` puts it back.
    pub(crate) fn lend<T: Default + 'static>(&mut self) -> Box<T> {
        self.kept::<T>();
        self.out.push(TypeId::of::<T>());
        match self.of.remove(&TypeId::of::<T>()) {
            Some(b) => b.downcast().expect("a part is kept under its own type"),
            None => Box::default(),
        }
    }

    /// What `lend` took out, put back.
    pub(crate) fn back<T: 'static>(&mut self, t: Box<T>) {
        self.out.retain(|id| *id != TypeId::of::<T>());
        self.of.insert(TypeId::of::<T>(), t);
    }

    /// Stops the tests and a debug build if `T` is out: whoever asks is given a new, empty one
    /// beside the real one (`own`, `lend`) or none (`get`), and `back` then puts the real one
    /// over it. Not in the shipped game: a player's game is not stopped for it. (The tests are
    /// built for release, so `debug_assert!` alone would not check them.)
    fn kept<T: 'static>(&self) {
        if cfg!(any(test, debug_assertions)) {
            assert!(!self.out.contains(&TypeId::of::<T>()), "{} is asked for while its feature has it out (`Parts::lend`)", std::any::type_name::<T>());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A part is made when first asked for, kept, and each type is its own.
    #[test]
    fn a_part_is_made_once_and_kept_by_its_type() {
        #[derive(Default, PartialEq, Debug)]
        struct A(u32);
        #[derive(Default, PartialEq, Debug)]
        struct B(u32);
        let mut p = Parts::default();
        assert!(p.get::<A>().is_none());
        p.own::<A>().0 = 3;
        p.own::<B>().0 += 1;
        assert_eq!((p.get::<A>(), p.get::<B>()), (Some(&A(3)), Some(&B(1))));
        // taken out, worked on and put back
        let mut a = p.lend::<A>();
        a.0 += 1;
        assert_eq!(p.get::<B>(), Some(&B(1)));
        p.back(a);
        assert_eq!(p.get::<A>(), Some(&A(4)));
    }
}
