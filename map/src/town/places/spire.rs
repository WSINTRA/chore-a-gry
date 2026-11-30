//! The Vertical Pier on the Front (the place kind and this file keep its first name, `spire`): the council's landmark for the year 2000, a white tower on
//! the promenade with a stair winding four times round its core to an open look-out at the top,
//! skirted under its outer edge in perforated steel, teal and gold a turn about, like a
//! helter-skelter; a café in its foot. (An original stand-in, after the "vertical piers" seaside
//! towns have put up in place of the piers they lost.)
//!
//! Its stair is climbed: `level_under` gives the player the stair under his feet, one turn over
//! another, and the look-out (`footing`'s `STAIRS`); `keep` keeps him on the stair between the
//! core and the balustrade, and everything else off the tower but at the stair's foot (its
//! tile's `Cell::keeps`: `World::collide_circle_at`, `World::blocked`). Nobody else climbs it.
use super::*;
use crate::roads::layout::Place;
use crate::roads::Net;
use crate::town::far::col;

pub(in crate::town) const KIND: PlaceKind = PlaceKind {
    name: "spire",
    reach: 10.0,
    build: Some(build),
    far: Some(far),
    clear: Some(clear),
    ..PlaceKind::PLAIN
};

/// The white rendered core.
const R_CORE: f32 = 3.0;
/// The stair runs round it from here ...
const R_IN: f32 = 3.05;
/// ... to here, its balustrade a little inside the edge.
const R_OUT: f32 = 4.6;
const R_RAIL: f32 = 4.52;
/// The skirts hang outside the stair's edge ...
const R_RIB: f32 = 4.85;
/// ... this far under the treads, this deep.
const RIB_DROP: f32 = 0.3;
const RIB_H: f32 = 1.5;
/// Turns of the stair, metres it climbs in one, treads to a turn.
const TURNS: usize = 4;
const PITCH: f32 = 5.0;
const PER_TURN: usize = 40;
const RISE: f32 = PITCH / PER_TURN as f32;
/// The look-out's floor over the stair's foot.
pub(crate) const TOP: f32 = PITCH * TURNS as f32;
/// The lantern on the core over the look-out.
const R_LANTERN: f32 = 1.4;
/// Where the stair starts, round from east (+x) towards south (+z): its foot looks west, to the
/// promenade and the town.
const FOOT: f32 = PI;
/// How far round from its foot the stair is open to step onto from the promenade.
const ENTRY: f32 = 0.5;
/// The look-out's floor covers half the round over the first turn of the stair; the other half,
/// over the last climb up to it, is open.
const DECK: f32 = PI;

const WHITE: u32 = 0xeeeae0;
const STEEL: u32 = 0x8a9399;
const DARK: u32 = 0x37434b;
const TEAL: u32 = 0x23a0a0;
const GOLD: u32 = 0xf0b92a;

/// Nothing grows round its foot.
fn clear(p: &Place, c: crate::roads::P) -> bool {
    (c[0] - p.x).hypot(c[1] - p.z) < R_RIB + 4.0 + crate::town::hedge::REACH
}

fn build(g: &mut Gen, _: &Net, at: &At) {
    spire(g, at.pl.x, at.pl.z);
    // solid as `keep` has it, to whatever moves in this tile's world
    if !g.c.keeps.iter().any(|k| (k.x, k.z) == (at.pl.x, at.pl.z)) {
        g.c.keeps.push(Keep {
            x: at.pl.x,
            z: at.pl.z,
            r: R_OUT + 0.4,
            keep,
        });
    }
}

/// The spire, if the map has one: its middle and the height of its foot, the ground there as the
/// simulation has it (the player on the promenade stands on it, `footing`'s `Asker::Walker`; the paving is
/// drawn `PAVE_Y` over it, the first tread just over that).
fn spire_at() -> Option<(f32, f32, f32)> {
    static S: std::sync::OnceLock<Option<(f32, f32, f32)>> = std::sync::OnceLock::new();
    *S.get_or_init(|| {
        let p = crate::roads::net()
            .layout
            .places
            .iter()
            .find(|p| p.kind == "spire")?;
        Some((p.x, p.z, ground_y(p.x, p.z)))
    })
}

/// Does the spire stand on the Front's tile that starts at `z0` (the seafront leaves its own
/// shelter and bin out there)?
pub(in crate::town) fn on_tile(z0: f32) -> bool {
    spire_at().is_some_and(|(_, z, _)| z >= z0 - 8.0 && z < z0 + crate::grid::CELL + 8.0)
}

/// A point round the spire: its distance from the middle, and how far round it is from the
/// stair's foot (0..TAU, the way the stair climbs).
fn polar(x: f32, z: f32, cx: f32, cz: f32) -> (f32, f32) {
    let (dx, dz) = (x - cx, z - cz);
    (dx.hypot(dz), (dz.atan2(dx) - FOOT).rem_euclid(TAU))
}

/// The point at `d` from the middle, `a` round from the foot.
fn at(cx: f32, cz: f32, d: f32, a: f32) -> (f32, f32) {
    (cx + d * (FOOT + a).cos(), cz + d * (FOOT + a).sin())
}

/// The highest turn of the stair or the floor of the look-out at a point no higher than `reach`
/// (`footing`'s `STAIRS`). The stair is walked as the slope through the middles of its treads'
/// tops (they are drawn 6 cm either side of it at their edges), so that he walks up it as he
/// walks up a hill, and onto its foot from the promenade.
pub(crate) fn level_under(x: f32, z: f32, reach: f32) -> Option<f32> {
    let (cx, cz, base) = spire_at()?;
    let (d, a) = polar(x, z, cx, cz);
    if d > R_OUT + 0.05 {
        return None;
    }
    let mut best: Option<f32> = None;
    let mut take = |y: f32| {
        if y <= reach && best.map_or(true, |b| y > b) {
            best = Some(y);
        }
    };
    if d <= R_CORE || a <= DECK {
        take(base + TOP);
    }
    if d >= R_IN - 0.05 {
        for k in 0..TURNS {
            take(base + ((a / TAU + k as f32) * PITCH + RISE * 0.5).min(TOP));
        }
    }
    best
}

/// Keeps a circle of radius `r` whose feet are at `feet` where it may be about the spire, and
/// says which way it was pushed: off the tower altogether from the promenade (a vehicle, a
/// passer-by: `feet` minus infinity) but onto the foot of the stair on foot; on the stair
/// between the core and the balustrade; on the look-out inside its rail, off the lantern and out
/// of the open half over the last climb but where the stair comes up.
pub(crate) fn keep(x: &mut f32, z: &mut f32, r: f32, feet: f32) -> Option<(f32, f32)> {
    let (cx, cz, base) = spire_at()?;
    let (d, a) = polar(*x, *z, cx, cz);
    if d > R_OUT + 0.4 + r {
        return None;
    }
    let up = feet - base;
    let put = |x: &mut f32, z: &mut f32, nd: f32, na: f32| {
        let (px, pz) = at(cx, cz, nd, na);
        let (nx, nz) = (px - *x, pz - *z);
        let l = nx.hypot(nz).max(1e-6);
        *x = px;
        *z = pz;
        Some((nx / l, nz / l))
    };
    if up < 0.3 {
        // from the promenade: only the foot of the stair, from outside
        if feet.is_finite() && (a < ENTRY || a > TAU - 0.05) {
            return if d < R_IN + r {
                put(x, z, R_IN + r, a)
            } else {
                None
            };
        }
        let out = R_OUT + 0.15 + r;
        return if d < out { put(x, z, out, a) } else { None };
    }
    if up < TOP - 0.15 {
        let (lo, hi) = (R_IN + r, R_RAIL - r);
        return if d < lo {
            put(x, z, lo, a)
        } else if d > hi {
            put(x, z, hi, a)
        } else {
            None
        };
    }
    // on the look-out
    let lantern = R_LANTERN + 0.1 + r;
    if d < lantern {
        return put(x, z, lantern, a);
    }
    if d > R_RAIL - r {
        return put(x, z, R_RAIL - r, a);
    }
    // (the open half: the stair's last climb, which he may walk down from its top only)
    let over = a > DECK && a < TAU - 0.6;
    if over && d > R_CORE - r {
        let edge = (r / d.max(0.1)).asin();
        let back = if a - DECK < TAU - 0.6 - a {
            DECK - edge
        } else {
            TAU - 0.6 + edge
        };
        let (bx, bz) = at(cx, cz, d, back);
        let (ix, iz) = at(cx, cz, R_CORE - r, a);
        return if (bx - *x).hypot(bz - *z) < (ix - *x).hypot(iz - *z) {
            put(x, z, d, back)
        } else {
            put(x, z, R_CORE - r, a)
        };
    }
    None
}

fn spire(g: &mut Gen, cx: f32, cz: f32) {
    let base = spire_at().map_or(ground_y(cx, cz), |s| s.2);
    let p = |d: f32, a: f32, y: f32| {
        let (x, z) = at(cx, cz, d, a);
        v3(x, y, z)
    };
    let da = TAU / PER_TURN as f32;
    // the paved apron round its foot, a step up from the promenade
    g.p.col(0x9a958a).prism(
        &tr(cx, base, cz),
        R_OUT + 1.2,
        R_OUT + 1.2,
        crate::world::PAVE_Y + 0.01,
        32,
        true,
    );
    // the core, white render in courses, with a dark plinth
    g.p.col(0x4a4a48).prism(
        &tr(cx, base, cz),
        R_CORE + 0.04,
        R_CORE + 0.04,
        0.4,
        32,
        false,
    );
    let courses = 8;
    for k in 0..courses {
        let (y0, y1) = (
            base + 0.4 + k as f32 / courses as f32 * (TOP - 0.4),
            base + 0.4 + (k + 1) as f32 / courses as f32 * (TOP - 0.4),
        );
        g.p.col(if k % 2 == 0 { WHITE } else { 0xe6e2d6 }).prism(
            &tr(cx, y0, cz),
            R_CORE,
            R_CORE,
            y1 - y0,
            32,
            false,
        );
    }
    // the café in its foot: a glazed band round the side away from the stair's foot, its door
    // to the sea, the name over it
    for k in 0..PER_TURN {
        let (a0, a1) = (k as f32 * da, (k + 1) as f32 * da);
        if a0 < 1.2 || a1 > TAU - 0.4 {
            continue;
        }
        let door = (a0 - PI).abs() < da;
        let (y0, y1) = if door {
            (base + 0.02, base + 2.3)
        } else {
            (base + 0.6, base + 2.5)
        };
        let r = R_CORE + 0.015;
        g.p.col(if door { 0x5a2e22 } else { 0x1b2731 }).quad2(
            [p(r, a0, y0), p(r, a1, y0), p(r, a1, y1), p(r, a0, y1)],
            [(0.0, 0.0); 4],
        );
    }
    let (sx, sz) = at(cx, cz, R_CORE + 0.04, PI);
    g.p.col(0xd8322e)
        .cuboid(v3(sx + 0.04, base + 2.85, sz), v3(0.06, 0.45, 2.6));
    let cafe = F::new(sx + 0.09, sz, 3);
    g.sign(&cafe, "PIER CAFE", 0.0, base + 2.68, 0.0, 0.03, 0xf6f1e2);
    // windows up the core, one each half turn, between the turns of the stair
    for k in 0..TURNS * 2 {
        let a = (k as f32 + 0.5) * PI;
        let y = base + a / TAU * PITCH + 2.0;
        let (a0, a1) = (a - 0.09, a + 0.09);
        let r = R_CORE + 0.015;
        g.p.col(0x1b2731).quad2(
            [
                p(r, a0, y),
                p(r, a1, y),
                p(r, a1, y + 0.9),
                p(r, a0, y + 0.9),
            ],
            [(0.0, 0.0); 4],
        );
    }
    // the stair: open treads of galvanised plate on a dark steel stringer, a riser each
    let n = TURNS * PER_TURN;
    for i in 0..n {
        let (a0, a1) = ((i % PER_TURN) as f32 * da, (i % PER_TURN + 1) as f32 * da);
        let y = base + (i + 1) as f32 * RISE;
        g.p.col(STEEL).quad2(
            [
                p(R_IN, a1, y),
                p(R_OUT, a1, y),
                p(R_OUT, a0, y),
                p(R_IN, a0, y),
            ],
            [(0.0, 0.0); 4],
        );
        g.p.col(0xc8ccc8).quad2(
            [
                p(R_IN, a0, y - RISE),
                p(R_OUT, a0, y - RISE),
                p(R_OUT, a0, y),
                p(R_IN, a0, y),
            ],
            [(0.0, 0.0); 4],
        );
        g.p.col(DARK).quad2(
            [
                p(R_OUT, a0, y - 0.32),
                p(R_OUT, a1, y - 0.32 + RISE),
                p(R_OUT, a1, y),
                p(R_OUT, a0, y),
            ],
            [(0.0, 0.0); 4],
        );
        g.p.col(0x2c353b).quad2(
            [
                p(R_IN, a0, y - 0.3),
                p(R_OUT, a0, y - 0.32),
                p(R_OUT, a1, y - 0.32 + RISE),
                p(R_IN, a1, y - 0.3 + RISE),
            ],
            [(0.0, 0.0); 4],
        );
        // the balustrade: a post at every other tread, a baluster between, handrail and mid
        // rail; open at the foot, where the stair is stepped onto
        let a_round = i as f32 * da;
        if a_round + da > ENTRY {
            let thick = i % 2 == 0;
            g.p.col(if thick { DARK } else { STEEL }).cuboid(
                p(R_RAIL, a0, y + 0.55),
                if thick {
                    v3(0.06, 1.1, 0.06)
                } else {
                    v3(0.025, 1.1, 0.025)
                },
            );
            for (h, w) in [(1.1f32, 0.07f32), (0.55, 0.035)] {
                beam(
                    g,
                    if h > 1.0 { DARK } else { STEEL },
                    p(R_RAIL, a0, y + h),
                    p(R_RAIL, a1, y + RISE + h),
                    w,
                );
            }
        }
        // a handrail on the core
        beam(
            g,
            STEEL,
            p(R_CORE + 0.08, a0, y + 0.9),
            p(R_CORE + 0.08, a1, y + RISE + 0.9),
            0.05,
        );
    }
    // the look-out: its floor over half the round and the core's top, its rail round the edge
    // and across the stairhead, the lantern on the core with the light that is lit at night
    let top = base + TOP;
    let m = 24;
    for k in 0..m {
        let (a0, a1) = (DECK * k as f32 / m as f32, DECK * (k + 1) as f32 / m as f32);
        g.p.col(STEEL).quad2(
            [
                p(R_CORE, a1, top),
                p(R_OUT, a1, top),
                p(R_OUT, a0, top),
                p(R_CORE, a0, top),
            ],
            [(0.0, 0.0); 4],
        );
        g.p.col(DARK).quad2(
            [
                p(R_OUT, a0, top - 0.35),
                p(R_OUT, a1, top - 0.35),
                p(R_OUT, a1, top),
                p(R_OUT, a0, top),
            ],
            [(0.0, 0.0); 4],
        );
        g.p.col(0x2c353b).quad2(
            [
                p(R_CORE, a0, top - 0.35),
                p(R_OUT, a0, top - 0.35),
                p(R_OUT, a1, top - 0.35),
                p(R_CORE, a1, top - 0.35),
            ],
            [(0.0, 0.0); 4],
        );
        for (h, w) in [(1.15f32, 0.08f32), (0.6, 0.04)] {
            beam(
                g,
                if h > 1.0 { DARK } else { STEEL },
                p(R_RAIL, a0, top + h),
                p(R_RAIL, a1, top + h),
                w,
            );
        }
        g.p.col(DARK)
            .cuboid(p(R_RAIL, a0, top + 0.58), v3(0.06, 1.15, 0.06));
    }
    g.p.col(0xb8bcb8)
        .prism(&tr(cx, top - 0.3, cz), R_CORE, R_CORE, 0.3, 32, true);
    for (h, w) in [(1.15f32, 0.08f32), (0.6, 0.04)] {
        beam(
            g,
            DARK,
            p(R_CORE, DECK, top + h),
            p(R_RAIL, DECK, top + h),
            w,
        );
    }
    g.p.col(DARK)
        .cuboid(p(R_RAIL, DECK, top + 0.58), v3(0.06, 1.15, 0.06));
    g.p.col(WHITE)
        .prism(&tr(cx, top, cz), R_LANTERN, R_LANTERN, 0.9, 16, false);
    g.p.col(0x4d6b7a).prism(
        &tr(cx, top + 0.9, cz),
        R_LANTERN - 0.05,
        R_LANTERN - 0.05,
        1.2,
        16,
        false,
    );
    g.p.col(WHITE)
        .prism(&tr(cx, top + 2.1, cz), R_LANTERN + 0.2, 0.2, 0.9, 16, true);
    g.p.lamp.ball(
        v3(cx, top + 1.65, cz),
        v3(0.7, 0.6, 0.7),
        10,
        6,
        pal_uv(0xfff0c8),
    );
    g.p.col(0xdedede)
        .prism(&tr(cx, top + 3.5, cz), 0.08, 0.05, 4.5, 6, false);
    g.p.glow(0xff3030)
        .cuboid(v3(cx, top + 8.1, cz), v3(0.25, 0.25, 0.25));
    g.p.lights.push(crate::gfx::Light {
        kind: crate::gfx::LightKind::Lamp,
        pos: v3(cx, top + 1.65, cz),
        dir: v3(0.0, -1.0, 0.0),
        color: 0xfff0c8,
        power: 0.5,
    });
    // the ribbons of perforated steel, teal and gold a turn about, hung under the stair's outer
    // edge on brackets: a helter-skelter's coloured skirt, under the feet of those going up, so
    // that the view out from the stair is open
    for i in 0..(TURNS * PER_TURN) as usize {
        let (a0, a1) = (i as f32 * da, (i + 1) as f32 * da);
        let (y0, y1) = (
            base + a0 / TAU * PITCH + RISE * 0.5 - RIB_DROP,
            base + a1 / TAU * PITCH + RISE * 0.5 - RIB_DROP,
        );
        if y0 < base + 0.6 {
            continue;
        }
        let c = if (i / PER_TURN) % 2 == 0 { TEAL } else { GOLD };
        g.p.col(c).quad2(
            [
                p(R_RIB, a0, y0 - RIB_H),
                p(R_RIB, a1, y1 - RIB_H),
                p(R_RIB, a1, y1),
                p(R_RIB, a0, y0),
            ],
            [(0.0, 0.0); 4],
        );
        if i % 4 == 0 {
            beam(
                g,
                DARK,
                p(R_OUT - 0.05, a0, y0 + 0.05),
                p(R_RIB - 0.02, a0, y0 - 0.2),
                0.05,
            );
        }
    }
    // the council's boards at the stair's foot
    let f = F::new(cx - R_OUT - 2.6, cz + 3.4, 2);
    g.name_board(&f, "THE VERTICAL PIER", 0.0, 0.0, 0xf2efe2, 0x2c4a6a);
    let f = F::new(cx - R_OUT - 2.6, cz - 3.6, 2);
    g.name_board(&f, "OPENS NEW YEAR 2000", 0.0, 0.0, 0x2c4a6a, 0xf2d23c);
    // what stops a sight line, and the camera: the core
    let h = R_CORE * std::f32::consts::FRAC_1_SQRT_2;
    g.c.colliders.push(Collider {
        min_x: cx - h,
        max_x: cx + h,
        min_z: cz - h,
        max_z: cz + h,
        h: top,
        los: true,
    });
    g.p.lights.push(crate::gfx::Light {
        kind: crate::gfx::LightKind::Lamp,
        pos: v3(cx - R_OUT - 1.0, base + 3.0, cz),
        dir: v3(0.0, -1.0, 0.0),
        color: 0xfff0c8,
        power: 0.25,
    });
}

/// A box from `a` to `b`, `w` thick.
fn beam(g: &mut Gen, hex: u32, a: V3, b: V3, w: f32) {
    let d = b - a;
    let len = d.norm();
    if len < 1e-3 {
        return;
    }
    let q = UnitQuaternion::rotation_between(&Vector3::y(), &(d / len))
        .unwrap_or_else(|| UnitQuaternion::from_axis_angle(&Vector3::x_axis(), PI));
    let m = tr((a.x + b.x) * 0.5, (a.y + b.y) * 0.5, (a.z + b.z) * 0.5) * q.to_homogeneous();
    g.p.col(hex).cuboid_m(&m, v3(w, len, w), (1.0, 1.0, 1.0));
}

/// Its core, lantern and mast, and the skirts as bands, a little inside the real ones (the far
/// map is drawn under the real tile too, and showed through the open stair as a grey drum): the
/// tallest thing on the Front, seen over the town's roofs and along the coast.
fn far(out: &mut FarCell, pl: &Place) {
    let (cx, cz) = (pl.x, pl.z);
    let base = ground_y(cx, cz);
    col(&mut out.hard, WHITE).prism(&tr(cx, base, cz), R_CORE - 0.1, R_CORE - 0.1, TOP, 12, true);
    col(&mut out.hard, WHITE).prism(
        &tr(cx, base + TOP, cz),
        R_LANTERN - 0.1,
        R_LANTERN - 0.1,
        2.3,
        8,
        true,
    );
    col(&mut out.hard, 0xdedede).prism(&tr(cx, base + TOP + 2.3, cz), 0.1, 0.06, 5.5, 4, false);
    let steps = 12;
    for i in 0..TURNS * steps {
        let (a0, a1) = (
            i as f32 * TAU / steps as f32,
            (i + 1) as f32 * TAU / steps as f32,
        );
        let (y0, y1) = (
            base + a0 / TAU * PITCH - RIB_DROP - 0.1,
            base + a1 / TAU * PITCH - RIB_DROP - 0.1,
        );
        let c = if (i / steps) % 2 == 0 { TEAL } else { GOLD };
        let q = |a: f32, y: f32| {
            let (x, z) = at(cx, cz, R_RIB - 0.1, a);
            v3(x, y, z)
        };
        col(&mut out.hard, c).quad2(
            [
                q(a0, y0 - RIB_H + 0.2),
                q(a1, y1 - RIB_H + 0.2),
                q(a1, y1),
                q(a0, y0),
            ],
            [(0.0, 0.0); 4],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Climbing the spire's stair: from the promenade onto its foot, up every tread a step at a
    /// time to the look-out, each tread under the one a turn above by the pitch; kept off the core
    /// and inside the balustrade on the way, and nobody walks into it from the promenade but at
    /// the foot.
    #[test]
    fn the_spire_is_climbed_tread_by_tread_to_its_look_out() {
        let (cx, cz, base) = spire_at().expect("a spire on the map");
        assert!(
            (base - ground_y(cx, cz)).abs() < 1e-4 && RISE > crate::world::PAVE_Y,
            "its foot is on the promenade: {base}"
        );
        let walk = (R_IN + R_OUT) * 0.5;
        let mut y = base;
        let mut a = 0.02f32;
        while a < TURNS as f32 * TAU - 0.01 {
            let (x, z) = at(cx, cz, walk, a);
            let next = level_under(x, z, y + 0.25).expect("a tread under him");
            assert!(
                next >= y - 1e-4 && next - y <= RISE + 1e-4,
                "at {a:.2} round: from {y:.3} to {next:.3}"
            );
            y = next;
            // kept where he is on the stair
            let (mut kx, mut kz) = (x, z);
            assert!(
                keep(&mut kx, &mut kz, 0.3, y).is_none(),
                "pushed off the stair at {a:.2} round, {:.2} up",
                y - base
            );
            a += 0.05;
        }
        assert!(
            (y - (base + TOP)).abs() < 0.01,
            "up at the look-out: {:.2}",
            y - base
        );
        // on the look-out's floor
        let (x, z) = at(cx, cz, 3.8, 1.0);
        assert_eq!(level_under(x, z, base + TOP + 0.2), Some(base + TOP));
        // off the core and inside the rail on the way up
        let (mut x, mut z) = at(cx, cz, R_CORE - 0.5, 9.0);
        assert!(
            keep(&mut x, &mut z, 0.3, base + 6.0).is_some() && polar(x, z, cx, cz).0 >= R_IN + 0.29
        );
        let (mut x, mut z) = at(cx, cz, R_OUT + 0.3, 9.0);
        assert!(
            keep(&mut x, &mut z, 0.3, base + 6.0).is_some()
                && polar(x, z, cx, cz).0 <= R_RAIL - 0.29
        );
        // from the promenade: into the foot of the stair, but nowhere else, and never a car
        let (mut x, mut z) = at(cx, cz, R_OUT - 0.4, 0.2);
        assert!(
            keep(&mut x, &mut z, 0.3, base).is_none(),
            "the stair's foot is open"
        );
        let (mut x, mut z) = at(cx, cz, R_OUT - 0.4, 0.2);
        assert!(
            keep(&mut x, &mut z, 1.0, f32::NEG_INFINITY).is_some(),
            "a car drove onto the stair"
        );
        let (mut x, mut z) = at(cx, cz, R_OUT - 0.2, 2.5);
        assert!(
            keep(&mut x, &mut z, 0.3, base).is_some() && polar(x, z, cx, cz).0 > R_OUT + 0.4,
            "walked in under the stair"
        );
    }

    /// The spire is solid in the world of its own tile, and of no other: the tile it stands in
    /// holds its `keep` once, well inside its square, and a world made of that tile keeps a
    /// walker and a car off the tower and the player on its stair.
    #[test]
    fn the_spires_tile_keeps_it() {
        use crate::grid::{cell_of, road_x, road_z, CELL};
        let (cx, cz, base) = spire_at().expect("a spire on the map");
        let (ci, cj) = cell_of(cx, cz);
        let mut w = crate::world::World::default();
        for dj in -1..=1 {
            for di in -1..=1 {
                let c = crate::town::gen_cell(ci + di, cj + dj).0;
                assert_eq!(
                    c.keeps.len(),
                    usize::from((di, dj) == (0, 0)),
                    "tile {di},{dj} from the spire's"
                );
                w.cells.insert((ci + di, cj + dj), c);
            }
        }
        let reach = R_OUT + 0.4 + 2.0;
        assert!(
            cx - reach > road_x(ci)
                && cx + reach < road_x(ci) + CELL
                && cz - reach > road_z(cj)
                && cz + reach < road_z(cj) + CELL,
            "the spire's keep reaches over its tile's edge"
        );
        // as `keep` itself, wherever it is asked
        let mut asked = 0;
        for k in 0..400 {
            let (d, a) = (k as f32 * 0.017, k as f32 * 0.61);
            for (r, feet) in [
                (0.3, f32::NEG_INFINITY),
                (1.0, f32::NEG_INFINITY),
                (0.3, base),
                (0.3, base + 6.0),
                (0.3, base + TOP),
            ] {
                let (x, z) = at(cx, cz, d, a);
                let (mut kx, mut kz) = (x, z);
                let want = keep(&mut kx, &mut kz, r, feet);
                if want.is_some() {
                    asked += 1;
                    let (mut wx, mut wz) = (x, z);
                    assert!(
                        w.collide_circle_at(&mut wx, &mut wz, r, feet).is_some(),
                        "not kept at {d:.2} out, {a:.2} round, feet {feet}"
                    );
                    if feet == f32::NEG_INFINITY {
                        assert!(
                            w.blocked(x, z, r),
                            "not blocked at {d:.2} out, {a:.2} round"
                        );
                    }
                }
            }
        }
        assert!(asked > 300);
    }
}
