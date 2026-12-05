//! The keep through the shell: set by the harness's commands, saved with the game and taken in
//! again by a new one, field for field to the hundredth.
use crate::app::App;

fn field(snap: &str, k: &str) -> String {
    snap.split(&format!("\"{k}\":")).nth(1).map(|r| r.split([',', '}']).next().unwrap().trim_matches('"').to_string()).unwrap_or_default()
}

const FIELDS: [&str; 10] = ["cob_fed", "cob_water", "cob_grass", "cob_groomed", "cob_picked", "cob_feet_days", "cob_fit", "cob_trust", "cob_days", "cob_maureen"];

#[test]
fn the_keep_is_saved_and_taken_in_again() {
    let mut a = App::new();
    a.fixed_step = true;
    for c in ["cob fit 0.734", "cob trust 0.81", "cob day 1.5", "cob do brush", "cob hours 7"] {
        a.command(c);
    }
    let line = a.sim.extra_save();
    assert!(line.contains("cb="), "no keep in the save: {line}");
    let snap = a.snapshot_json();
    let mut b = App::new();
    b.fixed_step = true;
    b.sim.extra_load(&line);
    let again = b.snapshot_json();
    for k in FIELDS {
        let (was, now) = (field(&snap, k).parse::<f32>().unwrap(), field(&again, k).parse::<f32>().unwrap());
        assert!((was - now).abs() <= 0.0101, "{k} after loading: {was} came back {now}");
    }
    // (a day turned with no work and nothing done for him: fit down twice from 0.734; trust down
    // for the half day past the first, then up for the brush)
    for (k, v) in [("fit", 0.674), ("trust", 0.775)] {
        let saved: f32 = line.split("cb=").nth(1).unwrap().split(',').nth(if k == "fit" { 6 } else { 7 }).unwrap().parse().unwrap();
        assert!((saved - v).abs() < 0.005, "{k} saved as {saved}");
    }
    assert_eq!(field(&again, "cob_fit"), "0.67");
    assert_eq!(b.sim.extra_save(), line, "saved again after loading");
}

/// A bang by his trap: a cob that trusts him wholly bolts for half as long as one in the middle
/// of the scale (`cob/feel.rs`, `TrapFeel::startle`).
#[test]
fn a_trusting_cob_bolts_half_as_long() {
    use crate::sim::{CarKind, Input, Known, Sim};
    let bolt = |trust: f32| {
        let mut s = Sim::new(3);
        let (x, z) = (-120.0, 9.5);
        (s.rig().him.x, s.rig().him.z) = (x + 1.6, z);
        s.make_town_at(x, z);
        s.rig().vehicles.clear();
        s.rig().people.clear();
        s.spawn_t = 1.0e9;
        s.dispatch_t = 1.0e9;
        s.spawn_car(CarKind::Trap, x, z, 0.0, 0);
        s.mount_nearest();
        super::mine(&mut s).trust = trust;
        s.step(&Input::default(), 1.0 / 60.0);
        let (cx, cz) = (s.cars()[0].x, s.cars()[0].z);
        s.scare(cx + 2.0, cz, 45.0);
        s.cars()[0].bolt
    };
    let (mid, whole) = (bolt(0.5), bolt(1.0));
    assert!((mid - 3.0).abs() < 1e-4 && (whole - 1.5).abs() < 1e-4, "bolting {mid} s, trusting him {whole} s");
}

/// A fresh game saves nothing of the keep until something happens to it: with the clock
/// stopped, nothing does.
#[test]
fn a_fresh_game_saves_no_keep() {
    let mut a = App::new();
    a.fixed_step = true;
    a.command("clock stop");
    for _ in 0..30 {
        a.frame(1.0 / 60.0);
    }
    assert!(!a.sim.extra_save().contains("cb="));
}
