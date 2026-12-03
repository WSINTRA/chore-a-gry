//! An opponent's head (task F5 of `harness/tasks/fight.md`): what a man whose turn it is does
//! when he thinks (`think`: a punch of his own, picked by his style and what he has seen of the
//! other man), and how he answers a punch thrown at him (`watch`: he takes it in a moment after
//! it starts, as long as a man of his sort needs, and only then is it slipped or his hands
//! brought up; one that lands sooner was too quick for him). Functions of the two fighters,
//! the fight's dice and what `fight.rs` gathers of the moment (`Geom`); nothing of the
//! simulation. With the rule `react` off, `think` is the dice at his think and nothing else,
//! as it was.
use super::tune::TUNE;
use super::{Fighter, Move, Style};
use crate::math::Rng;

/// What a fighter whose turn it is is given of the moment.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Geom {
    /// How far off the other man is, middle to middle, metres.
    pub(crate) d: f32,
    /// The other man is in front of him (within the arc a punch lands in).
    pub(crate) in_front: bool,
    /// He is where the camera sees him; if not, the way round the other man that brings him
    /// into view soonest (`round`: his strafe, 1 or -1).
    pub(crate) in_view: bool,
    pub(crate) round: f32,
    /// No other man's punch has landed on the other man in the last half second.
    pub(crate) quiet: bool,
}

/// What a fighter has in his head of the punch coming at him.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Mind {
    /// The clock of the other man's punch when last he looked (under 0: none on its way).
    was: f32,
    /// The punch on its way that he has yet to take in, and the seconds until he has.
    seen: Option<f32>,
}

impl Default for Mind {
    fn default() -> Self {
        Mind { was: -1.0, seen: None }
    }
}

/// He has thought (`fight.rs`, every `StyleSpec::think` or so of his turn): with the rule
/// `react` off (`react` false), out of the way of a blow he sees coming or his guard up, by the
/// dice, else a punch of his own. With it on a blow coming is `watch`'s, and he starts no
/// punch from where the camera does not see him (he goes round into view) or on the heels of
/// another man's that landed.
pub(crate) fn think(f: &mut Fighter, me: &Fighter, rng: &mut Rng, g: &Geom, react: bool) {
    let coming = me.mv.filter(|m| !me.mv_done && g.d < m.spec().reach + 0.15);
    let r = rng.f();
    if let (Some(mv), true) = (coming, f.free()) {
        if !react {
            // he sees it coming: out of the way of it if he is that sort, or his hands up
            answer(f, mv, rng, r);
        }
    } else if f.free() && !f.resting && f.block_t <= 0.0 {
        if react && !g.in_view {
            f.strafe = g.round;
            f.strafe_t = f.strafe_t.max(TUNE.react.round);
        } else if !react || g.quiet {
            attack(f, me, rng, r, g.d);
        }
    }
}

/// Every step of his turn (the rule `react`), whatever he is doing: the other man's punch,
/// from the step it starts within its reach of him and in front of him, is taken in once,
/// after a time drawn for his style (longer tired, longer rocked), and answered then by his
/// `slip` and `block` chances, or on the first step after that he is free to; if it has
/// landed by then, or gone, it was too quick. A second jab inside two seconds has a
/// boxer hold his guard up for a while: a jab is too quick to answer one at a time.
pub(crate) fn watch(f: &mut Fighter, me: &Fighter, rng: &mut Rng, g: &Geom, dt: f32) {
    let on_its_way = me.mv.filter(|_| !me.mv_done);
    let started = on_its_way.is_some() && (f.mind.was < 0.0 || me.mv_t < f.mind.was);
    f.mind.was = if on_its_way.is_some() { me.mv_t } else { -1.0 };
    let Some(mv) = on_its_way else {
        f.mind.seen = None;
        return;
    };
    let t = &TUNE.react;
    if started {
        f.mind.seen = None;
        if g.d < mv.spec().reach + 0.15 && g.in_front {
            if mv == Move::Jab {
                if f.saw_jab > 0.0 && matches!(f.style, Style::Boxer | Style::Ladjo) {
                    f.block_t = f.block_t.max(t.jab_guard);
                }
                f.saw_jab = t.jab_seen;
            }
            let (lo, hi) = t.delay(f.style);
            let slow = if f.tired() { t.tired } else { 1.0 } * if f.daze > 0.5 { t.dazed } else { 1.0 };
            // (from when it started, if he has only now looked up)
            f.mind.seen = Some((rng.range(lo, hi) * slow - me.mv_t).max(0.0));
        }
    }
    if let Some(left) = f.mind.seen {
        let left = left - dt;
        if left > 0.0 {
            f.mind.seen = Some(left);
        } else if f.free() {
            f.mind.seen = None;
            let r = rng.f();
            answer(f, mv, rng, r);
        } else {
            // he has seen it and cannot move yet (rocked, stepping back, his own hand out):
            // the first step he can, if it is still on its way
            f.mind.seen = Some(0.0);
        }
    }
}

/// A blow he has seen coming: out of the way of it if he is that sort (the dice `r`), or his
/// hands up.
fn answer(f: &mut Fighter, mv: Move, rng: &mut Rng, r: f32) {
    let st = f.style.spec();
    if r < st.slip && !f.tired() {
        let kind = match mv {
            Move::Hook => 3,
            Move::Body | Move::Shove => 0,
            _ => {
                if rng.chance(0.5) { 1 } else { 2 }
            }
        };
        if kind == 0 {
            f.block_t = 0.5;
        } else {
            f.evade(kind);
        }
    } else if r < st.slip + st.block {
        f.block_t = 0.6;
    }
}

/// A punch of his own, by what he has seen of the other man (`me`) and his style (the dice
/// `r`), thrown if the other man `d` off is in its reach.
fn attack(f: &mut Fighter, me: &Fighter, rng: &mut Rng, r: f32, d: f32) {
    let open = me.whiff > 0.0 || me.stagger > 0.0 || me.broken > 0.0;
    let pick = if let Some(m) = f.follow.take() {
        m
    } else if open {
        if r < 0.6 { Move::Cross } else { Move::Hook }
    } else if me.block || f.saw_block > 1.2 {
        // he reads a high guard: under it, or push it about, or round the side
        if r < 0.5 { Move::Body } else if r < 0.75 { Move::Shove } else { Move::Hook }
    } else if f.saw_slip > 0.0 {
        if r < 0.5 { Move::Hook } else { Move::Body }
    } else {
        match f.style {
            Style::Boxer | Style::Ladjo => {
                if r < 0.55 {
                    if rng.chance(0.5) {
                        f.follow = Some(Move::Cross);
                    }
                    Move::Jab
                } else if r < 0.8 {
                    Move::Cross
                } else {
                    Move::Body
                }
            }
            Style::Brawler => {
                if r < 0.45 { Move::Hook } else if r < 0.8 { Move::Cross } else if r < 0.9 { Move::Jab } else { Move::Shove }
            }
            Style::BigLad => {
                if r < 0.4 { Move::Cross } else if r < 0.65 { Move::Hook } else if r < 0.9 { Move::Shove } else { Move::Body }
            }
            _ => {
                if r < 0.7 { Move::Jab } else { Move::Shove }
            }
        }
    };
    // the brawler swings from a shade too far off; the others wait for the range
    let slack = if f.style == Style::Brawler { 0.1 } else { -0.04 };
    if d <= pick.spec().reach + slack {
        f.throw(pick);
    } else if d <= Move::Jab.spec().reach - 0.04 && f.style != Style::BigLad {
        f.throw(Move::Jab);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn geom(d: f32) -> Geom {
        Geom { d, in_front: true, in_view: true, round: 1.0, quiet: true }
    }

    /// The player throws `mv` at a man of `style` stood `d` off whose turn it is, `n` times,
    /// each at a fresh man: how many were slipped (he was in the safe part of a slip at its
    /// moment), how many met his guard, and how many slips were begun at all.
    fn thrown(style: Style, mv: Move, d: f32, n: usize, seed: u32) -> (usize, usize, usize) {
        let mut rng = Rng::named(seed, "mind");
        let (mut slipped, mut guarded, mut slips) = (0, 0, 0);
        for _ in 0..n {
            let mut me = Fighter::hostile(Style::Ladjo);
            let mut f = Fighter::hostile(style);
            let g = geom(d);
            // (he has been watching a while: nothing on its way)
            watch(&mut f, &me, &mut rng, &g, DT);
            assert!(me.throw(mv));
            for _ in 0..60 {
                watch(&mut f, &me, &mut rng, &g, DT);
                f.block = f.block_t > 0.0;
                f.block_t = (f.block_t - DT).max(0.0);
                f.tick(DT);
                if me.tick(DT).is_some() {
                    slips += (f.slip != 0) as usize;
                    slipped += f.slipping() as usize;
                    guarded += (f.block && !f.slipping()) as usize;
                    break;
                }
            }
        }
        (slipped, guarded, slips)
    }

    #[test]
    fn a_jab_is_too_quick_to_slip_once_it_has_started() {
        for style in [Style::Boxer, Style::Ladjo, Style::Brawler, Style::Coward, Style::BigLad] {
            let (slipped, _, slips) = thrown(style, Move::Jab, 1.0, 2000, 11);
            assert_eq!((slipped, slips), (0, 0), "{style:?}: of 2,000 jabs none is slipped by a slip started after the jab");
        }
    }

    #[test]
    fn a_boxer_slips_about_half_the_crosses_thrown_from_the_far_edge_and_a_big_lad_none() {
        let far = Move::Cross.spec().reach - 0.01;
        let (slipped, _, _) = thrown(Style::Boxer, Move::Cross, far, 2000, 3);
        assert!((800..=1100).contains(&slipped), "a boxer slips 40 to 55% of crosses from the far edge: {slipped} of 2000");
        let (jabs, _, _) = thrown(Style::Boxer, Move::Jab, Move::Jab.spec().reach - 0.01, 2000, 5);
        assert!(jabs < 300, "and under 15% of jabs: {jabs} of 2000");
        for mv in [Move::Jab, Move::Cross, Move::Hook, Move::Body] {
            let (slipped, _, slips) = thrown(Style::BigLad, mv, 1.0, 2000, 9);
            assert_eq!((slipped, slips), (0, 0), "a big lad never slips ({mv:?})");
        }
        // the slower men get their hands up to the slow punches, not to a cross
        let (_, guarded, _) = thrown(Style::BigLad, Move::Hook, 1.0, 2000, 13);
        let (_, crossed, _) = thrown(Style::BigLad, Move::Cross, 1.0, 2000, 13);
        assert!(guarded >= crossed, "a hook is slow enough for more of them than a cross: {guarded} against {crossed}");
    }

    /// One out of his reach, or behind him, is not his to answer; a man tired or rocked takes
    /// longer; and the second jab inside two seconds puts a boxer's guard up, not a brawler's.
    #[test]
    fn what_he_takes_in_and_how_long_it_takes_him() {
        let mut rng = Rng::named(1, "mind2");
        let me = { let mut m = Fighter::hostile(Style::Ladjo); m.throw(Move::Cross); m };
        for g in [Geom { d: 1.7, ..geom(1.0) }, Geom { in_front: false, ..geom(1.0) }] {
            let mut f = Fighter::hostile(Style::Boxer);
            watch(&mut f, &me, &mut rng, &g, DT);
            assert!(f.mind.seen.is_none(), "{g:?}");
        }
        let seen = |f: &mut Fighter, rng: &mut Rng| { watch(f, &me, rng, &geom(1.0), DT); f.mind.seen.unwrap() + DT };
        let (lo, hi) = TUNE.react.delay(Style::Brawler);
        let mut f = Fighter::hostile(Style::Brawler);
        let fresh = seen(&mut f, &mut rng);
        assert!(fresh >= lo && fresh <= hi, "{fresh}");
        let mut f = Fighter::hostile(Style::Brawler);
        f.stamina = 0.05;
        f.daze = 0.6;
        let slow = seen(&mut f, &mut rng);
        assert!(slow >= lo * TUNE.react.tired * TUNE.react.dazed - 1e-4, "tired and rocked: {slow}");
        // jabs
        for (style, up) in [(Style::Boxer, true), (Style::Brawler, false)] {
            let mut f = Fighter::hostile(style);
            let mut me = Fighter::hostile(Style::Ladjo);
            for k in 0..2 {
                assert!(me.throw(Move::Jab));
                while me.mv.is_some() {
                    watch(&mut f, &me, &mut rng, &geom(1.0), DT);
                    f.tick(DT);
                    me.tick(DT);
                }
                watch(&mut f, &me, &mut rng, &geom(1.0), DT);
                assert_eq!(f.block_t > 0.5, up && k == 1, "{style:?} after jab {}", k + 1);
            }
        }
    }

    /// Rocked by the last blow while the next is on its way, he has still seen it: the time he
    /// needs runs from when it started, and he answers on the first step he can move, if it
    /// has not landed. (Else a man hit clean could answer nothing that followed: each blow
    /// left him no time for the next, to the floor.)
    #[test]
    fn he_sees_the_next_one_while_he_is_rocked_by_the_last() {
        let mut rng = Rng::named(2, "mind3");
        let mut answered = 0;
        for _ in 0..200 {
            let mut me = Fighter::hostile(Style::Ladjo);
            let mut f = Fighter::hostile(Style::Boxer);
            f.stagger = 0.2;
            assert!(me.throw(Move::Hook));
            let mut landed = false;
            for k in 0..40 {
                // (staggered, he is not looked at for the first few steps of it either)
                if k >= 3 {
                    watch(&mut f, &me, &mut rng, &geom(1.0), DT);
                }
                assert!(f.free() || (f.slip == 0 && f.block_t == 0.0) || f.stagger <= 0.0, "nothing while he cannot move");
                f.tick(DT);
                if me.tick(DT).is_some() {
                    landed = true;
                    break;
                }
            }
            assert!(landed);
            answered += (f.slip != 0 || f.block_t > 0.0) as usize;
        }
        // (a boxer slips half and guards a third of what he answers)
        assert!(answered > 140, "a hook is slow enough to answer once he has his feet: {answered} of 200");
    }

    /// With the rule on he starts no punch from out of the camera's view (he goes round), nor
    /// on the heels of another man's that landed; with it off, and in view with nothing just
    /// landed, he throws what he always threw: the same dice give the same punch.
    #[test]
    fn he_waits_to_be_seen_and_for_the_other_mans_blow_to_be_over() {
        let me = Fighter::hostile(Style::Ladjo);
        let throws = |g: Geom, react: bool| {
            let mut rng = Rng::named(4, "mind4");
            let mut f = Fighter::hostile(Style::Brawler);
            f.strafe = -1.0;
            think(&mut f, &me, &mut rng, &g, react);
            (f.mv, f.strafe, rng.f())
        };
        let was = throws(geom(1.0), false);
        assert!(was.0.is_some());
        assert_eq!(throws(geom(1.0), true), was, "the picking of punches is moved, not altered");
        assert_eq!(throws(Geom { in_view: false, quiet: false, ..geom(1.0) }, false), was, "off, neither rule is asked");
        let unseen = throws(Geom { in_view: false, round: 1.0, ..geom(1.0) }, true);
        assert_eq!((unseen.0, unseen.1), (None, 1.0), "out of view: no punch, and round into it");
        assert_eq!(throws(Geom { quiet: false, ..geom(1.0) }, true).0, None, "another man's has just landed");
    }
}
