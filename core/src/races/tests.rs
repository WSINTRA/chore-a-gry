use super::*;
use crate::story::Director;

const DT: f32 = 1.0 / 60.0;

/// Runs a harness command as the shell does.
fn cmd(f: &mut Races, s: &mut Sim, line: &str) {
    let mut story = Director::new("");
    let mut hour = 12.0;
    let args: Vec<&str> = line.split_whitespace().skip(1).collect();
    f.command(&mut Cx::new(s, &mut story, &mut hour), line, &args);
}

/// One frame as the shell runs it: the keys, the step, the tick.
fn frame(f: &mut Races, s: &mut Sim) {
    let mut story = Director::new("");
    let mut hour = 12.0;
    let mut inp = Input::default();
    f.input(&mut Cx::new(s, &mut story, &mut hour), &mut inp);
    s.step(&inp, DT);
    f.after_story(&mut Cx::new(s, &mut story, &mut hour));
}

fn field<'a>(fs: &'a str, k: &str) -> &'a str {
    let at = fs.find(&format!("\"{k}\":")).unwrap_or_else(|| panic!("{k} is not in {fs}")) + k.len() + 3;
    let rest = &fs[at..];
    rest[..rest.find(",\"").unwrap_or(rest.len())].trim_matches('"')
}

/// Shut at first: nothing shown, a route asked for is refused and nothing is put in the town;
/// opened, a route shows its checkpoints' cones (and only its), another takes their place, and
/// shut again they are all gone.
#[test]
fn shut_until_opened_and_only_one_route_marked() {
    let mut s = Sim::new(7);
    let mut f = Races::default();
    let props = s.props().len();
    let fs = f.fields(&s);
    assert_eq!(field(&fs, "race_unlocked"), "false");
    cmd(&mut f, &mut s, "race route show green");
    assert!(f.shown.is_none());
    assert_eq!(s.props().len(), props, "nothing put down while they are shut");
    assert_eq!(field(&f.fields(&s), "race_refused"), "1");
    cmd(&mut f, &mut s, "races unlock");
    assert_eq!(field(&f.fields(&s), "race_unlocked"), "true");
    cmd(&mut f, &mut s, "race route show green");
    let green = s.props().len() - props;
    let cps = courses::laid(courses::find("green").unwrap()).cps.len();
    assert_eq!(green, cps * 2 + 2, "a pair of cones a checkpoint and a second pair at the start");
    assert_eq!(field(&f.fields(&s), "race_markers"), green.to_string());
    cmd(&mut f, &mut s, "race route show highstreet");
    let hs = courses::laid(courses::find("highstreet").unwrap()).cps.len();
    assert_eq!(s.props().len() - props, hs * 2 + 4, "the green's taken up, the High Street's put down, its start and finish double gates");
    assert_eq!(field(&f.fields(&s), "race_route"), "highstreet");
    cmd(&mut f, &mut s, "races lock");
    frame(&mut f, &mut s);
    assert_eq!(s.props().len(), props, "shut again, nothing of them is left");
    assert_eq!(field(&f.fields(&s), "race_route"), "none");
    for k in SNAPSHOT_KEYS {
        assert!(f.fields(&s).contains(&format!("\"{k}\":")), "{k} is not in the snapshot");
    }
}

/// The bot rides Three Times Round The Green on a scooter, as the town is, through every
/// checkpoint in order to the finish, on its line, in a sensible time.
#[test]
fn the_bot_rides_round_the_green() {
    let mut s = Sim::new(7);
    let mut f = Races::default();
    cmd(&mut f, &mut s, "races unlock");
    cmd(&mut f, &mut s, "race route drive green");
    assert_eq!(s.his_car().map(|c| c.kind), Some(CarKind::Scooter));
    let k = courses::find("green").unwrap();
    let expect = courses::expected_secs(&courses::all()[k], courses::laid(k), scooter::MAX);
    let mut t = 0.0;
    while matches!(f.bot, Bot::Riding | Bot::Waiting) && t < expect * 3.0 {
        frame(&mut f, &mut s);
        t += DT;
    }
    let fs = f.fields(&s);
    assert_eq!(f.bot, Bot::Done, "{fs}");
    assert_eq!(field(&fs, "race_cp"), field(&fs, "race_cps"));
    assert!(f.dev < 2.5, "{} m off the line", f.dev);
    assert!(f.t > expect * 0.7, "round in {} s against {expect} s expected", f.t);
}

/// Every route takes as long as its kind should at the scooter's top speed
/// (`courses::Kind::band`: a sprint 45 to 90 s, a run or laps one to four minutes, the tour
/// three to five). The bands are for the tuned scooter, flat out at 20 mph (branch
/// `scooter-tune`): while `scooter::MAX` is still the old 8 mph one they are checked at 20 mph,
/// and once it is tuned at `scooter::MAX` itself (take the first arm out then).
#[test]
fn every_route_takes_as_long_as_its_kind_should() {
    let top = if scooter::MAX < 6.0 { 20.0 * 0.44704 } else { scooter::MAX };
    let bad = courses::out_of_band(top);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The routes open with the Pavement Proficiency passed, at any grade and without `races
/// unlock`, and stay open over a save and a reload; `races lock` still shuts them (nothing of
/// them left in the town) and `races unlock` opens them again.
#[test]
fn open_once_the_proficiency_is_passed_and_the_harness_can_still_shut_them() {
    let mut s = Sim::new(7);
    let mut f = Races::default();
    let props = s.props().len();
    assert_eq!(field(&f.fields(&s), "race_unlocked"), "false", "shut before a pass");
    // a plain Pass: the run's end at a time slower than every old lad's
    let mut p = crate::proficiency::Proficiency::default();
    crate::proficiency::finish_at(&mut p, &mut s, crate::proficiency::Grade::Pass);
    assert!(passed_proficiency(&s));
    assert_eq!(field(&f.fields(&s), "race_unlocked"), "true", "open after a plain Pass");
    cmd(&mut f, &mut s, "race route show green");
    assert_eq!(field(&f.fields(&s), "race_route"), "green");
    assert_eq!(field(&f.fields(&s), "race_refused"), "0");
    // over a save and a reload
    let kept = s.extra_save();
    let mut b = Sim::new(7);
    b.extra_load(&kept);
    assert_eq!(field(&Races::default().fields(&b), "race_unlocked"), "true", "open after a reload: {kept}");
    // the harness shuts them, passed or not: the route taken up, a new one refused
    cmd(&mut f, &mut s, "races lock");
    frame(&mut f, &mut s);
    assert_eq!(field(&f.fields(&s), "race_unlocked"), "false");
    assert_eq!(s.props().len(), props, "nothing of them left");
    cmd(&mut f, &mut s, "race route show green");
    assert_eq!(field(&f.fields(&s), "race_route"), "none");
    assert_eq!(field(&f.fields(&s), "race_refused"), "1");
    cmd(&mut f, &mut s, "races unlock");
    assert_eq!(field(&f.fields(&s), "race_unlocked"), "true");
}
