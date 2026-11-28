//! A volume builder's estate going up on a `newbuild` area (`map/MAP.md`; Duck Pond Meadow,
//! Harker Properties', on Whinney Ings: `harness/tasks/building-site.md`).
//!
//! The site is planned once from the network (`site`): the gate is where its `unadopted` roads
//! leave the council's, and the plots are laid along both sides of those roads, a house on each
//! at the stage its distance from the gate gives it: lived in by the gate, then glazed, tiled,
//! felted, under trusses, a shell in its scaffold, blockwork, a slab, footings, and pegs on the
//! stripped ground of the second phase. Two show homes stand on the road front beside the gate.
//! Each tile then builds what stands in it (`tile`, from `graph::areas`), so that arriving costs
//! no more than any other tile; what is solid near a tile's edge is worked out by both tiles and
//! kept by the one it is in, as everything is (`gen_tile`).
//!
//! What can be stood on is handed to `footing` (its `WORKS`): the slab of a house going up
//! (`floor_at`), and the boarded lifts of a scaffold with the ladders up to them (`level_under`).
use super::*;
use crate::roads::{self, add, dist, dot, left, mul, poly_contains, poly_dist, seg_dist, sub, unit, Net, P};
use std::sync::OnceLock;

mod house;
/// Where the game's own things stand on the site (re-exported as `town::site_spots`).
pub mod spots;
mod yard;

/// How far a house stands back from the back of its road's pavement.
pub(super) const SETBACK: f32 = 5.5;
/// How far a plot's garden runs behind its house.
pub(super) const BACK: f32 = 11.0;
/// The oversite slab's top above a house's floor line (the highest ground under it).
pub(super) const SLAB: f32 = 0.15;
/// A scaffold's two rows of standards, out from the wall; its boards lie between them.
pub(super) const SCAF_IN: f32 = 0.3;
pub(super) const SCAF_OUT: f32 = 1.4;
/// A scaffold's boarded lifts above the floor line.
pub(super) const LIFTS: [f32; 2] = [1.9, 3.8];
/// How far a ladder's foot stands out from the scaffold, and how wide it is climbed.
pub(super) const LADDER_RUN: f32 = 1.0;
pub(super) const LADDER_W: f32 = 0.45;
/// The loading bay on the front of a scaffold: its half width and how far it stands out.
pub(super) const BAY_HALF: f32 = 1.2;
pub(super) const BAY_OUT: f32 = 2.2;

/// How far a plot's house has got.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(super) enum Stage {
    /// Pegs and string lines on the stripped ground.
    Pegs,
    /// Trench-fill footings and the blockwork up to the damp course.
    Footings,
    /// The oversite slab.
    Slab,
    /// The inner leaf going up in blocks, the brick skin a lift behind.
    Blockwork,
    /// The shell up to its eaves inside its scaffold.
    Shell,
    /// The trussed rafters on.
    Trusses,
    /// Felt and battens.
    Felt,
    /// Tiled, the ground floor boarded up, the scaffold still round it.
    Tiled,
    /// The scaffold struck and the windows in.
    Glazed,
    /// Turfed, sold and lived in.
    Done,
    /// A show home.
    Show,
}

/// The builder's four house types (named, in the plan, for the birds a wet meadow loses).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Type {
    /// A pair of two-bedroom semis.
    Lapwing,
    /// A pair of three-bedroom semis.
    Skylark,
    /// A three-bedroom detached house with a garage beside it.
    Kestrel,
    /// A four-bedroom detached house, its garage built in, a mock-Tudor gable over the door.
    Curlew,
}

const TYPES: [Type; 4] = [Type::Lapwing, Type::Kestrel, Type::Skylark, Type::Curlew];

impl Type {
    /// How much of the road a plot of it takes.
    pub(super) fn frontage(self) -> f32 {
        match self {
            Type::Skylark => 14.0,
            _ => 12.0,
        }
    }
}

/// A plot and the house on it. Its frame (`frame`) has its origin at the middle of the plot's
/// front, on the line of the house's front wall: local x along the road, z back into the plot,
/// the front garden from z = -`SETBACK`.
pub(super) struct Plot {
    pub(super) o: P,
    /// The way its front looks: towards its road.
    pub(super) face: P,
    pub(super) kind: Type,
    pub(super) stage: Stage,
    /// A number of its own, from where it stands.
    pub(super) key: u32,
    /// The house's floor line: the highest ground under it.
    pub(super) base: f32,
    /// The ground at the foot of its scaffold's ladder.
    pub(super) foot: f32,
}

impl Plot {
    fn new(o: P, face: P, kind: Type, stage: Stage) -> Plot {
        let key = hash((o[0] * 2.0).round() as i32, (o[1] * 2.0).round() as i32, 0x4e42);
        let mut p = Plot { o, face, kind, stage, key, base: 0.0, foot: 0.0 };
        let (f, sh) = (p.frame(), p.shape());
        // (as `Gen::level`: the highest ground under the house)
        let mut h = f32::MIN;
        for i in 0..=4 {
            for j in 0..=4 {
                let (x, z) = f.p(sh.x0 + (sh.gx1() - sh.x0) * i as f32 / 4.0, sh.d * j as f32 / 4.0);
                h = h.max(ground_y(x, z));
            }
        }
        p.base = h;
        let (lx, lz) = f.p(sh.ladder_x(), -SCAF_OUT - LADDER_RUN);
        p.foot = ground_y(lx, lz);
        p
    }

    pub(super) fn frame(&self) -> F {
        F::facing(self.o[0], self.o[1], self.face)
    }

    /// A point of the map in the plot's frame.
    pub(super) fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.o[0], z - self.o[1]);
        (-dx * self.face[1] + dz * self.face[0], -(dx * self.face[0] + dz * self.face[1]))
    }

    /// The middle of its house.
    pub(super) fn centre(&self) -> P {
        let sh = self.shape();
        let (x, z) = self.frame().p((sh.x0 + sh.x1) * 0.5, sh.d * 0.5);
        [x, z]
    }

    pub(super) fn shape(&self) -> house::Shape {
        house::Shape::of(self.kind)
    }

    /// The boarded lifts of its scaffold, if it stands in one.
    pub(super) fn lifts(&self) -> &'static [f32] {
        match self.stage {
            Stage::Shell | Stage::Trusses | Stage::Felt | Stage::Tiled => &LIFTS,
            _ => &[],
        }
    }

    /// Is its house a shell that is walked into (a slab, or walls with the doorways open)?
    pub(super) fn open(&self) -> bool {
        matches!(self.stage, Stage::Slab | Stage::Blockwork | Stage::Shell | Stage::Trusses | Stage::Felt)
    }

    /// The four corners of the whole plot.
    fn corners(&self) -> [P; 4] {
        let (f, h) = (self.frame(), self.kind.frontage() * 0.5);
        let d = self.shape().d + BACK;
        [(-h, -SETBACK), (h, -SETBACK), (h, d), (-h, d)].map(|(x, z)| {
            let (a, b) = f.p(x, z);
            [a, b]
        })
    }

    /// Is the point on the plot?
    pub(super) fn holds(&self, p: P) -> bool {
        let (x, z) = self.local(p[0], p[1]);
        x.abs() <= self.kind.frontage() * 0.5 && z >= -SETBACK && z <= self.shape().d + BACK
    }
}

/// The building site as planned.
pub(super) struct Site {
    /// Its area in the layout.
    pub(super) area: usize,
    /// Where its road comes through its boundary, and the way in.
    pub(super) gate: P,
    pub(super) into: P,
    /// Where the gate stands across that road: inside the boundary, clear of the mouth of the
    /// junction with the council's road, where the carriageway has come down to its own width.
    pub(super) gate_at: P,
    /// Its boundary along the council's road either side of the gate, each from the gate
    /// outwards: the side the sales front and the show homes are on (the left, looking out),
    /// and the side the compound is on.
    pub(super) front_show: Vec<P>,
    pub(super) front_yard: Vec<P>,
    pub(super) plots: Vec<Plot>,
    bb: (f32, f32, f32, f32),
}

/// The site, if the map has one.
pub(super) fn site() -> Option<&'static Site> {
    static S: OnceLock<Option<Site>> = OnceLock::new();
    S.get_or_init(|| plan(roads::net())).as_ref()
}

/// The point `s` metres along a line of points, and the way it runs there (past its end: on
/// from it, straight).
pub(super) fn along_line(pts: &[P], s: f32) -> (P, P) {
    let mut left_over = s;
    for k in 0..pts.len().saturating_sub(1) {
        let l = dist(pts[k], pts[k + 1]);
        if left_over <= l || k + 2 == pts.len() {
            let d = unit(sub(pts[k + 1], pts[k]));
            return (add(pts[k], mul(d, left_over)), d);
        }
        left_over -= l;
    }
    (pts[0], [1.0, 0.0])
}

/// How far a point is from a line of points, no further along it than `s1`.
fn line_dist(pts: &[P], s0: f32, s1: f32, p: P) -> f32 {
    let (mut best, mut s) = (f32::MAX, 0.0);
    for w in pts.windows(2) {
        let l = dist(w[0], w[1]);
        let (a, b) = (s0.max(s), s1.min(s + l));
        if a < b {
            let d = unit(sub(w[1], w[0]));
            best = best.min(seg_dist(p, add(w[0], mul(d, a - s)), add(w[0], mul(d, b - s))).0);
        }
        s += l;
    }
    best
}

/// The stage of a plot `d` metres from the gate by road: the nearer, the further on; `key`
/// moves it a little either way so that the run is not a ruled scale.
fn stage_at(d: f32, key: u32) -> Stage {
    let d = d + ((key >> 8) % 7) as f32 - 3.0;
    const STEPS: [(f32, Stage); 9] = [
        (52.0, Stage::Done),
        (64.0, Stage::Glazed),
        (76.0, Stage::Tiled),
        (88.0, Stage::Felt),
        (100.0, Stage::Trusses),
        (112.0, Stage::Shell),
        (123.0, Stage::Blockwork),
        (131.0, Stage::Slab),
        (138.0, Stage::Footings),
    ];
    STEPS.iter().find(|s| d < s.0).map_or(Stage::Pegs, |s| s.1)
}

/// Beyond this from the gate by road is the second phase: pegged out, nothing started.
const PHASE2: f32 = 138.0;
/// How far in from the road front the sales front and the show homes, and the compound, keep
/// the plots, and how far along it each runs.
const SHOW_DEPTH: f32 = 28.0;
pub(super) const YARD_DEPTH: f32 = 23.0;
pub(super) const SHOW_RUN: f32 = 56.0;
pub(super) const YARD_RUN: f32 = 58.0;
/// The show homes: how far along the road front from the gate each one's middle is, its type,
/// and how far in from the boundary its front wall stands.
const SHOW_HOMES: [(f32, Type); 2] = [(27.0, Type::Kestrel), (42.5, Type::Skylark)];
const SHOW_BACK: f32 = 7.0;

fn plan(n: &Net) -> Option<Site> {
    let area = n.layout.areas.iter().position(|a| a.kind == "newbuild")?;
    let a = &n.layout.areas[area];
    // its roads: the unadopted ones on it
    let es: Vec<u32> = (0..n.edges.len() as u32)
        .filter(|&e| {
            let ed = &n.edges[e as usize];
            ed.unadopted && poly_contains(&a.poly, ed.at(ed.len * 0.5).0)
        })
        .collect();
    // the gate's junction: where one of them leaves a road that is the council's
    let ends = |e: u32| [n.edges[e as usize].a, n.edges[e as usize].b];
    let gate_node = es.iter().flat_map(|&e| ends(e)).find(|&nd| n.nodes[nd as usize].out.iter().any(|&(e, _)| !n.edges[e as usize].unadopted))?;
    // how far each of their junctions is from it by road
    let mut far: std::collections::BTreeMap<u32, f32> = std::collections::BTreeMap::new();
    far.insert(gate_node, 0.0);
    for _ in 0..=es.len() {
        for &e in &es {
            let [na, nb] = ends(e);
            let l = n.edges[e as usize].len;
            for (p, q) in [(na, nb), (nb, na)] {
                if let Some(&d) = far.get(&p) {
                    if far.get(&q).is_none_or(|&o| o > d + l) {
                        far.insert(q, d + l);
                    }
                }
            }
        }
    }
    // the gate: where the road from that junction comes through the boundary
    let ge = *es.iter().find(|&&e| ends(e).contains(&gate_node))?;
    let ged = &n.edges[ge as usize];
    let from_a = ged.a == gate_node;
    let mut gs = 0.0;
    while gs < ged.len && !poly_contains(&a.poly, ged.at(if from_a { gs } else { ged.len - gs }).0) {
        gs += 0.25;
    }
    let (gate, gd) = ged.at(if from_a { gs } else { ged.len - gs });
    let into = if from_a { gd } else { mul(gd, -1.0) };
    let clear = gs.max(if from_a { ged.ta } else { ged.tb } + 2.0);
    let gate_at = ged.at(if from_a { clear } else { ged.len - clear }).0;
    // the boundary along the council's road, either way from the corner nearest the gate
    let m = a.poly.len();
    let street = |p: P| n.nearest_where(p[0], p[1], 26.0, |_, e| !e.unadopted && e.class.traffic()).is_some_and(|h| h.d < n.edges[h.edge as usize].class.corridor() + 3.0);
    let gv = (0..m).min_by(|&i, &j| dist(a.poly[i], gate).total_cmp(&dist(a.poly[j], gate)))?;
    let chain = |step: usize| -> Vec<P> {
        let mut v = vec![a.poly[gv]];
        let mut k = gv;
        for _ in 0..m {
            let nk = (k + step) % m;
            if !street(a.poly[nk]) {
                break;
            }
            v.push(a.poly[nk]);
            k = nk;
        }
        v
    };
    let (fwd, back) = (chain(1), chain(m - 1));
    if fwd.len() < 2 || back.len() < 2 {
        return None;
    }
    // (the show homes on the left looking out of the gate)
    let out_left = left(mul(into, -1.0));
    let fwd_left = dot(sub(fwd[1], fwd[0]), out_left) > 0.0;
    let (front_show, front_yard) = if fwd_left { (fwd, back) } else { (back, fwd) };
    let mut s = Site { area, gate, into, gate_at, front_show, front_yard, plots: vec![], bb: a.bb };
    // the show homes, facing the council's road over their lawns
    for (at, kind) in SHOW_HOMES {
        let (p, d) = along_line(&s.front_show, at);
        // (into the site from its boundary: towards the gate's way in)
        let inward = if dot(left(d), into) > 0.0 { left(d) } else { mul(left(d), -1.0) };
        s.plots.push(Plot::new(add(p, mul(inward, SHOW_BACK)), mul(inward, -1.0), kind, Stage::Show));
    }
    // the plots along the roads, each road from its end nearer the gate, the closes off the
    // way in before it (a close's plots face the close, and the road it leaves keeps off them)
    let mut names: Vec<u16> = es.iter().map(|&e| n.edges[e as usize].name).collect();
    names.sort();
    names.dedup();
    let reach = |e: u32| ends(e).iter().filter_map(|k| far.get(k)).fold(f32::MAX, |a, b| a.min(*b));
    let mut roads: Vec<(f32, u16)> = names.iter().map(|&nm| (es.iter().filter(|&&e| n.edges[e as usize].name == nm).map(|&e| reach(e)).fold(f32::MAX, f32::min), nm)).collect();
    roads.sort_by(|x, y| y.0.total_cmp(&x.0));
    for (start, name) in roads {
        // its line, and how much of each end is in a junction or a turning head
        let mut own: Vec<u32> = es.iter().copied().filter(|&e| n.edges[e as usize].name == name).collect();
        own.sort_by(|&x, &y| reach(x).total_cmp(&reach(y)));
        let mut line: Vec<P> = vec![];
        let (mut t_near, mut t_far, mut class) = (0.0, 0.0, roads::Class::Estate);
        for (k, &e) in own.iter().enumerate() {
            let ed = &n.edges[e as usize];
            let from_a = far.get(&ed.a).copied().unwrap_or(f32::MAX) <= far.get(&ed.b).copied().unwrap_or(f32::MAX);
            let mut pts = ed.pts.clone();
            if !from_a {
                pts.reverse();
            }
            if k == 0 {
                t_near = if from_a { ed.ta } else { ed.tb };
            }
            let far_node = if from_a { ed.b } else { ed.a };
            t_far = (if from_a { ed.tb } else { ed.ta }).max(n.nodes[far_node as usize].r);
            class = ed.class;
            line.extend(pts.into_iter().skip(usize::from(k > 0)));
        }
        let len: f32 = line.windows(2).map(|w| dist(w[0], w[1])).sum();
        let hi = len - t_far - 1.0;
        for side in [1.0f32, -1.0] {
            let mut t = t_near + 2.0;
            let mut prev: Option<Type> = None;
            while t + 12.0 <= hi {
                let probe = along_line(&line, t + 6.0).0;
                let key = hash((probe[0] * 0.5).round() as i32, (probe[1] * 0.5).round() as i32, if side > 0.0 { 0x4e43 } else { 0x4e44 });
                // the type its place draws, or the next that is not its neighbour's, fits what is
                // left of the road and leaves room for another where a narrower one would
                let room = hi - t;
                let Some(kind) = (0..4).map(|k| TYPES[((key % 4) as usize + k) % 4]).find(|k| Some(*k) != prev && k.frontage() <= room && !(k.frontage() > 12.0 && room >= 24.0 && room - k.frontage() < 12.0)) else { break };
                let fr = kind.frontage();
                let (c, d) = along_line(&line, t + fr * 0.5);
                let out = mul(left(d), side);
                let o = add(c, mul(out, class.corridor() + SETBACK));
                let by_road = start + t + fr * 0.5;
                let stage = if by_road > PHASE2 { Stage::Pegs } else { stage_at(by_road, key) };
                let plot = Plot::new(o, mul(out, -1.0), kind, stage);
                if s.fits(n, &plot, name) {
                    s.plots.push(plot);
                    t += fr;
                    prev = Some(kind);
                } else {
                    t += 1.5;
                }
            }
        }
    }
    Some(s)
}

impl Site {
    /// Can the plot be laid: all of it on the site and clear of its edge, its house clear of
    /// every road and all of it off every road but its own (`road`), none of it on the sales front,
    /// the compound or another plot?
    fn fits(&self, n: &Net, p: &Plot, road: u16) -> bool {
        let a = &n.layout.areas[self.area];
        let cs = p.corners();
        let c = p.centre();
        let sh = p.shape();
        let f = p.frame();
        let body = [(sh.x0, 0.0), (sh.gx1(), 0.0), (sh.gx1(), sh.d), (sh.x0, sh.d)].map(|(x, z)| {
            let (a, b) = f.p(x, z);
            [a, b]
        });
        cs.iter().all(|&q| poly_contains(&a.poly, q) && poly_dist(&a.poly, q) > 3.0)
            && body.iter().all(|&q| n.clearance(q, |_| true, |c| c.corridor()) > 2.0)
            && cs.iter().all(|&q| n.clearance(q, |e| e.name != road, |c| c.corridor()) > 0.8)
            && cs.iter().chain([&c]).all(|&q| line_dist(&self.front_show, 0.0, SHOW_RUN, q) > SHOW_DEPTH && line_dist(&self.front_yard, 0.0, YARD_RUN, q) > YARD_DEPTH)
            && !self.plots.iter().any(|o| cs.iter().chain([&c]).any(|&q| o.holds(q)) || o.corners().iter().chain([&o.centre()]).any(|&q| p.holds(q)))
    }
}

/// Builds a thing of the site in the tile it stands in (the tile `at` is in); a tile within
/// `reach` of it works it out as well, for what it makes solid on that tile's side of the edge
/// (`gen_tile` keeps what is solid by the tile its middle is in).
pub(super) fn stood(g: &mut Gen, x0: f32, z0: f32, at: P, reach: f32, build: impl Fn(&mut Gen)) {
    if graph::inside(x0, z0, at) {
        build(g);
    } else if reach > 0.0 && at[0] > x0 - reach && at[0] < x0 + CELL + reach && at[1] > z0 - reach && at[1] < z0 + CELL + reach {
        let mut scratch = new_gen(g.ci, g.cj, g.c.kind);
        build(&mut scratch);
        g.c.colliders.append(&mut scratch.c.colliders);
        g.c.obbs.append(&mut scratch.c.obbs);
    }
}

/// What the site has in the part of it that is in this tile (`graph::areas`).
pub(super) fn tile(g: &mut Gen, ai: usize, x0: f32, z0: f32) {
    let Some(s) = site().filter(|s| s.area == ai) else { return };
    for p in &s.plots {
        stood(g, x0, z0, p.centre(), 22.0, |g| house::build(g, p));
    }
    yard::build(g, roads::net(), s, x0, z0);
}

/// Where the site's dumpers stand when nobody has one out, each with its heading (a vehicle's):
/// two in the plant pen, and one out by the plot whose slab is down.
pub(super) fn dumpers() -> Vec<(P, f32)> {
    site().map(yard::dumpers).unwrap_or_default()
}

/// The site's stand-ins on the far map in this tile (`far::far_tile`): each house that has got as
/// far as its shell as a box inside it, under a roof once it is felted, the cabins and the store
/// as boxes and the hoarding as a strip where the real tile is not; after dark a lit window in
/// the houses that are lived in, the watchman's, and the two floodlights.
pub(super) fn far(out: &mut FarCell, x0: f32, z0: f32) {
    let Some(s) = site().filter(|s| s.bb.2 > x0 && s.bb.0 < x0 + CELL && s.bb.3 > z0 && s.bb.1 < z0 + CELL) else { return };
    for p in s.plots.iter().filter(|p| graph::inside(x0, z0, p.centre())) {
        house::far(out, p);
    }
    yard::far(out, roads::net(), s, x0, z0);
}

/// The plots whose house or scaffold a point may be on, each with the point in its frame.
fn plots_near(x: f32, z: f32) -> impl Iterator<Item = (&'static Plot, f32, f32)> {
    const M: f32 = 6.0;
    let s = site().filter(|s| x > s.bb.0 - M && x < s.bb.2 + M && z > s.bb.1 - M && z < s.bb.3 + M);
    s.into_iter().flat_map(|s| s.plots.iter()).filter_map(move |p| {
        if (x - p.o[0]).abs() > 22.0 || (z - p.o[1]).abs() > 22.0 {
            return None;
        }
        let (lx, lz) = p.local(x, z);
        let sh = p.shape();
        let m = SCAF_OUT + BAY_OUT + 0.5;
        (lx > sh.x0 - m && lx < sh.x1 + m && lz > -m && lz < sh.d + m).then_some((p, lx, lz))
    })
}

/// The floor of a house going up at a point, for whoever is drawn there (`footing`'s `WORKS`):
/// the top of its slab.
pub(crate) fn floor_at(x: f32, z: f32) -> Option<f32> {
    plots_near(x, z).find_map(|(p, lx, lz)| {
        let sh = p.shape();
        (p.open() && lx > sh.x0 && lx < sh.x1 && lz > 0.0 && lz < sh.d).then_some(p.base + SLAB)
    })
}

/// The highest of a scaffold's boarded lifts, its loading bay or the ladders up to them at a
/// point that is no higher than `reach` (`footing`'s `WORKS`). A ladder is walked as the slope
/// from its foot to its head; the lift above the first has a trap over the ladder up to it.
pub(crate) fn level_under(x: f32, z: f32, reach: f32) -> Option<f32> {
    plots_near(x, z).filter_map(|(p, lx, lz)| scaffold_level(p, lx, lz, reach)).reduce(f32::max)
}

/// `level_under` on one plot's scaffold, the point in the plot's frame.
fn scaffold_level(p: &Plot, lx: f32, lz: f32, reach: f32) -> Option<f32> {
    let lifts = p.lifts();
    if lifts.is_empty() {
        return None;
    }
    let sh = p.shape();
    let mut best: Option<f32> = None;
    let mut take = |y: f32| {
        if y <= reach && best.is_none_or(|b| y > b) {
            best = Some(y);
        }
    };
    let ring = lx > sh.x0 - SCAF_OUT && lx < sh.x1 + SCAF_OUT && lz > -SCAF_OUT && lz < sh.d + SCAF_OUT && !(lx > sh.x0 - SCAF_IN && lx < sh.x1 + SCAF_IN && lz > -SCAF_IN && lz < sh.d + SCAF_IN);
    // the ladder from each lift to the next, up through a trap along the front
    let (t0, t1) = sh.trap();
    let trap = lz < -SCAF_IN && lz > -SCAF_OUT && lx > t0 && lx < t1;
    for (k, l) in lifts.iter().enumerate() {
        if ring && !(k > 0 && trap) {
            take(p.base + l + house::BOARD);
        }
        if k > 0 && trap {
            take(p.base + lifts[k - 1] + (l - lifts[k - 1]) * ((lx - t0) / (t1 - t0)) + house::BOARD);
        }
    }
    // the loading bay, at the top lift
    let top = lifts[lifts.len() - 1];
    if (lx - sh.bay_x()).abs() < BAY_HALF && lz <= -SCAF_OUT && lz > -SCAF_OUT - BAY_OUT {
        take(p.base + top + house::BOARD);
    }
    // the ladder from the ground to the first lift, leant on the front
    if (lx - sh.ladder_x()).abs() < LADDER_W && lz <= -SCAF_OUT && lz > -SCAF_OUT - LADDER_RUN {
        let t = (-SCAF_OUT - lz) / LADDER_RUN;
        take(p.base + lifts[0] + house::BOARD + (p.foot - p.base - lifts[0] - house::BOARD) * t);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The site is planned: its gate on Meadow Way at the boundary, two show homes on the road
    /// front, a run of plots at every stage from lived in to pegged out, none of them on a road,
    /// off the site or on another; no two neighbours are the same type at the same stage, and
    /// the nearer the gate the further on.
    #[test]
    fn the_site_is_planned_with_a_house_at_every_stage() {
        let n = roads::net();
        let s = site().expect("the map has a building site");
        let a = &n.layout.areas[s.area];
        assert!(poly_dist(&a.poly, s.gate) < 1.0, "the gate is not on the boundary: {:?}", s.gate);
        assert!(n.nearest(s.gate[0], s.gate[1], 3.0).is_some_and(|h| n.edges[h.edge as usize].unadopted), "the gate is not on the estate's road");
        assert_eq!(s.plots.iter().filter(|p| p.stage == Stage::Show).count(), 2);
        assert!(s.plots.len() >= 14, "only {} plots", s.plots.len());
        for st in [Stage::Pegs, Stage::Footings, Stage::Slab, Stage::Blockwork, Stage::Shell, Stage::Trusses, Stage::Felt, Stage::Tiled, Stage::Glazed, Stage::Done] {
            assert!(s.plots.iter().any(|p| p.stage == st), "no plot at {st:?}");
        }
        for (i, p) in s.plots.iter().enumerate() {
            let c = p.centre();
            assert!(poly_contains(&a.poly, c) && poly_dist(&a.poly, c) > 5.0, "plot {i} is off the site");
            assert!(n.clearance(c, |_| true, |c| c.corridor()) > 4.0, "plot {i} is on a road");
            for (j, o) in s.plots.iter().enumerate().filter(|(j, _)| *j != i) {
                assert!(!o.holds(c), "plots {i} and {j} overlap");
                if dist(o.centre(), c) < 15.0 {
                    assert!(o.kind != p.kind || o.stage != p.stage, "plots {i} and {j} are alike side by side");
                }
            }
        }
        // the houses lived in are nearer the gate than the footings
        let mean = |st: Stage| {
            let v: Vec<f32> = s.plots.iter().filter(|p| p.stage == st).map(|p| dist(p.centre(), s.gate)).collect();
            v.iter().sum::<f32>() / v.len() as f32
        };
        assert!(mean(Stage::Done) < mean(Stage::Tiled) && mean(Stage::Tiled) < mean(Stage::Footings), "the stages do not run out from the gate");
    }

    /// Prints the plan: `cargo test -p chore_map --release print_the_site -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn print_the_site() {
        let s = site().unwrap();
        println!("gate {:?} into {:?}\nshow front {:?}\nyard front {:?}", s.gate, s.into, s.front_show, s.front_yard);
        for (i, p) in s.plots.iter().enumerate() {
            let c = p.centre();
            println!("{i:2} {:?} {:?} at ({:.0}, {:.0}) faces ({:.1}, {:.1}) base {:.1}, {:.0} m from the gate", p.kind, p.stage, c[0], c[1], p.face[0], p.face[1], p.base, dist(c, s.gate));
        }
    }

    /// A scaffold is climbed: up the ladder from the ground to the first lift a step at a time,
    /// round the lift, up the second ladder through its trap to the top lift and out onto the
    /// loading bay; from the ground beside it there is nothing to stand on but the ground.
    #[test]
    fn a_scaffold_is_climbed_by_its_ladders() {
        let s = site().unwrap();
        let p = s.plots.iter().find(|p| p.lifts().len() == 2).expect("a house in its scaffold");
        let (f, sh) = (p.frame(), p.shape());
        let at = |lx: f32, lz: f32, reach: f32| {
            let (x, z) = f.p(lx, lz);
            level_under(x, z, reach)
        };
        let ground = p.foot.max(p.base);
        // beside it, and under the first lift: nothing within a step
        assert_eq!(at(sh.x0 - SCAF_OUT - 3.0, 2.0, ground + 0.25), None);
        assert_eq!(at(sh.x0 - 0.8, 2.0, ground + 0.25), None);
        // up the first ladder
        let mut y = p.foot;
        let mut lz = -SCAF_OUT - LADDER_RUN + 0.01;
        while lz < -SCAF_OUT - 0.02 {
            y = at(sh.ladder_x(), lz, y + 0.25).expect("a rung under him");
            lz += 0.07;
        }
        let l0 = p.base + LIFTS[0] + house::BOARD;
        assert_eq!(at(sh.ladder_x(), -SCAF_OUT + 0.3, y + 0.25), Some(l0));
        // along the front to the trap and up the second
        let (t0, t1) = sh.trap();
        let mut y = l0;
        let mut lx = t0 + 0.01;
        while lx < t1 {
            y = at(lx, -0.85, y + 0.25).expect("a rung under him");
            lx += 0.07;
        }
        let l1 = p.base + LIFTS[1] + house::BOARD;
        assert!((y - l1).abs() < 0.2, "the second ladder ends at {y}, the lift is at {l1}");
        assert_eq!(at(t1 + 0.3, -0.85, y + 0.25), Some(l1));
        assert_eq!(at(sh.bay_x(), -SCAF_OUT - 1.0, l1 + 0.25), Some(l1));
        // round the back on the top lift, and the first lift is under it
        assert_eq!(at(sh.x1 + 0.8, sh.d * 0.5, l1 + 0.25), Some(l1));
        assert_eq!(at(sh.x1 + 0.8, sh.d * 0.5, l0 + 0.25), Some(l0));
        // inside the house there is no lift
        assert_eq!(at((sh.x0 + sh.x1) * 0.5, sh.d * 0.5, l1 + 0.25), None);
    }
}
