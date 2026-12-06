//! A match's moments as the men make them (`gesture/matchday.rs`, harness/docs/trot.md): the man
//! with the cap waits at the lane's edge by the start with the other man's second, facing him
//! `gesture::APART` off. As he drives up to them (within `APPROACH`) the two shake on it and the
//! second hands in his man's stake (his own goes at the drop, as the HUD says), while he pulls up
//! and stands; taken on, the cap goes up and drops `STARTCAP_DROP` later, as soon as the stake is
//! in: the match starts when it did before the men were seen to do any of it (`CAP_UP` after it
//! is taken on) unless he drove straight up and stood.
//! While the traps are out of their sight the two go round to the mark. At the line the winner's
//! arm goes up on his box and the loser nods; there the man with the cap counts the stakes into
//! the second's hand if his man won, or into his own if he gets down and comes for them.
//!
//! What moves the men, his own perf and the other man's box gesture is here; when, `game.rs`.
use super::course::Course;
use crate::gesture::{once, Perform, APART, GESTURES, LOSENOD, PAYTAKE, SHAKEON, STAKEIN, STAKEPAY, STAKETAKE, STARTCAP, STARTCAP_DROP, WINARM};
use crate::sim::{BoxAct, Car, Cue, HKind, HimCue, Human, Known, Mine, Sim};

/// How near the start he is, metres, when the men see him coming and shake on it.
pub(crate) const APPROACH: f32 = 40.0;
/// Seconds into the shake that the stake is handed in (as it ends); seconds into the lining up
/// that the cap goes up at the soonest (the stake in by then); it drops at `CAP_UP`, as it
/// always has.
const STAKE_AT: f32 = 2.6;
const CAP_AT: f32 = 0.8;
pub(crate) const CAP_UP: f32 = CAP_AT + STARTCAP_DROP;
/// How far out on the verge the two men stand, metres left of the course's line, and how far
/// before the mark they wait there.
const VERGE: f32 = -2.5;
const BEFORE_MARK: f32 = 6.0;
/// How near he comes, on foot, to be paid.
const PAY_NEAR: f32 = 2.5;

/// What the men are doing.
#[derive(Default)]
pub(crate) struct Moments {
    /// The other man's second, stood with the man with the cap.
    second: Option<Mine<Human>>,
    /// The man with the cap's and the second's gestures and their seconds (0: none).
    men: [(u8, f32); 2],
    /// His own and the other man's at the line, on the box (or stood: his).
    him: (u8, f32),
    rival: (u8, f32),
    /// The men are there (brought by the match: not in a test that lines a match up itself),
    /// and how far through the lining up they are (0 waiting, 1 shaking, 2 the stake, 3 the cap
    /// up).
    present: bool,
    beat: u8,
    /// Gone round to the mark; the stakes to be paid (his, if he won), and paid.
    at_mark: bool,
    pub(crate) due: Option<bool>,
    paid: bool,
}

/// The two men by the man with the cap and the second, from a match's.
fn men(cap: Option<Mine<Human>>, m: &Moments) -> [Option<Mine<Human>>; 2] {
    [cap, m.second]
}

impl Moments {
    /// The second brought beside the man with the cap at the start, the two waiting there.
    pub(crate) fn bring(&mut self, s: &mut Sim, c: &Course, cap: Option<Mine<Human>>, seed: u32) {
        let (p, _) = c.at(9.0, VERGE);
        let second = s.bring_person(HKind::Ped, p[0], p[1]);
        if let Some(m) = s.mine(second) {
            m.actor = true;
            m.look = HKind::Ped.wear([7, 12, 16][(seed % 3) as usize]);
        }
        self.second = Some(second);
        place(s, c, 9.0, men(cap, self));
        self.present = true;
        self.beat = 0;
    }

    /// He comes up to them: they shake on it (once).
    pub(crate) fn approach(&mut self) {
        if self.present && self.beat == 0 {
            self.beat = 1;
            self.men = [(SHAKEON, 0.0), (SHAKEON, 0.0)];
        }
    }

    /// The lining up `t` seconds in: (the cap has just gone up, it has dropped: they are off).
    /// The cap goes up at `CAP_AT`, or once the stake is in if it is not yet; with nobody there
    /// to make it, it drops at `CAP_UP`.
    pub(crate) fn lined(&mut self, t: f32) -> (bool, bool) {
        if !self.present {
            return (false, t >= CAP_UP);
        }
        self.approach();
        if self.beat == 2 && self.men[0].0 == 0 && t >= CAP_AT {
            self.beat = 3;
            self.men = [(STARTCAP, 0.0), (0, 0.0)];
            return (true, false);
        }
        (false, self.beat == 3 && self.men[0].0 == STARTCAP && self.men[0].1 >= STARTCAP_DROP)
    }

    /// The match on, him at `me`: out of his sight the men go round to the mark.
    pub(crate) fn on(&mut self, s: &mut Sim, c: &Course, cap: Option<Mine<Human>>, me: [f32; 2]) {
        if self.at_mark {
            return;
        }
        let start = c.at(0.0, 0.0).0;
        let (mark, _) = c.at(c.len - BEFORE_MARK, VERGE);
        let away = |p: [f32; 2], r: f32| (p[0] - me[0]).hypot(p[1] - me[1]) > r;
        if away(start, 150.0) && away(mark, 250.0) && !s.in_sight(mark[0], mark[1], 3.0) {
            self.at_mark = true;
            place(s, c, c.len - BEFORE_MARK, men(cap, self));
        }
    }

    /// Decided at the line, his the win or not: the arm up and the nod on the boxes; the
    /// stakes to be paid where the men are (at the mark, unless it was decided before they
    /// went round).
    pub(crate) fn line(&mut self, won: bool, stakes: bool) {
        self.him = (if won { WINARM } else { LOSENOD }, 0.0);
        self.rival = (if won { LOSENOD } else { WINARM }, 0.0);
        self.due = stakes.then_some(won);
    }

    /// After the line, `t` seconds on: the stakes paid at the mark. To the second once the arm
    /// and the nod are done, as he comes up (or a few seconds on); to him when he is down off his trap and stood by the man with
    /// the cap: brought to face him and the notes counted into his hand.
    pub(crate) fn over(&mut self, s: &mut Sim, cap: Option<Mine<Human>>, t: f32) {
        let Some(won) = self.due.filter(|_| !self.paid) else { return };
        let Some(c) = cap.and_then(|c| s.person(c.id())).map(|h| (h.x, h.z)) else { return };
        let me = s.him();
        let d = (me.x - c.0).hypot(me.z - c.1);
        if !won {
            // (after the arm and the nod at the line)
            if t > 3.0 && (d < 60.0 || t > 6.0) {
                self.paid = true;
                self.men = [(STAKEPAY, 0.0), (PAYTAKE, 0.0)];
            }
        } else if s.his_car().is_none() && d < PAY_NEAR {
            self.paid = true;
            let h = (me.x - c.0).atan2(me.z - c.1);
            if let Some(m) = cap.and_then(|c| s.mine(c)) {
                m.heading = h;
            }
            let (x, z) = (c.0 + h.sin() * APART, c.1 + h.cos() * APART);
            s.cued().cue(Cue::Him(HimCue::Teleport { x, z, h: h + std::f32::consts::PI }));
            self.men = [(STAKEPAY, 0.0), (0, 0.0)];
            self.him = (PAYTAKE, 0.0);
        }
    }

    /// The man with the cap and the second, as they are about.
    pub(crate) fn men(&self, cap: Option<Mine<Human>>) -> [Option<Mine<Human>>; 2] {
        men(cap, self)
    }

    /// Owed him still: he won and the stakes wait for him with the man with the cap.
    pub(crate) fn waiting_for_him(&self) -> bool {
        self.due == Some(true) && !self.paid
    }

    /// Something is being done now.
    pub(crate) fn busy(&self) -> bool {
        self.men.iter().chain([&self.him, &self.rival]).any(|g| g.0 != 0)
    }

    /// Each step: the gestures on, as long as each lasts; the men looking at each other (or the
    /// man with the cap at him, being paid).
    pub(crate) fn step(&mut self, s: &mut Sim, cap: Option<Mine<Human>>, rival: Option<Mine<Car>>, dt: f32) {
        let go = |g: &mut (u8, f32)| {
            if g.0 != 0 {
                g.1 += dt;
                if once(g.0).is_some_and(|len| g.1 > len) {
                    *g = (0, 0.0);
                }
            }
        };
        for g in self.men.iter_mut() {
            go(g);
        }
        // (the shake done, the stake handed in)
        if self.beat == 1 && (self.men[0].0 == 0 || self.men[0].1 >= STAKE_AT) {
            self.beat = 2;
            self.men = [(STAKETAKE, 0.0), (STAKEIN, 0.0)];
        }
        let was = self.him.0;
        go(&mut self.him);
        go(&mut self.rival);
        let who = men(cap, self);
        let feet = |s: &Sim, m: Option<Mine<Human>>| m.and_then(|m| s.person(m.id())).map(|h| [h.x, h.y + 1.6, h.z]);
        let me = s.him();
        let paying = self.him.0 == PAYTAKE;
        for k in 0..2 {
            let Some(m) = who[k] else { continue };
            let look = if paying && k == 0 { Some([me.x, me.y + 1.6, me.z]) } else { feet(s, who[1 - k]) };
            let (gesture, gesture_t) = self.men[k];
            s.acting.set_perf(m.id(), Perform { gesture, gesture_t, look, ..Default::default() });
        }
        if self.him.0 != 0 {
            s.cued().cue(Cue::Him(HimCue::Perf(Perform { gesture: self.him.0, gesture_t: self.him.1, ..Default::default() })));
        } else if was != 0 {
            s.cued().cue(Cue::Him(HimCue::NoGesture));
        }
        if let Some(r) = rival {
            let by = &mut s.box_acts().by;
            by.retain(|a| a.id != r.id());
            if self.rival.0 != 0 {
                by.push(BoxAct { id: r.id(), gesture: self.rival.0, t: self.rival.1 });
            }
        }
    }

    /// The second sent off with the rest, the other man's box let go.
    pub(crate) fn send_off(&mut self, s: &mut Sim, rival: Option<Mine<Car>>) {
        if let Some(m) = self.second.take() {
            s.acting.set_perf(m.id(), Perform::default());
            s.send_off(m);
        }
        if let Some(r) = rival {
            s.box_acts().by.retain(|a| a.id != r.id());
        }
        if self.him.0 != 0 {
            s.cued().cue(Cue::Him(HimCue::NoGesture));
        }
        self.men = [(0, 0.0); 2];
        self.present = false;
        self.beat = 0;
        self.him = (0, 0.0);
        self.rival = (0, 0.0);
    }

    /// Gone: nobody of it left.
    pub(crate) fn gone(&self) -> bool {
        self.second.is_none()
    }

    /// For the snapshot: the man with the cap's, the second's, his and the other man's gestures
    /// now ("-" none).
    pub(crate) fn says(&self) -> String {
        let n = |g: (u8, f32)| if g.0 == 0 { "-" } else { GESTURES[g.0 as usize] };
        format!("{},{},{},{}", n(self.men[0]), n(self.men[1]), n(self.him), n(self.rival))
    }
}

/// The man with the cap and the second stood `along` metres on the course's verge, facing each
/// other `APART` apart (the cap's man first, nearer the start).
fn place(s: &mut Sim, c: &Course, along: f32, who: [Option<Mine<Human>>; 2]) {
    let (a, _) = c.at(along, VERGE);
    let (b0, _) = c.at(along + 2.0, VERGE);
    let h = (b0[0] - a[0]).atan2(b0[1] - a[1]);
    let at = [a, [a[0] + h.sin() * APART, a[1] + h.cos() * APART]];
    for k in 0..2 {
        let Some(m) = who[k].and_then(|m| s.mine(m)) else { continue };
        let p = at[k];
        m.x = p[0];
        m.z = p[1];
        m.y = crate::footing::at(p[0], p[1], crate::footing::Asker::Walker, crate::footing::Hint::NONE).y;
        m.heading = if k == 0 { h } else { h + std::f32::consts::PI };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// He drives up: the shake, the stake handed in as it ends; taken on, the cap up as soon as
    /// the stake is in, its drop the start; with nobody brought, the drop at `CAP_UP`. At the
    /// line the winner's arm and the loser's nod, his or the other man's.
    #[test]
    fn the_men_shake_hand_in_the_stake_and_drop_the_cap_in_turn() {
        let mut m = Moments { present: true, ..Default::default() };
        m.approach();
        assert_eq!(m.says(), "shakeon,shakeon,-,-");
        let mut s = Sim::new(1);
        let mut t = 0.0;
        let mut step = |m: &mut Moments, secs: f32| {
            for _ in 0..(secs * 30.0) as usize {
                m.step(&mut s, None, None, 1.0 / 30.0);
            }
        };
        step(&mut m, STAKE_AT + 0.1);
        assert_eq!(m.says(), "staketake,stakein,-,-");
        // taken on 2 s after he came up: the stake still going, the cap waits for it
        assert_eq!(m.lined(CAP_AT), (false, false));
        step(&mut m, 4.0);
        assert_eq!(m.says(), "-,-,-,-");
        t += CAP_AT + 1.0;
        assert_eq!(m.lined(t), (true, false));
        assert_eq!(m.says(), "startcap,-,-,-");
        step(&mut m, STARTCAP_DROP + 0.05);
        assert_eq!(m.lined(t + 2.3), (false, true));
        assert!((CAP_UP - 3.0).abs() < 1e-6, "the cap's 3 s, as before");
        assert_eq!(Moments::default().lined(CAP_UP - 0.1), (false, false));
        assert_eq!(Moments::default().lined(CAP_UP), (false, true));
        m.line(true, true);
        assert_eq!(m.says(), "startcap,-,winarm,losenod");
        assert!(m.waiting_for_him());
        m.line(false, false);
        assert_eq!(m.says(), "startcap,-,losenod,winarm");
        assert!(!m.waiting_for_him());
    }
}
