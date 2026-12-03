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
        let bmax = d.clear + PARAPET_PAST;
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
                g.upright(T_PANEL, pa, pb, (ya - dd, yb - dd), (ya + PARAPET_H, yb + PARAPET_H));
                let ((qa, _), (qb, _)) = (pt(b0, side * (w - PARAPET_W)), pt(b1, side * (w - PARAPET_W)));
                g.upright(T_PANEL, qa, qb, (ya, yb), (ya + PARAPET_H, yb + PARAPET_H));
                let top = [v(pa, ya + PARAPET_H), v(pb, yb + PARAPET_H), v(qb, yb + PARAPET_H), v(qa, ya + PARAPET_H)];
                g.p.tex(T_CONCRETE).quad2(top, top.map(|c| (c.x / tu, c.z / tv)));
            }
        }
        // nobody on foot on the deck walks through its parapets (`parapet_keep`; a vehicle up
        // there is kept between them by `ground::deck_keep`)
        let reach = [(-bmax, -w), (-bmax, w), (bmax, -w), (bmax, w)].iter().map(|(b, o)| dist(pt(*b, *o).0, d.at)).fold(0.0, f32::max) + 1.0;
        g.c.keeps.push(Keep { x: d.at[0], z: d.at[1], r: reach, keep: parapet_keep });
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

/// A bridge's parapets: how high they stand over its deck, how thick they are (in from the
/// deck's edge), and how far past the way kept clear below (`Deck::clear`) they run on at
/// either end.
const PARAPET_H: f32 = 1.1;
const PARAPET_W: f32 = 0.3;
const PARAPET_PAST: f32 = 1.0;

/// Keeps whoever is on foot up on a bridge's deck (`feet`: as high as he can step, his feet
/// and a step) out of its parapets, as they are drawn (`bridges`): pushed back to the side he
/// is on, and told which way. They are no boxes of the tile's, since whoever is on the road or
/// the line below walks under them: so neither is he kept who is under the deck, nor one who
/// has jumped as high as their tops, nor what does not climb (minus infinity: a townsperson,
/// who is never up on a deck).
pub(in crate::town) fn parapet_keep(x: &mut f32, z: &mut f32, r: f32, feet: f32) -> Option<(f32, f32)> {
    let (gr, n) = (ground::ground(), roads::net());
    for d in gr.decks.iter().filter(|d| !d.viaduct) {
        if dist(d.at, [*x, *z]) > d.half + 40.0 {
            continue;
        }
        let ed = &n.edges[d.e as usize];
        let w = ed.class.half() + ed.class.verge();
        // (the parapets run from one side of the way below to the other, square to it)
        if dot(sub([*x, *z], d.at), left(d.under_dir)).abs() > d.clear + PARAPET_PAST {
            continue;
        }
        let Some(h) = n.nearest_where(*x, *z, w + 2.0 + r, |k, _| k == d.e) else { continue };
        let deck = gr.profile(n, d.e, h.s);
        if !(feet > deck - 1.0 && feet < deck + PARAPET_H) {
            continue;
        }
        let (off, (inner, outer)) = (h.off.abs(), (w - PARAPET_W - r, w + r));
        if off > inner && off < outer {
            let to = if off < w - PARAPET_W * 0.5 { inner } else { outer };
            let out = mul(left(ed.at(h.s).1), h.off.signum());
            *x += out[0] * (to - off);
            *z += out[1] * (to - off);
            let s = if to == inner { -1.0 } else { 1.0 };
            return Some((out[0] * s, out[1] * s));
        }
    }
    None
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


#[cfg(test)]
mod tests {
    use super::*;
    use crate::footing::{self, Asker, Hint};
    use crate::world::World;

    /// Nobody on foot walks through a parapet. On every deck there is (a bridge over a road or
    /// the railway, a viaduct, a small bridge over a beck), every 2 m along each parapet, from
    /// a metre short of it he walks square at it for 20 m and is stopped by it, still on the
    /// deck. (On a bridge over a road or the railway the parapets were drawn and solid only to
    /// vehicles: he walked off the deck through them and dropped to the road or the line below.
    /// And the parapet of a small bridge by a tile's edge was no tile's to keep: he walked off
    /// that side into the beck.) And who is under a bridge walks under its parapets.
    #[test]
    fn nobody_walks_through_a_parapet() {
        let (gr, n) = (ground::ground(), roads::net());
        // (edge, metres along it, how far from the centre line the parapet's inner face stands on that side, what it is)
        let mut walks: Vec<(u32, f32, f32, String)> = vec![];
        for d in &gr.decks {
            let ed = &n.edges[d.e as usize];
            let c = ed.class;
            let what = format!("{} at {:.0}, {:.0}", if d.viaduct { "the viaduct" } else { "the bridge" }, d.at[0], d.at[1]);
            if d.viaduct {
                // (not the last 3 m at either end, where he may walk round the end of it)
                let mut s = d.s - d.half + 3.0;
                while s < d.s + d.half - 3.0 {
                    walks.extend([-1.0f32, 1.0].map(|side| (d.e, s, side * c.corridor(), what.clone())));
                    s += 2.0;
                }
                continue;
            }
            // (a bridge's parapets stand over the way kept clear below, square to it however
            // skew the crossing: the place on each `b` metres across that way)
            let (nu, half) = (left(d.under_dir), c.half() + c.verge() - PARAPET_W);
            let t0 = dot(ed.at(d.s).1, nu);
            for side in [-1.0f32, 1.0] {
                let mut b = -d.clear + 0.5;
                while b < d.clear - 0.5 {
                    let mut s = d.s + b / t0;
                    for _ in 0..6 {
                        let (p, dir) = ed.at(s);
                        s += (b - dot(sub(add(p, mul(left(dir), side * half)), d.at), nu)) / t0;
                    }
                    walks.push((d.e, s, side * half, what.clone()));
                    b += 2.0;
                }
            }
        }
        for b in &gr.spans {
            let mut s = b.s0 + 0.3;
            while s < b.s1 - 0.3 {
                walks.extend([-1.0f32, 1.0].map(|side| (b.e, s, side * n.edges[b.e as usize].class.corridor(), format!("the beck bridge at {:.0}, {:.0}", b.at[0], b.at[1]))));
                s += 1.0;
            }
        }
        assert!(gr.decks.iter().filter(|d| !d.viaduct).count() >= 3 && gr.decks.iter().any(|d| d.viaduct) && gr.spans.len() >= 10 && walks.len() > 500);
        let mut tiles = World::default();
        const R: f32 = 0.3;
        let mut wrong = vec![];
        // (he, who climbs, by the height of his feet; and a townsperson, who does not, wherever
        // the deck is the ground to her: a viaduct, a small bridge)
        for ((e, s, face, what), climbs) in walks.iter().flat_map(|w| [(w, true), (w, false)]) {
            if !climbs && gr.decks.iter().any(|d| d.e == *e && !d.viaduct && (s - d.s).abs() < d.half + 40.0) {
                continue;
            }
            let ed = &n.edges[*e as usize];
            let (p, dir) = ed.at(*s);
            let (a, b) = (cell_of(p[0] - 45.0, p[1] - 45.0), cell_of(p[0] + 45.0, p[1] + 45.0));
            for cj in a.1..=b.1 {
                for ci in a.0..=b.0 {
                    ground::cache(ci, cj);
                    tiles.cells.entry((ci, cj)).or_insert_with(|| crate::town::gen_cell(ci, cj).0);
                }
            }
            let stood = |x: f32, z: f32, reach: f32| footing::at(x, z, Asker::Climber(&tiles), Hint::reach(reach)).y;
            let (out, from) = (mul(left(dir), face.signum()), face.abs() - 1.0);
            let (mut x, mut z) = (p[0] + out[0] * from, p[1] + out[1] * from);
            let deck = stood(x, z, gr.profile(n, *e, *s) + 0.5);
            assert!((deck - gr.profile(n, *e, *s)).abs() < 0.25, "{what}, {s:.0} m along: not on its deck a metre from the parapet ({deck:.2}, the road at {:.2})", gr.profile(n, *e, *s));
            let mut y = deck;
            for _ in 0..400 {
                x += out[0] * 0.05;
                z += out[1] * 0.05;
                tiles.collide_circle_at(&mut x, &mut z, R, if climbs { y + 0.25 } else { f32::NEG_INFINITY });
                y = stood(x, z, y + 0.25);
            }
            // (how far from the road's middle he is now: he may have slid along the parapet)
            let off = n.nearest_where(x, z, 60.0, |k, _| k == *e).map_or(f32::MAX, |h| h.off.abs());
            // (stopped at the parapet's face, to a hand's breadth)
            if y < deck - 0.5 || off > face.abs() - R + 0.15 {
                wrong.push(format!("{what}, {s:.0} m along {}: {} walking {} he got {off:.2} m from the middle (the parapet's face is at {:.2}), {:.2} m under the deck", n.name(*e), if climbs { "he," } else { "a townsperson," }, if *face < 0.0 { "right" } else { "left" }, face.abs(), deck - y));
            }
        }
        assert!(wrong.is_empty(), "of {} walks at a parapet, he walked through it in {}:\n  {}", walks.len(), wrong.len(), wrong[..wrong.len().min(40)].join("\n  "));
        // under a bridge, along the road or the line below, nothing of its parapets is in the way
        for d in gr.decks.iter().filter(|d| !d.viaduct) {
            let (a, b) = (cell_of(d.at[0] - 45.0, d.at[1] - 45.0), cell_of(d.at[0] + 45.0, d.at[1] + 45.0));
            for cj in a.1..=b.1 {
                for ci in a.0..=b.0 {
                    tiles.cells.entry((ci, cj)).or_insert_with(|| crate::town::gen_cell(ci, cj).0);
                }
            }
            let mut k = -30.0f32;
            while k <= 30.0 {
                let (x, z) = (d.at[0] + d.under_dir[0] * k, d.at[1] + d.under_dir[1] * k);
                let low = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                assert!(parapet_keep(&mut x.clone(), &mut z.clone(), R, low + 0.25).is_none() && parapet_keep(&mut x.clone(), &mut z.clone(), R, f32::NEG_INFINITY).is_none(), "under the bridge at {:.0}, {:.0} its parapet is in the way, {k:.0} m along the way below", d.at[0], d.at[1]);
                k += 0.5;
            }
        }
    }

    /// Under the viaduct. Its deck is the ground to whoever is on it, and was the only floor
    /// there: walking in under an arch at the land's height he was stopped at the line of the
    /// parapet 6 to 16 m over his head (a box with no underside), and set down under the deck he
    /// stood up on it. Now, across under every open bay of it, square to the road, he walks
    /// through from one side to the other on the land, never lifted, and is drawn there; a bay
    /// the land fills keeps him out, and so does every small bridge over a beck, as before
    /// (nobody walks under those: he is not let in with his head in the slab). And whoever is
    /// up on a deck is still on it there.
    #[test]
    fn he_walks_under_the_viaducts_arches() {
        use crate::world::HEADROOM;
        let (gr, n) = (ground::ground(), roads::net());
        // (edge, metres along it, half the width of the deck with its parapets, what it is)
        let mut ways: Vec<(u32, f32, f32, String)> = vec![];
        for d in gr.decks.iter().filter(|d| d.viaduct) {
            // (three ways under each bay: a field wall or a trough may stand in one)
            for w in viaduct_piers(d).windows(2) {
                for k in [-4.0f32, 0.0, 4.0] {
                    ways.push((d.e, (w[0] + w[1]) * 0.5 + k, ground::viaduct_half(n.edges[d.e as usize].class), format!("the viaduct's bay at {:.0} m", (w[0] + w[1]) * 0.5)));
                }
            }
        }
        for b in &gr.spans {
            ways.push((b.e, (b.s0 + b.s1) * 0.5, ground::beck_span_half(n.edges[b.e as usize].class), format!("the bridge over the beck at {:.0}, {:.0}", b.at[0], b.at[1])));
        }
        let mut tiles = World::default();
        const R: f32 = 0.3;
        let (mut through, mut kept_out) = (vec![], 0);
        for (e, s, half, what) in &ways {
            let ed = &n.edges[*e as usize];
            let (p, dir) = ed.at(*s);
            let (a, b) = (cell_of(p[0] - 45.0, p[1] - 45.0), cell_of(p[0] + 45.0, p[1] + 45.0));
            for cj in a.1..=b.1 {
                for ci in a.0..=b.0 {
                    ground::cache(ci, cj);
                    tiles.cells.entry((ci, cj)).or_insert_with(|| crate::town::gen_cell(ci, cj).0);
                }
            }
            let (out, deck, from) = (left(dir), gr.profile(n, *e, *s), half + 8.0);
            let at = |o: f32| [p[0] + out[0] * o, p[1] + out[1] * o];
            // up on the deck, he is on the deck
            let on = footing::at(p[0], p[1], Asker::Climber(&tiles), Hint::reach(deck + 0.25));
            assert!((on.y - deck).abs() < 0.2, "{what}: up on it he stands at {:.2}, the deck at {deck:.2}", on.y);
            // the highest the land lies across under it
            let top = (0..=40).map(|k| at(-half + 2.0 * half * k as f32 / 40.0)).map(|q| ground::land(q[0], q[1])).fold(f32::MIN, f32::max);
            let low = (0..=40).map(|k| at(-half + 2.0 * half * k as f32 / 40.0)).map(|q| ground::land(q[0], q[1])).fold(f32::MAX, f32::min);
            // (a bay of the viaduct that the land comes up under is filled with brick, `viaducts`,
            // by the lowest the land lies under it: one with 5.5 m and more under the deck all
            // the way across is an open arch, one with nowhere 4.3 m under it is filled, and
            // between the two it is not judged which)
            let viaduct = what.contains("viaduct");
            let room = viaduct && top < deck - 5.5;
            let shut = !viaduct || low > deck - 4.3;
            let [mut x, mut z] = at(from);
            let mut y = ground::land(x, z);
            let mut far = from;
            // (time enough to slide along a field wall on the way and round its end)
            for _ in 0..3 * ((2.0 * from + 2.0) / 0.05) as usize {
                if far < -half - 2.0 {
                    break;
                }
                let (wx, wz) = (x, z);
                x -= out[0] * 0.05;
                z -= out[1] * 0.05;
                tiles.collide_circle_at(&mut x, &mut z, R, y + 0.25);
                let f = footing::at(x, z, Asker::Climber(&tiles), Hint::reach(y + 0.25));
                // (no step up of more than a step: he does not climb a bank or a wall by walking at it)
                if f.y > y + 0.25 {
                    (x, z) = (wx, wz);
                    continue;
                }
                let off = dot(sub([x, z], p), out);
                if off.abs() < *half {
                    assert!(!shut, "{what}: he is under it at {off:.1} m from its middle, his feet {:.2} m under a deck the land lies as little as {:.2} m under", deck - f.y, deck - top);
                    assert!((f.y - ground::land(x, z)).abs() < 1e-3 && f.y < deck - HEADROOM, "{what}: under it at {off:.1} m he stands at {:.2}, the land at {:.2}, the deck at {deck:.2}", f.y, ground::land(x, z));
                    assert_eq!(footing::at(x, z, Asker::Feet, Hint::at(f.y)).y, f.y, "{what}: drawn elsewhere than he stands under it");
                    assert_eq!(footing::at(x, z, Asker::Walker, Hint::at(f.y)).y, f.y, "{what}: a walker under it");
                }
                y = f.y;
                far = far.min(off);
            }
            if room {
                // (something of the fields' in his way before he is at it: not judged this way)
                if far > half + R + 0.1 {
                    continue;
                }
                // (a bank or a hedge may stop him beyond it: through is out from under the far side)
                assert!(
                    far < -half,
                    "{what}: with {:.1} m under the deck he got no further than {far:.1} m from its middle (its far side at {:.1}): he stands at {y:.2}, the land ahead at {:.2}, by {:?}",
                    deck - top, -half, ground::land(x - out[0] * 0.3, z - out[1] * 0.3),
                    tiles.solids_near(x, z, 0.8)
                );
                if !through.contains(what) {
                    through.push(what.clone());
                }
            } else if shut {
                assert!(far > half - R - 0.05, "{what}: with only {:.1} m under the deck he got in under it, to {far:.1} m from its middle", deck - top);
                kept_out += 1;
            }
        }
        println!("walked under {} of {}: {:?}; kept out of {kept_out}", through.len(), ways.len(), through);
        assert!(through.len() >= 8 && kept_out >= gr.spans.len() + 2, "walked under {through:?}, kept out of {kept_out}");
    }
}
