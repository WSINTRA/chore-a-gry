//! The run record: what the player did with Ladjo's summer, kept for the two narrators
//! (docs/STORY.md section 2, "most folk only knew the bit in the paper"; the creative review's
//! bold idea). The Skelby Gazette writes the run up from it, slanted and often wrong, as four to
//! six front pages (`RunRecord::pages`), and before the epilogue old Abraham answers each one with
//! what really happened (`story/scenes/12-the-papers.txt`, the timeline's `gazette <n>` and
//! `answer <n>`). Where the player really did harm, the paper's page is near enough right and
//! Abraham's answer is rueful, never a whitewash; what the paper gets wrong is the reason it
//! gives (his people), and that is what he answers.
//!
//! The record is counted from what the simulation says has happened (`hear`, of `sim::Event`:
//! people hurt and killed and by what, police chases, arrests, cars wrecked, jobs and horse
//! jobs done) and copied from the story's flags (the fight on The Green, the fair, Mallone's
//! van, the viaduct). It is this file's own: the simulation keeps it with the world
//! (`sim::Parts`) and has no field or method for it; anything else reads it with `of`. It is
//! saved with the game (`KEPT`: `rr=` in `Sim::extra_save`). Satire on the paper, never on Ladjo's people: no slur is
//! in any headline (the test reads them against `story/rules.txt`).
use crate::sim::{Event, Harm, Kept, Known, Sim};
use std::collections::BTreeMap;
use std::fmt::Write as _;

/// The record of this run, to read (nothing has happened yet: an empty one).
pub(crate) fn of(s: &dyn Known) -> &RunRecord {
    static EMPTY: std::sync::OnceLock<RunRecord> = std::sync::OnceLock::new();
    s.parts().get::<RunRecord>().unwrap_or_else(|| EMPTY.get_or_init(RunRecord::default))
}

/// The record of this run, to write: this file's, the feature's commands' and the tests'.
pub(crate) fn mine(s: &mut Sim) -> &mut RunRecord {
    s.parts.own()
}

/// What the simulation says has happened that the record counts (`app::systems::HEARS`).
pub(crate) fn hear(s: &mut Sim, ev: &Event) {
    match *ev {
        Event::Harmed { id, police, how, dead } => mine(s).harm(id, police, how, dead),
        Event::Out { nicked: true } => {
            let r = mine(s);
            r.arrests += 1;
            r.dirty = true;
        }
        Event::Wrecked { cop } => {
            let r = mine(s);
            r.wrecks += 1;
            r.cop_wrecks += cop as u32;
            r.dirty = true;
        }
        Event::Wanted { from, to } => mine(s).heat(from, to),
        Event::Paid(key) => mine(s).job(key),
        Event::Matched { won } => {
            let r = mine(s);
            r.matches += 1;
            r.match_wins += won as u32;
            r.dirty = true;
        }
        Event::Booked => {
            let r = mine(s);
            r.booked += 1;
            r.dirty = true;
        }
        _ => {}
    }
}

/// The record in a save (`app::systems::KEPT`): `rr=`.
pub(crate) const KEPT: Kept = Kept { key: "rr", save: |s| Some(of(s).save()), load: |s, v| *mine(s) = RunRecord::load(v) };

/// The most front pages the Gazette prints for a run, and the fewest.
pub const MAX_PAGES: usize = 6;
pub const MIN_PAGES: usize = 4;

/// Every line Abraham may answer a page with, in page order: each is a line of 12-the-papers'
/// `gazette` dialogue (the checker holds the scene to it).
pub const ANSWER_KEYS: [&str; 20] = [
    "g-release-work", "g-release-some", "g-release-none", "g-green", "g-green-more", "g-mess", "g-letters", "g-site", "g-fair", "g-fair-again", "g-police-ran", "g-police-wrecks", "g-police-nicked", "g-harm-hurt", "g-harm-killed", "g-harm-motor",
    "g-harm-gun", "g-van", "g-viaduct", "g-viaduct-late",
];

/// One of the Gazette's front pages, and the line Abraham answers it with.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// Which template made it: `release green mess letters site fair police harm van viaduct`.
    pub kind: &'static str,
    pub headline: String,
    pub standfirst: String,
    /// The key of the line in the scene's `gazette` dialogue.
    pub answer: &'static str,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunRecord {
    /// Townspeople and police he hurt (and who lived), by `Harm`.
    pub hurt: [u32; 4],
    /// Those he killed, by `Harm`.
    pub killed: [u32; 4],
    /// Of all those, how many were police.
    pub police: u32,
    /// Times the police came after him (his heat rose from nothing).
    pub chases: u32,
    /// The most heat he ever had (0-5).
    pub top_heat: u8,
    /// Times he was nicked.
    pub arrests: u32,
    /// Cars he wrecked (blew up), and how many of them police cars.
    pub wrecks: u32,
    pub cop_wrecks: u32,
    /// Honest jobs done off the boards, and those of them for horses (hay, the gry, the fair).
    pub jobs: u32,
    pub horses: u32,
    /// Times he was stopped and searched (the prejudice the paper never reports).
    pub searches: u32,
    /// Trotting matches decided, and how many of them he won; times he was booked for one
    /// ("furious driving"). Counted, and no Gazette page made of them without the author.
    pub matches: u32,
    pub match_wins: u32,
    pub booked: u32,
    /// The story's part: the fight on The Green (05), the fair won (06) after losing so many fair
    /// fights, Mallone's van taken (10), Mallone beaten on the viaduct and left there (11).
    pub green: bool,
    pub fair: bool,
    pub fair_lost: u32,
    pub van: bool,
    pub viaduct: bool,
    /// (not saved) who has been hurt already, so that a man hit twice is one man, and how.
    seen: BTreeMap<u32, u8>,
    /// Something changed that wants saving.
    pub(crate) dirty: bool,
}

/// A count as the paper prints it: in words up to twelve.
fn count(n: u32) -> String {
    const W: [&str; 13] = ["NO", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE", "TEN", "ELEVEN", "TWELVE"];
    W.get(n as usize).map_or_else(|| n.to_string(), |w| w.to_string())
}

/// The first letter in capitals: the start of a sentence.
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// A count of things in a sentence ("two cars", "one car", "13 cars").
fn plural(n: u32, one: &str, many: &str) -> String {
    format!("{} {}", count(n).to_lowercase(), if n == 1 { one } else { many })
}

impl RunRecord {
    pub fn hurt_total(&self) -> u32 {
        self.hurt.iter().sum()
    }
    pub fn killed_total(&self) -> u32 {
        self.killed.iter().sum()
    }

    /// RECORD HOOK: somebody (not one of the story's fighters in a fair or a street fight he did
    /// not start) hurt by him, `dead` if it killed them. Each person counts once: hurt, or killed.
    pub(crate) fn harm(&mut self, id: u32, police: bool, how: Harm, dead: bool) {
        const DEAD: u8 = 255;
        let before = self.seen.get(&id).copied();
        if before == Some(DEAD) {
            return;
        }
        if dead {
            if let Some(c) = before {
                self.hurt[c as usize] = self.hurt[c as usize].saturating_sub(1);
            }
            self.killed[how as usize] += 1;
            self.seen.insert(id, DEAD);
        } else if before.is_none() {
            self.hurt[how as usize] += 1;
            self.seen.insert(id, how as u8);
        } else {
            return;
        }
        if police && before.is_none() {
            self.police += 1;
        }
        self.dirty = true;
    }

    /// RECORD HOOK: the police are after him from nothing, to `level`; or the heat rose.
    pub(crate) fn heat(&mut self, from: u8, level: u8) {
        if from == 0 && level > 0 {
            self.chases += 1;
            self.dirty = true;
        }
        self.top_heat = self.top_heat.max(level);
    }

    /// RECORD HOOK: a job off the boards done and paid.
    pub(crate) fn job(&mut self, key: &str) {
        if key == "story" {
            return;
        }
        self.jobs += 1;
        if matches!(key, "hay" | "gry" | "fair") {
            self.horses += 1;
        }
        self.dirty = true;
    }

    /// The killing he did most of, by what (motor, then gun, blast, fists on a tie).
    fn worst(&self, by: &[u32; 4]) -> Harm {
        let order = [Harm::Motor, Harm::Gun, Harm::Blast, Harm::Fists];
        let mut best = Harm::Motor;
        let mut n = 0;
        for h in order {
            if by[h as usize] > n {
                n = by[h as usize];
                best = h;
            }
        }
        best
    }

    /// The Gazette's front pages for this run, in the order the summer had them: four to six.
    pub fn pages(&self) -> Vec<Page> {
        let mut v: Vec<Page> = vec![];
        let page = |kind, h: &str, s: String, answer| Page { kind, headline: h.to_string(), standfirst: s, answer };

        // his release: the paper's first word on him, and the work it never reported
        v.push(page(
            "release",
            "HORSE THIEF BACK ON OUR STREETS",
            if self.searches >= 2 { "Police 'keeping a close eye' as Whinney Garth convict walks free" } else { "Neighbours lock up their sheds as Whinney Garth convict walks free" }.to_string(),
            match self.jobs {
                0 => "g-release-none",
                1..=2 => "g-release-some",
                _ => "g-release-work",
            },
        ));
        if self.green {
            v.push(page("green", "TRAVELLER FEUD TERROR", "Rival clans 'settle scores' with bare fists on Whinney Garth green".into(), if self.hurt[Harm::Fists as usize] + self.killed[Harm::Fists as usize] > 0 { "g-green-more" } else { "g-green" }));
        }
        if self.fair {
            v.push(page("fair", "ILLEGAL PRIZE FIGHT AT FAIR FIELD", "Bare-knuckle brawl over 'stolen' mare: council to act".into(), if self.fair_lost > 0 { "g-fair-again" } else { "g-fair" }));
        }
        // trouble with the police, and the harm he did: the paper is near enough right
        let police = self.chases > 0 || self.wrecks > 0 || self.arrests > 0;
        let harmed = self.hurt_total() + self.killed_total() > 0;
        let story_pages = [self.van, self.viaduct].iter().filter(|b| **b).count();
        // (no more than six: with both, the chases go into the harm page's standfirst)
        let both = police && harmed && v.len() + 2 + story_pages > MAX_PAGES;
        if police && !both {
            let head = if self.arrests > 0 {
                "TRAVELLER NICKED AFTER CAR CHASE".to_string()
            } else if self.wrecks >= 3 {
                format!("{} CARS WRECKED IN JOYRIDE MAYHEM", count(self.wrecks))
            } else {
                "HIGH-SPEED CHASE THROUGH TOWN".to_string()
            };
            let mut s = if self.chases > 0 { cap(&format!("{} in one summer", plural(self.chases, "police chase", "police chases"))) } else { "Police called to town centre".to_string() };
            if self.wrecks > 0 {
                let _ = write!(s, ", {} written off", plural(self.wrecks, "car", "cars"));
            }
            s.push_str(": 'we know exactly who he is,' says sergeant");
            let answer = if self.arrests > 0 {
                "g-police-nicked"
            } else if self.wrecks > 0 {
                "g-police-wrecks"
            } else {
                "g-police-ran"
            };
            v.push(Page { kind: "police", headline: head, standfirst: s, answer });
        }
        if harmed {
            let (k, h) = (self.killed_total(), self.hurt_total());
            let (head, mut s, answer) = if k > 0 {
                // the way he killed most, then the rest
                let how = self.worst(&self.killed);
                let most = self.killed[how as usize];
                let mut s = cap(&match how {
                    Harm::Motor => format!("{} killed by Traveller driving stolen car", plural(most, "pedestrian", "pedestrians")),
                    Harm::Gun => format!("{} shot dead in town centre gun horror", plural(most, "person", "people")),
                    Harm::Blast => format!("{} dead as explosions rock the town", count(most).to_lowercase()),
                    Harm::Fists => format!("{} dead after street attacks", count(most).to_lowercase()),
                });
                if k > most {
                    let _ = write!(s, "; {} more dead", count(k - most).to_lowercase());
                }
                let answer = match how {
                    Harm::Motor => "g-harm-motor",
                    Harm::Gun => "g-harm-gun",
                    _ => "g-harm-killed",
                };
                ("GYPSY THUG TERRORISES TOWN".to_string(), s, answer)
            } else {
                let s = match self.worst(&self.hurt) {
                    Harm::Fists => "Shoppers punched in broad daylight attacks",
                    Harm::Motor => "Pedestrians mown down on town streets",
                    Harm::Gun => "Shots fired in town centre: 'like the Wild West'",
                    Harm::Blast => "Explosions rock town centre",
                }
                .to_string();
                (format!("{} HURT IN TRAVELLER RAMPAGE", count(h)), s, "g-harm-hurt")
            };
            if k > 0 && h > 0 {
                let _ = write!(s, "; {} hurt", count(h).to_lowercase());
            }
            if self.police > 0 {
                s.push_str(if self.police == 1 { "; PC among the victims" } else { "; PCs among the victims" });
            }
            if both && self.chases > 0 {
                let _ = write!(s, ". {}", cap(&plural(self.chases, "police chase", "police chases")));
            }
            v.push(Page { kind: "harm", headline: head, standfirst: s, answer });
        }
        if self.van {
            v.push(page("van", "DOCKS RAID ON LOCAL FIRM", "Respected businessman Mr Mallone 'shocked' as Traveller makes off with his van".into(), "g-van"));
        }
        // fewer than four: the paper fills its front page anyway, after the first
        let fill = [
            ("mess", "TRAVELLERS: THE MESS THEY LEAVE BEHIND", "Council 'powerless' as Green eyesore grows", "g-mess"),
            ("letters", "READERS SAY: MOVE THEM ON", "Your views on the Green 'eyesore': pages 6 and 7", "g-letters"),
            ("site", "NO TO TRAVELLER SITE, SAYS COUNCIL", "Families on Fair Field told to move on by Monday", "g-site"),
        ];
        let mut k = 0;
        while v.len() + usize::from(self.viaduct) < MIN_PAGES && k < fill.len() {
            let (kind, h, s, a) = fill[k];
            v.insert(1 + k, page(kind, h, s.to_string(), a));
            k += 1;
        }
        if self.viaduct {
            v.push(page("viaduct", "BUSINESSMAN BEATEN ON VIADUCT", "Boxing club boss left bleeding in Traveller 'revenge' attack".into(), if self.killed_total() > 0 { "g-viaduct-late" } else { "g-viaduct" }));
        }
        v.truncate(MAX_PAGES);
        v
    }

    /// For the save (`rr=`): `key:value` pairs joined by commas (no `;`, `=` or `|`).
    pub fn save(&self) -> String {
        let mut o = String::new();
        for (k, v) in self.fields() {
            if v != 0 {
                let _ = write!(o, "{}{}:{}", if o.is_empty() { "" } else { "," }, k, v);
            }
        }
        o
    }

    pub fn load(s: &str) -> RunRecord {
        let mut r = RunRecord::default();
        for kv in s.split(',') {
            if let Some((k, v)) = kv.split_once(':') {
                r.set(k, v.parse().unwrap_or(0));
            }
        }
        r
    }

    /// Every field by its save key.
    fn fields(&self) -> Vec<(&'static str, u32)> {
        let b = |x: bool| x as u32;
        vec![
            ("h0", self.hurt[0]),
            ("h1", self.hurt[1]),
            ("h2", self.hurt[2]),
            ("h3", self.hurt[3]),
            ("k0", self.killed[0]),
            ("k1", self.killed[1]),
            ("k2", self.killed[2]),
            ("k3", self.killed[3]),
            ("pc", self.police),
            ("ch", self.chases),
            ("th", self.top_heat as u32),
            ("ar", self.arrests),
            ("wr", self.wrecks),
            ("cw", self.cop_wrecks),
            ("jb", self.jobs),
            ("hs", self.horses),
            ("se", self.searches),
            ("gf", b(self.green)),
            ("fw", b(self.fair)),
            ("fl", self.fair_lost),
            ("vn", b(self.van)),
            ("vd", b(self.viaduct)),
            ("tm", self.matches),
            ("tw", self.match_wins),
            ("bk", self.booked),
        ]
    }

    /// Sets a field by its save key (`record set`); false for a key there is not.
    pub fn set(&mut self, k: &str, v: u32) -> bool {
        match k {
            "h0" | "h1" | "h2" | "h3" => self.hurt[(k.as_bytes()[1] - b'0') as usize] = v,
            "k0" | "k1" | "k2" | "k3" => self.killed[(k.as_bytes()[1] - b'0') as usize] = v,
            "pc" => self.police = v,
            "ch" => self.chases = v,
            "th" => self.top_heat = v.min(5) as u8,
            "ar" => self.arrests = v,
            "wr" => self.wrecks = v,
            "cw" => self.cop_wrecks = v,
            "jb" => self.jobs = v,
            "hs" => self.horses = v,
            "se" => self.searches = v,
            "gf" => self.green = v > 0,
            "fw" => self.fair = v > 0,
            "fl" => self.fair_lost = v,
            "vn" => self.van = v > 0,
            "vd" => self.viaduct = v > 0,
            "tm" => self.matches = v,
            "tw" => self.match_wins = v,
            "bk" => self.booked = v,
            _ => return false,
        }
        self.dirty = true;
        true
    }

    /// Whole runs for the harness and the tests: the story played through, and the summer spent
    /// `peaceful` (honest work, horses, no harm), `mixed` (a little work, a few chases, a car
    /// wrecked, a fair fight lost) or `chaotic` (no work, chases, arrests, wrecks, people hurt and
    /// killed at the wheel).
    pub fn demo(kind: &str) -> Option<RunRecord> {
        let mut r = RunRecord { green: true, fair: true, van: true, viaduct: true, ..Default::default() };
        match kind {
            "peaceful" => {
                r.jobs = 7;
                r.horses = 3;
                r.searches = 3;
            }
            "mixed" => {
                r.jobs = 2;
                r.horses = 1;
                r.searches = 2;
                r.chases = 2;
                r.top_heat = 2;
                r.wrecks = 1;
                r.fair_lost = 1;
            }
            "chaotic" => {
                r.searches = 4;
                r.hurt = [2, 3, 0, 1];
                r.killed = [0, 2, 1, 0];
                r.police = 1;
                r.chases = 6;
                r.top_heat = 4;
                r.arrests = 2;
                r.wrecks = 5;
                r.cop_wrecks = 1;
            }
            _ => return None,
        }
        r.dirty = true;
        Some(r)
    }
}

/// The run record in the app shell (`feature::Feature`): the `record` commands, the `record`
/// and `gazette_*` snapshot fields, and the story's part copied in from its flags.
pub(crate) struct Record;

/// The snapshot fields (harness/docs/record.md).
const SNAPSHOT_KEYS: &[&str] = &["record", "gazette_n", "gazette_pages", "gazette_answers"];

impl crate::feature::Feature for Record {
    fn name(&self) -> &'static str {
        "record"
    }

    fn commands(&self) -> &'static [&'static str] {
        &["record"]
    }

    /// `record reset`, `record demo peaceful|mixed|chaotic`, `record set <key> <n>`.
    fn command(&mut self, cx: &mut crate::feature::Cx, _line: &str, args: &[&str]) {
        let r = mine(cx.sim);
        match args {
            ["reset"] => *r = RunRecord { dirty: true, ..Default::default() },
            ["demo", kind] => {
                if let Some(d) = RunRecord::demo(kind) {
                    *r = d;
                }
            }
            ["set", k, v] => {
                r.set(k, v.parse().unwrap_or(0));
            }
            _ => {}
        }
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }

    fn snapshot(&self, sim: &crate::sim::Sim, _story: &dyn crate::feature::StoryView) -> String {
        let pages = of(sim).pages();
        format!(
            ",\"record\":{},\"gazette_n\":{},\"gazette_pages\":{},\"gazette_answers\":{}",
            crate::json::string(&of(sim).save()),
            pages.len(),
            crate::json::string(&pages.iter().map(|p| p.headline.as_str()).collect::<Vec<_>>().join(" / ")),
            crate::json::string(&pages.iter().map(|p| p.answer).collect::<Vec<_>>().join(" ")),
        )
    }

    /// The story's part of the record, from its flags (only ever set: a record is of things
    /// done); the searches and the fair fights lost, from where they are counted; a save when
    /// something changed.
    fn after_story(&mut self, cx: &mut crate::feature::Cx) {
        let (st, sim) = cx.split();
        let (losses, searches) = (crate::fight::of(sim).losses, crate::prejudice::of(sim).searches);
        let r = mine(sim);
        let on = |f: &str| st.flag(f);
        let was = (r.green, r.fair, r.van, r.viaduct);
        r.green |= on("crossing.fought");
        r.fair |= on("fair.won");
        r.van |= on("warehouse.out");
        r.viaduct |= on("mallone.beaten");
        if !r.fair {
            r.fair_lost = r.fair_lost.max(losses);
        }
        r.searches = r.searches.max(searches);
        if was != (r.green, r.fair, r.van, r.viaduct) {
            r.dirty = true;
        }
        if r.dirty {
            r.dirty = false;
            sim.progress.stale();
        }
    }
}

#[cfg(test)]
mod tests;
