//! Prejudice as mechanics, a first version (docs/STORY.md, section 6 item 5), built on what the
//! game already has:
//!
//! - **Stop and search**: a passing panda car pulls up, a constable gets out and wants a word.
//!   Standing still for it costs time (the clock moves on) and finds a gun if he has one;
//!   walking off is "failing to stop". It happens to him and to nobody else on the street.
//! - **The shopkeeper**: at each shop somebody comes to the door when he does. By his standing
//!   there he is refused, or served and watched to the door, or served like anybody.
//! - **Heat**: whatever he does counts half as much again with the police as the same thing
//!   would for anyone else.
//! - **The Gazette**: billboards whose headline follows what has happened in the story, and
//!   gets it wrong.
//!
//! Everything here says what it is doing in plain words on the HUD, so that the player reads
//! it as injustice and not as bad luck; no slur is ever used in those words. The Gazette's
//! headlines are the town's voice, in the world, not the game's. Hooks are marked
//! `PREJUDICE HOOK`.
use crate::footing::{self, Asker, Hint};
use crate::sim::{Ai, Car, Driver, Event, Fx, HKind, Human, Kept, Known, Look, Mine, Phase, Prompt, Sim, Step, Use};
use crate::math::lerp_angle;
use std::fmt::Write as _;
use crate::grid::cell_of;

/// How much more the same act counts for him.
pub(crate) const BIAS: f32 = 1.5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SearchStage {
    /// The constable is walking over.
    Approach,
    /// Hands on him.
    Search,
    /// Done with him: back to the car.
    Leave,
}

pub struct Search {
    pub(crate) stage: SearchStage,
    pub(crate) t: f32,
    pub(crate) cop: Mine<Human>,
    /// The panda car that pulled up, and its driver's instructions while it waits.
    car: Option<(Mine<Car>, Option<Ai>)>,
    /// Where he was when he was hailed.
    at: (f32, f32),
}

/// Somebody who keeps a shop: (place name, where the door is, the way they look out, standing to begin with).
pub struct Shop {
    pub(crate) name: String,
    pub(crate) x: f32,
    pub(crate) z: f32,
    pub(crate) face: f32,
    pub(crate) base: i32,
}

pub fn shops() -> &'static Vec<Shop> {
    static S: std::sync::OnceLock<Vec<Shop>> = std::sync::OnceLock::new();
    S.get_or_init(|| {
        let n = crate::roads::net();
        let mut v = vec![];
        for p in n.layout.places.iter().filter(|p| p.kind == "shops" || p.kind == "supermarket") {
            let Some(sp) = crate::roads::named::find(&p.name) else { continue };
            // his own estate's shops know him; the parade on Howe Bank is Mallone's estate
            let base = if p.name.contains("Whinney") { 1 } else if p.kind == "supermarket" { 0 } else { -2 };
            let (x, z) = sp.front(1.6, 0.6);
            v.push(Shop { name: p.name.clone(), x, z, face: (-sp.fx).atan2(-sp.fz), base });
        }
        v
    })
}

/// Where the Gazette has a billboard: (x, z, the heading it faces).
pub fn billboards() -> &'static Vec<(f32, f32, f32)> {
    static B: std::sync::OnceLock<Vec<(f32, f32, f32)>> = std::sync::OnceLock::new();
    B.get_or_init(|| {
        let mut v = vec![];
        for name in ["Skelby Bus Station", "Whinney Garth Shops", "Savemore Supermarket", "Skelby Market Place", "Howe Bank Parade", "The Drovers Arms"] {
            if let Some(sp) = crate::roads::named::find(name) {
                let (x, z) = sp.front(-7.5, 0.5);
                v.push((x, z, (-sp.fx).atan2(-sp.fz)));
            }
        }
        v
    })
}

pub const HEADLINES: [&str; 5] = ["TRAVELLERS: THE MESS THEY LEAVE BEHIND", "HORSE THIEF BACK ON OUR STREETS", "TRAVELLER IN GARTH BRAWL: POLICE SEEK ONE MAN", "ILLEGAL PRIZE FIGHT AT FAIR FIELD: COUNCIL TO ACT", "GYPSY THUG TERRORISES TOWN"];

#[derive(Default)]
pub struct Prejudice {
    /// Ordinary people he has hurt: the town does not forget.
    pub(crate) mayhem: u32,
    pub(crate) fair_wins: u32,
    pub(crate) search: Option<Search>,
    /// Seconds before the next one may happen.
    pub(crate) search_cd: f32,
    pub(crate) searches: u32,
    pub(crate) found: u32,
    /// Hours for the clock to move on (the application takes them).
    pub(crate) clock: f32,
    /// A story scene has the player (a conversation, a cut scene): leave him be.
    pub(crate) hold: bool,
    /// What the story says has happened: out of prison, the fight on the Garth, the fair won;
    /// and his standing with the estate.
    pub(crate) released: bool,
    pub(crate) fought: bool,
    pub(crate) fair_won: bool,
    pub(crate) estate: i32,
    /// The shop he is at, and whoever has come to its door.
    pub(crate) shop: Option<usize>,
    keeper: Option<Mine<Human>>,
    shop_said: bool,
    pub(crate) served: u32,
    pub(crate) refused: u32,
    use_cd: f32,
    started: bool,
}

impl Prejudice {
    /// Which headline the billboards carry (an index into `HEADLINES`).
    pub fn headline(&self) -> usize {
        if self.mayhem >= 3 {
            4
        } else if self.fair_won {
            3
        } else if self.fought {
            2
        } else if self.released {
            1
        } else {
            0
        }
    }
}

/// PREJUDICE's system in the step (`app::systems::STEPS`): the constable and the shopkeeper.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| with(s, |p, s| p.update_prejudice(s, dt)))];
/// PREJUDICE's prompt (`app::systems::PROMPTS`): a shop door.
pub(crate) const PROMPTS: &[Prompt] = &[|s| of(s).shop_prompt(s)];
/// PREJUDICE's use of the key (`app::systems::USES`): F at a shop door.
pub(crate) const USES: &[Use] = &[|s| with(s, |p, s| p.shop_use(s))];
/// What a save keeps of it (`app::systems::KEPT`): the ordinary people he has hurt.
pub(crate) const KEPT: Kept = Kept { key: "pm", save: |s| Some(of(s).mayhem.to_string()), load: |s, v| mine(s).mayhem = v.parse().unwrap_or(0) };

/// All this is this file's own: the simulation keeps it with the world (`sim::Parts`) and
/// has no field or method for it. To read (nothing has happened yet: an empty one).
pub(crate) fn of(s: &dyn Known) -> &Prejudice {
    static EMPTY: std::sync::OnceLock<Prejudice> = std::sync::OnceLock::new();
    s.parts().get::<Prejudice>().unwrap_or_else(|| EMPTY.get_or_init(Prejudice::default))
}

/// To write: this file's, the feature's and the tests'.
pub(crate) fn mine(s: &mut Sim) -> &mut Prejudice {
    s.parts.own()
}

/// Taken out for as long as `f` works on it beside the simulation, and put back.
fn with<R>(s: &mut Sim, f: impl FnOnce(&mut Prejudice, &mut Sim) -> R) -> R {
    let mut p = s.parts.lend::<Prejudice>();
    let r = f(&mut p, s);
    s.parts.back(p);
    r
}

/// What the simulation says that is counted here (`app::systems::HEARS`): a fair fight won
/// (his name goes round), somebody who was doing nothing to him hit (the town does not
/// forget).
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    match ev {
        Event::FairWon => mine(s).fair_wins += 1,
        Event::Mayhem => mine(s).mayhem += 1,
        _ => {}
    }
}

/// How long until the HUD says again why his crimes count for more: its own part, apart
/// from the rest, because a crime can be his own constable's doing (`update_search`, with
/// the rest taken out).
#[derive(Default)]
struct Bias {
    cd: f32,
}

/// PREJUDICE HOOK (`Sim::crime`, as `Systems::weigh`): the same act draws more heat for
/// him. Now and then the HUD says so.
pub(crate) fn weigh(s: &mut Sim, pts: f32) -> f32 {
    if pts <= 0.0 {
        return pts;
    }
    let b = s.parts.own::<Bias>();
    if b.cd <= 0.0 {
        b.cd = 120.0;
        s.show(Fx::Toast("KNOWN TO THE POLICE: FOR YOU IT ALL COUNTS HALF AS MUCH AGAIN".into()));
    }
    pts * BIAS
}

impl Prejudice {
    /// His standing at a shop: where it began, what honest work and the estate's regard have
    /// added, what hurting people has taken away.
    pub(crate) fn shop_standing(&self, sim: &Sim, k: usize) -> i32 {
        shops()[k].base + (sim.progress.done as i32 / 2).min(3) + self.estate.clamp(-3, 3) + (self.fair_wins as i32).min(1) - self.mayhem as i32 * 2
    }

    /// "refuse", "watch" or "serve".
    pub(crate) fn shop_mode(&self, sim: &Sim, k: usize) -> &'static str {
        match self.shop_standing(sim, k) {
            s if s < 0 => "refuse",
            s if s < 3 => "watch",
            _ => "serve",
        }
    }

    /// PREJUDICE HOOK (`step`): the constable, the shopkeeper.
    pub(crate) fn update_prejudice(&mut self, sim: &mut Sim, dt: f32) {
        sim.parts.own::<Bias>().cd -= dt;
        self.use_cd -= dt;
        if !self.started {
            // (not in the first two minutes of a game)
            self.started = true;
            self.search_cd = self.search_cd.max(120.0);
        }
        self.search_cd -= dt;
        self.update_search(sim, dt);
        self.update_shop(sim, dt);
    }

    fn free_for_search(&self, sim: &Sim) -> bool {
        sim.him().car.is_none() && !sim.him().down && !sim.him().dead && !sim.him().boarding && sim.heat.level == 0 && !self.hold && crate::fight::of(sim).bout.is_none() && crate::fight::of(sim).street_t <= 0.0 && crate::gang::of(sim).threat < 1.0
    }

    /// Begins a stop-and-search: the constable gets out of a panda car that has pulled up
    /// (`car`), or is simply there (the harness).
    pub(crate) fn search_begin(&mut self, sim: &mut Sim, car: Option<u32>) {
        let (px, pz) = (sim.him().x, sim.him().z);
        // (the panda car is the constable's own while he is out of it)
        let mut pulled_up = None;
        if let Some(m) = car.and_then(|id| sim.take_on::<Car>(id)) {
            if let Some(c) = sim.mine(m) {
                let ai = c.ai.take();
                c.throttle = 0.0;
                c.hb = true;
                let (h, x, z) = (c.h, c.x, c.z);
                pulled_up = Some((x + h.cos() * 1.9, z - h.sin() * 1.9, Some((m, ai))));
            }
        }
        let (x, z, held) = match pulled_up {
            Some(at) => at,
            None => {
                let h = sim.him().heading;
                (px + h.sin() * 8.0, pz + h.cos() * 8.0, None)
            }
        };
        let cop = sim.bring_person(HKind::Cop, x, z);
        if let Some(h) = sim.mine(cop) {
            h.actor = true;
            h.look = Look::Bobby(0);
            h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        }
        self.search = Some(Search { stage: SearchStage::Approach, t: 0.0, cop, car: held, at: (px, pz) });
        sim.show(Fx::Toast("STOP AND SEARCH. STAND FOR IT, OR WALK ON AND SEE".into()));
        sim.show(Fx::Sound { name: "heat", vol: 0.4 });
    }

    fn search_end(&mut self, sim: &mut Sim, walk_back: bool) {
        let Some(s) = self.search.as_mut() else { return };
        if walk_back {
            s.stage = SearchStage::Leave;
            s.t = 0.0;
            return;
        }
        let s = self.search.take().unwrap();
        if let Some((m, ai)) = s.car {
            if let Some(c) = sim.mine(m).filter(|c| c.driver == Driver::Ai) {
                c.ai = ai;
                c.hb = false;
            }
        }
        let wanted = sim.heat.level > 0;
        if let Some(h) = sim.mine(s.cop) {
            if wanted {
                // he walked off: the constable is the law after him now
                h.actor = false;
                h.gesture = 0;
            } else {
                h.remove = true;
            }
        }
        self.search_cd = 200.0 + (self.searches % 3) as f32 * 60.0;
    }

    fn update_search(&mut self, sim: &mut Sim, dt: f32) {
        if self.search.is_none() {
            // the next panda car going by with a clear sight of him, once the last stop is a while
            // behind him (no dice: it is not chance, it is him)
            if self.search_cd <= 0.0 && self.free_for_search(sim) {
                let (px, pz) = (sim.him().x, sim.him().z);
                let car = sim.cars().iter().find(|c| {
                    c.kind == crate::sim::CarKind::Police && c.driver == Driver::Ai && !c.wreck && c.ai.as_ref().is_some_and(|a| !a.chase) && (c.x - px).hypot(c.z - pz) < 32.0 && !sim.world.los_blocked(c.x, c.z, px, pz)
                });
                if let Some(id) = car.map(|c| c.id) {
                    self.search_begin(sim, Some(id));
                }
            }
            return;
        }
        let (px, pz) = (sim.him().x, sim.him().z);
        let (stage, cop, at) = {
            let s = self.search.as_mut().unwrap();
            s.t += dt;
            (s.stage, s.cop, s.at)
        };
        let Some((cx, cz, down)) = sim.person(cop.id()).map(|h| (h.x, h.z, h.rag.is_some() || h.dead)) else {
            self.search = None;
            return;
        };
        let d = (px - cx).hypot(pz - cz).max(0.01);
        let gone = (px - at.0).hypot(pz - at.1) > 14.0 || sim.him().car.is_some();
        let walk = |s: &mut Sim, tx: f32, tz: f32, sp: f32| {
            if let Some((h, town)) = s.mine_in_town(cop) {
                let (dx, dz) = (tx - h.x, tz - h.z);
                let l = dx.hypot(dz).max(0.01);
                Sim::move_human(town, h, dx / l * sp, dz / l * sp, dt);
            }
        };
        if stage != SearchStage::Leave && (gone || down || sim.heat.level > 0) {
            if sim.heat.level == 0 {
                sim.show(Fx::Toast("FAILING TO STOP. THAT'S AN OFFENCE NOW".into()));
                sim.crime(8.0, 1);
            }
            self.search_end(sim, false);
            return;
        }
        match stage {
            SearchStage::Approach => {
                if d > 1.7 {
                    walk(sim, px, pz, 2.4);
                } else {
                    let s = self.search.as_mut().unwrap();
                    s.stage = SearchStage::Search;
                    s.t = 0.0;
                }
                if let Some(h) = sim.mine(cop) {
                    h.gesture = 0;
                }
            }
            SearchStage::Search => {
                if let Some(h) = sim.mine(cop) {
                    h.speed = 0.0;
                    h.heading = lerp_angle(h.heading, (px - cx).atan2(pz - cz), (8.0 * dt).min(1.0));
                    h.gesture = 8;
                }
                if d > 2.8 {
                    // stepped away from it: he has to come after him
                    let s = self.search.as_mut().unwrap();
                    s.stage = SearchStage::Approach;
                    return;
                }
                if self.search.as_ref().unwrap().t > 6.0 {
                    self.searches += 1;
                    self.clock += 1.0 / 3.0;
                    if crate::fight::of(sim).has_gun {
                        let fine = sim.him().cash.clamp(0, 50);
                        sim.pay(-fine);
                        crate::fight::mine(sim).has_gun = false;
                        crate::fight::mine(sim).fists = true;
                        self.found += 1;
                        sim.show(Fx::Toast(format!("THEY FOUND THE GUN. IT'S GONE, AND \u{a3}{} WITH IT", fine)));
                        sim.show(Fx::Sound { name: "fail", vol: 0.6 });
                    } else if self.searches > 1 {
                        sim.show(Fx::Toast(format!("NOTHING ON YOU. NO SORRY. STOPPED {} TIMES NOW: NOBODY ELSE ON THE STREET HAS BEEN", self.searches)));
                    } else {
                        sim.show(Fx::Toast("NOTHING ON YOU. NO SORRY, NO REASON GIVEN. TWENTY MINUTES GONE".into()));
                    }
                    self.search_end(sim, true);
                }
            }
            SearchStage::Leave => {
                if let Some(h) = sim.mine(cop) {
                    h.gesture = 0;
                }
                let back = self.search.as_ref().and_then(|s| s.car.as_ref()).and_then(|c| sim.car(c.0.id())).map(|c| (c.x + c.h.cos() * 1.9, c.z - c.h.sin() * 1.9));
                let (tx, tz) = back.unwrap_or((cx + (cx - px) / d * 20.0, cz + (cz - pz) / d * 20.0));
                let t = self.search.as_ref().unwrap().t;
                if (tx - cx).hypot(tz - cz) < 1.2 || t > 9.0 {
                    self.search_end(sim, false);
                } else {
                    walk(sim, tx, tz, 2.2);
                }
            }
        }
    }

    fn update_shop(&mut self, sim: &mut Sim, dt: f32) {
        let (px, pz) = (sim.him().x, sim.him().z);
        let on_foot = sim.him().car.is_none() && !sim.him().dead;
        let near = shops().iter().position(|s| (s.x - px).hypot(s.z - pz) < 11.0).filter(|_| on_foot && !self.hold);
        if near != self.shop {
            // whoever was at the last door goes back in
            if let Some(who) = self.keeper.take() {
                sim.send_off(who);
            }
            self.shop = near;
            self.shop_said = false;
            if let Some(k) = near {
                let s = &shops()[k];
                if sim.world.cells.contains_key(&cell_of(s.x, s.z)) {
                    let who = sim.bring_person(HKind::Ped, s.x, s.z);
                    if let Some(h) = sim.mine(who) {
                        h.actor = true;
                        h.look = Look::town(6, k as u32 % 4);
                        h.heading = s.face;
                        h.y = footing::at(s.x, s.z, Asker::Walker, Hint::NONE).y;
                    }
                    self.keeper = Some(who);
                } else {
                    self.shop = None;
                }
            }
        }
        let Some(k) = self.shop else { return };
        let s = &shops()[k];
        let mode = self.shop_mode(sim, k);
        let Some((who, down)) = self.keeper.and_then(|who| Some((who, sim.person(who.id())?.rag.is_some()))) else {
            self.shop = None;
            return;
        };
        if down || crate::fight::of(sim).fighter(who.id()).is_some() {
            return;
        }
        let door_d = (px - s.x).hypot(pz - s.z);
        // the keeper stands in the door and watches him (arms folded) for as long as he is by the shop
        let (tx, tz) = (s.x, s.z);
        if let Some((hm, town)) = sim.mine_in_town(who) {
            let (dx, dz) = (tx - hm.x, tz - hm.z);
            let d = dx.hypot(dz);
            if d > 0.35 {
                Sim::move_human(town, hm, dx / d * 1.6, dz / d * 1.6, dt);
                hm.gesture = 0;
            } else {
                hm.speed = 0.0;
                hm.heading = lerp_angle(hm.heading, (px - hm.x).atan2(pz - hm.z), (5.0 * dt).min(1.0));
                // arms folded at him, unless he is somebody here
                hm.gesture = if mode == "serve" { 0 } else { 2 };
            }
        }
        if !self.shop_said && door_d < 9.0 {
            self.shop_said = true;
            match mode {
                "watch" => sim.show(Fx::Toast("THE SHOPKEEPER COMES OUT TO WATCH YOUR HANDS".into())),
                "refuse" => sim.show(Fx::Toast("SOMEBODY STANDS IN THE SHOP DOOR WITH THEIR ARMS FOLDED".into())),
                _ => {}
            }
        }
    }

    /// PREJUDICE HOOK (`step`): the prompt at a shop door.
    pub(crate) fn shop_prompt(&self, sim: &Sim) -> Option<&'static str> {
        let k = self.shop?;
        let s = &shops()[k];
        ((sim.him().x - s.x).hypot(sim.him().z - s.z) < 3.4 && sim.him().car.is_none()).then_some("Buy a pasty and a tea")
    }

    /// PREJUDICE HOOK (`update_player`): F at a shop door. He is served, or not.
    pub(crate) fn shop_use(&mut self, sim: &mut Sim) -> bool {
        if self.shop_prompt(sim).is_none() || self.use_cd > 0.0 {
            return false;
        }
        let k = self.shop.unwrap();
        self.use_cd = 1.5;
        match self.shop_mode(sim, k) {
            "refuse" => {
                self.refused += 1;
                sim.show(Fx::Toast("\"NOT IN HERE.\" THE LAD BEFORE YOU WAS SERVED. YOU ARE NOT".into()));
                sim.show(Fx::Sound { name: "fail", vol: 0.4 });
            }
            mode => {
                if sim.him().cash < 2 {
                    sim.show(Fx::Toast("TWO POUND, AND YOU HAVEN'T GOT IT".into()));
                    return true;
                }
                sim.pay(-2);
                sim.mend();
                crate::fight::mine(sim).me.daze = 0.0;
                crate::fight::mine(sim).me.stamina = 1.0;
                self.served += 1;
                sim.show(Fx::Toast(if mode == "watch" { "SERVED, AND WATCHED ALL THE WAY TO THE DOOR. -\u{a3}2".into() } else { "\"THE USUAL?\" SERVED LIKE ANYBODY. -\u{a3}2".to_string() }));
                sim.show(Fx::Sound { name: "pickup", vol: 0.8 });
            }
        }
        true
    }

    /// What the page shows (its `fight` panel, `hw.panel`): the search and how far through it is, the heat bias.
    pub fn prej_json(&self, sim: &Sim) -> String {
        let mut o = String::new();
        if let Some(s) = self.search.as_ref() {
            let (text, k) = match s.stage {
                SearchStage::Approach => ("STOP AND SEARCH: THE CONSTABLE WANTS YOU", 0.0),
                SearchStage::Search => ("STOP AND SEARCH: STAND STILL", (s.t / 6.0).min(1.0)),
                SearchStage::Leave => ("", 0.0),
            };
            if !text.is_empty() {
                let _ = write!(o, ",\"search\":[\"{}\",{:.2}]", text, k);
            }
        }
        if sim.heat.level > 0 {
            let _ = write!(o, ",\"bias\":{:.1}", BIAS);
        }
        o
    }

    pub fn prej_snapshot(&self, sim: &Sim) -> String {
        let p = self;
        let stage = p.search.as_ref().map_or("", |s| match s.stage {
            SearchStage::Approach => "approach",
            SearchStage::Search => "search",
            SearchStage::Leave => "leave",
        });
        format!(
            ",\"search\":\"{}\",\"searches\":{},\"search_found\":{},\"heat_points\":{:.1},\"heat_bias\":{:.1},\"shop\":\"{}\",\"shop_mode\":\"{}\",\"shop_standing\":{},\"shop_served\":{},\"shop_refused\":{},\"mayhem\":{},\"gazette\":\"{}\",\"has_gun\":{}",
            stage,
            p.searches,
            p.found,
            sim.heat.points,
            BIAS,
            p.shop.map_or("", |k| shops()[k].name.as_str()).replace('"', "'"),
            p.shop.map_or("", |k| self.shop_mode(sim, k)),
            p.shop.map_or(0, |k| self.shop_standing(sim, k)),
            p.served,
            p.refused,
            p.mayhem,
            HEADLINES[p.headline()],
            crate::fight::of(sim).has_gun,
        )
    }

    /// Harness: `prej search`, `prej shop <name>`, `prej board [n]`, `prej mayhem <n>`,
    /// `prej estate <n>`, `prej flag released|fought|fair 0|1`.
    pub fn prej_command(&mut self, sim: &mut Sim, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let stand = |s: &mut Sim, x: f32, z: f32, h: f32| {
            if let Some(i) = s.player_car() {
                s.rig().vehicles[i].driver = Driver::None;
                s.rig().vehicles[i].hb = true;
            }
            let p = s.rig().him;
            p.car = None;
            p.rag = None;
            p.board = None;
            p.x = x;
            p.z = z;
            p.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
            p.heading = h;
            s.cam.yaw = h + std::f32::consts::PI;
            s.world.ensure(x, z, 10_000);
            s.absorb_fresh_cells();
        };
        match a(0) {
            "search" => {
                if self.search.is_none() {
                    self.search_begin(sim, None);
                }
            }
            "shop" => {
                let want = args[1..].join(" ").to_lowercase();
                if let Some(s) = shops().iter().find(|s| s.name.to_lowercase().contains(&want)) {
                    // a few steps out from the door, facing it
                    let (x, z) = (s.x + s.face.sin() * 6.0, s.z + s.face.cos() * 6.0);
                    stand(sim, x, z, s.face + std::f32::consts::PI);
                }
            }
            "board" => {
                let (px, pz) = (sim.him().x, sim.him().z);
                let k = a(1).parse::<usize>().ok().filter(|k| *k < billboards().len()).or_else(|| (0..billboards().len()).min_by(|a, b| (billboards()[*a].0 - px).hypot(billboards()[*a].1 - pz).total_cmp(&(billboards()[*b].0 - px).hypot(billboards()[*b].1 - pz))));
                if let Some(k) = k {
                    let b = billboards()[k];
                    stand(sim, b.0 + b.2.sin() * 6.5, b.1 + b.2.cos() * 6.5, b.2 + std::f32::consts::PI);
                }
            }
            "mayhem" => self.mayhem = a(1).parse().unwrap_or(0),
            "estate" => self.estate = a(1).parse().unwrap_or(0),
            "flag" => {
                let on = a(2) != "0";
                match a(1) {
                    "released" => self.released = on,
                    "fought" => self.fought = on,
                    "fair" => self.fair_won = on,
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

/// Prejudice in the app shell (`feature::Feature`): the `prej` commands, its snapshot fields,
/// the search and the Gazette in the fight panel (its `fight` panel, `hw.panel`), and what the story tells it.
pub(crate) struct Prej;

/// The snapshot fields of `Sim::prej_snapshot` (harness/docs/prejudice.md).
const SNAPSHOT_KEYS: &[&str] = &["search", "searches", "search_found", "heat_points", "heat_bias", "shop", "shop_mode", "shop_standing", "shop_served", "shop_refused", "mayhem", "gazette", "has_gun"];

impl crate::feature::Feature for Prej {
    fn name(&self) -> &'static str {
        "prejudice"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["prej"]
    }

    fn command(&mut self, cx: &mut crate::feature::Cx, _line: &str, args: &[&str]) {
        with(cx.sim, |p, s| p.prej_command(s, args));
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        of(sim).prej_snapshot(sim)
    }

    fn hud(&mut self, cx: &mut crate::feature::Cx, page: &mut crate::feature::Page) {
        let s = &*cx.sim;
        page.panel("fight").fields(&of(s).prej_json(s)).str("gazette", HEADLINES[of(s).headline()]);
    }

    /// What the story says has happened, for the Gazette and the shopkeepers; a scene that has
    /// the player is left alone by the constable; the hours a search has cost him.
    fn after_story(&mut self, cx: &mut crate::feature::Cx) {
        let st = cx.story();
        let (released, fought, fair_won, estate, hold) = (st.done("01-out"), st.flag("crossing.fought"), st.flag("fair.won"), st.standing("estate"), st.active());
        let p = mine(cx.sim);
        p.released = released;
        p.fought = fought;
        p.fair_won = fair_won;
        p.estate = estate;
        p.hold = hold;
        if p.clock > 0.0 {
            *cx.hour = (*cx.hour + p.clock).rem_euclid(24.0);
            p.clock = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::world::ground_y;
    use super::*;
    use crate::sim::Input;

    fn sim() -> Sim {
        let mut s = Sim::new(11);
        s.rig().people.clear();
        s.rig().vehicles.clear();
        s.rig().him.x = -30.0;
        s.rig().him.z = -45.0;
        s.rig().him.y = ground_y(-30.0, -45.0);
        // (one step, so that the new patch's bonus is paid before anything is counted)
        s.step(&Input::default(), 1.0 / 60.0);
        s.rig().people.clear();
        s.rig().vehicles.clear();
        s.take_shown();
        s
    }

    #[test]
    fn the_same_act_draws_more_heat_for_him() {
        let mut s = sim();
        s.crime(10.0, 0);
        assert!((s.heat.points - 10.0 * BIAS).abs() < 0.01, "ten points of trouble count as {}", s.heat.points);
        assert!(s.shown().iter().any(|f| matches!(f, Fx::Toast(t) if t.contains("KNOWN TO THE POLICE"))), "and the HUD says why");
    }

    #[test]
    fn a_search_costs_time_and_finds_a_gun_and_walking_off_is_an_offence() {
        let mut s = sim();
        crate::fight::mine(&mut s).has_gun = true;
        s.rig().him.cash = 80;
        with(&mut s, |p, s| p.search_begin(s, None));
        let mut searched = false;
        for _ in 0..(20 * 60) {
            s.step(&Input::default(), 1.0 / 60.0);
            s.rig().people.retain(|h| h.actor);
            searched |= of(&s).search.as_ref().is_some_and(|q| q.stage == SearchStage::Search);
        }
        assert!(searched, "the constable got to him and searched him");
        assert_eq!(of(&s).searches, 1);
        assert!(of(&s).clock > 0.3, "it cost him time: {} h", of(&s).clock);
        assert!(!crate::fight::of(&s).has_gun && crate::fight::of(&s).fists && of(&s).found == 1, "the gun was found and taken");
        assert_eq!(s.him().cash, 30);
        assert_eq!(s.heat.level, 0, "standing for it is no crime");
        assert!(of(&s).search.is_none() && of(&s).search_cd > 60.0, "and it is over, for a while");
        // the next time he walks away from it
        with(&mut s, |p, s| p.search_begin(s, None));
        let mut inp = Input::default();
        inp.fwd = -1.0;
        inp.sprint = true;
        for _ in 0..(6 * 60) {
            s.step(&inp, 1.0 / 60.0);
        }
        assert!(s.heat.level >= 1, "failing to stop brings the police");
        assert_eq!(of(&s).searches, 1);
    }

    #[test]
    fn a_shopkeeper_refuses_watches_or_serves_by_his_standing() {
        let mut s = sim();
        let k = shops().iter().position(|q| q.name.contains("Whinney")).expect("his own estate's shops");
        let far = shops().iter().position(|q| q.base < 0).expect("a shop that does not know him");
        assert_eq!(of(&s).shop_mode(&s, k), "watch", "at home he is served and watched");
        assert_eq!(of(&s).shop_mode(&s, far), "refuse", "on Mallone's estate he is not served");
        s.progress.done = 6;
        mine(&mut s).estate = 1;
        assert_eq!(of(&s).shop_mode(&s, k), "serve", "honest work and the estate's regard: served like anybody");
        mine(&mut s).mayhem = 2;
        assert_eq!(of(&s).shop_mode(&s, k), "watch", "hurting people shuts doors again");
        mine(&mut s).mayhem = 0;
        s.progress.done = 0;
        mine(&mut s).estate = 0;
        // at the door: somebody comes out, and F buys
        let sh = &shops()[k];
        s.rig().him.x = sh.x + sh.face.sin() * 2.0;
        s.rig().him.z = sh.z + sh.face.cos() * 2.0;
        s.world.ensure(s.him().x, s.him().z, 10_000);
        s.absorb_fresh_cells();
        s.rig().him.cash = 10;
        s.rig().him.hp = 60.0;
        for _ in 0..30 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert_eq!(of(&s).shop, Some(k));
        assert!(s.people().iter().any(|h| h.actor), "the shopkeeper is at the door");
        let mut inp = Input::default();
        inp.use_pressed = true;
        s.step(&inp, 1.0 / 60.0);
        assert_eq!((of(&s).served, s.him().cash, s.posing().him.hp), (1, 8, 100.0));
        assert!(s.him().car.is_none(), "F at the door buys; it does not go looking for a car");
    }

    #[test]
    fn the_gazette_follows_the_story_and_gets_it_wrong() {
        let mut p = Prejudice::default();
        assert_eq!(HEADLINES[p.headline()], "TRAVELLERS: THE MESS THEY LEAVE BEHIND");
        p.released = true;
        assert!(HEADLINES[p.headline()].contains("HORSE THIEF"));
        p.fought = true;
        assert!(HEADLINES[p.headline()].contains("BRAWL"));
        p.fair_won = true;
        assert!(HEADLINES[p.headline()].contains("PRIZE FIGHT"));
        p.mayhem = 3;
        assert!(HEADLINES[p.headline()].contains("THUG"));
        assert!(billboards().len() >= 4);
        for h in HEADLINES {
            assert!(h.chars().all(|c| c == ' ' || chore_map::signfont::has(c)), "{h:?} can be lettered");
        }
        // nothing the HUD says here uses a word the story's rules ban from narration and HUD
        let src = include_str!("prejudice.rs").to_lowercase();
        for w in &crate::story::data::story().rules.ban_text {
            assert!(!src.contains(w.as_str()), "{w} is in prejudice.rs");
        }
    }
}
