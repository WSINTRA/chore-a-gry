//! Places by name, at run time: the same lookup the harness's `place <name>` command uses
//! (`App::command` calls `find` too), so story files never hold coordinates and keep working when
//! the town is redrawn.

/// Where a named place is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    /// The middle of the place.
    pub(crate) cx: f32,
    pub(crate) cz: f32,
    /// The pavement in front of it, where `place <name>` stands the player.
    pub(crate) x: f32,
    pub(crate) z: f32,
    /// Unit vector from that spot towards the place (the way someone stood there looks).
    pub(crate) fx: f32,
    pub(crate) fz: f32,
}

impl Spot {
    /// Heading (0 = +z) of someone looking at the place from in front of it.
    pub fn heading(&self) -> f32 {
        self.fx.atan2(self.fz)
    }
    /// A point `right` metres to the right of and `fwd` metres towards the place from the spot.
    pub fn front(&self, right: f32, fwd: f32) -> (f32, f32) {
        // facing (fx, fz), the right hand is (-fz, fx)
        (self.x + self.fx * fwd - self.fz * right, self.z + self.fz * fwd + self.fx * right)
    }
}

/// How far in front of a house's front door the spot of a `door` place is: its front garden
/// (5.3 m, `town::council_block`) and a step onto the pavement.
const DOOR_OUT: f32 = 6.5;

/// Finds a place by any part of its name (any case), and a spot in front of it looking at it:
/// for a landmark on a site of its own, just inside the front of the site; for anything else the
/// pavement or verge of the road in front of it.
pub fn find(name: &str) -> Option<Spot> {
    let want = name.trim().to_lowercase();
    if want.is_empty() {
        return None;
    }
    let n = crate::roads::net();
    let k = n.place_index(&want)?;
    let pl = &n.layout.places[k];
    let (front, face) = n.place_front(k);
    // a site: just inside its front, on its own paving (where marks were measured from on the
    // old town's blocks); anything else: the pavement or verge of the road in front of it
    let p = if pl.half > 0.0 {
        crate::roads::add([pl.x, pl.z], crate::roads::mul(face, pl.half - 1.0))
    } else if pl.kind == "door" {
        // a front door (moved onto a house's, facing its road: `roads::layout::snap_spots`):
        // straight out from it, through the front garden to the pavement just outside the gate,
        // so that marks in front of it are on its path whatever road is nearest
        crate::roads::add(front, crate::roads::mul(face, DOOR_OUT))
    } else {
        match n.place_spot(k) {
            Some(sp) if crate::roads::dist(n.out(sp, 0.0), front) < 60.0 => n.pave(sp),
            _ => crate::roads::add(front, crate::roads::mul(face, 2.0)),
        }
    };
    let look = if pl.half > 0.0 { [pl.x, pl.z] } else { front };
    let f = crate::roads::unit(crate::roads::sub(look, p));
    Some(Spot { cx: pl.x, cz: pl.z, x: p[0], z: p[1], fx: f[0], fz: f[1] })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A spot's frame: straight ahead is towards the place, `right` the right hand of someone
    /// stood there facing it (the game's x runs to the left of +z), and the heading the way
    /// they face.
    #[test]
    fn a_spot_faces_its_place_with_right_on_its_right() {
        let s = Spot { cx: 0.0, cz: 10.0, x: 0.0, z: 0.0, fx: 0.0, fz: 1.0 };
        assert_eq!(s.front(0.0, 3.0), (0.0, 3.0));
        assert_eq!(s.front(2.0, 0.0), (-2.0, 0.0));
        assert_eq!(s.heading(), 0.0);
        let e = Spot { fx: 1.0, fz: 0.0, ..s };
        assert_eq!(e.front(2.0, 1.0), (1.0, 2.0));
        assert!((e.heading() - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }

    /// Every place on the map is found by its name in any case, with a spot near it facing it
    /// (a site's from just inside its front); nothing is found for no name or one the map does
    /// not have.
    #[test]
    fn every_place_is_found_by_name_with_a_spot_facing_it() {
        assert_eq!(find(""), None);
        assert_eq!(find("   "), None);
        assert_eq!(find("Nowhere At All Street"), None);
        let n = crate::roads::net();
        let mut own = 0;
        for pl in &n.layout.places {
            let s = find(&pl.name).unwrap_or_else(|| panic!("{} not found", pl.name));
            assert_eq!(find(&pl.name.to_uppercase()), Some(s), "{}: not found by its name in capitals", pl.name);
            assert!((s.fx.hypot(s.fz) - 1.0).abs() < 1e-3, "{}: facing {:?}", pl.name, (s.fx, s.fz));
            if (s.cx, s.cz) == (pl.x, pl.z) {
                own += 1;
                let d = (s.cx - s.x).hypot(s.cz - s.z);
                assert!(d < 120.0, "{}: the spot is {d} m from the place", pl.name);
                if pl.half > 0.0 {
                    assert!((s.cx - s.x) * s.fx + (s.cz - s.z) * s.fz > 0.0, "{}: the spot faces away from its site", pl.name);
                }
            }
        }
        assert!(own * 10 >= n.layout.places.len() * 9, "only {own} of {} places found as themselves", n.layout.places.len());
    }
}
