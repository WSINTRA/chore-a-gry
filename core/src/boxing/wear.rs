//! A fight that wears (task F13 of `harness/tasks/fight.md`; the rule `wear`): a man's wind
//! comes back no higher than a top (`Fighter::wind_top`, 1 fresh), which the fight wears down:
//! a body shot taken, a punch of his own that met nothing or was slipped, one on a guard, a
//! knockdown; never under `Wear::least`, and whole again when the fight is over. And a man rocked
//! past a half punches softer. The body shows a low top by what it already shows of a man out
//! of wind (the tired pose is his wind over a half: a low top keeps him in it). Functions of a
//! fighter and plain values: `contact.rs` and `fight.rs` say what happened, `Fighter::tick`
//! keeps his wind under the top, `Fighter::power` asks `rocked`.
use super::tune::TUNE;
use super::Fighter;
use crate::compare::{self, Rule};

/// What wears a man's top.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Worn {
    /// He took a body shot of this power (the thrower's `power()`).
    Body(f32),
    /// His own punch, of this cost in wind (what it took to throw), met nothing or was slipped.
    Missed(f32),
    /// His own punch, of this cost, was blocked.
    Blocked(f32),
    /// He was put on the floor.
    Down,
}

/// Something wore him (with the rule `wear` off, nothing happens).
pub(crate) fn wear(f: &mut Fighter, what: Worn) {
    if !compare::on(Rule::Wear) {
        return;
    }
    let w = &TUNE.wear;
    let by = match what {
        Worn::Body(power) => w.body * power,
        Worn::Missed(cost) => w.missed * cost,
        Worn::Blocked(cost) => w.blocked * cost,
        Worn::Down => w.down,
    };
    f.wind_top = (f.wind_top - by).max(w.least).min(f.wind_top);
    f.stamina = f.stamina.min(f.wind_top);
}

/// The fight is over (the bout has ended, the street has been quiet): his top is whole again.
pub(crate) fn rested(f: &mut Fighter) {
    f.wind_top = 1.0;
}

/// What his punches are worth for how rocked he is, as a factor: 1 up to a half of daze, then
/// down by `Wear::rocked` at a daze of 1 (1 with the rule off).
pub(crate) fn rocked(f: &Fighter) -> f32 {
    if !compare::on(Rule::Wear) {
        return 1.0;
    }
    1.0 - TUNE.wear.rocked * ((f.daze - 0.5) / 0.5).clamp(0.0, 1.0)
}

/// The wind a punch of `mv` cost him to throw (`Fighter::throw`).
pub(crate) fn cost(f: &Fighter, mv: super::Move) -> f32 {
    mv.spec().stamina * f.style.spec().cost
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxing::{Move, Style};

    #[test]
    fn misses_and_body_shots_wear_his_top_and_landed_punches_do_not() {
        compare::set(Rule::Wear, true);
        // thirty hooks that miss
        let mut f = Fighter::hostile(Style::Brawler);
        for _ in 0..30 {
            let c = cost(&f, Move::Hook);
            wear(&mut f, Worn::Missed(c));
        }
        assert!(f.wind_top < 0.7, "thirty missed hooks: {}", f.wind_top);
        assert!(f.wind_top >= TUNE.wear.least);
        assert!(f.stamina <= f.wind_top);
        // ten that land: nothing worn
        let mut g = Fighter::hostile(Style::Brawler);
        let mut v = Fighter::hostile(Style::Boxer);
        for _ in 0..10 {
            g.mv = None;
            g.whiff = 0.0;
            assert!(g.throw(Move::Hook) || g.stamina < 0.2);
            v.block = false;
            v.slip = 0;
            crate::boxing::contact::land(&mut g, &mut v, Move::Hook, 1.0, crate::boxing::contact::Side::Theirs);
            v.daze = 0.0;
            g.stamina = 1.0;
        }
        assert_eq!(g.wind_top, 1.0, "ten landed hooks wear nothing");
        // a body shot and a knockdown wear it; it is whole when the fight is over
        let mut h = Fighter::hostile(Style::Boxer);
        wear(&mut h, Worn::Body(1.0));
        wear(&mut h, Worn::Down);
        assert!((h.wind_top - (1.0 - TUNE.wear.body - TUNE.wear.down)).abs() < 1e-5);
        rested(&mut h);
        assert_eq!(h.wind_top, 1.0);
        // his wind does not come back over the top
        h.wind_top = 0.6;
        h.stamina = 0.5;
        for _ in 0..600 {
            h.tick(1.0 / 60.0);
        }
        assert!((h.stamina - 0.6).abs() < 1e-5, "{}", h.stamina);
        // off: nothing is worn and a rocked man punches as hard
        compare::set(Rule::Wear, false);
        let mut k = Fighter::hostile(Style::Boxer);
        wear(&mut k, Worn::Down);
        k.daze = 0.9;
        assert_eq!((k.wind_top, rocked(&k)), (1.0, 1.0));
        compare::set(Rule::Wear, true);
        assert!((rocked(&k) - (1.0 - TUNE.wear.rocked * 0.8)).abs() < 1e-5);
        k.daze = 0.4;
        assert_eq!(rocked(&k), 1.0, "a man not yet rocked past a half punches as hard");
    }
}
