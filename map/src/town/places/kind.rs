//! What a kind of named place is (`place <kind> "<name>" x,z` in `network.txt`): one
//! `PlaceKind` for each, written in the kind's own file (`places/<kind>.rs`) and listed once in
//! `places::KINDS`. Everything that asks what a kind of place does, what stands in for it far off,
//! where a fingerpost points to it, looks here (`place_kind`), so that a new kind of place is a
//! new file and a line in that table. How big its site is and which way it faces is the layout's
//! (`roads::sites::SITES`, a line there too), which lays the sites before the town is built.
use super::*;
use crate::roads::layout::Place;
use crate::roads::sites::Site;
use crate::roads::{Net, P};

/// A kind of named place.
pub(crate) struct PlaceKind {
    /// Its word in `network.txt`.
    pub(crate) name: &'static str,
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

impl PlaceKind {
    /// A kind with nothing built, no fingerpost and nothing far off: a name on the map. Its site,
    /// if it takes one, is in `roads::sites::SITES`.
    pub(crate) const PLAIN: PlaceKind = PlaceKind {
        name: "",
        sign: None,
        skyline: false,
        reach: 0.0,
        build: None,
        far: None,
        paved: None,
        clear: None,
    };

    /// Its site as the layout lays it: its size, which way it faces, whether it is paved
    /// (`roads::sites::SITES`).
    pub(crate) fn site(&self) -> &'static Site {
        crate::roads::sites::site(self.name)
    }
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
        At {
            k,
            pl,
            f: F::facing(pl.x, pl.z, pl.face),
            rot,
        }
    }
}

/// An unknown kind of place: a 64 m site, square to the map, paved and empty.
static UNKNOWN: PlaceKind = PlaceKind {
    name: "?",
    ..PlaceKind::PLAIN
};

/// What the kind of place called `name` is (`places::KINDS`; a word that names none is taken
/// for a plain site, as `network.txt` has always let it be).
pub(crate) fn place_kind(name: &str) -> &'static PlaceKind {
    KINDS
        .iter()
        .copied()
        .find(|k| k.name == name)
        .unwrap_or(&UNKNOWN)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each kind is found by its word and has its line in the layout's table; a word that names
    /// none is a plain site with nothing built on it; a builder's frame turns the way the
    /// place's front looks.
    #[test]
    fn every_kind_is_found_by_its_word_with_its_site() {
        for k in KINDS {
            let f = place_kind(k.name);
            // (by what it has, not by the builder's address: a function's address is not one
            // and the same across a build's codegen units, and `newbuild`'s small builder came
            // out at two once another kind was added)
            assert!(
                f.name == k.name
                    && f.build.is_some() == k.build.is_some()
                    && f.far.is_some() == k.far.is_some()
                    && f.skyline == k.skyline,
                "{} not found",
                k.name
            );
            assert_eq!(
                k.site().name,
                k.name,
                "{} has no line in roads::sites::SITES",
                k.name
            );
        }
        let u = place_kind("no-such-kind");
        assert!(
            u.name == "?"
                && u.build.is_none()
                && u.far.is_none()
                && u.sign.is_none()
                && u.site().half == 32.0
        );
        let n = crate::roads::net();
        for k in 0..n.layout.places.len() {
            let at = At::new(n, k);
            let f = at.pl.face;
            // the lattice's way round of a face square to the map: 0 north (-z), 1 south, 2
            // west, 3 east (a slanting face goes north or south once it looks 30 degrees that
            // way, not to the nearest: only the warehouse uses it, on a square site)
            let want = [[0.0, -1.0], [0.0, 1.0], [-1.0, 0.0], [1.0, 0.0]][at.rot as usize];
            if f[0].abs().max(f[1].abs()) > 0.99 {
                assert!(
                    f[0] * want[0] + f[1] * want[1] > 0.99,
                    "{}: face {:?} turned {}",
                    at.pl.name,
                    f,
                    at.rot
                );
            }
        }
    }
}
