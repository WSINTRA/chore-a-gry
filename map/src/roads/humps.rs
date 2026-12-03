//! Speed humps, as the council estates had them put in in the nineties: a street named on a
//! `humps "<street>" [cushions]` line of `network.txt` has them along it, about every seventy
//! metres, clear of its junctions. A round-top hump is `LEN` long and `HIGH` high from kerb to
//! kerb (a gutter's width short of each); with `cushions` there is a pair of speed cushions
//! instead, one in each lane, narrow enough for a bus's wheels to straddle.
//!
//! This file says where they are and how high the road stands over its own level at a point
//! of one (`rise`). The road builders draw them from it (`town/graph/humps.rs`), what stands on
//! the road stands on them through the roads' own surface (`town::road_top`, `wheel_top`: for
//! a wheel a hump is a kerb under the tyre, `footing::Footing::kerb`, so a vehicle is lifted
//! and tipped by the ones its wheels are on), and the traffic slows for them (`ahead`).
use super::{ground, net, Class, Net};
use std::sync::OnceLock;

/// A round-top hump: its length along the road and its height, metres.
pub const LEN: f32 = 3.7;
pub const HIGH: f32 = 0.09;
/// A speed cushion: its length, its width, its height, and the length of each end's ramp and
/// the width of each side's.
pub const CUSHION_LEN: f32 = 3.0;
pub const CUSHION_WIDE: f32 = 1.7;
pub const CUSHION_HIGH: f32 = 0.075;
pub const CUSHION_RAMP: f32 = 0.7;
pub const CUSHION_SIDE: f32 = 0.3;
/// A round-top hump stops this far short of each kerb (the gutter runs past it), and falls to
/// the road over this much at each side.
pub const GUTTER: f32 = 0.2;
pub const TAPER: f32 = 0.3;
/// What the traffic takes them at, m/s (15 mph), and how far before one it has slowed.
pub const SPEED: f32 = 6.7;
pub const SLOW_BEFORE: f32 = 24.0;
/// About how far apart along a street, and how far from each of its junctions.
const APART: f32 = 70.0;
const FROM_JUNCTION: f32 = 18.0;

/// One hump (or pair of cushions) across a road.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hump {
    /// Metres along its edge to its middle.
    pub s: f32,
    pub cushions: bool,
}

impl Hump {
    /// Its length along the road.
    pub fn len(&self) -> f32 {
        if self.cushions { CUSHION_LEN } else { LEN }
    }
}

/// The humps of one edge of the network, in order along it: none unless its street is named
/// on a `humps` line, is a residential street between kerbs (an estate road or a terrace: not
/// one still unadopted) and is long enough to have one clear of both ends; none on a bridge.
fn of_edge(n: &Net, gr: &ground::Ground, e: u32) -> Vec<Hump> {
    let ed = &n.edges[e as usize];
    let Some(&(_, cushions)) = n.layout.humps.iter().find(|h| h.0 == n.name(e)) else { return vec![] };
    if ed.name == 0 || !matches!(ed.class, Class::Estate | Class::Terrace) || ed.unadopted {
        return vec![];
    }
    let (lo, hi) = (ed.ta + FROM_JUNCTION, ed.len - ed.tb - FROM_JUNCTION);
    if hi < lo {
        return vec![];
    }
    let count = ((hi - lo) / APART).floor() as usize + 1;
    // (laid where the road runs straight under it, so that it is one shape whichever way it
    // is measured: moved along a little off a bend, left out if there is no straight near)
    let straight = |s: f32| {
        let (a, b) = (ed.at(s - LEN * 0.5 - 0.5).1, ed.at(s + LEN * 0.5 + 0.5).1);
        a[0] * b[0] + a[1] * b[1] > 0.99995
    };
    (0..count)
        .filter_map(|k| {
            let s = lo + (hi - lo) * (k as f32 + 0.5) / count as f32;
            [0.0f32, -5.0, 5.0, -10.0, 10.0, -15.0, 15.0].iter().map(|d| s + d).find(|s| *s >= lo && *s <= hi && straight(*s))
        })
        .map(|s| Hump { s, cushions })
        .filter(|h| !gr.on_span(e, h.s) && !gr.over_beck(e, h.s))
        .collect()
}

fn all() -> &'static Vec<Vec<Hump>> {
    static ALL: OnceLock<Vec<Vec<Hump>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let (n, gr) = (net(), ground::ground());
        (0..n.edges.len() as u32).map(|e| of_edge(n, gr, e)).collect()
    })
}

/// The humps of edge `e`, in order along it.
pub fn on(e: u32) -> &'static [Hump] {
    all().get(e as usize).map_or(&[], |v| v.as_slice())
}

/// How high one hump of a road of class `c` stands over the road `ds` metres along from its
/// middle and `off` metres left of the centre line.
pub fn shape(h: &Hump, c: Class, ds: f32, off: f32) -> f32 {
    let ds = ds.abs();
    if h.cushions {
        let across = (off.abs() - c.lane()).abs();
        let (a, b) = ((CUSHION_LEN * 0.5 - ds) / CUSHION_RAMP, (CUSHION_WIDE * 0.5 - across) / CUSHION_SIDE);
        CUSHION_HIGH * a.clamp(0.0, 1.0) * b.clamp(0.0, 1.0)
    } else {
        let t = 2.0 * ds / LEN;
        if t >= 1.0 {
            return 0.0;
        }
        HIGH * (1.0 - t * t) * ((c.half() - GUTTER - off.abs()) / TAPER).clamp(0.0, 1.0)
    }
}

/// How high the road of edge `e` stands over its own level `s` metres along it and `off`
/// metres left of its centre line: nothing but on a hump.
pub fn rise(e: u32, s: f32, off: f32) -> f32 {
    let hs = on(e);
    if hs.is_empty() {
        return 0.0;
    }
    let c = net().edges[e as usize].class;
    hs.iter().filter(|h| (h.s - s).abs() < h.len() * 0.5).map(|h| shape(h, c, s - h.s, off)).fold(0.0, f32::max)
}

/// For something `s` metres along edge `e` going towards its `b` end (`fwd`) or its `a` end:
/// how far ahead the middle of the next hump is, if there is one within `SLOW_BEFORE` (or it is
/// on one now).
pub fn ahead(e: u32, s: f32, fwd: bool) -> Option<f32> {
    on(e).iter().map(|h| if fwd { h.s - s } else { s - h.s }).filter(|d| *d > -h_half() && *d < SLOW_BEFORE).min_by(|a, b| a.total_cmp(b))
}

fn h_half() -> f32 {
    LEN * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The streets named on `humps` lines are streets of the map and each has humps; they stand
    /// clear of the junctions, apart from one another, and nowhere else; a handful of streets,
    /// not the town.
    #[test]
    fn humps_are_on_the_streets_named_and_clear_of_their_junctions() {
        let n = net();
        assert!(!n.layout.humps.is_empty(), "no humps lines");
        let mut total = 0;
        for (name, cushions) in &n.layout.humps {
            let es: Vec<u32> = (0..n.edges.len() as u32).filter(|e| n.name(*e) == name).collect();
            assert!(!es.is_empty(), "humps \"{name}\": no such street");
            let count: usize = es.iter().map(|e| on(*e).len()).sum();
            assert!(count >= 1, "humps \"{name}\": {count} on it");
            assert!(es.iter().all(|e| on(*e).iter().all(|h| h.cushions == *cushions)));
            total += count;
        }
        assert!((6..=60).contains(&total), "{total} humps in all");
        for e in 0..n.edges.len() as u32 {
            let ed = &n.edges[e as usize];
            let hs = on(e);
            if !n.layout.humps.iter().any(|h| h.0 == n.name(e)) {
                assert!(hs.is_empty());
                continue;
            }
            for (k, h) in hs.iter().enumerate() {
                assert!(h.s - ed.ta >= FROM_JUNCTION - 0.01 && ed.len - ed.tb - h.s >= FROM_JUNCTION - 0.01, "{}: a hump {:.0} m along, by a junction", n.name(e), h.s);
                assert!(k == 0 || h.s - hs[k - 1].s > 30.0, "{}: two humps {:.0} m apart", n.name(e), h.s - hs[k - 1].s);
            }
        }
    }

    /// The humps there are and the residential streets there are to choose from: `cargo test -p chore_map --release
    /// residential_streets -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn residential_streets() {
        let n = net();
        let mut by: std::collections::BTreeMap<String, (f32, usize, f32, [f32; 2], Class)> = Default::default();
        for (e, ed) in n.edges.iter().enumerate() {
            if ed.name == 0 || !matches!(ed.class, Class::Estate | Class::Terrace) || ed.unadopted {
                continue;
            }
            let v = by.entry(n.name(e as u32).to_string()).or_insert((0.0, 0, 0.0, ed.pts[0], ed.class));
            v.0 += ed.len;
            v.1 += 1;
            v.2 = v.2.max(ed.len - ed.ta - ed.tb);
        }
        for e in 0..n.edges.len() as u32 {
            for h in on(e) {
                let (p, d) = n.edges[e as usize].at(h.s);
                println!("hump on {} (edge {e}) at {:.1}, {:.1}, the road running {:.2}, {:.2}{}", n.name(e), p[0], p[1], d[0], d[1], if h.cushions { ", cushions" } else { "" });
            }
        }
        for (name, (len, edges, longest, at, c)) in by.iter().filter(|b| b.1 .2 > 90.0) {
            println!("{name:28} {c:?} {len:5.0} m in {edges} edges, the longest clear run {longest:4.0} m, from {:.0}, {:.0}", at[0], at[1]);
        }
    }

    /// A round-top hump is its height in the middle, nothing at its ends and beyond, nothing in
    /// the gutters, the same either side of its middle, and never steeper than one in nine;
    /// cushions are flat-topped in each lane with the road between them and outside them.
    #[test]
    fn a_hump_is_round_and_a_cushion_flat_topped() {
        let h = Hump { s: 50.0, cushions: false };
        let c = Class::Estate;
        assert!((shape(&h, c, 0.0, 0.0) - HIGH).abs() < 1e-6);
        assert_eq!(shape(&h, c, LEN * 0.5, 0.0), 0.0);
        assert_eq!(shape(&h, c, 3.0, 0.0), 0.0);
        assert_eq!(shape(&h, c, 0.0, c.half() - GUTTER * 0.5), 0.0);
        assert!((shape(&h, c, 0.7, 1.0) - shape(&h, c, -0.7, -1.0)).abs() < 1e-6);
        let mut k = 0;
        while k < 185 {
            let (a, b) = (shape(&h, c, k as f32 * 0.01, 0.0), shape(&h, c, (k + 1) as f32 * 0.01, 0.0));
            assert!(a >= b && (a - b) / 0.01 < 0.111, "at {k} cm: {a} to {b}");
            k += 1;
        }
        let q = Hump { s: 50.0, cushions: true };
        assert!((shape(&q, c, 0.0, c.lane()) - CUSHION_HIGH).abs() < 1e-6);
        assert!((shape(&q, c, 0.5, -c.lane() + 0.4) - CUSHION_HIGH).abs() < 1e-6);
        assert_eq!(shape(&q, c, 0.0, 0.0), 0.0);
        assert_eq!(shape(&q, c, 0.0, c.half() - 0.3), 0.0);
        assert_eq!(shape(&q, c, CUSHION_LEN * 0.5, c.lane()), 0.0);
    }

    /// The traffic is told of a hump from `SLOW_BEFORE` before it until it is over its middle
    /// and off it, going either way, and not otherwise.
    #[test]
    fn the_traffic_is_told_of_the_hump_ahead() {
        let n = net();
        let e = (0..n.edges.len() as u32).find(|e| !on(*e).is_empty()).expect("a humped street");
        let h = on(e)[0];
        assert!((ahead(e, h.s - 10.0, true).unwrap() - 10.0).abs() < 1e-3);
        assert!((ahead(e, h.s + 10.0, false).unwrap() - 10.0).abs() < 1e-3);
        assert!(ahead(e, h.s + 1.0, true).is_some());
        assert!(ahead(e, h.s - SLOW_BEFORE - 1.0, true).is_none_or(|d| d < SLOW_BEFORE));
        assert!(ahead(e, h.s + LEN, true).is_none_or(|d| d > 0.0));
        assert!(rise(e, h.s, 0.0) > 0.0 || h.cushions);
    }
}
