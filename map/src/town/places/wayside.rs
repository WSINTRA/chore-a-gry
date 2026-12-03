//! What stands by the way over the moor (`place wayside "<name>" x,z` in `network.txt`): the
//! small things a road over open country passes, so that the ride to the camp is not a mile of
//! heather with nothing to steer by. What is built is said by a word of the place's name
//! (`THINGS`): a sheepfold, a milestone, a cairn, a line of grouse butts, a roofless barn, snow
//! poles along the road, a spring's trough, a bield (a wall for sheep to stand behind), a seat,
//! a boundary stone, peat stacks, a passing place. Each is solid, stands where its line puts it (turned to the
//! nearest road), and has no name on the page's map (`graph::map_json`) and none in
//! `app::place_at`: scenery, not somewhere.
use super::*;
use crate::roads::layout::Place;
use crate::roads::{self, add, left, mul, sub, unit, Net, P};
use crate::town::drystone::wall;
use crate::town::far::col;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: NAME,
    // (the longest of them, the barn's walls and the butts' line, from its point)
    reach: 62.0,
    build: Some(build),
    far: Some(far),
    ..PlaceKind::PLAIN
};

/// The kind's word in `network.txt`.
pub const NAME: &str = "wayside";

const STONE: u32 = 0x77736a;
const STONE_LIGHT: u32 = 0x8a857a;

/// A thing by the way: the word of a place's name that asks for it, and its builder, given the
/// point and the unit vector from it to the nearest road.
type Thing = (&'static str, fn(&mut Gen, P, P));

const THINGS: &[Thing] = &[
    ("fold", fold),
    ("milestone", milestone),
    ("cairn", cairn),
    ("butts", butts),
    ("barn", barn),
    ("poles", poles),
    ("trough", trough),
    ("bield", bield),
    ("seat", seat),
    ("stone", stone),
    ("peat", peat),
    ("passing", passing),
];

fn thing(pl: &Place) -> Option<&'static Thing> {
    let name = pl.name.to_lowercase();
    THINGS.iter().find(|t| name.contains(t.0))
}

/// The unit vector from a point to the nearest road (north, with none within 80 m).
fn to_road(n: &Net, p: P) -> P {
    n.nearest(p[0], p[1], 80.0).map_or([0.0, -1.0], |h| {
        let ed = &n.edges[h.edge as usize];
        let (q, _) = roads::along(&ed.pts, &ed.cum, h.s);
        if roads::dist(q, p) < 0.1 { [0.0, -1.0] } else { unit(sub(q, p)) }
    })
}

fn build(g: &mut Gen, n: &Net, at: &At) {
    let p = [at.pl.x, at.pl.z];
    match thing(at.pl) {
        Some(t) => (t.1)(g, p, to_road(n, p)),
        None => debug_assert!(false, "wayside \"{}\": none of {:?}", at.pl.name, THINGS.iter().map(|t| t.0).collect::<Vec<_>>()),
    }
}

/// Far off: the barn's two gables and the fold's ring as low grey boxes; the rest is too small
/// to be seen from where the real tile is not.
fn far(out: &mut FarCell, pl: &Place) {
    let y = ground_y(pl.x, pl.z);
    match thing(pl).map(|t| t.0) {
        Some("barn") => {
            col(&mut out.soft, STONE).cuboid(v3(pl.x, y + 1.4, pl.z), v3(8.0, 2.8, 5.0));
        }
        Some("fold") => {
            col(&mut out.soft, STONE).cuboid(v3(pl.x, y + 0.5, pl.z), v3(7.0, 1.0, 7.0));
        }
        _ => {}
    }
}

/// A point `along` metres toward the road and `across` to the left of that, from `p`.
fn off(p: P, d: P, along: f32, across: f32) -> P {
    add(add(p, mul(d, along)), mul(left(d), across))
}

/// A box of stone (or anything) standing on the ground at `c`, turned to `d`, `size` (across,
/// high, along `d`), its foot `sink` into the ground, leaning by `lean` radians; solid if `hard`.
fn block(g: &mut Gen, c: P, d: P, size: V3, sink: f32, lean: f32, hex: u32, hard: bool) {
    on_ground(g, c[0], c[1], |g| {
        let rot = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), d[0].atan2(d[1])) * UnitQuaternion::from_axis_angle(&Vector3::x_axis(), lean);
        g.p.col(hex).cuboid_m(&(tr(c[0], size.y * 0.5 - sink, c[1]) * rot.to_homogeneous()), size, (1.0, 1.0, 1.0));
        if hard {
            g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: d[0], az: d[1], hx: size.z * 0.5, hz: size.x * 0.5, h: size.y - sink, los: false });
        }
    });
}

/// A sheepfold: a square pen of dry-stone wall, seven metres a side, a gap in the side to the
/// road for the sheep to be driven in at, and a hurdle leant by it.
fn fold(g: &mut Gen, p: P, d: P) {
    let h = 3.5;
    let c = |a: f32, b: f32| off(p, d, a, b);
    wall(g, c(-h, -h), c(-h, h), false);
    wall(g, c(-h, h), c(h, h), true);
    wall(g, c(-h, -h), c(h, -h), false);
    wall(g, c(h, -h), c(h, -0.9), false);
    wall(g, c(h, 0.9), c(h, h), false);
    // the hurdle: four rails and two uprights, leant on the wall inside the gap
    let q = c(h - 0.5, 1.6);
    for k in 0..4 {
        block(g, add(q, [0.0, 0.0]), left(d), v3(0.04, 0.07, 1.7), -(0.2 + k as f32 * 0.22), 0.0, 0x6b5236, false);
    }
    for s in [-0.75f32, 0.75] {
        block(g, add(q, mul(left(d), s)), left(d), v3(0.05, 1.0, 0.07), 0.0, 0.0, 0x6b5236, false);
    }
}

/// A milestone: a low stone with a rounded head, limewashed, a black band at its foot.
fn milestone(g: &mut Gen, p: P, d: P) {
    block(g, p, d, v3(0.42, 0.78, 0.2), 0.1, -0.06, 0xdedcd2, true);
    block(g, p, d, v3(0.44, 0.24, 0.22), 0.1, -0.06, 0x2b2b2b, false);
    block(g, off(p, d, 0.0, 0.0), d, v3(0.3, 0.86, 0.18), 0.1, -0.06, 0xdedcd2, false);
}

/// A walkers' cairn (the trig points': `trig::cairn`).
fn cairn(g: &mut Gen, p: P, _: P) {
    on_ground(g, p[0], p[1], |g| super::trig::cairn(g, p[0], p[1]));
}

/// A line of four grouse butts across the hill, 22 m apart: each a horseshoe of dry-stone wall
/// open to the back, a turf top.
fn butts(g: &mut Gen, p: P, d: P) {
    for k in 0..4 {
        let c = off(p, d, 0.0, (k as f32 - 1.5) * 22.0);
        let q = |a: f32, b: f32| off(c, d, a, b);
        wall(g, q(1.1, -1.3), q(1.1, 1.3), false);
        wall(g, q(-1.0, -1.3), q(1.1, -1.3), false);
        wall(g, q(-1.0, 1.3), q(1.1, 1.3), false);
        // (the turf on the front wall's top)
        block(g, q(1.1, 0.0), d, v3(2.9, 0.16, 0.62), -1.18, 0.0, 0x6f7a45, false);
    }
}

/// A field barn with its roof gone: four walls to the eaves in dry stone, a doorway to the
/// road, the two gables still standing over them, one corner fallen.
fn barn(g: &mut Gen, p: P, d: P) {
    let (hx, hz) = (4.2, 2.6);
    let c = |a: f32, b: f32| off(p, d, a, b);
    // (along `d` is the barn's depth, across it its length)
    wall(g, c(hz, -hx), c(hz, -0.8), false);
    wall(g, c(hz, 0.8), c(hz, hx), false);
    wall(g, c(-hz, -hx), c(-hz, hx), true);
    wall(g, c(-hz, -hx), c(hz, -hx), false);
    wall(g, c(-hz, hx), c(hz, hx), false);
    // the gables: courses stepping in to the ridge, on the two end walls
    for s in [-1.0f32, 1.0] {
        for (k, (w, y)) in [(4.9f32, 1.0f32), (4.0, 1.7), (3.0, 2.4), (1.9, 3.0), (0.8, 3.5)].iter().enumerate() {
            // (the far gable has lost its top)
            if s > 0.0 && k > 2 {
                continue;
            }
            block(g, c(0.0, s * hx), left(d), v3(0.5, 0.75, *w), -*y, 0.0, if k % 2 == 0 { STONE } else { 0x6e6a60 }, false);
        }
        let m = c(0.0, s * hx);
        on_ground(g, m[0], m[1], |g| {
            g.c.obbs.push(Obb { cx: m[0], cz: m[1], ax: d[0], az: d[1], hx: hz, hz: 0.3, h: if s > 0.0 { 3.1 } else { 4.2 }, los: true });
        });
    }
    // the lintel over the doorway, fallen across it, and stones from the corner
    block(g, c(hz + 0.5, 0.2), left(d), v3(0.3, 0.24, 2.1), 0.02, 0.0, STONE_LIGHT, true);
    for k in 0..7 {
        let r = |salt: u32| (hash(k, (p[0] * 10.0) as i32 ^ (p[1] * 10.0) as i32, salt) & 0xffff) as f32 / 65535.0;
        let q = c(-hz - 0.6 - 1.6 * r(701), -hx - 0.4 + 2.4 * r(702));
        block(g, q, [r(703) - 0.5, 0.6], v3(0.3 + 0.2 * r(704), 0.2, 0.26 + 0.2 * r(705)), 0.04, (r(706) - 0.5) * 0.5, [STONE, 0x6e6a60, 0x66625a][k as usize % 3], false);
    }
}

/// Snow poles: tall posts in black and white bands beside the road, every 28 m for 112 m,
/// first one side and then the other, to show where the road is when the moor is white.
fn poles(g: &mut Gen, p: P, _: P) {
    let n = roads::net();
    let Some(h) = n.nearest(p[0], p[1], 80.0) else { return };
    let ed = &n.edges[h.edge as usize];
    let out = ed.class.half() + ed.class.verge() + 0.9;
    for k in -2i32..=2 {
        let s = h.s + k as f32 * 28.0;
        if s < ed.ta + 6.0 || s > ed.len - ed.tb - 6.0 {
            continue;
        }
        let (q, dir) = roads::along(&ed.pts, &ed.cum, s);
        let side = if k.rem_euclid(2) == 0 { 1.0 } else { -1.0 };
        let c = add(q, mul(left(dir), side * out));
        // (none in another road, nor in a beck)
        if n.clearance(c, |_| true, |c| c.half()) < 0.6 || roads::ground::water_level(c[0], c[1]).is_some() {
            continue;
        }
        on_ground(g, c[0], c[1], |g| {
            for b in 0..6 {
                g.p.col(if b % 2 == 0 { 0x1e1e1e } else { 0xe8e6dc }).cuboid(v3(c[0], 0.2 + b as f32 * 0.4, c[1]), v3(0.09, 0.4, 0.09));
            }
            g.c.colliders.push(Collider { min_x: c[0] - 0.07, max_x: c[0] + 0.07, min_z: c[1] - 0.07, max_z: c[1] + 0.07, h: 2.4, los: false });
        });
    }
}

/// A spring's trough: a long stone trough full to the brim, the spring's pipe out of a slab
/// set on edge behind it, the ground worn dark in front.
fn trough(g: &mut Gen, p: P, d: P) {
    block(g, p, d, v3(1.9, 0.5, 0.7), 0.06, 0.0, STONE, true);
    block(g, p, d, v3(1.66, 0.04, 0.5), -0.4, 0.0, 0x3d5560, false);
    let back = off(p, d, -0.6, 0.0);
    block(g, back, d, v3(1.2, 0.95, 0.16), 0.1, 0.05, 0x6e6a60, true);
    block(g, off(p, d, -0.42, 0.0), d, v3(0.05, 0.05, 0.3), -0.62, 0.0, 0x4a3a2c, false);
    block(g, off(p, d, 0.9, 0.0), d, v3(2.6, 0.03, 1.1), 0.0, 0.0, 0x4d4636, false);
}

/// A bield: two lengths of dry-stone wall in a cross, for sheep to stand out of the wind
/// whichever way it blows.
fn bield(g: &mut Gen, p: P, d: P) {
    wall(g, off(p, d, -5.0, 0.0), off(p, d, 5.0, 0.0), false);
    wall(g, off(p, d, 0.0, -5.0), off(p, d, 0.0, -0.4), false);
    wall(g, off(p, d, 0.0, 0.4), off(p, d, 0.0, 5.0), true);
}

/// A seat looking the way the land falls: two stone ends and a plank, and a flat stone for
/// the feet.
fn seat(g: &mut Gen, p: P, _: P) {
    // (downhill: the way the view is)
    let (gx, gz) = (ground_y(p[0] + 3.0, p[1]) - ground_y(p[0] - 3.0, p[1]), ground_y(p[0], p[1] + 3.0) - ground_y(p[0], p[1] - 3.0));
    let d = if gx.hypot(gz) < 0.02 { [1.0, 0.0] } else { unit([-gx, -gz]) };
    for s in [-0.8f32, 0.8] {
        block(g, off(p, d, 0.0, s), d, v3(0.22, 0.5, 0.46), 0.08, 0.0, STONE, false);
    }
    block(g, p, d, v3(2.0, 0.07, 0.44), -0.42, 0.0, 0x6b5236, false);
    block(g, off(p, d, -0.26, 0.0), d, v3(2.0, 0.3, 0.05), -0.62, -0.12, 0x6b5236, false);
    block(g, off(p, d, 0.6, 0.0), d, v3(1.5, 0.06, 0.6), 0.0, 0.0, 0x66625a, false);
    on_ground(g, p[0], p[1], |g| {
        g.c.obbs.push(Obb { cx: p[0], cz: p[1], ax: d[0], az: d[1], hx: 0.3, hz: 1.0, h: 0.9, los: false });
    });
}

/// A boundary stone: a tall rough pillar, leaning with its years, a smaller one fallen by it.
fn stone(g: &mut Gen, p: P, d: P) {
    block(g, p, d, v3(0.46, 1.75, 0.3), 0.3, 0.09, STONE, true);
    block(g, off(p, d, 0.1, 1.5), [d[1], d[0]], v3(0.34, 0.26, 1.2), 0.05, 0.0, 0x6e6a60, true);
}

/// Peat stacks by a cutting: three low black ricks of turves, and the cut face behind them.
fn peat(g: &mut Gen, p: P, d: P) {
    for k in 0..3 {
        let c = off(p, d, 0.0, (k as f32 - 1.0) * 3.4);
        for (row, (w, y)) in [(1.5f32, 0.0f32), (1.15, 0.3), (0.75, 0.6)].iter().enumerate() {
            block(g, c, d, v3(2.2, 0.32, *w), -*y, 0.0, if row == 1 { 0x2e251d } else { 0x3a2f24 }, row == 0);
        }
    }
    block(g, off(p, d, -2.6, 0.0), d, v3(11.0, 0.5, 0.5), 0.12, 0.3, 0x2a221b, false);
}

/// A passing place on a single-track road: a bay worn bare beside the carriageway on the
/// place's side, a dozen metres long and tapered at both ends, and at its back the sign of the
/// time, a plain white diamond on a post (`docs/lanes/report.html`, "Passing places"). The bay
/// lies on the ground as the verge does; only the post is solid.
fn passing(g: &mut Gen, p: P, d: P) {
    let n = roads::net();
    let Some(h) = n.nearest(p[0], p[1], 80.0) else { return };
    let ed = &n.edges[h.edge as usize];
    let half = ed.class.half();
    let side = if roads::dot(left(roads::along(&ed.pts, &ed.cum, h.s).1), d) < 0.0 { 1.0 } else { -1.0 };
    let tex_id = if ed.class == roads::Class::Track { crate::tex::T_BANK } else { crate::tex::T_TARMAC };
    let (tu, tv) = crate::tex::tile_m(tex_id);
    let l = g.lift;
    const LEN: f32 = 13.0;
    const WIDE: f32 = 2.5;
    let row = |k: i32| {
        let t = k as f32 / 6.0;
        let s = (h.s + (t - 0.5) * LEN).clamp(0.0, ed.len);
        let (q, dir) = roads::along(&ed.pts, &ed.cum, s);
        // (full width over the middle half, drawn in to nothing at each end)
        let w = WIDE * (1.0 - ((t - 0.5).abs() * 4.0 - 1.0).clamp(0.0, 1.0)).max(0.05);
        [half - 0.3, half + w].map(|o| {
            let c = add(q, mul(left(dir), side * o));
            v3(c[0], ground_y(c[0], c[1]) + 0.035 - l, c[1])
        })
    };
    for k in 0..6 {
        let (a, b) = (row(k), row(k + 1));
        let q = [a[0], b[0], b[1], a[1]];
        let uv = q.map(|v| (v.x / tu, v.z / tv));
        let geo = g.p.tex(tex_id);
        if (q[1] - q[0]).cross(&(q[2] - q[0])).y >= 0.0 { geo.quad(q, uv) } else { geo.quad([q[3], q[2], q[1], q[0]], [uv[3], uv[2], uv[1], uv[0]]) }
    }
    // the sign, at the place's point, its face to the road
    on_ground(g, p[0], p[1], |g| {
        let turn = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), d[0].atan2(d[1]));
        g.p.col(0x8d9094).cuboid_m(&(tr(p[0], 0.85, p[1]) * turn.to_homogeneous()), v3(0.07, 1.7, 0.07), (1.0, 1.0, 1.0));
        let plate = turn * UnitQuaternion::from_axis_angle(&Vector3::z_axis(), std::f32::consts::FRAC_PI_4);
        let c = add(p, mul(d, 0.05));
        g.p.col(0xe9e8e2).cuboid_m(&(tr(c[0], 1.72, c[1]) * plate.to_homogeneous()), v3(0.46, 0.46, 0.02), (1.0, 1.0, 1.0));
        g.c.colliders.push(Collider { min_x: p[0] - 0.06, max_x: p[0] + 0.06, min_z: p[1] - 0.06, max_z: p[1] + 0.06, h: 1.95, los: false });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every wayside place in the map names a thing there is, stands clear of every road (a
    /// vehicle's width beyond the carriageway; the snow poles are put by their road themselves)
    /// and out of the becks, and they are some way apart.
    #[test]
    fn every_wayside_thing_is_one_there_is_and_stands_off_the_roads() {
        let n = roads::net();
        let ps: Vec<&Place> = n.layout.places.iter().filter(|p| p.kind == NAME).collect();
        assert!(ps.len() >= 10, "{} wayside things", ps.len());
        for (i, pl) in ps.iter().enumerate() {
            let t = thing(pl).unwrap_or_else(|| panic!("wayside \"{}\" is none of the things", pl.name));
            let p = [pl.x, pl.z];
            if t.0 != "poles" {
                let c = n.clearance(p, |_| true, |c| c.half());
                assert!(c > if matches!(t.0, "barn" | "fold" | "butts" | "bield") { 7.0 } else { 1.6 }, "\"{}\" is {c:.1} m from a carriageway", pl.name);
            }
            assert!(roads::ground::water_level(p[0], p[1]).is_none(), "\"{}\" is in a beck", pl.name);
            for q in &ps[i + 1..] {
                assert!(roads::dist(p, [q.x, q.z]) > 40.0, "\"{}\" and \"{}\" are on top of one another", pl.name, q.name);
            }
            let d = to_road(n, p);
            assert!((roads::dot(d, d) - 1.0).abs() < 1e-3);
        }
    }

    /// Each is solid: its tile holds something to walk into within a few metres of its point
    /// (the poles: by their road).
    #[test]
    fn every_wayside_thing_is_solid() {
        let n = roads::net();
        for pl in n.layout.places.iter().filter(|p| p.kind == NAME) {
            let (ci, cj) = crate::grid::cell_of(pl.x, pl.z);
            let cell = crate::town::gen_cell(ci, cj).0;
            let near = |x: f32, z: f32| (x - pl.x).hypot(z - pl.z) < 60.0;
            let solid = cell.colliders.iter().any(|c| near((c.min_x + c.max_x) * 0.5, (c.min_z + c.max_z) * 0.5)) || cell.obbs.iter().any(|o| near(o.cx, o.cz));
            assert!(solid, "\"{}\" has nothing solid by it", pl.name);
        }
    }
}
