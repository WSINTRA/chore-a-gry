//! The roads between the junctions: each edge's carriageway, verges, pavements, kerbs and
//! paint, its street lamps, and the kerbed ends of roads that stop.
use super::*;

/// One cross-section of a road: where its centre line is, which way is left, how high.
#[derive(Clone, Copy)]
pub(super) struct Sec {
    pub(super) p: P,
    pub(super) l: P,
    pub(super) y: f32,
    pub(super) s: f32,
}

impl Gen {
    pub(super) fn at(&self, s: &Sec, off: f32, dy: f32) -> V3 {
        v3(s.p[0] + s.l[0] * off, s.y + dy - self.lift, s.p[1] + s.l[1] * off)
    }

    /// A strip of road surface between two cross-sections, from offset `o0` to `o1` left of the
    /// centre line, `dy` above the road's profile.
    pub(super) fn ribbon(&mut self, t: usize, a: &Sec, b: &Sec, o0: f32, o1: f32, dy: f32) {
        let (tu, tv) = tile_m(t);
        let q = [self.at(a, o1, dy), self.at(a, o0, dy), self.at(b, o0, dy), self.at(b, o1, dy)];
        self.p.tex(t).quad(q, q.map(|v| (v.x / tu, v.z / tv)));
    }

    /// The same in a flat colour (paint).
    pub(super) fn stripe(&mut self, hex: u32, a: &Sec, b: &Sec, o0: f32, o1: f32) {
        let q = [self.at(a, o1, PAINT), self.at(a, o0, PAINT), self.at(b, o0, PAINT), self.at(b, o1, PAINT)];
        self.p.col(hex).quad(q, [(0.0, 0.0); 4]);
    }

    /// Kerb face at offset `o`, from the carriageway's skin up to `top`.
    pub(super) fn kerb(&mut self, a: &Sec, b: &Sec, o: f32, top: f32) {
        let q = [self.at(a, o, -0.05), self.at(b, o, -0.05), self.at(b, o, top), self.at(a, o, top)];
        self.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.3), (1.0, 0.3), (1.0, 0.0), (0.0, 0.0)]);
    }

    /// The back edge of a pavement at offset `o`: a face from its top down under the ground
    /// beside it, so that where that ground lies lower no gap shows under the pavement's edge.
    pub(super) fn skirt(&mut self, a: &Sec, b: &Sec, o: f32, top: f32) {
        let q = [self.at(a, o, -0.6), self.at(b, o, -0.6), self.at(b, o, top), self.at(a, o, top)];
        self.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.7), (1.0, 0.7), (1.0, 0.0), (0.0, 0.0)]);
    }

    /// A flat fan of triangles round `c` through `rim` (in clockwise order on the map).
    pub(super) fn fan(&mut self, t: usize, c: P, rim: &[P], y: f32, closed: bool) {
        let (tu, tv) = tile_m(t);
        let l = self.lift;
        let v = |p: P| v3(p[0], y - l, p[1]);
        let m = rim.len();
        let g = self.p.tex(t);
        for k in 0..if closed { m } else { m - 1 } {
            let (a, b) = (rim[k], rim[(k + 1) % m]);
            let q = [v(c), v(b), v(a), v(a)];
            g.quad_n(q, q.map(|p| (p.x / tu, p.z / tv)), [Vector3::y(); 4]);
        }
    }

    /// A flat four-sided patch (corners clockwise on the map).
    pub(super) fn patch(&mut self, t: usize, q: [P; 4], y: f32) {
        let (tu, tv) = tile_m(t);
        let l = self.lift;
        let v = [q[3], q[2], q[1], q[0]].map(|p| v3(p[0], y - l, p[1]));
        self.p.tex(t).quad_n(v, v.map(|p| (p.x / tu, p.z / tv)), [Vector3::y(); 4]);
    }

    /// A triangle of surface whose corners (clockwise on the map) are each at its own height.
    pub(super) fn tri_y(&mut self, t: usize, q: [(P, f32); 3]) {
        let (tu, tv) = tile_m(t);
        let l = self.lift;
        let v = [q[2], q[1], q[0], q[0]].map(|(p, y)| v3(p[0], y - l, p[1]));
        self.p.tex(t).quad_n(v, v.map(|p| (p.x / tu, p.z / tv)), [Vector3::y(); 4]);
    }

    /// An upright face from `a` to `b` on the map, its foot and head at the heights given at
    /// each end; seen from both sides.
    pub(super) fn upright(&mut self, t: usize, a: P, b: P, foot: (f32, f32), head: (f32, f32)) {
        let l = self.lift;
        let (tu, tv) = tile_m(t);
        let len = dist(a, b);
        let q = [v3(a[0], foot.0 - l, a[1]), v3(b[0], foot.1 - l, b[1]), v3(b[0], head.1 - l, b[1]), v3(a[0], head.0 - l, a[1])];
        let uv = [(0.0, (head.0 - foot.0) / tv), (len / tu, (head.1 - foot.1) / tv), (len / tu, 0.0), (0.0, 0.0)];
        self.p.tex(t).quad2(q, uv);
        self.p.tex(t).quad2([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]]);
    }

    pub(super) fn disc_paint(&mut self, hex: u32, c: P, r: f32, y: f32) {
        let l = self.lift;
        let g = self.p.col(hex);
        for k in 0..10 {
            let (a, b) = (k as f32 * TAU / 10.0, (k + 1) as f32 * TAU / 10.0);
            let q = [v3(c[0], y - l, c[1]), v3(c[0] + b.cos() * r, y - l, c[1] + b.sin() * r), v3(c[0] + a.cos() * r, y - l, c[1] + a.sin() * r), v3(c[0] + a.cos() * r, y - l, c[1] + a.sin() * r)];
            g.quad_n(q, [(0.0, 0.0); 4], [Vector3::y(); 4]);
        }
    }
}

/// The cross-sections of an edge near a tile: its points from `ta` to `len - tb` that are within
/// reach of the tile, with the two trimmed ends exact.
pub(super) fn sections(n: &Net, gr: &ground::Ground, e: u32, x0: f32, z0: f32) -> Vec<Sec> {
    let ed = &n.edges[e as usize];
    let m = ed.pts.len();
    let near = |p: P| p[0] > x0 - 12.0 && p[0] < x0 + CELL + 12.0 && p[1] > z0 - 12.0 && p[1] < z0 + CELL + 12.0;
    let (Some(k0), Some(k1)) = ((0..m).find(|k| near(ed.pts[*k])), (0..m).rev().find(|k| near(ed.pts[*k]))) else { return vec![] };
    // (into a turning head, only to where its kerbs meet the head's: `head_kerb` goes on)
    let (lo, hi) = strip(n, e);
    let sec = |s: f32| end_sec(n, gr, e, s);
    let mut out = vec![];
    for k in k0.saturating_sub(1)..=(k1 + 1).min(m - 1) {
        if !knot_in(n, e, k) {
            continue;
        }
        if out.is_empty() && k > 0 && ed.cum[k - 1] <= lo + 0.05 {
            out.push(sec(lo));
        }
        out.push(knot_sec(n, gr, e, k));
        if k + 1 < m && ed.cum[k + 1] >= hi - 0.05 {
            out.push(sec(hi));
        }
    }
    // (a strip too short to have a point of the road in it, between two junctions a few metres
    // apart: its two ends. Looked for only after the first point near the tile, the 1.3 m of
    // Bank Top between Whelk Street and Tide Row, all of it near, was stood on and not drawn)
    let j = ed.cum.partition_point(|c| *c < hi - 0.05);
    if out.is_empty() && hi > lo && j > 0 && j < m && ed.cum[j - 1] <= lo + 0.05 && (near(ed.pts[j - 1]) || near(ed.pts[j])) {
        out.push(sec(lo));
        out.push(sec(hi));
    }
    out
}

/// Is an edge's point `k` one its strips are laid through (not at or by either end of them)?
fn knot_in(n: &Net, e: u32, k: usize) -> bool {
    let (lo, hi) = strip(n, e);
    let s = n.edges[e as usize].cum[k];
    s > lo + 0.05 && s < hi - 0.05
}

/// The cross-section through an edge's point `k`: the normal there is square to the line through
/// its neighbours, so strips mitre.
fn knot_sec(n: &Net, gr: &ground::Ground, e: u32, k: usize) -> Sec {
    let ed = &n.edges[e as usize];
    let m = ed.pts.len();
    let d = unit(sub(ed.pts[(k + 1).min(m - 1)], ed.pts[k.saturating_sub(1)]));
    Sec { p: ed.pts[k], l: left(d), y: gr.ys[e as usize][k], s: ed.cum[k] }
}

/// The cross-section square to an edge `s` metres along it (where its strips end).
fn end_sec(n: &Net, gr: &ground::Ground, e: u32, s: f32) -> Sec {
    let (p, d) = n.edges[e as usize].at(s);
    Sec { p, l: left(d), y: gr.profile(n, e, s), s }
}

/// Where along an edge its own strips run (`sections`), from the end of the one junction's
/// surface to the start of the other's: into a turning head only as far as its kerbs meet the
/// head's (`head_kerb` goes on).
pub(super) fn strip(n: &Net, e: u32) -> (f32, f32) {
    let ed = &n.edges[e as usize];
    let cut = |ni: u32| {
        let nd = &n.nodes[ni as usize];
        if nd.kind == NodeKind::Head { head_cut(nd.r, ed.class).min(ed.len * 0.45) } else { 0.0 }
    };
    (ed.ta.max(cut(ed.a)), ed.len - ed.tb.max(cut(ed.b)))
}

/// The two cross-sections `sections` lays a piece of an edge's strips between about a point
/// `along` metres along it (within the strip): the points of the edge either side of it, or the
/// strip's ends.
pub(super) fn stretch(n: &Net, gr: &ground::Ground, e: u32, along: f32) -> (Sec, Sec) {
    let ed = &n.edges[e as usize];
    let (lo, hi) = strip(n, e);
    let k = ed.cum.partition_point(|c| *c <= along);
    let a = (0..k).rev().find(|&i| knot_in(n, e, i) && ed.cum[i] <= along).map_or_else(|| end_sec(n, gr, e, lo), |i| knot_sec(n, gr, e, i));
    let b = (k..ed.pts.len()).find(|&i| knot_in(n, e, i)).map_or_else(|| end_sec(n, gr, e, hi), |i| knot_sec(n, gr, e, i));
    (a, b)
}

/// What `f` finds on the piece of an edge's strips about a point `along` metres along it
/// (`stretch`), or else, by a bend, where the pieces' mitred ends and the nearest point on the
/// road's line part, on the piece before or after it.
pub(super) fn on_stretches(n: &Net, gr: &ground::Ground, e: u32, along: f32, f: impl Fn(&Sec, &Sec) -> Option<f32>) -> Option<f32> {
    let (lo, hi) = strip(n, e);
    let (a, b) = stretch(n, gr, e, along);
    f(&a, &b)
        .or_else(|| (a.s > lo).then(|| stretch(n, gr, e, a.s - 0.01)).and_then(|(c, d)| f(&c, &d)))
        .or_else(|| (b.s < hi).then(|| stretch(n, gr, e, b.s + 0.01)).and_then(|(c, d)| f(&c, &d)))
}

/// Where across a road `edge_surface` lays a band of it (`Class::band`), on the side `side` (1
/// left, -1 right) for those it lays each side: from, to, left of the centre line.
pub(super) fn band_span(c: Class, band: Surface, side: f32) -> (f32, f32) {
    let (half, verge, med) = (c.half(), c.verge(), c.median());
    let (o0, o1) = match band {
        Surface::Median => (-med, med),
        Surface::Carriageway if c == Class::Dual => (side * med, side * half),
        Surface::Carriageway => (-half, half),
        Surface::Verge => (side * half, side * (half + verge)),
        _ => (side * (half + verge), side * c.corridor()),
    };
    (o0.min(o1), o0.max(o1))
}

/// The height a strip laid between two cross-sections from offset `o0` to `o1` (as `ribbon`
/// lays it, `dy` over them) has at a point, if the point is on it.
pub(super) fn ribbon_y(a: &Sec, b: &Sec, o0: f32, o1: f32, dy: f32, x: f32, z: f32) -> Option<f32> {
    // (x, z, y) of the corners, in `ribbon`'s order, and its two triangles (`Geo::quad_n`)
    let at = |s: &Sec, o: f32| (s.p[0] + s.l[0] * o, s.p[1] + s.l[1] * o, s.y + dy);
    let q = [at(a, o1), at(a, o0), at(b, o0), at(b, o1)];
    for [i, j, k] in [[0, 1, 2], [0, 2, 3]] {
        let (p, u, v) = (q[i], q[j], q[k]);
        let det = (u.0 - p.0) * (v.1 - p.1) - (v.0 - p.0) * (u.1 - p.1);
        if det.abs() < 1e-9 {
            continue;
        }
        let s = ((x - p.0) * (v.1 - p.1) - (v.0 - p.0) * (z - p.1)) / det;
        let t = ((u.0 - p.0) * (z - p.1) - (x - p.0) * (u.1 - p.1)) / det;
        if s >= -1e-4 && t >= -1e-4 && s + t <= 1.0 + 1e-4 {
            return Some(p.2 + (u.2 - p.2) * s + (v.2 - p.2) * t);
        }
    }
    None
}

/// A town road's pavement and a kerb under it: how high its top is laid over the road's profile.
pub(super) const PAVE_TOP: f32 = PAVE_Y + SKIN;

/// How high over its profile `edge_surface` lays each band across a road of class `c` (a lane's
/// verge, a dual carriageway's reservation ...), and so where people and wheels stand on it
/// (`road_top`); `None` where it lays nothing of its own: the pavements of the roads that have
/// none drawn (`paved`), and all of a footpath, whose surfaces are its own (`path_surface`).
pub(super) fn band_top(c: Class, s: Surface, paved: bool) -> Option<f32> {
    match (c, s) {
        (Class::Path, _) => None,
        (_, Surface::Carriageway) => Some(SKIN),
        (Class::Dual, Surface::Median) => Some(0.16),
        (Class::Estate, Surface::Verge) => Some(PAVE_TOP),
        (Class::Alley | Class::Track, Surface::Verge) => None,
        (_, Surface::Verge) => Some(0.03),
        (Class::Dual | Class::Alley | Class::Track, _) => None,
        (_, Surface::Pavement) if paved => Some(PAVE_TOP),
        _ => None,
    }
}

/// Whether a road's pavements are drawn where its stretch's middle is `mid`: in the town, and
/// out of it on all but the A roads.
pub(super) fn edge_paved(n: &Net, c: Class, mid: P) -> bool {
    c.pavement() > 0.0 && (in_town(n, mid) || !matches!(c, Class::A))
}

pub(super) fn in_town(n: &Net, p: P) -> bool {
    n.layout.district_at(p).is_some()
}

/// How far from the middle of a road its street lamps stand.
pub fn lamp_off(c: Class) -> f32 {
    if c == Class::Dual { c.half() + 1.2 } else { c.half() + c.verge() + 0.5 }
}

/// Where the lit street lamps of an edge stand: how far along it, and on which side
/// (`lamp_columns`); none on an unadopted road, whose columns have no heads yet. The near tile
/// (`edge_surface`), the far stand-in (`far_tile`) and the kerb cars all go by these.
pub fn lamp_spots(n: &Net, e: u32) -> Vec<(f32, f32)> {
    if n.edges[e as usize].unadopted {
        return vec![];
    }
    lamp_columns(n, e)
}

/// Where the lamp columns of an edge stand, lit or not: about every 30 m, on alternate sides,
/// and at least one on every stretch between junctions (they used to be every fifth place of the
/// parked cars' 6 m, counted afresh from each junction, so a terrace grid's 40-odd-metre
/// stretches, and the main roads through it, the Coast Road among them, had none at all and lay
/// dark between the lamps of the side streets); where the road runs through the town or houses
/// stand along it on either hand, all along a dual carriageway, and all along an unadopted
/// estate road (stood ready for their heads).
pub fn lamp_columns(n: &Net, e: u32) -> Vec<(f32, f32)> {
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let lit = ed.len - ed.ta - ed.tb - 10.0;
    if lit <= 0.0 {
        return vec![];
    }
    let he = hash(n.ekey(e), 9, 501);
    let reach = lamp_off(c) + c.pavement() + 10.0;
    let count = ((lit + 10.0) / 30.0).round().max(1.0) as u32;
    (0..count)
        .filter_map(|i| {
            let at = ed.ta + 5.0 + lit * (i as f32 + 0.5) / count as f32;
            let (p, d) = ed.at(at);
            let l = left(d);
            let built = |k: f32| in_town(n, add(p, mul(l, k * reach)));
            if !(c == Class::Dual || ed.unadopted || in_town(n, p) || built(1.0) || built(-1.0)) {
                return None;
            }
            // on the side the count gives it, or the other if that one stands in another road
            // by a junction (the sides hung on the edge's number, and a road added anywhere in
            // the network moved one onto Seam Row's kerb); neither, none
            let side = if (i + he) % 2 == 0 { 1.0 } else { -1.0 };
            [side, -side].into_iter().find(|s| super::signs::off_carriageway(n, add(p, mul(l, s * lamp_off(c))), 0.2)).map(|s| (at, s))
        })
        .collect()
}

/// One edge being surfaced in the tile at (`x0`, `z0`): what the parts of `edge_surface` all need
/// of it.
#[derive(Clone, Copy)]
struct RoadEdge<'a> {
    n: &'a Net,
    gr: &'a ground::Ground,
    e: u32,
    ed: &'a roads::Edge,
    x0: f32,
    z0: f32,
    c: Class,
    half: f32,
    /// Its length between the junctions it is trimmed back from.
    run: f32,
    he: u32,
}

impl RoadEdge<'_> {
    /// The road's section `s` along it.
    fn sec_at(&self, s: f32) -> Sec {
        let (p, d) = self.ed.at(s);
        Sec { p, l: left(d), y: self.gr.profile(self.n, self.e, s), s }
    }
}

/// The surface, kerbs, markings, lamps and bins of the stretches of one edge whose
/// middle is in the tile.
pub(super) fn edge_surface(g: &mut Gen, n: &Net, gr: &ground::Ground, e: u32, x0: f32, z0: f32) {
    let ed = &n.edges[e as usize];
    let secs = sections(n, gr, e, x0, z0);
    let c = ed.class;
    let (half, verge, med) = (c.half(), c.verge(), c.median());
    let he = hash(n.ekey(e), 9, 501);
    let run = ed.len - ed.ta - ed.tb;
    let r = RoadEdge { n, gr, e, ed, x0, z0, c, half, run, he };
    // the level crossings on it: the lines along the road stop short of the stop lines and start
    // again beyond them (`town/lxing.rs` paints the stop lines and lays the panels)
    let lx: Vec<(f32, f32)> = crate::roads::signals::crossings().iter().filter(|c| c.e == e).map(|c| (c.s, c.barrier_back() + 1.8)).collect();
    let unmarked = |s: f32| lx.iter().any(|&(cs, r)| (s - cs).abs() < r);
    for w in secs.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let mid = lerp(a.p, b.p, 0.5);
        if !inside(x0, z0, mid) {
            continue;
        }
        // (an unadopted road has no lines at all until its wearing course goes down)
        let bare = ed.unadopted || unmarked(a.s) || unmarked(b.s);
        let dash = |period: f32, on: f32| !bare && ((a.s + b.s) * 0.5).rem_euclid(period) < on;
        layers::mark(g, Layer::Carriageway);
        match c {
            Class::Dual => {
                // (on a bridge the reservation and the verges are concrete)
                let green = if gr.on_span(e, (a.s + b.s) * 0.5) || gr.over_beck(e, (a.s + b.s) * 0.5) { T_CONCRETE } else { T_GRASS };
                g.ribbon(green, a, b, -med, med, 0.16);
                for s in [-1.0f32, 1.0] {
                    g.ribbon(T_TARMAC, a, b, (s * med).min(s * half), (s * med).max(s * half), SKIN);
                    g.kerb(a, b, s * med, 0.16);
                    layers::mark(g, Layer::Pavements);
                    g.ribbon(green, a, b, (s * half).min(s * (half + verge)), (s * half).max(s * (half + verge)), 0.03);
                    layers::mark(g, Layer::Carriageway);
                    // edge lines and lane dashes
                    for o in [med + 0.35, half - 0.35] {
                        g.stripe(WHITE, a, b, s * o - 0.07, s * o + 0.07);
                    }
                    if dash(12.0, 4.0) {
                        let o = s * (med + half) * 0.5;
                        g.stripe(WHITE, a, b, o - 0.07, o + 0.07);
                    }
                }
            }
            Class::Alley => g.ribbon(T_COBBLE, a, b, -half, half, SKIN),
            // an unmade track: peaty mud, shingle and a tussock or two (in pasture's meadow grass
            // it read as a glowing lime ribbon across the moor, and grew the grass of a field)
            // (a hair under the carriageway of a bigger road it lies over, which shows there:
            // where a track forks off a road at a shallow angle the two were laid at one height
            // and fought, a saw of mud along the tarmac: Beacon Lane beside South Road)
            Class::Track => {
                let under = super::forks::margin(n, e, mid, &|ed| ed.class.rank() < c.rank()) < half;
                g.ribbon(T_BANK, a, b, -half, half, if under { SKIN - 0.012 } else { SKIN })
            }
            // on a hill (The Quarry): a worn 1990s scar, and rough steps up one called `... Steps`
            Class::Path if hill_cover(lerp(a.p, b.p, 0.5)).is_some() => hill_path_surface(g, a, b, half, n.name(e).ends_with("Steps")),
            Class::Path => path_surface(g, a, b, half),
            _ => kerbed_stretch(g, &r, a, b, bare),
        }
    }
    if secs.len() < 2 {
        return;
    }
    layers::mark(g, Layer::Carriageway);
    let sec_at = |s: f32| r.sec_at(s);
    give_way_lines(g, &r);
    // its speed humps, if its street has them (`roads::humps`, `graph/humps.rs`)
    super::humps::edge_humps(g, n, gr, e, x0, z0);
    layers::mark(g, Layer::Carriageway);
    let town_class = matches!(c, Class::Main | Class::Street | Class::Estate | Class::Terrace) || c == Class::Dual;
    // a zebra crossing with its beacons on the longer streets, here and there
    let zs = ed.ta + run * 0.5;
    let zebra = !ed.unadopted && matches!(c, Class::Main | Class::Street) && run > 70.0 && he % 3 == 0 && !gr.on_span(e, zs) && !gr.over_beck(e, zs) && !lx.iter().any(|&(cs, r)| (zs - cs).abs() < r + 15.0);
    if zebra {
        let (sa, sb) = (sec_at(zs - 1.5), sec_at(zs + 1.5));
        if inside(x0, z0, sa.p) {
            let mut o = -(half - 0.7);
            while o < half - 0.9 {
                g.stripe(0xeeeeea, &sa, &sb, o, o + 0.6);
                o += 1.2;
            }
            layers::mark(g, Layer::Furniture);
            for s in [-1.0f32, 1.0] {
                let p = add(sa.p, mul(sa.l, s * (half + 0.7)));
                g.belisha(p[0], p[1]);
            }
        }
    }
    let stops = bus_stops(g, &r);
    // the street furniture of the edge: railings at the zebra, poles, cabinets, the bypass's
    // barrier, the signs before junctions (`town/furniture.rs`)
    let mut keep: Vec<(f32, f32)> = stops.iter().map(|b| (b.0 - 10.0, b.0 + 10.0)).collect();
    if zebra {
        keep.push((zs - 12.0, zs + 12.0));
    }
    layers::mark(g, Layer::Furniture);
    super::furniture::edge(g, n, gr, e, x0, z0, zebra.then_some(zs), &keep);
    if !town_class && c != Class::A {
        return;
    }
    lights(g, &r);
    bins(g, &r, zebra.then_some(zs), stops.first().map(|b| b.0));
}

/// One stretch (`a` to `b`) of a road with a carriageway between kerbs or verges: its bands
/// (`band_span`), and the lines down it unless it is `bare`.
fn kerbed_stretch(g: &mut Gen, r: &RoadEdge, a: &Sec, b: &Sec, bare: bool) {
    let RoadEdge { n, gr, e, ed, c, half, .. } = *r;
    let (verge, pave) = (c.verge(), c.pavement());
    let mid = lerp(a.p, b.p, 0.5);
    let dash = |period: f32, on: f32| !bare && ((a.s + b.s) * 0.5).rem_euclid(period) < on;
    let paved = edge_paved(n, c, mid);
    let top = |s: Surface| band_top(c, s, paved);
    let (o0, o1) = band_span(c, Surface::Carriageway, 1.0);
    // (an unadopted road is still its binder course)
    g.ribbon(if ed.unadopted { T_BINDER } else { T_TARMAC }, a, b, o0, o1, top(Surface::Carriageway).unwrap_or(SKIN));
    layers::mark(g, Layer::Pavements);
    for s in [-1.0f32, 1.0] {
        let (k0, k2) = (s * half, s * (half + verge + pave));
        if let (true, Some(up)) = (verge > 0.0, top(Surface::Verge)) {
            // an estate's verge is kerbed; a lane's or an A-road's is just the bank
            let green = if gr.on_span(e, (a.s + b.s) * 0.5) || gr.over_beck(e, (a.s + b.s) * 0.5) { T_CONCRETE } else { T_GRASS };
            let (o0, o1) = band_span(c, Surface::Verge, s);
            g.ribbon(green, a, b, o0, o1, up);
            if c == Class::Estate {
                g.kerb(a, b, k0, up);
            }
        }
        if let Some(up) = top(Surface::Pavement) {
            let (o0, o1) = band_span(c, Surface::Pavement, s);
            g.ribbon(T_PAVE, a, b, o0, o1, up);
            if verge == 0.0 {
                g.kerb(a, b, k0, up);
            }
            g.skirt(a, b, k2, up);
        }
    }
    layers::mark(g, Layer::Carriageway);
    match c {
        Class::A => {
            if dash(9.0, 6.0) {
                g.stripe(WHITE, a, b, -0.07, 0.07);
            }
            for o in [-(half - 0.25), half - 0.25] {
                edge_line(g, r, a, b, o);
            }
        }
        _ if bare => {}
        Class::Main => {
            // a hatched strip down the middle: two edge lines with thin diagonal bars
            // between them every three metres (they were solid blocks 1.5 m wide and
            // 4 m long, which read as oversized give-way bars at every junction)
            for o in [-0.8f32, 0.8] {
                g.stripe(WHITE, a, b, o - 0.06, o + 0.06);
            }
            let len = b.s - a.s;
            let mut s0 = (a.s / 3.0).ceil() * 3.0;
            while len > 0.1 && s0 + 1.45 <= b.s {
                let at = |s: f32| lerp_sec(a, b, (s - a.s) / len);
                let (p0, p1, p2, p3) = (at(s0), at(s0 + 0.2), at(s0 + 1.25), at(s0 + 1.45));
                let q = [g.at(&p2, 0.74, PAINT), g.at(&p0, -0.74, PAINT), g.at(&p1, -0.74, PAINT), g.at(&p3, 0.74, PAINT)];
                g.p.col(WHITE).quad(q, [(0.0, 0.0); 4]);
                s0 += 3.0;
            }
        }
        Class::Street | Class::Estate => {
            if dash(9.0, 3.0) {
                g.stripe(WHITE, a, b, -0.07, 0.07);
            }
        }
        _ => {}
    }
    // double yellows up to a junction on the streets that have a kerb to paint
    if !bare && matches!(c, Class::Main | Class::Street) && (a.s - ed.ta < 14.0 || ed.len - ed.tb - b.s < 14.0) && ed.ta + ed.tb > 0.0 {
        for s in [-1.0f32, 1.0] {
            for o in [half - 0.7, half - 0.45] {
                g.stripe(YELLOW, a, b, s * o - 0.05, s * o + 0.05);
            }
        }
    }
}

/// An A road's edge line `o` left of its centre line between two cross-sections: solid, but out
/// in the country broken (a metre on, a metre off) across the carriageway of a lesser road that
/// lies over it, as across the mouth of a lane that forks off at a shallow angle (it ran on
/// solid through the lane's tarmac, apart from its edge: Leazes Gate off Moor Road).
fn edge_line(g: &mut Gen, r: &RoadEdge, a: &Sec, b: &Sec, o: f32) {
    let RoadEdge { n, e, c, .. } = *r;
    if in_town(n, lerp(a.p, b.p, 0.5)) {
        g.stripe(WHITE, a, b, o - 0.05, o + 0.05);
        return;
    }
    let lesser = |ed: &roads::Edge| ed.class.traffic() && ed.class.rank() > c.rank();
    for (t0, t1, on) in super::forks::pieces(n, e, a, b, o, &lesser) {
        let (p, q) = (super::forks::sec_between(a, b, t0), super::forks::sec_between(a, b, t1));
        if !on {
            g.stripe(WHITE, &p, &q, o - 0.05, o + 0.05);
            continue;
        }
        let len = q.s - p.s;
        let mut s = (p.s / 2.0).floor() * 2.0;
        while len > 0.01 && s < q.s {
            let (s0, s1) = (s.max(p.s), (s + 1.0).min(q.s));
            if s1 > s0 + 0.05 {
                let (u, v) = (super::forks::sec_between(&p, &q, (s0 - p.s) / len), super::forks::sec_between(&p, &q, (s1 - p.s) / len));
                g.stripe(WHITE, &u, &v, o - 0.05, o + 0.05);
            }
            s += 2.0;
        }
    }
}

/// The lines across the road's two ends: a stop line at signals, give-way lines where it is the
/// lesser road at a junction or meets a roundabout.
fn give_way_lines(g: &mut Gen, r: &RoadEdge) {
    let RoadEdge { n, ed, x0, z0, c, half, .. } = *r;
    let sec_at = |s: f32| r.sec_at(s);
    // give-way lines where this road is the lesser one at a junction (or meets a roundabout)
    for (at_b, node) in [(false, ed.a), (true, ed.b)] {
        let nd = &n.nodes[node as usize];
        let trim = if at_b { ed.tb } else { ed.ta };
        if trim <= 0.0 || !c.traffic() || (ed.oneway && !at_b) || ed.unadopted {
            continue;
        }
        // at signals, a solid stop line across the approach lane just short of the mouth, where
        // the traffic waits for the green (`sim/graph.rs` `stop_line`)
        if nd.kind == NodeKind::Signals {
            let s = if at_b { ed.len - ed.tb - 1.2 } else { ed.ta + 1.2 };
            let (sa, sb) = (sec_at(s - 0.15), sec_at(s + 0.15));
            if inside(x0, z0, sa.p) {
                let side: f32 = if at_b { 1.0 } else { -1.0 };
                g.stripe(WHITE, &sa, &sb, (side * 0.15).min(side * (half - 0.3)), (side * 0.15).max(side * (half - 0.3)));
            }
            continue;
        }
        let best = nd.out.iter().map(|o| n.edges[o.0 as usize].class.rank()).min().unwrap_or(0);
        if nd.kind != NodeKind::Roundabout && c.rank() <= best {
            continue;
        }
        // across the mouth: a little back from the kerb line of the road it meets (the kerbs
        // curve away either side of it; at a roundabout it is where the lane ends)
        let s = if nd.kind == NodeKind::Roundabout { if at_b { ed.len - ed.tb - 0.6 } else { ed.ta + 0.6 } } else if at_b { ed.len - ed.mb - 0.9 } else { ed.ma + 0.9 };
        let (sa, sb) = (sec_at(s - 0.12), sec_at(s + 0.12));
        if !inside(x0, z0, sa.p) {
            continue;
        }
        // the approach lane is on the left of traffic arriving
        let side = if at_b { 1.0 } else { -1.0 };
        // (at a fork in the country, none of it on the other road's carriageway: a lane's mouth
        // there is still inside the road it leaves, and its give-way line lay across that
        // road, apart from the end of either, `forks::fork`)
        let fork = super::forks::fork(n, node);
        let mut o = 0.3;
        while o < half - 0.5 {
            let mid = add(lerp(sa.p, sb.p, 0.5), mul(sa.l, side * (o + 0.3)));
            if !(fork && super::forks::margin(n, r.e, mid, &|ed| ed.class.traffic()) < 0.0) {
                g.stripe(WHITE, &sa, &sb, (side * o).min(side * (o + 0.6)), (side * o).max(side * (o + 0.6)));
            }
            o += 0.9;
        }
    }
}

/// The bus stops on the road, each how far along it, on which side, and its routes; those in
/// the tile are built.
fn bus_stops(g: &mut Gen, r: &RoadEdge) -> Vec<(f32, f32, &'static str)> {
    let RoadEdge { n, e, ed, x0, z0, c, half, run, he, .. } = *r;
    let sec_at = |s: f32| r.sec_at(s);
    // bus stops: the 12 Circular's where its route puts them, and on the other main roads one
    // here and there for the routes out of town; the cage at the kerb, the shelter behind it, the
    // flag a little on, the way the bus goes
    let mut stops: Vec<(f32, f32, &str)> = crate::roads::bus::stops().filter(|b| b.spot.e == e).map(|b| (b.spot.s, b.spot.side, "12 Circular")).collect();
    // (and the 12's stops off its route: the one outside HMP North Sands)
    stops.extend(crate::roads::bus::out_stops().iter().filter(|b| b.0 == e).map(|b| (b.1, b.2, b.3)));
    if stops.is_empty() && c == Class::Main && run > 110.0 && (he >> 4) % 2 == 0 {
        stops.push((ed.ta + run * 0.28, 1.0, if (he >> 6) % 2 == 0 { "7 Moor Road - The Front" } else { "9 Langrigg - Howe Bank" }));
    }
    for &(s0, side, routes) in &stops {
        let (sa, sb) = (sec_at(s0 - 8.0), sec_at(s0 + 8.0));
        let m = sec_at(s0);
        if !inside(x0, z0, m.p) {
            continue;
        }
        layers::mark(g, Layer::Carriageway);
        for o in [half - 2.7, half - 0.3] {
            g.stripe(YELLOW, &sa, &sb, side * o - 0.06, side * o + 0.06);
        }
        layers::mark(g, Layer::Furniture);
        let pave = c.verge() + c.pavement();
        let p = add(m.p, mul(m.l, side * (half + c.verge() + (pave - c.verge()).max(2.6) * 0.65)));
        // the shelter's open front (local -z) looks at the road
        let f = mul(m.l, -side);
        // (the glass shelter in the town centre and on the Front, the open one out on the estates
        // and the terraces, by the works and in the country)
        let outer = !n.layout.district_at(p).is_some_and(|d| matches!(n.layout.districts[d].pattern, Pattern::Centre | Pattern::Front));
        g.bus_shelter(&F::free(p[0], p[1], -f[1], f[0]), 0.0, 0.0, outer);
        let q = sec_at(s0 + 3.6 * side);
        let q = add(q.p, mul(q.l, side * (half + c.verge() + 0.5)));
        g.bus_flag(&F::free(q[0], q[1], -f[1], f[0]), routes);
    }
    stops
}

/// What lights the road: the illuminations along the Front, the street lamps, and on an
/// unadopted road their bare columns among its ironwork.
fn lights(g: &mut Gen, r: &RoadEdge) {
    let RoadEdge { n, e, ed, x0, z0, c, .. } = *r;
    let sec_at = |s: f32| r.sec_at(s);
    // the illuminations along the Front: a post every 24 m on the sea side and a line of
    // coloured bulbs sagging between them (they glow a little by day, as the lamps do)
    if n.name(e) == "The Front" {
        for q in front_posts(n, e, x0, z0) {
            let y = ground_y(q[0], q[1]);
            g.p.col(0x2e4a3a).prism(&tr(q[0], y, q[1]), 0.08, 0.06, 6.9, 6, false);
        }
        for (q, y, hex) in front_bulbs(n, e, x0, z0) {
            g.p.col(0x202020).cuboid(v3(q[0], y + 0.2, q[1]), v3(0.03, 0.3, 0.03));
            g.p.lamp(hex).cuboid(v3(q[0], y, q[1]), v3(0.15, 0.2, 0.15));
        }
    }
    // the street lamps (`lamp_spots`), or on an unadopted road their bare columns
    for (at, side) in lamp_columns(n, e) {
        let m = sec_at(at);
        if inside(x0, z0, m.p) {
            let p = add(m.p, mul(m.l, side * lamp_off(c)));
            if ed.unadopted {
                g.lamp_column(p[0], p[1]);
            } else {
                // the lantern reaches back over the road; concrete columns on estates and terraces
                g.lamp_to(p[0], p[1], mul(m.l, -side), matches!(c, Class::Estate | Class::Terrace));
            }
        }
    }
    if ed.unadopted {
        ironwork(g, n, e, x0, z0, &sec_at);
    }
}

/// The bins and postboxes along the road in town, clear of its zebra crossing and its first
/// bus stop (each how far along it).
fn bins(g: &mut Gen, r: &RoadEdge, zebra: Option<f32>, bus: Option<f32>) {
    let RoadEdge { n, e, ed, x0, z0, c, half, .. } = *r;
    let (verge, pave) = (c.verge(), c.pavement());
    let sec_at = |s: f32| r.sec_at(s);
    // bins and postboxes: one place every few metres along, decided by hash
    let mut k = 0;
    let mut s = ed.ta + 5.0;
    while s < ed.len - ed.tb - 5.0 {
        let m = sec_at(s);
        let h = hash(n.ekey(e), k, 502);
        k += 1;
        s += 6.0;
        if !inside(x0, z0, m.p) {
            continue;
        }
        let town = in_town(n, m.p);
        if !town || ed.unadopted || zebra.is_some_and(|zs| (s - zs).abs() < 16.0) || bus.is_some_and(|bs| (s - bs).abs() < 18.0) {
            continue;
        }
        // (the cars at the kerb are the simulation's: `sim/parking.rs`)
        if pave > 0.0 && (h >> 12) % 100 < 5 {
            let side = if (h >> 20) % 2 == 0 { 1.0 } else { -1.0 };
            let p = add(m.p, mul(m.l, side * (half + verge + pave - 0.5)));
            let bins = [0x2f5a3a, 0x33363a, 0x5a4630, 0x2a4a7a];
            if (h >> 24) % 9 == 0 {
                g.prop(PropKind::Postbox, p[0], p[1], 0.0, 0xc01c1c);
            } else {
                g.prop(PropKind::Bin, p[0], p[1], 0.0, bins[((h >> 26) % 4) as usize]);
            }
        }
    }
}

/// How far the ironwork of an unadopted road stands proud of its binder course: the covers and
/// gullies are set at the level of the wearing course still to come.
pub(crate) const IRON_PROUD: f32 = 0.04;

/// Where the ironwork of an unadopted edge is set (`ironwork`): how far along it, how far left of
/// the centre line, and whether it is a gully grating at the kerb (else a manhole cover in the
/// middle of a lane). A cover every 30 m or so, alternating lanes, and a gully each side every
/// 20 m, from where its key puts the first.
pub(crate) fn iron_spots(n: &Net, e: u32) -> Vec<(f32, f32, bool)> {
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let (lo, hi) = (ed.ta + 3.0, ed.len - ed.tb - 3.0);
    let h = hash(n.ekey(e), 11, 505);
    let mut out = vec![];
    let mut s = lo + (h % 12) as f32;
    let mut k = 0;
    while s < hi {
        out.push((s, if (k + h) % 2 == 0 { 1.0 } else { -1.0 } * c.lane(), false));
        k += 1;
        s += 30.0;
    }
    let mut s = lo + ((h >> 8) % 8) as f32;
    while s < hi {
        for side in [-1.0f32, 1.0] {
            out.push((s, side * (c.half() - 0.3), true));
        }
        s += 20.0;
    }
    out
}

/// The ironwork of an unadopted road standing proud of its binder course: the manhole covers
/// down its lanes and the gully gratings at its kerbs, each a little iron slab with its frame
/// (`iron_spots`).
fn ironwork(g: &mut Gen, n: &Net, e: u32, x0: f32, z0: f32, sec_at: &dyn Fn(f32) -> Sec) {
    for (s, off, gully) in iron_spots(n, e) {
        let m = sec_at(s);
        let p = add(m.p, mul(m.l, off));
        if !inside(x0, z0, p) {
            continue;
        }
        // (a cover 0.7 m square; a gully grating 0.45 by 0.3, its long side along the kerb)
        let (along, across) = if gully { (0.45, 0.3) } else { (0.7, 0.7) };
        let d = [-m.l[1], m.l[0]];
        let yaw = d[0].atan2(d[1]);
        let rot = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), yaw).to_homogeneous();
        let top = m.y + SKIN + IRON_PROUD;
        // the frame, its top a centimetre under the lid's, and the lid
        g.p.col(0x3a3836).cuboid_m(&(tr(p[0], top - 0.06, p[1]) * rot), v3(across + 0.12, 0.1, along + 0.12), (1.0, 1.0, 1.0));
        g.p.col(if gully { 0x262624 } else { 0x4a4642 }).cuboid_m(&(tr(p[0], top - 0.04, p[1]) * rot), v3(across, 0.08, along), (1.0, 1.0, 1.0));
    }
}

/// A triangle of surface given in either order: put clockwise on the map (as `Gen::tri_y` wants
/// it, facing up).
pub(super) fn tri_up(g: &mut Gen, t: usize, q: [(P, f32); 3]) {
    let ((a, _), (b, _), (c, _)) = (q[0], q[1], q[2]);
    let cw = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0.0;
    g.tri_y(t, if cw { q } else { [q[0], q[2], q[1]] });
}

pub(crate) use crate::roads::head_cut;

/// The kerb and the pavement round a cul-de-sac's turning head, as a street has them: from where
/// the street's left kerb meets the head's circle, round the far side, to where its right kerb
/// does; a kerb face from the tarmac up to the pavement, the pavement (`roads::HEAD_PAVE` wide)
/// and the back edge down under the ground. At the mouth the pavement runs into the street's
/// own: the first and last of its outer points are the corners of the street's strips, which stop
/// there (`sections`). (It had no kerb at all: a ring of flags a step up from the tarmac with a
/// gap under it, and the street's pavements and verges ran on to the middle of the head.)
pub(super) fn head_kerb(g: &mut Gen, c: P, d: P, cl: Class, r: f32, y: f32, ys: (f32, f32)) {
    let l = left(d);
    let half = cl.half();
    let w = cl.corridor();
    let s = head_cut(r, cl);
    let phi = (half / r).clamp(-1.0, 1.0).asin();
    const STEPS: usize = 18;
    let at = |a: f32, rad: f32| add(c, add(mul(d, a.cos() * rad), mul(l, a.sin() * rad)));
    // the street's own height where its strips stop, either side, eased into the head's over the
    // first and last stretches (it met the street's pavement a step up or down)
    let y_at = |k: usize| match k {
        0 => ys.0,
        1 => (ys.0 + y) * 0.5,
        k if k == STEPS => ys.1,
        k if k + 1 == STEPS => (ys.1 + y) * 0.5,
        _ => y,
    };
    let lift = g.lift;
    let mut prev: Option<(P, P, f32)> = None;
    for k in 0..=STEPS {
        let a = phi + (TAU - 2.0 * phi) * k as f32 / STEPS as f32;
        let inner = at(a, r);
        let outer = match k {
            0 => add(c, add(mul(d, s), mul(l, w))),
            STEPS => add(c, add(mul(d, s), mul(l, -w))),
            _ => at(a, r + roads::HEAD_PAVE),
        };
        let yk = y_at(k);
        if let Some((pi, po, yp)) = prev {
            let (ta, tb) = (yp + PAVE_Y + SKIN, yk + PAVE_Y + SKIN);
            tri_up(g, T_PAVE, [(pi, ta), (po, ta), (outer, tb)]);
            tri_up(g, T_PAVE, [(pi, ta), (outer, tb), (inner, tb)]);
            let q = [v3(pi[0], yp - 0.05 - lift, pi[1]), v3(inner[0], yk - 0.05 - lift, inner[1]), v3(inner[0], tb - lift, inner[1]), v3(pi[0], ta - lift, pi[1])];
            g.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.3), (1.0, 0.3), (1.0, 0.0), (0.0, 0.0)]);
            let q = [v3(po[0], ta - 0.7 - lift, po[1]), v3(outer[0], tb - 0.7 - lift, outer[1]), v3(outer[0], tb - lift, outer[1]), v3(po[0], ta - lift, po[1])];
            g.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.7), (1.0, 0.7), (1.0, 0.0), (0.0, 0.0)]);
        }
        prev = Some((inner, outer, yk));
    }
}

/// Does a road that simply stops here (`NodeKind::End`) end in a kerb and a pavement across its
/// end? Where it is a town road with pavements (as `edge_surface` draws them).
pub(crate) fn road_end_paved(n: &Net, ed: &roads::Edge, at: P) -> bool {
    let c = ed.class;
    c.pavement() > 0.0 && c.traffic() && (in_town(n, at) || !matches!(c, Class::A))
}

/// The end of a road that simply stops (a terrace street or an estate road that runs up to a
/// site, a works yard or the edge of the town): a kerb across the end of the carriageway and the
/// pavement across it, joining the two sides' pavements, as wide as theirs, with its back edge
/// down under the ground. `p` is the end of the road's middle and `d` the way on past it. (It
/// stopped square in a raw edge of tarmac, its pavements cut off.)
pub(super) fn end_kerb(g: &mut Gen, p: P, d: P, cl: Class, y: f32) {
    let l = left(d);
    let (half, w, deep) = (cl.half(), cl.corridor(), end_pave(cl));
    let (top, foot) = (y + PAVE_Y + SKIN, y - 0.05);
    let lift = g.lift;
    let pt = |a: f32, o: f32| add(p, add(mul(d, a), mul(l, o)));
    let (a0, a1, b0, b1) = (pt(0.0, w), pt(0.0, -w), pt(deep, -w), pt(deep, w));
    tri_up(g, T_PAVE, [(a0, top), (a1, top), (b0, top)]);
    tri_up(g, T_PAVE, [(a0, top), (b0, top), (b1, top)]);
    let v = |q: P, y: f32| v3(q[0], y - lift, q[1]);
    // the kerb across the carriageway
    let (k0, k1) = (pt(0.0, half), pt(0.0, -half));
    g.p.tex(T_CONCRETE).quad2([v(k0, foot), v(k1, foot), v(k1, top), v(k0, top)], [(0.0, 0.3), (1.0, 0.3), (1.0, 0.0), (0.0, 0.0)]);
    // the back edge, round the three open sides
    for (q0, q1) in [(a0, b1), (b1, b0), (b0, a1)] {
        g.p.tex(T_CONCRETE).quad2([v(q0, top - 0.7), v(q1, top - 0.7), v(q1, top), v(q0, top)], [(0.0, 0.7), (1.0, 0.7), (1.0, 0.0), (0.0, 0.0)]);
    }
}

/// How deep the pavement across a road's end is.
pub(crate) fn end_pave(c: Class) -> f32 {
    c.pavement().max(1.8)
}
