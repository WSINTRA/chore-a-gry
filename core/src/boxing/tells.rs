//! Punches that can be read, and heard (task F6 of `harness/tasks/fight.md`; the rule `tells`).
//! An opponent's heavy punch (the cross, the hook, the body shot) lands a set number of frames
//! after it starts, by his style (`tune::Tells`: a boxer's 20, a brawler's 22, the big lad's
//! 26), long enough to be answered by sight; the time added is all wind-up, the hand's way out
//! as quick as the book has it. The player's punches, jabs and shoves are as they were. A man
//! whose punch was slipped is open longer. And three sounds: a breath out at the start of a
//! heavy wind-up, a swish for a punch that meets nothing, a scuff for a foot stepped as a blow
//! knocks a man back. Functions of a fighter and plain values: `Fighter::throw` asks
//! `wind_slower`, `contact::resolve` asks `slipped_open`, `fight.rs` sends the sounds.
use super::tune::TUNE;
use super::{step_beat, Fighter, Move, Style, WIND_UP};
use crate::compare::{self, Rule};

/// How much slower than the book the wind-up of `mv` is when a man of `style` throws it, so
/// that it lands when `Tells::frames` has it for his style (1: as the book, for the jab, the
/// shove, the player and the styles it names no time for). Not slower tired: that is
/// `Fighter::mv_slow`'s, on top.
pub(crate) fn wind_slower(style: Style, mv: Move) -> f32 {
    let Some(frames) = TUNE.tells.frames(style).filter(|_| mv.heavy()) else { return 1.0 };
    let book = mv.spec().hit * style.spec().pace;
    let (wind, out) = (book * WIND_UP, book * (1.0 - WIND_UP));
    // (a frame's slack under the time wanted: the punch has its moment on the step its clock
    // reaches it, not the step after)
    let want = (frames - 0.5) / 60.0;
    ((want - out) / wind).max(1.0)
}

/// How much slower the wind-up of the punch he starts now is (`Fighter::throw`): with the rule
/// `tells` off, not at all.
pub(crate) fn wind_up(style: Style, mv: Move) -> f32 {
    if compare::on(Rule::Tells) {
        wind_slower(style, mv)
    } else {
        1.0
    }
}

/// A man whose punch was slipped is open this long, seconds (`contact::resolve`).
pub(crate) fn slipped_open() -> f32 {
    if compare::on(Rule::Tells) {
        TUNE.tells.slipped_open
    } else {
        TUNE.rules.slipped_open
    }
}

/// He has started a heavy punch on this step (`Fighter::throw` set its clock to nothing, and
/// it has not run yet): the breath out of the wind-up is heard now, as loud as a man of `size`
/// (1 a man of the usual height) makes it. None with the rule off.
pub(crate) fn effort(f: &Fighter, size: f32) -> Option<f32> {
    let begun = f.mv.is_some_and(|m| m.heavy()) && f.mv_t == 0.0 && !f.mv_done;
    (begun && compare::on(Rule::Tells)).then(|| (TUNE.tells.effort_vol * size * size).min(1.0))
}

/// How loud the swish of a punch that met nothing is (none with the rule off).
pub(crate) fn swish() -> Option<f32> {
    compare::on(Rule::Tells).then_some(TUNE.tells.swish_vol)
}

/// A foot of the steps a blow knocks him back by (`Fighter::shuffle`, `feet`) has started on
/// this step, whose clock stood at `was` before it: how loud its scuff is (none if no foot
/// started, or with the rule off).
pub(crate) fn scuff(f: &Fighter, was: f32) -> Option<f32> {
    if !compare::on(Rule::Tells) || f.step_d < 0.02 || f.step_t >= f.step_len {
        return None;
    }
    let (_, gap) = step_beat(f.step_n);
    let started = (0..f.step_n.max(1)).any(|k| {
        let t0 = k as f32 * gap;
        was <= t0 && f.step_t > t0
    });
    started.then(|| (TUNE.tells.scuff_vol * (0.6 + f.step_d)).min(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// The frames from the step a man starts `mv` to the step it lands, fresh.
    fn frames_to_land(style: Style, mv: Move) -> u32 {
        let mut f = Fighter::hostile(style);
        assert!(f.throw(mv));
        for n in 1..120 {
            if f.tick(DT).is_some() {
                return n;
            }
        }
        panic!("{mv:?} never landed");
    }

    #[test]
    fn an_opponents_heavy_punch_lands_when_his_style_says_and_only_the_wind_up_is_longer() {
        compare::set(Rule::Tells, true);
        for (style, frames) in [(Style::Boxer, 20), (Style::Brawler, 22), (Style::BigLad, 26)] {
            for mv in [Move::Cross, Move::Hook, Move::Body] {
                assert_eq!(frames_to_land(style, mv), frames, "{style:?} {mv:?}");
                // the hand's way out takes the book's time
                let mut f = Fighter::hostile(style);
                f.throw(mv);
                let mut wound = 0;
                while f.mv_t < mv.spec().hit * WIND_UP {
                    f.tick(DT);
                    wound += 1;
                }
                // (what the other man reads, `box_foe_wind`: above nothing at least 14 frames
                // before it lands)
                let mut g = Fighter::hostile(style);
                g.throw(mv);
                let mut shown = 0;
                while g.tick(DT).is_none() {
                    shown += (g.winding() > 0.0) as u32;
                }
                assert!(shown >= 14, "{style:?} {mv:?}: shown {shown} frames");
                let out = frames - wound;
                let book = (mv.spec().hit * (1.0 - WIND_UP) * style.spec().pace / DT).round() as u32;
                assert!(out.abs_diff(book) <= 1, "{style:?} {mv:?}: out in {out} frames, the book's {book}");
            }
            // the jab and the shove as the book
            for mv in [Move::Jab, Move::Shove] {
                assert_eq!(wind_slower(style, mv), 1.0);
            }
        }
        // the player's own, and those it names no time for, as the book
        for style in [Style::Ladjo, Style::Coward, Style::Bystander] {
            for mv in [Move::Cross, Move::Hook, Move::Body] {
                assert_eq!(wind_slower(style, mv), 1.0, "{style:?}");
            }
        }
        compare::set(Rule::Tells, false);
        assert_eq!(wind_up(Style::BigLad, Move::Hook), 1.0);
        assert_eq!(slipped_open(), TUNE.rules.slipped_open);
        compare::set(Rule::Tells, true);
        assert_eq!(slipped_open(), 0.6);
    }

    #[test]
    fn the_wind_up_is_heard_once_and_each_step_of_a_knock_back_scuffs() {
        compare::set(Rule::Tells, true);
        let mut f = Fighter::hostile(Style::BigLad);
        f.throw(Move::Hook);
        assert!(effort(&f, 1.1).is_some_and(|v| v > TUNE.tells.effort_vol));
        f.tick(DT);
        assert!(effort(&f, 1.1).is_none(), "once, as it starts");
        let mut j = Fighter::hostile(Style::BigLad);
        j.throw(Move::Jab);
        assert!(effort(&j, 1.0).is_none(), "a jab has no wind-up");
        let mut g = Fighter::hostile(Style::Brawler);
        g.shuffle(0.5, (0.0, -1.0), 3);
        let mut scuffs = 0;
        for _ in 0..90 {
            let was = g.step_t;
            g.tick(DT);
            scuffs += scuff(&g, was).is_some() as usize;
        }
        assert_eq!(scuffs, 3, "a scuff a step");
        compare::set(Rule::Tells, false);
        f.throw(Move::Cross);
        assert!(effort(&f, 1.0).is_none() && swish().is_none());
        compare::set(Rule::Tells, true);
    }
}
