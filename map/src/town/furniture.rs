//! Where the street furniture modelled for the game (assets/furniture.py) stands: guard railings
//! at zebra crossings, signalled junctions and the school gate; green cabinets along the streets
//! and one at each set of signals; telephone poles and their wires along the lanes and terraced
//! streets; the signal heads; the barrier down the bypass's central reservation; the warning
//! signs before roundabouts, mini-roundabouts and the school, the speed limit at the town signs
//! and the green direction signs on the bypass. Each family is behind its switch in `town.rs`
//! (`FURN_*`); the lamps are `Gen::lamp_to` there.
use super::*;
use crate::roads::{self, add, dist, ground, left, mul, sub, unit, Class, Net, NodeKind, P};

/// Which way the nearest road is from a point (a unit vector), for a lamp that was not told.
pub(super) fn towards_road(x: f32, z: f32) -> [f32; 2] {
    let n = roads::net();
    let Some(h) = n.nearest_where(x, z, 40.0, |_, ed| ed.class.traffic()) else { return [0.0, 1.0] };
    let (_, d) = n.edges[h.edge as usize].at(h.s);
    let l = left(d);
    if h.off > 0.0 {
        mul(l, -1.0)
    } else {
        l
    }
}

/// The yaw that turns a model's front (+z) to look along `d`.
fn yaw_to(d: P) -> f32 {
    d[0].atan2(d[1])
}

/// The yaw that lays a model's +x along `d`.
fn yaw_along(d: P) -> f32 {
    (-d[1]).atan2(d[0])
}

fn inside(x0: f32, z0: f32, p: P) -> bool {
    p[0] >= x0 && p[0] < x0 + CELL && p[1] >= z0 && p[1] < z0 + CELL
}

/// The telephone pole (`POLE` in assets/furniture.py): the wires leave the crossarm's outer
/// insulators, the drop wires the distribution point.
const POLE_WIRE_X: f32 = 0.55;
const POLE_WIRE_Y: f32 = 8.33;
const POLE_ARM_Y: f32 = -0.13;
const POLE_DP_Y: f32 = 7.9;
/// The signal head's lenses (`SIGNAL`): heights, and how far in front of the pole (where the
/// renderer lights them, `render/signals.rs`).
pub const SIGNAL_LENS: [f32; 3] = [3.25, 2.95, 2.65];
pub const SIGNAL_LENS_OUT: f32 = 0.175;
const RAIL_PANEL: f32 = 2.0;
const ARMCO_LEN: f32 = 4.0;

impl Gen {
    /// A run of pedestrian guard railing on the pavement from `a` to `b` (world points): as many
    /// whole 2 m panels as fit, centred on the run, and the post that closes it.
    pub(super) fn guard_rail(&mut self, a: P, b: P) {
        let len = dist(a, b);
        let n = (len / RAIL_PANEL).floor() as usize;
        if n == 0 {
            return;
        }
        let u = unit(sub(b, a));
        let a = add(a, mul(u, (len - n as f32 * RAIL_PANEL) * 0.5));
        let yaw = yaw_along(u);
        // (a panel that would stand in a carriageway is left out: a run along a road that
        // curves, or into the next road at a junction, came off the pavement)
        let net = roads::net();
        let kerb = |p: P| net.clearance(p, |e| e.class.traffic(), |c| c.half()) >= 0.3;
        for i in 0..n {
            let c = add(a, mul(u, (i as f32 + 0.5) * RAIL_PANEL));
            if !kerb(add(c, mul(u, -RAIL_PANEL * 0.5))) || !kerb(add(c, mul(u, RAIL_PANEL * 0.5))) {
                continue;
            }
            let y = ground_y(c[0], c[1]) + PAVE_Y;
            self.lifted(y, |g| {
                g.model0_part(PropModel::Railing, "panel", c[0], c[1], yaw);
                g.c.obbs.push(Obb { cx: c[0], cz: c[1], ax: u[0], az: u[1], hx: RAIL_PANEL * 0.5, hz: 0.05, h: 1.0, los: false });
            });
        }
        let e = add(a, mul(u, n as f32 * RAIL_PANEL));
        let y = ground_y(e[0], e[1]) + PAVE_Y;
        self.lifted(y, |g| g.model0_part(PropModel::Railing, "post", e[0], e[1], yaw));
    }

    /// A cabinet (`part` "bt" or "signal") standing at `p` with its doors to `face`.
    pub(super) fn cabinet(&mut self, part: &str, p: P, face: P) {
        let y = ground_y(p[0], p[1]) + PAVE_Y;
        let (w, d, h) = if part == "bt" { (0.55, 0.24, 1.2) } else { (0.44, 0.29, 1.4) };
        self.lifted(y, |g| {
            g.model0_part(PropModel::Cabinet, part, p[0], p[1], yaw_to(face));
            g.c.obbs.push(Obb { cx: p[0], cz: p[1], ax: face[1], az: -face[0], hx: w, hz: d, h, los: true });
        });
    }

    /// A signal head on its pole at `q`, facing the traffic that comes along `-d` towards it (so
    /// it looks along `d`). Its lenses are the model's, dark: the lit aspect is put in front of
    /// one of them by the renderer as the junction's cycle goes round (`signals.rs`,
    /// `render/signals.rs`).
    pub(super) fn signal_head(&mut self, q: P, d: P) {
        on_ground(self, q[0], q[1], |g| {
            g.model0_part(PropModel::Signal, "body", q[0], q[1], yaw_to(d));
            g.c.colliders.push(Collider { min_x: q[0] - 0.1, max_x: q[0] + 0.1, min_z: q[1] - 0.1, max_z: q[1] + 0.1, h: 3.6, los: false });
        });
    }

    /// A road sign (a part of `PropModel::Signs`) at `p`, its face to `face`.
    pub(super) fn road_sign(&mut self, part: &str, p: P, face: P) {
        on_ground(self, p[0], p[1], |g| {
            g.model0_part(PropModel::Signs, part, p[0], p[1], yaw_to(face));
            let (hx, h) = if part == "primary" { (1.3, 2.8) } else { (0.06, 2.0) };
            g.c.obbs.push(Obb { cx: p[0], cz: p[1], ax: face[1], az: -face[0], hx, hz: 0.08, h, los: false });
        });
    }

    /// A telephone pole at `p`, its crossarm across `d` (the way its wires run).
    fn tel_pole(&mut self, p: P, d: P) {
        on_ground(self, p[0], p[1], |g| {
            g.model0_part(PropModel::Pole, "body", p[0], p[1], yaw_to(d));
            g.c.colliders.push(Collider { min_x: p[0] - 0.13, max_x: p[0] + 0.13, min_z: p[1] - 0.13, max_z: p[1] + 0.13, h: 8.8, los: false });
        });
    }

    /// A wire slung from `a` to `b` (world points), sagging `sag` in the middle: two thin crossed
    /// strips, so it reads from any side.
    fn wire(&mut self, a: V3, b: V3, sag: f32) {
        let l = self.lift;
        let at = |t: f32| {
            let p = a + (b - a) * t;
            v3(p.x, p.y - sag * 4.0 * t * (1.0 - t) - l, p.z)
        };
        let along = b - a;
        let side = v3(-along.z, 0.0, along.x).try_normalize(1e-6).unwrap_or(v3(1.0, 0.0, 0.0)) * 0.012;
        let up = v3(0.0, 0.012, 0.0);
        const SEGS: usize = 8;
        let g = self.p.col(0x161616);
        for k in 0..SEGS {
            let (p, q) = (at(k as f32 / SEGS as f32), at((k + 1) as f32 / SEGS as f32));
            for w in [side, up] {
                let nrm = if w.y > 0.0 { side.normalize() } else { Vector3::y() };
                g.quad_n([p - w, q - w, q + w, p + w], [(0.0, 0.0); 4], [nrm; 4]);
                g.quad_n([p + w, q + w, q - w, p - w], [(0.0, 0.0); 4], [-nrm; 4]);
            }
        }
    }
}

/// The section of an edge at `s`: (centre point, left, road height).
fn sec(n: &Net, gr: &ground::Ground, e: u32, s: f32) -> (P, P, f32) {
    let (p, d) = n.edges[e as usize].at(s);
    (p, left(d), gr.profile(n, e, s))
}

/// What one edge has of the street furniture, for the stretch in the tile at (`x0`, `z0`).
/// `zebra` is where its zebra crossing is (metres along), `keep` the stretches (from, to) where
/// a bus stop or a zebra already stands, which a cabinet keeps out of.
pub(super) fn edge(g: &mut Gen, n: &Net, gr: &ground::Ground, e: u32, x0: f32, z0: f32, zebra: Option<f32>, keep: &[(f32, f32)]) {
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let (half, verge, pave) = (c.half(), c.verge(), c.pavement());
    let (lo, hi) = (ed.ta, ed.len - ed.tb);
    let he = hash(n.ekey(e), 17, 503);
    // guard railings along the kerbs either side of a zebra, leaving the crossing open
    if let (true, Some(zs)) = (FURN_RAILINGS, zebra) {
        if inside(x0, z0, sec(n, gr, e, zs - 1.5).0) {
            for side in [-1.0f32, 1.0] {
                for dir in [-1.0f32, 1.0] {
                    let (s0, s1) = (zs + dir * 2.6, (zs + dir * 10.6).clamp(lo + 1.0, hi - 1.0));
                    if (s1 - s0).abs() < 2.0 {
                        continue;
                    }
                    let at = |s: f32| {
                        let (p, l, _) = sec(n, gr, e, s);
                        add(p, mul(l, side * (half + 0.45)))
                    };
                    g.guard_rail(at(s0), at(s1));
                }
            }
        }
    }
    // the bypass: a double-sided beam down the middle of the reservation
    if FURN_ARMCO && c == Class::Dual {
        let mut s = lo + 2.0;
        while s + ARMCO_LEN < hi - 2.0 {
            let m = s + ARMCO_LEN * 0.5;
            let (p, l, y) = sec(n, gr, e, m);
            s += ARMCO_LEN;
            if !inside(x0, z0, p) {
                continue;
            }
            let d = [-l[1], l[0]];
            g.lifted(y + 0.16, |g| {
                g.model0_part(PropModel::Armco, "body", p[0], p[1], yaw_along(d));
                // (solid, but not over a bridge's span: a box has a top and no bottom, and the
                // beam up on the deck stopped a car dead on Langrigg Road underneath; a vehicle
                // up there is kept in by the parapets and meets nothing else, `ground::deck_keep`)
                if !gr.on_span(e, m) && !gr.under_deck(e, m, p) {
                    g.c.obbs.push(Obb { cx: p[0], cz: p[1], ax: d[0], az: d[1], hx: ARMCO_LEN * 0.5, hz: 0.2, h: 0.8, los: false });
                }
            });
        }
    }
    // telephone poles: along the lanes (on the verge) and the terraced streets (at the kerb), one
    // side of the road, about 42 m apart, wires from pole to pole and on a terrace drop wires
    // across to the houses
    if FURN_POLES && matches!(c, Class::Lane | Class::Terrace) && hi - lo > 30.0 {
        let (side, poles) = pole_spots(n, gr, e);
        for (i, &(s, p, d)) in poles.iter().enumerate() {
            if !inside(x0, z0, p) {
                continue;
            }
            g.tel_pole(p, d);
            // the wire span on to the next pole
            let tip = |p: P, d: P, x: f32| {
                let across = [d[1], -d[0]];
                let q = add(add(p, mul(across, x)), mul(d, -POLE_ARM_Y));
                v3(q[0], ground_y(p[0], p[1]) + POLE_WIRE_Y, q[1])
            };
            if let Some(&(_, q, dq)) = poles.get(i + 1) {
                for x in [-POLE_WIRE_X, POLE_WIRE_X] {
                    g.wire(tip(p, d, x), tip(q, dq, x), 0.45);
                }
            }
            if c == Class::Terrace {
                // drop wires to the fronts of the houses across the street and either side
                let from = v3(p[0], ground_y(p[0], p[1]) + POLE_DP_Y, p[1]);
                for (k, (ds, far)) in [(-5.0f32, true), (4.0, true), (7.0, false)].into_iter().enumerate() {
                    if (hash(n.ekey(e), k as i32, 504 + s as u32) % 3) == 0 {
                        continue;
                    }
                    let t = (s + ds).clamp(lo, hi);
                    let (cp, l, _) = sec(n, gr, e, t);
                    let wall = add(cp, mul(l, if far { -side } else { side } * (half + verge + pave + 0.05)));
                    // only where a house stands there
                    // (a plot is indexed by its middle, up to half its depth behind the front)
                    let near = n.plots_in(wall[0] - 24.0, wall[1] - 24.0, wall[0] + 24.0, wall[1] + 24.0).into_iter().any(|k| {
                        let pl = &n.plots[k as usize];
                        dist([pl.x, pl.z], wall) < pl.w * 0.5 + 1.0
                    });
                    if near {
                        g.wire(from, v3(wall[0], ground_y(wall[0], wall[1]) + 4.6, wall[1]), 0.25);
                    }
                }
            }
        }
    }
    // a telephone cabinet at the back of the pavement, on about one street in three
    if FURN_CABINETS && !ed.unadopted && matches!(c, Class::Main | Class::Street | Class::Estate | Class::Terrace) && pave > 0.0 && hi - lo > 60.0 && he % 3 == 0 && in_town(n, ed.at(lo).0) {
        let s = lo + (hi - lo) * (0.3 + 0.1 * ((he >> 4) % 4) as f32);
        if !keep.iter().any(|k| s > k.0 - 6.0 && s < k.1 + 6.0) {
            let side = if (he >> 8) % 2 == 0 { 1.0f32 } else { -1.0 };
            let (p, l, _) = sec(n, gr, e, s);
            let at = add(p, mul(l, side * (half + verge + pave - 0.4)));
            if inside(x0, z0, at) {
                g.cabinet("bt", at, mul(l, -side));
            }
        }
    }
    if FURN_SIGNS && c.traffic() {
        approach_signs(g, n, e, x0, z0);
    }
}

/// Where the telephone poles of an edge stand (a lane's or a terraced street's, longer than
/// 30 m): the side of the road, and (metres along, where, the way the wires run) for each pole.
pub(super) fn pole_spots(n: &Net, gr: &ground::Ground, e: u32) -> (f32, Vec<(f32, P, P)>) {
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let (half, verge) = (c.half(), c.verge());
    let (lo, hi) = (ed.ta, ed.len - ed.tb);
    let he = hash(n.ekey(e), 17, 503);
    let side = if he % 2 == 0 { 1.0f32 } else { -1.0 };
    let off = if c == Class::Lane { half + verge * 0.6 + 0.3 } else { half + 0.45 };
    // the lamps on a terrace stand every 30 m from 29 m in, sides in turn (`edge_surface`)
    let lamp_near = |s: f32| c == Class::Terrace && (0..).map(|j| (lo + 29.0 + 30.0 * j as f32, if j % 2 == 0 { -1.0 } else { 1.0 })).take_while(|l| l.0 < hi).any(|l| l.1 == side && (l.0 - s).abs() < 2.5);
    let mut poles: Vec<(f32, P, P)> = vec![];
    let mut s = lo + 12.0;
    while s < hi - 6.0 {
        let s1 = if lamp_near(s) { s + 3.0 } else { s };
        let (p, l, _) = sec(n, gr, e, s1);
        let q = add(p, mul(l, side * off));
        // (none in another road: Leazes Gate runs beside Moor Road, and its poles stood in
        // the A-road's carriageway, `nothing_stands_in_a_carriageway`)
        // (and none on the railway: `roads::signals::off_railway`)
        if n.clearance(q, |ed| ed.class.traffic(), |c| c.half()) >= 0.4 && crate::roads::signals::off_railway(n, q) {
            poles.push((s1, q, [-l[1], l[0]]));
        }
        s += 42.0;
    }
    (side, poles)
}

fn in_town(n: &Net, p: P) -> bool {
    n.layout.district_at(p).is_some()
}

/// The signs on an edge as it comes up to a junction: a roundabout warning on the A-roads, main
/// roads and the bypass 60 m before a roundabout (and on the bypass the green direction sign
/// 170 m before), the blue mini-roundabout roundel just before a mini-roundabout.
fn approach_signs(g: &mut Gen, n: &Net, e: u32, x0: f32, z0: f32) {
    for (part, q, face) in approach_spots(n, e) {
        if inside(x0, z0, q) {
            g.road_sign(part, q, face);
        }
    }
}

/// Where `approach_signs` puts the signs of an edge: (part, where, the way it faces).
fn approach_spots(n: &Net, e: u32) -> Vec<(&'static str, P, P)> {
    let mut out = vec![];
    let ed = &n.edges[e as usize];
    let c = ed.class;
    let (lo, hi) = (ed.ta, ed.len - ed.tb);
    for (at_b, node) in [(false, ed.a), (true, ed.b)] {
        if ed.oneway && !at_b {
            continue;
        }
        let kind = n.nodes[node as usize].kind;
        let mut put: Vec<(&'static str, f32, f32)> = vec![];
        match kind {
            NodeKind::Roundabout if matches!(c, Class::Dual | Class::A | Class::Main) => {
                put.push(("roundabout", 60.0, 0.6));
                if c == Class::Dual {
                    put.push(("primary", 170.0, 2.0));
                }
            }
            NodeKind::Mini => put.push(("mini", 7.0, 0.4)),
            _ => {}
        }
        for (part, back, clear) in put {
            let s = if at_b { hi - back } else { lo + back };
            if s < lo + 2.0 || s > hi - 2.0 {
                continue;
            }
            let (p, d) = ed.at(s);
            // the traffic arriving goes along d at b's end, against it at a's; the sign stands
            // on its left and looks back at it
            let travel = if at_b { d } else { mul(d, -1.0) };
            let o = if c.pavement() > 0.0 && c.verge() == 0.0 { c.half() + c.pavement() - 0.5 } else { c.half() + c.verge().max(1.2) * 0.5 + clear };
            let q = add(p, mul(left(travel), o));
            if crate::roads::signals::off_railway(n, q) {
                out.push((part, q, mul(travel, -1.0)));
            }
        }
    }
    out
}

/// A signalled junction's furniture: the signal head at the left of each approach (with its
/// push-button unit), guard railings along both kerbs of each arm short of the crossing, and the
/// controller cabinet on one corner. `arms` are (the arm's end, the way it leaves, its class).
pub(super) fn signals(g: &mut Gen, arms: &[(P, P, Class)]) {
    for (p, d, cl) in arms {
        let q = crate::roads::signals::pole(*p, *d, *cl);
        if FURN_SIGNALS {
            g.signal_head(q, *d);
        }
        if FURN_RAILINGS && cl.pavement() > 0.0 {
            for side in [-1.0f32, 1.0] {
                let o = mul(left(*d), side * (cl.half() + 0.45));
                g.guard_rail(add(add(*p, mul(*d, 2.4)), o), add(add(*p, mul(*d, 12.4)), o));
            }
        }
    }
    if FURN_CABINETS {
        if let Some((p, d, cl)) = arms.iter().find(|a| a.2.pavement() > 0.0) {
            let l = left(*d);
            let at = add(add(*p, mul(*d, 4.0)), mul(l, -(cl.corridor() - 0.45)));
            g.cabinet("signal", at, l);
        }
    }
}

/// The school: guard railing along the kerb outside its gate, and the warning sign a little way
/// along the road each side.
pub(super) fn school(g: &mut Gen, n: &Net, gate: P) {
    let Some(sp) = n.spot_near(gate, 40.0) else { return };
    let ed = &n.edges[sp.e as usize];
    let c = ed.class;
    let side = sp.side;
    let (lo, hi) = (ed.ta, ed.len - ed.tb);
    let at = |s: f32, o: f32| {
        let (p, d) = ed.at(s.clamp(lo + 1.0, hi - 1.0));
        add(p, mul(left(d), side * o))
    };
    if FURN_RAILINGS {
        g.guard_rail(at(sp.s - 9.0, c.half() + c.verge() + 0.45), at(sp.s + 9.0, c.half() + c.verge() + 0.45));
    }
    if FURN_SIGNS {
        for dir in [-1.0f32, 1.0] {
            let s = sp.s + dir * 45.0;
            if s < lo + 3.0 || s > hi - 3.0 {
                continue;
            }
            // the sign for traffic coming towards the gate: on its left, so on whichever side
            // the traffic running against `dir` keeps to
            let (p, d) = ed.at(s);
            let travel = mul(d, -dir);
            let o = c.corridor() - 0.5;
            g.road_sign("school", add(p, mul(left(travel), o.max(c.half() + 1.0))), mul(travel, -1.0));
        }
    }
}

/// The speed limit roundel a few metres into town past a town sign standing at `p` and facing
/// `face` (the traffic coming in reads both).
pub(super) fn limit_sign(g: &mut Gen, p: P, face: P) {
    if FURN_SIGNS {
        let q = add(p, mul(face, -6.0));
        g.road_sign("limit30", q, face);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// V40: nothing put up beside the roads (a lamp, a telephone pole, a warning sign, a name
    /// plate, a fingerpost) stands on the railway or in the way kept clear under a bridge: a
    /// bypass lamp column stood in the cutting under the bypass's bridge over the Skelby and
    /// Moors Line, its head in the deck's soffit.
    #[test]
    fn nothing_beside_the_roads_stands_on_the_railway_or_under_a_bridge() {
        use crate::town::graph::{lamp_columns, lamp_off, lamp_spots};
        let n = roads::net();
        let gr = ground::ground();
        let rail_decks = gr.decks.iter().filter(|d| !d.viaduct && crate::roads::signals::rail_dist(n, d.at, 5.0) < 1.0).count();
        assert!(rail_decks >= 2, "the bridges over the railway: {rail_decks}");
        let mut bad: Vec<String> = vec![];
        let mut seen = 0;
        let mut check = |what: &str, p: P| {
            seen += 1;
            if !crate::roads::signals::off_railway(n, p) {
                bad.push(format!("{what} at {:.1}, {:.1} ({:.1} m from the rails) {:?}", p[0], p[1], crate::roads::signals::rail_dist(n, p, 30.0), crate::world::street_at(p[0], p[1])));
            }
        };
        for e in 0..n.edges.len() as u32 {
            let ed = &n.edges[e as usize];
            for (at, side) in lamp_columns(n, e) {
                let (p, d) = ed.at(at);
                check("a lamp", add(p, mul(left(d), side * lamp_off(ed.class))));
            }
            for (part, q, _) in approach_spots(n, e) {
                check(part, q);
            }
            if matches!(ed.class, Class::Lane | Class::Terrace) && ed.len - ed.ta - ed.tb > 30.0 {
                for (_, q, _) in pole_spots(n, gr, e).1 {
                    check("a telephone pole", q);
                }
            }
        }
        for ni in 0..n.nodes.len() as u32 {
            for (p, _, _) in crate::town::plates_at(ni) {
                check("a name plate", p);
            }
            if let Some((p, _)) = crate::town::fingerpost_at(ni) {
                check("a fingerpost", p);
            }
        }
        for b in &bad {
            println!("{b}");
        }
        assert!(bad.is_empty(), "{} of {seen} things beside the roads on the railway or under a bridge", bad.len());
        // and the bypass's lamps go on either side of its bridge over the line, not under it
        let near: Vec<P> = (0..n.edges.len() as u32)
            .filter(|&e| n.edges[e as usize].class == Class::Dual)
            .flat_map(|e| {
                let ed = &n.edges[e as usize];
                lamp_spots(n, e).into_iter().map(move |(at, side)| {
                    let (p, d) = ed.at(at);
                    add(p, mul(left(d), side * lamp_off(Class::Dual)))
                })
            })
            .filter(|p| dist(*p, [-1310.0, 251.0]) < 40.0)
            .collect();
        assert!(near.iter().all(|p| crate::roads::signals::rail_dist(n, *p, 30.0) > 6.5), "{near:?}");
    }

    /// Prints where to stand to see each kind of furniture (for the `furniture` scenario):
    /// `cargo test -p chore_map --release furniture_spots -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn furniture_spots() {
        let n = roads::net();
        let mut seen = std::collections::HashSet::new();
        for (e, ed) in n.edges.iter().enumerate() {
            let run = ed.len - ed.ta - ed.tb;
            let he = hash(n.ekey(e as u32), 9, 501);
            let zebra = matches!(ed.class, Class::Main | Class::Street) && run > 70.0 && he % 3 == 0;
            if zebra && seen.insert("zebra") {
                let (p, d) = ed.at(ed.ta + run * 0.5);
                println!("zebra {} at {:.1} {:.1} dir {:.2} {:.2} class {:?}", n.name(e as u32), p[0], p[1], d[0], d[1], ed.class);
            }
            if ed.class == Class::Terrace && run > 90.0 && seen.insert("terrace") {
                let (p, d) = ed.at(ed.ta + 30.0);
                println!("terrace {} at {:.1} {:.1} dir {:.2} {:.2}", n.name(e as u32), p[0], p[1], d[0], d[1]);
            }
            if ed.class == Class::Lane && run > 200.0 && seen.insert("lane") {
                let (p, d) = ed.at(ed.ta + 60.0);
                println!("lane {} at {:.1} {:.1} dir {:.2} {:.2}", n.name(e as u32), p[0], p[1], d[0], d[1]);
            }
            if ed.class == Class::Estate && run > 90.0 && seen.insert("estate") {
                let (p, d) = ed.at(ed.ta + 40.0);
                println!("estate {} at {:.1} {:.1} dir {:.2} {:.2}", n.name(e as u32), p[0], p[1], d[0], d[1]);
            }
            for (at_b, node) in [(false, ed.a), (true, ed.b)] {
                let k = n.nodes[node as usize].kind;
                if ed.class == Class::Dual && k == NodeKind::Roundabout && run > 300.0 && seen.insert("dual") {
                    let s = if at_b { ed.len - ed.tb - 120.0 } else { ed.ta + 120.0 };
                    let (p, d) = ed.at(s);
                    println!("dual {} at {:.1} {:.1} dir {:.2} {:.2} towards b {}", n.name(e as u32), p[0], p[1], d[0], d[1], at_b);
                }
                if k == NodeKind::Mini && seen.insert("mini") {
                    let nd = &n.nodes[node as usize];
                    println!("mini at {:.1} {:.1}", nd.x, nd.z);
                }
            }
        }
        for e in 0..n.edges.len() as u32 {
            for (part, q, f) in approach_spots(n, e) {
                if seen.insert(part) {
                    println!("sign {part} at {:.1} {:.1} face {:.2} {:.2}", q[0], q[1], f[0], f[1]);
                }
            }
        }
        for pl in n.layout.places.iter().filter(|p| p.kind == "school") {
            let (gx, gz) = F::facing(pl.x, pl.z, pl.face).p(-18.0, -31.0);
            if let Some(sp) = n.spot_near([gx, gz], 40.0) {
                let k = n.kerb(sp);
                println!("school gate {:.1} {:.1} kerb {:.1} {:.1} road dir {:.2} {:.2}", gx, gz, k[0], k[1], n.lane_dir(sp)[0], n.lane_dir(sp)[1]);
            }
        }
        for nd in &n.nodes {
            if nd.kind == NodeKind::Signals {
                for &(e, at_b) in &nd.out {
                    let ed = &n.edges[e as usize];
                    let (p, d) = ed.at(if at_b { ed.len - ed.tb } else { ed.ta });
                    let d = if at_b { mul(d, -1.0) } else { d };
                    let q = add(p, mul(left(d), -(ed.class.half() + 0.6)));
                    println!("  signal pole {:.1} {:.1} looks {:.2} {:.2}", q[0], q[1], d[0], d[1]);
                }
                println!("signals at {:.1} {:.1}", nd.x, nd.z);
            }
        }
        for (p, f) in crate::town::town_signs().iter().take(2) {
            println!("townsign at {:.1} {:.1} face {:.2} {:.2}", p[0], p[1], f[0], f[1]);
        }
    }
}
