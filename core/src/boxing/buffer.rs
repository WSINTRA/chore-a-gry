//! A press is remembered (task F3 of `harness/tasks/fight.md`): what the player last asked of
//! his hands or his head while he could not do it (a punch still on its way out or back, a
//! slip, a stagger, a stumble, the moment after a miss) is kept a few frames and done on the
//! first step he is free. A later press takes its place; a guard held is not a press. Nothing
//! of the simulation: `fight.rs` presses for him and does what `take` hands back. Opponents do
//! not use it. The time a press is kept is `tune::TUNE.buffer`.
use super::tune::TUNE;
use super::Move;

/// What a press asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ask {
    /// A punch or a shove.
    Move(Move),
    /// A slip to his left (1), to his right (2), or a duck (3): `Fighter::evade`'s kinds.
    Slip(u8),
}

/// The last press not yet done, and the seconds it is still kept; and the seconds the picture
/// has been held on a blow since he was last free (`held`).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Buffer {
    want: Option<(Ask, f32)>,
    held: f32,
}

impl Buffer {
    /// He presses for `ask`: it is what he wants now, whatever he wanted before. It is kept
    /// `TUNE.buffer`, and as long again as the picture has been held since he was last free:
    /// a hold puts off the moment his hand is back by as much, as he sees it, so a press made
    /// at the same moment after his punch, as he sees it, is still in time.
    pub(crate) fn press(&mut self, ask: Ask) {
        self.want = Some((ask, TUNE.buffer + self.held));
    }

    /// The picture was held on a blow for `dt` (`fight.rs`, with the rule `weight`: the hold
    /// is as long as the blow was hard, and so longer than the buffer was made for).
    pub(crate) fn hold(&mut self, dt: f32) {
        self.held += dt;
    }

    /// One step of `dt` seconds (not called while the picture is held on a blow, so a press
    /// made then is not run down). `free`: he can start something this step. Gives the press
    /// to do now, if he is free and one is kept; one he could not do within its time is let go.
    pub(crate) fn take(&mut self, free: bool, dt: f32) -> Option<Ask> {
        if free {
            self.held = 0.0;
            return self.want.take().map(|w| w.0);
        }
        let (ask, left) = self.want?;
        // (kept through the whole of its last frame: half a step's slack on the clock)
        let left = left - dt;
        self.want = (left > -0.5 * dt).then_some((ask, left));
        None
    }

    /// Nothing is wanted any more (he is put down, shoved, stopped by a blow).
    pub(crate) fn clear(&mut self) {
        self.want = None;
    }

    /// What is kept, if anything.
    #[cfg(test)]
    pub(crate) fn wanted(&self) -> Option<Ask> {
        self.want.map(|w| w.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxing::{Fighter, Style, SLIP};

    const DT: f32 = 1.0 / 60.0;

    /// One step of the player's hands as `fight.rs` runs them: a press this step if any, what
    /// the buffer hands back done, then the fighter's clocks. Says what was started.
    fn step(f: &mut Fighter, press: Option<Ask>) -> Option<Ask> {
        if let Some(a) = press {
            f.buf.press(a);
        }
        let free = f.free();
        let done = f.buf.take(free, DT).filter(|a| match *a {
            Ask::Move(mv) => f.throw(mv),
            Ask::Slip(kind) => f.evade(kind),
        });
        f.tick(DT);
        done
    }

    /// A jab thrown, then `press` made `before` frames before the jab's hand is back: the step
    /// (counted from the jab's own) on which the press was done, if it was.
    fn after_a_jab(press: Ask, before: usize) -> (Option<usize>, usize) {
        // the first step he is free again after a jab
        let mut probe = Fighter::hostile(Style::Ladjo);
        assert_eq!(step(&mut probe, Some(Ask::Move(Move::Jab))), Some(Ask::Move(Move::Jab)));
        let mut back = 1;
        while !probe.free() {
            step(&mut probe, None);
            back += 1;
        }
        let mut f = Fighter::hostile(Style::Ladjo);
        step(&mut f, Some(Ask::Move(Move::Jab)));
        let mut done = None;
        for k in 1..back + 20 {
            let p = (k == back - before).then_some(press);
            if step(&mut f, p).is_some() {
                done = Some(k);
                break;
            }
        }
        (done, back)
    }

    #[test]
    fn a_cross_pressed_five_frames_before_the_jabs_hand_is_back_is_thrown_on_the_first_free_step() {
        let (done, back) = after_a_jab(Ask::Move(Move::Cross), 5);
        assert_eq!(done, Some(back), "thrown the step he is free, not before and not after");
        // and at the edge of what is kept: eight frames before
        let (done, back) = after_a_jab(Ask::Move(Move::Cross), 8);
        assert_eq!(done, Some(back));
    }

    #[test]
    fn one_pressed_twelve_frames_before_is_not() {
        let (done, _) = after_a_jab(Ask::Move(Move::Cross), 12);
        assert_eq!(done, None, "kept eight frames, no more");
        let (done, _) = after_a_jab(Ask::Move(Move::Cross), 9);
        assert_eq!(done, None);
    }

    #[test]
    fn a_second_press_replaces_the_first() {
        let mut f = Fighter::hostile(Style::Ladjo);
        step(&mut f, Some(Ask::Move(Move::Jab)));
        while f.mv_t < Move::Jab.spec().total - 0.1 {
            step(&mut f, None);
        }
        step(&mut f, Some(Ask::Move(Move::Cross)));
        step(&mut f, Some(Ask::Move(Move::Hook)));
        assert_eq!(f.buf.wanted(), Some(Ask::Move(Move::Hook)));
        let mut done = None;
        for _ in 0..20 {
            done = done.or(step(&mut f, None));
        }
        assert_eq!(done, Some(Ask::Move(Move::Hook)), "the later press is the one thrown");
        assert_eq!(f.mv, Some(Move::Hook));
        assert_eq!(f.buf.wanted(), None, "and nothing is left over to follow it");
    }

    #[test]
    fn a_slip_pressed_in_the_last_six_frames_of_a_punch_happens() {
        for before in 1..=6 {
            let (done, back) = after_a_jab(Ask::Slip(1), before);
            assert_eq!(done, Some(back), "pressed {before} frames before the hand is back");
        }
        // and a punch pressed in the last frames of a slip
        let mut f = Fighter::hostile(Style::Ladjo);
        assert_eq!(step(&mut f, Some(Ask::Slip(3))), Some(Ask::Slip(3)));
        let frames = (SLIP / DT) as usize;
        let mut done = None;
        for k in 1..frames + 10 {
            let p = (k == frames - 5).then_some(Ask::Move(Move::Jab));
            if step(&mut f, p).is_some() {
                done = Some(k);
                break;
            }
        }
        assert!(done.is_some_and(|k| k <= frames + 1), "a jab pressed as the slip ends is thrown as it ends: {done:?}");
    }

    /// The clock is the steps': while none is taken (the picture held on a blow) a press is
    /// not run down, and it is done on the first step after.
    #[test]
    fn a_press_is_not_run_down_while_no_step_is_taken() {
        let mut b = Buffer::default();
        b.press(Ask::Move(Move::Cross));
        for _ in 0..7 {
            assert_eq!(b.take(false, DT), None);
        }
        // (seven frames in; however long the picture is held now, it is still wanted)
        assert_eq!(b.wanted(), Some(Ask::Move(Move::Cross)));
        assert_eq!(b.take(true, DT), Some(Ask::Move(Move::Cross)));
        assert_eq!(b.take(true, DT), None, "done once");
        b.press(Ask::Slip(2));
        b.clear();
        assert_eq!(b.take(true, DT), None);
    }

    /// A hold while his punch is out puts off the moment he is free by as many frames as he
    /// sees it: a press made `n` frames before he is free, counted in frames he sees, is still
    /// done when a hold of `h` frames fell between the punch and the press; without the holds'
    /// credit (the rule `weight` off: `hold` never called) the window is the frames stepped.
    #[test]
    fn a_hold_while_his_punch_is_out_puts_off_the_window_as_long() {
        for (h, before, kept) in [(4, 8, true), (4, 12, true), (4, 13, false), (0, 8, true), (0, 9, false), (7, 15, true), (7, 16, false)] {
            let mut f = Fighter::hostile(Style::Ladjo);
            assert_eq!(step(&mut f, Some(Ask::Move(Move::Cross))), Some(Ask::Move(Move::Cross)));
            // the hold comes as the cross lands; then the frames until he is free
            let mut stepped = 1;
            while f.mv_t < Move::Cross.spec().hit {
                step(&mut f, None);
                stepped += 1;
            }
            for _ in 0..h {
                f.buf.hold(DT);
            }
            let mut left = 0;
            let mut probe = f.clone();
            while !probe.free() {
                step(&mut probe, None);
                left += 1;
            }
            assert!(left >= before, "{left} frames left after the hold, wanted {before} ({stepped} stepped)");
            let mut done = false;
            for k in 0..left + 4 {
                let p = (k == left - before).then_some(Ask::Move(Move::Jab));
                done |= step(&mut f, p).is_some();
            }
            assert_eq!(done, kept, "held {h}, pressed {before} frames before he is free");
        }
    }
}
