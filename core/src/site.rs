//! The building site's people and its hours (Duck Pond Meadow on Whinney Ings:
//! `harness/tasks/building-site.md` NB9; the place itself is the map's, `town/newbuild.rs`).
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
//!   their roofs on and back (`site_spots::round`). He has a warehouse guard's eyes and his
//!   meter (`stealth::sight_rate`, `next_state`: what he sees of a man depends on the light on
//!   him, here the site's floodlights, on whether he is crouched and whether he runs; he hears a
//!   man running and an engine; the dog smells a man close by whatever the light). He minds
//!   only somebody on the site (`site_spots::on_site`). Once he is sure of him he comes for him
//!   and the police are called (`Sim::crime`, as when a farmer sees his tractor go:
//!   `farmyard.rs`); he lays no hand on him. The gates stand open (they are the map's scenery):
//!   the site is shut by the clock only.
//!
//! - **Things to nick** (`site/loot.rs`): copper cylinders and a drum of cable in front of the
//!   houses being roofed, picked up, carried, put in a motor and weighed in at the scrapyard.
//!   Lifted by day the workmen see it go; by night the watchman hears it clank.
//!
//! The state of all this is here and not in `Sim`: the shell holds the feature
//! (`feature::all`) and steps it after the simulation (`after_story`). Its people have ids of
//! their own (`ID_BASE` up) and take none of the simulation's dice, so the traffic and the
//! pavements are the same with them as without. The dog is posed by `render/sitegfx.rs`.
use crate::crowd::{Act, Kit, Spot, Stay};
use crate::feature::{Cx, Feature, StoryView};
use crate::footing::{self, Asker, Hint};
use crate::grid::cell_of;
use crate::look::{Look, WORKMAN};
use crate::math::{hash, lerp_angle, v3, wrap_angle};
use crate::sim::{Fx, HKind, Human, Sim};
use crate::stealth::{self, Aware, NoiseKind, Seen};
use crate::town::site_spots::{self as spots, SiteSpot};

mod loot;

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
/// How far a floodlight lights a man, metres.
const LIT: f32 = 22.0;
/// The dog smells a man nearer than this, whatever the light.
const SMELL: f32 = 7.0;
/// Seconds between one call to the police and the next, while the watchman still has him.
const CALL_GAP: f32 = 25.0;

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
    lights: Vec<[f32; 2]>,
}

impl Plan {
    fn new() -> Option<Plan> {
        let g = spots::gate()?;
        Some(Plan { gate: (g[0], g[1]), hands: spots::workmen().into_iter().map(Hand::new).collect(), sales: spots::sales().map(Hand::new), round: spots::round(), lights: spots::lights() })
    }
}

/// The watchman while he is about.
struct Watch {
    id: u32,
    /// Where he is on his round, and how long he stops there.
    leg: usize,
    wait: f32,
    state: Aware,
    sus: f32,
    /// Where he last saw or heard something.
    last: (f32, f32),
    /// Seconds since he last saw him; time spent looking round where he got to.
    unseen: f32,
    look: f32,
    sees: bool,
    /// Seconds until he may call the police again.
    call_cd: f32,
    /// Seconds he has made no ground on his round (something in his way: the next leg).
    stuck: f32,
    /// Seconds until he next hears what there is to hear.
    ear: f32,
}

/// The watchman's dog, as it is drawn (`render/sitegfx.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DogView {
    pub x: f32,
    pub z: f32,
    pub h: f32,
    pub speed: f32,
    pub stride: f32,
    /// At heel (else on to somebody).
    pub held: bool,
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
    /// Seconds until the dog may bark again.
    bark: f32,
    /// Times the watchman has called the police.
    calls: u32,
    /// What the hour makes of the site, and of him, as last worked out (the snapshot's).
    open: bool,
    selling: bool,
    duty: bool,
    on_site: bool,
    light: f32,
    /// The harness's `site fill`: the people put on and taken off at once, in sight or not.
    now: bool,
    /// The things to nick, what he carries of them and what he has aboard.
    loot: loot::Loot,
    /// One of them lifted off its spot, where: for the watchman to hear.
    clank: Option<(f32, f32)>,
}

/// Somebody of the site's put down at a point: a pedestrian with an id of the site's own, who
/// takes nothing from the simulation's dice.
fn put_person(sim: &mut Sim, id: u32, x: f32, z: f32, heading: f32, look: Look) {
    let y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
    sim.humans.push(Human { id, kind: HKind::Ped, look, x, z, y, hp: 40.0, heading, phase: (id % 6) as f32, tx: x, tz: z, lx: x, lz: z, ..Default::default() });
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
        let (px, pz) = (sim.player.x, sim.player.z);
        let d = (px - plan.gate.0).hypot(pz - plan.gate.1);
        self.open = works_open(hour);
        self.selling = (SALES.0..SALES.1).contains(&hour) && !sales_shut_today(story);
        self.duty = watch_on(hour);
        let about = self.watch.is_some() || plan.hands.iter().chain(&plan.sales).any(|h| h.id.is_some());
        let gate = plan.gate;
        // the loot: wherever he is (what he carries, what is aboard, the weigh-in at the yard)
        self.loot.tick(sim, gate, dt);
        if let Some(at) = self.loot.noticed().lifted {
            self.clank = Some(at);
        }
        if d > FAR && !about {
            self.on_site = false;
            self.clank = None;
            return;
        }
        self.on_site = !sim.player.dead && spots::on_site(px, pz);
        self.manage_t -= dt;
        if self.manage_t <= 0.0 || self.now {
            self.manage_t = 0.5;
            self.people(sim, d);
            self.now = false;
        }
        self.watch_tick(sim, hour, dt);
    }

    /// The site's people put on and taken off by the hour: where the camera cannot see, or at
    /// once in a new picture.
    fn people(&mut self, sim: &mut Sim, d: f32) {
        let fresh = sim.new_picture() || self.now;
        let (near, far) = (d < COME_ON, d > LET_GO);
        let quiet = sim.story.stand_down;
        let (open, selling, duty) = (self.open, self.selling, self.duty);
        let Some(Some(plan)) = self.plan.as_mut() else { return };
        let mut count = self.made;
        let sales = plan.sales.iter_mut().map(|h| (h, selling, usize::MAX));
        for (hand, want, k) in plan.hands.iter_mut().enumerate().map(|(k, h)| (h, open, k)).chain(sales) {
            let s = hand.spot;
            match hand.id.map(|id| (id, sim.humans.iter().position(|h| h.id == id))) {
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
        match self.watch.as_ref().map(|w| (w.id, sim.humans.iter().position(|h| h.id == w.id))) {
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
        sim.stealth.set_guard(id, true);
        self.watch = Some(Watch { id, leg: 0, wait: 4.0, state: Aware::Unaware, sus: 0.0, last: (x, z), unseen: 99.0, look: 0.0, sees: false, call_cd: 0.0, stuck: 0.0, ear: 0.0 });
        self.dog = Some(DogView { x: x + heading.cos() * 0.6, z: z - heading.sin() * 0.6, h: heading, speed: 0.0, stride: 0.0, held: true });
    }

    /// The watchman is off (gone with his ground, or his hours over): he and his dog forgotten.
    fn stand_down(&mut self, sim: &mut Sim, id: u32) {
        sim.stealth.set_guard(id, false);
        self.watch = None;
        self.dog = None;
    }

    /// The light on somebody at a point of the site, 0..1: daylight, or the floodlights'.
    fn light_at(&self, x: f32, z: f32, hour: f32) -> f32 {
        if !crate::daytime::lamps_on(hour) {
            return 1.0;
        }
        let near = self.plan.as_ref().and_then(|p| p.as_ref()).map_or(f32::MAX, |p| p.lights.iter().map(|l| (l[0] - x).hypot(l[1] - z)).fold(f32::MAX, f32::min));
        0.14 + 0.86 * (1.0 - near / LIT).clamp(0.0, 1.0).powf(0.7)
    }

    /// The watchman's step: what he sees and hears of somebody on the site, his meter, where he
    /// goes, the police called; and his dog.
    fn watch_tick(&mut self, sim: &mut Sim, hour: f32, dt: f32) {
        let Some(mut w) = self.watch.take() else { return };
        let Some(hi) = sim.humans.iter().position(|h| h.id == w.id) else {
            self.watch = Some(w);
            return;
        };
        let (gx, gz, gh, gy) = {
            let h = &sim.humans[hi];
            (h.x, h.z, h.heading, h.y)
        };
        // down, or in a fight (`fight.rs` has him: he was hit)
        if sim.humans[hi].dead || sim.humans[hi].rag.is_some() || sim.boxing.fighter(w.id).is_some() {
            w.sees = false;
            self.dog_tick(sim, &w, (gx, gz, gh), false, dt);
            self.watch = Some(w);
            return;
        }
        let p = &sim.player;
        let (px, pz) = (p.x, p.z);
        let in_car = p.car.is_some();
        let crouch = p.moves.crouch && !in_car;
        let fast = if in_car { p.speed > 3.0 } else { p.speed > crate::sim::moves::WALK + 0.8 };
        let light = self.light_at(px, pz, hour);
        self.light = light;
        let trespass = self.on_site && !sim.story.stand_down;
        // what he sees: a man on the site, his head or his chest with nothing solid between
        let d = (px - gx).hypot(pz - gz);
        let off = wrap_angle((px - gx).atan2(pz - gz) - gh).abs();
        let alert = w.state == Aware::Alert;
        let clear = trespass && d < stealth::SIGHT * 1.7 && {
            let eye = v3(gx, gy + 1.62, gz);
            let up = if in_car { 0.5 } else { 0.0 };
            [if crouch { 1.0 } else { 1.55 } + up, if crouch { 0.65 } else { 1.1 } + up].into_iter().any(|y| {
                let t = v3(px, p.y + y, pz) - eye;
                let l = t.norm();
                l < 0.01 || sim.world.ray_boxes(eye, t / l, l).is_none_or(|hit| hit > l - 0.35)
            })
        };
        let rate = stealth::sight_rate(&Seen { dist: d, off, light, crouch, fast, clear }, alert);
        w.sees = rate > 0.0;
        // what he hears: a man running, an engine
        w.ear -= dt;
        let mut heard = false;
        if trespass && w.ear <= 0.0 {
            w.ear = 0.5;
            let noise = if in_car { (p.speed > 2.0).then_some(NoiseKind::Engine) } else { (fast && !crouch).then_some(NoiseKind::Run) };
            if let Some(k) = noise.filter(|k| stealth::hears(*k, d, false)) {
                w.sus = stealth::heard(w.sus, k);
                heard = true;
            }
        }
        // (and one of the site's things lifted off its spot: it clanks)
        if let Some((x, z)) = self.clank.take() {
            if stealth::hears(loot::CLANK, (x - gx).hypot(z - gz), false) {
                w.sus = stealth::heard(w.sus, loot::CLANK);
                heard = true;
            }
        }
        // the dog smells him close by whatever the light, and its barking brings the watchman
        let smelt = self.dog.is_some_and(|dg| trespass && !in_car && (dg.x - px).hypot(dg.z - pz) < SMELL);
        if smelt {
            w.sus = stealth::heard(w.sus, NoiseKind::Dogs);
            heard = true;
        }
        if w.sees {
            w.sus = (w.sus + rate * dt).min(1.0);
        }
        if w.sees || heard {
            w.last = (px, pz);
            w.unseen = 0.0;
            if heard && !w.sees {
                w.look = 0.0;
            }
        } else {
            w.unseen += dt;
            // (on his way to look he keeps his mind on it until he gets there, or gives up)
            let going = w.state == Aware::Investigating && w.look == 0.0 && w.unseen < 25.0;
            if !going {
                w.sus = (w.sus - stealth::drain(w.state) * dt).max(0.0);
            }
        }
        let was = w.state;
        w.state = stealth::next_state(was, w.sus);
        if w.state != was {
            w.look = 0.0;
        }
        // sure of him: the police are called, and again while he still has him in sight
        w.call_cd -= dt;
        if w.state == Aware::Alert && trespass && (was != Aware::Alert && was != Aware::Searching || w.sees && w.call_cd <= 0.0 && sim.heat.level == 0) && w.call_cd <= 0.0 {
            w.call_cd = CALL_GAP;
            self.calls += 1;
            sim.crime(10.0, 1);
            sim.fx.push(Fx::Sound { name: "heat", vol: 0.8 });
        }
        // where he goes
        let round = self.plan.as_ref().and_then(|p| p.as_ref()).map_or(&[][..], |p| &p.round[..]);
        let (mut vx, mut vz, mut face) = (0.0, 0.0, None);
        let to = |t: (f32, f32), v: f32, stop: f32| {
            let (dx, dz) = (t.0 - gx, t.1 - gz);
            let l = dx.hypot(dz);
            if l > stop { (dx / l * v, dz / l * v, false) } else { (0.0, 0.0, true) }
        };
        match w.state {
            Aware::Alert if w.sees => {
                // up to him, and no nearer: he lays no hand on him
                (vx, vz, _) = to((px, pz), stealth::CHASE_V, 2.6);
                face = Some((px - gx).atan2(pz - gz));
            }
            Aware::Alert | Aware::Investigating => {
                let there;
                (vx, vz, there) = to(w.last, if w.state == Aware::Alert { stealth::CHASE_V * 0.8 } else { stealth::LOOK_V }, 0.8);
                if there {
                    w.look += dt;
                    face = Some(gh + 0.9 * dt);
                }
            }
            Aware::Searching => {
                // round where he last had him
                let a = (w.id as f32 * 1.7 + sim.time * 0.35).sin() * 3.0;
                (vx, vz, _) = to((w.last.0 + a.cos() * 4.0, w.last.1 + a.sin() * 4.0), stealth::LOOK_V, 0.5);
            }
            Aware::Suspicious => face = Some((w.last.0 - gx).atan2(w.last.1 - gz)),
            _ => {
                if let Some(t) = round.get(w.leg % round.len().max(1)) {
                    let there;
                    (vx, vz, there) = to((t[0], t[1]), stealth::PATROL_V, 0.6);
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
            }
        }
        {
            let h = &mut sim.humans[hi];
            let mut hm = std::mem::take(h);
            Sim::move_human(&sim.world, &mut hm, vx, vz, dt);
            if let Some(f) = face {
                hm.heading = lerp_angle(hm.heading, f, (4.0 * dt).min(1.0));
            }
            hm.panic = 0.0;
            // (walking his round and getting nowhere: something is in his way)
            let moved = (hm.x - gx).hypot(hm.z - gz);
            w.stuck = if w.state == Aware::Unaware && vx.hypot(vz) > 0.1 && moved < 0.3 * dt { w.stuck + dt } else { 0.0 };
            sim.humans[hi] = hm;
        }
        let on_to = w.state == Aware::Alert && w.sees || smelt;
        self.dog_tick(sim, &w, (gx, gz, gh), on_to, dt);
        self.watch = Some(w);
    }

    /// The dog: at the watchman's heel, on his left; on to somebody, out to within a few metres
    /// of him, barking, and no nearer. It never touches anybody.
    fn dog_tick(&mut self, sim: &mut Sim, w: &Watch, (gx, gz, gh): (f32, f32, f32), on_to: bool, dt: f32) {
        let Some(mut d) = self.dog else { return };
        let (px, pz) = (sim.player.x, sim.player.z);
        self.bark -= dt;
        let (tx, tz, top) = if on_to {
            let l = (px - d.x).hypot(pz - d.z).max(0.01);
            // (no further from the watchman than his lead would let it, were it on one)
            let (ax, az) = (px - (px - d.x) / l * 3.0, pz - (pz - d.z) / l * 3.0);
            let far = (ax - gx).hypot(az - gz);
            let k = (14.0 / far.max(0.01)).min(1.0);
            (gx + (ax - gx) * k, gz + (az - gz) * k, 6.5)
        } else {
            (gx + gh.cos() * 0.6 - gh.sin() * 0.3, gz - gh.sin() * 0.6 - gh.cos() * 0.3, 3.2)
        };
        let (dx, dz) = (tx - d.x, tz - d.z);
        let l = dx.hypot(dz);
        let v = if l < 0.25 { 0.0 } else { (l * 2.5).min(top) };
        let (ox, oz) = (d.x, d.z);
        if v > 0.0 {
            d.x += dx / l * v * dt;
            d.z += dz / l * v * dt;
            sim.world.collide_circle(&mut d.x, &mut d.z, 0.3);
        }
        d.speed = (d.x - ox).hypot(d.z - oz) / dt.max(1e-4);
        d.h = if d.speed > 0.3 { lerp_angle(d.h, (d.x - ox).atan2(d.z - oz), (8.0 * dt).min(1.0)) } else if on_to { lerp_angle(d.h, (px - d.x).atan2(pz - d.z), (6.0 * dt).min(1.0)) } else { lerp_angle(d.h, gh, (4.0 * dt).min(1.0)) };
        d.stride += d.speed * dt / if d.speed > 4.0 { crate::animals::DOG_STRIDE } else { 1.3 };
        d.held = !on_to;
        if on_to && self.bark <= 0.0 {
            self.bark = 0.8;
            let far = (d.x - px).hypot(d.z - pz);
            sim.fx.push(Fx::Sound { name: "bark", vol: (1.0 - far / 60.0).clamp(0.15, 1.0) });
        }
        let _ = w;
        self.dog = Some(d);
    }

    /// The harness's `site ...` (harness/docs/site.md).
    fn run(&mut self, sim: &mut Sim, args: &[&str]) {
        if self.loot.run(sim, args) {
            return;
        }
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
                    None => crate::js::error("site at: gate | hut | compound | office | sales | workman [k] | rec | loot [k] | pallet [k] | yard"),
                }
            }
            // `site fill`: the people put on and taken off by the hour now, in sight or not
            ["fill"] => self.now = true,
            // `site watch [dist]`: the watchman `dist` metres (12) in front of him, facing him
            // (put on if he is not about, whatever the hour: he goes again with the next turn
            // of the people if it is not his)
            ["watch", ..] => {
                let (px, pz, ph) = (sim.player.x, sim.player.z, sim.player.heading);
                let d = n(1, 12.0);
                let (x, z, h) = (px + ph.sin() * d, pz + ph.cos() * d, ph + std::f32::consts::PI);
                match self.watch.as_ref().and_then(|w| sim.humans.iter().position(|q| q.id == w.id)) {
                    Some(i) => {
                        let q = &mut sim.humans[i];
                        (q.x, q.z, q.heading) = (x, z, h);
                        q.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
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
        let (px, pz) = (sim.player.x, sim.player.z);
        let plan = self.plan.as_ref().and_then(|p| p.as_ref());
        let w = self.watch.as_ref();
        let wd = w.and_then(|w| sim.humans.iter().find(|h| h.id == w.id)).map_or(-1.0, |h| (h.x - px).hypot(h.z - pz));
        format!(
            ",\"site_open\":{},\"site_selling\":{},\"site_duty\":{},\"site_on\":{},\"site_workmen\":{},\"site_negotiator\":{},\"site_watch\":\"{}\",\"site_watch_d\":{:.1},\"site_sus\":{:.2},\"site_sees\":{},\"site_light\":{:.2},\"site_calls\":{},\"site_dog\":{}{}",
            self.open,
            self.selling,
            self.duty,
            self.on_site,
            plan.map_or(0, |p| p.hands.iter().filter(|h| h.id.is_some()).count()),
            plan.is_some_and(|p| p.sales.as_ref().is_some_and(|h| h.id.is_some())),
            w.map_or("", |w| w.state.name()),
            wd,
            w.map_or(0.0, |w| w.sus),
            w.is_some_and(|w| w.sees),
            self.light,
            self.calls,
            self.dog.is_some(),
            self.loot.fields(sim),
        )
    }
}

/// The ground at one of the site's spots is made.
fn made_at(sim: &Sim, s: &SiteSpot) -> bool {
    made(sim, s.x, s.z)
}

/// The snapshot fields the site's people add.
pub(crate) const SNAPSHOT_KEYS: &[&str] = &[
    "site_open", "site_selling", "site_duty", "site_on", "site_workmen", "site_negotiator", "site_watch", "site_watch_d", "site_sus", "site_sees", "site_light", "site_calls", "site_dog",
    // (the loot's: `loot::SNAPSHOT_KEYS`)
    "loot_carried", "loot_near", "loot_left", "loot_aboard", "loot_nicked", "loot_weighed", "loot_paid",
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
    /// F by one of the site's things, with one in his arms, or at a pallet, is the loot's.
    fn input(&mut self, cx: &mut Cx, inp: &mut crate::sim::Input) {
        if inp.use_pressed && self.loot.press(cx.sim, self.open) {
            inp.use_pressed = false;
        }
    }
    /// The watchman's dog and what he carries, for the renderer.
    fn pose(&mut self, render: &mut crate::render::Render) {
        render.site_dog = self.dog;
        render.carry_kind = self.loot.carried();
    }
}

#[cfg(test)]
mod tests;
