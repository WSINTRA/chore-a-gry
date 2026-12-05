//! Ladjo does not tire in a fight (the rule `bottle`; `harness/tasks/fight.md`, F21): while a
//! fight is on (a bout, a street fight not yet quiet, or squared up to a man) the player's wind
//! is kept full, whatever his punches, slips, guard and the body shots he takes cost him, so he
//! is never tired there and his punches keep their power and pace. The top of his wind (`wear.rs`)
//! is kept whole with it: wearing is for the men he fights. His head is not his wind: he is dazed
//! and put down as before. Opponents tire as they did. Out of a fight his wind is as it was.
//! A function of his fighter and one plain value: `fight.rs` says whether a fight is on.
use super::Fighter;
use crate::compare::{self, Rule};

/// His wind, kept full while a fight is on (with the rule `bottle`; else nothing happens).
pub(crate) fn keep(me: &mut Fighter, fighting: bool) {
    if fighting && compare::on(Rule::Bottle) {
        me.wind_top = 1.0;
        me.stamina = 1.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxing::{Move, Style};

    /// Thirty seconds of hooks in a fight leave him as fresh as the first, the rule on; with
    /// it off, or out of a fight, they tire him as they always did.
    #[test]
    fn he_does_not_tire_in_a_fight() {
        let swing = |fighting: bool| {
            let mut f = Fighter::new(Style::Ladjo);
            let mut least = 1.0f32;
            for _ in 0..(30 * 60) {
                f.throw(Move::Hook);
                f.tick(1.0 / 60.0);
                keep(&mut f, fighting);
                least = least.min(f.stamina);
            }
            (least, f.tired(), f.power())
        };
        compare::set(Rule::Bottle, true);
        let (least, tired, power) = swing(true);
        assert_eq!((least, tired), (1.0, false), "in a fight his wind is kept");
        assert_eq!(power, Style::Ladjo.spec().power, "and his punches keep their power");
        assert!(swing(false).1, "punching the air alone tires him");
        compare::set(Rule::Bottle, false);
        assert!(swing(true).1, "the rule off: a fight tires him");
        compare::set(Rule::Bottle, true);
    }
}
