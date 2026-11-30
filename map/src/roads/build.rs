//! From loose road centre lines to a graph. `Ctx` collects the lines (authored ones first, then
//! what the generators add, which may ask it what is already there); `planarize` cuts every line
//! where it meets another, gathers the cuts into junctions, and returns nodes and edges.
use super::*;
use std::collections::HashMap;

/// A road as drawn, before it is cut into edges.
#[derive(Clone)]
pub struct Raw {
    pub(crate) pts: Vec<P>,
    pub(crate) class: Class,
    pub(crate) name: u16,
    pub(crate) oneway: bool,
    /// Built by a developer and not yet taken on by the council (`unadopted` in `network.txt`):
    /// see `Edge::unadopted`.
    pub(crate) unadopted: bool,
    pub(crate) gen: bool,
    /// A dead end of this road gets a turning head.
    pub(crate) head: bool,
}

/// Spacing of the points along every centre line, metres.
pub const STEP: f32 = 4.0;
const CELLG: f32 = 40.0;
/// A road that ends this close to another joins it.
const SNAP: f32 = 9.0;
/// Cuts this close together are one junction.
const MERGE: f32 = 13.0;

fn key(p: P, c: f32) -> (i32, i32) {
    ((p[0] / c).floor() as i32, (p[1] / c).floor() as i32)
}

#[derive(Default)]
pub struct Ctx {
    pub(crate) raws: Vec<Raw>,
    grid: HashMap<(i32, i32), Vec<(u32, u32)>>,
    pub(crate) names: Vec<String>,
    /// Lines generated roads may not cross (the railway, the dual carriageway, wide water), each
    /// with the distance to keep from it.
    barriers: Vec<(Vec<P>, f32)>,
    bgrid: HashMap<(i32, i32), Vec<(u32, u32)>>,
    /// Polygons generated roads keep out of (parks, the cemetery, school fields ...), with their boxes.
    pub(crate) keep_out: Vec<(Vec<P>, (f32, f32, f32, f32))>,
}

impl Ctx {
    pub fn new() -> Ctx {
        Ctx { names: vec![String::new()], ..Default::default() }
    }

    pub fn name(&mut self, s: &str) -> u16 {
        if let Some(i) = self.names.iter().position(|n| n == s) {
            return i as u16;
        }
        self.names.push(s.to_string());
        (self.names.len() - 1) as u16
    }

    pub fn add(&mut self, raw: Raw) {
        if raw.pts.len() < 2 {
            return;
        }
        let i = self.raws.len() as u32;
        for k in 0..raw.pts.len() - 1 {
            let (a, b) = (raw.pts[k], raw.pts[k + 1]);
            let (c0, c1) = (key([a[0].min(b[0]), a[1].min(b[1])], CELLG), key([a[0].max(b[0]), a[1].max(b[1])], CELLG));
            for cj in c0.1..=c1.1 {
                for ci in c0.0..=c1.0 {
                    self.grid.entry((ci, cj)).or_default().push((i, k as u32));
                }
            }
        }
        self.raws.push(raw);
    }

    pub fn barrier(&mut self, pts: &[P], clear: f32) {
        let i = self.barriers.len() as u32;
        for k in 0..pts.len() - 1 {
            let (a, b) = (pts[k], pts[k + 1]);
            let (c0, c1) = (key([a[0].min(b[0]) - clear, a[1].min(b[1]) - clear], CELLG), key([a[0].max(b[0]) + clear, a[1].max(b[1]) + clear], CELLG));
            for cj in c0.1..=c1.1 {
                for ci in c0.0..=c1.0 {
                    self.bgrid.entry((ci, cj)).or_default().push((i, k as u32));
                }
            }
        }
        self.barriers.push((pts.to_vec(), clear));
    }

    /// May a generated road pass through this point?
    pub fn open(&self, p: P) -> bool {
        if let Some(v) = self.bgrid.get(&key(p, CELLG)) {
            for &(b, k) in v {
                let (pts, clear) = &self.barriers[b as usize];
                if seg_dist(p, pts[k as usize], pts[k as usize + 1]).0 < *clear {
                    return false;
                }
            }
        }
        !self.keep_out.iter().any(|(poly, b)| p[0] >= b.0 && p[0] <= b.2 && p[1] >= b.1 && p[1] <= b.3 && poly_contains(poly, p))
    }

    /// Distance to the nearest road already drawn, up to `max` (which must be under 40 m... or
    /// any distance: the search widens with it).
    pub fn near(&self, p: P, max: f32) -> f32 {
        self.near_upto(p, max, usize::MAX)
    }

    /// The same, counting only the first `upto` roads drawn.
    pub fn near_upto(&self, p: P, max: f32, upto: usize) -> f32 {
        let (c0, c1) = (key([p[0] - max, p[1] - max], CELLG), key([p[0] + max, p[1] + max], CELLG));
        let mut best = max;
        for cj in c0.1..=c1.1 {
            for ci in c0.0..=c1.0 {
                if let Some(v) = self.grid.get(&(ci, cj)) {
                    for &(r, k) in v {
                        if r as usize >= upto {
                            continue;
                        }
                        let pts = &self.raws[r as usize].pts;
                        best = best.min(seg_dist(p, pts[k as usize], pts[k as usize + 1]).0);
                    }
                }
            }
        }
        best
    }

    /// How far a point stands beyond the back of the pavement of the nearest road already drawn
    /// (its distance from the centre line less `Class::corridor`), up to `max`.
    pub fn clear_of_roads(&self, p: P, max: f32) -> f32 {
        let (c0, c1) = (key([p[0] - max - 14.0, p[1] - max - 14.0], CELLG), key([p[0] + max + 14.0, p[1] + max + 14.0], CELLG));
        let mut best = max;
        for cj in c0.1..=c1.1 {
            for ci in c0.0..=c1.0 {
                if let Some(v) = self.grid.get(&(ci, cj)) {
                    for &(r, k) in v {
                        let raw = &self.raws[r as usize];
                        best = best.min(seg_dist(p, raw.pts[k as usize], raw.pts[k as usize + 1]).0 - raw.class.corridor());
                    }
                }
            }
        }
        best
    }

    /// The first road a ray from `p` along unit `d` meets within `max`: the distance, the sine of
    /// the angle it meets it at, and that road's class.
    pub fn ray(&self, p: P, d: P, max: f32) -> Option<(f32, f32, Class)> {
        let q = add(p, mul(d, max));
        let (c0, c1) = (key([p[0].min(q[0]), p[1].min(q[1])], CELLG), key([p[0].max(q[0]), p[1].max(q[1])], CELLG));
        let mut best: Option<(f32, f32, Class)> = None;
        for cj in c0.1..=c1.1 {
            for ci in c0.0..=c1.0 {
                if let Some(v) = self.grid.get(&(ci, cj)) {
                    for &(r, k) in v {
                        let raw = &self.raws[r as usize];
                        let (a, b) = (raw.pts[k as usize], raw.pts[k as usize + 1]);
                        if let Some((t, _)) = seg_x(p, q, a, b) {
                            if best.map_or(true, |bb| t * max < bb.0) {
                                best = Some((t * max, cross(d, unit(sub(b, a))).abs(), raw.class));
                            }
                        }
                    }
                }
            }
        }
        best
    }

    /// Adds a generated road: cut back wherever it would cross a barrier or enter a kept-out
    /// area, each piece (of at least `min_len`) then run on at its free ends, straight, to
    /// join a road within `reach` metres if it would meet it at a fair angle.
    pub fn add_gen(&mut self, raw: Raw, min_len: f32, reach: f32) {
        let mut run: Vec<P> = vec![];
        let mut runs: Vec<(Vec<P>, bool, bool)> = vec![];
        let n = raw.pts.len();
        let mut cut_start = false;
        for (i, p) in raw.pts.iter().enumerate() {
            let ok = self.open(*p);
            if ok {
                run.push(*p);
            }
            if !ok || i + 1 == n {
                if run.len() >= 2 {
                    runs.push((std::mem::take(&mut run), cut_start, !ok));
                }
                run.clear();
                cut_start = true;
            }
        }
        for (mut pts, cut_a, cut_b) in runs {
            if *cumlen(&pts).last().unwrap() < min_len {
                continue;
            }
            if reach > 0.0 {
                for (end, cut) in [(false, cut_a), (true, cut_b)] {
                    if cut {
                        continue;
                    }
                    let m = pts.len();
                    let (p, d) = if end { (pts[m - 1], unit(sub(pts[m - 1], pts[m.saturating_sub(3)]))) } else { (pts[0], unit(sub(pts[0], pts[2.min(m - 1)]))) };
                    if let Some((t, sin, class)) = self.ray(add(p, mul(d, 0.2)), d, reach) {
                        // straight on to it, checking nothing forbidden lies between
                        let steps = (t / STEP).ceil().max(1.0) as usize;
                        let add_pts: Vec<P> = (1..=steps).map(|k| add(p, mul(d, (t + 1.5) * k as f32 / steps as f32))).collect();
                        if sin >= 0.6 && class != Class::Dual && add_pts.iter().all(|q| self.open(*q)) {
                            if end {
                                pts.extend(add_pts);
                            } else {
                                let mut v: Vec<P> = add_pts.into_iter().rev().collect();
                                v.extend(pts);
                                pts = v;
                            }
                        }
                    }
                }
            }
            self.add(Raw { pts, ..raw.clone() });
        }
    }
}

struct Cut {
    raw: u32,
    s: f32,
    p: P,
    node: u32,
}

struct Tmp {
    a: u32,
    b: u32,
    raw: u32,
    pts: Vec<P>,
    alive: bool,
}

/// Cuts the roads where they meet and returns the graph. `bridges` are points where the roads
/// that cross there do not meet; `tags` set the kind (and radius) of the junction nearest a point.
pub fn planarize(raws: &[Raw], bridges: &[P], tags: &[(P, NodeKind, f32)]) -> (Vec<Node>, Vec<Edge>) {
    let cums: Vec<Vec<f32>> = raws.iter().map(|r| cumlen(&r.pts)).collect();
    let grid = seg_grid(raws);
    let mut cuts = road_cuts(raws, &cums, &grid, bridges);
    let (mut anchors, mut tagged) = junctions(raws, &mut cuts, tags);
    let mut tmp = road_pieces(raws, &cums, &cuts, &mut anchors, &mut tagged);
    keep_joined(raws, &mut tmp, anchors.len());
    join_halves(raws, &mut tmp, &tagged, anchors.len());
    split_doubles(raws, &mut tmp, &mut anchors, &mut tagged);
    let (nodes, mut edges) = number(raws, &tmp, &anchors, &tagged);
    // how much of each edge end is inside its junction
    // (the end of an edge is cut back to where the other road's kerb crosses it, the mouth, and
    // then by the radius of the kerb that turns the corner)
    let mut trims: Vec<[f32; 4]> = vec![[0.0; 4]; edges.len()];
    for n in &nodes {
        for &(e, at_b) in &n.out {
            let ed = &edges[e as usize];
            let (mut t, mut mouth) = (0.0f32, 0.0f32);
            if n.kind == NodeKind::Roundabout {
                t = n.r;
                mouth = n.r;
            } else if n.out.len() >= 3 || (n.out.len() == 2 && n.kind == NodeKind::Plain) {
                // (two roads meeting end to end at a sharp angle, turning 45 degrees or more,
                // are a corner, cut back and kerbed round as a junction's are; a gentler bend is
                // not cut, and keeps the plots along it. Uncut, each road's strip ran on to the
                // middle of a sharp one, its pavement and lines across the other's carriageway:
                // Dorman Street into Lowther Street)
                let straight_on = if n.out.len() == 2 { -0.7 } else { -0.87 };
                let d = leaving(ed, at_b);
                for &(o, ob) in &n.out {
                    if o == e {
                        continue;
                    }
                    let od = &edges[o as usize];
                    let c = dot(d, leaving(od, ob));
                    if c < straight_on {
                        continue;
                    }
                    let sin = (1.0 - c * c).max(0.0).sqrt().max(0.45);
                    let m = (od.class.half() + ed.class.half() * c.abs()) / sin;
                    mouth = mouth.max(m);
                    t = t.max(m + ed.class.kerb_radius().min(od.class.kerb_radius()).max(2.0));
                }
            }
            let t = t.min(ed.len * 0.45);
            let mouth = mouth.min(t);
            if at_b {
                trims[e as usize][1] = t;
                trims[e as usize][3] = mouth;
            } else {
                trims[e as usize][0] = t;
                trims[e as usize][2] = mouth;
            }
        }
    }
    for (e, t) in edges.iter_mut().zip(trims) {
        e.ta = t[0];
        e.tb = t[1];
        e.ma = t[2];
        e.mb = t[3];
    }
    (nodes, edges)
}

/// The roads' segments by the grid cells they pass through.
fn seg_grid(raws: &[Raw]) -> HashMap<(i32, i32), Vec<(u32, u32)>> {
    let mut grid: HashMap<(i32, i32), Vec<(u32, u32)>> = HashMap::new();
    for (i, r) in raws.iter().enumerate() {
        for k in 0..r.pts.len() - 1 {
            let (a, b) = (r.pts[k], r.pts[k + 1]);
            let (c0, c1) = (key([a[0].min(b[0]), a[1].min(b[1])], CELLG), key([a[0].max(b[0]), a[1].max(b[1])], CELLG));
            for cj in c0.1..=c1.1 {
                for ci in c0.0..=c1.0 {
                    grid.entry((ci, cj)).or_default().push((i as u32, k as u32));
                }
            }
        }
    }
    grid
}

/// Where the roads are cut: where two cross (not at a bridge), and their ends, on another road
/// if one is within reach, otherwise where they are.
fn road_cuts(raws: &[Raw], cums: &[Vec<f32>], grid: &HashMap<(i32, i32), Vec<(u32, u32)>>, bridges: &[P]) -> Vec<Cut> {
    let mut cuts: Vec<Cut> = vec![];
    let at = |i: u32, k: u32, t: f32| cums[i as usize][k as usize] + (cums[i as usize][k as usize + 1] - cums[i as usize][k as usize]) * t;
    // crossings
    let mut keys: Vec<(i32, i32)> = grid.keys().copied().collect();
    keys.sort_unstable();
    for ck in &keys {
        let v = &grid[ck];
        for x in 0..v.len() {
            for y in x + 1..v.len() {
                let ((i, k), (j, l)) = (v[x], v[y]);
                if i == j {
                    continue;
                }
                let (a, b, c, d) = (raws[i as usize].pts[k as usize], raws[i as usize].pts[k as usize + 1], raws[j as usize].pts[l as usize], raws[j as usize].pts[l as usize + 1]);
                let Some((t, u)) = seg_x(a, b, c, d) else { continue };
                let p = lerp(a, b, t);
                if key(p, CELLG) != *ck || bridges.iter().any(|q| dist(*q, p) < 30.0) {
                    continue;
                }
                cuts.push(Cut { raw: i, s: at(i, k, t), p, node: 0 });
                cuts.push(Cut { raw: j, s: at(j, l, u), p, node: 0 });
            }
        }
    }
    // ends: on another road if one is within reach, otherwise where they are
    for (i, r) in raws.iter().enumerate() {
        let total = *cums[i].last().unwrap();
        for (e, s) in [(r.pts[0], 0.0), (r.pts[r.pts.len() - 1], total)] {
            let ck = key(e, CELLG);
            let mut best: Option<(f32, u32, u32, f32)> = None;
            for cj in ck.1 - 1..=ck.1 + 1 {
                for ci in ck.0 - 1..=ck.0 + 1 {
                    if let Some(v) = grid.get(&(ci, cj)) {
                        for &(j, l) in v {
                            if j as usize == i {
                                continue;
                            }
                            let (d, t) = seg_dist(e, raws[j as usize].pts[l as usize], raws[j as usize].pts[l as usize + 1]);
                            if d < SNAP && best.map_or(true, |b| (d, j, l) < (b.0, b.1, b.2)) {
                                best = Some((d, j, l, t));
                            }
                        }
                    }
                }
            }
            match best {
                Some((_, j, l, t)) => {
                    let q = lerp(raws[j as usize].pts[l as usize], raws[j as usize].pts[l as usize + 1], t);
                    cuts.push(Cut { raw: j, s: at(j, l, t), p: q, node: 0 });
                    cuts.push(Cut { raw: i as u32, s, p: q, node: 0 });
                }
                None => cuts.push(Cut { raw: i as u32, s, p: e, node: 0 }),
            }
        }
    }
    cuts
}

/// Gathers the cuts into junctions (each cut's `node`), the more important road's cut first so
/// that it keeps its line; a tagged junction (a roundabout) is one from the start. Returns each
/// junction's point and its tag.
fn junctions(raws: &[Raw], cuts: &mut [Cut], tags: &[(P, NodeKind, f32)]) -> (Vec<P>, Vec<Option<(NodeKind, f32)>>) {
    let mut order: Vec<usize> = (0..cuts.len()).collect();
    order.sort_by(|&a, &b| {
        let (ca, cb) = (&cuts[a], &cuts[b]);
        (raws[ca.raw as usize].class.rank(), ca.raw).cmp(&(raws[cb.raw as usize].class.rank(), cb.raw)).then(ca.s.partial_cmp(&cb.s).unwrap()).then(a.cmp(&b))
    });
    let mut anchors: Vec<P> = vec![];
    let mut tagged: Vec<Option<(NodeKind, f32)>> = vec![];
    let mut agrid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
    // a tagged junction (a roundabout) is an anchor from the start, and gathers from further off
    for (p, kind, r) in tags {
        agrid.entry(key(*p, MERGE)).or_default().push(anchors.len() as u32);
        anchors.push(*p);
        tagged.push(Some((*kind, *r)));
    }
    for ci in order {
        let p = cuts[ci].p;
        let ck = key(p, MERGE);
        let mut best: Option<(f32, u32)> = None;
        for cj in ck.1 - 1..=ck.1 + 1 {
            for cx in ck.0 - 1..=ck.0 + 1 {
                if let Some(v) = agrid.get(&(cx, cj)) {
                    for &a in v {
                        let d = dist(anchors[a as usize], p);
                        if d < MERGE && best.map_or(true, |b| d < b.0) {
                            best = Some((d, a));
                        }
                    }
                }
            }
        }
        cuts[ci].node = match best {
            Some((_, a)) => a,
            None => {
                agrid.entry(ck).or_default().push(anchors.len() as u32);
                anchors.push(p);
                tagged.push(None);
                (anchors.len() - 1) as u32
            }
        };
    }
    (anchors, tagged)
}

/// The pieces of each road between its junctions, their ends eased onto them (a road that
/// leaves a junction and comes back to it gets two junctions of its own on the loop).
fn road_pieces(raws: &[Raw], cums: &[Vec<f32>], cuts: &[Cut], anchors: &mut Vec<P>, tagged: &mut Vec<Option<(NodeKind, f32)>>) -> Vec<Tmp> {
    let mut per: Vec<Vec<(f32, u32)>> = vec![vec![]; raws.len()];
    for c in cuts {
        per[c.raw as usize].push((c.s, c.node));
    }
    let mut tmp: Vec<Tmp> = vec![];
    for (i, r) in raws.iter().enumerate() {
        let list = &mut per[i];
        list.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.cmp(&b.1)));
        // (first s, last s, node) for each junction the road passes through, in order
        let mut seq: Vec<(f32, f32, u32)> = vec![];
        for &(s, n) in list.iter() {
            match seq.last_mut() {
                Some(l) if l.2 == n && s - l.1 <= 50.0 => l.1 = s,
                Some(l) if l.2 == n => {
                    // the road leaves a junction and comes back to it: a loop, given two nodes
                    // of its own so that no edge has the same node at both ends
                    let (s0, s1) = (l.1, s);
                    for f in [1.0 / 3.0, 2.0 / 3.0] {
                        let sm = s0 + (s1 - s0) * f;
                        anchors.push(along(&r.pts, &cums[i], sm).0);
                        tagged.push(None);
                        seq.push((sm, sm, (anchors.len() - 1) as u32));
                    }
                    seq.push((s, s, n));
                }
                _ => seq.push((s, s, n)),
            }
        }
        for w in seq.windows(2) {
            let ((_, s0, n0), (s1, _, n1)) = (w[0], w[1]);
            let mut pts = vec![along(&r.pts, &cums[i], s0).0];
            for (k, p) in r.pts.iter().enumerate() {
                if cums[i][k] > s0 + 1.5 && cums[i][k] < s1 - 1.5 {
                    pts.push(*p);
                }
            }
            pts.push(along(&r.pts, &cums[i], s1).0);
            // ease the ends onto the junctions
            let cum = cumlen(&pts);
            let total = *cum.last().unwrap();
            let ease = (total * 0.5).min(30.0).max(1.0);
            let (d0, d1) = (sub(anchors[n0 as usize], pts[0]), sub(anchors[n1 as usize], pts[pts.len() - 1]));
            let w = |t: f32| {
                let t = t.clamp(0.0, 1.0);
                1.0 - t * t * (3.0 - 2.0 * t)
            };
            for (k, p) in pts.iter_mut().enumerate() {
                *p = add(*p, add(mul(d0, w(cum[k] / ease)), mul(d1, w((total - cum[k]) / ease))));
            }
            let n = pts.len();
            pts[0] = anchors[n0 as usize];
            pts[n - 1] = anchors[n1 as usize];
            if dist(pts[0], pts[n - 1]) < 1.0 && total < 6.0 {
                continue;
            }
            tmp.push(Tmp { a: n0, b: n1, raw: i as u32, pts: resample(&pts, STEP), alive: true });
        }
    }
    tmp
}

/// Drops the overshoots (short pieces that go nowhere), then everything not joined to the main
/// part. `nn`: how many junctions there are.
fn keep_joined(raws: &[Raw], tmp: &mut [Tmp], nn: usize) {
    let length = |t: &Tmp| *cumlen(&t.pts).last().unwrap();
    // overshoots: short pieces that go nowhere
    for _ in 0..3 {
        let mut deg = vec![0u32; nn];
        for t in tmp.iter().filter(|t| t.alive) {
            deg[t.a as usize] += 1;
            deg[t.b as usize] += 1;
        }
        for t in tmp.iter_mut().filter(|t| t.alive) {
            let stub = if raws[t.raw as usize].gen { 22.0 } else { 14.0 };
            if (deg[t.a as usize] == 1 || deg[t.b as usize] == 1) && length(t) < stub {
                t.alive = false;
            }
        }
    }
    // keep the part everything else is joined to
    let mut parent: Vec<u32> = (0..nn as u32).collect();
    fn find(p: &mut Vec<u32>, mut x: u32) -> u32 {
        while p[x as usize] != x {
            p[x as usize] = p[p[x as usize] as usize];
            x = p[x as usize];
        }
        x
    }
    for t in tmp.iter().filter(|t| t.alive) {
        let (a, b) = (find(&mut parent, t.a), find(&mut parent, t.b));
        if a != b {
            parent[a.max(b) as usize] = a.min(b);
        }
    }
    let mut weight = vec![0.0f32; nn];
    for t in tmp.iter().filter(|t| t.alive) {
        let root = find(&mut parent, t.a);
        weight[root as usize] += length(t);
    }
    let main = (0..nn).max_by(|a, b| weight[*a].partial_cmp(&weight[*b]).unwrap().then(b.cmp(a))).unwrap_or(0) as u32;
    for t in tmp.iter_mut().filter(|t| t.alive) {
        if find(&mut parent, t.a) != main {
            t.alive = false;
        }
    }
}

/// Joins the two halves of a road at a junction nothing else uses.
fn join_halves(raws: &[Raw], tmp: &mut [Tmp], tagged: &[Option<(NodeKind, f32)>], nn: usize) {
    // join the two halves of a road at a node nothing else uses
    let mut inc: Vec<Vec<u32>> = vec![vec![]; nn];
    for (k, t) in tmp.iter().enumerate().filter(|t| t.1.alive) {
        inc[t.a as usize].push(k as u32);
        inc[t.b as usize].push(k as u32);
    }
    for n in 0..nn {
        if inc[n].len() != 2 || tagged[n].is_some() {
            continue;
        }
        let (e1, e2) = (inc[n][0] as usize, inc[n][1] as usize);
        if e1 == e2 {
            continue;
        }
        let (r1, r2) = (&raws[tmp[e1].raw as usize], &raws[tmp[e2].raw as usize]);
        if r1.class != r2.class || r1.name != r2.name || r1.oneway != r2.oneway || r1.unadopted != r2.unadopted || r1.head != r2.head {
            continue;
        }
        let (rev1, rev2) = (tmp[e1].a == n as u32, tmp[e2].b == n as u32);
        if r1.oneway && (rev1 || rev2) {
            continue;
        }
        let far1 = if rev1 { tmp[e1].b } else { tmp[e1].a };
        let far2 = if rev2 { tmp[e2].a } else { tmp[e2].b };
        if far1 == far2 || far1 == n as u32 || far2 == n as u32 {
            continue;
        }
        let mut p1 = std::mem::take(&mut tmp[e1].pts);
        if rev1 {
            p1.reverse();
        }
        let mut p2 = std::mem::take(&mut tmp[e2].pts);
        if rev2 {
            p2.reverse();
        }
        p1.extend_from_slice(&p2[1..]);
        tmp[e1].pts = resample(&p1, STEP);
        tmp[e1].a = far1;
        tmp[e1].b = far2;
        tmp[e2].alive = false;
        inc[n].clear();
        for x in inc[far2 as usize].iter_mut() {
            if *x == e2 as u32 {
                *x = e1 as u32;
            }
        }
    }
}

/// No two pieces between the same pair of junctions: the later one gets a junction in its
/// middle. But a short generated piece (under `DOUBLE_MAX`) that lies along the other all the
/// way, within `DOUBLE_BESIDE` of it, is no road of its own and is dropped: a lane run on
/// straight from where it stopped to the road 23 m off, and the first yards of the next lane
/// from the same point to the same road, were two lanes 3 m apart drawn through each other
/// (Stirk Road and Dale End Gate at Keld Lane).
fn split_doubles(raws: &[Raw], tmp: &mut Vec<Tmp>, anchors: &mut Vec<P>, tagged: &mut Vec<Option<(NodeKind, f32)>>) {
    const DOUBLE_MAX: f32 = 40.0;
    const DOUBLE_BESIDE: f32 = 6.0;
    let mut seen: HashMap<(u32, u32), usize> = HashMap::new();
    let mut k = 0;
    while k < tmp.len() {
        if tmp[k].alive {
            let pair = (tmp[k].a.min(tmp[k].b), tmp[k].a.max(tmp[k].b));
            if seen.contains_key(&pair) || pair.0 == pair.1 {
                let cum = cumlen(&tmp[k].pts);
                let total = *cum.last().unwrap();
                if let Some(&first) = seen.get(&pair) {
                    let other = &tmp[first].pts;
                    let beside = |p: &P| other.windows(2).any(|w| seg_dist(*p, w[0], w[1]).0 < DOUBLE_BESIDE);
                    if raws[tmp[k].raw as usize].gen && total < DOUBLE_MAX && tmp[k].pts.iter().all(beside) {
                        tmp[k].alive = false;
                        k += 1;
                        continue;
                    }
                }
                let mid = total * 0.5;
                let m = anchors.len() as u32;
                anchors.push(along(&tmp[k].pts, &cum, mid).0);
                tagged.push(None);
                let mut first = vec![];
                let mut second = vec![anchors[m as usize]];
                for (i, p) in tmp[k].pts.iter().enumerate() {
                    if cum[i] < mid - 1.0 {
                        first.push(*p);
                    } else if cum[i] > mid + 1.0 {
                        second.push(*p);
                    }
                }
                first.push(anchors[m as usize]);
                let b = tmp[k].b;
                let raw = tmp[k].raw;
                tmp[k].pts = resample(&first, STEP);
                tmp[k].b = m;
                tmp.push(Tmp { a: m, b, raw, pts: resample(&second, STEP), alive: true });
                continue;
            }
            seen.insert(pair, k);
        }
        k += 1;
    }
}

/// Numbers the junctions that are left as the nodes, makes the edges, and orders each node's
/// edges round it (a dead end is an end or, on an estate road or a street, a turning head).
fn number(raws: &[Raw], tmp: &[Tmp], anchors: &[P], tagged: &[Option<(NodeKind, f32)>]) -> (Vec<Node>, Vec<Edge>) {
    let mut remap = vec![u32::MAX; anchors.len()];
    let mut nodes: Vec<Node> = vec![];
    let mut edges: Vec<Edge> = vec![];
    let mut heads: Vec<bool> = vec![];
    for t in tmp.iter().filter(|t| t.alive) {
        for n in [t.a, t.b] {
            if remap[n as usize] == u32::MAX {
                remap[n as usize] = nodes.len() as u32;
                let (kind, r) = tagged[n as usize].unwrap_or((NodeKind::Plain, 0.0));
                nodes.push(Node { x: anchors[n as usize][0], z: anchors[n as usize][1], kind, r, out: vec![] });
            }
        }
        let r = &raws[t.raw as usize];
        let cum = cumlen(&t.pts);
        let len = *cum.last().unwrap();
        heads.push(r.head);
        edges.push(Edge { a: remap[t.a as usize], b: remap[t.b as usize], class: r.class, name: r.name, oneway: r.oneway, unadopted: r.unadopted, gen: r.gen, pts: t.pts.clone(), cum, len, ta: 0.0, tb: 0.0, ma: 0.0, mb: 0.0 });
    }
    for (i, e) in edges.iter().enumerate() {
        nodes[e.a as usize].out.push((i as u32, false));
        nodes[e.b as usize].out.push((i as u32, true));
    }
    for n in nodes.iter_mut() {
        n.out.sort_by(|a, b| bearing(leaving(&edges[a.0 as usize], a.1)).partial_cmp(&bearing(leaving(&edges[b.0 as usize], b.1))).unwrap().then(a.0.cmp(&b.0)));
        if n.out.len() == 1 && n.kind == NodeKind::Plain {
            let e = n.out[0].0 as usize;
            if heads[e] && matches!(edges[e].class, Class::Estate | Class::Street) {
                n.kind = NodeKind::Head;
                n.r = 9.0;
            } else {
                n.kind = NodeKind::End;
            }
        }
    }
    (nodes, edges)
}

/// The way an edge leaves its end (`at_b`: its b end), over its first few metres.
pub(crate) fn leaving(e: &Edge, at_b: bool) -> P {
    let s = (e.len * 0.5).min(8.0);
    if at_b { unit(sub(e.at(e.len - s).0, e.pts[e.pts.len() - 1])) } else { unit(sub(e.at(s).0, e.pts[0])) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw(a: P, b: P, class: Class, head: bool) -> Raw {
        Raw { pts: resample(&[a, b], STEP), class, name: 1, oneway: false, unadopted: false, gen: false, head }
    }

    /// The node nearest a point.
    fn at(nodes: &[Node], p: P) -> &Node {
        nodes.iter().min_by(|a, b| dist([a.x, a.z], p).total_cmp(&dist([b.x, b.z], p))).unwrap()
    }

    /// Two streets crossing: a junction where they cross with the four arms round it clockwise
    /// from north, each arm cut back into it by the width of the other road; their far ends
    /// stop. Over a bridge they do not meet (and the one not joined to the other is dropped);
    /// tagged, the junction is a roundabout.
    #[test]
    fn crossing_roads_meet_in_a_junction_unless_bridged() {
        let roads = [raw([-100.0, 0.0], [100.0, 0.0], Class::Street, false), raw([0.0, -100.0], [0.0, 100.0], Class::Main, false)];
        let (nodes, edges) = planarize(&roads, &[], &[]);
        assert_eq!((nodes.len(), edges.len()), (5, 4));
        let j = at(&nodes, [0.0, 0.0]);
        assert!(dist([j.x, j.z], [0.0, 0.0]) < 0.5 && j.kind == NodeKind::Plain && j.out.len() == 4);
        let bearings: Vec<f32> = j.out.iter().map(|(e, b)| bearing(leaving(&edges[*e as usize], *b))).collect();
        assert!(bearings.windows(2).all(|w| w[0] < w[1]), "arms not in order round the junction: {:?}", bearings);
        for (e, b) in &j.out {
            let ed = &edges[*e as usize];
            assert!((ed.len - 100.0).abs() < 1.0, "an arm {} m long", ed.len);
            let other = if ed.class == Class::Main { Class::Street } else { Class::Main };
            let (t, m) = if *b { (ed.tb, ed.mb) } else { (ed.ta, ed.ma) };
            assert!(m >= other.half() - 0.01 && t > m, "arm of the {:?} cut back {t} (mouth {m})", ed.class);
            let (far_t, far) = if *b { (ed.ta, ed.a) } else { (ed.tb, ed.b) };
            assert_eq!((far_t, nodes[far as usize].kind), (0.0, NodeKind::End));
        }
        // over a bridge they do not meet, and a road not joined to the rest is dropped
        let (nodes, edges) = planarize(&roads, &[[0.0, 0.0]], &[]);
        assert_eq!((nodes.len(), edges.len()), (2, 1), "the bridge's roads meet");
        assert!(nodes.iter().all(|n| n.kind == NodeKind::End) && (edges[0].len - 200.0).abs() < 1.0);
        let (nodes, edges) = planarize(&roads, &[], &[([2.0, 1.0], NodeKind::Roundabout, 14.0)]);
        let j = at(&nodes, [0.0, 0.0]);
        assert_eq!((j.kind, j.r), (NodeKind::Roundabout, 14.0));
        assert!(j.out.iter().all(|(e, b)| (if *b { edges[*e as usize].tb } else { edges[*e as usize].ta }) == 14.0));
    }

    /// A road that stops just short of another joins it (a T), one further off is not joined
    /// (and is dropped); a dead-end estate road ends in a turning head, a lane in nothing.
    #[test]
    fn a_road_ending_near_another_joins_it() {
        let main = raw([-100.0, 0.0], [100.0, 0.0], Class::Street, false);
        let (nodes, _) = planarize(&[main.clone(), raw([20.0, 6.0], [20.0, 120.0], Class::Estate, true)], &[], &[]);
        let t = at(&nodes, [20.0, 0.0]);
        assert!(t.out.len() == 3 && dist([t.x, t.z], [20.0, 0.0]) < 2.0, "no T: {} arms at ({}, {})", t.out.len(), t.x, t.z);
        let head = at(&nodes, [20.0, 120.0]);
        assert_eq!((head.kind, head.r), (NodeKind::Head, 9.0));
        let (nodes, edges) = planarize(&[main.clone(), raw([20.0, 20.0], [20.0, 120.0], Class::Lane, true)], &[], &[]);
        assert_eq!((nodes.len(), edges.len()), (2, 1), "a road 20 m off was joined");
        assert_eq!(edges[0].class, Class::Street);
        let (nodes, _) = planarize(&[main, raw([20.0, 6.0], [20.0, 120.0], Class::Lane, true)], &[], &[]);
        assert_eq!(at(&nodes, [20.0, 120.0]).kind, NodeKind::End);
    }

    /// What the generators ask the roads drawn so far: how near a road is, what a ray meets and
    /// at what angle, where a generated road may go; and a generated road is cut at a barrier,
    /// kept out of an area, and run on to join a road ahead of its free end.
    #[test]
    fn the_context_answers_what_is_near_and_cuts_generated_roads() {
        let mut ctx = Ctx::new();
        assert_eq!((ctx.name("A Street"), ctx.name("B Road"), ctx.name("A Street")), (1, 2, 1));
        ctx.add(raw([-100.0, 0.0], [100.0, 0.0], Class::Street, false));
        ctx.add(raw([60.0, -100.0], [60.0, 100.0], Class::Main, false));
        assert!((ctx.near([0.0, 7.0], 30.0) - 7.0).abs() < 0.01);
        assert_eq!(ctx.near([0.0, 50.0], 30.0), 30.0);
        assert!((ctx.near_upto([55.0, 50.0], 30.0, 1) - 30.0).abs() < 0.01, "near_upto counted a later road");
        assert!((ctx.clear_of_roads([0.0, 20.0], 40.0) - (20.0 - Class::Street.corridor())).abs() < 0.01);
        let (t, sin, class) = ctx.ray([0.0, 30.0], unit([1.0, -1.0]), 100.0).unwrap();
        assert!((t - 30.0 * 2f32.sqrt()).abs() < 0.1 && (sin - 0.5f32.sqrt()).abs() < 0.01 && class == Class::Street, "{t} {sin} {class:?}");
        assert!(ctx.ray([0.0, 30.0], [0.0, 1.0], 100.0).is_none());
        // a railway with 10 m kept clear, and a park
        ctx.barrier(&[[-100.0, 40.0], [100.0, 40.0]], 10.0);
        let park = vec![[-80.0, 60.0], [-40.0, 60.0], [-40.0, 100.0], [-80.0, 100.0]];
        ctx.keep_out.push((park.clone(), bbox(&park)));
        assert!(!ctx.open([0.0, 45.0]) && ctx.open([0.0, 55.0]) && !ctx.open([-60.0, 80.0]) && ctx.open([-20.0, 80.0]));
        let n = ctx.raws.len();
        // across the railway: cut in two either side of it; the piece south of it runs on south
        // to the street, the piece north of it (too short) is dropped
        ctx.add_gen(Raw { gen: true, ..raw([20.0, 10.0], [20.0, 60.0], Class::Estate, false) }, 12.0, 30.0);
        let made = &ctx.raws[n..];
        assert_eq!(made.len(), 1, "{} pieces", made.len());
        let (first, last) = (made[0].pts[0], *made[0].pts.last().unwrap());
        assert!(first[1] < 1.0 && first[1] > -2.0 && last[1] < 30.0 + 1e-3, "{:?} .. {:?}", first, last);
        assert!(made[0].pts.iter().all(|p| ctx.open(*p)));
    }
}
