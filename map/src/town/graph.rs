//! One 80 m tile of the town, built on the road graph (`crate::roads`). Tiles are only buckets
//! for streaming: nothing in them follows their edges.
//! A tile holds the ground inside it (textured by what the land is), the stretches of road,
//! junctions and railway whose middle falls in it, the buildings of the plots and named places
//! whose middle does, the open spaces' furniture, and the fields, hedges and woods of the
//! country. The houses, shops, sheds and landmarks are the same builders the lattice town uses,
//! handed a frame at the plot's own angle.
use super::*;
use crate::roads::layout::{Land as Use2, Pattern, PlotKind};
use crate::roads::{self, add, dist, dot, ground, left, lerp, mul, seg_dist, sub, unit, Class, Net, NodeKind, Surface, P};
use crate::roads::hill::Cover;
use std::fmt::Write;
use crate::grid::{CELL, cell_of, road_x, road_z};
use crate::math::{Rng, hash, smooth01};
use super::layers::{self, Layer};

// The parts of a tile, each built by its own file; `gen_tile` (below) puts them together.

// The ground: its cover, the paving laid over it, its squares and the water on them.
mod terrain;
pub use terrain::*;
// The country: fields, hedges and walls, woods, flocks.
mod fields;
pub use fields::*;
// The roads between the junctions: surfaces, kerbs, paint, lamps.
mod edges;
pub use edges::*;
// The footpaths.
mod paths;
use paths::*;
// The junctions.
mod nodes;
use nodes::*;
// The railway's track.
mod rails;
use rails::*;
// The bridges over roads, the railway and the becks.
mod bridges;
use bridges::*;
// The viaducts.
mod viaducts;
pub(super) use viaducts::*;
// The plots' buildings.
mod plots;
pub(super) use plots::*;
// The named places' sites and spots.
mod sites;
pub use sites::*;
// The open spaces.
mod areas;
use areas::*;
// The Front and the quays.
mod shore;
pub(super) use shore::*;

/// Height of a carriageway's skin above the graded ground under it, and of paint above that.
const SKIN: f32 = 0.04;
/// The same, for what stands a vehicle on a bridge's deck (`footing`'s `Asker::Wheel`).
pub const ROAD_SKIN: f32 = SKIN;
const PAINT: f32 = 0.075;
const WHITE: u32 = 0xdcdcd4;
const YELLOW: u32 = 0xd8b83a;

pub(super) fn inside(x0: f32, z0: f32, p: P) -> bool {
    p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL
}

// ---------------------------------------------------------------------------------------------
// The tile
// ---------------------------------------------------------------------------------------------

/// Colliders belong to the tile their middle is in.
fn keep_own(c: &mut Cell, x0: f32, z0: f32) {
    // (the tile of the sands keeps the pier's railings, seats and pavilion east of it too, out
    // over the sea, where the tiles build nothing: `gen_beach` builds the pier)
    let pier = |p: [f32; 2]| crate::town::pier_z().is_some_and(|z| (p[1] - z).abs() < 12.0 && x0 < crate::world::BEACH0 && x0 + CELL > crate::world::BEACH0);
    let own = |p: [f32; 2]| inside(x0, z0, p) || (p[0] >= x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL && pier(p));
    c.colliders.retain(|k| own([(k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5]));
    c.obbs.retain(|k| own([k.cx, k.cz]));
    c.screens.retain(|k| own([k.0.cx, k.0.cz]));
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
    // what stands along the country lanes: walls, hedge banks, gateways (`graph/roadside.rs`)
    layers::mark(&g, Layer::Country);
    for e in n.edges_in(x0 - 14.0, z0 - 14.0, x0 + CELL + 14.0, z0 + CELL + 14.0) {
        roadside::roadside(&mut g, n, e, x0, z0);
        roadside::wear(&mut g, n, gr, e, x0, z0);
        roadside::verge_plants(&mut g, n, gr, e, x0, z0);
    }
    layers::mark(&g, Layer::Ground);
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
    // (and a place next door that reaches over, a farm's farmstead: `PlaceKind::reach`)
    for (k, pl) in n.layout.places.iter().enumerate() {
        let r = place_kind(&pl.kind).reach;
        if r > 0.0 && !inside(x0, z0, [pl.x, pl.z]) && pl.x > x0 - r && pl.x < x0 + CELL + r && pl.z > z0 - r && pl.z < z0 + CELL + r {
            layers::reach(&scratch, Layer::Site(&pl.kind));
            build_spot(&mut scratch, n, k);
            scratch.p = Parts::default();
        }
    }
    // (and the bridges and viaducts of the tiles round this one: a parapet, an abutment or a
    // wing wall whose middle is over the edge, in this tile, is this tile's to keep. It was
    // nobody's: the parapet of a small bridge by a tile's edge was solid on one side of the
    // road only, and he walked off the other into the beck)
    layers::reach(&scratch, Layer::Structures);
    for (dx, dz) in [(-1.0f32, -1.0f32), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)] {
        let (nx, nz) = (x0 + dx * CELL, z0 + dz * CELL);
        bridges(&mut scratch, n, gr, nx, nz);
        beck_bridges(&mut scratch, n, gr, nx, nz);
        viaducts(&mut scratch, n, gr, nx, nz);
        scratch.p = Parts::default();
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
// What the far map, the wheels and the page ask
// ---------------------------------------------------------------------------------------------

/// What a vehicle stands on where the roads lay something (`footing`'s `ROADS`, for a wheel), in
/// two parts: the level of the carriageway there, as the tile draws it (`road_top`'s own strips
/// and junctions), carried on across a pavement, a kerbed verge or a central reservation at the
/// level of the carriageway beside it; and the kerb, how far what is drawn there stands over
/// that level (a pavement's or a kerbed verge's height over the road, nothing on the
/// carriageway: within a road's carriageway a wheel is on it, though a corner's paving or the
/// next road's runs on over its edge). A wheel stands on the two together, the top as it is
/// drawn; the slope a vehicle is tilted to is the first's alone, which has no step in it at a
/// kerb. The ground is
/// laid under all of these, and where roads meet on a slope as much as `ground::SINK_MAX`
/// under them (`Ground::sink`), so a vehicle stood on the ground there sinks into the road.
/// `None` where they lay nothing a wheel is held up by: off the roads, on a footpath, a
/// roundabout's island, under a bridge's span.
///
/// It is what is drawn and nothing else: roads that lie over each other are laid at one height
/// (`ground::meet`), so the carriageway has no step to keep a vehicle off. (It was held within
/// 0.3 m of the ground as graded, to carry it across the steps of a metre and more where the
/// bypass's slip roads and the track along South Road were laid through the roads they leave.)
pub(crate) fn wheel_top(x: f32, z: f32) -> Option<(f32, f32)> {
    let (hi, kerbed, level) = laid_kerbed(roads::net(), x, z, true)?;
    // (where a carriageway is laid a wheel is on it, whatever paving of another road's runs
    // over its edge; a speed hump is a kerb under the tyre, so that a vehicle is lifted and
    // tipped by the ones its wheels are on, `sim::parking::kerb_lift`)
    Some((hi, if level { hump_at(roads::net(), x, z) } else { kerbed - hi }))
}

/// How high a speed hump stands over the carriageway at a point (`roads::humps`): nothing but
/// on one.
fn hump_at(n: &Net, x: f32, z: f32) -> f32 {
    if n.layout.humps.is_empty() {
        return 0.0;
    }
    n.nearest_where(x, z, 7.0, |e, _| !roads::humps::on(e).is_empty()).map_or(0.0, |h| roads::humps::rise(h.edge, h.s, h.off))
}

/// The top of what the road builders lay at a point, the height a foot or a wheel stands at on
/// it (`footing`'s `ROADS`), and the band of the road it is in (`Net::surface`). Along a road's
/// own strips it is the strip `edge_surface` lays there between the same two cross-sections
/// (`stretch`, `band_span`, `band_top`, `ribbon_y`; a footpath's flags, treads and worn scar,
/// `path_top`); at a junction, a turning head, a road's end or a roundabout it is the surface
/// `node_surface` lays there, read off its own triangles (`junction_top`): so neither can part
/// from what is drawn. The highest where several lay something (the corners' paving runs a
/// little out along the roads). `None` where they lay nothing: off the roads, by an A road with
/// no pavement drawn, on a bridge's span over a road or the railway (its deck is not what
/// stands on the ground under it).
pub(crate) fn road_top(x: f32, z: f32) -> (Surface, Option<f32>) {
    let n = roads::net();
    // (feet are on a speed hump where there is one)
    (n.surface(x, z).0, laid(n, x, z, false).map(|y| y + hump_at(n, x, z)))
}

/// `road_top`'s height, the highest of what is laid at the point: for feet the tops as they
/// are laid, for `wheels` with every kerb pressed flat (`wheel_top`).
fn laid(n: &Net, x: f32, z: f32, wheels: bool) -> Option<f32> {
    laid_kerbed(n, x, z, wheels).map(|t| t.0)
}

/// `laid`, and with it the highest of the same tops with their kerbs left standing (for feet
/// the two are one), and whether the point is on a carriageway: any of them is laid at the
/// carriageway's level, with no kerb (a carriageway, a junction's tarmac), or it is within a
/// road's carriageway.
fn laid_kerbed(n: &Net, x: f32, z: f32, wheels: bool) -> Option<(f32, f32, bool)> {
    let gr = ground::ground();
    let mut top = junction_top(n, x, z, wheels);
    // every road whose strips the point may be on, not only the nearest (where two meet, one's
    // pavement may run on over the edge of the other's carriageway): each one's nearest point
    // to it, how far off and to which side, how far along, and whether it is past an end
    let mut near: Vec<(u32, f32, f32, f32, bool)> = vec![];
    // (within a road's carriageway, whether or not its own strip is laid just there: by a
    // junction, at a seam)
    let mut carriageway = false;
    n.segs_near(x, z, 22.0, |e, k| {
        let ed = &n.edges[e as usize];
        let (p0, p1) = (ed.pts[k as usize], ed.pts[k as usize + 1]);
        let (d, t) = seg_dist([x, z], p0, p1);
        let along = ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * t;
        let side = if dot(sub([x, z], lerp(p0, p1, t)), left(unit(sub(p1, p0)))) < 0.0 { -1.0 } else { 1.0 };
        let past = (k == 0 && t <= 0.0) || (k as usize + 2 == ed.pts.len() && t >= 1.0);
        match near.iter_mut().find(|q| q.0 == e) {
            Some(q) if d < q.1 => *q = (e, d, side, along, past),
            Some(_) => {}
            None => near.push((e, d, side, along, past)),
        }
    });
    for (e, d, side, along, past) in near {
        let ed = &n.edges[e as usize];
        let (lo, hi) = strip(n, e);
        // (a footpath over a hill is worn wider than itself, `braids`; near an end of the
        // strips, or past an end of the road, or by a bend, where their mitred and square ends
        // and the nearest point on the road's line part, only where a strip is laid)
        let inside = !past && along >= lo && along <= hi;
        // (within its carriageway anywhere along it: between the end of its strips and a
        // junction, and at an end that is kerbed across)
        carriageway |= ed.class != Class::Path && ed.class.band(d) == Surface::Carriageway;
        if along < lo - 3.0 || along > hi + 3.0 || d > ed.class.corridor().max(ed.class.half() * 1.6 + 2.3) {
            continue;
        }
        let along = along.clamp(lo, hi);
        let y = if ed.class == Class::Path {
            if wheels {
                continue;
            }
            path_top(n, gr, e, along, x, z).map(|y| (y, y, false))
        } else {
            // on the very strip `edge_surface` lays between the two sections either side (or
            // the stretch before or after, by a bend)
            let band = ed.class.band(d);
            let (o0, o1) = band_span(ed.class, band, side);
            // (for a wheel a band is laid at the carriageway's level, `SKIN`, and what it is
            // drawn over that is its kerb)
            let kerb = std::cell::Cell::new(0.0f32);
            let up = |a: &Sec, b: &Sec| {
                band_top(ed.class, band, edge_paved(n, ed.class, lerp(a.p, b.p, 0.5))).map(|up| {
                    let flat = if wheels { up.min(SKIN) } else { up };
                    kerb.set(up - flat);
                    flat
                })
            };
            let y = on_stretches(n, gr, e, along, |a, b| ribbon_y(a, b, o0, o1, up(a, b)?, x, z)).or_else(|| {
                let (a, b) = stretch(n, gr, e, along);
                Some(gr.profile(n, e, along) + up(&a, &b)?).filter(|_| inside)
            });
            y.map(|y| (y, y + kerb.get(), kerb.get() == 0.0))
        };
        // (a bridge's deck is stood on only where nobody could be under it: a culvert's, not
        // a span over a road or the railway, under which they are on the ground: all of it,
        // out to the corners of a deck that crosses skew, `Ground::under_deck`)
        let Some((y, kerbed, level)) = y.filter(|(y, _, _)| !(gr.on_span(e, along) || gr.under_deck(e, along, [x, z])) || *y - ground_y(x, z) < DECK_UNDER) else { continue };
        top = Some(top.map_or((y, kerbed, level), |t| (t.0.max(y), t.1.max(kerbed), t.2 || level)));
    }
    top.map(|t| (t.0, t.1, t.2 || carriageway))
}

/// How high a bridge's deck may stand over the ground under it and still be what people at
/// that point stand on (`road_top`): too low for anyone to walk under.
const DECK_UNDER: f32 = 1.8;

/// How far from a junction's middle `node_surface` may lay anything (`junction_top` looks no
/// further; a test holds every junction to it).
pub(crate) const JUNCTION_REACH: f32 = 48.0;

/// The walking surfaces one junction's `node_surface` lays (its tarmac, paving and grass; not
/// its kerbs' faces or lamps), as triangles, and the square they lie in.
pub(crate) struct JunctionTops {
    pub(crate) bb: [f32; 4],
    pub(crate) tris: Vec<[V3; 3]>,
    /// How far each of them stands over the carriageway beside it, for a wheel (`wheel_top`):
    /// nothing for tarmac and cobbles, a kerb for a corner's paving or kerbed grass, 3 cm for
    /// the grass verges round an unpaved corner, a reservation's height; `None` for what
    /// holds no wheel up (a roundabout's island: a vehicle goes through it at the road's level).
    pub(crate) kerb: Vec<Option<f32>>,
}

/// The textures of what is walked on at a junction.
const WALKED: [usize; 6] = [T_TARMAC, T_BINDER, T_PAVE, T_GRASS, T_SCAR, T_COBBLE];

/// A junction's `JunctionTops`, built by its own builder the first time it is asked for (in a
/// builder of its own, apart from any tile) and kept.
pub(crate) fn junction_tops(ni: u32) -> std::sync::Arc<JunctionTops> {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};
    static TOPS: OnceLock<Mutex<HashMap<u32, Arc<JunctionTops>>>> = OnceLock::new();
    let tops = TOPS.get_or_init(Default::default);
    if let Some(t) = tops.lock().unwrap().get(&ni) {
        return t.clone();
    }
    let n = roads::net();
    let nd = &n.nodes[ni as usize];
    let (ci, cj) = cell_of(nd.x, nd.z);
    let p = layers::aside(|| {
        let mut g = new_gen(ci, cj, cell_kind(ci, cj));
        node_surface(&mut g, n, ground::ground(), ni);
        g.p
    });
    let mut bb = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let mut tris = vec![];
    let mut kerb = vec![];
    // what its grass is: a dual carriageway's reservation carried through (between the ends of
    // its two roads), the verges round the corners of a junction none of whose corners is
    // paved, 3 cm up, or a paved corner's kerbed verge
    let end = |k: usize| {
        let (e, at_b) = nd.out[k];
        let ed = &n.edges[e as usize];
        ed.at(if at_b { ed.len - ed.tb } else { ed.ta }).0
    };
    let round = n.round(ni);
    let class = |k: usize| n.edges[round[k % round.len()].0 as usize].class;
    let through = nodes::reservation(n, ni).map(|(k0, k1)| (end(k0), end(k1)));
    let town = edges::in_town(n, [nd.x, nd.z]);
    let paved = (0..nd.out.len()).any(|k| nodes::corner_paved(town, class(k), class(k + 1)));
    for (tex, geo) in p.tex.iter().filter(|(t, _)| WALKED.contains(t)) {
        for tri in &geo.t {
            let v = tri.0.map(|k| geo.v[k as usize].position);
            // (upward, as seen from above: not a kerb's face)
            if ((v[1].x - v[0].x) * (v[2].z - v[0].z) - (v[2].x - v[0].x) * (v[1].z - v[0].z)).abs() < 1e-6 {
                continue;
            }
            let mid = [(v[0].x + v[1].x + v[2].x) / 3.0, (v[0].z + v[1].z + v[2].z) / 3.0];
            let k = if [T_TARMAC, T_BINDER, T_COBBLE, T_SCAR].contains(tex) {
                Some(0.0)
            } else if *tex == T_GRASS && nd.kind == NodeKind::Roundabout {
                None
            } else if *tex == T_GRASS && through.is_some_and(|(a, b)| roads::seg_dist(mid, a, b).0 < Class::Dual.median() + 0.05) {
                Some(nodes::RESERVATION)
            } else if *tex == T_GRASS && !paved {
                Some(0.03)
            } else {
                Some(PAVE_Y)
            };
            for q in &v {
                bb = [bb[0].min(q.x), bb[1].min(q.z), bb[2].max(q.x), bb[3].max(q.z)];
            }
            tris.push(v);
            kerb.push(k);
        }
    }
    let t = Arc::new(JunctionTops { bb, tris, kerb });
    tops.lock().unwrap().insert(ni, t.clone());
    t
}

/// The top of what the junctions near a point lay there (`junction_tops`), if any lays anything;
/// for `wheels`, with the kerbs pressed flat (`JunctionTops::kerb`), and the top with them
/// left standing, and whether any of it has no kerb (its tarmac).
fn junction_top(n: &Net, x: f32, z: f32, wheels: bool) -> Option<(f32, f32, bool)> {
    let r = JUNCTION_REACH;
    let mut best: Option<(f32, f32, bool)> = None;
    for ni in n.nodes_in(x - r, z - r, x + r, z + r) {
        let t = junction_tops(ni);
        if x < t.bb[0] || z < t.bb[1] || x > t.bb[2] || z > t.bb[3] {
            continue;
        }
        for (k, [a, b, c]) in t.tris.iter().enumerate() {
            let kerb = if wheels { t.kerb[k] } else { Some(0.0) };
            let Some(kerb) = kerb else { continue };
            let det = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);
            let s = ((x - a.x) * (c.z - a.z) - (c.x - a.x) * (z - a.z)) / det;
            let u = ((b.x - a.x) * (z - a.z) - (x - a.x) * (b.z - a.z)) / det;
            if s >= -1e-4 && u >= -1e-4 && s + u <= 1.0 + 1e-4 {
                let (y, kerbed) = (a.y + (b.y - a.y) * s + (c.y - a.y) * u - kerb, a.y + (b.y - a.y) * s + (c.y - a.y) * u);
                best = Some(best.map_or((y, kerbed, kerb == 0.0), |b| (b.0.max(y), b.1.max(kerbed), b.2 || kerb == 0.0)));
            }
        }
    }
    best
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
    // (not the soft clocks: they are for finding, `clocks.rs`; nor what stands by the way,
    // `places/wayside.rs`: scenery)
    for (k, p) in n.layout.places.iter().filter(|p| p.kind != crate::town::softclocks::KIND && p.kind != crate::town::WAYSIDE).enumerate() {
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
#[cfg(test)]
mod wheels;

/// The level crossings: panels, barriers, lights, signs (`signals.rs` says where and when).
mod lxing;
// the speed humps as they are drawn (`roads::humps`)
mod humps;
// where roads leave a junction close together out in the country
mod forks;
// what stands along the country lanes: walls, hedge banks, gateways
mod roadside;
pub(super) use roadside::roadside_far;
