//! A step that closes the distance (task F8 of `harness/tasks/fight.md`; the rule `lunge`). A
//! punch has a best distance, middle to middle, where the fist meets the other man with the
//! arm not locked (`tune::Lunge`: the jab 1.05 m, the cross 1.02, the hook 0.75, the body shot
//! 0.95); thrown from further off, the man who throws it steps in behind it by as much (no more
//! than 0.45 m; half tired; none held where the harness put him), along the way he faces, and
//! has arrived before the hand gets there. The step follows the man while it is taken (one
//! walking off is stepped after, up to the most). The punch then counts only within a little of
//! that best distance (`reach`). His feet are not stepped: the knock-back's steps
//! (`Fighter::shuffle`) put a planted foot through the ground on a slope and let the hips down
//! by as much as 9 cm that `aim.rs` does not know of; they glide, as under the old push, until
//! the stance has planted feet (task F11). The same for the player and for opponents; a shove
//! has no step. Functions of a fighter and plain values: `fight.rs` says how far off the other
//! man is and moves the thrower by what `Lunge::speed` gives.
use super::tune::TUNE;
use super::{Fighter, Move, WIND_UP};
use crate::math::smooth01;

/// The step in behind the punch in hand: how far all told (metres; it follows the man), the
/// most it may be, over how long (seconds), how far into it he is and how far he has gone;
/// whether it has been worked out for this punch yet (`Fighter::throw` starts a punch with
/// none); and, for the player, the part of his knock that is this step (he is moved by a
/// knock: `knock`).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Lunge {
    asked: bool,
    step: f32,
    most: f32,
    over: f32,
    t: f32,
    went: f32,
    knock: f32,
}

/// The step wanted for `mv` thrown at a man `d` metres off (middle to middle): to the punch's
/// best distance, no more than `Lunge::most` times `held_back` (1 free, a half tired, nothing
/// held). None for a shove.
pub(crate) fn lunge(d: f32, mv: Move, held_back: f32) -> f32 {
    let l = &TUNE.lunge;
    l.best(mv).map_or(0.0, |best| (d - best).clamp(0.0, l.most * held_back))
}

/// How far off (middle to middle) a punch still counts, metres: a little past its best
/// distance (a shove as the book has it, with the slack of `Reach`).
pub(crate) fn reach(mv: Move) -> f32 {
    let l = &TUNE.lunge;
    l.best(mv).map_or(mv.spec().reach + TUNE.reach.slack, |best| best + l.slack)
}

/// The seconds of the game's clock from now to the moment of the punch in hand (its wind-up
/// as slow as `Fighter::tick` runs it).
fn to_moment(f: &Fighter) -> f32 {
    let Some(mv) = f.mv.filter(|_| !f.mv_done) else { return 0.0 };
    let hit = mv.spec().hit;
    let wound = hit * WIND_UP;
    if f.mv_t < wound {
        (wound - f.mv_t) * f.mv_slow * f.mv_wind + (hit - wound) * f.mv_slow
    } else {
        (hit - f.mv_t).max(0.0) * f.mv_slow
    }
}

impl Lunge {
    /// A punch has been started (`Fighter::throw`): its step is still to be worked out.
    pub(crate) fn anew(&mut self) {
        self.asked = false;
    }

    /// The punch in hand has had no step worked out for it yet.
    pub(crate) fn due(f: &Fighter) -> bool {
        f.mv.is_some() && !f.mv_done && !f.lunge.asked
    }

    /// Works out the step in behind the punch he has just started, at a man `d` off (None:
    /// nobody it is thrown at): no step, or one taken over its way to its moment
    /// (following him all the way).
    pub(crate) fn begin(f: &mut Fighter, d: Option<f32>) {
        let Some(mv) = f.mv else { return };
        let held_back = if f.held > 0.0 {
            0.0
        } else if f.tired() {
            TUNE.lunge.tired
        } else {
            1.0
        };
        let most = TUNE.lunge.most * held_back;
        let step = d.map_or(0.0, |d| lunge(d, mv, held_back));
        let over = (to_moment(f) * TUNE.lunge.over).max(1.0 / 60.0);
        // (nobody to step to: no step, and none followed)
        let most = if d.is_some() { most } else { 0.0 };
        f.lunge = Lunge { asked: true, step, most, over, t: 0.0, went: 0.0, knock: f.lunge.knock };
    }

    /// How fast he goes forward this step, m/s along the way he faces: the step eased in and
    /// out over its time, as far as the man now `d` off (None: as it was) wants it, never back
    /// and never past the most; nothing once it is done, or if the punch has been stopped.
    pub(crate) fn speed(f: &mut Fighter, d: Option<f32>, dt: f32) -> f32 {
        let going = f.mv.is_some() && !f.mv_done && f.stagger <= 0.0 && f.stumble <= 0.0;
        let best = f.mv.and_then(|mv| TUNE.lunge.best(mv));
        let l = &mut f.lunge;
        if !going || l.t >= l.over || l.most <= 0.0 || dt <= 0.0 {
            l.most = 0.0;
            return 0.0;
        }
        if let (Some(d), Some(best)) = (d, best) {
            l.step = (l.went + d - best).clamp(l.went, l.most);
        }
        l.t += dt;
        let to = l.step * smooth01(l.t / l.over);
        let v = (to - l.went).max(0.0);
        l.went += v;
        v / dt
    }

    /// The player is moved by a knock that dies away (`Sim::shove`: a third of it every third
    /// of a second): what to add to it this step so that the part of it that is his step goes
    /// at `v`, m/s (and is taken off again when `v` is nothing).
    pub(crate) fn knock(&mut self, v: f32, dt: f32) -> f32 {
        let add = v - self.knock * (-3.0 * dt).exp();
        self.knock = v;
        add
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::boxing::Style;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn the_step_is_to_the_best_distance_and_no_further() {
        // a jab from 1.3 m steps 0.25 m in; from 2 m the most, 0.45; from inside, none
        assert!((lunge(1.3, Move::Jab, 1.0) - 0.25).abs() < 1e-4);
        assert!((lunge(2.0, Move::Jab, 1.0) - 0.45).abs() < 1e-4);
        assert_eq!(lunge(0.9, Move::Jab, 1.0), 0.0);
        // the hook from 1.0 m steps in to 0.75 m; tired, half; held, none; a shove never
        assert!((lunge(1.0, Move::Hook, 1.0) - 0.25).abs() < 1e-4);
        assert!((lunge(1.0, Move::Hook, 0.5) - 0.225).abs() < 1e-4);
        assert_eq!(lunge(1.0, Move::Hook, 0.0), 0.0);
        assert_eq!(lunge(2.0, Move::Shove, 1.0), 0.0);
        // a punch counts a little past its best distance; a shove as the book has it
        assert!((reach(Move::Cross) - 1.12).abs() < 1e-4);
        assert!((reach(Move::Shove) - 1.30).abs() < 1e-4);
    }

    #[test]
    fn he_has_arrived_before_the_moment_of_the_punch() {
        for (style, mv) in [(Style::Ladjo, Move::Jab), (Style::Ladjo, Move::Hook), (Style::Brawler, Move::Cross), (Style::BigLad, Move::Body)] {
            let mut f = Fighter::hostile(style);
            assert!(f.throw(mv));
            assert!(Lunge::due(&f));
            Lunge::begin(&mut f, Some(2.0));
            assert!(!Lunge::due(&f));
            let (mut went, mut at_moment) = (0.0, None);
            for _ in 0..120 {
                went += Lunge::speed(&mut f, None, DT) * DT;
                if f.tick(DT).is_some() {
                    at_moment = Some(went);
                }
            }
            let at = at_moment.expect("the punch had its moment");
            assert!((at - 0.45).abs() < 1e-3, "{style:?} {mv:?}: {at} of 0.45 m by the moment");
            assert!((went - 0.45).abs() < 1e-3);
        }
    }

    #[test]
    fn the_step_follows_a_man_walking_off_up_to_the_most() {
        // a jab at a man 1.1 m off walking away at 1.5 m/s: stepped after to its best distance
        let mut f = Fighter::hostile(Style::Ladjo);
        f.throw(Move::Jab);
        let (mut d, mut at) = (1.1f32, None);
        Lunge::begin(&mut f, Some(d));
        for _ in 0..30 {
            d += 1.5 * DT - Lunge::speed(&mut f, Some(d), DT) * DT;
            if f.tick(DT).is_some() {
                at = Some(d);
            }
        }
        let at = at.expect("the punch had its moment");
        assert!(at < reach(Move::Jab), "{at} m off at its moment");
        // one walking off too fast is followed no further than the most
        let mut f = Fighter::hostile(Style::Ladjo);
        f.throw(Move::Jab);
        let (mut d, mut went) = (1.3f32, 0.0);
        Lunge::begin(&mut f, Some(d));
        for _ in 0..30 {
            let v = Lunge::speed(&mut f, Some(d), DT) * DT;
            went += v;
            d += 9.0 * DT - v;
            f.tick(DT);
        }
        assert!((went - TUNE.lunge.most).abs() < 1e-3, "{went}");
    }

    #[test]
    fn a_punch_stopped_stops_the_step() {
        let mut f = Fighter::hostile(Style::Brawler);
        f.throw(Move::Cross);
        Lunge::begin(&mut f, Some(2.0));
        let mut went = Lunge::speed(&mut f, None, DT) * DT;
        f.mv = None;
        went += Lunge::speed(&mut f, None, DT) * DT;
        assert!(went > 0.0 && went < 0.05);
    }

    #[test]
    fn the_knock_carries_the_step_and_no_more() {
        // the player's step as a knock dying away at 3 a second: he goes as far as the step
        let mut f = Fighter::hostile(Style::Ladjo);
        f.throw(Move::Cross);
        Lunge::begin(&mut f, Some(1.42));
        let (mut kx, mut x) = (0.0f32, 0.0f32);
        for _ in 0..120 {
            let v = Lunge::speed(&mut f, None, DT);
            kx += f.lunge.knock(v, DT);
            x += kx * DT;
            kx *= (-3.0 * DT).exp();
            f.tick(DT);
        }
        assert!((x - 0.4).abs() < 1e-3, "{x}");
        assert!(kx.abs() < 1e-5);
    }
}
