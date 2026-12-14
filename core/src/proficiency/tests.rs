//! The Pavement Proficiency: the scoring, the course's own line, a clean run and a sloppy one by
//! the bot, the pass kept and saved, and the page's spot.
use super::*;

const DT: f32 = 1.0 / 60.0;

/// A cone costs `CONE_S`; the stop a second for every whole half metre out, none inside the
/// box; the card's time is the clock and both.
#[test]
fn penalties_add_up() {
    assert_eq!(stop_penalty(0.0), 0.0);
    assert_eq!(stop_penalty(0.49), 0.0);
    assert_eq!(stop_penalty(0.5), 1.0);
    assert_eq!(stop_penalty(1.2), 2.0);
    assert_eq!(stop_penalty(-3.0), 0.0);
    assert!((total(40.0, 0, 0.0) - 40.0).abs() < 1e-4);
    assert!((total(40.0, 2, 0.0) - 46.0).abs() < 1e-4);
    assert!((total(40.0, 1, 1.1) - 45.0).abs() < 1e-4);
}

/// The stop is judged by where he came to rest against the box, short of it or past it, and
/// what he ran on after his time to stop was up.
#[test]
fn the_stop_is_judged_against_the_box() {
    let mid = (BOX_S.0 + BOX_S.1) * 0.5;
    assert_eq!(stop_err(mid, 0.0), 0.0);
    assert_eq!(stop_err(BOX_S.0, 0.0), 0.0);
    assert_eq!(stop_err(BOX_S.1, 0.0), 0.0);
    assert!((stop_err(BOX_S.1 + 1.25, 0.0) - 1.25).abs() < 1e-4);
    assert!((stop_err(BOX_S.0 - 0.7, 0.0) - 0.7).abs() < 1e-4);
    assert!((stop_err(mid, 0.4) - 0.4).abs() < 1e-4, "late, even in the box");
    assert!((stop_err(BOX_S.1 + 1.0, 2.0) - 3.0).abs() < 1e-4);
    assert!(stop_err(mid, -1.0) == 0.0);
}

/// Beat the best old lad for a Distinction, the middle one for a Merit, else a Pass; never a
/// fail. The lads' times are in order, sensible at the scooter's top speed today and at a much
/// higher one, and faster for a faster scooter.
#[test]
fn grades_against_the_old_lads() {
    let card = [44.0, 48.0, 53.0];
    assert_eq!(grade(43.9, &card), Grade::Distinction);
    assert_eq!(grade(44.0, &card), Grade::Merit);
    assert_eq!(grade(47.0, &card), Grade::Merit);
    assert_eq!(grade(48.0, &card), Grade::Pass);
    assert_eq!(grade(300.0, &card), Grade::Pass);
    for (max, bend) in [(CarKind::Scooter.spec().max, bend_pace()), (3.6, 3.6), (8.9, 3.3), (8.9, 2.3)] {
        let l = lads(max, bend);
        assert!(l[0] < l[1] && l[1] < l[2], "{l:?}");
        assert!(l[0] > 20.0 && l[2] < 90.0, "{l:?} at {max} m/s, {bend} round the bends");
    }
    assert!(lads(8.9, 3.3)[0] < lads(3.6, 3.3)[0]);
    assert!(lads(8.9, 2.3)[0] > lads(8.9, 3.3)[0], "a scooter that turns wide at pace is slower round");
    // the scooter as it is turns the course's bends at a fair pace
    assert!(bend_pace() > 1.5, "{}", bend_pace());
}

/// The course's line goes through both gates and clears every cone (but the slalom's, which
/// the sloppy line goes straight through) by a scooter's half width and more.
#[test]
fn the_line_clears_the_cones() {
    let clean = path(Line::Clean);
    for (k, &(r, f)) in CONES.iter().enumerate() {
        let d = clean.iter().map(|q| (q.0 - r).hypot(q.1 - f)).fold(f32::MAX, f32::min);
        assert!(d > 0.9, "cone {k} at ({r}, {f}) is {d} m from the line");
    }
    let sloppy = path(Line::Sloppy);
    let hit = CONES.iter().filter(|&&(r, f)| sloppy.iter().any(|q| (q.0 - r).hypot(q.1 - f) < 0.3)).count();
    assert!(hit >= 4, "the sloppy line goes through {hit} cones");
    let through = |p: &[(f32, f32)], gr: f32, gf: f32| p.windows(2).any(|w| (w[0].1 - gf) * (w[1].1 - gf) <= 0.0 && (w[0].0 - gr).abs() < GATE);
    assert!(through(&clean, 0.0, 0.0) && through(&clean, LANE, FINISH_F));
    // the box is on the straight, and its far end short of the finish
    assert!(F8 - BOX_S.1 > FINISH_F + 5.0);
}

/// Him on a scooter at the start of a course laid by `prof set` a little way off the page's
/// spot, nobody else about.
fn course() -> (Sim, Proficiency) {
    let mut s = Sim::new(7);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    let (x, z) = to_map(CAMP, 6.0, -12.0);
    s.stand(x, z, 0.3);
    s.step(&Input::default(), DT);
    s.rig().people.clear();
    s.rig().vehicles.clear();
    let mut p = Proficiency::default();
    assert!(p.set_here(&mut s), "the course fits near {x}, {z}");
    assert!(p.laid.as_ref().unwrap().hard >= HARD);
    let h = s.him().heading;
    let id = s.bring_car(CarKind::Scooter, s.him().x, s.him().z, h, LENT).id();
    let i = s.car_index(id).unwrap();
    s.seat_player(i);
    (s, p)
}

/// Rides the run through with the bot, frame by frame as the shell does; the seconds it took.
fn ride(s: &mut Sim, p: &mut Proficiency, line: Line) -> f32 {
    p.bot = Some(Bot::new(line));
    for k in 0..60 * 150 {
        let mut inp = Input::default();
        p.keys(s, &mut inp);
        s.step(&inp, DT);
        p.tick(s, false);
        s.rig().people.clear();
        if p.phase == Phase::Done {
            return k as f32 * DT;
        }
    }
    panic!("the run never finished: {:?} at {:?}, {:.1} s on the clock", p.phase, p.where_he_is(s), p.clock);
}

/// The bot rides the course clean: no cone down, stopped in the box, a time in reason, and the
/// grade and best set; then sloppily (straight down the slalom, slow at the whistle): cones
/// charged, no Distinction. F at the finish puts him back at the start with the cones up.
#[test]
fn the_bot_rides_it_clean_and_sloppy() {
    let (mut s, mut p) = course();
    assert_eq!(p.phase, Phase::Idle);
    assert!(!passed(&s), "not passed before a run");
    ride(&mut s, &mut p, Line::Clean);
    assert!(passed(&s), "passed by the bot's clean run");
    let clean = p.result;
    eprintln!("clean: {:.2} s (clock {:.2}), stop {:?}, lads {:?}", clean, p.clock, p.stop, p.card());
    assert_eq!(p.charged.len(), 0, "cones down: {:?}", p.charged);
    assert!(p.stop.is_some_and(|e| e < 0.5), "stop {:?}", p.stop);
    assert!(clean > 30.0 && clean < 70.0, "{clean}");
    assert!(p.grade.is_some());
    assert_eq!(p.best, Some(clean));
    p.tick(&mut s, false);
    assert_eq!(s.prompt, AGAIN, "the prompt at the finish");
    // F at the finish: again
    let mut inp = Input { use_pressed: true, ..Default::default() };
    p.keys(&mut s, &mut inp);
    assert!(!inp.use_pressed, "F was taken");
    assert_eq!(p.phase, Phase::Idle);
    let (r, f) = p.where_he_is(&s).unwrap();
    assert!(r.abs() < 0.2 && (f + START_BACK).abs() < 0.2, "back at the start: {r}, {f}");
    assert!(Proficiency::on_scooter(&s));
    let l = p.laid.as_ref().unwrap();
    assert!(l.cones.iter().all(|id| s.props().iter().any(|q| q.id == *id && q.state == 0)));
    ride(&mut s, &mut p, Line::Sloppy);
    eprintln!("sloppy: {:.2} s, cones {}, stop {:?}, grade {:?}", p.result, p.charged.len(), p.stop, p.grade);
    assert!(p.charged.len() >= 2, "{} cones", p.charged.len());
    assert_ne!(p.grade, Some(Grade::Distinction));
    assert_eq!(p.best, Some(clean.min(p.result)));
    // taken up: no cone left
    p.take_up(&mut s);
    assert_eq!(p.phase, Phase::Off);
}

/// The page's spot (`CAMP`): the course fits there, mostly on hard ground.
#[test]
fn the_camp_spot_fits() {
    let mut s = Sim::new(7);
    let (x, z, h) = CAMP;
    let (mx, mz) = to_map(CAMP, LANE * 0.5, F8 * 0.5);
    s.make_town_at(mx, mz);
    s.make_town_at(x, z);
    s.rig().vehicles.clear();
    let fit = fits(&s, x, z, h);
    assert!(fit.is_some_and(|f| f > 0.9), "{fit:?} at {CAMP:?}");
}

/// A run finished at any grade, a plain Pass too, is a pass: kept, told once (`OPENED`), saved
/// (`pp=1`) and taken back by a new game from that save; a game with no pass saves none.
#[test]
fn a_pass_at_any_grade_is_kept_told_once_and_saved() {
    for g in [Grade::Distinction, Grade::Merit, Grade::Pass] {
        let mut s = Sim::new(7);
        let mut p = Proficiency::default();
        assert!(!passed(&s));
        assert!(!s.extra_save().contains("pp="), "nothing saved before a pass: {}", s.extra_save());
        s.take_shown();
        finish_at(&mut p, &mut s, g);
        assert!(passed(&s), "{g:?} is a pass");
        let told = |s: &Sim| s.shown().iter().filter(|f| matches!(f, Fx::Toast(t) if t == OPENED)).count();
        assert_eq!(told(&s), 1, "the first pass says the routes are open");
        // again: still passed, not told twice
        s.take_shown();
        finish_at(&mut p, &mut s, g);
        assert!(passed(&s));
        assert_eq!(told(&s), 0, "told once");
        // saved, and a new game from that save has passed
        let kept = s.extra_save();
        assert!(kept.contains("pp=1"), "{kept}");
        let mut b = Sim::new(7);
        assert!(!passed(&b), "a new game has not");
        b.extra_load(&kept);
        assert!(passed(&b), "taken back from the save: {kept}");
    }
}
