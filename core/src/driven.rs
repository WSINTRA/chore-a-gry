//! Somebody else driving: the player sits in the passenger seat while one of the story's people
//! takes a vehicle along the roads to a place (Sophi and her van, docs/STORY.md beat 6). The
//! vehicle is driven by the ordinary traffic AI, which keeps to its lane, gives way and stops
//! for people; this only tells it which turning to take (the shortest way on the road graph)
//! and where to pull up. Hooks in `sim.rs` and `render.rs` are marked `DRIVEN HOOK`.
use crate::footing::{self, Asker, Hint};
use crate::roads;
use crate::sim::{Ai, Driver, Look, Phase, Sim, Step};

pub struct Driven {
    pub(crate) car: u32,
    pub(crate) to: (f32, f32),
    /// Where it pulls up: the point of the road it is driving along nearest `to` (a place's
    /// front can be well back from the kerb, so `to` itself may never be passed close).
    pub(crate) stop: (f32, f32),
    /// Who is at the wheel.
    pub(crate) look: Look,
    /// The junctions to pass, in order.
    path: Vec<u32>,
    pub(crate) arrived: bool,
    pub(crate) t: f32,
    /// What the driver is doing with her face (the story's director: she speaks in the ride's
    /// dialogue).
    pub(crate) perf: crate::gesture::Perform,
}

/// The quickest way along roads that carry traffic from junction `a` to junction `b`.
fn route(a: u32, b: u32) -> Vec<u32> {
    let n = roads::net();
    let m = n.nodes.len();
    let mut cost = vec![f32::MAX; m];
    let mut from = vec![u32::MAX; m];
    let mut heap = std::collections::BinaryHeap::new();
    cost[a as usize] = 0.0;
    heap.push((std::cmp::Reverse(0u32), a));
    while let Some((std::cmp::Reverse(c), k)) = heap.pop() {
        if k == b {
            break;
        }
        if c as f32 / 16.0 > cost[k as usize] + 0.1 {
            continue;
        }
        for &(e, at_b) in &n.nodes[k as usize].out {
            let ed = &n.edges[e as usize];
            if !ed.class.traffic() || (ed.oneway && at_b) {
                continue;
            }
            let o = ed.other(k);
            let c2 = cost[k as usize] + ed.len / ed.class.speed().max(4.0);
            if c2 < cost[o as usize] {
                cost[o as usize] = c2;
                from[o as usize] = k;
                heap.push((std::cmp::Reverse((c2 * 16.0) as u32), o));
            }
        }
    }
    let mut path = vec![b];
    let mut k = b;
    while k != a && from[k as usize] != u32::MAX {
        k = from[k as usize];
        path.push(k);
    }
    path.reverse();
    if path[0] != a {
        return vec![a];
    }
    path
}

/// DRIVEN's system in the step (`feature::STEPS`): a ride.
pub(crate) const STEPS: &[(Phase, Step)] = &[(Phase::Features, |s, _, dt| s.update_driven(dt))];

impl Sim {
    /// Sets a vehicle off for a point with somebody else at the wheel and the player beside
    /// them (he must be sat in it already). It sets off whichever way along its road makes the
    /// shorter journey: a vehicle pointing the wrong way is turned round where it stands first
    /// (a story scene starts this behind a cut), since nobody does a three-point turn in traffic.
    pub fn driven_start(&mut self, car: u32, to: (f32, f32), look: Look) -> bool {
        let n = roads::net();
        let Some(ci) = self.car_index(car) else { return false };
        let (cx, cz, ch) = (self.cars[ci].x, self.cars[ci].z, self.cars[ci].h);
        let (Some(here), Some(there)) = (n.nearest_where(cx, cz, 80.0, |_, e| e.class.traffic()), n.nearest_where(to.0, to.1, 80.0, |_, e| e.class.traffic())) else { return false };
        let ed = &n.edges[here.edge as usize];
        let dd = &n.edges[there.edge as usize];
        let len = |p: &Vec<u32>| p.windows(2).map(|w| n.edge_between(w[0], w[1]).map_or(1.0e6, |e| n.edges[e as usize].len)).sum::<f32>();
        // the way from the end `t` of its road it drives towards (having come from `f`) to the
        // far side of the place: (cost, path from f)
        let way = |f: u32, t: u32, to_t: f32| -> (f32, Vec<u32>) {
            let mut best = (f32::MAX, vec![]);
            for (end, along) in [(dd.a, there.s), (dd.b, dd.len - there.s)] {
                // through the place's near end to its far end
                let far = if end == dd.a { dd.b } else { dd.a };
                let p = route(t, end);
                if p.first() != Some(&t) || p.last() != Some(&end) || p.get(1) == Some(&f) {
                    continue;
                }
                let c = to_t + len(&p) + along;
                if c < best.0 {
                    let mut q = vec![f];
                    q.extend(p);
                    if q.last() != Some(&far) && (here.edge != there.edge) {
                        q.push(far);
                    }
                    best = (c, q);
                }
            }
            // the place is on its own road, ahead of it
            if here.edge == there.edge {
                let ahead = if t == ed.b { there.s >= here.s } else { there.s <= here.s };
                if ahead {
                    best = (0.0, vec![f, t]);
                }
            }
            best
        };
        let d = ed.at(here.s).1;
        let fwd0 = ed.oneway || d[0] * ch.sin() + d[1] * ch.cos() >= 0.0;
        let (fa, ta, la) = if fwd0 { (ed.a, ed.b, ed.len - here.s) } else { (ed.b, ed.a, here.s) };
        let a = way(fa, ta, la);
        let b = if ed.oneway { (f32::MAX, vec![]) } else { way(ta, fa, ed.len - la) };
        let (fwd, path) = if a.0 <= b.0 || b.1.is_empty() { (fwd0, a.1) } else { (!fwd0, b.1) };
        if path.len() < 2 {
            return false;
        }
        if fwd != fwd0 {
            // turned round where it stands, onto the other lane
            let (p, hd) = n.lane(here.edge, here.s, ed.a == path[0]);
            let c = &mut self.cars[ci];
            c.x = p[0];
            c.z = p[1];
            c.h = hd;
            c.vx = 0.0;
            c.vz = 0.0;
        }
        let next = path.get(2).copied().unwrap_or(path[1]);
        let at = dd.at(there.s).0;
        let stop = (at[0], at[1]);
        let c = &mut self.cars[ci];
        c.driver = Driver::Ai;
        c.hb = false;
        c.ai = Some(Ai { fi: path[0] as i32, ti: path[1] as i32, ni: next as i32, ..Default::default() });
        self.player.car = Some(car);
        self.driven = Some(Driven { car, to, stop, look, path, arrived: false, t: 0.0, perf: Default::default() });
        true
    }

    /// DRIVEN HOOK (`car_ai`): the turning to take after the junction it is heading for.
    pub(crate) fn driven_next(&self, i: usize, ai: &Ai) -> Option<(i32, i32)> {
        let d = self.driven.as_ref().filter(|d| d.car == self.cars[i].id)?;
        let k = d.path.iter().rposition(|n| *n as i32 == ai.ti)?;
        d.path.get(k + 1).map(|n| (*n as i32, 0))
    }

    /// DRIVEN HOOK (`car_ai`): it has come to where it is going and pulls up.
    pub(crate) fn driven_halt(&self, i: usize) -> bool {
        self.driven.as_ref().is_some_and(|d| d.car == self.cars[i].id && d.arrived)
    }

    /// DRIVEN HOOK (`step`).
    pub(crate) fn update_driven(&mut self, dt: f32) {
        let Some(d) = self.driven.as_mut() else { return };
        d.t += dt;
        let Some(c) = self.cars.iter_mut().find(|c| c.id == d.car) else {
            self.driven = None;
            return;
        };
        if c.wreck || c.burn >= 0.0 {
            self.driven = None;
            return;
        }
        // there: alongside the place on the road it was making for (the lane is a few metres off
        // the centre line, a pull-in a few more)
        if (c.x - d.stop.0).hypot(c.z - d.stop.1) < 9.0 || (c.x - d.to.0).hypot(c.z - d.to.1) < 11.0 {
            d.arrived = true;
        }
        // (a story scene must end: a van that has got itself lost is put where it was going)
        if d.t > 170.0 && !d.arrived {
            c.x = d.to.0;
            c.z = d.to.1;
            c.vx = 0.0;
            c.vz = 0.0;
            d.arrived = true;
        }
    }

    /// The vehicle the player is being driven in.
    pub fn driven_car(&self) -> Option<(u32, Look)> {
        self.driven.as_ref().map(|d| (d.car, d.look))
    }

    /// Has it pulled up where it was going?
    pub fn driven_done(&self) -> bool {
        self.driven.as_ref().map_or(true, |d| d.arrived && self.cars.iter().find(|c| c.id == d.car).map_or(true, |c| c.speed() < 0.6))
    }

    /// The ride is over: the vehicle is parked and the player gets down on the nearside.
    pub fn driven_end(&mut self) {
        let Some(d) = self.driven.take() else { return };
        if let Some(c) = self.cars.iter_mut().find(|c| c.id == d.car) {
            c.driver = Driver::None;
            c.ai = None;
            c.throttle = 0.0;
            c.hb = true;
            let (x, z) = c.local(-(c.kind.spec().w * 0.5 + 0.7), 0.3);
            if self.player.car == Some(d.car) {
                self.player.car = None;
                self.player.x = x;
                self.player.z = z;
                self.player.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
                self.player.speed = 0.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{CarKind, Input};

    #[test]
    fn somebody_else_drives_him_there_along_the_roads() {
        let mut s = Sim::new(4);
        let n = roads::net();
        // from Garth Road by The Green to the front of Whinney Garth Shops
        let to = crate::story::places::find("Whinney Garth Shops").expect("the shops");
        let e = *n.named_edges("garth road").first().expect("Garth Road");
        let ed = &n.edges[e as usize];
        let (p, hd) = n.lane(e, ed.len * 0.5, true);
        s.cars.clear();
        s.humans.clear();
        let id = s.spawn_car(CarKind::Van, p[0], p[1], hd, 0);
        s.player.x = p[0] + 1.0;
        s.player.z = p[1];
        s.mount_nearest();
        assert!(s.driven_start(id, (to.x, to.z), Look::Town(5)));
        // (what he is on: hers to drive, his for the gang and the jobs, his hands in his lap)
        let m = s.mount();
        assert_eq!((m, m.seated(), m.drives(), m.steers()), (crate::sim::Mount::Driven(id), Some(id), Some(id), None));
        let start = (p[0] - to.x).hypot(p[1] - to.z);
        let mut inp = Input::default();
        // the player's own hands do nothing to it
        inp.fwd = -1.0;
        inp.strafe = 1.0;
        let mut t = 0.0;
        while !s.driven_done() && t < 200.0 {
            s.step(&inp, 1.0 / 30.0);
            s.humans.clear();
            s.cars.retain(|c| c.id == id);
            t += 1.0 / 30.0;
        }
        let c = s.cars.iter().find(|c| c.id == id).unwrap();
        let d = (c.x - to.x).hypot(c.z - to.z);
        assert!(d < 14.0, "the van pulled up {d:.0} m from the shops after {t:.0} s (it set off {start:.0} m away)");
        assert!(t < 160.0, "and drove there rather than being put there: {t:.0} s");
        assert_eq!(s.player.car, Some(id), "he rode in it");
        s.driven_end();
        assert!(s.player.car.is_none() && (s.player.x - c_pos(&s, id).0).hypot(s.player.z - c_pos(&s, id).1) < 3.0, "and gets down beside it");
    }

    /// Beat 6: Sophi drives him from the shops to the market (`story/scenes/06-market-day.txt`,
    /// marks `van` and `drop`). The drop is on the market's own ground, back from the road: she
    /// pulls up on the road beside it, the first time she comes to it, rather than driving on.
    #[test]
    fn she_pulls_up_at_the_market_the_first_time_she_gets_there() {
        let mut s = Sim::new(4);
        let n = roads::net();
        let shops = crate::story::places::find("Whinney Garth Shops").expect("the shops");
        let market = crate::story::places::find("Skelby Market Place").expect("the market");
        let (vx, vz) = shops.front(-13.0, -6.5);
        let to = market.front(0.0, -5.0);
        let h = n.nearest_where(vx, vz, 40.0, |_, e| e.class.traffic()).expect("a road by the shops");
        let (p, hd) = n.lane(h.edge, h.s, true);
        s.cars.clear();
        s.humans.clear();
        let id = s.spawn_car(CarKind::Van, p[0], p[1], hd, 0);
        s.player.x = p[0] + 1.0;
        s.player.z = p[1];
        s.mount_nearest();
        assert!(s.driven_start(id, to, Look::Town(5)));
        let inp = Input::default();
        let (mut t, mut closest) = (0.0, f32::MAX);
        while !s.driven_done() && t < 200.0 {
            s.step(&inp, 1.0 / 30.0);
            s.humans.clear();
            s.cars.retain(|c| c.id == id);
            t += 1.0 / 30.0;
            let (x, z) = c_pos(&s, id);
            closest = closest.min((x - to.0).hypot(z - to.1));
        }
        let (x, z) = c_pos(&s, id);
        let d = (x - to.0).hypot(z - to.1);
        assert!(d < 16.0, "she pulled up {d:.0} m from the market after {t:.0} s");
        assert!(d < closest + 6.0, "she drove past it ({closest:.0} m off) and came back round to {d:.0} m");
        assert!(t < 150.0, "and drove there rather than being put there: {t:.0} s");
    }

    fn c_pos(s: &Sim, id: u32) -> (f32, f32) {
        let c = s.cars.iter().find(|c| c.id == id).unwrap();
        (c.x, c.z)
    }
}
