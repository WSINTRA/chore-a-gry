//! The lie of the land when the town is built on the road graph: the plan's heights (and the
//! procedural hills beyond them) with the becks cut into them, the coast where `network.txt`
//! draws it, and the ground graded level across every road, so that a carriageway has no
//! camber or side slope and the land beside it meets it.
//!
//! Heights are defined on a 4 m lattice and interpolated between, so that every caller (the
//! tile meshes, the simulation, the far map) sees exactly the same surface; the lattice values
//! of loaded tiles are kept (`cache`), others are worked out when first asked for and kept
//! while they are within the far map's square or so (`lattice`).
use super::*;
use crate::math::smooth01;
use crate::terrain::SHORE;
use crate::grid::CELL;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

mod meet;

/// Spacing of the height lattice.
pub const STEP: f32 = 4.0;
/// The squares of the lattice across the harbour's edge are drawn in this many by this many
/// (`town::graph::quay_square`), each the basin's floor or the quay.
pub const QUAY_CUTS: usize = 8;
const N: usize = (CELL / STEP) as usize + 1;
/// Beyond a road's corridor the ground is still level this far (so that the lattice points
/// either side of a kerb are), then meets the land over `SHOULDER`.
const FLAT: f32 = 4.6;
const SHOULDER: f32 = 7.0;
/// Depth of the harbour basin below the quay.
pub(crate) const BASIN_Y: f32 = -2.4;

pub struct Ground {
    /// Height of each edge's centre line at each of its points.
    pub(crate) ys: Vec<Vec<f32>>,
    /// Height of each junction.
    pub(crate) node_y: Vec<f32>,
    /// Height of the middle of each junction's surface as it is drawn (`meet::mid_y`): a plain
    /// junction's is the mean of its most important roads' heights where their strips begin
    /// (`town::graph::node_surface`), any other's is `node_y`.
    pub(crate) node_mid: Vec<f32>,
    /// Where a road is carried over another road or the railway.
    pub(crate) decks: Vec<Deck>,
    wgrid: HashMap<(i32, i32), Vec<(u16, u32)>>,
    /// Each beck's water level at each point of its line (`None` up at its head, before it has
    /// begun to fall), and how deep its channel is cut there under the land on its centre line.
    pub(crate) wlevel: Vec<Vec<Option<f32>>>,
    wcut: Vec<Vec<f32>>,
    /// how fast each beck runs at each point, how broken it is there (below a pier or a road
    /// it passes under), and metres from its head (`flow`)
    wspeed: Vec<Vec<f32>>,
    wturb: Vec<Vec<f32>>,
    walong: Vec<Vec<f32>>,
    /// The `pitch` areas (a level stopping place): which area, and the height it is levelled to.
    pitches: Vec<(usize, f32)>,
    /// The ground plan of each viaduct's deck (min x, min z, max x, max z), by deck.
    vbox: Vec<(usize, [f32; 4])>,
    /// The roads carried over the becks on small bridges, and which of them are near each
    /// `WCELL` square.
    pub(crate) spans: Vec<BeckSpan>,
    sgrid: HashMap<(i32, i32), Vec<u16>>,
    /// Each plain junction's carriageway as it is drawn (`junction_fan`).
    fans: Vec<Option<Fan>>,
    /// Whether each edge is carried over anything on a deck or a small bridge anywhere along it.
    bridged: Vec<bool>,
}

/// A bridge: the stretch of edge `e` within `half` metres of `s` is a deck over what crosses
/// it there (another road, or the railway); either side of it the road climbs to it on an
/// embankment, which the ground follows. The ground under the deck is graded to the road below
/// as if the bridge were not there.
pub struct Deck {
    pub(crate) e: u32,
    /// Metres along the edge from `a` to where the two cross.
    pub(crate) s: f32,
    /// Half the span along the edge: the abutments stand at `s - half` and `s + half`.
    pub(crate) half: f32,
    /// Where the two cross, and the way the road underneath runs there.
    pub(crate) at: P,
    pub under_dir: P,
    /// Height of the road or rails underneath, at the crossing (for a viaduct, the lowest
    /// ground under it).
    pub(crate) under_y: f32,
    /// Half the width kept clear for what passes under, square to `under_dir`: the abutments
    /// stand along it at this distance either side of the crossing, whatever the angle the two
    /// cross at (`under_deck`).
    pub(crate) clear: f32,
    /// A viaduct (`viaduct` in `network.txt`): the road runs level from one end of the span to
    /// the other over whatever is below, the deck is ground to everyone on it (`viaduct_y`) and
    /// `town::graph::viaducts` builds it on arches.
    pub(crate) viaduct: bool,
}

impl Deck {
    /// How far along its road, beyond the span, a vehicle is still held to the deck's height and
    /// between its parapets: the last of the embankment either end.
    const RUN_ON: f32 = 8.0;

    /// Where on the deck's road a point within `width` of its centre line is, if the deck (or
    /// the last `RUN_ON` metres of embankment either end) is under it. A bridge's span is the
    /// way kept clear below it (`clear` either side of the road or railway underneath, along
    /// `under_dir`), which a skew crossing cuts across the deck's road at a slant: so the span is
    /// measured square to the way below, not along the deck's road, or the far corners of a
    /// wide deck over a skew railway (the bypass over the Skelby and Moors Line) are left out of
    /// it, and a car in the outside of the carriageway there is on the ground under them: in
    /// the cutting.
    pub(crate) fn carries(&self, net: &Net, p: P, width: f32) -> Option<Hit> {
        let h = net.nearest_where(p[0], p[1], width, |k, _| k == self.e)?;
        let along = (h.s - self.s).abs();
        if self.viaduct {
            return (along < self.half + Self::RUN_ON).then_some(h);
        }
        // (`half` is `clear` over the sine of the angle they cross at: the run-on, square to
        // the way below)
        let across = dot(sub(p, self.at), left(self.under_dir)).abs();
        (along < self.half + 40.0 && across < self.clear * (1.0 + Self::RUN_ON / self.half)).then_some(h)
    }
}

/// Headroom from the road (or rails) underneath to the deck's surface.
pub(crate) const DECK_CLEAR: f32 = 6.6;
/// Depth of the deck from its surface to its soffit.
pub const DECK_DEPTH: f32 = 1.3;
/// Half the width kept clear under a bridge for the railway (its ballast and a cess each side).
const RAIL_CLEAR: f32 = 6.5;
/// A small bridge that carries a road over a beck (`BeckSpan`): its slab's depth under the road,
/// and its parapets' thickness (outside the road's corridor) and height over the road.
pub const BECK_SLAB: f32 = 0.45;
pub const BECK_PARAPET: f32 = 0.4;
pub const BECK_PARAPET_H: f32 = 1.05;

/// A road carried over a beck on a small bridge: from `s0` to `s1` metres along edge `e` the
/// channel goes on under the road (the ground is not graded across it there), and the road's
/// deck is ground to everyone on it (`Ground::span_y`). `town::graph::beck_bridges` builds it:
/// the slab, a stone parapet each side, the abutments where the banks come up to the road.
pub struct BeckSpan {
    pub(crate) e: u32,
    pub(crate) s0: f32,
    pub(crate) s1: f32,
    /// where the road's centre line crosses the beck's
    pub(crate) at: P,
    /// the ground plan of the deck with its parapets (min x, min z, max x, max z)
    bb: [f32; 4],
}

/// Half the width of a small bridge over a beck, to the outside of its parapets.
pub fn beck_span_half(c: Class) -> f32 {
    c.corridor() + BECK_PARAPET
}
/// A viaduct's parapets: how thick, how high above its pavements.
pub const PARAPET: f32 = 0.45;
pub const PARAPET_H: f32 = 1.25;
/// Half the width of a viaduct's deck over all: its road's corridor and a parapet.
pub fn viaduct_half(c: Class) -> f32 {
    c.corridor() + PARAPET
}


/// The land before water or roads: the plan's surface, moved east or west with the coast, its
/// hills (`hill::Hill`) over it, and the network's `rise` shapes on that (so a rise can dish the
/// top of a hill: the old quarry pit on The Quarry's summit).
pub fn base(x: f32, z: f32) -> f32 {
    let lay = &net().layout;
    let land = base_under_hills(x, z);
    lay.hills.iter().fold(land, |y, h| h.on(y, [x, z])) + lay.rises.iter().map(|r| r.at([x, z])).sum::<f32>()
}

/// The plan's surface alone, without the hills or the rises (what `hill::Hill::cover` compares
/// a hill with).
pub fn base_under_hills(x: f32, z: f32) -> f32 {
    let lay = &net().layout;
    crate::terrain::terrain_base(x - (lay.shore(z) - SHORE), z)
}

const WCELL: f32 = 48.0;

/// The still water: the sea and the harbour stand at this level.
pub const SEA_Y: f32 = -0.5;

/// A beck's banks stand at least this far over its water at the edge of its channel, and fall
/// away at one in one outside it (after a top `BANK_TOP` wide), for this far.
const BANK_OVER: f32 = 0.3;
const BANK_TOP: f32 = 6.0;
const BANK_OUT: f32 = 20.0;

/// How deep a beck's water is over the middle of its bed.
pub fn beck_depth(width: f32) -> f32 {
    0.3 + 0.05 * width
}

/// A beck's water level along its line, one level for each cross-section: its bed (the land on
/// its centre line, less the cut of a channel of its width) plus its depth, never rising
/// downstream (a beck is drawn from its head to its mouth), and never under the sea. Upstream of
/// its highest point (where the land climbs from the head before it falls) the channel is dry.
/// Where the level has to sit lower than the land would put it, the channel is cut deeper, so
/// that the water is always `beck_depth` over the middle of the bed. Returns the levels and the
/// cut under the land on the centre line at each point. A beck that ends in another (`mouth`:
/// the other's level there) comes down to it over its last `MOUTH_REACH` metres, so that the
/// two meet at one level. `cap`: the highest each cross-section's water may stand (under the
/// roads graded beside it).
/// A beck that falls more steeply than this on the whole runs in pools and falls.
const FALLS_GRADE: f32 = 0.008;
const FALL_MIN: f32 = 0.35;
const FALL_MAX: f32 = 1.0;

fn beck_levels(w: &layout::Water, cap: &[f32], mouth: Option<f32>) -> (Vec<Option<f32>>, Vec<f32>) {
    const MOUTH_REACH: f32 = 40.0;
    let full = 1.0 + 0.26 * w.width;
    let dep = beck_depth(w.width);
    let land: Vec<f32> = w.pts.iter().map(|p| base(p[0], p[1])).collect();
    let head = (0..land.len()).max_by(|&a, &b| land[a].total_cmp(&land[b]).then(b.cmp(&a))).unwrap_or(0);
    let mut lv = vec![None; land.len()];
    let mut cut = vec![full; land.len()];
    let mut run = f32::MAX;
    for k in head..land.len() {
        run = run.min(land[k] - full + dep).min(cap[k]);
        lv[k] = Some(run.max(SEA_Y));
    }
    // a gill that falls steeply runs in pools, each held level behind a ledge, and drops from
    // one to the next over a fall of FALL_MIN..FALL_MAX metres (the steeper, the higher)
    let len: f32 = w.pts.windows(2).map(|p| dist(p[0], p[1])).sum();
    let drop = lv[head].unwrap_or(0.0) - lv[land.len() - 1].unwrap_or(0.0);
    let grade = drop / (len * (1.0 - head as f32 / land.len() as f32)).max(1.0);
    if grade > FALLS_GRADE {
        let step = (grade * 40.0).clamp(FALL_MIN, FALL_MAX);
        let mut pool = f32::MAX;
        for k in head..land.len() {
            let Some(l) = lv[k] else { continue };
            if pool - l > step || pool > cap[k] || l <= SEA_Y + 0.01 {
                pool = l;
            }
            lv[k] = Some(pool.min(cap[k]));
        }
        // (a road's hold on the level may have broken a pool: never up again downstream)
        for k in head + 1..land.len() {
            if let (Some(a), Some(b)) = (lv[k - 1], lv[k]) {
                lv[k] = Some(b.min(a));
            }
        }
    }
    if let Some(m) = mouth {
        // the last reach eases down from its own level to the other's
        let mut left = vec![0.0f32; land.len()];
        for k in (0..land.len() - 1).rev() {
            left[k] = left[k + 1] + dist(w.pts[k], w.pts[k + 1]);
        }
        let m = m.max(SEA_Y);
        if let Some(r) = (0..land.len()).find(|&k| left[k] <= MOUTH_REACH) {
            if let Some(lr) = lv[r] {
                for k in r..land.len() {
                    lv[k] = lv[k].map(|l| l.min(m + (lr - m).max(0.0) * left[k] / left[r].max(1.0)));
                }
            }
        }
    }
    for k in head..land.len() {
        if let Some(l) = lv[k] {
            cut[k] = (land[k] - (l - dep)).max(dep);
        }
    }
    (lv, cut)
}

/// How a beck runs (`Ground::flow`).
#[derive(Clone, Copy, Debug)]
pub struct Flow {
    pub(crate) dir: P,
    pub(crate) speed: f32,
    pub(crate) turb: f32,
    pub(crate) along: f32,
    pub(crate) off: f32,
}

/// Each beck's speed, broken water and distance along, point by point. It runs faster where it
/// falls more steeply and where it is narrow (0.15 to 1.8 m/s), and breaks for 25 m below each
/// road it passes under and each pier of a viaduct that stands in it (and 10 m below a fall).
fn beck_flows(net: &Net, g: &Ground) -> (Vec<Vec<f32>>, Vec<Vec<f32>>, Vec<Vec<f32>>) {
    let (mut sp, mut tb, mut al) = (vec![], vec![], vec![]);
    for (i, w) in net.layout.water.iter().enumerate() {
        let m = w.pts.len();
        let mut along = vec![0.0f32; m];
        for k in 1..m {
            along[k] = along[k - 1] + dist(w.pts[k - 1], w.pts[k]);
        }
        let lv = &g.wlevel[i];
        let speed: Vec<f32> = (0..m)
            .map(|k| {
                let (a, b) = (k.saturating_sub(6), (k + 6).min(m - 1));
                let fall = match (lv[a], lv[b]) {
                    (Some(x), Some(y)) => (x - y) / (along[b] - along[a]).max(1.0),
                    _ => 0.0,
                };
                ((0.3 + 9.0 * fall) * (6.0 / w.width).sqrt()).clamp(0.15, 1.8)
            })
            .collect();
        // what stands in its way: the roads over it and the viaducts' piers in its channel
        // (where along it, how far below the water stays broken, how broken)
        let mut hits: Vec<(f32, f32, f32)> = vec![];
        for ed in &net.edges {
            for (_, at, _) in crossing(ed, &w.pts) {
                if let Some(k) = (0..m).min_by(|&a, &b| dist(w.pts[a], at).total_cmp(&dist(w.pts[b], at))) {
                    hits.push((along[k], 25.0, 0.8));
                }
            }
        }
        for d in g.decks.iter().filter(|d| d.viaduct) {
            let ed = &net.edges[d.e as usize];
            let n = ((2.0 * d.half) / 17.0).round().max(1.0) as usize;
            for j in 1..n {
                let p = ed.at(d.s - d.half + 2.0 * d.half * j as f32 / n as f32).0;
                if let Some(k) = (0..m).min_by(|&a, &b| dist(w.pts[a], p).total_cmp(&dist(w.pts[b], p))) {
                    if dist(w.pts[k], p) < w.width * 0.5 + 3.0 {
                        hits.push((along[k], 25.0, 0.8));
                    }
                }
            }
        }
        // and each fall between pools
        for k in 1..m {
            if let (Some(a), Some(b)) = (lv[k - 1], lv[k]) {
                if a - b > 0.2 {
                    hits.push((along[k], 10.0, 0.6));
                }
            }
        }
        let turb = (0..m).map(|k| hits.iter().map(|&(h, len, k0)| (along[k] - h, len, k0)).filter(|(d, len, _)| *d > -3.0 && d < len).map(|(d, len, k0)| k0 * (1.0 - d.max(0.0) / len).powi(2)).fold(0.0f32, f32::max)).collect();
        sp.push(speed);
        tb.push(turb);
        al.push(along);
    }
    (sp, tb, al)
}

/// Every beck's levels and cuts (`beck_levels`), the becks that end in another brought down to
/// its level at their mouths, and none standing higher than 0.6 m under a road graded
/// within reach of its banks (a lane along a hillside below a beck would be flooded).
fn all_beck_levels(net: &Net, g: &Ground) -> (Vec<Vec<Option<f32>>>, Vec<Vec<f32>>) {
    let water = &net.layout.water;
    let caps: Vec<Vec<f32>> = water
        .iter()
        .map(|w| {
            let reach = w.width * 0.5 + 5.0 + BANK_TOP;
            w.pts
                .iter()
                .map(|c| {
                    let mut cap = f32::MAX;
                    net.segs_near(c[0], c[1], reach + 30.0, |e, k| {
                        let ed = &net.edges[e as usize];
                        let (d, t) = seg_dist(*c, ed.pts[k as usize], ed.pts[k as usize + 1]);
                        let s = ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * t;
                        if d < reach + ed.class.corridor() + FLAT && !g.on_span(e, s) {
                            cap = cap.min(g.profile(net, e, s) - 0.6);
                        }
                    });
                    cap
                })
                .collect()
        })
        .collect();
    let first: Vec<_> = water.iter().zip(&caps).map(|(w, c)| beck_levels(w, c, None)).collect();
    water
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let end = *w.pts.last().unwrap();
            let mouth = water.iter().enumerate().filter(|(j, _)| *j != i).find_map(|(j, o)| {
                (0..o.pts.len() - 1).find_map(|k| {
                    let (d, t) = seg_dist(end, o.pts[k], o.pts[k + 1]);
                    let lv = &first[j].0;
                    if d >= o.width * 0.5 + 2.0 {
                        return None;
                    }
                    match (lv[k], lv[k + 1]) {
                        (Some(a), Some(b)) => Some(a + (b - a) * t),
                        (a, b) => a.or(b),
                    }
                })
            });
            match mouth {
                Some(m) => beck_levels(w, &caps[i], Some(m)),
                None => first[i].clone(),
            }
        })
        .unzip()
}

/// Each road's long profile, a height at each of its points, and each junction's height: the
/// land along the road, smoothed (more for faster roads), and pinned to one height where roads
/// meet.
fn long_profiles(net: &Net) -> (Vec<Vec<f32>>, Vec<f32>) {
    let mut ys: Vec<Vec<f32>> = net
        .edges
        .iter()
        .map(|e| {
            let raw: Vec<f32> = e.pts.iter().map(|p| base(p[0], p[1])).collect();
            let win = match e.class {
                Class::Dual | Class::A => 14,
                Class::Main | Class::Street => 7,
                Class::Track | Class::Path => 2,
                _ => 5,
            };
            let n = raw.len();
            let mut v = raw;
            for _ in 0..2 {
                let q = v.clone();
                for k in 0..n {
                    let (a, b) = (k.saturating_sub(win), (k + win).min(n - 1));
                    v[k] = q[a..=b].iter().sum::<f32>() / (b - a + 1) as f32;
                }
            }
            v
        })
        .collect();
    let node_y: Vec<f32> = net
        .nodes
        .iter()
        .map(|n| {
            // the most important road through decides
            let best = n.out.iter().map(|o| net.edges[o.0 as usize].class.rank()).min().unwrap_or(0);
            let v: Vec<f32> = n.out.iter().filter(|o| net.edges[o.0 as usize].class.rank() == best).map(|&(e, at_b)| if at_b { *ys[e as usize].last().unwrap() } else { ys[e as usize][0] }).collect();
            v.iter().sum::<f32>() / v.len().max(1) as f32
        })
        .collect();
    // Each road is pinned to its junctions' heights and eases from there to its own line
    // over half of what is left of it (at most 48 m), so that the corrections from the two
    // ends never overlap. From where it is pinned: the junction's middle, where the roads
    // meet in a plain junction (whose surface is drawn through the heights of the roads' ends,
    // `town::graph::node_surface`), and where its own strip begins at a roundabout or a
    // turning head, which are drawn level (`profile` puts it at that height there exactly,
    // whatever the points are: pinned at the middle only, a road met a roundabout's ring a
    // step up or down).
    for (i, e) in net.edges.iter().enumerate() {
        let v = &mut ys[i];
        let (ta, tb) = ends(net, e);
        let (ya, yb) = (node_y[e.a as usize], node_y[e.b as usize]);
        let (da, db) = (ya - along_y(e, v, ta), yb - along_y(e, v, tb));
        let reach = ((tb - ta) * 0.5).min(48.0).max(0.5);
        for (k, y) in v.iter_mut().enumerate() {
            let s = e.cum[k];
            *y = if s <= ta {
                ya
            } else if s >= tb {
                yb
            } else {
                *y + da * (1.0 - smooth01((s - ta) / reach)) + db * (1.0 - smooth01((tb - s) / reach))
            };
        }
    }
    (ys, node_y)
}

/// The bridges: lifts the road that goes over to clear what is under it, level across the span
/// and down again on embankments either side.
fn lift_over_decks(net: &Net, ys: &mut [Vec<f32>], decks: &[Deck]) {
    for d in decks.iter().filter(|d| d.viaduct) {
        // level from the land at one abutment to the land at the other, and the road either
        // side eased onto it
        let e = &net.edges[d.e as usize];
        let ys_e = &mut ys[d.e as usize];
        let (s0, s1) = (d.s - d.half, d.s + d.half);
        let at = |v: &[f32], s: f32| {
            let n = v.len();
            let f = (s / e.len.max(1e-3)).clamp(0.0, 1.0) * (n - 1) as f32;
            let k = (f as usize).min(n - 2);
            v[k] + (v[k + 1] - v[k]) * (f - k as f32)
        };
        let (y0, y1) = (base(e.at(s0).0[0], e.at(s0).0[1]), base(e.at(s1).0[0], e.at(s1).0[1]));
        let (o0, o1) = (y0 - at(ys_e, s0), y1 - at(ys_e, s1));
        const EASE: f32 = 50.0;
        for k in 0..ys_e.len() {
            let s = e.cum[k];
            if s >= s0 && s <= s1 {
                ys_e[k] = y0 + (y1 - y0) * (s - s0) / (s1 - s0).max(1e-3);
            } else if s < s0 && s0 - s < EASE {
                ys_e[k] += o0 * (1.0 - smooth01((s0 - s) / EASE));
            } else if s > s1 && s - s1 < EASE {
                ys_e[k] += o1 * (1.0 - smooth01((s - s1) / EASE));
            }
        }
    }
    for d in decks.iter().filter(|d| !d.viaduct) {
        let e = &net.edges[d.e as usize];
        let ys_e = &mut ys[d.e as usize];
        let at = {
            let n = ys_e.len();
            let f = (d.s / e.len.max(1e-3)).clamp(0.0, 1.0) * (n - 1) as f32;
            let k = (f as usize).min(n - 2);
            ys_e[k] + (ys_e[k + 1] - ys_e[k]) * (f - k as f32)
        };
        let lift = (d.under_y + DECK_CLEAR - at).max(0.0);
        let ramp = if e.class == Class::Dual { 150.0f32 } else { 115.0 }.min(d.s - d.half - 8.0).min(e.len - d.s - d.half - 8.0).max(20.0);
        for k in 0..ys_e.len() {
            let ds = ((e.cum[k] - d.s).abs() - d.half).max(0.0);
            if ds < ramp {
                ys_e[k] += lift * (0.5 + 0.5 * (std::f32::consts::PI * ds / ramp).cos());
            }
        }
    }
}

/// The stopping places (each by its area's number): level at the mean of the land inside them.
fn pitch_levels(net: &Net) -> Vec<(usize, f32)> {
    let mut pitches = vec![];
    for (i, a) in net.layout.areas.iter().enumerate().filter(|a| a.1.kind == "pitch") {
        let (mut sum, mut n) = (0.0f32, 0usize);
        let mut z = a.bb.1;
        while z <= a.bb.3 {
            let mut x = a.bb.0;
            while x <= a.bb.2 {
                if poly_contains(&a.poly, [x, z]) {
                    sum += base(x, z);
                    n += 1;
                }
                x += 4.0;
            }
            z += 4.0;
        }
        pitches.push((i, if n > 0 { sum / n as f32 } else { base(a.bb.0, a.bb.1) }));
    }
    pitches
}

impl Ground {
    fn new(net: &Net) -> Ground {
        let mut wgrid: HashMap<(i32, i32), Vec<(u16, u32)>> = HashMap::new();
        for (i, w) in net.layout.water.iter().enumerate() {
            let r = w.width * 0.5 + BANK_OUT + 2.0;
            for k in 0..w.pts.len() - 1 {
                let (a, b) = (w.pts[k], w.pts[k + 1]);
                let (c0, c1) = ((((a[0].min(b[0]) - r) / WCELL).floor() as i32, ((a[1].min(b[1]) - r) / WCELL).floor() as i32), (((a[0].max(b[0]) + r) / WCELL).floor() as i32, ((a[1].max(b[1]) + r) / WCELL).floor() as i32));
                for cj in c0.1..=c1.1 {
                    for ci in c0.0..=c1.0 {
                        wgrid.entry((ci, cj)).or_default().push((i as u16, k as u32));
                    }
                }
            }
        }
        let (mut ys, node_y) = long_profiles(net);
        // the bridges: lift the road that goes over to clear what is under it, level across
        // the span and down again on embankments either side
        let decks = find_decks(net, &ys);
        lift_over_decks(net, &mut ys, &decks);
        // roads that lie over each other, at one height (`meet`)
        meet::settle(net, &mut ys, &node_y, &decks);
        let pitches = pitch_levels(net);
        let vbox = decks
            .iter()
            .enumerate()
            .filter(|d| d.1.viaduct)
            .map(|(i, d)| {
                let e = &net.edges[d.e as usize];
                let w = viaduct_half(e.class) + 1.0;
                let (mut b0, mut b1, mut b2, mut b3) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
                for k in 0..=32 {
                    let p = e.at(d.s - d.half + 2.0 * d.half * k as f32 / 32.0).0;
                    (b0, b1, b2, b3) = (b0.min(p[0] - w), b1.min(p[1] - w), b2.max(p[0] + w), b3.max(p[1] + w));
                }
                (i, [b0, b1, b2, b3])
            })
            .collect();
        let node_mid = (0..net.nodes.len() as u32).map(|ni| meet::mid_y(net, &ys, &node_y, ni)).collect();
        let mut g = Ground { ys, node_y, node_mid, decks, wgrid, wlevel: vec![], wcut: vec![], wspeed: vec![], wturb: vec![], walong: vec![], pitches, vbox, spans: vec![], sgrid: HashMap::new(), fans: vec![], bridged: vec![] };
        g.fans = (0..net.nodes.len() as u32).map(|ni| g.junction_fan(net, ni)).collect();
        (g.wlevel, g.wcut) = all_beck_levels(net, &g);
        (g.wspeed, g.wturb, g.walong) = beck_flows(net, &g);
        g.spans = beck_spans(net, &g);
        for (i, b) in g.spans.iter().enumerate() {
            for cj in (b.bb[1] / WCELL).floor() as i32..=(b.bb[3] / WCELL).floor() as i32 {
                for ci in (b.bb[0] / WCELL).floor() as i32..=(b.bb[2] / WCELL).floor() as i32 {
                    g.sgrid.entry((ci, cj)).or_default().push(i as u16);
                }
            }
        }
        g.bridged = (0..net.edges.len() as u32).map(|e| g.decks.iter().any(|d| d.e == e) || g.spans.iter().any(|b| b.e == e)).collect();
        g
    }

    /// The small bridge over a beck at a point, if the point is on one (its road, pavements and
    /// parapets): the height of its road there. This is the ground for anyone up there.
    pub fn span_y(&self, net: &Net, x: f32, z: f32) -> Option<f32> {
        let v = self.sgrid.get(&((x / WCELL).floor() as i32, (z / WCELL).floor() as i32))?;
        for &i in v {
            let b = &self.spans[i as usize];
            if x < b.bb[0] || x > b.bb[2] || z < b.bb[1] || z > b.bb[3] {
                continue;
            }
            let c = net.edges[b.e as usize].class;
            if let Some(h) = net.nearest_where(x, z, beck_span_half(c), |k, _| k == b.e) {
                if h.s >= b.s0 && h.s <= b.s1 {
                    return Some(self.profile(net, b.e, h.s));
                }
            }
        }
        None
    }

    /// The line of a bridge's abutments that cuts a square of the ground (its corners, `pts`),
    /// near enough the bridge that the ground steps there: a point on the line and the line's
    /// normal (pointing out of the way kept clear under the deck). The ground is level on the
    /// way below and high on the embankment behind, and the step is the abutment's or its wing
    /// wall's (`town::graph::bridges`).
    pub fn abutment_line(&self, pts: &[P]) -> Option<(P, P)> {
        let c = pts.iter().fold([0.0f32; 2], |a, p| add(a, mul(*p, 1.0 / pts.len() as f32)));
        for d in self.decks.iter().filter(|d| !d.viaduct) {
            if dist(d.at, c) > d.half + 60.0 {
                continue;
            }
            let nu = left(d.under_dir);
            for k in [-1.0f32, 1.0] {
                let (lo, hi) = pts.iter().map(|p| dot(sub(*p, d.at), nu) * k - d.clear).fold((f32::MAX, f32::MIN), |a, b| (a.0.min(b), a.1.max(b)));
                if lo < 0.0 && hi > 0.0 {
                    return Some((add(d.at, mul(nu, k * d.clear)), mul(nu, k)));
                }
            }
        }
        None
    }

    /// The line junction `ni`'s surface is laid a skin over at a point (`Fan::top`), where it lays
    /// one there.
    pub(crate) fn junction_y(&self, ni: u32, p: P) -> Option<f32> {
        self.fans[ni as usize].as_ref()?.top(p)
    }

    /// A plain junction's carriageway as `node_surface` draws it at the least (it lifts its
    /// kerbs and rings over the ground, never lowers them): a fan straight out from its middle
    /// (`node_mid`) to its rim (`Net::junction_rim`), each road's end at that road's height there
    /// and each corner's kerb going from the one to the next. None for a junction drawn without
    /// one.
    pub(crate) fn junction_fan(&self, net: &Net, ni: u32) -> Option<Fan> {
        let nd = &net.nodes[ni as usize];
        if nd.r > 0.0 {
            return None;
        }
        let rim = net.junction_rim(ni);
        const PER: usize = 1 + KERB_ARC + 3;
        if rim.is_empty() || rim.len() != nd.out.len() * PER {
            return None;
        }
        let round = net.round(ni);
        let ends: Vec<f32> = round
            .iter()
            .map(|&(e, at_b)| {
                let ed = &net.edges[e as usize];
                self.profile(net, e, if at_b { ed.len - ed.tb } else { ed.ta })
            })
            .collect();
        let mut ys = Vec::with_capacity(rim.len());
        for k in 0..ends.len() {
            let (ya, yb) = (ends[k], ends[(k + 1) % ends.len()]);
            ys.push(ya);
            ys.extend(kerb_ys(&rim[k * PER + 1..(k + 1) * PER], ya, yb));
        }
        // each corner out past its kerb: how far its paving or verge goes, and the line it is
        // laid a skin over there (`node_surface`: paved a kerb up in town and on the bigger
        // roads, else grass 3 cm up)
        let town = net.layout.district_at([nd.x, nd.z]).is_some();
        let corners: Vec<(f32, f32)> = (0..round.len())
            .map(|k| {
                let (ca, cb) = (net.edges[round[k].0 as usize].class, net.edges[round[(k + 1) % round.len()].0 as usize].class);
                let (wa, wb) = (ca.verge() + ca.pavement(), cb.verge() + cb.pavement());
                let paved = (wa > 0.0 || wb > 0.0) && (town || matches!(ca, Class::Estate | Class::Street | Class::Terrace | Class::Main));
                (wa.max(wb).max(1.6), if paved { crate::roads::PAVE_Y } else { -0.01 })
            })
            .collect();
        Some(Fan::new([nd.x, nd.z], self.node_mid[ni as usize], rim, ys, PER, corners))
    }

    /// `graded_as` at a point of the lattice, on its own side of any abutment line (kept once
    /// worked out: each point is asked for by each of its neighbours, `sink`).
    fn graded_at(&self, net: &Net, q: P) -> f32 {
        let key = ((q[0] / STEP).round() as i32, (q[1] / STEP).round() as i32);
        GRADED.with(|m| m.borrow().get(&key).copied()).unwrap_or_else(|| {
            let y = self.graded_as(net, q[0], q[1], q);
            GRADED.with(|m| {
                let mut m = m.borrow_mut();
                if m.len() >= 400_000 {
                    m.clear();
                }
                m.insert(key, y);
            });
            y
        })
    }

    /// How far to let the ground down at a point of the lattice (graded to `g` there), so that
    /// the ground drawn from it, straight to the next points of the lattice (each graded as it
    /// is, `graded_at`), stands nowhere over what the roads lay (`road_at`). Each point is let
    /// down by the most the ground drawn would stand over them anywhere in the triangles of the
    /// lattice it is a corner of, so that, every corner of a triangle let down so, the whole
    /// triangle lies under them. Nothing away from the roads.
    fn sink(&self, net: &Net, p: P, g: f32) -> f32 {
        let diag = STEP * std::f32::consts::SQRT_2;
        // the stretches of road laid within reach, and the junctions
        let mut segs: Vec<(u32, u16)> = vec![];
        let mut laid: Vec<u32> = vec![];
        net.segs_near(p[0], p[1], 20.0, |e, k| {
            let ed = &net.edges[e as usize];
            let d = seg_dist(p, ed.pts[k as usize], ed.pts[k as usize + 1]).0;
            if d < ed.class.corridor() + diag && !segs.contains(&(e, k)) {
                segs.push((e, k));
                if !laid.contains(&e) {
                    laid.push(e);
                }
            }
        });
        let mut fans: Vec<&Fan> = vec![];
        net.nodes_near(p[0], p[1], 40.0 + diag, |ni| {
            if let Some(f) = &self.fans[ni as usize] {
                if dist(f.c, p) < f.reach + diag && !fans.iter().any(|g| std::ptr::eq(*g, f)) {
                    fans.push(f);
                }
            }
        });
        if fans.is_empty() && laid.is_empty() {
            return 0.0;
        }
        // the ground graded at the points of the lattice round this one (each kept once worked
        // out: it is asked for by each of its neighbours)
        let mut hs = [[g; 3]; 3];
        for (j, row) in hs.iter_mut().enumerate() {
            for (i, h) in row.iter_mut().enumerate() {
                if (i, j) != (1, 1) {
                    *h = self.graded_at(net, [p[0] + (i as f32 - 1.0) * STEP, p[1] + (j as f32 - 1.0) * STEP]);
                }
            }
        }
        let h = |i: i32, j: i32| hs[(j + 1) as usize][(i + 1) as usize];
        let mut over = 0.0f32;
        // what the roads lay in each of the four squares of the lattice round it, every half
        // metre (each square is round four points of the lattice: kept once worked out)
        let (gx, gz) = ((p[0] / STEP).round() as i32, (p[1] / STEP).round() as i32);
        let mut laid_in = [[f32::MIN; RS * RS]; 4];
        // (a square cut by a bridge's abutment line, or across the edge of the harbour, is drawn
        // in pieces of its own, `town::graph::abutment_square`, `quay_square`, not as the two
        // triangles: it is left out)
        let mut own = [false; 4];
        for (n, sq) in laid_in.iter_mut().enumerate() {
            let key = (gx - 1 + (n % 2) as i32, gz - 1 + (n / 2) as i32);
            let cs = [[0.0f32, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]].map(|o| [(key.0 as f32 + o[0]) * STEP, (key.1 as f32 + o[1]) * STEP]);
            own[n] = self.abutment_line(&cs).is_some() || cs.iter().any(|q| net.layout.area_at(*q).is_some_and(|a| net.layout.areas[a].kind == "basin"));
            if own[n] {
                continue;
            }
            *sq = ROADS.with(|m| m.borrow().get(&key).map(|b| **b)).unwrap_or_else(|| {
                let mut v = [f32::MIN; RS * RS];
                // (only the roads that come over this square)
                let sc = [(key.0 as f32 + 0.5) * STEP, (key.1 as f32 + 0.5) * STEP];
                let segs: Vec<(u32, u16)> = segs.iter().copied().filter(|&(e, k)| {
                    let ed = &net.edges[e as usize];
                    seg_dist(sc, ed.pts[k as usize], ed.pts[k as usize + 1]).0 < ed.class.corridor() + diag * 0.5
                }).collect();
                let fans: Vec<&Fan> = fans.iter().copied().filter(|f| dist(f.c, sc) < f.reach + diag * 0.5).collect();
                if !segs.is_empty() || !fans.is_empty() {
                    for (k, y) in v.iter_mut().enumerate() {
                        let q = [(key.0 as f32 + (k % RS) as f32 / SUB as f32) * STEP, (key.1 as f32 + (k / RS) as f32 / SUB as f32) * STEP];
                        *y = self.road_at(net, q, &segs, &fans);
                    }
                }
                ROADS.with(|m| {
                    let mut m = m.borrow_mut();
                    if m.len() >= 20_000 {
                        m.clear();
                    }
                    m.insert(key, Box::new(v));
                });
                v
            });
        }
        let sub = SUB as i32;
        for j in -sub..=sub {
            for i in -sub..=sub {
                // the triangle of the lattice q is in (`lattice_y`'s), if this point is a corner
                // of it, and the ground drawn there from its corners as graded
                let (a, b) = (i as f32 / sub as f32, j as f32 / sub as f32);
                let (i0, j0) = (if i < 0 { -1 } else { 0 }, if j < 0 { -1 } else { 0 });
                let (fa, fb) = (a - i0 as f32, b - j0 as f32);
                let drawn = if fa + fb <= 1.0 {
                    if !((i0, j0) == (0, 0) || (i0 + 1, j0) == (0, 0) || (i0, j0 + 1) == (0, 0)) {
                        continue;
                    }
                    h(i0, j0) + (h(i0 + 1, j0) - h(i0, j0)) * fa + (h(i0, j0 + 1) - h(i0, j0)) * fb
                } else {
                    if !((i0 + 1, j0 + 1) == (0, 0) || (i0 + 1, j0) == (0, 0) || (i0, j0 + 1) == (0, 0)) {
                        continue;
                    }
                    h(i0 + 1, j0 + 1) + (h(i0, j0 + 1) - h(i0 + 1, j0 + 1)) * (1.0 - fa) + (h(i0 + 1, j0) - h(i0 + 1, j0 + 1)) * (1.0 - fb)
                };
                let n = ((j0 + 1) * 2 + i0 + 1) as usize;
                if own[n] {
                    continue;
                }
                let road = laid_in[n][((j - j0 * sub) * (sub + 1) + i - i0 * sub) as usize];
                if road > f32::MIN {
                    over = over.max(drawn - road - UNDER_SKIN);
                }
            }
        }
        // (no more than `SINK_MAX`: where more is wanted, two roads are laid over each other at
        // heights no ground could lie under both, as where the bypass's slip roads leave it)
        over.min(SINK_MAX)
    }

    /// What the roads lay at a point, the highest of them (where two lie over each other, as a
    /// slip road over the carriageway it leaves, the one on top is what shows): a carriageway
    /// at its profile, a pavement at its top, a junction's fan, a corner's paving at its top.
    /// `f32::MIN` where none is. `segs` and `fans`: those near enough to be there.
    fn road_at(&self, net: &Net, q: P, segs: &[(u32, u16)], fans: &[&Fan]) -> f32 {
        let mut road = f32::MIN;
        // each road's nearest point to q, of those stretches
        let mut near = [(u32::MAX, 0.0f32, 0.0f32); 12];
        let mut nn = 0;
        for &(e, k) in segs {
            let ed = &net.edges[e as usize];
            let (d, t) = seg_dist(q, ed.pts[k as usize], ed.pts[k as usize + 1]);
            if d >= ed.class.corridor() {
                continue;
            }
            let s = ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * t;
            match near[..nn].iter().position(|n| n.0 == e) {
                Some(k) => {
                    if d < near[k].1 {
                        near[k] = (e, d, s);
                    }
                }
                None if nn < near.len() => {
                    near[nn] = (e, d, s);
                    nn += 1;
                }
                None => {}
            }
        }
        for &(e, d, s) in &near[..nn] {
            let ed = &net.edges[e as usize];
            let c = ed.class;
            if s < ed.ta || s > ed.len - ed.tb || (self.bridged.get(e as usize).copied().unwrap_or(true) && (self.under_deck(e, s, q) || self.over_beck(e, s))) {
                continue;
            }
            // (each band at the line the roads lay it a skin over, `town::graph::band_top`: a
            // pavement or an estate's kerbed verge a kerb up, a grass verge 3 cm up, 1 cm under
            // the skin)
            if d < c.half() {
                road = road.max(self.profile(net, e, s));
            } else if d < c.half() + c.verge() {
                if !matches!(c, Class::Alley | Class::Track | Class::Path) {
                    road = road.max(self.profile(net, e, s) + if c == Class::Estate { crate::roads::PAVE_Y } else { -0.01 });
                }
            } else if c.pavement() > 0.0 {
                road = road.max(self.profile(net, e, s) + crate::roads::PAVE_Y);
            }
        }
        for f in fans.iter().filter(|f| dist(f.c, q) < f.reach) {
            if let Some(y) = f.top(q) {
                road = road.max(y);
            }
        }
        road
    }

    /// Is a stretch of an edge (`s` metres along it) carried over a beck on a small bridge?
    pub fn over_beck(&self, e: u32, s: f32) -> bool {
        self.spans.iter().any(|b| b.e == e && s >= b.s0 && s <= b.s1)
    }

    /// Is a point under the deck of a bridge that carries edge `e` (`s` metres along it is the
    /// nearest), or in the way kept clear for what passes under it, where the ground does not
    /// follow the road over? For a bridge that is the strip `Deck::clear` either side of the
    /// road or railway below, at whatever angle the two cross, so that the embankments stop
    /// square to it at the abutments (`town::graph::bridges`); for a viaduct, its span.
    pub fn under_deck(&self, e: u32, s: f32, p: P) -> bool {
        self.decks.iter().any(|d| {
            d.e == e
                && if d.viaduct {
                    (s - d.s).abs() < d.half
                } else {
                    (s - d.s).abs() < d.half + 40.0 && dot(sub(p, d.at), left(d.under_dir)).abs() < d.clear
                }
        })
    }

    /// The deck of a viaduct at a point, if the point is on it (its road, pavements and
    /// parapets): the height of its road there. This is the ground for anyone up there.
    pub fn viaduct_y(&self, net: &Net, x: f32, z: f32) -> Option<f32> {
        for (i, b) in &self.vbox {
            if x < b[0] || x > b[2] || z < b[1] || z > b[3] {
                continue;
            }
            let d = &self.decks[*i];
            let c = net.edges[d.e as usize].class;
            if let Some(h) = net.nearest_where(x, z, viaduct_half(c), |k, _| k == d.e) {
                if (h.s - d.s).abs() <= d.half {
                    return Some(self.profile(net, d.e, h.s));
                }
            }
        }
        None
    }

    /// The deck a point is on, if it is on the carriageway or verges of a bridge (or the few
    /// metres of embankment either end): its height there.
    pub fn deck_y(&self, net: &Net, x: f32, z: f32) -> Option<f32> {
        for d in &self.decks {
            if dist(d.at, [x, z]) > d.half + 40.0 {
                continue;
            }
            let c = net.edges[d.e as usize].class;
            if let Some(h) = d.carries(net, [x, z], c.half() + c.verge() + 1.0) {
                return Some(self.profile(net, d.e, h.s));
            }
        }
        None
    }

    /// Is a stretch of an edge (`s` metres along it) the span of a bridge, where the ground
    /// below does not follow it?
    pub fn on_span(&self, e: u32, s: f32) -> bool {
        self.decks.iter().any(|d| d.e == e && (s - d.s).abs() < d.half)
    }

    /// Height of an edge's centre line `s` metres along it.
    pub fn profile(&self, net: &Net, e: u32, s: f32) -> f32 {
        // Inside a plain junction (short of where the road's strip begins) the junction's
        // surface is drawn straight from its middle to the road's end (`node_surface`), and the
        // road is taken to be the same, so that the ground graded to it lies just under that
        // surface and does not come up through it.
        let ed = &net.edges[e as usize];
        let s = s.clamp(0.0, ed.len);
        let (ta, tb) = ends(net, ed);
        let (ia, ib) = (ed.ta.max(0.0), ed.len - ed.tb.max(0.0));
        if ta == 0.0 && s < ia && ia < ib {
            let (y0, y1) = (self.node_mid[ed.a as usize], self.strip_y(net, e, ia));
            return y0 + (y1 - y0) * s / ia;
        }
        if tb == ed.len && s > ib && ia < ib {
            let (y0, y1) = (self.node_mid[ed.b as usize], self.strip_y(net, e, ib));
            return y0 + (y1 - y0) * (ed.len - s) / (ed.len - ib);
        }
        self.strip_y(net, e, s)
    }

    /// `profile` along the road's own strip: between its points by their distance along (as the
    /// strips are drawn), and exactly at a junction's height where it is pinned to it.
    fn strip_y(&self, net: &Net, e: u32, s: f32) -> f32 {
        let ed = &net.edges[e as usize];
        let ys = &self.ys[e as usize];
        let (ta, tb) = ends(net, ed);
        let (ya, yb) = (self.node_y[ed.a as usize], self.node_y[ed.b as usize]);
        if s <= ta {
            return ya;
        }
        if s >= tb {
            return yb;
        }
        // the knots either side: a point of the road, or the end of its strip
        let k = ed.cum.partition_point(|c| *c <= s);
        let (s0, y0) = if k == 0 || ed.cum[k - 1] <= ta { (ta, ya) } else { (ed.cum[k - 1], ys[k - 1]) };
        let (s1, y1) = if k >= ed.cum.len() || ed.cum[k] >= tb { (tb, yb) } else { (ed.cum[k], ys[k]) };
        y0 + (y1 - y0) * ((s - s0) / (s1 - s0).max(1e-6)).clamp(0.0, 1.0)
    }

    /// Is any beck's line within `r` (and its channel's half width) of a point?
    pub fn near_beck(&self, net: &Net, x: f32, z: f32, r: f32) -> bool {
        let (c0, c1) = (((x - r) / WCELL).floor() as i32, ((x + r) / WCELL).floor() as i32);
        let (d0, d1) = (((z - r) / WCELL).floor() as i32, ((z + r) / WCELL).floor() as i32);
        (d0..=d1).any(|cj| {
            (c0..=c1).any(|ci| {
                self.wgrid.get(&(ci, cj)).is_some_and(|v| {
                    v.iter().any(|&(i, k)| {
                        let w = &net.layout.water[i as usize];
                        seg_dist([x, z], w.pts[k as usize], w.pts[k as usize + 1]).0 < r + w.width * 0.5 + 5.0
                    })
                })
            })
        })
    }

    /// How far the becks have cut down at a point.
    pub fn water(&self, net: &Net, x: f32, z: f32) -> f32 {
        self.beck(net, x, z).0
    }

    /// The beck at a point: how far its channel is cut down there, and the level of its water
    /// (the level of the cross-section the point is on, whatever the ground does there: `None`
    /// outside every channel and at a beck's dry head). Where channels meet, the deeper decides.
    pub fn beck(&self, net: &Net, x: f32, z: f32) -> (f32, Option<f32>) {
        let b = self.beck_at(net, x, z);
        (b.0, b.1)
    }

    /// `beck`, and the lowest the ground may be there (`None` for no limit): the channel's own
    /// shape from its bed up to a little over the water at its edge, and falling away outside
    /// it, so that where the land falls away across a channel a low bank holds the water in.
    fn beck_at(&self, net: &Net, x: f32, z: f32) -> (f32, Option<f32>, Option<f32>, Option<(usize, usize, f32)>) {
        let (mut depth, mut level, mut floor, mut nearest, mut which) = (0.0f32, None, None, f32::MAX, None);
        if let Some(v) = self.wgrid.get(&((x / WCELL).floor() as i32, (z / WCELL).floor() as i32)) {
            // each beck's nearest stretch decides for that beck (so that a cross-section is
            // one level from bank to bank), then the deeper beck (or, outside every channel,
            // the nearer one's bank)
            let mut near: [(usize, usize, f32, f32); 4] = [(usize::MAX, 0, f32::MAX, 0.0); 4];
            for &(i, k) in v {
                let (i, k) = (i as usize, k as usize);
                let w = &net.layout.water[i];
                let (d, t) = seg_dist([x, z], w.pts[k], w.pts[k + 1]);
                if d > w.width * 0.5 + BANK_OUT {
                    continue;
                }
                match near.iter_mut().find(|n| n.0 == i || n.0 == usize::MAX) {
                    Some(n) if n.0 == usize::MAX || d < n.2 => *n = (i, k, d, t),
                    _ => {}
                }
            }
            for &(i, k, d, t) in near.iter().filter(|n| n.0 != usize::MAX) {
                let w = &net.layout.water[i];
                let bed = w.width * 0.5;
                let cut = &self.wcut[i];
                let full = cut[k] + (cut[k + 1] - cut[k]) * t;
                let edge = bed + 5.0;
                let shape = smooth01((d - bed * 0.6) / (bed * 0.4 + 5.0));
                let dep = full * (1.0 - shape);
                if dep > depth || (depth == 0.0 && d - edge < nearest) {
                    depth = dep;
                    nearest = d - edge;
                    which = Some((i, k, t));
                    let lv = &self.wlevel[i];
                    let l = match (lv[k], lv[k + 1]) {
                        (Some(a), Some(b)) => Some(a + (b - a) * t),
                        (a, b) => a.or(b),
                    };
                    // the level reaches over the bank's top, so that the ground (drawn on a
                    // four-metre lattice) meets it wherever it does
                    // (and no further: past the bank's top the land may fall away under the
                    // level, and a square of the lattice with a corner out there was drawn as
                    // water standing in the air beside the beck: Hagg Beck's, in sheets down
                    // the hill above Raven Howe Road, P73)
                    level = l.filter(|_| d < edge + BANK_TOP);
                    floor = l.map(|l| {
                        let (bedl, top) = (l - beck_depth(w.width), l + BANK_OVER);
                        if d < edge {
                            bedl + (top - bedl) * shape
                        } else {
                            top - (d - edge - BANK_TOP).max(0.0)
                        }
                    });
                }
            }
        }
        (depth, level, floor, which)
    }

    /// How the water runs at a point of a beck's channel: which way (unit, x and z), how fast
    /// (m/s), how broken it is just below something in its way (0..1), and the metres along the
    /// beck from its head and across it (left of the way it runs) for flow-aligned texture.
    pub fn flow(&self, net: &Net, x: f32, z: f32) -> Option<Flow> {
        let (_, level, _, which) = self.beck_at(net, x, z);
        level?;
        let (i, k, t) = which?;
        let w = &net.layout.water[i];
        let (a, b) = (w.pts[k], w.pts[k + 1]);
        let dir = unit(sub(b, a));
        let lerp1 = |v: &[f32]| v[k] + (v[k + 1] - v[k]) * t;
        let foot = lerp(a, b, t);
        let off = dot(sub([x, z], foot), left(dir));
        Some(Flow { dir, speed: lerp1(&self.wspeed[i]), turb: lerp1(&self.wturb[i]), along: lerp1(&self.walong[i]), off })
    }

    /// The exact surface at a point (the lattice is sampled from this).
    fn exact(&self, net: &Net, x: f32, z: f32) -> f32 {
        let lay = &net.layout;
        // the harbour's basin is dredged right out to its mouth, past the beach
        if lay.area_at([x, z]).is_some_and(|a| lay.areas[a].kind == "basin") {
            return BASIN_Y;
        }
        self.exact_dry(net, x, z)
    }

    /// `exact` as if there were no harbour basin: the quay's level at the edge of it.
    fn exact_dry(&self, net: &Net, x: f32, z: f32) -> f32 {
        self.exact_dry_as(net, x, z, [x, z])
    }

    /// `exact`, with the ground on the side of a bridge's abutment line that `like` is on
    /// (`Ground::under_deck`): the surface there carried on to the line from that side, so that
    /// a square of the lattice cut by the line is drawn as two pieces with a step between them
    /// under the abutment (`abutment_line`).
    pub(crate) fn exact_as(&self, net: &Net, x: f32, z: f32, like: P) -> f32 {
        let lay = &net.layout;
        if lay.area_at([x, z]).is_some_and(|a| lay.areas[a].kind == "basin") {
            return BASIN_Y;
        }
        self.exact_dry_as(net, x, z, like)
    }

    /// The land graded level across the roads near a point (to a blend of their profiles,
    /// the nearest counting for most) and eased into the land beyond.
    fn graded_as(&self, net: &Net, x: f32, z: f32, like: P) -> f32 {
        let lay = &net.layout;
        let shore = lay.shore(z);
        if x > shore - 12.0 {
            return -(x - (shore - 12.0)) * 0.04;
        }
        let mut land = base(x, z);
        // a stopping place is levelled, and the land eased onto it over a few metres round it
        for &(i, y) in &self.pitches {
            let a = &lay.areas[i];
            const BANK: f32 = 12.0;
            if x < a.bb.0 - BANK || x > a.bb.2 + BANK || z < a.bb.1 - BANK || z > a.bb.3 + BANK {
                continue;
            }
            let w = if poly_contains(&a.poly, [x, z]) { 1.0 } else { 1.0 - smooth01(poly_dist(&a.poly, [x, z]) / BANK) };
            land += (y - land) * w;
        }
        let (cut, _, floor, _) = self.beck_at(net, x, z);
        land -= cut;
        if let Some(f) = floor {
            land = land.max(f);
        }
        // the roads near enough to grade the ground: the nearest point of each
        let mut found: [(u32, f32, f32); 8] = [(u32::MAX, 0.0, 0.0); 8];
        let mut nf = 0;
        let reach = 28.0;
        net.segs_near(x, z, reach, |e, k| {
            let ed = &net.edges[e as usize];
            let lim = ed.class.corridor() + FLAT + SHOULDER;
            let (d, t) = seg_dist([x, z], ed.pts[k as usize], ed.pts[k as usize + 1]);
            if d >= lim {
                return;
            }
            let s = ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * t;
            match found[..nf].iter_mut().find(|f| f.0 == e) {
                Some(f) => {
                    if d < f.1 {
                        *f = (e, d, s);
                    }
                }
                None if nf < 8 => {
                    found[nf] = (e, d, s);
                    nf += 1;
                }
                None => {}
            }
        });
        let (mut wmax, mut sum, mut wsum) = (0.0f32, 0.0f32, 0.0f32);
        // (the same for the roads that cross a beck on a small bridge here: `cut_to`, below)
        let (mut bmax, mut bsum, mut bwsum) = (0.0f32, 0.0f32, 0.0f32);
        // how far outside the nearest road's own corridor (carriageway and pavements) the point is
        let mut out = f32::MAX;
        for &(e, d, s) in &found[..nf] {
            // (a bridge's deck: the ground goes on under it, the road or railway below between
            // the abutments and the beck's channel under a small bridge)
            if self.under_deck(e, s, like) {
                continue;
            }
            if self.over_beck(e, s) {
                let c = net.edges[e as usize].class;
                let w = 1.0 - smooth01((d - c.corridor() - FLAT) / SHOULDER);
                if w > 0.0 {
                    let w3 = w * w * w / (0.5 + d).powi(3);
                    bmax = bmax.max(w);
                    bsum += w3 * self.profile(net, e, s);
                    bwsum += w3;
                }
                continue;
            }
            let c = net.edges[e as usize].class;
            out = out.min(d - c.corridor());
            let w = 1.0 - smooth01((d - c.corridor() - FLAT) / SHOULDER);
            if w <= 0.0 {
                continue;
            }
            // the nearer road counts for far more, so one road's kerb is at its own height
            // even where another runs close by
            let w3 = w * w * w / (0.5 + d).powi(3);
            wmax = wmax.max(w);
            sum += w3 * self.profile(net, e, s);
            wsum += w3;
        }
        // roundabouts and turning heads are level right across
        net.nodes_near(x, z, 40.0, |ni| {
            let n = &net.nodes[ni as usize];
            if n.r > 0.0 {
                let d = (n.x - x).hypot(n.z - z);
                let w = 1.0 - smooth01((d - n.r - 3.0 - FLAT) / SHOULDER);
                if w > 0.0 {
                    out = out.min(d - n.r - 3.0);
                    let w3 = w * w * w * 4.0 / (0.5 + (d - n.r).max(0.0)).powi(3);
                    wmax = wmax.max(w);
                    sum += w3 * self.node_y[ni as usize];
                    wsum += w3;
                }
            }
        });
        // A small bridge's road fills nothing (the channel runs on under it), but where the
        // land beside the channel stands over the road it is cut down to it, as any road's
        // cutting is: Viaduct Road crosses Hagg Beck on the skew along a hillside, and the hill
        // on its uphill side, left ungraded for the length of the span, stood half a metre over
        // the pavement and the near lane (M19).
        let cut_to = |y: f32| if bwsum > 0.0 { y.min(y + (bsum / bwsum - y) * bmax) } else { y };
        if wsum <= 0.0 {
            return cut_to(land);
        }
        let graded = land + (sum / wsum - land) * wmax;
        // a beck's channel is not filled by the grading of a road beside it: outside the road's
        // own corridor it is cut again (a road over a beck goes over it on a small bridge,
        // `BeckSpan`, and does not grade it at all)
        let y = cut_to(if cut > 0.0 && land < graded { graded + (land - graded) * smooth01((out - 0.5) / 2.0) } else { graded });
        // nor is its bank cut away by a road that runs beside it lower than its water (Raven
        // Howe Road climbs under Hagg Beck's ledge: the beck's water stood in sheets over the
        // road's cutting, P73): outside the road's own corridor the bank stands again
        match floor {
            Some(f) if y < f && out < f32::MAX => y + (f - y) * smooth01((out - 0.5) / 2.0),
            _ => y,
        }
    }

    /// The ground at a point: graded to the roads (`graded_as`), and then let down wherever the
    /// ground drawn from it, straight from one point of the lattice to the next, would stand
    /// over what a road lays (`sink`).
    fn exact_dry_as(&self, net: &Net, x: f32, z: f32, like: P) -> f32 {
        let (fx, fz) = (x / STEP, z / STEP);
        if (fx - fx.round()).abs() < 1e-4 && (fz - fz.round()).abs() < 1e-4 && like == [x, z] {
            let g = self.graded_at(net, [x, z]);
            return g - self.sink(net, [x, z], g);
        }
        let g = self.graded_as(net, x, z, like);
        if (fx - fx.round()).abs() < 1e-4 && (fz - fz.round()).abs() < 1e-4 {
            return g - self.sink(net, [x, z], g);
        }
        // (between the points of the lattice, as at a bridge's abutment line, let down as the
        // lattice is there, straight between its points, so that it meets the squares beside)
        let (i, j) = (fx.floor(), fz.floor());
        let sunk = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].map(|(di, dj)| {
            let q = [(i + di) * STEP, (j + dj) * STEP];
            self.sink(net, q, self.graded_at(net, q))
        });
        g - lattice_y(sunk, fx - i, fz - j)
    }
}

/// The heights of the points of the kerb round a corner of a plain junction, from the one
/// road's end at `ya` to the next's at `yb`: by how far along the kerb each is. (By their
/// number, where a road too short to be cut back by the kerb's radius left the curve's points
/// all in a heap at its end, the kerb climbed from the one height to the other in under a
/// metre: a lip across the corner of Tide Row and Bank Top.)
pub(crate) fn kerb_ys(kerb: &[P], ya: f32, yb: f32) -> Vec<f32> {
    let cum = cumlen(kerb);
    let len = cum.last().copied().unwrap_or(0.0).max(1e-4);
    let m = kerb.len() - 1;
    (0..=m).map(|i| if i == 0 { ya } else if i == m { yb } else { ya + (yb - ya) * smooth01(cum[i] / len) }).collect()
}

/// A plain junction's carriageway as it is drawn (`Ground::junction_fan`).
pub(crate) struct Fan {
    c: P,
    mid: f32,
    rim: Vec<P>,
    /// The height at each point of the rim.
    ys: Vec<f32>,
    /// Points of the rim to each road: its end's left kerb, then the kerb round the corner.
    per: usize,
    /// Each corner's paving or verge: how far it goes out past its kerb, and how far over the
    /// kerb's foot the line it is laid a skin over is.
    corners: Vec<(f32, f32)>,
    /// How far from the middle anything of it is.
    reach: f32,
    /// For a rim all in sight of the middle (most are): the angle of its first point from the
    /// middle, the way round it goes (+1 or -1), and how far round each point is from the first,
    /// so that the piece of rim behind a point is found by halving. None where it doubles back.
    sweep: Option<(f32, f32, Vec<f32>)>,
}

impl Fan {
    fn new(c: P, mid: f32, rim: Vec<P>, ys: Vec<f32>, per: usize, corners: Vec<(f32, f32)>) -> Fan {
        let reach = rim.iter().map(|q| dist(*q, c)).fold(0.0, f32::max) + corners.iter().fold(0.0f32, |a, b| a.max(b.0));
        let ang: Vec<f32> = rim.iter().map(|q| (q[1] - c[1]).atan2(q[0] - c[0])).collect();
        let n = rim.len();
        let turn: Vec<f32> = (0..n).map(|i| (ang[(i + 1) % n] - ang[i] + PI).rem_euclid(TAU) - PI).collect();
        let total: f32 = turn.iter().sum();
        let sign = total.signum();
        let sweep = ((total.abs() - TAU).abs() < 0.01 && turn.iter().all(|t| t * sign >= -1e-5)).then(|| {
            let mut cum = vec![0.0f32];
            for t in &turn {
                cum.push(cum.last().unwrap() + t * sign);
            }
            (ang[0], sign, cum)
        });
        Fan { c, mid, rim, ys, per, corners, reach, sweep }
    }

    /// The line the junction lays its surface a skin over at a point: inside its rim the
    /// carriageway's, out past a corner's kerb its paving's or verge's. None elsewhere.
    pub(crate) fn top(&self, p: P) -> Option<f32> {
        let (c, rim) = (self.c, &self.rim);
        let dir = sub(p, c);
        if dir[0].hypot(dir[1]) < 1e-3 {
            return Some(self.mid);
        }
        // (the fan's triangles from the middle to each piece of the rim the point is in: where
        // the rim is not all in sight of the middle, as round the sharp corner of a fork, they
        // overlap, and the highest is what shows)
        let mut first: Option<(f32, f32, usize)> = None;
        let mut fan: Option<f32> = None;
        let n = rim.len();
        // (the pieces of rim to look at: for one all in sight of the middle, those either side of
        // where the point's angle falls; else all)
        let near: Vec<usize> = match &self.sweep {
            Some((a0, sign, cum)) => {
                let t = ((dir[1].atan2(dir[0]) - a0) * sign).rem_euclid(TAU);
                let i = cum.partition_point(|c| *c <= t).saturating_sub(1).min(n - 1);
                vec![(i + n - 1) % n, i, (i + 1) % n]
            }
            None => (0..n).collect(),
        };
        for i in near {
            let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
            let ab = sub(b, a);
            let den = cross(dir, ab);
            if den.abs() < 1e-6 {
                continue;
            }
            let t = cross(sub(a, c), ab) / den;
            let u = cross(sub(a, c), dir) / den;
            if t > 1e-4 && (-1e-4..=1.0 + 1e-4).contains(&u) {
                let (ya, yb) = (self.ys[i], self.ys[(i + 1) % rim.len()]);
                let y = ya + (yb - ya) * u.clamp(0.0, 1.0);
                if t >= 1.0 {
                    let h = self.mid + (y - self.mid) / t;
                    fan = Some(fan.map_or(h, |f: f32| f.max(h)));
                }
                if first.is_none_or(|b| t < b.0) {
                    first = Some((t, y, i));
                }
            }
        }
        if fan.is_some() {
            return fan;
        }
        // out past a corner's kerb (not a road's end), under its paving or verge
        let (t, y, i) = first?;
        if i % self.per == 0 {
            return None;
        }
        let (w, up) = self.corners[i / self.per];
        ((1.0 - t) * dir[0].hypot(dir[1]) < w).then_some(y + up)
    }
}

/// The small bridges: wherever a road that is not on a deck crosses a beck, the stretch of it
/// under which the channel (its bed and banks, `Ground::beck_at`) lies more than half a metre
/// under the road, on its centre line or at the back of either pavement; the crossings of one
/// road that overlap are one bridge.
fn beck_spans(net: &Net, g: &Ground) -> Vec<BeckSpan> {
    const GAP: f32 = 0.5;
    const MAX: f32 = 30.0;
    let mut out: Vec<BeckSpan> = vec![];
    for (e, ed) in net.edges.iter().enumerate() {
        let e = e as u32;
        let c = ed.class;
        // how far the road stands over the channel's ground at `s`, the deepest across it
        let gap = |s: f32| {
            let (p, d) = ed.at(s);
            let y = g.profile(net, e, s);
            [-c.corridor(), 0.0, c.corridor()]
                .iter()
                .map(|o| {
                    let q = add(p, mul(left(d), *o));
                    let (cut, _, floor, _) = g.beck_at(net, q[0], q[1]);
                    if cut <= 0.0 {
                        return 0.0;
                    }
                    let ground = (base(q[0], q[1]) - cut).max(floor.unwrap_or(f32::MIN));
                    y - ground
                })
                .fold(0.0f32, f32::max)
        };
        for w in &net.layout.water {
            for (s, at, _) in crossing(ed, &w.pts) {
                if g.on_span(e, s) || s < 1.0 || s > ed.len - 1.0 {
                    continue;
                }
                let (mut s0, mut s1) = (s, s);
                while s - s0 < MAX && s0 > 0.5 && gap(s0 - 0.5) > GAP {
                    s0 -= 0.5;
                }
                while s1 - s < MAX && s1 < ed.len - 0.5 && gap(s1 + 0.5) > GAP {
                    s1 += 0.5;
                }
                // a little onto the bank at either end, for the abutments to stand on
                let (s0, s1) = ((s0 - 1.0).max(0.0), (s1 + 1.0).min(ed.len));
                if s1 - s0 < 3.0 {
                    continue;
                }
                if let Some(b) = out.iter_mut().find(|b| b.e == e && b.s0 <= s1 && s0 <= b.s1) {
                    (b.s0, b.s1) = (b.s0.min(s0), b.s1.max(s1));
                } else {
                    out.push(BeckSpan { e, s0, s1, at, bb: [0.0; 4] });
                }
            }
        }
    }
    for b in &mut out {
        let ed = &net.edges[b.e as usize];
        let r = beck_span_half(ed.class) + 1.0;
        let (mut bb0, mut bb1, mut bb2, mut bb3) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for k in 0..=16 {
            let p = ed.at(b.s0 + (b.s1 - b.s0) * k as f32 / 16.0).0;
            (bb0, bb1, bb2, bb3) = (bb0.min(p[0] - r), bb1.min(p[1] - r), bb2.max(p[0] + r), bb3.max(p[1] + r));
        }
        b.bb = [bb0, bb1, bb2, bb3];
    }
    out
}

/// Where a road is pinned to the heights of its junctions (metres from `a`): where its own strip
/// begins at a roundabout or a turning head (`ta`, `len - tb`), which are level; at the middle of
/// any other junction; and where those overlap (the road is all junction), at its two ends.
fn ends(net: &Net, e: &Edge) -> (f32, f32) {
    // (a roundabout: to its ring, where the road is cut back to; a turning head, which the
    // road is not cut back from: to where the road's own strips stop, `head_cut`. Taken level
    // only to the head's middle, a street that climbed into its head met it a step up, as
    // much as 0.14 m across the whole road: Howe Drive, Linnet Close, Danby Close)
    let level = |n: u32, t: f32| {
        let nd = &net.nodes[n as usize];
        if nd.kind == NodeKind::Head { head_cut(nd.r, e.class).min(e.len * 0.45) } else if nd.r > 0.0 { t.max(0.0) } else { 0.0 }
    };
    let (ta, tb) = (level(e.a, e.ta), e.len - level(e.b, e.tb));
    if tb - ta < 0.05 { (0.0, e.len) } else { (ta, tb) }
}

/// The height `v` (one for each point of the road) gives `s` metres along it.
fn along_y(e: &Edge, v: &[f32], s: f32) -> f32 {
    let n = v.len();
    let k = e.cum.partition_point(|c| *c <= s).saturating_sub(1).min(n - 2);
    let l = (e.cum[k + 1] - e.cum[k]).max(1e-6);
    v[k] + (v[k + 1] - v[k]) * ((s - e.cum[k]) / l).clamp(0.0, 1.0)
}

/// Where one edge's centre line crosses a polyline: (metres along the edge, the point, the
/// polyline's direction there).
pub(crate) fn crossing(e: &Edge, pts: &[P]) -> Vec<(f32, P, P)> {
    let mut out = vec![];
    for k in 0..e.pts.len() - 1 {
        for w in pts.windows(2) {
            if let Some((t, _)) = seg_x(e.pts[k], e.pts[k + 1], w[0], w[1]) {
                out.push((e.cum[k] + (e.cum[k + 1] - e.cum[k]) * t, lerp(e.pts[k], e.pts[k + 1], t), unit(sub(w[1], w[0]))));
            }
        }
    }
    out
}

/// The bridges of the network: at each `bridge` point of `network.txt` the more important road
/// goes over the other; and a dual carriageway or an A-road goes over the railway wherever they
/// cross (the lesser roads cross it on the level).
fn find_decks(net: &Net, ys: &[Vec<f32>]) -> Vec<Deck> {
    let profile = |e: u32, s: f32| {
        let ed = &net.edges[e as usize];
        let v = &ys[e as usize];
        let n = v.len();
        let f = (s / ed.len.max(1e-3)).clamp(0.0, 1.0) * (n - 1) as f32;
        let k = (f as usize).min(n - 2);
        v[k] + (v[k + 1] - v[k]) * (f - k as f32)
    };
    let mut decks: Vec<Deck> = vec![];
    // the viaducts: the stretch of the road that runs between the two ends
    for &(a, b) in &net.layout.viaducts {
        let ha = net.nearest(a[0], a[1], 12.0).unwrap_or_else(|| panic!("network.txt: no road at the viaduct's end {:.0},{:.0}", a[0], a[1]));
        let hb = net.nearest_where(b[0], b[1], 12.0, |k, _| k == ha.edge).unwrap_or_else(|| panic!("network.txt: the viaduct's ends {:.0},{:.0} and {:.0},{:.0} are not on one stretch of road (no junction may be between them)", a[0], a[1], b[0], b[1]));
        let ed = &net.edges[ha.edge as usize];
        let (s0, s1) = (ha.s.min(hb.s), ha.s.max(hb.s));
        let s = (s0 + s1) * 0.5;
        let (at, dir) = ed.at(s);
        let mut low = f32::MAX;
        let mut t = s0;
        while t <= s1 {
            let p = ed.at(t).0;
            low = low.min(base(p[0], p[1]));
            t += 4.0;
        }
        decks.push(Deck { e: ha.edge, s, half: (s1 - s0) * 0.5, at, under_dir: left(dir), under_y: low, clear: (s1 - s0) * 0.5, viaduct: true });
    }
    for bp in &net.layout.bridges {
        let mut near: Vec<u32> = vec![];
        net.segs_near(bp[0], bp[1], 30.0, |e, k| {
            let ed = &net.edges[e as usize];
            if !near.contains(&e) && seg_dist(*bp, ed.pts[k as usize], ed.pts[k as usize + 1]).0 < 30.0 {
                near.push(e);
            }
        });
        near.sort_by_key(|e| (net.edges[*e as usize].class.rank(), *e));
        let Some(&over) = near.first() else { continue };
        let oe = &net.edges[over as usize];
        for &under in &near[1..] {
            let ue = &net.edges[under as usize];
            for (s, at, dir) in crossing(oe, &ue.pts) {
                if dist(at, *bp) > 40.0 || decks.iter().any(|d| d.e == over && (d.s - s).abs() < 60.0) {
                    continue;
                }
                let us = net.nearest_where(at[0], at[1], 5.0, |k, _| k == under).map_or(0.0, |h| h.s);
                let (_, od) = oe.at(s);
                let clear = ue.class.corridor() + 2.5;
                let half = clear / angle_between(dir, od).sin().abs().max(0.55);
                decks.push(Deck { e: over, s, half, at, under_dir: dir, under_y: profile(under, us), clear, viaduct: false });
            }
        }
    }
    for r in &net.layout.rail {
        for (i, e) in net.edges.iter().enumerate() {
            if !matches!(e.class, Class::Dual | Class::A) {
                continue;
            }
            for (s, at, dir) in crossing(e, &r.pts) {
                if decks.iter().any(|d| d.e == i as u32 && (d.s - s).abs() < 60.0) {
                    continue;
                }
                let (_, od) = e.at(s);
                let half = RAIL_CLEAR / angle_between(dir, od).sin().abs().max(0.55);
                decks.push(Deck { e: i as u32, s, half, at, under_dir: dir, under_y: base(at[0], at[1]), clear: RAIL_CLEAR, viaduct: false });
            }
        }
    }
    decks
}

/// Keeps a circle on a bridge's deck between its parapets: pushes it back inside and gives the
/// normal of the parapet it touched (for vehicles on the upper level, `footing::Level::Upper`).
pub fn deck_keep(x: &mut f32, z: &mut f32, r: f32) -> Option<(f32, f32)> {
    let (g, n) = (ground(), net());
    for d in &g.decks {
        if dist(d.at, [*x, *z]) > d.half + 40.0 {
            continue;
        }
        let c = n.edges[d.e as usize].class;
        let w = c.half() + c.verge();
        let Some(h) = d.carries(n, [*x, *z], w + 4.0) else { continue };
        let lim = w - 0.35 - r;
        if h.off.abs() > lim {
            let (_, dir) = n.edges[d.e as usize].at(h.s);
            let l = mul(left(dir), h.off.signum());
            let push = h.off.abs() - lim;
            *x -= l[0] * push;
            *z -= l[1] * push;
            return Some((-l[0], -l[1]));
        }
    }
    None
}

/// The deck of a viaduct under a point, if it is on one (see `Ground::viaduct_y`).
pub(crate) fn viaduct_y(x: f32, z: f32) -> Option<f32> {
    let g = ground();
    if g.vbox.is_empty() {
        return None;
    }
    g.viaduct_y(net(), x, z)
}

/// The deck under a point, if it is on a bridge: its height (see `Ground::deck_y`).
pub(crate) fn deck_y(x: f32, z: f32) -> Option<f32> {
    let g = ground();
    if g.decks.is_empty() {
        return None;
    }
    g.deck_y(net(), x, z)
}

pub fn ground() -> &'static Ground {
    static G: OnceLock<Ground> = OnceLock::new();
    G.get_or_init(|| Ground::new(net()))
}

thread_local! {
    static TILES: RefCell<HashMap<(i32, i32), Box<[f32]>>> = RefCell::new(HashMap::new());
    static LATTICE: RefCell<HashMap<(i32, i32), Box<[f32]>>> = RefCell::new(HashMap::new());
    /// The ground graded at points of the lattice before it is let down (`Ground::sink`).
    static GRADED: RefCell<HashMap<(i32, i32), f32>> = RefCell::new(HashMap::new());
    /// What the roads lay over each square of the lattice, every half metre (`Ground::road_at`,
    /// `Ground::sink`), by the square's corner.
    static ROADS: RefCell<HashMap<(i32, i32), Box<[f32; RS * RS]>>> = RefCell::new(HashMap::new());
}

/// How far over a road's line (its profile, a junction's fan, a pavement's top less the skin)
/// the ground may stand before `Ground::sink` lets it down: well inside the skin the roads are
/// laid on over their line (`town::graph::SKIN`, 4 cm), and enough that along a road on its own,
/// graded to it and within a millimetre or two of its line, the ground is left as it was.
const UNDER_SKIN: f32 = 0.005;
/// The most `Ground::sink` lets the ground down.
pub(crate) const SINK_MAX: f32 = 0.6;
/// How finely `Ground::sink` looks over a square of the lattice: `SUB` to a side, so `RS` points.
const SUB: usize = 8;
const RS: usize = SUB + 1;

/// Lattice points to a block of `LATTICE` a side (a tile's worth: the block of tile (ci, cj)
/// holds its points but those on its east and south edges, which are the next blocks').
const BLOCK: i32 = (CELL / STEP) as i32;
/// How many blocks `LATTICE` keeps (each 1.6 KB): the far map's square, 48 cells a side, and a
/// little more. Past it, those furthest from the block asked for go.
const LATTICE_MAX: usize = 3000;
const LATTICE_KEEP: i32 = 26;

/// The exact height (`Ground::exact`) at the lattice point (`gx`, `gz`) (at `gx * STEP`,
/// `gz * STEP`), worked out once and kept: the tiles, their neighbours' plots built over the
/// edge (`gen_tile`) and the far map all ask for the same points of tiles that are not loaded,
/// or not yet, many times over. The lattice's coordinates are whole metres, so a point is the
/// same `f32`s whichever tile or far square asks for it, and the height kept is the height that
/// would have been worked out.
fn lattice(gx: i32, gz: i32) -> f32 {
    let key = (gx.div_euclid(BLOCK), gz.div_euclid(BLOCK));
    let k = (gz.rem_euclid(BLOCK) * BLOCK + gx.rem_euclid(BLOCK)) as usize;
    if let Some(y) = LATTICE.with(|l| l.borrow().get(&key).map(|b| b[k])).filter(|y| !y.is_nan()) {
        return y;
    }
    let y = ground().exact(net(), gx as f32 * STEP, gz as f32 * STEP);
    LATTICE.with(|l| {
        let mut l = l.borrow_mut();
        if !l.contains_key(&key) && l.len() >= LATTICE_MAX {
            l.retain(|b, _| (b.0 - key.0).abs().max((b.1 - key.1).abs()) <= LATTICE_KEEP);
        }
        l.entry(key).or_insert_with(|| vec![f32::NAN; (BLOCK * BLOCK) as usize].into_boxed_slice())[k] = y;
    });
    y
}

/// The lattice point at the corner (`i`, `j`) of the tile (`ci`, `cj`).
fn corner(ci: i32, cj: i32, i: usize, j: usize) -> f32 {
    let (x0, z0) = (crate::grid::road_x(ci), crate::grid::road_z(cj));
    lattice((x0 / STEP) as i32 + i as i32, (z0 / STEP) as i32 + j as i32)
}

fn tile(ci: i32, cj: i32) -> Box<[f32]> {
    let mut v = Vec::with_capacity(N * N);
    for j in 0..N {
        for i in 0..N {
            v.push(corner(ci, cj, i, j));
        }
    }
    v.into_boxed_slice()
}

/// Works out and keeps the heights of a tile (`World::ensure` does this for every loaded cell).
pub fn cache(ci: i32, cj: i32) {
    TILES.with(|t| {
        let mut t = t.borrow_mut();
        if !t.contains_key(&(ci, cj)) {
            let v = tile(ci, cj);
            t.insert((ci, cj), v);
        }
    });
}

pub fn uncache(ci: i32, cj: i32) {
    TILES.with(|t| {
        t.borrow_mut().remove(&(ci, cj));
    });
}

/// Height of the ground at a point: the land, the becks' channels, the beach, and the roads'
/// graded strips; on a viaduct or a small bridge over a beck, its deck.
pub(crate) fn height(x: f32, z: f32) -> f32 {
    if let Some(y) = viaduct_y(x, z) {
        return y;
    }
    if let Some(y) = span_y(x, z) {
        return y;
    }
    land(x, z)
}

/// The deck of a small bridge over a beck under a point, if it is on one (see `Ground::span_y`).
pub(crate) fn span_y(x: f32, z: f32) -> Option<f32> {
    let g = ground();
    if g.spans.is_empty() {
        return None;
    }
    g.span_y(net(), x, z)
}

/// The same without the viaducts' decks: the land itself (what the terrain is drawn from).
pub fn land(x: f32, z: f32) -> f32 {
    let (ci, cj) = crate::grid::cell_of(x, z);
    let (x0, z0) = (crate::grid::road_x(ci), crate::grid::road_z(cj));
    let (fx, fz) = (((x - x0) / STEP).clamp(0.0, N as f32 - 1.0), ((z - z0) / STEP).clamp(0.0, N as f32 - 1.0));
    let (i, j) = ((fx as usize).min(N - 2), (fz as usize).min(N - 2));
    let (a, b) = (fx - i as f32, fz - j as f32);
    let cached = TILES.with(|t| t.borrow().get(&(ci, cj)).map(|v| [v[j * N + i], v[j * N + i + 1], v[(j + 1) * N + i], v[(j + 1) * N + i + 1]]));
    let (g, n) = (ground(), net());
    let mut c = cached.unwrap_or_else(|| [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].map(|(i, j)| corner(ci, cj, i, j)));
    // a square across the edge of the harbour: the quay goes on level to the edge, and the
    // floor of the basin starts under its wall (`town::graph::quay_square`, drawn in small
    // squares across the quay's levels at the corners as here)
    if c.iter().any(|h| *h == BASIN_Y) && !c.iter().all(|h| *h == BASIN_Y) {
        // in eighths, each the basin's floor or the quay as its middle lies
        const M: f32 = QUAY_CUTS as f32;
        let (sa, sb) = (((a * M) as usize).min(QUAY_CUTS - 1) as f32, ((b * M) as usize).min(QUAY_CUTS - 1) as f32);
        let (xa, za) = (x0 + i as f32 * STEP, z0 + j as f32 * STEP);
        let mid = [xa + (sa + 0.5) / M * STEP, za + (sb + 0.5) / M * STEP];
        if n.layout.area_at(mid).is_some_and(|a| n.layout.areas[a].kind == "basin") {
            return BASIN_Y;
        }
        for (k, (i, j)) in [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].into_iter().enumerate() {
            if c[k] == BASIN_Y {
                c[k] = g.exact_dry(n, x0 + i as f32 * STEP, z0 + j as f32 * STEP);
            }
        }
        let bi = |a: f32, b: f32| (c[0] + (c[1] - c[0]) * a) * (1.0 - b) + (c[2] + (c[3] - c[2]) * a) * b;
        let (a0, a1, b0, b1) = (sa / M, (sa + 1.0) / M, sb / M, (sb + 1.0) / M);
        return lattice_y([bi(a0, b0), bi(a1, b0), bi(a0, b1), bi(a1, b1)], (a - a0) * M, (b - b0) * M);
    }
    // a square cut by a bridge's abutment line: the ground steps there (`exact_as`), and does
    // not slope out from the embankment in front of the abutment; each side is drawn as flat
    // triangles fanned from the first corner of its piece (`town::graph::abutment_square`)
    if !g.decks.is_empty() {
        let (xa, za) = (x0 + i as f32 * STEP, z0 + j as f32 * STEP);
        let corners = [[xa, za + STEP], [xa + STEP, za + STEP], [xa + STEP, za], [xa, za]];
        if let Some(line) = g.abutment_line(&corners) {
            let side = if dot(sub([x, z], line.0), line.1) >= 0.0 { 1.0 } else { -1.0 };
            let poly = abutment_piece(corners, line, side);
            if poly.len() >= 3 {
                let c = poly.iter().fold([0.0f32; 2], |s, q| add(s, mul(*q, 1.0 / poly.len() as f32)));
                let ys: Vec<f32> = poly.iter().map(|q| g.exact_as(n, q[0], q[1], c)).collect();
                for k in 1..poly.len() - 1 {
                    let (p0, p1, p2) = (poly[0], poly[k], poly[k + 1]);
                    let (u, v, w) = (sub(p1, p0), sub(p2, p0), sub([x, z], p0));
                    let det = u[0] * v[1] - u[1] * v[0];
                    if det.abs() < 1e-9 {
                        continue;
                    }
                    let (s1, s2) = ((w[0] * v[1] - w[1] * v[0]) / det, (u[0] * w[1] - u[1] * w[0]) / det);
                    if s1 >= -1e-4 && s2 >= -1e-4 && s1 + s2 <= 1.0 + 1e-4 {
                        return ys[0] + (ys[k] - ys[0]) * s1 + (ys[k + 1] - ys[0]) * s2;
                    }
                }
            }
            return g.exact_as(n, x, z, [x, z]);
        }
    }
    lattice_y(c, a, b)
}

/// The height across one square of the four-metre lattice, from its corners `c` ((i, j),
/// (i + 1, j), (i, j + 1), (i + 1, j + 1)) at `a`, `b` (each 0..1 along x and z): the two flat
/// triangles the tile draws it as (`town::graph::gen_tile`, `Geo::quad_n`), split along the
/// diagonal from (i, j + 1) to (i + 1, j). The ground everything stands on is the ground that is
/// drawn: it was the smooth (bilinear) surface through the same corners, which bulges above or
/// sags below the triangles by up to a quarter of the square's twist, a metre and more on the
/// moor.
pub fn lattice_y(c: [f32; 4], a: f32, b: f32) -> f32 {
    if a + b <= 1.0 {
        c[0] + (c[1] - c[0]) * a + (c[2] - c[0]) * b
    } else {
        c[3] + (c[2] - c[3]) * (1.0 - a) + (c[1] - c[3]) * (1.0 - b)
    }
}

/// The side of a square of the far map's ground (`town::far::far_ground_graph`), on the lines
/// of the 80 m grid and halfway between them.
pub const FAR_SQUARE: f32 = 40.0;

thread_local! {
    static FAR_BULGE: RefCell<HashMap<(i32, i32), f32>> = RefCell::new(HashMap::new());
}

/// How far a square of the far map's ground, drawn flat (as two triangles, as the tile's own
/// squares are) between the land at its corners, stands above the land anywhere inside it; 0
/// where it lies wholly under it. The land between the four-metre lattice points is flat too,
/// so the lattice points are where it is highest above it.
fn far_bulge(si: i32, sj: i32) -> f32 {
    if let Some(v) = FAR_BULGE.with(|m| m.borrow().get(&(si, sj)).copied()) {
        return v;
    }
    let (xa, za) = (si as f32 * FAR_SQUARE, sj as f32 * FAR_SQUARE);
    let k = (FAR_SQUARE / STEP) as usize;
    // (the lattice's own heights, as the tiles keep them: `exact`, not `land`, which would work
    // out the four corners of a lattice square for each point of a tile not loaded)
    let (gx, gz) = ((xa / STEP) as i32, (za / STEP) as i32);
    let ys: Vec<f32> = (0..(k + 1) * (k + 1)).map(|q| lattice(gx + (q % (k + 1)) as i32, gz + (q / (k + 1)) as i32)).collect();
    let c = [ys[0], ys[k], ys[k * (k + 1)], ys[(k + 1) * (k + 1) - 1]];
    let mut worst = 0.0f32;
    for j in 0..=k {
        for i in 0..=k {
            worst = worst.max(lattice_y(c, i as f32 / k as f32, j as f32 / k as f32) - ys[j * (k + 1) + i]);
        }
    }
    FAR_BULGE.with(|m| m.borrow_mut().insert((si, sj), worst));
    worst
}

/// How much lower than the land less its sink the far map's ground is drawn at a point, so that
/// it never stands up through the ground that is drawn close to (the far map lies under the
/// loaded tiles as well as beyond them, `render::far`). At each corner of its forty-metre
/// squares it is the most any square that meets there stands proud of the land, so a square
/// with all four corners let down that far lies under the land everywhere; between the
/// corners it is eased across, so neighbouring squares still meet.
pub fn far_drop(x: f32, z: f32) -> f32 {
    let (fx, fz) = (x / FAR_SQUARE, z / FAR_SQUARE);
    let (si, sj) = (fx.floor() as i32, fz.floor() as i32);
    let (a, b) = (fx - si as f32, fz - sj as f32);
    let corner = |i: i32, j: i32| far_bulge(i - 1, j - 1).max(far_bulge(i, j - 1)).max(far_bulge(i - 1, j)).max(far_bulge(i, j));
    let (c00, c10, c01, c11) = (corner(si, sj), corner(si + 1, sj), corner(si, sj + 1), corner(si + 1, sj + 1));
    (c00 * (1.0 - a) + c10 * a) * (1.0 - b) + (c01 * (1.0 - a) + c11 * a) * b
}

/// The piece of a square of the ground (corners `corners`, in the order the tile draws them) on
/// one side (`side`, 1 or -1 along its normal) of a bridge's abutment line `(o, nrm)`.
pub fn abutment_piece(corners: [P; 4], (o, nrm): (P, P), side: f32) -> Vec<P> {
    let sd = |q: P| dot(sub(q, o), nrm);
    let mut poly: Vec<P> = vec![];
    for k in 0..4 {
        let (a, b) = (corners[k], corners[(k + 1) % 4]);
        let (da, db) = (sd(a) * side, sd(b) * side);
        if da >= 0.0 {
            poly.push(a);
        }
        if (da >= 0.0) != (db >= 0.0) {
            poly.push(lerp(a, b, da / (da - db)));
        }
    }
    poly
}

/// The height of the far map's ground at a point, drawn `sink` under the land (the plain
/// forty-metre squares of `town::far_ground_graph`; near a beck or a bridge it is drawn on the
/// four-metre lattice, lower than this).
pub fn far_y(x: f32, z: f32, sink: f32) -> f32 {
    let (fx, fz) = (x / FAR_SQUARE, z / FAR_SQUARE);
    let (xa, za) = (fx.floor() * FAR_SQUARE, fz.floor() * FAR_SQUARE);
    let c = [[xa, za], [xa + FAR_SQUARE, za], [xa, za + FAR_SQUARE], [xa + FAR_SQUARE, za + FAR_SQUARE]].map(|q| land(q[0], q[1]) - far_drop(q[0], q[1]));
    lattice_y(c, fx - fx.floor(), fz - fz.floor()) - sink
}

/// The ground at a point as it is on the side of a bridge's abutment line that `like` is on
/// (see `Ground::exact_as`).
pub fn land_as(x: f32, z: f32, like: P) -> f32 {
    ground().exact_as(net(), x, z, like)
}

/// The abutment line that cuts a square of the ground, if one does (`Ground::abutment_line`).
pub fn abutment_line(pts: &[P]) -> Option<(P, P)> {
    let g = ground();
    if g.decks.is_empty() {
        return None;
    }
    g.abutment_line(pts)
}

/// The quay's level at a point by the harbour, as if the basin were not dug there.
pub fn quay_y(x: f32, z: f32) -> f32 {
    ground().exact_dry(net(), x, z)
}

/// Which water a point is over, whether or not the ground there is under it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Body {
    Sea,
    Harbour,
    Beck,
}

/// The level of the water a point belongs to, wet or not: the sea beyond the shore, the
/// harbour's basin, or the cross-section of a beck's channel it is in (see `Ground::beck`).
/// The tiles draw a beck's water from this wherever the ground at a corner of a square is under
/// it, and the ground cuts the shoreline.
pub fn water_level(x: f32, z: f32) -> Option<(f32, Body)> {
    let n = net();
    if x > n.layout.shore(z) {
        return Some((SEA_Y, Body::Sea));
    }
    if n.layout.area_at([x, z]).is_some_and(|a| n.layout.areas[a].kind == "basin") {
        return Some((SEA_Y, Body::Harbour));
    }
    // (no beck's water on a road beside it that is lower than it, nor on the foot of the bank
    // between them, `graded_as`: only where the road goes over the beck)
    let g = ground();
    let l = g.beck(n, x, z).1?;
    let on_road = n.nearest(x, z, 24.0).is_some_and(|h| h.d < n.edges[h.edge as usize].class.corridor() + 2.5 && !g.over_beck(h.edge, h.s) && !g.on_span(h.edge, h.s) && g.profile(n, h.edge, h.s) < l + 0.5);
    (!on_road).then_some((l, Body::Beck))
}

/// How a beck runs at a point of its channel (see `Ground::flow`).
pub fn flow(x: f32, z: f32) -> Option<Flow> {
    ground().flow(net(), x, z)
}

/// Height of the still water at a point, if the point is in it: the sea, the harbour, or a beck
/// where the ground is under its level.
pub fn water_y(x: f32, z: f32) -> Option<f32> {
    match water_level(x, z)? {
        (l, Body::Beck) => (height(x, z) < l).then_some(l),
        (l, _) => Some(l),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Along every beck, one level across each cross-section (to 2 cm) that never rises
    /// downstream, a shoreline where the ground meets that level (to 0.1 m), and every road and
    /// viaduct over it clear of it.
    #[test]
    fn becks_have_one_level_across_and_never_rise_downstream() {
        let (g, n) = (ground(), net());
        for (i, w) in n.layout.water.iter().enumerate() {
            let lv = &g.wlevel[i];
            let wet: Vec<f32> = lv.iter().flatten().copied().collect();
            let full = 1.0 + 0.26 * w.width;
            println!("{}: cut deeper than the channel by up to {:.1} m", w.name, g.wcut[i].iter().fold(0.0f32, |a, c| a.max(c - full)));
            assert!(wet.len() * 2 > lv.len(), "{}: dry for most of its length", w.name);
            assert!(lv.iter().skip_while(|l| l.is_none()).all(|l| l.is_some()), "{}: a dry stretch after the head", w.name);
            for k in 1..wet.len() {
                assert!(wet[k] <= wet[k - 1] + 1e-4, "{}: rises downstream at point {k}: {} -> {}", w.name, wet[k - 1], wet[k]);
            }
            // across the channel, at the middle of every fifth stretch
            let (mut checked, mut shores, mut prev, mut tried) = (0, 0, f32::MAX, 0);
            for k in (0..w.pts.len() - 1).step_by(5) {
                let (Some(a), Some(b)) = (lv[k], lv[k + 1]) else { continue };
                let own = (a + b) * 0.5;
                let mid = lerp(w.pts[k], w.pts[k + 1], 0.5);
                if mid[0] > n.layout.shore(mid[1]) - 30.0 || n.layout.area_at(mid).is_some_and(|a| n.layout.areas[a].kind == "basin") {
                    continue;
                }
                // a confluence is no one cross-section
                if n.layout.water.iter().enumerate().any(|(j, o)| j != i && dist(*o.pts.last().unwrap(), mid) < w.width + o.width + 20.0) {
                    continue;
                }
                tried += 1;
                let (ci, cj) = crate::grid::cell_of(mid[0], mid[1]);
                for dj in -1..=1 {
                    for di in -1..=1 {
                        cache(ci + di, cj + dj);
                    }
                }
                // where another beck's channel is the deeper (a confluence), its level is the one
                let Some((l0, _)) = water_level(mid[0], mid[1]) else { panic!("{}: no level on its own line at {mid:?}", w.name) };
                if (l0 - own).abs() > 0.02 {
                    continue;
                }
                // downstream, never up (sampled on the line itself)
                assert!(l0 <= prev + 1e-3, "{}: the water rises downstream at {mid:?}: {prev} -> {l0}", w.name);
                prev = l0;
                // a road over it here: the ground is the road's
                if water_y(mid[0], mid[1]).is_none() {
                    println!("  {}: dry at {:.0},{:.0}: ground {:.2} over the level", w.name, mid[0], mid[1], height(mid[0], mid[1]) - l0);
                    continue;
                }
                let nrm = left(unit(sub(w.pts[k + 1], w.pts[k])));
                // a small bridge across it here: the deck is the ground over the water
                if (-40..=40).any(|o| {
                    let p = add(mid, mul(nrm, o as f32 * (w.width * 0.5 + BANK_OUT) / 40.0));
                    span_y(p[0], p[1]).is_some()
                }) {
                    println!("  {}: under a bridge at {:.0},{:.0}", w.name, mid[0], mid[1]);
                    continue;
                }
                checked += 1;
                for side in [-1.0f32, 1.0] {
                    let mut o = 0.0;
                    while o < w.width * 0.5 + BANK_OUT {
                        let p = add(mid, mul(nrm, side * o));
                        match water_y(p[0], p[1]) {
                            Some(y) => assert!((y - l0).abs() <= 0.02, "{}: the level across the channel at {mid:?} varies: {l0} in the middle, {y} {o:.1} m out", w.name),
                            None => {
                                // the shore is between the last wet step and this one
                                let (mut a, mut b) = (o - 0.1, o);
                                for _ in 0..12 {
                                    let m = (a + b) * 0.5;
                                    let q = add(mid, mul(nrm, side * m));
                                    if water_y(q[0], q[1]).is_some() {
                                        a = m;
                                    } else {
                                        b = m;
                                    }
                                }
                                let p = add(mid, mul(nrm, side * b));
                                let h = height(p[0], p[1]);
                                assert!((h - l0).abs() <= 0.1, "{}: the shore {o:.1} m out from {mid:?} is {:.2} m off the level ({:?} there; ground in the middle {:.2})", w.name, h - l0, water_level(p[0], p[1]), height(mid[0], mid[1]) - l0);
                                shores += 1;
                                break;
                            }
                        }
                        o += 0.1;
                    }
                }
            }
            println!("{}: {} of {} cross-sections wet, {} shores", w.name, checked, tried, shores);
            assert!(checked * 4 > tried * 3, "{}: only {checked} of {tried} cross-sections had water", w.name);
            assert!(shores == checked * 2, "{}: {shores} shores for {checked} cross-sections", w.name);
        }
        // the roads over the becks, on the level or on a deck, are clear of the water
        for (e, ed) in n.edges.iter().enumerate() {
            for w in &n.layout.water {
                for (s, at, _) in crossing(ed, &w.pts) {
                    let Some(l) = g.beck(n, at[0], at[1]).1 else { continue };
                    let y = g.profile(n, e as u32, s);
                    let soffit = if g.decks.iter().any(|d| d.e == e as u32 && (s - d.s).abs() < d.half) { y - DECK_DEPTH } else { y };
                    println!("{} over {} at {:.0},{:.0}: {:.2} over the water", n.names[ed.name as usize], w.name, at[0], at[1], soffit - l);
                    assert!(soffit > l + 0.5, "{} over {} at {at:?}: {soffit:.2} over water at {l:.2}", n.names[ed.name as usize], w.name);
                    // and the beck runs on under it: a small bridge, with the channel and its
                    // water under the road
                    if !g.on_span(e as u32, s) {
                        let (ci, cj) = crate::grid::cell_of(at[0], at[1]);
                        cache(ci, cj);
                        assert!(g.over_beck(e as u32, s), "{} over {} at {at:?}: no bridge", n.names[ed.name as usize], w.name);
                        assert!(land(at[0], at[1]) < l, "{} over {} at {at:?}: the channel under the bridge is dry ({:.2} over the water)", n.names[ed.name as usize], w.name, land(at[0], at[1]) - l);
                    }
                }
            }
        }
        // Skel Beck comes out from under the Coast Road into the harbour: water all the way
        let skel = n.layout.water.iter().find(|w| w.name == "Skel Beck").unwrap();
        let basin = |p: P| n.layout.area_at(p).is_some_and(|a| n.layout.areas[a].kind == "basin");
        let k = skel.pts.iter().position(|p| basin(*p)).expect("Skel Beck does not end in the harbour");
        let (a, b) = (skel.pts[k.saturating_sub(8)], skel.pts[k]);
        for t in 0..=40 {
            let p = lerp(a, b, t as f32 / 40.0);
            let (ci, cj) = crate::grid::cell_of(p[0], p[1]);
            cache(ci, cj);
            let (l, _) = water_level(p[0], p[1]).unwrap_or_else(|| panic!("Skel Beck: no water at {p:?} on its way into the harbour"));
            assert!(land(p[0], p[1]) < l, "Skel Beck: dry at {p:?} on its way into the harbour ({:.2} over the water)", land(p[0], p[1]) - l);
        }
    }

    /// Not a check: how long the tiles take to build driving `drive.mjs`'s `south` route (Garth
    /// Road, the bypass and South Road) at 120 km/h and 60 frames a second, one tile a frame as
    /// `App::frame` builds them. Run it alone, on a quiet machine:
    /// `cargo test -p chore_map --release tile_building_time -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn tile_building_time() {
        use std::time::Instant;
        let pts: [P; 17] = [
            [-120.0, -559.0], [-102.0, -420.0], [-86.0, -280.0], [-80.0, -150.0], [-80.0, 60.0], [-92.0, 190.0], [-150.0, 300.0],
            [-190.0, 420.0], [-210.0, 560.0], [-218.0, 668.0], [-60.0, 668.0], [30.0, 640.0], [-10.0, 820.0], [-70.0, 1050.0],
            [-110.0, 1350.0], [-100.0, 1700.0], [-60.0, 2100.0],
        ];
        let (_, _) = (ground(), net());
        let mut w = crate::world::World::new(crate::town::gen_cell);
        let t = Instant::now();
        w.ensure(pts[0][0], pts[0][1], 10_000);
        let first = t.elapsed().as_secs_f64() * 1e3;
        let first_n = w.cells.len();
        let step = 120.0 / 3.6 / 60.0;
        let mut ms: Vec<f64> = vec![];
        for k in 0..pts.len() - 1 {
            let (a, b) = (pts[k], pts[k + 1]);
            let len = dist(a, b);
            let dir = unit(sub(b, a));
            let mut d = 0.0;
            while d < len {
                d += step;
                let p = lerp(a, b, d.min(len) / len);
                let before = w.cells.len() + w.dropped.len();
                let t = Instant::now();
                w.ensure_toward(p[0], p[1], (dir[0], dir[1]), 1);
                let e = t.elapsed().as_secs_f64() * 1e3;
                if w.cells.len() + w.dropped.len() != before {
                    ms.push(e);
                }
                w.new_geo.clear();
                w.fresh.clear();
                w.dropped.clear();
            }
        }
        ms.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let sum: f64 = ms.iter().sum();
        let pc = |q: f64| ms[((ms.len() - 1) as f64 * q) as usize];
        println!(
            "first square: {first_n} tiles in {first:.0} ms; then {} tile frames: total {sum:.0} ms, mean {:.1}, p50 {:.1}, p90 {:.1}, p99 {:.1}, worst {:.1} ms; over 16 ms {}, over 25 ms {}",
            ms.len(),
            sum / ms.len() as f64,
            pc(0.5),
            pc(0.9),
            pc(0.99),
            ms[ms.len() - 1],
            ms.iter().filter(|m| **m > 16.0).count(),
            ms.iter().filter(|m| **m > 25.0).count()
        );
    }
}
