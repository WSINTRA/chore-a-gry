//! Points on the network for whatever needs somewhere to be: the lane in front of a named
//! place, the kerb, pavement and front door of a house, a stretch of road by name, a place's own
//! frame (to turn a landmark builder's local coordinates into the world's). Jobs, boards, the
//! bus, the signs and the harness's `place` all ask here rather than doing sums on the map.
use super::layout::Place;
use super::*;

/// A point at the side of a road: an edge, metres along it from `a`, and which side (1 the left
/// of travel from `a` to `b`, -1 the right).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub(crate) e: u32,
    pub(crate) s: f32,
    pub(crate) side: f32,
}

impl Net {
    /// The point `off` metres out from the centre line at a spot, on its side.
    pub fn out(&self, sp: Spot, off: f32) -> P {
        let (p, d) = self.edges[sp.e as usize].at(sp.s);
        add(p, mul(left(d), sp.side * off))
    }

    /// The way traffic goes in the lane on the spot's side (it keeps left), as a unit vector.
    pub fn lane_dir(&self, sp: Spot) -> P {
        mul(self.edges[sp.e as usize].at(sp.s).1, sp.side)
    }

    /// The middle of the lane on the spot's side: where a vehicle pulls up.
    pub fn kerb(&self, sp: Spot) -> P {
        let c = self.edges[sp.e as usize].class;
        self.out(sp, c.lane().max(1.2).min(c.half() - 1.0).max(0.0))
    }

    /// On the pavement (or the verge, where there is no pavement) a step from the kerb: where
    /// things are left out for collecting.
    pub fn pave(&self, sp: Spot) -> P {
        let c = self.edges[sp.e as usize].class;
        let o = if c.pavement() > 0.0 { c.half() + c.verge() + c.pavement().min(2.0) * 0.45 } else { c.half() + c.verge().max(1.0) * 0.6 };
        self.out(sp, o)
    }

    /// At the back of the pavement: somebody's front gate, near enough.
    pub fn door(&self, sp: Spot) -> P {
        let c = self.edges[sp.e as usize].class;
        let o = if c.pavement() > 0.0 { c.corridor() - 0.5 } else { c.half() + c.verge().max(1.0) };
        self.out(sp, o)
    }

    /// The same spot moved `ds` metres along its edge, kept clear of the junctions at its ends.
    pub fn slide(&self, sp: Spot, ds: f32) -> Spot {
        let ed = &self.edges[sp.e as usize];
        let (lo, hi) = (ed.ta + 6.0, ed.len - ed.tb - 6.0);
        Spot { s: if hi > lo { (sp.s + ds).clamp(lo, hi) } else { (ed.ta + ed.len - ed.tb) * 0.5 }, ..sp }
    }

    /// The nearest point beside a road that traffic uses and a vehicle can pull up on (not a
    /// dual carriageway or a one-way slip), on the side facing the point.
    pub fn spot_near(&self, p: P, max: f32) -> Option<Spot> {
        let keep = |_: u32, e: &Edge| e.class.traffic() && e.class != Class::Dual && !e.oneway && e.len - e.ta - e.tb > 14.0;
        let mut r = 40.0f32;
        loop {
            if let Some(h) = self.nearest_where(p[0], p[1], r.min(max), keep) {
                return Some(self.slide(Spot { e: h.edge, s: h.s, side: if h.off >= 0.0 { 1.0 } else { -1.0 } }, 0.0));
            }
            if r >= max {
                return None;
            }
            r *= 2.5;
        }
    }

    /// The spot in front of a plot: on its frontage, its side of the road.
    pub fn plot_spot(&self, pl: &Plot) -> Spot {
        let ed = &self.edges[pl.edge as usize];
        let h = self.nearest_where(pl.x, pl.z, 30.0, |k, _| k == pl.edge);
        let s = h.map_or((ed.ta + ed.len - ed.tb) * 0.5, |h| h.s);
        let (p, d) = ed.at(s);
        let side = if dot(sub([pl.x, pl.z], p), left(d)) >= 0.0 { 1.0 } else { -1.0 };
        self.slide(Spot { e: pl.edge, s, side }, 0.0)
    }

    /// The front of a named place (the middle of its site's front, or its point) and the way its
    /// front looks.
    pub fn place_front(&self, k: usize) -> (P, P) {
        let pl = &self.layout.places[k];
        (add([pl.x, pl.z], mul(pl.face, pl.half)), pl.face)
    }

    /// Where a vehicle pulls up for a named place: the near lane of the road its front looks at.
    pub fn place_spot(&self, k: usize) -> Option<Spot> {
        let (f, _) = self.place_front(k);
        self.spot_near(f, 600.0)
    }

    /// The index of the first named place whose name contains `part` (any case).
    pub fn place_index(&self, part: &str) -> Option<usize> {
        let part = part.to_lowercase();
        self.layout.places.iter().position(|p| p.name.to_lowercase() == part).or_else(|| self.layout.places.iter().position(|p| p.name.to_lowercase().contains(&part)))
    }

    /// The edges of a named road, longest first.
    pub fn named_edges(&self, name: &str) -> Vec<u32> {
        let want = name.to_lowercase();
        let mut v: Vec<u32> = (0..self.edges.len() as u32).filter(|e| self.edges[*e as usize].name != 0 && self.name(*e).to_lowercase() == want).collect();
        if v.is_empty() {
            v = (0..self.edges.len() as u32).filter(|e| self.edges[*e as usize].name != 0 && self.name(*e).to_lowercase().contains(&want)).collect();
        }
        v.sort_by(|a, b| self.edges[*b as usize].len.total_cmp(&self.edges[*a as usize].len));
        v
    }

    /// Length of the drive from one point to another along the roads (the nearest junctions to
    /// each, the quickest way between, and the bits at each end); straight-line times 1.4 if
    /// the roads do not join.
    pub fn road_dist(&self, a: P, b: P) -> f32 {
        let (na, nb) = (self.nearest_junction(a[0], a[1]), self.nearest_junction(b[0], b[1]));
        let ends = dist(a, [self.nodes[na as usize].x, self.nodes[na as usize].z]) + dist(b, [self.nodes[nb as usize].x, self.nodes[nb as usize].z]);
        match self.route(na, nb) {
            Some(r) => ends + r.windows(2).filter_map(|w| self.edge_between(w[0], w[1])).map(|e| self.edges[e as usize].len).sum::<f32>(),
            None => dist(a, b) * 1.4,
        }
    }
}

/// A named place's frame, as the landmark builders use one: local x along its front (left to
/// right as you face it), local z into it, the front itself at z = -half. `local` turns a point
/// written that way into the world's.
pub fn local(pl: &Place, x: f32, z: f32) -> P {
    let f = pl.face;
    add(add([pl.x, pl.z], mul([-f[1], f[0]], x)), mul(f, -z))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Beside a road, from its middle outwards on the spot's side: the kerb (the lane a vehicle
    /// pulls up in), the pavement, the front gate; the lane's traffic going the way it keeps left;
    /// a spot slid along stays clear of the junctions; the spot near a point is on the side
    /// facing it.
    #[test]
    fn a_spot_beside_a_road_lies_kerb_pavement_door_outwards() {
        let n = net();
        let mut checked = 0;
        for (e, ed) in n.edges.iter().enumerate().filter(|(_, ed)| ed.class == Class::Street && ed.len - ed.ta - ed.tb > 30.0).step_by(5).take(40) {
            for side in [1.0, -1.0] {
                let sp = Spot { e: e as u32, s: ed.len * 0.5, side };
                let c = ed.at(sp.s).0;
                let (k, p, d) = (dist(n.kerb(sp), c), dist(n.pave(sp), c), dist(n.door(sp), c));
                assert!(0.0 < k && k < ed.class.half() && ed.class.half() < p && p < d, "edge {e}: kerb {k}, pavement {p}, door {d}");
                // on its side: left of the way from a to b for side 1
                let (_, dir) = ed.at(sp.s);
                assert!(cross(dir, sub(n.kerb(sp), c)) * side < 0.0, "edge {e}: the kerb on the other side");
                assert_eq!(n.lane_dir(sp), mul(dir, side));
                // slid off either end it stops short of the junctions
                for ds in [-1e4, 1e4] {
                    let s = n.slide(sp, ds).s;
                    assert!(s >= ed.ta + 6.0 - 1e-3 && s <= ed.len - ed.tb - 6.0 + 1e-3, "edge {e}: slid to {s}");
                }
                // a point out on this side finds a spot on this side
                let q = n.out(sp, 12.0);
                let near = n.spot_near(q, 100.0).unwrap();
                assert!(dist(n.out(near, 0.0), q) < 30.0 && dist(n.kerb(near), q) < dist(n.kerb(Spot { side: -near.side, ..near }), q), "edge {e}: the spot near the pavement is across the road");
                checked += 1;
            }
        }
        assert!(checked >= 30, "{checked}");
        assert!(n.spot_near([1e6, 1e6], 300.0).is_none());
    }

    /// Named places and roads: found by their whole name first (any case), then by part of it;
    /// a road's edges longest first; the drive between two points no shorter than the crow flies.
    #[test]
    fn places_and_roads_are_found_by_name() {
        let n = net();
        for (k, pl) in n.layout.places.iter().enumerate() {
            let i = n.place_index(&pl.name.to_uppercase()).unwrap();
            assert_eq!(n.layout.places[i].name.to_lowercase(), pl.name.to_lowercase(), "{} found as {}", pl.name, n.layout.places[i].name);
            let (front, face) = n.place_front(k);
            assert!((dist(front, [pl.x, pl.z]) - pl.half).abs() < 1e-3 && (len(face) - 1.0).abs() < 1e-3);
            // the frame: its front middle at local (0, -half), its right along the front
            let at = local(pl, 0.0, -pl.half);
            assert!(dist(at, front) < 1e-3, "{}: local front {:?} not {:?}", pl.name, at, front);
        }
        assert_eq!(n.place_index("No Such Place"), None);
        let hs = n.named_edges("high street");
        assert!(hs.len() >= 2 && hs.iter().all(|e| n.name(*e) == "High Street"));
        assert!(hs.windows(2).all(|w| n.edges[w[0] as usize].len >= n.edges[w[1] as usize].len));
        assert!(n.named_edges("nowhere lane at all").is_empty());
        let (a, b) = ([-500.0, -560.0], [90.0, -640.0]);
        let d = n.road_dist(a, b);
        assert!(d >= dist(a, b) && d < dist(a, b) * 2.5, "{d} by road against {} straight", dist(a, b));
    }
}
