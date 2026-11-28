//! The building site's people: its hours, where the map stands them, and the watchman.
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
}

const DT: f32 = 1.0 / 60.0;

/// A game with him stood at a point of the site, the ground round him made, nobody else about.
fn at(x: f32, z: f32, h: f32) -> Sim {
    let mut s = Sim::new(9);
    s.cars.clear();
    s.humans.clear();
    s.spawn_t = 1.0e9;
    s.stand(x, z, h);
    s.cars.clear();
    s.humans.clear();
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
    assert!(plan.round.len() >= 8 && plan.lights.len() == 3);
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
    for l in &plan.lights {
        assert!(spots::on_site(l[0], l[1]));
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
    assert!(s.humans.iter().filter(|h| h.id > ID_BASE).all(|h| s.crowd.stay(h.id).is_some()));
    // they stay at their places
    run(&mut s, &mut site, 11.0, 20.0);
    for h in &plan.hands {
        assert!(s.humans.iter().any(|q| (q.x - h.spot.x).hypot(q.z - h.spot.z) < h.spot.walk + 1.5), "nobody at {:.1}, {:.1}", h.spot.x, h.spot.z);
    }
    // (a jump is a new picture: the turn of the hour is seen to at once)
    site.now = true;
    run(&mut s, &mut site, 17.5, 1.0);
    let f = site.fields(&s);
    assert!(f.contains("\"site_workmen\":0") && f.contains("\"site_negotiator\":false") && f.contains("\"site_watch\":\"\"") && f.contains("\"site_dog\":false"), "{f}");
    assert!(!s.humans.iter().any(|h| h.id > ID_BASE), "somebody still on the site");
    site.now = true;
    run(&mut s, &mut site, 23.0, 1.0);
    let f = site.fields(&s);
    assert!(f.contains("\"site_workmen\":0") && f.contains("\"site_duty\":true") && f.contains("\"site_dog\":true") && !f.contains("\"site_watch\":\"\""), "{f}");
    assert_eq!(s.humans.iter().filter(|h| h.id > ID_BASE).count(), 1);
    for k in SNAPSHOT_KEYS {
        assert!(f.contains(&format!("\"{k}\":")), "{k} is not in the snapshot");
    }
}

/// At night, stood in the compound's floodlight in front of the watchman, he is seen: the
/// meter fills, the police are called once and the heat is up; the watchman comes up to him and
/// no nearer. Outside the fence he is nothing to the watchman.
#[test]
fn the_watchman_sees_a_man_on_the_site_at_night_and_calls_the_police() {
    let plan = Plan::new().unwrap();
    // (the lane between the cabins and the store, under the compound's floodlight)
    let (a, b) = (plan.round[5], plan.round[6]);
    let h = (b[0] - a[0]).atan2(b[1] - a[1]);
    let mut s = at(a[0], a[1], h);
    s.player.heading = h;
    let mut site = Site::default();
    run(&mut s, &mut site, 23.0, 0.1);
    site.run(&mut s, &["watch", "7"]);
    assert!(site.watch.is_some() && s.heat.level == 0);
    run(&mut s, &mut site, 23.0, 6.0);
    let w = site.watch.as_ref().unwrap();
    assert!(site.on_site && site.light > 0.6, "light {}", site.light);
    assert_eq!((w.state, site.calls), (Aware::Alert, 1), "sus {}", w.sus);
    assert!(s.heat.level >= 1, "the police were not called");
    let g = s.humans.iter().find(|q| q.id == w.id).unwrap();
    let d = (g.x - s.player.x).hypot(g.z - s.player.z);
    assert!((1.5..4.5).contains(&d), "the watchman is {d:.1} m from him");
    assert!(s.boxing.fighter(w.id).is_none(), "the watchman squared up to him");
    // outside the fence, in the road, the same watchman as near: nothing
    let mut s = at(plan.gate.0 - 14.0, plan.gate.1, 0.0);
    assert!(!spots::on_site(s.player.x, s.player.z));
    let mut site = Site::default();
    run(&mut s, &mut site, 23.0, 0.1);
    site.run(&mut s, &["watch", "6"]);
    run(&mut s, &mut site, 23.0, 6.0);
    assert_eq!((site.watch.as_ref().unwrap().sus, site.calls, s.heat.level), (0.0, 0, 0));
}

/// The things to nick stand on open ground on the site, cylinders and one drum; every pallet
/// the map says is too heavy is something solid.
#[test]
fn the_loot_stands_clear_and_the_pallets_are_solid() {
    let plan = Plan::new().unwrap();
    let (loot, pallets) = (spots::loot(), spots::pallets());
    assert!(loot.len() >= 3 && loot.iter().filter(|l| l.1).count() == 1, "{} things, {} drums", loot.len(), loot.iter().filter(|l| l.1).count());
    assert!(pallets.len() >= 8);
    let mut w = World::default();
    let (c0, c1) = (cell_of(plan.gate.0 - 60.0, plan.gate.1 - 120.0), cell_of(plan.gate.0 + 240.0, plan.gate.1 + 120.0));
    for cj in c0.1..=c1.1 {
        for ci in c0.0..=c1.0 {
            w.cells.insert((ci, cj), crate::town::gen_cell(ci, cj).0);
        }
    }
    for (s, _) in &loot {
        assert!(spots::on_site(s.x, s.z));
        let (mut x, mut z) = (s.x, s.z);
        w.collide_circle(&mut x, &mut z, 0.34);
        assert!((x - s.x).hypot(z - s.z) < 0.05, "a thing to nick at {:.1}, {:.1} is in something", s.x, s.z);
        // (and a man can stand by it: where the harness's `site at loot` puts him)
        let (mut x, mut z) = (s.x - s.h.sin() * 1.1, s.z - s.h.cos() * 1.1);
        let at = (x, z);
        w.collide_circle(&mut x, &mut z, 0.36);
        assert!((x - at.0).hypot(z - at.1) < 0.05, "nowhere to stand by the thing at {:.1}, {:.1}", s.x, s.z);
        for h in &plan.hands {
            assert!((h.spot.x - s.x).hypot(h.spot.z - s.z) > 0.7, "a workman stands on a thing to nick");
        }
    }
    for p in &pallets {
        assert!(w.inside_solid(p[0], p[1], 0.0), "no pallet at {:.1}, {:.1}", p[0], p[1]);
    }
}

/// A cylinder is picked up at night (a prop no longer, in his arms, in the record), and the
/// watchman near by hears it and comes: the heat is up. Put down it is a prop again, and taking
/// it up a second time is no second theft. In a motor it is aboard, and pulled up at the scrap
/// man's gate with no police about it is weighed in for scrap money. A pallet is too heavy.
#[test]
fn a_cylinder_is_nicked_carried_stowed_and_weighed_in() {
    let (spot, _) = spots::loot().into_iter().find(|l| !l.1).unwrap();
    let mut s = at(spot.x - spot.h.sin() * 1.1, spot.z - spot.h.cos() * 1.1, spot.h);
    let mut site = Site::default();
    run(&mut s, &mut site, 23.0, 0.2);
    let things = |s: &Sim| s.props.iter().filter(|p| matches!(p.kind, PropKind::Cylinder | PropKind::CableDrum)).count();
    let n = spots::loot().len();
    assert_eq!(things(&s), n);
    assert_eq!(s.prompt, "Pick up the cylinder");
    // (the watchman eight metres off with his back to him, in the dark)
    site.run(&mut s, &["watch", "8"]);
    let wid = site.watch.as_ref().unwrap().id;
    s.humans.iter_mut().find(|h| h.id == wid).unwrap().heading = spot.h;
    assert!(site.loot.press(&mut s, false));
    assert!(s.player.carry && site.loot.carried() == Some(PropKind::Cylinder) && things(&s) == n - 1 && s.record.nicked == 1);
    run(&mut s, &mut site, 23.0, 8.0);
    assert!(site.calls >= 1 && s.heat.level >= 1, "the watchman did not hear it go: {}", site.fields(&s));
    assert!(site.fields(&s).contains("\"loot_carried\":\"cylinder\"") && site.fields(&s).contains("\"loot_nicked\":1"));
    assert_eq!(s.prompt, "Put it down");
    // put down, and up again
    assert!(site.loot.press(&mut s, false));
    assert!(!s.player.carry && site.loot.carried().is_none() && things(&s) == n);
    run(&mut s, &mut site, 23.0, 0.1);
    assert!(site.loot.press(&mut s, false));
    assert!(s.player.carry && s.record.nicked == 1, "taken up again it was nicked again");
    // into a motor stood beside him
    let id = s.spawn_car(crate::sim::CarKind::Van, s.player.x + 2.2, s.player.z, 0.0, 0xffffff);
    run(&mut s, &mut site, 23.0, 0.1);
    assert_eq!(s.prompt, "Put it in the motor");
    assert!(site.loot.press(&mut s, false));
    assert!(!s.player.carry && site.fields(&s).contains("\"loot_aboard\":1"));
    // to the scrap man's gate in it: nothing while the police are after him, then paid
    let w = crate::jobs::weigh_in().expect("a scrapyard");
    s.stand(w.0, w.1, 0.0);
    let i = s.car_index(id).unwrap();
    (s.cars[i].x, s.cars[i].z, s.cars[i].vx, s.cars[i].vz) = (w.0, w.1, 0.0, 0.0);
    s.seat_player(i);
    s.player.car = Some(id);
    s.player.speed = 0.0;
    let cash = s.player.cash;
    s.heat.level = s.heat.level.max(1);
    let site_at = |s: &mut Sim, site: &mut Site, secs: f32| {
        for _ in 0..(secs / DT) as usize {
            s.time += DT;
            site.tick(s, &Told(&[]), 23.0);
        }
    };
    site_at(&mut s, &mut site, 3.0);
    assert_eq!(s.player.cash, cash, "weighed in with the police after him");
    s.heat.level = 0;
    site_at(&mut s, &mut site, 3.0);
    assert!(s.player.cash > cash && s.player.cash < cash + 40, "paid {}", s.player.cash - cash);
    let f = site.fields(&s);
    assert!(f.contains("\"loot_weighed\":1") && f.contains("\"loot_aboard\":0"), "{f}");
    for k in SNAPSHOT_KEYS {
        assert!(f.contains(&format!("\"{k}\":")), "{k} is not in the snapshot");
    }
}
