//! One 80 m tile of the town, built on the road graph (`crate::roads`). Tiles are only buckets
//! for streaming: nothing in them follows their edges.
//! A tile holds the ground inside it (textured by what the land is), the stretches of road,
//! junctions and railway whose middle falls in it, the buildings of the plots and named places
//! whose middle does, the open spaces' furniture, and the fields, hedges and woods of the
//! country. The houses, shops, sheds and landmarks are the same builders the lattice town uses,
//! handed a frame at the plot's own angle.
use super::*;
use crate::plan::Landmark;
use crate::roads::layout::{Land as Use2, Pattern, PlotKind};
use crate::roads::{self, add, dist, dot, ground, left, lerp, mul, seg_dist, sub, unit, Class, Net, NodeKind, Surface, P};
use crate::roads::hill::Cover;
use std::fmt::Write;
use crate::grid::{CELL, cell_of, road_x, road_z};
use crate::math::{Rng, hash, smooth01};
use super::layers::{self, Layer};

/// Height of a carriageway's skin above the graded ground under it, and of paint above that.
const SKIN: f32 = 0.04;
const PAINT: f32 = 0.075;
const WHITE: u32 = 0xdcdcd4;
const YELLOW: u32 = 0xd8b83a;

fn inside(x0: f32, z0: f32, p: P) -> bool {
    p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL
}

// ---------------------------------------------------------------------------------------------
// The country: fields
// ---------------------------------------------------------------------------------------------

const FIELD: f32 = 110.0;

fn field_seed(i: i32, j: i32) -> P {
    let h = hash(i, j, 411);
    [(i as f32 + 0.15 + 0.7 * (h & 0xff) as f32 / 255.0) * FIELD, (j as f32 + 0.15 + 0.7 * ((h >> 8) & 0xff) as f32 / 255.0) * FIELD]
}

/// The field a point is in (fields are the cells of a jittered lattice of seeds, so no two are
/// the same shape) and how far the point is from its nearest boundary.
pub(crate) fn field_at(p: P) -> ((i32, i32), f32) {
    let (ci, cj) = ((p[0] / FIELD).floor() as i32, (p[1] / FIELD).floor() as i32);
    let mut seeds = [((0, 0), 0.0f32, [0.0f32, 0.0]); 25];
    let mut best = 0;
    for j in cj - 2..=cj + 2 {
        for i in ci - 2..=ci + 2 {
            let k = ((j - cj + 2) * 5 + i - ci + 2) as usize;
            let s = field_seed(i, j);
            seeds[k] = ((i, j), dist(s, p), s);
            if seeds[k].1 < seeds[best].1 {
                best = k;
            }
        }
    }
    // the distance to the nearest boundary: the bisector with whichever neighbour is nearest
    // across it (not always the second-nearest seed's, which put sheep inside the hedges in the
    // corners of a field)
    let b = seeds[best];
    let edge = seeds.iter().enumerate().filter(|(k, _)| *k != best).map(|(_, o)| (o.1 * o.1 - b.1 * b.1) / (2.0 * dist(b.2, o.2)).max(1.0)).fold(f32::MAX, f32::min);
    (b.0, edge)
}

pub(crate) fn field_land(id: (i32, i32)) -> Land {
    let s = field_seed(id.0, id.1);
    // on a hill, above its intake wall: the open hill (bracken, heather, the crag) is moor, its
    // wood a wood, whatever the plan's block says
    match hill_cover(s) {
        Some(Cover::Wood) => return Land::Wood,
        Some(Cover::Field) => return Land::Pasture,
        None => {}
        Some(_) => return Land::Moor,
    }
    let (ci, cj) = cell_of(s[0], s[1]);
    match land_of(ci, cj) {
        Land::Farm | Land::Beck => Land::Pasture,
        l => l,
    }
}

/// The outline of a field, each side tagged with the field beyond it.
fn field_poly(id: (i32, i32)) -> Vec<(P, (i32, i32))> {
    let s = field_seed(id.0, id.1);
    let r = 2.2 * FIELD;
    let mut poly: Vec<(P, (i32, i32))> = vec![([s[0] - r, s[1] - r], id), ([s[0] + r, s[1] - r], id), ([s[0] + r, s[1] + r], id), ([s[0] - r, s[1] + r], id)];
    for j in id.1 - 2..=id.1 + 2 {
        for i in id.0 - 2..=id.0 + 2 {
            if (i, j) == id {
                continue;
            }
            let o = field_seed(i, j);
            // keep the side of the bisector nearer our seed
            let n = unit(sub(o, s));
            let c = dot(n, lerp(s, o, 0.5));
            let m = poly.len();
            let mut out = Vec::with_capacity(m + 2);
            for k in 0..m {
                let ((a, la), (b, _)) = (poly[k], poly[(k + 1) % m]);
                let (da, db) = (dot(n, a) - c, dot(n, b) - c);
                if da <= 0.0 {
                    out.push((a, la));
                }
                if (da <= 0.0) != (db <= 0.0) {
                    let x = lerp(a, b, da / (da - db));
                    // leaving the kept side: the cut runs along this neighbour's bisector
                    out.push((x, if da <= 0.0 { (i, j) } else { la }));
                }
            }
            poly = out;
            if poly.len() < 3 {
                return vec![];
            }
        }
    }
    poly
}

/// What a hill (`roads::hill::Hill::cover`, The Quarry) has growing at a point, if the point is
/// on one.
pub(crate) fn hill_cover(p: P) -> Option<Cover> {
    roads::net().layout.hills.iter().filter(|h| h.polar(p).0 < h.reach).find_map(|h| h.cover(p, ground::base_under_hills(p[0], p[1])))
}

/// Whether a point of a hill is in its wood, where the wood's own field lets it be (not over the
/// intake wall in a pasture).
fn hill_wood(p: P, land: Land) -> bool {
    matches!(land, Land::Wood | Land::Moor) && hill_cover(p) == Some(Cover::Wood)
}

/// How far over a beck's water its bank is mud and shingle (or stone in town).
const BANK_BAND: f32 = 0.9;

/// What the ground is covered with at a point.
fn ground_tex(n: &Net, p: P) -> usize {
    let lay = &n.layout;
    // (the docks are concrete right out to the sea wall)
    let dock = || lay.area_at(p).is_some_and(|a| matches!(lay.areas[a].kind.as_str(), "docks" | "quay"));
    if p[0] > lay.shore(p[1]) - 62.0 && (p[0] > lay.shore(p[1]) - 2.0 || !dock()) {
        return T_SAND;
    }
    match lay.land(p) {
        Use2::Sea => T_SAND,
        Use2::Area(a) => match lay.areas[a as usize].kind.as_str() {
            "basin" => T_SAND,
            "docks" | "quay" | "prison" | "works" | "lot" | "market" | "station" => T_CONCRETE,
            "carpark" => T_TARMAC,
            "pitch" => T_GRASS,
            _ => T_GRASS,
        },
        Use2::District(d) => match lay.districts[d as usize].pattern {
            Pattern::Centre | Pattern::Front => T_PAVE,
            Pattern::Terraces | Pattern::Works => T_CONCRETE,
            _ => T_GRASS,
        },
        Use2::Country => match field_land(field_at(p).0) {
            Land::Meadow => T_FIELD,
            Land::Crop => T_CROP,
            // the open hill and its wood (`hill_cover`): bracken, heather, bare sandstone and
            // peat at the top, the crag's grit and scree
            l @ (Land::Moor | Land::Wood) if hill_cover(p).is_some() => match hill_cover(p) {
                Some(Cover::Heather) => T_MOOR,
                Some(Cover::Bare | Cover::Rock) => T_SCAR,
                _ if l == Land::Wood => T_BRACKEN,
                _ => T_BRACKEN,
            },
            Land::Moor => T_MOOR,
            _ => T_GRASS,
        },
    }
}

/// What covers the ground at a point of a built tile: `ground_tex`, but the banks of a road out
/// in the country are grass whatever grows in the field beside it. That is the verge beyond the
/// ribbon the road draws, and the whole of an embankment where the road has been lifted to a
/// bridge (which used to carry the field's crop rows up its sides).
///
/// Under a road (`under_road`) it is tarmac, whatever the land: the road's own surface is drawn
/// a few centimetres above it, but the WebGPU client grows tufts on every grass triangle, and
/// they came up through the carriageway and the pavements wherever a road crossed grass.
fn ground_cover(n: &Net, gr: &ground::Ground, p: P) -> usize {
    // a beck's banks up to a little over its water: mud and shingle in the country, stone
    // where it runs through a district
    if let Some((l, ground::Body::Beck)) = ground::water_level(p[0], p[1]) {
        // (the ground itself, under a bridge's deck too: the terrain is drawn from it)
        let h = ground::land(p[0], p[1]);
        let bridged = || n.nearest(p[0], p[1], 22.0).is_some_and(|h| gr.over_beck(h.edge, h.s));
        if gr.water(n, p[0], p[1]) > 0.05 && h < l + BANK_BAND && (off_road(n, p, 0.5) || bridged()) {
            // (under the water a stone-faced bank is mud like any other)
            return if h > l - 0.3 && matches!(n.layout.land(p), Use2::District(_)) { T_STONE } else { T_BANK };
        }
    }
    let t = ground_tex(n, p);
    // under paving laid over the land by the builders (a site's square, a farmyard, the
    // station's forecourt, a garage court): paving, not the land's grass or crops
    if matches!(t, T_GRASS | T_FIELD | T_MOOR | T_CROP) && paved(p, 0.0) {
        return T_PAVE;
    }
    // the band of the beach the sea has just left: wet sand
    if t == T_SAND && p[0] > n.layout.shore(p[1]) - 12.0 && ground::height(p[0], p[1]) < ground::SEA_Y + 0.28 {
        return T_WETSAND;
    }
    // (an embankment, wherever the ground stands well over the land: the side of a bridge's
    // approach beside the road under it, whose nearest road is that lower one)
    let raised = || matches!(n.layout.land(p), Use2::Country) && ground::land(p[0], p[1]) - ground::base(p[0], p[1]) > 1.2;
    let t = if matches!(t, T_CROP | T_FIELD | T_MOOR) && raised() {
        T_GRASS
    } else if matches!(t, T_CROP | T_FIELD | T_MOOR) {
        match n.nearest_where(p[0], p[1], 34.0, |_, e| !matches!(e.class, Class::Track | Class::Path | Class::Alley)) {
            Some(h) => {
                let c = n.edges[h.edge as usize].class;
                let beyond = h.d - c.corridor();
                // how far the road stands above the land it crosses here
                let lifted = gr.profile(n, h.edge, h.s) - ground::base(p[0], p[1]);
                let reach = if lifted > 1.2 { 13.0 + lifted * 1.2 } else { 2.6 };
                if beyond < reach { T_GRASS } else { t }
            }
            None => t,
        }
    } else {
        t
    };
    if matches!(t, T_GRASS | T_FIELD) && under_road(n, gr, p) { T_TARMAC } else { t }
}

// ---------------------------------------------------------------------------------------------
// Paving laid over the land
// ---------------------------------------------------------------------------------------------

/// A paved footprint that a builder lays over the land a little above the ground (`Gen::top`):
/// its corners in order round it, and its box.
struct Paved {
    q: Vec<P>,
    bb: (f32, f32, f32, f32),
}

/// Every paved footprint laid over the land: the square of each named place's site that
/// `build_site` paves (the supermarkets, the bus station, the pubs, HMP North Sands ...), each
/// farm's concrete yard (`build_spot`), the station's forecourt, the aprons of the council garage
/// courts. The ground under them is otherwise the land's own cover, grass wherever the site stands
/// over a field or a verge, and the WebGPU client grows tufts on every grass triangle: they came
/// up through the paving (the apron at the foot of HMP North Sands' wall on the Coast Road, whose
/// site runs out over the field beyond the wall).
fn paved_list() -> &'static Vec<Paved> {
    static L: std::sync::OnceLock<Vec<Paved>> = std::sync::OnceLock::new();
    L.get_or_init(|| {
        let n = roads::net();
        let mut v = vec![];
        let mut poly = |f: &F, q: &[(f32, f32)]| {
            let q: Vec<P> = q.iter().map(|k| f.p(k.0, k.1)).map(|(x, z)| [x, z]).collect();
            let bb = q.iter().fold((f32::MAX, f32::MAX, f32::MIN, f32::MIN), |b, p| (b.0.min(p[0]), b.1.min(p[1]), b.2.max(p[0]), b.3.max(p[1])));
            v.push(Paved { q, bb });
        };
        let rect = |x0: f32, z0: f32, x1: f32, z1: f32| [(x0, z0), (x1, z0), (x1, z1), (x0, z1)];
        for pl in &n.layout.places {
            if pl.half > 0.0 && !site_unpaved(&pl.kind) {
                let f = F::facing(pl.x, pl.z, pl.face);
                for q in site_paving(n, pl).0 {
                    poly(&f, &q);
                }
            }
            match pl.kind.as_str() {
                "farm" => {
                    let y = roads::layout::FARM_YARD;
                    poly(&F::facing(pl.x, pl.z, pl.face), &rect(y.0, y.1, y.2, y.3))
                }
                "station" => {
                    if let Some((f, rects)) = station::forecourt(n, pl.x, pl.z) {
                        for (x0, z0, x1, z1) in rects {
                            poly(&f, &rect(x0, z0, x1, z1));
                        }
                    }
                }
                _ => {}
            }
        }
        for p in n.plots.iter().filter(|p| p.kind == PlotKind::Garages) {
            // (as `build_plot` frames it, `garages` lays its apron)
            let (ez, ex) = ((p.nx, p.nz), (p.nz, -p.nx));
            let f = F::free(p.x - ex.0 * p.w * 0.5 + ez.0 * 0.5, p.z - ex.1 * p.w * 0.5 + ez.1 * 0.5, ex.0, ex.1);
            poly(&f, &rect(-0.5, 0.0, 18.5, 8.0));
        }
        v
    })
}

/// Is a point on paving laid over the land (`paved_list`), or within `m` metres of it?
fn paved(p: P, m: f32) -> bool {
    paved_list().iter().any(|a| {
        if p[0] < a.bb.0 - m || p[0] > a.bb.2 + m || p[1] < a.bb.1 - m || p[1] > a.bb.3 + m {
            return false;
        }
        // inside every side, or no further out than `m` (the corners squared off)
        let m4 = a.q.len();
        let turn = (0..m4).map(|k| {
            let (a0, a1) = (a.q[k], a.q[(k + 1) % m4]);
            a0[0] * a1[1] - a1[0] * a0[1]
        }).sum::<f32>();
        let s = turn.signum();
        (0..m4).all(|k| {
            let (a0, a1) = (a.q[k], a.q[(k + 1) % m4]);
            let d = sub(a1, a0);
            let len = d[0].hypot(d[1]).max(1e-6);
            // distance in from this side (positive inside)
            s * (d[0] * (p[1] - a0[1]) - d[1] * (p[0] - a0[0])) / len > -m
        })
    })
}

/// Is a point on hard ground where no sheep should stand: a road or its pavement or verge, paving
/// laid over the land, or anything else but grass, rough pasture or moor? (The harness's
/// `sheep_off`, `Sim::animals_snapshot`.)
pub(crate) fn hard_ground(x: f32, z: f32) -> bool {
    let (n, gr) = (roads::net(), ground::ground());
    let p = [x, z];
    !off_road(n, p, 0.0) || paved(p, 0.0) || !matches!(ground_cover(n, gr, p), T_GRASS | T_FIELD | T_MOOR)
}

/// How far clear of a sheep's hedge or wall, the roads and paving she is put down and walks to,
/// and how near she may come all the same (`graze_ok`).
pub(crate) const GRAZE_CLEAR: f32 = 3.0;
pub(crate) const GRAZE_HARD: f32 = 1.5;

/// May a sheep of `field` (a pasture's, or the moor's when `moor`) stand here? Only on its own
/// grass: in the open country, inside its field and `m` metres clear of the hedge or wall round
/// it, besides the hedge's own reach either side of its line (on the moor, `m` of any wall to
/// land that is not moor), `m` metres clear of every road beyond
/// its verge and of any paving, out of the water, and where the ground is grass or moor. She is
/// put down, and chooses where to walk, three metres clear (`GRAZE_CLEAR`); turning on the way she
/// may come a little nearer, never nearer than `GRAZE_HARD`.
pub(crate) fn graze_ok(p: P, field: (i32, i32), moor: bool, m: f32) -> bool {
    let (n, gr) = (roads::net(), ground::ground());
    let lay = &n.layout;
    if lay.land(p) != Use2::Country || p[0] > lay.shore(p[1]) - 70.0 {
        return false;
    }
    let (id, edge) = field_at(p);
    if moor {
        if field_land(id) != Land::Moor || (edge < m && [[m, 0.0], [-m, 0.0], [0.0, m], [0.0, -m]].iter().any(|d| field_land(field_at(add(p, *d)).0) != Land::Moor)) {
            return false;
        }
    } else if id != field || edge < m + super::hedge::REACH {
        // (clear of the hedge's foot and bulge, `hedge::REACH` either side of its line)
        return false;
    }
    // nor up against the hedge, wall or railings round an open space from outside it (Cob Close's
    // hedge has country on its other side)
    let clear = m + super::hedge::REACH;
    if lay.areas.iter().any(|a| p[0] > a.bb.0 - clear && p[0] < a.bb.2 + clear && p[1] > a.bb.1 - clear && p[1] < a.bb.3 + clear && roads::poly_dist(&a.poly, p) < clear) {
        return false;
    }
    // (and not on a hillside too steep to stand on: The Quarry's face and its upper slopes)
    let steep = (0..4).any(|k| {
        let d = [[2.0, 0.0], [0.0, 2.0], [-2.0, 0.0], [0.0, -2.0]][k];
        (ground::height(p[0] + d[0], p[1] + d[1]) - ground::height(p[0], p[1])).abs() > 0.7
    });
    !steep && off_road(n, p, m) && !paved(p, m) && !super::farm::in_farmstead(p, m) && gr.water(n, p[0], p[1]) <= 0.1 && matches!(ground_cover(n, gr, p), T_GRASS | T_FIELD | T_MOOR | T_BRACKEN)
}

/// A little flock put down round `p` in a pasture (`field`) or on the moor: two to five ewes and,
/// in the lowland fields, a lamb or two; each only where `graze_ok` lets it stand. A moor's
/// flock is of Swaledales; the lowland's are Mules, now and then a muddy one, and one flock in
/// four of Swaledales.
fn flock(g: &mut Gen, p: P, field: (i32, i32), moor: bool, h: u32) {
    let ewes = 2 + (h >> 7) % 4;
    let lambs = if moor { 0 } else { (h >> 10) % 3 };
    let swale = moor || (h >> 12) % 4 == 0;
    for k in 0..ewes + lambs {
        let hk = hash(p[0] as i32 + k as i32 * 7, p[1] as i32 - k as i32 * 3, 416);
        let a = (hk & 0xfff) as f32 / 4096.0 * TAU;
        let r = if k == 0 { 0.0 } else { 1.6 + ((hk >> 12) & 0xff) as f32 / 255.0 * 5.4 };
        let q = add(p, [a.cos() * r, a.sin() * r]);
        if !graze_ok(q, field, moor, GRAZE_CLEAR) {
            continue;
        }
        let lamb = k >= ewes;
        let coat = if lamb { 3 } else if swale { 1 } else if (hk >> 20) % 6 == 0 { 2 } else { 0 };
        let f = ((hk >> 24) & 0xff) as f32 / 255.0;
        let scale = if lamb { 0.6 + 0.1 * f } else { 0.93 + 0.12 * f };
        g.c.sheep.push(SheepSpot { x: q[0], z: q[1], yaw: ((hk >> 4) & 0xff) as f32 / 255.0 * TAU, coat, scale, field, moor });
    }
}

/// Is a point of the open-field scatter (`country`) the middle of a flock: of which field, and
/// on the moor?
fn flock_at(n: &Net, gr: &ground::Ground, p: P, h: u32) -> Option<((i32, i32), bool)> {
    let lay = &n.layout;
    if lay.land(p) != Use2::Country || p[0] > lay.shore(p[1]) - 70.0 || !off_road(n, p, 4.0) || gr.water(n, p[0], p[1]) > 0.1 {
        return None;
    }
    let (id, edge) = field_at(p);
    if edge < 4.0 {
        return None;
    }
    match field_land(id) {
        Land::Pasture if h % 100 < 24 => Some((id, false)),
        Land::Moor if h % 100 >= 84 => Some((id, true)),
        _ => None,
    }
}

/// The middles of the flocks within `r` metres of a point, nearest first (the harness's
/// `goto sheep`: they exist before their tiles are built).
pub(crate) fn flocks_near(x: f32, z: f32, r: f32) -> Vec<P> {
    let (n, gr) = (roads::net(), ground::ground());
    let mut v = vec![];
    let (ci0, cj0) = cell_of(x - r, z - r);
    let (ci1, cj1) = cell_of(x + r, z + r);
    for cj in cj0..=cj1 {
        for ci in ci0..=ci1 {
            let (x0, z0) = (road_x(ci), road_z(cj));
            scatter(x0, z0, 26.0, 415, |p, h| {
                if flock_at(n, gr, p, h).is_some() && dist(p, [x, z]) < r {
                    v.push(p);
                }
            });
        }
    }
    v.sort_by(|a, b| dist(*a, [x, z]).total_cmp(&dist(*b, [x, z])));
    v
}

/// Is a point under the surface a road draws for itself: its carriageway, verges and pavements
/// (a verge is drawn as its own strip of grass, which has tufts of its own), a junction's, a
/// roundabout's ring (not its island) or a turning head's? Not under a bridge's span, where the
/// land goes on beneath the deck. The edge is drawn in a little, so the ground's cut hides under
/// the road's own edge and tufts grow right up to it.
fn under_road(n: &Net, gr: &ground::Ground, p: P) -> bool {
    const IN: f32 = 0.2;
    if let Some(ni) = n.nearest_node(p[0], p[1], 26.0) {
        let nd = &n.nodes[ni as usize];
        let d = (nd.x - p[0]).hypot(nd.z - p[1]);
        match nd.kind {
            NodeKind::Roundabout if d < nd.r + if in_town(n, p) { 2.4 } else { 0.0 } - IN => return d > nd.r - 7.5 + IN,
            NodeKind::Head if d < nd.r + roads::HEAD_PAVE - IN => return true,
            _ => {}
        }
    }
    // within the corridor of some stretch of road, square to it, and never beyond the end of a
    // road: a dead end stops square at its end, and where roads meet only the junction's middle
    // (within the carriageway of a road into it) is, its corners are the arms' own. (Measured
    // across the nearest stretch alone, a road ran on for 22 m past its end as a strip of tarmac
    // ground, out of a cul-de-sac, a lane's end and across a junction's corners.)
    let mut hit = false;
    n.segs_near(p[0], p[1], 22.0, |e, k| {
        if hit {
            return;
        }
        let ed = &n.edges[e as usize];
        let c = ed.class;
        let (k, last) = (k as usize, ed.pts.len() - 2);
        let (d, t) = seg_dist(p, ed.pts[k], ed.pts[k + 1]);
        // (an A-road out of town draws its verges and no pavements: `edge_surface`)
        let drawn = if c == Class::A && !in_town(n, p) { c.half() + c.verge() } else { c.corridor() };
        // (past a road's end with the pavement across it, `end_kerb`, the corners of that too)
        if d >= drawn.hypot(end_pave(c)) - IN {
            return;
        }
        let s = ed.cum[k] + (ed.cum[k + 1] - ed.cum[k]) * t;
        let end = if t <= 0.0 && k == 0 { Some(ed.a) } else if t >= 1.0 && k == last { Some(ed.b) } else { None };
        let ok = match end {
            None => d < drawn - IN,
            // (where one road runs on into the next, round the outside of the bend)
            Some(ni) => match n.nodes[ni as usize].out.len() {
                1 if n.nodes[ni as usize].kind == NodeKind::End && road_end_paved(n, ed, [n.nodes[ni as usize].x, n.nodes[ni as usize].z]) => {
                    let (a, b) = if k == 0 && t <= 0.0 { (ed.pts[1], ed.pts[0]) } else { (ed.pts[k], ed.pts[k + 1]) };
                    let way = unit(sub(b, a));
                    let on = dot(sub(p, b), way);
                    let across = dot(sub(p, b), left(way)).abs();
                    on < end_pave(c) - IN && across < c.corridor() - IN
                }
                0 | 1 => false,
                2 => d < drawn - IN,
                _ => d < c.half(),
            },
        };
        // (under a bridge the road below is the one, wherever the deck's centre line is nearer:
        // not the deck over it, `Ground::under_deck`; nor a road carried over a beck)
        hit = ok && !gr.under_deck(e, s, p) && !gr.over_beck(e, s);
    });
    hit
}

/// One square of the ground whose corners are covered with different things (`kq`, in the order
/// of the corners `v`): halved `depth` times, and then each small square is cut along the line
/// where the cover changes, found by bisection along its sides. Every new corner lies on the
/// square's own surface (the two triangles of `ground::lattice_y`, what `ground::height`
/// answers; normals are interpolated across it), and every piece is cut again along the
/// square's diagonal, so that it lies on one triangle and is flat: nothing opens up between it
/// and its neighbours, and nothing stands proud of the ground that things stand on.
fn mixed_ground(p: &mut Parts, cover: &dyn Fn(P) -> usize, v: [V3; 4], nq: [V3; 4], kq: [usize; 4], depth: u32) {
    // v is (x0, z1), (x1, z1), (x1, z0), (x0, z0): a point at (a, b), each 0..1 from v[3]
    let at = |a: f32, b: f32| -> (V3, V3) {
        let lerp3 = |q: &[V3; 4]| (q[3] * (1.0 - a) + q[2] * a) * (1.0 - b) + (q[0] * (1.0 - a) + q[1] * a) * b;
        let mut q = lerp3(&v);
        q.y = ground::lattice_y([v[3].y, v[2].y, v[0].y, v[1].y], a, b);
        (q, lerp3(&nq).normalize())
    };
    let pos = |a: f32, b: f32| -> P {
        let q = at(a, b).0;
        [q.x, q.z]
    };
    let cells = 1usize << depth;
    let step = 1.0 / cells as f32;
    // the cover at every corner of the small squares (the outer four are known)
    let m = cells + 1;
    let mut k = vec![0usize; m * m];
    for j in 0..m {
        for i in 0..m {
            k[j * m + i] = match (i, j) {
                (0, 0) => kq[3],
                (i, 0) if i == cells => kq[2],
                (0, j) if j == cells => kq[0],
                (i, j) if i == cells && j == cells => kq[1],
                _ => cover(pos(i as f32 * step, j as f32 * step)),
            };
        }
    }
    let emit = |p: &mut Parts, t: usize, poly: &[(f32, f32)]| {
        let (tu, tv) = tile_m(t);
        let g = p.tex(t);
        // each side of the diagonal (a + b = 1) on its own
        for side in [-1.0f32, 1.0] {
            let inside = |q: (f32, f32)| (q.0 + q.1 - 1.0) * side >= 0.0;
            let mut half: Vec<(f32, f32)> = vec![];
            for k in 0..poly.len() {
                let (q0, q1) = (poly[k], poly[(k + 1) % poly.len()]);
                if inside(q0) {
                    half.push(q0);
                }
                if inside(q0) != inside(q1) {
                    let (d0, d1) = (q0.0 + q0.1 - 1.0, q1.0 + q1.1 - 1.0);
                    let s = d0 / (d0 - d1);
                    half.push((q0.0 + (q1.0 - q0.0) * s, q0.1 + (q1.1 - q0.1) * s));
                }
            }
            if half.len() < 3 || half.iter().all(|q| (q.0 + q.1 - 1.0).abs() < 1e-5) {
                continue;
            }
            let pts: Vec<(V3, V3)> = half.iter().map(|q| at(q.0, q.1)).collect();
            for i in 1..pts.len() - 1 {
                let (a, b, c) = (pts[0], pts[i], pts[i + 1]);
                g.quad_n([a.0, b.0, c.0, c.0], [a.0, b.0, c.0, c.0].map(|q| (q.x / tu, q.z / tv)), [a.1, b.1, c.1, c.1]);
            }
        }
    };
    for j in 0..cells {
        for i in 0..cells {
            // corners in the same turn as `v`: (i, j+1), (i+1, j+1), (i+1, j), (i, j)
            let cs = [(i, j + 1), (i + 1, j + 1), (i + 1, j), (i, j)];
            let ab = cs.map(|c| (c.0 as f32 * step, c.1 as f32 * step));
            let ks = cs.map(|c| k[c.1 * m + c.0]);
            if ks.iter().all(|q| *q == ks[0]) {
                emit(p, ks[0], &ab);
                continue;
            }
            let mut kinds: Vec<usize> = ks.to_vec();
            kinds.sort_unstable();
            kinds.dedup();
            let changes = (0..4).filter(|e| ks[*e] != ks[(*e + 1) % 4]).count();
            if kinds.len() != 2 || changes != 2 {
                // three kinds meet here, or two cross: four small squares by their middles
                for (da, db) in [(0.0, 0.0), (0.5, 0.0), (0.0, 0.5), (0.5, 0.5)] {
                    let (a0, b0) = ((i as f32 + da) * step, (j as f32 + db) * step);
                    let h = step * 0.5;
                    emit(p, cover(pos(a0 + h * 0.5, b0 + h * 0.5)), &[(a0, b0 + h), (a0 + h, b0 + h), (a0 + h, b0), (a0, b0)]);
                }
                continue;
            }
            // round the square: each corner, and on each side where the cover changes the point
            // at which it does
            let mut ring: Vec<((f32, f32), Option<usize>)> = vec![];
            for e in 0..4 {
                let (p0, p1, k0, k1) = (ab[e], ab[(e + 1) % 4], ks[e], ks[(e + 1) % 4]);
                ring.push((p0, Some(k0)));
                if k0 != k1 {
                    let (mut lo, mut hi) = (0.0f32, 1.0f32);
                    for _ in 0..6 {
                        let mid = (lo + hi) * 0.5;
                        let q = (p0.0 + (p1.0 - p0.0) * mid, p0.1 + (p1.1 - p0.1) * mid);
                        if cover(pos(q.0, q.1)) == k0 { lo = mid } else { hi = mid }
                    }
                    let t = (lo + hi) * 0.5;
                    ring.push(((p0.0 + (p1.0 - p0.0) * t, p0.1 + (p1.1 - p0.1) * t), None));
                }
            }
            for kind in kinds {
                let poly: Vec<(f32, f32)> = ring.iter().filter(|r| r.1.map_or(true, |q| q == kind)).map(|r| r.0).collect();
                if poly.len() >= 3 {
                    emit(p, kind, &poly);
                }
            }
        }
    }
}

/// A square of the ground cut by a bridge's abutment line (`ground::abutment_line`: a point on
/// it and its normal): the two pieces either side, each with its own side's ground
/// (`ground::land_as`) and cover, so that the ground steps down from the embankment to the way
/// under the deck exactly at the abutment and its wing walls, rather than sloping out in front
/// of them across the four-metre square. `sink`: how far under the true ground (the far map's).
fn abutment_square(p: &mut Parts, cover: &dyn Fn(P) -> usize, v: [V3; 4], line: (P, P), sink: f32) {
    let corners = v.map(|c| [c.x, c.z]);
    for side in [-1.0f32, 1.0] {
        // (`ground::land` answers from the same pieces)
        let poly = ground::abutment_piece(corners, line, side);
        if poly.len() < 3 {
            continue;
        }
        let c = poly.iter().fold([0.0f32; 2], |s, q| add(s, mul(*q, 1.0 / poly.len() as f32)));
        let t = cover(c);
        let (tu, tv) = tile_m(t);
        let pts: Vec<V3> = poly.iter().map(|q| v3(q[0], ground::land_as(q[0], q[1], c) - sink, q[1])).collect();
        let g = p.tex(t);
        for i in 1..pts.len() - 1 {
            let q = [pts[0], pts[i], pts[i + 1], pts[i + 1]];
            g.quad(q, q.map(|q| (q.x / tu, q.z / tv)));
        }
    }
}

/// Points scattered evenly over the tile, the same whichever tile asks: one in each square of
/// a lattice of `sp` metres, with a hash to decide what stands there.
fn scatter(x0: f32, z0: f32, sp: f32, salt: u32, mut f: impl FnMut(P, u32)) {
    let (i0, j0) = ((x0 / sp).floor() as i32, (z0 / sp).floor() as i32);
    let (i1, j1) = (((x0 + CELL) / sp).floor() as i32, ((z0 + CELL) / sp).floor() as i32);
    for j in j0..=j1 {
        for i in i0..=i1 {
            let h = hash(i, j, salt);
            let p = [(i as f32 + 0.1 + 0.8 * (h & 0xff) as f32 / 255.0) * sp, (j as f32 + 0.1 + 0.8 * ((h >> 8) & 0xff) as f32 / 255.0) * sp];
            if inside(x0, z0, p) {
                f(p, h >> 16);
            }
        }
    }
}

/// Is a point clear of every road by `m` metres beyond its pavement?
fn off_road(n: &Net, p: P, m: f32) -> bool {
    n.nearest(p[0], p[1], 26.0).map_or(true, |h| h.d > n.edges[h.edge as usize].class.corridor() + m) && !n.nodes_in(p[0] - 30.0, p[1] - 30.0, p[0] + 30.0, p[1] + 30.0).iter().any(|i| {
        let nd = &n.nodes[*i as usize];
        nd.r > 0.0 && dist([nd.x, nd.z], p) < nd.r + 3.0 + m
    })
}

/// The lengths of a field boundary `len` metres long that a hedge or wall stands along, as runs
/// (start, end): everywhere `keep` allows (asked every 2 m, and where it changes its mind found to
/// a quarter of a metre), so that a boundary cut back for a lane runs right up to the verge, less
/// a gateway 4 m wide where the boundary is long enough to keep 6 m either side of it (`h`
/// chooses where), which is the second thing returned. A length left standing alone between a
/// lane and a gap, shorter than 6 m and joined to neither corner, is no hedge at all and is left
/// out. Each run is drawn in pieces of at most 8 m (`pieces`).
fn boundary_runs(len: f32, h: u32, keep: impl Fn(f32) -> bool) -> (Vec<(f32, f32)>, Option<(f32, f32)>) {
    const STEP: f32 = 2.0;
    const SHORT: f32 = 6.0;
    const GATE: f32 = 4.0;
    let n = (len / STEP).ceil().max(1.0) as usize;
    let s = |i: usize| len * (i as f32 + 0.5) / n as f32;
    let ok: Vec<bool> = (0..n).map(|i| keep(s(i))).collect();
    // where `keep` turns between two samples, a to b (a's answer is `from`)
    let turn = |mut a: f32, mut b: f32, from: bool| {
        for _ in 0..3 {
            let m = (a + b) * 0.5;
            if keep(m) == from { a = m } else { b = m }
        }
        (a + b) * 0.5
    };
    let mut runs: Vec<(f32, f32)> = Vec::new();
    let mut start = None;
    for i in 0..n {
        match (ok[i], start) {
            (true, None) => start = Some(if i == 0 { 0.0 } else { turn(s(i - 1), s(i), false) }),
            (false, Some(a)) => {
                runs.push((a, turn(s(i - 1), s(i), true)));
                start = None;
            }
            _ => {}
        }
    }
    if let Some(a) = start {
        runs.push((a, len));
    }
    let corner = |r: &(f32, f32)| r.0 <= 0.0 || r.1 >= len - 1e-3;
    runs.retain(|r| r.1 - r.0 >= SHORT || corner(r));
    // the gate, in the longest length, clear of both its ends
    let mut gate = None;
    if let Some(k) = (0..runs.len()).max_by(|a, b| (runs[*a].1 - runs[*a].0).total_cmp(&(runs[*b].1 - runs[*b].0))) {
        let (a, b) = runs[k];
        let room = b - a - GATE - 2.0 * SHORT;
        if room >= 0.0 {
            let g0 = a + SHORT + room * ((h % 1000) as f32 / 999.0);
            runs[k] = (a, g0);
            runs.insert(k + 1, (g0 + GATE, b));
            gate = Some((g0, g0 + GATE));
        }
    }
    (runs, gate)
}

/// A run of a boundary cut into pieces of at most 8 m, each with whether it is the first and
/// the last of the run.
fn pieces(a: f32, b: f32) -> impl Iterator<Item = (f32, f32, bool, bool)> {
    let n = ((b - a) / 8.0).ceil().max(1.0) as usize;
    (0..n).map(move |i| (a + (b - a) * i as f32 / n as f32, a + (b - a) * (i + 1) as f32 / n as f32, i == 0, i + 1 == n))
}

/// Inside a coursing field (and a few metres round it): no field hedge runs across the course
/// (the field is laid out from the place's point, `build_spot`).
fn in_coursing(c: P) -> bool {
    roads::net().layout.places.iter().any(|p| {
        let (along, right) = (p.z + 24.0 - c[1], c[0] - p.x);
        p.kind == "coursing" && (-4.0..60.0).contains(&along) && right.abs() < 24.0 + super::hedge::REACH + 1.0
    })
}

// ---------------------------------------------------------------------------------------------
// Roads
// ---------------------------------------------------------------------------------------------

/// One cross-section of a road: where its centre line is, which way is left, how high.
#[derive(Clone, Copy)]
struct Sec {
    p: P,
    l: P,
    y: f32,
    s: f32,
}

impl Gen {
    fn at(&self, s: &Sec, off: f32, dy: f32) -> V3 {
        v3(s.p[0] + s.l[0] * off, s.y + dy - self.lift, s.p[1] + s.l[1] * off)
    }

    /// A strip of road surface between two cross-sections, from offset `o0` to `o1` left of the
    /// centre line, `dy` above the road's profile.
    fn ribbon(&mut self, t: usize, a: &Sec, b: &Sec, o0: f32, o1: f32, dy: f32) {
        let (tu, tv) = tile_m(t);
        let q = [self.at(a, o1, dy), self.at(a, o0, dy), self.at(b, o0, dy), self.at(b, o1, dy)];
        self.p.tex(t).quad(q, q.map(|v| (v.x / tu, v.z / tv)));
    }

    /// The same in a flat colour (paint).
    fn stripe(&mut self, hex: u32, a: &Sec, b: &Sec, o0: f32, o1: f32) {
        let q = [self.at(a, o1, PAINT), self.at(a, o0, PAINT), self.at(b, o0, PAINT), self.at(b, o1, PAINT)];
        self.p.col(hex).quad(q, [(0.0, 0.0); 4]);
    }

    /// Kerb face at offset `o`, from the carriageway's skin up to `top`.
    fn kerb(&mut self, a: &Sec, b: &Sec, o: f32, top: f32) {
        let q = [self.at(a, o, -0.05), self.at(b, o, -0.05), self.at(b, o, top), self.at(a, o, top)];
        self.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.3), (1.0, 0.3), (1.0, 0.0), (0.0, 0.0)]);
    }

    /// The back edge of a pavement at offset `o`: a face from its top down under the ground
    /// beside it, so that where that ground lies lower no gap shows under the pavement's edge.
    fn skirt(&mut self, a: &Sec, b: &Sec, o: f32, top: f32) {
        let q = [self.at(a, o, -0.6), self.at(b, o, -0.6), self.at(b, o, top), self.at(a, o, top)];
        self.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.7), (1.0, 0.7), (1.0, 0.0), (0.0, 0.0)]);
    }

    /// A flat fan of triangles round `c` through `rim` (in clockwise order on the map).
    fn fan(&mut self, t: usize, c: P, rim: &[P], y: f32, closed: bool) {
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
    fn patch(&mut self, t: usize, q: [P; 4], y: f32) {
        let (tu, tv) = tile_m(t);
        let l = self.lift;
        let v = [q[3], q[2], q[1], q[0]].map(|p| v3(p[0], y - l, p[1]));
        self.p.tex(t).quad_n(v, v.map(|p| (p.x / tu, p.z / tv)), [Vector3::y(); 4]);
    }

    /// A triangle of surface whose corners (clockwise on the map) are each at its own height.
    fn tri_y(&mut self, t: usize, q: [(P, f32); 3]) {
        let (tu, tv) = tile_m(t);
        let l = self.lift;
        let v = [q[2], q[1], q[0], q[0]].map(|(p, y)| v3(p[0], y - l, p[1]));
        self.p.tex(t).quad_n(v, v.map(|p| (p.x / tu, p.z / tv)), [Vector3::y(); 4]);
    }

    /// An upright face from `a` to `b` on the map, its foot and head at the heights given at
    /// each end; seen from both sides.
    fn upright(&mut self, t: usize, a: P, b: P, foot: (f32, f32), head: (f32, f32)) {
        let l = self.lift;
        let (tu, tv) = tile_m(t);
        let len = dist(a, b);
        let q = [v3(a[0], foot.0 - l, a[1]), v3(b[0], foot.1 - l, b[1]), v3(b[0], head.1 - l, b[1]), v3(a[0], head.0 - l, a[1])];
        let uv = [(0.0, (head.0 - foot.0) / tv), (len / tu, (head.1 - foot.1) / tv), (len / tu, 0.0), (0.0, 0.0)];
        self.p.tex(t).quad2(q, uv);
        self.p.tex(t).quad2([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]]);
    }

    fn disc_paint(&mut self, hex: u32, c: P, r: f32, y: f32) {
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
fn sections(n: &Net, gr: &ground::Ground, e: u32, x0: f32, z0: f32) -> Vec<Sec> {
    let ed = &n.edges[e as usize];
    let m = ed.pts.len();
    let near = |p: P| p[0] > x0 - 12.0 && p[0] < x0 + CELL + 12.0 && p[1] > z0 - 12.0 && p[1] < z0 + CELL + 12.0;
    let (Some(k0), Some(k1)) = ((0..m).find(|k| near(ed.pts[*k])), (0..m).rev().find(|k| near(ed.pts[*k]))) else { return vec![] };
    // (into a turning head, only to where its kerbs meet the head's: `head_kerb` goes on)
    let cut = |ni: u32| {
        let nd = &n.nodes[ni as usize];
        if nd.kind == NodeKind::Head { head_cut(nd.r, ed.class).min(ed.len * 0.45) } else { 0.0 }
    };
    let (lo, hi) = (ed.ta.max(cut(ed.a)), ed.len - ed.tb.max(cut(ed.b)));
    let sec = |s: f32| {
        let (p, d) = ed.at(s);
        Sec { p, l: left(d), y: gr.profile(n, e, s), s }
    };
    let mut out = vec![];
    for k in k0.saturating_sub(1)..=(k1 + 1).min(m - 1) {
        let s = ed.cum[k];
        if s <= lo + 0.05 || s >= hi - 0.05 {
            continue;
        }
        if out.is_empty() && k > 0 && ed.cum[k - 1] <= lo + 0.05 {
            out.push(sec(lo));
        }
        // the normal at a point is square to the line through its neighbours, so strips mitre
        let d = unit(sub(ed.pts[(k + 1).min(m - 1)], ed.pts[k.saturating_sub(1)]));
        out.push(Sec { p: ed.pts[k], l: left(d), y: gr.ys[e as usize][k], s });
        if k + 1 < m && ed.cum[k + 1] >= hi - 0.05 {
            out.push(sec(hi));
        }
    }
    if out.is_empty() && hi > lo && k0 > 0 && ed.cum[k0 - 1] <= lo + 0.05 && ed.cum[(k0).min(m - 1)] >= hi - 0.05 {
        out.push(sec(lo));
        out.push(sec(hi));
    }
    out
}

fn in_town(n: &Net, p: P) -> bool {
    n.layout.district_at(p).is_some()
}

/// How far from the middle of a road its street lamps stand.
pub(crate) fn lamp_off(c: Class) -> f32 {
    if c == Class::Dual { c.half() + 1.2 } else { c.half() + c.verge() + 0.5 }
}

/// Where the street lamps of an edge stand: how far along it, and on which side. About every
/// 30 m, on alternate sides, and at least one on every stretch between junctions (they used to
/// be every fifth place of the parked cars' 6 m, counted afresh from each junction, so a terrace
/// grid's 40-odd-metre stretches, and the main roads through it, the Coast Road among them, had
/// none at all and lay dark between the lamps of the side streets); lit where the road runs
/// through the town or houses stand along it on either hand, and all along a dual carriageway.
/// The near tile (`edge_surface`) and the far stand-in (`far_tile`) both put them here.
pub(crate) fn lamp_spots(n: &Net, e: u32) -> Vec<(f32, f32)> {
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
            if !(c == Class::Dual || in_town(n, p) || built(1.0) || built(-1.0)) {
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

/// The surface, kerbs, markings, lamps and bins of the stretches of one edge whose
/// middle is in the tile.
fn edge_surface(g: &mut Gen, n: &Net, gr: &ground::Ground, e: u32, x0: f32, z0: f32) {
    let ed = &n.edges[e as usize];
    let secs = sections(n, gr, e, x0, z0);
    let c = ed.class;
    let (half, verge, pave, med) = (c.half(), c.verge(), c.pavement(), c.median());
    let he = hash(n.ekey(e), 9, 501);
    // the level crossings on it: the lines along the road stop short of the stop lines and start
    // again beyond them (`town/lxing.rs` paints the stop lines and lays the panels)
    let lx: Vec<(f32, f32)> = crate::signals::crossings().iter().filter(|c| c.e == e).map(|c| (c.s, c.barrier_back() + 1.8)).collect();
    let unmarked = |s: f32| lx.iter().any(|&(cs, r)| (s - cs).abs() < r);
    for w in secs.windows(2) {
        let (a, b) = (&w[0], &w[1]);
        let mid = lerp(a.p, b.p, 0.5);
        if !inside(x0, z0, mid) {
            continue;
        }
        let town = in_town(n, mid);
        let bare = unmarked(a.s) || unmarked(b.s);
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
            Class::Track => g.ribbon(T_BANK, a, b, -half, half, SKIN),
            // on a hill (The Quarry): a worn 1990s scar, and rough steps up one called `... Steps`
            Class::Path if hill_cover(lerp(a.p, b.p, 0.5)).is_some() => hill_path_surface(g, a, b, half, n.name(e).ends_with("Steps")),
            Class::Path => path_surface(g, a, b, half),
            _ => {
                g.ribbon(T_TARMAC, a, b, -half, half, SKIN);
                let paved = pave > 0.0 && (town || !matches!(c, Class::A));
                layers::mark(g, Layer::Pavements);
                for s in [-1.0f32, 1.0] {
                    let (k0, k1, k2) = (s * half, s * (half + verge), s * (half + verge + pave));
                    if verge > 0.0 {
                        // an estate's verge is kerbed; a lane's or an A-road's is just the bank
                        let up = if c == Class::Estate { PAVE_Y + SKIN } else { 0.03 };
                        let green = if gr.on_span(e, (a.s + b.s) * 0.5) || gr.over_beck(e, (a.s + b.s) * 0.5) { T_CONCRETE } else { T_GRASS };
                        g.ribbon(green, a, b, k0.min(k1), k0.max(k1), up);
                        if c == Class::Estate {
                            g.kerb(a, b, k0, PAVE_Y + SKIN);
                        }
                    }
                    if paved {
                        g.ribbon(T_PAVE, a, b, k1.min(k2), k1.max(k2), PAVE_Y + SKIN);
                        if verge == 0.0 {
                            g.kerb(a, b, k0, PAVE_Y + SKIN);
                        }
                        g.skirt(a, b, k2, PAVE_Y + SKIN);
                    }
                }
                layers::mark(g, Layer::Carriageway);
                match c {
                    Class::A => {
                        if dash(9.0, 6.0) {
                            g.stripe(WHITE, a, b, -0.07, 0.07);
                        }
                        for o in [-(half - 0.25), half - 0.25] {
                            g.stripe(WHITE, a, b, o - 0.05, o + 0.05);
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
                if matches!(c, Class::Main | Class::Street) && (a.s - ed.ta < 14.0 || ed.len - ed.tb - b.s < 14.0) && ed.ta + ed.tb > 0.0 {
                    for s in [-1.0f32, 1.0] {
                        for o in [half - 0.7, half - 0.45] {
                            g.stripe(YELLOW, a, b, s * o - 0.05, s * o + 0.05);
                        }
                    }
                }
            }
        }
    }
    if secs.len() < 2 {
        return;
    }
    layers::mark(g, Layer::Carriageway);
    let sec_at = |s: f32| {
        let (p, d) = ed.at(s);
        Sec { p, l: left(d), y: gr.profile(n, e, s), s }
    };
    // give-way lines where this road is the lesser one at a junction (or meets a roundabout)
    for (at_b, node) in [(false, ed.a), (true, ed.b)] {
        let nd = &n.nodes[node as usize];
        let trim = if at_b { ed.tb } else { ed.ta };
        if trim <= 0.0 || !c.traffic() || (ed.oneway && !at_b) {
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
        let mut o = 0.3;
        while o < half - 0.5 {
            g.stripe(WHITE, &sa, &sb, (side * o).min(side * (o + 0.6)), (side * o).max(side * (o + 0.6)));
            o += 0.9;
        }
    }
    let town_class = matches!(c, Class::Main | Class::Street | Class::Estate | Class::Terrace) || c == Class::Dual;
    let run = ed.len - ed.ta - ed.tb;
    // a zebra crossing with its beacons on the longer streets, here and there
    let zs = ed.ta + run * 0.5;
    let zebra = matches!(c, Class::Main | Class::Street) && run > 70.0 && he % 3 == 0 && !gr.on_span(e, zs) && !gr.over_beck(e, zs) && !lx.iter().any(|&(cs, r)| (zs - cs).abs() < r + 15.0);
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
    // bus stops: the 12 Circular's where its route puts them, and on the other main roads one
    // here and there for the routes out of town; the cage at the kerb, the shelter behind it, the
    // flag a little on, the way the bus goes
    let mut stops: Vec<(f32, f32, &str)> = crate::bus::stops().filter(|b| b.spot.e == e).map(|b| (b.spot.s, b.spot.side, "12 Circular")).collect();
    // (and the 12's stops off its route: the one outside HMP North Sands)
    stops.extend(crate::bus::out_stops().iter().filter(|b| b.0 == e).map(|b| (b.1, b.2, b.3)));
    if stops.is_empty() && c == Class::Main && run > 110.0 && (he >> 4) % 2 == 0 {
        stops.push((ed.ta + run * 0.28, 1.0, if (he >> 6) % 2 == 0 { "7 Moor Road - The Front" } else { "9 Langrigg - Howe Bank" }));
    }
    let bus = !stops.is_empty();
    let bs = stops.first().map_or(0.0, |b| b.0);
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
    // the street lamps (`lamp_spots`)
    for (at, side) in lamp_spots(n, e) {
        let m = sec_at(at);
        if inside(x0, z0, m.p) {
            let p = add(m.p, mul(m.l, side * lamp_off(c)));
            // the lantern reaches back over the road; concrete columns on estates and terraces
            g.lamp_to(p[0], p[1], mul(m.l, -side), matches!(c, Class::Estate | Class::Terrace));
        }
    }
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
        if !town || (zebra && (s - zs).abs() < 16.0) || (bus && (s - bs).abs() < 18.0) {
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

/// A triangle of surface given in either order: put clockwise on the map (as `Gen::tri_y` wants
/// it, facing up).
fn tri_up(g: &mut Gen, t: usize, q: [(P, f32); 3]) {
    let ((a, _), (b, _), (c, _)) = (q[0], q[1], q[2]);
    let cw = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]) > 0.0;
    g.tri_y(t, if cw { q } else { [q[0], q[2], q[1]] });
}

/// Where the street running into a turning head stops drawing its own strips: where its kerb
/// lines meet the head's kerb (`head_kerb` goes on round from there).
pub(crate) fn head_cut(r: f32, c: Class) -> f32 {
    (r * r - c.half() * c.half()).max(0.0).sqrt()
}

/// The kerb and the pavement round a cul-de-sac's turning head, as a street has them: from where
/// the street's left kerb meets the head's circle, round the far side, to where its right kerb
/// does; a kerb face from the tarmac up to the pavement, the pavement (`roads::HEAD_PAVE` wide)
/// and the back edge down under the ground. At the mouth the pavement runs into the street's
/// own: the first and last of its outer points are the corners of the street's strips, which stop
/// there (`sections`). (It had no kerb at all: a ring of flags a step up from the tarmac with a
/// gap under it, and the street's pavements and verges ran on to the middle of the head.)
fn head_kerb(g: &mut Gen, c: P, d: P, cl: Class, r: f32, y: f32, ys: (f32, f32)) {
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
fn end_kerb(g: &mut Gen, p: P, d: P, cl: Class, y: f32) {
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

/// The surface of a junction: the carriageway between the ends of the roads that meet there and
/// the pavement round its corners; a roundabout's ring and island; a cul-de-sac's turning head.
fn node_surface(g: &mut Gen, n: &Net, gr: &ground::Ground, ni: u32) {
    let nd = &n.nodes[ni as usize];
    let c = [nd.x, nd.z];
    let y = gr.node_y[ni as usize];
    let town = in_town(n, c);
    // each arm: where its trimmed end is, which way it leaves, its class
    let arms: Vec<(P, P, Class)> = nd
        .out
        .iter()
        .map(|&(e, at_b)| {
            let ed = &n.edges[e as usize];
            let (p, d) = ed.at(if at_b { ed.len - ed.tb } else { ed.ta });
            (p, if at_b { mul(d, -1.0) } else { d }, ed.class)
        })
        .collect();
    let ring = |r: f32, k: usize, steps: usize| -> P {
        let a = k as f32 * TAU / steps as f32;
        [c[0] + a.cos() * r, c[1] + a.sin() * r]
    };
    layers::mark(g, Layer::Carriageway);
    match nd.kind {
        NodeKind::Roundabout => {
            let (r, ri) = (nd.r + 0.4, (nd.r - 7.5).max(2.0));
            let steps = 28;
            for k in 0..steps {
                g.patch(T_TARMAC, [ring(ri, k, steps), ring(r, k, steps), ring(r, k + 1, steps), ring(ri, k + 1, steps)], y + SKIN);
                // the island: kerbed grass, a touch domed
                let l = g.lift;
                let (a, b) = (ring(ri, k, steps), ring(ri, k + 1, steps));
                let (tu, tv) = tile_m(T_GRASS);
                let q = [v3(c[0], y + 0.5 - l, c[1]), v3(b[0], y + 0.18 - l, b[1]), v3(a[0], y + 0.18 - l, a[1]), v3(a[0], y + 0.18 - l, a[1])];
                g.p.tex(T_GRASS).quad(q, q.map(|p| (p.x / tu, p.z / tv)));
                let q = [v3(a[0], y - l, a[1]), v3(b[0], y - l, b[1]), v3(b[0], y + 0.18 - l, b[1]), v3(a[0], y + 0.18 - l, a[1])];
                g.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.3), (1.0, 0.3), (1.0, 0.0), (0.0, 0.0)]);
                // a broken white line round the outside, and a pavement where no road joins
                let m = ring(r - 0.5, k, steps * 2 + 1);
                let _ = m;
                let open = arms.iter().any(|(p, _, cl)| dist(*p, ring(r, k, steps)) < cl.corridor() + 2.5 || dist(*p, ring(r, k + 1, steps)) < cl.corridor() + 2.5);
                if !open && town {
                    layers::mark(g, Layer::Pavements);
                    g.patch(T_PAVE, [ring(r, k, steps), ring(r + 2.4, k, steps), ring(r + 2.4, k + 1, steps), ring(r, k + 1, steps)], y + PAVE_Y + SKIN);
                    layers::mark(g, Layer::Carriageway);
                }
            }
            // paint: a white line round the island's kerb, and a broken one round the outside
            // of the ring across each mouth (it carries on between them as the kerb)
            let l = g.lift;
            let paint = |g: &mut Gen, r0: f32, r1: f32, k: usize, steps: usize| {
                let q = [ring(r0, k, steps), ring(r1, k, steps), ring(r1, k + 1, steps), ring(r0, k + 1, steps)];
                let v = [q[3], q[2], q[1], q[0]].map(|p| v3(p[0], y + PAINT - l, p[1]));
                g.p.col(WHITE).quad_n(v, [(0.0, 0.0); 4], [Vector3::y(); 4]);
            };
            let fine = 56;
            for k in 0..fine {
                paint(g, ri + 0.3, ri + 0.45, k, fine);
                let mid = ring(nd.r - 0.2, 2 * k + 1, fine * 2);
                let at_mouth = arms.iter().any(|(p, _, cl)| dist(*p, mid) < cl.half() + 1.0);
                if at_mouth && k % 2 == 0 {
                    paint(g, nd.r - 0.35, nd.r - 0.15, k, fine);
                }
            }
            // on the island, facing each road in: a board of white chevrons on black, pointing
            // the way the traffic goes round, and a lamp in the middle
            layers::mark(g, Layer::Furniture);
            if ri > 4.0 {
                for (p, d, cl) in &arms {
                    if !cl.traffic() {
                        continue;
                    }
                    let u = unit(sub(*p, c));
                    let _ = d;
                    // to the left of a driver coming in
                    let t = [-u[1], u[0]];
                    let bc = add(c, mul(u, ri - 1.3));
                    let at = |a: f32, h: f32, o: f32| v3(bc[0] + t[0] * a + u[0] * o, y + 0.2 + h - l, bc[1] + t[1] * a + u[1] * o);
                    let nrm = v3(u[0], 0.0, u[1]);
                    let (w, lo, hi) = (1.9, 0.75, 1.65);
                    g.p.col(0x17181b).quad_n([at(w, lo, 0.0), at(-w, lo, 0.0), at(-w, hi, 0.0), at(w, hi, 0.0)], [(0.0, 0.0); 4], [nrm; 4]);
                    g.p.col(0x4a4f53).quad_n([at(-w, lo, -0.04), at(w, lo, -0.04), at(w, hi, -0.04), at(-w, hi, -0.04)], [(0.0, 0.0); 4], [-nrm; 4]);
                    for post in [-w + 0.3, w - 0.3] {
                        let q = at(post, 0.0, -0.06);
                        g.p.col(0x4a4f53).cuboid(v3(q.x, q.y + lo * 0.5 - 0.1, q.z), v3(0.08, lo + 0.2, 0.08));
                    }
                    let mid = (lo + hi) * 0.5;
                    for k in 0..4 {
                        let a0 = -w + 0.35 + k as f32 * 0.9;
                        for sgn in [-1.0f32, 1.0] {
                            // one arm of a chevron: from the outside edge in to its point
                            let (y0, y1) = (mid + sgn * 0.36, mid);
                            let q = [at(a0, y0, 0.02), at(a0 + 0.3, y0, 0.02), at(a0 + 0.66, y1, 0.02), at(a0 + 0.36, y1, 0.02)];
                            g.p.col(0xe8e8e2).quad_n(q, [(0.0, 0.0); 4], [nrm; 4]);
                            g.p.col(0xe8e8e2).quad_n([q[3], q[2], q[1], q[0]], [(0.0, 0.0); 4], [nrm; 4]);
                        }
                    }
                }
            }
            g.lamp(c[0], c[1]);
        }
        NodeKind::Head => {
            let steps = 16;
            let rim: Vec<P> = (0..steps).map(|k| ring(nd.r, k, steps)).collect();
            g.fan(T_TARMAC, c, &rim, y + SKIN, true);
            if let [(_, d, cl)] = arms[..] {
                let (e, at_b) = nd.out[0];
                let ed = &n.edges[e as usize];
                let cut = head_cut(nd.r, cl).min(ed.len * 0.45);
                let ys = gr.profile(n, e, if at_b { ed.len - cut } else { cut });
                layers::mark(g, Layer::Pavements);
                head_kerb(g, c, d, cl, nd.r, y, (ys, ys));
            }
        }
        NodeKind::End => {
            let (e, at_b) = nd.out[0];
            let ed = &n.edges[e as usize];
            if road_end_paved(n, ed, c) {
                let s = if at_b { ed.len - ed.tb } else { ed.ta };
                let (p, d) = ed.at(s);
                // (the way on past the end)
                let d = if at_b { d } else { mul(d, -1.0) };
                layers::mark(g, Layer::Pavements);
                end_kerb(g, p, d, ed.class, gr.profile(n, e, s));
            }
        }
        _ => {
            if arms.len() < 3 {
                return;
            }
            // The kerb between each arm and the next is a curve: the two kerb lines run on from
            // the arms' ends to the corner where they would meet, and the curve leaves each at
            // the same distance from that corner (so its radius is what the arms were cut back
            // by: `Class::kerb_radius`). Where the lines do not meet (arms that run on into each
            // other) it is the straight line between the ends. Always the same number of points.
            // (`roads::kerb_fillet`, which `Net::junction_rim` draws the same outline with)
            const ARC: usize = roads::KERB_ARC;
            let (meet, straight, fillet) = (roads::kerb_meet, roads::kerb_straight, roads::kerb_fillet);
            // The back of the pavement round a corner whose kerb curves: the same curve drawn
            // in by the pavement's width where that leaves it any radius, and otherwise the
            // sharp corner the two back lines make (which may lie a little out along either
            // road, over its own pavement). Never the straight line from one end to the other,
            // which cut back across the mouth of a narrow road (an alley's) as a jagged slab.
            let back_round = |pa: P, da: P, pb: P, db: P| -> Vec<P> {
                if let Some(v) = fillet(pa, da, pb, db) {
                    return v;
                }
                match meet(pa, da, pb, db) {
                    Some((t, u)) if t > -40.0 && u > -40.0 && t < 40.0 && u < 40.0 => {
                        let x = add(pa, mul(da, t));
                        let mut v = vec![pa];
                        v.extend(std::iter::repeat(x).take(ARC + 1));
                        v.push(pb);
                        v
                    }
                    _ => straight(pa, pb),
                }
            };
            // clockwise round the junction: each arm's left kerb, its right, and the curve on to
            // the next arm's left. The surface is not level: each arm's end is at that road's own
            // height where its strip begins, and a corner's kerb goes from the one to the other,
            // so that every road runs on into it without a step (V1: flat at the junction's
            // height, it met the roads a step up or down and showed a dark band across them).
            let ends: Vec<f32> = nd.out.iter().map(|&(e, at_b)| {
                let ed = &n.edges[e as usize];
                gr.profile(n, e, if at_b { ed.len - ed.tb } else { ed.ta })
            }).collect();
            let mid = gr.node_mid[ni as usize];
            let mut rim: Vec<(P, f32)> = vec![];
            let mut corners: Vec<(Vec<(P, f32)>, Vec<P>, bool)> = vec![];
            for k in 0..arms.len() {
                let ((pa, da, ca), (pb, db, cb)) = (arms[k], arms[(k + 1) % arms.len()]);
                let (ya, yb) = (ends[k], ends[(k + 1) % arms.len()]);
                let (la, lb) = (left(da), left(db));
                let (ka, kb) = (add(pa, mul(la, -ca.half())), add(pb, mul(lb, cb.half())));
                let curved = fillet(ka, da, kb, db);
                let kerb = curved.clone().unwrap_or_else(|| straight(ka, kb));
                let m = kerb.len() - 1;
                // (never under the ground, which is graded to the roads either side and on a
                // slope may stand a little over a line between them; the ends stay exactly at
                // the roads' own heights)
                let kerb: Vec<(P, f32)> = kerb
                    .into_iter()
                    .enumerate()
                    .map(|(i, q)| {
                        let y = ya + (yb - ya) * smooth01(i as f32 / m as f32);
                        (q, if i == 0 || i == m { y } else { y.max(ground_y(q[0], q[1])) })
                    })
                    .collect();
                rim.push((add(pa, mul(la, ca.half())), ya));
                rim.extend(kerb.iter().copied());
                let (wa, wb) = (ca.verge() + ca.pavement(), cb.verge() + cb.pavement());
                let paved = !((wa <= 0.0 && wb <= 0.0) || !(town || matches!(ca, Class::Estate | Class::Street | Class::Terrace | Class::Main)));
                // (out in the country a corner is the roads' grass verges, as wide as theirs)
                let (wa, wb) = if paved { (wa.max(1.6), wb.max(1.6)) } else { (ca.verge(), cb.verge()) };
                let (ba, bb) = (add(pa, mul(la, -(ca.half() + wa))), add(pb, mul(lb, cb.half() + wb)));
                let back = if curved.is_some() { back_round(ba, da, bb, db) } else { straight(ba, bb) };
                corners.push((kerb, back, paved));
            }
            // the fan from the middle to the rim in rings, each point no lower than the ground
            // (as the kerb's), so that the ground does not come up through it between them
            const RINGS: usize = 3;
            let mid = mid.max(ground_y(c[0], c[1]));
            let at = |q: P, y: f32, r: usize| -> (P, f32) {
                if r == 0 {
                    return (c, mid + SKIN);
                }
                let f = r as f32 / RINGS as f32;
                let p = lerp(c, q, f);
                let y = mid + (y - mid) * f;
                (p, if r == RINGS { y } else { y.max(ground_y(p[0], p[1])) } + SKIN)
            };
            // (where paths meet on a hill, the worn ground of their scars)
            let mid_tex = if arms.iter().all(|a| a.2 == Class::Path) && hill_cover(c).is_some() { T_SCAR } else { T_TARMAC };
            for k in 0..rim.len() {
                let (a, b) = (rim[k], rim[(k + 1) % rim.len()]);
                if dist(a.0, b.0) < 0.01 {
                    continue;
                }
                for r in 0..RINGS {
                    let (a0, b0, a1, b1) = (at(a.0, a.1, r), at(b.0, b.1, r), at(a.0, a.1, r + 1), at(b.0, b.1, r + 1));
                    if r > 0 {
                        g.tri_y(mid_tex, [a0, a1, b0]);
                    }
                    g.tri_y(mid_tex, [b0, a1, b1]);
                }
            }
            layers::mark(g, Layer::Pavements);
            for (kerb, back, paved) in &corners {
                if !*paved {
                    // a grass verge round the corner (V6: nothing was drawn there, and the ground
                    // showed through as tarmac in squares)
                    for i in 0..kerb.len() - 1 {
                        let ((ka, ya), (kb, yb)) = (kerb[i], kerb[i + 1]);
                        if dist(ka, kb) < 0.02 || dist(ka, back[i]) < 0.05 {
                            continue;
                        }
                        let (ta, tb) = (ya + 0.03, yb + 0.03);
                        g.tri_y(T_GRASS, [(ka, ta), (back[i], ta), (back[i + 1], tb)]);
                        g.tri_y(T_GRASS, [(ka, ta), (back[i + 1], tb), (kb, tb)]);
                    }
                    continue;
                }
                let l = g.lift;
                for i in 0..kerb.len() - 1 {
                    let ((ka, ya), (kb, yb)) = (kerb[i], kerb[i + 1]);
                    if dist(ka, kb) < 0.02 {
                        continue;
                    }
                    let (ta, tb) = (ya + PAVE_Y + SKIN, yb + PAVE_Y + SKIN);
                    g.tri_y(T_PAVE, [(ka, ta), (back[i], ta), (back[i + 1], tb)]);
                    g.tri_y(T_PAVE, [(ka, ta), (back[i + 1], tb), (kb, tb)]);
                    let q = [v3(ka[0], ya - l, ka[1]), v3(kb[0], yb - l, kb[1]), v3(kb[0], tb - l, kb[1]), v3(ka[0], ta - l, ka[1])];
                    g.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.3), (1.0, 0.3), (1.0, 0.0), (0.0, 0.0)]);
                    // (and its back edge down under the ground, as along the roads)
                    let (qa, qb) = (back[i], back[i + 1]);
                    if dist(qa, qb) > 0.02 {
                        let q = [v3(qa[0], ta - 0.7 - l, qa[1]), v3(qb[0], tb - 0.7 - l, qb[1]), v3(qb[0], tb - l, qb[1]), v3(qa[0], ta - l, qa[1])];
                        g.p.tex(T_CONCRETE).quad2(q, [(0.0, 0.7), (1.0, 0.7), (1.0, 0.0), (0.0, 0.0)]);
                    }
                }
            }
            let y = mid;
            layers::mark(g, Layer::Carriageway);
            // where slip roads leave or join a dual carriageway, its central reservation, its
            // kerbs and the lines along it run on through (V6: the reservation stopped either
            // side and the junction was a shapeless unmarked apron)
            let duals: Vec<usize> = (0..arms.len()).filter(|&k| arms[k].2 == Class::Dual).collect();
            if duals.len() == 2 && dot(arms[duals[0]].1, arms[duals[1]].1) < -0.9 && nd.out.iter().enumerate().all(|(k, &(e, _))| duals.contains(&k) || n.edges[e as usize].oneway) {
                let (k0, k1) = (duals[0], duals[1]);
                let (p0, p1) = (arms[k0].0, arms[k1].0);
                let dir = unit(sub(p1, p0));
                let (med, half) = (Class::Dual.median(), Class::Dual.half());
                const STEPS: usize = 6;
                let secs: Vec<Sec> = (0..=STEPS)
                    .map(|i| {
                        let f = i as f32 / STEPS as f32;
                        let p = lerp(p0, p1, f);
                        let y = ends[k0] + (ends[k1] - ends[k0]) * f;
                        let y = if i == 0 || i == STEPS { y } else { y.max(ground_y(p[0], p[1])) };
                        Sec { p, l: left(dir), y, s: dist(p0, p) }
                    })
                    .collect();
                for w in secs.windows(2) {
                    let (a, b) = (&w[0], &w[1]);
                    g.ribbon(T_GRASS, a, b, -med, med, 0.16);
                    for sg in [-1.0f32, 1.0] {
                        g.kerb(a, b, sg * med, 0.16);
                        let o = sg * (med + 0.35);
                        g.stripe(WHITE, a, b, o - 0.07, o + 0.07);
                        if ((a.s + b.s) * 0.5).rem_euclid(12.0) < 4.0 {
                            let o = sg * (med + half) * 0.5;
                            g.stripe(WHITE, a, b, o - 0.07, o + 0.07);
                        }
                    }
                }
            }
            match nd.kind {
                NodeKind::Mini => {
                    g.disc_paint(WHITE, c, 1.6, y + PAINT);
                }
                NodeKind::Signals => {
                    // the signal heads, railings and controller of `town/furniture.rs`
                    layers::mark(g, Layer::Furniture);
                    super::furniture::signals(g, &arms);
                    // (or, with the models switched off, the stand-in head on a pole at the left
                    // of each approach)
                    for (p, d, cl) in arms.iter().filter(|_| !FURN_SIGNALS) {
                        let q = add(*p, mul(left(*d), -(cl.half() + 0.6)));
                        on_ground(g, q[0], q[1], |g| {
                            g.p.col(0x2c2f33).prism(&tr(q[0], 0.0, q[1]), 0.07, 0.07, 3.3, 6, false);
                            g.p.col(0x15161a).cuboid(v3(q[0], 3.0, q[1]), v3(0.34, 0.95, 0.34));
                            // (dark: the lit aspect is the renderer's, `render/signals.rs`)
                            for (k, hex) in [0x3a0c0au32, 0x3a2a08, 0x0a2a14].into_iter().enumerate() {
                                g.p.col(hex).cuboid(v3(q[0] + d[0] * 0.18, 3.3 - k as f32 * 0.3, q[1] + d[1] * 0.18), v3(0.16, 0.16, 0.16));
                            }
                            g.c.colliders.push(Collider { min_x: q[0] - 0.12, max_x: q[0] + 0.12, min_z: q[1] - 0.12, max_z: q[1] + 0.12, h: 3.4, los: false });
                        });
                    }
                }
                _ => {}
            }
        }
    }
}

/// Track of the railway through the tile: a bed of ballast with its shoulders sloping down into
/// the ground either side, sleepers bedded in it every metre, and two rails standing on them.
/// The bed's top is the highest ground under the track at each point (sampled across it), so
/// the ground never comes up through it, and its shoulders reach down to below the ground at
/// their foot, so it never stands on nothing. Where a road crosses on the level the bed stops at
/// the edge of the road's corridor (the crossing's panels and flush rails are `town/lxing.rs`'s),
/// and over the last few metres before it the track sinks so that the rails come in level with
/// the road (the ballast's top kept at the ground, the sleepers into it): it used to run on over
/// the road on its bed, a slab with the sleepers standing proud of the tarmac (V37).
fn rails(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    // across the bed: the top, the shoulders' foot; the sleepers and rails over the top
    const TOP: f32 = 1.6;
    const FOOT: f32 = 2.5;
    const BED: f32 = 0.14;
    const SLEEPER: (f32, f32, f32) = (1.3, 0.13, 0.08);
    const GAUGE: f32 = 0.72;
    // how far the track sinks by a crossing (its rails' tops then a few centimetres over the
    // ground), and over how many metres it goes down
    const SINK: f32 = 0.33;
    const EASE: f32 = 9.0;
    let ground_at = |p: P, l: P, o: f32| ground_y(p[0] + l[0] * o, p[1] + l[1] * o);
    let xs: Vec<&crate::signals::Crossing> = crate::signals::crossings().iter().filter(|c| c.at[0] > x0 - 60.0 && c.at[0] < x0 + CELL + 60.0 && c.at[1] > z0 - 60.0 && c.at[1] < z0 + CELL + 60.0).collect();
    // how far a point of the line is outside the road of the nearest crossing (negative: on it)
    let outside = |p: P| xs.iter().map(|c| dot(sub(p, c.at), left(c.d)).abs() - (c.reach() + 0.3)).fold(f32::MAX, f32::min);
    let sink = |p: P| SINK * (1.0 - outside(p) / EASE).clamp(0.0, 1.0);
    for r in &n.layout.rail {
        for w in r.pts.windows(2) {
            let mid = lerp(w[0], w[1], 0.5);
            if !inside(x0, z0, mid) {
                continue;
            }
            let dir = unit(sub(w[1], w[0]));
            let l = left(dir);
            let bed = |p: P| [-TOP, -TOP * 0.5, 0.0, TOP * 0.5, TOP].iter().map(|o| ground_at(p, l, *o)).fold(f32::MIN, f32::max);
            // the segment in pieces, cut where it comes onto a crossing's road
            let mut cuts = vec![0.0f32, 1.0];
            for c in &xs {
                let (o0, o1) = (dot(sub(w[0], c.at), left(c.d)), dot(sub(w[1], c.at), left(c.d)));
                let lim = c.reach() + 0.3;
                for v in [-lim, lim] {
                    if (o0 - v) * (o1 - v) < 0.0 {
                        cuts.push((v - o0) / (o1 - o0));
                    }
                }
            }
            cuts.sort_by(f32::total_cmp);
            let len = dist(w[0], w[1]);
            for t in cuts.windows(2) {
                let (pa, pb) = (lerp(w[0], w[1], t[0]), lerp(w[0], w[1], t[1]));
                if t[1] - t[0] < 1e-4 || outside(lerp(pa, pb, 0.5)) < 0.0 {
                    continue;
                }
                let (ka, kb) = (sink(pa), sink(pb));
                let (a, b) = (Sec { p: pa, l, y: bed(pa) - ka, s: 0.0 }, Sec { p: pb, l, y: bed(pb) - kb, s: 0.0 });
                // the top of the bed (never under the ground where the track sinks), and its
                // shoulders down to a little under the ground
                let (ta, tb) = (BED.max(ka + 0.02), BED.max(kb + 0.02));
                let q = [g.at(&a, TOP, ta), g.at(&a, -TOP, ta), g.at(&b, -TOP, tb), g.at(&b, TOP, tb)];
                g.p.col(0x6b6860).quad(q, [(0.0, 0.0); 4]);
                for side in [-1.0f32, 1.0] {
                    let (fa, fb) = (ground_at(a.p, l, side * FOOT) - a.y - 0.15, ground_at(b.p, l, side * FOOT) - b.y - 0.15);
                    let q = [g.at(&a, side * FOOT, fa), g.at(&a, side * TOP, ta), g.at(&b, side * TOP, tb), g.at(&b, side * FOOT, fb)];
                    let q = if side > 0.0 { q } else { [q[3], q[2], q[1], q[0]] };
                    g.p.col(0x5f5c55).quad(q, [(0.0, 0.0); 4]);
                }
                // where the bed stops at the road, its end (down into the ground)
                for (end, sec, top) in [(t[0], &a, ta), (t[1], &b, tb)] {
                    if end > 0.0 && end < 1.0 {
                        let q = [g.at(sec, -TOP, top), g.at(sec, TOP, top), g.at(sec, TOP, -0.3), g.at(sec, -TOP, -0.3)];
                        g.p.col(0x5f5c55).quad2(q, [(0.0, 0.0); 4]);
                    }
                }
                // sleepers every metre along the line (counted from the start of the segment's
                // metre, so they run on evenly from one segment to the next), but those the
                // sinking has buried
                let (sx, sy, sz) = SLEEPER;
                let mut s = 0.5;
                while s < len {
                    let f = s / len;
                    s += 1.0;
                    if f < t[0] || f >= t[1] {
                        continue;
                    }
                    let m = lerp_sec(&a, &b, (f - t[0]) / (t[1] - t[0]));
                    let k = sink(m.p);
                    if BED + sy - 0.03 < BED.max(k + 0.02) {
                        continue;
                    }
                    let c = g.at(&m, 0.0, BED + sy * 0.5 - 0.03);
                    let yaw = dir[0].atan2(dir[1]);
                    let at = nalgebra::Matrix4::new_translation(&c) * nalgebra::Matrix4::new_rotation(Vector3::y() * yaw);
                    g.p.col(0x4a3d30).cuboid_m(&at, v3(sx * 2.0, sy, sz * 2.0), (1.0, 1.0, 1.0));
                }
                // the rails, on the sleepers
                for o in [-GAUGE, GAUGE] {
                    let y0 = BED + sy - 0.03;
                    let top = [g.at(&a, o + 0.04, y0 + 0.13), g.at(&a, o - 0.04, y0 + 0.13), g.at(&b, o - 0.04, y0 + 0.13), g.at(&b, o + 0.04, y0 + 0.13)];
                    g.p.col(0x8a8a8c).quad(top, [(0.0, 0.0); 4]);
                    for side in [-1.0f32, 1.0] {
                        let q = [g.at(&a, o + side * 0.04, y0), g.at(&b, o + side * 0.04, y0), g.at(&b, o + side * 0.04, y0 + 0.13), g.at(&a, o + side * 0.04, y0 + 0.13)];
                        let q = if side > 0.0 { [q[1], q[0], q[3], q[2]] } else { q };
                        g.p.col(0x3a3a3e).quad(q, [(0.0, 0.0); 4]);
                    }
                }
            }
        }
    }
}

/// The bridges whose crossing is in the tile: the deck's soffit and fascias under the road it
/// carries, a parapet each side, and an abutment each side of the road (or the railway)
/// underneath, solid to whatever is down there. The abutments run along the road below, at the
/// edge of the way kept clear for it (`Deck::clear`), however skew the crossing, and their wing
/// walls go on along the same line, holding the embankment back from it for as long as the
/// embankment stands over the ground beside the road below (the ground stops square to them:
/// `Ground::under_deck`).
fn bridges(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    for d in &gr.decks {
        if d.viaduct || !inside(x0, z0, d.at) {
            continue;
        }
        let ed = &n.edges[d.e as usize];
        let c = ed.class;
        let w = c.half() + c.verge();
        // across the way below (`b`, metres from its middle, along `nu`) and across the deck
        // (`o`, metres left of the deck's centre line): the point there, the deck's height
        let nu = left(d.under_dir);
        let t0 = dot(ed.at(d.s).1, nu);
        let t0 = if t0.abs() < 0.3 { 0.3f32.copysign(t0) } else { t0 };
        let pt = |b: f32, o: f32| -> (P, f32) {
            let mut s = d.s + b / t0;
            for _ in 0..4 {
                let (p, dir) = ed.at(s);
                let q = add(p, mul(left(dir), o));
                s += (b - dot(sub(q, d.at), nu)) / t0;
            }
            let (p, dir) = ed.at(s);
            (add(p, mul(left(dir), o)), gr.profile(n, d.e, s))
        };
        let lift = g.lift;
        let v = |p: P, y: f32| v3(p[0], y - lift, p[1]);
        let bmax = d.clear + 1.0;
        let steps = ((2.0 * bmax / t0.abs()) / 3.0).ceil().max(2.0) as usize;
        let bs: Vec<f32> = (0..=steps).map(|k| -bmax + 2.0 * bmax * k as f32 / steps as f32).collect();
        for p in bs.windows(2) {
            let (b0, b1) = (p[0], p[1]);
            // the soffit, seen from below
            let ((p0, y0), (p1, y1), (p2, y2), (p3, y3)) = (pt(b0, w), pt(b0, -w), pt(b1, -w), pt(b1, w));
            let dd = ground::DECK_DEPTH;
            let q = [v(p0, y0 - dd), v(p1, y1 - dd), v(p2, y2 - dd), v(p3, y3 - dd)];
            let (tu, tv) = tile_m(T_CONCRETE);
            g.p.tex(T_CONCRETE).quad2(q, q.map(|c| (c.x / tu, c.z / tv)));
            for side in [-1.0f32, 1.0] {
                // the fascia, and the parapet on it
                let ((pa, ya), (pb, yb)) = (pt(b0, side * w), pt(b1, side * w));
                g.upright(T_PANEL, pa, pb, (ya - dd, yb - dd), (ya + 1.1, yb + 1.1));
                let ((qa, _), (qb, _)) = (pt(b0, side * (w - 0.3)), pt(b1, side * (w - 0.3)));
                g.upright(T_PANEL, qa, qb, (ya, yb), (ya + 1.1, yb + 1.1));
                let top = [v(pa, ya + 1.1), v(pb, yb + 1.1), v(qb, yb + 1.1), v(qa, ya + 1.1)];
                g.p.tex(T_CONCRETE).quad2(top, top.map(|c| (c.x / tu, c.z / tv)));
            }
        }
        for end in [-1.0f32, 1.0] {
            let bk = end * d.clear;
            let ((a, ya), (b, yb)) = (pt(bk, -(w + 1.5)), pt(bk, w + 1.5));
            let along = unit(sub(b, a));
            // the ground in front of it (the way below) and behind it (the embankment)
            let front = |p: P| ground::land(p[0] - nu[0] * end * 0.5, p[1] - nu[1] * end * 0.5);
            let behind = |p: P| ground::land(p[0] + nu[0] * end * 1.0, p[1] + nu[1] * end * 1.0);
            let foot = front(a).min(front(b)).min(front(lerp(a, b, 0.5))).min(d.under_y) - 0.6;
            let head = |y: f32| y - ground::DECK_DEPTH + 0.05;
            g.upright(T_BRICK, a, b, (foot, foot), (head(ya), head(yb)));
            let mid = lerp(a, b, 0.5);
            let cx = add(mid, mul(nu, end * 0.7));
            g.c.obbs.push(Obb { cx: cx[0], cz: cx[1], ax: along[0], az: along[1], hx: dist(a, b) * 0.5, hz: 0.7, h: (ya + yb) * 0.5, los: true });
            // the wing walls: on along the same line, out from each end of it, stepping down
            // with the embankment behind until it is no higher than the ground in front
            for (from, y, dir) in [(a, ya, mul(along, -1.0)), (b, yb, along)] {
                let mut len = 0.0f32;
                while len < 40.0 {
                    let q = add(from, mul(dir, len + 1.0));
                    if behind(q) - front(q) < 0.25 {
                        break;
                    }
                    len += 1.0;
                }
                let len = len + 1.0;
                let pieces = (len / 2.0).ceil().max(1.0) as usize;
                for k in 0..pieces {
                    let (l0, l1) = (len * k as f32 / pieces as f32, len * (k + 1) as f32 / pieces as f32);
                    let (p, q) = (add(from, mul(dir, l0)), add(from, mul(dir, l1)));
                    let top = |r: P, l: f32| if l < 0.01 { head(y) } else { (behind(r) + 0.5).min(head(y)) };
                    g.upright(T_BRICK, p, q, (front(p).min(d.under_y) - 0.6, front(q).min(d.under_y) - 0.6), (top(p, l0), top(q, l1)));
                }
                let c = add(from, mul(dir, len * 0.5));
                let cx = add(c, mul(nu, end * 0.3));
                g.c.obbs.push(Obb { cx: cx[0], cz: cx[1], ax: dir[0], az: dir[1], hx: len * 0.5, hz: 0.3, h: behind(c) + 0.5, los: true });
            }
        }
    }
}

/// The small bridges over the becks whose crossing is in the tile (`ground::BeckSpan`): under
/// the road its stone slab, a stone parapet each side with a coping, outside the pavements, solid
/// to anyone on the deck; and at each end an abutment down into the bank. The road, its verges
/// and pavements are the edge's own (`edge_surface`), at the road's height; the channel and its
/// water go on underneath.
fn beck_bridges(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    let (tu, tv) = tile_m(T_STONE);
    for b in &gr.spans {
        if !inside(x0, z0, b.at) {
            continue;
        }
        let ed = &n.edges[b.e as usize];
        let c = ed.class.corridor();
        let out = c + ground::BECK_PARAPET;
        let ph = ground::BECK_PARAPET_H;
        let sec = |s: f32| {
            let (p, dir) = ed.at(s);
            Sec { p, l: left(dir), y: gr.profile(n, b.e, s), s }
        };
        let steps = ((b.s1 - b.s0) / 2.0).ceil().max(2.0) as usize;
        let secs: Vec<Sec> = (0..=steps).map(|k| sec(b.s0 + (b.s1 - b.s0) * k as f32 / steps as f32)).collect();
        let lift = g.lift;
        let at = |m: &Sec, o: f32, dy: f32| v3(m.p[0] + m.l[0] * o, m.y + dy - lift, m.p[1] + m.l[1] * o);
        // a stone face along the bridge at offset `o`, from `lo` to `hi` over the road
        let face = |g: &mut Gen, a: &Sec, bb: &Sec, o: f32, lo: f32, hi: f32| {
            let q = [at(a, o, lo), at(bb, o, lo), at(bb, o, hi), at(a, o, hi)];
            let uv = [(a.s / tu, -(a.y + lo) / tv), (bb.s / tu, -(bb.y + lo) / tv), (bb.s / tu, -(bb.y + hi) / tv), (a.s / tu, -(a.y + hi) / tv)];
            g.p.tex(T_STONE).quad2(q, uv);
            g.p.tex(T_STONE).quad2([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]]);
        };
        for w in secs.windows(2) {
            let (a, bb) = (&w[0], &w[1]);
            // the slab's underside
            let q = [at(a, out, -ground::BECK_SLAB), at(a, -out, -ground::BECK_SLAB), at(bb, -out, -ground::BECK_SLAB), at(bb, out, -ground::BECK_SLAB)];
            g.p.tex(T_STONE).quad2(q, q.map(|v| (v.x / tu, v.z / tv)));
            for side in [-1.0f32, 1.0] {
                // the outer face from the slab's underside to the coping, the inner face over the
                // pavement, and the coping on top
                face(g, a, bb, side * out, -ground::BECK_SLAB, ph);
                face(g, a, bb, side * c, 0.0, ph);
                let (o0, o1) = ((side * (c - 0.05)).min(side * (out + 0.05)), (side * (c - 0.05)).max(side * (out + 0.05)));
                let top = [at(a, o1, ph + 0.1), at(a, o0, ph + 0.1), at(bb, o0, ph + 0.1), at(bb, o1, ph + 0.1)];
                g.p.col(0x8a8578).quad2(top, [(0.0, 0.0); 4]);
                for o in [o0, o1] {
                    let q = [at(a, o, ph), at(bb, o, ph), at(bb, o, ph + 0.1), at(a, o, ph + 0.1)];
                    g.p.col(0x8a8578).quad2(q, [(0.0, 0.0); 4]);
                    g.p.col(0x8a8578).quad2([q[1], q[0], q[3], q[2]], [(0.0, 0.0); 4]);
                }
                // nobody walks or drives through the parapet
                let m = lerp_sec(a, bb, 0.5);
                let dir = [-a.l[1], a.l[0]];
                let cpt = add(m.p, mul(a.l, side * (c + ground::BECK_PARAPET * 0.5)));
                g.c.obbs.push(Obb { cx: cpt[0], cz: cpt[1], ax: dir[0], az: dir[1], hx: dist(a.p, bb.p) * 0.5 + 0.05, hz: ground::BECK_PARAPET * 0.5 + 0.05, h: m.y + ph + 0.1, los: false });
            }
        }
        // the abutments, down into the banks at either end, and the parapets' ends
        for m in [&secs[0], &secs[secs.len() - 1]] {
            let foot = [-out, 0.0, out].iter().map(|o| ground::land(m.p[0] + m.l[0] * o, m.p[1] + m.l[1] * o)).fold(m.y, f32::min) - 0.5 - m.y;
            let q = [at(m, -out, foot), at(m, out, foot), at(m, out, -ground::BECK_SLAB), at(m, -out, -ground::BECK_SLAB)];
            let uv = q.map(|v| (((v.x - m.p[0]) * m.l[0] + (v.z - m.p[1]) * m.l[1]) / tu, -v.y / tv));
            g.p.tex(T_STONE).quad2(q, uv);
            g.p.tex(T_STONE).quad2([q[1], q[0], q[3], q[2]], [uv[1], uv[0], uv[3], uv[2]]);
            for side in [-1.0f32, 1.0] {
                let q = [at(m, side * c, 0.0), at(m, side * out, 0.0), at(m, side * out, ph), at(m, side * c, ph)];
                g.p.tex(T_STONE).quad2(q, [(0.0, 0.0), (0.1, 0.0), (0.1, 0.3), (0.0, 0.3)]);
                g.p.tex(T_STONE).quad2([q[1], q[0], q[3], q[2]], [(0.1, 0.0), (0.0, 0.0), (0.0, 0.3), (0.1, 0.3)]);
            }
        }
    }
}

/// Piers of a viaduct stand about this far apart along it, and are this thick (half).
const VIADUCT_BAY: f32 = 17.0;
const VIADUCT_PIER: f32 = 1.3;

/// Where a viaduct's piers stand: metres along its edge, the abutments at either end included.
pub(super) fn viaduct_piers(d: &ground::Deck) -> Vec<f32> {
    let (s0, s1) = (d.s - d.half, d.s + d.half);
    let k = ((s1 - s0) / VIADUCT_BAY).round().max(1.0) as usize;
    (0..=k).map(|i| s0 + (s1 - s0) * i as f32 / k as f32).collect()
}

/// The stretches of the viaducts in the tile: brick piers on footings in the land below, an
/// arch between each pair and the spandrel walls over it, a stone string course, a parapet each
/// side with a coping, sodium lamps along the pavements; solid where it stands (the piers and
/// any span the land comes up to fill), with parapets nobody walks or drives through. The road,
/// its kerbs and pavements are the edge's own (`edge_surface`), at the deck's height.
fn viaducts(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    let (tu, tv) = tile_m(T_BRICK);
    for d in gr.decks.iter().filter(|d| d.viaduct) {
        let ed = &n.edges[d.e as usize];
        let c = ed.class;
        let (inner, outer) = (c.corridor(), ground::viaduct_half(c));
        let sec = |s: f32| {
            let (p, dir) = ed.at(s);
            Sec { p, l: left(dir), y: gr.profile(n, d.e, s), s }
        };
        let land = |s: f32| {
            let m = sec(s);
            [-outer, 0.0, outer].iter().map(|o| ground::land(m.p[0] + m.l[0] * o, m.p[1] + m.l[1] * o)).fold(f32::MAX, f32::min)
        };
        let piers = viaduct_piers(d);
        // a brick face from `a` to `b` (across or along), foot and head at each end, the bond
        // running on in world space so that the pieces meet
        let face = |g: &mut Gen, a: V3, b: V3, ha: f32, hb: f32, ua: f32, ub: f32| {
            let q = [a, b, v3(b.x, hb, b.z), v3(a.x, ha, a.z)];
            g.p.tex(T_BRICK).quad2(q, [(ua, -a.y / tv), (ub, -b.y / tv), (ub, -hb / tv), (ua, -ha / tv)]);
        };
        let at = |m: &Sec, o: f32, y: f32| v3(m.p[0] + m.l[0] * o, y, m.p[1] + m.l[1] * o);
        for w in piers.windows(2) {
            // the bay between two piers (or a pier and an abutment)
            let (b0, b1) = (w[0], w[1]);
            let mid = sec((b0 + b1) * 0.5);
            if !inside(x0, z0, mid.p) {
                continue;
            }
            let first = b0 <= d.s - d.half + 0.01;
            let last = b1 >= d.s + d.half - 0.01;
            let (a0, a1) = (b0 + if first { 0.0 } else { VIADUCT_PIER }, b1 - if last { 0.0 } else { VIADUCT_PIER });
            let low = land(b0).min(land(b1)).min(land((b0 + b1) * 0.5));
            let top = mid.y - ground::DECK_DEPTH - 0.9;
            let half = (a1 - a0) * 0.5;
            let rise = half.min(top - low - 2.0);
            let steps = 12;
            let ss: Vec<f32> = (0..=steps).map(|k| a0 + (a1 - a0) * k as f32 / steps as f32).collect();
            let arch = |s: f32| {
                if rise < 1.0 {
                    // the land comes up under the deck: solid to below the ground
                    return land(s) - 1.0;
                }
                let t = ((s - (a0 + a1) * 0.5) / half).clamp(-1.0, 1.0);
                let m = sec(s);
                m.y - ground::DECK_DEPTH - 0.9 - rise * (1.0 - (1.0 - t * t).max(0.0).sqrt())
            };
            for k in 0..steps {
                let (sa, sb) = (sec(ss[k]), sec(ss[k + 1]));
                let (ya, yb) = (arch(ss[k]), arch(ss[k + 1]));
                for side in [-1.0f32, 1.0] {
                    // the spandrel and the parapet over it, in one face
                    face(g, at(&sa, side * outer, ya), at(&sb, side * outer, yb), sa.y + ground::PARAPET_H, sb.y + ground::PARAPET_H, ss[k] / tu, ss[k + 1] / tu);
                }
                if rise >= 1.0 {
                    // the arch's underside
                    let q = [at(&sa, -outer, ya), at(&sa, outer, ya), at(&sb, outer, yb), at(&sb, -outer, yb)];
                    g.p.tex(T_BRICK).quad2(q, [(-outer / tu, ss[k] / tv), (outer / tu, ss[k] / tv), (outer / tu, ss[k + 1] / tv), (-outer / tu, ss[k + 1] / tv)]);
                }
            }
            // the inside of the parapets, the coping on them and a string course under it
            let (sa, sb) = (sec(a0 - if first { 0.0 } else { VIADUCT_PIER }), sec(a1 + if last { 0.0 } else { VIADUCT_PIER }));
            for side in [-1.0f32, 1.0] {
                face(g, at(&sa, side * inner, sa.y), at(&sb, side * inner, sb.y), sa.y + ground::PARAPET_H, sb.y + ground::PARAPET_H, sa.s / tu, sb.s / tu);
                let (o0, o1) = ((side * (inner - 0.06)).min(side * (outer + 0.06)), (side * (inner - 0.06)).max(side * (outer + 0.06)));
                g.ribbon(T_CONCRETE, &sa, &sb, o0, o1, ground::PARAPET_H + 0.12);
                for o in [o0, o1] {
                    let q = [at(&sa, o, sa.y + ground::PARAPET_H), at(&sb, o, sb.y + ground::PARAPET_H), at(&sb, o, sb.y + ground::PARAPET_H + 0.12), at(&sa, o, sa.y + ground::PARAPET_H + 0.12)];
                    g.p.col(0x8a8578).quad2(q, [(0.0, 0.0); 4]);
                }
                let o = side * (outer + 0.1);
                let q = [at(&sa, o, sa.y - 1.5), at(&sb, o, sb.y - 1.5), at(&sb, o, sb.y - 1.2), at(&sa, o, sa.y - 1.2)];
                g.p.col(0x8a8578).quad2(q, [(0.0, 0.0); 4]);
                // the parapet is solid
                let m = sec((sa.s + sb.s) * 0.5);
                let dir = [-m.l[1], m.l[0]];
                let cpt = add(m.p, mul(m.l, side * (inner + ground::PARAPET * 0.5)));
                g.c.obbs.push(Obb { cx: cpt[0], cz: cpt[1], ax: dir[0], az: dir[1], hx: (sb.s - sa.s) * 0.5 + 0.05, hz: ground::PARAPET * 0.5 + 0.05, h: m.y + ground::PARAPET_H + 0.12, los: false });
            }
            if rise < 1.0 {
                // filled: nobody goes under it
                let dir = [-mid.l[1], mid.l[0]];
                g.c.obbs.push(Obb { cx: mid.p[0], cz: mid.p[1], ax: dir[0], az: dir[1], hx: (b1 - b0) * 0.5, hz: outer, h: mid.y - 0.3, los: true });
            }
            // a lamp every other bay, the sides in turn
            let bay = ((b0 - (d.s - d.half)) / VIADUCT_BAY).round() as i32;
            if bay % 2 == 0 {
                let side = if bay % 4 == 0 { 1.0 } else { -1.0 };
                let p = add(mid.p, mul(mid.l, side * (inner - 0.35)));
                g.lamp(p[0], p[1]);
            }
        }
        // the piers, down to footings in the land
        for &s in &piers[1..piers.len() - 1] {
            let m = sec(s);
            if !inside(x0, z0, m.p) {
                continue;
            }
            let foot = land(s - VIADUCT_PIER).min(land(s + VIADUCT_PIER)) - 1.0;
            let spring = m.y - ground::DECK_DEPTH - 2.0;
            if foot > spring - 1.0 {
                continue;
            }
            let (pa, pb) = (sec(s - VIADUCT_PIER), sec(s + VIADUCT_PIER));
            for side in [-1.0f32, 1.0] {
                face(g, at(&pa, side * outer, foot), at(&pb, side * outer, foot), pa.y - 1.0, pb.y - 1.0, pa.s / tu, pb.s / tu);
            }
            for e in [&pa, &pb] {
                face(g, at(e, -outer, foot), at(e, outer, foot), spring, spring, -outer / tu, outer / tu);
            }
            // a stone band where the arches spring, and the footing
            for (y, out) in [(spring - 0.2, 0.15), (foot + 1.0, 0.3)] {
                let q = |o: f32, e: &Sec| at(e, o, y);
                let (a, b) = (outer + out, VIADUCT_PIER + out);
                let corners = [q(-a, &sec(s - b)), q(a, &sec(s - b)), q(a, &sec(s + b)), q(-a, &sec(s + b))];
                g.p.col(0x8a8578).quad2(corners, [(0.0, 0.0); 4]);
            }
            let dir = [-m.l[1], m.l[0]];
            g.c.obbs.push(Obb { cx: m.p[0], cz: m.p[1], ax: dir[0], az: dir[1], hx: VIADUCT_PIER, hz: outer, h: m.y - 0.3, los: true });
        }
    }
}

/// Rise of one step of a footpath that climbs (`path_surface`).
const PATH_RISE: f32 = 0.12;

/// A footpath between two cross-sections: flags with a stone edging each side, and wherever it
/// climbs, steps: every tread level, at the ground's height rounded up to a whole number of
/// risers, so that a gentle slope is long treads with a step every few metres and a steep one a
/// flight (with a low stone wall each side where it is steeper than one in twelve). The treads
/// are worked out from the height alone, so they meet across sections and tiles.
fn path_surface(g: &mut Gen, a: &Sec, b: &Sec, half: f32) {
    let len = dist(a.p, b.p);
    let dy = b.y - a.y;
    for s in [-1.0f32, 1.0] {
        g.ribbon(T_CONCRETE, a, b, (s * half).min(s * (half + 0.25)), (s * half).max(s * (half + 0.25)), SKIN + 0.04);
    }
    if len < 0.05 || (dy / len).abs() < 1.0 / 60.0 {
        g.ribbon(T_PAVE, a, b, -half, half, SKIN);
        return;
    }
    // where the ground crosses a whole number of risers: a riser there, a level tread between
    let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
    let mut cuts = vec![0.0f32];
    let mut m = (lo / PATH_RISE).floor() + 1.0;
    while m * PATH_RISE < hi {
        cuts.push((m * PATH_RISE - a.y) / dy);
        m += 1.0;
    }
    cuts.push(1.0);
    cuts.sort_by(|x, y| x.total_cmp(y));
    for w in cuts.windows(2) {
        let (sa, sb) = (lerp_sec(a, b, w[0]), lerp_sec(a, b, w[1]));
        let top = (((sa.y + sb.y) * 0.5) / PATH_RISE).ceil() * PATH_RISE;
        g.ribbon(T_PAVE, &Sec { y: top, ..sa }, &Sec { y: top, ..sb }, -half, half, SKIN);
        // the tread's ends, down to the edging
        for o in [-half, half] {
            let (pa, pb) = (add(sa.p, mul(sa.l, o)), add(sb.p, mul(sb.l, o)));
            g.upright(T_CONCRETE, pa, pb, (sa.y + SKIN, sb.y + SKIN), (top + SKIN, top + SKIN));
        }
    }
    for c in &cuts[1..cuts.len() - 1] {
        let s = lerp_sec(a, b, *c);
        let y = (s.y / PATH_RISE).round() * PATH_RISE;
        let (pl, pr) = (add(s.p, mul(s.l, half)), add(s.p, mul(s.l, -half)));
        g.upright(T_CONCRETE, pl, pr, (y + SKIN - 0.02, y + SKIN - 0.02), (y + PATH_RISE + SKIN, y + PATH_RISE + SKIN));
    }
    if (dy / len).abs() < 1.0 / 12.0 {
        return;
    }
    // the walls up a flight
    for s in [-1.0f32, 1.0] {
        let o = s * (half + 0.4);
        let (pa, pb) = (add(a.p, mul(a.l, o)), add(b.p, mul(b.l, o)));
        g.upright(T_STONE, pa, pb, (a.y - 0.3, b.y - 0.3), (a.y + 0.7, b.y + 0.7));
        let (qa, qb) = (add(a.p, mul(a.l, s * (half + 0.15))), add(b.p, mul(b.l, s * (half + 0.15))));
        g.upright(T_STONE, qa, qb, (a.y - 0.3, b.y - 0.3), (a.y + 0.7, b.y + 0.7));
        g.ribbon(T_STONE, &Sec { y: a.y + 0.7, ..*a }, &Sec { y: b.y + 0.7, ..*b }, (s * (half + 0.15)).min(s * (half + 0.4)), (s * (half + 0.15)).max(s * (half + 0.4)), 0.0);
    }
}

/// A path over a hill as walkers had worn it by the late 1990s: no flags or edging, a wide scar
/// of bare grit and peat graded with the path, with braids worn beside it where it is steep
/// (where walkers stepped off onto the grass); with `steps`, rough sandstone steps set into it
/// wherever it climbs (the old steps up The Quarry's summit ridge), their risers ragged.
fn hill_path_surface(g: &mut Gen, a: &Sec, b: &Sec, half: f32, steps: bool) {
    let len = dist(a.p, b.p);
    let dy = b.y - a.y;
    let w = half * 1.6;
    g.ribbon(T_SCAR, a, b, -w, w, SKIN);
    let steep = len > 0.05 && (dy / len).abs() > 0.12;
    // the braids: worn strips beside it, coming and going
    let hb = hash((a.p[0] * 0.5) as i32, (a.p[1] * 0.5) as i32, 961);
    if steep || hb % 3 == 0 {
        for s in [-1.0f32, 1.0] {
            if (hb >> (if s > 0.0 { 4 } else { 8 })) % 3 != 0 {
                let o = w + 0.6 + ((hb >> 12) % 4) as f32 * 0.3;
                g.ribbon(T_SCAR, a, b, (s * o).min(s * (o + 0.8)), (s * o).max(s * (o + 0.8)), SKIN * 0.5);
            }
        }
    }
    if !steps || len < 0.05 || (dy / len).abs() < 1.0 / 30.0 {
        return;
    }
    // risers about every 0.25 m of climb, the treads between them level, a sandstone face to
    // each riser and its ends ragged
    const RISE: f32 = 0.25;
    let (lo, hi) = (a.y.min(b.y), a.y.max(b.y));
    let mut m = (lo / RISE).floor() + 1.0;
    while m * RISE < hi {
        let t = (m * RISE - a.y) / dy;
        let sc = lerp_sec(a, b, t);
        let y = (sc.y / RISE).round() * RISE;
        let r = hash(m as i32, 5, 962);
        let (o0, o1) = (-half * (0.8 + (r % 5) as f32 * 0.1), half * (0.8 + ((r >> 4) % 5) as f32 * 0.1));
        let (pl, pr) = (add(sc.p, mul(sc.l, o1)), add(sc.p, mul(sc.l, o0)));
        g.upright(T_CRAG, pl, pr, (y + SKIN - 0.3, y + SKIN - 0.3), (y + SKIN + 0.09, y + SKIN + 0.09));
        m += 1.0;
    }
}

fn lerp_sec(a: &Sec, b: &Sec, t: f32) -> Sec {
    Sec { p: lerp(a.p, b.p, t), l: a.l, y: a.y + (b.y - a.y) * t, s: 0.0 }
}

// ---------------------------------------------------------------------------------------------
// Buildings
// ---------------------------------------------------------------------------------------------

/// A seafront guest house, one bay of a row.
fn guest_house(g: &mut Gen, f: &F, flip: bool, arcade: Option<usize>) {
    let (w, d, h) = (6.0, 10.0, 8.4);
    let base = g.level(f, 0.0, 0.0, w, d);
    g.lifted(base, |g| {
        match arcade {
            Some(k) => {
                let (slot, gh) = [(F_ARCADE, 4.2), (F_BINGO, 4.2), (F_SHOP_CHIPPY, 3.6), (F_KEBAB, 3.6)][k % 4];
                g.fac(f, slot, (w, 0.0), (0.0, 0.0), 0.0, gh, false);
                g.fac(f, F_SHOP_UP_A, (w, 0.0), (0.0, 0.0), gh, h, false);
            }
            None => g.fac(f, if flip { F_GUEST_A } else { F_GUEST_B }, (w, 0.0), (0.0, 0.0), 0.0, h, flip),
        }
        g.fac(f, F_SHOP_UP_B, (0.0, d), (w, d), 5.4, h, false);
        g.wall(f, T_BRICK, (0.0, d), (w, d), 0.0, 5.4);
        g.wall(f, T_BRICK, (0.0, 0.0), (0.0, d), 0.0, h);
        g.wall(f, T_BRICK, (w, d), (w, 0.0), 0.0, h);
        g.gable_roof(f, T_SLATE, T_BRICK, 0.0, 0.0, w, d, h, 3.0, 0.3);
        if flip {
            g.chimney(f, 0.8, 4.0, h + 2.0, h + 4.2, T_BRICK);
        }
        g.coll(f, 0.0, 0.0, w, d, h + 3.0, true);
    });
}

/// How far back (local z, from the front) the walled yard behind a plot's building runs, if it
/// has one: a terraced house's or cottage's (the back wall at 14 m, `terrace_row`), or a shop's
/// with room for one.
fn yard_back(p: &roads::Plot) -> Option<f32> {
    match p.kind {
        PlotKind::Terrace | PlotKind::Cottage => Some(14.0),
        PlotKind::Shop if p.d > 13.0 => Some(p.d - 0.2),
        _ => None,
    }
}

/// The plots on either side of plot `i` in its row, standing square with it: the one whose
/// front corner meets its left end (local x = 0) and the one at its right end (local x = w).
/// Back yards use them to share one wall between two neighbours, and to close the end of a row.
fn row_neighbours(n: &Net, i: u32) -> (Option<&roads::Plot>, Option<&roads::Plot>) {
    let p = &n.plots[i as usize];
    let c = p.corners();
    // (corners 1 and 0 are the front ends at local x = 0 and x = w)
    let (l, r) = (c[1], c[0]);
    let (mut left, mut right) = (None, None);
    for k in n.plots_in(p.x - 50.0, p.z - 50.0, p.x + 50.0, p.z + 50.0) {
        let o = &n.plots[k as usize];
        if k == i || o.nx * p.nx + o.nz * p.nz < 0.995 {
            continue;
        }
        let oc = o.corners();
        if dist(oc[0], l) < 0.3 {
            left = Some(o);
        }
        if dist(oc[1], r) < 0.3 {
            right = Some(o);
        }
    }
    (left, right)
}

/// What `terrace_row` and the shop yard need from the neighbours: how far back this plot's
/// left yard wall must run (to the back of the deeper of the two yards it divides), and
/// whether the plot must close its own right side (no yard beside it to do so).
fn yard_ends(n: &Net, i: u32, back: f32) -> (f32, bool) {
    let (l, r) = row_neighbours(n, i);
    (l.and_then(yard_back).map_or(back, |b| b.max(back)), r.and_then(yard_back).is_none())
}

/// The shop front of a one-bay shop plot: the next of its row's list (`shopfronts::shop_list`:
/// the High Street's, the town centre's and Kiln Garth's, or the estates') after its left-hand
/// neighbour's, counted from the first shop of its row (`row_neighbours`), where the list starts
/// at a point of the row's own, so that a High Street of single shops never puts the same front
/// twice side by side (each drew its own at random, and the bus station parade read KEBAB KING,
/// KEBAB KING).
/// (A shop's left-hand neighbour is any shop plot facing the same way whose front's right-hand
/// end is within a couple of metres of this one's left-hand end: rows where the plots' corners
/// do not quite meet, at a bend or a short gap, were counted as two rows, each started at a
/// point of its own, and could put the same front twice side by side, V43.)
fn row_shop(n: &Net, i: u32) -> usize {
    let left_shop = |i: u32| -> Option<u32> {
        let p = &n.plots[i as usize];
        let l = p.corners()[1];
        n.plots_in(p.x - 50.0, p.z - 50.0, p.x + 50.0, p.z + 50.0)
            .into_iter()
            .filter(|&k| k != i && n.plots[k as usize].kind == PlotKind::Shop && n.plots[k as usize].nx * p.nx + n.plots[k as usize].nz * p.nz > 0.95)
            .map(|k| (k, dist(n.plots[k as usize].corners()[0], l)))
            .filter(|(_, d)| *d < 2.5)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(k, _)| k)
    };
    let (mut first, mut along) = (i, 0usize);
    while along < 64 {
        let Some(l) = left_shop(first) else { break };
        first = l;
        along += 1;
    }
    let p = &n.plots[first as usize];
    let road = n.names.get(n.edges[p.edge as usize].name as usize).map_or("", |s| s.as_str());
    let list = super::shopfronts::shop_list(road, n.layout.districts.get(p.district as usize));
    list[(along + hash(n.plot_key(first), 41, 6) as usize) % list.len()]
}

fn build_plot(g: &mut Gen, n: &Net, i: u32) {
    let p = &n.plots[i as usize];
    g.rng = Rng(hash(n.plot_key(i), 77, 5));
    let (ez, ex) = ((p.nx, p.nz), (p.nz, -p.nx));
    // the frame's origin at the left end of the frontage, `inset` metres back from the pavement
    let frame = |inset: f32| F::free(p.x - ex.0 * p.w * 0.5 + ez.0 * inset, p.z - ex.1 * p.w * 0.5 + ez.1 * inset, ex.0, ex.1);
    let he = hash(n.ekey(p.edge), 3, 78);
    match p.kind {
        PlotKind::Terrace | PlotKind::Cottage => {
            let garden = terrace_garden(n, i);
            if garden > 0.0 {
                // a little front garden to the path: a low wall with a gap for the gate, the
                // wall between it and the next, grass and a flagged path to the door
                let f = frame(0.0);
                let gate = if n.plot_key(i) % 2 == 0 { (3.3, 4.3) } else { (0.5, 1.5) };
                g.boundary(&f, 0, 0.0, 0.15, gate.0, 0.15, true);
                g.boundary(&f, 0, gate.1, 0.15, 4.8, 0.15, true);
                g.boundary(&f, 0, 0.11, 0.15, 0.11, garden, true);
                g.top(&f, T_GRASS, 0.25, 0.3, 4.8, garden, 0.04);
                g.top(&f, T_PAVE, gate.0, 0.25, gate.1, garden, 0.06);
            }
            // (yard_ends measures from the plot's front; the row's frame starts behind the garden)
            let (left_to, close) = yard_ends(n, i, 14.0);
            g.terrace_row(&frame(garden), 1, 6.0 - garden, (left_to - garden, close))
        }
        PlotKind::Semi | PlotKind::Detached | PlotKind::Row => {
            let f = frame(5.3);
            let houses = if p.kind == PlotKind::Row { (p.w / 6.0).round() as usize } else { 2 };
            g.council_block(&f, 0.0, p.d - 5.3 - 7.5 - 0.6, houses);
            // a drive beside it, and as often as not a car on it
            if p.kind == PlotKind::Semi {
                g.top(&f, T_CONCRETE, 12.1, -5.3, 14.2, 7.4, 0.13);
                if g.rng.chance(0.3) {
                    let (px, pz) = f.p(13.15, 2.0);
                    g.c.parked.push((px, pz, f.heading()));
                }
            }
        }
        PlotKind::Garages => g.garages(&frame(0.5), 6),
        PlotKind::Shop => {
            // in the town centre two or three floors of flats over the shop, elsewhere one or
            // two; behind it a yard walled in brick with a coal house at the bottom
            let centre = n.layout.districts.get(p.district as usize).is_some_and(|d| d.pattern == Pattern::Centre);
            let uppers = if centre { 2 + (hash(n.plot_key(i), 5, 88) % 3 == 0) as usize } else { 1 + (he % 2) as usize };
            let f = frame(0.0);
            g.parade(&f, 1, uppers, Some(row_shop(n, i)), &super::shopfronts::ESTATE_SHOPS);
            if let Some(zb) = yard_back(p) {
                // the yard: its own wall on the left (to the back of the deeper of it and the
                // yard beside it), the right one the neighbour's unless it ends the row, the back
                // wall butting into both; the coal house built into the back corner against the
                // walls, under a concrete lid with felt on it, and solid
                let (left_to, right) = yard_ends(n, i, zb);
                let w = 6.0;
                let t = 0.11;
                g.top(&f, T_CONCRETE, t, 10.0, w - t, zb - t, 0.12);
                g.yard_wall(&f, (0.0, 10.0), (0.0, left_to + t), 1.9);
                if right {
                    g.yard_wall(&f, (w, 10.0), (w, zb + t), 1.9);
                }
                g.yard_wall(&f, (t, zb), (w - t, zb), 1.9);
                let (cx0, cz0, cx1, cz1) = (3.6, zb - t - 2.2, w - t, zb - t);
                let b = g.level(&f, cx0, cz0, cx1, cz1);
                g.lifted(b, |g| {
                    g.boxw(&f, T_BRICK, cx0, cz0, cx1, cz1, 0.0, 2.1);
                    g.cbox(&f, 0x8d8a82, cx0 - 0.08, cz0 - 0.08, cx1 + t, cz1 + t, 2.1, 2.2);
                    g.slab(&f, T_FELT, cx0 - 0.06, cz0 - 0.06, cx1 + t - 0.02, cz1 + t - 0.02, 2.205);
                    // its door on the yard
                    g.cbox(&f, 0x3a3530, cx0 + 0.3, cz0 - 0.02, cx0 + 1.1, cz0, 0.0, 1.85);
                    g.coll(&f, cx0, cz0, cx1, cz1, 2.2, true);
                });
            }
        }
        PlotKind::Guest => {
            let arcade = n.layout.place("Amusements").filter(|a| (a.x - p.x).hypot(a.z - p.z) < 70.0).map(|_| n.plot_key(i).rem_euclid(4) as usize);
            guest_house(g, &frame(0.0), p.run % 2 == 0, arcade);
        }
        PlotKind::Shed => g.shed(&frame(6.0), 2, 20.0, true),
        PlotKind::Flats => match flats_on(n, i) {
            Flats::Tower(floors) => g.tower(&frame(FLATS_TOWER.0).shift(FLATS_TOWER.1), floors),
            Flats::Deck(floors) => g.deck_flats(&frame(FLATS_DECK.0).shift(FLATS_DECK.1), 4, floors),
        },
        PlotKind::Place => build_site(g, n, p.place as usize),
    }
}

/// How far a terraced house stands back from its plot's front: on a footpath behind a little
/// front garden, on a street at the back of the pavement.
fn terrace_garden(n: &Net, i: u32) -> f32 {
    let p = &n.plots[i as usize];
    if n.edges.get(p.edge as usize).is_some_and(|e| e.class == Class::Path) { 2.2 } else { 0.0 }
}

/// What stands on a plot of flats: a point block of so many floors, or a deck-access slab.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Flats {
    Tower(usize),
    Deck(usize),
}

/// (set back from the pavement, moved along the frontage) of a point block and of a deck-access
/// slab on their plot, as `build_plot` places them and `far_tile` stands in for them.
const FLATS_TOWER: (f32, f32) = (8.0, 3.0);
const FLATS_DECK: (f32, f32) = (10.0, 1.0);

/// Which flats a plot of flats has (by hash, so the tile and its far stand-in agree).
fn flats_on(n: &Net, i: u32) -> Flats {
    let he = hash(n.ekey(n.plots[i as usize].edge), 3, 78);
    if he % 5 < 3 {
        Flats::Tower(9 + (hash(n.plot_key(i), 1, 79) % 8) as usize)
    } else {
        Flats::Deck(3 + (he % 2) as usize)
    }
}

impl F {
    /// The same frame moved `dx` along its front.
    fn shift(&self, dx: f32) -> F {
        let (ox, oz) = self.p(dx, 0.0);
        F { ox, oz, ..*self }
    }
}

/// The landmark on a named place's site: the lattice town's builders, on a square of its own.
fn build_site(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    g.rng = Rng(hash(n.place_key(k), 91, 6));
    let (cx, cz) = (pl.x, pl.z);
    // the site's frame: its front, at local z = -32, looks along `face` (square to the map for
    // the kinds whose builders want that, at any angle for the rest: `layout::free_site`)
    let f = F::facing(cx, cz, pl.face);
    let rot = if pl.face[1] < -0.5 {
        0
    } else if pl.face[1] > 0.5 {
        1
    } else if pl.face[0] < 0.0 {
        2
    } else {
        3
    };
    // the paved square the builders expect a block to be, with its kerb, laid once the builder
    // has put down its own surfaces and round them (not the station's: its site is railway
    // land, grass but for the forecourt it lays itself)
    if !site_unpaved(&pl.kind) {
        g.site = Some(super::sitepave::SiteClip::new(roads::net(), pl));
    }
    match (pl.kind.as_str(), crate::plan::kind_of(&pl.kind)) {
        ("supermarket", _) => supermarket(g, &f, &pl.name),
        ("power", _) => {
            g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
            super::works::power_station(g, cx, cz, pl.face);
        }
        ("gasworks", _) => {
            g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
            super::works::gas_works(g, cx, cz, pl.face);
        }
        ("warehouse", _) => {
            g.top(&WORLD, T_CONCRETE, cx - 30.0, cz - 30.0, cx + 30.0, cz + 30.0, 0.115);
            g.shed(&F::new(cx - 24.0, cz - 20.0, rot), 4, 26.0, true);
            for (a, b) in [((-30.0, -30.0), (30.0, -30.0)), ((30.0, -30.0), (30.0, 30.0)), ((-30.0, 30.0), (-30.0, -30.0))] {
                g.railing(&F::new(cx, cz, 0), a, b, 2.2, true);
            }
        }
        // the gatehouse forward of the perimeter wall, its arch and gates to the road
        ("prison", _) => super::gatehouse::gatehouse(g, &f),
        ("station", _) => station::station(g, n, pl),
        (_, Some(kind)) => places::build(g, &Landmark { kind, ci: g.ci, cj: g.cj, rot, name: pl.name.clone() }, &f),
        _ => {}
    }
    if pl.kind == "school" {
        // guard railing outside the gate (`places::school` leaves it open at local x -21..-15)
        let (gx, gz) = f.p(-18.0, -31.0);
        super::furniture::school(g, n, [gx, gz]);
    }
    if let Some(sc) = g.site.take() {
        g.pave_site(sc);
    }
}

/// The paving of a named place's site, in its frame (`F::facing` its point and face, the front
/// at local z = -half), before its builder lays anything on it: the convex pieces it is paved
/// in and the kerbs round them. The whole square and its four sides where it is clear of every
/// road; where a street laid out round it still crosses its edge (it could be moved nowhere
/// clear, `layout::resite`), the part of it off every road and its pavement, cut along the back
/// of the pavement (`sitepave`), kerbed only where it meets the land.
pub(crate) fn site_paving(n: &'static Net, pl: &roads::layout::Place) -> (Vec<Vec<(f32, f32)>>, Vec<((f32, f32), (f32, f32))>) {
    let sc = super::sitepave::SiteClip::new(n, pl);
    (sc.paving(), sc.kerbs())
}

/// How far a site's paving may come onto the back of a pavement (`site_paving`).
pub(crate) const SITE_SLACK: f32 = 0.3;

/// Is a named place's site left as the land it is on (and walked at ground level), not paved?
fn site_unpaved(kind: &str) -> bool {
    kind == "station"
}

/// Things that stand at a named point without taking a site: the wagon on the green, the mast,
/// the fair, horses, the coursing.
fn build_spot(g: &mut Gen, n: &Net, k: usize) {
    let pl = &n.layout.places[k];
    g.rng = Rng(hash(n.place_key(k), 92, 6));
    let (x, z) = (pl.x, pl.z);
    match pl.kind.as_str() {
        "camp" => {
            g.vardo(x - 20.0, z - 16.0);
            g.horse(HorseSpot { x: x + 19.0, z: z - 20.0, yaw: 4.1, coat: 2, marks: crate::coats::Marks::NONE, scale: 0.94, roam: 0.0, home: false, mare: true });
        }
        "mast" => places::moor_top(g, Kind::Mast, x, z),
        "trig" => places::moor_top(g, Kind::Trig, x, z),
        "enginehouse" => places::moor_top(g, Kind::EngineHouse, x, z),
        "fair" => places::fair(g, x, z),
        "horses" => {
            for k in 0..3 {
                let a = k as f32 * 2.1 + 0.4;
                g.loose_horse(x + a.cos() * 12.0, z + a.sin() * 12.0, 9.0);
            }
        }
        "coursing" => {
            g.c.coursing.push(CourseSpot { x, z: z + 24.0, yaw: PI, len: 54.0, half: 24.0 });
            for (dx, dz) in crate::animals::COURSE_MEN {
                let (mx, mz) = (x + dx, z + 24.0 + dz);
                g.c.colliders.push(Collider { min_x: mx - 0.3, max_x: mx + 0.3, min_z: mz - 0.3, max_z: mz + 0.3, h: ground_y(mx, mz) + 1.8, los: false });
            }
        }
        "green" => {
            if hash(n.place_key(k), 4, 93) % 2 == 0 {
                g.tethered(x + 6.0, z - 4.0);
            }
        }
        // the farmstead round the yard, whose open side looks at the farm's road
        // (`layout::farm_yard`): `town/farm.rs`
        "farm" => super::farm::farm(g, n, k),
        "harbour" => {
            // the cobles drawn up on the quay, keels on the setts, with their pots stacked by
            for k in 0..3 {
                let (cx, cz) = (x - 14.0 + k as f32 * 9.0, z + 4.0 + (k % 2) as f32 * 2.0);
                let (sheer, hull) = [(0x2f6b8a, 0xd8d2c0), (0xb83a2a, 0x2f4f6a), (0x3a7a4a, 0xe0d8c4)][k];
                water::beached(g, cx, cz, 1.2 + k as f32 * 0.15, 0.06, sheer, hull);
                water::pots(g, cx + 3.0, cz - 3.5, 3 + k);
            }
        }
        "hide" => super::camp::camp(g, n, k),
        "phonebox" => phone_kiosk(g, x, z, pl.face),
        "gate" => gateposts(g, n, x, z, pl.face),
        "folly" => places::folly(g, x, z, folly_face(n, x, z)),
        "prison" => {
            // the gate lodge on the road side of its wall
            let f = F::new(x - 44.0, z - 16.0, 2);
            g.boxw(&f, T_PRISON_STONE, 0.0, 0.0, 32.0, 8.0, 0.0, 7.0);
            g.slab(&f, T_FELT, 0.0, 0.0, 32.0, 8.0, 7.0);
            g.cbox(&f, 0x2c3a44, 13.0, -0.1, 19.0, 0.2, 0.0, 4.2);
            g.gcoll(&f, 0.0, 0.0, 32.0, 8.0, 7.0, true);
        }
        _ => {}
    }
}

/// Which way a folly's front (its doorway) looks: down its hill, away from the summit.
fn folly_face(n: &Net, x: f32, z: f32) -> P {
    n.layout.hills.iter().min_by(|a, b| a.polar([x, z]).0.total_cmp(&b.polar([x, z]).0)).map_or([-1.0, 0.0], |h| unit(sub([x, z], h.c)))
}

/// A red telephone kiosk at the back of the pavement, its door to the road (`face`), lit inside
/// after dark.
fn phone_kiosk(g: &mut Gen, x: f32, z: f32, face: P) {
    let base = ground_y(x, z) + PAVE_Y;
    let yaw = face[0].atan2(face[1]);
    g.lifted(base, |g| {
        // the model has real glass and a ceiling lamp of its own; the light it throws:
        g.model0(PropModel::PhoneBox, x, z, yaw);
        g.p.lights.push(crate::gfx::Light { kind: crate::gfx::LightKind::Spill, pos: v3(x, 2.0, z), dir: v3(face[0], -0.4, face[1]), color: 0xfff0d0, power: 0.35 });
        g.c.colliders.push(Collider { min_x: x - 0.48, max_x: x + 0.48, min_z: z - 0.48, max_z: z + 0.48, h: 2.5, los: false });
    });
}

/// Half the distance between the gateposts of a lane: its carriageway and a little.
fn gate_half(n: &Net, x: f32, z: f32) -> f32 {
    n.nearest(x, z, 6.0).map_or(2.0, |h| n.edges[h.edge as usize].class.half() + 0.9)
}

/// The gateposts where a lane leaves the road: two stone pillars either side of it and a few
/// yards of dry-stone wall running off each along the road (the place's point is on the lane,
/// `face` the way on).
fn gateposts(g: &mut Gen, n: &Net, x: f32, z: f32, face: P) {
    let half = gate_half(n, x, z);
    let l = left(face);
    let turn = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), -face[1].atan2(face[0])).to_homogeneous();
    for side in [-1.0f32, 1.0] {
        let (px, pz) = (x + l[0] * side * half, z + l[1] * side * half);
        let gy = ground_y(px, pz);
        g.p.col(0x77736a).cuboid_m(&(tr(px, gy + 0.75, pz) * turn), v3(0.5, 1.5, 0.5), (1.0, 1.0, 1.0));
        g.p.col(0x8a857a).cuboid_m(&(tr(px, gy + 1.55, pz) * turn), v3(0.62, 0.12, 0.62), (1.0, 1.0, 1.0));
        g.c.obbs.push(Obb { cx: px, cz: pz, ax: face[0], az: face[1], hx: 0.26, hz: 0.26, h: gy + 1.6, los: false });
        // the wall off it, along the road
        let o = add([px, pz], mul(l, side * 0.3));
        let f = F::free(o[0], o[1], l[0] * side, l[1] * side);
        g.boundary(&f, 5, 0.0, 0.0, 7.0, 0.0, true);
    }
}

/// Cobs tethered on the verges of the country lanes, here and there: where each stands and the
/// way to the lane from it.
pub fn verge_horses() -> &'static Vec<(P, P)> {
    static V: std::sync::OnceLock<Vec<(P, P)>> = std::sync::OnceLock::new();
    V.get_or_init(|| {
        let n = roads::net();
        let mut v = vec![];
        for (e, ed) in n.edges.iter().enumerate() {
            let h = hash(n.ekey(e as u32), 7, 65);
            if ed.class != Class::Lane || ed.len < 120.0 || h % 6 != 0 {
                continue;
            }
            let side = if (h >> 8) % 2 == 0 { 1.0 } else { -1.0 };
            let sp = roads::spots::Spot { e: e as u32, s: ed.len * 0.5, side };
            let p = n.out(sp, ed.class.half() + ed.class.verge().max(1.2) + 0.9);
            if n.layout.land(p) != Use2::Country {
                continue;
            }
            v.push((p, unit(sub(n.out(sp, 0.0), p))));
        }
        v
    })
}

/// What an open space has in the part of it that is in this tile.
fn areas(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    let lay = &n.layout;
    for (ai, a) in lay.areas.iter().enumerate() {
        if a.bb.2 < x0 || a.bb.0 > x0 + CELL || a.bb.3 < z0 || a.bb.1 > z0 + CELL {
            continue;
        }
        let kind = a.kind.as_str();
        // the boundary: railings round a park, a wall round the prison, a hedge round a pasture
        let m = a.poly.len();
        for k in 0..m {
            let (p, q) = (a.poly[k], a.poly[(k + 1) % m]);
            let len = dist(p, q);
            let d = unit(sub(q, p));
            let pieces = (len / 8.0).ceil().max(1.0) as usize;
            let span = |i: usize| (len * i as f32 / pieces as f32, len * (i + 1) as f32 / pieces as f32);
            // a gap in the middle of each side (the docks' fence has only its gates, where
            // the roads go through, and none along the quay's edge)
            // (and none across a road or a path: the whole piece is looked along, not only
            // its middle, or a footpath crossing a park meets the railings)
            let gap = |i: usize| {
                let (s0, s1) = span(i);
                (pieces > 2 && i == pieces / 2 && kind != "docks") || (0..=8).any(|k| !off_road(n, add(p, mul(d, s0 + (s1 - s0) * k as f32 / 8.0)), 0.4))
            };
            for i in 0..pieces {
                let (s0, s1) = span(i);
                let mid = add(p, mul(d, (s0 + s1) * 0.5));
                if !inside(x0, z0, mid) || gap(i) {
                    continue;
                }
                if kind == "docks" && [-3.0f32, 3.0].iter().any(|s| lay.area_at(add(mid, mul([-d[1], d[0]], *s))).is_some_and(|k| lay.areas[k].kind == "basin")) {
                    continue;
                }
                let o = add(p, mul(d, s0));
                let f = F::free(o[0], o[1], d[0], d[1]);
                match kind {
                    "park" | "green" | "field" => g.railing(&f, (0.0, 0.0), (s1 - s0, 0.0), 1.1, true),
                    "prison" => {
                        g.gwall(&f, T_PRISON_STONE, (0.0, 0.0), (s1 - s0, 0.0), 0.0, 5.5);
                        g.gwall(&f, T_PRISON_STONE, (s1 - s0, 0.3), (0.0, 0.3), 0.0, 5.5);
                        g.gcoll(&f, 0.0, 0.0, s1 - s0, 0.3, 5.5, true);
                    }
                    // a tidy hedge, rounded off where it stops for a gap (its corners overlap)
                    "pasture" | "fair" => g.hedgerow(&hedge::Line::tidy(p, q), s0, s1, (i == 0 || gap(i - 1), i + 1 == pieces || gap(i + 1))),
                    "paddock" => super::camp::post_and_rail(g, &f, s1 - s0),
                    "docks" => docks::chain_fence(g, &f, (0.0, 0.0), (s1 - s0, 0.0), 2.2, true),
                    _ => {}
                }
            }
        }
        let salt = 600 + ai as u32;
        match kind {
            "park" | "green" => scatter(x0, z0, 15.0, salt, |p, h| {
                // (not on a road a district's streets run across the open space: a bench stood
                // in Burnhope Grove's carriageway, `nothing_stands_in_a_carriageway`)
                if n.clearance(p, |_| true, |c| c.corridor()) < 1.0 {
                    return;
                }
                if lay.area_at(p) == Some(ai) && h % 100 < 34 && crate::roads::poly_dist(&a.poly, p) > 3.0 && !lay.places.iter().any(|pl| pl.kind == "camp" && (pl.x - p[0]).abs() < 34.0 && (pl.z - p[1]).abs() < 30.0) {
                    g.tree(p[0], p[1], 7.0 + (h % 5) as f32);
                } else if lay.area_at(p) == Some(ai) && h % 100 > 95 {
                    g.prop(PropKind::Bench, p[0], p[1], (h % 6) as f32, 0x4a3a2a);
                }
            }),
            // the two cell blocks of `BLENDSWAP_PRISON`, north and south of the gate lodge (in the
            // west wall), their fronts to the coast road
            "prison" if super::BLENDSWAP_PRISON => {
                let (cx, cz) = ((a.bb.0 + a.bb.2) * 0.5 + 2.0, (a.bb.1 + a.bb.3) * 0.5);
                for (x, z) in [(cx, cz - 38.0), (cx + 4.0, cz + 30.0)] {
                    if inside(x0, z0, [x, z]) {
                        g.prison_wing(x, z, 2);
                    }
                }
            }
            "prison" => scatter(x0, z0, 40.0, salt, |p, h| {
                if lay.area_at(p) == Some(ai) && crate::roads::poly_dist(&a.poly, p) > 22.0 {
                    // cell blocks
                    g.deck_flats(&F::new(p[0] - 14.0, p[1] - 4.0, (h % 2) as u8 * 2), 4, 4);
                }
            }),
            "carpark" => super::stadium::car_park(g, n, &a.poly, x0, z0),
            "docks" => scatter(x0, z0, 22.0, salt, |p, h| {
                // (none round Mallone's warehouse, which has its own: `town/docks.rs`)
                let near_shed = crate::docks::local(p[0], p[1]).is_some_and(|(lx, lz)| lx.abs() < 70.0 && lz.abs() < 50.0);
                if lay.area_at(p) == Some(ai) && crate::roads::poly_dist(&a.poly, p) > 6.0 && h % 100 < 55 && !near_shed {
                    // containers, some stacked
                    let cols = [0x7a2e22, 0x2b4a6a, 0x3d5a3a, 0x8a6a2a];
                    on_ground(g, p[0], p[1], |g| {
                        let n2 = 1 + (h >> 8) % 2;
                        for k in 0..n2 {
                            g.p.col(cols[((h >> (4 + k * 3)) % 4) as usize]).cuboid(v3(p[0], 1.3 + 2.6 * k as f32, p[1]), v3(12.0, 2.6, 2.5));
                        }
                        g.c.colliders.push(Collider { min_x: p[0] - 6.0, max_x: p[0] + 6.0, min_z: p[1] - 1.25, max_z: p[1] + 1.25, h: 2.6 * n2 as f32, los: true });
                    });
                }
            }),
            _ => {}
        }
    }
}

/// Within an allotments' site (and a metre round it): a field hedge does not run on through its
/// plots (one ran up Pigeon Bank's middle path from the gate and across its plots).
fn in_allotments(c: P) -> bool {
    roads::net().layout.places.iter().any(|p| {
        let (dx, dz) = (c[0] - p.x, c[1] - p.z);
        p.kind == "allotments" && (dx * p.face[0] + dz * p.face[1]).abs() < p.half + 1.0 && (dz * p.face[0] - dx * p.face[1]).abs() < p.half + 1.0
    })
}

/// A field boundary as `field_boundaries` hands it out: its ends, the lands either side, where
/// along it a hedge or wall stands and its gateway (`boundary_runs`).
struct Boundary {
    p: P,
    q: P,
    me: Land,
    other: Land,
    runs: Vec<(f32, f32)>,
    gate: Option<(f32, f32)>,
}

impl Boundary {
    /// A wall rather than a hedge at `c`: up on the rough ground and round the moor.
    fn walled(&self, c: P) -> bool {
        ruggedness(c[0], c[1]) > 0.4 || self.me == Land::Moor || self.other == Land::Moor
    }
}

/// Every field boundary with anything along it that comes within 4 m of the box `x0, z0` to
/// `x1, z1`, each once (it belongs to the field with the lower id).
fn field_boundaries(n: &Net, gr: &ground::Ground, x0: f32, z0: f32, x1: f32, z1: f32, mut f: impl FnMut(Boundary)) {
    let lay = &n.layout;
    let open = |p: P| lay.land(p) == Use2::Country && p[0] < lay.shore(p[1]) - 70.0;
    let (fi0, fj0) = (((x0 - FIELD) / FIELD).floor() as i32, ((z0 - FIELD) / FIELD).floor() as i32);
    let (fi1, fj1) = (((x1 + FIELD) / FIELD).floor() as i32, ((z1 + FIELD) / FIELD).floor() as i32);
    for fj in fj0..=fj1 {
        for fi in fi0..=fi1 {
            let id = (fi, fj);
            let poly = field_poly(id);
            let me = field_land(id);
            let m = poly.len();
            for k in 0..m {
                let ((p, nb), (q, _)) = (poly[k], poly[(k + 1) % m]);
                // each boundary belongs to the field with the lower id
                if nb <= id {
                    continue;
                }
                let other = field_land(nb);
                if me == Land::Moor && other == Land::Moor {
                    continue;
                }
                // (the wood on a hill runs out raggedly into the bracken above it: no wall)
                if matches!((me, other), (Land::Moor, Land::Wood) | (Land::Wood, Land::Moor)) && (hill_cover(p).is_some() || hill_cover(q).is_some()) {
                    continue;
                }
                let len = dist(p, q);
                let near = p[0].max(q[0]) > x0 - 4.0 && p[0].min(q[0]) < x1 + 4.0 && p[1].max(q[1]) > z0 - 4.0 && p[1].min(q[1]) < z1 + 4.0;
                if len < 6.0 || !near {
                    continue;
                }
                let d = unit(sub(q, p));
                let gh = hash(fi * 7 + nb.0, fj * 7 + nb.1, 412);
                let (runs, gate) = boundary_runs(len, gh, |s| {
                    let c = add(p, mul(d, s));
                    open(c) && off_road(n, c, 1.0) && gr.water(n, c[0], c[1]) <= 0.2 && !in_allotments(c) && !in_coursing(c) && lay.rail_dist(c, RAIL_HEDGE_CLEAR) >= RAIL_HEDGE_CLEAR && !super::farm::in_farmstead(c, 1.0)
                });
                if !runs.is_empty() {
                    f(Boundary { p, q, me, other, runs, gate });
                }
            }
        }
    }
}

/// The hedge's line of a boundary: trimmed where it runs along a road.
fn hedge_line(n: &Net, p: P, q: P) -> hedge::Line {
    let (len, d) = (dist(p, q), unit(sub(q, p)));
    let k = (len / 5.0).ceil() as usize;
    let roadside = (0..=k).any(|i| !off_road(n, add(p, mul(d, len * i as f32 / k as f32)), 9.0));
    hedge::Line::new(p, q, roadside)
}

/// Harness (`goto hedge`, `goto hedgecorner`, `goto fieldgate`): where to stand, and the
/// heading, to look at the nearest field hedge from 7 m off it, at the nearest corner where two
/// hedges meet from 12 m into the field, or at the nearest field gate from 9 m off, within `r`
/// metres of a point; on open ground.
pub(crate) fn hedge_view(x: f32, z: f32, r: f32, what: &str) -> Option<(f32, f32, f32)> {
    let (n, gr) = (roads::net(), ground::ground());
    let mut best: Option<(f32, (f32, f32, f32))> = None;
    let mut offer = |at: P, look: P| {
        let dd = dist(at, [x, z]);
        if dd < r && !hard_ground(at[0], at[1]) && best.is_none_or(|b| dd < b.0) {
            best = Some((dd, (at[0], at[1], (look[0] - at[0]).atan2(look[1] - at[1]))));
        }
    };
    field_boundaries(n, gr, x - r, z - r, x + r, z + r, |b| {
        let d = unit(sub(b.q, b.p));
        let lf = left(d);
        match what {
            "fieldgate" => {
                if let Some((g0, g1)) = b.gate {
                    let g = add(b.p, mul(d, (g0 + g1) * 0.5));
                    for sgn in [1.0, -1.0] {
                        offer(add(g, mul(lf, 9.0 * sgn)), g);
                    }
                }
            }
            "hedgecorner" => {
                for (c, s) in [(b.p, 0.0), (b.q, dist(b.p, b.q))] {
                    if b.walled(c) || !b.runs.iter().any(|r| (r.0 - s).abs() < 0.1 || (r.1 - s).abs() < 0.1) {
                        continue;
                    }
                    // into the field on either side, across the corner
                    for sgn in [1.0, -1.0] {
                        let into = unit(add(mul(lf, sgn), mul(d, if s == 0.0 { 0.7 } else { -0.7 })));
                        offer(add(c, mul(into, 12.0)), c);
                    }
                }
            }
            _ => {
                for r in &b.runs {
                    let m = add(b.p, mul(d, (r.0 + r.1) * 0.5));
                    if !b.walled(m) {
                        for sgn in [1.0, -1.0] {
                            offer(add(m, mul(lf, 7.0 * sgn)), m);
                        }
                    }
                }
            }
        }
    });
    best.map(|b| b.1)
}

/// Hedges and walls between the fields, trees in the woods and hedgerows, sheep, bales, boulders.
fn country(g: &mut Gen, n: &Net, gr: &ground::Ground, x0: f32, z0: f32) {
    let lay = &n.layout;
    let open = |p: P| lay.land(p) == Use2::Country && p[0] < lay.shore(p[1]) - 70.0;
    // (a piece belongs to the tile its middle is in, and none is longer than 8 m)
    field_boundaries(n, gr, x0, z0, x0 + CELL, z0 + CELL, |b| {
        let (p, q) = (b.p, b.q);
        let d = unit(sub(q, p));
        // the hedge's line, asked only if a piece of it is drawn in this tile
        let mut line = None;
        let mut line_of = || *line.get_or_insert_with(|| hedge_line(n, p, q));
        for &(a, e) in &b.runs {
            // a hedge stops a little short of the gatepost
            let (at_gate0, at_gate1) = (b.gate.is_some_and(|g| (g.1 - a).abs() < 1e-3), b.gate.is_some_and(|g| (g.0 - e).abs() < 1e-3));
            for (s0, s1, first, last) in pieces(a, e) {
                let mid = add(p, mul(d, (s0 + s1) * 0.5));
                if !inside(x0, z0, mid) {
                    continue;
                }
                if b.walled(mid) {
                    let o = add(p, mul(d, s0));
                    g.boundary(&F::free(o[0], o[1], d[0], d[1]), 5, 0.0, 0.0, s1 - s0, 0.0, true);
                    continue;
                }
                let l = line_of();
                let (h0, h1) = (if first && at_gate0 { s0 + 0.5 } else { s0 }, if last && at_gate1 { s1 - 0.5 } else { s1 });
                g.hedgerow(&l, h0, h1, (first, last));
                // a hedgerow tree now and then, oak or ash, where the hedge is thick
                let h = hash(mid[0] as i32, mid[1] as i32, 413);
                let share = match l.kind {
                    hedge::Kind::Trimmed => 7,
                    hedge::Kind::Overgrown => 24,
                    hedge::Kind::Laid => 5,
                    hedge::Kind::Gappy => 15,
                };
                if h % 100 < share && l.stands((s0 + s1) * 0.5) {
                    g.tree_kind(mid[0], mid[1], 9.0 + ((h >> 8) % 6) as f32, if (h >> 12) % 10 < 6 { 0 } else { 1 });
                }
            }
        }
        if let Some((g0, g1)) = b.gate.filter(|g| inside(x0, z0, add(p, mul(d, (g.0 + g.1) * 0.5)))) {
            g.field_gate(&line_of(), g0, g1);
        }
    });
    // woods: a tree in every ten-metre square of a wooded field
    scatter(x0, z0, 10.0, 414, |p, h| {
        if !open(p) {
            return;
        }
        let (id, edge) = field_at(p);
        let land = field_land(id);
        // on a hill the wood is where its cover says (a ragged edge), not the field's
        let on_hill = hill_cover(p).is_some();
        let wooded = if on_hill { hill_wood(p, land) } else { matches!(land, Land::Wood | Land::Pines) };
        if !wooded || (edge < 3.0 && !(on_hill && land == Land::Wood)) || !off_road(n, p, 3.0) || gr.water(n, p[0], p[1]) > 0.2 || h % 100 < 12 || super::farm::in_farmstead(p, 3.0) {
            return;
        }
        // (none in the soft clocks' clearing, nor on the deer track to it)
        if crate::clocks::keeps_clear(p) {
            return;
        }
        let land = if on_hill { Land::Wood } else { land };
        if land == Land::Pines {
            g.tree_kind(p[0], p[1], 11.0 + (h % 6) as f32, 3);
        } else {
            let kd = [0, 0, 1, 1, 2][(h % 5) as usize];
            let hgt = 7.0 + ((h >> 4) % 8) as f32;
            g.tree_kind(p[0], p[1], if kd == 2 { hgt * 0.45 } else { hgt }, kd);
        }
    });
    // what is in the open fields
    scatter(x0, z0, 26.0, 415, |p, h| {
        if !open(p) || !off_road(n, p, 4.0) || gr.water(n, p[0], p[1]) > 0.1 || super::farm::in_farmstead(p, 2.0) {
            return;
        }
        let (id, edge) = field_at(p);
        if edge < 4.0 {
            return;
        }
        if let Some((field, moor)) = flock_at(n, gr, p, h) {
            flock(g, p, field, moor, h);
        }
        match field_land(id) {
            Land::Meadow if h % 100 < 30 => on_ground(g, p[0], p[1], |g| {
                g.model0(PropModel::RoundBaleHay, p[0], p[1], (h % 7) as f32 * 0.4);
                g.c.colliders.push(Collider { min_x: p[0] - 0.7, max_x: p[0] + 0.7, min_z: p[1] - 0.7, max_z: p[1] + 0.7, h: 1.25, los: false });
            }),
            Land::Moor if h % 100 < 45 => {
                let s = 0.5 + (h % 11) as f32 * 0.1;
                on_ground(g, p[0], p[1], |g| {
                    g.p.solid.ball(v3(p[0], s * 0.25, p[1]), v3(s, s * 0.6, s * 0.8), 6, 4, pal_uv(0x6e6a60));
                    g.c.colliders.push(Collider { min_x: p[0] - s * 0.7, max_x: p[0] + s * 0.7, min_z: p[1] - s * 0.6, max_z: p[1] + s * 0.6, h: s * 0.8, los: false });
                });
            }
            _ => {}
        }
    });
}

// ---------------------------------------------------------------------------------------------
// The tile
// ---------------------------------------------------------------------------------------------

/// The z range in which the old promenade, sands and pier are built along the Front.
fn front_range() -> (f32, f32) {
    static R: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new();
    *R.get_or_init(|| roads::net().layout.districts.iter().filter(|d| d.pattern == Pattern::Front).fold((f32::MAX, f32::MIN), |r, d| (r.0.min(d.bb.1), r.1.max(d.bb.3))))
}

fn promenade(cj: i32) -> bool {
    let (a, b) = front_range();
    let z0 = road_z(cj);
    z0 >= a - 20.0 && z0 + CELL <= b + 20.0
}

/// Colliders belong to the tile their middle is in.
fn keep_own(c: &mut Cell, x0: f32, z0: f32) {
    c.colliders.retain(|k| inside(x0, z0, [(k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5]));
    c.obbs.retain(|k| inside(x0, z0, [k.cx, k.cz]));
    c.screens.retain(|k| inside(x0, z0, [k.0.cx, k.0.cz]));
}

/// The water over one square of the ground lattice, west of the shore, from the level and the
/// ground at its corners: the harbour's level where its middle is in the basin; a beck's where
/// the ground at any corner is under that corner's level (each corner at its own level, and a
/// corner outside the channel at the mean of the others), so that the surface is one sheet from
/// bank to bank and the ground cuts the shoreline. The heights of the corners, and which water.
/// A square of the ground across the edge of the harbour (its corners `v`, the basin's at
/// `BASIN_Y`): in half-metre pieces, the quay level out to the edge and the basin's floor
/// beyond it, so that the ground steps down at the edge where its wall stands (`quay_walls`)
/// and does not slope out into the water. `ground::land` gives the same heights.
fn quay_square(p: &mut Parts, n: &Net, gr: &ground::Ground, v: [V3; 4]) {
    const M: usize = ground::QUAY_CUTS;
    let lay = &n.layout;
    let basin = |q: P| lay.area_at(q).is_some_and(|a| lay.areas[a].kind == "basin");
    // v is (x0, z1), (x1, z1), (x1, z0), (x0, z0); the quay's level at each corner
    let dry = v.map(|c| if c.y == ground::BASIN_Y { ground::quay_y(c.x, c.z) } else { c.y });
    let at = |a: f32, b: f32| -> V3 {
        let y = (dry[3] * (1.0 - a) + dry[2] * a) * (1.0 - b) + (dry[0] * (1.0 - a) + dry[1] * a) * b;
        v3(v[3].x + (v[2].x - v[3].x) * a, y, v[3].z + (v[0].z - v[3].z) * b)
    };
    for jb in 0..M {
        for ia in 0..M {
            let (a0, a1, b0, b1) = (ia as f32 / M as f32, (ia + 1) as f32 / M as f32, jb as f32 / M as f32, (jb + 1) as f32 / M as f32);
            let mid = at((a0 + a1) * 0.5, (b0 + b1) * 0.5);
            let mut q = [at(a0, b1), at(a1, b1), at(a1, b0), at(a0, b0)];
            let t = if basin([mid.x, mid.z]) {
                for c in &mut q {
                    c.y = ground::BASIN_Y;
                }
                T_SAND
            } else {
                ground_cover(n, gr, [mid.x, mid.z])
            };
            let (tu, tv) = tile_m(t);
            p.tex(t).quad_n(q, q.map(|c| (c.x / tu, c.z / tv)), [Vector3::y(); 4]);
        }
    }
}

/// The harbour's walls: a stone face down into the water along every side of the basin and a
/// coping along its top, but where the docks' own quay is (`town::docks` builds its edge),
/// across its mouth to the sea, and where a beck comes in. The coping is a kerb to a vehicle:
/// its wheels meet it as a low wall, so nothing is driven over the edge to hang there (a man on
/// foot steps up on it and off). Where a working quay's paving (`quay`, `docks`) comes to the
/// edge, cast-iron bollards stand back from it every ten metres, as on the docks' own quay; not
/// by the Coble Landing, where the cobles are hauled up.
fn quay_walls(g: &mut Gen, n: &Net, x0: f32, z0: f32) {
    let lay = &n.layout;
    let is = |q: P, k: &str| lay.area_at(q).is_some_and(|a| lay.areas[a].kind == k);
    // the stretch `town::docks` gives its own coping, bollards and ladders
    let docks_quay = |q: P| crate::docks::local(q[0], q[1]).is_some_and(|(lx, lz)| (lz - crate::docks::QUAY_Z).abs() < 2.0 && lx > crate::docks::QUAY_X.0 - 1.0 && lx < crate::docks::QUAY_X.1 + 1.0);
    let landing: Vec<P> = lay.places.iter().filter(|p| p.kind == "harbour").map(|p| [p.x, p.z]).collect();
    for a in lay.areas.iter().filter(|a| a.kind == "basin") {
        let m = a.poly.len();
        for k in 0..m {
            let (p0, p1) = (a.poly[k], a.poly[(k + 1) % m]);
            let len = dist(p0, p1);
            let d = unit(sub(p1, p0));
            // which side the water is
            let mid = lerp(p0, p1, 0.5);
            let side = if is(add(mid, mul(left(d), 1.0)), "basin") { 1.0 } else { -1.0 };
            let into = mul(left(d), side);
            let pieces = (len / 2.0).ceil().max(1.0) as usize;
            let (tu, tv) = tile_m(T_QUAY_GRANITE);
            for i in 0..pieces {
                let (s0, s1) = (len * i as f32 / pieces as f32, len * (i + 1) as f32 / pieces as f32);
                let (a0, a1) = (add(p0, mul(d, s0)), add(p0, mul(d, s1)));
                let c = lerp(a0, a1, 0.5);
                let out = add(c, mul(into, -3.0));
                // (a beck comes in only where its channel is under its water: its level reaches
                // well over its banks, `ground::water_level`, and the wall goes on along those)
                let beck = matches!(ground::water_level(out[0], out[1]), Some((l, ground::Body::Beck)) if ground::land(out[0], out[1]) < l);
                if !inside(x0, z0, c) || c[0] > lay.shore(c[1]) - 0.5 || docks_quay(c) || beck {
                    continue;
                }
                let top = |q: P| ground::quay_y(q[0] - into[0] * 0.3, q[1] - into[1] * 0.3);
                let (t0, t1) = (top(a0), top(a1));
                // the face, seen from the water
                let fa = v3(a0[0], ground::BASIN_Y - 0.3, a0[1]);
                let fb = v3(a1[0], ground::BASIN_Y - 0.3, a1[1]);
                let (ua, ub) = (s0 / tu, s1 / tu);
                let face = [fb, fa, v3(a0[0], t0, a0[1]), v3(a1[0], t1, a1[1])];
                let uv = [(ub, -fb.y / tv), (ua, -fa.y / tv), (ua, -t0 / tv), (ub, -t1 / tv)];
                g.p.tex(T_QUAY_GRANITE).quad2(face, uv);
                // the coping: dressed stone a kerb's height proud, a little over the water, its
                // landward face showing above the quay
                let (c0, c1) = (add(a0, mul(into, 0.25)), add(a1, mul(into, 0.25)));
                let (b0, b1) = (add(a0, mul(into, -0.45)), add(a1, mul(into, -0.45)));
                let h = COPING_H;
                let top_q = [v3(c0[0], t0 + h, c0[1]), v3(c1[0], t1 + h, c1[1]), v3(b1[0], t1 + h, b1[1]), v3(b0[0], t0 + h, b0[1])];
                g.p.col(0x8a857a).quad2(top_q, [(0.0, 0.0); 4]);
                let lip = [v3(c1[0], t1 - 0.05, c1[1]), v3(c0[0], t0 - 0.05, c0[1]), v3(c0[0], t0 + h, c0[1]), v3(c1[0], t1 + h, c1[1])];
                g.p.col(0x77736a).quad2(lip, [(0.0, 0.0); 4]);
                let back = [v3(b0[0], t0 - 0.05, b0[1]), v3(b1[0], t1 - 0.05, b1[1]), v3(b1[0], t1 + h, b1[1]), v3(b0[0], t0 + h, b0[1])];
                g.p.col(0x6e6a62).quad2(back, [(0.0, 0.0); 4]);
                // solid to wheels across the edge (centred on it, so the tile that draws a
                // piece keeps its collider); a man's step clears it
                g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: d[0], az: d[1], hx: (s1 - s0) * 0.5 + 0.05, hz: 0.45, h: t0.max(t1) + h, los: false });
            }
            // bollards on the working quays
            let mut s = 5.0;
            while s < len - 2.0 {
                let e = add(p0, mul(d, s));
                let b = add(e, mul(into, -1.1));
                s += 10.0;
                // (where the quay's paving comes to the edge, not on a strip of grass or sand)
                let w = add(e, mul(into, -2.5));
                let working = is(w, "quay") || is(w, "docks");
                if !inside(x0, z0, b) || !working || b[0] > lay.shore(b[1]) - 2.0 || docks_quay(e) || landing.iter().any(|l| dist(*l, e) < 30.0) {
                    continue;
                }
                let y = ground::quay_y(b[0], b[1]);
                g.p.col(0x2a2c2e).prism(&tr(b[0], y, b[1]), 0.22, 0.17, 0.75, 8, true);
                g.p.col(0x2a2c2e).prism(&tr(b[0], y + 0.62, b[1]), 0.3, 0.3, 0.12, 8, true);
                g.c.obbs.push(Obb { cx: b[0], cz: b[1], ax: d[0], az: d[1], hx: 0.25, hz: 0.25, h: y + 0.75, los: false });
            }
        }
    }
}

/// How far the harbour's coping stands proud of the quay: a kerb to a wheel, a step to a man
/// (`sim::moves::STEP`).
const COPING_H: f32 = 0.2;

/// The kind of water a body is drawn as.
pub(crate) fn water_kind(b: ground::Body) -> crate::gfx::WaterKind {
    match b {
        ground::Body::Beck => crate::gfx::WaterKind::Beck,
        ground::Body::Harbour => crate::gfx::WaterKind::Harbour,
        ground::Body::Sea => crate::gfx::WaterKind::Sea,
    }
}

pub(crate) fn water_square(c: P, corners: [(Option<(f32, ground::Body)>, f32); 4]) -> Option<([f32; 4], ground::Body)> {
    let lay = &roads::net().layout;
    if lay.area_at(c).is_some_and(|a| lay.areas[a].kind == "basin") {
        return Some(([ground::SEA_Y; 4], ground::Body::Harbour));
    }
    let lv = corners.map(|(l, _)| l.filter(|l| l.1 != ground::Body::Sea).map(|l| l.0));
    if !corners.iter().zip(&lv).any(|((_, h), l)| l.is_some_and(|l| *h < l)) {
        return None;
    }
    let (sum, n) = lv.iter().flatten().fold((0.0f32, 0.0f32), |a, l| (a.0 + l, a.1 + 1.0));
    let body = if corners.iter().any(|(l, _)| l.is_some_and(|l| l.1 == ground::Body::Beck)) { ground::Body::Beck } else { ground::Body::Harbour };
    Some((lv.map(|l| l.unwrap_or(sum / n)), body))
}

/// A square of a beck's water that carries the way it runs: each corner's tangent is the
/// direction it flows (x, z), lifted by how broken it is there (y: the shader reads it back as
/// y over the length of x and z), with its speed in m/s in w; its texture runs along the beck
/// (u across, v downstream, a repeat every 16 m), so that even a client that does not animate it
/// shows ripples that follow the bends.
fn water_flowing(geo: &mut crate::meshgen::Geo, v: [V3; 4]) {
    let fl = v.map(|p| ground::flow(p.x, p.z));
    let Some(r) = (0..4).find(|k| fl[*k].is_some()) else {
        let (wu, wv) = tile_m(T_WATER);
        geo.quad_n(v, v.map(|p| (p.x / wu, p.z / wv)), [Vector3::y(); 4]);
        return;
    };
    // a corner outside the channel takes the flow of one inside it, its texture carried on in
    // the same frame
    let fr = fl[r].unwrap();
    let f = std::array::from_fn::<_, 4, _>(|k| {
        fl[k].unwrap_or_else(|| {
            let d = [v[k].x - v[r].x, v[k].z - v[r].z];
            ground::Flow { off: fr.off + dot(d, left(fr.dir)), along: fr.along + dot(d, fr.dir), ..fr }
        })
    });
    let uv = f.map(|f| (f.off / 16.0, f.along / 16.0));
    let tan = f.map(|f| nalgebra::Vector4::new(f.dir[0], f.turb * 0.6, f.dir[1], f.speed));
    geo.quad_t(v, uv, [Vector3::y(); 4], tan);
}

/// The ground of a tile, on the four-metre lattice the heights are defined on, and the becks'
/// and the harbour's water over it: exactly the surface `ground::land` answers (the height-match
/// tests in `roads/tests_height.rs` draw it alone to check that).
pub(crate) fn ground_squares(p: &mut Parts, ci: i32, cj: i32) {
    let n = roads::net();
    let gr = ground::ground();
    let (x0, z0) = (road_x(ci), road_z(cj));
    // the ground, on the four-metre lattice the heights are defined on
    const Q: usize = (CELL / ground::STEP) as usize;
    // (the land itself: a viaduct's deck is ground to whoever is on it, but not to the terrain)
    let hgt: Vec<f32> = (0..(Q + 3) * (Q + 3)).map(|k| ground::land(x0 + ((k % (Q + 3)) as f32 - 1.0) * ground::STEP, z0 + ((k / (Q + 3)) as f32 - 1.0) * ground::STEP)).collect();
    let h_at = |i: usize, j: usize| hgt[(j + 1) * (Q + 3) + i + 1];
    let nm = |i: usize, j: usize| {
        let at = |i: isize, j: isize| hgt[((j + 1) as usize) * (Q + 3) + (i + 1) as usize];
        let (i, j) = (i as isize, j as isize);
        v3(-(at(i + 1, j) - at(i - 1, j)) / (2.0 * ground::STEP), 1.0, -(at(i, j + 1) - at(i, j - 1)) / (2.0 * ground::STEP)).normalize()
    };
    // what covers the ground at each lattice point; a square whose corners agree is one quad, one
    // whose corners differ is cut along the true line between the two kinds (`mixed_ground`), so
    // that the edge of a field, a district or the sands is the line it was drawn as and not
    // a staircase of four-metre squares
    let kinds: Vec<usize> = (0..(Q + 1) * (Q + 1)).map(|k| ground_cover(n, gr, [x0 + (k % (Q + 1)) as f32 * ground::STEP, z0 + (k / (Q + 1)) as f32 * ground::STEP])).collect();
    let k_at = |i: usize, j: usize| kinds[j * (Q + 1) + i];
    // the water level at each lattice point (each beck has one level across each cross-section)
    let levels: Vec<Option<(f32, ground::Body)>> = (0..(Q + 1) * (Q + 1)).map(|k| ground::water_level(x0 + (k % (Q + 1)) as f32 * ground::STEP, z0 + (k / (Q + 1)) as f32 * ground::STEP)).collect();
    let l_at = |i: usize, j: usize| levels[j * (Q + 1) + i];
    for j in 0..Q {
        for i in 0..Q {
            let c = [x0 + (i as f32 + 0.5) * ground::STEP, z0 + (j as f32 + 0.5) * ground::STEP];
            let q = [(i, j + 1), (i + 1, j + 1), (i + 1, j), (i, j)];
            let v = q.map(|k| v3(x0 + k.0 as f32 * ground::STEP, h_at(k.0, k.1), z0 + k.1 as f32 * ground::STEP));
            let nq = q.map(|k| nm(k.0, k.1));
            let kq = q.map(|k| k_at(k.0, k.1));
            if let Some(line) = ground::abutment_line(&v.map(|p| [p.x, p.z])) {
                abutment_square(p, &|p| ground_cover(n, gr, p), v, line, 0.0);
            } else if v.iter().any(|p| p.y == ground::BASIN_Y) && !v.iter().all(|p| p.y == ground::BASIN_Y) {
                quay_square(p, n, gr, v);
            } else if kq.iter().all(|k| *k == kq[0]) && ground_cover(n, gr, c) == kq[0] {
                let (tu, tv) = tile_m(kq[0]);
                p.tex(kq[0]).quad_n(v, v.map(|p| (p.x / tu, p.z / tv)), nq);
            } else {
                mixed_ground(p, &|p| ground_cover(n, gr, p), v, nq, kq, 2);
            }
            // the sea itself is the renderer's (east of the shore); becks and the harbour are
            // ours: a square of water wherever the ground at one of its corners is under the
            // level, every corner at its own cross-section's level, and the ground cuts the
            // shoreline
            if c[0] < n.layout.shore(c[1]) {
                if let Some((wy, body)) = water_square(c, q.map(|k| (l_at(k.0, k.1), h_at(k.0, k.1)))) {
                    let (wu, wv) = tile_m(T_WATER);
                    let v = std::array::from_fn::<_, 4, _>(|m| v3(x0 + q[m].0 as f32 * ground::STEP, wy[m], z0 + q[m].1 as f32 * ground::STEP));
                    if body == ground::Body::Beck {
                        water_flowing(p.water(crate::gfx::WaterKind::Beck), v);
                    } else {
                        p.water(water_kind(body)).quad_n(v, v.map(|p| (p.x / wu, p.z / wv)), [Vector3::y(); 4]);
                    }
                }
            }
        }
    }
}

/// The layer a plot is built in (`layers`): the plots', or its named place's site's.
fn plot_layer(n: &'static Net, i: u32) -> Layer {
    let p = &n.plots[i as usize];
    if p.kind == PlotKind::Place { Layer::Site(&n.layout.places[p.place as usize].kind) } else { Layer::Plots }
}

pub(super) fn gen_tile(ci: i32, cj: i32) -> (Cell, Parts) {
    let n = roads::net();
    let gr = ground::ground();
    let (x0, z0) = (road_x(ci), road_z(cj));
    let (cx, cz) = block_center(ci, cj);
    let kind = cell_kind(ci, cj);
    let mut g = new_gen(ci, cj, kind);
    layers::mark(&g, Layer::Ground);
    if kind == CellKind::Sea {
        return (g.c, g.p);
    }
    ground_squares(&mut g.p, ci, cj);
    // roads, junctions, railway
    for e in n.edges_in(x0 - 14.0, z0 - 14.0, x0 + CELL + 14.0, z0 + CELL + 14.0) {
        edge_surface(&mut g, n, gr, e, x0, z0);
    }
    for ni in n.nodes_in(x0, z0, x0 + CELL, z0 + CELL) {
        if inside(x0, z0, [n.nodes[ni as usize].x, n.nodes[ni as usize].z]) {
            node_surface(&mut g, n, gr, ni);
        }
    }
    layers::mark(&g, Layer::Structures);
    rails(&mut g, n, x0, z0);
    lxing::build(&mut g, n, gr, x0, z0);
    quay_walls(&mut g, n, x0, z0);
    bridges(&mut g, n, gr, x0, z0);
    beck_bridges(&mut g, n, gr, x0, z0);
    viaducts(&mut g, n, gr, x0, z0);
    layers::mark(&g, Layer::Furniture);
    signs::tile_signs(&mut g, x0, z0);
    layers::mark(&g, Layer::Site("farm"));
    super::farm::boards(&mut g, n, x0, z0);
    // the old seafront along the Front: promenade, railings, sands, huts, the pier
    if ci == 5 && promenade(cj) {
        layers::mark(&g, Layer::Front);
        gen_beach(&mut g, ci, cj, cz);
    }
    layers::mark(&g, Layer::Areas);
    areas(&mut g, n, x0, z0);
    layers::mark(&g, Layer::Country);
    country(&mut g, n, gr, x0, z0);
    super::quarry::build(&mut g, n, x0, z0);
    // the soft clocks in their clearing, and the deer track to it (`town/clocks.rs`)
    super::clocks::build(&mut g, x0, z0);
    // buildings: this tile's plots and places; solid things are kept by the tile they stand in,
    // so those of the neighbours' plots that reach over the edge are worked out here too
    let own: Vec<u32> = n.plots_in(x0, z0, x0 + CELL, z0 + CELL);
    for &i in &own {
        layers::mark(&g, plot_layer(n, i));
        build_plot(&mut g, n, i);
    }
    for (k, pl) in n.layout.places.iter().enumerate() {
        if pl.half == 0.0 && inside(x0, z0, [pl.x, pl.z]) {
            layers::mark(&g, Layer::Site(&pl.kind));
            build_spot(&mut g, n, k);
        }
    }
    layers::mark(&g, Layer::Country);
    for (p, _) in verge_horses() {
        if inside(x0, z0, *p) {
            g.tethered(p[0], p[1]);
        }
    }
    // the docks on the staithe: Mallone's warehouse, inside and out (`town/docks.rs`)
    if crate::docks::origin().is_some_and(|o| inside(x0, z0, [o.0, o.1])) {
        layers::mark(&g, Layer::Site("docks"));
        docks::build(&mut g);
    }
    layers::raw(false, &g.c);
    keep_own(&mut g.c, x0, z0);
    let mut scratch = new_gen(ci, cj, kind);
    for i in n.plots_in(x0 - 48.0, z0 - 48.0, x0 + CELL + 48.0, z0 + CELL + 48.0) {
        let p = &n.plots[i as usize];
        let c = p.centre();
        // (a site reaches its half side from its middle, and a little more: the stadium's)
        let reach = if p.kind == PlotKind::Place { n.layout.places[p.place as usize].half + 15.0 } else { 20.0 };
        if own.contains(&i) || c[0] < x0 - reach || c[0] > x0 + CELL + reach || c[1] < z0 - reach || c[1] > z0 + CELL + reach {
            continue;
        }
        layers::reach(&scratch, plot_layer(n, i));
        build_plot(&mut scratch, n, i);
        scratch.p = Parts::default();
    }
    // (and a farm next door, whose farmstead reaches over: `town/farm.rs`)
    for (k, pl) in n.layout.places.iter().enumerate() {
        if pl.kind == "farm" && !inside(x0, z0, [pl.x, pl.z]) && pl.x > x0 - 60.0 && pl.x < x0 + CELL + 60.0 && pl.z > z0 - 60.0 && pl.z < z0 + CELL + 60.0 {
            layers::reach(&scratch, Layer::Site("farm"));
            build_spot(&mut scratch, n, k);
            scratch.p = Parts::default();
        }
    }
    layers::raw(true, &scratch.c);
    keep_own(&mut scratch.c, x0, z0);
    g.c.colliders.append(&mut scratch.c.colliders);
    g.c.obbs.append(&mut scratch.c.obbs);
    g.c.measure_spill(ci, cj);
    let _ = cx;
    (g.c, g.p)
}

// ---------------------------------------------------------------------------------------------
// What `world.rs`, the far map and the page ask
// ---------------------------------------------------------------------------------------------

/// Height of the walkable surface: pavements and kerbed verges a kerb above the road, the
/// sites of the named places likewise, the promenade and the pier's deck as they were.
pub fn surface_y_graph(x: f32, z: f32) -> f32 {
    let (a, b) = front_range();
    if x >= 168.0 && z > a && z < b {
        if x >= 196.0 {
            return pier_deck(x, z).unwrap_or_else(|| ground_y(x, z));
        }
        return PAVE_Y;
    }
    let n = roads::net();
    let gy = ground_y(x, z);
    match n.surface(x, z) {
        (Surface::Pavement, _) => gy + PAVE_Y,
        (Surface::Verge, Some(h)) if n.edges[h.edge as usize].class == Class::Estate => gy + PAVE_Y,
        (Surface::Median, _) => gy + 0.16,
        (Surface::Off, _) => {
            if on_paved_site(x, z) {
                gy + PAVE_Y
            } else {
                gy
            }
        }
        _ => gy,
    }
}

/// On the square of a named place's paved site. `site_paving` paves all of it, or where a street
/// still crosses it only its part off the roads; the whole square is asked here all the same, so
/// that no kerb car stands by such a site (`sim/parking.rs`): the road's edge beside one is not
/// kerbed, and its verge can stand above the carriageway (Chapel Street by The Wagon and Horses,
/// 8 cm).
pub(crate) fn on_paved_site(x: f32, z: f32) -> bool {
    roads::net().layout.places.iter().any(|p| {
        let (dx, dz) = (x - p.x, z - p.z);
        p.half > 0.0 && !site_unpaved(&p.kind) && (dx * p.face[0] + dz * p.face[1]).abs() < p.half && (dz * p.face[0] - dx * p.face[1]).abs() < p.half
    })
}

/// Height of the road's surface as `edge_surface` draws it, for a wheel standing on it: the
/// carriageway a skin above the road's profile, a pavement (or an estate's kerbed verge) a kerb
/// above that, a lane's verge just proud of it; anywhere else the ground.
pub fn drawn_road_y(x: f32, z: f32) -> f32 {
    let n = roads::net();
    let gr = ground::ground();
    let (s, hit) = n.surface(x, z);
    let Some(h) = hit else {
        return ground_y(x, z) + if s == Surface::Carriageway { SKIN } else { 0.0 };
    };
    let c = n.edges[h.edge as usize].class;
    let road = gr.profile(n, h.edge, h.s);
    match s {
        Surface::Carriageway => road + SKIN,
        Surface::Pavement if !matches!(c, Class::Dual | Class::Alley | Class::Track | Class::Path) => road + PAVE_Y + SKIN,
        Surface::Verge if c == Class::Estate => road + PAVE_Y + SKIN,
        Surface::Verge => road + 0.03,
        Surface::Median => road + 0.16,
        _ => ground_y(x, z),
    }
}

/// The district of a tile, for the rules that still think in tiles (who spawns where).
pub fn district_graph(ci: i32, cj: i32) -> District {
    let n = roads::net();
    let (cx, cz) = block_center(ci, cj);
    match n.layout.land([cx, cz]) {
        Use2::Sea => District::Beach,
        Use2::District(d) => match n.layout.districts[d as usize].pattern {
            Pattern::Terraces => District::OldTown,
            Pattern::Centre => District::Midtown,
            Pattern::Works => District::Industrial,
            Pattern::Towers => District::Downtown,
            Pattern::Front => District::Beach,
            _ => District::Suburb,
        },
        Use2::Area(a) => match n.layout.areas[a as usize].kind.as_str() {
            "pasture" | "fair" | "wood" | "paddock" | "pitch" => District::Country,
            "docks" | "quay" | "prison" | "carpark" => District::Industrial,
            _ => District::Suburb,
        },
        Use2::Country => District::Country,
    }
}

pub fn district_name_graph(ci: i32, cj: i32) -> Option<String> {
    let n = roads::net();
    let (cx, cz) = block_center(ci, cj);
    match n.layout.land([cx, cz]) {
        Use2::District(d) => Some(n.layout.districts[d as usize].name.clone()),
        Use2::Area(a) if !n.layout.areas[a as usize].name.is_empty() => Some(n.layout.areas[a as usize].name.clone()),
        _ => None,
    }
}

/// The low-detail ground of a tile for the far map: the land in four squares, and the roads
/// across it as plain strips. `sink`: how far below the true height it is drawn, and further
/// wherever a flat forty-metre square would stand proud of the ground (`ground::far_drop`: the
/// far map is drawn under the loaded tiles too, and stood up through them on the moor's hollows
/// and The Quarry's foot, over a car, a horse and trap and the camera).
pub fn far_ground_graph(p: &mut Parts, ci: i32, cj: i32, sink: f32) {
    let n = roads::net();
    let (x0, z0) = (road_x(ci), road_z(cj));
    if x0 > n.layout.shore(z0 + 40.0) + 60.0 {
        return;
    }
    const H: f32 = 40.0;
    let gr = ground::ground();
    for j in 0..2 {
        for i in 0..2 {
            let (xa, za) = (x0 + i as f32 * H, z0 + j as f32 * H);
            // where a beck runs, on the four-metre lattice, so that the land does not bridge its
            // channel (and cover it, and its water, from close to), with the water in them
            // and by a bridge, so that the embankments do not reach out over the way under it
            // (a 40 m square from the top of an embankment to the road below stood over that road)
            let by_bridge = gr.decks.iter().any(|d| !d.viaduct && dist(d.at, [xa + H * 0.5, za + H * 0.5]) < d.half + 60.0 + H);
            let m = if by_bridge || gr.near_beck(n, xa + H * 0.5, za + H * 0.5, H * 0.75) { (H / ground::STEP) as usize } else { 1 };
            let s = H / m as f32;
            let at = |a: usize, b: usize| (xa + a as f32 * s, za + b as f32 * s);
            let ys: Vec<f32> = (0..(m + 1) * (m + 1)).map(|k| { let (x, z) = at(k % (m + 1), k / (m + 1)); ground::land(x, z) }).collect();
            for b in 0..m {
                for a in 0..m {
                    let q = [(a, b + 1), (a + 1, b + 1), (a + 1, b), (a, b)];
                    let c = [xa + (a as f32 + 0.5) * s, za + (b as f32 + 0.5) * s];
                    let t = ground_tex(n, c);
                    let (tu, tv) = tile_m(t);
                    let v = q.map(|k| { let (x, z) = at(k.0, k.1); v3(x, ys[k.1 * (m + 1) + k.0] - sink - ground::far_drop(x, z), z) });
                    match ground::abutment_line(&v.map(|q| [q.x, q.z])).filter(|_| m > 1) {
                        Some(line) => abutment_square(p, &|q| ground_tex(n, q), v, line, sink + ground::far_drop(c[0], c[1])),
                        None => p.tex(t).quad(v, v.map(|q| (q.x / tu, q.z / tv))),
                    }
                    // the harbour's water and the becks' (the sea is the renderer's, from the
                    // shore out)
                    if c[0] < n.layout.shore(c[1]) {
                        let corners = q.map(|k| { let (x, z) = at(k.0, k.1); (ground::water_level(x, z), ys[k.1 * (m + 1) + k.0]) });
                        if let Some((wy, body)) = water_square(c, corners) {
                            let (wu, wv) = tile_m(T_WATER);
                            let v = std::array::from_fn::<_, 4, _>(|k| v3(v[k].x, wy[k] - sink - ground::far_drop(v[k].x, v[k].z), v[k].z));
                            p.water(water_kind(body)).quad(v, v.map(|q| (q.x / wu, q.z / wv)));
                        }
                    }
                }
            }
        }
    }
    let (tu, tv) = tile_m(T_TARMAC);
    for e in n.edges_in(x0, z0, x0 + CELL, z0 + CELL) {
        let ed = &n.edges[e as usize];
        if matches!(ed.class, Class::Alley | Class::Path | Class::Track) {
            continue;
        }
        let half = ed.class.half();
        let m = ed.pts.len();
        let mut k = 0;
        while k + 1 < m {
            let k2 = (k + 3).min(m - 1);
            let (a, b) = (ed.pts[k], ed.pts[k2]);
            if inside(x0, z0, lerp(a, b, 0.5)) {
                let l = mul(left(unit(sub(b, a))), half);
                let (ya, yb) = (gr.ys[e as usize][k] - sink - ground::far_drop(a[0], a[1]) + 0.25, gr.ys[e as usize][k2] - sink - ground::far_drop(b[0], b[1]) + 0.25);
                let v = [v3(a[0] + l[0], ya, a[1] + l[1]), v3(a[0] - l[0], ya, a[1] - l[1]), v3(b[0] - l[0], yb, b[1] - l[1]), v3(b[0] + l[0], yb, b[1] + l[1])];
                p.tex(T_TARMAC).quad(v, v.map(|q| (q.x / tu, q.z / tv)));
            }
            k = k2;
        }
    }
}

/// A speck of light for the far map's night: a small box at a point, `w` wide.
fn speck(g: &mut crate::meshgen::Geo, hex: u32, c: V3, w: f32) {
    far::col(g, hex).cuboid(c, v3(w, w, w));
}

/// A box in a site's frame from (x0, z0) to (x1, z1), `h` high, set on the ground at its middle
/// and a little inside the real thing.
fn site_box(g: &mut crate::meshgen::Geo, f: &F, (x0, z0, x1, z1): (f32, f32, f32, f32), h: f32, hex: u32) {
    let (mx, mz) = f.p((x0 + x1) * 0.5, (z0 + z1) * 0.5);
    let gy = ground_y(mx, mz);
    g.uv_fix = Some(pal_uv(hex));
    g.cuboid_m(&f.mat((x0 + x1) * 0.5, gy + h * 0.5 - 0.6, (z0 + z1) * 0.5), v3((x1 - x0 - 1.2).max(0.4), h, (z1 - z0 - 1.2).max(0.4)), (1.0, 1.0, 1.0));
}

/// The far map's stand-in for a landmark. The cooling towers and the gas holder are drums a
/// little lower and smaller than the real thing (`hard`: they show from kilometres off); the
/// lower buildings are boxes that are drawn only where the real tile is not (`soft`), so that
/// they are there from a distance and never show through the real thing close to. After dark the
/// stack and the towers carry red warning lights (`lit`).
fn place_far(out: &mut FarCell, pl: &roads::layout::Place) {
    let f = F::facing(pl.x, pl.z, pl.face);
    const STONE: u32 = 0x8a857a;
    const BRICK: u32 = 0x8a5a48;
    const SLATE: u32 = 0x4a4e55;
    match pl.kind.as_str() {
        "power" => {
            for (x, z) in [(pl.x - 13.0, pl.z - 8.0), (pl.x + 12.0, pl.z - 12.0)] {
                let gy = ground_y(x, z);
                far::col(&mut out.hard, 0xb8b4aa).prism(&tr(x, gy, z), 9.0, 7.0, 34.0, 10, false);
                for a in [0.0f32, 2.1, 4.2] {
                    speck(&mut out.lit, 0xff2a10, v3(x + 11.2 * a.cos(), gy + 38.3, z + 11.2 * a.sin()), 0.7);
                }
            }
            let (x, z) = (pl.x + 18.0, pl.z + 16.0);
            let gy = ground_y(x, z);
            for y in [30.0, 55.4] {
                speck(&mut out.lit, 0xff2a10, v3(x, gy + y, z), if y > 50.0 { 1.2 } else { 0.9 });
            }
        }
        "gasworks" => {
            let (x, z) = (pl.x - 6.0, pl.z - 4.0);
            far::col(&mut out.hard, 0x6a7a6a).prism(&tr(x, ground_y(x, z), z), 12.0, 12.0, 12.0, 12, false);
        }
        "church" => {
            site_box(&mut out.soft, &f, (-8.0, -2.0, 16.0, 10.0), 11.0, STONE);
            site_box(&mut out.soft, &f, (16.0, 0.5, 22.0, 7.5), 8.0, STONE);
            site_box(&mut out.soft, &f, (-14.0, 1.0, -8.0, 7.0), 19.0, STONE);
        }
        "market" => {
            site_box(&mut out.soft, &f, (-24.0, 20.5, 24.0, 30.5), 9.6, BRICK);
            site_box(&mut out.soft, &f, (-31.0, -24.0, -21.0, 18.0), 9.6, BRICK);
        }
        "postoffice" | "chippy" => {
            site_box(&mut out.soft, &f, (-24.0, -28.5, 24.0, -18.5), 7.5, BRICK);
            site_box(&mut out.soft, &f, (-24.0, 18.5, 24.0, 28.5), 6.6, BRICK);
        }
        "shops" => site_box(&mut out.soft, &f, (-24.0, -14.0, 24.0, -4.0), 6.6, BRICK),
        "pub" => site_box(&mut out.soft, &f, (-27.0, -28.0, -15.0, -18.0), 8.0, BRICK),
        "busstation" => site_box(&mut out.soft, &f, (-26.0, 1.0, 26.0, 9.0), 4.2, SLATE),
        // the plots' sheds and lofts, and their bean rows and sunflowers, as low boxes
        "allotments" => {
            for (r, h, hex) in super::places::allot::far_boxes(&f) {
                site_box(&mut out.soft, &f, r, h, hex);
            }
        }
        // the gatehouse (`town/gatehouse.rs`) and its lodge wings
        "prison" => {
            site_box(&mut out.soft, &f, (-8.6, -29.6, 8.6, -19.4), 10.0, STONE);
            site_box(&mut out.soft, &f, (-14.6, -28.4, 14.6, -21.4), 6.0, STONE);
        }
        "station" => station::station_far(out, pl.x, pl.z),
        "football" => super::stadium::far(out, pl),
        // the places without a site of their own (`far_tile` asks for those in its tile)
        "viaduct" => {
            // the deck as a slab and the piers as posts, inside the real ones; its lamps
            let (n, gr) = (roads::net(), ground::ground());
            let Some(d) = gr.decks.iter().filter(|d| d.viaduct).min_by(|a, b| dist(a.at, [pl.x, pl.z]).total_cmp(&dist(b.at, [pl.x, pl.z]))) else { return };
            let ed = &n.edges[d.e as usize];
            let w = ground::viaduct_half(ed.class) - 0.3;
            let piers = viaduct_piers(d);
            for (i, p) in piers.windows(2).enumerate() {
                let ((a, dir), (b, _)) = (ed.at(p[0]), ed.at(p[1]));
                let (ya, yb) = (gr.profile(n, d.e, p[0]), gr.profile(n, d.e, p[1]));
                let m = lerp(a, b, 0.5);
                let y = (ya + yb) * 0.5;
                let fr = F::free(m[0], m[1], dir[0], dir[1]);
                far::col(&mut out.hard, BRICK).cuboid_m(&fr.mat(0.0, y - 1.2, 0.0), v3(dist(a, b), 1.8, w * 2.0), (1.0, 1.0, 1.0));
                if i > 0 {
                    let foot = ground::land(a[0], a[1]) - 1.0;
                    if ya - 2.0 > foot + 1.0 {
                        let fp = F::free(a[0], a[1], dir[0], dir[1]);
                        far::col(&mut out.hard, BRICK).cuboid_m(&fp.mat(0.0, (foot + ya - 2.0) * 0.5, 0.0), v3(VIADUCT_PIER * 1.6, ya - 2.0 - foot, w * 2.0), (1.0, 1.0, 1.0));
                    }
                }
                if i % 2 == 0 {
                    let side = if i % 4 == 0 { 1.0 } else { -1.0 };
                    let q = add(m, mul(left(dir), side * (ed.class.corridor() - 0.35)));
                    speck(&mut out.lit_soft, 0xffb45a, v3(q[0], y + 7.93, q[1]), 1.1);
                }
            }
        }
        "phonebox" => {
            let gy = ground_y(pl.x, pl.z) + PAVE_Y;
            far::col(&mut out.hard, 0x8a1810).cuboid(v3(pl.x, gy + 1.15, pl.z), v3(0.8, 2.3, 0.8));
            speck(&mut out.lit, 0xfff2d8, v3(pl.x, gy + 1.5, pl.z), 0.6);
        }
        "gate" => {
            let (l, half) = (left(pl.face), gate_half(roads::net(), pl.x, pl.z));
            for side in [-1.0f32, 1.0] {
                let (x, z) = (pl.x + l[0] * side * half, pl.z + l[1] * side * half);
                far::col(&mut out.hard, 0x77736a).cuboid(v3(x, ground_y(x, z) + 0.7, z), v3(0.36, 1.4, 0.36));
            }
        }
        "hide" => {
            super::camp::far(out, pl.x, pl.z, pl.face);
            // the fence round its grazing, as low strips where the real tile is not
            let n = roads::net();
            for a in n.layout.areas.iter().filter(|a| a.kind == "paddock" && dist(roads::poly_centroid(&a.poly), [pl.x, pl.z]) < 200.0) {
                for k in 0..a.poly.len() {
                    let (p, q) = (a.poly[k], a.poly[(k + 1) % a.poly.len()]);
                    let m = lerp(p, q, 0.5);
                    let d = unit(sub(q, p));
                    let fr = F::free(m[0], m[1], d[0], d[1]);
                    far::col(&mut out.soft, 0x6b5236).cuboid_m(&fr.mat(0.0, ground_y(m[0], m[1]) + 0.8, 0.0), v3(dist(p, q), 0.5, 0.08), (1.0, 1.0, 1.0));
                }
            }
        }
        // the shooting box: its walls and dome, a little inside the real ones, always drawn
        // (a light box on the hillside from the town; it must not pop in at 320 m)
        "folly" => {
            let f = F::facing(pl.x, pl.z, folly_face(roads::net(), pl.x, pl.z));
            let gy = places::folly_base(&f);
            far::col(&mut out.hard, 0xb0a07e).cuboid_m(&f.mat(0.0, gy + 1.7, 0.0), v3(4.3, 3.6, 4.3), (1.0, 1.0, 1.0));
            let quarter = UnitQuaternion::from_axis_angle(&Vector3::y_axis(), PI / 4.0).to_homogeneous();
            far::col(&mut out.hard, 0xa8987a).prism(&(f.mat(0.0, gy + 3.5, 0.0) * quarter), 2.8, 0.2, 2.1, 4, true);
        }
        // the soft clocks' dead oak: a grey pole inside its trunk, where the real tile is not (in
        // the pines' blobs it is hardly seen; the clocks themselves are too small to stand in)
        "clocks" => {
            if let Some(l) = crate::clocks::layout() {
                far::col(&mut out.soft, 0x77736a).cuboid(v3(pl.x, l.y + 2.2, pl.z), v3(0.5, 4.4, 0.5));
            }
        }
        // the farmhouse and the barns (`town/farm.rs`)
        "farm" => super::farm::far(out, pl),
        // a door is the house's, which has its own box
        _ => {}
    }
}

/// The roof of a stand-in house (`far_tile`): the real roof's pitch (`rise` over half the depth,
/// ridge along the frontage, hipped or gabled) on a box `w` by `d` drawn half a metre in from the
/// real walls, its eaves at `ye`, so that it stays inside the real roof.
fn far_roof(g: &mut crate::meshgen::Geo, f: &F, w: f32, d: f32, ye: f32, rise: f32, hip: bool) {
    let half = d * 0.5;
    let t = half - 0.5;
    let yr = ye + rise * t / half;
    let (a, b) = (0.5, w - 0.5);
    let (ra, rb) = if hip { ((a + t).min(w * 0.5), (b - t).max(w * 0.5)) } else { (a, b) };
    let (z0, z1) = (0.5, d - 0.5);
    let v = |x: f32, y: f32, z: f32| f.v(x, y, z);
    g.quad([v(a, ye, z0), v(ra, yr, half), v(rb, yr, half), v(b, ye, z0)], [(0.0, 0.0); 4]);
    g.quad([v(b, ye, z1), v(rb, yr, half), v(ra, yr, half), v(a, ye, z1)], [(0.0, 0.0); 4]);
    g.quad([v(a, ye, z0), v(a, ye, z1), v(ra, yr, half), v(ra, yr, half)], [(0.0, 0.0); 4]);
    g.quad([v(b, ye, z1), v(b, ye, z0), v(rb, yr, half), v(rb, yr, half)], [(0.0, 0.0); 4]);
}

/// The far map's stand-in for a tile: its houses as plain boxes with roofs, its woods as blobs,
/// and after dark its lit windows and street lamps as specks.
pub(super) fn far_tile(ci: i32, cj: i32) -> FarCell {
    let n = roads::net();
    let (x0, z0) = (road_x(ci), road_z(cj));
    let mut out = FarCell { inner: T_GRASS, verge: T_GRASS, ..Default::default() };
    for i in n.plots_in(x0, z0, x0 + CELL, z0 + CELL) {
        let p = &n.plots[i as usize];
        let (ez, ex) = ((p.nx, p.nz), (p.nz, -p.nx));
        // The stand-in is drawn whatever is loaded, so it must lie wholly inside the real
        // building: the box half a metre in from its walls and under its eaves, the roof the
        // real roof's shape half a metre lower. Every builder's frame starts at the left end of
        // the plot's frontage (`build_plot`), and so does this one.
        // (frontage, depth, set back from the pavement, moved along the frontage, height to the
        // eaves, wall, roof, the roof's rise (0: flat) and whether it is hipped)
        let flats = |s: (f32, f32), d: f32, h: f32| (24.0, d, s.0, s.1, h, 0x9a9890, 0x55524c, 0.0, false);
        let (w, d, back, shift, h, wall, roof, rise, hip) = match p.kind {
            PlotKind::Terrace | PlotKind::Cottage => (4.8, 8.0, terrace_garden(n, i), 0.0, 5.6, 0x8a5a48, 0x4a4e55, 2.4, false),
            PlotKind::Semi | PlotKind::Detached => (12.0, 7.5, 5.3, 0.0, 5.4, 0xb9a48c, 0x8a4a34, 2.5, true),
            PlotKind::Row => (6.0 * (p.w / 6.0).round(), 7.5, 5.3, 0.0, 5.4, 0xb9a48c, 0x8a4a34, 2.5, true),
            PlotKind::Garages => (18.0, 6.0, 8.5, 0.0, 2.4, 0x8a5a48, 0x3a3a3a, 0.0, false),
            PlotKind::Shop => (6.0, 10.0, 0.0, 0.0, 6.6, 0x8a5a48, 0x55524c, 0.0, false),
            PlotKind::Guest => (6.0, 10.0, 0.0, 0.0, 8.4, 0xb8a090, 0x4a4e55, 3.0, false),
            PlotKind::Shed => (24.0, 20.0, 6.0, 0.0, 6.0, 0x8d9aa0, 0x6f777c, 2.2, false),
            PlotKind::Flats => match flats_on(n, i) {
                Flats::Tower(floors) => flats(FLATS_TOWER, 18.0, 3.2 + floors as f32 * 2.8),
                Flats::Deck(floors) => flats(FLATS_DECK, 9.0, floors as f32 * 2.8),
            },
            PlotKind::Place => {
                place_far(&mut out, &n.layout.places[p.place as usize]);
                continue;
            }
        };
        let f = F::free(p.x - ex.0 * p.w * 0.5 + ez.0 * back, p.z - ex.1 * p.w * 0.5 + ez.1 * back, ex.0, ex.1).shift(shift);
        let (mx, mz) = f.p(w * 0.5, d * 0.5);
        let gy = ground_y(mx, mz);
        let g = &mut out.hard;
        g.uv_fix = Some(pal_uv(wall));
        g.cuboid_m(&f.mat(w * 0.5, gy + h * 0.5 - 0.5, d * 0.5), v3(w - 1.0, h, d - 1.0), (1.0, 1.0, 1.0));
        if rise > 0.0 {
            g.uv_fix = Some(pal_uv(roof));
            far_roof(g, &f, w, d, gy + h - 0.5, rise, hip);
        }
        // lit windows, on the front of the box (which is half a metre behind the real front, so
        // the specks are inside the real house once it is there): one in three or so, by hash;
        // a shop's whole window, the works' floodlights over their doors
        let (per, rows, glow): (f32, &[f32], u32) = match p.kind {
            PlotKind::Terrace | PlotKind::Cottage | PlotKind::Guest => (4.8, &[1.6, 4.3], 0x7a6040),
            PlotKind::Semi | PlotKind::Detached | PlotKind::Row => (6.0, &[1.5, 4.1], 0x7a6040),
            PlotKind::Shop => (6.0, &[1.6], 0x8a7a5a),
            PlotKind::Flats => (4.0, &[4.5, 9.0, 13.5, 18.0, 22.5, 27.0][..((h / 4.5) as usize).min(6)], 0x6a6050),
            PlotKind::Shed => (12.0, &[6.4], 0xc08040),
            _ => (0.0, &[], 0),
        };
        if per > 0.0 {
            let k = ((w / per).round() as usize).max(1);
            for (r, y) in rows.iter().enumerate() {
                for b in 0..k {
                    let hsh = hash(n.plot_key(i), (r * 16 + b) as i32, 611);
                    if hsh % 100 >= if p.kind == PlotKind::Shed { 90 } else { 38 } {
                        continue;
                    }
                    let x = (b as f32 + 0.5) * per;
                    let tint = if hsh % 7 == 0 { 0x4a5a7a } else { glow };
                    let m = f.mat(x, gy + y - 0.5, 0.48);
                    let ww = if p.kind == PlotKind::Shop { 2.6 } else { 0.9 };
                    out.lit.uv_fix = Some(pal_uv(tint));
                    out.lit.cuboid_m(&m, v3(ww, 0.8, 0.05), (1.0, 1.0, 1.0));
                }
            }
        }
    }
    // the places without a site: their stand-ins are worked out from their point
    // a hill's crag (`quarry::far`): the far ground's 40 m squares turn the face to a smooth
    // slope, so its rock stands in, always drawn, a little inside the real blocks
    super::quarry::far(&mut out.hard, n, x0, z0);
    for pl in n.layout.places.iter().filter(|p| p.half == 0.0 && inside(x0, z0, [p.x, p.z])) {
        place_far(&mut out, pl);
    }
    // Mallone's warehouse on the staithe and its two cranes (`town/docks.rs`), drawn only where
    // the real tile is not: the warehouse is hollow
    if let Some((ox, oz, gy)) = crate::docks::origin().filter(|o| inside(x0, z0, [o.0, o.1])) {
        use crate::docks::*;
        far::col(&mut out.soft, 0x7d868c).cuboid(v3(ox, gy + EAVES * 0.5 - 0.3, oz), v3(HALF_X * 2.0 - 0.6, EAVES, HALF_Z * 2.0 - 0.6));
        far::col(&mut out.soft, 0x6a7074).cuboid(v3(ox, gy + EAVES + 0.7, oz), v3(HALF_X * 2.0 - 0.6, 1.6, HALF_Z * 1.4));
        for (x, z) in [(-30.0, 31.0), (31.0, 30.0)] {
            let (cx, cz) = (ox + x, oz + z);
            far::col(&mut out.soft, 0xc9a53a).cuboid(v3(cx, gy + 5.5, cz), v3(6.0, 11.0, 6.0));
            far::col(&mut out.soft, 0xc9a53a).cuboid(v3(cx, gy + 19.0, cz + 10.0), v3(0.9, 14.0, 0.9));
        }
        for (x, z) in LAMPS {
            speck(&mut out.lit_soft, 0xffb45a, v3(ox + x, gy + LAMP_H - 0.1, oz + z), 1.1);
        }
    }
    // the street lamps, where the tile puts them (`lamp_spots`), and coloured bulbs strung along
    // the Front
    for e in n.edges_in(x0, z0, x0 + CELL, z0 + CELL) {
        let ed = &n.edges[e as usize];
        let c = ed.class;
        let town_class = matches!(c, Class::Main | Class::Street | Class::Estate | Class::Terrace | Class::Dual);
        if !town_class && c != Class::A {
            continue;
        }
        for (at, side) in lamp_spots(n, e) {
            let (p, d) = ed.at(at);
            if !inside(x0, z0, p) {
                continue;
            }
            let q = add(p, mul(left(d), side * lamp_off(c)));
            let gy = ground_y(q[0], q[1]);
            speck(&mut out.lit_soft, 0xffb45a, v3(q[0], gy + 7.93, q[1]), 1.1);
            // and the pool of sodium light it throws on the road (seen from afar, the streets
            // are lines of orange)
            let r = 6.5;
            out.lit_soft.uv_fix = Some(pal_uv(0x3a1c06));
            out.lit_soft.quad_n([v3(p[0] - r, gy + 0.05, p[1] + r), v3(p[0] + r, gy + 0.05, p[1] + r), v3(p[0] + r, gy + 0.05, p[1] - r), v3(p[0] - r, gy + 0.05, p[1] - r)], [(0.0, 0.0); 4], [Vector3::y(); 4]);
        }
        if n.name(e) == "The Front" {
            for (q, y, hex) in front_bulbs(n, e, x0, z0) {
                speck(&mut out.lit_soft, hex, v3(q[0], y, q[1]), 0.4);
            }
        }
    }
    // woods
    let lay = &n.layout;
    scatter(x0, z0, 20.0, 414, |p, h| {
        if lay.land(p) != Use2::Country || p[0] > lay.shore(p[1]) - 70.0 {
            return;
        }
        let land = field_land(field_at(p).0);
        // (on a hill, where its wood is: `hill_wood`, as the near tile plants it)
        let wooded = if hill_cover(p).is_some() { hill_wood(p, land) } else { matches!(land, Land::Wood | Land::Pines) };
        // (the stand-in keeps off the railway as the trees do, `Gen::tree_kind`)
        if wooded && lay.rail_dist(p, RAIL_TREE_CLEAR + 4.0) >= RAIL_TREE_CLEAR + 4.0 {
            far::blob(&mut out.soft, p[0], p[1], 10.0 + (h % 5) as f32, land == Land::Pines, h % 3);
        }
    });
    far_hedges(&mut out.soft, n, x0, z0);
    out
}

/// The field hedges from afar, where the real tile is not drawn: every 8 m piece of a boundary
/// that is a hedge as a low dark ridge of two faces, as high as the hedge is at its middle and
/// a little wider than its body, in one of a few greens by its line. (Asked of each piece's middle,
/// not every two metres as the tile asks, so a ridge may run a few metres further at a lane.)
fn far_hedges(g: &mut crate::meshgen::Geo, n: &Net, x0: f32, z0: f32) {
    let lay = &n.layout;
    let open = |p: P| lay.land(p) == Use2::Country && p[0] < lay.shore(p[1]) - 70.0;
    let (fi0, fj0) = (((x0 - FIELD) / FIELD).floor() as i32, ((z0 - FIELD) / FIELD).floor() as i32);
    let (fi1, fj1) = (((x0 + CELL + FIELD) / FIELD).floor() as i32, ((z0 + CELL + FIELD) / FIELD).floor() as i32);
    for fj in fj0..=fj1 {
        for fi in fi0..=fi1 {
            let id = (fi, fj);
            let poly = field_poly(id);
            let me = field_land(id);
            let m = poly.len();
            for k in 0..m {
                let ((p, nb), (q, _)) = (poly[k], poly[(k + 1) % m]);
                let other = field_land(nb);
                if nb <= id || me == Land::Moor || other == Land::Moor {
                    continue;
                }
                let len = dist(p, q);
                let near = p[0].max(q[0]) > x0 && p[0].min(q[0]) < x0 + CELL && p[1].max(q[1]) > z0 && p[1].min(q[1]) < z0 + CELL;
                if len < 6.0 || !near {
                    continue;
                }
                let d = unit(sub(q, p));
                let l = hedge::Line::new(p, q, false);
                let lf = left(d);
                let hex = [0x2c4224, 0x31482a, 0x283c20][(l.key % 3) as usize];
                for (s0, s1, _, _) in pieces(0.0, len) {
                    let mid = add(p, mul(d, (s0 + s1) * 0.5));
                    // (nor on the railway or in a farmstead, as the tile's own hedges, `field_boundaries`)
                    if !inside(x0, z0, mid) || !open(mid) || ruggedness(mid[0], mid[1]) > 0.4 || !off_road(n, mid, 1.5) || in_allotments(mid) || in_coursing(mid) || lay.rail_dist(mid, RAIL_HEDGE_CLEAR) < RAIL_HEDGE_CLEAR || super::farm::in_farmstead(mid, 1.0) {
                        continue;
                    }
                    let (h, w) = l.far_shape((s0 + s1) * 0.5);
                    let at = |s: f32, x: f32, y: f32| {
                        let c = add(add(p, mul(d, s)), mul(lf, x));
                        v3(c[0], ground_y(c[0], c[1]) + y, c[1])
                    };
                    let (a0, b0) = (at(s0, w, -0.2), at(s1, w, -0.2));
                    let (a1, b1) = (at(s0, 0.0, h), at(s1, 0.0, h));
                    let (a2, b2) = (at(s0, -w, -0.2), at(s1, -w, -0.2));
                    far::col(g, hex).quad([a0, b0, b1, a1], [(0.0, 0.0); 4]);
                    far::col(g, hex).quad([a1, b1, b2, a2], [(0.0, 0.0); 4]);
                }
            }
        }
    }
}

/// The illuminations along the Front: coloured bulbs on a line strung from post to post on the
/// sea side, sagging between them. Each is (where, its height, its colour); the posts are every
/// 24 m, the bulbs a metre and a half apart. The same for the real tile and the far map.
fn front_bulbs(n: &Net, e: u32, x0: f32, z0: f32) -> Vec<(P, f32, u32)> {
    const COLS: [u32; 5] = [0xff3020, 0x30ff40, 0x3060ff, 0xffd020, 0xff40c0];
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let o = c.half() + c.verge() + c.pavement() - 0.4;
    let mut out = vec![];
    let (s0, s1) = (ed.ta + 2.0, ed.len - ed.tb - 2.0);
    let mut s = s0;
    let mut k = 0usize;
    while s < s1 {
        let (p, d) = ed.at(s);
        let l = left(d);
        // the sea is east: the side whose normal points that way
        let side = if l[0] > 0.0 { 1.0 } else { -1.0 };
        let q = add(p, mul(l, side * o));
        let t = ((s - s0) % 24.0) / 24.0;
        let sag = 1.4 * 4.0 * t * (1.0 - t);
        if inside(x0, z0, q) {
            out.push((q, ground_y(q[0], q[1]) + 6.6 - sag, COLS[k % 5]));
        }
        s += 1.5;
        k += 1;
    }
    out
}

/// The posts of the illuminations along the Front (every 24 m on the sea side), for the tile.
fn front_posts(n: &Net, e: u32, x0: f32, z0: f32) -> Vec<P> {
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let o = c.half() + c.verge() + c.pavement() - 0.4;
    let (s0, s1) = (ed.ta + 2.0, ed.len - ed.tb - 2.0);
    let mut out = vec![];
    let mut s = s0;
    while s < s1 {
        let (p, d) = ed.at(s);
        let l = left(d);
        let side = if l[0] > 0.0 { 1.0 } else { -1.0 };
        let q = add(p, mul(l, side * o));
        if inside(x0, z0, q) {
            out.push(q);
        }
        s += 24.0;
    }
    out
}

/// The road network and the rest of the layout as JSON for the page's map: places as before,
/// and every road as a polyline with its class and name.
pub fn map_json() -> String {
    let n = roads::net();
    let esc = |s: &str| s.replace('\\', "").replace('"', "'");
    let line = |o: &mut String, pts: &[P], step: usize| {
        o.push('[');
        let m = pts.len();
        let mut k = 0;
        loop {
            let _ = write!(o, "{}{:.0},{:.0}", if k == 0 { "" } else { "," }, pts[k][0], pts[k][1]);
            if k == m - 1 {
                break;
            }
            k = (k + step).min(m - 1);
        }
        o.push(']');
    };
    let mut o = String::from("{\"lm\":[");
    // (not the soft clocks: they are for finding, `clocks.rs`)
    for (k, p) in n.layout.places.iter().filter(|p| p.kind != crate::clocks::KIND).enumerate() {
        let _ = write!(o, "{}[{:.0},{:.0},\"{}\",\"{}\"]", if k == 0 { "" } else { "," }, p.x, p.z, esc(&p.kind), esc(&p.name));
    }
    o.push_str("],\"roads\":[],\"net\":[");
    for (k, e) in n.edges.iter().enumerate() {
        let _ = write!(o, "{}[{},{},", if k == 0 { "" } else { "," }, e.class as u8, e.name);
        line(&mut o, &e.pts, 3);
        o.push(']');
    }
    o.push_str("],\"names\":[");
    for (k, s) in n.names.iter().enumerate() {
        let _ = write!(o, "{}\"{}\"", if k == 0 { "" } else { "," }, esc(s));
    }
    o.push_str("],\"water\":[");
    for (k, w) in n.layout.water.iter().enumerate() {
        let _ = write!(o, "{}[{:.0},", if k == 0 { "" } else { "," }, w.width);
        line(&mut o, &w.pts, 4);
        o.push(']');
    }
    o.push_str("],\"rail\":[");
    for (k, r) in n.layout.rail.iter().enumerate() {
        o.push_str(if k == 0 { "" } else { "," });
        line(&mut o, &r.pts, 6);
    }
    o.push_str("],\"areas\":[");
    for (k, a) in n.layout.areas.iter().enumerate() {
        let _ = write!(o, "{}[\"{}\",\"{}\",", if k == 0 { "" } else { "," }, esc(&a.kind), esc(&a.name));
        line(&mut o, &a.poly, 1);
        o.push(']');
    }
    o.push_str("],\"districts\":[");
    for (k, d) in n.layout.districts.iter().enumerate() {
        let _ = write!(o, "{}[{},\"{}\",", if k == 0 { "" } else { "," }, d.pattern as u8, esc(&d.name));
        line(&mut o, &d.poly, 1);
        o.push(']');
    }
    o.push_str("],\"coast\":");
    line(&mut o, &n.layout.coast, 1);
    o.push('}');
    o
}

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod invariants;

/// The level crossings: panels, barriers, lights, signs (`signals.rs` says where and when).
mod lxing;
