//! What the layout needs to know of each kind of named place (`place <kind> "<name>" x,z` in
//! `network.txt`): how big its site is, which way it faces, whether it is paved, stood back from
//! the roads, given a track or moved onto the road furniture. The rest of a kind (its builder,
//! its far stand-in, its fingerpost) is `town::PlaceKind`, in the kind's own file under
//! `town/places/`; this table names the same kinds (`town/places/tests.rs` checks it), so that the
//! layout reads it without reaching up into the town.
use super::layout::Snap;

/// The site of a kind of named place, as the layout lays it.
pub(crate) struct Site {
    /// Its word in `network.txt`.
    pub(crate) name: &'static str,
    /// Half the side of the square site it takes; 0: it takes none, and is built at its point
    /// (`town::graph::build_spot`).
    pub(crate) half: f32,
    /// Its site is square to the map, its front the nearest of north, south, east and west to
    /// its road; otherwise it faces its road square on at whatever angle the road runs
    /// (`layout::free_site`). Only for a kind with a site.
    pub(crate) square: bool,
    /// Its site is left as the land it is on and walked at ground level, not paved
    /// (`town::graph::site_unpaved`).
    pub(crate) unpaved: bool,
    /// Its site is stood back from the roads, and moved if a street comes onto it
    /// (`layout::resite`); not if it is built from something else (the station, from the railway).
    pub(crate) resite: bool,
    /// A track is laid from it to the nearest road (`layout::tracks`).
    pub(crate) track: Track,
    /// It is moved onto the road furniture it stands on (`layout::snap_spots`).
    pub(crate) snap: Snap,
    /// The surfaces its builder lays on its site higher than the site's paving (`Gen::top`
    /// over `roads::PAVE_Y`), which people stand on (`footing`'s `Asker::Feet`): the builder lays each
    /// from here, so that the ground stood on is the ground drawn.
    pub(crate) raised: &'static [Raised],
}

/// A level of a site its builder lays draped over the land higher than the paving: a
/// rectangle in the site's frame (`spots::local`: x along its front, z into it, the front at
/// z = -half), standing `y` above the ground.
pub(crate) struct Raised {
    pub(crate) rect: (f32, f32, f32, f32),
    pub(crate) y: f32,
}

/// The bus station's concourse: the island under its canopy, its paving 0.2 above the ground
/// (`town/places/busstation.rs`).
pub(crate) const CONCOURSE: Raised = Raised { rect: (-26.0, 1.0, 26.0, 9.0), y: 0.2 };
/// A pub's bowling green, its turf 0.17 above the ground (`town/pubs.rs`).
pub(crate) const BOWLING_GREEN: Raised = Raised { rect: (-25.0, 6.0, 7.0, 27.0), y: 0.17 };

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

/// Half the side of the football ground's site (`town/stadium.rs` builds to it).
pub const STADIUM_HALF: f32 = 52.0;

impl Site {
    /// A kind with no site: a name on the map, or something built at its point.
    pub(crate) const NAME: Site = Site { name: "", half: 0.0, square: true, unpaved: false, resite: true, track: Track::None, snap: Snap::None, raised: &[] };
    /// A kind with a 64 m site square to the map, paved round what is built on it.
    pub(crate) const SITE: Site = Site { half: 32.0, ..Site::NAME };
    /// A kind with a 64 m site that faces its road at any angle.
    pub(crate) const FREE_SITE: Site = Site { square: false, ..Site::SITE };
}

/// Every kind of named place, in the order of `town::places::KINDS`.
pub(crate) const SITES: &[Site] = &[
    Site { name: "church", ..Site::FREE_SITE },
    Site { name: "market", ..Site::FREE_SITE },
    Site { name: "busstation", raised: &[CONCOURSE], ..Site::FREE_SITE },
    Site { name: "scrapyard", ..Site::FREE_SITE },
    Site { name: "football", half: STADIUM_HALF, ..Site::FREE_SITE },
    Site { name: "allotments", ..Site::FREE_SITE },
    Site { name: "cemetery", ..Site::FREE_SITE },
    Site { name: "school", ..Site::FREE_SITE },
    Site { name: "field", ..Site::FREE_SITE },
    Site { name: "pub", raised: &[BOWLING_GREEN], ..Site::FREE_SITE },
    Site { name: "postoffice", ..Site::FREE_SITE },
    Site { name: "chippy", ..Site::FREE_SITE },
    Site { name: "shops", ..Site::FREE_SITE },
    Site { name: "supermarket", ..Site::SITE },
    Site { name: "power", ..Site::SITE },
    Site { name: "gasworks", ..Site::SITE },
    Site { name: "warehouse", ..Site::SITE },
    Site { name: "prison", ..Site::SITE },
    Site { name: "station", unpaved: true, resite: false, ..Site::SITE },
    Site { name: "farm", track: Track::Yard, ..Site::NAME },
    Site { name: "green", ..Site::NAME },
    Site { name: "camp", ..Site::NAME },
    Site { name: "bridge", ..Site::NAME },
    Site { name: "place", ..Site::NAME },
    Site { name: "hide", ..Site::NAME },
    Site { name: "docks", ..Site::NAME },
    Site { name: "mast", track: Track::Point, ..Site::NAME },
    Site { name: "trig", ..Site::NAME },
    Site { name: "enginehouse", track: Track::Point, ..Site::NAME },
    Site { name: "viaduct", ..Site::NAME },
    Site { name: "pier", ..Site::NAME },
    Site { name: "fair", ..Site::NAME },
    Site { name: "coursing", ..Site::NAME },
    Site { name: "horses", ..Site::NAME },
    Site { name: "amusements", ..Site::NAME },
    Site { name: "harbour", ..Site::NAME },
    Site { name: "phonebox", snap: Snap::Kerb, ..Site::NAME },
    Site { name: "door", snap: Snap::Door, ..Site::NAME },
    Site { name: "gate", snap: Snap::Lane, ..Site::NAME },
    Site { name: "folly", ..Site::NAME },
    Site { name: "clocks", ..Site::NAME },
    Site { name: "newbuild", ..Site::NAME },
    Site { name: "spire", ..Site::NAME },
    Site { name: "wayside", ..Site::NAME },
    Site { name: "grid", snap: Snap::Lane, ..Site::NAME },
    Site { name: "townhall", half: 30.0, ..Site::FREE_SITE },
];

/// An unknown kind of place: a 64 m site, square to the map, paved and empty.
static UNKNOWN: Site = Site { name: "?", ..Site::SITE };

/// The site of the kind of place called `kind` (a word that names none is taken for a plain
/// site, as `network.txt` has always let it be).
pub(crate) fn site(kind: &str) -> &'static Site {
    SITES.iter().find(|s| s.name == kind).unwrap_or(&UNKNOWN)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each kind is in the table once; a kind is found by its word, an unknown word is a plain
    /// paved square site; a site that faces its road at any angle has a site to face it with; the
    /// football ground is as big as its builder builds.
    #[test]
    fn every_kind_has_one_site_and_an_unknown_one_a_plain_square() {
        let mut names: Vec<&str> = SITES.iter().map(|s| s.name).collect();
        names.sort();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "a kind twice in the table");
        for s in SITES {
            let f = site(s.name);
            assert!(f.name == s.name && f.half == s.half && f.square == s.square && f.unpaved == s.unpaved, "{} not found", s.name);
            assert!(s.half >= 0.0 && (s.square || s.half > 0.0), "{}: faces its road with no site", s.name);
        }
        let u = site("no-such-kind");
        assert_eq!((u.name, u.half, u.square, u.unpaved, u.resite), ("?", 32.0, true, false, true));
        assert!(u.track == Track::None);
        assert_eq!(site("football").half, STADIUM_HALF);
        assert_eq!((Site::NAME.half, Site::SITE.half, Site::FREE_SITE.square), (0.0, 32.0, false));
    }
}
