//! A pub's beer garden (`town/pubs.rs` builds it on every pub's site; `crowd.rs` puts its
//! drinkers in it): picnic benches under parasols, an ashtray and the empties on the tables, and
//! drinkers with pints (`crowd::Act::Drink`, `Act::DrinkSat`; the pint is `render/folk.rs`'s)
//! who stay at their tables rather than wander through. Where the pub has an outdoor screen
//! (`SCREENS`: the Drovers Arms) it stands under a lean-to at the back fence with the match on:
//! an original pitch seen from on high, two made-up sides of the town's own villages, the
//! players running after the ball and a score bug in the corner (`telly`; drawn by
//! `render/telly.rs`), lit from within so that it reads at dusk; the drinkers face it, drink now
//! and then, and cheer or groan when a goal goes in, and its sound (the crowd and the
//! commentary, faint, and a cheer on a goal) is heard within `RANGE` metres (the page's `garden`
//! in executor-wasm/main.js, quiet and under dialogue like the busker). The match is on in the
//! afternoon and the evening, when the garden is busy; in the morning it is shut and empty.
use crate::feature::{Cx, Feature};
use crate::math::hash;
use crate::sim::{Look, Sim};
use crate::story::Director;

/// The pubs whose beer garden has the outdoor screen.
pub(crate) const SCREENS: &[&str] = &["The Drovers Arms"];

/// The beer garden on a pub's site, in the site's frame (`F::facing`: front at local z = -32,
/// x along it): behind the house (`pubs::pub_cell`), fenced round, its gate by the car park.
pub(crate) const GARDEN: (f32, f32, f32, f32) = (-30.0, -17.0, -13.0, -3.0);
/// The picnic benches: the middle of each table (its length along x).
pub(crate) const TABLES: [(f32, f32); 3] = [(-26.0, -11.5), (-17.6, -11.5), (-21.8, -14.6)];
/// Half the length of a table, and how far from its middle line each bench's seat is.
pub(crate) const TABLE_HALF: f32 = 0.9;
pub(crate) const BENCH_OFF: f32 = 0.62;
/// The screen: the middle of its face (x, z), the height of its middle, and its width and
/// height (it faces local -z, towards the house and the tables).
pub(crate) const SCREEN: (f32, f32, f32) = (-21.8, -3.62, 2.35);
pub(crate) const SCREEN_W: f32 = 2.6;
pub(crate) const SCREEN_H: f32 = 1.5;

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

/// Does this pub have the screen?
pub(crate) fn has_screen(name: &str) -> bool {
    SCREENS.contains(&name)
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
                Screen { x, z, y: crate::world::ground_y(x, z) + SCREEN.2, face: [gx - x, gz - z], pub_name: p.name.clone() }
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

/// Who drinks in a beer garden: one of the ordinary townspeople (`look::TOWN`: the ten models,
/// not the townsfolk with their prams and trolleys), a woman at one table spot in five and
/// otherwise a man, by where they sit, at their own height.
pub(crate) fn drinker_look(look: Look, x: f32, z: f32) -> Look {
    const MEN: [u32; 8] = [0, 1, 2, 3, 4, 7, 8, 9];
    let h = hash((x * 4.0).round() as i32, (z * 4.0).round() as i32, 957);
    let model = if h % 5 == 0 { 5 + (h >> 8) % 2 } else { MEN[((h >> 8) % 8) as usize] };
    Look::Town(look.to_u32() & 0xffff).wearing(model)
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

/// The screen nearest the player that is on, if any is within `RANGE`: how far off it is, how
/// loud, and its side in the camera's view (-1 left .. 1 right).
pub(crate) fn heard(s: &Sim) -> Option<(f32, f32, f32)> {
    if !on(s.hour) {
        return None;
    }
    let (px, pz) = (s.player.x, s.player.z);
    let sc = screens().iter().min_by(|a, b| (a.x - px).hypot(a.z - pz).total_cmp(&(b.x - px).hypot(b.z - pz)))?;
    let d = (sc.x - px).hypot(sc.z - pz);
    if d > RANGE {
        return None;
    }
    let (c, t) = (s.cam.pos, s.cam.target);
    let (fx, fz) = (t.x - c.x, t.z - c.z);
    let f = fx.hypot(fz).max(1e-4);
    let (rx, rz) = (-fz / f, fx / f);
    let (dx, dz) = (sc.x - c.x, sc.z - c.z);
    let pan = ((dx * rx + dz * rz) / dx.hypot(dz).max(1.0)).clamp(-1.0, 1.0);
    Some((d, (1.0 - d / RANGE).clamp(0.0, 1.0).powf(1.6), pan))
}

/// The screens' part of the simulation: a goal asked for by the harness.
#[derive(Default)]
pub(crate) struct State {
    pub(crate) forced: Option<f32>,
}

impl Sim {
    /// What the screens show now.
    pub(crate) fn telly(&self) -> Telly {
        telly(self.time, self.garden.forced)
    }
}

pub(crate) struct Garden;

impl Feature for Garden {
    fn name(&self) -> &'static str {
        "garden"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["garden"]
    }

    /// `garden [deg] [dist]`: stand in the Drovers Arms' beer garden `dist` metres (9) from the
    /// screen, `deg` round from straight in front of it, looking at it. `garden goal`: a goal for
    /// the home side now.
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        if args.first() == Some(&"goal") {
            cx.sim.garden.forced = Some(cx.sim.time);
            return;
        }
        let n = |i: usize, d: f32| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(d);
        if let Some(s) = screens().first() {
            let (a, d) = (n(0, 0.0).to_radians(), n(1, 9.0));
            let (fx, fz) = (s.face[0], s.face[1]);
            let (ux, uz) = (fx * a.cos() - fz * a.sin(), fz * a.cos() + fx * a.sin());
            let (x, z) = (s.x + ux * d, s.z + uz * d);
            cx.sim.stand(x, z, (s.x - x).atan2(s.z - z));
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["garden_d", "garden_vol", "garden_pan", "garden_on", "garden_score", "garden_goals", "garden_drinkers", "garden_cheer"]
    }

    fn snapshot(&self, sim: &Sim, _story: &Director) -> String {
        let (d, v, p) = heard(sim).unwrap_or((-1.0, 0.0, 0.0));
        let tv = sim.telly();
        let drink = |h: &&crate::sim::Human| sim.crowd.stay(h.id).is_some_and(|s| matches!(s.spot.act, crate::crowd::Act::Drink | crate::crowd::Act::DrinkSat));
        let drinkers = sim.humans.iter().filter(drink).count();
        let cheer = sim.humans.iter().filter(drink).filter(|h| h.gesture == crate::gesture::CHEER || h.gesture == crate::gesture::GROAN).count();
        format!(
            ",\"garden_d\":{d:.1},\"garden_vol\":{v:.3},\"garden_pan\":{p:.2},\"garden_on\":{},\"garden_score\":\"{} {}-{} {} {}'\",\"garden_goals\":{},\"garden_drinkers\":{drinkers},\"garden_cheer\":{cheer}",
            on(sim.hour),
            tv.sides[0],
            tv.score[0],
            tv.score[1],
            tv.sides[1],
            tv.minute,
            tv.goals
        )
    }

    fn frame(&mut self, cx: &mut Cx) {
        let (_, v, p) = heard(cx.sim).unwrap_or((-1.0, 0.0, 0.0));
        let tv = cx.sim.telly();
        crate::js::panel("garden", &format!("{{\"vol\":{v:.3},\"pan\":{p:.2},\"goals\":{},\"since\":{:.2}}}", tv.goals, tv.since_goal.min(999.0)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// The Drovers Arms' beer garden of an afternoon: drinkers at the tables and stood round,
    /// mostly men, every one with a pint and staying in the garden; a goal on the screen and
    /// those for a side cheer or groan; in the morning the garden is empty.
    #[test]
    fn the_drovers_beer_garden_drinks_and_watches() {
        use crate::sim::Input;
        let pl = crate::roads::net().layout.place("The Drovers Arms").unwrap();
        let (gx, gz) = at(pl, -21.5, -10.0);
        let mut s = Sim::new(5);
        s.hour = 15.0;
        s.stand(gx - 30.0, gz, 0.0);
        let inp = Input::default();
        for _ in 0..(12 * 30) {
            s.step(&inp, 1.0 / 30.0);
        }
        let drinkers = |s: &Sim| -> Vec<(u32, u8, f32, f32, Option<u32>)> {
            s.humans
                .iter()
                .filter(|h| s.crowd.stay(h.id).is_some_and(|q| matches!(q.spot.act, crate::crowd::Act::Drink | crate::crowd::Act::DrinkSat)))
                .filter(|h| !h.dead)
                .map(|h| (h.id, h.gesture, h.x, h.z, h.look.town_model()))
                .collect()
        };
        let d = drinkers(&s);
        assert!(d.len() >= 8, "{} drinkers in the afternoon", d.len());
        let women = d.iter().filter(|q| matches!(q.4, Some(5 | 6))).count();
        assert!(women * 2 < d.len(), "{women} of {} drinkers are women", d.len());
        for q in &d {
            assert!(crate::gesture::holds_pint(q.1), "a drinker without a pint (gesture {})", q.1);
            // (in the garden: its fence is GARDEN, in the site's frame)
            let (dx, dz) = (q.2 - pl.x, q.3 - pl.z);
            let (lx, lz) = (-dx * pl.face[1] + dz * pl.face[0], -(dx * pl.face[0] + dz * pl.face[1]));
            assert!(lx > GARDEN.0 - 0.5 && lx < GARDEN.2 + 0.5 && lz > GARDEN.1 - 1.5 && lz < GARDEN.3 + 0.5, "a drinker out of the garden at {lx:.1}, {lz:.1}");
        }
        // a goal: a cheer or a groan from those for a side
        s.garden.forced = Some(s.time);
        for _ in 0..30 {
            s.step(&inp, 1.0 / 30.0);
        }
        let d2 = drinkers(&s);
        let up = d2.iter().filter(|q| q.1 == crate::gesture::CHEER || q.1 == crate::gesture::GROAN).count();
        assert!(up >= d2.len() / 3, "only {up} of {} take the goal in", d2.len());
        // the morning: nobody
        s.hour = 9.0;
        for _ in 0..(3 * 30) {
            s.step(&inp, 1.0 / 30.0);
        }
        assert_eq!(drinkers(&s).len(), 0, "drinkers in the morning");
    }
}
