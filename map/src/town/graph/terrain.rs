//! The ground of a tile: what covers the land, the paving laid over it, and the squares it is
//! drawn in, with the water lying on them.
use super::*;

/// How far over a beck's water its bank is mud and shingle (or stone in town).
pub(super) const BANK_BAND: f32 = 0.9;

/// What the ground is covered with at a point.
pub(in crate::town) fn ground_tex(n: &Net, p: P) -> usize {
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
            // a building site: its topsoil stripped to the clay under it, and heaped (the heaps
            // are the layout's `rise` lines on it)
            "newbuild" if lay.rises.iter().map(|r| r.at(p)).sum::<f32>() > 0.35 => T_TOPSOIL,
            "newbuild" => T_SUBSOIL,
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
pub(super) fn ground_cover(n: &Net, gr: &ground::Ground, p: P) -> usize {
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
        // (by every road within reach, not the nearest alone, and wider by degrees as the road
        // stands higher: the band jumped from 2.6 m to 14 m where the nearest road changed or
        // rose past 1.2 m over the land, and its edge was a staircase of the ground's squares
        // beside the road, Moor Road at Leazes Gate)
        let mut near: Vec<(u32, f32, f32)> = vec![];
        n.segs_near(p[0], p[1], 34.0, |e, k| {
            let ed = &n.edges[e as usize];
            if matches!(ed.class, Class::Track | Class::Path | Class::Alley) {
                return;
            }
            let (d, f) = seg_dist(p, ed.pts[k as usize], ed.pts[k as usize + 1]);
            let s = ed.cum[k as usize] + (ed.cum[k as usize + 1] - ed.cum[k as usize]) * f;
            match near.iter_mut().find(|q| q.0 == e) {
                Some(q) if d < q.1 => *q = (e, d, s),
                Some(_) => {}
                None => near.push((e, d, s)),
            }
        });
        let verge = near.iter().any(|&(e, d, s)| {
            let c = n.edges[e as usize].class;
            let beyond = d - c.corridor();
            // how far the road stands above the land it crosses here
            let lifted = gr.profile(n, e, s) - ground::base(p[0], p[1]);
            // (not on the open moor, where a road along a hillside stands that far over the
            // land on its downhill side for a mile, and the heather comes up to the verge: Raven
            // Howe Road ran between stripes of lawn and moor as the land rolled past the 1.2 m;
            // a real embankment there is `raised`, above)
            let bank = if t != T_MOOR { smooth01((lifted - 1.2) / 0.6) } else { 0.0 };
            beyond < 2.6 + (10.4 + lifted.max(0.0) * 1.2) * bank
        });
        if verge { T_GRASS } else { t }
    } else {
        t
    };
    if matches!(t, T_GRASS | T_FIELD) && under_road(n, gr, p) { T_TARMAC } else { t }
}

/// A paved footprint that a builder lays over the land a little above the ground (`Gen::top`):
/// its corners in order round it, and its box.
pub(super) struct Paved {
    pub(super) q: Vec<P>,
    pub(super) bb: (f32, f32, f32, f32),
}

/// Every paved footprint laid over the land: the square of each named place's site that
/// `build_site` paves (the supermarkets, the bus station, the pubs, HMP North Sands ...), each
/// farm's concrete yard (`build_spot`), the station's forecourt, the aprons of the council garage
/// courts. The ground under them is otherwise the land's own cover, grass wherever the site stands
/// over a field or a verge, and the WebGPU client grows tufts on every grass triangle: they came
/// up through the paving (the apron at the foot of HMP North Sands' wall on the Coast Road, whose
/// site runs out over the field beyond the wall).
pub(super) fn paved_list() -> &'static Vec<Paved> {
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
            // and what the kind lays besides (`PlaceKind::paved`: a farm's yard, the station's forecourt)
            if let Some(paved) = place_kind(&pl.kind).paved {
                paved(n, pl, &mut poly);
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
pub(super) fn paved(p: P, m: f32) -> bool {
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
pub fn hard_ground(x: f32, z: f32) -> bool {
    let (n, gr) = (roads::net(), ground::ground());
    let p = [x, z];
    !off_road(n, p, 0.0) || paved(p, 0.0) || !matches!(ground_cover(n, gr, p), T_GRASS | T_FIELD | T_MOOR)
}

/// Is a point under the surface a road draws for itself: its carriageway, verges and pavements
/// (a verge is drawn as its own strip of grass, which has tufts of its own), a junction's, a
/// roundabout's ring (not its island) or a turning head's? Not under a bridge's span, where the
/// land goes on beneath the deck. The edge is drawn in a little, so the ground's cut hides under
/// the road's own edge and tufts grow right up to it.
pub(super) fn under_road(n: &Net, gr: &ground::Ground, p: P) -> bool {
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
        // (nor a track's, which draws no verge: a stripe of bare tarmac ran along each side of
        // every track through the grass)
        let drawn = if c == Class::A && !in_town(n, p) { c.half() + c.verge() } else if c == Class::Track { c.half() } else { c.corridor() };
        // (past a road's end with the pavement across it, `end_kerb`, the corners of that too)
        if d >= drawn.hypot(end_pave(c)) - IN {
            return;
        }
        let s = ed.cum[k] + (ed.cum[k + 1] - ed.cum[k]) * t;
        let end = if t <= 0.0 && k == 0 { Some(ed.a) } else if t >= 1.0 && k == last { Some(ed.b) } else { None };
        // (out in the country, at a junction of three roads or more, short of the end of a
        // road's strip or past its end, only under the junction's own outline: the band each
        // road would draw there ran on past the junction's corners where another road leaves
        // alongside it, Leazes Gate's mouth off Moor Road, and behind the end of a wide road
        // across the narrower one it meets, in a half circle of bare tarmac). Only where no road
        // into it draws pavements, which go round its corners outside that outline (a main road
        // just outside a district, High Street, would have had grass under its pavements).
        let junction = if s < ed.ta { Some(ed.a) } else if s > ed.len - ed.tb { Some(ed.b) } else { None }.filter(|&ni| {
            let nd = &n.nodes[ni as usize];
            let bare = |o: &(u32, bool)| matches!(n.edges[o.0 as usize].class, Class::A | Class::Lane | Class::Track | Class::Path);
            nd.out.len() >= 3 && nd.r == 0.0 && !in_town(n, [nd.x, nd.z]) && nd.out.iter().all(bare)
        });
        if let Some(ni) = junction {
            let rim = &rims(n)[ni as usize];
            hit = rim.len() >= 3 && roads::poly_contains(&rim, p) && roads::poly_dist(&rim, p) > IN && !gr.under_deck(e, s, p) && !gr.over_beck(e, s);
            return;
        }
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
                // (and out in the country only under the junction's outline, `junction` above:
                // behind the end of a wide street across the lane it meets, Viaduct Road at Raven
                // Howe Road)
                _ if !in_town(n, [n.nodes[ni as usize].x, n.nodes[ni as usize].z]) => {
                    let rim = &rims(n)[ni as usize];
                    d < c.half() && (rim.len() < 3 || roads::poly_contains(rim, p))
                }
                _ => d < c.half(),
            },
        };
        // (under a bridge the road below is the one, wherever the deck's centre line is nearer:
        // not the deck over it, `Ground::under_deck`; nor a road carried over a beck)
        hit = ok && !gr.under_deck(e, s, p) && !gr.over_beck(e, s);
    });
    hit
}

/// Every junction's outline (`Net::junction_rim`), worked out once.
fn rims(n: &Net) -> &'static Vec<Vec<P>> {
    static RIMS: std::sync::OnceLock<Vec<Vec<P>>> = std::sync::OnceLock::new();
    RIMS.get_or_init(|| (0..n.nodes.len() as u32).map(|ni| n.junction_rim(ni)).collect())
}

/// One square of the ground whose corners are covered with different things (`kq`, in the order
/// of the corners `v`): halved `depth` times, and then each small square is cut along the line
/// where the cover changes, found by bisection along its sides. Every new corner lies on the
/// square's own surface (the two triangles of `ground::lattice_y`, what `ground::height`
/// answers; normals are interpolated across it), and every piece is cut again along the
/// square's diagonal, so that it lies on one triangle and is flat: nothing opens up between it
/// and its neighbours, and nothing stands proud of the ground that things stand on.
pub(super) fn mixed_ground(p: &mut Parts, cover: &dyn Fn(P) -> usize, v: [V3; 4], nq: [V3; 4], kq: [usize; 4], depth: u32) {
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
pub(in crate::town) fn abutment_square(p: &mut Parts, cover: &dyn Fn(P) -> usize, v: [V3; 4], line: (P, P), sink: f32) {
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
pub(in crate::town) fn scatter(x0: f32, z0: f32, sp: f32, salt: u32, mut f: impl FnMut(P, u32)) {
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
pub(in crate::town) fn off_road(n: &Net, p: P, m: f32) -> bool {
    n.nearest(p[0], p[1], 26.0).map_or(true, |h| h.d > n.edges[h.edge as usize].class.corridor() + m) && !n.nodes_in(p[0] - 30.0, p[1] - 30.0, p[0] + 30.0, p[1] + 30.0).iter().any(|i| {
        let nd = &n.nodes[*i as usize];
        nd.r > 0.0 && dist([nd.x, nd.z], p) < nd.r + 3.0 + m
    })
}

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
pub(super) fn water_flowing(geo: &mut crate::meshgen::Geo, v: [V3; 4]) {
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
