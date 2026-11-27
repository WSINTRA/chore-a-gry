//! The ground things stand on is the ground that is drawn. A car, a horse and trap, a sheep and
//! the camera all stand on `ground::height` (`world::ground_y`); the tile draws the land as the
//! four-metre lattice's squares, each two flat triangles (`town::graph::ground_squares`), and the
//! far map draws forty-metre squares under it everywhere (`town::far_ground_graph`). Near The
//! Quarry the car sank out of sight into the heather at Cold Keld, and a horse and trap to the
//! horse's chest by Rigg Foot Farm: the far map's flat squares stood up to five metres through
//! the hollows of the moor and the hill's foot, and the smooth surface `ground::land` answered
//! lay up to a metre and a half off the triangles drawn through the same corners.
use super::*;
use crate::meshgen::{Geo, Parts};

/// How far the drawn ground may be off the ground things stand on.
const NEAR_TOL: f32 = 0.03;
/// How far under the ground the far map must stay everywhere (it is sunk 1.6 m, `render::far`).
const FAR_UNDER: f32 = 1.0;
const FAR_SINK: f32 = 1.6;

/// The quarry's country: The Quarry, Cold Keld, Carr Plantation and Rigg Foot Farm, Keld Lane and
/// Quarry Car Park, Keld Wood and its path, High Rigg, Low Ings and the north end of Blea Rigg.
const QUARRY: (i32, i32, i32, i32) = (-32, -12, -6, 16);

fn tris(g: &Geo) -> impl Iterator<Item = [nalgebra::Vector3<f32>; 3]> + '_ {
    g.t.iter().map(|t| t.0.map(|k| g.v[k as usize].position))
}

/// Points spread over a triangle (its corners, along its sides and inside), as (x, y, z).
fn spread(t: [nalgebra::Vector3<f32>; 3], n: usize) -> Vec<nalgebra::Vector3<f32>> {
    let mut out = vec![];
    for i in 0..=n {
        for j in 0..=n - i {
            let (a, b) = (i as f32 / n as f32, j as f32 / n as f32);
            out.push(t[0] + (t[1] - t[0]) * a + (t[2] - t[0]) * b);
        }
    }
    out
}

fn area(t: &[nalgebra::Vector3<f32>; 3]) -> f32 {
    let (u, v) = (t[1] - t[0], t[2] - t[0]);
    (u.x * v.z - u.z * v.x).abs() * 0.5
}

/// The worst gap in a tile between the ground drawn and `ground::land` (signed: + drawn above),
/// and where.
fn near_gap(ci: i32, cj: i32) -> (f32, f32, f32) {
    let mut p = Parts::default();
    crate::town::graph::ground_squares(&mut p, ci, cj);
    let mut worst = (0.0f32, 0.0, 0.0);
    for (_, g) in &p.tex {
        for t in tris(g).filter(|t| area(t) > 1e-4) {
            for q in spread(t, 4) {
                // (not on a step, where the ground is two heights at once: a bridge's abutment,
                // the quay's edge)
                if step(q.x, q.z) {
                    continue;
                }
                let d = q.y - ground::land(q.x, q.z);
                if d.abs() > worst.0.abs() {
                    worst = (d, q.x, q.z);
                }
            }
        }
    }
    worst
}

/// The most the far map's ground in a tile stands above `ground::land` less `FAR_UNDER` (so
/// above 0 fails), and where.
fn far_gap(ci: i32, cj: i32) -> (f32, f32, f32) {
    let mut p = Parts::default();
    crate::town::far_ground_graph(&mut p, ci, cj, FAR_SINK);
    let mut worst = (-99.0f32, 0.0, 0.0);
    // (a bridge's deck, a viaduct's or a small one over a beck, stands over the ground, and the
    // far map's road runs on over it: its strips that reach onto one are left out)
    let bridged = |q: &nalgebra::Vector3<f32>| ground::deck_y(q.x, q.z).is_some() || ground::span_y(q.x, q.z).is_some() || ground::viaduct_y(q.x, q.z).is_some();
    // (and the far map's roads, drawn as long straight strips over the profile of the road, are
    // left out by a bridge, where that profile climbs its embankments: the near road and its
    // embankment are there to cover them)
    let decks = &ground::ground().decks;
    let by_bridge = |q: &nalgebra::Vector3<f32>| decks.iter().any(|d| !d.viaduct && dist(d.at, [q.x, q.z]) < d.half + 60.0);
    for (tx, g) in &p.tex {
        for t in tris(g).filter(|t| area(t) > 1e-4 && !t.iter().any(|q| bridged(q)) && !(*tx == crate::tex::T_TARMAC && t.iter().any(|q| by_bridge(q)))) {
            // (every four metres or so: the land between the lattice points is flat)
            let n = ((t[1] - t[0]).norm().max((t[2] - t[0]).norm()) / 2.0).ceil().max(2.0) as usize;
            for q in spread(t, n) {
                if step(q.x, q.z) || bridged(&q) {
                    continue;
                }
                let d = q.y - (ground::land(q.x, q.z) - FAR_UNDER);
                if d > worst.0 {
                    worst = (d, q.x, q.z);
                }
            }
        }
    }
    worst
}

/// Is the ground a step at this point: more than 0.2 m within ten centimetres, twice as steep as
/// the steepest slope of the land (The Quarry's crag, a slope of 1.2)? At a bridge's abutment and
/// along the quay's edge the ground is two heights at once, and either is right.
fn step(x: f32, z: f32) -> bool {
    // (within a hand's breadth of a bridge's abutment line, where the embankment stops: the
    // step there runs out to nothing at the ends of the wing walls)
    let (xa, za) = ((x / ground::STEP).floor() * ground::STEP, (z / ground::STEP).floor() * ground::STEP);
    let s = ground::STEP;
    if let Some((o, nrm)) = ground::abutment_line(&[[xa, za + s], [xa + s, za + s], [xa + s, za], [xa, za]]) {
        if dot(sub([x, z], o), nrm).abs() < 0.25 {
            return true;
        }
    }
    let y = ground::land(x, z);
    (0..8).any(|k| {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        (ground::land(x + 0.1 * a.cos(), z + 0.1 * a.sin()) - y).abs() > 0.2
    })
}

fn place(x: f32, z: f32) -> String {
    let c = crate::grid::cell_of(x, z);
    crate::world::district_name(c.0, c.1)
}

fn sweep(ci0: i32, ci1: i32, cj0: i32, cj1: i32, gap: fn(i32, i32) -> (f32, f32, f32)) -> Vec<(f32, f32, f32)> {
    let mut out = vec![];
    for cj in cj0..cj1 {
        for ci in ci0..ci1 {
            ground::cache(ci, cj);
            out.push(gap(ci, cj));
            ground::uncache(ci, cj);
        }
    }
    out
}

/// `signed`: the worst is the highest (the far ground's gaps are all under 0 when it is right),
/// not the furthest off either way.
fn report(what: &str, mut v: Vec<(f32, f32, f32)>, signed: bool, bad: impl Fn(f32) -> bool) {
    v.sort_by(|a, b| if signed { b.0.total_cmp(&a.0) } else { b.0.abs().total_cmp(&a.0.abs()) });
    let fails: Vec<String> = v.iter().filter(|w| bad(w.0)).take(30).map(|w| format!("{:+.2} m at ({:.0}, {:.0}) in {}", w.0, w.1, w.2, place(w.1, w.2))).collect();
    println!("{what}: {} tiles, worst {:+.3} m", v.len(), v.first().map_or(0.0, |w| w.0));
    assert!(fails.is_empty(), "{what}:\n  {}", fails.join("\n  "));
}

/// The ground drawn round The Quarry is the ground a car, a trap, a horse or the camera stands
/// on, within a few centimetres, on every triangle of every tile (Cold Keld, Carr Plantation,
/// Rigg Foot Farm, Keld Lane, Keld Wood Path and the hill itself).
#[test]
fn the_ground_drawn_round_the_quarry_is_the_ground_stood_on() {
    let (a, b, c, d) = QUARRY;
    report("near ground round The Quarry", sweep(a, b, c, d, near_gap), false, |d| d.abs() > NEAR_TOL);
}

/// The far map's ground lies a metre or more under the ground drawn close to, everywhere round
/// The Quarry (it stood five metres up through it at Cold Keld).
#[test]
fn the_far_ground_stays_under_the_near_round_the_quarry() {
    let (a, b, c, d) = QUARRY;
    report("far ground round The Quarry", sweep(a, b, c, d, far_gap), true, |d| d > 0.0);
}

/// The same over the whole of the plan (x -2800 to 240, z -1680 to 1360) and a margin of the
/// country round it.
#[test]
fn the_ground_drawn_is_the_ground_stood_on_over_the_whole_map() {
    report("near ground, whole map", sweep(-34, 8, -20, 22, near_gap), false, |d| d.abs() > NEAR_TOL);
    report("far ground, whole map", sweep(-34, 8, -20, 22, far_gap), true, |d| d > 0.0);
}
