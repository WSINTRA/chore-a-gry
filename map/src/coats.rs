//! The cobs' coats and markings: what there is, and which a horse gets.
//!
//! A coat is a colour atlas baked by `assets/horse.py` (`tex::HORSE_COATS`, indexed by the
//! numbers here). Markings are white laid over any coat by the client where the markings mask
//! (`horse_mk.png`, carried in the red of the horse's roughness map) is under a level for each
//! part: a star, stripe, blaze or bald face on the head, and white from a coronet to a stocking on
//! each leg (`gfx::Mat::Marked`; assets/MAPS.md, "Markings"). So two horses of one coat still
//! differ, and the coats cost one texture each, the markings none.
//!
//! Who gets what: the story's horses keep the coats the story gives them (the cob is a piebald,
//! Maureen's mare a skewbald, the second cob and the mare won back at the fair bays), with the
//! markings their coat always had (`Marks::NONE` stands for those). Every other horse picks its
//! coat by a stable key, weighted as a horse fair would show them: coloured cobs most of all
//! (`pick`), and its markings by another (`Marks::pick`). The Fair Field shows every coat.

/// Coats, as `world::HorseSpot::coat` and a horse trap's colour number them.
pub const PIEBALD: u8 = 0;
pub const BAY: u8 = 1;
pub const SKEWBALD: u8 = 2;
pub const GREY: u8 = 3;
pub const CHESTNUT: u8 = 4;
pub const CHESTNUT_FLAXEN: u8 = 5;
pub const BLACK: u8 = 6;
pub const BLUE_ROAN: u8 = 7;
pub const DUN: u8 = 8;
pub const PALOMINO: u8 = 9;
pub const DAPPLE: u8 = 10;
pub const SPOTTED: u8 = 11;
pub const TRICOLOUR: u8 = 12;
pub const COATS: usize = 13;

/// Their names, for the harness (`cobs`).
pub const NAMES: [&str; COATS] = ["piebald", "bay", "skewbald", "grey", "chestnut", "chestnut-flaxen", "black", "blue-roan", "dun", "palomino", "dapple-grey", "spotted", "tricolour"];

/// How many in a hundred horses about the town wear each coat: coloured cobs (piebald,
/// skewbald, tri-coloured, spotted) a little over half, as at a horse fair.
const WEIGHT: [u32; COATS] = [24, 10, 16, 4, 6, 3, 6, 4, 3, 3, 4, 5, 12];

/// A coloured cob: patches of white baked into the coat.
pub fn coloured(coat: u8) -> bool {
    matches!(coat, PIEBALD | SKEWBALD | SPOTTED | TRICOLOUR)
}

/// The coat for a stable key (any well-mixed number: a hash of a place, a draw of a cell's rng).
pub fn pick(key: u32) -> u8 {
    let total: u32 = WEIGHT.iter().sum();
    let mut r = mix(key) % total;
    for (c, w) in WEIGHT.iter().enumerate() {
        if r < *w {
            return c as u8;
        }
        r -= w;
    }
    PIEBALD
}

/// A coat number from anything (an old save, a harness argument) made safe to index with.
pub fn clamp(coat: u32) -> u8 {
    (coat as usize).min(COATS - 1) as u8
}

fn mix(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846c_a68b);
    h ^ (h >> 16)
}

/// Face markings, by how far the white goes (each takes in the one before).
pub const FACE: [&str; 5] = ["none", "star", "stripe", "blaze", "bald"];
/// Where each face marking ends in the mask (assets/horse.py `marks_mask`).
const FACE_LEVEL: [f32; 5] = [0.0, 0.1, 0.2, 0.3, 0.4];
/// Leg markings, by how high the white comes: none, a coronet (and the feather over the hoof
/// white), a pastern, a sock to the fetlock, a half stocking, a stocking to the knee or hock.
pub const LEG: [&str; 6] = ["none", "coronet", "pastern", "sock", "half-stocking", "stocking"];
/// Heights above the ground (metres) the leg markings come to, as the mask measures them.
const LEG_LEVEL: [f32; 6] = [0.0, 0.13, 0.21, 0.31, 0.42, 0.6];

/// A horse's markings, packed into a number: bits 0-2 the face (`FACE`), then three bits a leg
/// (`LEG`) for the near fore, off fore, near hind and off hind, and bit 15 set when they are
/// given; `NONE` (0) is "whatever the coat has always had" (a bay and a grey had a blaze baked
/// in, now laid on as markings; the rest nothing more than their coat).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct Marks(pub u16);

/// The legs in the order `Marks` keeps them, by the names of the model's parts.
const LEGS: [&str; 4] = ["fl", "fr", "hl", "hr"];

impl Marks {
    pub const NONE: Marks = Marks(0);

    pub fn new(face: u8, legs: [u8; 4]) -> Marks {
        let mut v = 0x8000 | (face.min(4) as u16);
        for (i, l) in legs.iter().enumerate() {
            v |= ((*l).min(5) as u16) << (3 + 3 * i);
        }
        Marks(v)
    }

    /// What a horse of this coat shows (`NONE` made into the coat's own).
    pub fn of(self, coat: u8) -> Marks {
        if self.0 & 0x8000 != 0 {
            return self;
        }
        match coat {
            BAY | GREY => Marks::new(3, [0; 4]),
            _ => Marks::new(0, [0; 4]),
        }
    }

    pub fn face(self) -> u8 {
        (self.0 & 7) as u8
    }

    pub fn leg(self, i: usize) -> u8 {
        ((self.0 >> (3 + 3 * i)) & 7) as u8
    }

    /// The level for a part of the horse model (`horse.json`): where the mask is under it the
    /// coat is white. 0 for a part that never is.
    pub fn level(self, part: &str) -> f32 {
        if part == "head" {
            return FACE_LEVEL[self.face().min(4) as usize];
        }
        match LEGS.iter().position(|l| part.starts_with(l)) {
            Some(i) => LEG_LEVEL[self.leg(i).min(5) as usize],
            None => 0.0,
        }
    }

    /// Markings for a horse of this coat, by a stable key: most cobs have some white; a
    /// coloured cob more often a bald face or a blaze; legs white more often behind than in
    /// front, and not all to the same height.
    pub fn pick(coat: u8, key: u32) -> Marks {
        let h = mix(key ^ 0x5bd1_e995);
        let roll = |shift: u32, n: u32| (h >> shift) % n;
        let face_w: [u32; 5] = if coloured(coat) { [12, 10, 10, 36, 32] } else { [30, 22, 16, 24, 8] };
        let mut r = roll(0, face_w.iter().sum());
        let mut face = 0;
        for (i, w) in face_w.iter().enumerate() {
            if r < *w {
                face = i as u8;
                break;
            }
            r -= w;
        }
        // how many white legs, which, and to what height
        let n = [0u8, 0, 0, 1, 1, 2, 2, 2, 3, 4, 4][roll(4, 11) as usize];
        let which: [bool; 4] = match n {
            0 => [false; 4],
            1 => if roll(8, 3) == 0 { [true, false, false, false] } else if roll(8, 2) == 0 { [false, false, true, false] } else { [false, false, false, true] },
            2 => match roll(10, 4) {
                0 => [true, true, false, false],
                1 => [true, false, false, true],
                _ => [false, false, true, true],
            },
            3 => if roll(12, 2) == 0 { [true, false, true, true] } else { [false, true, true, true] },
            _ => [true; 4],
        };
        let base = 1 + roll(14, 4) as u8;
        let mut legs = [0u8; 4];
        for (i, w) in which.iter().enumerate() {
            if *w {
                let hind = (i >= 2) as u8;
                let jig = ((h >> (18 + 3 * i as u32)) % 3) as u8;
                legs[i] = (base + hind + jig).saturating_sub(1).clamp(1, 5);
            }
        }
        Marks::new(face, legs)
    }

    /// A short description, for the harness: "blaze, socks hl hr".
    pub fn describe(self) -> String {
        let legs: Vec<String> = (0..4).filter(|i| self.leg(*i) > 0).map(|i| format!("{} {}", LEGS[i], LEG[self.leg(i) as usize])).collect();
        format!("{}{}{}", FACE[self.face().min(4) as usize], if legs.is_empty() { "" } else { "; " }, legs.join(", "))
    }
}

/// A horse trap's colour number (`sim::Car::color`): the coat in the low byte, the markings
/// above it (none given: the coat's own).
pub fn trap_color(coat: u8, marks: Marks) -> u32 {
    coat as u32 | (marks.0 as u32) << 8
}

/// The coat and markings a horse trap's colour number stands for.
pub fn of_trap(color: u32) -> (u8, Marks) {
    (clamp(color & 0xff), Marks((color >> 8) as u16))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coloured_cobs_are_the_most_common_and_every_coat_turns_up() {
        let mut seen = [0u32; COATS];
        for k in 0..20_000u32 {
            seen[pick(k.wrapping_mul(2_654_435_761)) as usize] += 1;
        }
        let coloured_n: u32 = (0..COATS as u8).filter(|c| coloured(*c)).map(|c| seen[c as usize]).sum();
        assert!(coloured_n * 2 > 20_000, "coloured {coloured_n} of 20000: {seen:?}");
        assert!(seen.iter().all(|n| *n > 200), "{seen:?}");
        // the piebald is the commonest coat
        assert_eq!(seen.iter().enumerate().max_by_key(|s| s.1).map(|s| s.0), Some(PIEBALD as usize));
    }

    #[test]
    fn markings_vary_and_keep_to_their_levels() {
        let mut faces = [0u32; 5];
        let mut legs = [0u32; 6];
        let mut kinds = std::collections::HashSet::new();
        for k in 0..5000u32 {
            let m = Marks::pick(BAY, k * 7919);
            faces[m.face() as usize] += 1;
            for i in 0..4 {
                legs[m.leg(i) as usize] += 1;
            }
            kinds.insert(m);
            assert_eq!(m.of(BAY), m, "given markings stand");
        }
        assert!(faces.iter().all(|n| *n > 100), "faces {faces:?}");
        assert!(legs.iter().all(|n| *n > 100), "legs {legs:?}");
        assert!(kinds.len() > 200, "only {} combinations", kinds.len());
        // the same key gives the same markings
        assert_eq!(Marks::pick(DUN, 42), Marks::pick(DUN, 42));
        // a bay with none given keeps its blaze; a piebald gets nothing laid over it
        assert_eq!(Marks::NONE.of(BAY).level("head"), 0.3);
        assert_eq!(Marks::NONE.of(PIEBALD).level("head"), 0.0);
        let m = Marks::new(1, [0, 5, 2, 0]);
        assert_eq!((m.level("head"), m.level("fl_l"), m.level("fr_u"), m.level("hl_l"), m.level("body")), (0.1, 0.0, 0.6, 0.21, 0.0));
        assert_eq!(of_trap(trap_color(TRICOLOUR, m)), (TRICOLOUR, m));
        assert_eq!(of_trap(1), (BAY, Marks::NONE));
    }
}
