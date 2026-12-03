//! The features' own things, kept with the world for them.
//!
//! A feature whose systems run inside the step (`feature::STEPS`: a ride beside a trap's
//! driver, the lads on the recs) cannot keep its state in the shell as the eggs and the farms'
//! vehicles do: the step reaches only the simulation, and the rest of the step calls the
//! feature in the middle of itself (F at a trap, the traffic's driver asking whether to pull
//! up). So the simulation keeps the feature's state for it without knowing what it is: one
//! value of each type, the feature's own struct, private to the feature's file, made when it
//! is first asked for. The simulation has no field and no method named for the feature, and
//! cannot see into what it keeps; the feature's file is the only one that can name the type.
//!
//!     fn rides(s: &mut Sim) -> &mut Rides { s.parts.own() }
//!
//! Nothing here is saved: a game loaded starts each of them afresh, as before.
use std::any::{Any, TypeId};
use std::collections::HashMap;

/// What the features keep with the world (`Sim::parts`).
#[derive(Default)]
pub(crate) struct Parts {
    of: HashMap<TypeId, Box<dyn Any>>,
}

impl Parts {
    /// The feature's own `T`, to change: made (`Default`) the first time it is asked for.
    pub(crate) fn own<T: Default + 'static>(&mut self) -> &mut T {
        self.of.entry(TypeId::of::<T>()).or_insert_with(|| Box::new(T::default())).downcast_mut().expect("a part is kept under its own type")
    }

    /// The feature's own `T`, to read: none if it has not been made yet (nothing has happened
    /// in it: read it as `T::default()`).
    pub(crate) fn get<T: 'static>(&self) -> Option<&T> {
        self.of.get(&TypeId::of::<T>()).and_then(|b| b.downcast_ref())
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
    }
}
