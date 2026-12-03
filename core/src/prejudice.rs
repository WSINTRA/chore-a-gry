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
use crate::sim::{Ai, Driver, Fx, HKind, Kept, Look, Phase, Prompt, Sim, Step};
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
    pub(crate) cop: u32,
    /// The panda car that pulled up, and its driver's instructions while it waits.
    car: Option<(u32, Option<Ai>)>,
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
    keeper: u32,
    shop_said: bool,
    pub(crate) served: u32,
    pub(crate) refused: u32,
    bias_cd: f32,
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
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| s.update_prejudice(dt))];
/// PREJUDICE's prompt (`app::systems::PROMPTS`): a shop door.
pub(crate) const PROMPTS: &[Prompt] = &[|s| s.shop_prompt()];
/// What a save keeps of it (`app::systems::KEPT`): the ordinary people he has hurt.
pub(crate) const KEPT: Kept = Kept { key: "pm", save: |s| Some(s.prej.mayhem.to_string()), load: |s, v| s.prej.mayhem = v.parse().unwrap_or(0) };

impl Sim {
    /// PREJUDICE HOOK (`crime`): the same act draws more heat for him. Now and then the HUD
    /// says so.
    pub(crate) fn prej_heat(&mut self, pts: f32) -> f32 {
        if pts <= 0.0 {
            return pts;
        }
        if self.prej.bias_cd <= 0.0 {
            self.prej.bias_cd = 120.0;
            self.show(Fx::Toast("KNOWN TO THE POLICE: FOR YOU IT ALL COUNTS HALF AS MUCH AGAIN".into()));
        }
        pts * BIAS
    }

    /// His standing at a shop: where it began, what honest work and the estate's regard have
    /// added, what hurting people has taken away.
    pub(crate) fn shop_standing(&self, k: usize) -> i32 {
        shops()[k].base + (self.jobs.done as i32 / 2).min(3) + self.prej.estate.clamp(-3, 3) + (self.prej.fair_wins as i32).min(1) - self.prej.mayhem as i32 * 2
    }

    /// "refuse", "watch" or "serve".
    pub(crate) fn shop_mode(&self, k: usize) -> &'static str {
        match self.shop_standing(k) {
            s if s < 0 => "refuse",
            s if s < 3 => "watch",
            _ => "serve",
        }
    }

    /// PREJUDICE HOOK (`step`): the constable, the shopkeeper.
    pub(crate) fn update_prejudice(&mut self, dt: f32) {
        self.prej.bias_cd -= dt;
        self.prej.use_cd -= dt;
        if !self.prej.started {
            // (not in the first two minutes of a game)
            self.prej.started = true;
            self.prej.search_cd = self.prej.search_cd.max(120.0);
        }
        self.prej.search_cd -= dt;
        self.update_search(dt);
        self.update_shop(dt);
    }

    fn free_for_search(&self) -> bool {
        self.player.car.is_none() && self.player.rag.is_none() && !self.player.dead && self.player.board.is_none() && self.heat.level == 0 && !self.prej.hold && self.boxing.bout.is_none() && self.boxing.street_t <= 0.0 && self.gang.threat < 1.0
    }

    /// Begins a stop-and-search: the constable gets out of a panda car that has pulled up
    /// (`car`), or is simply there (the harness).
    pub(crate) fn search_begin(&mut self, car: Option<usize>) {
        let (px, pz) = (self.player.x, self.player.z);
        let (x, z, held) = match car {
            Some(i) => {
                let c = &mut self.cars[i];
                let ai = c.ai.take();
                c.throttle = 0.0;
                c.hb = true;
                let (h, x, z, id) = (c.h, c.x, c.z, c.id);
                (x + h.cos() * 1.9, z - h.sin() * 1.9, Some((id, ai)))
            }
            None => {
                let h = self.player.heading;
                (px + h.sin() * 8.0, pz + h.cos() * 8.0, None)
            }
        };
        let i = self.spawn_human(HKind::Cop, x, z);
        let h = &mut self.humans[i];
        h.actor = true;
        h.look = Look::Bobby(0);
        h.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        let cop = h.id;
        self.prej.search = Some(Search { stage: SearchStage::Approach, t: 0.0, cop, car: held, at: (px, pz) });
        self.show(Fx::Toast("STOP AND SEARCH. STAND FOR IT, OR WALK ON AND SEE".into()));
        self.show(Fx::Sound { name: "heat", vol: 0.4 });
    }

    fn search_end(&mut self, walk_back: bool) {
        let Some(s) = self.prej.search.as_mut() else { return };
        if walk_back {
            s.stage = SearchStage::Leave;
            s.t = 0.0;
            return;
        }
        let s = self.prej.search.take().unwrap();
        if let Some((id, ai)) = s.car {
            if let Some(c) = self.cars.iter_mut().find(|c| c.id == id && c.driver == Driver::Ai) {
                c.ai = ai;
                c.hb = false;
            }
        }
        if let Some(h) = self.humans.iter_mut().find(|h| h.id == s.cop) {
            if self.heat.level > 0 {
                // he walked off: the constable is the law after him now
                h.actor = false;
                h.gesture = 0;
            } else {
                h.remove = true;
            }
        }
        self.prej.search_cd = 200.0 + (self.prej.searches % 3) as f32 * 60.0;
    }

    fn update_search(&mut self, dt: f32) {
        if self.prej.search.is_none() {
            // the next panda car going by with a clear sight of him, once the last stop is a while
            // behind him (no dice: it is not chance, it is him)
            if self.prej.search_cd <= 0.0 && self.free_for_search() {
                let (px, pz) = (self.player.x, self.player.z);
                let car = (0..self.cars.len()).find(|i| {
                    let c = &self.cars[*i];
                    c.kind == crate::sim::CarKind::Police && c.driver == Driver::Ai && !c.wreck && c.ai.as_ref().is_some_and(|a| !a.chase) && (c.x - px).hypot(c.z - pz) < 32.0 && !self.world.los_blocked(c.x, c.z, px, pz)
                });
                if let Some(i) = car {
                    self.search_begin(Some(i));
                }
            }
            return;
        }
        let (px, pz) = (self.player.x, self.player.z);
        let (stage, cop, at) = {
            let s = self.prej.search.as_mut().unwrap();
            s.t += dt;
            (s.stage, s.cop, s.at)
        };
        let Some(ci) = self.humans.iter().position(|h| h.id == cop) else {
            self.prej.search = None;
            return;
        };
        let (cx, cz) = (self.humans[ci].x, self.humans[ci].z);
        let d = (px - cx).hypot(pz - cz).max(0.01);
        let down = self.humans[ci].rag.is_some() || self.humans[ci].dead;
        let gone = (px - at.0).hypot(pz - at.1) > 14.0 || self.player.car.is_some();
        let walk = |s: &mut Sim, tx: f32, tz: f32, sp: f32| {
            let h = &mut s.humans[ci];
            let (dx, dz) = (tx - h.x, tz - h.z);
            let l = dx.hypot(dz).max(0.01);
            let mut hm = std::mem::take(h);
            Sim::move_human(&s.world, &mut hm, dx / l * sp, dz / l * sp, dt);
            s.humans[ci] = hm;
        };
        if stage != SearchStage::Leave && (gone || down || self.heat.level > 0) {
            if self.heat.level == 0 {
                self.show(Fx::Toast("FAILING TO STOP. THAT'S AN OFFENCE NOW".into()));
                self.crime(8.0, 1);
            }
            self.search_end(false);
            return;
        }
        match stage {
            SearchStage::Approach => {
                if d > 1.7 {
                    walk(self, px, pz, 2.4);
                } else {
                    let s = self.prej.search.as_mut().unwrap();
                    s.stage = SearchStage::Search;
                    s.t = 0.0;
                }
                self.humans[ci].gesture = 0;
            }
            SearchStage::Search => {
                let h = &mut self.humans[ci];
                h.speed = 0.0;
                h.heading = lerp_angle(h.heading, (px - cx).atan2(pz - cz), (8.0 * dt).min(1.0));
                h.gesture = 8;
                if d > 2.8 {
                    // stepped away from it: he has to come after him
                    let s = self.prej.search.as_mut().unwrap();
                    s.stage = SearchStage::Approach;
                    return;
                }
                if self.prej.search.as_ref().unwrap().t > 6.0 {
                    self.prej.searches += 1;
                    self.prej.clock += 1.0 / 3.0;
                    if self.boxing.has_gun {
                        let fine = self.player.cash.clamp(0, 50);
                        self.player.cash -= fine;
                        self.boxing.has_gun = false;
                        self.boxing.fists = true;
                        self.prej.found += 1;
                        self.show(Fx::Toast(format!("THEY FOUND THE GUN. IT'S GONE, AND \u{a3}{} WITH IT", fine)));
                        self.show(Fx::Sound { name: "fail", vol: 0.6 });
                    } else if self.prej.searches > 1 {
                        self.show(Fx::Toast(format!("NOTHING ON YOU. NO SORRY. STOPPED {} TIMES NOW: NOBODY ELSE ON THE STREET HAS BEEN", self.prej.searches)));
                    } else {
                        self.show(Fx::Toast("NOTHING ON YOU. NO SORRY, NO REASON GIVEN. TWENTY MINUTES GONE".into()));
                    }
                    self.search_end(true);
                }
            }
            SearchStage::Leave => {
                self.humans[ci].gesture = 0;
                let back = self.prej.search.as_ref().and_then(|s| s.car.as_ref()).and_then(|c| self.cars.iter().find(|q| q.id == c.0)).map(|c| (c.x + c.h.cos() * 1.9, c.z - c.h.sin() * 1.9));
                let (tx, tz) = back.unwrap_or((cx + (cx - px) / d * 20.0, cz + (cz - pz) / d * 20.0));
                let t = self.prej.search.as_ref().unwrap().t;
                if (tx - cx).hypot(tz - cz) < 1.2 || t > 9.0 {
                    self.search_end(false);
                } else {
                    walk(self, tx, tz, 2.2);
                }
            }
        }
    }

    fn update_shop(&mut self, dt: f32) {
        let (px, pz) = (self.player.x, self.player.z);
        let on_foot = self.player.car.is_none() && !self.player.dead;
        let near = shops().iter().position(|s| (s.x - px).hypot(s.z - pz) < 11.0).filter(|_| on_foot && !self.prej.hold);
        if near != self.prej.shop {
            // whoever was at the last door goes back in
            let id = self.prej.keeper;
            if let Some(h) = self.humans.iter_mut().find(|h| h.id == id && id != 0) {
                h.remove = true;
            }
            self.prej.keeper = 0;
            self.prej.shop = near;
            self.prej.shop_said = false;
            if let Some(k) = near {
                let s = &shops()[k];
                if self.world.cells.contains_key(&cell_of(s.x, s.z)) {
                    let i = self.spawn_human(HKind::Ped, s.x, s.z);
                    let h = &mut self.humans[i];
                    h.actor = true;
                    h.look = Look::town(6, k as u32 % 4);
                    h.heading = s.face;
                    h.y = footing::at(s.x, s.z, Asker::Walker, Hint::NONE).y;
                    self.prej.keeper = h.id;
                } else {
                    self.prej.shop = None;
                }
            }
        }
        let Some(k) = self.prej.shop else { return };
        let s = &shops()[k];
        let mode = self.shop_mode(k);
        let id = self.prej.keeper;
        let Some(hi) = self.humans.iter().position(|h| h.id == id) else {
            self.prej.shop = None;
            return;
        };
        if self.humans[hi].rag.is_some() || self.boxing.fighter(self.humans[hi].id).is_some() {
            return;
        }
        let door_d = (px - s.x).hypot(pz - s.z);
        // the keeper stands in the door and watches him (arms folded) for as long as he is by the shop
        let (tx, tz) = (s.x, s.z);
        let mut hm = std::mem::take(&mut self.humans[hi]);
        let (dx, dz) = (tx - hm.x, tz - hm.z);
        let d = dx.hypot(dz);
        if d > 0.35 {
            Sim::move_human(&self.world, &mut hm, dx / d * 1.6, dz / d * 1.6, dt);
            hm.gesture = 0;
        } else {
            hm.speed = 0.0;
            hm.heading = lerp_angle(hm.heading, (px - hm.x).atan2(pz - hm.z), (5.0 * dt).min(1.0));
            // arms folded at him, unless he is somebody here
            hm.gesture = if mode == "serve" { 0 } else { 2 };
        }
        self.humans[hi] = hm;
        if !self.prej.shop_said && door_d < 9.0 {
            self.prej.shop_said = true;
            match mode {
                "watch" => self.show(Fx::Toast("THE SHOPKEEPER COMES OUT TO WATCH YOUR HANDS".into())),
                "refuse" => self.show(Fx::Toast("SOMEBODY STANDS IN THE SHOP DOOR WITH THEIR ARMS FOLDED".into())),
                _ => {}
            }
        }
    }

    /// PREJUDICE HOOK (`step`): the prompt at a shop door.
    pub(crate) fn shop_prompt(&self) -> Option<&'static str> {
        let k = self.prej.shop?;
        let s = &shops()[k];
        ((self.player.x - s.x).hypot(self.player.z - s.z) < 3.4 && self.player.car.is_none()).then_some("Buy a pasty and a tea")
    }

    /// PREJUDICE HOOK (`update_player`): F at a shop door. He is served, or not.
    pub(crate) fn shop_use(&mut self) -> bool {
        if self.shop_prompt().is_none() || self.prej.use_cd > 0.0 {
            return false;
        }
        let k = self.prej.shop.unwrap();
        self.prej.use_cd = 1.5;
        match self.shop_mode(k) {
            "refuse" => {
                self.prej.refused += 1;
                self.show(Fx::Toast("\"NOT IN HERE.\" THE LAD BEFORE YOU WAS SERVED. YOU ARE NOT".into()));
                self.show(Fx::Sound { name: "fail", vol: 0.4 });
            }
            mode => {
                if self.player.cash < 2 {
                    self.show(Fx::Toast("TWO POUND, AND YOU HAVEN'T GOT IT".into()));
                    return true;
                }
                self.player.cash -= 2;
                self.player.hp = 100.0;
                self.boxing.me.daze = 0.0;
                self.boxing.me.stamina = 1.0;
                self.prej.served += 1;
                self.show(Fx::Toast(if mode == "watch" { "SERVED, AND WATCHED ALL THE WAY TO THE DOOR. -\u{a3}2".into() } else { "\"THE USUAL?\" SERVED LIKE ANYBODY. -\u{a3}2".to_string() }));
                self.show(Fx::Sound { name: "pickup", vol: 0.8 });
            }
        }
        true
    }

    /// What the page shows (its `fight` panel, `hw.panel`): the search and how far through it is, the heat bias.
    pub fn prej_json(&self) -> String {
        let mut o = String::new();
        if let Some(s) = self.prej.search.as_ref() {
            let (text, k) = match s.stage {
                SearchStage::Approach => ("STOP AND SEARCH: THE CONSTABLE WANTS YOU", 0.0),
                SearchStage::Search => ("STOP AND SEARCH: STAND STILL", (s.t / 6.0).min(1.0)),
                SearchStage::Leave => ("", 0.0),
            };
            if !text.is_empty() {
                let _ = write!(o, ",\"search\":[\"{}\",{:.2}]", text, k);
            }
        }
        if self.heat.level > 0 {
            let _ = write!(o, ",\"bias\":{:.1}", BIAS);
        }
        o
    }

    pub fn prej_snapshot(&self) -> String {
        let p = &self.prej;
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
            self.heat.points,
            BIAS,
            p.shop.map_or("", |k| shops()[k].name.as_str()).replace('"', "'"),
            p.shop.map_or("", |k| self.shop_mode(k)),
            p.shop.map_or(0, |k| self.shop_standing(k)),
            p.served,
            p.refused,
            p.mayhem,
            HEADLINES[p.headline()],
            self.boxing.has_gun,
        )
    }

    /// Harness: `prej search`, `prej shop <name>`, `prej board [n]`, `prej mayhem <n>`,
    /// `prej estate <n>`, `prej flag released|fought|fair 0|1`.
    pub fn prej_command(&mut self, args: &[&str]) {
        let a = |i: usize| args.get(i).copied().unwrap_or("");
        let stand = |s: &mut Sim, x: f32, z: f32, h: f32| {
            if let Some(i) = s.player_car() {
                s.cars[i].driver = Driver::None;
                s.cars[i].hb = true;
            }
            let p = &mut s.player;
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
                if self.prej.search.is_none() {
                    self.search_begin(None);
                }
            }
            "shop" => {
                let want = args[1..].join(" ").to_lowercase();
                if let Some(s) = shops().iter().find(|s| s.name.to_lowercase().contains(&want)) {
                    // a few steps out from the door, facing it
                    let (x, z) = (s.x + s.face.sin() * 6.0, s.z + s.face.cos() * 6.0);
                    stand(self, x, z, s.face + std::f32::consts::PI);
                }
            }
            "board" => {
                let (px, pz) = (self.player.x, self.player.z);
                let k = a(1).parse::<usize>().ok().filter(|k| *k < billboards().len()).or_else(|| (0..billboards().len()).min_by(|a, b| (billboards()[*a].0 - px).hypot(billboards()[*a].1 - pz).total_cmp(&(billboards()[*b].0 - px).hypot(billboards()[*b].1 - pz))));
                if let Some(k) = k {
                    let b = billboards()[k];
                    stand(self, b.0 + b.2.sin() * 6.5, b.1 + b.2.cos() * 6.5, b.2 + std::f32::consts::PI);
                }
            }
            "mayhem" => self.prej.mayhem = a(1).parse().unwrap_or(0),
            "estate" => self.prej.estate = a(1).parse().unwrap_or(0),
            "flag" => {
                let on = a(2) != "0";
                match a(1) {
                    "released" => self.prej.released = on,
                    "fought" => self.prej.fought = on,
                    "fair" => self.prej.fair_won = on,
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
        cx.sim.prej_command(args);
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &Sim, _story: &dyn crate::feature::StoryView) -> String {
        sim.prej_snapshot()
    }

    fn hud(&mut self, cx: &mut crate::feature::Cx, page: &mut crate::feature::Page) {
        let s = &*cx.sim;
        page.panel("fight").fields(&s.prej_json()).str("gazette", HEADLINES[s.prej.headline()]);
    }

    /// What the story says has happened, for the Gazette and the shopkeepers; a scene that has
    /// the player is left alone by the constable; the hours a search has cost him.
    fn after_story(&mut self, cx: &mut crate::feature::Cx) {
        let st = cx.story();
        let (released, fought, fair_won, estate, hold) = (st.done("01-out"), st.flag("crossing.fought"), st.flag("fair.won"), st.standing("estate"), st.active());
        let p = &mut cx.sim.prej;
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
        s.humans.clear();
        s.cars.clear();
        s.player.x = -30.0;
        s.player.z = -45.0;
        s.player.y = ground_y(-30.0, -45.0);
        // (one step, so that the new patch's bonus is paid before anything is counted)
        s.step(&Input::default(), 1.0 / 60.0);
        s.humans.clear();
        s.cars.clear();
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
        s.boxing.has_gun = true;
        s.player.cash = 80;
        s.search_begin(None);
        let mut searched = false;
        for _ in 0..(20 * 60) {
            s.step(&Input::default(), 1.0 / 60.0);
            s.humans.retain(|h| h.actor);
            searched |= s.prej.search.as_ref().is_some_and(|q| q.stage == SearchStage::Search);
        }
        assert!(searched, "the constable got to him and searched him");
        assert_eq!(s.prej.searches, 1);
        assert!(s.prej.clock > 0.3, "it cost him time: {} h", s.prej.clock);
        assert!(!s.boxing.has_gun && s.boxing.fists && s.prej.found == 1, "the gun was found and taken");
        assert_eq!(s.player.cash, 30);
        assert_eq!(s.heat.level, 0, "standing for it is no crime");
        assert!(s.prej.search.is_none() && s.prej.search_cd > 60.0, "and it is over, for a while");
        // the next time he walks away from it
        s.search_begin(None);
        let mut inp = Input::default();
        inp.fwd = -1.0;
        inp.sprint = true;
        for _ in 0..(6 * 60) {
            s.step(&inp, 1.0 / 60.0);
        }
        assert!(s.heat.level >= 1, "failing to stop brings the police");
        assert_eq!(s.prej.searches, 1);
    }

    #[test]
    fn a_shopkeeper_refuses_watches_or_serves_by_his_standing() {
        let mut s = sim();
        let k = shops().iter().position(|q| q.name.contains("Whinney")).expect("his own estate's shops");
        let far = shops().iter().position(|q| q.base < 0).expect("a shop that does not know him");
        assert_eq!(s.shop_mode(k), "watch", "at home he is served and watched");
        assert_eq!(s.shop_mode(far), "refuse", "on Mallone's estate he is not served");
        s.jobs.done = 6;
        s.prej.estate = 1;
        assert_eq!(s.shop_mode(k), "serve", "honest work and the estate's regard: served like anybody");
        s.prej.mayhem = 2;
        assert_eq!(s.shop_mode(k), "watch", "hurting people shuts doors again");
        s.prej.mayhem = 0;
        s.jobs.done = 0;
        s.prej.estate = 0;
        // at the door: somebody comes out, and F buys
        let sh = &shops()[k];
        s.player.x = sh.x + sh.face.sin() * 2.0;
        s.player.z = sh.z + sh.face.cos() * 2.0;
        s.world.ensure(s.player.x, s.player.z, 10_000);
        s.absorb_fresh_cells();
        s.player.cash = 10;
        s.player.hp = 60.0;
        for _ in 0..30 {
            s.step(&Input::default(), 1.0 / 60.0);
        }
        assert_eq!(s.prej.shop, Some(k));
        assert!(s.humans.iter().any(|h| h.actor), "the shopkeeper is at the door");
        let mut inp = Input::default();
        inp.use_pressed = true;
        s.step(&inp, 1.0 / 60.0);
        assert_eq!((s.prej.served, s.player.cash, s.player.hp), (1, 8, 100.0));
        assert!(s.player.car.is_none(), "F at the door buys; it does not go looking for a car");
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
