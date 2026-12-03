//! The match on the pubs' outdoor screens (`town/pubs.rs` builds the screen; `render/telly.rs`
//! draws it; `garden.rs` is the beer garden's feature, its sound and its harness command): an
//! original pitch seen from on high, two made-up sides of the town's own villages, the players
//! running after the ball and a score bug in the corner, the same game on every screen as a
//! broadcast would be. All of it is worked out from the time (and a goal asked for), and where
//! the screens stand from the map: nothing here names the simulation, which is why the people
//! at places (`sim/crowd.rs`), whose drinkers watch it, can ask it what a goal does to them.
use crate::footing::{self, Asker, Hint};
use crate::math::hash;
use crate::town::{has_screen, SCREEN};

/// How far off the screen can be heard at all, metres.
pub(crate) const RANGE: f32 = 20.0;

/// A real second of the match is this many seconds of its clock: ninety minutes in nine.
const PACE: f32 = 10.0;
/// One match, kick-off to the final whistle and a little after, in real seconds.
pub(crate) const MATCH_LEN: f32 = 90.0 * 60.0 / PACE + 30.0;

/// The made-up sides: the town's own and its villages' (no league, no crest, no broadcaster).
const SIDES: [&str; 8] = ["SKB", "LGR", "HOW", "WHN", "CAR", "BLR", "KLD", "STH"];
/// Their shirts (home, away colours of each side).
pub(crate) const SHIRTS: [u32; 8] = [0xc8202a, 0x1f4fb4, 0xf2f2f2, 0xf0c020, 0x2a8a3a, 0x6a2a7a, 0xf07a1a, 0x101010];

/// A screen's place in the world: its middle, which way its face looks (unit, on the map), and
/// the name of its pub.
#[derive(Clone, Debug)]
pub(crate) struct Screen {
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) y: f32,
    pub(crate) face: [f32; 2],
    pub(crate) pub_name: String,
}

/// A point of a pub's site frame in the world (as `F::facing` and `crowd::at`).
pub(crate) fn at(pl: &crate::roads::layout::Place, x: f32, z: f32) -> (f32, f32) {
    let f = pl.face;
    (pl.x - f[1] * x - f[0] * z, pl.z + f[0] * x - f[1] * z)
}

/// Every outdoor screen in the town.
pub(crate) fn screens() -> &'static Vec<Screen> {
    static S: std::sync::OnceLock<Vec<Screen>> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let n = crate::roads::net();
        n.layout
            .places
            .iter()
            .filter(|p| p.kind == "pub" && has_screen(&p.name))
            .map(|p| {
                let (x, z) = at(p, SCREEN.0, SCREEN.1);
                // (local -z in the world: the way the site's front looks)
                let (gx, gz) = at(p, SCREEN.0, SCREEN.1 - 1.0);
                Screen { x, z, y: footing::at(x, z, Asker::Walker, Hint::NONE).y + SCREEN.2, face: [gx - x, gz - z], pub_name: p.name.clone() }
            })
            .collect()
    })
}

/// Is the match on: from noon to eleven at night.
pub(crate) fn on(hour: f32) -> bool {
    (12.0..23.0).contains(&hour)
}

/// What is on the screen at a moment.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Telly {
    /// The two sides' names and shirts.
    pub(crate) sides: [&'static str; 2],
    pub(crate) shirts: [u32; 2],
    pub(crate) score: [u8; 2],
    /// The minute on the match's clock (90 at the whistle).
    pub(crate) minute: u32,
    /// The ten players (five a side, the keepers among them) and the ball, each across the
    /// pitch (0 its left touchline .. 1 its right, as the screen shows it) and up it (0 the near
    /// side .. 1 the far).
    pub(crate) players: [(f32, f32); 10],
    pub(crate) ball: (f32, f32),
    /// Seconds since the last goal (large: none yet), the side that scored it, and how many
    /// goals there have been in every match so far (a new one is a new number).
    pub(crate) since_goal: f32,
    pub(crate) scorer: u8,
    pub(crate) goals: u32,
}

/// The goals of match `m`: when (seconds into it) and for which side, in order.
fn goals_of(m: i32) -> Vec<(f32, u8)> {
    let h = hash(m, 7, 951);
    let n = [0, 1, 1, 2, 2, 3, 3, 4][(h % 8) as usize];
    let play = 90.0 * 60.0 / PACE;
    let mut g: Vec<(f32, u8)> = (0..n).map(|k| {
        let q = hash(m, k, 952);
        (25.0 + (q % 1000) as f32 / 1000.0 * (play - 40.0), ((q >> 12) % 2) as u8)
    }).collect();
    g.sort_by(|a, b| a.0.total_cmp(&b.0));
    // (no two within twenty seconds of each other)
    let mut last = -99.0;
    g.retain(|q| {
        let ok = q.0 - last > 20.0;
        if ok {
            last = q.0;
        }
        ok
    });
    g
}

/// Smooth wandering, -1..1, of key `k` at time `t`.
fn wander(t: f32, k: u32) -> f32 {
    let a = (hash(k as i32, 3, 953) % 1000) as f32 / 1000.0 * 6.283;
    let b = (hash(k as i32, 5, 953) % 1000) as f32 / 1000.0 * 6.283;
    0.6 * (t * 0.21 + a).sin() + 0.4 * (t * 0.47 + b).sin()
}

/// The match on the screens at game time `t` (seconds; every screen shows the same game, as a
/// broadcast would). `forced`: when a goal was asked for (`garden goal`), for the home side.
pub(crate) fn telly(t: f32, forced: Option<f32>) -> Telly {
    let m = (t / MATCH_LEN).floor() as i32;
    let s = t - m as f32 * MATCH_LEN;
    let mut goals = goals_of(m);
    if let Some(f) = forced.filter(|f| *f <= t && ((*f / MATCH_LEN).floor() as i32) == m) {
        goals.push((f - m as f32 * MATCH_LEN, 0));
        goals.sort_by(|a, b| a.0.total_cmp(&b.0));
    }
    let h = hash(m, 1, 954);
    let a = (h % 8) as usize;
    let b = (a + 1 + (h >> 8) as usize % 7) % 8;
    let mut score = [0u8; 2];
    let (mut since, mut scorer) = (1e6f32, 0u8);
    for (gt, side) in &goals {
        if *gt <= s {
            score[*side as usize] += 1;
            since = s - gt;
            scorer = *side;
        }
    }
    // (a number that goes up by one with each goal: sixteen to a match)
    let before = (m.max(0) as u32) * 16;
    let done = goals.iter().filter(|g| g.0 <= s).count() as u32;
    let minute = ((s * PACE / 60.0) as u32).min(90);
    // the ball: about the pitch, run at the goal before one goes in, in the net after, then
    // back on the centre spot for the kick-off
    let next = goals.iter().find(|g| g.0 > s);
    let free = (0.5 + 0.36 * wander(s, 11 + m as u32), 0.5 + 0.38 * wander(s * 1.3, 12 + m as u32));
    let ball = if since < 4.0 {
        (0.5 + 0.02 * wander(s * 3.0, 13), if scorer == 0 { 0.985 } else { 0.015 })
    } else if since < 9.0 {
        let k = (since - 4.0) / 5.0;
        let goal = if scorer == 0 { 0.985 } else { 0.015 };
        (0.5, goal + (0.5 - goal) * k)
    } else if let Some((gt, side)) = next.filter(|g| g.0 - s < 5.0) {
        let k = 1.0 - (gt - s) / 5.0;
        let goal = if *side == 0 { 0.985 } else { 0.015 };
        (free.0 + (0.5 - free.0) * k, free.1 + (goal - free.1) * k * k)
    } else {
        free
    };
    // five a side: each holds a place in its shape, drawn towards the ball, the keepers on
    // their lines (home attack the far end, up the pitch)
    let mut players = [(0.0f32, 0.0f32); 10];
    let shape = [(0.5, 0.04), (0.25, 0.25), (0.75, 0.25), (0.35, 0.55), (0.65, 0.55)];
    for side in 0..2 {
        for k in 0..5 {
            let (bx, by) = shape[k];
            let by = if side == 0 { by } else { 1.0 - by };
            let pull = if k == 0 { 0.15 } else { 0.45 };
            let key = (side * 5 + k) as u32 + 20 * (m as u32 % 97);
            let x = bx + (ball.0 - bx) * pull + 0.05 * wander(s, key);
            let y = by + (ball.1 - by) * if k == 0 { 0.06 } else { pull * 0.8 } + 0.04 * wander(s * 1.1, key + 7);
            players[side * 5 + k] = (x.clamp(0.02, 0.98), y.clamp(0.01, 0.99));
        }
    }
    Telly { sides: [SIDES[a], SIDES[b]], shirts: [SHIRTS[a], SHIRTS[b]], score, minute, players, ball, since_goal: since, scorer, goals: before + done }
}

/// Which side a drinker is for: 0 home, 1 away, 2 neither (by who they are).
pub(crate) fn supports(id: u32) -> u8 {
    match hash(id as i32, 2, 955) % 5 {
        0 | 1 => 0,
        2 | 3 => 1,
        _ => 2,
    }
}

/// What a drinker's hands are doing at the screen (`gesture`): a cheer for their side's goal or
/// a groan at the other's for a few seconds after it goes in, and otherwise the pint.
pub(crate) fn gesture_for(tv: &Telly, id: u32) -> u8 {
    let side = supports(id);
    // (each takes it in a moment after the next)
    let late = (hash(id as i32, 4, 956) % 100) as f32 / 100.0 * 0.6;
    if tv.since_goal >= late && tv.since_goal < 3.4 + late && side != 2 {
        if side == tv.scorer { crate::gesture::CHEER } else { crate::gesture::GROAN }
    } else {
        crate::gesture::PINT
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::town::{SCREENS, TABLES};

    /// The Drovers Arms has the screen, and it stands in its beer garden facing the tables.
    #[test]
    fn the_drovers_arms_has_its_screen() {
        let s = screens();
        assert_eq!(s.len(), SCREENS.len());
        let d = &s[0];
        assert_eq!(d.pub_name, "The Drovers Arms");
        let pl = crate::roads::net().layout.place("The Drovers Arms").unwrap();
        for (x, z) in TABLES {
            let (tx, tz) = at(pl, x, z);
            // (the tables are in front of it)
            assert!((tx - d.x) * d.face[0] + (tz - d.z) * d.face[1] > 2.0, "a table behind the screen");
        }
    }

    /// The match goes on: the clock runs from 0 to 90, the score only ever goes up within a
    /// match, goals are counted as they go in, the ball and the players stay on the pitch.
    #[test]
    fn the_match_runs_and_goals_go_in() {
        let (mut last, mut goals, mut seen) = (telly(0.0, None), 0u32, 0);
        let mut t = 0.0f32;
        while t < MATCH_LEN * 6.0 {
            let tv = telly(t, None);
            assert!(tv.minute <= 90);
            for p in tv.players.iter().chain([&tv.ball]) {
                assert!((0.0..=1.0).contains(&p.0) && (0.0..=1.0).contains(&p.1), "off the pitch at {t}: {p:?}");
            }
            if tv.sides == last.sides && tv.minute >= last.minute {
                assert!(tv.score[0] >= last.score[0] && tv.score[1] >= last.score[1]);
            }
            if tv.goals > goals && tv.sides == last.sides && tv.minute >= last.minute {
                seen += 1;
                assert!(tv.since_goal < 1.0, "a goal counted {:.1} s late", tv.since_goal);
            }
            goals = tv.goals;
            last = tv;
            t += 0.5;
        }
        assert!(seen >= 3, "only {seen} goals in six matches");
        // a goal asked for goes in now, for the home side, and the drinkers take it in
        let tv = telly(1000.0, Some(999.5));
        assert!(tv.since_goal < 1.0 && tv.scorer == 0);
        let ids: Vec<u32> = (1..40).collect();
        let fans = ids.iter().filter(|id| supports(**id) == 0).count();
        assert!(fans > 0 && ids.iter().any(|id| supports(*id) == 1));
        let t2 = telly(1001.5, Some(999.5));
        assert!(ids.iter().filter(|id| gesture_for(&t2, **id) == crate::gesture::CHEER).count() == fans);
    }
}
