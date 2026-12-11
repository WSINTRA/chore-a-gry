//! Who somebody looks like (`Look`), and the person models they are drawn in (`PEOPLE`, one row
//! a model: its file, how tall and how stooped it is drawn, how fast it walks, what it holds).
//!
//! A look is kept and passed about as a `Look`; its number (`Look::to_u32`) is the one the game
//! has always used, so that what is keyed on it (how a passer-by stoops, whom they become in a
//! district, a fan's or a drinker's height) stays as it was:
//!
//! - a passer-by: any number without bit 30. The model is the number `% 10` (`TOWN`), the tens
//!   pick one of eight heights, and the whole of it is their seed;
//! - one of the story's people with a model of their own: bit 30, their `CastId` in the low byte;
//! - one of the townsfolk: bits 30 and 29, their `FolkId` in the low byte, the height in the next;
//! - the police: a beat bobby (`% 2` his jacket, the next digits his height) or armed response
//!   (`% 5` his height). Their number does not say they are police, their kind does
//!   (`sim::HKind::wear`).

/// Who somebody looks like.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Look {
    /// A passer-by in one of the ten town models, by their number (see the module).
    Town(u32),
    /// A beat bobby, by his number: the hi-vis jacket or the jumper, and his height.
    Bobby(u32),
    /// Armed response, by his number: his height.
    Armed(u32),
    /// One of the story's people, in their own model at their own height.
    Cast(CastId),
    /// One of the townsfolk, at one of eight heights (the byte `% 8`).
    Folk(FolkId, u8),
}

impl Default for Look {
    fn default() -> Self {
        Look::Town(0)
    }
}

/// The bit of a look's number that says it is one of the story's people (or, with `FOLK_BIT`,
/// of the townsfolk). No passer-by has it: `sim::spawn_human` leaves it out.
pub const CAST_BIT: u32 = 1 << 30;
/// With `CAST_BIT`, one of the townsfolk.
pub const FOLK_BIT: u32 = 1 << 29;

impl Look {
    /// A passer-by in town model `model` (0..10, `TOWN`) at height `height` (`% 8`).
    pub const fn town(model: u32, height: u32) -> Look {
        Look::Town(model.wrapping_add(height.wrapping_mul(10)))
    }

    /// The look's number (see the module): what is hashed and kept.
    pub fn to_u32(self) -> u32 {
        match self {
            Look::Town(n) | Look::Bobby(n) | Look::Armed(n) => n,
            Look::Cast(c) => CAST_BIT | c as u32,
            Look::Folk(f, h) => CAST_BIT | FOLK_BIT | (h as u32) << 8 | f as u32,
        }
    }

    /// The look of somebody on foot who is not police, from its number (`to_u32`).
    pub fn from_u32(n: u32) -> Look {
        if n & (CAST_BIT | FOLK_BIT) == CAST_BIT | FOLK_BIT {
            Look::Folk(FolkId::ALL[(n & 0xff) as usize % FolkId::ALL.len()], (n >> 8) as u8)
        } else if n & CAST_BIT != 0 {
            Look::Cast(CastId::ALL[(n & 0xff) as usize % CastId::ALL.len()])
        } else {
            Look::Town(n)
        }
    }

    /// The same passer-by in town model `model` instead (`TOWN`): their height and seed kept.
    /// Anybody else is left as they are.
    pub fn wearing(self, model: u32) -> Look {
        match self {
            Look::Town(n) => Look::Town(n - n % 10 + model),
            l => l,
        }
    }

    /// The same passer-by `by` heights taller (each of eight in turn, `% 8`).
    pub fn taller(self, by: u32) -> Look {
        match self {
            Look::Town(n) => Look::Town(n.wrapping_add(by.wrapping_mul(10))),
            l => l,
        }
    }

    /// Which of the ten town models a passer-by is in.
    pub fn town_model(self) -> Option<u32> {
        match self {
            Look::Town(n) => Some(n % 10),
            _ => None,
        }
    }

    pub fn cast(self) -> Option<CastId> {
        match self {
            Look::Cast(c) => Some(c),
            _ => None,
        }
    }

    pub fn folk(self) -> Option<FolkId> {
        match self {
            Look::Folk(f, _) => Some(f),
            _ => None,
        }
    }

    /// The person model they are drawn in (an index into `PEOPLE`).
    pub fn person(self) -> usize {
        match self {
            Look::Town(n) => TOWN[(n % 10) as usize],
            Look::Bobby(n) => BOBBIES[(n % 2) as usize],
            Look::Armed(_) => ARMED,
            Look::Cast(c) => c.person(),
            Look::Folk(f, _) => f.person(),
        }
    }

    /// Their model's row.
    pub fn row(self) -> &'static Person {
        &PEOPLE[self.person()]
    }

    /// How tall they are drawn: the model's size, varied by the look's height (none for the
    /// story's people, who are always themselves).
    pub fn size(self) -> f32 {
        let base = self.row().size;
        match self {
            Look::Town(n) => base * (0.965 + 0.01 * ((n / 10) % 8) as f32),
            Look::Folk(_, h) => base * (0.965 + 0.01 * (h % 8) as f32),
            Look::Cast(_) => base,
            Look::Bobby(n) => 0.98 + 0.015 * ((n / 2) % 5) as f32,
            Look::Armed(n) => 1.0 + 0.01 * (n % 5) as f32,
        }
    }

    /// How stooped they stand, from upright (0) to a little more than the player (1.2): the
    /// model's own if it has one, else fixed by the look's number, so the same person always
    /// carries themselves the same way.
    pub fn hunch(self) -> f32 {
        self.row().hunch.unwrap_or_else(|| (self.to_u32().wrapping_mul(2654435761) >> 16) as f32 % 13.0 / 10.0)
    }

    /// How fast they walk, as a share of the usual (`Person::pace`): an old lad on his mobility
    /// scooter goes at its pace, his own of 4 to 8 mph (`scooter_mph`), not his walk's.
    pub fn pace(self) -> f32 {
        match self {
            Look::Folk(FolkId::Scooter, h) => scooter_mph(h) * 0.44704 / WALK,
            _ => self.row().pace,
        }
    }
}

/// The story's people who have a model of their own (`story/cast.txt`, look `person:<name>`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CastId {
    Abraham,
    Sophi,
    Maureen,
    Lieutenant,
    Mallone,
    Constable,
    LadOne,
    LadTwo,
    Dealer,
    Brenda,
    // the lads on the scramblers (`scramblers::LADS`)
    Dazza,
    Kev,
    Shaun,
    // what Ladjo is for a while (the bag of white dust: `core/src/eggs/genie.rs`); nobody in the
    // story
    Genie,
    // the man by Hartwell's Yard (`core/src/eggs/yardman.rs`)
    Yardman,
    // the pair behind the pub (`core/src/eggs/arcade.rs`)
    Ben,
    WhyYou,
}

impl CastId {
    pub const ALL: [CastId; 17] = [
        CastId::Abraham,
        CastId::Sophi,
        CastId::Maureen,
        CastId::Lieutenant,
        CastId::Mallone,
        CastId::Constable,
        CastId::LadOne,
        CastId::LadTwo,
        CastId::Dealer,
        CastId::Brenda,
        CastId::Dazza,
        CastId::Kev,
        CastId::Shaun,
        CastId::Genie,
        CastId::Yardman,
        CastId::Ben,
        CastId::WhyYou,
    ];
    /// Their models' files, in the order of `ALL` (`person_<name>`).
    const FILES: [&'static str; 17] = [
        "person_abraham",
        "person_sophi",
        "person_maureen",
        "person_lieutenant",
        "person_mallone",
        "person_constable",
        "person_lad_one",
        "person_lad_two",
        "person_dealer",
        "person_brenda",
        "person_dazza",
        "person_kev",
        "person_shaun",
        "person_genie",
        "person_yardman",
        "person_ben",
        "person_whyyou",
    ];
    const PERSON: [usize; 17] = by_files(Self::FILES);

    /// Their name in `story/cast.txt` (`person:<name>`) and in the harness (`ped cast <name>`).
    pub fn name(self) -> &'static str {
        &Self::FILES[self as usize]["person_".len()..]
    }

    pub fn by_name(name: &str) -> Option<CastId> {
        Self::ALL.into_iter().find(|c| c.name() == name)
    }

    /// Their person model (an index into `PEOPLE`).
    pub const fn person(self) -> usize {
        Self::PERSON[self as usize]
    }
}

/// The townsfolk: the five that walk the town (`sim::folk_look`), the busker, who only plays
/// in the market place, and an old lad on a mobility scooter (`sim::scooter::rider_look`),
/// last so that nothing renumbers.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FolkId {
    Pensioner,
    Mum,
    Postie,
    Headscarf,
    Goth,
    Busker,
    /// Riding his mobility scooter along the pavement, in the old lad's model (`person_oldlad`,
    /// one of the passers-by's: off the scooter he is that passer-by, `Look::town(4, ..)`).
    Scooter,
}

/// How fast old lads ride their scooters along the pavement, mph: the slowest and the fastest.
pub const SCOOTER_MPH: (f32, f32) = (4.0, 8.0);

/// A walker's usual pace, m/s (the middle of the passers-by's 1.5 to 1.98).
const WALK: f32 = 1.74;

/// An old lad on his scooter at height `h` (0 to 7) and pace `pace` (0, the slowest, to 31, the
/// fastest; above that it wraps): his look's number, with the pace kept above the height.
pub fn scooter_rider(h: u8, pace: u8) -> u8 {
    (h % 8) | (pace % 32) << 3
}

/// How fast the old lad of look number `h` (`Look::Folk(FolkId::Scooter, h)`) rides his scooter
/// along the pavement, mph: his own pace of the 32 between `SCOOTER_MPH`'s (`scooter_rider`).
pub fn scooter_mph(h: u8) -> f32 {
    let (lo, hi) = SCOOTER_MPH;
    lo + (hi - lo) * (h >> 3) as f32 / 31.0
}

impl FolkId {
    pub const ALL: [FolkId; 7] = [FolkId::Pensioner, FolkId::Mum, FolkId::Postie, FolkId::Headscarf, FolkId::Goth, FolkId::Busker, FolkId::Scooter];
    /// Their names in the harness, in the order of `ALL`.
    const NAMES: [&'static str; 7] = ["pensioner", "mum", "postie", "headscarf", "goth", "busker", "scooter"];
    /// Their models' files (`person_<name>`, but the scooter's rider is the old lad).
    const FILES: [&'static str; 7] = ["person_pensioner", "person_mum", "person_postie", "person_headscarf", "person_goth", "person_busker", "person_oldlad"];
    const PERSON: [usize; 7] = by_files(Self::FILES);

    /// Their name in the harness (`ped folk <name>`, `folkwalk <name>`).
    pub fn name(self) -> &'static str {
        Self::NAMES[self as usize]
    }

    /// By name, or by number (`0..7` in the order of `ALL`, wrapping).
    pub fn by_name(what: &str) -> Option<FolkId> {
        Self::ALL.into_iter().find(|f| f.name() == what).or_else(|| what.parse::<usize>().ok().map(|k| Self::ALL[k % Self::ALL.len()]))
    }

    /// Their person model (an index into `PEOPLE`).
    pub const fn person(self) -> usize {
        Self::PERSON[self as usize]
    }
}

/// A person model: one shipped skinned figure (assets/PEOPLE.md).
pub struct Person {
    /// The model's file in `game/assets/`; its atlas is the texture of the same name.
    pub file: &'static str,
    /// A woman, built on the men's joints and so drawn smaller (`size`).
    pub woman: bool,
    /// How tall the model is drawn, before a look's own height (`Look::size`).
    pub size: f32,
    /// How stooped they always stand, if it is not the look's to say (`Look::hunch`).
    pub hunch: Option<f32>,
    /// How fast they walk, as a share of the usual: a pram or a trolley to push or pull, or the
    /// years, slow them down.
    pub pace: f32,
    /// The weapon their figure has in hand (`models`: 0 the pistol, 1 the SMG): the police, and
    /// the first six of the cast.
    pub gun: Option<usize>,
}

const fn man(file: &'static str) -> Person {
    Person { file, woman: false, size: 1.0, hunch: None, pace: 1.0, gun: None }
}
const fn woman(file: &'static str) -> Person {
    Person { file, woman: true, size: 0.93, hunch: None, pace: 1.0, gun: None }
}

/// Every person model, one row each. The order is the one they have always been loaded in; a
/// look finds its row by file (`TOWN`, `BOBBIES`, `ARMED`, `CastId`, `FolkId`), so a new model
/// is a new row and the look that wears it.
pub const PEOPLE: [Person; 36] = [
    man("person_trackie"),
    man("person_shell"),
    man("person_stripes"),
    man("person_redwhite"),
    man("person_oldlad"),
    woman("person_puffer"),
    woman("person_coat"),
    man("person_workman"),
    man("person_hoodie"),
    man("person_denim"),
    Person { gun: Some(0), ..man("person_bobby_hivis") },
    Person { gun: Some(0), ..man("person_bobby_jumper") },
    Person { gun: Some(1), ..man("person_armed") },
    // (the first six of the cast have a pistol in the figure, put away unless they draw it: they
    // were counted among the police's models when they came)
    Person { gun: Some(0), ..man("person_abraham") },
    Person { gun: Some(0), ..woman("person_sophi") },
    Person { gun: Some(0), ..woman("person_maureen") },
    Person { gun: Some(0), ..man("person_lieutenant") },
    Person { gun: Some(0), ..man("person_mallone") },
    Person { gun: Some(0), ..man("person_constable") },
    man("person_lad_one"),
    man("person_lad_two"),
    man("person_dealer"),
    woman("person_brenda"),
    // (the pensioner a little smaller than the other women)
    Person { size: 0.90, pace: 0.62, ..woman("person_pensioner") },
    Person { pace: 0.78, ..woman("person_mum") },
    Person { pace: 1.08, ..man("person_postie") },
    Person { pace: 0.85, ..woman("person_headscarf") },
    woman("person_goth"),
    // (he stands up straight to play)
    Person { hunch: Some(0.2), ..man("person_busker") },
    // the lads on the scramblers, gold and all (last, so that nothing renumbers)
    man("person_dazza"),
    man("person_kev"),
    man("person_shaun"),
    // the Genie (`CastId::Genie`): drawn a little bigger than a man
    Person { size: 1.06, hunch: Some(0.1), ..man("person_genie") },
    // the man by Hartwell's Yard: an old man
    Person { pace: 0.8, ..man("person_yardman") },
    // the pair behind the pub (`CastId::Ben`, `WhyYou`): Ben a big man, drawn a little over
    // life size; Why You? stands up straight
    Person { size: 1.05, ..man("person_ben") },
    Person { hunch: Some(0.0), ..man("person_whyyou") },
];

/// The person models' files, in the order of `PEOPLE`.
pub const FILES: [&str; PEOPLE.len()] = {
    let mut out = [""; PEOPLE.len()];
    let mut i = 0;
    while i < PEOPLE.len() {
        out[i] = PEOPLE[i].file;
        i += 1;
    }
    out
};

/// The person model whose file is `file` (at compile time: an unknown file fails the build).
const fn by_file(file: &str) -> usize {
    let mut i = 0;
    while i < PEOPLE.len() {
        if crate::tex::same(PEOPLE[i].file, file) {
            return i;
        }
        i += 1;
    }
    panic!("no person model of that file")
}

const fn by_files<const N: usize>(files: [&str; N]) -> [usize; N] {
    let mut out = [0; N];
    let mut i = 0;
    while i < N {
        out[i] = by_file(files[i]);
        i += 1;
    }
    out
}

/// The ten town models, by a passer-by's number `% 10` (the harness's `ped <n>` and
/// `docs/game.md` name them in this order).
pub const TOWN: [usize; 10] = by_files(["person_trackie", "person_shell", "person_stripes", "person_redwhite", "person_oldlad", "person_puffer", "person_coat", "person_workman", "person_hoodie", "person_denim"]);
/// The town models by what they are worn for: the working man in hi-vis (the stewards, the
/// docks and the works), the club's and the away side's football shirts.
pub const WORKMAN: u32 = 7;
pub const CLUB_SHIRT: u32 = 3;
pub const AWAY_SHIRT: u32 = 2;
/// The beat bobbies' two models, by a bobby's number `% 2`: the hi-vis jacket and the jumper.
pub const BOBBIES: [usize; 2] = by_files(["person_bobby_hivis", "person_bobby_jumper"]);
pub const ARMED: usize = by_file("person_armed");

#[cfg(test)]
mod tests {
    use super::*;

    /// A look's number is the one the game has always used, and comes back to the same look.
    #[test]
    fn a_look_keeps_its_number() {
        for n in [0u32, 7, 27, 77, 1234, 0x1fff_ffff, 0x2000_0000, 0xbfff_ffff, 0x9e37_79b9 & !CAST_BIT] {
            assert_eq!(Look::from_u32(n), Look::Town(n));
            assert_eq!(Look::Town(n).to_u32(), n);
        }
        for (i, c) in CastId::ALL.into_iter().enumerate() {
            assert_eq!(Look::Cast(c).to_u32(), (1 << 30) | i as u32);
            assert_eq!(Look::from_u32(Look::Cast(c).to_u32()), Look::Cast(c));
            assert_eq!(CastId::by_name(c.name()), Some(c));
            assert_eq!(PEOPLE[c.person()].file, format!("person_{}", c.name()));
        }
        for (i, f) in FolkId::ALL.into_iter().enumerate() {
            for h in [0u8, 3, 0x56, 255] {
                let n = (3 << 29) | (h as u32) << 8 | i as u32;
                assert_eq!(Look::Folk(f, h).to_u32(), n);
                assert_eq!(Look::from_u32(n), Look::Folk(f, h));
            }
            assert_eq!(FolkId::by_name(f.name()), Some(f));
            // (the scooter's rider is the old lad: off it he is that passer-by)
            let file = if f == FolkId::Scooter { "person_oldlad".to_string() } else { format!("person_{}", f.name()) };
            assert_eq!(PEOPLE[f.person()].file, file);
        }
        assert_eq!(Look::town(7, 7), Look::Town(77));
        assert_eq!(Look::Town(1234).wearing(WORKMAN), Look::Town(1237));
        assert_eq!(Look::Town(77).taller(3), Look::Town(107));
    }

    /// Each model is in the table once; the women are drawn smaller; only the police and the
    /// first six of the cast have a gun.
    #[test]
    fn the_person_table_is_whole() {
        assert_eq!(FILES.iter().collect::<std::collections::HashSet<_>>().len(), PEOPLE.len());
        for p in &PEOPLE {
            assert_eq!(p.woman, p.size < 1.0, "{}", p.file);
        }
        let women: Vec<&str> = PEOPLE.iter().filter(|p| p.woman).map(|p| p.file).collect();
        assert_eq!(women, ["person_puffer", "person_coat", "person_sophi", "person_maureen", "person_brenda", "person_pensioner", "person_mum", "person_headscarf", "person_goth"]);
        assert_eq!(PEOPLE[TOWN[WORKMAN as usize]].file, "person_workman");
        assert_eq!(PEOPLE[TOWN[CLUB_SHIRT as usize]].file, "person_redwhite");
        assert_eq!(PEOPLE[TOWN[AWAY_SHIRT as usize]].file, "person_stripes");
        let first_cast: Vec<usize> = CastId::ALL[..6].iter().map(|c| c.person()).collect();
        assert!(PEOPLE.iter().enumerate().all(|(i, p)| p.gun.is_some() == (BOBBIES.contains(&i) || i == ARMED || first_cast.contains(&i))));
    }
}
