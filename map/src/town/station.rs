//! Skelby Station: the terminus of the Skelby and Moors Line beside Moor Road. The line runs on
//! past its drawn end (`network.txt`'s rail) to buffer stops short of the road, with one platform
//! along it on the side the station's site is: brick face and white coping, a canopy on green
//! columns over the middle of it, the station building (booking office and waiting room, brick
//! under slate) at the road end, a running-in board, lamps and a bench, palisade fencing behind
//! the platform and along the far side of the line, and a small forecourt off the road where a
//! taxi waits. At the country end a ramp comes down off the platform to a boarded foot crossing
//! over the line, with a gate in the far fence and a STOP LOOK LISTEN board (a terminus with one
//! platform needs no footbridge). The rest of the 64 m site is left as rough grass.
use super::*;
use crate::roads::layout::Place;
use crate::roads::{dist, sub as psub, unit, Net, P};

/// Height of the platform's top over the rail level (the ground under the track).
const PLAT_Y: f32 = 0.92;
/// From the middle of the track to the platform's edge, and to its back.
const PLAT_X: (f32, f32) = (1.65, 6.4);
/// Metres on from the line's drawn end to the platform's country end; the ramp down off it and
/// the boarded foot crossing over the line lie between.
const P0: f32 = 8.0;
/// Length of a ramp off an end of the platform, and where the crossing's boards lie.
const RAMP: f32 = 3.5;
const CROSS: (f32, f32) = (2.6, P0 - RAMP);
/// Top of the crossing's boards over the rail level: the rails' tops.
const BOARD_Y: f32 = 0.36;

/// The end of a line of railway nearest a point, within `r`: the end and the way the line runs
/// off it.
fn rail_end(n: &Net, p: P, r: f32) -> Option<(P, P)> {
    let mut best: Option<(f32, P, P)> = None;
    for rl in &n.layout.rail {
        let m = rl.pts.len();
        if m < 2 {
            continue;
        }
        for (e, prev) in [(rl.pts[0], rl.pts[1]), (rl.pts[m - 1], rl.pts[m - 2])] {
            let d = dist(e, p);
            if d < r && best.map_or(true, |b| d < b.0) {
                best = Some((d, e, unit(psub(e, prev))));
            }
        }
    }
    best.map(|b| (b.1, b.2))
}

/// A quad wound so that it faces `want` (the frame here may run either way along the line).
fn facing(geo: &mut crate::meshgen::Geo, q: [V3; 4], want: V3, uv: impl Fn(V3) -> (f32, f32)) {
    let n = (q[1] - q[0]).cross(&(q[2] - q[0]));
    let q = if n.dot(&want) >= 0.0 { q } else { [q[3], q[2], q[1], q[0]] };
    geo.quad(q, q.map(uv));
}

/// Where the station's parts go, worked out from the end of the line and the roads.
struct Plan {
    /// Origin at the drawn end of the line, local x across it towards the site, the line running
    /// on along local z (the way `along` says).
    f: F,
    along: f32,
    /// The way the line runs off its drawn end, and the unit vector across it to the site.
    dir: P,
    xs: P,
    /// Metres on from the drawn end: where the nearest road's corridor begins, the buffers.
    t_road: f32,
    tb: f32,
}

impl Plan {
    fn new(n: &Net, x: f32, z: f32) -> Option<Plan> {
        let (end, dir) = rail_end(n, [x, z], 120.0)?;
        let across = [-dir[1], dir[0]];
        let toward = (x - end[0]) * across[0] + (z - end[1]) * across[1];
        let xs = if toward >= 0.0 { across } else { [-across[0], -across[1]] };
        let f = F::free(end[0], end[1], xs[0], xs[1]);
        let zaxis = (f.p(0.0, 1.0).0 - f.ox, f.p(0.0, 1.0).1 - f.oz);
        let along = if zaxis.0 * dir[0] + zaxis.1 * dir[1] > 0.0 { 1.0 } else { -1.0 };
        // how far on the line can go: the buffers stand ten metres short of the nearest road
        let mut t_road = 90.0;
        for k in 0..90 {
            let t = k as f32;
            let hit = [-3.0f32, 4.0, 10.0].iter().any(|x| {
                let (wx, wz) = f.p(*x, t * along);
                n.nearest(wx, wz, 30.0).is_some_and(|h| h.d < n.edges[h.edge as usize].class.corridor() + 1.0)
            });
            if hit {
                t_road = t;
                break;
            }
        }
        let tb = (t_road - 10.0).clamp(30.0, 66.0);
        Some(Plan { f, along, dir, xs, t_road, tb })
    }

    /// The middle of the forecourt in front of the building's door, on the map.
    fn forecourt(&self) -> (f32, f32) {
        self.f.p(PLAT_X.1 + 4.0, (self.tb - 6.0 + 3.5) * self.along)
    }

    /// Local z of a point `t` metres on along the line from its drawn end.
    fn z(&self, t: f32) -> f32 {
        t * self.along
    }

    /// The local z of the points `t0` and `t1` metres on along the line, the lesser first.
    fn span(&self, t0: f32, t1: f32) -> (f32, f32) {
        (self.z(t0).min(self.z(t1)), self.z(t0).max(self.z(t1)))
    }

    /// The ground's height under the line `t` metres on.
    fn gy(&self, t: f32) -> f32 {
        let (x, zz) = self.f.p(0.0, t * self.along);
        ground_y(x, zz)
    }

    /// Metres on along the line: the platform's two ends.
    fn platform_ends(&self) -> (f32, f32) {
        (P0, self.tb - 1.0)
    }

    /// Metres on along the line: the station building's two ends.
    fn hall_ends(&self) -> (f32, f32) {
        (self.tb - 22.0, self.tb - 6.0)
    }

    /// Metres on along the line: the canopy's two ends.
    fn canopy_ends(&self) -> (f32, f32) {
        (self.tb - 30.0, self.tb - 4.0)
    }
}

/// The station building across the line (local x): from the platform's back to its yard side.
const HALL_X: (f32, f32) = (PLAT_X.1 - 0.05, PLAT_X.1 + 7.95);

/// Where people wait at the station (`crowd::place_spots`): on the forecourt by the door, and
/// which way they face (as the crowd's headings go: `atan2` of x over z).
pub fn station_spots(x: f32, z: f32) -> Vec<(f32, f32, f32)> {
    let Some(pl) = Plan::new(crate::roads::net(), x, z) else { return vec![] };
    let (cx, cz) = pl.forecourt();
    let to_door = (-pl.dir[0]).atan2(-pl.dir[1]);
    let side = (pl.xs[0], pl.xs[1]);
    vec![(cx - side.0 * 2.0, cz - side.1 * 2.0, to_door), (cx + side.0 * 2.5 + pl.dir[0], cz + side.1 * 2.5 + pl.dir[1], to_door + 0.8), (cx + side.0 * 4.0, cz + side.1 * 4.0, to_door + PI)]
}

/// The forecourt's paving in the station's frame, as `station` lays it (the tarmac off the road
/// and the flags along the building's front): (x0, z0, x1, z1) each. For `graph::paved`: the
/// station's site is grass, and the ground under these must not grow it.
pub(super) fn forecourt(n: &Net, x: f32, z: f32) -> Option<(F, [(f32, f32, f32, f32); 2])> {
    let Plan { f, along, t_road, tb, .. } = Plan::new(n, x, z)?;
    let zz = |t: f32| t * along;
    let span = |t0: f32, t1: f32| (zz(t0).min(zz(t1)), zz(t0).max(zz(t1)));
    let b1 = tb - 6.0;
    let (bx0, bx1) = (PLAT_X.1 - 0.05, PLAT_X.1 + 7.95);
    let (fa, fb) = span(b1 - 2.0, (t_road - 2.0).max(b1 + 4.0));
    let (pa, pb) = span(b1 - 2.0, b1 + 3.0);
    Some((f, [(-3.0, fa, bx1 + 14.0, fb), (bx0 - 0.5, pa, bx1 + 0.5, pb)]))
}

/// The station's stand-in on the far map (drawn only where its tile is not loaded): the building
/// and the platform as boxes.
pub(super) fn station_far(out: &mut super::far::FarCell, x: f32, z: f32) {
    let Some(pl) = Plan::new(crate::roads::net(), x, z) else { return };
    let (f, a, tb) = (pl.f, pl.along, pl.tb);
    let gy = |t: f32| {
        let (wx, wz) = f.p(0.0, t * a);
        ground_y(wx, wz)
    };
    let (b0, b1) = (tb - 22.0, tb - 6.0);
    let y = gy((b0 + b1) * 0.5) + PLAT_Y;
    super::far::col(&mut out.soft, 0x8a5a48).cuboid_m(&f.mat(PLAT_X.1 + 3.95, y + 1.7, (b0 + b1) * 0.5 * a), v3(7.0, 3.4, 15.0), (1.0, 1.0, 1.0));
    super::far::col(&mut out.soft, 0x4a4e55).cuboid_m(&f.mat(PLAT_X.1 + 3.95, y + 3.9, (b0 + b1) * 0.5 * a), v3(4.0, 1.2, 15.0), (1.0, 1.0, 1.0));
    let (p0, p1) = (P0, tb - 1.0);
    let py = gy((p0 + p1) * 0.5);
    super::far::col(&mut out.soft, 0xb8b2a6).cuboid_m(&f.mat((PLAT_X.0 + PLAT_X.1) * 0.5, py + PLAT_Y * 0.5 - 0.1, (p0 + p1) * 0.5 * a), v3(PLAT_X.1 - PLAT_X.0 - 0.4, PLAT_Y, p1 - p0 - 0.4), (1.0, 1.0, 1.0));
}

pub(super) fn station(g: &mut Gen, n: &Net, pl: &Place) {
    let Some(pl) = Plan::new(n, pl.x, pl.z) else { return };
    let pl = &pl;
    let Plan { f, t_road, tb, .. } = *pl;
    let (z, span) = (|t: f32| pl.z(t), |t0: f32, t1: f32| pl.span(t0, t1));
    let ((b0, b1), (bx0, bx1)) = (pl.hall_ends(), HALL_X);
    line(g, pl);
    let fe = building(g, pl);
    canopy(g, pl);
    foot_crossing(g, pl);
    boards_and_lamps(g, pl);

    // ----- fences: palisade behind the open platform, along the far side of the line, and across
    // behind the buffers; the station's own boundary on the yard side
    let pal = |g: &mut Gen, a: (f32, f32), b: (f32, f32), h: f32| g.railing(&f, a, b, h, true);
    pal(g, (PLAT_X.1 - 0.1, z(CROSS.1)), (PLAT_X.1 - 0.1, z(b0 - 0.2)), 2.5);
    pal(g, (PLAT_X.1 + 0.1, z(CROSS.1)), (PLAT_X.1 + 0.1, z(CROSS.0)), 1.2);
    pal(g, (-3.2, z(0.0)), (-3.2, z(CROSS.0 - 0.1)), 1.6);
    pal(g, (-3.2, z(CROSS.1 + 0.1)), (-3.2, z(tb + 2.0)), 1.6);
    pal(g, (-3.2, z(tb + 2.0)), (PLAT_X.0, z(tb + 2.0)), 1.6);

    // ----- the forecourt off the road: tarmac to the door, a taxi waiting
    let (fa, fb) = span(b1 - 2.0, (t_road - 2.0).max(b1 + 4.0));
    g.top(&f, T_TARMAC, -3.0, fa, bx1 + 14.0, fb, 0.035);
    g.top(&f, T_PAVE, bx0 - 0.5, z(b1 - 2.0).min(z(b1 + 3.0)), bx1 + 0.5, z(b1 - 2.0).max(z(b1 + 3.0)), 0.05);
    let (px, pz) = f.p(bx1 + 6.0, z(b1 + 4.0));
    g.c.parked.push((px, pz, fe.heading() + std::f32::consts::FRAC_PI_2));
    let (lx, lz) = f.p(bx1 + 11.0, z(b1 + 1.0));
    g.lamp(lx, lz);
}

/// The track and the platform beside it, and the buffer stops at the end of the line.
fn line(g: &mut Gen, pl: &Plan) {
    let Plan { f, tb, .. } = *pl;
    let (z, span, gy) = (|t: f32| pl.z(t), |t0: f32, t1: f32| pl.span(t0, t1), |t: f32| pl.gy(t));
    let (p0, p1) = pl.platform_ends();
    // ----- the track, the platform: piece by piece, each on the ground under its middle
    let mut t = 0.0f32;
    while t < tb + 1.5 {
        let t1 = (t + 3.0).min(tb + 1.5);
        let (za, zb) = span(t, t1);
        let base = gy((t + t1) * 0.5);
        g.lifted(base, |g| {
            // ballast (shingle), concrete sleepers, the two rails
            g.tblock(&f, T_BANK, -1.9, za, 1.9, zb, -0.5, 0.14);
            let mut s = t + 0.35;
            while s < t1 {
                let (sa, sb) = span(s - 0.13, s + 0.13);
                g.cbox(&f, 0x8a867c, -1.3, sa, 1.3, sb, 0.14, 0.24);
                s += 0.7;
            }
            for x in [-0.72f32, 0.72] {
                g.cbox(&f, 0x4a4844, x - 0.05, za, x + 0.05, zb, 0.24, 0.3);
                g.cbox(&f, 0x9a9690, x - 0.035, za, x + 0.035, zb, 0.3, 0.36);
            }
            if t1 > p0 && t < p1 {
                let (qa, qb) = span(t.max(p0), t1.min(p1));
                g.coll(&f, PLAT_X.0, qa, PLAT_X.1, qb, PLAT_Y, false);
            }
        });
        if t1 > p0 && t < p1 {
            // the platform: brick faces, flagged top, the white coping and the yellow line, each
            // piece from the ground's height at one end to the other's, so that it runs on
            // unbroken
            let (ta, tb2) = (t.max(p0), t1.min(p1));
            let (ya, yb) = (gy(ta) + PLAT_Y, gy(tb2) + PLAT_Y);
            let w = |x: f32, tt: f32, y: f32| {
                let (wx, wz) = f.p(x, z(tt));
                v3(wx, y, wz)
            };
            let up = v3(0.0, 1.0, 0.0);
            let (tu, tv) = tile_m(T_PAVE);
            let q = [w(PLAT_X.0 + 0.45, ta, ya), w(PLAT_X.1, ta, ya), w(PLAT_X.1, tb2, yb), w(PLAT_X.0 + 0.45, tb2, yb)];
            facing(g.p.tex(T_PAVE), q, up, |p| (p.x / tu, p.z / tv));
            let (bu, bv) = tile_m(T_BRICK);
            for (x, out) in [(PLAT_X.0, -1.0f32), (PLAT_X.1, 1.0)] {
                let q = [w(x, ta, ya - 1.2), w(x, tb2, yb - 1.2), w(x, tb2, yb), w(x, ta, ya)];
                let n = v3(f.ex * out, 0.0, f.ez * out);
                facing(g.p.tex(T_BRICK), q, n, |p| ((p.x * f.ez - p.z * f.ex) / bu, -p.y / bv));
            }
            let x0 = PLAT_X.0 - 0.12;
            let q = [w(x0, ta, ya + 0.03), w(PLAT_X.0 + 0.45, ta, ya + 0.03), w(PLAT_X.0 + 0.45, tb2, yb + 0.03), w(x0, tb2, yb + 0.03)];
            facing(g.p.col(0xe4e0d4), q, up, |_| (0.0, 0.0));
            let q = [w(x0, ta, ya - 0.1), w(x0, tb2, yb - 0.1), w(x0, tb2, yb + 0.03), w(x0, ta, ya + 0.03)];
            facing(g.p.col(0xe4e0d4), q, v3(-f.ex, 0.0, -f.ez), |_| (0.0, 0.0));
            let q = [w(PLAT_X.0 + 0.95, ta, ya + 0.012), w(PLAT_X.0 + 1.05, ta, ya + 0.012), w(PLAT_X.0 + 1.05, tb2, yb + 0.012), w(PLAT_X.0 + 0.95, tb2, yb + 0.012)];
            facing(g.p.col(0xe0c020), q, up, |_| (0.0, 0.0));
        }
        t = t1;
    }
    // the buffer stops, and a red lamp on them
    let base = gy(tb);
    g.lifted(base, |g| {
        let (za, zb) = span(tb, tb + 0.5);
        for x in [-0.75f32, 0.75] {
            g.cbox(&f, 0x2a2c2e, x - 0.12, za, x + 0.12, zb, 0.14, 1.0);
        }
        g.cbox(&f, 0xb8322a, -1.05, za - 0.05, 1.05, zb, 0.75, 1.05);
        for x in [-0.6f32, 0.6] {
            let (ca, cb) = span(tb - 0.25, tb);
            g.cbox(&f, 0x1a1a1c, x - 0.2, ca, x + 0.2, cb, 0.8, 1.0);
        }
        let (wx, wz) = f.p(0.0, z(tb + 0.1));
        g.p.glow(0xff2a10).cuboid(v3(wx, 1.2, wz), v3(0.18, 0.18, 0.18));
        g.coll(&f, -1.05, za, 1.05, zb, 1.05, false);
    });
}

/// The station building at the road end of the platform, and its way in from the forecourt:
/// the frame of that door, facing the road.
fn building(g: &mut Gen, pl: &Plan) -> F {
    let Plan { f, dir, .. } = *pl;
    let (z, span, gy) = (|t: f32| pl.z(t), |t0: f32, t1: f32| pl.span(t0, t1), |t: f32| pl.gy(t));
    // ----- the station building at the road end of the platform, at platform level
    let (b0, b1) = pl.hall_ends();
    let (bz0, bz1) = span(b0, b1);
    let (bx0, bx1) = HALL_X;
    let mid = gy((b0 + b1) * 0.5) + PLAT_Y;
    let floor = g.level(&f, bx0, bz0, bx1, bz1).max(mid);
    // the same frame turned a quarter, for the roof's ridge along the line
    let fq = f.quarter(f.ox, f.oz);
    g.lifted(floor, |g| {
        let h = 3.8;
        g.boxw(&f, T_BRICK, bx0, bz0, bx1, bz1, -0.6, h);
        g.cbox(&f, 0xd8d2c0, bx0 - 0.06, bz0 - 0.06, bx1 + 0.06, bz1 + 0.06, h - 0.35, h - 0.2);
        g.gable_roof(&fq, T_SLATE, T_BRICK, bz0, -bx1, bz1, -bx0, h, 2.6, 0.35);
        g.chimney(&fq, bz0 + 3.0, -(bx0 + bx1) * 0.5, h + 1.4, h + 3.3, T_BRICK);
        g.chimney(&fq, bz1 - 3.0, -(bx0 + bx1) * 0.5, h + 1.4, h + 3.3, T_BRICK);
        // the platform side: two doors (booking hall, waiting room) and windows between them
        let len = (bz1 - bz0).abs();
        for k in 0..5 {
            let zc = bz0 + len * (k as f32 + 0.5) / 5.0;
            if k == 1 || k == 3 {
                g.cbox(&f, 0x2f4f3a, bx0 - 0.06, zc - 0.55, bx0, zc + 0.55, 0.0, 2.3);
                g.cbox(&f, 0xd8d2c0, bx0 - 0.08, zc - 0.7, bx0, zc + 0.7, 2.3, 2.5);
            } else {
                g.glass(&f, 0x2c3a44, bx0 - 0.05, zc - 0.65, bx0, zc + 0.65, 0.9, 2.4);
                g.cbox(&f, 0xd8d2c0, bx0 - 0.1, zc - 0.75, bx0, zc + 0.75, 0.8, 0.9);
                g.cbox(&f, 0xd8d2c0, bx0 - 0.08, zc - 0.75, bx0, zc + 0.75, 2.4, 2.55);
            }
            // and windows on the yard side
            g.glass(&f, 0x2c3a44, bx1, zc - 0.65, bx1 + 0.05, zc + 0.65, 0.9, 2.4);
            g.cbox(&f, 0xd8d2c0, bx1, zc - 0.75, bx1 + 0.1, zc + 0.75, 0.8, 0.9);
        }
        g.coll(&f, bx0, bz0, bx1, bz1, h + 2.6, true);
    });
    // the end to the road: the way in, under its name
    let road_end = z(b1);
    let out = [dir[0], dir[1]];
    let (ex, ez) = f.p((bx0 + bx1) * 0.5, road_end);
    let fe = F::facing(ex + out[0] * 0.02, ez + out[1] * 0.02, out);
    g.lifted(floor, |g| {
        g.cbox(&fe, 0x2f4f3a, -0.8, -0.06, 0.8, 0.0, 0.0, 2.4);
        g.cbox(&fe, 0xd8d2c0, -1.0, -0.08, 1.0, 0.0, 2.4, 2.6);
        g.cbox(&fe, 0x1d2a5a, -3.4, -0.12, 3.4, -0.04, 2.85, 3.55);
        g.sign(&fe, "SKELBY STATION", 0.0, 2.95, -0.13, 0.068, 0xf2efe2);
        for x in [-2.6f32, 2.6] {
            g.glass(&fe, 0x2c3a44, x - 0.6, -0.05, x + 0.6, 0.0, 0.9, 2.3);
        }
    });
    // steps down from the door to the forecourt, if the ground is lower
    let fy = ground_y(ex + out[0] * 2.0, ez + out[1] * 2.0);
    let drop = floor - fy;
    if drop > 0.12 {
        let steps = (drop / 0.16).ceil() as usize;
        on_ground(g, ex, ez, |g| {
            let lift = g.lift;
            for k in 0..steps {
                let y1 = floor - lift - k as f32 * drop / steps as f32;
                g.cbox(&fe, 0xb8b2a6, -1.2, -0.3 * (k + 1) as f32, 1.2, -0.3 * k as f32, -0.5, y1);
            }
        });
    }
    fe
}

fn canopy(g: &mut Gen, pl: &Plan) {
    let Plan { f, .. } = *pl;
    let (span, gy) = (|t0: f32, t1: f32| pl.span(t0, t1), |t: f32| pl.gy(t));
    let (bx0, fq) = (HALL_X.0, f.quarter(f.ox, f.oz));
    // ----- the canopy over the middle of the platform, from the building's wall out to the edge
    let (c0, c1) = pl.canopy_ends();
    let cbase = gy((c0 + c1) * 0.5) + PLAT_Y;
    g.lifted(cbase, |g| {
        let (cz0, cz1) = span(c0, c1);
        let (cx0, cx1) = (PLAT_X.0 + 0.4, bx0);
        g.cbox(&f, 0xe6e0cc, cx0, cz0, cx1, cz1, 2.95, 3.05);
        g.lean_roof(&fq, T_CORRUG, cz0, -cx1, cz1, -cx0 + 0.1, 3.45, 3.1);
        // the valance along the edge, and the columns on their brackets
        g.cbox(&f, 0xe6e0cc, cx0 - 0.08, cz0, cx0, cz1, 2.6, 3.2);
        g.cbox(&f, 0x2f4f3a, cx0 - 0.1, cz0, cx0 - 0.08, cz1, 2.6, 2.7);
        let mut s = c0 + 2.0;
        while s < c1 {
            let (sa, sb) = span(s - 0.08, s + 0.08);
            let x = cx0 + 1.1;
            g.cbox(&f, 0x2f4f3a, x - 0.08, sa, x + 0.08, sb, 0.0, 2.95);
            g.cbox(&f, 0x2f4f3a, x - 0.9, sa, x + 0.9, sb, 2.75, 2.95);
            g.coll(&f, x - 0.1, sa, x + 0.1, sb, 2.95, false);
            s += 4.5;
        }
        // a bench against the wall, the timetable boards
        let (sa, sb) = span(c0 + 3.0, c0 + 5.0);
        g.cbox(&f, 0x2f4f3a, bx0 - 0.6, sa, bx0 - 0.15, sb, 0.0, 0.45);
        g.cbox(&f, 0x6b5236, bx0 - 0.62, sa, bx0 - 0.12, sb, 0.45, 0.5);
        g.cbox(&f, 0x6b5236, bx0 - 0.15, sa, bx0 - 0.08, sb, 0.5, 0.95);
        let (ta, tb2) = span(c0 + 7.0, c0 + 8.2);
        g.cbox(&f, 0xf2efe2, bx0 - 0.05, ta, bx0, tb2, 1.3, 2.1);
        g.cbox(&f, 0x1d2a5a, bx0 - 0.06, ta, bx0 - 0.04, tb2, 2.0, 2.1);
    });
}

fn foot_crossing(g: &mut Gen, pl: &Plan) {
    let Plan { f, along, dir, .. } = *pl;
    let (z, span, gy) = (|t: f32| pl.z(t), |t0: f32, t1: f32| pl.span(t0, t1), |t: f32| pl.gy(t));
    let (p0, p1) = pl.platform_ends();
    // the ramps down off both ends of the platform: at the road end beside the buffers, at the
    // country end to the crossing's boards
    ramp(g, &f, along, &gy, p1, p1 + RAMP, 0.04);
    ramp(g, &f, along, &gy, p0, p0 - RAMP, BOARD_Y);
    // the foot crossing: boards across the line between the rails and out to the far fence
    let base = gy((CROSS.0 + CROSS.1) * 0.5);
    g.lifted(base, |g| {
        let (ca, cb) = span(CROSS.0, CROSS.1);
        for (x0, x1) in [(-3.2f32, -0.8f32), (-0.64, 0.64), (0.8, PLAT_X.1)] {
            g.cbox(&f, 0x6b5236, x0, ca, x1, cb, 0.14, BOARD_Y);
        }
        // the white edges painted on the boards
        for t in [CROSS.0 + 0.08, CROSS.1 - 0.08] {
            let (ea, eb) = span(t - 0.05, t + 0.05);
            for (x0, x1) in [(-3.2f32, -0.8f32), (-0.64, 0.64), (0.8, PLAT_X.1)] {
                g.cbox(&f, 0xe4e0d4, x0, ea, x1, eb, BOARD_Y, BOARD_Y + 0.01);
            }
        }
        // the gate in the far fence, standing open, and the board facing the crossing
        let (ga, gb) = span(CROSS.0 - 0.1, CROSS.1 + 0.1);
        for zz in [ga, gb] {
            g.cbox(&f, 0x2f4f3a, -3.28, zz - 0.06, -3.16, zz + 0.06, 0.0, 1.7);
        }
        let (ha, hb) = span(CROSS.1 + 0.06, CROSS.1 + 0.12);
        g.cbox(&f, 0x2f4f3a, -4.6, ha, -3.28, hb, 0.25, 1.45);
    });
    // facing back up the ramp, at the corner of the boards by the fence
    let (wx, wz) = f.p(PLAT_X.1 - 0.45, z(CROSS.0 + 0.35));
    let fs = F::facing(wx, wz, [dir[0], dir[1]]);
    let base = gy(CROSS.0) + BOARD_Y;
    g.lifted(base, |g| {
        g.cbox(&fs, 0x2a2c2e, -0.05, -0.05, 0.05, 0.05, 0.0, 2.2);
        g.cbox(&fs, 0xf2efe2, -0.75, -0.08, 0.75, -0.05, 1.3, 2.15);
        g.cbox(&fs, 0xc02020, -0.75, -0.09, 0.75, -0.08, 1.95, 2.1);
        g.sign(&fs, "STOP LOOK", 0.0, 1.75, -0.095, 0.025, 0x141416);
        g.sign(&fs, "LISTEN", 0.0, 1.45, -0.095, 0.025, 0x141416);
        g.coll(&fs, -0.1, -0.1, 0.1, 0.1, 2.2, false);
    });
}

fn boards_and_lamps(g: &mut Gen, pl: &Plan) {
    let Plan { f, xs, .. } = *pl;
    let (z, gy) = (|t: f32| pl.z(t), |t: f32| pl.gy(t));
    let ((p0, p1), (c0, c1)) = (pl.platform_ends(), pl.canopy_ends());
    // ----- running-in boards, lamps along the open ends of the platform
    for tt in [p0 + 6.0, c0 - 3.0] {
        let (wx, wz) = f.p(PLAT_X.1 - 0.9, z(tt));
        let fr = F::facing(wx, wz, [-xs[0], -xs[1]]);
        let base = gy(tt) + PLAT_Y;
        g.lifted(base, |g| {
            for x in [-1.5f32, 1.5] {
                g.cbox(&fr, 0x2a2c2e, x - 0.05, -0.05, x + 0.05, 0.05, 0.0, 2.3);
            }
            g.cbox(&fr, 0x1d2a5a, -1.75, -0.05, 1.75, 0.03, 1.35, 2.35);
            g.cbox(&fr, 0xf2efe2, -1.65, -0.06, 1.65, -0.04, 1.45, 2.25);
            g.sign(&fr, "SKELBY", 0.0, 1.6, -0.07, 0.085, 0x1d2a5a);
            g.coll(&fr, -1.75, -0.1, 1.75, 0.1, 2.35, false);
        });
    }
    let mut s = p0 + 2.0;
    while s < p1 {
        if s > c0 - 1.0 && s < c1 + 1.0 {
            s += 9.0;
            continue;
        }
        let (wx, wz) = f.p(PLAT_X.1 - 0.5, z(s));
        let base = gy(s) + PLAT_Y;
        g.lifted(base, |g| {
            g.p.col(0x2f4f3a).prism(&tr(wx, 0.0, wz), 0.07, 0.05, 3.6, 6, false);
            let (hx, hz) = f.p(PLAT_X.1 - 1.0, z(s));
            g.p.col(0x2a2c2e).cuboid(v3((wx + hx) * 0.5, 3.6, (wz + hz) * 0.5), v3(0.7, 0.08, 0.7));
            g.p.lamp(0xfff0d0).cuboid(v3(hx, 3.5, hz), v3(0.36, 0.1, 0.36));
            g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Lamp, pos: v3(hx, 3.4, hz), dir: v3(0.0, -1.0, 0.0), color: 0xfff0d0, power: 0.5 });
            g.c.colliders.push(Collider { min_x: wx - 0.1, max_x: wx + 0.1, min_z: wz - 0.1, max_z: wz + 0.1, h: 3.6, los: false });
        });
        s += 9.0;
    }
}

/// A ramp off the end of the platform at `r0` down to `r1` (on or back along the line), its foot
/// `foot` over the rail level: flags, brick sides, and steps of collider for walking it.
fn ramp(g: &mut Gen, f: &F, along: f32, gy: &impl Fn(f32) -> f32, r0: f32, r1: f32, foot: f32) {
    let z = |t: f32| t * along;
    let (ya, yb) = (gy(r0) + PLAT_Y, gy(r1) + foot);
    let (tu, tv) = tile_m(T_PAVE);
    let v = |x: f32, t: f32, y: f32| {
        let (wx, wz) = f.p(x, z(t));
        v3(wx, y, wz)
    };
    let q = [v(PLAT_X.0, r0, ya), v(PLAT_X.1, r0, ya), v(PLAT_X.1, r1, yb), v(PLAT_X.0, r1, yb)];
    // wound to face up whichever way the line runs and the ramp goes
    let up = (q[1] - q[0]).cross(&(q[2] - q[0])).y > 0.0;
    let q = if up { q } else { [q[3], q[2], q[1], q[0]] };
    g.p.tex(T_PAVE).quad(q, q.map(|p| (p.x / tu, p.z / tv)));
    for x in [PLAT_X.0, PLAT_X.1] {
        let s = [v(x, r0, ya), v(x, r0, ya - 1.0), v(x, r1, yb - 0.3), v(x, r1, yb)];
        g.p.tex(T_BRICK).quad2(s, s.map(|p| (p.x / 1.4 + p.z / 1.4, -p.y / 1.4)));
    }
    // the ramp's foot, across: brick down to the ground
    let s = [v(PLAT_X.0, r1, yb), v(PLAT_X.0, r1, yb - 0.4), v(PLAT_X.1, r1, yb - 0.4), v(PLAT_X.1, r1, yb)];
    g.p.tex(T_BRICK).quad2(s, s.map(|p| (p.x / 1.4 + p.z / 1.4, -p.y / 1.4)));
    let step = (r1 - r0) / 3.0;
    for k in 0..3 {
        let (ta, tb) = (r0 + k as f32 * step, r0 + (k + 1) as f32 * step);
        let top = ya + (yb - ya) * (k as f32 + 0.5) / 3.0;
        let (cx, cz) = f.p((PLAT_X.0 + PLAT_X.1) * 0.5, z((ta + tb) * 0.5));
        let (hx, hz) = ((PLAT_X.1 - PLAT_X.0) * 0.5, step.abs() * 0.5);
        g.c.obbs.push(Obb { cx, cz, ax: f.ex, az: f.ez, hx, hz, h: top, los: false });
    }
}
