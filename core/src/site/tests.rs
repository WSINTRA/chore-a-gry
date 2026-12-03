//! The building site's people: its hours, where the map stands them, the watchman's round, and
//! the fittings.
use super::*;
use crate::sim::Input;
use crate::world::{PropKind, World};

/// A story that has set these flags.
struct Told(&'static [&'static str]);

impl StoryView for Told {
    fn active(&self) -> bool {
        false
    }
    fn flag(&self, flag: &str) -> bool {
        self.0.contains(&flag)
    }
    fn done(&self, _scene: &str) -> bool {
        false
    }
    fn standing(&self, _group: &str) -> i32 {
        0
    }
    fn swap_hud(&self, text: &str) -> String {
        text.to_string()
    }
    fn snapshot(&self) -> String {
        String::new()
    }
    fn any(&mut self) -> &mut dyn std::any::Any {
        self
    }
}

const DT: f32 = 1.0 / 60.0;

/// A game with him stood at a point of the site, the ground round him made, nobody else about.
fn at(x: f32, z: f32, h: f32) -> Sim {
    let mut s = Sim::new(9);
    s.rig().vehicles.clear();
    s.rig().people.clear();
    s.spawn_t = 1.0e9;
    s.stand(x, z, h);
    s.rig().vehicles.clear();
    s.rig().people.clear();
    s
}

fn run(s: &mut Sim, site: &mut Site, hour: f32, secs: f32) {
    for _ in 0..(secs / DT) as usize {
        s.hour = hour;
        s.step(&Input::default(), DT);
        site.tick(s, &Told(&[]), hour);
    }
}

/// The works are open from eight to five, the watchman on from six to seven; the sales cabin
/// is shut on a Tuesday and a Wednesday of the story's days, and on no other.
#[test]
fn the_site_keeps_its_hours() {
    assert!(works_open(8.0) && works_open(16.9) && !works_open(7.9) && !works_open(17.0));
    assert!(watch_on(18.0) && watch_on(23.5) && watch_on(3.0) && !watch_on(7.0) && !watch_on(17.5));
    assert!(!sales_shut_today(&Told(&[])) && !sales_shut_today(&Told(&["days.on", "today.mon"])) && !sales_shut_today(&Told(&["days.on", "today.thu"])));
    assert!(sales_shut_today(&Told(&["days.on", "today.tue"])) && sales_shut_today(&Told(&["days.on", "today.wed"])));
    assert!(!sales_shut_today(&Told(&["days.on", "days.out", "today.wed"])) && !sales_shut_today(&Told(&["today.tue"])));
}

/// Where the map stands the site's people is on the site, on open ground, and the watchman's
/// round can be walked: nothing solid on any leg of it. No more than a dozen workmen.
#[test]
fn the_sites_people_stand_on_open_ground_and_the_round_is_clear() {
    let plan = Plan::new().expect("the map has a building site");
    assert!((6..=12).contains(&plan.hands.len()), "{} workmen", plan.hands.len());
    assert!(plan.round.len() >= 8);
    let mut w = World::default();
    let (c0, c1) = (cell_of(plan.gate.0 - 60.0, plan.gate.1 - 120.0), cell_of(plan.gate.0 + 240.0, plan.gate.1 + 120.0));
    for cj in c0.1..=c1.1 {
        for ci in c0.0..=c1.0 {
            w.cells.insert((ci, cj), crate::town::gen_cell(ci, cj).0);
        }
    }
    let clear = |x: f32, z: f32, what: &str| {
        assert!(spots::on_site(x, z), "{what} at {x:.1}, {z:.1} is off the site");
        let (mut qx, mut qz) = (x, z);
        w.collide_circle(&mut qx, &mut qz, 0.35);
        assert!((qx - x).hypot(qz - z) < 0.05, "{what} at {x:.1}, {z:.1} is in something ({:.2} m)", (qx - x).hypot(qz - z));
    };
    for (k, h) in plan.hands.iter().enumerate() {
        let s = h.spot;
        clear(s.x, s.z, &format!("workman {k}"));
        // (and both ends of the line he walks)
        for e in [-1.0f32, 1.0] {
            clear(s.x + s.h.sin() * s.walk * e, s.z + s.h.cos() * s.walk * e, &format!("workman {k}'s walk"));
        }
    }
    let s = plan.sales.as_ref().expect("a negotiator").spot;
    clear(s.x, s.z, "the negotiator");
    assert!(!w.los_blocked(s.x, s.z, s.x + s.h.sin() * 7.0, s.z + s.h.cos() * 7.0), "the negotiator looks out at the back of something");
    for (k, leg) in plan.round.iter().enumerate() {
        let to = plan.round[(k + 1) % plan.round.len()];
        let n = ((to[0] - leg[0]).hypot(to[1] - leg[1]) / 0.4).ceil().max(1.0) as usize;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            clear(leg[0] + (to[0] - leg[0]) * t, leg[1] + (to[1] - leg[1]) * t, &format!("leg {k} of the round"));
        }
    }
    // the lads' loop: on the site, off its road, nothing solid on the lines they keep
    let (c, half) = spots::rec().expect("the stripped ground");
    let n = crate::roads::net();
    for lane in [0.78f32, 0.92, 1.06] {
        for k in 0..48 {
            let a = k as f32 / 48.0 * std::f32::consts::TAU;
            let (x, z) = (c[0] + half[0] * lane * a.cos(), c[1] + half[1] * lane * a.sin());
            assert!(spots::on_site(x, z), "the lads' loop leaves the site at {x:.1}, {z:.1}");
            assert!(n.nearest(x, z, 30.0).is_none_or(|h| h.d > n.edges[h.edge as usize].class.half() + 1.0), "the lads' loop is on a road at {x:.1}, {z:.1}");
            let (mut qx, mut qz) = (x, z);
            w.collide_circle(&mut qx, &mut qz, 1.0);
            assert!((qx - x).hypot(qz - z) < 0.05, "the lads' loop meets something at {x:.1}, {z:.1}");
        }
    }
}

/// By day the workmen and the negotiator are about and no watchman; in the evening nobody; at
/// night the watchman and his dog, and nobody else.
#[test]
fn the_workmen_by_day_nobody_in_the_evening_the_watchman_at_night() {
    let plan = Plan::new().unwrap();
    let mut s = at(plan.gate.0 + 22.0, plan.gate.1, 1.5);
    let mut site = Site::default();
    run(&mut s, &mut site, 11.0, 1.0);
    let f = site.fields(&s);
    assert!(f.contains("\"site_open\":true") && f.contains("\"site_selling\":true") && f.contains("\"site_duty\":false"), "{f}");
    assert!(f.contains(&format!("\"site_workmen\":{}", plan.hands.len())) && f.contains("\"site_negotiator\":true") && f.contains("\"site_watch\":\"\""), "{f}");
    assert!(s.people().iter().filter(|h| h.id > ID_BASE).all(|h| s.crowd.stay(h.id).is_some()));
    // they stay at their places
    run(&mut s, &mut site, 11.0, 20.0);
    for h in &plan.hands {
        assert!(s.people().iter().any(|q| (q.x - h.spot.x).hypot(q.z - h.spot.z) < h.spot.walk + 1.5), "nobody at {:.1}, {:.1}", h.spot.x, h.spot.z);
    }
    // (a jump is a new picture: the turn of the hour is seen to at once)
    site.now = true;
    run(&mut s, &mut site, 17.5, 1.0);
    let f = site.fields(&s);
    assert!(f.contains("\"site_workmen\":0") && f.contains("\"site_negotiator\":false") && f.contains("\"site_watch\":\"\"") && f.contains("\"site_dog\":false"), "{f}");
    assert!(!s.people().iter().any(|h| h.id > ID_BASE), "somebody still on the site");
    site.now = true;
    run(&mut s, &mut site, 23.0, 1.0);
    let f = site.fields(&s);
    assert!(f.contains("\"site_workmen\":0") && f.contains("\"site_duty\":true") && f.contains("\"site_dog\":true") && !f.contains("\"site_watch\":\"\""), "{f}");
    assert_eq!(s.people().iter().filter(|h| h.id > ID_BASE).count(), 1);
    for k in SNAPSHOT_KEYS {
        assert!(f.contains(&format!("\"{k}\":")), "{k} is not in the snapshot");
    }
}

/// At night the watchman walks his round, his dog at heel, whoever is about: stood in the
/// compound's floodlight in front of him on the site, he is nothing to the watchman. No heat,
/// nobody comes for him, and the watchman gets on round.
#[test]
fn the_watchman_walks_his_round_and_minds_nobody() {
    let plan = Plan::new().unwrap();
    // (the lane between the cabins and the store, under the compound's floodlight)
    let (a, b) = (plan.round[5], plan.round[6]);
    let h = (b[0] - a[0]).atan2(b[1] - a[1]);
    let mut s = at(a[0], a[1], h);
    s.rig().him.heading = h;
    let mut site = Site::default();
    run(&mut s, &mut site, 23.0, 0.1);
    site.run(&mut s, &["watch", "7"]);
    let id = site.watch.as_ref().unwrap().who.id();
    let start = s.people().iter().find(|q| q.id == id).map(|q| (q.x, q.z)).unwrap();
    run(&mut s, &mut site, 23.0, 20.0);
    assert!(site.on_site);
    assert_eq!(s.heat.level, 0, "the police were called");
    let w = site.watch.as_ref().unwrap();
    let g = s.people().iter().find(|q| q.id == w.who.id()).unwrap();
    assert!((g.x - start.0).hypot(g.z - start.1) > 8.0, "the watchman is not walking his round");
    assert!(crate::fight::of(&s).fighter(w.who.id()).is_none(), "the watchman squared up to him");
    let d = site.dog.unwrap();
    let g = s.people().iter().find(|q| q.id == w.who.id()).unwrap();
    assert!((d.x - g.x).hypot(d.z - g.z) < 2.0, "the dog is off his heel");
}

/// The fittings stand on open ground on the site, cylinders and one drum, clear of the workmen;
/// put down as props when he is near, and nothing for F.
#[test]
fn the_fittings_stand_clear_and_are_only_props() {
    let plan = Plan::new().unwrap();
    let fit = spots::fittings();
    assert!(fit.len() >= 3 && fit.iter().filter(|l| l.1).count() == 1, "{} fittings, {} drums", fit.len(), fit.iter().filter(|l| l.1).count());
    let mut w = World::default();
    let (c0, c1) = (cell_of(plan.gate.0 - 60.0, plan.gate.1 - 120.0), cell_of(plan.gate.0 + 240.0, plan.gate.1 + 120.0));
    for cj in c0.1..=c1.1 {
        for ci in c0.0..=c1.0 {
            w.cells.insert((ci, cj), crate::town::gen_cell(ci, cj).0);
        }
    }
    for (s, _) in &fit {
        assert!(spots::on_site(s.x, s.z));
        let (mut x, mut z) = (s.x, s.z);
        w.collide_circle(&mut x, &mut z, 0.34);
        assert!((x - s.x).hypot(z - s.z) < 0.05, "a fitting at {:.1}, {:.1} is in something", s.x, s.z);
        for h in &plan.hands {
            assert!((h.spot.x - s.x).hypot(h.spot.z - s.z) > 0.7, "a workman stands on a fitting");
        }
    }
    let (spot, _) = fit[0];
    let mut s = at(spot.x - spot.h.sin() * 1.1, spot.z - spot.h.cos() * 1.1, spot.h);
    let mut site = Site::default();
    run(&mut s, &mut site, 23.0, 0.2);
    let things = |s: &Sim| s.props.iter().filter(|p| matches!(p.kind, PropKind::Cylinder | PropKind::CableDrum)).count();
    assert_eq!(things(&s), fit.len());
    assert_eq!(s.prompt, "", "F offers something by a fitting");
    let f = site.fields(&s);
    for k in SNAPSHOT_KEYS {
        assert!(f.contains(&format!("\"{k}\":")), "{k} is not in the snapshot");
    }
}
