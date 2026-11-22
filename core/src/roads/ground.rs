//! The lie of the land when the town is built on the road graph: the plan's heights (and the
//! procedural hills beyond them) with the becks cut into them, the coast where `network.txt`
//! draws it, and the ground graded level across every road, so that a carriageway has no
//! camber or side slope and the land beside it meets it.
//!
//! Heights are defined on a 4 m lattice and interpolated between, so that every caller (the
//! tile meshes, the simulation, the far map) sees exactly the same surface; the lattice values
//! of loaded tiles are kept (`cache`), others are worked out when asked for.
use super::*;
use crate::world::{CELL, SHORE};
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Spacing of the height lattice.
pub const STEP: f32 = 4.0;
const N: usize = (CELL / STEP) as usize + 1;
/// Beyond a road's corridor the ground is still level this far (so that the lattice points
/// either side of a kerb are), then meets the land over `SHOULDER`.
const FLAT: f32 = 4.6;
const SHOULDER: f32 = 7.0;
/// Depth of the harbour basin below the quay.
pub const BASIN_Y: f32 = -2.4;

pub struct Ground {
    /// Height of each edge's centre line at each of its points.
    pub ys: Vec<Vec<f32>>,
    /// Height of each junction.
    pub node_y: Vec<f32>,
    wgrid: HashMap<(i32, i32), Vec<(u16, u32)>>,
}

fn smooth01(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The land before water or roads: the plan's surface, moved east or west with the coast.
pub fn base(x: f32, z: f32) -> f32 {
    let lay = &net().layout;
    crate::world::terrain_base(x - (lay.shore(z) - SHORE), z)
}

const WCELL: f32 = 48.0;

impl Ground {
    fn new(net: &Net) -> Ground {
        let mut wgrid: HashMap<(i32, i32), Vec<(u16, u32)>> = HashMap::new();
        for (i, w) in net.layout.water.iter().enumerate() {
            let r = w.width * 0.5 + 9.0;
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
        // each road's long profile: the land along it, smoothed (more for faster roads), and
        // pinned to one height where roads meet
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
        for (i, e) in net.edges.iter().enumerate() {
            let n = ys[i].len();
            let (da, db) = (node_y[e.a as usize] - ys[i][0], node_y[e.b as usize] - ys[i][n - 1]);
            let reach = (e.len * 0.5).min(48.0).max(4.0);
            for k in 0..n {
                let (sa, sb) = (e.cum[k], e.len - e.cum[k]);
                ys[i][k] += da * (1.0 - smooth01(sa / reach)) + db * (1.0 - smooth01(sb / reach));
            }
        }
        Ground { ys, node_y, wgrid }
    }

    /// Height of an edge's centre line `s` metres along it.
    pub fn profile(&self, net: &Net, e: u32, s: f32) -> f32 {
        let ed = &net.edges[e as usize];
        let ys = &self.ys[e as usize];
        let n = ys.len();
        let f = (s / ed.len.max(1e-3)).clamp(0.0, 1.0) * (n - 1) as f32;
        let k = (f as usize).min(n - 2);
        ys[k] + (ys[k + 1] - ys[k]) * (f - k as f32)
    }

    /// How far the becks have cut down at a point, and whether it is under water.
    pub fn water(&self, net: &Net, x: f32, z: f32) -> f32 {
        let mut depth = 0.0f32;
        if let Some(v) = self.wgrid.get(&((x / WCELL).floor() as i32, (z / WCELL).floor() as i32)) {
            for &(i, k) in v {
                let w = &net.layout.water[i as usize];
                let (d, _) = seg_dist([x, z], w.pts[k as usize], w.pts[k as usize + 1]);
                let bed = w.width * 0.5;
                let full = 1.0 + 0.26 * w.width;
                depth = depth.max(full * (1.0 - smooth01((d - bed * 0.6) / (bed * 0.4 + 5.0))));
            }
        }
        depth
    }

    /// The exact surface at a point (the lattice is sampled from this).
    fn exact(&self, net: &Net, x: f32, z: f32) -> f32 {
        let lay = &net.layout;
        let shore = lay.shore(z);
        if x > shore - 12.0 {
            return -(x - (shore - 12.0)) * 0.04;
        }
        let mut land = base(x, z);
        if let Some(a) = lay.area_at([x, z]) {
            if lay.areas[a].kind == "basin" {
                return BASIN_Y;
            }
        }
        land -= self.water(net, x, z);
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
        for &(e, d, s) in &found[..nf] {
            let c = net.edges[e as usize].class;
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
                    let w3 = w * w * w * 4.0 / (0.5 + (d - n.r).max(0.0)).powi(3);
                    wmax = wmax.max(w);
                    sum += w3 * self.node_y[ni as usize];
                    wsum += w3;
                }
            }
        });
        if wsum <= 0.0 {
            return land;
        }
        land + (sum / wsum - land) * wmax
    }
}

pub fn ground() -> &'static Ground {
    static G: OnceLock<Ground> = OnceLock::new();
    G.get_or_init(|| Ground::new(net()))
}

thread_local! {
    static TILES: RefCell<HashMap<(i32, i32), Box<[f32]>>> = RefCell::new(HashMap::new());
}

fn tile(ci: i32, cj: i32) -> Box<[f32]> {
    let (g, n) = (ground(), net());
    let (x0, z0) = (crate::world::road_x(ci), crate::world::road_z(cj));
    let mut v = Vec::with_capacity(N * N);
    for j in 0..N {
        for i in 0..N {
            v.push(g.exact(n, x0 + i as f32 * STEP, z0 + j as f32 * STEP));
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
/// graded strips.
pub fn height(x: f32, z: f32) -> f32 {
    let (ci, cj) = crate::world::cell_of(x, z);
    let (x0, z0) = (crate::world::road_x(ci), crate::world::road_z(cj));
    let (fx, fz) = (((x - x0) / STEP).clamp(0.0, N as f32 - 1.0), ((z - z0) / STEP).clamp(0.0, N as f32 - 1.0));
    let (i, j) = ((fx as usize).min(N - 2), (fz as usize).min(N - 2));
    let (a, b) = (fx - i as f32, fz - j as f32);
    let cached = TILES.with(|t| {
        t.borrow().get(&(ci, cj)).map(|v| {
            let at = |i: usize, j: usize| v[j * N + i];
            let top = at(i, j) + (at(i + 1, j) - at(i, j)) * a;
            let bot = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * a;
            top + (bot - top) * b
        })
    });
    if let Some(h) = cached {
        return h;
    }
    let (g, n) = (ground(), net());
    let at = |i: usize, j: usize| g.exact(n, x0 + i as f32 * STEP, z0 + j as f32 * STEP);
    let top = at(i, j) + (at(i + 1, j) - at(i, j)) * a;
    let bot = at(i, j + 1) + (at(i + 1, j + 1) - at(i, j + 1)) * a;
    top + (bot - top) * b
}

/// Height of the still water at a point, if there is any: a beck (a little below its banks),
/// the harbour, or the sea.
pub fn water_y(x: f32, z: f32) -> Option<f32> {
    let (g, n) = (ground(), net());
    if x > n.layout.shore(z) {
        return Some(-0.5);
    }
    if let Some(a) = n.layout.area_at([x, z]) {
        if n.layout.areas[a].kind == "basin" {
            return Some(-0.5);
        }
    }
    let d = g.water(n, x, z);
    (d > 0.9).then(|| base(x, z) - d + 0.45)
}
