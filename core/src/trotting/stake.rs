//! The stake (H13; the author's answer to question 2): two drivers put up the same sum, a third
//! man holds it (the man with the cap), the winner takes both. Small and capped by his standing
//! (`jobs::TIERS`): never more than a day's work, £10 to £60. No odds, no side-bets: losing
//! costs the stake and nothing else, and a match that is called off (the police, a crash, a
//! man who leaves the course) hands both stakes back.
//!
//! What moves is his cash, by `Sim::pay`; this file only says how much and when, so that the
//! sums can be held to balance in a test.

/// The stake a side at each of his standings (`jobs::TIERS`, "New face" to "Good name").
pub(crate) const BY_TIER: [i64; 5] = [10, 20, 30, 40, 60];

/// The stake a side for a man of this tier, as much as he has on him (none: under the least,
/// the match is for the name of it).
pub(crate) fn for_tier(tier: usize, cash: i64) -> i64 {
    let s = BY_TIER[tier.min(BY_TIER.len() - 1)];
    if cash >= s {
        s
    } else if cash >= BY_TIER[0] {
        cash / 5 * 5
    } else {
        0
    }
}

/// Where the money stands: what each side put up, and what the third man holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Stake {
    /// A side.
    pub(crate) each: i64,
    /// In the third man's hand.
    pub(crate) held: i64,
}

impl Stake {
    pub(crate) fn new(each: i64) -> Stake {
        Stake { each, held: 0 }
    }

    /// The cap drops: both sides hand the third man their stake. What it costs him.
    pub(crate) fn put_up(&mut self) -> i64 {
        if self.held != 0 {
            return 0;
        }
        self.held = self.each * 2;
        -self.each
    }

    /// At the line: the winner takes what the third man holds. What comes to him.
    pub(crate) fn settle(&mut self, he_won: bool) -> i64 {
        let all = std::mem::take(&mut self.held);
        if he_won { all } else { 0 }
    }

    /// Called off: each side has his own back. What comes back to him.
    pub(crate) fn hand_back(&mut self) -> i64 {
        if self.held == 0 {
            return 0;
        }
        self.held = 0;
        self.each
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A thousand matches, won, lost and called off at random: his cash and the rival's together
    /// with what the third man holds come to what they had to start with, after every one; the
    /// third man is left holding nothing; and a match called off leaves both as they were.
    #[test]
    fn the_money_always_balances_and_a_called_off_match_hands_both_back() {
        let (mut his, mut theirs) = (1_000i64, 1_000i64);
        let start = his + theirs;
        for k in 0..1000u32 {
            let each = for_tier(k as usize % 5, his.min(theirs));
            let mut st = Stake::new(each);
            let (h0, t0) = (his, theirs);
            his += st.put_up();
            theirs -= each;
            assert_eq!(his + theirs + st.held, start, "match {k}: at the drop");
            // (and the cap cannot be dropped twice)
            assert_eq!(st.put_up(), 0);
            match crate::math::hash(k as i32, 1, 0x57a) % 3 {
                0 | 1 => {
                    let won = crate::math::hash(k as i32, 2, 0x57a) % 2 == 0;
                    let to_him = st.settle(won);
                    his += to_him;
                    theirs += each * 2 - to_him;
                    assert_eq!(his - h0, if won { each } else { -each }, "match {k}: losing costs the stake and no more");
                }
                _ => {
                    his += st.hand_back();
                    theirs += each;
                    assert_eq!((his, theirs), (h0, t0), "match {k}: called off, both have their own back");
                }
            }
            assert_eq!(st.held, 0, "match {k}: the third man keeps nothing");
            assert_eq!(his + theirs, start, "match {k}");
        }
    }

    /// The stake is £10 to £60 by his standing, never more than he has, and nothing under £10.
    #[test]
    fn the_stake_is_by_his_standing_and_his_pocket() {
        assert_eq!(BY_TIER.iter().copied().min(), Some(10));
        assert_eq!(BY_TIER.iter().copied().max(), Some(60));
        assert_eq!(for_tier(0, 500), 10);
        assert_eq!(for_tier(4, 500), 60);
        assert_eq!(for_tier(9, 500), 60);
        assert_eq!(for_tier(4, 37), 35);
        assert_eq!(for_tier(2, 9), 0);
    }
}
