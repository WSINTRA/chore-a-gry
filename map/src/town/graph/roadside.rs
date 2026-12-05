//! What stands along the country lanes and tracks (`docs/lanes/report.html`,
//! `harness/tasks/visual/country-lanes.md`): each side of each, outside the town, is open (the
//! moor: an unfenced road), walled (the intakes, the rough ground and the woods of the hills: a
//! dry-stone wall, `drystone::along`) or hedged (the lowland: a hedgerow on a grass bank,
//! `hedge`), by what the land beside it is. A side is planned once (`plan`), from the network
//! and the land alone, as pieces a few metres long that each belong to the tile the middle of
//! their chord is in; the tile draws its own (`roadside`) and the far map stands in for them
//! (`roadside_far`). Nothing is put across a junction or within its mouth, on a bridge or a
//! bank, by water or the railway, in a farmstead or on a named place's ground, or where a cob is
//! tethered on the verge; a field's gateway is left about once a field, with its gate shut.
use super::*;
use crate::town::drystone::{self, Cope, Spec};

/// What stands along a length of a road's side.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::town) enum Edging {
    Wall,
    Hedge,
}

/// What a piece is: a length of wall or hedge, or the gateway in one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::town) enum What {
    Run(Edging),
    Gate(Edging),
}

/// A piece of a road's side: which side (+1 left of the way the edge runs, -1 right), from
/// where to where along the edge, what it is, whether it is the first and the last of its
/// length (a wall head, a hedge's rounded end), and the field it bounds.
#[derive(Clone, Copy, Debug)]
pub(in crate::town) struct Piece {
    pub(in crate::town) side: f32,
    pub(in crate::town) s0: f32,
    pub(in crate::town) s1: f32,
    pub(in crate::town) what: What,
    pub(in crate::town) ends: (bool, bool),
    pub(in crate::town) field: (i32, i32),
}

/// How far the land is asked along a road, how far short of a junction's mouth everything
/// stops, the shortest length worth building, a gateway's width, and the longest piece.
const STEP: f32 = 2.5;
const END: f32 = 3.0;
const SHORT: f32 = 10.0;
const GATE: f32 = 3.6;
const PIECE: f32 = 8.0;
/// How far a piece's line may bow off its chord (a tighter bend is cut into shorter pieces).
const BOW: f32 = 0.25;
/// How far beyond the back of the verge a wall's middle and a hedge's stand.
const WALL_OFF: f32 = 0.45;
const HEDGE_OFF: f32 = 1.3;

/// How far from the road's centre line an edging's own line runs.
pub(in crate::town) fn line_off(c: Class, k: Edging) -> f32 {
    c.corridor() + if k == Edging::Wall { WALL_OFF } else { HEDGE_OFF }
}

/// What may stand along side `side` of edge `e` at `s`, and the field beyond it: nothing where
/// anything else has the ground.
fn edging_at(n: &Net, gr: &ground::Ground, e: u32, s: f32, side: f32) -> Option<(Edging, (i32, i32))> {
    let ed = &n.edges[e as usize];
    let (c, d) = ed.at(s);
    let l = left(d);
    let cor = ed.class.corridor();
    let out = |o: f32| add(c, mul(l, side * (cor + o)));
    // (the wall's line, the far side of a hedge, and well into the field)
    let (q, q2, f) = (out(WALL_OFF), out(HEDGE_OFF + 0.9), out(7.0));
    let lay = &n.layout;
    let open = |p: P| lay.land(p) == Use2::Country && p[0] < lay.shore(p[1]) - 70.0;
    if !(open(q) && open(q2) && open(f)) {
        return None;
    }
    // a bridge, a small bridge over a beck and the banks either side of it, water
    if gr.on_span(e, s) || (-3..=3).any(|k| gr.over_beck(e, s + k as f32 * 2.0)) || gr.water(n, q[0], q[1]) > 0.2 || gr.water(n, q2[0], q2[1]) > 0.2 {
        return None;
    }
    // the road on a bank or in a cutting: the land beside it is not at its level
    let y = gr.profile(n, e, s);
    if (ground_y(q[0], q[1]) - y).abs() > 0.8 || (ground_y(q2[0], q2[1]) - y).abs() > 1.4 {
        return None;
    }
    // another road, or this one again round a bend; a junction's circle
    if n.clearance(q, |_| true, |c| c.corridor()) < 0.3 || n.clearance(q2, |_| true, |c| c.corridor()) < 0.3 {
        return None;
    }
    if lay.rail_dist(q, RAIL_HEDGE_CLEAR + 2.0) < RAIL_HEDGE_CLEAR + 2.0 || crate::town::farm::in_farmstead(q, 3.0) || crate::town::farm::in_farmstead(q2, 3.0) || kept_clear(q) || kept_clear(q2) || paved(q, 1.5) || paved(q2, 1.5) {
        return None;
    }
    // a named place's ground: whatever is built at a point (a gate's posts, a milestone, a
    // trough, a phone box), and a site's square
    if lay.places.iter().any(|p| p.kind != "grid" && (q[0] - p.x).abs().max((q[1] - p.z).abs()) < p.half.max(10.0) + 2.0) {
        return None;
    }
    if verge_horses().iter().any(|(p, _)| dist(*p, q) < 9.0) {
        return None;
    }
    let (fid, _) = field_at(f);
    let land = field_land(fid);
    let rough = ruggedness(q[0], q[1]) > 0.4;
    // (the intakes: the moor across the road, or within a field or two any way round)
    let moor_near = || field_land(field_at(add(c, mul(l, -side * (cor + 7.0)))).0) == Land::Moor || (0..6).any(|k| {
        let a = k as f32 * PI / 3.0;
        field_land(field_at(add(c, [a.cos() * 140.0, a.sin() * 140.0])).0) == Land::Moor
    });
    match land {
        Land::Moor => None,
        // (a lowland wood comes to the lane's edge with nothing between)
        Land::Wood | Land::Pines => (rough || hill_cover(f).is_some()).then_some((Edging::Wall, fid)),
        _ => Some((if rough || hill_cover(f).is_some() || moor_near() { Edging::Wall } else { Edging::Hedge }, fid)),
    }
}

/// The pieces of a length from `a` to `b` along an edge's side: no longer than `PIECE`, and
/// shorter round a bend (`BOW`).
fn cut(ed: &roads::Edge, off: f32, a: f32, b: f32, mut f: impl FnMut(f32, f32, bool, bool)) {
    let mut k = ((b - a) / PIECE).ceil().max(1.0) as usize;
    let bow = |s0: f32, s1: f32| {
        let at = |s: f32| {
            let (p, d) = ed.at(s);
            add(p, mul(left(d), off))
        };
        let (p0, pm, p1) = (at(s0), at((s0 + s1) * 0.5), at(s1));
        seg_dist(pm, p0, p1).0
    };
    while k < 64 && (0..k).any(|i| bow(a + (b - a) * i as f32 / k as f32, a + (b - a) * (i + 1) as f32 / k as f32) > BOW) {
        k *= 2;
    }
    for i in 0..k {
        f(a + (b - a) * i as f32 / k as f32, a + (b - a) * (i + 1) as f32 / k as f32, i == 0, i + 1 == k);
    }
}

fn plan_edge(n: &Net, gr: &ground::Ground, e: u32) -> Vec<Piece> {
    let ed = &n.edges[e as usize];
    let mut out = vec![];
    if !matches!(ed.class, Class::Lane | Class::Track) || ed.unadopted {
        return out;
    }
    let (lo, hi) = (ed.ta + END, ed.len - ed.tb - END);
    if hi - lo < SHORT {
        return out;
    }
    let m = ((hi - lo) / STEP).ceil() as usize;
    let s_of = |i: usize| lo + (hi - lo) * i as f32 / m as f32;
    for side in [1.0f32, -1.0] {
        let at: Vec<Option<(Edging, (i32, i32))>> = (0..=m).map(|i| edging_at(n, gr, e, s_of(i), side)).collect();
        let mut i = 0;
        while i <= m {
            let Some((kind, _)) = at[i] else {
                i += 1;
                continue;
            };
            let mut j = i;
            while j < m && at[j + 1].is_some_and(|a| a.0 == kind) {
                j += 1;
            }
            let (a, b) = (s_of(i), s_of(j));
            if b - a >= SHORT {
                // the gateways: one into each field the length runs along, a few metres past
                // where the field begins, clear of the length's ends and of each other
                let mut gates: Vec<f32> = vec![];
                let mut k = i;
                while k <= j {
                    let fid = at[k].unwrap().1;
                    let mut k1 = k;
                    while k1 < j && at[k1 + 1].unwrap().1 == fid {
                        k1 += 1;
                    }
                    let (fa, fb) = (s_of(k), s_of(k1));
                    let h = hash(fid.0 * 31 + side as i32, fid.1 * 17 + n.ekey(e), 771);
                    let room = fb - fa - GATE - 12.0;
                    if room > 0.0 && h % 5 != 0 {
                        let g0 = fa + 6.0 + room * ((h >> 4) % 1000) as f32 / 999.0;
                        if g0 - a > 7.0 && b - g0 - GATE > 7.0 && gates.last().is_none_or(|p| g0 - p > 30.0) {
                            gates.push(g0);
                        }
                    }
                    k = k1 + 1;
                }
                let field_of = |s: f32| at[(((s - lo) / (hi - lo) * m as f32).round() as usize).clamp(i, j)].unwrap().1;
                let off = side * line_off(ed.class, kind);
                // (a wall that takes over from a hedge, or gives way to one, runs on into the
                // hedge's end, its head hidden in the leaves: no gap between them)
                let hedge_at = |k: usize| at[k].is_some_and(|x| x.0 == Edging::Hedge);
                let a = if kind == Edging::Wall && i > 0 && hedge_at(i - 1) { a - STEP * 0.9 } else { a };
                let b = if kind == Edging::Wall && j < m && hedge_at(j + 1) { b + STEP * 0.9 } else { b };
                let mut from = a;
                for g0 in gates.iter().copied().chain([b]) {
                    cut(ed, off, from, g0, |s0, s1, first, last| out.push(Piece { side, s0, s1, what: What::Run(kind), ends: (first, last), field: field_of((s0 + s1) * 0.5) }));
                    if g0 < b {
                        out.push(Piece { side, s0: g0, s1: g0 + GATE, what: What::Gate(kind), ends: (true, true), field: field_of(g0) });
                        from = g0 + GATE;
                    }
                }
            }
            i = j + 1;
        }
    }
    out
}

/// The pieces along both sides of edge `e`: worked out the first time it is asked for, and kept.
pub(in crate::town) fn plan(e: u32) -> &'static [Piece] {
    use std::sync::OnceLock;
    static PLAN: OnceLock<Vec<OnceLock<Vec<Piece>>>> = OnceLock::new();
    let n = roads::net();
    let all = PLAN.get_or_init(|| (0..n.edges.len()).map(|_| OnceLock::new()).collect());
    all[e as usize].get_or_init(|| plan_edge(n, ground::ground(), e))
}

/// The line a piece stands along: points of the road's side every couple of metres.
pub(in crate::town) fn piece_line(n: &Net, e: u32, p: &Piece) -> Vec<P> {
    let ed = &n.edges[e as usize];
    let kind = match p.what {
        What::Run(k) | What::Gate(k) => k,
    };
    let off = p.side * line_off(ed.class, kind);
    let k = ((p.s1 - p.s0) / 2.0).ceil().max(1.0) as usize;
    (0..=k)
        .map(|i| {
            let (c, d) = ed.at(p.s0 + (p.s1 - p.s0) * i as f32 / k as f32);
            add(c, mul(left(d), off))
        })
        .collect()
}

/// The middle of a piece's chord: the point that says which tile the piece is (`graph::keep_own`
/// goes by the same sum for what is solid of it).
fn mid(a: P, b: P) -> P {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

/// A number 0..1 for a field's side of a road.
fn fr(field: (i32, i32), side: f32, salt: u32) -> f32 {
    (hash(field.0 * 2 + (side > 0.0) as i32, field.1, salt) & 0xffff) as f32 / 65535.0
}

/// How the wall along a field is built: every field's its own waller's.
fn wall_spec(field: (i32, i32), side: f32) -> Spec {
    let r = fr(field, side, 781);
    let cope = match (r * 100.0) as u32 {
        0..=41 => Cope::Edge,
        42..=66 => Cope::Lean,
        67..=93 => Cope::Slab,
        _ => Cope::BuckDoe,
    };
    Spec { body: 1.05 + 0.25 * fr(field, side, 782), cope, tumble: false, spill: 1.0, throughs: fr(field, side, 783) < 0.6 }
}

/// The hedge along an edge's side: one hedge from end to end of the road (its key), trimmed,
/// or on one road in four left to grow; and how high its bank stands.
fn hedge_of(n: &Net, e: u32, side: f32) -> (u32, hedge::Kind, f32) {
    let h = hash(n.ekey(e), side as i32, 785);
    let wild = h % 4 == 0;
    (h, if wild { hedge::Kind::Overgrown } else { hedge::Kind::Trimmed }, if wild { 0.85 } else { 0.5 + 0.25 * ((h >> 8) & 0xff) as f32 / 255.0 })
}

/// The walls, hedge banks and gateways along edge `e` whose pieces are this tile's.
pub(super) fn roadside(g: &mut Gen, n: &Net, e: u32, x0: f32, z0: f32) {
    for p in plan(e) {
        let pts = piece_line(n, e, p);
        let (a, b) = (pts[0], pts[pts.len() - 1]);
        if !inside(x0, z0, mid(a, b)) {
            continue;
        }
        match p.what {
            What::Run(Edging::Wall) => {
                // (one piece in seven is down, not the first or the last of its length; its
                // stones lie in the field)
                let tumble = !p.ends.0 && !p.ends.1 && hash((a[0] * 10.0) as i32, (a[1] * 10.0) as i32, 787) % 7 == 0;
                // (the field is on the road's `left` times the side: `drystone`'s left is the
                // other way, so its spill is the side turned round)
                drystone::along(g, &pts, &Spec { tumble, spill: -p.side, ..wall_spec(p.field, p.side) }, p.ends);
            }
            What::Run(Edging::Hedge) => hedge_bank(g, n, e, p, &pts),
            What::Gate(k) => gateway(g, p, a, b, k),
        }
    }
}

/// A piece of roadside hedge on its bank.
fn hedge_bank(g: &mut Gen, n: &Net, e: u32, p: &Piece, pts: &[P]) {
    let (key, kind, bank) = hedge_of(n, e, p.side);
    let (a, b) = (pts[0], pts[pts.len() - 1]);
    // the bank: grass, as wide at the foot as the hedge and more, its top under the hedge's foot
    let ed = &n.edges[e as usize];
    let l = g.lift;
    let m = pts.len();
    let (tu, tv) = tile_m(T_GRASS);
    let sec: Vec<[V3; 4]> = (0..m)
        .map(|i| {
            let (_, d) = ed.at(p.s0 + (p.s1 - p.s0) * i as f32 / (m - 1) as f32);
            let o = mul(left(d), p.side);
            let at = |x: f32, y: f32| {
                let q = add(pts[i], mul(o, x));
                v3(q[0], ground_y(q[0], q[1]) + y - l, q[1])
            };
            // (road-side foot, the top's two edges at the height of the bank over the line, field-side foot)
            let top = ground_y(pts[i][0], pts[i][1]) + bank - l;
            let (t0, t1) = (at(-0.5, 0.0), at(0.5, 0.0));
            [at(-1.2, -0.12), v3(t0.x, top, t0.z), v3(t1.x, top, t1.z), at(1.25, -0.12)]
        })
        .collect();
    for i in 0..m - 1 {
        for k in 0..3 {
            let q = [sec[i][k], sec[i + 1][k], sec[i + 1][k + 1], sec[i][k + 1]];
            let uv = q.map(|v| (v.x / tu, v.z / tv));
            let geo = g.p.tex(T_GRASS);
            if (q[1] - q[0]).cross(&(q[2] - q[0])).y >= 0.0 { geo.quad(q, uv) } else { geo.quad([q[3], q[2], q[1], q[0]], [uv[3], uv[2], uv[1], uv[0]]) }
        }
    }
    // the hedge on it: the road's own hedge from end to end, this piece along its chord
    let len = dist(a, b);
    let line = hedge::Line::chord(a, b, key, kind, p.s0);
    g.lift -= bank;
    g.hedgerow_drawn(&line, p.s0, p.s0 + len, p.ends);
    g.lift += bank;
    let (c, d) = (mid(a, b), unit(sub(b, a)));
    g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: d[0], az: d[1], hx: len * 0.5, hz: 0.75 + BOW, h: ground_y(c[0], c[1]) + bank + 1.3, los: true });
}

/// A field's gateway in a roadside wall or hedge, from `a` to `b`: a stone stoop either side in
/// a wall, a timber post in a hedge, and the gate between them shut: weathered timber with a
/// brace, or galvanised steel of seven bars.
fn gateway(g: &mut Gen, p: &Piece, a: P, b: P, kind: Edging) {
    use crate::tex::hedge::{swatch_uv, SW_GALV, SW_POST, SW_TIMBER};
    let len = dist(a, b);
    let d = unit(sub(b, a));
    let (d3, up) = (v3(d[0], 0.0, d[1]), Vector3::y());
    let side3 = v3(-d[1], 0.0, d[0]);
    let l = g.lift;
    let on = |s: f32, y: f32| {
        let q = add(a, mul(d, s));
        v3(q[0], ground_y(q[0], q[1]) + y - l, q[1])
    };
    let h = hash((a[0] * 10.0) as i32, (a[1] * 10.0) as i32, 791);
    // (a wall's stoops stand against its heads, half a head's width into the gateway, so that
    // no slot of light shows between the two; a hedge's posts stand in the gap)
    let inset = if kind == Edging::Wall { 0.15 } else { 0.22 };
    let posts = [inset, len - inset];
    // (the stoops stand a hand over the wall's cope, whatever the waller's height)
    let body = wall_spec(p.field, p.side).body;
    for (i, s) in posts.into_iter().enumerate() {
        if kind == Edging::Wall {
            // a stoop: a squared pillar of gritstone as deep as the wall's head, a little out of
            // plumb, set well down in the ground; a capstone on it, and the gate's iron hooks
            let r = (hash(h as i32, i as i32, 792) & 0xff) as f32 / 255.0;
            let rot = UnitQuaternion::from_euler_angles((r - 0.5) * 0.06, 0.0, (0.5 - r) * 0.05);
            let top = body + drystone::RIDGE + 0.12 + 0.1 * r;
            let tall = top + 0.4;
            for lod in 0..3 {
                drystone::stone(g.p.veg(lod, T_WALLING), on(s, top - tall * 0.5), rot * d3, rot * up, rot * side3, v3(0.34, tall, 0.4), r);
            }
            drystone::stone(g.p.veg(0, T_WALLING), on(s, top + 0.04), rot * d3, rot * up, rot * side3, v3(0.42, 0.08, 0.48), (r * 3.7).fract());
            if i == 0 {
                for y in [0.3, 1.0] {
                    let geo = g.p.veg(0, T_HEDGEROW);
                    let keep = geo.uv_fix;
                    geo.uv_fix = Some(swatch_uv(SW_GALV));
                    geo.cuboid_m(&Matrix4::new_translation(&(on(s + 0.19, y) + side3 * (p.side * 0.06))), v3(0.07, 0.025, 0.025), (1.0, 1.0, 1.0));
                    geo.uv_fix = keep;
                }
            }
        } else {
            for lod in 0..2 {
                let geo = g.p.veg(lod, T_HEDGEROW);
                let keep = geo.uv_fix;
                geo.uv_fix = Some(swatch_uv(SW_POST));
                geo.prism(&Matrix4::new_translation(&on(s, -0.15)), 0.12, 0.11, 1.55, 4, true);
                geo.uv_fix = keep;
            }
        }
    }
    // the gate, hung between them a little off the line
    let steel = h % 5 < 2;
    let (g0, g1) = (posts[0] + 0.2, posts[1] - 0.2);
    let back = side3 * (p.side * 0.06);
    let bx = |geo: &mut crate::meshgen::Geo, a: V3, b: V3, t: f32| {
        let along = b - a;
        let n = along.norm();
        let x = along / n;
        let z = x.cross(&up).try_normalize(1e-6).unwrap_or(side3);
        let y = z.cross(&x);
        let c = (a + b) * 0.5;
        let m = Matrix4::new(x.x, y.x, z.x, c.x, x.y, y.y, z.y, c.y, x.z, y.z, z.z, c.z, 0.0, 0.0, 0.0, 1.0);
        geo.cuboid_m(&m, v3(n, t, t * 0.7), (1.0, 1.0, 1.0));
    };
    // (it hangs level from its hinge: the ground under it is the gateway's)
    let (ya, yb) = (on(g0, 0.0).y, on(g1, 0.0).y);
    let pt = |s: f32, y: f32| {
        let q = add(a, mul(d, s));
        v3(q[0], ya + (yb - ya) * (s - g0) / (g1 - g0) + y, q[1]) + back
    };
    for lod in 0..2 {
        let geo = g.p.veg(lod, T_HEDGEROW);
        let keep = geo.uv_fix;
        geo.uv_fix = Some(swatch_uv(if steel { SW_GALV } else { SW_TIMBER }));
        let (bar, stile) = if steel { (0.04, 0.05) } else { (0.085, 0.1) };
        bx(geo, pt(g0, 0.08), pt(g0, 1.2), stile);
        bx(geo, pt(g1, 0.08), pt(g1, 1.2), stile);
        let bars: &[f32] = match (steel, lod) {
            (true, 0) => &[0.14, 0.27, 0.41, 0.57, 0.75, 0.95, 1.17],
            (false, 0) => &[0.16, 0.38, 0.62, 0.88, 1.16],
            _ => &[0.16, 0.62, 1.16],
        };
        for y in bars {
            bx(geo, pt(g0, *y), pt(g1, *y), bar);
        }
        if lod == 0 {
            if steel {
                bx(geo, pt((g0 + g1) * 0.5, 0.14), pt((g0 + g1) * 0.5, 1.17), bar);
            } else {
                // the diamond brace of a timber gate: up from the hinge to the middle and down
                let mid = (g0 + g1) * 0.5;
                bx(geo, pt(g0, 0.16), pt(mid, 1.16), bar);
                bx(geo, pt(mid, 1.16), pt(g1, 0.16), bar);
            }
        }
        geo.uv_fix = keep;
    }
    let c = mid(a, b);
    g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: d[0], az: d[1], hx: len * 0.5, hz: 0.16, h: ground_y(c[0], c[1]) + 1.25, los: false });
}

/// Is a stretch of a lane or track, by its middle, out in the country on the land (not in the
/// town, on a bridge or over a beck)?
fn rural(n: &Net, gr: &ground::Ground, e: u32, s: f32, mid: P) -> bool {
    n.layout.land(mid) == Use2::Country && !gr.on_span(e, s) && !gr.over_beck(e, s)
}

/// The wear of a country lane or track, laid over its surface as cut-out strips (`T_VERGE`,
/// `tex/verge.rs`): the verge grown in over each edge of a lane's tarmac in tongues and tufts,
/// and the grass crown down the middle of a track between its two ruts. The carriageway under
/// them, its height and whoever stands on it are as they were.
pub(super) fn wear(g: &mut Gen, n: &Net, gr: &ground::Ground, e: u32, x0: f32, z0: f32) {
    use crate::tex::verge::{strip_uv, CROWN, EDGE, STRIP_M};
    let ed = &n.edges[e as usize];
    if !matches!(ed.class, Class::Lane | Class::Track) || ed.unadopted {
        return;
    }
    let half = ed.class.half();
    let secs = sections(n, gr, e, x0, z0);
    // (its own place along the repeat a road, and the two edges not alike)
    let shift = (hash(n.ekey(e), 3, 795) & 0xff) as f32 / 255.0;
    for w in secs.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let mid = lerp(a.p, b.p, 0.5);
        if !inside(x0, z0, mid) || !rural(n, gr, e, (a.s + b.s) * 0.5, mid) {
            continue;
        }
        // a strip from offset `o0` (the strip's top) to `o1` (its foot); none of it on another
        // road's carriageway (a lane that forks off another at a shallow angle lies over it for
        // tens of metres, and its verge grew across the other's tarmac: Leazes Gate over Moor
        // Road, `forks::pieces`)
        let lay = |g: &mut Gen, strip: u8, o0: f32, o1: f32, du: f32| {
            let (v0, v1) = strip_uv(strip);
            for (t0, t1, on) in super::forks::pieces(n, e, a, b, (o0 + o1) * 0.5, &|_| true) {
                if on {
                    continue;
                }
                let (a, b) = (super::forks::sec_between(a, b, t0), super::forks::sec_between(a, b, t1));
                let (ua, ub) = (a.s / STRIP_M + du, b.s / STRIP_M + du);
                let q = [g.at(&a, o0, SKIN + 0.018), g.at(&a, o1, SKIN + 0.018), g.at(&b, o1, SKIN + 0.018), g.at(&b, o0, SKIN + 0.018)];
                let uv = [(ua, v0), (ua, v1), (ub, v1), (ub, v0)];
                let geo = g.p.tex(T_VERGE);
                if (q[1] - q[0]).cross(&(q[2] - q[0])).y >= 0.0 { geo.quad_n(q, uv, [Vector3::y(); 4]) } else { geo.quad_n([q[3], q[2], q[1], q[0]], [uv[3], uv[2], uv[1], uv[0]], [Vector3::y(); 4]) }
            }
        };
        if ed.class == Class::Track {
            lay(g, CROWN, -0.8, 0.8, shift);
            for side in [-1.0f32, 1.0] {
                lay(g, EDGE, side * (half + 0.1), side * (half - 0.55), shift + 0.37 * side);
            }
        } else {
            for side in [-1.0f32, 1.0] {
                lay(g, EDGE, side * (half + 0.12), side * (half - 0.8), shift + 0.37 * side);
            }
        }
    }
}

/// What grows along a side of a road by the land beyond it: (the plant's cell, how wide and
/// how high its card), each with its share.
type Flora = &'static [((u8, u8), f32, f32, u32)];

/// The verge of a country lane in August (`tex/verge.rs`): tall plants standing along the back
/// of the verge, at the foot of the wall or the bank and along the open moor's edge, in drifts
/// of a kind, by the land beyond: heather, bleached grass, bracken and rushes on the moor;
/// bracken, grasses in seed, knapweed, foxgloves and rosebay under a wall; cow parsley gone
/// over, grasses, rosebay, knapweed and meadowsweet under a hedge. Each of every few has a low
/// tuft of grass or heather at its foot, a little nearer the road, so that the plants do not
/// stand in a row on the mown verge. Cards in the cell's planting, crossed near by (three for a
/// bush) and single further off, none far away.
pub(super) fn verge_plants(g: &mut Gen, n: &Net, gr: &ground::Ground, e: u32, x0: f32, z0: f32) {
    use crate::tex::verge::*;
    const MOOR: Flora = &[(LING, 1.0, 0.5, 34), (TUSSOCK, 0.9, 0.55, 24), (BRACKEN, 1.6, 1.2, 14), (RUSH, 0.9, 0.85, 10), (GRASSES, 0.9, 0.7, 8), (GORSE, 1.7, 1.5, 5), (THISTLE, 0.9, 1.0, 3)];
    const WALL: Flora = &[(BRACKEN, 1.6, 1.3, 20), (TUSSOCK, 0.9, 0.6, 14), (GRASSES, 1.0, 0.8, 14), (KNAPWEED, 0.9, 0.95, 12), (ROSEBAY, 1.2, 1.5, 10), (PARSLEY, 1.2, 1.1, 10), (FOXGLOVE, 1.0, 1.4, 8), (THISTLE, 1.0, 1.2, 5), (LING, 1.0, 0.5, 4), (RUSH, 0.9, 0.8, 3)];
    const HEDGE: Flora = &[(PARSLEY, 1.3, 1.15, 24), (GRASSES, 1.0, 0.85, 18), (ROSEBAY, 1.2, 1.5, 14), (KNAPWEED, 0.9, 0.95, 12), (TUSSOCK, 0.9, 0.6, 10), (MEADOWSWEET, 1.1, 1.2, 8), (BRACKEN, 1.6, 1.25, 6), (THISTLE, 1.0, 1.2, 6), (FOXGLOVE, 1.0, 1.4, 4)];
    let ed = &n.edges[e as usize];
    if !matches!(ed.class, Class::Lane | Class::Track) || ed.unadopted {
        return;
    }
    let (lo, hi) = (ed.ta + 1.0, ed.len - ed.tb - 1.0);
    let cor = ed.class.corridor();
    let key = n.ekey(e);
    let l = g.lift;
    const GAP: f32 = 0.8;
    // (only the part of the road that can be in this tile is gone along)
    let near = |p: P| p[0] > x0 - 6.0 && p[0] < x0 + CELL + 6.0 && p[1] > z0 - 6.0 && p[1] < z0 + CELL + 6.0;
    let (Some(k0), Some(k1)) = ((0..ed.pts.len()).find(|k| near(ed.pts[*k])), (0..ed.pts.len()).rev().find(|k| near(ed.pts[*k]))) else { return };
    let (sa, sb) = (ed.cum[k0.saturating_sub(1)].max(lo), ed.cum[(k1 + 1).min(ed.pts.len() - 1)].min(hi));
    let lay = &n.layout;
    for side in [-1.0f32, 1.0] {
        let mut i = (sa / GAP).ceil() as i32;
        while (i as f32) * GAP < sb {
            let s = i as f32 * GAP;
            let h = hash(key ^ (i * 7919), side as i32, 796);
            i += 1;
            let r = |k: u32| ((h >> k) & 0xff) as f32 / 255.0;
            let (c, d) = ed.at(s + (r(0) - 0.5) * 0.9);
            let lf = mul(left(d), side);
            // what the land is, and so how far out the plants stand and how thick
            let fid = field_at(add(c, mul(lf, cor + 7.0))).0;
            let moor = field_land(fid) == Land::Moor;
            // (under a wall or a bank they stand from the back of the mown verge to the foot)
            let (flora, out, thick) = if moor {
                (MOOR, cor - 0.25 + 2.6 * r(8) * r(8), 0.7)
            } else if ruggedness(c[0], c[1]) > 0.4 || hill_cover(c).is_some() {
                (WALL, cor - 0.6 + 0.62 * r(8), 0.8)
            } else {
                (HEDGE, cor - 0.55 + 0.58 * r(8), 0.65)
            };
            // in drifts: thick for a few metres, thin for a few
            let drift = fr((((s + 40.0 * (side + 1.0)) / 9.0).floor() as i32, key), side, 797);
            if r(16) > thick * (0.45 + 1.1 * drift) {
                continue;
            }
            let q = add(c, mul(lf, out));
            if !inside(x0, z0, q) || !rural(n, gr, e, s, q) || gr.water(n, q[0], q[1]) > 0.1 || paved(q, 0.5) || n.clearance(q, |_| true, |c| c.half()) < 0.6 || lay.places.iter().any(|p| p.half == 0.0 && dist([p.x, p.z], q) < 6.0) || crate::town::farm::in_farmstead(q, 1.0) {
                continue;
            }
            // which: mostly the drift's own kind
            let total: u32 = flora.iter().map(|f| f.3).sum();
            let pick = |x: f32| {
                let mut t = (x * total as f32) as u32;
                flora.iter().find(|f| if t < f.3 { true } else { t -= f.3; false }).unwrap_or(&flora[0])
            };
            let &(cell, w, ht, _) = if r(24) < 0.7 { pick(fr((((s + 40.0 * (side + 1.0)) / 9.0).floor() as i32, key), side, 798)) } else { pick(r(4)) };
            let k = 0.65 + 0.7 * r(12);
            let (w, ht) = (w * k * 0.5, ht * k * 0.5);
            let a = r(20) * PI;
            let bush = cell == BRACKEN || cell == GORSE;
            plant(g, cell, v3(q[0], ground_y(q[0], q[1]) - l - 0.04, q[1]), a, w, ht, if bush { 3 } else { 2 });
            // (further off, one card across the way the road is looked along)
            plant_card(g.p.veg(1, T_VERGE), cell, v3(q[0], ground_y(q[0], q[1]) - l - 0.04, q[1]), v3(lf[0], 0.0, lf[1]) * w, ht);
            // a low tuft at its foot, a little nearer the road and along it, near by only
            if r(28) < 0.5 {
                let tuft = if moor { LING } else if r(4) < 0.5 { GRASSES } else { TUSSOCK };
                let (c2, _) = ed.at(s + (r(0) - 0.5) * 0.9 + if r(24) < 0.5 { 0.35 } else { -0.35 });
                let q2 = add(c2, mul(lf, out - 0.25 - 0.2 * r(12)));
                if inside(x0, z0, q2) && n.clearance(q2, |_| true, |c| c.half()) >= 0.6 {
                    let k2 = 0.45 + 0.25 * r(16);
                    plant(g, tuft, v3(q2[0], ground_y(q2[0], q2[1]) - l - 0.03, q2[1]), a + 1.1, 0.5 * k2, 0.35 * k2, 2);
                }
            }
        }
    }
}

/// A plant near by: `n` cards of a cell (`plant_uv`) crossed about its foot, the first turned
/// `a` round from east, `w` half its width and `ht` half its height.
fn plant(g: &mut Gen, cell: (u8, u8), foot: V3, a: f32, w: f32, ht: f32, n: usize) {
    let geo = g.p.veg(0, crate::tex::T_VERGE);
    for k in 0..n {
        let b = a + PI * k as f32 / n as f32;
        plant_card(geo, cell, foot, v3(b.cos(), 0.0, b.sin()) * w, ht);
    }
}

/// One card of a plant, both faces: `right` half its width across, `ht` half its height, lit
/// from above (so that neither face is dark).
fn plant_card(geo: &mut crate::meshgen::Geo, cell: (u8, u8), foot: V3, right: V3, ht: f32) {
    let (u0, v0, u1, v1) = crate::tex::verge::plant_uv(cell);
    let up = v3(0.0, ht, 0.0);
    let c = foot + up;
    let p = [c - right - up, c + right - up, c + right + up, c - right + up];
    let uv = [(u0, v1), (u1, v1), (u1, v0), (u0, v0)];
    let nm = [Vector3::y(); 4];
    geo.quad_n(p, uv, nm);
    geo.quad_n([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]], nm);
}

/// The same from afar, where the real tile is not drawn: each piece of this tile's as a low
/// ridge of two faces, grey for a wall and dark green for a hedge on its bank.
pub(in crate::town) fn roadside_far(g: &mut crate::meshgen::Geo, n: &Net, x0: f32, z0: f32) {
    for e in n.edges_in(x0 - 14.0, z0 - 14.0, x0 + CELL + 14.0, z0 + CELL + 14.0) {
        let ed = &n.edges[e as usize];
        for p in plan(e) {
            let What::Run(kind) = p.what else { continue };
            let off = p.side * line_off(ed.class, kind);
            let at = |s: f32| {
                let (c, d) = ed.at(s);
                (add(c, mul(left(d), off)), left(d))
            };
            let ((a, la), (b, lb)) = (at(p.s0), at(p.s1));
            if !inside(x0, z0, mid(a, b)) {
                continue;
            }
            let (h, w, hex) = match kind {
                Edging::Wall => (wall_spec(p.field, p.side).body + drystone::RIDGE * 0.7, drystone::ROAD_FOOT + 0.1, 0x5f5b52),
                Edging::Hedge => {
                    let (key, _, bank) = hedge_of(n, e, p.side);
                    (bank + 1.3, 1.1, [0x2c4224, 0x31482a, 0x283c20][(key % 3) as usize])
                }
            };
            let v = |q: P, l: P, x: f32, y: f32| v3(q[0] + l[0] * x, ground_y(q[0] + l[0] * x, q[1] + l[1] * x) + y, q[1] + l[1] * x);
            let (a0, b0, a1, b1, a2, b2) = (v(a, la, w, -0.2), v(b, lb, w, -0.2), v(a, la, 0.0, h), v(b, lb, 0.0, h), v(a, la, -w, -0.2), v(b, lb, -w, -0.2));
            crate::town::far::col(g, hex).quad([a0, b0, b1, a1], [(0.0, 0.0); 4]);
            crate::town::far::col(g, hex).quad([a1, b1, b2, a2], [(0.0, 0.0); 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lanes and tracks of the country, each with something planned along it.
    fn planned() -> Vec<u32> {
        let n = roads::net();
        (0..n.edges.len() as u32).filter(|e| !plan(*e).is_empty()).collect()
    }

    /// Nothing planned along a road stands in any road: every piece's line is clear of every
    /// road's corridor (a wall's foot and a bank's too), and of its own road's by what was meant.
    #[test]
    fn nothing_along_a_road_stands_in_one() {
        let n = roads::net();
        let mut bad = vec![];
        let mut count = 0;
        for e in planned() {
            for p in plan(e) {
                for q in piece_line(n, e, p) {
                    count += 1;
                    let c = n.clearance(q, |_| true, |c| c.corridor());
                    if c < 0.3 {
                        bad.push(format!("{} at ({:.0}, {:.0}): {:.2} m from a road's verge", n.name(e), q[0], q[1], c));
                    }
                }
            }
        }
        assert!(count > 2000, "only {count} points planned");
        assert!(bad.is_empty(), "{} of {count}:\n{}", bad.len(), bad[..bad.len().min(20)].join("\n"));
    }

    /// Every piece is solid in the tile that draws it, about the middle of its chord: nobody
    /// walks or drives through a roadside wall, a hedge bank or a shut gate, at a tile's edge or
    /// anywhere else. Asked of the lanes outside the town on the way to the camp and round The
    /// Quarry (every tile they pass through is built).
    #[test]
    fn nobody_walks_through_a_roadside_wall() {
        let n = roads::net();
        let roads_by = |name: &str| (0..n.edges.len() as u32).filter(|e| n.name(*e) == name).collect::<Vec<_>>();
        let mut pieces = 0;
        let mut tiles: std::collections::HashMap<(i32, i32), Cell> = Default::default();
        for name in ["Raven Howe Road", "Keld Lane", "Chapel Lane", "Mine Road"] {
            for e in roads_by(name) {
                for p in plan(e) {
                    let pts = piece_line(n, e, p);
                    let c = mid(pts[0], pts[pts.len() - 1]);
                    let (ci, cj) = cell_of(c[0], c[1]);
                    let cell = tiles.entry((ci, cj)).or_insert_with(|| gen_tile(ci, cj).0);
                    pieces += 1;
                    assert!(cell.obbs.iter().any(|o| (o.cx - c[0]).abs() < 0.01 && (o.cz - c[1]).abs() < 0.01), "{name}: the piece at ({:.1}, {:.1}) is not solid in its tile", c[0], c[1]);
                }
            }
        }
        assert!(pieces > 100, "only {pieces} pieces on those roads");
    }

    /// The moor is open and the intakes are enclosed: Raven Gill Lane over the moor has nothing
    /// along most of it, and Keld Lane under The Quarry is walled or hedged most of its way.
    #[test]
    fn the_moor_is_open_and_the_intakes_enclosed() {
        let n = roads::net();
        let share = |name: &str| {
            let (mut have, mut all) = (0.0, 0.0);
            for e in (0..n.edges.len() as u32).filter(|e| n.name(*e) == name) {
                all += 2.0 * n.edges[e as usize].len;
                have += plan(e).iter().map(|p| p.s1 - p.s0).sum::<f32>();
            }
            have / all
        };
        assert!(share("Raven Gill Lane") < 0.35, "Raven Gill Lane: {:.2} enclosed", share("Raven Gill Lane"));
        assert!(share("Keld Lane") > 0.5, "Keld Lane: {:.2} enclosed", share("Keld Lane"));
    }

    /// Prints what is planned along every named lane and track, and what planning costs:
    ///     cargo test -p chore_map --release roadside_census -- --ignored --nocapture
    #[test]
    #[ignore]
    fn roadside_census() {
        let n = roads::net();
        let t = std::time::Instant::now();
        let mut worst = (0.0f64, 0u32);
        let mut by: std::collections::BTreeMap<String, [f32; 5]> = Default::default();
        for e in 0..n.edges.len() as u32 {
            let ed = &n.edges[e as usize];
            if !matches!(ed.class, Class::Lane | Class::Track) {
                continue;
            }
            let t1 = std::time::Instant::now();
            let ps = plan(e);
            let dt = t1.elapsed().as_secs_f64();
            if dt > worst.0 {
                worst = (dt, e);
            }
            let row = by.entry(n.name(e).to_string()).or_default();
            row[0] += ed.len;
            for p in ps {
                match p.what {
                    What::Run(Edging::Wall) => row[1] += p.s1 - p.s0,
                    What::Run(Edging::Hedge) => row[2] += p.s1 - p.s0,
                    What::Gate(_) => row[3] += 1.0,
                }
                row[4] += 1.0;
            }
        }
        // (the roads of the moor ride, piece by piece: where each side is walled, hedged, open)
        for e in 0..n.edges.len() as u32 {
            if !["Raven Howe Road", "Raven Gill Lane", "Keld Lane"].contains(&n.name(e)) {
                continue;
            }
            for side in [-1.0f32, 1.0] {
                let mut run: Option<(f32, f32, &str)> = None;
                let mut flush = |r: Option<(f32, f32, &str)>| {
                    if let Some((s0, s1, w)) = r {
                        let (a, b) = (n.edges[e as usize].at(s0).0, n.edges[e as usize].at(s1).0);
                        println!("  {} edge {e} side {side:+.0}: {w} {s0:.0}..{s1:.0} m  ({:.0},{:.0}) to ({:.0},{:.0})", n.name(e), a[0], a[1], b[0], b[1]);
                    }
                };
                for p in plan(e).iter().filter(|p| p.side == side) {
                    // (the gateways and the tumbled lengths, where they are: for cameras)
                    let pts = piece_line(n, e, p);
                    let (a, b) = (pts[0], pts[pts.len() - 1]);
                    let tumbled = p.what == What::Run(Edging::Wall) && !p.ends.0 && !p.ends.1 && hash((a[0] * 10.0) as i32, (a[1] * 10.0) as i32, 787) % 7 == 0;
                    if matches!(p.what, What::Gate(_)) || tumbled {
                        println!("    {} at ({:.1},{:.1}) to ({:.1},{:.1})", if tumbled { "tumbled" } else { "gateway" }, a[0], a[1], b[0], b[1]);
                    }
                    let w = match p.what {
                        What::Run(Edging::Wall) | What::Gate(Edging::Wall) => "wall",
                        _ => "hedge",
                    };
                    match run {
                        Some((s0, s1, k)) if k == w && p.s0 - s1 < 0.5 => run = Some((s0, p.s1, k)),
                        _ => {
                            flush(run);
                            run = Some((p.s0, p.s1, w));
                        }
                    }
                }
                flush(run);
            }
        }
        println!("planned in {:.1} ms; the slowest edge {:.2} ms ({}, {:.0} m)", t.elapsed().as_secs_f64() * 1e3, worst.0 * 1e3, n.name(worst.1), n.edges[worst.1 as usize].len);
        let mut tot = [0.0f32; 5];
        for (name, r) in &by {
            for k in 0..5 {
                tot[k] += r[k];
            }
            if r[0] > 300.0 || r[4] > 0.0 {
                println!("{name:28} {:6.0} m of road  wall {:6.0} m  hedge {:6.0} m  gates {:3.0}  pieces {:4.0}", r[0], r[1], r[2], r[3], r[4]);
            }
        }
        println!("{:28} {:6.0} m of road  wall {:6.0} m  hedge {:6.0} m  gates {:3.0}  pieces {:4.0}", "all", tot[0], tot[1], tot[2], tot[3], tot[4]);
    }
}
