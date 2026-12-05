//! What care earns (H7; the rule `keep`): how the cob goes in the shafts from how he is kept,
//! handed to the trap's paces as a `sim::TrapFeel` each step.
//!
//! In the middle of the scale (fed, watered, groomed, his feet picked out, `fit` and `trust` a
//! half: a fresh game) the trap is exactly as it always was. A fitter cob (`fit` up with regular
//! work) holds his canter up to a quarter longer and gets his wind back a fifth quicker (in four
//! fifths of the time); a cob left dull loses as much (no more). A cob that trusts him bolts at a bang for as little
//! as half as long. The trot is 20 km/h at every level; what is bought for him at the yard
//! (`KIT_FEED`, `KIT_HARNESS`) helps as it always did, and the two multiply. Rule off: the trap
//! as it always was, however he is kept.
use super::keep::{Keep, FLOOR};
use crate::compare::{self, Rule};
use crate::sim::TrapFeel;

/// Kept at least this well (`Keep::care`) there is nothing short in his keep; at the floor, all
/// of it is.
const CARE_OK: f32 = 0.7;
/// What the top of the scale adds to his wind's lasting and its coming back, and the floor takes
/// off.
const LASTS: f32 = 0.25;
const BACK: f32 = 0.2;

/// Where he stands on the scale, -1 (dull) to 1 (the top), 0 in the middle: how fit he is,
/// less what his keep is short of.
pub(crate) fn level(k: &Keep) -> f32 {
    let fit = ((k.fit - 0.5) * 2.0).clamp(-1.0, 1.0);
    let short = ((CARE_OK - k.care()) / (CARE_OK - FLOOR)).clamp(0.0, 1.0);
    (fit - short).clamp(-1.0, 1.0)
}

/// How the cob goes, kept as he is.
pub(crate) fn of(k: &Keep) -> TrapFeel {
    if !compare::on(Rule::Keep) {
        return TrapFeel::default();
    }
    let l = level(k);
    // (a half's trust: a bang frightens him as it always did; whole trust, half as long)
    let startle = (1.0 - (k.trust - 0.5)).clamp(0.5, 1.25);
    // (a fifth quicker: his wind back in four fifths of the time; a fifth slower, six fifths)
    TrapFeel { lasts: 1.0 + LASTS * l, back: 1.0 / (1.0 - BACK * l), trot: 1.0, startle }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The middle of the scale is today's trap to the bit; the top and the floor are a quarter
    /// and a fifth either way; full trust halves a bolt; the rule off is today's trap whatever.
    #[test]
    fn the_middle_is_the_trap_as_it_was() {
        assert_eq!(of(&Keep::default()), TrapFeel::default());
        let top = Keep { fit: 1.0, trust: 1.0, ..Keep::default() };
        let f = of(&top);
        assert!((f.lasts - 1.25).abs() < 1e-6 && (f.back - 1.25).abs() < 1e-6 && f.trot == 1.0 && (f.startle - 0.5).abs() < 1e-6, "{f:?}");
        let floor = Keep { fed: FLOOR, water: FLOOR, grass: FLOOR, groomed: FLOOR, picked: FLOOR, fit: 0.2, trust: 0.2, ..Keep::default() };
        let f = of(&floor);
        assert!((f.lasts - 0.75).abs() < 1e-6 && (f.back - 1.0 / 1.2).abs() < 1e-6 && f.trot == 1.0, "{f:?}");
        compare::set(Rule::Keep, false);
        let off = of(&top);
        compare::set(Rule::Keep, true);
        assert_eq!(off, TrapFeel::default());
    }
}
