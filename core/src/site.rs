//! The building site's people and its hours (Duck Pond Meadow on Whinney Ings:
//! `harness/tasks/building-site/` NB9; the place itself is the map's, `town/newbuild.rs`).
//!
//! - **The works** are open from eight to five. Then a dozen workmen at most are about: one in
//!   front of each house going up, four round the compound (`town::site_spots::workmen`). They
//!   are people at a place as the crowds are (`crowd.rs`: each carries a `Stay`, stands or walks
//!   his line, steps out of a vehicle's way, runs from gunfire and comes back), put on and
//!   taken off here by the hour, out of the camera's sight.
//! - **The sales cabin** is open from ten to five: a negotiator stands at the foot of its steps.
//! - **The week.** The game has no weekday of its own, only the story's days (`story/director/
//!   days.rs`: Monday to Thursday, and the Friday of the fair), every one of them a working
//!   day: so the works are open every day, and the cabin, which the builder shuts on a Tuesday
//!   and a Wednesday, is shut on those two of the story's days and open on any other.
//! - **The night watchman** is on from six in the evening to seven in the morning, with his dog
//!   at heel: out of his hut by the gate, round the compound, down the road to the houses with
//!   their roofs on and back (`site_spots::round`). He walks his round and that is all: he
//!   minds nobody. The gates stand open (they are the map's scenery).
//! - **The fittings**: copper hot-water cylinders and a drum of cable stand in front of the
//!   houses being roofed (`site_spots::fittings`), props like a bin, there to be looked at.
//!
//! The site is scenery and ambient life only: no theft, no suspicion, no story (the author,
//! 2026-11-30; `harness/tasks/building-site/README.md`).
//!
//! The state of all this is here and not in `Sim`: the shell holds the feature
//! (`app::features::all`) and steps it after the simulation (`after_story`). Its people have ids of
//! their own (`ID_BASE` up) and take none of the simulation's dice, so the traffic and the
//! pavements are the same with them as without. The dog is posed by `render/sitegfx.rs`.
use crate::sim::crowd::{Act, Kit, Spot, Stay};
use crate::feature::{Cx, Feature, StoryView};
use crate::footing::{self, Asker, Hint};
use crate::grid::cell_of;
use crate::look::{Look, WORKMAN};
use crate::math::{hash, lerp_angle};
use crate::sim::{HKind, Human, Known, Prop, Sim};
use crate::stealth;
use crate::town::site_spots::{self as spots, SiteSpot};
use crate::world::PropKind;

/// The works' hours, the sales cabin's, and the watchman's (from the evening to the morning).
const WORKS: (f32, f32) = (8.0, 17.0);
const SALES: (f32, f32) = (10.0, 17.0);
const WATCH: (f32, f32) = (18.0, 7.0);
/// The site's people come on when he is this near its gate, and are let go when he is that far.
const COME_ON: f32 = 200.0;
const LET_GO: f32 = 250.0;
/// Beyond this from the gate, with none of its people about, the site is not looked at.
const FAR: f32 = 420.0;
/// The first id one of the site's people gets: above anything `Sim::id` hands out in a game,
/// below the strays' (and exact as an `f32`, which the crowd's idling turns on).
const ID_BASE: u32 = 12_000_000;
/// The first number of a `Stay` the site's people carry (the crowd's own count up from 0).
const STAY_BASE: u16 = 60_000;
/// The fittings are put on their spots when he is this near the site's gate.
const FIT_NEAR: f32 = 230.0;
/// The first id a fitting's prop gets (above the site's people's): none of the simulation's own.
const PROP_BASE: u32 = 12_500_000;

/// The works are open: the workmen are about, and the lads are off the stripped ground.
pub(crate) fn works_open(hour: f32) -> bool {
    (WORKS.0..WORKS.1).contains(&hour)
}

/// The watchman is on.
fn watch_on(hour: f32) -> bool {
    hour >= WATCH.0 || hour < WATCH.1
}

/// The sales cabin is shut all day: a Tuesday or a Wednesday of the story's days.
fn sales_shut_today(story: &dyn StoryView) -> bool {
    story.flag("days.on") && !story.flag("days.out") && (story.flag("today.tue") || story.flag("today.wed"))
}

/// One of the site's people by day: where he belongs, who he is while he is there, and whether
/// he has been lost for the day (killed).
struct Hand {
    spot: SiteSpot,
    id: Option<u32>,
    lost: bool,
}

impl Hand {
    fn new(spot: SiteSpot) -> Hand {
        Hand { spot, id: None, lost: false }
    }
}

/// The site as the map has it, asked for once.
struct Plan {
    gate: (f32, f32),
    hands: Vec<Hand>,
    sales: Option<Hand>,
    round: Vec<[f32; 2]>,
    /// The cylinders and the drum: where each stands, what it is, and its prop while it does.
    fittings: Vec<(SiteSpot, PropKind, Option<u32>)>,
}

impl Plan {
    fn new() -> Option<Plan> {
        let g = spots::gate()?;
        Some(Plan {
            gate: (g[0], g[1]), hands: spots::workmen().into_iter().map(Hand::new).collect(),
            sales: spots::sales().map(Hand::new), round: spots::round(),
            fittings: spots::fittings().into_iter().map(|(s, drum)| (s, if drum { PropKind::CableDrum } else { PropKind::Cylinder }, None)).collect()
        })
    }
}

/// The watchman while he is about.
struct Watch {
    id: u32,
    /// Where he is on his round, and how long he stops there.
    leg: usize,
    wait: f32,
    /// Seconds he has made no ground on his round (something in his way: the next leg).
    stuck: f32,
}

/// The watchman's dog, as it is drawn (`render/sitegfx.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DogView {
    pub x: f32,
    pub z: f32,
    pub h: f32,
    pub speed: f32,
    pub stride: f32,
}

/// The building site's people (`feature::Feature`).
#[derive(Default)]
pub(crate) struct Site {
    /// The map's plan of it, once asked for (none: the map has no site).
    plan: Option<Option<Plan>>,
    /// People made so far (their ids count up from `ID_BASE`).
    made: u32,
    /// The simulation's clock when this last ran, and seconds until the people are next seen to.
    last_t: f32,
    manage_t: f32,
    watch: Option<Watch>,
    /// The watchman has been lost for the night (killed).
    watch_lost: bool,
    dog: Option<DogView>,
    /// What the hour makes of the site, and of him, as last worked out (the snapshot's).
    open: bool,
    selling: bool,
    duty: bool,
    on_site: bool,
    /// The harness's `site fill`: the people put on and taken off at once, in sight or not.
    now: bool,
    /// Fittings' props made so far (their ids count up from `PROP_BASE`).
    props_made: u32,
}

/// Somebody of the site's put down at a point: a pedestrian with an id of the site's own, who
/// takes nothing from the simulation's dice.
fn put_person(sim: &mut Sim, id: u32, x: f32, z: f32, heading: f32, look: Look) {
    let y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
    sim.humans.push(Human { id, kind: HKind::Ped, look, x, z, y, hp: 40.0, heading, phase: (id % 6) as f32, tx: x, tz: z, lx: x, lz: z, ..Default::default() });
}

/// Whether one of the site's people is posted (`Human::posted`: moved here, not by the
/// pavements' AI), if he is still about.
fn post(sim: &mut Sim, id: u32, on: bool) {
    if let Some(h) = sim.humans.iter_mut().find(|h| h.id == id) {
        h.posted = on;
    }
}

/// The ground at a point is made.
fn made(sim: &Sim, x: f32, z: f32) -> bool {
    sim.world.cells.contains_key(&cell_of(x, z))
}

impl Site {
    /// The next id for one of the site's people.
    fn next_id(&mut self) -> u32 {
        self.made += 1;
        ID_BASE + self.made
    }

    /// One step, after the simulation's.
    fn tick(&mut self, sim: &mut Sim, story: &dyn StoryView, hour: f32) {
        let dt = (sim.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = sim.time;
        let Some(plan) = self.plan.get_or_insert_with(Plan::new) else { return };
        let (px, pz) = (sim.him().x, sim.him().z);
        let d = (px - plan.gate.0).hypot(pz - plan.gate.1);
        self.open = works_open(hour);
        self.selling = (SALES.0..SALES.1).contains(&hour) && !sales_shut_today(story);
        self.duty = watch_on(hour);
        let about = self.watch.is_some() || plan.hands.iter().chain(&plan.sales).any(|h| h.id.is_some());
        if d < FIT_NEAR {
            self.fittings(sim);
        }
        if d > FAR && !about {
            self.on_site = false;
            return;
        }
        self.on_site = !sim.him().dead && spots::on_site(px, pz);
        self.manage_t -= dt;
        if self.manage_t <= 0.0 || self.now {
            self.manage_t = 0.5;
            self.people(sim, d);
            self.now = false;
        }
        self.watch_tick(sim, dt);
    }

    /// The fittings on their spots while their ground is made (one gone with its ground is put
    /// back when he comes again).
    fn fittings(&mut self, sim: &mut Sim) {
        let Some(Some(plan)) = self.plan.as_mut() else { return };
        for (s, kind, prop) in plan.fittings.iter_mut() {
            if prop.is_some_and(|id| !sim.props.iter().any(|p| p.id == id)) {
                *prop = None;
            }
            if prop.is_none() && made(sim, s.x, s.z) {
                self.props_made += 1;
                let id = PROP_BASE + self.props_made;
                sim.props.push(Prop { id, kind: *kind, color: 0, x: s.x, y: footing::at(s.x, s.z, Asker::Walker, Hint::NONE).y, z: s.z, yaw: s.h, ..Default::default() });
                *prop = Some(id);
            }
        }
    }

    /// The site's people put on and taken off by the hour: where the camera cannot see, or at
    /// once in a new picture.
    fn people(&mut self, sim: &mut Sim, d: f32) {
        let fresh = sim.new_picture() || self.now;
        let (near, far) = (d < COME_ON, d > LET_GO);
        let quiet = sim.asked.stand_down;
        let (open, selling, duty) = (self.open, self.selling, self.duty);
        let Some(Some(plan)) = self.plan.as_mut() else { return };
        let mut count = self.made;
        let sales = plan.sales.iter_mut().map(|h| (h, selling, usize::MAX));
        for (hand, want, k) in plan.hands.iter_mut().enumerate().map(|(k, h)| (h, open, k)).chain(sales) {
            let s = hand.spot;
            match hand.id.map(|id| (id, sim.people().iter().position(|h| h.id == id))) {
                // (let go with his ground, as the crowds are)
                Some((id, None)) => {
                    sim.crowd.set_stay(id, None);
                    hand.id = None;
                }
                Some((id, Some(i))) => {
                    let h = &sim.humans[i];
                    if h.dead {
                        sim.crowd.set_stay(id, None);
                        hand.id = None;
                        hand.lost = true;
                    } else if (!want || far) && (far || fresh || !sim.seen_near(h.x, h.z)) {
                        sim.humans[i].remove = true;
                        sim.crowd.set_stay(id, None);
                        hand.id = None;
                    }
                }
                None => {
                    if want && !hand.lost && near && !quiet && made_at(sim, &s) && !sim.in_closed(s.x, s.z) && (fresh || !sim.seen_near(s.x, s.z)) {
                        count += 1;
                        let id = ID_BASE + count;
                        // the workmen in their hi-vis, each his own height; the negotiator in a coat
                        let look = if k == usize::MAX { Look::town(6, 2) } else { Look::town(WORKMAN, hash(k as i32, 7, 0x51e) % 8) };
                        put_person(sim, id, s.x, s.z, s.h, look);
                        let act = if s.walk > 0.0 { Act::Walk } else { Act::Stand };
                        let spot = Spot { x: s.x, z: s.z, face: s.h, act, r: s.walk.max(1.0), when: 15, kit: Kit::Plain };
                        let idx = STAY_BASE + if k == usize::MAX { 99 } else { k as u16 };
                        sim.crowd.set_stay(id, Some(Stay { cell: cell_of(s.x, s.z), idx, spot, to: (s.x, s.z), t: 1.0 + (k % 7) as f32, dodge: 0.0, dodge_dir: (0.0, 0.0) }));
                        hand.id = Some(id);
                    }
                }
            }
            // (a new day: whoever was lost is at work again)
            if !want {
                hand.lost = false;
            }
        }
        let hut = plan.round.first().copied();
        self.made = count;
        // the watchman
        match self.watch.as_ref().map(|w| (w.id, sim.people().iter().position(|h| h.id == w.id))) {
            Some((id, None)) => self.stand_down(sim, id),
            Some((id, Some(i))) => {
                let h = &sim.humans[i];
                if h.dead {
                    self.watch_lost = true;
                    self.stand_down(sim, id);
                } else if (!duty || far) && (far || fresh || !sim.seen_near(h.x, h.z)) {
                    sim.humans[i].remove = true;
                    self.stand_down(sim, id);
                }
            }
            None => {
                if let Some(p) = hut.filter(|p| duty && !self.watch_lost && near && !quiet && made(sim, p[0], p[1]) && (fresh || !sim.seen_near(p[0], p[1]))) {
                    self.put_watchman(sim, p[0], p[1], 0.0);
                }
            }
        }
        if !duty {
            self.watch_lost = false;
        }
    }

    /// The watchman put down at a point facing a heading, his dog beside him, at the start of
    /// his round.
    fn put_watchman(&mut self, sim: &mut Sim, x: f32, z: f32, heading: f32) {
        let id = self.next_id();
        // (an old lad in his own clothes: no hi-vis on a night watchman in 1997)
        put_person(sim, id, x, z, heading, Look::town(4, 3));
        // STEALTH HOOK: moved here, not by the pavements' AI (`Sim::step_people`)
        post(sim, id, true);
        self.watch = Some(Watch { id, leg: 0, wait: 4.0, stuck: 0.0 });
        self.dog = Some(DogView { x: x + heading.cos() * 0.6, z: z - heading.sin() * 0.6, h: heading, speed: 0.0, stride: 0.0 });
    }

    /// The watchman is off (gone with his ground, or his hours over): he and his dog forgotten.
    fn stand_down(&mut self, sim: &mut Sim, id: u32) {
        post(sim, id, false);
        self.watch = None;
        self.dog = None;
    }

    /// The watchman's step: his round, and his dog at heel.
    fn watch_tick(&mut self, sim: &mut Sim, dt: f32) {
        let Some(mut w) = self.watch.take() else { return };
        let Some(hi) = sim.people().iter().position(|h| h.id == w.id) else {
            self.watch = Some(w);
            return;
        };
        let (gx, gz, gh) = {
            let h = &sim.humans[hi];
            (h.x, h.z, h.heading)
        };
        // down, or in a fight (`fight.rs` has him: he was hit): he stands where he is
        let still = sim.humans[hi].dead || sim.humans[hi].rag.is_some() || crate::fight::of(sim).fighter(w.id).is_some();
        if !still {
            let round = self.plan.as_ref().and_then(|p| p.as_ref()).map_or(&[][..], |p| &p.round[..]);
            let (mut vx, mut vz) = (0.0, 0.0);
            if let Some(t) = round.get(w.leg % round.len().max(1)) {
                let (dx, dz) = (t[0] - gx, t[1] - gz);
                let l = dx.hypot(dz);
                let there = l <= 0.6;
                if !there {
                    (vx, vz) = (dx / l * stealth::PATROL_V, dz / l * stealth::PATROL_V);
                }
                if w.wait > 0.0 {
                    w.wait -= dt;
                    (vx, vz) = (0.0, 0.0);
                } else if there || w.stuck > 6.0 {
                    w.leg = (w.leg + 1) % round.len();
                    // (a while at his hut's door, a look round at each turn of the round)
                    w.wait = if w.leg == 1 { 8.0 } else { 1.5 };
                    w.stuck = 0.0;
                }
            }
            let h = &mut sim.humans[hi];
            let mut hm = std::mem::take(h);
            Sim::move_human(&sim.world, &mut hm, vx, vz, dt);
            hm.panic = 0.0;
            // (walking his round and getting nowhere: something is in his way)
            let moved = (hm.x - gx).hypot(hm.z - gz);
            w.stuck = if vx.hypot(vz) > 0.1 && moved < 0.3 * dt { w.stuck + dt } else { 0.0 };
            sim.humans[hi] = hm;
        }
        self.dog_tick(sim, (gx, gz, gh), dt);
        self.watch = Some(w);
    }

    /// The dog: at the watchman's heel, on his left.
    fn dog_tick(&mut self, sim: &mut Sim, (gx, gz, gh): (f32, f32, f32), dt: f32) {
        let Some(mut d) = self.dog else { return };
        let (tx, tz) = (gx + gh.cos() * 0.6 - gh.sin() * 0.3, gz - gh.sin() * 0.6 - gh.cos() * 0.3);
        let (dx, dz) = (tx - d.x, tz - d.z);
        let l = dx.hypot(dz);
        let v = if l < 0.25 { 0.0 } else { (l * 2.5).min(3.2) };
        let (ox, oz) = (d.x, d.z);
        if v > 0.0 {
            d.x += dx / l * v * dt;
            d.z += dz / l * v * dt;
            sim.world.collide_circle(&mut d.x, &mut d.z, 0.3);
        }
        d.speed = (d.x - ox).hypot(d.z - oz) / dt.max(1e-4);
        d.h = if d.speed > 0.3 { lerp_angle(d.h, (d.x - ox).atan2(d.z - oz), (8.0 * dt).min(1.0)) } else { lerp_angle(d.h, gh, (4.0 * dt).min(1.0)) };
        d.stride += d.speed * dt / if d.speed > 4.0 { crate::animals::DOG_STRIDE } else { 1.3 };
        self.dog = Some(d);
    }

    /// The harness's `site ...` (harness/docs/site.md).
    fn run(&mut self, sim: &mut Sim, args: &[&str]) {
        let Some(plan) = self.plan.get_or_insert_with(Plan::new) else { return crate::js::error("site: the map has no building site") };
        let n = |i: usize, d: f32| args.get(i).and_then(|a| a.parse::<f32>().ok()).unwrap_or(d);
        // (stood `back` metres short of a point, looking at it along a heading)
        let stand = |sim: &mut Sim, x: f32, z: f32, h: f32, back: f32| {
            sim.stand(x - h.sin() * back, z - h.cos() * back, h);
            sim.cam.yaw = h;
        };
        match args {
            // `site at <where> [k]`: him stood at a place of the site
            ["at", place, ..] => {
                let leg = |k: usize| plan.round.get(k).map(|p| (p[0], p[1]));
                let at = match *place {
                    "gate" => leg(1).map(|p| (p.0, p.1, 0.0, 0.0)),
                    "hut" => leg(0).zip(leg(1)).map(|(a, b)| (a.0, a.1, (a.0 - b.0).atan2(a.1 - b.1), 5.0)),
                    "compound" => leg(3).zip(leg(2)).map(|(a, b)| (a.0, a.1, (a.0 - b.0).atan2(a.1 - b.1), 0.0)),
                    "office" => leg(7).zip(leg(6)).map(|(a, b)| (a.0, a.1, (a.0 - b.0).atan2(a.1 - b.1), 0.0)),
                    "sales" => plan.sales.as_ref().map(|h| (h.spot.x, h.spot.z, h.spot.h + std::f32::consts::PI, 5.0)),
                    "workman" => plan.hands.get(n(2, 0.0) as usize).map(|h| (h.spot.x, h.spot.z, h.spot.h, 5.0)),
                    "rec" => spots::rec().map(|(c, _)| (c[0], c[1], 0.0, 0.0)),
                    _ => None,
                };
                match at {
                    Some((x, z, h, back)) => stand(sim, x, z, h, back),
                    None => crate::js::error("site at: gate | hut | compound | office | sales | workman [k] | rec"),
                }
            }
            // `site fill`: the people put on and taken off by the hour now, in sight or not
            ["fill"] => self.now = true,
            // `site watch [dist]`: the watchman `dist` metres (12) in front of him, facing him,
            // his round begun again (back to his hut first); put on if he is not about, whatever
            // the hour (he goes again with the next turn of the people if it is not his)
            ["watch", ..] => {
                let (px, pz, ph) = (sim.him().x, sim.him().z, sim.him().heading);
                let d = n(1, 12.0);
                let (x, z, h) = (px + ph.sin() * d, pz + ph.cos() * d, ph + std::f32::consts::PI);
                match self.watch.as_ref().and_then(|w| sim.people().iter().position(|q| q.id == w.id)) {
                    Some(i) => {
                        let q = &mut sim.humans[i];
                        (q.x, q.z, q.heading) = (x, z, h);
                        q.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                        // (his round begun again from the start: back to his hut)
                        if let Some(w) = self.watch.as_mut() {
                            (w.leg, w.wait, w.stuck) = (0, 4.0, 0.0);
                        }
                    }
                    None => self.put_watchman(sim, x, z, h),
                }
                if let Some(dg) = self.dog.as_mut() {
                    (dg.x, dg.z, dg.h) = (x + h.cos() * 0.6, z - h.sin() * 0.6, h);
                }
            }
            _ => crate::js::error("site: at <where> [k] | fill | watch [dist]"),
        }
    }

    /// The snapshot fields (harness/docs/site.md).
    fn fields(&self, sim: &Sim) -> String {
        let (px, pz) = (sim.him().x, sim.him().z);
        let plan = self.plan.as_ref().and_then(|p| p.as_ref());
        let w = self.watch.as_ref();
        let wd = w.and_then(|w| sim.people().iter().find(|h| h.id == w.id)).map_or(-1.0, |h| (h.x - px).hypot(h.z - pz));
        format!(
            ",\"site_open\":{},\"site_selling\":{},\"site_duty\":{},\"site_on\":{},\"site_workmen\":{},\"site_negotiator\":{},\"site_watch\":\"{}\",\"site_watch_d\":{:.1},\"site_dog\":{}",
            self.open,
            self.selling,
            self.duty,
            self.on_site,
            plan.map_or(0, |p| p.hands.iter().filter(|h| h.id.is_some()).count()),
            plan.is_some_and(|p| p.sales.as_ref().is_some_and(|h| h.id.is_some())),
            if w.is_some() { "patrol" } else { "" },
            wd,
            self.dog.is_some(),
        )
    }
}

/// The ground at one of the site's spots is made.
fn made_at(sim: &Sim, s: &SiteSpot) -> bool {
    made(sim, s.x, s.z)
}

/// The snapshot fields the site's people add.
pub(crate) const SNAPSHOT_KEYS: &[&str] = &[
    "site_open", "site_selling", "site_duty", "site_on", "site_workmen", "site_negotiator", "site_watch", "site_watch_d", "site_dog",
];

impl Feature for Site {
    fn name(&self) -> &'static str {
        "site"
    }
    fn commands(&self) -> &'static [&'static str] {
        &["site"]
    }
    fn command(&mut self, cx: &mut Cx, _line: &str, args: &[&str]) {
        self.run(cx.sim, args);
    }
    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }
    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        self.fields(sim)
    }
    fn after_story(&mut self, cx: &mut Cx) {
        let hour = *cx.hour;
        let (story, sim) = cx.split();
        self.tick(sim, story, hour);
    }
    /// The watchman's dog, for the renderer.
    fn pose(&mut self, render: &mut dyn std::any::Any) {
        let Some(render) = render.downcast_mut::<crate::render::Render>() else { return };
        render.site_dog = self.dog;
    }
}

#[cfg(test)]
mod tests;
