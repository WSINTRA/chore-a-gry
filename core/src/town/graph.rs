//! One 80 m tile of the town, built on the road graph (`crate::roads`). Tiles are only buckets
//! for streaming: nothing in them follows their edges.
//! A tile holds the ground inside it (textured by what the land is), the stretches of road,
//! junctions and railway whose middle falls in it, the buildings of the plots and named places
//! whose middle does, the open spaces' furniture, and the fields, hedges and woods of the
//! country. The houses, shops, sheds and landmarks are the same builders the lattice town uses,
//! handed a frame at the plot's own angle.
use super::*;
use crate::plan::Landmark;
use crate::roads::layout::{Land as Use2, Pattern, PlotKind};
use crate::roads::{self, add, dist, dot, ground, left, lerp, mul, seg_dist, sub, unit, Class, Net, NodeKind, Surface, P};
use crate::roads::hill::Cover;
use std::fmt::Write;
use crate::grid::{CELL, cell_of, road_x, road_z};
use crate::math::{Rng, hash, smooth01};
use super::layers::{self, Layer};

mod paths;
use paths::*;
mod nodes;
use nodes::*;
mod edges;
pub(crate) use edges::*;
mod shore;
pub(super) use shore::*;
mod fields;
pub(crate) use fields::*;
mod terrain;
pub(crate) use terrain::*;

/// Height of a carriageway's skin above the graded ground under it, and of paint above that.
const SKIN: f32 = 0.04;
const PAINT: f32 = 0.075;
const WHITE: u32 = 0xdcdcd4;
const YELLOW: u32 = 0xd8b83a;

pub(super) fn inside(x0: f32, z0: f32, p: P) -> bool {
    p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL
}

// ---------------------------------------------------------------------------------------------
// The country: fields
// ---------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------
// Paving laid over the land
// ---------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------
// Roads
// ---------------------------------------------------------------------------------------------

/// Track of the railway through the tile: a bed of ballast with its shoulders sloping down into
/// the ground either side, sleepers bedded in it every metre, and two rails standing on them.
/// The bed's top is the highest ground under the track at each point (sampled across it), so
/// the ground never comes up through it, and its shoulders reach down to below the ground at
/// their foot, so it never stands on nothing. Where a road crosses on the level the bed stops at
/// the edge of the road's corridor (the crossing's panels and flush rails are `town/lxing.rs`'s),
/// and over the last few metres before it the track sinks so that the rails come in level with
/// the road (the ballast's top kept at the ground, the sleepers into it): it used to run on over
/// the road on its bed, a slab with the sleepers standing proud of the tarmac (V37).
fn rails(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    // across the bed: the top, the shoulders' foot; the sleepers and rails over the top
    const TOP: f32 = 1.6;
    const FOOT: f32 = 2.5;
    const BED: f32 = 0.14;
    const SLEEPER: (f32, f32, f32) = (1.3, 0.13, 0.08);
    const GAUGE: f32 = 0.72;
    // how far the track sinks by a crossing (its rails' tops then a few centimetres over the
    // ground), and over how many metres it goes down
    const SINK: f32 = 0.33;
    const EASE: f32 = 9.0;
    let ground_at = |p: P, l: P, o: f32| ground_y(p[0] + l[0] * o, p[1] + l[1] * o);
    let xs: Vec<&crate::signals::Crossing> = crate::signals::crossings().iter().filter(|c| c.at[0] > x0 - 60.0 && c.at[0] < x0 + CELL + 60.0 && c.at[1] > z0 - 60.0 && c.at[1] < z0 + CELL + 60.0).collect();
    // how far a point of the line is outside the road of the nearest crossing (negative: on it)
    let outside = |p: P| xs.iter().map(|c| dot(sub(p, c.at), left(c.d)).abs() - (c.reach() + 0.3)).fold(f32::MAX, f32::min);
    let sink = |p: P| SINK * (1.0 - outside(p) / EASE).clamp(0.0, 1.0);
    for r in &n.layout.rail {
        for w in r.pts.windows(2) {
            let mid = lerp(w[0], w[1], 0.5);
            if !inside(x0, z0, mid) {
                continue;
            }
            let dir = unit(sub(w[1], w[0]));
            let l = left(dir);
            let bed = |p: P| [-TOP, -TOP * 0.5, 0.0, TOP * 0.5, TOP].iter().map(|o| ground_at(p, l, *o)).fold(f32::MIN, f32::max);
            // the segment in pieces, cut where it comes onto a crossing's road
            let mut cuts = vec![0.0f32, 1.0];
            for c in &xs {
                let (o0, o1) = (dot(sub(w[0], c.at), left(c.d)), dot(sub(w[1], c.at), left(c.d)));
                let lim = c.reach() + 0.3;
                for v in [-lim, lim] {
                    if (o0 - v) * (o1 - v) < 0.0 {
                        cuts.push((v - o0) / (o1 - o0));
                    }
                }
            }
            cuts.sort_by(f32::total_cmp);
            let len = dist(w[0], w[1]);
            for t in cuts.windows(2) {
                let (pa, pb) = (lerp(w[0], w[1], t[0]), lerp(w[0], w[1], t[1]));
                if t[1] - t[0] < 1e-4 || outside(lerp(pa, pb, 0.5)) < 0.0 {
                    continue;
                }
                let (ka, kb) = (sink(pa), sink(pb));
                let (a, b) = (Sec { p: pa, l, y: bed(pa) - ka, s: 0.0 }, Sec { p: pb, l, y: bed(pb) - kb, s: 0.0 });
                // the top of the bed (never under the ground where the track sinks), and its
                // shoulders down to a little under the ground
                let (ta, tb) = (BED.max(ka + 0.02), BED.max(kb + 0.02));
                let q = [g.at(&a, TOP, ta), g.at(&a, -TOP, ta), g.at(&b, -TOP, tb), g.at(&b, TOP, tb)];
                g.p.col(0x6b6860).quad(q, [(0.0, 0.0); 4]);
                for side in [-1.0f32, 1.0] {
                    let (fa, fb) = (ground_at(a.p, l, side * FOOT) - a.y - 0.15, ground_at(b.p, l, side * FOOT) - b.y - 0.15);
                    let q = [g.at(&a, side * FOOT, fa), g.at(&a, side * TOP, ta), g.at(&b, side * TOP, tb), g.at(&b, side * FOOT, fb)];
                    let q = if side > 0.0 { q } else { [q[3], q[2], q[1], q[0]] };
                    g.p.col(0x5f5c55).quad(q, [(0.0, 0.0); 4]);
                }
                // where the bed stops at the road, its end (down into the ground)
                for (end, sec, top) in [(t[0], &a, ta), (t[1], &b, tb)] {
                    if end > 0.0 && end < 1.0 {
                        let q = [g.at(sec, -TOP, top), g.at(sec, TOP, top), g.at(sec, TOP, -0.3), g.at(sec, -TOP, -0.3)];
                        g.p.col(0x5f5c55).quad2(q, [(0.0, 0.0); 4]);
                    }
                }
                // sleepers every metre along the line (counted from the start of the segment's
                // metre, so they run on evenly from one segment to the next), but those the
                // sinking has buried
                let (sx, sy, sz) = SLEEPER;
                let mut s = 0.5;
                while s < len {
                    let f = s / len;
                    s += 1.0;
                    if f < t[0] || f >= t[1] {
                        continue;
                    }
                    let m = lerp_sec(&a, &b, (f - t[0]) / (t[1] - t[0]));
                    let k = sink(m.p);
                    if BED + sy - 0.03 < BED.max(k + 0.02) {
                        continue;
                    }
                    let c = g.at(&m, 0.0, BED + sy * 0.5 - 0.03);
                    let yaw = dir[0].atan2(dir[1]);
                    let at = nalgebra::Matrix4::new_translation(&c) * nalgebra::Matrix4::new_rotation(Vector3::y() * yaw);
                    g.p.col(0x4a3d30).cuboid_m(&at, v3(sx * 2.0, sy, sz * 2.0), (1.0, 1.0, 1.0));
                }
                // the rails, on the sleepers
                for o in [-GAUGE, GAUGE] {
                    let y0 = BED + sy - 0.03;
                    let top = [g.at(&a, o + 0.04, y0 + 0.13), g.at(&a, o - 0.04, y0 + 0.13), g.at(&b, o - 0.04, y0 + 0.13), g.at(&b, o + 0.04, y0 + 0.13)];
                    g.p.col(0x8a8a8c).quad(top, [(0.0, 0.0); 4]);
                    for side in [-1.0f32, 1.0] {
                        let q = [g.at(&a, o + side * 0.04, y0), g.at(&b, o + side * 0.04, y0), g.at(&b, o + side * 0.04, y0 + 0.13), g.at(&a, o + side * 0.04, y0 + 0.13)];
                        let q = if side > 0.0 { [q[1], q[0], q[3], q[2]] } else { q };
                        g.p.col(0x3a3a3e).quad(q, [(0.0, 0.0); 4]);
                    }
                }
            }
        }
    }
}

/// The bridges whose crossing is in the tile: the deck's soffit and fascias under the road it
/// carries, a parapet each side, and an abutment each side of the road (or the railway)
/// underneath, solid to whatever is down there. The abutments run along the road below, at the
/// edge of the way kept clear for it (`Deck::clear`), however skew the crossing, and their wing
/// walls go on along the same line, holding the embankment back from it for as long as the
/// embankment stands over the ground beside the road below (the ground stops square to them:
/// `Ground::under_deck`).
fn bridges(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    for d in &gr.decks {
        if d.viaduct || !inside(x0, z0, d.at) {
            continue;
        }
        let ed = &n.edges[d.e as usize];
        let c = ed.class;
        let w = c.half() + c.verge();
        // across the way below (`b`, metres from its middle, along `nu`) and across the deck
        // (`o`, metres left of the deck's centre line): the point there, the deck's height
        let nu = left(d.under_dir);
        let t0 = dot(ed.at(d.s).1, nu);
        let t0 = if t0.abs() < 0.3 { 0.3f32.copysign(t0) } else { t0 };
        let pt = |b: f32, o: f32| -> (P, f32) {
            let mut s = d.s + b / t0;
            for _ in 0..4 {
                let (p, dir) = ed.at(s);
                let q = add(p, mul(left(dir), o));
                s += (b - dot(sub(q, d.at), nu)) / t0;
            }
            let (p, dir) = ed.at(s);
            (add(p, mul(left(dir), o)), gr.profile(n, d.e, s))
        };
        let lift = g.lift;
        let v = |p: P, y: f32| v3(p[0], y - lift, p[1]);
        let bmax = d.clear + 1.0;
        let steps = ((2.0 * bmax / t0.abs()) / 3.0).ceil().max(2.0) as usize;
        let bs: Vec<f32> = (0..=steps).map(|k| -bmax + 2.0 * bmax * k as f32 / steps as f32).collect();
        for p in bs.windows(2) {
            let (b0, b1) = (p[0], p[1]);
            // the soffit, seen from below
            let ((p0, y0), (p1, y1), (p2, y2), (p3, y3)) = (pt(b0, w), pt(b0, -w), pt(b1, -w), pt(b1, w));
            let dd = ground::DECK_DEPTH;
            let q = [v(p0, y0 - dd), v(p1, y1 - dd), v(p2, y2 - dd), v(p3, y3 - dd)];
            let (tu, tv) = tile_m(T_CONCRETE);
            g.p.tex(T_CONCRETE).quad2(q, q.map(|c| (c.x / tu, c.z / tv)));
            for side in [-1.0f32, 1.0] {
                // the fascia, and the parapet on it
                let ((pa, ya), (pb, yb)) = (pt(b0, side * w), pt(b1, side * w));
                g.upright(T_PANEL, pa, pb, (ya - dd, yb - dd), (ya + 1.1, yb + 1.1));
                let ((qa, _), (qb, _)) = (pt(b0, side * (w - 0.3)), pt(b1, side * (w - 0.3)));
                g.upright(T_PANEL, qa, qb, (ya, yb), (ya + 1.1, yb + 1.1));
                let top = [v(pa, ya + 1.1), v(pb, yb + 1.1), v(qb, yb + 1.1), v(qa, ya + 1.1)];
                g.p.tex(T_CONCRETE).quad2(top, top.map(|c| (c.x / tu, c.z / tv)));
            }
        }
        for end in [-1.0f32, 1.0] {
            let bk = end * d.clear;
            let ((a, ya), (b, yb)) = (pt(bk, -(w + 1.5)), pt(bk, w + 1.5));
            let along = unit(sub(b, a));
            // the ground in front of it (the way below) and behind it (the embankment)
            let front = |p: P| ground::land(p[0] - nu[0] * end * 0.5, p[1] - nu[1] * end * 0.5);
            let behind = |p: P| ground::land(p[0] + nu[0] * end * 1.0, p[1] + nu[1] * end * 1.0);
            let foot = front(a).min(front(b)).min(front(lerp(a, b, 0.5))).min(d.under_y) - 0.6;
            let head = |y: f32| y - ground::DECK_DEPTH + 0.05;
            g.upright(T_BRICK, a, b, (foot, foot), (head(ya), head(yb)));
            let mid = lerp(a, b, 0.5);
            let cx = add(mid, mul(nu, end * 0.7));
            g.c.obbs.push(Obb { cx: cx[0], cz: cx[1], ax: along[0], az: along[1], hx: dist(a, b) * 0.5, hz: 0.7, h: (ya + yb) * 0.5, los: true });
            // the wing walls: on along the same line, out from each end of it, stepping down
            // with the embankment behind until it is no higher than the ground in front
            for (from, y, dir) in [(a, ya, mul(along, -1.0)), (b, yb, along)] {
                let mut len = 0.0f32;
                while len < 40.0 {
                    let q = add(from, mul(dir, len + 1.0));
                    if behind(q) - front(q) < 0.25 {
                        break;
                    }
                    len += 1.0;
                }
                let len = len + 1.0;
                let pieces = (len / 2.0).ceil().max(1.0) as usize;
                for k in 0..pieces {
                    let (l0, l1) = (len * k as f32 / pieces as f32, len * (k + 1) as f32 / pieces as f32);
                    let (p, q) = (add(from, mul(dir, l0)), add(from, mul(dir, l1)));
                    let top = |r: P, l: f32| if l < 0.01 { head(y) } else { (behind(r) + 0.5).min(head(y)) };
                    g.upright(T_BRICK, p, q, (front(p).min(d.under_y) - 0.6, front(q).min(d.under_y) - 0.6), (top(p, l0), top(q, l1)));
                }
                let c = add(from, mul(dir, len * 0.5));
                let cx = add(c, mul(nu, end * 0.3));
                g.c.obbs.push(Obb { cx: cx[0], cz: cx[1], ax: dir[0], az: dir[1], hx: len * 0.5, hz: 0.3, h: behind(c) + 0.5, los: true });
            }
        }
    }
}

/// The small bridges over the becks whose crossing is in the tile (`ground::BeckSpan`): under
/// the road its stone slab, a stone parapet each side with a coping, outside the pavements, solid
/// to anyone on the deck; and at each end an abutment down into the bank. The road, its verges
/// and pavements are the edge's own (`edge_surface`), at the road's height; the channel and its
/// water go on underneath.
fn beck_bridges(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    let (tu, tv) = tile_m(T_STONE);
    for b in &gr.spans {
        if !inside(x0, z0, b.at) {
            continue;
        }
        let ed = &n.edges[b.e as usize];
        let c = ed.class.corridor();
        let out = c + ground::BECK_PARAPET;
        let ph = ground::BECK_PARAPET_H;
        let sec = |s: f32| {
            let (p, dir) = ed.at(s);
            Sec { p, l: left(dir), y: gr.profile(n, b.e, s), s }
        };
        let steps = ((b.s1 - b.s0) / 2.0).ceil().max(2.0) as usize;
        let secs: Vec<Sec> = (0..=steps).map(|k| sec(b.s0 + (b.s1 - b.s0) * k as f32 / steps as f32)).collect();
        let lift = g.lift;
        let at = |m: &Sec, o: f32, dy: f32| v3(m.p[0] + m.l[0] * o, m.y + dy - lift, m.p[1] + m.l[1] * o);
        // a stone face along the bridge at offset `o`, from `lo` to `hi` over the road
        let face = |g: &mut Gen, a: &Sec, bb: &Sec, o: f32, lo: f32, hi: f32| {
            let q = [at(a, o, lo), at(bb, o, lo), at(bb, o, hi), at(a, o, hi)];
            let uv = [(a.s / tu, -(a.y + lo) / tv), (bb.s / tu, -(bb.y + lo) / tv), (bb.s / tu, -(bb.y + hi) / tv), (a.s / tu, -(a.y + hi) / tv)];
            g.p.tex(T_STONE).quad2(q, uv);
            g.p.tex(T_STONE).quad2([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]]);
        };
        for w in secs.windows(2) {
            let (a, bb) = (&w[0], &w[1]);
            // the slab's underside
            let q = [at(a, out, -ground::BECK_SLAB), at(a, -out, -ground::BECK_SLAB), at(bb, -out, -ground::BECK_SLAB), at(bb, out, -ground::BECK_SLAB)];
            g.p.tex(T_STONE).quad2(q, q.map(|v| (v.x / tu, v.z / tv)));
            for side in [-1.0f32, 1.0] {
                // the outer face from the slab's underside to the coping, the inner face over the
                // pavement, and the coping on top
                face(g, a, bb, side * out, -ground::BECK_SLAB, ph);
                face(g, a, bb, side * c, 0.0, ph);
                let (o0, o1) = ((side * (c - 0.05)).min(side * (out + 0.05)), (side * (c - 0.05)).max(side * (out + 0.05)));
                let top = [at(a, o1, ph + 0.1), at(a, o0, ph + 0.1), at(bb, o0, ph + 0.1), at(bb, o1, ph + 0.1)];
                g.p.col(0x8a8578).quad2(top, [(0.0, 0.0); 4]);
                for o in [o0, o1] {
                    let q = [at(a, o, ph), at(bb, o, ph), at(bb, o, ph + 0.1), at(a, o, ph + 0.1)];
                    g.p.col(0x8a8578).quad2(q, [(0.0, 0.0); 4]);
                    g.p.col(0x8a8578).quad2([q[1], q[0], q[3], q[2]], [(0.0, 0.0); 4]);
                }
                // nobody walks or drives through the parapet
                let m = lerp_sec(a, bb, 0.5);
                let dir = [-a.l[1], a.l[0]];
                let cpt = add(m.p, mul(a.l, side * (c + ground::BECK_PARAPET * 0.5)));
                g.c.obbs.push(Obb { cx: cpt[0], cz: cpt[1], ax: dir[0], az: dir[1], hx: dist(a.p, bb.p) * 0.5 + 0.05, hz: ground::BECK_PARAPET * 0.5 + 0.05, h: m.y + ph + 0.1, los: false });
            }
        }
        // the abutments, down into the banks at either end, and the parapets' ends
        for m in [&secs[0], &secs[secs.len() - 1]] {
            let foot = [-out, 0.0, out].iter().map(|o| ground::land(m.p[0] + m.l[0] * o, m.p[1] + m.l[1] * o)).fold(m.y, f32::min) - 0.5 - m.y;
            let q = [at(m, -out, foot), at(m, out, foot), at(m, out, -ground::BECK_SLAB), at(m, -out, -ground::BECK_SLAB)];
            let uv = q.map(|v| (((v.x - m.p[0]) * m.l[0] + (v.z - m.p[1]) * m.l[1]) / tu, -v.y / tv));
            g.p.tex(T_STONE).quad2(q, uv);
            g.p.tex(T_STONE).quad2([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]]);
            for side in [-1.0f32, 1.0] {
                let q = [at(m, side * c, 0.0), at(m, side * out, 0.0), at(m, side * out, ph), at(m, side * c, ph)];
                g.p.tex(T_STONE).quad2(q, [(0.0, 0.0), (0.1, 0.0), (0.1, 0.3), (0.0, 0.3)]);
                g.p.tex(T_STONE).quad2([q[1], q[0], q[3], q[2]], [(0.1, 0.0), (0.0, 0.0), (0.0, 0.3), (0.1, 0.3)]);
            }
        }
    }
}

/// Piers of a viaduct stand about this far apart along it, and are this thick (half).
const VIADUCT_BAY: f32 = 17.0;
pub(super) const VIADUCT_PIER: f32 = 1.3;

/// Where a viaduct's piers stand: metres along its edge, the abutments at either end included.
pub(super) fn viaduct_piers(d: &ground::Deck) -> Vec<f32> {
    let (s0, s1) = (d.s - d.half, d.s + d.half);
    let k = ((s1 - s0) / VIADUCT_BAY).round().max(1.0) as usize;
    (0..=k).map(|i| s0 + (s1 - s0) * i as f32 / k as f32).collect()
}

/// The stretches of the viaducts in the tile: brick piers on footings in the land below, an
/// arch between each pair and the spandrel walls over it, a stone string course, a parapet each
/// side with a coping, sodium lamps along the pavements; solid where it stands (the piers and
/// any span the land comes up to fill), with parapets nobody walks or drives through. The road,
/// its kerbs and pavements are the edge's own (`edge_surface`), at the deck's height.
fn viaducts(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    let (tu, tv) = tile_m(T_BRICK);
    for d in gr.decks.iter().filter(|d| d.viaduct) {
        let ed = &n.edges[d.e as usize];
        let c = ed.class;
        let (inner, outer) = (c.corridor(), ground::viaduct_half(c));
        let sec = |s: f32| {
            let (p, dir) = ed.at(s);
            Sec { p, l: left(dir), y: gr.profile(n, d.e, s), s }
        };
        let land = |s: f32| {
            let m = sec(s);
            [-outer, 0.0, outer].iter().map(|o| ground::land(m.p[0] + m.l[0] * o, m.p[1] + m.l[1] * o)).fold(f32::MAX, f32::min)
        };
        let piers = viaduct_piers(d);
        // a brick face from `a` to `b` (across or along), foot and head at each end, the bond
        // running on in world space so that the pieces meet
        let face = |g: &mut Gen, a: V3, b: V3, ha: f32, hb: f32, ua: f32, ub: f32| {
            let q = [a, b, v3(b.x, hb, b.z), v3(a.x, ha, a.z)];
            g.p.tex(T_BRICK).quad2(q, [(ua, -a.y / tv), (ub, -b.y / tv), (ub, -hb / tv), (ua, -ha / tv)]);
        };
        let at = |m: &Sec, o: f32, y: f32| v3(m.p[0] + m.l[0] * o, y, m.p[1] + m.l[1] * o);
        for w in piers.windows(2) {
            // the bay between two piers (or a pier and an abutment)
            let (b0, b1) = (w[0], w[1]);
            let mid = sec((b0 + b1) * 0.5);
            if !inside(x0, z0, mid.p) {
                continue;
            }
            let first = b0 <= d.s - d.half + 0.01;
            let last = b1 >= d.s + d.half - 0.01;
            let (a0, a1) = (b0 + if first { 0.0 } else { VIADUCT_PIER }, b1 - if last { 0.0 } else { VIADUCT_PIER });
            let low = land(b0).min(land(b1)).min(land((b0 + b1) * 0.5));
            let top = mid.y - ground::DECK_DEPTH - 0.9;
            let half = (a1 - a0) * 0.5;
            let rise = half.min(top - low - 2.0);
            let steps = 12;
            let ss: Vec<f32> = (0..=steps).map(|k| a0 + (a1 - a0) * k as f32 / steps as f32).collect();
            let arch = |s: f32| {
                if rise < 1.0 {
                    // the land comes up under the deck: solid to below the ground
                    return land(s) - 1.0;
                }
                let t = ((s - (a0 + a1) * 0.5) / half).clamp(-1.0, 1.0);
                let m = sec(s);
                m.y - ground::DECK_DEPTH - 0.9 - rise * (1.0 - (1.0 - t * t).max(0.0).sqrt())
            };
            for k in 0..steps {
                let (sa, sb) = (sec(ss[k]), sec(ss[k + 1]));
                let (ya, yb) = (arch(ss[k]), arch(ss[k + 1]));
                for side in [-1.0f32, 1.0] {
                    // the spandrel and the parapet over it, in one face
                    face(g, at(&sa, side * outer, ya), at(&sb, side * outer, yb), sa.y + ground::PARAPET_H, sb.y + ground::PARAPET_H, ss[k] / tu, ss[k + 1] / tu);
                }
                if rise >= 1.0 {
                    // the arch's underside
                    let q = [at(&sa, -outer, ya), at(&sa, outer, ya), at(&sb, outer, yb), at(&sb, -outer, yb)];
                    g.p.tex(T_BRICK).quad2(q, [(-outer / tu, ss[k] / tv), (outer / tu, ss[k] / tv), (outer / tu, ss[k + 1] / tv), (-outer / tu, ss[k + 1] / tv)]);
                }
            }
            // the inside of the parapets, the coping on them and a string course under it
            let (sa, sb) = (sec(a0 - if first { 0.0 } else { VIADUCT_PIER }), sec(a1 + if last { 0.0 } else { VIADUCT_PIER }));
            for side in [-1.0f32, 1.0] {
                face(g, at(&sa, side * inner, sa.y), at(&sb, side * inner, sb.y), sa.y + ground::PARAPET_H, sb.y + ground::PARAPET_H, sa.s / tu, sb.s / tu);
                let (o0, o1) = ((side * (inner - 0.06)).min(side * (outer + 0.06)), (side * (inner - 0.06)).max(side * (outer + 0.06)));
                g.ribbon(T_CONCRETE, &sa, &sb, o0, o1, ground::PARAPET_H + 0.12);
                for o in [o0, o1] {
                    let q = [at(&sa, o, sa.y + ground::PARAPET_H), at(&sb, o, sb.y + ground::PARAPET_H), at(&sb, o, sb.y + ground::PARAPET_H + 0.12), at(&sa, o, sa.y + ground::PARAPET_H + 0.12)];
                    g.p.col(0x8a8578).quad2(q, [(0.0, 0.0); 4]);
                }
                let o = side * (outer + 0.1);
                let q = [at(&sa, o, sa.y - 1.5), at(&sb, o, sb.y - 1.5), at(&sb, o, sb.y - 1.2), at(&sa, o, sa.y - 1.2)];
                g.p.col(0x8a8578).quad2(q, [(0.0, 0.0); 4]);
                // the parapet is solid
                let m = sec((sa.s + sb.s) * 0.5);
                let dir = [-m.l[1], m.l[0]];
                let cpt = add(m.p, mul(m.l, side * (inner + ground::PARAPET * 0.5)));
                g.c.obbs.push(Obb { cx: cpt[0], cz: cpt[1], ax: dir[0], az: dir[1], hx: (sb.s - sa.s) * 0.5 + 0.05, hz: ground::PARAPET * 0.5 + 0.05, h: m.y + ground::PARAPET_H + 0.12, los: false });
            }
            if rise < 1.0 {
                // filled: nobody goes under it
                let dir = [-mid.l[1], mid.l[0]];
                g.c.obbs.push(Obb { cx: mid.p[0], cz: mid.p[1], ax: dir[0], az: dir[1], hx: (b1 - b0) * 0.5, hz: outer, h: mid.y - 0.3, los: true });
            }
            // a lamp every other bay, the sides in turn
            let bay = ((b0 - (d.s - d.half)) / VIADUCT_BAY).round() as i32;
            if bay % 2 == 0 {
                let side = if bay % 4 == 0 { 1.0 } else { -1.0 };
                let p = add(mid.p, mul(mid.l, side * (inner - 0.35)));
                g.lamp(p[0], p[1]);
            }
        }
        // the piers, down to footings in the land
        for &s in &piers[1..piers.len() - 1] {
            let m = sec(s);
            if !inside(x0, z0, m.p) {
                continue;
            }
            let foot = land(s - VIADUCT_PIER).min(land(s + VIADUCT_PIER)) - 1.0;
            let spring = m.y - ground::DECK_DEPTH - 2.0;
            if foot > spring - 1.0 {
                continue;
            }
            let (pa, pb) = (sec(s - VIADUCT_PIER), sec(s + VIADUCT_PIER));
            for side in [-1.0f32, 1.0] {
                face(g, at(&pa, side * outer, foot), at(&pb, side * outer, foot), pa.y - 1.0, pb.y - 1.0, pa.s / tu, pb.s / tu);
            }
            for e in [&pa, &pb] {
                face(g, at(e, -outer, foot), at(e, outer, foot), spring, spring, -outer / tu, outer / tu);
            }
            // a stone band where the arches spring, and the footing
            for (y, out) in [(spring - 0.2, 0.15), (foot + 1.0, 0.3)] {
                let q = |o: f32, e: &Sec| at(e, o, y);
                let (a, b) = (outer + out, VIADUCT_PIER + out);
                let corners = [q(-a, &sec(s - b)), q(a, &sec(s - b)), q(a, &sec(s + b)), q(-a, &sec(s + b))];
                g.p.col(0x8a8578).quad2(corners, [(0.0, 0.0); 4]);
            }
            let dir = [-m.l[1], m.l[0]];
            g.c.obbs.push(Obb { cx: m.p[0], cz: m.p[1], ax: dir[0], az: dir[1], hx: VIADUCT_PIER, hz: outer, h: m.y - 0.3, los: true });
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Buildings
// ---------------------------------------------------------------------------------------------

/// A seafront guest house, one bay of a row.
fn guest_house(g: &mut Gen, f: &F, flip: bool, arcade: Option<usize>) {
    let (w, d, h) = (6.0, 10.0, 8.4);
    let base = g.level(f, 0.0, 0.0, w, d);
    g.lifted(base, |g| {
        match arcade {
            Some(k) => {
                let (slot, gh) = [(F_ARCADE, 4.2), (F_BINGO, 4.2), (F_SHOP_CHIPPY, 3.6), (F_KEBAB, 3.6)][k % 4];
                g.fac(f, slot, (w, 0.0), (0.0, 0.0), 0.0, gh, false);
                g.fac(f, F_SHOP_UP_A, (w, 0.0), (0.0, 0.0), gh, h, false);
            }
            None => g.fac(f, if flip { F_GUEST_A } else { F_GUEST_B }, (w, 0.0), (0.0, 0.0), 0.0, h, flip),
        }
        g.fac(f, F_SHOP_UP_B, (0.0, d), (w, d), 5.4, h, false);
        g.wall(f, T_BRICK, (0.0, d), (w, d), 0.0, 5.4);
        g.wall(f, T_BRICK, (0.0, 0.0), (0.0, d), 0.0, h);
        g.wall(f, T_BRICK, (w, d), (w, 0.0), 0.0, h);
        g.gable_roof(f, T_SLATE, T_BRICK, 0.0, 0.0, w, d, h, 3.0, 0.3);
        if flip {
            g.chimney(f, 0.8, 4.0, h + 2.0, h + 4.2, T_BRICK);
        }
        g.coll(f, 0.0, 0.0, w, d, h + 3.0, true);
    });
}

/// How far back (local z, from the front) the walled yard behind a plot's building runs, if it
/// has one: a terraced house's or cottage's (the back wall at 14 m, `terrace_row`), or a shop's
/// with room for one.
fn yard_back(p: &roads::Plot) -> Option<f32> {
    match p.kind {
        PlotKind::Terrace | PlotKind::Cottage => Some(14.0),
        PlotKind::Shop if p.d > 13.0 => Some(p.d - 0.2),
        _ => None,
    }
}

/// The plots on either side of plot `i` in its row, standing square with it: the one whose
/// front corner meets its left end (local x = 0) and the one at its right end (local x = w).
/// Back yards use them to share one wall between two neighbours, and to close the end of a row.
fn row_neighbours(n: &Net, i: u32) -> (Option<&roads::Plot>, Option<&roads::Plot>) {
    let p = &n.plots[i as usize];
    let c = p.corners();
    // (corners 1 and 0 are the front ends at local x = 0 and x = w)
    let (l, r) = (c[1], c[0]);
    let (mut left, mut right) = (None, None);
    for k in n.plots_in(p.x - 50.0, p.z - 50.0, p.x + 50.0, p.z + 50.0) {
        let o = &n.plots[k as usize];
        if k == i || o.nx * p.nx + o.nz * p.nz < 0.995 {
            continue;
        }
        let oc = o.corners();
        if dist(oc[0], l) < 0.3 {
            left = Some(o);
        }
        if dist(oc[1], r) < 0.3 {
            right = Some(o);
        }
    }
    (left, right)
}

/// What `terrace_row` and the shop yard need from the neighbours: how far back this plot's
/// left yard wall must run (to the back of the deeper of the two yards it divides), and
/// whether the plot must close its own right side (no yard beside it to do so).
fn yard_ends(n: &Net, i: u32, back: f32) -> (f32, bool) {
    let (l, r) = row_neighbours(n, i);
    (l.and_then(yard_back).map_or(back, |b| b.max(back)), r.and_then(yard_back).is_none())
}

/// The shop front of a one-bay shop plot: the next of its row's list (`shopfronts::shop_list`:
/// the High Street's, the town centre's and Kiln Garth's, or the estates') after its left-hand
/// neighbour's, counted from the first shop of its row (`row_neighbours`), where the list starts
/// at a point of the row's own, so that a High Street of single shops never puts the same front
/// twice side by side (each drew its own at random, and the bus station parade read KEBAB KING,
/// KEBAB KING).
/// (A shop's left-hand neighbour is any shop plot facing the same way whose front's right-hand
/// end is within a couple of metres of this one's left-hand end: rows where the plots' corners
/// do not quite meet, at a bend or a short gap, were counted as two rows, each started at a
/// point of its own, and could put the same front twice side by side, V43.)
fn row_shop(n: &Net, i: u32) -> usize {
    let left_shop = |i: u32| -> Option<u32> {
        let p = &n.plots[i as usize];
        let l = p.corners()[1];
        n.plots_in(p.x - 50.0, p.z - 50.0, p.x + 50.0, p.z + 50.0)
            .into_iter()
            .filter(|&k| k != i && n.plots[k as usize].kind == PlotKind::Shop && n.plots[k as usize].nx * p.nx + n.plots[k as usize].nz * p.nz > 0.95)
            .map(|k| (k, dist(n.plots[k as usize].corners()[0], l)))
            .filter(|(_, d)| *d < 2.5)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    };
    let (mut first, mut along) = (i, 0usize);
    while along < 64 {
        let Some(l) = left_shop(first) else { break };
        first = l;
        along += 1;
    }
    let p = &n.plots[first as usize];
    let road = n.names.get(n.edges[p.edge as usize].name as usize).map_or("", |s| s.as_str());
    let list = super::shopfronts::shop_list(road, n.layout.districts.get(p.district as usize));
    list[(along + hash(n.plot_key(first), 41, 6) as usize) % list.len()]
}

fn build_plot(g: &mut Gen, n: &Net, i: u32) {
    let p = &n.plots[i as usize];
    g.rng = Rng(hash(n.plot_key(i), 77, 5));
    let (ez, ex) = ((p.nx, p.nz), (p.nz, -p.nx));
    // the frame's origin at the left end of the frontage, `inset` metres back from the pavement
    let frame = |inset: f32| F::free(p.x - ex.0 * p.w * 0.5 + ez.0 * inset, p.z - ex.1 * p.w * 0.5 + ez.1 * inset, ex.0, ex.1);
    let he = hash(n.ekey(p.edge), 3, 78);
    match p.kind {
        PlotKind::Terrace | PlotKind::Cottage => {
            let garden = terrace_garden(n, i);
            if garden > 0.0 {
                // a little front garden to the path: a low wall with a gap for the gate, the
                // wall between it and the next, grass and a flagged path to the door
                let f = frame(0.0);
                let gate = if n.plot_key(i) % 2 == 0 { (3.3, 4.3) } else { (0.5, 1.5) };
                g.boundary(&f, 0, 0.0, 0.15, gate.0, 0.15, true);
                g.boundary(&f, 0, gate.1, 0.15, 4.8, 0.15, true);
                g.boundary(&f, 0, 0.11, 0.15, 0.11, garden, true);
                g.top(&f, T_GRASS, 0.25, 0.3, 4.8, garden, 0.04);
                g.top(&f, T_PAVE, gate.0, 0.25, gate.1, garden, 0.06);
            }
            // (yard_ends measures from the plot's front; the row's frame starts behind the garden)
            let (left_to, close) = yard_ends(n, i, 14.0);
            g.terrace_row(&frame(garden), 1, 6.0 - garden, (left_to - garden, close))
        }
        PlotKind::Semi | PlotKind::Detached | PlotKind::Row => {
            let f = frame(5.3);
            let houses = if p.kind == PlotKind::Row { (p.w / 6.0).round() as usize } else { 2 };
            g.council_block(&f, 0.0, p.d - 5.3 - 7.5 - 0.6, houses);
            // a drive beside it, and as often as not a car on it
            if p.kind == PlotKind::Semi {
                g.top(&f, T_CONCRETE, 12.1, -5.3, 14.2, 7.4, 0.13);
                if g.rng.chance(0.3) {
                    let (px, pz) = f.p(13.15, 2.0);
                    g.c.parked.push((px, pz, f.heading()));
                }
            }
        }
        PlotKind::Garages => g.garages(&frame(0.5), 6),
        PlotKind::Shop => {
            // in the town centre two or three floors of flats over the shop, elsewhere one or
            // two; behind it a yard walled in brick with a coal house at the bottom
            let centre = n.layout.districts.get(p.district as usize).is_some_and(|d| d.pattern == Pattern::Centre);
            let uppers = if centre { 2 + (hash(n.plot_key(i), 5, 88) % 3 == 0) as usize } else { 1 + (he % 2) as usize };
            let f = frame(0.0);
            g.parade(&f, 1, uppers, Some(row_shop(n, i)), &super::shopfronts::ESTATE_SHOPS);
            if let Some(zb) = yard_back(p) {
                // the yard: its own wall on the left (to the back of the deeper of it and the
                // yard beside it), the right one the neighbour's unless it ends the row, the back
                // wall butting into both; the coal house built into the back corner against the
                // walls, under a concrete lid with felt on it, and solid
                let (left_to, right) = yard_ends(n, i, zb);
                let w = 6.0;
                let t = 0.11;
                g.top(&f, T_CONCRETE, t, 10.0, w - t, zb - t, 0.12);
                g.yard_wall(&f, (0.0, 10.0), (0.0, left_to + t), 1.9);
                if right {
                    g.yard_wall(&f, (w, 10.0), (w, zb + t), 1.9);
                }
                g.yard_wall(&f, (t, zb), (w - t, zb), 1.9);
                let (cx0, cz0, cx1, cz1) = (3.6, zb - t - 2.2, w - t, zb - t);
                let b = g.level(&f, cx0, cz0, cx1, cz1);
                g.lifted(b, |g| {
                    g.boxw(&f, T_BRICK, cx0, cz0, cx1, cz1, 0.0, 2.1);
                    g.cbox(&f, 0x8d8a82, cx0 - 0.08, cz0 - 0.08, cx1 + t, cz1 + t, 2.1, 2.2);
                    g.slab(&f, T_FELT, cx0 - 0.06, cz0 - 0.06, cx1 + t - 0.02, cz1 + t - 0.02, 2.205);
                    // its door on the yard
                    g.cbox(&f, 0x3a3530, cx0 + 0.3, cz0 - 0.02, cx0 + 1.1, cz0, 0.0, 1.85);
                    g.coll(&f, cx0, cz0, cx1, cz1, 2.2, true);
                });
            }
        }
        PlotKind::Guest => {
            let arcade = n.layout.place("Amusements").filter(|a| (a.x - p.x).hypot(a.z - p.z) < 70.0).map(|_| n.plot_key(i).rem_euclid(4) as usize);
            guest_house(g, &frame(0.0), p.run % 2 == 0, arcade);
        }
        PlotKind::Shed => g.shed(&frame(6.0), 2, 20.0, true),
        PlotKind::Flats => match flats_on(n, i) {
            Flats::Tower(floors) => g.tower(&frame(FLATS_TOWER.0).shift(FLATS_TOWER.1), floors),
            Flats::Deck(floors) => g.deck_flats(&frame(FLATS_DECK.0).shift(FLATS_DECK.1), 4, floors),
        },
        PlotKind::Place => build_site(g, n, p.place as usize),
    }
}

/// How far a terraced house stands back from its plot's front: on a footpath behind a little
/// front garden, on a street at the back of the pavement.
pub(super) fn terrace_garden(n: &Net, i: u32) -> f32 {
    let p = &n.plots[i as usize];
    if n.edges.get(p.edge as usize).is_some_and(|e| e.class == Class::Path) { 2.2 } else { 0.0 }
}

/// What stands on a plot of flats: a point block of so many floors, or a deck-access slab.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Flats {
    Tower(usize),
    Deck(usize),
}

/// (set back from the pavement, moved along the frontage) of a point block and of a deck-access
/// slab on their plot, as `build_plot` places them and `far_tile` stands in for them.
pub(super) const FLATS_TOWER: (f32, f32) = (8.0, 3.0);
pub(super) const FLATS_DECK: (f32, f32) = (10.0, 1.0);

/// Which flats a plot of flats has (by hash, so the tile and its far stand-in agree).
pub(super) fn flats_on(n: &Net, i: u32) -> Flats {
    let he = hash(n.ekey(n.plots[i as usize].edge), 3, 78);
    if he % 5 < 3 {
        Flats::Tower(9 + (hash(n.plot_key(i), 1, 79) % 8) as usize)
    } else {
        Flats::Deck(3 + (he % 2) as usize)
    }
}

impl F {
    /// The same frame moved `dx` along its front.
    pub(super) fn shift(&self, dx: f32) -> F {
        let (ox, oz) = self.p(dx, 0.0);
        F { ox, oz, ..*self }
    }
}

/// The landmark on a named place's site: the lattice town's builders, on a square of its own.
fn build_site(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    g.rng = Rng(hash(n.place_key(k), 91, 6));
    let (cx, cz) = (pl.x, pl.z);
    // the site's frame: its front, at local z = -32, looks along `face` (square to the map for
    // the kinds whose builders want that, at any angle for the rest: `layout::free_site`)
    let f = F::facing(cx, cz, pl.face);
    let rot = if pl.face[1] < -0.5 {
        0
    } else if pl.face[1] > 0.5 {
        1
    } else if pl.face[0] < 0.0 {
        2
    } else {
        3
    };
    // the paved square the builders expect a block to be, with its kerb, laid once the builder
    // has put down its own surfaces and round them (not the station's: its site is railway
    // land, grass but for the forecourt it lays itself)
    if !site_unpaved(&pl.kind) {
        g.site = Some(super::sitepave::SiteClip::new(roads::net(), pl));
    }
    match (pl.kind.as_str(), crate::plan::kind_of(&pl.kind)) {
        ("supermarket", _) => supermarket(g, &f, &pl.name),
        ("power", _) => {
            g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
            super::works::power_station(g, cx, cz, pl.face);
        }
        ("gasworks", _) => {
            g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
            super::works::gas_works(g, cx, cz, pl.face);
        }
        ("warehouse", _) => {
            g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
            g.shed(&F::new(cx - 24.0, cz - 20.0, rot), 4, 26.0, true);
            for (a, b) in [((-30.0, -30.0), (30.0, -30.0)), ((30.0, -30.0), (30.0, 30.0)), ((-30.0, 30.0), (-30.0, -30.0))] {
                g.railing(&F::new(cx, cz, 0), a, b, 2.2, true);
            }
        }
        // the gatehouse forward of the perimeter wall, its arch and gates to the road
        ("prison", _) => super::gatehouse::gatehouse(g, &f),
        ("station", _) => station::station(g, n, pl),
        (_, Some(kind)) => places::build(g, &Landmark { kind, ci: g.ci, cj: g.cj, rot, name: pl.name.clone() }, &f),
        _ => {}
    }
    if pl.kind == "school" {
        // guard railing outside the gate (`places::school` leaves it open at local x -21..-15)
        let (gx, gz) = f.p(-18.0, -31.0);
        super::furniture::school(g, n, [gx, gz]);
    }
    if let Some(sc) = g.site.take() {
        g.pave_site(sc);
    }
}

/// The paving of a named place's site, in its frame (`F::facing` its point and face, the front
/// at local z = -half), before its builder lays anything on it: the convex pieces it is paved
/// in and the kerbs round them. The whole square and its four sides where it is clear of every
/// road; where a street laid out round it still crosses its edge (it could be moved nowhere
/// clear, `layout::resite`), the part of it off every road and its pavement, cut along the back
/// of the pavement (`sitepave`), kerbed only where it meets the land.
pub(crate) fn site_paving(n: &'static Net, pl: &roads::layout::Place) -> (Vec<Vec<(f32, f32)>>, Vec<((f32, f32), (f32, f32))>) {
    let sc = super::sitepave::SiteClip::new(n, pl);
    (sc.paving(), sc.kerbs())
}

/// How far a site's paving may come onto the back of a pavement (`site_paving`).
pub(crate) const SITE_SLACK: f32 = 0.3;

/// Is a named place's site left as the land it is on (and walked at ground level), not paved?
fn site_unpaved(kind: &str) -> bool {
    kind == "station"
}

/// Things that stand at a named point without taking a site: the wagon on the green, the mast,
/// the fair, horses, the coursing.
fn build_spot(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    g.rng = Rng(hash(n.place_key(k), 92, 6));
    let (x, z) = (pl.x, pl.z);
    match pl.kind.as_str() {
        "camp" => {
            g.vardo(x - 20.0, z - 16.0);
            g.horse(HorseSpot { x: x + 19.0, z: z - 20.0, yaw: 4.1, coat: 2, marks: crate::coats::Marks::NONE, scale: 0.94, roam: 0.0, home: false, mare: true });
        }
        "mast" => places::moor_top(g, Kind::Mast, x, z),
        "trig" => places::moor_top(g, Kind::Trig, x, z),
        "enginehouse" => places::moor_top(g, Kind::EngineHouse, x, z),
        "fair" => places::fair(g, x, z),
        "horses" => {
            for k in 0..3 {
                let a = k as f32 * 2.1 + 0.4;
                g.loose_horse(x + a.cos() * 12.0, z + a.sin() * 12.0, 9.0);
            }
        }
        "coursing" => {
            g.c.coursing.push(CourseSpot { x, z: z + 24.0, yaw: PI, len: 54.0, half: 24.0 });
            for (dx, dz) in crate::animals::COURSE_MEN {
                let (mx, mz) = (x + dx, z + 24.0 + dz);
                g.c.colliders.push(Collider { min_x: mx - 0.3, max_x: mx + 0.3, min_z: mz - 0.3, max_z: mz + 0.3, h: ground_y(mx, mz) + 1.8, los: false });
            }
        }
        "green" => {
            if hash(n.place_key(k), 4, 93) % 2 == 0 {
                g.tethered(x + 6.0, z - 4.0);
            }
        }
        // the farmstead round the yard, whose open side looks at the farm's road
        // (`layout::farm_yard`): `town/farm.rs`
        "farm" => super::farm::farm(g, n, k),
        "harbour" => {
            // the cobles drawn up on the quay, keels on the setts, with their pots stacked by
            for k in 0..3 {
                let (cx, cz) = (x - 14.0 + k as f32 * 9.0, z + 4.0 + (k % 2) as f32 * 2.0);
                let (sheer, hull) = [(0x2f6b8a, 0xd8d2c0), (0xb83a2a, 0x2f4f6a), (0x3a7a4a, 0xe0d8c4)][k];
                water::beached(g, cx, cz, 1.2 + k as f32 * 0.15, 0.06, sheer, hull);
                water::pots(g, cx + 3.0, cz - 3.5, 3 + k);
            }
        }
        "hide" => super::camp::camp(g, n, k),
        "phonebox" => phone_kiosk(g, x, z, pl.face),
        "gate" => gateposts(g, n, x, z, pl.face),
        "folly" => places::folly(g, x, z, folly_face(n, x, z)),
        "prison" => {
            // the gate lodge on the road side of its wall
            let f = F::new(x - 44.0, z - 16.0, 2);
            g.boxw(&f, T_PRISON_STONE, 0.0, 0.0, 32.0, 8.0, 0.0, 7.0);
            g.slab(&f, T_FELT, 0.0, 0.0, 32.0, 8.0, 7.0);
            g.cbox(&f, 0x2c3a44, 13.0, -0.1, 19.0, 0.2, 0.0, 4.2);
            g.gcoll(&f, 0.0, 0.0, 32.0, 8.0, 7.0, true);
        }
        _ => {}
    }
}

/// Which way a folly's front (its doorway) looks: down its hill, away from the summit.
pub(super) fn folly_face(n: &Net, x: f32, z: f32) -> P {
    n.layout.hills.iter().min_by(|a, b| a.polar([x, z]).0.total_cmp(&b.polar([x, z]).0)).map_or([-1.0, 0.0], |h| unit(sub([x, z], h.c)))
}

/// A red telephone kiosk at the back of the pavement, its door to the road (`face`), lit inside
/// after dark.
fn phone_kiosk(g: &mut Gen, x: f32, z: f32, face: P) {
    let base = ground_y(x, z) + PAVE_Y;
    let yaw = face[0].atan2(face[1]);
    g.lifted(base, |g| {
        // the model has real glass and a ceiling lamp of its own; the light it throws:
        g.model0(PropModel::PhoneBox, x, z, yaw);
        g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Spill, pos: v3(x, 2.0, z), dir: v3(face[0], -0.4, face[1]), color: 0xfff0d0, power: 0.35 });
        g.c.colliders.push(Collider { min_x: x - 0.48, max_x: x + 0.48, min_z: z - 0.48, max_z: z + 0.48, h: 2.5, los: false });
    });
}

/// Half the distance between the gateposts of a lane: its carriageway and a little.
pub(super) fn gate_half(n: &Net, x: f32, z: f32) -> f32 {
    n.nearest(x, z, 6.0).map_or(2.0, |h| n.edges[h.edge as usize].class.half() + 0.9)
}

/// The gateposts where a lane leaves the road: two stone pillars either side of it and a few
/// yards of dry-stone wall running off each along the road (the place's point is on the lane,
/// `face` the way on).
fn gateposts(g: &mut Gen, n: &Net, x: f32, z: f32, face: P) {
    let half = gate_half(n, x, z);
    let l = left(face);
    let turn = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), -face[1].atan2(face[0])).to_homogeneous();
    for side in [-1.0f32, 1.0] {
        let (px, pz) = (x + l[0] * side * half, z + l[1] * side * half);
        let gy = ground_y(px, pz);
        g.p.col(0x77736a).cuboid_m(&(tr(px, gy + 0.75, pz) * turn), v3(0.5, 1.5, 0.5), (1.0, 1.0, 1.0));
        g.p.col(0x8a857a).cuboid_m(&(tr(px, gy + 1.55, pz) * turn), v3(0.62, 0.12, 0.62), (1.0, 1.0, 1.0));
        g.c.obbs.push(Obb { cx: px, cz: pz, ax: face[0], az: face[1], hx: 0.26, hz: 0.26, h: gy + 1.6, los: false });
        // the wall off it, along the road
        let o = add([px, pz], mul(l, side * 0.3));
        let f = F::free(o[0], o[1], l[0] * side, l[1] * side);
        g.boundary(&f, 5, 0.0, 0.0, 7.0, 0.0, true);
    }
}

/// Cobs tethered on the verges of the country lanes, here and there: where each stands and the
/// way to the lane from it.
pub fn verge_horses() -> &'static Vec<(P, P)> {
    static V: std::sync::OnceLock<Vec<(P, P)>> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let n = roads::net();
        let mut v = vec![];
        for (e, ed) in n.edges.iter().enumerate() {
            let h = hash(n.ekey(e as u32), 7, 65);
            if ed.class != Class::Lane || ed.len < 120.0 || h % 6 != 0 {
                continue;
            }
            let side = if (h >> 8) % 2 == 0 { 1.0 } else { -1.0 };
            let sp = roads::spots::Spot { e: e as u32, s: ed.len * 0.5, side };
            let p = n.out(sp, ed.class.half() + ed.class.verge().max(1.2) + 0.9);
            if n.layout.land(p) != Use2::Country {
                continue;
            }
            v.push((p, unit(sub(n.out(sp, 0.0), p))));
        }
        v
    })
}

/// What an open space has in the part of it that is in this tile.
fn areas(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    let lay = &n.layout;
    for (ai, a) in lay.areas.iter().enumerate() {
        if a.bb.2 < x0 || a.bb.0 > x0 + CELL || a.bb.3 < z0 || a.bb.1 > z0 + CELL {
            continue;
        }
        let kind = a.kind.as_str();
        // the boundary: railings round a park, a wall round the prison, a hedge round a pasture
        let m = a.poly.len();
        for k in 0..m {
            let (p, q) = (a.poly[k], a.poly[(k + 1) % m]);
            let len = dist(p, q);
            let d = unit(sub(q, p));
            let pieces = (len / 8.0).ceil().max(1.0) as usize;
            let span = |i: usize| (len * i as f32 / pieces as f32, len * (i + 1) as f32 / pieces as f32);
            // a gap in the middle of each side (the docks' fence has only its gates, where
            // the roads go through, and none along the quay's edge)
            // (and none across a road or a path: the whole piece is looked along, not only
            // its middle, or a footpath crossing a park meets the railings)
            let gap = |i: usize| {
                let (s0, s1) = span(i);
                (pieces > 2 && i == pieces / 2 && kind != "docks") || (0..=8).any(|k| !off_road(n, add(p, mul(d, s0 + (s1 - s0) * k as f32 / 8.0)), 0.4))
            };
            for i in 0..pieces {
                let (s0, s1) = span(i);
                let mid = add(p, mul(d, (s0 + s1) * 0.5));
                if !inside(x0, z0, mid) || gap(i) {
                    continue;
                }
                if kind == "docks" && [-3.0f32, 3.0].iter().any(|s| lay.area_at(add(mid, mul([-d[1], d[0]], *s))).is_some_and(|k| lay.areas[k].kind == "basin")) {
                    continue;
                }
                let o = add(p, mul(d, s0));
                let f = F::free(o[0], o[1], d[0], d[1]);
                match kind {
                    "park" | "green" | "field" => g.railing(&f, (0.0, 0.0), (s1 - s0, 0.0), 1.1, true),
                    "prison" => {
                        g.gwall(&f, T_PRISON_STONE, (0.0, 0.0), (s1 - s0, 0.0), 0.0, 5.5);
                        g.gwall(&f, T_PRISON_STONE, (s1 - s0, 0.3), (0.0, 0.3), 0.0, 5.5);
                        g.gcoll(&f, 0.0, 0.0, s1 - s0, 0.3, 5.5, true);
                    }
                    // a tidy hedge, rounded off where it stops for a gap (its corners overlap)
                    "pasture" | "fair" => g.hedgerow(&hedge::Line::tidy(p, q), s0, s1, (i == 0 || gap(i - 1), i + 1 == pieces || gap(i + 1))),
                    "paddock" => super::camp::post_and_rail(g, &f, s1 - s0),
                    "docks" => docks::chain_fence(g, &f, (0.0, 0.0), (s1 - s0, 0.0), 2.2, true),
                    _ => {}
                }
            }
        }
        let salt = 600 + ai as u32;
        match kind {
            "park" | "green" => scatter(x0, z0, 15.0, salt, |p, h| {
                // (not on a road a district's streets run across the open space: a bench stood
                // in Burnhope Grove's carriageway, `nothing_stands_in_a_carriageway`)
                if n.clearance(p, |_| true, |c| c.corridor()) < 1.0 {
                    return;
                }
                if lay.area_at(p) == Some(ai) && h % 100 < 34 && crate::roads::poly_dist(&a.poly, p) > 3.0 && !lay.places.iter().any(|pl| pl.kind == "camp" && (pl.x - p[0]).abs() < 34.0 && (pl.z - p[1]).abs() < 30.0) {
                    g.tree(p[0], p[1], 7.0 + (h % 5) as f32);
                } else if lay.area_at(p) == Some(ai) && h % 100 > 95 {
                    g.prop(PropKind::Bench, p[0], p[1], (h % 6) as f32, 0x4a3a2a);
                }
            }),
            // the two cell blocks of `BLENDSWAP_PRISON`, north and south of the gate lodge (in the
            // west wall), their fronts to the coast road
            "prison" if super::BLENDSWAP_PRISON => {
                let (cx, cz) = ((a.bb.0 + a.bb.2) * 0.5 + 2.0, (a.bb.1 + a.bb.3) * 0.5);
                for (x, z) in [(cx, cz - 38.0), (cx + 4.0, cz + 30.0)] {
                    if inside(x0, z0, [x, z]) {
                        g.prison_wing(x, z, 2);
                    }
                }
            }
            "prison" => scatter(x0, z0, 40.0, salt, |p, h| {
                if lay.area_at(p) == Some(ai) && crate::roads::poly_dist(&a.poly, p) > 22.0 {
                    // cell blocks
                    g.deck_flats(&F::new(p[0] - 14.0, p[1] - 4.0, (h % 2) as u8 * 2), 4, 4);
                }
            }),
            "carpark" => super::stadium::car_park(g, n, &a.poly, x0, z0),
            "docks" => scatter(x0, z0, 22.0, salt, |p, h| {
                // (none round Mallone's warehouse, which has its own: `town/docks.rs`)
                let near_shed = crate::docks::local(p[0], p[1]).is_some_and(|(lx, lz)| lx.abs() < 70.0 && lz.abs() < 50.0);
                if lay.area_at(p) == Some(ai) && crate::roads::poly_dist(&a.poly, p) > 6.0 && h % 100 < 55 && !near_shed {
                    // containers, some stacked
                    let cols = [0x7a2e22, 0x2b4a6a, 0x3d5a3a, 0x8a6a2a];
                    on_ground(g, p[0], p[1], |g| {
                        let n2 = 1 + (h >> 8) % 2;
                        for k in 0..n2 {
                            g.p.col(cols[((h >> (4 + k * 3)) % 4) as usize]).cuboid(v3(p[0], 1.3 + 2.6 * k as f32, p[1]), v3(12.0, 2.6, 2.5));
                        }
                        g.c.colliders.push(Collider { min_x: p[0] - 6.0, max_x: p[0] + 6.0, min_z: p[1] - 1.25, max_z: p[1] + 1.25, h: 2.6 * n2 as f32, los: true });
                    });
                }
            }),
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The tile
// ---------------------------------------------------------------------------------------------

/// Colliders belong to the tile their middle is in.
fn keep_own(c: &mut Cell, x0: f32, z0: f32) {
    c.colliders.retain(|k| inside(x0, z0, [(k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5]));
    c.obbs.retain(|k| inside(x0, z0, [k.cx, k.cz]));
    c.screens.retain(|k| inside(x0, z0, [k.0.cx, k.0.cz]));
}

/// The layer a plot is built in (`layers`): the plots', or its named place's site's.
fn plot_layer(n: &'static Net, i: u32) -> Layer {
    let p = &n.plots[i as usize];
    if p.kind == PlotKind::Place { Layer::Site(&n.layout.places[p.place as usize].kind) } else { Layer::Plots }
}

pub(super) fn gen_tile(ci: i32, cj: i32) -> (Cell, Parts) {
    let n = roads::net();
    let gr = ground::ground();
    let (x0, z0) = (road_x(ci), road_z(cj));
    let (cx, cz) = block_center(ci, cj);
    let kind = cell_kind(ci, cj);
    let mut g = new_gen(ci, cj, kind);
    layers::mark(&g, Layer::Ground);
    if kind == CellKind::Sea {
        return (g.c, g.p);
    }
    ground_squares(&mut g.p, ci, cj);
    // roads, junctions, railway
    for e in n.edges_in(x0 - 14.0, z0 - 14.0, x0 + CELL + 14.0, z0 + CELL + 14.0) {
        edge_surface(&mut g, n, gr, e, x0, z0);
    }
    for ni in n.nodes_in(x0, z0, x0 + CELL, z0 + CELL) {
        if inside(x0, z0, [n.nodes[ni as usize].x, n.nodes[ni as usize].z]) {
            node_surface(&mut g, n, gr, ni);
        }
    }
    layers::mark(&g, Layer::Structures);
    rails(&mut g, n, x0, z0);
    lxing::build(&mut g, n, gr, x0, z0);
    quay_walls(&mut g, n, x0, z0);
    bridges(&mut g, n, gr, x0, z0);
    beck_bridges(&mut g, n, gr, x0, z0);
    viaducts(&mut g, n, gr, x0, z0);
    layers::mark(&g, Layer::Furniture);
    signs::tile_signs(&mut g, x0, z0);
    layers::mark(&g, Layer::Site("farm"));
    super::farm::boards(&mut g, n, x0, z0);
    // the old seafront along the Front: promenade, railings, sands, huts, the pier
    if ci == 5 && promenade(cj) {
        layers::mark(&g, Layer::Front);
        gen_beach(&mut g, ci, cj, cz);
    }
    layers::mark(&g, Layer::Areas);
    areas(&mut g, n, x0, z0);
    layers::mark(&g, Layer::Country);
    country(&mut g, n, gr, x0, z0);
    super::quarry::build(&mut g, n, x0, z0);
    // the soft clocks in their clearing, and the deer track to it (`town/clocks.rs`)
    super::clocks::build(&mut g, x0, z0);
    // buildings: this tile's plots and places; solid things are kept by the tile they stand in,
    // so those of the neighbours' plots that reach over the edge are worked out here too
    let own: Vec<u32> = n.plots_in(x0, z0, x0 + CELL, z0 + CELL);
    for &i in &own {
        layers::mark(&g, plot_layer(n, i));
        build_plot(&mut g, n, i);
    }
    for (k, pl) in n.layout.places.iter().enumerate() {
        if pl.half == 0.0 && inside(x0, z0, [pl.x, pl.z]) {
            layers::mark(&g, Layer::Site(&pl.kind));
            build_spot(&mut g, n, k);
        }
    }
    layers::mark(&g, Layer::Country);
    for (p, _) in verge_horses() {
        if inside(x0, z0, *p) {
            g.tethered(p[0], p[1]);
        }
    }
    // the docks on the staithe: Mallone's warehouse, inside and out (`town/docks.rs`)
    if crate::docks::origin().is_some_and(|o| inside(x0, z0, [o.0, o.1])) {
        layers::mark(&g, Layer::Site("docks"));
        docks::build(&mut g);
    }
    layers::raw(false, &g.c);
    keep_own(&mut g.c, x0, z0);
    let mut scratch = new_gen(ci, cj, kind);
    for i in n.plots_in(x0 - 48.0, z0 - 48.0, x0 + CELL + 48.0, z0 + CELL + 48.0) {
        let p = &n.plots[i as usize];
        let c = p.centre();
        // (a site reaches its half side from its middle, and a little more: the stadium's)
        let reach = if p.kind == PlotKind::Place { n.layout.places[p.place as usize].half + 15.0 } else { 20.0 };
        if own.contains(&i) || c[0] < x0 - reach || c[0] > x0 + CELL + reach || c[1] < z0 - reach || c[1] > z0 + CELL + reach {
            continue;
        }
        layers::reach(&scratch, plot_layer(n, i));
        build_plot(&mut scratch, n, i);
        scratch.p = Parts::default();
    }
    // (and a farm next door, whose farmstead reaches over: `town/farm.rs`)
    for (k, pl) in n.layout.places.iter().enumerate() {
        if pl.kind == "farm" && !inside(x0, z0, [pl.x, pl.z]) && pl.x > x0 - 60.0 && pl.x < x0 + CELL + 60.0 && pl.z > z0 - 60.0 && pl.z < z0 + CELL + 60.0 {
            layers::reach(&scratch, Layer::Site("farm"));
            build_spot(&mut scratch, n, k);
            scratch.p = Parts::default();
        }
    }
    layers::raw(true, &scratch.c);
    keep_own(&mut scratch.c, x0, z0);
    g.c.colliders.append(&mut scratch.c.colliders);
    g.c.obbs.append(&mut scratch.c.obbs);
    g.c.measure_spill(ci, cj);
    let _ = cx;
    (g.c, g.p)
}

// ---------------------------------------------------------------------------------------------
// What `world.rs`, the far map and the page ask
// ---------------------------------------------------------------------------------------------

/// Height of the walkable surface: pavements and kerbed verges a kerb above the road, the
/// sites of the named places likewise, the promenade and the pier's deck as they were.
pub fn surface_y_graph(x: f32, z: f32) -> f32 {
    let (a, b) = front_range();
    if x >= 168.0 && z > a && z < b {
        if x >= 196.0 {
            return pier_deck(x, z).unwrap_or_else(|| ground_y(x, z));
        }
        return PAVE_Y;
    }
    let n = roads::net();
    let gy = ground_y(x, z);
    match n.surface(x, z) {
        (Surface::Pavement, _) => gy + PAVE_Y,
        (Surface::Verge, Some(h)) if n.edges[h.edge as usize].class == Class::Estate => gy + PAVE_Y,
        (Surface::Median, _) => gy + 0.16,
        (Surface::Off, _) => {
            if on_paved_site(x, z) {
                gy + PAVE_Y
            } else {
                gy
            }
        }
        _ => gy,
    }
}

/// On the square of a named place's paved site. `site_paving` paves all of it, or where a street
/// still crosses it only its part off the roads; the whole square is asked here all the same, so
/// that no kerb car stands by such a site (`sim/parking.rs`): the road's edge beside one is not
/// kerbed, and its verge can stand above the carriageway (Chapel Street by The Wagon and Horses,
/// 8 cm).
pub(crate) fn on_paved_site(x: f32, z: f32) -> bool {
    roads::net().layout.places.iter().any(|p| {
        let (dx, dz) = (x - p.x, z - p.z);
        p.half > 0.0 && !site_unpaved(&p.kind) && (dx * p.face[0] + dz * p.face[1]).abs() < p.half && (dz * p.face[0] - dx * p.face[1]).abs() < p.half
    })
}

/// Height of the road's surface as `edge_surface` draws it, for a wheel standing on it: the
/// carriageway a skin above the road's profile, a pavement (or an estate's kerbed verge) a kerb
/// above that, a lane's verge just proud of it; anywhere else the ground.
pub fn drawn_road_y(x: f32, z: f32) -> f32 {
    let n = roads::net();
    let gr = ground::ground();
    let (s, hit) = n.surface(x, z);
    let Some(h) = hit else {
        return ground_y(x, z) + if s == Surface::Carriageway { SKIN } else { 0.0 };
    };
    let c = n.edges[h.edge as usize].class;
    let road = gr.profile(n, h.edge, h.s);
    match s {
        Surface::Carriageway => road + SKIN,
        Surface::Pavement if !matches!(c, Class::Dual | Class::Alley | Class::Track | Class::Path) => road + PAVE_Y + SKIN,
        Surface::Verge if c == Class::Estate => road + PAVE_Y + SKIN,
        Surface::Verge => road + 0.03,
        Surface::Median => road + 0.16,
        _ => ground_y(x, z),
    }
}

/// The district of a tile, for the rules that still think in tiles (who spawns where).
pub fn district_graph(ci: i32, cj: i32) -> District {
    let n = roads::net();
    let (cx, cz) = block_center(ci, cj);
    match n.layout.land([cx, cz]) {
        Use2::Sea => District::Beach,
        Use2::District(d) => match n.layout.districts[d as usize].pattern {
            Pattern::Terraces => District::OldTown,
            Pattern::Centre => District::Midtown,
            Pattern::Works => District::Industrial,
            Pattern::Towers => District::Downtown,
            Pattern::Front => District::Beach,
            _ => District::Suburb,
        },
        Use2::Area(a) => match n.layout.areas[a as usize].kind.as_str() {
            "pasture" | "fair" | "wood" | "paddock" | "pitch" => District::Country,
            "docks" | "quay" | "prison" | "carpark" => District::Industrial,
            _ => District::Suburb,
        },
        Use2::Country => District::Country,
    }
}

pub fn district_name_graph(ci: i32, cj: i32) -> Option<String> {
    let n = roads::net();
    let (cx, cz) = block_center(ci, cj);
    match n.layout.land([cx, cz]) {
        Use2::District(d) => Some(n.layout.districts[d as usize].name.clone()),
        Use2::Area(a) if !n.layout.areas[a as usize].name.is_empty() => Some(n.layout.areas[a as usize].name.clone()),
        _ => None,
    }
}

/// The road network and the rest of the layout as JSON for the page's map: places as before,
/// and every road as a polyline with its class and name.
pub fn map_json() -> String {
    let n = roads::net();
    let esc = |s: &str| s.replace('\\', "").replace('"', "'");
    let line = |o: &mut String, pts: &[P], step: usize| {
        o.push('[');
        let m = pts.len();
        let mut k = 0;
        loop {
            let _ = write!(o, "{}{:.0},{:.0}", if k == 0 { "" } else { "," }, pts[k][0], pts[k][1]);
            if k == m - 1 {
                break;
            }
            k = (k + step).min(m - 1);
        }
        o.push(']');
    };
    let mut o = String::from("{\"lm\":[");
    // (not the soft clocks: they are for finding, `clocks.rs`)
    for (k, p) in n.layout.places.iter().filter(|p| p.kind != crate::clocks::KIND).enumerate() {
        let _ = write!(o, "{}[{:.0},{:.0},\"{}\",\"{}\"]", if k == 0 { "" } else { "," }, p.x, p.z, esc(&p.kind), esc(&p.name));
    }
    o.push_str("],\"roads\":[],\"net\":[");
    for (k, e) in n.edges.iter().enumerate() {
        let _ = write!(o, "{}[{},{},", if k == 0 { "" } else { "," }, e.class as u8, e.name);
        line(&mut o, &e.pts, 3);
        o.push(']');
    }
    o.push_str("],\"names\":[");
    for (k, s) in n.names.iter().enumerate() {
        let _ = write!(o, "{}\"{}\"", if k == 0 { "" } else { "," }, esc(s));
    }
    o.push_str("],\"water\":[");
    for (k, w) in n.layout.water.iter().enumerate() {
        let _ = write!(o, "{}[{:.0},", if k == 0 { "" } else { "," }, w.width);
        line(&mut o, &w.pts, 4);
        o.push(']');
    }
    o.push_str("],\"rail\":[");
    for (k, r) in n.layout.rail.iter().enumerate() {
        o.push_str(if k == 0 { "" } else { "," });
        line(&mut o, &r.pts, 6);
    }
    o.push_str("],\"areas\":[");
    for (k, a) in n.layout.areas.iter().enumerate() {
        let _ = write!(o, "{}[\"{}\",\"{}\",", if k == 0 { "" } else { "," }, esc(&a.kind), esc(&a.name));
        line(&mut o, &a.poly, 1);
        o.push(']');
    }
    o.push_str("],\"districts\":[");
    for (k, d) in n.layout.districts.iter().enumerate() {
        let _ = write!(o, "{}[{},\"{}\",", if k == 0 { "" } else { "," }, d.pattern as u8, esc(&d.name));
        line(&mut o, &d.poly, 1);
        o.push(']');
    }
    o.push_str("],\"coast\":");
    line(&mut o, &n.layout.coast, 1);
    o.push('}');
    o
}

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod invariants;

/// The level crossings: panels, barriers, lights, signs (`signals.rs` says where and when).
mod lxing;
