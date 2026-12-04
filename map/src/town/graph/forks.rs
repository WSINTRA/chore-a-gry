//! Where two roads leave a junction close together out in the country: a lane that forks off a
//! road at a shallow angle (Leazes Gate off Moor Road at Langrigg Fields, 8 degrees), whose
//! carriageways lie over each other for tens of metres past the junction. Nothing here moves a
//! road, a junction or what anything stands on: it says where each road's verge wear, edge
//! lines and give-way lines would lie on the other's carriageway (`clear_pieces`), and which
//! junctions are such forks (`fork`), whose ground is tarmac only under what they lay.
use super::*;
use super::edges::Sec;

/// How far a point stands outside the carriageway of every road but `e` that `keep` passes,
/// within reach (negative: how far in), measured square to each road's centre line, past its
/// junctions' trims too. Footpaths are no carriageway. 14 m and more is 14.
pub(super) fn margin(n: &Net, e: u32, p: P, keep: &dyn Fn(&roads::Edge) -> bool) -> f32 {
    let mut m = 14.0f32;
    n.segs_near(p[0], p[1], 14.0, |o, k| {
        let ed = &n.edges[o as usize];
        if o == e || ed.class == Class::Path || !keep(ed) {
            return;
        }
        let d = seg_dist(p, ed.pts[k as usize], ed.pts[k as usize + 1]).0;
        m = m.min(d - ed.class.half());
    });
    m
}

/// A cross-section `t` (0..1) of the way from `a` to `b`.
pub(super) fn sec_between(a: &Sec, b: &Sec, t: f32) -> Sec {
    if t <= 0.0 {
        return *a;
    } else if t >= 1.0 {
        return *b;
    }
    Sec { p: lerp(a.p, b.p, t), l: unit(lerp(a.l, b.l, t)), y: a.y + (b.y - a.y) * t, s: a.s + (b.s - a.s) * t }
}

/// The pieces, as (from, to) of the way from `a` to `b` (0..1), of the line `off` left of road
/// `e`'s centre line between two of its cross-sections that lie on the carriageway of another
/// road `keep` passes (`on` true) or off every such (`on` false), in order; the ends found to a
/// couple of centimetres. One piece, the whole way, where nothing else comes near.
pub(super) fn pieces(n: &Net, e: u32, a: &Sec, b: &Sec, off: f32, keep: &dyn Fn(&roads::Edge) -> bool) -> Vec<(f32, f32, bool)> {
    let at = |t: f32| {
        let s = sec_between(a, b, t);
        add(s.p, mul(s.l, off))
    };
    let half = dist(at(0.0), at(1.0)) * 0.5;
    if margin(n, e, at(0.5), keep) > half + 0.5 {
        return vec![(0.0, 1.0, false)];
    }
    const K: usize = 8;
    let on = |t: f32| margin(n, e, at(t), keep) < 0.0;
    let ins: Vec<bool> = (0..=K).map(|i| on(i as f32 / K as f32)).collect();
    let mut out = vec![];
    let mut from = 0.0;
    for i in 0..K {
        if ins[i] != ins[i + 1] {
            let (mut lo, mut hi) = (i as f32 / K as f32, (i + 1) as f32 / K as f32);
            for _ in 0..7 {
                let m = (lo + hi) * 0.5;
                if on(m) == ins[i] { lo = m } else { hi = m }
            }
            let t = (lo + hi) * 0.5;
            out.push((from, t, ins[i]));
            from = t;
        }
    }
    out.push((from, 1.0, ins[K]));
    out
}

/// Is junction `ni` a fork in the country: out of the town, of three roads or more with no dual
/// carriageway, two of which (one of them a lane or a track) leave it within 35 degrees of each
/// other and lie over each other past the ends of their strips? (`fork_census` lists them.)
pub(super) fn fork(n: &Net, ni: u32) -> bool {
    static FORKS: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    FORKS.get_or_init(|| (0..n.nodes.len() as u32).map(|ni| !fork_pairs(n, ni).is_empty()).collect())[ni as usize]
}

/// The pairs of a junction's roads that make it a fork (`fork`): each (the road, which end, the
/// other road, the angle between them in degrees, the end of its strip, how far along it from
/// the junction it lies over the other's carriageway).
pub(super) fn fork_pairs(n: &Net, ni: u32) -> Vec<(u32, bool, u32, f32, f32, f32)> {
    let nd = &n.nodes[ni as usize];
    let mut out = vec![];
    if nd.out.len() < 3 || !matches!(nd.kind, NodeKind::Plain | NodeKind::Mini | NodeKind::Signals) || in_town(n, [nd.x, nd.z]) || nd.out.iter().any(|o| n.edges[o.0 as usize].class == Class::Dual) {
        return out;
    }
    let leaves = |e: u32, at_b: bool| {
        let ed = &n.edges[e as usize];
        let d = ed.at(if at_b { ed.len - ed.tb } else { ed.ta }).1;
        if at_b { mul(d, -1.0) } else { d }
    };
    let line_dist = |ed: &roads::Edge, p: P| (0..ed.pts.len() - 1).map(|k| seg_dist(p, ed.pts[k], ed.pts[k + 1]).0).fold(f32::MAX, f32::min);
    for &(ei, bi) in &nd.out {
        for &(ej, bj) in &nd.out {
            let (ca, cb) = (n.edges[ei as usize].class, n.edges[ej as usize].class);
            if ei == ej || ca == Class::Path || cb == Class::Path || !(matches!(ca, Class::Lane | Class::Track) || matches!(cb, Class::Lane | Class::Track)) {
                continue;
            }
            let ang = dot(leaves(ei, bi), leaves(ej, bj)).clamp(-1.0, 1.0).acos().to_degrees();
            if ang > 35.0 {
                continue;
            }
            let ed = &n.edges[ei as usize];
            let t = if bi { ed.tb } else { ed.ta };
            let mut last = None;
            let mut s = t;
            while s < ed.len * 0.9 {
                let p = ed.at(if bi { ed.len - s } else { s }).0;
                if line_dist(&n.edges[ej as usize], p) < ca.half() + cb.half() {
                    last = Some(s);
                } else if s > t + 5.0 {
                    break;
                }
                s += 0.5;
            }
            if let Some(l) = last {
                out.push((ei, bi, ej, ang, t, l));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{cell_of, road_x, road_z};
    use crate::math::V3;
    use crate::roads::cross;
    use crate::tex::T_TARMAC;
    use std::collections::HashMap;

    /// Where an arm of a junction ends (its strip begins) and which way it leaves.
    fn arm_end(n: &Net, e: u32, at_b: bool) -> (P, P) {
        let ed = &n.edges[e as usize];
        let (p, d) = ed.at(if at_b { ed.len - ed.tb } else { ed.ta });
        (p, if at_b { mul(d, -1.0) } else { d })
    }

    /// How far a point is from an edge's centre line.
    fn line_dist(ed: &roads::Edge, p: P) -> f32 {
        (0..ed.pts.len() - 1).map(|k| seg_dist(p, ed.pts[k], ed.pts[k + 1]).0).fold(f32::MAX, f32::min)
    }

    /// One tile's ground (each triangle, and whether it is tarmac) and what the roads lay over it.
    struct Tile {
        ground: Vec<([V3; 3], bool)>,
        laid: Vec<[V3; 3]>,
    }

    fn tile(cache: &mut HashMap<(i32, i32), Tile>, ci: i32, cj: i32) -> &Tile {
        cache.entry((ci, cj)).or_insert_with(|| {
            let (n, gr) = (roads::net(), ground::ground());
            let (tx, tz) = (road_x(ci), road_z(cj));
            let mut g = crate::town::new_gen(ci, cj, crate::world::cell_kind(ci, cj));
            for e in n.edges_in(tx - 14.0, tz - 14.0, tx + CELL + 14.0, tz + CELL + 14.0) {
                edges::edge_surface(&mut g, n, gr, e, tx, tz);
                roadside::wear(&mut g, n, gr, e, tx, tz);
            }
            for ni in n.nodes_in(tx, tz, tx + CELL, tz + CELL) {
                if inside(tx, tz, [n.nodes[ni as usize].x, n.nodes[ni as usize].z]) {
                    nodes::node_surface(&mut g, n, gr, ni);
                }
            }
            let mut ground = crate::town::new_gen(ci, cj, crate::world::cell_kind(ci, cj));
            terrain::ground_squares(&mut ground.p, ci, cj);
            let l = g.lift;
            let tris = |geo: &crate::meshgen::Geo, lift: f32| -> Vec<[V3; 3]> { geo.t.iter().map(|t| t.0.map(|i| geo.v[i as usize].position).map(|v| V3::new(v.x, v.y + lift, v.z))).collect() };
            let mut out = Tile { ground: vec![], laid: vec![] };
            for (t, geo) in &ground.p.tex {
                out.ground.extend(tris(geo, 0.0).into_iter().map(|q| (q, *t == T_TARMAC)));
            }
            for (_, geo) in &g.p.tex {
                out.laid.extend(tris(geo, l));
            }
            out
        })
    }

    /// How much of the ground within `r` of `c` is left bare as tarmac, nothing laid over it
    /// (square metres, at 4 px to the metre).
    fn bare_tarmac(cache: &mut HashMap<(i32, i32), Tile>, c: P, r: f32) -> f32 {
        const S: f32 = 4.0;
        let w = (2.0 * r * S) as usize;
        let mut top = vec![(f32::MIN, false); w * w];
        let (lo, hi) = (cell_of(c[0] - r - 20.0, c[1] - r - 20.0), cell_of(c[0] + r + 20.0, c[1] + r + 20.0));
        let draw = |top: &mut Vec<(f32, bool)>, q: &[V3; 3], tar: bool| {
            let f = q.map(|v| [(v.x - (c[0] - r)) * S, (v.z - (c[1] - r)) * S]);
            let den = cross(sub(f[1], f[0]), sub(f[2], f[0]));
            if den.abs() < 1e-4 {
                return;
            }
            let x0 = f.iter().map(|p| p[0]).fold(f32::MAX, f32::min).floor().max(0.0) as usize;
            let x1 = (f.iter().map(|p| p[0]).fold(f32::MIN, f32::max).ceil().max(0.0) as usize).min(w);
            let y0 = f.iter().map(|p| p[1]).fold(f32::MAX, f32::min).floor().max(0.0) as usize;
            let y1 = (f.iter().map(|p| p[1]).fold(f32::MIN, f32::max).ceil().max(0.0) as usize).min(w);
            for y in y0..y1 {
                for x in x0..x1 {
                    let p = [x as f32 + 0.5, y as f32 + 0.5];
                    let (b1, b2) = (cross(sub(p, f[0]), sub(f[2], f[0])) / den, cross(sub(f[1], f[0]), sub(p, f[0])) / den);
                    let b0 = 1.0 - b1 - b2;
                    if b0 < -1e-4 || b1 < -1e-4 || b2 < -1e-4 {
                        continue;
                    }
                    let h = q[0].y * b0 + q[1].y * b1 + q[2].y * b2;
                    let k = y * w + x;
                    if h > top[k].0 {
                        top[k] = (h, tar);
                    }
                }
            }
        };
        for cj in lo.1..=hi.1 {
            for ci in lo.0..=hi.0 {
                let t = tile(cache, ci, cj);
                for (q, tar) in &t.ground {
                    draw(&mut top, q, *tar);
                }
                for q in &t.laid {
                    draw(&mut top, q, false);
                }
            }
        }
        top.iter().filter(|t| t.1).count() as f32 / (S * S)
    }

    /// Every junction of three roads or more where two arms leave within 35 degrees of each other
    /// and lie over each other past their ends (in town or out), or that is drawn round in
    /// another order than `Node::out` (`Net::round`), or out in the country leaves more than a
    /// square metre of tarmac ground bare round it, with how much.
    #[test]
    #[ignore]
    fn fork_census() {
        let n = roads::net();
        let mut cache = HashMap::new();
        let mut count = (0, 0, 0, 0);
        for (ni, nd) in n.nodes.iter().enumerate() {
            if nd.out.len() < 3 || !matches!(nd.kind, NodeKind::Plain | NodeKind::Mini | NodeKind::Signals) {
                continue;
            }
            let c = [nd.x, nd.z];
            let town = in_town(n, c);
            let reordered = n.round(ni as u32) != nd.out;
            let mut pairs = String::new();
            for &(ei, bi) in &nd.out {
                for &(ej, bj) in &nd.out {
                    let (ca, cb) = (n.edges[ei as usize].class, n.edges[ej as usize].class);
                    if ei == ej || ca == Class::Path || cb == Class::Path {
                        continue;
                    }
                    let ang = dot(arm_end(n, ei, bi).1, arm_end(n, ej, bj).1).clamp(-1.0, 1.0).acos().to_degrees();
                    if ang > 35.0 {
                        continue;
                    }
                    let ed = &n.edges[ei as usize];
                    let t = if bi { ed.tb } else { ed.ta };
                    let mut last = None;
                    let mut s = t;
                    while s < ed.len * 0.9 {
                        let p = ed.at(if bi { ed.len - s } else { s }).0;
                        if line_dist(&n.edges[ej as usize], p) < ca.half() + cb.half() {
                            last = Some(s);
                        } else if s > t + 5.0 {
                            break;
                        }
                        s += 0.5;
                    }
                    if let Some(l) = last {
                        write!(pairs, " [e{ei} {} {:?} over e{ej} {} {:?}: {ang:.0} deg, trim {t:.1}, over to {l:.1}]", n.name(ei), ca, n.name(ej), cb).unwrap();
                    }
                }
            }
            let bare = if town && pairs.is_empty() { 0.0 } else { bare_tarmac(&mut cache, c, 30.0) };
            count.0 += 1;
            if reordered || !pairs.is_empty() || bare > 1.0 {
                count.1 += !pairs.is_empty() as i32;
                count.2 += reordered as i32;
                count.3 += (bare > 1.0) as i32;
                println!("node {ni} ({:.0},{:.0}) {}{}{}: bare tarmac {bare:.1} m2{pairs}", nd.x, nd.z, if town { "town" } else { "country" }, if fork(n, ni as u32) { " FORK" } else { "" }, if reordered { " REORDERED" } else { "" });
            }
        }
        println!("{} junctions: {} with roads over each other, {} reordered, {} with bare tarmac", count.0, count.1, count.2, count.3);
    }

    /// No country fork (`fork`) leaves tarmac ground bare round it: what the junction and its
    /// roads lay covers all of it (the corners of Leazes Gate's off Moor Road were drawn from
    /// the one side of the road to the other, and 80 m2 of it showed as a dark band with a
    /// stepped edge beside the road).
    #[test]
    fn country_forks_leave_no_bare_tarmac() {
        let n = roads::net();
        let mut cache = HashMap::new();
        let forks: Vec<u32> = (0..n.nodes.len() as u32).filter(|&ni| fork(n, ni)).collect();
        let bad: Vec<String> = forks
            .iter()
            .filter_map(|&ni| {
                let nd = &n.nodes[ni as usize];
                let bare = bare_tarmac(&mut cache, [nd.x, nd.z], 30.0);
                (bare > 3.0).then(|| format!("node {ni} ({:.0}, {:.0}): {bare:.1} m2", nd.x, nd.z))
            })
            .collect();
        assert!(forks.len() >= 5, "{} forks", forks.len());
        assert!(bad.is_empty(), "tarmac ground left bare at {} of {} forks: {bad:#?}", bad.len(), forks.len());
    }
}
