//! The road network as a graph: junctions (nodes) joined by smooth centre-line curves (edges),
//! each with a class that fixes its width, pavements, speed and parking. Nothing here knows about
//! the 80 m lattice of `world.rs`: roads go where `map/data/network.txt` and the district pattern
//! generators (`roads/patterns.rs`) put them, and everything that needs a road asks this module
//! (nearest edge to a point, lane centre-lines for left-hand traffic, turn paths through
//! junctions, the surface under a point).
//!
//! Built once at start-up (`net()`), the same every time: `roads/layout.rs` reads the authored
//! file and runs the generators, `roads/build.rs` cuts every road where it meets another and
//! joins the pieces into the graph. `map/MAP.md` describes the file.
pub mod build;
pub mod bus;
pub mod ground;
pub mod hill;
pub mod humps;
pub mod named;
pub mod layout;
pub mod patterns;
pub mod picture;
pub mod signals;
pub mod sites;
pub mod spots;

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// A point on the map: `[x, z]` in metres (x east, z south).
pub type P = [f32; 2];

/// A key for a point of the map, to the decimetre (`Net::ekey`).
fn pkey(p: P) -> i32 {
    crate::math::hash((p[0] * 10.0).round() as i32, (p[1] * 10.0).round() as i32, 0x0e06_e5a2) as i32
}

/// The points of the curve of a kerb round a junction's corner, less its two ends.
pub(crate) const KERB_ARC: usize = 14;
/// Width of the pavement round a turning head, outside its kerb (`Node::r`).
pub(crate) const HEAD_PAVE: f32 = 1.8;

/// The corner two kerb lines make (each from a point `pa`, `pb` along a unit way `da`, `db`), as
/// metres along each from its point: negative is back towards the junction.
pub(crate) fn kerb_meet(pa: P, da: P, pb: P, db: P) -> Option<(f32, f32)> {
    let den = cross(da, db);
    (den.abs() > 0.2).then(|| (cross(sub(pb, pa), db) / den, cross(sub(pb, pa), da) / den))
}

/// The straight kerb from one arm's end to the next, as many points as a curve has.
pub(crate) fn kerb_straight(pa: P, pb: P) -> Vec<P> {
    (0..KERB_ARC + 3).map(|k| lerp(pa, pb, k as f32 / (KERB_ARC + 2) as f32)).collect()
}

/// The kerb round the corner between two arms of a junction: the two kerb lines run on from the
/// arms' ends to the corner where they would meet, and the curve leaves each at the same
/// distance from that corner; none where the lines do not meet behind the ends.
pub(crate) fn kerb_fillet(pa: P, da: P, pb: P, db: P) -> Option<Vec<P>> {
    let (t, u) = kerb_meet(pa, da, pb, db)?;
    if !(t < -0.25 && u < -0.25 && t > -40.0 && u > -40.0) {
        return None;
    }
    let x = add(pa, mul(da, t));
    let len = (-t).min(-u);
    let (qa, qb) = (add(x, mul(da, len)), add(x, mul(db, len)));
    let mut v = vec![pa];
    for k in 0..=KERB_ARC {
        let s = k as f32 / KERB_ARC as f32;
        v.push(lerp(lerp(qa, x, s), lerp(x, qb, s), s));
    }
    v.push(pb);
    Some(v)
}

pub fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn mul(a: P, k: f32) -> P {
    [a[0] * k, a[1] * k]
}
pub fn dot(a: P, b: P) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
pub fn cross(a: P, b: P) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}
pub fn len(a: P) -> f32 {
    a[0].hypot(a[1])
}
pub fn dist(a: P, b: P) -> f32 {
    len(sub(a, b))
}
pub fn unit(a: P) -> P {
    let l = len(a).max(1e-6);
    [a[0] / l, a[1] / l]
}
pub fn lerp(a: P, b: P, t: f32) -> P {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
}
/// The left-hand side of a direction of travel (north is -z, so facing south the left is east).
pub fn left(d: P) -> P {
    [d[1], -d[0]]
}

/// Distance from `p` to the segment a-b, and how far along it (0..1) the nearest point is.
pub fn seg_dist(p: P, a: P, b: P) -> (f32, f32) {
    let ab = sub(b, a);
    let l2 = dot(ab, ab);
    let t = if l2 > 1e-9 { (dot(sub(p, a), ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
    (dist(p, lerp(a, b, t)), t)
}

/// Where segments a-b and c-d cross: the fractions along each.
pub fn seg_x(a: P, b: P, c: P, d: P) -> Option<(f32, f32)> {
    let (r, s) = (sub(b, a), sub(d, c));
    let den = cross(r, s);
    if den.abs() < 1e-7 {
        return None;
    }
    let ac = sub(c, a);
    let (t, u) = (cross(ac, s) / den, cross(ac, r) / den);
    (t >= 0.0 && t <= 1.0 && u >= 0.0 && u <= 1.0).then_some((t, u))
}

/// Running length along a polyline, one value per point.
pub fn cumlen(pts: &[P]) -> Vec<f32> {
    let mut c = Vec::with_capacity(pts.len());
    let mut s = 0.0;
    for (i, p) in pts.iter().enumerate() {
        if i > 0 {
            s += dist(*p, pts[i - 1]);
        }
        c.push(s);
    }
    c
}

/// The point `s` metres along a polyline and the direction of travel there.
pub fn along(pts: &[P], cum: &[f32], s: f32) -> (P, P) {
    let n = pts.len();
    if n < 2 {
        return (pts[0], [1.0, 0.0]);
    }
    let s = s.clamp(0.0, cum[n - 1]);
    let k = match cum.binary_search_by(|v| v.partial_cmp(&s).unwrap()) {
        Ok(k) => k.min(n - 2),
        Err(k) => k.saturating_sub(1).min(n - 2),
    };
    let l = (cum[k + 1] - cum[k]).max(1e-6);
    (lerp(pts[k], pts[k + 1], (s - cum[k]) / l), unit(sub(pts[k + 1], pts[k])))
}

/// The same polyline as points `step` metres apart (the ends are kept exactly).
pub fn resample(pts: &[P], step: f32) -> Vec<P> {
    let cum = cumlen(pts);
    let total = *cum.last().unwrap_or(&0.0);
    let n = (total / step).round().max(1.0) as usize;
    let mut out = Vec::with_capacity(n + 1);
    for k in 0..=n {
        out.push(along(pts, &cum, total * k as f32 / n as f32).0);
    }
    out[0] = pts[0];
    out[n] = pts[pts.len() - 1];
    out
}

/// A smooth curve through control points (Catmull-Rom), sampled every `step` metres.
pub fn spline(c: &[P], step: f32) -> Vec<P> {
    if c.len() < 3 {
        return resample(c, step);
    }
    let n = c.len();
    let get = |i: i32| -> P {
        if i < 0 {
            sub(mul(c[0], 2.0), c[1])
        } else if i as usize >= n {
            sub(mul(c[n - 1], 2.0), c[n - 2])
        } else {
            c[i as usize]
        }
    };
    let mut out = vec![c[0]];
    for i in 0..n - 1 {
        let (p0, p1, p2, p3) = (get(i as i32 - 1), c[i], c[i + 1], get(i as i32 + 2));
        let m = (dist(p1, p2) / (step * 0.5)).ceil().max(2.0) as usize;
        for k in 1..=m {
            let t = k as f32 / m as f32;
            let f = |a: f32, b: f32, cc: f32, d: f32| 0.5 * (2.0 * b + (cc - a) * t + (2.0 * a - 5.0 * b + 4.0 * cc - d) * t * t + (3.0 * (b - cc) + d - a) * t * t * t);
            out.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
        }
    }
    resample(&out, step)
}

/// Corner-cutting smoothing of a closed polygon.
pub fn chaikin(poly: &[P], iters: usize) -> Vec<P> {
    let mut p = poly.to_vec();
    for _ in 0..iters {
        let n = p.len();
        let mut q = Vec::with_capacity(n * 2);
        for i in 0..n {
            let (a, b) = (p[i], p[(i + 1) % n]);
            q.push(lerp(a, b, 0.25));
            q.push(lerp(a, b, 0.75));
        }
        p = q;
    }
    p
}

pub fn poly_contains(poly: &[P], p: P) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}
/// Distance from a point to the outline of a polygon.
pub fn poly_dist(poly: &[P], p: P) -> f32 {
    let n = poly.len();
    (0..n).map(|i| seg_dist(p, poly[i], poly[(i + 1) % n]).0).fold(f32::MAX, f32::min)
}
pub(crate) fn poly_area(poly: &[P]) -> f32 {
    let n = poly.len();
    0.5 * (0..n).map(|i| cross(poly[i], poly[(i + 1) % n])).sum::<f32>()
}
pub(crate) fn poly_centroid(poly: &[P]) -> P {
    let n = poly.len() as f32;
    mul(poly.iter().fold([0.0, 0.0], |a, b| add(a, *b)), 1.0 / n)
}
pub fn bbox(pts: &[P]) -> (f32, f32, f32, f32) {
    pts.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, p| (b.0.min(p[0]), b.1.min(p[1]), b.2.max(p[0]), b.3.max(p[1])))
}

/// What sort of road an edge is.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum Class {
    /// Dual carriageway: two lanes each way and a central reservation.
    Dual,
    /// A-road: two wide lanes, no frontage outside town.
    A,
    /// An old main road through town: buses, shops, no parking.
    Main,
    /// A town street, kerb to kerb, parking both sides.
    Street,
    /// Council or private estate road with verges.
    Estate,
    /// Narrow Victorian terraced street, cars half on the flags.
    Terrace,
    /// Cobbled back alley between the yards.
    Alley,
    /// Country lane.
    Lane,
    /// Unmade farm or moor track.
    Track,
    /// Footpath.
    Path,
}

impl Class {
    pub(crate) const ALL: [Class; 10] = [Class::Dual, Class::A, Class::Main, Class::Street, Class::Estate, Class::Terrace, Class::Alley, Class::Lane, Class::Track, Class::Path];
    pub fn key(self) -> &'static str {
        ["dual", "a", "main", "street", "estate", "terrace", "alley", "lane", "track", "path"][self as usize]
    }
    pub fn from_key(k: &str) -> Option<Class> {
        Class::ALL.iter().copied().find(|c| c.key() == k)
    }
    /// Half the carriageway, kerb to kerb (for a dual carriageway that includes the reservation).
    pub fn half(self) -> f32 {
        [9.0, 5.0, 6.5, 6.0, 4.5, 3.6, 1.7, 2.8, 1.7, 1.0][self as usize]
    }
    /// How far left of the centre line the traffic drives.
    pub fn lane(self) -> f32 {
        [5.2, 2.5, 3.0, 2.6, 2.2, 1.8, 0.0, 1.4, 0.0, 0.0][self as usize]
    }
    /// Half the central reservation.
    pub fn median(self) -> f32 {
        if self == Class::Dual { 1.6 } else { 0.0 }
    }
    /// Grass verge between kerb and pavement (or kerb and hedge).
    pub fn verge(self) -> f32 {
        [4.0, 2.0, 0.0, 0.0, 2.0, 0.0, 0.0, 1.5, 0.8, 0.0][self as usize]
    }
    /// Width of the pavement each side.
    pub fn pavement(self) -> f32 {
        [0.0, 2.0, 3.2, 2.6, 1.8, 2.4, 0.0, 0.0, 0.0, 0.0][self as usize]
    }
    /// From the centre line to the back of the pavement: where plots begin.
    pub fn corridor(self) -> f32 {
        self.half() + self.verge() + self.pavement()
    }
    /// Where cars are left at the kerb, from the centre line.
    pub fn parking(self) -> Option<f32> {
        match self {
            Class::Street => Some(5.0),
            Class::Estate => Some(4.5),
            Class::Terrace => Some(4.1),
            _ => None,
        }
    }
    /// What the traffic does on a clear stretch, m/s.
    pub fn speed(self) -> f32 {
        [26.0, 20.0, 13.0, 11.0, 10.0, 7.0, 3.0, 11.0, 5.0, 0.0][self as usize]
    }
    /// The tightest bend a road of this class may have (radius of the centre line, metres).
    pub fn min_radius(self) -> f32 {
        [170.0, 60.0, 35.0, 16.0, 8.0, 10.0, 6.0, 10.0, 7.0, 3.0][self as usize]
    }
    /// The radius of the kerb where a road of this class turns into another, metres (the
    /// smaller of the two roads' decides a corner).
    pub fn kerb_radius(self) -> f32 {
        [10.0, 9.0, 7.0, 5.0, 5.0, 3.5, 1.5, 4.0, 2.0, 1.0][self as usize]
    }
    /// Do motor vehicles on their way somewhere use it?
    pub fn traffic(self) -> bool {
        !matches!(self, Class::Alley | Class::Track | Class::Path)
    }
    /// Lower is more important: who keeps their line where two roads meet, who gives way.
    pub fn rank(self) -> u8 {
        [0, 1, 2, 3, 5, 6, 8, 4, 7, 9][self as usize]
    }
    /// The band across the road `off` metres either side of its centre line.
    pub fn band(self, off: f32) -> Surface {
        let o = off.abs();
        if o < self.median() {
            Surface::Median
        } else if o <= self.half() {
            Surface::Carriageway
        } else if o <= self.half() + self.verge() {
            Surface::Verge
        } else if o <= self.corridor() {
            Surface::Pavement
        } else {
            Surface::Off
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NodeKind {
    /// Plain junction (or a bend where two roads join end to end): the minor road gives way.
    Plain,
    /// Painted mini-roundabout.
    Mini,
    /// Roundabout with an island; `Node::r` is the outside of the circulating carriageway.
    Roundabout,
    /// Traffic lights.
    Signals,
    /// Where a road simply stops.
    End,
    /// Turning head at the end of a cul-de-sac.
    Head,
}

pub struct Node {
    pub x: f32,
    pub z: f32,
    pub kind: NodeKind,
    /// Radius of the junction: for a roundabout the outside of the carriageway, for a turning
    /// head its circle, otherwise 0.
    pub r: f32,
    /// The edges that meet here, clockwise on the map from north; `true` when this is the
    /// edge's `b` end.
    pub out: Vec<(u32, bool)>,
}

pub struct Edge {
    pub a: u32,
    pub b: u32,
    pub class: Class,
    /// Index into `Net::names` (0 is no name).
    pub name: u16,
    /// Traffic runs from `a` to `b` only.
    pub oneway: bool,
    /// A developer's estate road not yet adopted by the council (`unadopted`): only the binder
    /// course laid, its ironwork standing proud of it, no lines, lamp columns without their
    /// heads, nobody parked at the kerb and no traffic; it ends in a turning head.
    pub unadopted: bool,
    /// Made by a generator, not drawn in `network.txt`.
    pub gen: bool,
    /// Centre line from node `a` to node `b`, a point every four metres or so.
    pub pts: Vec<P>,
    pub cum: Vec<f32>,
    pub len: f32,
    /// How much of each end lies inside its junction (where the carriageways of the roads that
    /// meet there overlap): the lanes, kerbs and plots of this edge run from `ta` to `len - tb`.
    pub ta: f32,
    pub tb: f32,
    /// Where the kerb line of the road it meets crosses each end (from `a`, and back from `b`):
    /// the mouth of the junction, where a give-way line is painted. The stretch from there to
    /// `ta` / `len - tb` is where the kerbs curve round the corners.
    pub(crate) ma: f32,
    pub(crate) mb: f32,
}

impl Edge {
    pub fn at(&self, s: f32) -> (P, P) {
        along(&self.pts, &self.cum, s)
    }
    pub fn other(&self, n: u32) -> u32 {
        if self.a == n { self.b } else { self.a }
    }
}

/// Where the street running into a turning head of radius `r` stops drawing its own strips:
/// where its kerb lines meet the head's kerb (`town::graph::head_kerb` goes on round from
/// there). The street is level with the head as far as that (`ground::ends`).
pub(crate) fn head_cut(r: f32, c: Class) -> f32 {
    (r * r - c.half() * c.half()).max(0.0).sqrt()
}

/// The nearest road to a point.
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    pub edge: u32,
    /// Metres along the edge from `a`.
    pub s: f32,
    /// Metres off the centre line: positive on the left of travel from `a` to `b`.
    pub off: f32,
    pub d: f32,
}

/// Height of the pavement above the carriageway.
pub const PAVE_Y: f32 = 0.1;

/// What is underfoot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Surface {
    /// No road here: a plot, a field, a park.
    Off,
    Carriageway,
    Median,
    Verge,
    Pavement,
}

/// A building plot on a road frontage.
#[derive(Clone, Copy, Debug)]
pub struct Plot {
    /// Middle of the front boundary, at the back of the pavement.
    pub x: f32,
    pub z: f32,
    /// Unit vector from the road into the plot.
    pub nx: f32,
    pub nz: f32,
    /// Frontage and depth, metres.
    pub w: f32,
    pub d: f32,
    pub kind: layout::PlotKind,
    pub edge: u32,
    /// Position in a run of joined houses: 0 the first, counting up.
    pub(crate) run: u16,
    /// Index of the district (or `u16::MAX` for the country).
    pub district: u16,
    /// Index into `Layout::places` when a named place stands here.
    pub(crate) place: u16,
}

impl Plot {
    pub fn corners(&self) -> [P; 4] {
        let (t, n) = ([-self.nz, self.nx], [self.nx, self.nz]);
        let h = self.w * 0.5;
        let o = [self.x, self.z];
        [add(o, mul(t, -h)), add(o, mul(t, h)), add(add(o, mul(t, h)), mul(n, self.d)), add(add(o, mul(t, -h)), mul(n, self.d))]
    }
    pub fn centre(&self) -> P {
        [self.x + self.nx * self.d * 0.5, self.z + self.nz * self.d * 0.5]
    }
}

const GRID: f32 = 32.0;

pub struct Net {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub names: Vec<String>,
    pub layout: layout::Layout,
    pub plots: Vec<Plot>,
    /// Blocks: the faces of the graph as closed outlines (the unbounded outside is left out).
    pub(crate) blocks: Vec<Vec<P>>,
    // spatial index: per 32 m square, the edge segments and nodes that touch it
    gx0: f32,
    gz0: f32,
    gw: usize,
    gh: usize,
    seg: Vec<Vec<(u32, u16)>>,
    nod: Vec<Vec<u32>>,
    plot: Vec<Vec<u32>>,
}

impl Net {
    pub fn new(nodes: Vec<Node>, edges: Vec<Edge>, names: Vec<String>, layout: layout::Layout) -> Net {
        let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for e in &edges {
            let q = bbox(&e.pts);
            b = (b.0.min(q.0), b.1.min(q.1), b.2.max(q.2), b.3.max(q.3));
        }
        // (the squares on a lattice of their own, not from the network's corner: a road added
        // far off moves no square here, nor what a query of them finds)
        let (gx0, gz0) = ((b.0 / GRID).floor() * GRID - 2.0 * GRID, (b.1 / GRID).floor() * GRID - 2.0 * GRID);
        let (gw, gh) = (((b.2 - gx0) / GRID) as usize + 3, ((b.3 - gz0) / GRID) as usize + 3);
        let mut net = Net { nodes, edges, names, layout, plots: vec![], blocks: vec![], gx0, gz0, gw, gh, seg: vec![vec![]; gw * gh], nod: vec![vec![]; gw * gh], plot: vec![vec![]; gw * gh] };
        for (i, e) in net.edges.iter().enumerate() {
            for k in 0..e.pts.len() - 1 {
                let (a, c) = (e.pts[k], e.pts[k + 1]);
                let (i0, j0) = net.cell(a[0].min(c[0]), a[1].min(c[1]));
                let (i1, j1) = net.cell(a[0].max(c[0]), a[1].max(c[1]));
                for j in j0..=j1 {
                    for ii in i0..=i1 {
                        net.seg[j * gw + ii].push((i as u32, k as u16));
                    }
                }
            }
        }
        for (i, n) in net.nodes.iter().enumerate() {
            let (ci, cj) = net.cell(n.x, n.z);
            net.nod[cj * gw + ci].push(i as u32);
        }
        net
    }

    /// A key for edge `e` that does not hang on its number: from where its ends and its middle
    /// are, to the decimetre. Whatever is placed along an edge by chance (the side a lamp stands,
    /// bins and postboxes, the cars at the kerb, the houses' kinds) draws on this, so that a road
    /// added or taken away elsewhere, which numbers the edges afresh, moves nothing here
    /// (`town::graph::tests`, `placement_is_stable_under_a_far_road`).
    pub fn ekey(&self, e: u32) -> i32 {
        // (a plot of a named place's site stands on no edge: `u32::MAX`)
        let Some(ed) = self.edges.get(e as usize) else { return e as i32 };
        let (a, m, b) = (pkey(ed.pts[0]), pkey(ed.pts[ed.pts.len() / 2]), pkey(ed.pts[ed.pts.len() - 1]));
        crate::math::hash(a ^ m.rotate_left(13), b, 0x0e06_e5a1) as i32
    }

    /// The same for a junction: from where it is.
    pub fn nkey(&self, n: u32) -> i32 {
        let nd = &self.nodes[n as usize];
        pkey([nd.x, nd.z])
    }

    /// The same for a plot: from where its front is and which way it looks.
    pub fn plot_key(&self, i: u32) -> i32 {
        let p = &self.plots[i as usize];
        crate::math::hash(pkey([p.x, p.z]), pkey([p.nx * 10.0, p.nz * 10.0]), 0x0e06_e5a3) as i32
    }

    /// The same for a named place: from its name, not where it comes in the file.
    pub fn place_key(&self, k: usize) -> i32 {
        layout::name_key(&self.layout.places[k].name)
    }

    fn cell(&self, x: f32, z: f32) -> (usize, usize) {
        ((((x - self.gx0) / GRID).floor().max(0.0) as usize).min(self.gw - 1), (((z - self.gz0) / GRID).floor().max(0.0) as usize).min(self.gh - 1))
    }

    /// The extent of the network: (x0, z0, x1, z1).
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        (self.gx0, self.gz0, self.gx0 + self.gw as f32 * GRID, self.gz0 + self.gh as f32 * GRID)
    }

    /// The nearest edge within `max` metres that passes `keep`.
    pub fn nearest_where(&self, x: f32, z: f32, max: f32, keep: impl Fn(u32, &Edge) -> bool) -> Option<Hit> {
        let p = [x, z];
        let (i0, j0) = self.cell(x - max, z - max);
        let (i1, j1) = self.cell(x + max, z + max);
        let mut best: Option<(f32, u32, u16, f32)> = None;
        for j in j0..=j1 {
            for i in i0..=i1 {
                for &(e, k) in &self.seg[j * self.gw + i] {
                    let ed = &self.edges[e as usize];
                    let (d, t) = seg_dist(p, ed.pts[k as usize], ed.pts[k as usize + 1]);
                    if d <= max && best.map_or(true, |b| d < b.0) && keep(e, ed) {
                        best = Some((d, e, k, t));
                    }
                }
            }
        }
        best.map(|(d, e, k, t)| {
            let ed = &self.edges[e as usize];
            let (a, b) = (ed.pts[k as usize], ed.pts[k as usize + 1]);
            let dir = unit(sub(b, a));
            let off = dot(sub(p, lerp(a, b, t)), left(dir));
            Hit { edge: e, s: ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * t, off, d }
        })
    }

    /// Calls `f(edge, segment)` for every edge segment that may come within `r` of a point.
    pub fn segs_near(&self, x: f32, z: f32, r: f32, mut f: impl FnMut(u32, u16)) {
        let (i0, j0) = self.cell(x - r, z - r);
        let (i1, j1) = self.cell(x + r, z + r);
        for j in j0..=j1 {
            for i in i0..=i1 {
                for &(e, k) in &self.seg[j * self.gw + i] {
                    f(e, k);
                }
            }
        }
    }

    pub fn nodes_near(&self, x: f32, z: f32, r: f32, mut f: impl FnMut(u32)) {
        let (i0, j0) = self.cell(x - r, z - r);
        let (i1, j1) = self.cell(x + r, z + r);
        for j in j0..=j1 {
            for i in i0..=i1 {
                for &n in &self.nod[j * self.gw + i] {
                    f(n);
                }
            }
        }
    }

    pub fn nearest(&self, x: f32, z: f32, max: f32) -> Option<Hit> {
        self.nearest_where(x, z, max, |_, _| true)
    }

    /// Edges with any part in the rectangle, in order of index.
    pub fn edges_in(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<u32> {
        let (i0, j0) = self.cell(x0, z0);
        let (i1, j1) = self.cell(x1, z1);
        let mut v: Vec<u32> = vec![];
        for j in j0..=j1 {
            for i in i0..=i1 {
                v.extend(self.seg[j * self.gw + i].iter().map(|s| s.0));
            }
        }
        v.sort_unstable();
        v.dedup();
        v
    }

    pub fn nodes_in(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<u32> {
        let (i0, j0) = self.cell(x0, z0);
        let (i1, j1) = self.cell(x1, z1);
        let mut v: Vec<u32> = vec![];
        for j in j0..=j1 {
            for i in i0..=i1 {
                v.extend(self.nod[j * self.gw + i].iter().filter(|n| {
                    let n = &self.nodes[**n as usize];
                    n.x >= x0 && n.x <= x1 && n.z >= z0 && n.z <= z1
                }));
            }
        }
        v.sort_unstable();
        v
    }

    pub fn nearest_node(&self, x: f32, z: f32, max: f32) -> Option<u32> {
        let (i0, j0) = self.cell(x - max, z - max);
        let (i1, j1) = self.cell(x + max, z + max);
        let mut best = None;
        for j in j0..=j1 {
            for i in i0..=i1 {
                for &n in &self.nod[j * self.gw + i] {
                    let d = (self.nodes[n as usize].x - x).hypot(self.nodes[n as usize].z - z);
                    if d <= max && best.map_or(true, |b: (f32, u32)| d < b.0) {
                        best = Some((d, n));
                    }
                }
            }
        }
        best.map(|b| b.1)
    }

    /// The junctions a vehicle may drive to from junction `i` (at most four, as the lattice
    /// had), each as (node, 0): the simulation's junction pairs with the second number unused.
    pub fn drive_neighbors(&self, i: i32) -> ([(i32, i32); 4], usize) {
        let mut out = [(i, 0); 4];
        let mut k = 0;
        let node = &self.nodes[(i.max(0) as usize).min(self.nodes.len() - 1)];
        for &(e, at_b) in &node.out {
            let ed = &self.edges[e as usize];
            if k < 4 && ed.class.traffic() && !(ed.oneway && at_b) {
                out[k] = (ed.other(i as u32) as i32, 0);
                k += 1;
            }
        }
        (out, k.max(1))
    }

    /// The nearest junction that traffic can drive away from, however far.
    pub fn nearest_junction(&self, x: f32, z: f32) -> u32 {
        let ok = |n: u32| self.nodes[n as usize].out.iter().any(|o| self.edges[o.0 as usize].class.traffic());
        for r in [60.0f32, 160.0, 420.0, 1200.0] {
            let mut best: Option<(f32, u32)> = None;
            self.nodes_near(x, z, r, |n| {
                let d = (self.nodes[n as usize].x - x).hypot(self.nodes[n as usize].z - z);
                if d <= r && ok(n) && best.map_or(true, |b| d < b.0) {
                    best = Some((d, n));
                }
            });
            if let Some(b) = best {
                return b.1;
            }
        }
        (0..self.nodes.len() as u32).filter(|n| ok(*n)).min_by(|a, b| (self.nodes[*a as usize].x - x).hypot(self.nodes[*a as usize].z - z).total_cmp(&(self.nodes[*b as usize].x - x).hypot(self.nodes[*b as usize].z - z))).unwrap_or(0)
    }

    /// The edge joining two nodes (there is never more than one).
    pub fn edge_between(&self, a: u32, b: u32) -> Option<u32> {
        self.nodes[a as usize].out.iter().map(|o| o.0).find(|e| self.edges[*e as usize].other(a) == b)
    }

    /// The centre of the lane for traffic going from `a` to `b` (`fwd`) or back, `s` metres from
    /// `a`, and the heading of that traffic (0 faces +z, as everywhere in the game). Traffic
    /// keeps left.
    pub fn lane(&self, e: u32, s: f32, fwd: bool) -> (P, f32) {
        let ed = &self.edges[e as usize];
        let (p, d) = ed.at(s);
        let d = if fwd { d } else { mul(d, -1.0) };
        (add(p, mul(left(d), ed.class.lane())), d[0].atan2(d[1]))
    }

    /// The path of a vehicle through junction `n`, arriving on edge `from` and leaving on edge
    /// `to`: from the end of its lane on the one to the start of its lane on the other, as a
    /// curve of points about two metres apart. Round a roundabout it goes clockwise.
    pub fn turn(&self, n: u32, from: u32, to: u32) -> Vec<P> {
        self.turn_back(n, from, to, 0.0)
    }

    /// How far back from a bend each lane leaves off for the curve through it: where two roads
    /// simply join end to end (a node of two, no junction drawn: `town::graph` `node_surface`)
    /// the lanes run right up to the joint, and through a sharp one, Dorman Street turning into
    /// Lowther Street at a right angle, the curve between them was a quarter circle under three
    /// metres across: no car could hold it, and cars ran wide into the other lane and into each
    /// other there, crashed and panicked (P24). The curve is eased to a radius of 9 m (less where
    /// the roads are too short for it). None at a junction of three or more, whose arms are cut
    /// back for their corners already.
    pub fn bend_back(&self, n: u32, from: u32, to: u32) -> f32 {
        let node = &self.nodes[n as usize];
        if node.out.len() != 2 || node.r > 0.0 || from == to {
            return 0.0;
        }
        let way = |e: u32, arriving: bool| -> P {
            let ed = &self.edges[e as usize];
            let at_b = ed.b == n;
            let (_, d) = ed.at(if at_b { ed.len - ed.tb } else { ed.ta });
            if at_b == arriving { d } else { mul(d, -1.0) }
        };
        let (d0, d1) = (way(from, true), way(to, false));
        let turn = dot(d0, d1).clamp(-1.0, 1.0).acos();
        if turn < 0.2 {
            return 0.0;
        }
        let room = |e: u32| {
            let ed = &self.edges[e as usize];
            (ed.len - ed.ta - ed.tb) * 0.4
        };
        (9.0 * (turn * 0.5).tan()).min(room(from)).min(room(to)).min(20.0).max(0.0)
    }

    /// `turn`, with the lanes leaving off `back` metres short of the junction's mouth on either
    /// side (`bend_back`).
    pub fn turn_back(&self, n: u32, from: u32, to: u32, back: f32) -> Vec<P> {
        let node = &self.nodes[n as usize];
        let end = |e: u32, arriving: bool| -> (P, P) {
            let ed = &self.edges[e as usize];
            let at_b = ed.b == n;
            let s = if at_b { ed.len - ed.tb - back } else { ed.ta + back };
            let (p, d) = ed.at(s);
            // direction of travel: towards the node when arriving, away when leaving
            let d = if at_b == arriving { d } else { mul(d, -1.0) };
            (add(p, mul(left(d), ed.class.lane())), d)
        };
        let (p0, d0) = end(from, true);
        let (p1, d1) = end(to, false);
        let c = [node.x, node.z];
        let mut out = vec![p0];
        if node.kind == NodeKind::Roundabout && node.r > 6.0 {
            let rm = node.r - 3.6;
            let ang = |p: P| (p[1] - c[1]).atan2(p[0] - c[0]);
            let (a0, mut a1) = (ang(p0), ang(p1));
            while a1 <= a0 + 0.05 {
                a1 += TAU;
            }
            // join the circle a little after the entry and leave it a little before the exit
            let (a0, a1) = (a0 + 0.35, (a1 - 0.35).max(a0 + 0.4));
            let steps = (((a1 - a0) * rm) / 2.0).ceil().max(2.0) as usize;
            for k in 0..=steps {
                let a = a0 + (a1 - a0) * k as f32 / steps as f32;
                out.push([c[0] + a.cos() * rm, c[1] + a.sin() * rm]);
            }
        } else {
            // a quadratic curve whose corner is where the two lane lines cross
            let den = cross(d0, d1);
            let ctrl = if den.abs() > 0.15 {
                let t = cross(sub(p1, p0), d1) / den;
                let u = cross(sub(p1, p0), d0) / den;
                if t > 0.0 && u < 0.0 && t < 60.0 && u > -60.0 { add(p0, mul(d0, t)) } else { lerp(p0, p1, 0.5) }
            } else {
                lerp(p0, p1, 0.5)
            };
            let steps = ((dist(p0, ctrl) + dist(ctrl, p1)) / 2.0).ceil().max(2.0) as usize;
            for k in 1..steps {
                let t = k as f32 / steps as f32;
                out.push(lerp(lerp(p0, ctrl, t), lerp(ctrl, p1, t), t));
            }
        }
        out.push(p1);
        out
    }

    /// What a point stands on, and which edge that belongs to.
    pub fn surface(&self, x: f32, z: f32) -> (Surface, Option<Hit>) {
        // inside a junction everything out to the widest road's kerb is carriageway
        if let Some(n) = self.nearest_node(x, z, 26.0) {
            let node = &self.nodes[n as usize];
            let d = (node.x - x).hypot(node.z - z);
            if matches!(node.kind, NodeKind::Roundabout | NodeKind::Head) && d < node.r {
                let island = node.kind == NodeKind::Roundabout && d < node.r - 7.5;
                return (if island { Surface::Median } else { Surface::Carriageway }, None);
            }
        }
        let Some(h) = self.nearest(x, z, 22.0) else { return (Surface::Off, None) };
        (self.edges[h.edge as usize].class.band(h.off), Some(h))
    }

    /// The roads of a junction in the order its surface goes round it (`junction_rim`,
    /// `node_surface`): `Node::out`, clockwise by the way each road leaves over its first few
    /// metres, but out in the country, where those first metres and the ends of the roads'
    /// strips go round it in different orders, by the ends. (A lane that forks off a road at a
    /// shallow angle may leave on the one side of it and run on to the other: Leazes Gate off
    /// Moor Road, whose corners were drawn from the one side of the road to the other, across the
    /// road, and left a wedge of it bare.) Not where a dual carriageway runs through
    /// (`town::graph`'s `reservation` goes by `out`).
    pub fn round(&self, ni: u32) -> Vec<(u32, bool)> {
        let nd = &self.nodes[ni as usize];
        let c = [nd.x, nd.z];
        // (a road not cut back from the junction by its first few metres)
        let end = |&(e, at_b): &(u32, bool)| {
            let ed = &self.edges[e as usize];
            let t = (if at_b { ed.tb } else { ed.ta }).max((ed.len * 0.5).min(4.0));
            bearing(sub(ed.at(if at_b { ed.len - t } else { t }).0, c))
        };
        let ends: Vec<f32> = nd.out.iter().map(end).collect();
        let m = ends.len();
        let crossed = m >= 3 && (0..m).filter(|&k| ends[(k + 1) % m] < ends[k]).count() != 1;
        // (nor where a road with pavements comes in, at the edge of the town)
        let paved = nd.out.iter().any(|o| !matches!(self.edges[o.0 as usize].class, Class::A | Class::Lane | Class::Track | Class::Path));
        if !crossed || self.layout.district_at(c).is_some() || paved {
            return nd.out.clone();
        }
        let mut v = nd.out.clone();
        v.sort_by(|a, b| end(a).total_cmp(&end(b)));
        v
    }

    /// Out in the country, the line round the corner of junction `ni` between two of its roads
    /// that are one road (of one name and class) running on nearly straight through it, from
    /// the one (`a`, which end) to the other (`b`), `wa` out to
    /// the right of the first and `wb` to the left of the second: along the roads' own lines from
    /// the end of the first's strip to the middle and on to the end of the second's, as many
    /// points as a kerb's curve (`kerb_straight`). None otherwise. (Drawn straight from end to
    /// end, the kerb cut inside a road that bends through a junction, and the road's own edge
    /// was left as bare tarmac on the outside of the bend: Raven Howe Road at Viaduct Road.)
    pub(crate) fn corner_along(&self, ni: u32, a: (u32, bool), b: (u32, bool), wa: f32, wb: f32) -> Option<Vec<P>> {
        let nd = &self.nodes[ni as usize];
        if self.layout.district_at([nd.x, nd.z]).is_some() {
            return None;
        }
        // a point `d` metres from the middle along a road of the junction, `w` to the left of
        // the way it leaves
        let at = |(e, at_b): (u32, bool), d: f32, w: f32| {
            let ed = &self.edges[e as usize];
            let (p, dir) = ed.at(if at_b { ed.len - d } else { d });
            add(p, mul(left(if at_b { mul(dir, -1.0) } else { dir }), w))
        };
        let trim = |(e, at_b): (u32, bool)| {
            let ed = &self.edges[e as usize];
            if at_b { ed.tb } else { ed.ta }
        };
        let (ta, tb) = (trim(a), trim(b));
        let way = |o: (u32, bool), t: f32| unit(sub(at(o, t + 0.5, 0.0), at(o, t, 0.0)));
        let (ea, eb) = (&self.edges[a.0 as usize], &self.edges[b.0 as usize]);
        // (a road with no pavements out here: the corners of one with pavements are as in town)
        if ea.name != eb.name || ea.class != eb.class || !matches!(ea.class, Class::A | Class::Lane) || dot(way(a, ta), way(b, tb)) > -0.7 || ta + tb < 1.0 {
            return None;
        }
        let m = KERB_ARC + 3;
        Some(
            (0..m)
                .map(|i| {
                    let d = (ta + tb) * i as f32 / (m - 1) as f32;
                    if d <= ta { at(a, ta - d, -wa) } else { at(b, d - ta, wb) }
                })
                .collect(),
        )
    }

    /// The outline of the carriageway of a plain junction of three or more roads, or of a corner
    /// where two meet end to end (as `town::graph` surfaces it): round it clockwise, each arm's
    /// end from kerb to kerb and the kerb round the corner to the next. Empty for a roundabout, a
    /// turning head, a bend nearly straight on or an end.
    pub fn junction_rim(&self, ni: u32) -> Vec<P> {
        self.junction_rim_where(ni, |_| true)
    }

    /// The same, of the roads `keep` passes only (none if fewer than three): the junction of two
    /// streets and an alley is, to the traffic, a street running on.
    pub fn junction_rim_where(&self, ni: u32, keep: impl Fn(&Edge) -> bool) -> Vec<P> {
        let nd = &self.nodes[ni as usize];
        // (a corner of two roads end to end, cut back from it, is one too)
        let kept = nd.out.iter().filter(|o| keep(&self.edges[o.0 as usize])).count();
        let corner = nd.out.len() == 2 && kept == 2 && nd.out.iter().any(|&(e, at_b)| if at_b { self.edges[e as usize].tb } else { self.edges[e as usize].ta } > 0.0);
        if matches!(nd.kind, NodeKind::Roundabout | NodeKind::Head) || (kept < 3 && !corner) {
            return vec![];
        }
        let kept: Vec<(u32, bool)> = self.round(ni).into_iter().filter(|o| keep(&self.edges[o.0 as usize])).collect();
        let arms: Vec<(P, P, Class)> = kept
            .iter()
            .map(|&(e, at_b)| {
                let ed = &self.edges[e as usize];
                let (p, d) = ed.at(if at_b { ed.len - ed.tb } else { ed.ta });
                (p, if at_b { mul(d, -1.0) } else { d }, ed.class)
            })
            .collect();
        let mut rim = vec![];
        for k in 0..arms.len() {
            let ((pa, da, ca), (pb, db, cb)) = (arms[k], arms[(k + 1) % arms.len()]);
            let (ka, kb) = (add(pa, mul(left(da), -ca.half())), add(pb, mul(left(db), cb.half())));
            rim.push(add(pa, mul(left(da), ca.half())));
            let along = || self.corner_along(ni, kept[k], kept[(k + 1) % kept.len()], ca.half(), cb.half());
            rim.extend(kerb_fillet(ka, da, kb, db).or_else(along).unwrap_or_else(|| kerb_straight(ka, kb)));
        }
        rim
    }

    /// How far a point stands outside the roads near it: the least, over every edge within reach
    /// that `keep` passes, of its distance from the centre line less `width(class)` (the kerb is
    /// `Class::half`, the back of the pavement `Class::corridor`), and over every roundabout and
    /// turning head, of its distance from the outside of the circle. Negative: how far in. The
    /// central reservation of a dual carriageway and the island of a roundabout are not in the
    /// road. Edges that run over or under the point on a deck (`ground::Deck`) count like any
    /// other.
    pub fn clearance(&self, p: P, keep: impl Fn(&Edge) -> bool, width: impl Fn(Class) -> f32) -> f32 {
        // the nearest each edge comes, between its junctions (inside them, the junction's own
        // outline is the carriageway: a roundabout's ring, a plain junction's rim)
        let mut near: Vec<(u32, f32)> = vec![];
        self.segs_near(p[0], p[1], 30.0, |e, k| {
            let ed = &self.edges[e as usize];
            if keep(ed) {
                let (s0, s1) = (ed.cum[k as usize], ed.cum[k as usize + 1]);
                let (lo, hi) = (s0.max(ed.ta), s1.min(ed.len - ed.tb));
                if hi <= lo || s1 <= s0 {
                    return;
                }
                let (a, b) = (ed.pts[k as usize], ed.pts[k as usize + 1]);
                let (d, _) = seg_dist(p, lerp(a, b, (lo - s0) / (s1 - s0)), lerp(a, b, (hi - s0) / (s1 - s0)));
                match near.iter_mut().find(|n| n.0 == e) {
                    Some(n) => n.1 = n.1.min(d),
                    None => near.push((e, d)),
                }
            }
        });
        let mut best = 30.0f32;
        for (e, d) in near {
            let c = self.edges[e as usize].class;
            let (w, m) = (width(c), c.median());
            // on the reservation: as far from the carriageway either side
            best = best.min(if d < m && w > m { m - d } else { d - w });
        }
        self.nodes_near(p[0], p[1], 30.0, |ni| {
            let nd = &self.nodes[ni as usize];
            if !nd.out.iter().any(|o| keep(&self.edges[o.0 as usize])) {
                return;
            }
            if nd.r > 0.0 {
                let d = dist([nd.x, nd.z], p);
                let island = if nd.kind == NodeKind::Roundabout { nd.r - 7.5 } else { 0.0 };
                // (a turning head has its pavement round it: asked for the back of the road's
                // pavement, that is the head's edge; a site paved up to its tarmac lay over it)
                let c = self.edges[nd.out[0].0 as usize].class;
                let r = if nd.kind == NodeKind::Head && width(c) > c.half() + 0.01 { nd.r + HEAD_PAVE } else { nd.r };
                best = best.min(if d < island { island - d } else { d - r });
            } else if dist([nd.x, nd.z], p) < 40.0 {
                let rim = self.junction_rim_where(ni, &keep);
                if rim.len() >= 3 && poly_contains(&rim, p) {
                    best = best.min(-poly_dist(&rim, p));
                }
            }
        });
        best
    }

    pub fn name(&self, e: u32) -> &str {
        &self.names[self.edges[e as usize].name as usize]
    }

    pub(crate) fn index_plots(&mut self) {
        for (i, p) in self.plots.iter().enumerate() {
            let c = p.centre();
            let (ci, cj) = ((((c[0] - self.gx0) / GRID).floor().max(0.0) as usize).min(self.gw - 1), (((c[1] - self.gz0) / GRID).floor().max(0.0) as usize).min(self.gh - 1));
            self.plot[cj * self.gw + ci].push(i as u32);
        }
    }

    /// Plots whose middle is in the rectangle.
    pub fn plots_in(&self, x0: f32, z0: f32, x1: f32, z1: f32) -> Vec<u32> {
        let (i0, j0) = self.cell(x0, z0);
        let (i1, j1) = self.cell(x1, z1);
        let mut v = vec![];
        for j in j0..=j1 {
            for i in i0..=i1 {
                v.extend(self.plot[j * self.gw + i].iter().copied().filter(|k| {
                    let c = self.plots[*k as usize].centre();
                    c[0] >= x0 && c[0] < x1 && c[1] >= z0 && c[1] < z1
                }));
            }
        }
        v.sort_unstable();
        v
    }

    /// The shortest way from one node to another over roads that carry traffic (respecting
    /// one-way edges): the nodes in order, or `None` if there is no way.
    pub fn route(&self, from: u32, to: u32) -> Option<Vec<u32>> {
        self.route_where(from, to, |_| true)
    }

    /// The same, using only the edges `keep` allows.
    pub fn route_where(&self, from: u32, to: u32, keep: impl Fn(u32) -> bool) -> Option<Vec<u32>> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        let n = self.nodes.len();
        let mut dist_to = vec![f32::MAX; n];
        let mut prev = vec![u32::MAX; n];
        let mut heap = BinaryHeap::new();
        dist_to[from as usize] = 0.0;
        heap.push(Reverse((0u32, from)));
        while let Some(Reverse((dq, u))) = heap.pop() {
            if u == to {
                break;
            }
            if dq as f32 / 16.0 > dist_to[u as usize] + 0.1 {
                continue;
            }
            for &(e, at_b) in &self.nodes[u as usize].out {
                let ed = &self.edges[e as usize];
                if !ed.class.traffic() || (ed.oneway && at_b) || !keep(e) {
                    continue;
                }
                let v = ed.other(u);
                let nd = dist_to[u as usize] + ed.len / ed.class.speed().max(1.0);
                if nd < dist_to[v as usize] {
                    dist_to[v as usize] = nd;
                    prev[v as usize] = u;
                    heap.push(Reverse(((nd * 16.0) as u32, v)));
                }
            }
        }
        if prev[to as usize] == u32::MAX && from != to {
            return None;
        }
        let mut path = vec![to];
        let mut c = to;
        while c != from {
            c = prev[c as usize];
            path.push(c);
        }
        path.reverse();
        Some(path)
    }
}

/// The bearing of a direction for sorting round a junction: 0 north, growing clockwise on the map.
pub fn bearing(d: P) -> f32 {
    let a = d[0].atan2(-d[1]);
    if a < 0.0 { a + TAU } else { a }
}

/// Smallest angle between two headings.
pub fn angle_between(a: P, b: P) -> f32 {
    dot(unit(a), unit(b)).clamp(-1.0, 1.0).acos().min(PI)
}

/// The network of this build: `map/data/network.txt` and what the generators add to it.
/// Is this on a road's carriageway where traffic runs (a junction's included)?
pub fn on_carriageway(x: f32, z: f32) -> bool {
    let n = net();
    match n.surface(x, z) {
        (Surface::Carriageway | Surface::Median, Some(h)) => n.edges[h.edge as usize].class.traffic(),
        (Surface::Carriageway | Surface::Median, None) => true,
        _ => false,
    }
}

pub fn net() -> &'static Net {
    static N: OnceLock<Net> = OnceLock::new();
    N.get_or_init(|| {
        let text = include_str!("../data/network.txt");
        // (a test may put a line before the network, in a process of its own:
        // `town::graph::tests::placement_is_stable_under_a_far_road`, and chore_core's
        // `sim::parking::tests::kerb_cars_are_stable_under_a_far_road`)
        #[cfg(any(test, feature = "testkit"))]
        let text = &match std::env::var("CAG_TEST_NETWORK_BEFORE") {
            Ok(line) => format!("{line}\n{text}"),
            Err(_) => text.to_string(),
        };
        layout::build(text).unwrap_or_else(|e| panic!("the road network in map/data/network.txt does not load: {e}"))
    })
}

/// For the tests that put it before the network (`CAG_TEST_NETWORK_BEFORE`, in a process of
/// their own), so that every edge and junction is numbered afresh: a lane off the South Road
/// 2.6 km south of the town, beyond every tile of the town's tests and of the landmarks' tiles.
#[cfg(any(test, feature = "testkit"))]
pub const FAR_ROAD: &str = r#"road lane "Test Lane" : -40,2600 -300,2700 -560,2650"#;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_graph;
#[cfg(test)]
mod tests_height;
