//! The simulation's dice: a stream for each subsystem, each from the game's seed and its name,
//! so that a draw more or fewer in one leaves every other's as it was; and one entity's dice at
//! one moment (`Rngs::key`), for a draw whose order among the others is incidental. (The strays
//! keep theirs in `Strays`, told the seed, `Event::Seeded`; the sheep each their own, the effects theirs in `fx::Effects`.)
use super::Sim;
use crate::math::Rng;

pub(crate) struct Rngs {
    seed: u32,
    /// Cars on the road: where they come on, what they are, the turns they take.
    pub(crate) traffic: Rng,
    /// Cars left at the kerb when a cell comes in.
    pub(crate) parked: Rng,
    /// People on the pavements: where they come on.
    pub(crate) peds: Rng,
    /// Officers and their cars: who is sent, their shots, their turns after him.
    pub(crate) police: Rng,
    /// The crowds at places (`crowd.rs`).
    pub(crate) crowd: Rng,
    /// Mallone's lads (`gang.rs`).
    pub(crate) gang: Rng,
    /// Fights (`fight.rs`).
    pub(crate) fight: Rng,
    /// The horses and the coursing (`animals.rs`).
    pub(crate) animals: Rng,
    /// The bus (`bus.rs`).
    pub(crate) bus: Rng,
    /// What is thrown about: bodies falling, a gun's spread, props sent spinning.
    pub(crate) fx: Rng,
}

impl Rngs {
    pub(crate) fn new(seed: u32) -> Self {
        let n = |name| Rng::named(seed, name);
        Rngs {
            seed,
            traffic: n("traffic"),
            parked: n("parked"),
            peds: n("peds"),
            police: n("police"),
            crowd: n("crowd"),
            gang: n("gang"),
            fight: n("fight"),
            animals: n("animals"),
            bus: n("bus"),
            fx: n("fx"),
        }
    }

    /// Entity `id`'s dice at game time `t` (a frame's), for the draw `salt` names.
    pub(crate) fn key(&self, id: u32, t: f32, salt: u32) -> Rng {
        Rng::keyed(self.seed, id, t.to_bits(), salt)
    }
}

impl Sim {
    /// Every stream from `seed` (`Sim::new`, the harness's `seed`), and whoever keeps dice of
    /// their own is told it.
    pub(crate) fn reseed(&mut self, seed: u32) {
        self.rngs = Rngs::new(seed);
        self.tell(super::Event::Seeded(seed));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each stream is its own: the same name and seed give the same numbers, another name or
    /// seed others, and drawing from one leaves the rest; one entity's dice hang on nothing else.
    #[test]
    fn each_stream_is_its_own() {
        let (mut a, b) = (Rngs::new(7), Rngs::new(7));
        assert_eq!(a.traffic.0, b.traffic.0);
        assert_ne!(a.traffic.0, a.peds.0);
        assert_ne!(a.traffic.0, Rngs::new(8).traffic.0);
        for _ in 0..10 {
            a.crowd.f();
        }
        assert_eq!((a.traffic.f(), a.police.f()), (Rngs::new(7).traffic.f(), Rngs::new(7).police.f()));
        assert_eq!(a.key(3, 1.5, 9).f(), b.key(3, 1.5, 9).f());
        assert_ne!(a.key(3, 1.5, 9).f(), a.key(4, 1.5, 9).f());
        assert_ne!(a.key(3, 1.5, 9).f(), a.key(3, 1.5 + 1.0 / 60.0, 9).f());
    }
}
