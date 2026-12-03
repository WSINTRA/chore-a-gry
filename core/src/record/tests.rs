//! The run record and the Gazette's pages made from it: peaceful, chaotic and mixed runs, the
//! counting in the simulation, the save, and the answers the scene must have.
use super::*;
use crate::sim::{HKind, Sim};

fn kinds(r: &RunRecord) -> Vec<&'static str> {
    r.pages().iter().map(|p| p.kind).collect()
}
fn answers(r: &RunRecord) -> Vec<&'static str> {
    r.pages().iter().map(|p| p.answer).collect()
}

#[test]
fn a_peaceful_run_gets_the_story_slanted_and_its_honest_work_ignored() {
    let r = RunRecord::demo("peaceful").unwrap();
    assert_eq!(kinds(&r), ["release", "green", "fair", "van", "viaduct"]);
    assert_eq!(answers(&r), ["g-release-work", "g-green", "g-fair", "g-van", "g-viaduct"]);
    let p = r.pages();
    // the fight with Mallone's lads is a feud, Mallone a respected businessman, the work nowhere
    assert_eq!(p[1].headline, "TRAVELLER FEUD TERROR");
    assert!(p[3].standfirst.contains("Respected businessman Mr Mallone"));
    assert!(p[4].headline.contains("BUSINESSMAN BEATEN"));
    assert!(p.iter().all(|q| !format!("{} {}", q.headline, q.standfirst).to_lowercase().contains("job")), "the paper never mentions his work");
    assert!(p.iter().all(|q| !q.headline.contains("THUG") && !q.headline.contains("HURT")), "nothing he did not do");
    assert!(p[0].standfirst.contains("keeping a close eye"), "stopped and searched three times: the police are 'keeping an eye'");
}

#[test]
fn a_chaotic_run_gets_a_page_that_is_right_and_a_rueful_answer() {
    let r = RunRecord::demo("chaotic").unwrap();
    assert_eq!(kinds(&r), ["release", "green", "fair", "harm", "van", "viaduct"], "six pages at most: the chases go into the harm page");
    assert_eq!(answers(&r), ["g-release-none", "g-green-more", "g-fair", "g-harm-motor", "g-van", "g-viaduct-late"]);
    let harm = &r.pages()[3];
    assert_eq!(harm.headline, "GYPSY THUG TERRORISES TOWN");
    // most of the dead under his wheels; the rest counted too; a constable among them; the chases
    assert_eq!(harm.standfirst, "Two pedestrians killed by Traveller driving stolen car; one more dead; six hurt; PC among the victims. Six police chases");
    // killed with a gun most: the gun's answer
    let mut g = r.clone();
    g.killed = [0, 0, 3, 0];
    assert_eq!(g.pages()[3].answer, "g-harm-gun");
    assert!(g.pages()[3].standfirst.starts_with("Three people shot dead"));
    g.killed = [0, 0, 0, 1];
    assert_eq!(g.pages()[3].answer, "g-harm-killed");
}

#[test]
fn a_mixed_run_gets_the_police_page_and_the_fair_fight_lost_first() {
    let r = RunRecord::demo("mixed").unwrap();
    assert_eq!(kinds(&r), ["release", "green", "fair", "police", "van", "viaduct"]);
    assert_eq!(answers(&r), ["g-release-some", "g-green", "g-fair-again", "g-police-wrecks", "g-van", "g-viaduct"]);
    let police = &r.pages()[3];
    assert_eq!(police.headline, "HIGH-SPEED CHASE THROUGH TOWN");
    assert_eq!(police.standfirst, "Two police chases in one summer, one car written off: 'we know exactly who he is,' says sergeant");
    // nicked once: the arrest's headline and answer
    let mut n = r.clone();
    n.arrests = 1;
    assert_eq!(n.pages()[3].headline, "TRAVELLER NICKED AFTER CAR CHASE");
    assert_eq!(n.pages()[3].answer, "g-police-nicked");
    // a few people hurt with his fists, nobody killed: the rampage page instead (six at most),
    // the Green's answer says he hit more than Mallone's lads, the viaduct's stays as it is
    let mut h = r.clone();
    h.hurt = [2, 0, 0, 0];
    assert_eq!(kinds(&h), ["release", "green", "fair", "harm", "van", "viaduct"]);
    assert_eq!(h.pages()[3].headline, "TWO HURT IN TRAVELLER RAMPAGE");
    assert_eq!(answers(&h), ["g-release-some", "g-green-more", "g-fair-again", "g-harm-hurt", "g-van", "g-viaduct"]);
    // with the story not all played, both the police and the harm pages fit
    h.van = false;
    assert_eq!(kinds(&h), ["release", "green", "fair", "police", "harm", "viaduct"]);
}

#[test]
fn every_run_gets_four_to_six_pages_and_every_answer_is_reachable() {
    let mut seen = std::collections::BTreeSet::new();
    let mut n = 0;
    for bits in 0u32..(1 << 9) {
        for hurt in [[0, 0, 0, 0], [3, 0, 0, 0], [0, 2, 1, 1]] {
            for killed in [[0, 0, 0, 0], [0, 1, 0, 0], [0, 0, 2, 0], [0, 0, 0, 1]] {
                let b = |k: u32| bits >> k & 1 == 1;
                let r = RunRecord {
                    green: b(0),
                    fair: b(1),
                    van: b(2),
                    viaduct: b(3),
                    fair_lost: b(4) as u32,
                    chases: b(5) as u32 * 2,
                    wrecks: b(6) as u32 * 4,
                    arrests: b(7) as u32,
                    jobs: if b(8) { 5 } else { [0, 1][(bits % 2) as usize] },
                    hurt,
                    killed,
                    ..Default::default()
                };
                let p = r.pages();
                assert!((MIN_PAGES..=MAX_PAGES).contains(&p.len()), "{} pages for {r:?}", p.len());
                assert_eq!(p[0].kind, "release");
                if r.viaduct {
                    assert_eq!(p.last().unwrap().kind, "viaduct", "the viaduct is the last page");
                }
                // a run that did harm always has it on a page
                if r.hurt_total() + r.killed_total() > 0 {
                    assert!(p.iter().any(|q| q.kind == "harm"), "{r:?}");
                }
                for q in &p {
                    assert!(ANSWER_KEYS.contains(&q.answer), "{} is not in ANSWER_KEYS", q.answer);
                    seen.insert(q.answer);
                }
                n += 1;
            }
        }
    }
    assert!(n > 5000);
    let never: Vec<&str> = ANSWER_KEYS.iter().copied().filter(|k| !seen.contains(k)).collect();
    assert!(never.is_empty(), "answers no run can get: {never:?}");
}

#[test]
fn the_pages_are_the_papers_voice_and_never_use_a_slur() {
    let rules = &crate::story::data::story().rules;
    for kind in ["peaceful", "mixed", "chaotic"] {
        let mut r = RunRecord::demo(kind).unwrap();
        for extra in [None, Some("ar"), Some("h0")] {
            if let Some(k) = extra {
                r.set(k, 3);
            }
            for p in r.pages() {
                assert_eq!(p.headline, p.headline.to_uppercase(), "a headline is in capitals");
                assert!(p.headline.len() <= 40, "{:?} is too long for the front page", p.headline);
                assert!(!p.standfirst.is_empty() && p.standfirst.len() <= 140, "{:?}", p.standfirst);
                let text = format!("{} {}", p.headline, p.standfirst).to_lowercase();
                for w in &rules.ban_text {
                    assert!(!text.split(|c: char| !c.is_alphanumeric()).any(|t| t.starts_with(w.as_str())), "{w} in {text:?}");
                }
            }
        }
    }
    // the empty record (a story not played): the paper fills its front page anyway
    assert_eq!(kinds(&RunRecord::default()), ["release", "mess", "letters", "site"]);
}

#[test]
fn every_answer_is_a_line_of_the_papers_scene() {
    let story = crate::story::data::story();
    let sc = story.scenes.iter().find(|s| s.id == "12-the-papers").expect("12-the-papers");
    for k in ANSWER_KEYS {
        let l = sc.line_by_key(k).unwrap_or_else(|| panic!("12-the-papers has no line {k}"));
        assert_eq!(l.speaker, "narrator", "{k}: old Abraham answers the pages");
        assert!(l.then.is_empty() && l.cond.is_none(), "{k}: an answer has no if or then");
    }
}

#[test]
fn the_record_is_saved_with_the_game() {
    let r = RunRecord::demo("chaotic").unwrap();
    let s = r.save();
    assert!(!s.contains(';') && !s.contains('=') && !s.contains('|'), "{s}");
    let back = RunRecord::load(&s);
    assert_eq!(back.pages(), r.pages());
    assert_eq!(back.save(), s);
    // through the game's own save
    let mut sim = Sim::new(3);
    *mine(&mut sim) = r.clone();
    let saved = format!("v1;cash=5;{}", sim.extra_save());
    let mut other = Sim::new(3);
    other.extra_load(&saved);
    assert_eq!(of(&other).save(), s);
    assert_eq!(RunRecord::load("").pages(), RunRecord::default().pages());
    // a save from before a key was dropped (`nk`) loads, the key ignored
    let old = RunRecord::load("ch:2,nk:3,jb:1");
    assert_eq!(old.save(), "ch:2,jb:1");
}

#[test]
fn the_simulation_counts_what_he_does() {
    let mut s = Sim::new(11);
    let i = s.people().iter().position(|h| h.kind == HKind::Ped && !h.dead && !h.actor).expect("somebody about");
    let id = s.people()[i].id;
    // hurt, hurt again (one man), then killed: one killed by the gun, nobody left counted as hurt
    s.hurt_human(i, 10.0, true, 0.0, 0.0, Harm::Motor);
    assert_eq!((of(&s).hurt[Harm::Motor as usize], of(&s).killed_total()), (1, 0));
    s.hurt_human(i, 10.0, true, 0.0, 0.0, Harm::Fists);
    assert_eq!(of(&s).hurt_total(), 1, "the same man twice is one man");
    s.hurt_human(i, 500.0, true, 0.0, 0.0, Harm::Gun);
    assert_eq!((of(&s).hurt_total(), of(&s).killed[Harm::Gun as usize]), (0, 1));
    assert_eq!(s.people().iter().find(|h| h.id == id).map(|h| h.dead), Some(true));
    // somebody else's harm is not his
    if let Some(j) = s.people().iter().position(|h| h.kind == HKind::Ped && !h.dead) {
        s.hurt_human(j, 10.0, false, 0.0, 0.0, Harm::Motor);
    }
    assert_eq!(of(&s).hurt_total() + of(&s).killed_total(), 1);
    // the police after him: one chase however high it goes; nicked
    // (the shooting brought them already: begin again with no heat)
    assert!(of(&s).chases >= 1);
    s.heat = Default::default();
    mine(&mut s).chases = 0;
    mine(&mut s).top_heat = 0;
    s.crime(1.0, 1);
    s.crime(200.0, 3);
    assert_eq!(of(&s).chases, 1, "one chase");
    assert!(of(&s).top_heat >= 3, "as high as it went: {}", of(&s).top_heat);
    s.end_run(true);
    assert_eq!(of(&s).arrests, 1);
    // honest work and the horses
    mine(&mut s).job("chippy");
    mine(&mut s).job("hay");
    mine(&mut s).job("story");
    assert_eq!((of(&s).jobs, of(&s).horses), (2, 1));
}
