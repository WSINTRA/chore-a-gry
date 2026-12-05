//! The condition card (H10; the author's answer to question 7): no bar, three words on how the
//! cob is (fed, feet, fit) for four seconds when he comes to the tether or gets up on his trap,
//! once each time. The words are English; the HUD's own swap puts the Romanes in for those he
//! knows (`StoryView::swap_hud`: "cob" is "gry", "water" "pani" once he has them).
use super::feel;
use super::keep::Keep;

/// Seconds the card is up.
pub(crate) const SHOWN: f32 = 4.0;

/// The card's words for the cob as he is kept.
pub(crate) fn words(k: &Keep) -> String {
    let fed = if k.fed.min(k.water) >= 0.6 {
        "fed"
    } else if k.water < k.fed {
        "wants water"
    } else {
        "wants hay"
    };
    let feet = if k.picked >= 0.6 { "feet clean" } else { "feet want picking" };
    let fit = if feel::level(k) <= -0.5 {
        "dull"
    } else if k.fit >= 0.6 {
        "fit"
    } else if k.fit >= 0.4 {
        "fit enough"
    } else {
        "soft"
    };
    format!("THE COB: {} · {} · {}", fed.to_uppercase(), feet.to_uppercase(), fit.to_uppercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_card_says_how_he_is() {
        assert_eq!(words(&Keep::default()), "THE COB: FED · FEET CLEAN · FIT ENOUGH");
        let floor = Keep { fed: 0.3, water: 0.3, grass: 0.3, groomed: 0.3, picked: 0.3, fit: 0.2, trust: 0.2, ..Keep::default() };
        assert_eq!(words(&floor), "THE COB: WANTS HAY · FEET WANT PICKING · DULL");
        assert_eq!(words(&Keep { water: 0.4, fit: 0.9, ..Keep::default() }), "THE COB: WANTS WATER · FEET CLEAN · FIT");
    }
}
