//! The simulation's use of the road graph (`crate::roads`), for when the town is built on it:
//! where traffic and people appear and how they find their way. A child of `sim` so that it can
//! reach the simulation's private state; `sim.rs` calls in here from the few places that used
//! to do arithmetic on the 80 m lattice.
//!
//! The driving AI keeps its three junctions (from, to, next: `Ai::fi`, `ti`, `ni`), which are
//! now node numbers of the graph (`fj`, `tj`, `nj` are unused). Between junctions a car steers
//! for a point ahead on the left-hand lane of the edge; from the mouth of a junction it follows
//! the turn path to its next edge (clockwise round a roundabout), and gives way at the mouth if
//! it is on the lesser road or entering a roundabout. People walk the pavements edge by edge
//! and cross at the junctions.
use crate::footing::{self, Asker, Hint};
use super::*;
use crate::roads::{self, add, dist, left, mul, Class, NodeKind, P};
use crate::math::{Rng, wrap_angle};

fn path_len(p: &[P]) -> f32 {
    p.windows(2).map(|w| dist(w[0], w[1])).sum()
}

/// The point `d` metres along a path, and how far along it the point nearest `q` is.
fn path_at(p: &[P], d: f32) -> P {
    let mut left_over = d.max(0.0);
    for w in p.windows(2) {
        let l = dist(w[0], w[1]);
        if left_over <= l {
            return roads::lerp(w[0], w[1], left_over / l.max(1e-3));
        }
        left_over -= l;
    }
    p[p.len() - 1]
}

fn path_progress(p: &[P], q: P) -> f32 {
    let (mut best, mut at, mut run) = (f32::MAX, 0.0, 0.0);
    for w in p.windows(2) {
        let (d, t) = roads::seg_dist(q, w[0], w[1]);
        let l = dist(w[0], w[1]);
        if d < best {
            best = d;
            at = run + l * t;
        }
        run += l;
    }
    at
}

struct Leg {
    e: u32,
    fwd: bool,
    /// Where the edge ends for this traffic (the mouth of the junction ahead, or where the
    /// curve round a bend begins), measured the way it travels.
    end: f32,
    /// The way through the junction ahead to the next edge, if there is one.
    turn: Option<(Vec<P>, u32)>,
    /// How far into the next edge, past its mouth, the way through comes out (`Net::bend_back`).
    back: f32,
    /// Where the junction's mouth is: where a car on the lesser road gives way.
    mouth: f32,
}

fn leg(ai: &Ai) -> Option<Leg> {
    let n = roads::net();
    let (f, t, nx) = (ai.fi as u32, ai.ti as u32, ai.ni as u32);
    if f as usize >= n.nodes.len() || t as usize >= n.nodes.len() {
        return None;
    }
    let e = n.edge_between(f, t)?;
    let ed = &n.edges[e as usize];
    let fwd = ed.a == f;
    let mouth = ed.len - if fwd { ed.tb } else { ed.ta };
    let e2 = if (nx as usize) < n.nodes.len() { n.edge_between(t, nx) } else { None };
    let back = e2.map_or(0.0, |e2| n.bend_back(t, e, e2));
    let turn = e2.map(|e2| (n.turn_back(t, e, e2, back), e2));
    Some(Leg { e, fwd, end: mouth - back, turn, back, mouth })
}

/// What `Sim::lane_steer` answers on the lattice, on the graph: the steering error towards a
/// point ahead on the car's lane or turn, how far it has come, and (plus nine metres, which the
/// caller takes off) where it moves on to its next edge.
pub(super) fn lane_steer(x: f32, z: f32, h: f32, vf: f32, ai: &Ai) -> (f32, f32, f32) {
    let n = roads::net();
    let Some(lg) = leg(ai) else {
        // not between two joined junctions (a pursuit car just back on the roads): make for the
        // junction and have the caller choose again
        let (tx, tz) = node_pos(ai.ti, 0);
        return (wrap_angle((tx - x).atan2(tz - z) - h), 100.0, 100.0);
    };
    let ed = &n.edges[lg.e as usize];
    let se = n.nearest_where(x, z, 120.0, |k, _| k == lg.e).map_or(0.0, |hit| if lg.fwd { hit.s } else { ed.len - hit.s });
    let tlen = lg.turn.as_ref().map_or(0.0, |t| path_len(&t.0));
    let s = match &lg.turn {
        Some((p, _)) if se >= lg.end - 0.5 => lg.end + path_progress(p, [x, z]),
        _ => se,
    };
    let look = 7.0 + vf.abs() * 0.35;
    let st = s + look;
    let on_edge = |d: f32| n.lane(lg.e, if lg.fwd { d } else { ed.len - d }, lg.fwd).0;
    let target = if st <= lg.end {
        on_edge(st)
    } else {
        match &lg.turn {
            Some((p, e2)) if st - lg.end < tlen => {
                let _ = e2;
                path_at(p, st - lg.end)
            }
            Some((_, e2)) => {
                // past the turn: along the next edge from its mouth
                let nd = &n.edges[*e2 as usize];
                let fwd2 = nd.a == ai.ti as u32;
                let d = (if fwd2 { nd.ta } else { nd.tb }) + lg.back + st - lg.end - tlen;
                n.lane(*e2, if fwd2 { d } else { nd.len - d }, fwd2).0
            }
            None => on_edge(lg.end),
        }
    };
    let err = wrap_angle((target[0] - x).atan2(target[1] - z) - h);
    (err, s, lg.end + (tlen - 1.0).max(0.0) + 9.0)
}

/// Where a vehicle setting off from junction `from` towards `to` starts: in its lane `d` metres
/// out of the junction's mouth, and its heading.
pub(crate) fn leave(from: u32, to: u32, d: f32) -> (P, f32) {
    let n = roads::net();
    let (a, b) = (&n.nodes[from as usize], &n.nodes[to as usize]);
    match n.edge_between(from, to) {
        Some(e) => {
            let ed = &n.edges[e as usize];
            let fwd = ed.a == from;
            let room = (ed.len - ed.ta - ed.tb).max(0.0);
            let s0 = if fwd { ed.ta } else { ed.tb } + d.min(room * 0.5);
            n.lane(e, if fwd { s0 } else { ed.len - s0 }, fwd)
        }
        None => ([a.x, a.z], (b.x - a.x).atan2(b.z - a.z)),
    }
}

/// Is the way from junction `f` through `t` on to `k` a hairpin: back round by more than 120
/// degrees, between two roads that leave the junction close together? (From Seam Row on to Bank
/// Top north at their fork the way through ran over the wedge of houses between them, and the
/// traffic that took it hit the end wall: `sim::traffic_tests`.)
pub(crate) fn hairpin(f: i32, t: i32, k: i32) -> bool {
    let n = roads::net();
    let ok = |q: i32| q >= 0 && (q as usize) < n.nodes.len();
    if !ok(f) || !ok(t) || !ok(k) || k == f {
        return false;
    }
    let (Some(e1), Some(e2)) = (n.edge_between(f as u32, t as u32), n.edge_between(t as u32, k as u32)) else { return false };
    let (a, b) = (&n.edges[e1 as usize], &n.edges[e2 as usize]);
    let (fwd1, fwd2) = (a.a == f as u32, b.a == t as u32);
    // the headings in at the junction's mouth and out of the next road's
    let h_in = n.lane(e1, if fwd1 { a.len - a.tb } else { a.ta }, fwd1).1;
    let h_out = n.lane(e2, if fwd2 { b.ta } else { b.len - b.tb }, fwd2).1;
    wrap_angle(h_out - h_in).abs() > 120f32.to_radians()
}

/// Is car `b` right in front of car `a`, nose, middle or tail, close enough to stop it?
pub(super) fn in_front_of(a: &Car, b: &Car) -> bool {
    let (fx, fz) = (a.h.sin(), a.h.cos());
    let reach = a.kind.spec().len * 0.5 + 4.0;
    let half = b.kind.spec().len * 0.5 - 0.3;
    [0.0, half, -half].iter().any(|f| {
        let (x, z) = b.local(0.0, *f);
        let (rx, rz) = (x - a.x, z - a.z);
        let (ahead, lat) = (rx * fx + rz * fz, -rx * fz + rz * fx);
        ahead > 0.5 && ahead < reach && lat.abs() < 1.9
    })
}

/// What an untroubled driver does on the road the car is on, m/s.
pub(super) fn cruise(ai: &Ai) -> f32 {
    let n = roads::net();
    n.edge_between(ai.fi.max(0) as u32, ai.ti.max(0) as u32).map_or(9.0, |e| n.edges[e as usize].class.speed().min(17.0))
}

/// Is there a speed hump just ahead of a driver `s` metres along its road, or under it
/// (`roads::humps`)? It is taken at `humps::SPEED`.
pub(super) fn hump_ahead(ai: &Ai, s: f32) -> bool {
    let Some(lg) = leg(ai) else { return false };
    let here = if lg.fwd { s } else { roads::net().edges[lg.e as usize].len - s };
    roads::humps::ahead(lg.e, here, lg.fwd).is_some()
}

impl Sim {
    /// STORY HOOK: does edge `e` run through a stretch a story scene keeps clear of everything
    /// (`Sim::closed`)?
    pub(crate) fn closed_edge(&self, e: u32) -> bool {
        self.closed_edge_to(e, false)
    }

    /// The same for a vehicle: `trap` is a horse and trap, kept off the stretches closed to traps
    /// only as well.
    pub(crate) fn closed_edge_to(&self, e: u32, trap: bool) -> bool {
        if self.closed.is_empty() {
            return false;
        }
        let ed = &roads::net().edges[e as usize];
        self.closed.iter().any(|&(x, z, r, only)| (trap || !only) && ed.pts.iter().any(|p| (p[0] - x).hypot(p[1] - z) < r))
    }

    /// The same for the road from junction `a` to junction `b`.
    pub(crate) fn closed_between(&self, a: i32, b: i32) -> bool {
        self.closed_between_to(a, b, false)
    }

    pub(crate) fn closed_between_to(&self, a: i32, b: i32, trap: bool) -> bool {
        if self.closed.is_empty() || a < 0 || b < 0 {
            return false;
        }
        roads::net().edge_between(a as u32, b as u32).is_some_and(|e| self.closed_edge_to(e, trap))
    }

    /// Is a point in a stretch kept clear of everything?
    pub(crate) fn in_closed(&self, x: f32, z: f32) -> bool {
        self.in_closed_to(x, z, false)
    }

    /// Is a point in a stretch kept clear (of traps too, for `trap`)?
    pub(crate) fn in_closed_to(&self, x: f32, z: f32, trap: bool) -> bool {
        self.closed.iter().any(|&(cx, cz, r, only)| (trap || !only) && (x - cx).hypot(z - cz) < r)
    }

    /// Should car `i` wait at the mouth of the junction ahead? It gives way when it is about
    /// to enter a roundabout, or is on the lesser road of a junction, and something is moving
    /// through.
    pub(super) fn gives_way(&self, i: usize, ai: &Ai) -> bool {
        let n = roads::net();
        let Some(lg) = leg(ai) else { return false };
        let c = &self.cars[i];
        let ed = &n.edges[lg.e as usize];
        let node = &n.nodes[ai.ti as usize];
        if node.out.len() < 3 {
            return false;
        }
        // at signals the lights say who goes (`stop_line` holds the others at their lines): a
        // car on green gives way only to one let go with it, or still in the junction, and never
        // to one waiting at a red
        let signals = node.kind == NodeKind::Signals;
        let held = |o: &Car| {
            signals
                && o.ai.as_ref().is_some_and(|b| {
                    let Some(e) = n.edge_between(b.fi as u32, b.ti as u32).filter(|_| b.ti == ai.ti) else { return false };
                    let oe = &n.edges[e as usize];
                    let trim = if oe.b == ai.ti as u32 { oe.tb } else { oe.ta };
                    // (on its own arm still, short of the junction's mouth: one that went in on
                    // the amber is in the junction, and is given way to)
                    let behind = (o.x - node.x).hypot(o.z - node.z) > trim + 0.5;
                    behind && crate::roads::signals::arm_aspect(ai.ti as u32, e, self.time).is_some_and(|a| !matches!(a, crate::roads::signals::Aspect::Green | crate::roads::signals::Aspect::Amber))
                })
        };
        let Some(hit) = n.nearest_where(c.x, c.z, 30.0, |k, _| k == lg.e) else { return false };
        let s = if lg.fwd { hit.s } else { ed.len - hit.s };
        if s < lg.mouth - 9.0 || s > lg.mouth + 0.5 {
            return false;
        }
        let r = if node.kind == NodeKind::Roundabout { node.r + 4.0 } else { (ed.len - lg.mouth) + 9.0 };
        let mine = (c.x - node.x).hypot(c.z - node.z);
        let through = |o: &Car| o.driver != Driver::None && o.vx.hypot(o.vz) > 1.5 && (o.x - node.x).hypot(o.z - node.z) < r.min(mine - 1.0);
        // whatever the roads, it lets a car from another arm that is nearer the junction and
        // going the same way out go first: two turning into one lane together ran on side by
        // side, the one on the kerb side into the cars left there (Cliff Street from Opal Row)
        if self.cars.iter().enumerate().any(|(k, o)| k != i && through(o) && o.ai.as_ref().is_some_and(|b| b.ti == ai.ti && b.ni == ai.ni && b.fi != ai.fi)) {
            return true;
        }
        // and whatever the roads, first come first served. It waits for a car from another arm
        // that is on the move and nearer the junction than it is (in it, or at its own mouth);
        // for one stood at or in the junction that got there first (the lower number: with no
        // order among those stood, they all set off together and met in the middle, from four
        // arms at once at a crossroads of the High Street, and locked it solid); and
        // for one still in it on its way out, unless that one is going out down this car's arm
        // or ahead of it down the same road. Never for one that this car is itself in the way
        // of: that one cannot go first. On roads of a rank, two that came to a crossroads
        // together went into it together and into each other (`sim::traffic_tests`).
        if node.kind != NodeKind::Roundabout {
            let box_r = (ed.len - lg.mouth) + 3.0;
            let first = |k: usize, o: &Car| {
                let Some(b) = o.ai.as_ref() else { return false };
                if o.driver != Driver::Ai || in_front_of(o, c) {
                    return false;
                }
                let d = (o.x - node.x).hypot(o.z - node.z);
                let coming = b.ti == ai.ti
                    && b.fi != ai.fi
                    && if o.speed() >= 1.0 { d < mine - 0.5 || d < mine + 0.5 && k < i } else { d < mine + 4.0 && o.id < c.id };
                let leaving = b.fi == ai.ti && b.ti != ai.fi && b.ti != ai.ni && d < box_r && o.speed() >= 1.0;
                coming || leaving
            };
            if self.cars.iter().enumerate().any(|(k, o)| k != i && first(k, o) && !held(o)) {
                return true;
            }
        }
        if signals {
            return false;
        }
        let best = node.out.iter().map(|o| n.edges[o.0 as usize].class.rank()).min().unwrap_or(0);
        if node.kind != NodeKind::Roundabout && ed.class.rank() <= best {
            return false;
        }
        self.cars.iter().enumerate().any(|(k, o)| k != i && through(o))
    }

    /// Where car `ai` (going `vf` m/s, `s` metres along its edge as `lane_steer` counts) must
    /// stop, if it must: the stop line of a signal that is not showing green, or of a level
    /// crossing that is closing or closed (`signals.rs`); as metres along the edge the same way.
    /// On amber, red and amber, or a crossing's amber, a car too near the line to stop goes on;
    /// past the line, it goes on whatever.
    pub(super) fn stop_line(&self, ai: &Ai, s: f32, vf: f32) -> Option<f32> {
        use crate::roads::signals::{arm_aspect, crossing_on, Aspect};
        let n = roads::net();
        let lg = leg(ai)?;
        let ed = &n.edges[lg.e as usize];
        // could it stop before `line` braking at about 4 m/s/s?
        let can_stop = |line: f32| line - s > vf.max(0.0).powi(2) / 8.0 + 1.0;
        let mut out: Option<f32> = None;
        let mut take = |line: f32| {
            if s < line + 0.3 {
                out = Some(out.map_or(line, |o: f32| o.min(line)));
            }
        };
        if let Some(a) = arm_aspect(ai.ti as u32, lg.e, self.time) {
            let line = lg.mouth - 1.2;
            if a == Aspect::Red || (a != Aspect::Green && can_stop(line)) {
                take(line);
            }
        }
        // a level crossing ahead on this edge
        let here = if lg.fwd { s } else { ed.len - s };
        if let Some((k, c)) = crossing_on(lg.e, here, 80.0) {
            let ph = self.closings.phase(k, self.time);
            if ph.closed {
                for a in c.approaches() {
                    // the approach this car comes in on: the one behind it, the way it goes
                    if (a.side < 0.0) != lg.fwd {
                        continue;
                    }
                    let line = if lg.fwd { a.stop_s } else { ed.len - a.stop_s };
                    if ph.reds.is_some() || can_stop(line) {
                        take(line);
                    }
                }
            }
        }
        out
    }

    /// (`a_trap`: a horse and trap whatever the dice say, where one may go: the harness's.)
    pub(super) fn spawn_traffic_graph(&mut self, initial: bool, a_trap: bool) -> bool {
        let n = roads::net();
        let (px, pz) = (self.player.x, self.player.z);
        // (in the order of their keys, not their numbers: a road added across the map, which
        // numbers the edges afresh, changes nothing of what this seed draws here)
        let mut near = n.edges_in(px - 230.0, pz - 230.0, px + 230.0, pz + 230.0);
        near.sort_by_key(|e| (n.ekey(*e), *e));
        if near.is_empty() {
            return false;
        }
        for _ in 0..8 {
            let e = near[self.rngs.traffic.idx(near.len())];
            let ed = &n.edges[e as usize];
            // (nothing comes or goes on an unadopted estate road: it is a building site's)
            if !ed.class.traffic() || ed.unadopted || ed.len - ed.ta - ed.tb < 24.0 || self.closed_edge(e) {
                continue;
            }
            // more of the traffic on the bigger roads
            if matches!(ed.class, Class::Terrace | Class::Estate) && self.rngs.traffic.chance(0.6) {
                continue;
            }
            let fwd = ed.oneway || self.rngs.traffic.chance(0.5);
            // (out of a dead end, not into it: there is nowhere to turn at the end of one)
            let fwd = if !ed.oneway && crate::world::dead_end(if fwd { ed.b } else { ed.a } as i32, if fwd { ed.a } else { ed.b } as i32) { !fwd } else { fwd };
            let s = self.rngs.traffic.range(ed.ta + 8.0, ed.len - ed.tb - 8.0);
            let (p, hd) = n.lane(e, s, fwd);
            let d = (p[0] - px).hypot(p[1] - pz);
            if d < if initial { 25.0 } else { 80.0 } || d > 230.0 {
                continue;
            }
            // (once the town is under way, a motor or a horse and trap comes on only where he
            // cannot see it: nothing pops into the road in front of him, `Sim::in_sight`)
            if !initial && self.in_sight(p[0], p[1], 3.0) {
                continue;
            }
            // (cars asleep at the kerb are out of the lane)
            if self.cars.iter().any(|c| !c.asleep && (c.x - p[0]).abs() < 12.0 && (c.z - p[1]).abs() < 12.0) {
                continue;
            }
            let r = self.rngs.traffic.f();
            let lanes = matches!(ed.class, Class::Lane);
            let none_about = !self.cars.iter().any(|c| c.is_trap() && c.driver == Driver::Ai);
            let p_trap = if ed.class == Class::Dual { 0.0 } else if lanes { 0.32 } else if none_about { 0.16 } else { 0.067 };
            // (a road a story scene keeps clear of traps gets a car instead: `clear ... traps`)
            let trap = self.rngs.traffic.chance(p_trap) && !self.closed_edge_to(e, true) || a_trap;
            let kind = if trap { CarKind::Trap } else if r < 0.07 { CarKind::Police } else { civilian_kind((r - 0.07) / 0.93) };
            // (a trap's cob: a coat weighted to the coloured ones and markings of its own, by one
            // draw, as the coat always took)
            let col = if trap {
                let key = (self.rngs.traffic.f() * 16_777_216.0) as u32;
                let coat = crate::coats::pick(key);
                crate::coats::trap_color(coat, crate::coats::Marks::pick(coat, key))
            } else {
                CAR_COLORS[self.rngs.traffic.idx(12)]
            };
            let id = self.spawn_car(kind, p[0], p[1], hd, col);
            let (from, to) = if fwd { (ed.a, ed.b) } else { (ed.b, ed.a) };
            // (on to a road that goes somewhere, as `Sim::pick_next` chooses: given any way on,
            // cars were set off into dead ends and turned round at their ends into the walls
            // and each other, `sim::traffic_tests`; where the only road that goes somewhere is
            // the way back, any other way on, as there)
            let (mut nn, mut nc) = crate::world::through_neighbors(to as i32, 0);
            if nn[..nc].iter().all(|k| k.0 == from as i32) {
                (nn, nc) = neighbors(to as i32, 0);
            }
            let mut next = nn[self.rngs.traffic.idx(nc)];
            if next.0 == from as i32 {
                next = nn[(nn.iter().position(|k| *k == next).unwrap() + 1) % nc];
            }
            // (and not round a hairpin when there is another way: `hairpin`)
            if hairpin(from as i32, to as i32, next.0) {
                if let Some(k) = nn[..nc].iter().find(|k| k.0 != from as i32 && !hairpin(from as i32, to as i32, k.0)) {
                    next = *k;
                }
            }
            // (not on to a road a story scene keeps clear, when there is another way)
            if self.closed_between_to(to as i32, next.0, trap) {
                if let Some(k) = nn[..nc].iter().find(|k| k.0 != from as i32 && !self.closed_between_to(to as i32, k.0, trap)) {
                    next = *k;
                }
            }
            let c = self.car_mut(id).unwrap();
            c.driver = Driver::Ai;
            c.hb = false;
            c.pristine = false;
            c.officers = if kind == CarKind::Police { 2 } else { 0 };
            let v0 = if trap { 4.5 } else { 8.0 };
            c.vx = hd.sin() * v0;
            c.vz = hd.cos() * v0;
            c.ai = Some(Ai { fi: from as i32, fj: 0, ti: to as i32, tj: 0, ni: next.0, nj: 0, ..Default::default() });
            return true;
        }
        false
    }

    pub(super) fn spawn_ped_graph(&mut self, initial: bool) -> bool {
        let n = roads::net();
        let (px, pz) = (self.player.x, self.player.z);
        // the sands in front of the promenade keep their strollers
        if px > 40.0 && self.rngs.peds.chance(0.25) && footing::at(180.0, pz, Asker::Feet, Hint::NONE).y > 0.05 {
            let (x, z) = (self.rngs.peds.range(172.0, 252.0), pz + self.rngs.peds.range(-190.0, 190.0));
            if footing::at(180.0, z, Asker::Feet, Hint::NONE).y > 0.05 && (x - px).hypot(z - pz) > if initial { 12.0 } else { 55.0 } {
                let i = self.spawn_human(HKind::Ped, x, z);
                self.humans[i].node = None;
                self.humans[i].beach = true;
                return true;
            }
        }
        let mut near = n.edges_in(px - 190.0, pz - 190.0, px + 190.0, pz + 190.0);
        near.sort_by_key(|e| (n.ekey(*e), *e));
        if near.is_empty() {
            return false;
        }
        for _ in 0..8 {
            let e = near[self.rngs.peds.idx(near.len())];
            let ed = &n.edges[e as usize];
            if ed.class.pavement() <= 0.0 || ed.class == Class::A && !self.rngs.peds.chance(0.3) || ed.len - ed.ta - ed.tb < 12.0 || self.closed_edge(e) {
                continue;
            }
            let s = self.rngs.peds.range(ed.ta + 2.0, ed.len - ed.tb - 2.0);
            let side = self.rngs.peds.sign() as i32;
            let p = pavement(e, s, side);
            if n.layout.district_at(p).is_none() && !self.rngs.peds.chance(0.15) {
                continue;
            }
            let d = (p[0] - px).hypot(p[1] - pz);
            if d < if initial { 12.0 } else { 55.0 } || d > 200.0 {
                continue;
            }
            // never inside a wall or against one (a lamp post, a yard wall at the back of the
            // pavement): stood clear of it (which draws nothing from the random numbers)
            let (mut x, mut z) = (p[0], p[1]);
            self.world.collide_circle(&mut x, &mut z, 0.45);
            let i = self.spawn_human(HKind::Ped, x, z);
            // (who walks here: the townsfolk of this part of the town)
            self.humans[i].look = super::folk_look(self.humans[i].look, x, z);
            // (SCOOTERS: now and then an old lad on his mobility scooter: `sim/scooter.rs`)
            self.humans[i].look = super::scooter::rider_look(self.humans[i].look, x, z);
            let toward_b = self.rngs.peds.chance(0.5) as i32;
            self.humans[i].node = Some((e as i32, side, toward_b, s as i32));
            self.humans[i].beach = false;
            return true;
        }
        false
    }
}

/// A point on the pavement of an edge: `s` metres along it, on the left (`side` 1) or right (-1).
fn pavement(e: u32, s: f32, side: i32) -> P {
    let n = roads::net();
    let ed = &n.edges[e as usize];
    let (p, d) = ed.at(s);
    let c = ed.class;
    let off = if c.pavement() > 0.0 { c.half() + c.verge() + c.pavement() * 0.5 } else { c.half() + 0.8 };
    add(p, mul(left(d), side as f32 * off))
}

/// Where a pedestrian walks to next: on along the pavement of their edge, and at its end onto
/// a pavement of another road that meets it there (so they cross at the junction).
/// `Human::node` is (edge, side, towards `b`?, metres along).
pub(super) fn next_target(rng: &mut Rng, h: &mut Human) {
    let n = roads::net();
    let (mut e, mut side, mut toward_b, mut s) = match h.node {
        Some((e, side, tb, s)) if (e as usize) < n.edges.len() => (e as u32, side, tb != 0, s as f32),
        _ => {
            // adopt the nearest road with a pavement
            match n.nearest_where(h.x, h.z, 120.0, |_, ed| ed.class.pavement() > 0.0) {
                Some(hit) => (hit.edge, if hit.off >= 0.0 { 1 } else { -1 }, rng.chance(0.5), hit.s),
                None => {
                    h.tx = h.x + rng.range(-20.0, 20.0);
                    h.tz = h.z + rng.range(-20.0, 20.0);
                    return;
                }
            }
        }
    };
    let ed = &n.edges[e as usize];
    let (lo, hi) = (ed.ta + 1.0, ed.len - ed.tb - 1.0);
    let at_end = if toward_b { s >= hi - 1.5 } else { s <= lo + 1.5 };
    if at_end {
        // onto another road at this junction, or back the way they came
        let node = &n.nodes[(if toward_b { ed.b } else { ed.a }) as usize];
        let walk: Vec<&(u32, bool)> = node.out.iter().filter(|o| n.edges[o.0 as usize].class.pavement() > 0.0 && n.edges[o.0 as usize].class != Class::Dual).collect();
        if let Some(&(e2, at_b)) = (!walk.is_empty()).then(|| walk[rng.idx(walk.len())]) {
            let nd = &n.edges[e2 as usize];
            e = e2;
            toward_b = !at_b;
            s = if at_b { nd.len - nd.tb - 1.0 } else { nd.ta + 1.0 };
            if rng.chance(0.5) {
                side = -side;
            }
        } else {
            toward_b = !toward_b;
        }
    }
    let ed = &n.edges[e as usize];
    let (lo, hi) = (ed.ta + 1.0, (ed.len - ed.tb - 1.0).max(ed.ta + 1.0));
    s = if toward_b { (s + 22.0).min(hi) } else { (s - 22.0).max(lo) };
    h.node = Some((e as i32, side, toward_b as i32, s as i32));
    let mut p = pavement(e, s, side);
    // (at the mouth of a wide junction the pavement's end can lie in the other road: the point a
    // metre or more back along it, so that nobody's way ends in the road and the next one runs
    // along it)
    for k in 1..=6 {
        if !crate::roads::on_carriageway(p[0], p[1]) {
            break;
        }
        let back = if toward_b { -(k as f32) } else { k as f32 };
        p = pavement(e, (s + back).clamp(lo, hi.max(lo)), side);
    }
    h.tx = p[0] + h.jx * 0.3;
    h.tz = p[1] + h.jz * 0.3;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Along a path: its length, the point some way along it (held at its ends), and how far
    /// along it the point nearest another is.
    #[test]
    fn a_path_is_measured_and_walked() {
        let p = [[0.0, 0.0], [3.0, 0.0], [3.0, 4.0]];
        assert_eq!(path_len(&p), 7.0);
        assert_eq!(path_at(&p, 1.5), [1.5, 0.0]);
        assert_eq!(path_at(&p, 5.0), [3.0, 2.0]);
        assert_eq!((path_at(&p, -2.0), path_at(&p, 99.0)), ([0.0, 0.0], [3.0, 4.0]));
        assert!((path_progress(&p, [4.0, 3.0]) - 6.0).abs() < 1e-5);
        assert!((path_progress(&p, [1.0, -2.0]) - 1.0).abs() < 1e-5);
    }

    /// A car sets off from a junction in the left-hand lane of the road to the next, out of the
    /// junction's mouth, facing along it; steering for its lane it has nothing to correct when
    /// it faces along it and a half turn when it faces back; it cruises at its road's speed.
    #[test]
    fn a_car_leaves_a_junction_in_its_lane_and_steers_along_it() {
        let n = roads::net();
        let mut checked = 0;
        for (e, ed) in n.edges.iter().enumerate().filter(|(_, ed)| ed.len - ed.ta - ed.tb > 40.0 && ed.class.lane() > 1.0 && ed.class.traffic()).step_by(7).take(60) {
            let e = e as u32;
            for (from, to, fwd) in [(ed.a, ed.b, true), (ed.b, ed.a, false)] {
                let (p, h) = leave(from, to, 5.0);
                let s = if fwd { ed.ta + 5.0 } else { ed.len - ed.tb - 5.0 };
                let (c, d) = ed.at(s);
                let d = if fwd { d } else { mul(d, -1.0) };
                assert!((dist(p, c) - ed.class.lane()).abs() < 0.05, "edge {e}: {} m off the centre", dist(p, c));
                assert!(roads::cross(d, roads::sub(p, c)) < 0.0, "edge {e}: not in the left-hand lane");
                assert!(wrap_angle(h - d[0].atan2(d[1])).abs() < 0.01, "edge {e}: heading {h}");
                let ai = Ai { fi: from as i32, ti: to as i32, ni: -1, ..Default::default() };
                let (err, s_at, _) = lane_steer(p[0], p[1], h, 8.0, &ai);
                // (where the road bends within the look-ahead it steers for the bend: the loop of
                // an estate road, Beck Drive's, came into the sample when roads were added)
                let ahead = ed.at(if fwd { s + 10.0 } else { s - 10.0 }).1;
                if roads::cross(ahead, ed.at(s).1).abs() < 0.1 {
                    assert!(err.abs() < 0.2, "edge {e} ({}): steers {err} on its own lane", n.name(e));
                }
                let s_from = if fwd { s } else { ed.len - s };
                assert!((s_at - s_from).abs() < 1.5, "edge {e}: {s_at} along, not {s_from}");
                let (back, _, _) = lane_steer(p[0], p[1], h + std::f32::consts::PI, 8.0, &ai);
                assert!(back.abs() > 2.5, "edge {e}: facing back steers only {back}");
                assert_eq!(cruise(&ai), ed.class.speed().min(17.0));
                checked += 1;
            }
        }
        assert!(checked > 40, "{checked} edges");
        // no road between them: straight at the other, from where it is
        let (a, b) = (n.nodes.iter().position(|x| x.out.len() >= 3).unwrap() as u32, n.nodes.len() as u32 - 1);
        if n.edge_between(a, b).is_none() {
            let (p, h) = leave(a, b, 5.0);
            let (na, nb) = (&n.nodes[a as usize], &n.nodes[b as usize]);
            assert_eq!(p, [na.x, na.z]);
            assert!((h - (nb.x - na.x).atan2(nb.z - na.z)).abs() < 1e-5);
        }
        assert_eq!(cruise(&Ai { fi: -1, ti: -1, ..Default::default() }), 9.0);
    }

    /// A hairpin is a way back round by more than 120 degrees: straight on through a bend of
    /// two roads end to end never is, nor a way back the way it came or off the map.
    #[test]
    fn straight_on_is_never_a_hairpin() {
        let n = roads::net();
        let mut seen = 0;
        for (t, node) in n.nodes.iter().enumerate().filter(|(_, x)| x.out.len() == 2) {
            let (e1, e2) = (&n.edges[node.out[0].0 as usize], &n.edges[node.out[1].0 as usize]);
            let (f, k) = (e1.other(t as u32), e2.other(t as u32));
            if f == k {
                continue;
            }
            let d1 = leaving(e1, t as u32);
            let d2 = leaving(e2, t as u32);
            // a gentle bend: the roads leave it nearly opposite ways
            if roads::dot(d1, d2) < -0.9 {
                assert!(!hairpin(f as i32, t as i32, k as i32), "through node {t} is a hairpin");
                seen += 1;
            } else if roads::dot(d1, d2) > 0.6 {
                assert!(hairpin(f as i32, t as i32, k as i32), "back round node {t} (sharper than 50 degrees) is not a hairpin");
            }
        }
        assert!(seen > 20, "{seen} bends");
        assert!(!hairpin(0, 1, 0) && !hairpin(-1, 0, 1) && !hairpin(0, 0, n.nodes.len() as i32));
    }

    /// Which way an edge leaves node `t`, over its first ten metres.
    fn leaving(e: &roads::Edge, t: u32) -> P {
        let s = e.len.min(10.0);
        let (p, q) = if e.a == t { (e.at(0.0).0, e.at(s).0) } else { (e.at(e.len).0, e.at(e.len - s).0) };
        roads::unit(roads::sub(q, p))
    }
}
