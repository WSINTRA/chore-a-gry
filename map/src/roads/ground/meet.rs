//! Roads that lie over each other are laid at one height. Each road's long profile is its own
//! (the land along it, smoothed, pinned at its junctions), and where two leave a junction at a
//! narrow angle, or one runs along beside another, their carriageways and pavements overlap for
//! a long way past the junction while their profiles part: the one was drawn through the other
//! with a step of as much as a metre and a half between them (the bypass's slip roads, the
//! track along South Road, a terrace street forking off a street on a bank). And a lesser road
//! that left a junction steeply had fallen or climbed by the time its own strip began, a kerb's
//! width from the edge of the road it left, so the corner between them was a wall.
//!
//! So the lesser road gives way: wherever its way lies over a more important road's (that
//! road's strips, or its line through the junction the two meet at) it takes that road's
//! height there, as a side road leaves a main road from a landing at the main road's level;
//! beyond, it comes back to its own line at a gradient that can be driven.
use super::*;

/// The steepest a road is made, over its own line's gradient, to come back to that line from
/// another road's height.
const EASE_GRADE: f32 = 0.06;
/// The shortest stretch it comes back over, metres.
const EASE_MIN: f32 = 16.0;
/// How far past where two roads' ways part the lesser is still held to the other's height.
const MARGIN: f32 = 0.6;

/// How far from its centre line a road lays anything a wheel or a foot is held up by
/// (`town::graph::band_top`): its carriageway, and the verges and pavements it draws.
fn laid_half(c: Class) -> f32 {
    match c {
        Class::Alley | Class::Track | Class::Path => c.half(),
        Class::Dual => c.half() + c.verge(),
        _ => c.corridor(),
    }
}

/// Which of two roads keeps its line where they lie over each other: the more important
/// (`Class::rank`), a drawn road before a generated one, and otherwise the first.
fn order(net: &Net, e: u32) -> (u8, bool, u32) {
    let ed = &net.edges[e as usize];
    (ed.class.rank(), ed.gen, e)
}

/// Is a stretch of an edge on or by the span of a bridge or a viaduct, where it is over what
/// it crosses and not on it?
fn bridged(decks: &[Deck], e: u32, s: f32) -> bool {
    decks.iter().any(|d| d.e == e && (s - d.s).abs() < d.half + if d.viaduct { 0.0 } else { 10.0 })
}

/// The rank of the most important road at a junction.
fn best_rank(net: &Net, ni: u32) -> u8 {
    net.nodes[ni as usize].out.iter().map(|o| net.edges[o.0 as usize].class.rank()).min().unwrap_or(0)
}

/// The height of the middle of a junction's surface as it is drawn (`Ground::node_mid`): a
/// plain junction's is the mean of the heights of its most important roads where their strips
/// begin (the nearer end counting for more), so that the road that runs through keeps its own
/// line across the junction and the
/// lesser roads leave from it (the mean of them all put a hump or a dip in the through road
/// wherever a side road left it steeply). Any other's is the junction's own height, and so is
/// that of one a road is not cut back from (one the others leave nearly straight on from, as
/// the bypass where a slip road leaves it: it runs to the middle at the junction's height, and
/// with the middle anywhere else its strip ended a step under the junction's surface).
pub(super) fn mid_y(net: &Net, ys: &[Vec<f32>], node_y: &[f32], ni: u32) -> f32 {
    let n = &net.nodes[ni as usize];
    let uncut = n.out.iter().any(|&(e, at_b)| {
        let ed = &net.edges[e as usize];
        (if at_b { ed.tb } else { ed.ta }) <= 0.0
    });
    if n.r > 0.0 || n.out.len() < 2 || uncut {
        return node_y[ni as usize];
    }
    // (a corner where two roads meet end to end: both)
    let best = if n.out.len() == 2 { u8::MAX } else { best_rank(net, ni) };
    // (each end counting by how near the middle it is: so two roads that run through, cut
    // back by different lengths, are in one straight line across the junction)
    let (mut sum, mut weight) = (0.0f32, 0.0f32);
    for &(e, at_b) in &n.out {
        let ed = &net.edges[e as usize];
        if (best == u8::MAX || ed.class.rank() == best) && ed.ta < ed.len - ed.tb {
            let t = if at_b { ed.tb } else { ed.ta };
            sum += along_y(ed, &ys[e as usize], if at_b { ed.len - t } else { t }) / t;
            weight += 1.0 / t;
        }
    }
    if weight > 0.0 { sum / weight } else { node_y[ni as usize] }
}

/// A road's height `s` metres along it as it will be laid (`Ground::profile`): inside a plain
/// junction straight from the junction's middle to where the road's strip begins.
fn laid_y(net: &Net, ys: &[Vec<f32>], node_y: &[f32], f: u32, s: f32) -> f32 {
    let fd = &net.edges[f as usize];
    let v = &ys[f as usize];
    let (ta, tb) = ends(net, fd);
    let (ia, ib) = (fd.ta.max(0.0), fd.len - fd.tb.max(0.0));
    if ta == 0.0 && s < ia && ia < ib {
        let (y0, y1) = (mid_y(net, ys, node_y, fd.a), along_y(fd, v, ia));
        return y0 + (y1 - y0) * s / ia;
    }
    if tb == fd.len && s > ib && ia < ib {
        let (y0, y1) = (mid_y(net, ys, node_y, fd.b), along_y(fd, v, ib));
        return y0 + (y1 - y0) * (fd.len - s) / (fd.len - ib);
    }
    along_y(fd, v, s)
}

/// Settles the profiles `ys` (one height for each point of each edge) so that wherever a
/// road's way lies over a more important road's the two are at one height. The roads are taken
/// most important first, so that each gives way to roads already settled. Footpaths are left
/// as they are (their surfaces are their own, stepped where they climb).
pub(super) fn settle(net: &Net, ys: &mut [Vec<f32>], node_y: &[f32], decks: &[Deck]) {
    let mut by_order: Vec<u32> = (0..net.edges.len() as u32).filter(|&e| net.edges[e as usize].class != Class::Path).collect();
    by_order.sort_by_key(|&e| order(net, e));
    // (twice: a junction's middle is the mean of its most important roads' ends, and where one
    // of those gives way to another the middle it gave way to has moved a little)
    for &e in by_order.iter().chain(&by_order) {
        let ed = &net.edges[e as usize];
        let n = ed.pts.len();
        let (ta, tb) = ends(net, ed);
        let mine = order(net, e);
        let (half, laid) = (ed.class.half(), laid_half(ed.class));
        // how far from its own line each point is held: at its ends (pinned to the junctions)
        // not at all, over another road's way all the way to that road's height
        let mut held: Vec<Option<f32>> = vec![None; n];
        for k in 0..n {
            let s = ed.cum[k];
            if k == 0 || k == n - 1 || s <= ta || s >= tb {
                held[k] = Some(0.0);
                continue;
            }
            if bridged(decks, e, s) {
                continue;
            }
            let p = ed.pts[k];
            let l = left(unit(sub(ed.pts[k + 1], ed.pts[k - 1])));
            // across this road here: its middle, its kerbs, the backs of what it lays
            let across = [0.0, -half, half, -laid, laid].map(|o| add(p, mul(l, o)));
            // each more important road near: how far each of those points is from its line,
            // and the nearest point of its line to this road's middle
            // (and whether that is one of its ends, with this road's middle out past it)
            let mut near: Vec<(u32, [f32; 5], f32, bool)> = vec![];
            net.segs_near(p[0], p[1], 36.0, |f, kf| {
                let fd = &net.edges[f as usize];
                if f == e || fd.class == Class::Path || order(net, f) >= mine {
                    return;
                }
                let kf = kf as usize;
                let ds = across.map(|q| seg_dist(q, fd.pts[kf], fd.pts[kf + 1]));
                let t = ds[0].1;
                let sf = fd.cum[kf] + (fd.cum[kf + 1] - fd.cum[kf]) * t.clamp(0.0, 1.0);
                let past = (kf == 0 && t <= 0.0) || (kf + 2 == fd.pts.len() && t >= 1.0);
                match near.iter_mut().find(|o| o.0 == f) {
                    Some(o) => {
                        if ds[0].0 < o.1[0] {
                            (o.2, o.3) = (sf, past);
                        }
                        for i in 0..5 {
                            o.1[i] = o.1[i].min(ds[i].0);
                        }
                    }
                    None => near.push((f, ds.map(|d| d.0), sf, past)),
                }
            });
            // those whose way this road's lies over here (its carriageway over what they lay,
            // or what it lays over their carriageway); of several, one it runs alongside
            // before one it is only out past the end of, and then the most important decides
            let over = near
                .iter()
                .filter(|&&(f, d, sf, past)| {
                    let fd = &net.edges[f as usize];
                    if d[0].min(d[1]).min(d[2]) >= laid_half(fd.class) + MARGIN && d[0].min(d[3]).min(d[4]) >= fd.class.half() + MARGIN {
                        return false;
                    }
                    if bridged(decks, f, sf) {
                        return false;
                    }
                    if !past && sf >= fd.ta && sf <= fd.len - fd.tb {
                        return true;
                    }
                    // short of its strip, in the junction (or out past its end there): the one
                    // the two meet at, where this is a lesser road, or leaves it alongside the
                    // other (within 60 degrees of it, so that the two lie over each other there)
                    let ni = if sf < fd.len * 0.5 { fd.a } else { fd.b };
                    net.nodes[ni as usize].r <= 0.0
                        && (ed.a == ni || ed.b == ni)
                        && (ed.class.rank() > best_rank(net, ni) || dot(build::leaving(ed, ed.b == ni), build::leaving(fd, fd.b == ni)) > 0.5)
                })
                .min_by_key(|o| (o.3, order(net, o.0)));
            if let Some(&(f, _, sf, _)) = over {
                held[k] = Some(laid_y(net, ys, node_y, f, sf) - ys[e as usize][k]);
            }
        }
        // between the points that are held, back to its own line from each: over as far as
        // the gradient wants, or as much of the way to the next held point as is its share
        let hard: Vec<usize> = (0..n).filter(|&k| held[k].is_some()).collect();
        let v = &mut ys[e as usize];
        for w in hard.windows(2) {
            let (i, j) = (w[0], w[1]);
            let (ci, cj) = (held[i].unwrap(), held[j].unwrap());
            if ci == 0.0 && cj == 0.0 {
                continue;
            }
            let (si, sj) = (ed.cum[i], ed.cum[j]);
            let want = |c: f32| (c.abs() * 1.5 / EASE_GRADE).max(EASE_MIN);
            let (mut li, mut lj) = (want(ci), want(cj));
            let gap = sj - si;
            if li + lj > gap {
                (li, lj) = (li * gap / (li + lj), lj * gap / (li + lj));
            }
            for k in i + 1..j {
                let s = ed.cum[k];
                v[k] += ci * (1.0 - smooth01((s - si) / li.max(1e-3))) + cj * (1.0 - smooth01((sj - s) / lj.max(1e-3)));
            }
        }
        for &k in &hard {
            v[k] += held[k].unwrap();
        }
        // Where a lesser road leaves the same junction at a narrow angle, its end lies
        // alongside this road beyond where this road's own strip begins, and the junction's
        // surface is drawn straight from its middle to each road's end: so this road runs
        // straight on from the junction's middle to as far as that road's end reaches along
        // it, and the two, drawn over each other there, are in one plane. (The bypass climbed
        // to its own end at one gradient and went on at another; the slip road beside it,
        // straight to an end further out, lay 0.18 m under it at the bypass's end.)
        for at_b in [false, true] {
            let ni = if at_b { ed.b } else { ed.a };
            let nd = &net.nodes[ni as usize];
            let (own, other) = if at_b { (ed.tb, ed.ta) } else { (ed.ta, ed.tb) };
            if nd.r > 0.0 || own <= 0.0 || nd.out.len() < 3 {
                continue;
            }
            let dir = build::leaving(ed, at_b);
            let reach = nd
                .out
                .iter()
                .filter(|o| o.0 != e && order(net, o.0) > mine)
                .map(|&(o, ob)| {
                    let od = &net.edges[o as usize];
                    let c = dot(dir, build::leaving(od, ob));
                    if c > 0.5 { (if ob { od.tb } else { od.ta }) * c } else { 0.0 }
                })
                .fold(0.0, f32::max);
            let to = (reach + 4.0).min(ed.len - other - 1.0);
            if reach <= own + 0.5 || to <= own {
                continue;
            }
            let from_end = |k: usize| if at_b { ed.len - ed.cum[k] } else { ed.cum[k] };
            for _ in 0..3 {
                let mid = mid_y(net, ys, node_y, ni);
                let y = along_y(ed, &ys[e as usize], if at_b { ed.len - to } else { to });
                for k in 1..n - 1 {
                    if from_end(k) < to && held[k].is_none_or(|c| c == 0.0) {
                        ys[e as usize][k] = mid + (y - mid) * from_end(k) / to;
                    }
                }
            }
        }
    }
}
