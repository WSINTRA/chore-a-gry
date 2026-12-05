//! How the cob is kept (H6): what he has had and what he has not, by the game's clock.
//!
//! Each field but the feet is 0 to 1. A fresh game starts in the middle of the scale (fed,
//! watered, on fresh grass, groomed, his feet picked out, `fit` and `trust` a half): the trap
//! drives exactly as it always has there (`cob/feel.rs`). Left alone they fall a little each
//! game hour and stop at `FLOOR` ("dull", never worse: `docs/STORY.md` rule 3, the author's
//! answer to question 5): after two days with nothing from him Maureen sees to the cob (hay and
//! water, no line), and the floor holds. `fit` moves only at the turn of a day, by the work he
//! had that day, so that it is the same all through a drive.

/// The lowest any of fed, water, grass, groomed or picked goes: "dull", never thin or ill.
pub(crate) const FLOOR: f32 = 0.3;
/// The lowest `fit` and `trust` go.
pub(crate) const FIT_FLOOR: f32 = 0.2;

/// What a day without it takes off each, of the whole scale.
const FED_DAY: f32 = 0.5;
const WATER_DAY: f32 = 0.6;
const GRASS_DAY: f32 = 0.25;
const GROOMED_DAY: f32 = 0.25;
const PICKED_DAY: f32 = 0.3;
/// What a day with nothing from him at all takes off his trust in him.
const TRUST_DAY: f32 = 0.05;

/// Seconds at a trot or faster in a day that count as a day's work, and what it adds to `fit`;
/// what a day without any takes off it (down to the middle, no further: only neglect takes him
/// below that).
pub(crate) const WORK_DAY: f32 = 600.0;
const FIT_WORKED: f32 = 0.08;
const FIT_IDLE: f32 = 0.03;

/// Hours with nothing from him before Maureen sees to the cob, and again each day after.
pub(crate) const MAUREEN_AFTER: f32 = 48.0;

/// The things done at the tether, each a press of F there and a few seconds' work (`cob.rs`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    /// A bucket from the water butt.
    Water,
    /// Hay from behind the varder.
    Hay,
    /// His peg moved on to fresh grass.
    Peg,
    /// Brushed over.
    Brush,
    /// His feet picked out.
    Feet,
}

impl Act {
    /// In the order he is offered them: what the cob wants most first.
    pub(crate) const ALL: [Act; 5] = [Act::Water, Act::Hay, Act::Peg, Act::Brush, Act::Feet];

    /// Its name in the harness (`cob do <act>`, `cob_act`).
    pub(crate) fn key(self) -> &'static str {
        match self {
            Act::Water => "water",
            Act::Hay => "hay",
            Act::Peg => "peg",
            Act::Brush => "brush",
            Act::Feet => "feet",
        }
    }

    pub(crate) fn by_key(k: &str) -> Option<Act> {
        Act::ALL.into_iter().find(|a| a.key() == k)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Keep {
    pub(crate) fed: f32,
    pub(crate) water: f32,
    /// How fresh the grass round his peg is.
    pub(crate) grass: f32,
    pub(crate) groomed: f32,
    /// Days since he was shod (the farrier, H9, is not built: it only counts).
    pub(crate) feet_days: f32,
    /// His feet picked out (the plan's `feet`, day to day).
    pub(crate) picked: f32,
    pub(crate) fit: f32,
    pub(crate) trust: f32,
    /// Hours into the game's day as the keep counts it (a day turns each 24).
    pub(crate) day_h: f32,
    /// Days turned since the game began.
    pub(crate) days: u32,
    /// Hours since he last did anything for the cob.
    pub(crate) since: f32,
    /// Seconds at a trot or faster today, and whether he raced today (`trotting.rs`).
    pub(crate) worked: f32,
    pub(crate) raced: bool,
    /// Times Maureen has seen to the cob for him.
    pub(crate) maureen: u32,
    /// Hours until she next would (counted while he does nothing).
    pub(crate) maureen_in: f32,
}

impl Default for Keep {
    fn default() -> Self {
        Keep { fed: 1.0, water: 1.0, grass: 1.0, groomed: 1.0, feet_days: 0.0, picked: 1.0, fit: 0.5, trust: 0.5, day_h: 0.0, days: 0, since: 0.0, worked: 0.0, raced: false, maureen: 0, maureen_in: MAUREEN_AFTER }
    }
}

impl Keep {
    /// `h` game hours pass.
    pub(crate) fn pass(&mut self, h: f32) {
        if h <= 0.0 {
            return;
        }
        let d = h / 24.0;
        let fall = |v: &mut f32, per_day: f32| *v = (*v - per_day * d).max(FLOOR.min(*v));
        fall(&mut self.fed, FED_DAY);
        fall(&mut self.water, WATER_DAY);
        fall(&mut self.grass, GRASS_DAY);
        fall(&mut self.groomed, GROOMED_DAY);
        fall(&mut self.picked, PICKED_DAY);
        self.feet_days += d;
        self.since += h;
        if self.since > 24.0 {
            self.trust = (self.trust - TRUST_DAY * d).max(FIT_FLOOR.min(self.trust));
        }
        // two days with nothing from him: Maureen sees to the cob (hay and water up to the floor
        // if they were under it), and each day after while he still does nothing
        self.maureen_in -= h;
        while self.maureen_in <= 0.0 {
            self.maureen += 1;
            self.fed = self.fed.max(FLOOR);
            self.water = self.water.max(FLOOR);
            self.maureen_in += 24.0;
        }
        self.day_h += h;
        while self.day_h >= 24.0 {
            self.day_h -= 24.0;
            self.turn_day();
        }
    }

    /// A day turns: what the work of it did for his fitness.
    fn turn_day(&mut self) {
        self.days += 1;
        // (he saw to the cob within the day: the hay and water fall over a day whatever he does,
        // so what they stand at by the turn says nothing)
        let cared = self.since < 30.0;
        if self.worked >= WORK_DAY && cared && !self.raced {
            self.fit = (self.fit + FIT_WORKED * (self.worked / WORK_DAY).min(1.5)).min(1.0);
        } else if self.worked < WORK_DAY * 0.1 && self.fit > 0.5 {
            self.fit = (self.fit - FIT_IDLE).max(0.5);
        }
        // left dull, he loses condition too (down to the floor, no further)
        if !cared {
            self.fit = (self.fit - FIT_IDLE).max(FIT_FLOOR);
        }
        self.worked = 0.0;
        self.raced = false;
    }

    /// Something done at the tether.
    pub(crate) fn done(&mut self, a: Act) {
        match a {
            Act::Water => self.water = 1.0,
            Act::Hay => self.fed = 1.0,
            Act::Peg => self.grass = 1.0,
            Act::Brush => self.groomed = 1.0,
            Act::Feet => self.picked = 1.0,
        }
        self.trust = (self.trust + 0.04).min(1.0);
        self.cared();
    }

    /// He has done something for the cob (the tether's work, the morning chores).
    pub(crate) fn cared(&mut self) {
        self.since = 0.0;
        self.maureen_in = MAUREEN_AFTER;
    }

    /// How well he is kept day to day, 0 to 1: the least of hay and water against the rest.
    pub(crate) fn care(&self) -> f32 {
        let base = self.fed.min(self.water);
        (base * 0.6 + (self.grass + self.groomed + self.picked) / 3.0 * 0.4).clamp(0.0, 1.0)
    }

    /// How much a field wants doing (1: all of it), for the act that does it.
    pub(crate) fn wants(&self, a: Act) -> f32 {
        1.0 - match a {
            Act::Water => self.water,
            Act::Hay => self.fed,
            Act::Peg => self.grass,
            Act::Brush => self.groomed,
            Act::Feet => self.picked,
        }
    }

    /// The thing to offer at the tether: the first in `Act::ALL` that wants doing at all.
    pub(crate) fn next(&self) -> Option<Act> {
        Act::ALL.into_iter().find(|a| self.wants(*a) > 0.1)
    }

    /// Sets one field by its harness name (`cob <field> <v>`); false if there is none.
    pub(crate) fn set(&mut self, field: &str, v: f32) -> bool {
        let f = match field {
            "fed" => &mut self.fed,
            "water" => &mut self.water,
            "grass" => &mut self.grass,
            "groomed" => &mut self.groomed,
            "picked" => &mut self.picked,
            "fit" => &mut self.fit,
            "trust" => &mut self.trust,
            "feet_days" => {
                self.feet_days = v.max(0.0);
                return true;
            }
            "worked" => {
                self.worked = v.max(0.0);
                return true;
            }
            _ => return false,
        };
        *f = v.clamp(0.0, 1.0);
        true
    }

    /// In a save (`cb=`): its numbers to four places, commas between.
    pub(crate) fn save(&self) -> String {
        let n = [self.fed, self.water, self.grass, self.groomed, self.feet_days, self.picked, self.fit, self.trust, self.day_h, self.since, self.worked, self.maureen_in];
        let mut s: Vec<String> = n.iter().map(|v| format!("{v:.4}")).collect();
        s.push(self.days.to_string());
        s.push(self.maureen.to_string());
        s.push((self.raced as u8).to_string());
        s.join(",")
    }

    /// From a save (what is missing or not a number is as a fresh game has it).
    pub(crate) fn load(v: &str) -> Keep {
        let mut k = Keep::default();
        let p: Vec<&str> = v.split(',').collect();
        let f = |i: usize, d: f32| p.get(i).and_then(|s| s.parse::<f32>().ok()).filter(|x| x.is_finite()).unwrap_or(d);
        (k.fed, k.water, k.grass, k.groomed, k.feet_days, k.picked) = (f(0, k.fed), f(1, k.water), f(2, k.grass), f(3, k.groomed), f(4, 0.0), f(5, k.picked));
        (k.fit, k.trust, k.day_h, k.since, k.worked, k.maureen_in) = (f(6, k.fit), f(7, k.trust), f(8, 0.0), f(9, 0.0), f(10, 0.0), f(11, MAUREEN_AFTER));
        k.days = f(12, 0.0) as u32;
        k.maureen = f(13, 0.0) as u32;
        k.raced = f(14, 0.0) != 0.0;
        k
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A day of each thing done moves its own field to full; two days with nothing from him end
    /// at the floor and not below, Maureen having seen to the cob; a save keeps it to the
    /// hundredth.
    #[test]
    fn the_keep_falls_to_the_floor_and_no_further_and_is_saved() {
        let mut k = Keep::default();
        k.pass(30.0);
        for a in Act::ALL {
            assert!(k.wants(a) > 0.1, "{a:?} wants nothing after a day");
            let before = k.clone();
            k.done(a);
            assert!(k.wants(a) < 1e-6, "{a:?} did not fill its field");
            assert!(k.trust > before.trust);
        }
        assert_eq!(k.next(), None);
        k.pass(48.0);
        for v in [k.fed, k.water] {
            assert!((v - FLOOR).abs() < 1e-5, "{v} after two missed days");
        }
        assert!([k.grass, k.groomed, k.picked].iter().all(|v| *v >= FLOOR && *v < 0.6));
        assert_eq!(k.maureen, 1, "Maureen sees to him after two days");
        k.pass(24.0 * 10.0);
        assert!([k.fed, k.water, k.grass, k.groomed, k.picked].iter().all(|v| *v >= FLOOR - 1e-6));
        assert!(k.fit >= FIT_FLOOR && k.trust >= FIT_FLOOR);
        let back = Keep::load(&k.save());
        for (a, b) in [(k.fed, back.fed), (k.fit, back.fit), (k.trust, back.trust), (k.feet_days, back.feet_days), (k.day_h, back.day_h)] {
            assert!((a - b).abs() < 0.005, "{a} came back {b}");
        }
        assert_eq!((k.days, k.maureen), (back.days, back.maureen));
    }

    /// A day's work at a trot, kept well, makes him fitter at the day's turn and not before;
    /// a day of rest takes it back towards the middle and never under it.
    #[test]
    fn work_makes_him_fit_at_the_turn_of_the_day() {
        let mut k = Keep::default();
        k.worked = WORK_DAY;
        k.pass(12.0);
        assert_eq!(k.fit, 0.5, "fit moved in the middle of the day");
        k.fed = 1.0;
        k.water = 1.0;
        k.pass(12.0);
        assert!(k.fit > 0.55, "a day's work: {}", k.fit);
        for _ in 0..30 {
            k.done(Act::Hay);
            k.done(Act::Water);
            k.pass(24.0);
        }
        assert_eq!(k.fit, 0.5, "rested he comes back to the middle");
    }
}
