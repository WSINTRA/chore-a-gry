//! The bridges where a road crosses over a road, the railway or a beck.
use super::*;

/// The bridges whose crossing is in the tile: the deck's soffit and fascias under the road it
/// carries, a parapet each side, and an abutment each side of the road (or the railway)
/// underneath, solid to whatever is down there. The abutments run along the road below, at the
/// edge of the way kept clear for it (`Deck::clear`), however skew the crossing, and their wing
/// walls go on along the same line, holding the embankment back from it for as long as the
/// embankment stands over the ground beside the road below (the ground stops square to them:
/// `Ground::under_deck`).
pub(super) fn bridges(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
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
pub(super) fn beck_bridges(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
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
