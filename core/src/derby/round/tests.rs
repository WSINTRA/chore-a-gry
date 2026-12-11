//! The round's rules, one at a time: who is out and when, what a knock does to a van by where it
//! lands, how a round is won, how a driver picks whom to go for, and what the page and the
//! snapshot are told at each part. (`derby/tests.rs` plays a whole round through; these set up
//! the case each rule is about.)
use super::*;
use crate::derby::tally::{self, FIELD};
use crate::derby::{BitKind, Derby};
use crate::feature::Feature;
use crate::sim::{Event, Input};
use crate::story::Director;
use crate::world::ground_y;

const DT: f32 = 1.0 / 60.0;

/// The Green with nobody else about, him on it (as `derby/tests.rs` has it).
fn sim() -> Sim {
    let mut s = Sim::new(7);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s.rig().him.x = -30.0;
    s.rig().him.z = -45.0;
    s.rig().him.y = ground_y(-30.0, -45.0);
    s.step(&Input::default(), DT);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s.hour = 14.0;
    s
}

/// A round begun as the harness's `derby fire` begins it: six vans stood on The Green as if he
/// had brought them, him at the wheel of a seventh.
fn begun(s: &mut Sim) -> Round {
    let mut field: Vec<u32> = (0..FIELD - 1).map(|k| tally::stand_van(s, k)).collect();
    field.push(tally::sit_him_in_a_van(s, &field));
    let mut r = Round::default();
    r.begin(s, &field);
    assert_eq!(r.vans.len(), FIELD);
    r
}

/// One frame: his keys as the round has them, the town, the round.
fn step(s: &mut Sim, r: &mut Round, d: &Director) {
    step_with(s, r, d, |_| {});
}

/// One frame, with something done to the town after its step and before the round looks.
fn step_with(s: &mut Sim, r: &mut Round, d: &Director, rig: impl FnOnce(&mut Sim)) {
    let mut inp = Input::default();
    r.keys(s, &mut inp);
    s.step(&inp, DT);
    rig(s);
    r.tick(s, d);
}

/// Frames until the round is in `ph` (at most `secs`).
fn until(s: &mut Sim, r: &mut Round, d: &Director, ph: Phase, secs: f32) {
    for _ in 0..(secs / DT) as usize {
        if r.phase == ph {
            return;
        }
        step(s, r, d);
    }
    assert_eq!(r.phase, ph, "the round got to {ph:?} in {secs} s");
}

fn car_mut(s: &mut Sim, id: u32) -> &mut Car {
    s.rig().vehicles.iter_mut().find(|c| c.id == id).expect("the van")
}

/// Van `k`'s health set to a part of its whole.
fn set_hp(s: &mut Sim, r: &Round, k: usize, part: f32) {
    let c = car_mut(s, r.vans[k].car.id());
    c.hp = c.kind.spec().hp * part;
}

/// What the page's panel `derby` is told this time (`{}`: nothing).
fn panel(r: &mut Round, s: &Sim) -> String {
    let mut page = Page::default();
    r.hud(s, &mut page);
    page.panel("derby").done()
}

fn his(r: &Round) -> usize {
    r.vans.iter().position(|v| v.him).expect("his van")
}

// ---------------------------------------------------------------------------------------------
// Who is out
// ---------------------------------------------------------------------------------------------

/// Every van held still from the flag: none is counted still in the first `GRACE` seconds, so
/// all go out together, stalled, `GRACE + STALL` seconds after the flag (not `STALL`), and
/// with nobody left moving nobody wins.
#[test]
fn a_van_stood_still_eight_seconds_after_the_grace_is_out() {
    let mut s = sim();
    let d = Director::new("");
    let mut r = begun(&mut s);
    until(&mut s, &mut r, &d, Phase::Run, LINEUP + COUNT + 1.0);
    let seats: Vec<(u32, f32, f32)> = r.vans.iter().map(|v| (v.car.id(), v.seat.0, v.seat.1)).collect();
    let hold = |s: &mut Sim| {
        for (id, x, z) in &seats {
            let c = car_mut(s, *id);
            (c.x, c.z, c.vx, c.vz) = (*x, *z, 0.0, 0.0);
        }
    };
    let mut out_at = None;
    for _ in 0..((GRACE + STALL + 2.0) / DT) as usize {
        let t = r.t;
        step_with(&mut s, &mut r, &d, hold);
        if r.phase != Phase::Run {
            out_at = Some(t + DT);
            break;
        }
        assert!(r.vans.iter().all(|v| v.out.is_none()), "nobody out at {:.2} s", r.t);
    }
    let out_at = out_at.expect("the round ended");
    assert!((out_at - (GRACE + STALL)).abs() < 2.5 * DT, "out {out_at:.3} s after the flag, not {}", GRACE + STALL);
    assert!(r.vans.iter().all(|v| v.out == Some(Out::Stalled)), "{:?}", r.vans.iter().map(|v| v.out).collect::<Vec<_>>());
    assert_eq!((r.phase, r.result), (Phase::Finish, "none"));
    assert_eq!((r.card.0, r.card.1.as_str()), ("ALL OUT", "NOBODY LEFT MOVING"));
}

/// A van that moves, if only for a moment, starts its count of seconds still again: held still
/// but for one nudge five seconds after the flag, it is still in when the rest go out, and as
/// the last one moving it wins.
#[test]
fn moving_again_starts_the_count_again_and_the_last_one_moving_wins() {
    let mut s = sim();
    let d = Director::new("");
    let mut r = begun(&mut s);
    until(&mut s, &mut r, &d, Phase::Run, LINEUP + COUNT + 1.0);
    let k = (0..r.vans.len()).find(|k| !r.vans[*k].him).unwrap();
    let seats: Vec<(u32, f32, f32)> = r.vans.iter().map(|v| (v.car.id(), v.seat.0, v.seat.1)).collect();
    let nudged = seats[k].0;
    while r.phase == Phase::Run {
        let t = r.t;
        step_with(&mut s, &mut r, &d, |s| {
            for (id, x, z) in &seats {
                let c = car_mut(s, *id);
                (c.x, c.z, c.vx, c.vz) = (*x, *z, 0.0, 0.0);
                if *id == nudged && (5.0..5.0 + DT).contains(&t) {
                    c.vz = 2.0;
                }
            }
        });
        assert!(r.t < GRACE + STALL + 1.0 || r.phase != Phase::Run, "the round went on");
    }
    assert_eq!(r.vans[k].out, None, "the nudged van is still in");
    assert!(r.vans.iter().enumerate().all(|(j, v)| j == k || v.out == Some(Out::Stalled)));
    assert_eq!(r.result, "other");
    assert_eq!(r.winner, Some(r.vans[k].num));
    // (he is out, so the card is his knock-out, with who won)
    assert_eq!((r.card.0, r.card.1.clone()), ("KNOCKED OUT", format!("No. {} WINS", r.vans[k].num)));
}

/// A van with its health gone is out, wrecked, the next frame; so is one gone from the town
/// (towed, tidied away). The black flag goes up for each.
#[test]
fn a_wrecked_van_or_one_gone_is_out() {
    let mut s = sim();
    let d = Director::new("");
    let mut r = begun(&mut s);
    until(&mut s, &mut r, &d, Phase::Run, LINEUP + COUNT + 1.0);
    let drivers: Vec<usize> = (0..r.vans.len()).filter(|k| !r.vans[*k].him).collect();
    let (a, b) = (drivers[0], drivers[1]);
    let wrecked = r_id(&r, a);
    step_with(&mut s, &mut r, &d, |s| car_mut(s, wrecked).hp = 0.0);
    assert_eq!(r.vans[a].out, Some(Out::Wrecked));
    assert_eq!(r.flag.0, Flag::Black);
    let gone = r.vans[b].car.id();
    step_with(&mut s, &mut r, &d, |s| s.rig().vehicles.retain(|c| c.id != gone));
    assert_eq!(r.vans[b].out, Some(Out::Wrecked), "gone from the town is wrecked");
    assert_eq!(r.left(), FIELD - 2);
    assert_eq!(r.phase, Phase::Run, "the rest go on");
}

fn r_id(r: &Round, k: usize) -> u32 {
    r.vans[k].car.id()
}

/// Him getting out of his van means he is out: his card, the page told he is not in, the
/// snapshot's reason; the round goes on without him until the judges call it `AFTER_HIM`
/// seconds later, for the healthiest of those still in.
#[test]
fn him_getting_out_means_he_is_out_and_the_judges_call_it_after() {
    let mut s = sim();
    let d = Director::new("");
    let mut r = begun(&mut s);
    until(&mut s, &mut r, &d, Phase::Run, LINEUP + COUNT + 1.0);
    let me = his(&r);
    let p = s.him();
    s.stand(p.x + 3.0, p.z + 3.0, 0.0);
    step(&mut s, &mut r, &d);
    assert_eq!(r.vans[me].out, Some(Out::Left));
    assert_eq!(r.his_out(), "left");
    assert_eq!((r.card.0, r.card.1.as_str()), ("OUT", "KNOCKED OUT"));
    assert!(panel(&mut r, &s).contains("\"in\":false"));
    assert_eq!(r.phase, Phase::Run, "it goes on without him");
    // the drivers in a known order of health: the last of them the best kept
    let drivers: Vec<usize> = (0..r.vans.len()).filter(|k| !r.vans[*k].him).collect();
    for (i, k) in drivers.iter().enumerate() {
        set_hp(&mut s, &r, *k, 0.3 + 0.1 * i as f32);
    }
    let best = *drivers.last().unwrap();
    // (time passed: the judges call it at `AFTER_HIM` after he went out)
    r.t = r.him_out_t.unwrap() + AFTER_HIM - 0.5 * DT;
    step(&mut s, &mut r, &d);
    assert_eq!(r.phase, Phase::Finish);
    assert_eq!(r.result, "other");
    assert_eq!(r.winner, Some(r.vans[best].num), "the healthiest of those still in");
    assert_eq!(r.card.1, format!("No. {} WINS", r.vans[best].num));
}

// ---------------------------------------------------------------------------------------------
// How a round is won
// ---------------------------------------------------------------------------------------------

/// All six drivers wrecked at once: he is the last one moving, and wins.
#[test]
fn he_wins_as_the_last_one_moving() {
    let mut s = sim();
    let d = Director::new("");
    let mut r = begun(&mut s);
    until(&mut s, &mut r, &d, Phase::Run, LINEUP + COUNT + 1.0);
    let ids: Vec<u32> = r.vans.iter().filter(|v| !v.him).map(|v| v.car.id()).collect();
    step_with(&mut s, &mut r, &d, |s| {
        for id in &ids {
            car_mut(s, *id).hp = 0.0;
        }
    });
    assert_eq!(r.phase, Phase::Finish);
    assert_eq!(r.result, "him");
    assert_eq!(r.winner, Some(HIS_NUMBER));
    assert_eq!((r.card.0, r.card.1.as_str()), ("WINNER!", "No. 7: LAST ONE MOVING"));
    assert_eq!(r.flag.0, Flag::Chequered);
}

/// At the time cap with several still going, the judges pick the healthiest of those still in:
/// not one that is out, however whole it is. Him, when he is the best kept; a driver, when one
/// is better kept than him.
#[test]
fn at_the_time_cap_the_judges_pick_the_healthiest_still_in() {
    for his_best in [true, false] {
        let mut s = sim();
        let d = Director::new("");
        let mut r = begun(&mut s);
        until(&mut s, &mut r, &d, Phase::Run, LINEUP + COUNT + 1.0);
        let me = his(&r);
        let drivers: Vec<usize> = (0..r.vans.len()).filter(|k| *k != me).collect();
        // one driver out (stalled) and whole; one in and nearly whole; the rest knocked about
        let (out, good) = (drivers[0], drivers[1]);
        r.vans[out].out = Some(Out::Stalled);
        set_hp(&mut s, &r, out, 1.0);
        for k in &drivers[2..] {
            set_hp(&mut s, &r, *k, 0.3);
        }
        set_hp(&mut s, &r, good, 0.8);
        set_hp(&mut s, &r, me, if his_best { 0.9 } else { 0.5 });
        r.t = ROUND_MAX - 0.5 * DT;
        step(&mut s, &mut r, &d);
        assert_eq!(r.phase, Phase::Finish, "time");
        if his_best {
            assert_eq!(r.result, "him");
            assert_eq!((r.card.0, r.card.1.as_str()), ("WINNER!", "No. 7: ON THE JUDGES' CALL"));
        } else {
            assert_eq!(r.result, "other");
            assert_eq!(r.winner, Some(r.vans[good].num), "the healthiest still in, not the whole one that is out");
            assert_eq!((r.card.0, r.card.1.clone()), ("BEATEN", format!("No. {} WINS ON THE JUDGES' CALL", r.vans[good].num)));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Knocks
// ---------------------------------------------------------------------------------------------

fn bang(s: &mut Sim, id: u32, by: u32, end: i8, hard: f32) {
    crate::derby::hear(s, &Event::Knocked { id, by, end, hard });
}

/// Where a knock lands decides which end is bent: the nose, the tail or the sides, each by
/// `(hard - 3) / 40` (nothing under 3 m/s), never past 1; a knock on a van not in the field is
/// nobody's.
#[test]
fn a_knock_bends_the_end_it_lands_on_by_how_hard() {
    let mut s = sim();
    let d = Director::new("");
    let mut r = begun(&mut s);
    let me = his(&r);
    let k = (0..r.vans.len()).find(|k| *k != me).unwrap();
    let (id, by) = (r.vans[k].car.id(), r.vans[me].car.id());
    let before: Vec<[f32; 3]> = r.vans.iter().map(|v| v.dents).collect();
    step_with(&mut s, &mut r, &d, |s| {
        bang(s, id, by, 1, 23.0);
        bang(s, id, by, -1, 13.0);
        bang(s, id, by, 0, 7.0);
        bang(s, by, id, 1, 2.5);
        bang(s, 99_999, id, 1, 30.0);
    });
    let got = r.vans[k].dents;
    let want = [before[k][0] + 0.5, before[k][1] + 0.25, before[k][2] + 0.1];
    for i in 0..3 {
        assert!((got[i] - want[i]).abs() < 1e-4, "nose, tail, sides: {got:?}, not {want:?}");
    }
    assert_eq!(r.vans[me].dents, before[me], "under 3 m/s bends nothing");
    // more of the same: no end bends past 1
    for _ in 0..4 {
        step_with(&mut s, &mut r, &d, |s| bang(s, id, by, 1, 23.0));
    }
    assert_eq!(r.vans[k].dents[0], 1.0);
    // what the renderer is handed is the same
    let shown = r.show();
    assert_eq!(shown.vans[k].dents, r.vans[k].dents);
}

/// Hard knocks knock bits off: a bumper off a nose (one only: it has one), else a panel in the
/// van's own colour or a hubcap; they fall to the ground and lie there, and no more than 40 lie
/// about. Soft knocks knock nothing off.
#[test]
fn hard_knocks_knock_bits_off() {
    let mut s = sim();
    let d = Director::new("");
    let mut r = begun(&mut s);
    let me = his(&r);
    let k = (0..r.vans.len()).find(|k| *k != me).unwrap();
    let (id, by) = (r.vans[k].car.id(), r.vans[me].car.id());
    for _ in 0..30 {
        step_with(&mut s, &mut r, &d, |s| bang(s, id, by, 1, 8.0));
    }
    assert!(r.bits.is_empty(), "knocks of 8 m/s knock nothing off");
    for f in 0..120 {
        step_with(&mut s, &mut r, &d, |s| {
            for _ in 0..6 {
                bang(s, id, by, if f % 2 == 0 { 1 } else { 0 }, 15.0);
            }
        });
    }
    assert!(!r.bits.is_empty(), "hard knocks knock bits off");
    assert!(r.bits.len() <= 40, "{} bits", r.bits.len());
    assert_eq!(r.bits.iter().filter(|b| b.kind == BitKind::Bumper).count(), 1, "one bumper, off its nose");
    assert!(!r.vans[k].bumper);
    for b in &r.bits {
        match b.kind {
            BitKind::Hubcap => assert_eq!(b.color, 0xb4b8bc),
            _ => assert_eq!(b.color, r.vans[k].color, "in the van's own colour"),
        }
    }
    for _ in 0..30 {
        step(&mut s, &mut r, &d);
    }
    assert!(r.bits.iter().all(|b| b.fall == 1.0), "on the ground");
    assert_eq!(r.show().bits, r.bits);
}

// ---------------------------------------------------------------------------------------------
// The drivers' minds
// ---------------------------------------------------------------------------------------------

/// Van `k` at the middle facing +z, everybody else out of the round but `others`, put where
/// asked (x, z offsets from it).
fn place(s: &mut Sim, r: &mut Round, k: usize, others: &[(usize, f32, f32)]) {
    let (x, z) = (MID.0, MID.1);
    for (j, v) in r.vans.iter_mut().enumerate() {
        v.out = if j == k || others.iter().any(|o| o.0 == j) { None } else { Some(Out::Stalled) };
        v.think = 0.0;
        v.target = None;
        v.turn = 0.0;
        v.unstick = 0.0;
        v.jammed = 0.0;
    }
    let me = car_mut(s, r.vans[k].car.id());
    (me.x, me.z, me.h, me.vx, me.vz) = (x, z, 0.0, 0.0, 0.0);
    for &(j, dx, dz) in others {
        let c = car_mut(s, r.vans[j].car.id());
        (c.x, c.z, c.h, c.vx, c.vz) = (x + dx, z + dz, 0.0, 0.0, 0.0);
    }
}

/// Whom a driver goes for: somebody still in, never itself nor one that is out; him rather
/// than a driver as far off (a quarter nearer, by their reckoning), a driver much nearer
/// rather than him; and when its man goes out, somebody else at once.
#[test]
fn a_driver_picks_somebody_still_in_him_rather_than_another_as_far() {
    let mut s = sim();
    let mut r = begun(&mut s);
    let me = his(&r);
    let drivers: Vec<usize> = (0..r.vans.len()).filter(|k| *k != me).collect();
    let (k, other) = (drivers[0], drivers[1]);
    let id = |r: &Round, j: usize| Some(r.vans[j].car.id());
    // as far: him (the noise of the pick is under the quarter it takes off his distance)
    place(&mut s, &mut r, k, &[(me, 0.0, 40.0), (other, 0.0, -40.0)]);
    r.drive(&s, k, DT);
    assert_eq!(r.vans[k].target, id(&r, me), "him rather than a driver as far");
    // a driver much nearer: the driver
    place(&mut s, &mut r, k, &[(me, 0.0, 40.0), (other, 0.0, -8.0)]);
    r.drive(&s, k, DT);
    assert_eq!(r.vans[k].target, id(&r, other), "a driver much nearer");
    // its man out: somebody else, without waiting to think again
    r.vans[k].think = 5.0;
    r.vans[other].out = Some(Out::Wrecked);
    r.drive(&s, k, DT);
    assert_eq!(r.vans[k].target, id(&r, me), "its man out, somebody else");
    // over many picks: never itself, never one out
    place(&mut s, &mut r, k, &[(me, 15.0, 10.0), (other, -12.0, -6.0), (drivers[2], 4.0, 20.0)]);
    for _ in 0..200 {
        r.vans[k].think = 0.0;
        r.drive(&s, k, DT);
        let t = r.vans[k].target.expect("somebody");
        let j = r.vans.iter().position(|v| v.car.id() == t).unwrap();
        assert!(j != k && r.vans[j].out.is_none(), "went for {j}");
    }
}

/// How a driver goes at its man: backs into one behind it (to save its radiator); swings round
/// to bring its tail to bear on one close in front; drives at one far off; and a driver who goes
/// in nose first drives at one behind it too.
#[test]
fn a_driver_backs_into_its_man_rather_than_going_in_nose_first() {
    let mut s = sim();
    let mut r = begun(&mut s);
    let me = his(&r);
    let k = (0..r.vans.len()).find(|k| *k != me).unwrap();
    for nose in [false, true] {
        r.vans[k].nose = nose;
        // behind it
        place(&mut s, &mut r, k, &[(me, 0.0, -9.0)]);
        let (th, st) = r.drive(&s, k, DT);
        if nose {
            assert_eq!(th, 1.0, "nose first: forward, turning");
            assert!(st.abs() > 0.5);
        } else {
            assert_eq!(th, -1.0, "backs into him");
            assert!(st.abs() < 0.2, "straight back at him: {st}");
        }
        // far in front: at him
        place(&mut s, &mut r, k, &[(me, 0.0, 25.0)]);
        let (th, st) = r.drive(&s, k, DT);
        assert_eq!(th, 1.0);
        assert!(st.abs() < 0.2);
        // close in front: swings round to back in (or, nose first, straight at him)
        place(&mut s, &mut r, k, &[(me, 0.0, 6.0)]);
        let (th, st) = r.drive(&s, k, DT);
        if nose {
            assert_eq!(th, 1.0);
        } else {
            assert!(th > 0.0 && st.abs() == 1.0 && r.vans[k].turn > 0.0, "swinging round: {th} {st}");
        }
    }
}

// ---------------------------------------------------------------------------------------------
// What the page, the snapshot and the renderer are told
// ---------------------------------------------------------------------------------------------

/// The panel, the snapshot and the renderer's state through each part: the line-up (red flag,
/// seven in, his number and health), the count (three, two, one), the round (green, GO! for a
/// moment), the finish (chequered, the card held), and idle (the page told once it is off, then
/// nothing; the tyres drawn until he has gone off a way, the wrecks after that too).
#[test]
fn the_page_and_the_snapshot_are_told_each_part() {
    let mut s = sim();
    let d = Director::new("");
    let mut dby = Derby::default();
    dby.round = begun(&mut s);
    let r = &mut dby.round;
    // the line-up
    let p = panel(r, &s);
    for want in ["\"on\":true", "\"ph\":\"lineup\"", "\"count\":-1", "\"flag\":\"red\"", "\"left\":7", "\"field\":7", "\"num\":7", "\"hp\":1.00", "\"in\":true"] {
        assert!(p.contains(want), "{want} in {p}");
    }
    let show = r.show();
    assert!(show.arena && show.vans.len() == FIELD && show.flag.0 == Flag::Red);
    let mine = show.vans.iter().find(|b| b.num == HIS_NUMBER).expect("his number on his van");
    assert_eq!(mine.roof, ROOFS[0], "a novice's white roof");
    let mut nums: Vec<u8> = show.vans.iter().map(|b| b.num).collect();
    nums.sort();
    nums.dedup();
    assert_eq!(nums.len(), FIELD, "every number its own");
    assert!(show.vans.iter().filter(|b| b.num != HIS_NUMBER).all(|b| ROOFS[1..].contains(&b.roof)));
    assert_eq!(show.marshal, arena::marshal());
    let snap = dby.snapshot(&s, &d);
    for want in ["\"derby\":\"lineup\"", "\"derby_left\":7", "\"derby_hp\":1.00", "\"derby_out\":\"\"", "\"derby_won\":\"\"", "\"derby_played\":1", "\"derby_bits\":0", "\"derby_wrecks\":0", "\"derby_bangers\":7"] {
        assert!(snap.contains(want), "{want} in {snap}");
    }
    let r = &mut dby.round;
    // the count: three, two, one, the red flag still up
    until(&mut s, r, &d, Phase::Count, LINEUP + 1.0);
    let mut counts = vec![];
    while r.phase == Phase::Count {
        let p = panel(r, &s);
        assert!(p.contains("\"ph\":\"count\"") && p.contains("\"flag\":\"red\""), "{p}");
        let n = p.split("\"count\":").nth(1).unwrap().split(',').next().unwrap().to_string();
        if counts.last() != Some(&n) {
            counts.push(n);
        }
        step(&mut s, r, &d);
    }
    assert_eq!(counts, ["3", "2", "1"]);
    // the round: green, GO! for a moment and then no card
    let p = panel(r, &s);
    assert!(p.contains("\"ph\":\"run\"") && p.contains("\"flag\":\"green\"") && p.contains("\"card\":\"GO!\""), "{p}");
    for _ in 0..(4.0 / DT) as usize {
        step(&mut s, r, &d);
    }
    if r.phase == Phase::Run && r.vans.iter().all(|v| v.out.is_none()) {
        assert!(panel(r, &s).contains("\"card\":\"\""), "GO! taken down");
    }
    // the finish: him the last moving
    let ids: Vec<u32> = r.vans.iter().filter(|v| !v.him).map(|v| v.car.id()).collect();
    step_with(&mut s, r, &d, |s| {
        for id in &ids {
            car_mut(s, *id).hp = 0.0;
        }
    });
    assert_eq!(r.phase, Phase::Finish);
    for _ in 0..(5.0 / DT) as usize {
        step(&mut s, r, &d);
    }
    let p = panel(r, &s);
    assert!(p.contains("\"ph\":\"finish\"") && p.contains("\"flag\":\"chequered\"") && p.contains("\"card\":\"WINNER!\"") && p.contains("\"left\":1"), "the card held through the finish: {p}");
    let snap = dby.snapshot(&s, &d);
    assert!(snap.contains("\"derby\":\"finish\"") && snap.contains("\"derby_won\":\"him\""), "{snap}");
    let r = &mut dby.round;
    // idle again: told once, then nothing
    until(&mut s, r, &d, Phase::Idle, FINISH);
    assert_eq!(panel(r, &s), "{\"on\":false}");
    assert_eq!(panel(r, &s), "{}", "told once");
    assert_eq!(r.left(), 0);
    let show = r.show();
    assert!(show.arena && show.vans.len() == FIELD && show.flag.0 == Flag::None, "the tyres and the wrecks stay");
    let snap = dby.snapshot(&s, &d);
    assert!(snap.contains("\"derby\":\"idle\"") && snap.contains("\"derby_left\":0") && snap.contains("\"derby_won\":\"him\""), "{snap}");
    assert!(snap.contains("\"derby_wrecks\":7") && snap.contains("\"derby_bangers\":0"), "{snap}");
    // he goes off a way: taken down, but for the wrecks
    let r = &mut dby.round;
    s.stand(MID.0 + TAKEN_DOWN + 10.0, MID.1, 0.0);
    step(&mut s, r, &d);
    let show = r.show();
    assert!(!show.arena && show.bits.is_empty() && show.flag.0 == Flag::None, "taken down");
    assert!(show.vans.len() == FIELD && show.vans.iter().all(|b| b.burnt), "the wrecks stay");
}

// ---------------------------------------------------------------------------------------------
// After the round: the wrecks
// ---------------------------------------------------------------------------------------------

/// A round he wins (the six drivers' health gone at once), played to its end.
fn won(s: &mut Sim, r: &mut Round, d: &Director) {
    until(s, r, d, Phase::Run, LINEUP + COUNT + 1.0);
    let ids: Vec<u32> = r.vans.iter().filter(|v| !v.him).map(|v| v.car.id()).collect();
    step_with(s, r, d, |s| {
        for id in &ids {
            car_mut(s, *id).hp = 0.0;
        }
    });
    until(s, r, d, Phase::Idle, FINISH + 1.0);
}

/// Every van of the field as the round leaves it: a cold burnt-out shell (no fire, no glass:
/// `Car::wreck`), with none of a banger's rules, nobody in it, standing where it stopped.
fn all_wrecks(s: &Sim, ids: &[u32]) {
    for id in ids {
        let c = s.car(*id).unwrap_or_else(|| panic!("van {id} still stands"));
        assert!(c.wreck && c.hp <= 0.0 && c.burn < 0.0, "van {id} burnt out");
        assert!(c.wreck_t >= crate::sim::WRECK_SMOULDER, "van {id} cold: no flames, no smoke");
        assert!(c.stripped.is_none(), "van {id} has no banger's rules left");
        assert!(c.driver == Driver::None && c.ai.is_none(), "nobody in van {id}");
        assert!(on_the_green(c.x, c.z), "van {id} on The Green");
        assert!(!tally::counts(c), "a wreck never counts towards another round");
    }
}

fn on_the_green(x: f32, z: f32) -> bool {
    tally::on_green(x, z)
}

/// The end of a round, won or stopped: he is out of his van, and all seven are burnt-out shells
/// where they stopped, with no banger's rules; he cannot get into one; nobody rings the police;
/// they stand when he has gone far enough off for the tyres to come down and for the town to
/// have tidied away any knocked car he left (but not so far as to let go of The Green), and when
/// one is shoved and left long enough for a fresh wreck to have cooled away. The renderer gets
/// them, burnt, with their numbers and dents, with or without the arena.
#[test]
fn after_the_round_the_bangers_are_burnt_out_shells_that_stay() {
    for stopped in [false, true] {
        let mut s = sim();
        let d = Director::new("");
        let mut r = begun(&mut s);
        let ids: Vec<u32> = r.vans.iter().map(|v| v.car.id()).collect();
        if stopped {
            until(&mut s, &mut r, &d, Phase::Run, LINEUP + COUNT + 1.0);
            r.end(&mut s, false);
        } else {
            won(&mut s, &mut r, &d);
            assert_eq!(r.result, "him");
        }
        assert_eq!(r.phase, Phase::Idle);
        assert_eq!(s.him().car, None, "he is out of his van (stopped: {stopped})");
        all_wrecks(&s, &ids);
        assert_eq!(r.wrecks(&s), FIELD);
        assert!(s.cars().iter().all(|c| c.stripped.is_none()), "no banger left in the town");
        let show = r.show();
        assert!(show.arena && show.vans.len() == FIELD && show.vans.iter().all(|b| b.burnt));
        // he cannot drive off in one: F by its door gets him nothing
        let (x, z, h) = s.car(ids[0]).map(|c| (c.local(1.9, 0.3), c.h)).map(|((x, z), h)| (x, z, h)).unwrap();
        s.stand(x, z, h);
        s.step(&Input { use_pressed: true, ..Input::default() }, DT);
        for _ in 0..(3.0 / DT) as usize {
            step(&mut s, &mut r, &d);
        }
        assert_eq!(s.him().car, None, "nobody gets into a wreck");
        assert_eq!(s.wanted(), 0, "the police are not called");
        // shoved and left: it is not cleared away as a fresh wreck would be
        car_mut(&mut s, ids[1]).vx = 2.0;
        for _ in 0..((crate::sim::WRECK_GONE - crate::sim::WRECK_SMOULDER + 5.0) / DT) as usize {
            step(&mut s, &mut r, &d);
        }
        assert!(s.car(ids[1]).is_some_and(|c| c.wreck), "a shoved wreck still stands");
        // he goes off past where the tyres come down and past where the town tidies away a
        // knocked car: the wrecks stand while The Green is loaded
        s.stand(MID.0 + 310.0, MID.1, 0.0);
        for _ in 0..(2.0 / DT) as usize {
            step(&mut s, &mut r, &d);
        }
        assert!(s.world().cells.contains_key(&crate::grid::cell_of(MID.0, MID.1)), "The Green still loaded 310 m off");
        all_wrecks(&s, &ids);
        let show = r.show();
        assert!(!show.arena && show.bits.is_empty(), "the tyres taken down");
        assert!(show.vans.len() == FIELD && show.vans.iter().all(|b| b.burnt), "the wrecks drawn still");
    }
}

/// A new round clears the last one's wrecks off the green, all of them gone from the town at
/// once (not left behind, not marked to go some time), and runs as any round does: seven
/// bangers, none of them a wreck, the line-up, the count, the run, the finish, and seven new
/// wrecks after it.
#[test]
fn a_new_round_clears_the_wrecks_and_runs_as_ever() {
    let mut s = sim();
    let d = Director::new("");
    let mut r = begun(&mut s);
    let old: Vec<u32> = r.vans.iter().map(|v| v.car.id()).collect();
    won(&mut s, &mut r, &d);
    all_wrecks(&s, &old);
    // the next seven
    s.stand(MID.0, MID.1 - 30.0, 0.0);
    let mut field: Vec<u32> = (0..FIELD - 1).map(|k| tally::stand_van(&mut s, k)).collect();
    field.push(tally::sit_him_in_a_van(&mut s, &field));
    r.begin(&mut s, &field);
    assert!(old.iter().all(|id| s.car(*id).is_none()), "the old wrecks are gone");
    assert!(s.cars().iter().all(|c| !c.wreck), "nothing burnt out on the green");
    assert_eq!(r.wrecks(&s), 0);
    assert_eq!(r.vans.len(), FIELD);
    assert!(field.iter().all(|id| s.car(*id).is_some_and(|c| c.stripped.is_some() && !c.wreck)), "seven bangers");
    assert_eq!(r.played, 2);
    let mut phases = vec![r.phase];
    r.auto = true;
    for _ in 0..((LINEUP + COUNT + ROUND_MAX + FINISH + 5.0) / DT) as usize {
        step(&mut s, &mut r, &d);
        if phases.last() != Some(&r.phase) {
            phases.push(r.phase);
        }
        if r.phase == Phase::Idle {
            break;
        }
    }
    assert_eq!(phases, [Phase::Lineup, Phase::Count, Phase::Run, Phase::Finish, Phase::Idle]);
    all_wrecks(&s, &field);
    assert_eq!(s.cars().iter().filter(|c| c.wreck).count(), FIELD, "this round's seven, the last's gone");
}
