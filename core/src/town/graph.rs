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

mod paths;
use paths::*;
mod nodes;
use nodes::*;
mod rails;
use rails::*;
mod bridges;
use bridges::*;
mod sites;
pub use sites::*;
mod plots;
pub(super) use plots::*;
mod viaducts;
pub(super) use viaducts::*;
mod edges;
pub(crate) use edges::*;
mod shore;
pub(super) use shore::*;
mod fields;
pub(crate) use fields::*;
mod terrain;
pub(crate) use terrain::*;

/// Height of a carriageway's skin above the graded ground under it, and of paint above that.
const SKIN: f32 = 0.04;
const PAINT: f32 = 0.075;
const WHITE: u32 = 0xdcdcd4;
const YELLOW: u32 = 0xd8b83a;

pub(super) fn inside(x0: f32, z0: f32, p: P) -> bool {
    p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL
}

// ---------------------------------------------------------------------------------------------
// The country: fields
// ---------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------
// Paving laid over the land
// ---------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------
// Roads
// ---------------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------------
// Buildings
// ---------------------------------------------------------------------------------------------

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

// ---------------------------------------------------------------------------------------------
// The tile
// ---------------------------------------------------------------------------------------------

/// Colliders belong to the tile their middle is in.
fn keep_own(c: &mut Cell, x0: f32, z0: f32) {
    c.colliders.retain(|k| inside(x0, z0, [(k.min_x + k.max_x) * 0.5, (k.min_z + k.max_z) * 0.5]));
    c.obbs.retain(|k| inside(x0, z0, [k.cx, k.cz]));
    c.screens.retain(|k| inside(x0, z0, [k.0.cx, k.0.cz]));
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
