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
