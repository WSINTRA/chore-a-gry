//! Invariants of the newer place builders, in place of (and under) the tile goldens: Beck Lane
//! Ground (`town/stadium.rs`), the allotments (`places/allot.rs`), the supermarkets
//! (`town/superstore.rs`), the camp at Raven Gill (`town/camp.rs`) and the station
//! (`town/station.rs`). Each is built alone, as `gen_tile` builds it, and what it made is
//! checked: everything inside its site, nothing on a road, and solid where it is drawn.
use super::*;
use crate::meshgen::Geo;
use crate::world::{Collider, Obb};

/// What a builder made, built alone.
struct Built {
    name: String,
    g: Gen,
}

/// Builds every named place of a kind alone, as `gen_tile` would (`build_site` for a site,
/// `build_spot` for a place without one).
fn build(kind: &str) -> Vec<Built> {
    let n = roads::net();
    let v: Vec<Built> = n
        .layout
        .places
        .iter()
        .enumerate()
        .filter(|(_, p)| p.kind == kind)
        .map(|(k, pl)| {
            let (ci, cj) = cell_of(pl.x, pl.z);
            let mut g = crate::town::new_gen(ci, cj, crate::world::cell_kind(ci, cj));
            if pl.half > 0.0 {
                build_site(&mut g, n, k);
            } else {
                build_spot(&mut g, n, k);
            }
            Built { name: pl.name.clone(), g }
        })
        .collect();
    assert!(!v.is_empty(), "no {kind} on the map");
    v
}

/// Every geometry a builder drew that stands for something (not the light, the planting or the
/// trees, which are not solid): (which, geometry, offset of its vertices on the map).
fn drawn(g: &Gen) -> Vec<(String, &Geo, V3)> {
    let p = &g.p;
    let mut v: Vec<(String, &Geo, V3)> = vec![("solid".into(), &p.solid, V3::zeros()), ("gloss".into(), &p.gloss, V3::zeros()), ("near".into(), &p.near, V3::zeros())];
    v.extend(p.tex.iter().map(|(t, geo)| (format!("tex {t}"), geo, V3::zeros())));
    v.extend(p.glass.iter().map(|(t, geo)| (format!("glass {t}"), geo, V3::zeros())));
    for s in &p.sliders {
        v.push(("slider".into(), &s.leaf.solid, s.at));
        v.extend(s.leaf.tex.iter().map(|(t, geo)| (format!("slider tex {t}"), geo, s.at)));
        v.extend(s.leaf.glass.iter().map(|(t, geo)| (format!("slider glass {t}"), geo, s.at)));
    }
    v
}

/// Everything else a builder drew, which must still be inside its site: lamps, glow, trees, planting.
fn also_drawn(g: &Gen) -> Vec<&Geo> {
    let p = &g.p;
    let mut v: Vec<&Geo> = vec![&p.glow, &p.lamp];
    v.extend(p.trees.iter());
    v.extend(p.veg.iter().flat_map(|l| l.iter().map(|(_, geo)| geo)));
    v
}

/// The four corners of a solid thing's footprint, and its top.
fn corners_c(o: &Collider) -> ([P; 4], f32) {
    ([[o.min_x, o.min_z], [o.max_x, o.min_z], [o.max_x, o.max_z], [o.min_x, o.max_z]], o.h)
}
fn corners_o(o: &Obb) -> ([P; 4], f32) {
    let (a, b) = ([o.ax, o.az], [-o.az, o.ax]);
    let at = |u: f32, v: f32| add([o.cx, o.cz], add(mul(a, u * o.hx), mul(b, v * o.hz)));
    ([at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)], o.h)
}
/// Every solid thing a builder made, as its footprint (a convex quad) and its top; not a horse
/// on a tether's (`Gen::horse`: the horse is the simulation's to draw, and is checked as a horse).
fn solids(g: &Gen) -> Vec<([P; 4], f32)> {
    let horse = |o: &&Collider| g.c.horses.iter().any(|h| ((o.min_x + o.max_x) * 0.5 - h.x).abs() < 0.01 && ((o.min_z + o.max_z) * 0.5 - h.z).abs() < 0.01);
    g.c.colliders.iter().filter(|o| !horse(o)).map(corners_c).chain(g.c.obbs.iter().map(corners_o)).collect()
}
/// How far a point is outside a convex quad (negative inside).
fn quad_out(q: &[P; 4], p: P) -> f32 {
    let inside = roads::poly_contains(q, p);
    let d = roads::poly_dist(q, p);
    if inside { -d } else { d }
}

/// The site of a place: how far a point is outside it (negative inside).
type Site = Box<dyn Fn(P) -> f32>;

/// A named place's square site (`layout::site_corners`).
fn square(name: &str) -> Site {
    let n = roads::net();
    let pl = n.layout.places.iter().find(|p| p.name == name).unwrap();
    let q = roads::layout::site_corners(pl);
    let q = [q[0], q[1], q[2], q[3]];
    Box::new(move |p| quad_out(&q, p))
}

/// What the invariants found wrong with a builder, one line each. `slack`: how far anything may
/// stand out of its site; `solid_slack`: how far the foot of a wall may be from anything solid.
fn check(b: &Built, site: &Site, slack: f32, solid_slack: f32) -> Vec<String> {
    let n = roads::net();
    let g = &b.g;
    let mut bad: Vec<String> = vec![];
    let mut note = |what: String| {
        if bad.len() < 12 {
            println!("{}: {what}", b.name);
        }
        bad.push(what);
    };
    // inside its site: every vertex drawn, every solid thing's corners, every prop, horse, light
    let mut pts: Vec<(String, V3)> = vec![];
    for (what, geo, at) in drawn(g) {
        pts.extend(geo.v.iter().map(|v| (what.clone(), v.position + at)));
    }
    for geo in also_drawn(g) {
        pts.extend(geo.v.iter().map(|v| ("lamp, glow, tree or planting".to_string(), v.position)));
    }
    for (q, h) in solids(g) {
        pts.extend(q.iter().map(|c| ("solid".to_string(), v3(c[0], h, c[1]))));
    }
    pts.extend(g.c.props.iter().map(|p| (format!("{:?}", p.kind), v3(p.x, 0.0, p.z))));
    pts.extend(g.c.horses.iter().map(|h| ("horse".to_string(), v3(h.x, 0.0, h.z))));
    pts.extend(g.p.lights.iter().map(|l| ("light".to_string(), l.pos)));
    let worst = pts.iter().map(|(w, p)| (w, p, site([p.x, p.z]))).max_by(|a, b| a.2.total_cmp(&b.2));
    if let Some((w, p, d)) = worst.filter(|w| w.2 > slack) {
        let out = pts.iter().filter(|(_, p)| site([p.x, p.z]) > slack).count();
        note(format!("{out} points outside its site, the worst ({w}) {d:.2} m out at {:.1}, {:.1}", p.x, p.z));
    }
    // nothing on a road: no triangle drawn with its middle in a carriageway (a hand's breadth
    // over the kerb line, as `no_site_paving_lies_in_a_carriageway`), no solid thing, prop or
    // horse over the kerb line
    let road = |p: P| n.clearance(p, |_| true, |c| c.half());
    let mut on_road = (0, f32::MAX, [0.0f32; 2], String::new());
    for (what, geo, at) in drawn(g) {
        for t in &geo.t {
            let v = t.0.map(|k| geo.v[k as usize].position + at);
            let c = (v[0] + v[1] + v[2]) / 3.0;
            let d = road([c.x, c.z]);
            if d < -0.25 {
                on_road.0 += 1;
                if d < on_road.1 {
                    on_road = (on_road.0, d, [c.x, c.z], what.clone());
                }
            }
        }
    }
    if on_road.0 > 0 {
        note(format!("{} triangles in a carriageway, the worst ({}) {:.2} m in at {:.1}, {:.1}", on_road.0, on_road.3, -on_road.1, on_road.2[0], on_road.2[1]));
    }
    for (q, _) in solids(g) {
        // a grid over the footprint, the corners included
        for i in 0..=4 {
            for j in 0..=4 {
                let (u, v) = (i as f32 / 4.0, j as f32 / 4.0);
                let p = add(lerp(q[0], q[1], u), mul(sub(lerp(q[3], q[2], u), lerp(q[0], q[1], u)), v));
                if road(p) < 0.0 {
                    note(format!("a solid thing {:.2} m into a carriageway at {:.1}, {:.1}", -road(p), p[0], p[1]));
                    break;
                }
            }
        }
    }
    for (what, p) in g.c.props.iter().map(|p| (format!("{:?}", p.kind), [p.x, p.z])).chain(g.c.horses.iter().map(|h| ("a horse".to_string(), [h.x, h.z]))) {
        if road(p) < 0.0 {
            note(format!("{what} in a carriageway at {:.1}, {:.1}", p[0], p[1]));
        }
    }
    // solid where drawn: every solid thing has something drawn over its footprint up to about
    // its top (a bed of beans is solid to the top of its canes, drawn as planting); and every
    // wall drawn standing on the ground (a face upright, at least a metre long and standing a
    // metre and a half over the ground, its foot within half a metre of it) is at a solid thing
    let sol = solids(g);
    let mut every: Vec<V3> = drawn(g).iter().flat_map(|(_, geo, at)| geo.v.iter().map(move |v| v.position + at)).collect();
    every.extend(also_drawn(g).iter().flat_map(|geo| geo.v.iter().map(|v| v.position)));
    for (q, h) in &sol {
        let gy = q.iter().map(|c| ground_y(c[0], c[1])).fold(f32::MAX, f32::min);
        let top = every
            .iter()
            .filter(|p| quad_out(q, [p.x, p.z]) < 0.3 && p.y > gy - 0.5 && p.y < h + 0.6)
            .map(|p| p.y)
            .fold(f32::MIN, f32::max);
        if top < h - 0.6 {
            let c = lerp(q[0], q[2], 0.5);
            note(format!("a solid thing at {:.1}, {:.1} {:.1} m tall with nothing drawn up to its top ({})", c[0], c[1], h - gy, if top == f32::MIN { "nothing at all".to_string() } else { format!("{:.1} m short", h - top) }));
        }
    }
    for (what, geo, at) in drawn(g) {
        for t in &geo.t {
            let v = t.0.map(|k| geo.v[k as usize].position + at);
            let nrm = (v[1] - v[0]).cross(&(v[2] - v[0]));
            if nrm.norm() < 1e-6 || nrm.y.abs() > 0.2 * nrm.norm() {
                continue;
            }
            // its foot: the edge between its two lowest corners, level (a wall's line on the
            // ground; of the two triangles of an upright quad, the one along its foot)
            let mut s = v;
            s.sort_by(|a, b| a.y.total_cmp(&b.y));
            let (a, b, top) = (s[0], s[1], s[2]);
            let foot = (a + b) / 2.0;
            let gy = ground_y(foot.x, foot.z);
            // (standing on the ground a metre and a half and more: not a plinth down into it,
            // nor a sign up on posts, nor the sloping edge of something laid on a slope)
            if b.y - a.y > 0.3 || (a.x - b.x).hypot(a.z - b.z) < 1.0 || top.y - foot.y.max(gy) < 1.5 || foot.y > gy + 0.5 {
                continue;
            }
            let near = sol.iter().map(|(q, _)| quad_out(q, [foot.x, foot.z])).fold(f32::MAX, f32::min);
            if near > solid_slack {
                note(format!("a wall ({what}) {:.1} m high drawn at {:.1}, {:.1}, {near:.1} m from anything solid", top.y - foot.y.max(gy), foot.x, foot.z));
            }
        }
    }
    bad
}

fn assert_ok(kind: &str, site: impl Fn(&str) -> Site, solid_slack: f32) {
    let mut bad = vec![];
    for b in build(kind) {
        let s = site(&b.name);
        let found = check(&b, &s, 0.05, solid_slack);
        println!("{}: {} solid things, {} problems", b.name, solids(&b.g).len(), found.len());
        bad.extend(found.into_iter().map(|f| format!("{}: {f}", b.name)));
    }
    assert!(bad.is_empty(), "{} problems with the {kind} builder:\n{}", bad.len(), bad.join("\n"));
}

/// Beck Lane Ground (`town/stadium.rs`) keeps to its site, off the roads, and is solid where it is drawn.
/// (A wall's foot may be 1.3 m from anything solid here, not 0.3: the stair cores standing out of
/// the back of a stand reach 1.2 m past its collider, `stadium::stand`. Give them a collider of
/// their own and bring this back to 0.3.)
#[test]
fn the_football_ground_keeps_to_its_site_and_is_solid() {
    assert_ok("football", square, 1.3);
}

/// The allotments (`places/allot.rs`) keep to their site, off the roads, and are solid where drawn.
#[test]
fn the_allotments_keep_to_their_site_and_are_solid() {
    assert_ok("allotments", square, 0.3);
}

/// The supermarkets (`town/superstore.rs`) keep to their sites, off the roads, and are solid where drawn.
#[test]
fn the_supermarkets_keep_to_their_sites_and_are_solid() {
    assert_ok("supermarket", square, 0.3);
}

/// The station (`town/station.rs`) keeps to its site and the railway's land, off the roads, and
/// is solid where it is drawn. It is built from the end of the line, not from the site
/// (`core/MAP.md`): its land is the site's square and 8 m either side of the line, the line run
/// on 60 m past its drawn end (where it stops short of the road).
#[test]
fn the_station_keeps_to_its_site_and_is_solid() {
    let land = |name: &str| -> Site {
        let n = roads::net();
        let pl = n.layout.places.iter().find(|p| p.name == name).unwrap();
        let mut lines: Vec<(P, P)> = vec![];
        let mut end: Option<(f32, P, P)> = None;
        for rl in &n.layout.rail {
            lines.extend(rl.pts.windows(2).map(|w| (w[0], w[1])));
            let m = rl.pts.len();
            for (e, prev) in [(rl.pts[0], rl.pts[1]), (rl.pts[m - 1], rl.pts[m - 2])] {
                let d = dist(e, [pl.x, pl.z]);
                if end.is_none_or(|b| d < b.0) {
                    end = Some((d, e, unit(sub(e, prev))));
                }
            }
        }
        let (_, e, d) = end.expect("a railway");
        lines.push((e, add(e, mul(d, 60.0))));
        let sq = square(name);
        Box::new(move |p| sq(p).min(lines.iter().map(|&(a, b)| roads::seg_dist(p, a, b).0).fold(f32::MAX, f32::min) - 8.0))
    };
    assert_ok("station", land, 0.3);
}

/// The camp at Raven Gill (`town/camp.rs`) keeps to its pitch and the grazing beside it, off the
/// roads, and is solid where it is drawn.
#[test]
fn the_camp_keeps_to_its_pitch_and_is_solid() {
    let ground = |_: &str| -> Site {
        let n = roads::net();
        let polys: Vec<Vec<P>> = n.layout.areas.iter().filter(|a| a.name.starts_with("Raven Gill")).map(|a| a.poly.clone()).collect();
        assert_eq!(polys.len(), 2, "Raven Gill's pitch and its intake");
        Box::new(move |p| polys.iter().map(|q| if roads::poly_contains(q, p) { -roads::poly_dist(q, p) } else { roads::poly_dist(q, p) }).fold(f32::MAX, f32::min))
    };
    assert_ok("hide", ground, 0.3);
}
