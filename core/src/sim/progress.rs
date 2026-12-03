//! His progress: how he stands with those who give work, what he owns and what he has bought,
//! and the save of it.
//!
//! These are his, not any feature's: the trap's driving reads what he has bought for the cob
//! for every step of it, the tidy-up, the kerb and the tow ask of every vehicle whether it is
//! his (`Car::own`), Mallone's lot and a fair fight add to his name, and the work, the yard
//! and the harness change them. So they are kept by the simulation (`Sim::progress`), with the
//! one line of the save that is the simulation's own (`save_string`, `load_progress`: the
//! features' part is `Sim::extra_save`, the story's its own) and the note that something has
//! changed and wants saving (`stale`, `due`). Which work his name opens is the jobs' to say
//! (`jobs::TIERS`).
use super::*;

pub(crate) const OWN_HATCH: u8 = 1;
pub(crate) const OWN_VAN: u8 = 2;
pub(crate) const OWN_JEEP: u8 = 4;
pub(crate) const UP_SPRINGS: u8 = 1;
pub(crate) const UP_TUNE: u8 = 2;

/// What the wagon's yard sells (G7): things for the cob, the trap and the varder, Ladjo's dream,
/// not motors. Bits of `Progress::kit`, kept in the save.
/// A sack of feed: the cob's wind lasts longer at a canter.
pub(crate) const KIT_FEED: u8 = 1;
/// A new harness, brass on the browband: his wind comes back quicker.
pub(crate) const KIT_HARNESS: u8 = 2;
/// A better wheel for the trap: knocked about, it does not go lame (and it is mended now).
pub(crate) const KIT_WHEEL: u8 = 4;
/// Paint and brass for the varder (a flag for now: the wagon is baked into the town).
pub(crate) const KIT_PAINT: u8 = 8;
/// A second cob, on a tether beside his own.
pub(crate) const KIT_COB: u8 = 16;

/// Kerb slots beside the green for the vehicles you own: hot hatch, van, 4x4.
const CAMP_SLOTS: [(f32, f32); 3] = [(-75.0, -22.0), (-75.0, -34.0), (-75.0, -52.0)];

/// His standing and belongings (`Sim::progress`).
pub struct Progress {
    /// His name with those who give work.
    pub(crate) rep: i32,
    /// Jobs done and paid.
    pub(crate) done: u32,
    /// The vehicles that are his (`OWN_*`); each one out in the town is marked (`Car::own`).
    pub(crate) owned: u8,
    /// What has been done to them (`UP_*`).
    pub(crate) upgrades: u8,
    /// What he has bought at the wagon's yard (`KIT_*`).
    pub(crate) kit: u8,
    /// Progress changed and wants saving (the page keeps it in localStorage).
    dirty: bool,
    save_t: f32,
    saved: (i64, usize),
}

impl Default for Progress {
    fn default() -> Self {
        Progress { rep: 0, done: 0, owned: OWN_HATCH, upgrades: 0, kit: 0, dirty: false, save_t: 5.0, saved: (0, 0) }
    }
}

impl Progress {
    /// Something a save keeps has changed (here, in the story or in a feature's part): it
    /// wants saving.
    pub(crate) fn stale(&mut self) {
        self.dirty = true;
    }

    /// Whether a save is wanted, asked by whoever writes it: once asked, it is not until
    /// something changes again.
    pub(crate) fn due(&mut self) -> bool {
        std::mem::take(&mut self.dirty)
    }
}

impl Sim {
    /// Every 4 s, his cash and places found changed want saving.
    pub(super) fn watch_progress(&mut self, dt: f32) {
        let now = (self.player.cash, self.discovered.len());
        let p = &mut self.progress;
        p.save_t -= dt;
        if p.save_t <= 0.0 {
            p.save_t = 4.0;
            if now != p.saved {
                p.saved = now;
                p.dirty = true;
            }
        }
    }

    // ---------------- vehicles you own ----------------

    fn own_kind(slot: u8) -> CarKind {
        match slot {
            1 => CarKind::Sports,
            2 => CarKind::Van,
            _ => CarKind::Jeep,
        }
    }

    /// Parks an owned vehicle in its slot beside the green (replacing a lost or wrecked one).
    pub(crate) fn park_owned(&mut self, slot: u8) {
        let (x, z) = CAMP_SLOTS[slot as usize - 1];
        let pid = self.player.car;
        if let Some(c) = self.cars.iter_mut().find(|c| c.own == slot && !c.wreck && c.burn < 0.0) {
            if Some(c.id) == pid {
                return;
            }
            c.dead = true;
        }
        for c in self.cars.iter_mut() {
            if c.own == slot || (c.driver == Driver::None && Some(c.id) != pid && (c.x - x).abs() < 4.0 && (c.z - z).abs() < 6.5) {
                c.dead = true;
            }
        }
        self.cars.retain(|c| !c.dead);
        let color = [0xb01c1c, 0xe8e6de, 0x1f4a34][slot as usize - 1];
        let id = self.spawn_car(Self::own_kind(slot), x, z, 0.0, color);
        let tune = self.progress.upgrades & UP_TUNE != 0;
        let c = self.cars.iter_mut().find(|c| c.id == id).unwrap();
        c.own = slot;
        c.pristine = false;
        c.boost = if tune { 0.12 } else { 0.0 };
    }

    fn apply_tune(&mut self) {
        let tune = self.progress.upgrades & UP_TUNE != 0;
        for c in self.cars.iter_mut().filter(|c| c.own > 0) {
            c.boost = if tune { 0.12 } else { 0.0 };
        }
    }

    // ---------------- progress ----------------

    pub fn save_string(&self) -> String {
        let mut disc: Vec<&str> = self.discovered.iter().map(|s| s.as_str()).collect();
        disc.sort();
        // (PLAY-AS HOOK: the money saved is Ladjo's, also while somebody else is played)
        let cash = self.kept.as_ref().map_or(self.player.cash, |k| k.cash);
        let p = &self.progress;
        format!("v1;cash={};rep={};done={};own={};up={};kit={};disc={}", cash, p.rep, p.done, p.owned, p.upgrades, p.kit, disc.join(","))
    }

    /// Restores saved progress (a string from `save_string`). Unknown or broken input is ignored.
    pub fn load_progress(&mut self, s: &str) {
        if !s.starts_with("v1;") {
            return;
        }
        for kv in s.split(';').skip(1) {
            let Some((k, v)) = kv.split_once('=') else { continue };
            match k {
                "cash" => self.player.cash = v.parse().unwrap_or(0),
                "rep" => self.progress.rep = v.parse().unwrap_or(0),
                "done" => self.progress.done = v.parse().unwrap_or(0),
                "own" => self.progress.owned = v.parse::<u8>().unwrap_or(0) | OWN_HATCH,
                "up" => self.progress.upgrades = v.parse().unwrap_or(0),
                "kit" => self.progress.kit = v.parse().unwrap_or(0),
                "disc" => {
                    for d in v.split(',').filter(|d| !d.is_empty()) {
                        self.discovered.insert(d.to_string());
                    }
                }
                _ => {}
            }
        }
        for slot in [2u8, 3] {
            if self.progress.owned & (1 << (slot - 1)) != 0 && !self.cars.iter().any(|c| c.own == slot) {
                self.park_owned(slot);
            }
        }
        self.apply_tune();
        self.progress.saved = (self.player.cash, self.discovered.len());
    }

    /// Nothing earned, nothing owned but the hatch, nothing bought: his van and 4x4 go.
    pub(crate) fn reset_progress(&mut self) {
        self.player.cash = 0;
        let p = &mut self.progress;
        (p.rep, p.done, p.owned, p.upgrades, p.kit, p.dirty) = (0, 0, OWN_HATCH, 0, 0, true);
        for c in self.cars.iter_mut() {
            if c.own > 1 {
                c.dead = true;
            }
        }
        self.apply_tune();
    }

    /// He is given a vehicle, something done to his vehicles or something from the yard, by
    /// name (the harness's `own`).
    pub fn grant(&mut self, what: &str) {
        match what {
            "van" => {
                self.progress.owned |= OWN_VAN;
                self.park_owned(2);
            }
            "jeep" => {
                self.progress.owned |= OWN_JEEP;
                self.park_owned(3);
            }
            "springs" => self.progress.upgrades |= UP_SPRINGS,
            "feed" => self.progress.kit |= KIT_FEED,
            "harness" => self.progress.kit |= KIT_HARNESS,
            "wheel" => self.progress.kit |= KIT_WHEEL,
            "paint" => self.progress.kit |= KIT_PAINT,
            "cob" => self.progress.kit |= KIT_COB,
            "tune" => {
                self.progress.upgrades |= UP_TUNE;
                self.apply_tune();
            }
            _ => {}
        }
        self.progress.dirty = true;
    }
}
