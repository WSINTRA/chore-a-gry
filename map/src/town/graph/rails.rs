//! The railway: its ballast, sleepers and rails across a tile.
use super::*;

/// Track of the railway through the tile: a bed of ballast with its shoulders sloping down into
/// the ground either side, sleepers bedded in it every metre, and two rails standing on them.
/// The bed's top is the highest ground under the track at each point (sampled across it), so
/// the ground never comes up through it, and its shoulders reach down to below the ground at
/// their foot, so it never stands on nothing. Where a road crosses on the level the bed stops at
/// the edge of the road's corridor (the crossing's panels and flush rails are `town/lxing.rs`'s),
/// and over the last few metres before it the track sinks so that the rails come in level with
/// the road (the ballast's top kept at the ground, the sleepers into it): it used to run on over
/// the road on its bed, a slab with the sleepers standing proud of the tarmac (V37).
pub(super) fn rails(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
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
    let xs: Vec<&crate::roads::signals::Crossing> = crate::roads::signals::crossings().iter().filter(|c| c.at[0] > x0 - 60.0 && c.at[0] < x0 + CELL + 60.0 && c.at[1] > z0 - 60.0 && c.at[1] < z0 + CELL + 60.0).collect();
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
