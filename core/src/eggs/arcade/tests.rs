use super::*;
use crate::fight::{self, venues, BoutStage};
use crate::sim::Input;
use crate::story::Director;
use crate::world::ground_y;

/// An open bit of The Green with nobody else about (as `fight.rs`'s tests have it).
fn sim() -> Sim {
    let mut s = Sim::new(7);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s.rig().him.x = -30.0;
    s.rig().him.z = -45.0;
    s.rig().him.y = ground_y(-30.0, -45.0);
    s.rig().him.heading = 0.0;
    s.step(&Input::default(), 1.0 / 60.0);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    s.hour = 14.0;
    s
}

/// A pub's yard, by its venue's name.
fn a_yard() -> String {
    venues().iter().find(|v| !v.fair).expect("a pub").name.clone()
}

fn settle(s: &mut Sim, won: bool, yard: bool) {
    hear(s, &Event::BoutSettled { won, yard });
}

/// The run: pub fights won add to it, one lost there ends it, the Fair Field's neither count nor
/// end it; two do nothing, and the third (and only that) sets it off and starts the run again.
#[test]
fn the_run_counts_pub_wins_and_a_loss_ends_it() {
    let mut s = sim();
    settle(&mut s, true, true);
    settle(&mut s, true, true);
    assert_eq!((streak(&s), mine(&mut s).due), (2, false), "two do nothing");
    settle(&mut s, false, true);
    assert_eq!(streak(&s), 0, "a pub fight lost ends the run");
    settle(&mut s, true, true);
    settle(&mut s, true, false);
    settle(&mut s, false, false);
    assert_eq!((streak(&s), mine(&mut s).due), (1, false), "the Fair Field's are none of it");
    settle(&mut s, true, true);
    settle(&mut s, true, true);
    assert_eq!((streak(&s), mine(&mut s).due), (0, true), "the third brings them, and the run starts again");
}

/// Runs a fair fight at `place` (the player's corner fights for him) until it has been settled
/// and the ring has gone: the stages it went through, in order, and the money it paid.
fn a_bout(s: &mut Sim, place: &str, story: bool) -> (Vec<BoutStage>, i64) {
    let cash = s.him().cash;
    fight::with(s, |b, s| b.start_bout(s, -30.0, -43.0, place, Style::Coward, "Dobber", 15, story));
    fight::mine(s).auto = true;
    fight::mine(s).edge = 2.5;
    let mut stages: Vec<BoutStage> = vec![];
    for _ in 0..(120 * 60) {
        s.step(&Input::default(), 1.0 / 60.0);
        match fight::of(&*s).bout.as_ref() {
            Some(b) if stages.last() != Some(&b.stage) => stages.push(b.stage),
            Some(_) => {}
            None => break,
        }
    }
    (stages, s.him().cash - cash)
}

/// DO NO HARM: a pub fight that is not the third goes as it always has (the ring, the round,
/// the count, the purse, the ring breaking up), counts once for the run when it is settled, and
/// brings nobody else.
#[test]
fn a_pub_fight_goes_as_it_did_and_counts_once() {
    let mut s = sim();
    let rep = s.progress.rep;
    let (stages, paid) = a_bout(&mut s, &a_yard(), false);
    // (the ring, the round, the man down and counted, perhaps up to box on and down again, out)
    let n = stages.len();
    assert!(n >= 4 && stages[..2] == [BoutStage::Gather, BoutStage::Round] && stages[n - 2..] == [BoutStage::Count, BoutStage::Won], "the stages of a fair fight: {stages:?}");
    assert!(stages[2..n - 2].iter().all(|st| matches!(st, BoutStage::Round | BoutStage::Count)), "the stages of a fair fight: {stages:?}");
    assert_eq!(paid, 15, "the purse");
    assert!(s.progress.rep > rep, "standing gained");
    assert_eq!(fight::of(&s).result, "won");
    assert_eq!(s.wanted(), 0);
    assert!(fight::of(&s).bout.is_none() && fight::of(&s).watchers() == 0, "the ring has gone");
    assert_eq!((streak(&s), mine(&mut s).due), (1, false), "counted once");
    assert!(!s.people().iter().any(|h| matches!(h.look, Look::Cast(CastId::Ben | CastId::WhyYou))), "nobody else");
}

/// A scene's fair fight is never one of the run, won or lost; nor is the Fair Field's.
#[test]
fn a_scenes_fight_and_the_fair_fields_never_count() {
    let mut s = sim();
    mine(&mut s).wins = 2;
    let (stages, paid) = a_bout(&mut s, &a_yard(), true);
    assert_eq!(stages.last(), Some(&BoutStage::Won));
    assert_eq!(paid, 0, "a scene's fight has no purse of its own");
    assert_eq!((streak(&s), mine(&mut s).due), (2, false), "a scene's fight is none of it");
    let fair = venues().iter().find(|v| v.fair).expect("the Fair Field").name.clone();
    let (stages, _) = a_bout(&mut s, &fair, false);
    assert_eq!(stages.last(), Some(&BoutStage::Won));
    assert_eq!((streak(&s), mine(&mut s).due), (2, false), "nor the Fair Field's");
}

/// The run's third: it plays through. The light flickers, the strike, the two stood there in
/// their own looks; the fight, in which their bars never fall far and he is never put down by
/// the fight's own blows; then he is on the floor, they stand over him through the count, and
/// at the second strike they are gone and he gets up. Nothing is taken from him, and nobody
/// rings the police.
#[test]
fn the_third_in_a_row_plays_through_to_him_getting_up() {
    let mut s = sim();
    let d = Director::new("");
    let mut a = Arcade::default();
    settle(&mut s, true, true);
    settle(&mut s, true, true);
    for _ in 0..120 {
        s.step(&Input::default(), 1.0 / 60.0);
        a.tick(&mut s, &d);
    }
    assert_eq!(a.phase, Phase::Idle, "two do nothing");
    settle(&mut s, true, true);
    let cash = s.him().cash;
    // (his corner fights for him: his blows land on them)
    fight::mine(&mut s).auto = true;
    fight::mine(&mut s).edge = 2.5;
    let landed = fight::of(&s).landed;
    let mut phases = vec![];
    let (mut lowest_them, mut most_men, mut down_in_fight, mut down_at_count, mut they_fell) = (1.0f32, 0, false, true, false);
    let mut looks = vec![];
    for k in 0..(60 * 60) {
        s.step(&Input::default(), 1.0 / 60.0);
        a.tick(&mut s, &d);
        if phases.last() != Some(&a.phase) {
            phases.push(a.phase);
        }
        if a.phase == Phase::Idle && k > 10 {
            break;
        }
        most_men = most_men.max(a.men(&s));
        if a.phase == Phase::Intro && looks.is_empty() {
            looks = a.men.iter().flatten().filter_map(|m| s.person(m.id())).map(|h| h.look).collect();
        }
        if a.phase == Phase::Fight {
            lowest_them = lowest_them.min(a.bars[1]).min(a.bars[2]);
            down_in_fight |= s.him().down && a.t < FIGHT - 1.6;
            they_fell |= a.men.iter().flatten().filter_map(|m| s.person(m.id())).any(|h| h.rag.is_some());
        }
        if a.phase == Phase::Count {
            down_at_count &= s.him().down;
        }
    }
    assert!(fight::of(&s).landed > landed + 2, "his blows landed: {}", fight::of(&s).landed - landed);
    assert_eq!(phases, [Phase::Flicker, Phase::Intro, Phase::Fight, Phase::Down, Phase::Count, Phase::Gone, Phase::Idle]);
    assert_eq!(looks, [Look::Cast(CastId::Ben), Look::Cast(CastId::WhyYou)], "the two, in their own looks");
    assert_eq!(most_men, 2);
    assert!(lowest_them > 0.8, "their bars barely moved: {lowest_them}");
    assert!(!down_in_fight, "the fight's own blows never put him down");
    assert!(!they_fell, "nor either of them");
    assert!(fight::of(&s).me.daze >= 0.0, "his head the fight's own again");
    assert!(down_at_count, "on the floor through the count");
    assert_eq!(a.bars[0], 0.0, "his bar empty");
    assert_eq!(a.men(&s), 0, "they have gone");
    assert!(s.people().iter().all(|h| fight::of(&s).fighter(h.id).is_none_or(|f| !f.hostile)), "nobody left fighting him");
    for _ in 0..(5 * 60) {
        s.step(&Input::default(), 1.0 / 60.0);
        a.tick(&mut s, &d);
    }
    assert!(!s.him().down && !s.him().dead, "he gets up");
    assert_eq!(s.him().cash, cash, "nothing taken from him");
    assert_eq!(s.wanted(), 0, "nobody rang the police");
    assert_eq!(a.played, 1);
}
