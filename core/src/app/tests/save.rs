//! The progress a save keeps, pinned to the byte: what the game writes of his money, his name,
//! the work done, what he owns and has bought and the places found (`Sim::save_string`), in
//! several states reached as a player and the harness reach them; that each comes back the
//! same from its own save in a new game, with his motors by the green; and that old saves
//! (keys missing, keys unknown, values broken) are taken in as they always were. Only the
//! harness's commands, the save and the snapshot are used, so the test stands whatever keeps
//! the things saved. A line that changes here is a change to players' saves: say why in the
//! commit, and change the line by hand.
use super::super::*;
use crate::sim::{Cue, HimCue, Known};

fn field(snap: &str, k: &str) -> String {
    snap.split(&format!("\"{k}\":")).nth(1).map(|r| r.split(',').next().unwrap().trim_matches('"').trim_matches('}').to_string()).unwrap_or_default()
}

fn game(commands: &[&str]) -> App {
    let mut a = App::new();
    a.fixed_step = true;
    for c in commands {
        a.command(c);
    }
    a
}

fn run(a: &mut App, frames: usize) {
    for _ in 0..frames {
        a.frame(1.0 / 60.0);
    }
}

/// What the snapshot says of his standing and belongings.
fn standing(a: &mut App) -> String {
    let snap = a.snapshot_json();
    ["cash", "rep", "tier", "jobs_done", "owned", "upgrades", "kit"].iter().map(|k| format!("{k} {}", field(&snap, k))).collect::<Vec<_>>().join(", ")
}

/// The motors stood in the three places by the green that are his vehicles': which kind, and
/// whether it is tuned.
fn by_the_green(a: &App) -> String {
    let slots = [(-75.0f32, -22.0f32), (-75.0, -34.0), (-75.0, -52.0)];
    let at = |s: &(f32, f32)| a.sim.cars().iter().find(|c| (c.x - s.0).hypot(c.z - s.1) < 0.5).map_or("-".to_string(), |c| format!("{:?}{}", c.kind, if c.boost > 0.0 { "+" } else { "" }));
    slots.iter().map(at).collect::<Vec<_>>().join(" ")
}

/// A game in this state saves these bytes; a new game given them saves the same again, says
/// the same of his standing and has the same motors by the green.
fn pinned(name: &str, a: &mut App, line: &str, green: &str) {
    assert_eq!(a.sim.save_string(), line, "{name}: the save");
    assert_eq!(by_the_green(a), green, "{name}: his motors by the green");
    let mut b = game(&[]);
    b.sim.load_progress(line);
    assert_eq!(b.sim.save_string(), line, "{name}: saved again after loading");
    // (his cash aside while somebody else is played: the save has Ladjo's, the snapshot the other's)
    if a.sim.him().look.is_none() {
        assert_eq!(standing(&mut b), standing(a), "{name}: his standing after loading");
    }
    assert_eq!(by_the_green(&b), green, "{name}: his motors by the green after loading");
    // and it stays so in play
    run(&mut b, 30);
    assert_eq!(b.sim.save_string(), line, "{name}: half a second on");
    assert_eq!(by_the_green(&b), green, "{name}: his motors half a second on");
}

#[test]
fn the_save_is_these_bytes_and_comes_back_the_same() {
    // a new game
    let mut a = game(&[]);
    pinned("new", &mut a, "v1;cash=0;rep=0;done=0;own=1;up=0;kit=0;disc=Whinney Garth Estate", "- - -");
    assert_eq!(a.sim.extra_save(), "gk=0;bw=0;bl=0;pm=0;bk=0;bg=0;rr=");

    // a name, money, a van and a 4x4, the tune and the springs, things from the yard
    let mut a = game(&["cash 1234", "rep 50", "own van", "own tune", "own paint", "own feed"]);
    pinned("granted", &mut a, "v1;cash=1234;rep=50;done=0;own=3;up=2;kit=9;disc=Whinney Garth Estate", "- Van+ -");
    for c in ["own jeep", "own springs", "own harness", "own wheel", "own cob", "rep 230"] {
        a.command(c);
    }
    pinned("everything", &mut a, "v1;cash=1234;rep=230;done=0;own=7;up=3;kit=31;disc=Whinney Garth Estate", "- Van+ Jeep+");
    assert_eq!(a.sim.extra_save(), "gk=0;bw=0;bl=0;pm=0;bk=0;bg=0;rr=");

    // a job done as it is played: the chippy's suppers, each door in turn
    let mut a = game(&["dev noheat 1", "dev god 1", "job start chippy 4"]);
    for _ in 0..200 {
        if field(&a.snapshot_json(), "job").is_empty() {
            break;
        }
        a.command("job goto");
        run(&mut a, 30);
    }
    assert_eq!(field(&a.snapshot_json(), "job_last"), "done:chippy");
    assert_eq!(a.sim.extra_save(), "gk=0;bw=0;bl=0;pm=0;bk=0;bg=1;rr=jb:1;cb=0.9997,0.9997,0.9999,0.9999,0.0005,0.9998,0.5000,0.5000,0.0123,0.0123,0.0000,47.9878,0,0,0");
    pinned("worked", &mut a, "v1;cash=60;rep=4;done=1;own=1;up=0;kit=0;disc=Whinney Garth Estate", "- - -");
    // and one lost: his name suffers
    a.command("job start chippy 4");
    a.command("job timer 0.1");
    run(&mut a, 30);
    assert_eq!(field(&a.snapshot_json(), "job_last"), "failed:chippy");
    pinned("lost", &mut a, "v1;cash=60;rep=2;done=1;own=1;up=0;kit=0;disc=Whinney Garth Estate", "- - -");

    // the money saved is Ladjo's while somebody else is played
    let mut a = game(&["cash 77", "rep 20"]);
    a.sim.cued().cue(Cue::Him(HimCue::PlayAs(Some(crate::look::CastId::Maureen))));
    a.command("cash 5");
    pinned("played as another", &mut a, "v1;cash=77;rep=20;done=0;own=1;up=0;kit=0;disc=Whinney Garth Estate", "- - -");

    // progress reset: the job dropped, his van and 4x4 gone, the hatch his still
    let mut a = game(&["cash 300", "rep 120", "own van", "own jeep", "own tune", "own cob", "job start chippy 4", "progress reset"]);
    run(&mut a, 2);
    assert_eq!(field(&a.snapshot_json(), "job_last"), "cancelled:chippy");
    pinned("reset", &mut a, "v1;cash=0;rep=0;done=0;own=1;up=0;kit=0;disc=Whinney Garth Estate", "- - -");
}

#[test]
fn old_saves_are_taken_in_as_they_were() {
    // (what was loaded, what the game then saves, his standing, his motors by the green)
    let old: &[(&str, &str, &str, &str)] = &[
        // a whole line as the page keeps it: the story's and the features' parts are not this reader's
        ("v1;cash=1234;rep=50;done=9;own=3;up=2;kit=8;disc=Skelby Front,The Green;st=02-the-green;gk=3;bw=2;hr=7.250", "v1;cash=1234;rep=50;done=9;own=3;up=2;kit=8;disc=Skelby Front,The Green,Whinney Garth Estate", "cash 1234, rep 50, tier 2, jobs_done 9, owned 3, upgrades 2, kit 8", "- Van+ -"),
        // before the yard and the upgrades: keys missing
        ("v1;cash=40;rep=16;done=3;disc=The Green", "v1;cash=40;rep=16;done=3;own=1;up=0;kit=0;disc=The Green,Whinney Garth Estate", "cash 40, rep 16, tier 1, jobs_done 3, owned 1, upgrades 0, kit 0", "- - -"),
        // the hatch is his whatever the save says; everything owned and bought
        ("v1;cash=-5;rep=200;done=41;own=6;up=3;kit=31;disc=", "v1;cash=-5;rep=200;done=41;own=7;up=3;kit=31;disc=Whinney Garth Estate", "cash -5, rep 200, tier 4, jobs_done 41, owned 7, upgrades 3, kit 31", "- Van+ Jeep+"),
        // broken values are nothing, a key twice is its last, a key unknown is passed by
        ("v1;cash=x;rep=;done=-1;own=900;up=q;kit=4;kit=2;zz=1;novalue;disc=,A,,B", "v1;cash=0;rep=0;done=0;own=1;up=0;kit=2;disc=A,B,Whinney Garth Estate", "cash 0, rep 0, tier 0, jobs_done 0, owned 1, upgrades 0, kit 2", "- - -"),
        // not a save of this kind at all: nothing is taken in
        ("v2;cash=999;rep=99", "v1;cash=0;rep=0;done=0;own=1;up=0;kit=0;disc=Whinney Garth Estate", "cash 0, rep 0, tier 0, jobs_done 0, owned 1, upgrades 0, kit 0", "- - -"),
        ("", "v1;cash=0;rep=0;done=0;own=1;up=0;kit=0;disc=Whinney Garth Estate", "cash 0, rep 0, tier 0, jobs_done 0, owned 1, upgrades 0, kit 0", "- - -"),
    ];
    for (was, line, stands, green) in old {
        let mut a = game(&[]);
        a.sim.load_progress(was);
        assert_eq!(a.sim.save_string(), *line, "saved after loading {was:?}");
        assert_eq!(standing(&mut a), *stands, "his standing after loading {was:?}");
        assert_eq!(by_the_green(&a), *green, "his motors after loading {was:?}");
        // taken in a second time over itself, nothing more happens
        a.sim.load_progress(was);
        assert_eq!((a.sim.save_string().as_str(), by_the_green(&a).as_str()), (*line, *green), "loaded twice: {was:?}");
    }
}
