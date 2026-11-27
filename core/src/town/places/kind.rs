//! What a kind of named place is (`place <kind> "<name>" x,z` in `network.txt`): one
//! `PlaceKind` for each, written in the kind's own file (`places/<kind>.rs`) and listed once in
//! `places::KINDS`. Everything that asks what a kind of place does, how big its site is, which
//! way it faces, what stands in for it far off, where a fingerpost points to it, looks here
//! (`place_kind`), so that a new kind of place is a new file and a line in that table.
use super::*;
use crate::roads::layout::Place;
use crate::roads::{Net, P};

/// A kind of named place.
pub(crate) struct PlaceKind {
    /// Its word in `network.txt`.
    pub(crate) name: &'static str,
    /// Half the side of the square site it takes; 0: it takes none, and is built at its point
    /// (`graph::build_spot`).
    pub(crate) half: f32,
    /// Its site is square to the map, its front the nearest of north, south, east and west to
    /// its road; otherwise it faces its road square on at whatever angle the road runs
    /// (`layout::free_site`). Only for a kind with a site.
    pub(crate) square: bool,
    /// Its site is left as the land it is on and walked at ground level, not paved
    /// (`graph::site_unpaved`).
    pub(crate) unpaved: bool,
    /// Its site is stood back from the roads, and moved if a street comes onto it
    /// (`layout::resite`); not if it is built from something else (the station, from the railway).
    pub(crate) resite: bool,
    /// A track is laid from it to the nearest road (`layout::tracks`).
    pub(crate) track: Track,
    /// It is moved onto the road furniture it stands on (`layout::snap_spots`).
    pub(crate) snap: Snap,
    /// The fingerposts point to it (`signs::destinations`): how high it comes in their order (0
    /// first) and the name on the arm (none: its own name).
    pub(crate) sign: Option<(u8, Option<&'static str>)>,
    /// Its tile is drawn by the distant map from anywhere (`far::skyline_cells`).
    pub(crate) skyline: bool,
    /// How far round its point its builder reaches into the next tiles, which build it again to
    /// keep what is theirs (`gen_tile`); 0: it keeps to its tile (a site always reaches its
    /// `half`, `gen_tile` knows that).
    pub(crate) reach: f32,
    /// Builds it, on its site (`graph::build_site`, which paves round it afterwards unless it is
    /// `unpaved`) or at its point (`graph::build_spot`).
    pub(in crate::town) build: Option<fn(&mut Gen, &Net, &At)>,
    /// Its stand-in on the far map (`far::place_far`), inside or under the real thing.
    pub(in crate::town) far: Option<fn(&mut FarCell, &Place)>,
    /// What it lays paved over the land besides its site's square (`graph::paved_list`): each
    /// piece as a frame and its corners in that frame.
    pub(in crate::town) paved: Option<fn(&Net, &Place, &mut dyn FnMut(&F, &[(f32, f32)]))>,
    /// Is this point of the land kept clear of field hedges for it (`graph::kept_clear`)?
    pub(in crate::town) clear: Option<fn(&Place, P) -> bool>,
}

/// Whether, and how, a track is laid from a place to the nearest road (`layout::tracks`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Track {
    None,
    /// From near its point, towards the road.
    Point,
    /// From the gate of its yard (`layout::FARM_YARD`), which faces the road and is stood back
    /// from it (`layout::stand_farms_back`).
    Yard,
}

pub(crate) use crate::roads::layout::Snap;

impl PlaceKind {
    /// A kind with no site and nothing built: a name on the map.
    pub(crate) const NAME: PlaceKind = PlaceKind {
        name: "",
        half: 0.0,
        square: true,
        unpaved: false,
        resite: true,
        track: Track::None,
        snap: Snap::None,
        sign: None,
        skyline: false,
        reach: 0.0,
        build: None,
        far: None,
        paved: None,
        clear: None,
    };
    /// A kind with a 64 m site square to the map, paved round what is built on it.
    pub(crate) const SITE: PlaceKind = PlaceKind { half: 32.0, ..PlaceKind::NAME };
    /// A kind with a 64 m site that faces its road at any angle.
    pub(crate) const FREE_SITE: PlaceKind = PlaceKind { square: false, ..PlaceKind::SITE };
}

/// What a builder is given: which place it is building (`k`, its index in the layout), the
/// place, and its frame (`F::facing` its point and face: on a site the front is at local
/// z = -`half`; `rot`, the nearest of the lattice's four ways round to it).
pub(in crate::town) struct At<'a> {
    pub(in crate::town) k: usize,
    pub(in crate::town) pl: &'a Place,
    pub(in crate::town) f: F,
    pub(in crate::town) rot: u8,
}

impl<'a> At<'a> {
    pub(in crate::town) fn new(n: &'a Net, k: usize) -> At<'a> {
        let pl = &n.layout.places[k];
        let rot = if pl.face[1] < -0.5 {
            0
        } else if pl.face[1] > 0.5 {
            1
        } else if pl.face[0] < 0.0 {
            2
        } else {
            3
        };
        At { k, pl, f: F::facing(pl.x, pl.z, pl.face), rot }
    }
}

/// An unknown kind of place: a 64 m site, square to the map, paved and empty.
static UNKNOWN: PlaceKind = PlaceKind { name: "?", ..PlaceKind::SITE };

/// What the kind of place called `name` is (`places::KINDS`; a word that names none is taken
/// for a plain site, as `network.txt` has always let it be).
pub(crate) fn place_kind(name: &str) -> &'static PlaceKind {
    KINDS.iter().copied().find(|k| k.name == name).unwrap_or(&UNKNOWN)
}
