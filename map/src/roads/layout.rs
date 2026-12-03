//! Reads `map/data/network.txt` (the authored main roads, district outlines, open spaces, water,
//! railway, coast and named places: format in `map/MAP.md`), runs the district generators and
//! the country lanes over it, and lays building plots along the frontages.
use super::build::{planarize, Ctx, Raw, STEP};
use super::patterns::{self, GridOpt, RingOpt, Theme};
use super::*;
use crate::math::hash;
use super::sites::{site, Track};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pattern {
    /// Victorian terraces: a tight grid with back alleys, at the district's own angle.
    Terraces,
    /// The old town centre: short shopping streets.
    Centre,
    /// Council estate: loop roads, crescents, a green.
    Estate,
    /// Private estate of closes off one spine.
    Closes,
    /// Works yards on a coarse grid.
    Works,
    /// Tower blocks in open ground with one access loop.
    Towers,
    /// A village: a back lane behind the main street.
    Village,
    /// Guest houses between the coast road and the front.
    Front,
    /// Straight estate avenues of semis (a council estate too narrow for loops).
    Avenues,
}

const PATTERNS: [(&str, Pattern); 9] = [
    ("avenues", Pattern::Avenues), ("terraces", Pattern::Terraces), ("centre", Pattern::Centre),
    ("estate", Pattern::Estate), ("closes", Pattern::Closes), ("works", Pattern::Works),
    ("towers", Pattern::Towers), ("village", Pattern::Village), ("front", Pattern::Front)
];

pub struct District {
    pub pattern: Pattern,
    pub name: String,
    pub poly: Vec<P>,
    pub(crate) bb: (f32, f32, f32, f32),
    pub(crate) params: Vec<(String, f32)>,
    pub(crate) seed: u32,
}

impl District {
    pub fn param(&self, k: &str) -> Option<f32> {
        self.params.iter().find(|p| p.0 == k).map(|p| p.1)
    }
    pub fn contains(&self, p: P) -> bool {
        p[0] >= self.bb.0 && p[0] <= self.bb.2 && p[1] >= self.bb.1 && p[1] <= self.bb.3 && poly_contains(&self.poly, p)
    }
}

/// An open space or a large site with an outline of its own: no streets or plots inside.
pub struct Area {
    /// `park green cemetery school field allotments wood works prison fair pasture basin docks
    /// market lot rec` ... (what fills it is decided by this word).
    pub kind: String,
    pub name: String,
    pub poly: Vec<P>,
    pub bb: (f32, f32, f32, f32),
}

/// A shape put on the lie of the land (`rise <metres> <reach> : points`): the ground raised by
/// `h` metres along the line through the points (lowered where `h` is negative), easing to
/// nothing `reach` metres either side, with a rounded crest; one point makes a knoll or a dip.
/// The fold in the moor at Raven Gill is made of these.
#[derive(Clone, Debug)]
pub struct Rise {
    pub(crate) h: f32,
    pub(crate) reach: f32,
    pub(crate) pts: Vec<P>,
    pub(crate) bb: (f32, f32, f32, f32),
}

impl Rise {
    /// How much it raises the land at a point.
    pub(crate) fn at(&self, p: P) -> f32 {
        let r = self.reach;
        if p[0] < self.bb.0 - r || p[0] > self.bb.2 + r || p[1] < self.bb.1 - r || p[1] > self.bb.3 + r {
            return 0.0;
        }
        let d = if self.pts.len() == 1 { dist(p, self.pts[0]) } else { self.pts.windows(2).map(|w| seg_dist(p, w[0], w[1]).0).fold(f32::MAX, f32::min) };
        if d >= r {
            return 0.0;
        }
        self.h * (1.0 - crate::math::smooth01(d / r))
    }
}

/// A named place: a landmark on a site of its own beside a road, or just a name on the map.
pub struct Place {
    /// A `plan::Kind` key (`church`, `pub`, `farm` ...) or one of the new ones: `prison`,
    /// `warehouse`, `station`, `hide` (the camp in the hills).
    pub kind: String,
    pub name: String,
    pub x: f32,
    pub z: f32,
    /// Which way its front looks (unit vector), towards the road it stands on.
    pub face: P,
    /// Half the side of the square site it takes; 0 for a name only.
    pub half: f32,
}

pub struct Water {
    pub name: String,
    pub(crate) width: f32,
    pub(crate) pts: Vec<P>,
}

pub struct Rail {
    pub name: String,
    pub(crate) pts: Vec<P>,
}

#[derive(Default)]
pub struct Layout {
    pub districts: Vec<District>,
    pub areas: Vec<Area>,
    pub places: Vec<Place>,
    pub(crate) water: Vec<Water>,
    pub(crate) rail: Vec<Rail>,
    /// The shore from north to south.
    pub(crate) coast: Vec<P>,
    /// Where two roads cross without meeting.
    pub(crate) bridges: Vec<P>,
    /// The two ends of each viaduct: the road between them is carried level over the land.
    pub(crate) viaducts: Vec<(P, P)>,
    /// Shapes put on the land (`Rise`).
    pub(crate) rises: Vec<Rise>,
    /// Authored hills on the land (`hill::Hill`): The Quarry.
    pub hills: Vec<super::hill::Hill>,
    /// The streets with speed humps (`humps "<street>" [cushions]`, `roads::humps`): the
    /// street's name, and whether they are pairs of cushions.
    pub humps: Vec<(String, bool)>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Land {
    Country,
    District(u16),
    Area(u16),
    Sea,
}

impl Layout {
    /// x of the shore at a given z.
    pub fn shore(&self, z: f32) -> f32 {
        let c = &self.coast;
        if c.is_empty() {
            return crate::terrain::SHORE;
        }
        if z <= c[0][1] {
            return c[0][0];
        }
        for w in c.windows(2) {
            if z <= w[1][1] {
                let t = (z - w[0][1]) / (w[1][1] - w[0][1]).max(1e-3);
                // smooth between the drawn points
                let t = t * t * (3.0 - 2.0 * t);
                return w[0][0] + (w[1][0] - w[0][0]) * t;
            }
        }
        c[c.len() - 1][0]
    }
    pub fn district_at(&self, p: P) -> Option<usize> {
        self.districts.iter().position(|d| d.contains(p))
    }
    pub fn area_at(&self, p: P) -> Option<usize> {
        self.areas.iter().position(|a| p[0] >= a.bb.0 && p[0] <= a.bb.2 && p[1] >= a.bb.1 && p[1] <= a.bb.3 && poly_contains(&a.poly, p))
    }
    pub fn land(&self, p: P) -> Land {
        if p[0] > self.shore(p[1]) {
            Land::Sea
        } else if let Some(a) = self.area_at(p) {
            Land::Area(a as u16)
        } else if let Some(d) = self.district_at(p) {
            Land::District(d as u16)
        } else {
            Land::Country
        }
    }
    /// Distance from a point to the middle of the nearest railway line (any farther than `max`
    /// may be answered as `max`). Both lines are running lines (the closed stretch north of the
    /// station is Viaduct Road now): the town keeps trees, hedges and walls out of the track bed
    /// and its cess (`town::RAIL_TREE_CLEAR`, `RAIL_HEDGE_CLEAR`).
    pub fn rail_dist(&self, p: P, max: f32) -> f32 {
        let mut best = max;
        for r in &self.rail {
            for w in r.pts.windows(2) {
                // (a cheap box test first: the lines are kilometres of short segments)
                if p[0] < w[0][0].min(w[1][0]) - best || p[0] > w[0][0].max(w[1][0]) + best || p[1] < w[0][1].min(w[1][1]) - best || p[1] > w[0][1].max(w[1][1]) + best {
                    continue;
                }
                best = best.min(super::seg_dist(p, w[0], w[1]).0);
            }
        }
        best
    }
    pub fn place(&self, part: &str) -> Option<&Place> {
        let part = part.to_lowercase();
        self.places.iter().find(|p| p.name.to_lowercase().contains(&part))
    }
}

/// What stands on a plot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlotKind {
    Terrace,
    /// A pair of council semis.
    Semi,
    /// A short council terrace: four houses under one roof.
    Row,
    /// A council garage court: a row of lock-ups behind a concrete apron.
    Garages,
    /// A private house of the eighties.
    Detached,
    /// A shop with a flat over it.
    Shop,
    /// A seafront guest house.
    Guest,
    /// A works unit.
    Shed,
    /// A village cottage.
    Cottage,
    /// A tower block or slab of flats in its own ground.
    Flats,
    /// The site of a named place.
    Place,
}

impl PlotKind {
    /// Frontage, depth, and the gap left before the next. A council house is 6 m wide with
    /// a 5.3 m front garden and a back garden of up to 21 m (a plot shortens its back garden,
    /// down to `min_depth`, where it would run into the plots behind).
    pub fn size(self) -> (f32, f32, f32) {
        match self {
            PlotKind::Terrace => (4.8, 14.4, 0.0),
            PlotKind::Semi => (12.0, 34.0, 2.6),
            PlotKind::Row => (24.0, 34.0, 2.6),
            PlotKind::Garages => (18.0, 15.0, 2.0),
            PlotKind::Detached => (12.0, 30.0, 3.0),
            PlotKind::Shop => (6.0, 24.0, 0.0),
            PlotKind::Guest => (7.2, 20.0, 0.0),
            PlotKind::Shed => (24.0, 30.0, 8.0),
            PlotKind::Cottage => (6.0, 16.0, 0.0),
            PlotKind::Flats => (30.0, 34.0, 26.0),
            PlotKind::Place => (64.0, 64.0, 0.0),
        }
    }
    /// The shortest a plot may be cut to fit (`size` gives the most it takes).
    pub(crate) fn min_depth(self) -> f32 {
        match self {
            PlotKind::Semi | PlotKind::Row => 19.0,
            PlotKind::Detached => 20.0,
            PlotKind::Shop => 15.0,
            k => k.size().1,
        }
    }
}

fn pt(tok: &str) -> Option<P> {
    let (a, b) = tok.split_once(',')?;
    Some([a.trim().parse().ok()?, b.trim().parse().ok()?])
}

/// Splits a line into words, keeping a "quoted name" as one.
fn words(l: &str) -> Vec<String> {
    let mut out = vec![];
    let mut cur = String::new();
    let mut quoted = false;
    for ch in l.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                if !quoted {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c if c.is_whitespace() && !quoted => {
                if !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                }
            }
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Kinds of landmark whose builders work in any frame, so that their site can face its road at
/// whatever angle the road runs (`sites::Site::square`).
pub(crate) fn free_site(kind: &str) -> bool {
    !site(kind).square
}

/// The site size of a kind of place (half the side of the square; 0: it takes none:
/// `sites::Site::half`).
fn site_half(kind: &str) -> f32 {
    site(kind).half
}

/// How a place stands on the road furniture by it, to which `snap_spots` moves it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Snap {
    None,
    /// On the front door of the nearest council house, facing its road.
    Door,
    /// At the back of the pavement of the nearest road with traffic, facing the road.
    Kerb,
    /// On the centre line of the nearest road, looking along it away from the road it leaves.
    Lane,
}

struct Parsed {
    layout: Layout,
    roads: Vec<Raw>,
    tags: Vec<(P, NodeKind, f32)>,
}

fn parse(text: &str, ctx: &mut Ctx) -> Result<Parsed, String> {
    // join continuation lines (those that start with white space) to the line before
    let mut lines: Vec<(usize, String)> = vec![];
    for (n, raw) in text.lines().enumerate() {
        let l = raw.split('#').next().unwrap();
        if l.trim().is_empty() {
            continue;
        }
        if l.starts_with(char::is_whitespace) && !lines.is_empty() {
            let last = lines.last_mut().unwrap();
            last.1.push(' ');
            last.1.push_str(l.trim());
        } else {
            lines.push((n + 1, l.trim().to_string()));
        }
    }
    let mut out = Parsed { layout: Layout::default(), roads: vec![], tags: vec![] };
    for (n, l) in lines {
        let err = |what: &str| format!("network.txt line {}: {}", n, what);
        let (head, tail) = match l.split_once(':') {
            Some((h, t)) => (h.to_string(), t.to_string()),
            None => (l.clone(), String::new()),
        };
        let w = words(&head);
        let pts: Result<Vec<P>, String> = tail.split_whitespace().map(|t| pt(t).ok_or_else(|| err(&format!("bad point '{}'", t)))).collect();
        let pts = pts?;
        let need = |k: usize| -> Result<(), String> { if pts.len() < k { Err(err(&format!("needs at least {} points after the colon", k))) } else { Ok(()) } };
        match w[0].as_str() {
            "road" => {
                need(2)?;
                let class = Class::from_key(w.get(1).map_or("", |s| s)).ok_or_else(|| err("unknown class of road"))?;
                let name = w.get(2).ok_or_else(|| err("a road needs a name (\"\" for none)"))?;
                let oneway = w.iter().skip(3).any(|x| x == "oneway");
                let straight = w.iter().skip(3).any(|x| x == "straight");
                // (an unadopted estate road ends in a turning head, as the generated closes do)
                let unadopted = w.iter().skip(3).any(|x| x == "unadopted");
                let line = if straight { resample(&pts, STEP) } else { spline(&pts, STEP) };
                out.roads.push(Raw { pts: line, class, name: ctx.name(name), oneway, unadopted, gen: false, head: unadopted });
            }
            "junction" => {
                let kind = match w.get(1).map_or("", |s| s) {
                    "roundabout" => NodeKind::Roundabout,
                    "mini" => NodeKind::Mini,
                    "signals" => NodeKind::Signals,
                    _ => return Err(err("junction is roundabout, mini or signals")),
                };
                let p = w.get(2).and_then(|t| pt(t)).ok_or_else(|| err("junction needs a point"))?;
                let r = w.get(3).and_then(|t| t.parse().ok()).unwrap_or(if kind == NodeKind::Roundabout { 16.0 } else { 0.0 });
                out.tags.push((p, kind, r));
            }
            "bridge" => out.layout.bridges.push(w.get(1).and_then(|t| pt(t)).ok_or_else(|| err("bridge needs a point"))?),
            "viaduct" => {
                let (a, b) = (w.get(1).and_then(|t| pt(t)), w.get(2).and_then(|t| pt(t)));
                out.layout.viaducts.push((a.ok_or_else(|| err("viaduct needs two points"))?, b.ok_or_else(|| err("viaduct needs two points"))?));
            }
            "rail" => {
                need(2)?;
                out.layout.rail.push(Rail { name: w.get(1).cloned().unwrap_or_default(), pts: spline(&pts, STEP) });
            }
            "water" => {
                need(2)?;
                let width = w.get(1).and_then(|t| t.parse().ok()).ok_or_else(|| err("water needs a width"))?;
                out.layout.water.push(Water { name: w.get(2).cloned().unwrap_or_default(), width, pts: spline(&pts, STEP) });
            }
            "coast" => {
                need(2)?;
                if pts.windows(2).any(|p| p[1][1] <= p[0][1]) {
                    return Err(err("the coast runs from north to south (z rising)"));
                }
                out.layout.coast = pts;
            }
            "district" => {
                need(3)?;
                let pattern = PATTERNS.iter().find(|p| Some(p.0) == w.get(1).map(|s| s.as_str())).ok_or_else(|| err("unknown district pattern"))?.1;
                let name = w.get(2).ok_or_else(|| err("a district needs a name"))?.clone();
                let mut params = vec![];
                for kv in w.iter().skip(3) {
                    let (k, v) = kv.split_once('=').ok_or_else(|| err("district options are key=value"))?;
                    params.push((k.to_string(), v.parse().map_err(|_| err("district option values are numbers"))?));
                }
                let seed = name.bytes().fold(2166136261u32, |h, b| (h ^ b as u32).wrapping_mul(16777619));
                out.layout.districts.push(District { pattern, bb: bbox(&pts), name, poly: pts, params, seed });
            }
            "rise" => {
                need(1)?;
                let h: f32 = w.get(1).and_then(|t| t.parse().ok()).ok_or_else(|| err("rise needs a height in metres"))?;
                let reach: f32 = w.get(2).and_then(|t| t.parse().ok()).filter(|r: &f32| *r > 0.0).ok_or_else(|| err("rise needs a reach in metres"))?;
                out.layout.rises.push(Rise { h, reach, bb: bbox(&pts), pts });
            }
            "hill" => {
                let name = w.get(1).ok_or_else(|| err("a hill needs a name"))?;
                let p = w.get(2).and_then(|t| pt(t)).ok_or_else(|| err("a hill needs its summit's point"))?;
                let profile = w.get(3).ok_or_else(|| err("a hill needs a profile (map/data/<profile>.txt)"))?;
                out.layout.hills.push(super::hill::Hill::new(name, p, profile).map_err(|e| err(&e))?);
            }
            "area" => {
                need(3)?;
                out.layout.areas.push(Area { kind: w.get(1).ok_or_else(|| err("an area needs a kind"))?.clone(), name: w.get(2).cloned().unwrap_or_default(), bb: bbox(&pts), poly: pts });
            }
            "place" => {
                let kind = w.get(1).ok_or_else(|| err("a place needs a kind"))?.clone();
                let name = w.get(2).ok_or_else(|| err("a place needs a name"))?.clone();
                let p = w.get(3).and_then(|t| pt(t)).ok_or_else(|| err("a place needs a point"))?;
                out.layout.places.push(Place { half: site_half(&kind), kind, name, x: p[0], z: p[1], face: [0.0, 1.0] });
            }
            "humps" => {
                let name = w.get(1).ok_or_else(|| err("humps needs a street's name"))?.clone();
                let cushions = match w.get(2).map(|s| s.as_str()) {
                    None => false,
                    Some("cushions") => true,
                    Some(_) => return Err(err("humps \"<street>\" [cushions]")),
                };
                out.layout.humps.push((name, cushions));
            }
            k => return Err(err(&format!("unknown keyword '{}'", k))),
        }
    }
    if out.roads.is_empty() {
        return Err("network.txt: no roads".into());
    }
    Ok(out)
}

/// The corners of a place's square site.
pub(crate) fn site_corners(p: &Place) -> [P; 4] {
    let (f, t) = (p.face, [-p.face[1], p.face[0]]);
    let c = [p.x, p.z];
    let h = p.half;
    [add(add(c, mul(f, h)), mul(t, -h)), add(add(c, mul(f, h)), mul(t, h)), add(add(c, mul(f, -h)), mul(t, h)), add(add(c, mul(f, -h)), mul(t, -h))]
}

/// Country lanes: a loose, wandering mesh over everything that is not town, moor too rough, or sea.
fn lanes(ctx: &mut Ctx, layout: &Layout) {
    const SP: f32 = 560.0;
    let (i0, i1, j0, j1) = (-14, 1, -11, 10);
    let point = |gi: i32, gj: i32| -> Option<P> {
        let h = hash(gi, gj, 301);
        let p = [gi as f32 * SP + ((h % 420) as f32 - 210.0), gj as f32 * SP + (((h >> 10) % 420) as f32 - 210.0)];
        if p[0] > layout.shore(p[1]) - 140.0 {
            return None;
        }
        if layout.districts.iter().any(|d| d.contains(p) || (p[0] > d.bb.0 - 60.0 && p[0] < d.bb.2 + 60.0 && p[1] > d.bb.1 - 60.0 && p[1] < d.bb.3 + 60.0 && poly_dist(&d.poly, p) < 60.0)) || layout.area_at(p).is_some() {
            return None;
        }
        // (no lane over a hill: its point is moved off, or dropped)
        if layout.hills.iter().any(|hl| hl.keeps(p, 160.0)) {
            return None;
        }
        if crate::terrain::ruggedness(p[0], p[1]) > 0.5 && (h >> 20) % 3 != 0 {
            return None;
        }
        Some(p)
    };
    let mut k = 0u32;
    for gj in j0..=j1 {
        for gi in i0..=i1 {
            let Some(p) = point(gi, gj) else { continue };
            for (di, dj) in [(1, 0), (0, 1)] {
                let Some(q) = point(gi + di, gj + dj) else { continue };
                let h = hash(gi * 2 + di, gj * 2 + dj, 302);
                if h % 100 >= 80 {
                    continue;
                }
                let d = dist(p, q);
                let perp = left(unit(sub(q, p)));
                let off = |s: u32| ((h >> s) % 200) as f32 / 100.0 - 1.0;
                let ctrl = [p, add(lerp(p, q, 0.3), mul(perp, off(8) * 0.13 * d)), add(lerp(p, q, 0.68), mul(perp, off(16) * 0.13 * d)), q];
                let line = spline(&ctrl, STEP);
                let mid = lerp(p, q, 0.5);
                let class = if crate::terrain::ruggedness(mid[0], mid[1]) > 0.45 { Class::Track } else { Class::Lane };
                k += 1;
                let name = patterns::street_name(ctx, Theme::Country, 9000 + k * 7);
                // the parts outside the town, each run on into it where it was cut off
                let mut run: Vec<P> = vec![];
                let n = line.len();
                for (i, pp) in line.iter().enumerate() {
                    let inside = layout.district_at(*pp).is_some() || layout.hills.iter().any(|hl| hl.keeps(*pp, 0.0));
                    if !inside {
                        run.push(*pp);
                    }
                    if inside || i + 1 == n {
                        if run.len() > 12 {
                            ctx.add_gen(Raw { pts: std::mem::take(&mut run), class, name, oneway: false, unadopted: false, gen: true, head: false }, 70.0, 80.0);
                        }
                        run.clear();
                    }
                }
            }
        }
    }
}

/// A farmyard in its own frame (`town::graph` builds it): local x across, local -z its open
/// front, which looks along the farm's `face` to its road; the house and the barn at the back.
/// (x0, z0, x1, z1) about the farm's point.
pub(crate) const FARM_YARD: (f32, f32, f32, f32) = (-22.0, -6.0, 20.0, 22.0);

/// Points over a farmyard standing at `p` and looking along `face`, `grow` metres larger each
/// way: a 3 x 3 grid, corners first along the front (indices 0, 2, 6, 8 are the corners), then
/// every 4 m between for a closer look.
pub(crate) fn farm_yard(p: P, face: P, grow: f32) -> Vec<P> {
    let (x0, z0, x1, z1) = (FARM_YARD.0 - grow, FARM_YARD.1 - grow, FARM_YARD.2 + grow, FARM_YARD.3 + grow);
    // as `F::facing` turns it: local +x along (-face.z, face.x), local +z along -face
    let at = |x: f32, z: f32| add(p, add(mul([-face[1], face[0]], x), mul(face, -z)));
    let mut v: Vec<P> = (0..9).map(|k| at(x0 + (x1 - x0) * (k % 3) as f32 / 2.0, z0 + (z1 - z0) * (k / 3) as f32 / 2.0)).collect();
    let (nx, nz) = (((x1 - x0) / 4.0).ceil() as usize, ((z1 - z0) / 4.0).ceil() as usize);
    for i in 0..=nx {
        for j in 0..=nz {
            v.push(at(x0 + (x1 - x0) * i as f32 / nx as f32, z0 + (z1 - z0) * j as f32 / nz as f32));
        }
    }
    v
}

/// The nearest point of a road a track may join, and how far: every fourth metre or so of every
/// road but the bypass, the alleys and the footpaths.
fn nearest_for_track(ctx: &Ctx, p: P) -> Option<(f32, P)> {
    let mut best: Option<(f32, P)> = None;
    for r in &ctx.raws {
        if matches!(r.class, Class::Dual | Class::Alley | Class::Path) {
            continue;
        }
        for q in r.pts.iter().step_by(2) {
            let d = dist(*q, p);
            if best.map_or(true, |b| d < b.0) {
                best = Some((d, *q));
            }
        }
    }
    best
}

/// Each farm, once every road but the tracks is laid out, turns its yard to the nearest road and
/// stands back from it, or aside, until none of the yard (`farm_yard`) is on a road or its verge:
/// Cold Keld Farm's barn stood on Keld Lane, and a lane ran through Carr House Farm's house.
fn stand_farms_back(ctx: &Ctx, layout: &mut Layout) {
    for pl in layout.places.iter_mut().filter(|p| site(&p.kind).track == Track::Yard) {
        let p = [pl.x, pl.z];
        let Some((d, q)) = nearest_for_track(ctx, p) else { continue };
        if d < 1.0 || d > 900.0 {
            continue;
        }
        let f = unit(sub(q, p));
        let ok = |c: P| farm_yard(c, f, 0.0).iter().all(|y| ctx.clear_of_roads(*y, 2.0) >= 0.5);
        if let Some(c) = site_tries().into_iter().map(|t| add(p, add(mul(f, -t.0), mul([-f[1], f[0]], t.1)))).find(|c| ok(*c)) {
            pl.face = f;
            pl.x = c[0];
            pl.z = c[1];
        }
    }
}

/// A track from each farm (and the like) to the nearest road.
fn tracks(ctx: &mut Ctx, layout: &Layout) {
    for pl in layout.places.iter() {
        let track = site(&pl.kind).track;
        if track == Track::None {
            continue;
        }
        let p = [pl.x, pl.z];
        let Some((d, q)) = nearest_for_track(ctx, p) else { continue };
        if d < 26.0 || d > 900.0 {
            continue;
        }
        let h = hash(name_key(&pl.name), 7, 303);
        let perp = left(unit(sub(q, p)));
        // a farm's from the gate in front of its yard (it ran out through the barn when the
        // road was behind it)
        let start = if track == Track::Yard { add(p, mul(pl.face, FARM_YARD.1.abs() + 4.0)) } else { add(p, mul(unit(sub(q, p)), 14.0)) };
        let ctrl = [start, add(lerp(start, q, 0.5), mul(perp, ((h % 200) as f32 / 100.0 - 1.0) * 0.12 * d)), q];
        ctx.add_gen(Raw { pts: spline(&ctrl, STEP), class: Class::Track, name: 0, oneway: false, unadopted: false, gen: true, head: false }, 16.0, 0.0);
    }
}

/// Builds the whole network from the text of `network.txt`.
/// A key for a name (a named place's), not hanging on where it comes in `network.txt`
/// (`Net::place_key`).
pub(crate) fn name_key(name: &str) -> i32 {
    let h = name.bytes().fold(0x811c_9dc5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
    hash(h as i32, 0, 0x0e06_e5a4) as i32
}

/// The streets of a district, laid out by its pattern with the district's own numbers or the
/// pattern's.
fn district_streets(ctx: &mut Ctx, d: &District) {
    let deg = |k: &str, def: f32| d.param(k).unwrap_or(def).to_radians();
    let auto_angle = (hash(d.seed as i32, 0, 4) % 90) as f32 - 45.0;
    match d.pattern {
        Pattern::Terraces => patterns::grid(
            ctx, d,
            GridOpt {
                angle: deg("angle", auto_angle), row: d.param("row").unwrap_or(47.0),
                block: d.param("block").unwrap_or(104.0 + (hash(d.seed as i32, 1, 4) % 40) as f32), alleys: true,
                long: Class::Terrace, cross: Class::Terrace, margin: d.param("margin").unwrap_or(30.0), reach: 62.0,
                theme: Theme::Victorian
            }
        ),
        Pattern::Centre => patterns::grid(
            ctx, d,
            GridOpt {
                angle: deg("angle", auto_angle), row: d.param("row").unwrap_or(78.0),
                block: d.param("block").unwrap_or(112.0), alleys: false, long: Class::Street, cross: Class::Street,
                margin: d.param("margin").unwrap_or(34.0), reach: 66.0, theme: Theme::Victorian
            }
        ),
        Pattern::Works => patterns::grid(
            ctx, d,
            GridOpt {
                angle: deg("angle", auto_angle), row: d.param("row").unwrap_or(124.0),
                block: d.param("block").unwrap_or(176.0), alleys: false, long: Class::Street, cross: Class::Street,
                margin: d.param("margin").unwrap_or(44.0), reach: 80.0, theme: Theme::Works
            }
        ),
        Pattern::Front => patterns::grid(
            ctx, d,
            GridOpt {
                angle: deg("angle", 90.0), row: d.param("row").unwrap_or(500.0),
                block: d.param("block").unwrap_or(96.0), alleys: false, long: Class::Street, cross: Class::Street,
                margin: d.param("margin").unwrap_or(11.0), reach: 50.0, theme: Theme::Victorian
            }
        ),
        Pattern::Avenues => patterns::grid(
            ctx, d,
            GridOpt {
                angle: deg("angle", auto_angle), row: d.param("row").unwrap_or(74.0),
                block: d.param("block").unwrap_or(400.0), alleys: false, long: Class::Estate, cross: Class::Estate,
                margin: d.param("margin").unwrap_or(34.0), reach: 62.0, theme: Theme::Council
            }
        ),
        Pattern::Estate => {
            let per = *cumlen(&d.poly).last().unwrap() + dist(d.poly[0], d.poly[d.poly.len() - 1]);
            patterns::rings(
                ctx, d,
                RingOpt {
                    first: d.param("first").unwrap_or(52.0), spacing: d.param("spacing").unwrap_or(60.0),
                    class: Class::Estate, theme: Theme::Council, max: d.param("rings").unwrap_or(5.0) as usize,
                    gates: d.param("gates").unwrap_or((per / 330.0).round().clamp(2.0, 6.0)) as usize, edge: 26.0,
                    infill: d.param("infill").unwrap_or(50.0)
                }
            )
        }
        Pattern::Towers => patterns::rings(ctx, d, RingOpt { first: d.param("first").unwrap_or(48.0), spacing: 140.0, class: Class::Estate, theme: Theme::Council, max: 1, gates: 2, edge: 20.0, infill: 0.0 }),
        // a village is its authored lanes and the cottages along them
        Pattern::Village => {}
        Pattern::Closes => patterns::closes(ctx, d, Theme::Private),
    }
}

pub fn build(text: &str) -> Result<Net, String> {
    let mut ctx = Ctx::new();
    let Parsed { mut layout, roads, tags } = parse(text, &mut ctx)?;
    for r in &roads {
        ctx.add(r.clone());
    }
    // every place with a site faces the nearest authored road, and is moved to stand at its edge
    for pl in layout.places.iter_mut() {
        let p = [pl.x, pl.z];
        let mut best: Option<(f32, P, Class)> = None;
        for r in &roads {
            if matches!(r.class, Class::Dual) {
                continue;
            }
            for w in r.pts.windows(2) {
                let (d, t) = seg_dist(p, w[0], w[1]);
                if best.map_or(true, |b| d < b.0) {
                    best = Some((d, lerp(w[0], w[1], t), r.class));
                }
            }
        }
        if let Some((d, q, class)) = best {
            if d > 1.0 && d < 400.0 {
                let f = unit(sub(q, p));
                if pl.half == 0.0 {
                    pl.face = f;
                    continue;
                }
                // a landmark whose builder takes any frame faces its road square on; the others
                // (the supermarkets, the works, the station) are square to the map, their front
                // the nearest of north, south, east and west to the road. Either way the site
                // stands back from the road until no part of it is in it
                pl.face = if free_site(&pl.kind) { f } else if f[0].abs() > f[1].abs() { [f[0].signum(), 0.0] } else { [0.0, f[1].signum()] };
                if d < 160.0 {
                    let mut c = add(q, mul(pl.face, -(class.corridor() + 0.5 + pl.half)));
                    let (fa, ta) = (pl.face, [-pl.face[1], pl.face[0]]);
                    for _ in 0..40 {
                        let h = pl.half;
                        let clear = (0..20).all(|k| {
                            let t = (k % 5) as f32 / 2.0 - 1.0;
                            let (a, b) = match k / 5 {
                                0 => (t * h, -h),
                                1 => (t * h, h),
                                2 => (-h, t * h),
                                _ => (h, t * h),
                            };
                            ctx.near(add(c, add(mul(ta, a), mul(fa, b))), 30.0) > 10.4
                        });
                        if clear {
                            break;
                        }
                        c = add(c, mul(pl.face, -2.0));
                    }
                    // that looks only at points 16 m apart round the edge and keeps every road
                    // 10.4 m off whatever its width: The Miners Arms stood across School Lane,
                    // which runs through its site from front to back. Unless the whole square is
                    // clear of every authored road's pavement, it stands back further or slides
                    // along its road (the nearest that is clear, up to 80 m back and 24 m either
                    // way). Only a site an authored road runs deep into, though: one that comes a
                    // few metres onto a pavement is left to `resite`, after the streets are laid
                    // out round it, which moves nothing but the site (the streets keep away from
                    // where a site stands, and moving it first moves them too).
                    let hh = pl.half;
                    let clear = |c: P, m: f32| (0..=16).all(|i| (0..=16).all(|j| ctx.clear_of_roads(add(c, add(mul(ta, hh * (i as f32 / 8.0 - 1.0)), mul(fa, hh * (j as f32 / 8.0 - 1.0)))), 2.0) >= m));
                    if site(&pl.kind).resite && !clear(c, -3.0) {
                        let start = add(q, mul(fa, -(class.corridor() + 0.5 + pl.half)));
                        if let Some(t) = site_tries().into_iter().map(|t| add(start, add(mul(fa, -t.0), mul(ta, t.1)))).find(|c| clear(*c, 0.5)) {
                            c = t;
                        }
                    }
                    pl.x = c[0];
                    pl.z = c[1];
                }
            }
        }
    }
    // what generated roads may not cross or enter
    for r in &layout.rail {
        ctx.barrier(&r.pts, 15.0);
    }
    // nothing generated meets a viaduct's road on the span, nor passes under its arches
    for &(a, b) in &layout.viaducts {
        ctx.barrier(&[a, b], 30.0);
    }
    for w in &layout.water {
        if w.width >= 6.0 {
            ctx.barrier(&w.pts, w.width * 0.5 + 8.0);
        }
    }
    for r in roads.iter().filter(|r| r.class == Class::Dual) {
        ctx.barrier(&r.pts, 30.0);
    }
    for a in &layout.areas {
        ctx.keep_out.push((a.poly.clone(), a.bb));
    }
    for pl in layout.places.iter().filter(|p| p.half > 0.0) {
        let grown = Place { half: pl.half + 3.0, kind: String::new(), name: String::new(), ..*pl };
        let c = site_corners(&grown).to_vec();
        ctx.keep_out.push((c.clone(), bbox(&c)));
    }
    if !layout.coast.is_empty() {
        let mut sea: Vec<P> = vec![];
        let (zn, zs) = (layout.coast[0][1] - 4000.0, layout.coast[layout.coast.len() - 1][1] + 4000.0);
        let mut z = zn;
        while z <= zs {
            sea.push([layout.shore(z) - 70.0, z]);
            z += 40.0;
        }
        sea.push([9000.0, zs]);
        sea.push([9000.0, zn]);
        let b = bbox(&sea);
        ctx.keep_out.push((sea, b));
    }
    for d in &layout.districts {
        district_streets(&mut ctx, d);
    }
    lanes(&mut ctx, &layout);
    stand_farms_back(&ctx, &mut layout);
    tracks(&mut ctx, &layout);
    let (nodes, edges) = planarize(&ctx.raws, &layout.bridges, &tags);
    let names = std::mem::take(&mut ctx.names);
    let mut net = Net::new(nodes, edges, names, layout);
    resite(&mut net);
    plots(&mut net, &ctx);
    net.index_plots();
    net.blocks = blocks(&net);
    snap_spots(&mut net);
    Ok(net)
}

/// Where a site that is not clear of the roads is tried, nearest first: (metres further back
/// from its road, metres along it), up to 80 m back and 24 m either way.
fn site_tries() -> Vec<(f32, f32)> {
    let mut tries: Vec<(f32, f32)> = (0..40).flat_map(|b| (-6..=6).map(move |s| (b as f32 * 2.0, s as f32 * 4.0))).collect();
    tries.sort_by(|x, y| (x.0 + x.1.abs()).total_cmp(&(y.0 + y.1.abs())));
    tries
}

/// Every named place's site is moved, if it must be, until the whole of its square is clear of
/// every road's pavement, generated streets included: the sites are stood back from the authored
/// roads before the districts' streets are laid out (`build`), and the streets then keep only
/// their centre lines 3 m off. The Post Office's site reached over Dorman Street, The Wagon and
/// Horses' over Chapel Street (P26). It stands back further from its road, or slides along it, to the
/// nearest place that is clear (up to 16 m back and 24 m either way); the streets are left as
/// they are, so that nothing else in the town moves. (Not the station: `station.rs` builds it
/// from the railway, and its site is grass.)
fn resite(net: &mut Net) {
    for k in 0..net.layout.places.len() {
        let pl = &net.layout.places[k];
        if pl.half == 0.0 || !site(&pl.kind).resite {
            continue;
        }
        let (fa, ta, h) = (pl.face, [-pl.face[1], pl.face[0]], pl.half);
        let clear = |c: P, m: f32| {
            (0..=16).all(|i| (0..=16).all(|j| net.clearance(add(c, add(mul(ta, h * (i as f32 / 8.0 - 1.0)), mul(fa, h * (j as f32 / 8.0 - 1.0)))), |_| true, |c| c.corridor()) >= m))
        };
        let at = [pl.x, pl.z];
        // (a hand's breadth onto the back of a pavement is let be, `graph::SITE_SLACK`)
        if clear(at, -0.3) {
            continue;
        }
        // (no further back than 16 m, and its front no further from a road than it was, give
        // or take a couple of metres: it still faces its road across its forecourt)
        let front = |c: P| net.nearest(c[0] + fa[0] * h, c[1] + fa[1] * h, 80.0).map_or(80.0, |hit| hit.d);
        let was = front(at);
        let tries = site_tries();
        if let Some(c) = tries.iter().filter(|t| t.0 <= 16.0).map(|t| add(at, add(mul(fa, -t.0), mul(ta, t.1)))).find(|c| clear(*c, 0.5) && front(*c) <= was + 2.0) {
            let pl = &mut net.layout.places[k];
            pl.x = c[0];
            pl.z = c[1];
        }
    }
}

/// The places that stand on a road's furniture rather than beside it are moved onto it, so that
/// they stay put on a house or a pavement when the streets round them are laid out again:
/// a `door` to the front door of the nearest council or private house (facing its road), a
/// `phonebox` to the back of the pavement of the nearest road (its door to the road), a `gate`
/// onto the centre line of the nearest road (looking along it, away from the road it leaves).
fn snap_spots(net: &mut Net) {
    for k in 0..net.layout.places.len() {
        let (kind, p) = (net.layout.places[k].kind.clone(), [net.layout.places[k].x, net.layout.places[k].z]);
        let found: Option<(P, P)> = match site(&kind).snap {
            Snap::Door => {
                let mut best: Option<(f32, P, P)> = None;
                for i in net.plots_in(p[0] - 60.0, p[1] - 60.0, p[0] + 60.0, p[1] + 60.0) {
                    let pl = &net.plots[i as usize];
                    let (n, ex) = ([pl.nx, pl.nz], [pl.nz, -pl.nx]);
                    let (houses, inset) = match pl.kind {
                        PlotKind::Semi => (2, 5.3),
                        PlotKind::Row => ((pl.w / 6.0).round() as usize, 5.3),
                        _ => continue,
                    };
                    for h in 0..houses {
                        // as `council_block` hangs them: in pairs, back to back where two meet
                        let x = if h % 2 == 0 { (h + 1) as f32 * 6.0 - 1.12 } else { h as f32 * 6.0 + 1.12 };
                        let d = add(add([pl.x, pl.z], mul(ex, x - pl.w * 0.5)), mul(n, inset));
                        if best.map_or(true, |b| dist(d, p) < b.0) {
                            best = Some((dist(d, p), d, mul(n, -1.0)));
                        }
                    }
                }
                best.map(|b| (b.1, b.2))
            }
            Snap::Kerb => net.nearest_where(p[0], p[1], 40.0, |_, e| e.class.traffic()).map(|h| {
                let ed = &net.edges[h.edge as usize];
                let (q, d) = ed.at(h.s);
                let side = if h.off >= 0.0 { 1.0 } else { -1.0 };
                let l = mul(left(d), side);
                (add(q, mul(l, ed.class.corridor() - 0.7)), mul(l, -1.0))
            }),
            Snap::Lane => net.nearest_where(p[0], p[1], 40.0, |_, _| true).map(|h| {
                let ed = &net.edges[h.edge as usize];
                let (q, d) = ed.at(h.s);
                // the way on, from the end of the lane nearer its road
                (q, if h.s < ed.len * 0.5 { d } else { mul(d, -1.0) })
            }),
            Snap::None => None,
        };
        if let Some((q, f)) = found {
            let pl = &mut net.layout.places[k];
            pl.x = q[0];
            pl.z = q[1];
            pl.face = f;
        }
    }
}

fn overlap(a: &[P; 4], b: &[P; 4]) -> bool {
    // separating axes of two rectangles
    for q in [a, b] {
        for k in 0..2 {
            let ax = unit(sub(q[k + 1], q[k]));
            let pr = |r: &[P; 4]| r.iter().fold((f32::MAX, f32::MIN), |m, p| (m.0.min(dot(*p, ax)), m.1.max(dot(*p, ax))));
            let (pa, pb) = (pr(a), pr(b));
            if pa.1 <= pb.0 + 0.25 || pb.1 <= pa.0 + 0.25 {
                return false;
            }
        }
    }
    true
}

/// What a district builds on a frontage of a given class of road.
fn plot_kind(pattern: Pattern, class: Class) -> Option<PlotKind> {
    Some(match (pattern, class) {
        // a footpath through the terraces has houses facing it over little front gardens
        (Pattern::Terraces, Class::Path) => PlotKind::Terrace,
        (_, Class::Alley | Class::Path | Class::Track | Class::Dual) => return None,
        (Pattern::Centre, _) => PlotKind::Shop,
        (Pattern::Terraces, Class::Main) => PlotKind::Shop,
        (Pattern::Terraces, _) => PlotKind::Terrace,
        (Pattern::Estate | Pattern::Avenues, _) => PlotKind::Semi,
        (Pattern::Closes, _) => PlotKind::Detached,
        (Pattern::Works, _) => PlotKind::Shed,
        (Pattern::Towers, Class::Estate) => PlotKind::Flats,
        (Pattern::Towers, _) => return None,
        (Pattern::Village, _) => PlotKind::Cottage,
        (Pattern::Front, _) => PlotKind::Guest,
    })
}

/// May a plot stand where it is drawn: clear of every road (its own included, on the inside of a
/// bend), of water, rail and open spaces, inside its own district and off any roundabout or
/// turning head? (`own`: the edge whose frontage it is on. Other plots are the caller's business.)
fn plot_ok(net: &Net, ctx: &Ctx, plot: &Plot, own: u32) -> bool {
    let c = plot.corners();
    let back = lerp(c[2], c[3], 0.5);
    let mid = plot.centre();
    for (i, q) in [c[0], c[1], c[2], c[3], back, mid, lerp(c[0], c[3], 0.5), lerp(c[1], c[2], 0.5)].into_iter().enumerate() {
        if let Some(h) = net.nearest(q[0], q[1], 24.0) {
            // (the front corners may come a little onto the back of the pavement on the
            // inside of a bend: it is only the garden wall)
            let lim = net.edges[h.edge as usize].class.corridor() + if i < 2 && h.edge == own { -1.6 } else { 0.3 };
            if h.d < lim {
                return false;
            }
        }
        if i >= 2 && (!ctx.open(q) || net.layout.land(q) != Land::District(plot.district)) {
            return false;
        }
    }
    for nidx in net.nodes_in(mid[0] - 50.0, mid[1] - 50.0, mid[0] + 50.0, mid[1] + 50.0) {
        let nd = &net.nodes[nidx as usize];
        if nd.r > 0.0 && c.iter().chain([mid].iter()).any(|q| dist(*q, [nd.x, nd.z]) < nd.r + 5.0) {
            return false;
        }
    }
    true
}

/// The corners of a council estate's junctions: a pair of semis set across each, facing the
/// junction over a small green, so that the street's two frontages turn the corner instead of
/// leaving the flank of a back garden to it. Each is (the plot, the corner it stands at).
fn corner_plots(net: &Net, ctx: &Ctx) -> Vec<Plot> {
    let mut out = vec![];
    for node in net.nodes.iter() {
        let m = node.out.len();
        if m < 3 || matches!(node.kind, NodeKind::Roundabout | NodeKind::Head) {
            continue;
        }
        let c0 = [node.x, node.z];
        for k in 0..m {
            let ((ea, ab), (eb, bb)) = (node.out[k], node.out[(k + 1) % m]);
            let (a, b) = (&net.edges[ea as usize], &net.edges[eb as usize]);
            let fronted = |c: Class| matches!(c, Class::Estate | Class::Street | Class::Main | Class::A);
            if !fronted(a.class) || !fronted(b.class) || (a.class != Class::Estate && b.class != Class::Estate) {
                continue;
            }
            let dir = |e: &Edge, at_b: bool| {
                let s = (e.len * 0.5).min(14.0);
                if at_b { unit(sub(e.at(e.len - s).0, e.pts[e.pts.len() - 1])) } else { unit(sub(e.at(s).0, e.pts[0])) }
            };
            let (da, db) = (dir(a, ab), dir(b, bb));
            // the corner between the two arms: between 60 and 135 degrees, or it is no corner
            let cosine = dot(da, db);
            if !(-0.7..=0.5).contains(&cosine) {
                continue;
            }
            let bis = unit(add(da, db));
            // the back of each road's pavement on the corner's side, and where the two lines meet
            let side = |d: P| unit(sub(bis, mul(d, dot(bis, d))));
            let (pa, pb) = (add(c0, mul(side(da), a.class.corridor() + 0.4)), add(c0, mul(side(db), b.class.corridor() + 0.4)));
            let den = cross(da, db);
            if den.abs() < 0.3 {
                continue;
            }
            let t = cross(sub(pb, pa), db) / den;
            let corner = add(pa, mul(da, t));
            if dist(corner, c0) > 40.0 || dot(sub(corner, c0), bis) <= 0.0 {
                continue;
            }
            let (w, _, _) = PlotKind::Semi.size();
            // far enough up the bisector for the two front corners to clear both pavements
            let half_angle = (0.5 * cosine.clamp(-1.0, 1.0).acos()).tan().max(0.3);
            let front = add(corner, mul(bis, w * 0.5 / half_angle + 0.6));
            let Land::District(di) = net.layout.land(add(front, mul(bis, 9.0))) else { continue };
            if !matches!(net.layout.districts[di as usize].pattern, Pattern::Estate | Pattern::Avenues) {
                continue;
            }
            let plot = Plot { x: front[0], z: front[1], nx: bis[0], nz: bis[1], w, d: PlotKind::Semi.min_depth(), kind: PlotKind::Semi, edge: ea, run: 0, district: di, place: u16::MAX };
            if plot_ok(net, ctx, &plot, u32::MAX) && !out.iter().any(|o: &Plot| overlap(&plot.corners(), &o.corners())) {
                out.push(plot);
            }
        }
    }
    out
}

fn plots(net: &mut Net, ctx: &Ctx) {
    const C: f32 = 24.0;
    let mut placed: Vec<Plot> = vec![];
    let mut grid: HashMap<(i32, i32), Vec<u32>> = HashMap::new();
    let cell = |p: P| ((p[0] / C).floor() as i32, (p[1] / C).floor() as i32);
    let free_but = |placed: &Vec<Plot>, grid: &HashMap<(i32, i32), Vec<u32>>, c: &[P; 4], but: u32| -> bool {
        let b = bbox(c);
        let (a, d) = (cell([b.0 - 66.0, b.1 - 66.0]), cell([b.2 + 66.0, b.3 + 66.0]));
        for j in a.1..=d.1 {
            for i in a.0..=d.0 {
                if let Some(v) = grid.get(&(i, j)) {
                    if v.iter().any(|k| *k != but && overlap(c, &placed[*k as usize].corners())) {
                        return false;
                    }
                }
            }
        }
        true
    };
    let free = |placed: &Vec<Plot>, grid: &HashMap<(i32, i32), Vec<u32>>, c: &[P; 4]| free_but(placed, grid, c, u32::MAX);
    // the sites of the named places come first
    for (k, pl) in net.layout.places.iter().enumerate().filter(|p| p.1.half > 0.0) {
        let front = add([pl.x, pl.z], mul(pl.face, pl.half));
        let p = Plot { x: front[0], z: front[1], nx: -pl.face[0], nz: -pl.face[1], w: pl.half * 2.0, d: pl.half * 2.0, kind: PlotKind::Place, edge: u32::MAX, run: 0, district: u16::MAX, place: k as u16 };
        grid.entry(cell(p.centre())).or_default().push(placed.len() as u32);
        placed.push(p);
    }
    // then the pairs that turn the corners of the council estates
    for p in corner_plots(net, ctx) {
        if free(&placed, &grid, &p.corners()) {
            grid.entry(cell(p.centre())).or_default().push(placed.len() as u32);
            placed.push(p);
        }
    }
    let mut order: Vec<u32> = (0..net.edges.len() as u32).collect();
    order.sort_by_key(|e| (net.edges[*e as usize].class.rank(), net.ekey(*e), *e));
    for e in order {
        let ed = &net.edges[e as usize];
        if matches!(ed.class, Class::Alley | Class::Track | Class::Dual) {
            continue;
        }
        let corridor = ed.class.corridor() + 0.4;
        for side in [1.0f32, -1.0] {
            let mut s = ed.ta + 1.0;
            let mut run = 0u16;
            let end = ed.len - ed.tb - 1.0;
            // where a short terrace was tried and did not fit (a pair goes there instead)
            let mut no_row = f32::NAN;
            while s < end {
                let (p0, d0) = ed.at(s);
                let n0 = mul(left(d0), side);
                let probe = add(p0, mul(n0, corridor + 8.0));
                let Land::District(di) = net.layout.land(probe) else {
                    s += 6.0;
                    run = 0;
                    continue;
                };
                let Some(mut kind) = plot_kind(net.layout.districts[di as usize].pattern, ed.class) else {
                    s += 12.0;
                    run = 0;
                    continue;
                };
                if kind == PlotKind::Semi {
                    // on a council estate a short terrace about every other time, and here and
                    // there a garage court (not on the main roads)
                    let h = hash(net.ekey(e), (s * 0.25) as i32 + if side > 0.0 { 0 } else { 5000 }, 79);
                    if h % 100 < 55 && s != no_row {
                        kind = PlotKind::Row;
                    } else if h % 100 > 95 && ed.class == Class::Estate {
                        kind = PlotKind::Garages;
                    }
                }
                // a corner shop at the end of a terraced street where it meets another, one
                // corner in three
                if kind == PlotKind::Terrace && ed.class != Class::Path && run == 0 && s < ed.ta + 1.5 && net.nodes[ed.a as usize].out.len() >= 3 && hash(net.ekey(e), side as i32, 87) % 3 == 0 {
                    kind = PlotKind::Shop;
                }
                let (mut w, _, mut gap) = kind.size();
                // (a pair keeps room for a drive between it and the next; a row has a passage)
                gap = match kind {
                    PlotKind::Semi => 2.2,
                    PlotKind::Row => 1.8,
                    _ => gap,
                };
                // and every other short terrace is of six
                if kind == PlotKind::Row && hash(net.ekey(e), (s * 0.25) as i32, 83) % 2 == 0 {
                    w = 36.0;
                }
                if s + w > end {
                    if kind == PlotKind::Row {
                        // no room for four at the end of the street: a pair will do
                        no_row = s;
                        continue;
                    }
                    break;
                }
                let (p, d) = ed.at(s + w * 0.5);
                let n = mul(left(d), side);
                let front = add(p, mul(n, corridor));
                // every plot is first laid out at its shortest, so that the frontages of the
                // roads behind and beside it get their houses too; the back gardens are let
                // out afterwards into whatever land is left (below)
                let plot = Plot { x: front[0], z: front[1], nx: n[0], nz: n[1], w, d: kind.min_depth(), kind, edge: e, run, district: di, place: u16::MAX };
                let found = (plot_ok(net, ctx, &plot, e) && free(&placed, &grid, &plot.corners())).then_some(plot);
                if found.is_none() && kind == PlotKind::Row {
                    no_row = s;
                    continue;
                }
                if let Some(plot) = found {
                    let mid = plot.centre();
                    grid.entry(cell(mid)).or_default().push(placed.len() as u32);
                    placed.push(plot);
                    s += w + gap;
                    run += 1;
                } else {
                    s += 1.0;
                    run = 0;
                }
            }
        }
    }
    // the back gardens: every plot in turn takes another three metres while there is land
    // behind it that nothing else has, up to the full depth of its kind
    for _ in 0..8 {
        let mut grew = false;
        for k in 0..placed.len() {
            let p = placed[k];
            let full = p.kind.size().1;
            if p.kind == PlotKind::Place || p.d >= full - 0.01 {
                continue;
            }
            let bigger = Plot { d: (p.d + 3.0).min(full), ..p };
            if plot_ok(net, ctx, &bigger, if p.edge == u32::MAX { u32::MAX } else { p.edge }) && free_but(&placed, &grid, &bigger.corners(), k as u32) {
                placed[k] = bigger;
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }
    net.plots = placed;
}

/// The faces of the graph: every closed walk keeping the road on the same hand. The one that
/// goes round the outside of everything is left out.
fn blocks(net: &Net) -> Vec<Vec<P>> {
    let ne = net.edges.len();
    let mut seen = vec![false; ne * 2];
    let mut out = vec![];
    for start in 0..ne * 2 {
        if seen[start] {
            continue;
        }
        let mut poly: Vec<P> = vec![];
        let mut cur = start;
        let mut steps = 0;
        loop {
            seen[cur] = true;
            let (e, fwd) = (cur / 2, cur % 2 == 0);
            let ed = &net.edges[e];
            if fwd {
                poly.extend(ed.pts.iter().step_by(2));
            } else {
                poly.extend(ed.pts.iter().rev().step_by(2));
            }
            let at = if fwd { ed.b } else { ed.a };
            let node = &net.nodes[at as usize];
            let i = node.out.iter().position(|o| o.0 as usize == e && o.1 == fwd).unwrap();
            let (ne2, at_b) = node.out[(i + node.out.len() - 1) % node.out.len()];
            cur = ne2 as usize * 2 + at_b as usize;
            steps += 1;
            if cur == start || steps > 4000 {
                break;
            }
        }
        let a = poly_area(&poly);
        if a > 200.0 && a < 3.0e6 {
            out.push(poly);
        }
    }
    out
}

#[cfg(test)]
mod tests;
