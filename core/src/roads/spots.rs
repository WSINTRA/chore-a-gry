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
