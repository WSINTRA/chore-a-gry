//! A ring-side camera for the fair fight (task F10 of `harness/tasks/fight.md`; the rule
//! `ringcam`): in a bout with one man the fight camera stands side-on to the two of them, near,
//! so that the gap between them runs across the picture, where it can be judged, and not into
//! it (`ring_view`); it keeps to the side it is on as the men circle, changing only when that
//! side has been blocked for more than a second (`Side`), and never turns faster than a quarter
//! turn a second (`turn`). The street fight keeps its view over his shoulder. Functions of plain
//! values: `fight::Boxing::box_camera` gathers them and frames the picture.
//!
//! And the ring's edge (task F12; the rule `ring`): near the onlookers' line the part of a man's
//! velocity that would take him out is taken off, to nothing at the line (`edge`), the player's
//! and the other man's alike, a limit to how he moves and never a set of his place, so that
//! nobody jumps; a roll or a blow can still carry him through. `Jumps` measures it: the most a
//! man's place moved in a step beyond what his own speed and the knock he took carried him.

use crate::math::wrap_angle;

/// The line a man is held inside, from the ring's middle, metres (its onlookers stand at
/// `fight::RING`, 4.4 m: a body's width and a half off them, where the clamp held the other
/// man before), and how far inside it his way out begins to be taken off.
pub(crate) const LINE: f32 = 3.5;
pub(crate) const SOFT: f32 = 0.7;

/// A man at `pos` moving at `v` in a ring whose middle is `mid` and whose line is `r` from it:
/// the velocity he may have. Within `SOFT` of the line the part of `v` that goes outward is
/// taken off in proportion to how near he is, all of it at the line and past it; along the
/// edge and inward he moves as he would.
pub(crate) fn edge(pos: (f32, f32), mid: (f32, f32), r: f32, v: (f32, f32)) -> (f32, f32) {
    let (ox, oz) = (pos.0 - mid.0, pos.1 - mid.1);
    let d = ox.hypot(oz);
    if d < 1e-4 || d < r - SOFT {
        return v;
    }
    let (nx, nz) = (ox / d, oz / d);
    let out = v.0 * nx + v.1 * nz;
    // past the line, a man going along it is drawn back to it as he goes (a step along a
    // circle ends a hair outside it: walked round the edge for long those add up), never
    // faster than a tenth of his pace across, so that one stood where a blow put him stays
    let along = (v.0 - nx * out).hypot(v.1 - nz * out);
    let back = ((d - r) * BACK).clamp(0.0, 0.1 * along);
    if out <= 0.0 {
        return (v.0 - nx * back, v.1 - nz * back);
    }
    let keep = ((r - d) / SOFT).clamp(0.0, 1.0);
    let cut = out * (1.0 - keep) + back;
    (v.0 - nx * cut, v.1 - nz * cut)
}

/// How quickly a man going along the edge past the line is drawn back to it, a second.
const BACK: f32 = 8.0;

/// The most either man's place moved in one step beyond what carried him (the snapshot's
/// `box_ring_jump`): a set of his place shows here, walking, a blow's knock and the edge do not.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Jumps {
    /// Where each was last step (the player, the other man).
    was: [Option<(f32, f32)>; 2],
    /// The most so far, metres.
    pub(crate) most: f32,
}

impl Jumps {
    /// Man `k` (0 the player, 1 the other) is at `at` after a step of `dt` that his own speed
    /// and the knock he carried (`carried`, m/s) could take him along; `down`: on the floor,
    /// where the fall moves him (not counted, only where he is kept).
    pub(crate) fn see(&mut self, k: usize, at: (f32, f32), carried: f32, down: bool, dt: f32) {
        if let (Some(w), false) = (self.was[k], down) {
            // (a centimetre for the knock dying away inside the step, and the sum's rounding)
            let over = (at.0 - w.0).hypot(at.1 - w.1) - carried * dt - 0.01;
            self.most = self.most.max(over);
        }
        self.was[k] = Some(at);
    }

    /// A new bout, or none: nothing seen yet.
    pub(crate) fn clear(&mut self) {
        *self = Jumps::default();
    }
}

/// How far round from the line between the men the camera stands, radians; how far off it is
/// (and more for each metre between them: at 1.2 m apart 3.0 m, where the gap between them is a
/// fifth of the picture's width; the task's 3.2 m + 0.6 a metre gives under a seventh); how
/// high; the fastest it turns, radians a second; how long the side it is on may be blocked
/// before it goes round to the other, seconds.
pub(crate) const ROUND: f32 = 1.25;
pub(crate) const DIST: (f32, f32) = (2.3, 0.6);
pub(crate) const HIGH: f32 = 1.45;
pub(crate) const TURN: f32 = std::f32::consts::FRAC_PI_2;
pub(crate) const BLOCKED: f32 = 1.0;

/// Where the camera wants to be: its heading (the way it looks, as the fight camera's `yaw`),
/// how far from the middle of the two men it stands and how high. `sep`: the men's distance
/// apart; `base`: the heading from the player to the other man; `side`: 1 or -1, the side of
/// the line it is on; `orbit`: the mouse's swing round them.
pub(crate) fn ring_view(sep: f32, base: f32, side: f32, orbit: f32) -> (f32, f32, f32) {
    (base + side * ROUND + orbit, DIST.0 + DIST.1 * sep.min(4.0), HIGH)
}

/// The side of the line between the men the camera keeps to, and how long that side has been
/// blocked (an onlooker in the lens).
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Side {
    /// 1 or -1; 0 until the ring camera first frames them.
    on: f32,
    blocked: f32,
}

impl Side {
    /// The side to stand on: the one it is on, or at first the side the camera `cur` already
    /// is on (round from `base`, the heading from the player to the other man).
    pub(crate) fn on(&mut self, cur: f32, base: f32) -> f32 {
        if self.on == 0.0 {
            self.on = if wrap_angle(cur - base) < 0.0 { -1.0 } else { 1.0 };
            self.blocked = 0.0;
        }
        self.on
    }

    /// Whether the heading it wants on its side had someone in the lens this step of `dt`:
    /// blocked for more than `BLOCKED` together, it goes to the other side.
    pub(crate) fn blocked(&mut self, blocked: bool, dt: f32) {
        self.blocked = if blocked { self.blocked + dt } else { 0.0 };
        if self.blocked > BLOCKED {
            self.on = -self.on;
            self.blocked = 0.0;
        }
    }

    /// The ring camera has let go (the bout is over, or it is another fight's camera).
    pub(crate) fn clear(&mut self) {
        *self = Side::default();
    }
}

/// The camera's heading `cur` turned toward `want` over `dt`: eased (`ease` a second) and
/// never faster than `TURN`.
pub(crate) fn turn(cur: f32, want: f32, ease: f32, dt: f32) -> f32 {
    let d = wrap_angle(want - cur);
    let step = (d * (ease * dt).min(1.0)).clamp(-TURN * dt, TURN * dt);
    wrap_angle(cur + step)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn side_on_near_and_low_and_the_gap_across_the_picture() {
        let (yaw, dist, high) = ring_view(1.2, 0.3, 1.0, 0.0);
        assert!((yaw - (0.3 + ROUND)).abs() < 1e-6);
        assert!((dist - 3.02).abs() < 1e-5 && high == HIGH);
        // the camera looks along `yaw`: the line between the men is 1.25 rad off it, so the
        // gap shows across the picture by sin(1.25) of itself, nine tenths
        assert!(ROUND.sin() > 0.9);
        let (yaw, _, _) = ring_view(1.2, 0.3, -1.0, 0.5);
        assert!((yaw - (0.3 - ROUND + 0.5)).abs() < 1e-6);
    }

    #[test]
    fn it_keeps_its_side_as_the_men_circle_and_goes_round_only_when_blocked_a_second() {
        let mut s = Side::default();
        assert_eq!(s.on(0.5, 0.0), 1.0);
        // the men go round a full turn: the side stays
        for k in 0..400 {
            let base = k as f32 * 0.02;
            s.blocked(false, 0.016);
            assert_eq!(s.on(base + 3.0, base), 1.0);
        }
        // blocked under a second: stays
        for _ in 0..55 {
            s.blocked(true, 1.0 / 60.0);
        }
        assert_eq!(s.on(0.0, 0.0), 1.0);
        s.blocked(false, 1.0 / 60.0);
        // blocked over a second: goes round
        for _ in 0..62 {
            s.blocked(true, 1.0 / 60.0);
        }
        assert_eq!(s.on(0.0, 0.0), -1.0);
        s.clear();
        assert_eq!(s.on(-0.4, 0.0), -1.0, "first on the side it already is");
    }

    #[test]
    fn it_never_turns_faster_than_a_quarter_turn_a_second() {
        let mut yaw = 0.0f32;
        let dt = 1.0 / 60.0;
        for _ in 0..60 {
            let was = yaw;
            yaw = turn(yaw, 3.0, 5.0, dt);
            assert!(wrap_angle(yaw - was).abs() <= TURN * dt + 1e-6);
        }
        assert!((yaw - TURN).abs() < 0.05, "a second at the most turns a quarter: {yaw}");
        // and eases into a near one
        let y = turn(0.0, 0.01, 5.0, dt);
        assert!(y > 0.0 && y < 0.01);
    }

    /// A man walking straight out at the stance's top speed slows into the line and stops at
    /// it, his place never moving more in a step than his speed takes it; along the edge and
    /// back in he is free; past the line (knocked through) he can come back but go no further.
    #[test]
    fn a_man_walking_outward_stops_at_the_line_without_a_jump_in_his_place() {
        let dt = 1.0 / 60.0;
        for (sp, way) in [(2.5f32, 0.0f32), (3.3, 0.7), (3.7, -2.2)] {
            let (ux, uz) = (way.sin(), way.cos());
            let mut p = (ux * 1.0, uz * 1.0);
            let mut most = 0.0f32;
            for _ in 0..600 {
                let v = edge(p, (0.0, 0.0), LINE, (ux * sp, uz * sp));
                let q = (p.0 + v.0 * dt, p.1 + v.1 * dt);
                most = most.max((q.0 - p.0).hypot(q.1 - p.1));
                p = q;
                assert!(p.0.hypot(p.1) <= LINE, "inside the line: {}", p.0.hypot(p.1));
            }
            assert!(most <= sp * dt + 1e-5, "no step longer than his speed: {most}");
            assert!(p.0.hypot(p.1) > LINE - 0.05, "and he gets up to it: {}", p.0.hypot(p.1));
        }
        // along the edge, and inward, untouched
        assert_eq!(edge((0.0, LINE - 0.1), (0.0, 0.0), LINE, (2.0, 0.0)), (2.0, 0.0));
        assert_eq!(edge((0.0, LINE - 0.1), (0.0, 0.0), LINE, (0.0, -2.0)), (0.0, -2.0));
        // well inside, untouched
        assert_eq!(edge((0.0, 1.0), (0.0, 0.0), LINE, (0.0, 2.5)), (0.0, 2.5));
        // knocked through: no further out, back in as he likes, stood still left where he is,
        // and going along drawn back in a little (a tenth of his pace across at the most)
        let out = edge((0.0, LINE + 0.6), (0.0, 0.0), LINE, (1.0, 2.0));
        assert!((out.1 + 0.1).abs() < 1e-6 && (out.0 - 1.0).abs() < 1e-6, "{out:?}");
        assert_eq!(edge((0.0, LINE + 0.6), (0.0, 0.0), LINE, (0.0, -2.0)), (0.0, -2.0));
        assert_eq!(edge((0.0, LINE + 0.6), (0.0, 0.0), LINE, (0.0, 0.0)), (0.0, 0.0));
    }

    #[test]
    fn a_set_of_his_place_shows_as_a_jump_and_walking_does_not() {
        let dt = 1.0 / 60.0;
        let mut j = Jumps::default();
        j.see(1, (0.0, 0.0), 0.0, false, dt);
        j.see(1, (0.0, 2.5 * dt), 2.5, false, dt);
        assert_eq!(j.most, 0.0);
        // on the floor the fall carries him where it does
        j.see(1, (0.0, 1.5), 0.0, true, dt);
        assert_eq!(j.most, 0.0);
        // put back 0.4 m in a step he stood still in
        j.see(1, (0.0, 1.1), 0.0, false, dt);
        assert!((j.most - 0.39).abs() < 1e-4, "{}", j.most);
        j.clear();
        assert_eq!(j.most, 0.0);
    }
}

/// The ring's edge in a fair fight on the simulation (the rule `ring`): the player held, the
/// way out still there, and the other man using the ring.
#[cfg(test)]
mod bout {
    use super::*;
    use crate::boxing::Style;
    use crate::compare::{self, Rule};
    use crate::fight::{mine, of, with, BoutStage};
    use crate::sim::{Input, Known, Sim};
    use crate::world::ground_y;

    const DT: f32 = 1.0 / 60.0;

    /// A fair fight with a man of `style` on an open bit of The Green, at its round.
    fn bout(style: Style) -> (Sim, u32, (f32, f32)) {
        let mut s = Sim::new(7);
        s.rig().people.clear();
        s.rig().vehicles.clear();
        s.rig().him.x = -30.0;
        s.rig().him.z = -45.0;
        s.rig().him.y = ground_y(-30.0, -45.0);
        s.step(&Input::default(), DT);
        s.hour = 14.0;
        with(&mut s, |b, s| b.start_bout(s, -30.0, -43.0, "The Green", style, "Dobber", 15, false));
        for _ in 0..(10 * 60) {
            s.step(&Input::default(), DT);
            if of(&s).bout.as_ref().is_some_and(|b| b.stage == BoutStage::Round) {
                break;
            }
        }
        let b = of(&s).bout.as_ref().expect("a bout");
        assert!(b.stage == BoutStage::Round);
        let (opp, mid) = (b.opp, (b.x, b.z));
        (s, opp, mid)
    }

    fn put(s: &mut Sim, id: u32, at: (f32, f32)) {
        let y = ground_y(at.0, at.1);
        if id == 0 {
            let mut r = s.rig();
            (r.him.x, r.him.z, r.him.y) = (at.0, at.1, y);
        } else if let Some(h) = s.rig().people.iter_mut().find(|h| h.id == id) {
            (h.x, h.z, h.y) = (at.0, at.1, y);
        }
    }

    fn from(s: &Sim, mid: (f32, f32)) -> f32 {
        (s.him().x - mid.0).hypot(s.him().z - mid.1)
    }

    /// The player squared up to a man stood in the middle, backing away from him and round
    /// him as fast as he can: he stays inside the line and his place never jumps. With the
    /// rule off nothing holds him.
    #[test]
    fn the_player_holding_out_at_the_edge_stays_inside() {
        for ring in [true, false] {
            compare::set(Rule::Ring, ring);
            let (mut s, opp, mid) = bout(Style::Coward);
            put(&mut s, opp, mid);
            put(&mut s, 0, (mid.0, mid.1 - 2.0));
            // (the referee stands 3.4 m out, in the way of a man going round the edge, who is
            // shouldered round him and past the line by it: out of the way here)
            let referee = of(&s).bout.as_ref().unwrap().referee.id();
            put(&mut s, referee, (mid.0 - 4.4, mid.1 + 1.0));
            let mut most = 0.0f32;
            for k in 0..(10 * 60) {
                if let Some(f) = mine(&mut s).fighter_mut(opp) {
                    f.held = 1.0;
                }
                mine(&mut s).lock = true;
                mine(&mut s).target = opp;
                let mut i = Input::default();
                i.fwd = -1.0;
                i.strafe = if k < 5 * 60 { 0.0 } else { 1.0 };
                i.sprint = true;
                s.step(&i, DT);
                // (a body in his way shoulders him where it does, past the line too: the
                // referee walking back to his place, an onlooker; the line is the edge's)
                let p = s.him();
                if !s.people().iter().any(|h| (h.x - p.x).hypot(h.z - p.z) < 0.8) {
                    most = most.max(from(&s, mid));
                }
            }
            compare::set(Rule::Ring, true);
            if ring {
                assert!(most <= LINE + 0.01, "held inside the line: {most:.2} m out");
                assert!(most > LINE - 0.1, "and right up to it: {most:.2}");
                assert!(of(&s).ring_jumps.most < 0.005, "his place never jumped: {:.3}", of(&s).ring_jumps.most);
                assert!(of(&s).bout.as_ref().is_some_and(|b| b.stage == BoutStage::Round));
            } else {
                assert!(most > LINE + 1.0, "the rule off: nothing holds him ({most:.2} m out)");
            }
        }
    }

    /// Knocked through the line, or out by a roll with his hands down: past the onlookers he
    /// has given it up after 3 s, as before; back in before then, he has not.
    #[test]
    fn out_by_a_blow_or_a_roll_still_loses_after_three_seconds() {
        for how in ["knock", "roll"] {
            let (mut s, opp, mid) = bout(Style::Coward);
            // (he faces the other man, along the edge: his right is out of the ring)
            put(&mut s, 0, (mid.0, mid.1 - LINE + 0.1));
            put(&mut s, opp, (mid.0 + 1.0, mid.1 - LINE + 0.1));
            if let Some(f) = mine(&mut s).fighter_mut(opp) {
                f.held = 9.0;
            }
            if how == "knock" {
                // a blow that carries him 4 m straight out
                s.rig().him.kz = -12.0;
                s.step(&Input::default(), DT);
            } else {
                // hands down (Q), then a roll to his right (D tapped twice), out
                mine(&mut s).lock = true;
                mine(&mut s).target = opp;
                let mut i = Input::default();
                i.lock = true;
                s.step(&i, DT);
                s.step(&Input::default(), DT);
                assert!(!of(&s).lock, "stood down");
                for k in 0..30 {
                    let mut i = Input::default();
                    i.roll = if k == 0 { 2 } else { 0 };
                    s.step(&i, DT);
                }
            }
            let mut lost_at = None;
            for k in 0..(5 * 60) {
                s.step(&Input::default(), DT);
                if lost_at.is_none() && of(&s).bout.as_ref().is_some_and(|b| b.stage == BoutStage::Lost) {
                    lost_at = Some(k as f32 * DT);
                }
            }
            assert!(from(&s, mid) > crate::fight::RING, "{how}: he is out past the onlookers' line ({:.2} m)", from(&s, mid));
            let t = lost_at.unwrap_or_else(|| panic!("{how}: out for good is giving it up"));
            assert!((2.5..4.0).contains(&t), "{how}: after 3 s out, not before: {t:.2}");
        }
    }

    /// A man started between the player and the edge comes round him to the middle's side,
    /// and stays between him and the middle.
    #[test]
    fn an_opponent_between_the_player_and_the_edge_is_on_the_middles_side_within_four_seconds() {
        for (style, way) in [(Style::Brawler, 0.0f32), (Style::Boxer, 2.0), (Style::BigLad, -1.0), (Style::Coward, 3.0)] {
            let (mut s, opp, mid) = bout(style);
            let (ux, uz) = (way.sin(), way.cos());
            put(&mut s, 0, (mid.0 + ux * 2.2, mid.1 + uz * 2.2));
            put(&mut s, opp, (mid.0 + ux * 3.3 + uz * 0.1, mid.1 + uz * 3.3 - ux * 0.1));
            let side = |s: &Sim| {
                let o = s.person(opp).map(|h| (h.x, h.z)).unwrap();
                let p = (s.him().x, s.him().z);
                (o.0 - p.0) * (mid.0 - p.0) + (o.1 - p.1) * (mid.1 - p.1)
            };
            assert!(side(&s) < 0.0);
            let mut when = None;
            for k in 0..(4 * 60) {
                s.step(&Input::default(), DT);
                if when.is_none() && side(&s) > 0.0 {
                    when = Some(k as f32 * DT);
                }
            }
            let t = when.unwrap_or_else(|| panic!("{style:?}: he never came round to the middle's side"));
            assert!(t < 4.0, "{style:?}: {t:.2} s");
        }
    }
}
