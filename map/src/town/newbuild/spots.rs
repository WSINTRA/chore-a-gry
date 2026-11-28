//! Where the game's own things stand on the building site (`super`): the workmen and the sales
//! negotiator, the night watchman's round and the lights he sees by, the stripped ground the
//! lads ride on when the site is shut, the things worth nicking and the pallets that are not,
//! and the work board at the site office with the places its job sends a dumper. Plain points of the map worked out from the plan
//! (`site`) and the furniture's frames (`yard`), for the simulation (`chore_core`'s `site.rs`),
//! which keeps no place of the site itself. Re-exported from `town`.
use super::*;

/// A place on the site, and the way whoever stands there faces (a heading: 0 looks along +z,
/// as a vehicle's). `walk`: how far they walk to and fro along that way, each way (0: they stand).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SiteSpot {
    pub x: f32,
    pub z: f32,
    pub h: f32,
    pub walk: f32,
}

/// How far in front of a house's front wall somebody stands on its plot: beyond its pallets,
/// inside the back of the pavement.
const FRONT: f32 = -4.95;

/// The point (`x`, `z`) of a frame, facing along the frame's (`lx`, `lz`).
fn spot(f: &F, x: f32, z: f32, look: (f32, f32), walk: f32) -> SiteSpot {
    let (p, q) = (f.p(x, z), f.p(x + look.0, z + look.1));
    SiteSpot { x: p.0, z: p.1, h: (q.0 - p.0).atan2(q.1 - p.1), walk }
}

fn pt(f: &F, x: f32, z: f32) -> P {
    let p = f.p(x, z);
    [p.0, p.1]
}

/// The gate's frame (x into the site along its road, z to the right of the way in) and half
/// the gateway's width, as `yard`'s gate is built.
fn gate_frame(n: &Net, s: &Site) -> (F, f32) {
    let half = n.nearest(s.gate[0], s.gate[1], 4.0).map_or(4.5, |h| n.edges[h.edge as usize].class.half()) + 0.3;
    (F::free(s.gate_at[0], s.gate_at[1], s.into[0], s.into[1]), half)
}

/// The sales cabin's frame, as `yard`'s sales front is built: x along the road front, z into
/// the site, the cabin from z = 4 to 7 with its door on its z = 4 side.
fn sales_frame(s: &Site) -> F {
    let (p, d) = along_line(&s.front_show, 13.5);
    let d = if dot([-d[1], d[0]], s.into) >= 0.0 { d } else { mul(d, -1.0) };
    F::free(p[0], p[1], d[0], d[1])
}

/// The plots where a house is going up, the nearest the gate first.
fn going_up(s: &Site) -> Vec<&Plot> {
    let mut v: Vec<&Plot> = s.plots.iter().filter(|p| p.stage >= Stage::Footings && p.stage <= Stage::Tiled).collect();
    v.sort_by(|a, b| dist(a.centre(), s.gate).total_cmp(&dist(b.centre(), s.gate)));
    v
}

/// The middle of the site's own road nearest a point.
fn on_road(n: &Net, p: P) -> Option<P> {
    let h = n.nearest_where(p[0], p[1], 60.0, |_, e| e.unadopted)?;
    Some(n.edges[h.edge as usize].at(h.s).0)
}

/// Is the point on the site (inside its boundary)?
pub fn on_site(x: f32, z: f32) -> bool {
    site().is_some_and(|s| x > s.bb.0 && x < s.bb.2 && z > s.bb.1 && z < s.bb.3 && poly_contains(&roads::net().layout.areas[s.area].poly, [x, z]))
}

/// The gate: where the site's road comes through its boundary.
pub fn gate() -> Option<[f32; 2]> {
    site().map(|s| s.gate)
}

/// Where the workmen are by day, a dozen at most: one in front of each house going up (every
/// other one walking the front of his plot), and four about the compound (by the site office,
/// between the cabins and the store, at the bays, at the plant pen's way in).
pub fn workmen() -> Vec<SiteSpot> {
    let Some(s) = site() else { return vec![] };
    let mut v = vec![];
    for (k, p) in going_up(s).into_iter().take(8).enumerate() {
        let (f, sh) = (p.frame(), p.shape());
        // (clear of what stands in front of it to be nicked: `loot`)
        v.push(if k % 2 == 0 { spot(&f, sh.x0 + 3.6, FRONT, (0.0, 1.0), 0.0) } else { spot(&f, sh.x0 + 3.0, FRONT, (1.0, 0.0), 2.5) });
    }
    let cf = yard::compound_frame(s);
    v.push(spot(&cf, 33.0, 12.7, (0.0, -1.0), 0.0));
    v.push(spot(&cf, 26.5, 12.4, (1.0, 0.0), 2.2));
    v.push(spot(&cf, 36.0, 14.3, (0.0, 1.0), 0.0));
    v.push(spot(&cf, 14.5, 19.2, (0.0, -1.0), 0.0));
    v
}

/// Where the road front's fence begins along it from the gate, clear of the site's own road (as
/// `yard` has it: the V-board stands 2.6 m on from there).
fn front_start(n: &Net, chain: &[P]) -> f32 {
    let mut s = 0.0;
    while s < 30.0 && !graph::off_road(n, along_line(chain, s).0, 0.4) {
        s += 0.25;
    }
    s
}

/// Where the sales negotiator stands: in front of the sales cabin beside its steps, on the
/// side of them the V-board at the gate does not stand in front of, looking out to the road.
pub fn sales() -> Option<SiteSpot> {
    let s = site()?;
    let f = sales_frame(s);
    // the V-board's middle along the cabin's front (the cabin's own middle is 0)
    let v = along_line(&s.front_show, front_start(roads::net(), &s.front_show) + 2.6).0;
    let vx = (v[0] - f.ox) * f.ex + (v[1] - f.oz) * f.ez;
    let x = if vx <= 0.0 { (vx + 3.3).clamp(1.6, 4.4) } else { (vx - 3.3).clamp(-4.4, -1.6) };
    Some(spot(&f, x, 3.0, (0.0, -1.0), 0.0))
}

/// The night watchman's round, from the door of his hut and back to it: the gate, the plant
/// pen's way in, between the cabins and the store to the site office and back, then down the
/// site's road as far as the last house with its roof on, and home.
pub fn round() -> Vec<[f32; 2]> {
    let Some(s) = site() else { return vec![] };
    let n = roads::net();
    let (gf, half) = gate_frame(n, s);
    let cf = yard::compound_frame(s);
    let (hut, gateway, inside) = (pt(&gf, 7.2, -half - 5.6), pt(&gf, 3.5, -1.0), pt(&gf, 16.0, 0.0));
    let (pen, corner, lane, mid, office) = (pt(&cf, 14.5, 21.0), pt(&cf, 20.9, 20.0), pt(&cf, 20.9, 13.6), pt(&cf, 30.0, 12.8), pt(&cf, 40.5, 12.8));
    let mut v = vec![hut, gateway, inside, pen, corner, lane, mid, office, mid, lane, corner];
    // down the road to the furthest house that is being roofed, and back
    let far = s.plots.iter().filter(|p| matches!(p.stage, Stage::Trusses | Stage::Felt | Stage::Tiled)).max_by(|a, b| dist(a.centre(), s.gate).total_cmp(&dist(b.centre(), s.gate)));
    if let (Some(a), Some(b)) = (on_road(n, pt(&cf, 20.9, 26.0)), far.and_then(|p| on_road(n, p.centre()))) {
        v.extend([a, b, a]);
    }
    v.push(inside);
    v.push(gateway);
    v
}

/// The site's floodlights (over the compound and the sales front) and the lit window of the
/// watchman's hut: where somebody on the site after dark stands in the light.
pub fn lights() -> Vec<[f32; 2]> {
    let Some(s) = site() else { return vec![] };
    let (gf, half) = gate_frame(roads::net(), s);
    vec![pt(&yard::compound_frame(s), 21.0, 12.0), pt(&sales_frame(s), -6.2, 6.0), pt(&gf, 7.9, -half - 6.2)]
}

/// How far from the middle of their loop the lads ride on the stripped ground, on the middle
/// line of it (they keep lines from 0.78 to 1.06 of this).
const LOOP: f32 = 15.0;

/// The stripped ground of the second phase as the lads ride it when the site is shut: a loop
/// beside the end of the site's road, on the side of it most of the topsoil heaps are on, that
/// goes over those heaps at its far side. Its middle, and its half-sizes along the map's x and
/// z.
pub fn rec() -> Option<([f32; 2], [f32; 2])> {
    let (n, s) = (roads::net(), site()?);
    let a = &n.layout.areas[s.area];
    let head = n.nodes.iter().filter(|nd| nd.kind == roads::NodeKind::Head && nd.out.iter().all(|&(e, _)| n.edges[e as usize].unadopted) && poly_contains(&a.poly, [nd.x, nd.z])).max_by(|p, q| dist([p.x, p.z], s.gate).total_cmp(&dist([q.x, q.z], s.gate)))?;
    let o = [head.x, head.z];
    // the heaps on the site (`rise` lines of the network), by the side of the road's line they
    // are on
    let l = left(s.into);
    let heaps: Vec<P> = n.layout.rises.iter().filter(|r| r.h > 0.0 && !r.pts.is_empty()).map(|r| mul(r.pts.iter().fold([0.0, 0.0], |m, p| add(m, *p)), 1.0 / r.pts.len() as f32)).filter(|p| poly_contains(&a.poly, *p)).collect();
    let (ls, rs): (Vec<P>, Vec<P>) = heaps.iter().copied().partition(|p| dot(sub(*p, o), l) >= 0.0);
    let side = if ls.len() >= rs.len() { ls } else { rs };
    if side.is_empty() {
        return None;
    }
    let m = mul(side.iter().fold([0.0, 0.0], |m, p| add(m, *p)), 1.0 / side.len() as f32);
    // (its middle that far back from the heaps towards the end of the road)
    let c = add(m, mul(unit(sub(o, m)), LOOP));
    Some((c, [LOOP, LOOP]))
}

/// The things worth nicking, each where it stands and whether it is the drum of cable (else a
/// copper hot-water cylinder): a cylinder in front of every house being roofed (its plumbing
/// going in), out beyond its pallets, and the drum beside the first of them from the gate.
pub fn loot() -> Vec<(SiteSpot, bool)> {
    let Some(s) = site() else { return vec![] };
    let mut v = vec![];
    for (k, p) in going_up(s).into_iter().filter(|p| p.stage >= Stage::Trusses).enumerate() {
        let (f, sh) = (p.frame(), p.shape());
        v.push((spot(&f, sh.x0 + 5.0, -4.3, (0.0, -1.0), 0.0), false));
        if k == 0 {
            v.push((spot(&f, sh.x0 + 5.9, -4.25, (0.4, -1.0), 0.0), true));
        }
    }
    v
}

/// The middles of the pallets of bricks and blocks in front of the houses going up (as
/// `house`'s `materials` stands them): too heavy to lift.
pub fn pallets() -> Vec<[f32; 2]> {
    let Some(s) = site() else { return vec![] };
    let mut v = vec![];
    for p in going_up(s) {
        let (f, sh) = (p.frame(), p.shape());
        for k in 0..2 + (p.key >> 6) % 2 {
            v.push(pt(&f, sh.x0 + 0.8 + k as f32 * 1.5, -3.4 - (k % 2) as f32 * 0.3));
        }
    }
    v
}

/// A point in the site's own road beside a place: in the lane on that place's side of it.
fn lane_by(n: &Net, p: P) -> Option<P> {
    let h = n.nearest_where(p[0], p[1], 60.0, |_, e| e.unadopted)?;
    let ed = &n.edges[h.edge as usize];
    let c = ed.at(h.s).0;
    Some(add(c, mul(unit(sub(p, c)), ed.class.half() * 0.45)))
}

/// The work board at the site office: where he stands to read it (in the lane before the
/// office, beside its lobby) and the way from there to the board, on the office's wall.
pub fn board() -> Option<([f32; 2], [f32; 2])> {
    let s = site()?;
    let cf = yard::compound_frame(s);
    let (at, to) = (pt(&cf, 38.2, 11.25), pt(&cf, 38.2, 10.25));
    Some((at, unit(sub(to, at))))
}

/// Where a dumper is loaded for the plots: in the site's road, beside the compound.
pub fn loading() -> Option<[f32; 2]> {
    let s = site()?;
    lane_by(roads::net(), pt(&yard::compound_frame(s), 20.9, 26.0))
}

/// Where blocks are wanted: in the road in front of each plot whose walls are going up or
/// about to (footings to a shell), the nearest the gate first.
pub fn drops() -> Vec<[f32; 2]> {
    let Some(s) = site() else { return vec![] };
    going_up(s).into_iter().filter(|p| p.stage <= Stage::Shell).filter_map(|p| lane_by(roads::net(), p.o)).collect()
}
