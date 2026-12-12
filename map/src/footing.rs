//! What stands at a point stands on: the one question the simulation and the posing ask of the
//! map about heights, and the one place it is answered.
//!
//! ```ignore
//! let f = footing::at(x, z, Asker::Feet, Hint::NONE);
//! (f.y, f.kind, f.level, f.normal())
//! ```
//!
//! Who asks decides which of the map's surfaces count for him and in what order (`stack`): each
//! surface is a `Provider`, and a new thing to stand on (a bandstand, a jetty, a fire escape) is
//! one more provider in the stacks of those who may stand on it, not a new function for callers
//! to choose. The providers, from the top down:
//!
//! | provider | what it lays | whose |
//! | --- | --- | --- |
//! | `TOPS` | the tops of solid boxes in the tiles made (a wall, a shed, a flat roof, a platform) | the climber |
//! | `STAIRS` | the levels built one over another (the spire's stair and look-out) | the climber, a walker at a known height (a body set down from one) |
//! | `DECKS` | a bridge's deck over a road or the railway | a wheel on the upper level, the climber, a walker or feet said to be up on it |
//! | `LAID` | what a vehicle lays down to be walked on where it stands (a horsebox's floor, its ramp let down: `lay`) | feet |
//! | `PIER` | the pier's deck, but for whoever is known to be under it on the sands | everyone |
//! | `UNDER` | the land under a viaduct | whoever on foot is known to be under its deck |
//! | `SEAFRONT` | the Front's promenade and sands as they are drawn | feet (kept), wheels (kept) |
//! | `ROADS` | what the road builders lay: ribbons, junction fans, kerbs, pavements, verges, culverts' decks | feet (kept), wheels (kept) |
//! | `SITES` | a named place's paving and its raised surfaces (a concourse, a bowling green) | feet, wheels (kept) |
//! | `WORKS` | what a building site lays (`town/newbuild.rs`): the slab of a house going up; a scaffold's boarded lifts and the ladders up to them | feet (kept); the climber, a walker set down from a height |
//! | `LAND` | the ground as graded (with a viaduct's or a beck bridge's deck, which nothing is under) | everyone |
//!
//! A provider either covers what is under it there (`Lay::On`: nothing lower counts) or lies
//! over it (`Lay::Over`: stood on where it is the higher). The answer is the highest of what lies
//! over the first surface that covers.
//!
//! This module is above the town's builders, the roads and the world's tiles, and none of them
//! asks it anything: they hand it what they lay (`town::road_top`, `wheel_top`, `spire_level`,
//! `pier_deck`, `World::top_under`, `roads::ground`, `roads::sites`).
use crate::roads::{ground, Surface};
use crate::town;
use crate::world::{self, World, BEACH0, PAVE_Y};
use nalgebra::Vector3;

/// Who is asking.
#[derive(Clone, Copy)]
pub enum Asker<'w> {
    /// A townsperson, an animal, a body or a thing put down, where the simulation has it, and
    /// the camera: on the floor, which is the land, or the pier's deck (but known to be under it,
    /// `Hint::was`: the sands), or, said to be on the upper level (`Hint::on`), a bridge's deck
    /// (the player beside the vehicle he is getting out of up there), or, at a known height
    /// (`Hint::reach`, `Hint::was`), the turn of the spire's stair under it. Where it is drawn is
    /// `Feet`: the two differ by what the roads and the sites lay.
    Walker,
    /// The feet and hooves of whoever is drawn, and what people push or drop: the top of what
    /// is drawn there at ground level (known to be under the pier, `Hint::at`: the sands), or,
    /// said to be on the upper level (`Hint::on`), a bridge's deck.
    Feet,
    /// The player on foot, who climbs: the floor, and the highest of what is built over it in
    /// the tiles of this world that is no higher than he can reach (`Hint::reach`).
    Climber(&'w World),
    /// A vehicle's wheel, driven or left where it stands: the road as it is drawn, kerbs and
    /// all, or the deck of the bridge it is up on (`Hint::on`, `Hint::was`); off the roads, the
    /// promenade and a site's paving as feet are (it was on the land under them, 10 cm into
    /// the promenade's flags). How much of the
    /// height is a kerb is `Footing::kerb`, and `Footing::road` and `Footing::normal` are the
    /// carriageway's level and slope without it: a vehicle stands on the road's plane under
    /// its middle, lifted by the kerbs under its tyres (`sim::parking::kerb_lift`).
    Wheel,
}

/// Which of the levels at a point, where one is built over another.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    /// The one surface there is at ground level (a road, a pavement, a site, the pier's deck).
    Ground,
    /// Up on something built over it: a bridge's deck, a turn of a stair, a roof.
    Upper,
}

/// Where the asker was, for a point where levels stack.
#[derive(Clone, Copy, Debug)]
pub struct Hint {
    /// The level it was on.
    pub level: Level,
    /// The height it was at a moment ago (a vehicle: it stays on the upper level it came in at,
    /// or comes onto a deck no more than 2 m over it; anyone: well under the pier's deck, it
    /// stays under it), or the highest it can step to (a climber: its feet and a step). Minus
    /// infinity: not known.
    pub y: f32,
}

impl Hint {
    /// Nothing known: at ground level.
    pub const NONE: Hint = Hint { level: Level::Ground, y: f32::NEG_INFINITY };
    /// On this level, as kept from the step before.
    pub fn on(level: Level) -> Hint {
        Hint { level, y: f32::NEG_INFINITY }
    }
    /// On this level a moment ago, at this height.
    pub fn was(level: Level, y: f32) -> Hint {
        Hint { level, y }
    }
    /// Able to stand on anything no higher than this.
    pub fn reach(y: f32) -> Hint {
        Hint { level: Level::Ground, y }
    }
    /// At ground level and at this height a moment ago: someone on foot as the simulation has
    /// her, the camera (under the pier's deck, she stays under it).
    pub fn at(y: f32) -> Hint {
        Hint { level: Level::Ground, y }
    }
}

impl From<bool> for Level {
    /// `true`: the upper level (a vehicle's `upper`).
    fn from(upper: bool) -> Level {
        if upper { Level::Upper } else { Level::Ground }
    }
}

/// What kind of surface it is. (The land is not yet told apart into grass, sand and water but
/// on the Front's sands: `roads::ground::water_y` and `world::district` say the rest.)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The land: grass, earth, a beck's bed, a road that lays nothing of its own.
    Ground,
    /// The sands of the Front.
    Sand,
    /// What the roads lay, for a wheel, whichever band it is on.
    Road,
    Carriageway,
    /// A central reservation or a roundabout's island.
    Median,
    Verge,
    Pavement,
    /// A named place's paved site.
    Paving,
    /// A surface a place lays higher than its paving.
    Raised,
    Promenade,
    Pier,
    /// A bridge's deck over a road or the railway.
    Deck,
    Stair,
    /// The top of something solid.
    Top,
}

/// What is stood on at a point.
#[derive(Clone, Copy)]
pub struct Footing<'w> {
    pub y: f32,
    /// How much of `y` is a kerb, for a wheel: how far the pavement, kerbed verge or
    /// reservation it is on stands over the carriageway beside it. Nothing on the carriageway,
    /// off the roads, and for anyone else.
    pub kerb: f32,
    pub kind: Kind,
    pub level: Level,
    /// `y` less the kerb.
    road: f32,
    asked: Ask<'w>,
}

impl Footing<'_> {
    /// The height less the kerb: for a wheel on a pavement, the level of the carriageway
    /// beside it carried on under it; `y` for anyone else, and anywhere else.
    pub fn road(&self) -> f32 {
        self.road
    }

    /// The surface's normal there, for tilting what stands on it: sampled 1.5 m either way on
    /// the same level, kerbs apart (a kerb is a step under one wheel, not a slope under the
    /// vehicle). Where the two sides disagree by more than a slope can (a step: the harbour's
    /// edge, a wall's foot), it is the slope of the side that stays near this height, so
    /// nothing is stood on its nose over a drop it has not gone down.
    pub fn normal(&self) -> Vector3<f32> {
        const E: f32 = 1.5;
        /// More change in slope than this over 1.5 m is a step, not a slope.
        const STEP: f32 = 0.5;
        let Ask { x, z, who, hint } = self.asked;
        let y = |x: f32, z: f32| at(x, z, who, hint).road;
        let y0 = self.road;
        let slope = |lo: f32, hi: f32| {
            let (a, b) = (y0 - lo, hi - y0);
            if (a - b).abs() > STEP {
                if a.abs() < b.abs() { a / E } else { b / E }
            } else {
                (a + b) / (2.0 * E)
            }
        };
        let dx = slope(y(x - E, z), y(x + E, z));
        let dz = slope(y(x, z - E), y(x, z + E));
        Vector3::new(-dx, 1.0, -dz).normalize()
    }
}

/// What `who` stands on at a point. `hint`: where it was, for a point where one level is built
/// over another (`Hint::NONE` where it cannot be).
#[inline]
pub fn at<'w>(x: f32, z: f32, who: Asker<'w>, hint: Hint) -> Footing<'w> {
    let asked = Ask { x, z, who, hint };
    let s = resolve(stack(who), &asked);
    Footing { y: s.y + s.kerb, kerb: s.kerb, kind: s.kind, level: s.level, road: s.y, asked }
}

/// How far east one may go on foot or in a vehicle at a point: the end of the pier on it, else
/// short of the sea (`world::MAX_X` less `margin`).
pub fn east_limit(x: f32, z: f32, margin: f32) -> f32 {
    if town::pier_deck(x.min(town::PIER_END - 0.5), z).is_some() { town::PIER_END - 0.5 } else { world::MAX_X - margin }
}

// ---------------------------------------------------------------------------------------------
// The providers
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Ask<'w> {
    x: f32,
    z: f32,
    who: Asker<'w>,
    hint: Hint,
}

/// What is laid at a point: its height (for a wheel, the carriageway's level), and the kerb
/// that stands on that for a wheel.
#[derive(Clone, Copy)]
struct Stood {
    y: f32,
    kerb: f32,
    kind: Kind,
    level: Level,
}

fn stood(y: f32, kind: Kind) -> Stood {
    Stood { y, kerb: 0.0, kind, level: Level::Ground }
}

fn up(y: f32, kind: Kind) -> Stood {
    Stood { y, kerb: 0.0, kind, level: Level::Upper }
}

/// What a provider lays at a point for the asker.
enum Lay {
    /// It is the surface there: nothing under it counts.
    On(Stood),
    /// It lies over what is under it, and is stood on where it is the higher.
    Over(Stood),
}

/// A surface of the map: what it lays at a point for who asks, if anything.
struct Provider {
    #[allow(dead_code)]
    name: &'static str,
    lay: fn(&Ask) -> Option<Lay>,
}

/// The providers an asker's answer is made from, the topmost first. (What the hint says is
/// each provider's own business: a stair only under one at a known height, a deck only under
/// one said or found to be up on it, the pier not over one known to be under it.)
#[inline]
fn stack(who: Asker) -> &'static [Provider] {
    match who {
        Asker::Walker => &[STAIRS, WORKS, DECKS, PIER, UNDER, LAND],
        Asker::Feet => &[LAID, DECKS, PIER, UNDER, FEET_KEPT],
        Asker::Climber(_) => &[TOPS, STAIRS, WORKS, DECKS, PIER, UNDER, LAND],
        Asker::Wheel => &[DECKS, PIER, WHEELS_KEPT],
    }
}

/// The highest of what lies over the first provider that covers the point.
#[inline]
fn resolve(stack: &[Provider], ask: &Ask) -> Stood {
    let mut over: Option<Stood> = None;
    for p in stack {
        match (p.lay)(ask) {
            None => {}
            Some(Lay::Over(s)) => {
                if over.map_or(true, |o| s.y > o.y) {
                    over = Some(s);
                }
            }
            Some(Lay::On(s)) => {
                return match over {
                    Some(o) if o.y > s.y => o,
                    // (a kerb drawn on a carriageway's level that lies under this: what of it
                    // stands over this)
                    Some(o) if o.y + o.kerb > s.y => Stood { kerb: o.y + o.kerb - s.y, ..s },
                    _ => s,
                }
            }
        }
    }
    unreachable!("every stack ends on the land")
}

/// The ground as graded: the land, the becks' channels, the beach, the roads' strips, and on a
/// viaduct or a small bridge over a beck its deck (`roads::ground::height`).
const LAND: Provider = Provider { name: "land", lay: |a| Some(Lay::On(stood(ground::height(a.x, a.z), Kind::Ground))) };

/// How far under the pier's deck whoever asks was (`Hint::y`) to be under it still, where the
/// sands lie that far under it (not under the foot of its ramp, which is solid).
const PIER_UNDER: f32 = 1.5;

/// The pier's deck (`town::places::pier`): walked and ridden onto from the promenade, where its
/// ramp begins level with the paving, and closed all round from the sands up, so whoever is
/// inside its railings is on it. But for one known to have been well under it (`Hint::was`,
/// `Hint::reach`: set down on the sands there), who stays on the sands, as a vehicle under a
/// bridge stays on the road below.
const PIER: Provider = Provider {
    name: "pier",
    lay: |a| town::pier_deck(a.x, a.z).filter(|deck| a.hint.y == f32::NEG_INFINITY || a.hint.y >= deck - PIER_UNDER || ground::height(a.x, a.z) >= deck - PIER_UNDER).map(|y| Lay::On(stood(y, Kind::Pier))),
};

/// How far under a deck that is the ground to whoever is on it someone was (`Hint::y`) to be
/// under it, on the land.
const SPAN_UNDER: f32 = 0.5;

/// The land under a viaduct's deck. Up there the deck is the ground (`LAND`: `ground::height`
/// answers it anywhere on its road, pavements and parapets), and it was the only floor there
/// was: whoever walked in under an arch was stopped by the parapets overhead (boxes with no
/// underside), and set down there stood up on the deck. Whoever on foot is known to be under
/// it (`Hint::at`, `Hint::reach`: a climber's feet and a step, a walker's height, the
/// camera's) is on the land under it, and stays there as far as the land lies under the deck
/// (he is let in under it only where there is headroom, `world::HEADROOM`). Not under a small
/// bridge over a beck, whose parapets keep him out: the land under it is not the channel's bed
/// carried through.
const UNDER: Provider = Provider {
    name: "under a span",
    lay: |a| {
        if a.hint.y == f32::NEG_INFINITY || a.hint.level == Level::Upper {
            return None;
        }
        let deck = ground::viaduct_y(a.x, a.z)?;
        let land = ground::land(a.x, a.z);
        (a.hint.y < deck - SPAN_UNDER && land < deck - SPAN_UNDER).then(|| Lay::On(stood(land, Kind::Ground)))
    },
};

/// The Front as it is drawn (`town::gen_beach`): the promenade level at the paving's height,
/// then the sands (the pier's deck over them is `PIER`'s). For feet it covers the roads' tops;
/// for a wheel it is under a road's own bands (The Front's pavement run over its edge).
const SEAFRONT: Provider = Provider {
    name: "seafront",
    lay: |a| {
        let (z0, z1) = world::front_range();
        if !(a.x >= 168.0 && a.z > z0 && a.z < z1) {
            return None;
        }
        Some(Lay::On(if a.x < BEACH0 { stood(PAVE_Y, Kind::Promenade) } else { stood(ground::height(a.x, a.z), Kind::Sand) }))
    },
};

/// What the road builders lay (`town::graph`): for feet the top the tile draws on a road's own
/// bands (the land where a road draws nothing of its own, or under a bridge's span), and off
/// them a junction corner's paving where it runs on over a site's; for a wheel the same tops
/// as the carriageway's level and the kerb on it (`town::wheel_top`), the level never under
/// the land.
const ROADS: Provider = Provider {
    name: "roads",
    lay: |a| match a.who {
        Asker::Feet => match town::road_top(a.x, a.z) {
            (Surface::Off, top) => top.map(|y| Lay::Over(stood(y, Kind::Pavement))),
            (band, Some(y)) => Some(Lay::On(stood(y, band_kind(band)))),
            (_, None) => Some(Lay::On(stood(ground::height(a.x, a.z), Kind::Ground))),
        },
        Asker::Wheel => town::wheel_top(a.x, a.z).map(|(y, kerb)| {
            let s = Stood { kerb, ..stood(y, Kind::Road) };
            match crate::roads::net().surface(a.x, a.z).0 {
                // (off a road's own bands, a corner's paving run out over a site's: stood on
                // where it is the higher)
                Surface::Off => Lay::Over(s),
                // on them the road is what is drawn, over the land only (`over_land`)
                _ => Lay::On(over_land(s, ground::height(a.x, a.z))),
            }
        }),
        _ => None,
    },
};

/// What the roads lay for a wheel, over the land at `land`: the higher, a kerb on the land
/// where only the kerb stands over it (as `resolve` stands what lies over a surface).
fn over_land(s: Stood, land: f32) -> Stood {
    if s.y > land {
        s
    } else if s.y + s.kerb > land {
        Stood { y: land, kerb: s.y + s.kerb - land, kind: Kind::Ground, level: s.level }
    } else {
        stood(land, Kind::Ground)
    }
}

fn band_kind(band: Surface) -> Kind {
    match band {
        Surface::Off => Kind::Ground,
        Surface::Carriageway => Kind::Carriageway,
        Surface::Median => Kind::Median,
        Surface::Verge => Kind::Verge,
        Surface::Pavement => Kind::Pavement,
    }
}

/// The sites of the named places, off the roads: the highest raised level a site's builder lays
/// there (`roads::sites::Site::raised`: the bus station's concourse, a pub's bowling green),
/// else its paving (`PAVE_Y`) if it is paved, over the land.
const SITES: Provider = Provider {
    name: "sites",
    lay: |a| {
        let rise = site_rise(a.x, a.z);
        (rise > 0.0).then(|| Lay::On(stood(ground::height(a.x, a.z) + rise, if rise > PAVE_Y { Kind::Raised } else { Kind::Paving })))
    },
};

/// How far above the land people stand at a point on a named place's site; 0 off every site.
fn site_rise(x: f32, z: f32) -> f32 {
    let mut rise = 0.0f32;
    for p in crate::roads::net().layout.places.iter().filter(|p| p.half > 0.0) {
        let (dx, dz) = (x - p.x, z - p.z);
        // in the site's frame (`roads::spots::local`): x along its front, z into it
        let (lx, lz) = (dz * p.face[0] - dx * p.face[1], -(dx * p.face[0] + dz * p.face[1]));
        if lx.abs() >= p.half || lz.abs() >= p.half {
            continue;
        }
        let site = crate::roads::sites::site(&p.kind);
        if !site.unpaved {
            rise = rise.max(PAVE_Y);
        }
        for r in site.raised {
            let (x0, z0, x1, z1) = r.rect;
            if lx > x0 && lx < x1 && lz > z0 && lz < z1 {
                rise = rise.max(r.y);
            }
        }
    }
    rise
}

/// How far under a bridge's deck a vehicle may have been and still come onto it: it comes onto
/// the upper level from the embankment, at the deck's height, and drives under it from the
/// road below.
const DECK_STEP: f32 = 2.0;

/// A bridge's deck over a road or the railway (`roads::ground`, `Deck`). A vehicle on a deck
/// stays on whichever level it came in on, and anywhere else there is only the ground; the
/// climber stands on a deck he can reach, as he does on a roof (was: on the road under it,
/// dropped through the deck when he got out of a car up there).
const DECKS: Provider = Provider {
    name: "decks",
    lay: |a| match a.who {
        Asker::Wheel => {
            if a.hint.level == Level::Ground && a.hint.y == f32::NEG_INFINITY {
                return None;
            }
            let deck = ground::deck_y(a.x, a.z)?;
            (a.hint.level == Level::Upper || a.hint.y > deck - DECK_STEP).then(|| Lay::On(up(deck + town::ROAD_SKIN, Kind::Deck)))
        }
        // (beside a vehicle up on a deck, getting in or out of it, and the feet of whoever is
        // drawn up there, a cob in a trap's shafts: `Hint::on`)
        Asker::Walker | Asker::Feet if a.hint.level == Level::Upper => ground::deck_y(a.x, a.z).filter(|_| ground::viaduct_y(a.x, a.z).is_none()).map(|deck| Lay::On(up(deck + town::ROAD_SKIN, Kind::Deck))),
        Asker::Climber(_) => {
            if a.hint.y == f32::NEG_INFINITY {
                return None;
            }
            let y = ground::deck_y(a.x, a.z)? + town::ROAD_SKIN;
            // (a viaduct's deck is the ground there, `LAND`'s: nothing is under it; so for the
            // walker above)
            (y <= a.hint.y && ground::viaduct_y(a.x, a.z).is_none()).then(|| Lay::Over(up(y, Kind::Deck)))
        }
        _ => None,
    },
};

/// The levels built one over another: the highest turn of the spire's stair, or its look-out,
/// that the climber can reach, or that is under a walker at a known height (`Hint::reach`: a
/// body set down from a height, the harness's `tp` with a height) (`town::places::spire`).
const STAIRS: Provider = Provider {
    name: "stairs",
    lay: |a| match a.who {
        Asker::Climber(_) | Asker::Walker if a.hint.y != f32::NEG_INFINITY => town::spire_level(a.x, a.z, a.hint.y).map(|y| Lay::Over(up(y, Kind::Stair))),
        _ => None,
    },
};

/// What a building site lays to be stood on (`town/newbuild.rs`): for whoever is drawn there the
/// slab of a house going up; for the climber, or a walker set down from a height (`Hint::reach`), the highest of a
/// scaffold's boarded lifts and the ladders up to them that he can reach (`Hint::reach`).
const WORKS: Provider = Provider {
    name: "works",
    lay: |a| match a.who {
        Asker::Feet => town::site_floor(a.x, a.z).map(|y| Lay::Over(stood(y, Kind::Raised))),
        Asker::Climber(_) | Asker::Walker if a.hint.y != f32::NEG_INFINITY => town::site_level(a.x, a.z, a.hint.y).map(|y| Lay::Over(up(y, Kind::Stair))),
        _ => None,
    },
};

/// A flat piece of something a vehicle lays down to be walked on where it stands (the simulation
/// hands them over every step: `lay`): a corner and the two edges from it, x, y and z each. Its
/// height at a point is the plane's through them; it is stood on where it is over the point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Laid {
    pub o: [f32; 3],
    pub u: [f32; 3],
    pub v: [f32; 3],
}

impl Laid {
    /// Its height over (`x`, `z`), if it is over it.
    pub fn y_at(&self, x: f32, z: f32) -> Option<f32> {
        let (dx, dz) = (x - self.o[0], z - self.o[2]);
        let det = self.u[0] * self.v[2] - self.u[2] * self.v[0];
        if det.abs() < 1e-9 {
            return None;
        }
        let a = (dx * self.v[2] - dz * self.v[0]) / det;
        let b = (self.u[0] * dz - self.u[2] * dx) / det;
        ((0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b)).then(|| self.o[1] + a * self.u[1] + b * self.v[1])
    }
}

thread_local! {
    static LAYS: std::cell::RefCell<Vec<Laid>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// What the vehicles lay down to be walked on now, in place of what they laid before (the
/// simulation's turn of its vehicles: `sim/horsebox.rs`). Empty: nothing.
pub fn lay(laid: Vec<Laid>) {
    LAYS.with(|l| *l.borrow_mut() = laid);
}

/// What the vehicles lay down for feet (`lay`): a horsebox's floor and its ramp let down, stood
/// on where it is the higher (a hoof on the ramp's foot, where it meets the ground, is on
/// whichever is the higher). Not kept: it moves.
const LAID: Provider = Provider {
    name: "laid",
    lay: |a| match a.who {
        Asker::Feet => LAYS.with(|l| {
            let l = l.borrow();
            if l.is_empty() {
                return None;
            }
            l.iter().filter_map(|p| p.y_at(a.x, a.z)).reduce(f32::max).map(|y| Lay::Over(stood(y, Kind::Top)))
        }),
        _ => None,
    },
};

/// Half the width of what the climber needs under him to stand on a solid top.
pub const FOOT: f32 = 0.28;

/// The tops of the solid boxes in the tiles made that stand above the ground (a wall, a shed, a
/// flat roof, the station's platform): the highest within a foot's reach that the climber can
/// step to.
const TOPS: Provider = Provider {
    name: "tops",
    lay: |a| match a.who {
        Asker::Climber(world) => world.top_under(a.x, a.z, FOOT, a.hint.y).map(|y| Lay::Over(up(y, Kind::Top))),
        _ => None,
    },
};

/// What a wheel stands on at ground level off the pier, kept: `ROADS` on a road's own bands;
/// off them the Front (its promenade, its sands), a site's paving or the land, with a corner's
/// paving run out over them stood on where it is the higher (a kerb on them).
const WHEELS_KEPT: Provider = Provider {
    name: "wheels at ground level",
    lay: |a| {
        thread_local! {
            static KEPT: Kept = Kept::new();
        }
        Some(Lay::On(KEPT.with(|k| k.answer(a, &[ROADS, SEAFRONT, SITES, LAND]))))
    },
};

/// What feet stand on off the pier: the Front, the roads, the sites and the land, kept (the
/// people stood about a place are drawn at the same points every frame).
const FEET_KEPT: Provider = Provider {
    name: "feet",
    lay: |a| {
        thread_local! {
            static KEPT: Kept = Kept::new();
        }
        Some(Lay::On(KEPT.with(|k| k.answer(a, &[SEAFRONT, ROADS, SITES, WORKS, LAND]))))
    },
};

/// The answers of a stack that goes by the point alone, kept for the last few thousand points
/// asked: the map does not change, and a vehicle left at the kerb or stood in the traffic asks
/// for the same points every frame, and one that moves for the same one several times in a
/// frame. Two answers to a slot, the newer first, so that two points that share one do not turn
/// each other out every frame.
struct Kept(std::cell::RefCell<Vec<[(u32, u32, f32, f32, Kind); 2]>>);

impl Kept {
    const SLOTS: usize = 4096;

    fn new() -> Kept {
        Kept(std::cell::RefCell::new(vec![[(u32::MAX, u32::MAX, 0.0, 0.0, Kind::Ground); 2]; Self::SLOTS]))
    }

    #[inline]
    fn answer(&self, a: &Ask, stack: &[Provider]) -> Stood {
        let key = (a.x.to_bits(), a.z.to_bits());
        let slot = ((key.0.wrapping_mul(0x9e37_79b1) ^ key.1.wrapping_mul(0x85eb_ca6b)).wrapping_mul(0xc2b2_ae35) >> 20) as usize % Self::SLOTS;
        {
            let kept = self.0.borrow();
            for k in &kept[slot] {
                if (k.0, k.1) == key {
                    return Stood { kerb: k.3, ..stood(k.2, k.4) };
                }
            }
        }
        let s = resolve(stack, a);
        let mut kept = self.0.borrow_mut();
        kept[slot][1] = kept[slot][0];
        kept[slot][0] = (key.0, key.1, s.y, s.kerb, s.kind);
        s
    }
}

#[cfg(test)]
mod tests;
