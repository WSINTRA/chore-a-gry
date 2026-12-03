//! The district pattern generators: each fills a district outline of `network.txt` with local
//! streets in the manner of its kind, seeded by the district's name so that it is the same
//! every time, and joins them to the roads already there.
//!
//! - `grid`: Victorian terraces (narrow streets a house-and-yard apart with a back alley between
//!   each pair, crossed every hundred metres or so), each district at its own angle; with wider
//!   spacing and no alleys the same thing lays out a works or the town centre.
//! - `rings`: council estates. Loop roads follow the shape of the district at two plot depths
//!   from its edge and from each other (so crescents, ovals and a green in the middle fall out
//!   of the outline), joined by a few short links, with a few ways in.
//! - `closes`: later private estates. One way in, a wandering spine, and closes branching off it
//!   to turning heads.
use super::build::{Ctx, Raw, STEP};
use super::layout::District;
use super::*;
use crate::math::{Rng, hash};
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Victorian,
    Council,
    Private,
    Works,
    Country,
}

const VICTORIAN: [&str; 56] = [
    "Alma", "Raglan", "Jubilee", "Eldon", "Garnet", "Pearl", "Amber", "Coral", "Jet", "Onyx", "Opal", "Beryl",
    "Flint", "Marl", "Alum", "Ironstone", "Furnace", "Foundry", "Puddlers", "Forge", "Anvil", "Cobble", "Keel",
    "Coble", "Capstan", "Fathom", "Mariner", "Trawler", "Herring", "Kipper", "Lobster", "Whelk", "Limpet", "Tern",
    "Gannet", "Chapel", "Mill", "Brick", "Tile", "Pottery", "Quarry", "Collier", "Drift", "Seam", "Lamp", "Winder",
    "Ropery", "Sailcloth", "Tannery", "Cooper", "Chandler", "Ballast", "Lighter", "Slipway", "Graving", "Bollard"
];
const COUNCIL: [&str; 40] = [
    "Rowan", "Hawthorn", "Elder", "Alder", "Birch", "Hazel", "Sycamore", "Willow", "Laburnum", "Lilac", "Privet",
    "Maple", "Larch", "Poplar", "Chestnut", "Lime", "Beech", "Cedar", "Holly", "Juniper", "Briar", "Bramble",
    "Gorse", "Broom", "Heather", "Bracken", "Thistle", "Clover", "Campion", "Foxglove", "Harebell", "Cowslip",
    "Primrose", "Meadowsweet", "Yarrow", "Tansy", "Sorrel", "Burdock", "Teasel", "Speedwell"
];
const PRIVATE: [&str; 32] = [
    "Curlew", "Lapwing", "Plover", "Snipe", "Dunlin", "Redshank", "Sanderling", "Turnstone", "Kestrel", "Merlin",
    "Harrier", "Osprey", "Linnet", "Pipit", "Wheatear", "Skylark", "Fieldfare", "Redwing", "Wagtail", "Dipper",
    "Heron", "Teal", "Wigeon", "Shelduck", "Eider", "Fulmar", "Kittiwake", "Guillemot", "Razorbill", "Puffin",
    "Whimbrel", "Godwit"
];
const WORKS: [&str; 16] = ["Furnace", "Foundry", "Slag", "Coke", "Ingot", "Billet", "Crane", "Gantry", "Weighbridge", "Sidings", "Wharf", "Tar", "Benzol", "Ammonia", "Sinter", "Ladle"];
const COUNTRY_A: [&str; 12] = ["High", "Low", "Long", "Back", "Far", "Cold", "Green", "Black", "White", "Stony", "Old", "Nether"];
const COUNTRY_B: [&str; 28] = ["Carr", "Ings", "Whin", "Howe", "Rigg", "Keld", "Gill", "Syke", "Mires", "Moss", "Hagg", "Thwaite", "Garth", "Wath", "Stell", "Dike", "Flatts", "Butts", "Intake", "Stripe", "Leazes", "Nab", "Scar", "Slack", "Hause", "Fold", "Stoop", "Rake"];

/// A street name nothing else in the town has yet.
pub fn street_name(ctx: &mut Ctx, theme: Theme, seed: u32) -> u16 {
    let (list, suffix): (&[&str], &[&str]) = match theme {
        Theme::Victorian => (&VICTORIAN, &["Street", "Street", "Street", "Row", "Terrace", "Street"]),
        Theme::Council => (&COUNCIL, &["Avenue", "Crescent", "Road", "Grove", "Walk", "Drive", "Gardens"]),
        Theme::Private => (&PRIVATE, &["Close", "Drive", "Way", "Court", "Rise", "Close"]),
        Theme::Works => (&WORKS, &["Road", "Way"]),
        Theme::Country => (&COUNTRY_B, &["Lane", "Lane", "Road", "Bank", "Lonnen", "Gate"]),
    };
    // the town's own street names first (`map/data/streets.txt`), those that end as this kind
    // of street does
    let all = &crate::plan::plan().streets;
    if !all.is_empty() {
        for k in 0..60u32 {
            let name = &all[(hash(seed as i32, k as i32, 772) % all.len() as u32) as usize];
            if suffix.iter().any(|s| name.ends_with(s)) && !ctx.names.iter().any(|n| n == name) {
                return ctx.name(name);
            }
        }
    }
    for k in 0..400u32 {
        let h = hash(seed as i32, k as i32, 771);
        let base = list[(h % list.len() as u32) as usize];
        let suf = suffix[((h >> 8) % suffix.len() as u32) as usize];
        let name = if theme == Theme::Country && (h >> 16) % 3 != 0 { format!("{} {} {}", COUNTRY_A[((h >> 20) % 12) as usize], base, suf) } else { format!("{} {}", base, suf) };
        if !ctx.names.iter().any(|n| *n == name) {
            return ctx.name(&name);
        }
    }
    ctx.name(&format!("{} Street", seed))
}

fn road(pts: Vec<P>, class: Class, name: u16, head: bool) -> Raw {
    Raw { pts, class, name, oneway: false, unadopted: false, gen: true, head }
}

/// Distance from `p` to the nearest road that was there before this district began (`base`),
/// searching no further than `max`.
fn near_base(ctx: &Ctx, base: usize, p: P, max: f32) -> f32 {
    ctx.near_upto(p, max, base)
}

pub struct GridOpt {
    pub(crate) angle: f32,
    pub(crate) row: f32,
    pub(crate) block: f32,
    pub(crate) alleys: bool,
    pub(crate) long: Class,
    pub(crate) cross: Class,
    /// Streets keep this far inside the outline and from the roads round it (a plot's depth).
    pub(crate) margin: f32,
    /// ... and then run on to join a road within this distance.
    pub(crate) reach: f32,
    pub(crate) theme: Theme,
}

pub fn grid(ctx: &mut Ctx, d: &District, o: GridOpt) {
    let base = ctx.raws.len();
    let (u, v) = ([o.angle.cos(), o.angle.sin()], [-o.angle.sin(), o.angle.cos()]);
    let (mut u0, mut u1, mut v0, mut v1) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for p in &d.poly {
        let (a, b) = (dot(*p, u), dot(*p, v));
        u0 = u0.min(a);
        u1 = u1.max(a);
        v0 = v0.min(b);
        v1 = v1.max(b);
    }
    let ok = |ctx: &Ctx, p: P, m: f32| poly_contains(&d.poly, p) && poly_dist(&d.poly, p) >= m && near_base(ctx, base, p, m) >= m && ctx.open(p);
    let mut out: Vec<(Raw, f32)> = vec![];
    // a line of the grid, kept where it is inside
    let mut line = |ctx: &mut Ctx, a: P, dir: P, len: f32, class: Class, m: f32, min: f32, seed: u32| {
        let n = (len / STEP).ceil() as usize;
        let mut run: Vec<P> = vec![];
        let mut k = 0;
        for i in 0..=n {
            let p = add(a, mul(dir, i as f32 * STEP));
            let good = ok(ctx, p, m);
            if good {
                run.push(p);
            }
            if (!good || i == n) && !run.is_empty() {
                if run.len() as f32 * STEP >= min {
                    let name = if class == Class::Alley { 0 } else { street_name(ctx, o.theme, seed.wrapping_add(k * 7919)) };
                    out.push((road(std::mem::take(&mut run), class, name, false), min));
                    k += 1;
                }
                run.clear();
            }
        }
    };
    let ph_v = (hash(d.seed as i32, 1, 5) % 100) as f32 / 100.0 * o.row;
    let ph_u = (hash(d.seed as i32, 2, 5) % 100) as f32 / 100.0 * o.block;
    let mut k = 0;
    let mut vv = v0 + ph_v - o.row;
    while vv < v1 + o.row {
        let a = add(mul(u, u0), mul(v, vv));
        line(ctx, a, u, u1 - u0, o.long, o.margin, 44.0, d.seed.wrapping_add(k * 31));
        if o.alleys {
            let a = add(mul(u, u0), mul(v, vv + o.row * 0.5));
            line(ctx, a, u, u1 - u0, Class::Alley, o.margin * 0.6, 30.0, 0);
        }
        vv += o.row;
        k += 1;
    }
    let mut uu = u0 + ph_u - o.block;
    while uu < u1 + o.block {
        let a = add(mul(u, uu), mul(v, v0));
        line(ctx, a, v, v1 - v0, o.cross, o.margin, 30.0, d.seed.wrapping_add(5000 + k * 31));
        uu += o.block;
        k += 1;
    }
    for (r, min) in out {
        let reach = if r.class == Class::Alley { 0.0 } else { o.reach };
        ctx.add_gen(r, min, reach);
    }
}

/// A grid of values with bilinear lookup, for the ring generator's distance field.
struct Field {
    x0: f32,
    z0: f32,
    g: f32,
    w: usize,
    h: usize,
    v: Vec<f32>,
}

impl Field {
    fn at(&self, i: usize, j: usize) -> f32 {
        self.v[j * self.w + i]
    }
    fn sample(&self, p: P) -> f32 {
        let (fx, fz) = (((p[0] - self.x0) / self.g).clamp(0.0, self.w as f32 - 1.001), ((p[1] - self.z0) / self.g).clamp(0.0, self.h as f32 - 1.001));
        let (i, j) = (fx as usize, fz as usize);
        let (a, b) = (fx - i as f32, fz - j as f32);
        let top = self.at(i, j) + (self.at(i + 1, j) - self.at(i, j)) * a;
        let bot = self.at(i, j + 1) + (self.at(i + 1, j + 1) - self.at(i, j + 1)) * a;
        top + (bot - top) * b
    }
    /// Unit direction in which the value falls fastest.
    fn downhill(&self, p: P) -> P {
        let e = self.g;
        unit([self.sample([p[0] - e, p[1]]) - self.sample([p[0] + e, p[1]]), self.sample([p[0], p[1] - e]) - self.sample([p[0], p[1] + e])])
    }
    /// The closed curves along which the value is `level`.
    fn contours(&self, level: f32) -> Vec<Vec<P>> {
        // each crossing lies on a grid edge: (i, j, 0) the edge east from (i, j), (i, j, 1) south
        let cross_pt = |i: usize, j: usize, dirn: u8| -> P {
            let (a, b) = if dirn == 0 { (self.at(i, j), self.at(i + 1, j)) } else { (self.at(i, j), self.at(i, j + 1)) };
            let t = ((level - a) / (b - a)).clamp(0.0, 1.0);
            if dirn == 0 { [self.x0 + (i as f32 + t) * self.g, self.z0 + j as f32 * self.g] } else { [self.x0 + i as f32 * self.g, self.z0 + (j as f32 + t) * self.g] }
        };
        type K = (u32, u32, u8);
        let mut segs: Vec<(K, K)> = vec![];
        for j in 0..self.h - 1 {
            for i in 0..self.w - 1 {
                let c = [self.at(i, j) > level, self.at(i + 1, j) > level, self.at(i + 1, j + 1) > level, self.at(i, j + 1) > level];
                let (n, e, s, w): (K, K, K, K) = ((i as u32, j as u32, 0), (i as u32 + 1, j as u32, 1), (i as u32, j as u32 + 1, 0), (i as u32, j as u32, 1));
                let idx = c[0] as u8 | (c[1] as u8) << 1 | (c[2] as u8) << 2 | (c[3] as u8) << 3;
                match idx {
                    1 | 14 => segs.push((w, n)),
                    2 | 13 => segs.push((n, e)),
                    3 | 12 => segs.push((w, e)),
                    4 | 11 => segs.push((e, s)),
                    6 | 9 => segs.push((n, s)),
                    7 | 8 => segs.push((w, s)),
                    5 => {
                        segs.push((w, n));
                        segs.push((e, s));
                    }
                    10 => {
                        segs.push((n, e));
                        segs.push((w, s));
                    }
                    _ => {}
                }
            }
        }
        let mut at: HashMap<K, Vec<usize>> = HashMap::new();
        for (k, s) in segs.iter().enumerate() {
            at.entry(s.0).or_default().push(k);
            at.entry(s.1).or_default().push(k);
        }
        let mut used = vec![false; segs.len()];
        let mut loops = vec![];
        for start in 0..segs.len() {
            if used[start] {
                continue;
            }
            used[start] = true;
            let mut keys = vec![segs[start].0, segs[start].1];
            loop {
                let last = *keys.last().unwrap();
                let Some(next) = at[&last].iter().copied().find(|k| !used[*k]) else { break };
                used[next] = true;
                keys.push(if segs[next].0 == last { segs[next].1 } else { segs[next].0 });
            }
            if keys.len() > 8 && keys[0] == *keys.last().unwrap() {
                keys.pop();
                loops.push(keys.into_iter().map(|k| cross_pt(k.0 as usize, k.1 as usize, k.2)).collect());
            }
        }
        loops
    }
}

pub struct RingOpt {
    /// Distance of the first loop from the outline and the roads round it.
    pub(crate) first: f32,
    /// ... and of each loop from the one outside it.
    pub(crate) spacing: f32,
    pub(crate) class: Class,
    pub(crate) theme: Theme,
    /// How many loops at most.
    pub(crate) max: usize,
    /// Roughly how many ways in.
    pub(crate) gates: usize,
    /// How far from a road the bare edge of the district counts as being.
    pub(crate) edge: f32,
    /// Culs-de-sac are run into any land left further than this from a road (0: none).
    pub(crate) infill: f32,
}

pub fn rings(ctx: &mut Ctx, d: &District, o: RingOpt) {
    let base = ctx.raws.len();
    const G: f32 = 6.0;
    let b = d.bb;
    let (w, h) = (((b.2 - b.0) / G) as usize + 5, ((b.3 - b.1) / G) as usize + 5);
    let mut f = Field { x0: b.0 - 2.0 * G, z0: b.1 - 2.0 * G, g: G, w, h, v: vec![0.0; w * h] };
    // exact distances close to the outline, the roads round it and anything roads must avoid;
    // a chamfer transform carries them inwards
    const BIG: f32 = 1e6;
    for j in 0..h {
        for i in 0..w {
            let p = [f.x0 + i as f32 * G, f.z0 + j as f32 * G];
            // a road is at distance 0; the bare edge of the district counts as `o.edge` away, so
            // that the first loop comes closer to a hedge than to a road with houses on it
            let bd = poly_dist(&d.poly, p);
            let road = near_base(ctx, base, p, 2.0 * G);
            f.v[j * w + i] = if !ctx.open(p) {
                0.0
            } else if !poly_contains(&d.poly, p) {
                (o.edge - bd).max(0.0).min(road)
            } else {
                let near = (bd + o.edge).min(road);
                if road < 2.0 * G || bd < 2.0 * G { near } else { BIG }
            };
        }
    }
    let (a1, a2) = (G, G * std::f32::consts::SQRT_2);
    for j in 1..h - 1 {
        for i in 1..w - 1 {
            let m = (f.at(i - 1, j) + a1).min(f.at(i, j - 1) + a1).min(f.at(i - 1, j - 1) + a2).min(f.at(i + 1, j - 1) + a2);
            if m < f.v[j * w + i] {
                f.v[j * w + i] = m;
            }
        }
    }
    for j in (1..h - 1).rev() {
        for i in (1..w - 1).rev() {
            let m = (f.at(i + 1, j) + a1).min(f.at(i, j + 1) + a1).min(f.at(i + 1, j + 1) + a2).min(f.at(i - 1, j + 1) + a2);
            if m < f.v[j * w + i] {
                f.v[j * w + i] = m;
            }
        }
    }
    let mut rng = Rng(hash(d.seed as i32, 3, 9));
    let mut name_k = 0u32;
    for level in 0..o.max {
        let l = o.first + level as f32 * o.spacing;
        let mut loops = f.contours(l);
        loops.retain(|c| poly_area(c).abs() > 2600.0);
        if loops.is_empty() {
            break;
        }
        for c in loops {
            // smoothed, and smoothed again where it still turns tighter than the class allows
            // (a contour can have a sharp corner where two of the outline's sides meet)
            let mut smooth = smooth_closed(&resample(&c, 8.0), 14);
            smooth.push(smooth[0]);
            let pts = ease_bends(resample(&smooth, STEP), o.class.min_radius() + 0.3);
            // rotate the start round the loop so that loops do not all close in the same place
            let cum = cumlen(&pts);
            let total = *cum.last().unwrap();
            name_k += 1;
            let name = street_name(ctx, o.theme, d.seed.wrapping_add(name_k * 104729));
            // the ways out to the loop outside this one, or to the roads round the district
            let reach = if level == 0 { o.first + 34.0 } else { o.spacing + 26.0 };
            let want = if level == 0 { o.gates.max(1) } else { ((total / 240.0).round() as usize).max(1) };
            let gap = total / (want as f32 + 0.35);
            let phase = rng.range(0.0, total);
            let mut links: Vec<Vec<P>> = vec![];
            let mut last = -1e9f32;
            let steps = (total / 14.0) as usize;
            for k in 0..steps {
                let s = (phase + k as f32 * 14.0) % total;
                let sk = k as f32 * 14.0;
                if sk - last < gap || links.len() >= want {
                    continue;
                }
                let p = along(&pts, &cum, s).0;
                let dir = f.downhill(p);
                let Some((t, sin, class)) = ctx.ray(add(p, mul(dir, 1.0)), dir, reach) else { continue };
                if sin < 0.75 || matches!(class, Class::Dual | Class::Alley | Class::Path | Class::Track) {
                    continue;
                }
                let m = ((t + 2.5) / STEP).ceil() as usize;
                let link: Vec<P> = (0..=m).map(|q| add(p, mul(dir, (t + 2.5) * q as f32 / m as f32))).collect();
                if !link.iter().all(|q| ctx.open(*q)) {
                    continue;
                }
                links.push(link);
                last = sk;
            }
            ctx.add(road(pts, o.class, name, false));
            for link in links {
                name_k += 1;
                let name = street_name(ctx, o.theme, d.seed.wrapping_add(name_k * 104729));
                ctx.add(road(link, o.class, name, false));
            }
        }
    }
    if o.infill > 0.0 {
        infill(ctx, d, o.class, o.theme, o.infill, 60);
    }
}

/// The radius of the bend of a closed line at each of its points (points `STEP` apart, measured
/// through the points two either side, as the network's test does).
fn radii(p: &[P]) -> Vec<f32> {
    let n = p.len();
    (0..n)
        .map(|k| {
            let (a, b, c) = (p[(k + n - 2) % n], p[k], p[(k + 2) % n]);
            let area = cross(sub(b, a), sub(c, a)).abs() * 0.5;
            if area > 1e-3 { dist(a, b) * dist(b, c) * dist(c, a) / (4.0 * area) } else { f32::MAX }
        })
        .collect()
}

/// Eases the bends of a closed line (its last point on its first) that are tighter than `min`,
/// smoothing only round them so that the rest of the loop stays where it was drawn.
fn ease_bends(mut p: Vec<P>, min: f32) -> Vec<P> {
    if p.len() > 1 && dist(p[0], p[p.len() - 1]) < 0.5 {
        p.pop();
    }
    let n = p.len();
    for _ in 0..3000 {
        let r = radii(&p);
        let mut near = vec![false; n];
        for k in (0..n).filter(|k| r[*k] < min) {
            for d in 0..=12 {
                near[(k + d) % n] = true;
                near[(k + n - d % n) % n] = true;
            }
        }
        if !near.iter().any(|b| *b) {
            break;
        }
        let q = p.clone();
        for k in (0..n).filter(|k| near[*k]) {
            let (a, b, c) = (q[(k + n - 1) % n], q[k], q[(k + 1) % n]);
            p[k] = [(a[0] + 2.0 * b[0] + c[0]) * 0.25, (a[1] + 2.0 * b[1] + c[1]) * 0.25];
        }
    }
    p.push(p[0]);
    resample(&p, STEP)
}

/// Moves every point of a closed curve towards the middle of its neighbours, `iters` times.
fn smooth_closed(p: &[P], iters: usize) -> Vec<P> {
    let mut p = p.to_vec();
    if p.len() > 1 && dist(p[0], p[p.len() - 1]) < 0.5 {
        p.pop();
    }
    let n = p.len();
    for _ in 0..iters {
        let q = p.clone();
        for i in 0..n {
            let (a, b, c) = (q[(i + n - 1) % n], q[i], q[(i + 1) % n]);
            p[i] = [(a[0] + 2.0 * b[0] + c[0]) * 0.25, (a[1] + 2.0 * b[1] + c[1]) * 0.25];
        }
    }
    p
}

/// The same for an open line; its ends stay where they are.
fn smooth_open(p: &[P], iters: usize) -> Vec<P> {
    let mut p = p.to_vec();
    let n = p.len();
    for _ in 0..iters {
        let q = p.clone();
        for i in 1..n.saturating_sub(1) {
            p[i] = [(q[i - 1][0] + 2.0 * q[i][0] + q[i + 1][0]) * 0.25, (q[i - 1][1] + 2.0 * q[i][1] + q[i + 1][1]) * 0.25];
        }
    }
    p
}

/// Culs-de-sac into the land the streets so far leave unserved: while some point of the
/// district is further than `need` from any road, a close is run to it from the nearest road by
/// the shortest way round whatever is in between, ending in a turning head.
pub fn infill(ctx: &mut Ctx, d: &District, class: Class, theme: Theme, need: f32, max: usize) {
    use std::cmp::Reverse;
    use std::collections::BinaryHeap;
    const G: f32 = 8.0;
    const EDGE: f32 = 18.0;
    let b = d.bb;
    let (w, h) = (((b.2 - b.0) / G) as usize + 7, ((b.3 - b.1) / G) as usize + 7);
    let (x0, z0) = (b.0 - 3.0 * G, b.1 - 3.0 * G);
    let at = |i: usize| -> P { [x0 + (i % w) as f32 * G, z0 + (i / w) as f32 * G] };
    // per cell: may a close pass, how far the district's edge is, and how near a road (when very near)
    let mut pass = vec![false; w * h];
    let mut bd = vec![0.0f32; w * h];
    let mut rd = vec![f32::MAX; w * h];
    for i in 0..w * h {
        let p = at(i);
        pass[i] = poly_contains(&d.poly, p) && ctx.open(p);
        bd[i] = poly_dist(&d.poly, p);
        let r = ctx.near(p, 1.5 * G);
        if r < 1.5 * G {
            rd[i] = r;
        }
    }
    for k in 0..max {
        let mut dist_to = vec![f32::MAX; w * h];
        let mut prev = vec![usize::MAX; w * h];
        let mut heap = BinaryHeap::new();
        for i in 0..w * h {
            if rd[i] < f32::MAX {
                dist_to[i] = rd[i];
                heap.push(Reverse(((rd[i] * 16.0) as u32, i)));
            }
        }
        while let Some(Reverse((dq, i))) = heap.pop() {
            if dq as f32 / 16.0 > dist_to[i] + 0.07 {
                continue;
            }
            let (ci, cj) = ((i % w) as i32, (i / w) as i32);
            for (di, dj) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (ni, nj) = (ci + di, cj + dj);
                if ni < 0 || nj < 0 || ni >= w as i32 || nj >= h as i32 {
                    continue;
                }
                let n = nj as usize * w + ni as usize;
                if !pass[n] {
                    continue;
                }
                let nd = dist_to[i] + if di != 0 && dj != 0 { G * std::f32::consts::SQRT_2 } else { G };
                if nd < dist_to[n] {
                    dist_to[n] = nd;
                    prev[n] = i;
                    heap.push(Reverse(((nd * 16.0) as u32, n)));
                }
            }
        }
        let mut best = (0.0f32, usize::MAX);
        for i in 0..w * h {
            if pass[i] && dist_to[i] < f32::MAX {
                let v = dist_to[i].min(bd[i] + EDGE);
                if v > best.0 {
                    best = (v, i);
                }
            }
        }
        if best.0 < need {
            break;
        }
        let mut cells = vec![best.1];
        while prev[*cells.last().unwrap()] != usize::MAX {
            cells.push(prev[*cells.last().unwrap()]);
        }
        cells.reverse();
        let line: Vec<P> = cells.iter().map(|c| at(*c)).collect();
        let pts = resample(&smooth_open(&line, 6), STEP);
        for p in &pts {
            let (ci, cj) = (((p[0] - x0) / G).round() as i32, ((p[1] - z0) / G).round() as i32);
            for dj in -2..=2 {
                for di in -2..=2 {
                    let (ni, nj) = (ci + di, cj + dj);
                    if ni >= 0 && nj >= 0 && ni < w as i32 && nj < h as i32 {
                        let n = nj as usize * w + ni as usize;
                        let dd = dist(at(n), *p);
                        if dd < 1.5 * G {
                            rd[n] = rd[n].min(dd);
                        }
                    }
                }
            }
        }
        let name = street_name(ctx, theme, d.seed.wrapping_add(900_001 + k as u32 * 7919));
        ctx.add_gen(road(pts, class, name, true), 20.0, 26.0);
    }
}

/// A private estate of closes: one way in from a road beside the district, a spine that wanders
/// through it, and culs-de-sac branching off to turning heads.
pub fn closes(ctx: &mut Ctx, d: &District, theme: Theme) {
    let base = ctx.raws.len();
    let mut rng = Rng(hash(d.seed as i32, 4, 11));
    // ways in: points of the outline with a road just outside
    let ccw = poly_area(&d.poly) > 0.0;
    let n = d.poly.len();
    let mut gates: Vec<(P, P)> = vec![];
    for i in 0..n {
        let (a, b) = (d.poly[i], d.poly[(i + 1) % n]);
        let l = dist(a, b);
        let t = unit(sub(b, a));
        // inward normal
        let inw = if ccw { [-t[1], t[0]] } else { [t[1], -t[0]] };
        let inw = if poly_contains(&d.poly, add(lerp(a, b, 0.5), mul(inw, 3.0))) { inw } else { mul(inw, -1.0) };
        let mut s = 30.0;
        while s < l - 30.0 {
            let q = add(add(a, mul(t, s)), mul(inw, 6.0));
            if let Some((tt, sin, class)) = ctx.ray(q, mul(inw, -1.0), 50.0) {
                if sin > 0.8 && !matches!(class, Class::Dual | Class::Alley | Class::Path | Class::Track) {
                    gates.push((add(q, mul(inw, -(tt + 1.5))), inw));
                }
            }
            s += 20.0;
        }
    }
    if gates.is_empty() {
        infill(ctx, d, Class::Estate, theme, 50.0, 40);
        return;
    }
    let pick = match d.param("gate") {
        Some(g) => (g as usize).min(gates.len() - 1),
        None => rng.idx(gates.len()),
    };
    let (start, inw) = gates[pick];
    struct Branch {
        pts: Vec<P>,
        depth: u8,
    }
    let mut placed: Vec<P> = vec![];
    let mut branches: Vec<Branch> = vec![];
    let mut queue: Vec<(P, f32, f32, u8)> = vec![(start, inw[0].atan2(inw[1]), 700.0, 0)];
    let dirv = |h: f32| [h.sin(), h.cos()];
    let mut qi = 0;
    while qi < queue.len() {
        let (origin, mut hd, max_len, depth) = queue[qi];
        qi += 1;
        let mut pts = vec![origin];
        let mut p = origin;
        let mut k = 0.0f32;
        let mut run = 0.0f32;
        let clear = |q: P, m: f32| poly_contains(&d.poly, q) && poly_dist(&d.poly, q) >= m && near_base(ctx, base, q, m + 6.0) >= m + 6.0 && ctx.open(q);
        while run < max_len {
            k = (k + rng.range(-0.005, 0.005)).clamp(-0.02, 0.02);
            hd += k * 6.0;
            let free = depth == 0 && run < 48.0;
            if !free {
                let score = |h: f32| {
                    let a = add(p, mul(dirv(h), 30.0));
                    if !poly_contains(&d.poly, a) { -1.0 } else { poly_dist(&d.poly, a).min(near_base(ctx, base, a, 40.0)) }
                };
                if score(hd) < 30.0 {
                    let (l, r) = (score(hd + 0.3), score(hd - 0.3));
                    if l.max(r) < 22.0 {
                        break;
                    }
                    let turn = if l > r { 0.11 } else { -0.11 };
                    hd += turn;
                    k = turn / 6.0 * 0.5;
                }
            }
            let np = add(p, mul(dirv(hd), 6.0));
            if !free && !clear(np, 24.0) {
                break;
            }
            if placed.iter().any(|q| dist(*q, np) < 36.0 && dist(*q, origin) > 42.0) || (run > 40.0 && pts.iter().rev().skip(7).any(|q| dist(*q, np) < 36.0)) {
                break;
            }
            pts.push(np);
            p = np;
            run += 6.0;
        }
        if run < 32.0 {
            continue;
        }
        let pts = resample(&pts, STEP);
        let cum = cumlen(&pts);
        // closes off it, alternate sides
        if depth < 3 {
            let mut s = rng.range(34.0, 50.0);
            let mut side = rng.sign();
            while s < run - 24.0 {
                let (q, dd) = along(&pts, &cum, s);
                let h = dd[0].atan2(dd[1]) + side * rng.range(1.3, 1.75);
                let len = match depth {
                    0 => rng.range(80.0, 240.0),
                    1 => rng.range(50.0, 130.0),
                    _ => rng.range(36.0, 70.0),
                };
                queue.push((q, h, len, depth + 1));
                if rng.chance(0.7) {
                    side = -side;
                }
                s += rng.range(46.0, 72.0);
            }
        }
        placed.extend(pts.iter().copied());
        branches.push(Branch { pts, depth });
    }
    for (k, b) in branches.into_iter().enumerate() {
        let name = street_name(ctx, theme, d.seed.wrapping_add(k as u32 * 15485863));
        let _ = b.depth;
        ctx.add(road(b.pts, Class::Estate, name, true));
    }
    infill(ctx, d, Class::Estate, theme, 50.0, 40);
}

#[cfg(test)]
mod tests {
    use super::super::layout::Pattern;
    use super::*;

    /// A district with this outline, and a town street all round it just outside (`ring`).
    fn site(poly: &[P], ring: bool) -> (Ctx, District) {
        let mut ctx = Ctx::new();
        if ring {
            let c = poly_centroid(poly);
            let mut r: Vec<P> = poly.iter().map(|p| add(*p, mul(unit(sub(*p, c)), 8.0))).collect();
            r.push(r[0]);
            let name = ctx.name("Front Street");
            ctx.add(Raw { pts: resample(&r, STEP), class: Class::Street, name, oneway: false, unadopted: false, gen: false, head: false });
        }
        let d = District { pattern: Pattern::Terraces, name: "Test".into(), poly: poly.to_vec(), bb: bbox(poly), params: vec![], seed: 4242 };
        (ctx, d)
    }

    fn rect(w: f32, h: f32) -> Vec<P> {
        vec![[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]]
    }

    /// The roads a pattern added (all but the street round the district).
    fn made(ctx: &Ctx) -> &[Raw] {
        &ctx.raws[1..]
    }

    fn pts(ctx: &Ctx) -> Vec<Vec<P>> {
        ctx.raws.iter().map(|r| r.pts.clone()).collect()
    }

    /// Every point of every road the pattern made is inside the district or on the way out to
    /// the street round it, and none is in the kept-out area.
    fn inside(ctx: &Ctx, d: &District, what: &str) {
        for r in made(ctx) {
            for p in &r.pts {
                assert!(poly_contains(&d.poly, *p) || poly_dist(&d.poly, *p) < 10.0, "{what}: {:?} is outside the district", p);
                assert!(ctx.open(*p), "{what}: {:?} is in a kept-out area", p);
            }
        }
    }

    /// No point of the district (kept-out land aside) is further than `need` from a road, or
    /// it is near its edge (closes are not run along the edge: `infill`'s EDGE).
    fn served(ctx: &Ctx, d: &District, need: f32, what: &str) {
        let mut worst = (0.0f32, [0.0, 0.0]);
        for j in 0..=(d.bb.3 / 8.0) as usize {
            for i in 0..=(d.bb.2 / 8.0) as usize {
                let p = [i as f32 * 8.0, j as f32 * 8.0];
                if poly_contains(&d.poly, p) && ctx.open(p) {
                    let v = ctx.near(p, 400.0).min(poly_dist(&d.poly, p) + 18.0);
                    if v > worst.0 {
                        worst = (v, p);
                    }
                }
            }
        }
        assert!(worst.0 < need + 12.0, "{what}: {:?} is {} m from a road", worst.1, worst.0);
    }

    /// Street names: new every time, each ending as its kind of street does.
    #[test]
    fn street_names_are_new_and_of_their_kind() {
        let mut ctx = Ctx::new();
        for (theme, ends) in [
            (Theme::Victorian, &["Street", "Row", "Terrace"][..]),
            (Theme::Council, &["Avenue", "Crescent", "Road", "Grove", "Walk", "Drive", "Gardens"]),
            (Theme::Private, &["Close", "Drive", "Way", "Court", "Rise"]),
            (Theme::Works, &["Road", "Way"]),
            (Theme::Country, &["Lane", "Road", "Bank", "Lonnen", "Gate"]),
        ] {
            for k in 0..30 {
                let before = ctx.names.len();
                let i = street_name(&mut ctx, theme, 77 + k * 13) as usize;
                assert_eq!((i, ctx.names.len()), (before, before + 1), "a name given twice: {}", ctx.names[i]);
                assert!(ends.iter().any(|e| ctx.names[i].ends_with(e)), "{}", ctx.names[i]);
            }
        }
    }

    /// Terraces: long streets a row apart along the district's angle and cross streets across
    /// them, an alley down the middle of each row, all inside the district and out of the park
    /// in it, joined to the street round it; the same every time.
    #[test]
    fn grid_lays_terraces_a_row_apart_with_alleys_between() {
        let opt = || GridOpt { angle: 0.3, row: 47.0, block: 110.0, alleys: true, long: Class::Terrace, cross: Class::Terrace, margin: 30.0, reach: 62.0, theme: Theme::Victorian };
        let run = || {
            let (mut ctx, d) = site(&rect(640.0, 420.0), true);
            let park = vec![[280.0, 150.0], [380.0, 150.0], [380.0, 250.0], [280.0, 250.0]];
            ctx.keep_out.push((park.clone(), bbox(&park)));
            grid(&mut ctx, &d, opt());
            (ctx, d)
        };
        let (ctx, d) = run();
        inside(&ctx, &d, "grid");
        let (u, v) = ([0.3f32.cos(), 0.3f32.sin()], [-0.3f32.sin(), 0.3f32.cos()]);
        let (mut long, mut alleys, mut cross_n) = (vec![], vec![], 0);
        for r in made(&ctx) {
            let dir = unit(sub(*r.pts.last().unwrap(), r.pts[0]));
            // every road straight along the grid, one way or the other
            assert!(r.pts.iter().all(|p| cross(dir, unit(sub(*p, r.pts[0]))).abs() < 0.02 || dist(*p, r.pts[0]) < 1.0), "a bent grid line");
            let off = dot(r.pts[0], v);
            match (r.class, cross(dir, u).abs() < 0.02) {
                (Class::Alley, true) => alleys.push(off),
                (Class::Terrace, true) => long.push(off),
                (Class::Terrace, false) => {
                    assert!(dot(dir, u).abs() < 0.02, "a cross street off the grid");
                    cross_n += 1;
                }
                (c, _) => panic!("a {:?} in a grid of terraces", c),
            }
            assert_eq!(r.class == Class::Alley, r.name == 0, "alleys have no name, streets have");
            assert!(r.gen);
        }
        assert!(long.len() >= 5 && alleys.len() >= 4 && cross_n >= 3, "{} streets, {} alleys, {} cross", long.len(), alleys.len(), cross_n);
        // a row apart, the alleys half way between
        let rows = |o: f32| (o - long[0]) / 47.0;
        for o in &long {
            assert!((rows(*o) - rows(*o).round()).abs() < 0.02, "a street {} rows from the first", rows(*o));
        }
        for o in &alleys {
            assert!((rows(*o) - rows(*o).floor() - 0.5).abs() < 0.02, "an alley {} rows from the first street", rows(*o));
        }
        // the streets run on to meet another road at their ends, most of them (not where the
        // park cuts them, nor where the road is too far off along a slanting street)
        let meets = |i: usize, p: P| ctx.raws.iter().enumerate().any(|(j, r)| j != i && r.pts.windows(2).any(|s| seg_dist(p, s[0], s[1]).0 < 3.0));
        let ends: Vec<bool> = (1..ctx.raws.len()).filter(|i| ctx.raws[*i].class != Class::Alley).flat_map(|i| [ctx.raws[i].pts[0], *ctx.raws[i].pts.last().unwrap()].map(|p| meets(i, p))).collect();
        let joined = ends.iter().filter(|b| **b).count();
        assert!(joined * 10 >= ends.len() * 6,"only {} of {} street ends meet a road", joined, ends.len());
        assert_eq!(pts(&ctx), pts(&run().0));
    }

    /// The council estate: closed loop roads following the outline, none bending tighter than
    /// an estate road may, in from the edge, with ways out to the street round it; the same
    /// every time.
    #[test]
    fn rings_follow_the_outline_in_smooth_loops_with_ways_out() {
        let poly = vec![[0.0, 0.0], [520.0, -40.0], [600.0, 300.0], [260.0, 460.0], [-40.0, 330.0]];
        let opt = || RingOpt { first: 52.0, spacing: 60.0, class: Class::Estate, theme: Theme::Council, max: 5, gates: 3, edge: 26.0, infill: 0.0 };
        let run = || {
            let (mut ctx, d) = site(&poly, true);
            rings(&mut ctx, &d, opt());
            (ctx, d)
        };
        let (ctx, d) = run();
        inside(&ctx, &d, "rings");
        let loops: Vec<&Raw> = made(&ctx).iter().filter(|r| dist(r.pts[0], *r.pts.last().unwrap()) < 1.0).collect();
        assert!(loops.len() >= 2, "{} loops", loops.len());
        for l in &loops {
            assert_eq!(l.class, Class::Estate);
            let open = &l.pts[..l.pts.len() - 1];
            let tight = radii(open).into_iter().fold(f32::MAX, f32::min);
            assert!(tight >= Class::Estate.min_radius(), "a loop bends at a radius of {} m", tight);
            let edge = open.iter().map(|p| poly_dist(&d.poly, *p)).fold(f32::MAX, f32::min);
            assert!(poly_contains(&d.poly, open[0]) && edge > 30.0, "a loop {} m from the edge", edge);
        }
        let ways_out = made(&ctx).iter().filter(|r| !loops.iter().any(|l| std::ptr::eq(*l, *r)) && [r.pts[0], *r.pts.last().unwrap()].iter().any(|p| ctx.near_upto(*p, 10.0, 1) < 4.0)).count();
        assert!(ways_out >= 2, "{} ways out", ways_out);
        let mut names: Vec<u16> = made(&ctx).iter().map(|r| r.name).collect();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), made(&ctx).len(), "a street name used twice");
        assert_eq!(pts(&ctx), pts(&run().0));
    }

    /// Culs-de-sac into the land left far from a road: afterwards nowhere in the district is
    /// further than asked from one, each ends in a turning head, none runs through the park,
    /// and no more are made than allowed.
    #[test]
    fn infill_runs_closes_until_every_plot_is_near_a_road() {
        let (mut ctx, d) = site(&rect(420.0, 340.0), true);
        let park = vec![[150.0, 120.0], [260.0, 120.0], [260.0, 220.0], [150.0, 220.0]];
        ctx.keep_out.push((park.clone(), bbox(&park)));
        infill(&mut ctx, &d, Class::Estate, Theme::Private, 50.0, 60);
        inside(&ctx, &d, "infill");
        assert!(made(&ctx).len() >= 3, "{} closes", made(&ctx).len());
        assert!(made(&ctx).iter().all(|r| r.head && r.class == Class::Estate));
        served(&ctx, &d, 50.0, "infill");
        // the cap
        let (mut ctx, d) = site(&rect(420.0, 340.0), true);
        infill(&mut ctx, &d, Class::Estate, Theme::Private, 50.0, 2);
        assert_eq!(made(&ctx).len(), 2);
        // with no road to start from there is nothing to run a close from
        let (mut ctx, d) = site(&rect(420.0, 340.0), false);
        infill(&mut ctx, &d, Class::Estate, Theme::Private, 50.0, 60);
        assert!(ctx.raws.is_empty());
    }

    /// A private estate: a spine in from the street round it, closes off it, all estate roads
    /// with turning heads inside the district, everywhere served; the same every time.
    #[test]
    fn closes_branch_off_a_spine_from_one_way_in() {
        let run = || {
            let (mut ctx, d) = site(&rect(520.0, 380.0), true);
            closes(&mut ctx, &d, Theme::Private);
            (ctx, d)
        };
        let (ctx, d) = run();
        inside(&ctx, &d, "closes");
        let m = made(&ctx);
        assert!(m.len() >= 4, "{} roads", m.len());
        assert!(m.iter().all(|r| r.head && r.class == Class::Estate && r.name != 0));
        // the spine starts on the street round the district and goes in
        let spine = &m[0];
        assert!(ctx.near_upto(spine.pts[0], 10.0, 1) < 3.0, "the spine starts {:?}", spine.pts[0]);
        assert!(poly_dist(&d.poly, *spine.pts.last().unwrap()) > 24.0);
        served(&ctx, &d, 50.0, "closes");
        assert_eq!(pts(&ctx), pts(&run().0));
    }
}
