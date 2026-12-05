//! A cattle grid where a lane leaves enclosed land for the open moor: bars across the
//! carriageway over a pit, set level with the road between two kerbs of concrete; a short wing
//! of rails from the roadside wall to the grid on one side and, on the other, the bridle gate a
//! horse is led through (it stands open: nothing is kept on this moor but sheep, and the grid
//! holds those). The place's point is moved onto the lane's centre line, looking along it
//! (`layout::snap_spots`). Nothing of how anything drives or walks changes: the bars are drawn
//! on the road, whose height is the road's own. `docs/lanes/report.html`, "Cattle grids".
use super::*;
use crate::roads::layout::Place;
use crate::roads::{self, add, left, mul, Net, P};
use crate::town::far::col;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "grid",
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

/// Half its length along the road, and the bars' spacing.
const HALF_LEN: f32 = 1.3;
const BAR: f32 = 0.19;
const STEEL: u32 = 0x6f7377;
const PIT: u32 = 0x17181a;
const CONCRETE: u32 = 0x9a968c;
const TIMBER: u32 = 0x7b6f5c;

/// Half the carriageway of the lane it is on, and how far out the roadside wall stands.
fn widths(n: &Net, pl: &Place) -> (f32, f32) {
    n.nearest(pl.x, pl.z, 6.0).map_or((2.8, 4.75), |h| {
        let c = n.edges[h.edge as usize].class;
        (c.half(), c.corridor() + 0.45)
    })
}

/// A cattle grid as the simulation knows it (`core/src/cattle_grid.rs`: what rattles over it,
/// and the cob that will not): its middle on the lane's centre line, the way along the lane it
/// faces, half its length along the lane (the bars and the kerbs at each end) and half its width
/// across (the carriageway the bars span).
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub at: P,
    pub face: P,
    pub half_len: f32,
    pub half_w: f32,
}

/// Every cattle grid on the map.
pub fn grids() -> Vec<Grid> {
    let n = roads::net();
    n.layout.places.iter().filter(|p| p.kind == KIND.name).map(|p| Grid { at: [p.x, p.z], face: p.face, half_len: HALF_LEN + 0.22, half_w: widths(n, p).0 }).collect()
}

/// The road's surface at a point of it (the verge's or the ground's beside it).
fn top(q: P) -> f32 {
    crate::town::graph::road_top(q[0], q[1]).1.unwrap_or_else(|| ground_y(q[0], q[1]))
}

fn build(g: &mut Gen, n: &Net, at: &At) {
    let (c, f) = ([at.pl.x, at.pl.z], at.pl.face);
    let l = left(f);
    let (half, wall) = widths(n, at.pl);
    let turn = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), -f[1].atan2(f[0])).to_homogeneous();
    let on = |along: f32, across: f32| add(add(c, mul(f, along)), mul(l, across));
    // (each piece at the road's own height where it lies)
    let at_m = |along: f32, across: f32, dy: f32| {
        let q = on(along, across);
        tr(q[0], top(on(along, 0.0)) + dy, q[1]) * turn
    };
    // the pit, dark under the bars, and a concrete kerb across the road at each end
    g.p.col(PIT).cuboid_m(&at_m(0.0, 0.0, 0.012), v3(HALF_LEN * 2.0, 0.02, half * 2.0), (1.0, 1.0, 1.0));
    for e in [-1.0f32, 1.0] {
        g.p.col(CONCRETE).cuboid_m(&at_m(e * (HALF_LEN + 0.11), 0.0, 0.016), v3(0.22, 0.03, half * 2.0 + 0.3), (1.0, 1.0, 1.0));
    }
    // the bars: round steel tube across the road, worn bright; three bearers under them
    let nb = (HALF_LEN * 2.0 / BAR) as i32;
    for i in 0..nb {
        let s = -HALF_LEN + BAR * (i as f32 + 0.5) + (HALF_LEN * 2.0 - nb as f32 * BAR) * 0.5;
        g.p.col(STEEL).cuboid_m(&at_m(s, 0.0, 0.035), v3(0.07, 0.03, half * 2.0), (1.0, 1.0, 1.0));
    }
    for a in [-half * 0.66, 0.0, half * 0.66] {
        g.p.col(0x3a3c3e).cuboid_m(&at_m(0.0, a, 0.02), v3(HALF_LEN * 2.0, 0.025, 0.1), (1.0, 1.0, 1.0));
    }
    // each side: a post at the grid's corner and one at the wall, between them the wing
    for side in [-1.0f32, 1.0] {
        let (a, b) = (on(0.0, side * (half + 0.3)), on(0.0, side * (wall - 0.4)));
        for q in [a, b] {
            let gy = ground_y(q[0], q[1]);
            g.p.col(TIMBER).cuboid_m(&(tr(q[0], gy + 0.65, q[1]) * turn), v3(0.14, 1.4, 0.14), (1.0, 1.0, 1.0));
            g.c.obbs.push(Obb { cx: q[0], cz: q[1], ax: f[0], az: f[1], hx: 0.09, hz: 0.09, h: gy + 1.35, los: false });
        }
        let (ya, yb) = (ground_y(a[0], a[1]), ground_y(b[0], b[1]));
        let rail = |g: &mut Gen, p: P, q: P, h0: f32, h1: f32, t: f32| {
            let (m, d) = ([(p[0] + q[0]) * 0.5, (p[1] + q[1]) * 0.5], [q[0] - p[0], q[1] - p[1]]);
            let len = d[0].hypot(d[1]);
            let (y0, y1) = (ground_y(p[0], p[1]) + h0, ground_y(q[0], q[1]) + h1);
            let rot = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), -d[1].atan2(d[0])) * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), (y1 - y0).atan2(len));
            g.p.col(TIMBER).cuboid_m(&(tr(m[0], (y0 + y1) * 0.5, m[1]) * rot.to_homogeneous()), v3(len.hypot(y1 - y0), t, 0.04), (1.0, 1.0, 1.0));
        };
        if side > 0.0 {
            // three rails, fixed
            for h in [0.35, 0.75, 1.15] {
                rail(g, a, b, h, h, 0.09);
            }
            let m = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
            g.c.obbs.push(Obb { cx: m[0], cz: m[1], ax: l[0], az: l[1], hx: (wall - half - 0.7) * 0.5, hz: 0.08, h: (ya + yb) * 0.5 + 1.2, los: false });
        } else {
            // the bridle gate, hung on the wall's post and standing open along the wall, towards
            // the enclosed land
            let w = (wall - half - 0.9).max(1.2);
            let end = add(b, mul(f, -w));
            for h in [0.3, 0.55, 0.8, 1.1] {
                rail(g, b, end, h, h, 0.07);
            }
            rail(g, b, end, 0.3, 1.1, 0.06);
            let q = add(end, mul(f, 0.03));
            rail(g, q, add(q, mul(f, 0.07)), 0.7, 0.7, 0.86);
        }
    }
}

/// The two pairs of posts.
fn far(out: &mut FarCell, pl: &Place) {
    let (l, (half, wall)) = (left(pl.face), widths(roads::net(), pl));
    for o in [-wall + 0.4, -half - 0.3, half + 0.3, wall - 0.4] {
        let (x, z) = (pl.x + l[0] * o, pl.z + l[1] * o);
        col(&mut out.hard, TIMBER).cuboid(v3(x, ground_y(x, z) + 0.65, z), v3(0.14, 1.4, 0.14));
    }
}
