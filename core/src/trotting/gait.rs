//! The trot that can break (H11; the rule `trot`): in a match, and only there, Shift lengthens
//! the trot (from 20 km/h up to 30) instead of asking for a canter. Held longer than his wind
//! and fitness allow, his stride shortens (the tell: his head up, his hooves out of time, a
//! snort), and a second after it begins, still pushed, he breaks into a canter: a fault. Broken,
//! he canters on whatever the driver wants until he is pulled back to a trot with Space, and
//! only then counts again (the real rule: a trotter that breaks is pulled back and loses ground,
//! or is put out; harness/tasks/horsemanship.md, "Research").
//!
//! One function of the cob's stride, the push, the pull and how he is kept (`step`), the same for
//! his cob and every rival's; the pace it gives is handed to the trap's paces through
//! `sim::TrapHeld`, so that the simulation never names a match.
use crate::sim::{TRAP_CANTER, TRAP_TROT};

/// The top of the lengthened trot, m/s (30 km/h).
pub(crate) const TOP: f32 = 30.0 / 3.6;
/// How fast the trot lengthens while pushed and comes back while not, of the whole stretch a
/// second.
const LENGTHEN: f32 = 0.5;
const SHORTEN: f32 = 0.4;
/// Seconds of a full stretch that strain him from nothing to his limit, for a cob in the middle
/// of the scale (`hold`, times `TrapFeel::lasts`); a stride under a half's stretch costs nothing.
const HOLD: f32 = 10.0;
const FREE: f32 = 0.25;
/// How fast the strain goes off while he is not pushed, a second (times `TrapFeel::back`).
const EASE: f32 = 0.15;
/// The strain at which his stride shortens (the tell), and the seconds of it before he breaks.
pub(crate) const TELL: f32 = 0.8;
pub(crate) const WARN: f32 = 1.0;
/// What the tell takes off his pace, of the stretch, m/s.
const SHORT: f32 = 0.4;

/// A cob's trot in a match.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Stride {
    /// How far the trot is lengthened, 0 (a road trot) to 1 (`TOP`).
    pub(crate) long: f32,
    /// How far he is strained, 0 to 1 and over.
    pub(crate) strain: f32,
    /// Seconds his stride has been short (the tell), 0 when it is not.
    pub(crate) tell: f32,
    /// Broken into a canter: a fault until he is pulled back to a trot.
    pub(crate) broken: bool,
    /// Times he has broken.
    pub(crate) breaks: u32,
}

/// What the cob has in him: how long he holds a stretch and how soon it eases, times the middle
/// of the scale's (`TrapFeel::lasts`, `back` for his own; a rival's class).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bottom {
    pub(crate) lasts: f32,
    pub(crate) back: f32,
}

impl Stride {
    /// One step: Shift held (`push`), the reins held in (`pull`), the trap going at `v` m/s.
    /// The pace he goes at, m/s, and whether it is a trot (else a canter: he has broken).
    pub(crate) fn step(&mut self, push: bool, pull: bool, v: f32, b: Bottom, dt: f32) -> (f32, bool) {
        if self.broken {
            // pulled back down to a trot, he counts again; he comes back with his stretch gone
            // and the worst of his strain with it
            if pull && v <= TRAP_TROT + 0.3 {
                self.broken = false;
                self.long = 0.0;
                self.tell = 0.0;
                self.strain = self.strain.min(TELL - 0.2);
            } else {
                return (TRAP_CANTER, false);
            }
        }
        let want = if push && !pull { 1.0 } else { 0.0 };
        self.long = (self.long + (want - self.long).clamp(-SHORTEN * dt, LENGTHEN * dt)).clamp(0.0, 1.0);
        if push && !pull {
            self.strain += (self.long * self.long - FREE).max(0.0) / (HOLD * b.lasts.max(0.1)) * dt;
        } else {
            self.strain = (self.strain - EASE * b.back * dt).max(0.0);
        }
        if self.strain >= TELL {
            self.tell += dt;
        } else {
            self.tell = 0.0;
        }
        if self.tell >= WARN && push && !pull {
            self.broken = true;
            self.breaks += 1;
            self.tell = 0.0;
            return (TRAP_CANTER, false);
        }
        let short = if self.tell > 0.0 { SHORT * self.long } else { 0.0 };
        (TRAP_TROT + (TOP - TRAP_TROT) * self.long - short, true)
    }

    /// The tell is on: his stride short, a break a moment off.
    pub(crate) fn telling(&self) -> bool {
        self.tell > 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MID: Bottom = Bottom { lasts: 1.0, back: 1.0 };
    const DT: f32 = 1.0 / 60.0;

    /// The trap's speed following the pace asked, as the paces bring it on (`cars.rs`: 3.2 m/s²
    /// up, 3 down; the reins in, a walk at 3 down).
    fn follow(v: f32, pace: f32, pull: bool) -> f32 {
        let tgt = if pull { 1.8 } else { pace };
        v + (tgt - v).clamp(-3.0 * DT, if tgt > v { 3.2 } else { 3.0 } * DT)
    }

    /// Held flat out, a cob in the middle of the scale breaks in 8–15 s.
    #[test]
    fn held_flat_out_he_breaks_in_eight_to_fifteen_seconds() {
        for (b, lo, hi) in [(MID, 8.0, 15.0), (Bottom { lasts: 1.25, back: 1.2 }, 10.0, 19.0), (Bottom { lasts: 0.75, back: 0.8 }, 6.0, 12.0)] {
            let (mut s, mut v, mut t) = (Stride::default(), TRAP_TROT, 0.0);
            while !s.broken && t < 60.0 {
                let (p, _) = s.step(true, false, v, b, DT);
                v = follow(v, p, false);
                t += DT;
            }
            println!("{b:?}: broke at {t:.1} s");
            assert!((lo..=hi).contains(&t), "{b:?}: broke at {t:.1} s");
        }
    }

    /// Feathered (Shift let go on the tell, taken again once he has eased), a driver holds 26–30
    /// km/h for a minute without a break; broken, he is a canter until pulled back.
    #[test]
    fn feathered_he_holds_the_long_trot_a_minute() {
        let (mut s, mut v, mut t, mut push, mut sum, mut n) = (Stride::default(), TRAP_TROT, 0.0, true, 0.0, 0);
        while t < 75.0 {
            if s.telling() {
                push = false;
            } else if s.strain < TELL - 0.15 {
                push = true;
            }
            let (p, trot) = s.step(push, false, v, MID, DT);
            assert!(trot, "broke at {t:.1} s");
            v = follow(v, p, false);
            t += DT;
            if t > 15.0 {
                sum += v * 3.6;
                n += 1;
            }
        }
        let kmh = sum / n as f32;
        println!("feathered: {kmh:.1} km/h over 60 s, no break");
        assert!((26.0..=30.0).contains(&kmh), "{kmh:.1} km/h");
        // and a break: a canter until he is pulled back to a trot
        s.strain = 2.0;
        s.tell = WARN;
        assert_eq!(s.step(true, false, v, MID, DT), (TRAP_CANTER, false));
        assert!(s.broken);
        assert_eq!(s.step(false, false, v, MID, DT), (TRAP_CANTER, false), "let go, he canters on");
        let mut v = TRAP_CANTER;
        while s.broken {
            s.step(false, true, v, MID, DT);
            v = follow(v, 0.0, true);
        }
        assert!(v <= TRAP_TROT + 0.3);
    }
}
