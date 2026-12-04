//! The junctions: each node's surface, kerbs, islands and turning heads, and its signals.
use super::*;

/// Whether the corner of a junction between a road of class `ca` and the next round, of class
/// `cb`, is paved a kerb up (in town, or on a town's kind of road); otherwise it is the roads'
/// grass verges, 3 cm up.
pub(super) fn corner_paved(town: bool, ca: Class, cb: Class) -> bool {
    let (wa, wb) = (ca.verge() + ca.pavement(), cb.verge() + cb.pavement());
    !((wa <= 0.0 && wb <= 0.0) || !(town || matches!(ca, Class::Estate | Class::Street | Class::Terrace | Class::Main)))
}

/// How high over the carriageway a dual carriageway's reservation is carried on through a
/// junction where slip roads leave or join it (`reservation`), as along the road itself.
pub(super) const RESERVATION: f32 = 0.16;

/// The two roads of a junction (as it lists them) that are the dual carriageway running
/// through it, if that is what it is: two ends of a dual carriageway nearly opposite each
/// other, and every other road one way (a slip road). Its reservation runs on through.
pub(super) fn reservation(n: &Net, ni: u32) -> Option<(usize, usize)> {
    let nd = &n.nodes[ni as usize];
    let leaves = |k: usize| {
        let (e, at_b) = nd.out[k];
        roads::build::leaving(&n.edges[e as usize], at_b)
    };
    let duals: Vec<usize> = (0..nd.out.len()).filter(|&k| n.edges[nd.out[k].0 as usize].class == Class::Dual).collect();
    (duals.len() == 2 && dot(leaves(duals[0]), leaves(duals[1])) < -0.9 && nd.out.iter().enumerate().all(|(k, &(e, _))| duals.contains(&k) || n.edges[e as usize].oneway)).then(|| (duals[0], duals[1]))
}

/// A junction being surfaced: what the parts of `node_surface` all need of it.
#[derive(Clone, Copy)]
struct Junction<'a> {
    n: &'a Net,
    gr: &'a ground::Ground,
    ni: u32,
    nd: &'a roads::Node,
    c: P,
    /// The junction's own height.
    y: f32,
    town: bool,
    /// Each arm: where its trimmed end is, which way it leaves, its class.
    arms: &'a [(P, P, Class)],
    /// The roads of the arms, in the same order (`Net::round`).
    round: &'a [(u32, bool)],
    road_tex: usize,
}

impl Junction<'_> {
    /// The `k`th of `steps` points round the junction's middle at radius `r`.
    fn ring(&self, r: f32, k: usize, steps: usize) -> P {
        let a = k as f32 * TAU / steps as f32;
        [self.c[0] + a.cos() * r, self.c[1] + a.sin() * r]
    }
}

/// One corner of a junction, between an arm and the next: its kerb, the back of its pavement,
/// whether it is paved, and the line between an estate road's kerbed grass verge and its
/// pavement carried round it.
type Corner = (Vec<(P, f32)>, Vec<P>, bool, Option<Vec<P>>);

/// The surface of a junction: the carriageway between the ends of the roads that meet there and
/// the pavement round its corners; a roundabout's ring and island; a cul-de-sac's turning head.
pub(super) fn node_surface(g: &mut Gen, n: &Net, gr: &ground::Ground, ni: u32) {
    let nd = &n.nodes[ni as usize];
    let c = [nd.x, nd.z];
    let y = gr.node_y[ni as usize];
    let town = in_town(n, c);
    // each arm, in the order round the junction its surface goes (`Net::round`): where its
    // trimmed end is, which way it leaves, its class
    let round = n.round(ni);
    let arms: Vec<(P, P, Class)> = round
        .iter()
        .map(|&(e, at_b)| {
            let ed = &n.edges[e as usize];
            let (p, d) = ed.at(if at_b { ed.len - ed.tb } else { ed.ta });
            (p, if at_b { mul(d, -1.0) } else { d }, ed.class)
        })
        .collect();
    // (where only unadopted roads meet or end, their binder course: `Edge::unadopted`)
    let road_tex = if !nd.out.is_empty() && nd.out.iter().all(|&(e, _)| n.edges[e as usize].unadopted) { T_BINDER } else { T_TARMAC };
    let j = Junction { n, gr, ni, nd, c, y, town, arms: &arms, round: &round, road_tex };
    layers::mark(g, Layer::Carriageway);
    match nd.kind {
        NodeKind::Roundabout => roundabout(g, &j),
        NodeKind::Head => {
            let steps = 16;
            let rim: Vec<P> = (0..steps).map(|k| j.ring(nd.r, k, steps)).collect();
            g.fan(road_tex, c, &rim, y + SKIN, true);
            if let [(_, d, cl)] = arms[..] {
                let (e, at_b) = nd.out[0];
                let ed = &n.edges[e as usize];
                let cut = head_cut(nd.r, cl).min(ed.len * 0.45);
                let ys = gr.profile(n, e, if at_b { ed.len - cut } else { cut });
                layers::mark(g, Layer::Pavements);
                head_kerb(g, c, d, cl, nd.r, y, (ys, ys));
            }
        }
        NodeKind::End => {
            let (e, at_b) = nd.out[0];
            let ed = &n.edges[e as usize];
            if road_end_paved(n, ed, c) {
                let s = if at_b { ed.len - ed.tb } else { ed.ta };
                let (p, d) = ed.at(s);
                // (the way on past the end)
                let d = if at_b { d } else { mul(d, -1.0) };
                layers::mark(g, Layer::Pavements);
                end_kerb(g, p, d, ed.class, gr.profile(n, e, s));
            }
        }
        _ => crossing(g, &j),
    }
}

/// A roundabout: its ring and island, the paint round them, and the chevron boards and lamp on
/// the island.
fn roundabout(g: &mut Gen, j: &Junction) {
    let Junction { nd, c, y, town, arms, .. } = *j;
    let ring = |r: f32, k: usize, steps: usize| j.ring(r, k, steps);
    let (r, ri) = (nd.r + 0.4, (nd.r - 7.5).max(2.0));
    let steps = 28;
    for k in 0..steps {
        g.patch(T_TARMAC, [ring(ri, k, steps), ring(r, k, steps), ring(r, k + 1, steps), ring(ri, k + 1, steps)], y + SKIN);
        // the island: kerbed grass, a touch domed
        let l = g.lift;
        let (a, b) = (ring(ri, k, steps), ring(ri, k + 1, steps));
        let (tu, tv) = tile_m(T_GRASS);
        let q = [v3(c[0], y + 0.5 - l, c[1]), v3(b[0], y + 0.18 - l, b[1]), v3(a[0], y + 0.18 - l, a[1]), v3(a[0], y + 0.18 - l, a[1])];
        g.p.tex(T_GRASS).quad(q, q.map(|p| (p.x / tu, p.z / tv)));
        let q = [v3(a[0], y - l, a[1]), v3(b[0], y - l, b[1]), v3(b[0], y + 0.18 - l, b[1]), v3(a[0], y + 0.18 - l, a[1])];
        g.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.3), (1.0, 0.3), (1.0, 0.0), (0.0, 0.0)]);
        // a broken white line round the outside, and a pavement where no road joins
        let m = ring(r - 0.5, k, steps * 2 + 1);
        let _ = m;
        let open = arms.iter().any(|(p, _, cl)| dist(*p, ring(r, k, steps)) < cl.corridor() + 2.5 || dist(*p, ring(r, k + 1, steps)) < cl.corridor() + 2.5);
        if !open && town {
            layers::mark(g, Layer::Pavements);
            g.patch(T_PAVE, [ring(r, k, steps), ring(r + 2.4, k, steps), ring(r + 2.4, k + 1, steps), ring(r, k + 1, steps)], y + PAVE_Y + SKIN);
            layers::mark(g, Layer::Carriageway);
        }
    }
    // paint: a white line round the island's kerb, and a broken one round the outside
    // of the ring across each mouth (it carries on between them as the kerb)
    let l = g.lift;
    let paint = |g: &mut Gen, r0: f32, r1: f32, k: usize, steps: usize| {
        let q = [ring(r0, k, steps), ring(r1, k, steps), ring(r1, k + 1, steps), ring(r0, k + 1, steps)];
        let v = [q[3], q[2], q[1], q[0]].map(|p| v3(p[0], y + PAINT - l, p[1]));
        g.p.col(WHITE).quad_n(v, [(0.0, 0.0); 4], [Vector3::y(); 4]);
    };
    let fine = 56;
    for k in 0..fine {
        paint(g, ri + 0.3, ri + 0.45, k, fine);
        let mid = ring(nd.r - 0.2, 2 * k + 1, fine * 2);
        let at_mouth = arms.iter().any(|(p, _, cl)| dist(*p, mid) < cl.half() + 1.0);
        if at_mouth && k % 2 == 0 {
            paint(g, nd.r - 0.35, nd.r - 0.15, k, fine);
        }
    }
    // on the island, facing each road in: a board of white chevrons on black, pointing
    // the way the traffic goes round, and a lamp in the middle
    layers::mark(g, Layer::Furniture);
    if ri > 4.0 {
        for (p, d, cl) in arms {
            if !cl.traffic() {
                continue;
            }
            let u = unit(sub(*p, c));
            let _ = d;
            // to the left of a driver coming in
            let t = [-u[1], u[0]];
            let bc = add(c, mul(u, ri - 1.3));
            let at = |a: f32, h: f32, o: f32| v3(bc[0] + t[0] * a + u[0] * o, y + 0.2 + h - l, bc[1] + t[1] * a + u[1] * o);
            let nrm = v3(u[0], 0.0, u[1]);
            let (w, lo, hi) = (1.9, 0.75, 1.65);
            g.p.col(0x17181b).quad_n([at(w, lo, 0.0), at(-w, lo, 0.0), at(-w, hi, 0.0), at(w, hi, 0.0)], [(0.0, 0.0); 4], [nrm; 4]);
            g.p.col(0x4a4f53).quad_n([at(-w, lo, -0.04), at(w, lo, -0.04), at(w, hi, -0.04), at(-w, hi, -0.04)], [(0.0, 0.0); 4], [-nrm; 4]);
            for post in [-w + 0.3, w - 0.3] {
                let q = at(post, 0.0, -0.06);
                g.p.col(0x4a4f53).cuboid(v3(q.x, q.y + lo * 0.5 - 0.1, q.z), v3(0.08, lo + 0.2, 0.08));
            }
            let mid = (lo + hi) * 0.5;
            for k in 0..4 {
                let a0 = -w + 0.35 + k as f32 * 0.9;
                for sgn in [-1.0f32, 1.0] {
                    // one arm of a chevron: from the outside edge in to its point
                    let (y0, y1) = (mid + sgn * 0.36, mid);
                    let q = [at(a0, y0, 0.02), at(a0 + 0.3, y0, 0.02), at(a0 + 0.66, y1, 0.02), at(a0 + 0.36, y1, 0.02)];
                    g.p.col(0xe8e8e2).quad_n(q, [(0.0, 0.0); 4], [nrm; 4]);
                    g.p.col(0xe8e8e2).quad_n([q[3], q[2], q[1], q[0]], [(0.0, 0.0); 4], [nrm; 4]);
                }
            }
        }
    }
    g.lamp(c[0], c[1]);
}

/// A junction where roads meet (plain, a mini roundabout or signals): the carriageway between
/// the arms' ends, the corners round it, and what stands or is painted on it.
fn crossing(g: &mut Gen, j: &Junction) {
    let Junction { n, gr, ni, nd, c, arms, round, road_tex, .. } = *j;
    // (a corner where two roads meet end to end is one when they are cut back from it,
    // `roads::build::planarize`; a bend nearly straight on is not, and is the roads')
    if arms.len() < 2 || (arms.len() == 2 && !nd.out.iter().any(|&(e, at_b)| if at_b { n.edges[e as usize].tb } else { n.edges[e as usize].ta } > 0.0)) {
        return;
    }
    // each arm's end is at that road's own height where its strip begins (`corners`)
    let ends: Vec<f32> = round.iter().map(|&(e, at_b)| {
        let ed = &n.edges[e as usize];
        gr.profile(n, e, if at_b { ed.len - ed.tb } else { ed.ta })
    }).collect();
    let mid = gr.node_mid[ni as usize];
    let (rim, corners) = corners(j, &ends);
    // the fan from the middle to the rim in rings, each point no lower than the ground
    // (as the kerb's), so that the ground does not come up through it between them
    const RINGS: usize = 3;
    let mid = mid.max(ground_y(c[0], c[1]));
    let at = |q: P, y: f32, r: usize| -> (P, f32) {
        if r == 0 {
            return (c, mid + SKIN);
        }
        let f = r as f32 / RINGS as f32;
        let p = lerp(c, q, f);
        let y = mid + (y - mid) * f;
        (p, if r == RINGS { y } else { y.max(ground_y(p[0], p[1])) } + SKIN)
    };
    // (where paths meet on a hill, the worn ground of their scars)
    let mid_tex = if arms.iter().all(|a| a.2 == Class::Path) && hill_cover(c).is_some() { T_SCAR } else { road_tex };
    for k in 0..rim.len() {
        let (a, b) = (rim[k], rim[(k + 1) % rim.len()]);
        if dist(a.0, b.0) < 0.01 {
            continue;
        }
        for r in 0..RINGS {
            let (a0, b0, a1, b1) = (at(a.0, a.1, r), at(b.0, b.1, r), at(a.0, a.1, r + 1), at(b.0, b.1, r + 1));
            if r > 0 {
                g.tri_y(mid_tex, [a0, a1, b0]);
            }
            g.tri_y(mid_tex, [b0, a1, b1]);
        }
    }
    layers::mark(g, Layer::Pavements);
    corner_paving(g, &corners);
    let y = mid;
    layers::mark(g, Layer::Carriageway);
    reservation_through(g, j, &ends);
    lines_through(g, j);
    match nd.kind {
        NodeKind::Mini => {
            g.disc_paint(WHITE, c, 1.6, y + PAINT);
        }
        NodeKind::Signals => {
            // the signal heads, railings and controller of `town/furniture.rs`
            layers::mark(g, Layer::Furniture);
            super::furniture::signals(g, arms);
            // (or, with the models switched off, the stand-in head on a pole at the left
            // of each approach)
            for (p, d, cl) in arms.iter().filter(|_| !FURN_SIGNALS) {
                let q = add(*p, mul(left(*d), -(cl.half() + 0.6)));
                on_ground(g, q[0], q[1], |g| {
                    g.p.col(0x2c2f33).prism(&tr(q[0], 0.0, q[1]), 0.07, 0.07, 3.3, 6, false);
                    g.p.col(0x15161a).cuboid(v3(q[0], 3.0, q[1]), v3(0.34, 0.95, 0.34));
                    // (dark: the lit aspect is the renderer's, `render/signals.rs`)
                    for (k, hex) in [0x3a0c0au32, 0x3a2a08, 0x0a2a14].into_iter().enumerate() {
                        g.p.col(hex).cuboid(v3(q[0] + d[0] * 0.18, 3.3 - k as f32 * 0.3, q[1] + d[1] * 0.18), v3(0.16, 0.16, 0.16));
                    }
                    g.c.colliders.push(Collider { min_x: q[0] - 0.12, max_x: q[0] + 0.12, min_z: q[1] - 0.12, max_z: q[1] + 0.12, h: 3.4, los: false });
                });
            }
        }
        _ => {}
    }
}

/// The outline of a junction's carriageway (each point with its height) and its corners, each
/// arm's end at the height `ends` gives it.
fn corners(j: &Junction, ends: &[f32]) -> (Vec<(P, f32)>, Vec<Corner>) {
    let Junction { n, ni, town, arms, round, .. } = *j;
    // The kerb between each arm and the next is a curve: the two kerb lines run on from
    // the arms' ends to the corner where they would meet, and the curve leaves each at
    // the same distance from that corner (so its radius is what the arms were cut back
    // by: `Class::kerb_radius`). Where the lines do not meet (arms that run on into each
    // other) it is the straight line between the ends. Always the same number of points.
    // (`roads::kerb_fillet`, which `Net::junction_rim` draws the same outline with)
    const ARC: usize = roads::KERB_ARC;
    let (meet, straight, fillet) = (roads::kerb_meet, roads::kerb_straight, roads::kerb_fillet);
    // The back of the pavement round a corner whose kerb curves: the same curve drawn
    // in by the pavement's width where that leaves it any radius, and otherwise the
    // sharp corner the two back lines make (which may lie a little out along either
    // road, over its own pavement). Never the straight line from one end to the other,
    // which cut back across the mouth of a narrow road (an alley's) as a jagged slab.
    let back_round = |pa: P, da: P, pb: P, db: P| -> Vec<P> {
        if let Some(v) = fillet(pa, da, pb, db) {
            return v;
        }
        match meet(pa, da, pb, db) {
            Some((t, u)) if t > -40.0 && u > -40.0 && t < 40.0 && u < 40.0 => {
                let x = add(pa, mul(da, t));
                let mut v = vec![pa];
                v.extend(std::iter::repeat(x).take(ARC + 1));
                v.push(pb);
                v
            }
            _ => straight(pa, pb),
        }
    };
    // clockwise round the junction: each arm's left kerb, its right, and the curve on to
    // the next arm's left. The surface is not level: each arm's end is at that road's own
    // height where its strip begins, and a corner's kerb goes from the one to the other,
    // so that every road runs on into it without a step (V1: flat at the junction's
    // height, it met the roads a step up or down and showed a dark band across them).
    let mut rim: Vec<(P, f32)> = vec![];
    let mut corners: Vec<Corner> = vec![];
    for k in 0..arms.len() {
        let ((pa, da, ca), (pb, db, cb)) = (arms[k], arms[(k + 1) % arms.len()]);
        let (ya, yb) = (ends[k], ends[(k + 1) % arms.len()]);
        let (la, lb) = (left(da), left(db));
        let (ka, kb) = (add(pa, mul(la, -ca.half())), add(pb, mul(lb, cb.half())));
        let curved = fillet(ka, da, kb, db);
        // (out in the country, between two roads that run on nearly straight, along their own
        // edges, `Net::corner_along`: the junction's rim draws the same)
        let on = |wa: f32, wb: f32| n.corner_along(ni, round[k], round[(k + 1) % round.len()], wa, wb);
        let kerb = curved.clone().or_else(|| on(ca.half(), cb.half())).unwrap_or_else(|| straight(ka, kb));
        let m = kerb.len() - 1;
        // (never under the ground, which is graded to the roads either side and on a
        // slope may stand a little over a line between them; the ends stay exactly at
        // the roads' own heights)
        let along = ground::kerb_ys(&kerb, ya, yb);
        let kerb: Vec<(P, f32)> = kerb
            .into_iter()
            .enumerate()
            .map(|(i, q)| {
                let y = along[i];
                (q, if i == 0 || i == m { y } else { y.max(ground_y(q[0], q[1])) })
            })
            .collect();
        rim.push((add(pa, mul(la, ca.half())), ya));
        rim.extend(kerb.iter().copied());
        let (wa, wb) = (ca.verge() + ca.pavement(), cb.verge() + cb.pavement());
        let paved = corner_paved(town, ca, cb);
        // (out in the country a corner is the roads' grass verges, as wide as theirs)
        let (wa, wb) = if paved { (wa.max(1.6), wb.max(1.6)) } else { (ca.verge(), cb.verge()) };
        let (ba, bb) = (add(pa, mul(la, -(ca.half() + wa))), add(pb, mul(lb, cb.half() + wb)));
        let back = if curved.is_some() { back_round(ba, da, bb, db) } else { on(ca.half() + wa, cb.half() + wb).unwrap_or_else(|| straight(ba, bb)) };
        // An estate road's kerbed grass verge goes on round the corner between the kerb
        // and the pavement, narrowing to nothing onto a road without one (the corner was
        // paved right out to the kerb, twice the width of the pavement it ran on into,
        // which narrowed to a strip behind the grass).
        let kv = |c: Class| if c == Class::Estate && paved { c.verge() } else { 0.0 };
        let (va, vb) = (kv(ca), kv(cb));
        let verge = (va > 0.0 || vb > 0.0).then(|| {
            let (qa, qb) = (add(pa, mul(la, -(ca.half() + va))), add(pb, mul(lb, cb.half() + vb)));
            if curved.is_some() { back_round(qa, da, qb, db) } else { on(ca.half() + va, cb.half() + vb).unwrap_or_else(|| straight(qa, qb)) }
        });
        corners.push((kerb, back, paved, verge));
    }
    // (a corner's paving or verge is laid from its kerb to the back of it a pair of
    // points at a time, and where roads leave at a narrow angle and are cut back a long
    // way the back's line, made apart from the kerb's, can cross it into the junction:
    // any point of it inside the junction's own outline is drawn in to the kerb, or
    // the corner lay over the carriageway there)
    let outline: Vec<P> = rim.iter().map(|r| r.0).collect();
    for (kerb, back, _, verge) in corners.iter_mut() {
        for line in std::iter::once(back).chain(verge.iter_mut()) {
            for (i, q) in line.iter_mut().enumerate().take(kerb.len()) {
                if dist(*q, kerb[i].0) > 0.05 && roads::poly_contains(&outline, *q) {
                    *q = kerb[i].0;
                }
            }
        }
    }
    (rim, corners)
}

/// The paving (or, out of town, the grass verge) of each corner, from its kerb to its back.
fn corner_paving(g: &mut Gen, corners: &[Corner]) {
    // (the strip between two lines round a corner is laid a pair of points at a time
    // even where one line stands still: a kerb's curve and its pavement's back leave the
    // roads at different points, so one may repeat a point where the other goes on, and
    // skipping that step left a wedge of the ground showing where each arm's pavement
    // ran on from the corner's; a triangle with no area is dropped by `quad_n`)
    for (kerb, back, paved, verge) in corners {
        if !*paved {
            // a grass verge round the corner (V6: nothing was drawn there, and the ground
            // showed through as tarmac in squares)
            for i in 0..kerb.len() - 1 {
                let ((ka, ya), (kb, yb)) = (kerb[i], kerb[i + 1]);
                let (ta, tb) = (ya + 0.03, yb + 0.03);
                g.tri_y(T_GRASS, [(ka, ta), (back[i], ta), (back[i + 1], tb)]);
                g.tri_y(T_GRASS, [(ka, ta), (back[i + 1], tb), (kb, tb)]);
            }
            continue;
        }
        let l = g.lift;
        for i in 0..kerb.len() - 1 {
            let ((ka, ya), (kb, yb)) = (kerb[i], kerb[i + 1]);
            let (ta, tb) = (ya + PAVE_Y + SKIN, yb + PAVE_Y + SKIN);
            // the paving from the kerb (or from the grass of a verge) to its back
            let (fa, fb) = match verge {
                Some(v) => {
                    g.tri_y(T_GRASS, [(ka, ta), (v[i], ta), (v[i + 1], tb)]);
                    g.tri_y(T_GRASS, [(ka, ta), (v[i + 1], tb), (kb, tb)]);
                    (v[i], v[i + 1])
                }
                None => (ka, kb),
            };
            g.tri_y(T_PAVE, [(fa, ta), (back[i], ta), (back[i + 1], tb)]);
            g.tri_y(T_PAVE, [(fa, ta), (back[i + 1], tb), (fb, tb)]);
            if dist(ka, kb) > 0.02 {
                let q = [v3(ka[0], ya - l, ka[1]), v3(kb[0], yb - l, kb[1]), v3(kb[0], tb - l, kb[1]), v3(ka[0], ta - l, ka[1])];
                g.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.3), (1.0, 0.3), (1.0, 0.0), (0.0, 0.0)]);
            }
            // (and its back edge down under the ground, as along the roads)
            let (qa, qb) = (back[i], back[i + 1]);
            if dist(qa, qb) > 0.02 {
                let q = [v3(qa[0], ta - 0.7 - l, qa[1]), v3(qb[0], tb - 0.7 - l, qb[1]), v3(qb[0], tb - l, qb[1]), v3(qa[0], ta - l, qa[1])];
                g.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.7), (1.0, 0.7), (1.0, 0.0), (0.0, 0.0)]);
            }
        }
    }
}

/// Out in the country, the lines of an A road that runs on through a junction (two of its roads
/// of the same name, nearly straight on), carried on across it along the road's own
/// line: its centre line, dashed as along the road, and an A road's edge line on the side no
/// other road leaves between them. (They stopped at the ends of the two roads' strips, as much
/// as 40 m apart where a lane forks off at a shallow angle: Moor Road at Leazes Gate.)
fn lines_through(g: &mut Gen, j: &Junction) {
    let Junction { n, gr, ni, town, arms, round, .. } = *j;
    if town || arms.iter().any(|a| a.2 == Class::Dual) {
        return;
    }
    let m = arms.len();
    for k0 in 0..m {
        for k1 in k0 + 1..m {
            let (ed0, ed1) = (&n.edges[round[k0].0 as usize], &n.edges[round[k1].0 as usize]);
            if ed0.name != ed1.name || ed0.class != ed1.class || ed0.class != Class::A || dot(arms[k0].1, arms[k1].1) > -0.9 {
                continue;
            }
            let c = ed0.class;
            let (period, on) = if c == Class::A { (9.0, 6.0) } else { (9.0, 3.0) };
            // (which side of each the corner between them with no road leaving is: the right of
            // the one the corner leaves, the left of the next)
            let side = if (k0 + 1) % m == k1 { Some(-1.0f32) } else if (k1 + 1) % m == k0 { Some(1.0) } else { None };
            for (k, sg) in [(k0, side), (k1, side.map(|s| -s))] {
                let (e, at_b) = round[k];
                let ed = &n.edges[e as usize];
                let trim = if at_b { ed.tb } else { ed.ta };
                let steps = (trim / 0.5).ceil().max(1.0) as usize;
                // a cross-section `d` metres out from the middle, the line `o` left of the
                // centre line at the height of the junction's surface there
                let sec = |d: f32, o: f32| -> Option<Sec> {
                    let s = if at_b { ed.len - d } else { d };
                    let (p, dir) = ed.at(s);
                    let l = left(if at_b { mul(dir, -1.0) } else { dir });
                    let q = add(p, mul(l, o));
                    let y = gr.junction_y(ni, q)?.max(ground_y(q[0], q[1]));
                    Some(Sec { p, l, y, s })
                };
                let mut lines: Vec<(f32, f32, bool)> = vec![(0.0, 0.07, true)];
                if let (true, Some(sg)) = (c == Class::A, sg) {
                    lines.push((sg * (c.half() - 0.25), 0.05, false));
                }
                for (o, w, dashed) in lines {
                    for i in 0..steps {
                        let (d0, d1) = (trim * i as f32 / steps as f32, trim * (i + 1) as f32 / steps as f32);
                        let s = if at_b { ed.len - (d0 + d1) * 0.5 } else { (d0 + d1) * 0.5 };
                        if dashed && s.rem_euclid(period) >= on {
                            continue;
                        }
                        if let (Some(a), Some(b)) = (sec(d0, o), sec(d1, o)) {
                            g.stripe(WHITE, &a, &b, o - w, o + w);
                        }
                    }
                }
            }
        }
    }
}

/// The central reservation of a dual carriageway carried on through a junction (`reservation`).
fn reservation_through(g: &mut Gen, j: &Junction, ends: &[f32]) {
    let Junction { n, ni, arms, .. } = *j;
    // where slip roads leave or join a dual carriageway, its central reservation, its
    // kerbs and the lines along it run on through (V6: the reservation stopped either
    // side and the junction was a shapeless unmarked apron)
    if let Some((k0, k1)) = reservation(n, ni) {
        let (p0, p1) = (arms[k0].0, arms[k1].0);
        let dir = unit(sub(p1, p0));
        let (med, half) = (Class::Dual.median(), Class::Dual.half());
        const STEPS: usize = 6;
        let secs: Vec<Sec> = (0..=STEPS)
            .map(|i| {
                let f = i as f32 / STEPS as f32;
                let p = lerp(p0, p1, f);
                let y = ends[k0] + (ends[k1] - ends[k0]) * f;
                let y = if i == 0 || i == STEPS { y } else { y.max(ground_y(p[0], p[1])) };
                Sec { p, l: left(dir), y, s: dist(p0, p) }
            })
            .collect();
        for w in secs.windows(2) {
            let (a, b) = (&w[0], &w[1]);
            g.ribbon(T_GRASS, a, b, -med, med, RESERVATION);
            for sg in [-1.0f32, 1.0] {
                g.kerb(a, b, sg * med, RESERVATION);
                let o = sg * (med + 0.35);
                g.stripe(WHITE, a, b, o - 0.07, o + 0.07);
                if ((a.s + b.s) * 0.5).rem_euclid(12.0) < 4.0 {
                    let o = sg * (med + half) * 0.5;
                    g.stripe(WHITE, a, b, o - 0.07, o + 0.07);
                }
            }
        }
    }
}
