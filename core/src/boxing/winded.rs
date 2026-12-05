//! A winded man is easier to hurt (the rule `winded`; `harness/tasks/fight.md`, F23): a man the
//! player's punch lands on while he is out of wind takes more daze from it, a glancing blow as a
//! clean one: from his wind's `Winded::from` down (where the tired pose begins to show it) more
//! and more, `Winded::most` times as much at the tired line (`TIRED`) and under it. And a glancing
//! blow puts off the clearing of his head as a clean one does (`Fighter::since_hit`: nothing for
//! two seconds after it); and the head of a man fighting the player does not clear while he is
//! out of wind (under the tired line, or backing off until he has it back: `Fighter::resting`).
//! Functions of a fighter: `contact.rs` asks them.
use super::tune::TUNE;
use super::{Fighter, TIRED};
use crate::compare::{self, Rule};

/// What the daze of the player's punch landing on `vic` is multiplied by: 1 while his wind is
/// over `Winded::from` (where his body starts to show it: the tired pose), rising to
/// `Winded::most` at the tired line and under it (1 with the rule off).
pub(crate) fn by(vic: &Fighter) -> f32 {
    if !compare::on(Rule::Winded) {
        return 1.0;
    }
    let w = &TUNE.winded;
    let u = ((w.from - vic.stamina) / (w.from - TIRED)).clamp(0.0, 1.0);
    1.0 + (w.most - 1.0) * u
}

/// Whether his head may clear just now (`Fighter::tick`): not while a man fighting the player is
/// out of wind (under the tired line, or backing off until he has his wind back), with the rule.
pub(crate) fn clears(f: &Fighter) -> bool {
    !(compare::on(Rule::Winded) && (f.hostile || f.bout) && (f.tired() || f.resting))
}

/// A glancing blow has landed on him: his head's clearing starts again from it (with the rule).
pub(crate) fn glanced(vic: &mut Fighter) {
    if compare::on(Rule::Winded) {
        vic.since_hit = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxing::contact::{land, land_at, Contact, Outcome, Quality, Side};
    use crate::boxing::{Move, Style};

    fn open(style: Style) -> Fighter {
        let mut v = Fighter::hostile(style);
        v.block = false;
        v.slip = 0;
        v
    }

    /// The same hook on a fresh man and on a blown one: the blown one takes `Winded::most` times
    /// the daze, one half way down from `Winded::from` half as much more; on the player, or with
    /// the rule off, the same.
    #[test]
    fn a_winded_man_takes_more_daze() {
        compare::set(Rule::Winded, true);
        let daze = |v: &mut Fighter, side: Side| {
            let mut a = Fighter::hostile(Style::Brawler);
            match land(&mut a, v, Move::Hook, 1.0, side).outcome {
                Outcome::Clean { daze, .. } => daze,
                o => panic!("{o:?}"),
            }
        };
        let fresh = daze(&mut open(Style::BigLad), Side::His);
        let mut blown = open(Style::BigLad);
        blown.stamina = TIRED * 0.5;
        let winded = daze(&mut blown, Side::His);
        assert!((winded - fresh * TUNE.winded.most).abs() < 1e-5, "{winded} against {fresh}");
        let mut half = open(Style::BigLad);
        half.stamina = (TUNE.winded.from + TIRED) * 0.5;
        let between = daze(&mut half, Side::His);
        assert!((between - fresh * (1.0 + TUNE.winded.most) * 0.5).abs() < 1e-5, "half way: {between} against {fresh}");
        let mut fair = open(Style::BigLad);
        fair.stamina = TUNE.winded.from + 0.01;
        assert!((daze(&mut fair, Side::His) - fresh).abs() < 1e-5, "with his wind over `from`: as fresh");
        let mut me = open(Style::Ladjo);
        me.stamina = TIRED * 0.5;
        let on_him = daze(&mut me, Side::Theirs);
        assert!((on_him - daze(&mut open(Style::Ladjo), Side::Theirs)).abs() < 1e-5, "the player is not his opponent");
        compare::set(Rule::Winded, false);
        let mut blown = open(Style::BigLad);
        blown.stamina = TIRED * 0.5;
        assert!((daze(&mut blown, Side::His) - fresh).abs() < 1e-5, "off: as it was");
        compare::set(Rule::Winded, true);
    }

    /// A blown opponent's head does not clear until he has his wind back; the player's, a fresh
    /// man's, or any with the rule off, clears as before.
    #[test]
    fn a_blown_mans_head_does_not_clear() {
        compare::set(Rule::Winded, true);
        let run = |f: &mut Fighter| {
            f.daze = 0.5;
            f.since_hit = 5.0;
            f.up = false;
            for _ in 0..60 {
                f.tick(1.0 / 60.0);
            }
            f.daze
        };
        let mut blown = Fighter::hostile(Style::BigLad);
        blown.stamina = 0.0;
        assert_eq!(run(&mut blown), 0.5, "out of wind: his head stays as it is");
        let mut resting = Fighter::hostile(Style::BigLad);
        resting.stamina = 0.4;
        resting.resting = true;
        assert_eq!(run(&mut resting), 0.5, "backing off for his wind: the same");
        assert!(run(&mut Fighter::hostile(Style::BigLad)) < 0.5, "with his wind, it clears");
        let mut me = Fighter::new(Style::Ladjo);
        me.stamina = 0.0;
        assert!(run(&mut me) < 0.5, "the player's clears");
        compare::set(Rule::Winded, false);
        let mut off = Fighter::hostile(Style::BigLad);
        off.stamina = 0.0;
        assert!(run(&mut off) < 0.5, "off: as before");
        compare::set(Rule::Winded, true);
    }

    /// A glancing blow starts the two seconds before his head clears again (the rule off: it
    /// does not).
    #[test]
    fn a_glancing_blow_keeps_his_head_from_clearing() {
        let glance = Quality { contact: Contact::Glancing, worth: 0.6 };
        compare::set(Rule::Winded, true);
        let mut v = open(Style::BigLad);
        v.since_hit = 5.0;
        land_at(&mut Fighter::hostile(Style::Ladjo), &mut v, Move::Jab, 1.0, Side::His, glance);
        assert_eq!(v.since_hit, 0.0);
        compare::set(Rule::Winded, false);
        let mut w = open(Style::BigLad);
        w.since_hit = 5.0;
        land_at(&mut Fighter::hostile(Style::Ladjo), &mut w, Move::Jab, 1.0, Side::His, glance);
        assert_eq!(w.since_hit, 5.0);
        compare::set(Rule::Winded, true);
    }
}
