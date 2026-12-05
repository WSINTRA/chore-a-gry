//! Where a match is trotted (H12): point to point on the country lanes, from a start where the
//! two traps line up to a mark (a wayside thing on the moor, a turning), 0.8–2 km. A course is
//! the nearside lane's line along the roads between them (`ride_on::line`), the traps' way
//! along it measured as metres from the start.
use crate::roads::{self, dist, P};

/// A course as it is laid out on the roads.
#[derive(Clone, Debug)]
pub(crate) struct Course {
    /// Its key (`trot match <key>`, the scenario's `match-<key>`).
    pub(crate) key: &'static str,
    /// Where it runs and to what, as the HUD says it.
    pub(crate) says: &'static str,
    /// The nearside lane's line from the start to the mark, a point every two metres or so.
    pub(crate) pts: Vec<P>,
    cum: Vec<f32>,
    /// How far to the right of the line the other lane runs, at each point: twice the road's
    /// lane offset (`roads::Class::lane`), none on a road too narrow for two abreast.
    room: Vec<f32>,
    /// Metres from the start to the mark.
    pub(crate) len: f32,
}

/// What a course is made from: the roads it runs along (junction to junction), the points
/// nearest its start and its mark.
struct Plan {
    key: &'static str,
    says: &'static str,
    way: fn() -> Vec<u32>,
    from: P,
    to: P,
}

/// The road from The Green to the moor and down Raven Gill Lane (the moor ride's), as one.
fn moor_way() -> Vec<u32> {
    let (mut town, lane) = crate::ride_on::ways();
    town.extend(lane.iter().skip(1));
    town
}

fn keld_way() -> Vec<u32> {
    crate::ride_on::named("Keld Lane", [-2000.0, -590.0])
}

/// The courses, in the order the offers come round.
const PLANS: &[Plan] = &[
    // off the viaduct's end, over the moor road and up Raven Howe Road, to the cairn on Raven
    // Gill Lane
    Plan { key: "raven-gill", says: "FROM THE VIADUCT END TO RAVEN GILL CAIRN", way: moor_way, from: [-1375.0, -1024.0], to: [-2055.0, -1337.0] },
    // the top of Keld Lane down past the quarry car park to the Keld Green turn
    Plan { key: "keld-lane", says: "DOWN KELD LANE TO THE KELD GREEN TURN", way: keld_way, from: [-2012.0, -545.0], to: [-2405.0, 330.0] },
];

/// Every course, laid out once.
pub(crate) fn all() -> &'static [Course] {
    static ALL: std::sync::OnceLock<Vec<Course>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| PLANS.iter().filter_map(lay).collect())
}

/// The course with this key.
pub(crate) fn find(key: &str) -> Option<usize> {
    all().iter().position(|c| c.key == key)
}

fn lay(p: &Plan) -> Option<Course> {
    let line = crate::ride_on::line(&(p.way)());
    let near = |q: P| (0..line.len()).min_by(|a, b| dist(line[*a], q).total_cmp(&dist(line[*b], q)));
    let (a, b) = (near(p.from)?, near(p.to)?);
    if b <= a + 2 {
        return None;
    }
    let pts = line[a..=b].to_vec();
    let cum = roads::cumlen(&pts);
    let len = *cum.last()?;
    let n = roads::net();
    let room = pts.iter().map(|q| n.nearest_where(q[0], q[1], 12.0, |_, _| true).map_or(0.0, |h| n.edges[h.edge as usize].class.lane() * 2.0)).collect();
    Some(Course { key: p.key, says: p.says, pts, cum, room, len })
}

impl Course {
    /// Where a trap at `at` is along the course, metres from the start, looked for near `hint`
    /// (where it was last: the course may come back near itself), and how far off the line it
    /// is to the right (positive) or left.
    pub(crate) fn along(&self, at: P, hint: f32) -> (f32, f32) {
        let k0 = self.index(hint);
        let lo = k0.saturating_sub(30);
        let hi = (k0 + 60).min(self.pts.len() - 1);
        let mut best = (f32::MAX, 0.0f32, 0.0f32);
        for k in lo..hi {
            let (a, b) = (self.pts[k], self.pts[k + 1]);
            let (d, t) = roads::seg_dist(at, a, b);
            if d < best.0 {
                let ab = roads::sub(b, a);
                // (to the right of the way along it, as `at` puts it: `roads::left`'s other side)
                let side = -roads::cross(roads::sub(at, a), ab).signum();
                best = (d, self.cum[k] + (self.cum[k + 1] - self.cum[k]) * t, side * d);
            }
        }
        (best.1, best.2)
    }

    /// The point `s` metres along, moved `side` metres to the right of the line, and the
    /// heading of the line there.
    pub(crate) fn at(&self, s: f32, side: f32) -> (P, f32) {
        let k = self.index(s).min(self.pts.len() - 2);
        let (a, b) = (self.pts[k], self.pts[k + 1]);
        let seg = (self.cum[k + 1] - self.cum[k]).max(1e-3);
        let t = ((s - self.cum[k]) / seg).clamp(0.0, 1.0);
        let d = roads::unit(roads::sub(b, a));
        // (to the right of the way along it: x and z, (dz, -dx))
        let p = [a[0] + (b[0] - a[0]) * t - d[1] * side, a[1] + (b[1] - a[1]) * t + d[0] * side];
        (p, d[0].atan2(d[1]))
    }

    /// How far to the right of the line the other lane runs from `s` to `s + ahead` metres
    /// along (the narrowest of it).
    pub(crate) fn room(&self, s: f32, ahead: f32) -> f32 {
        let (a, b) = (self.index(s), self.index(s + ahead));
        self.room[a..=b.max(a)].iter().copied().fold(f32::MAX, f32::min)
    }

    /// The index of the point at or before `s` metres along.
    fn index(&self, s: f32) -> usize {
        self.cum.partition_point(|c| *c <= s).saturating_sub(1)
    }
}
