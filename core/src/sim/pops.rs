//! Things that come or go near the camera where it can see them (`Sim::watch_pops`: the
//! harness's `pops`, `pop_last` and `people_pops`).
//!
//! `trap_pops`, `stray_pops` and `cars_gone_in_sight` each watch one kind of thing in the whole
//! of the view. This watches everything that streams with the town (cars, the street props,
//! horses, sheep, stray dogs and people) within `NEAR` metres of the camera: a thing there and in
//! sight one step and gone from the world the next, one that was nowhere the step before and is
//! there now, or one that has jumped more than `JUMP` metres in a step, is a pop. A new picture
//! (a cut, a jump of the camera or of him) and the `SETTLE` after it is not. Whatever comes or goes within reach of him (a prop
//! picked up, a car got into) or of a car (people getting in or out) is his or theirs, not the
//! town's. Tiles are made 240 m and more off and dropped past 400 m (`world::LOAD_R`), so the
//! town streaming in and out never shows here: `pops` (the things and the animals) should stay
//! 0 (test `nothing_pops_in_near_the_camera_across_the_tiles`). People are counted apart
//! (`people_pops`): passers-by still come on 55 m from him wherever the camera looks
//! (`sim/graph.rs` `spawn_ped_graph`; harness/tasks/playthrough/popping.md P59).

use super::Sim;
use crate::math::V3;
use std::collections::HashMap;

/// How near the camera a thing must be to count.
pub(crate) const NEAR: f32 = 80.0;
/// A step farther than this is a jump.
const JUMP: f32 = 5.0;
/// How long after a cut what comes on is still part of the new picture (s): the crowd's, the
/// strays' and the kerb cars' turns come round every 0.6 s at most.
const SETTLE: f32 = 0.7;

#[derive(Default)]
pub(crate) struct Pops {
    /// Every thing of each kind about last step, and where it was.
    all: Vec<HashMap<u32, (f32, f32)>>,
    /// Those of them within `NEAR` of the camera and in sight last step.
    seen: Vec<Vec<u32>>,
    /// Where the camera was last step (none before the first).
    cam: Option<(V3, V3)>,
    /// Where he was last step.
    me: Option<(f32, f32)>,
    /// When the camera last cut to a new picture (`Sim::time`).
    pub(crate) cut_t: f32,
    /// How many things and animals have popped since the start.
    pub(crate) n: u32,
    /// The last of everything, people too: "car out 42 m (-160, -358)".
    pub(crate) last: String,
    /// How many people have popped since the start.
    pub(crate) people: u32,
    /// The horses and traps in traffic, watched in the whole of the view (`Sim::watch_traps`).
    pub(crate) traps: TrapPops,
}

/// Horses and traps in traffic the camera saw last step, the newest vehicle id then, and how
/// many have come or gone in sight (`Sim::watch_traps`: the harness's `trap_pops`).
pub(crate) struct TrapPops {
    seen: Vec<u32>,
    max: u32,
    /// Where the camera was then: a cut to another shot is a new picture, not a pop.
    cam: (V3, V3),
    pub(crate) n: u32,
}

impl Default for TrapPops {
    fn default() -> Self {
        TrapPops { seen: vec![], max: 0, cam: (crate::math::v3(0.0, 0.0, 0.0), crate::math::v3(0.0, 0.0, 0.0)), n: 0 }
    }
}

impl Sim {
    /// Counts horses and traps in traffic that come or go while the camera can see where they
    /// are (a new one there, or one seen last step and gone now): the harness's `trap_pops`,
    /// which should stay 0. (One that stops being driven, or is taken, is not counted.)
    pub(crate) fn watch_traps(&mut self) {
        let max = self.cars.iter().map(|c| c.id).max().unwrap_or(0);
        // (a cut to another shot, or a jump, is a new picture: nothing popped in it)
        let (pos, target, _) = self.view.unwrap_or((self.cam.pos, self.cam.target, self.cam.fov));
        let (p0, t0) = self.pops.traps.cam;
        let cut = (pos - p0).norm() > 6.0 || ((target - pos).normalize() - (t0 - p0).normalize()).norm() > 0.35;
        self.pops.traps.cam = (pos, target);
        for id in std::mem::take(&mut self.pops.traps.seen) {
            if !cut && !self.cars.iter().any(|c| c.id == id) {
                self.pops.traps.n += 1;
            }
        }
        let seen: Vec<(u32, bool)> = self.cars.iter().filter(|c| c.is_trap() && c.driver == super::Driver::Ai).map(|c| (c.id, self.in_sight(c.x, c.z, 3.0))).collect();
        for (id, s) in seen {
            if s {
                if id > self.pops.traps.max && self.pops.traps.max > 0 && !cut {
                    self.pops.traps.n += 1;
                }
                self.pops.traps.seen.push(id);
            }
        }
        self.pops.traps.max = self.pops.traps.max.max(max);
    }

    /// The camera cut to a new picture (a jump, another shot) a moment ago: what is put down
    /// now may be put down in view, as it is in the first frame of the new picture.
    pub(crate) fn new_picture(&self) -> bool {
        self.time - self.pops.cut_t < 1.5
    }

    /// Somebody put down at (`x`, `z`) would be seen coming on: within `NEAR` and a margin of
    /// the camera, and in sight. (Farther than that a figure coming on is a few pixels in the
    /// haze, and leaving out everywhere in sight would leave the pavements ahead empty.)
    pub(crate) fn seen_near(&self, x: f32, z: f32) -> bool {
        let (pos, _, _) = self.view.unwrap_or((self.cam.pos, self.cam.target, self.cam.fov));
        (x - pos.x).hypot(z - pos.z) < NEAR + 20.0 && self.in_sight(x, z, 1.0)
    }

    /// Everything of each kind about now, with its place: what is drawn of it. The vehicles,
    /// the props, everybody else's who stands about (`Systems::stood`: a kind each), and last
    /// the people.
    fn pop_things(&self) -> Vec<Vec<(u32, f32, f32)>> {
        let mut all = vec![self.cars.iter().filter(|c| !c.dead).map(|c| (c.id, c.x, c.z)).collect(), self.props.iter().map(|p| (p.id, p.x, p.z)).collect()];
        all.extend(self.others());
        all.push(self.humans.iter().filter(|h| !h.remove).map(|h| (h.id, h.x, h.z)).collect());
        all
    }

    /// What the things of list `k` of `pop_things` are called.
    fn pop_kind(&self, k: usize) -> &'static str {
        match k {
            0 => "car",
            1 => "prop",
            k => self.systems.stood.get(k - 2).map_or("person", |s| s.kind),
        }
    }

    /// Counts what came, went or jumped near the camera in sight since the last step (`Pops`).
    pub(crate) fn watch_pops(&mut self) {
        let (pos, target, _) = self.view.unwrap_or((self.cam.pos, self.cam.target, self.cam.fov));
        let apart = |(p0, t0): (V3, V3), (p1, t1): (V3, V3)| (p1 - p0).norm() > 6.0 || ((t1 - p1).normalize() - (t0 - p0).normalize()).norm() > 0.35;
        // a new picture: the drawn camera has jumped since the last step, or he has (a teleport
        // this step: the picture drawn next is another, and what went with it went with the old)
        let me = (self.player.x, self.player.z);
        let jumped = self.pops.me.is_some_and(|m| (m.0 - me.0).hypot(m.1 - me.1) > 6.0);
        self.pops.me = Some(me);
        let cut = self.pops.cam.map_or(true, |c| apart(c, (pos, target))) || jumped;
        self.pops.cam = Some((pos, target));
        if cut {
            self.pops.cut_t = self.time;
        }
        // (and the moment after it: the people at places, the strays and the kerb cars of the
        // new picture come on with their own next turn, within `SETTLE`)
        let cut = cut || self.time - self.pops.cut_t < SETTLE;
        let things = self.pop_things();
        self.pops.all.resize_with(things.len(), Default::default);
        self.pops.seen.resize_with(things.len(), Default::default);
        let people = things.len() - 1;
        let (px, pz) = (self.player.x, self.player.z);
        let cars: Vec<(f32, f32)> = self.cars.iter().map(|c| (c.x, c.z)).collect();
        let near_cam = |x: f32, z: f32| (x - pos.x).hypot(z - pos.z) < NEAR;
        // (his, or a car's: see above)
        let own = |k: usize, x: f32, z: f32| (x - px).hypot(z - pz) < 4.0 || (k == people && cars.iter().any(|c| (c.0 - x).hypot(c.1 - z) < 4.0));
        let mut found: Vec<String> = vec![];
        for (k, now) in things.iter().enumerate() {
            let map: HashMap<u32, (f32, f32)> = now.iter().map(|&(id, x, z)| (id, (x, z))).collect();
            if !cut {
                for id in &self.pops.seen[k] {
                    let Some(&(x0, z0)) = self.pops.all[k].get(id) else { continue };
                    match map.get(id) {
                        None if !own(k, x0, z0) => found.push(format!("{} out {:.0} m ({:.0}, {:.0})", self.pop_kind(k), (x0 - pos.x).hypot(z0 - pos.z), x0, z0)),
                        Some(&(x, z)) if (x - x0).hypot(z - z0) > JUMP && !own(k, x, z) && !own(k, x0, z0) => found.push(format!("{} jumped {:.0} m ({:.0}, {:.0})", self.pop_kind(k), (x - x0).hypot(z - z0), x, z)),
                        _ => {}
                    }
                }
                for &(id, x, z) in now {
                    if !self.pops.all[k].contains_key(&id) && near_cam(x, z) && !own(k, x, z) && self.in_sight(x, z, 1.0) {
                        found.push(format!("{} in {:.0} m ({:.0}, {:.0})", self.pop_kind(k), (x - pos.x).hypot(z - pos.z), x, z));
                    }
                }
            }
            self.pops.seen[k] = now.iter().filter(|t| near_cam(t.1, t.2) && self.in_sight(t.1, t.2, 1.0)).map(|t| t.0).collect();
            self.pops.all[k] = map;
        }
        if let Some(l) = found.last() {
            let people = found.iter().filter(|f| f.starts_with("person")).count() as u32;
            self.pops.people += people;
            self.pops.n += found.len() as u32 - people;
            self.pops.last = l.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::lerp_angle;
    use crate::roads::spots::Spot;
    use crate::roads::{net, P};
    use crate::sim::Input;
    use crate::world::ground_y;

    /// The pavement along the roads from the junction nearest `a` to the one nearest `b`, a
    /// point every two metres or so.
    fn way(a: P, b: P) -> Vec<P> {
        let n = net();
        let r = n.route(n.nearest_junction(a[0], a[1]), n.nearest_junction(b[0], b[1])).expect("no way there");
        let mut pts = vec![];
        for w in r.windows(2) {
            let e = n.edge_between(w[0], w[1]).unwrap();
            let ed = &n.edges[e as usize];
            let fwd = ed.a == w[0];
            let k = (ed.len / 2.0).ceil().max(1.0) as usize;
            for i in 0..=k {
                let t = i as f32 / k as f32;
                pts.push(n.pave(Spot { e, s: if fwd { t } else { 1.0 - t } * ed.len, side: 1.0 }));
            }
        }
        pts
    }

    /// The two ends of a named road (the ends of its edges farthest apart).
    fn ends(name: &str) -> (P, P) {
        let n = net();
        let mut v: Vec<P> = vec![];
        for e in n.named_edges(name) {
            let ed = &n.edges[e as usize];
            for k in [ed.a, ed.b] {
                v.push([n.nodes[k as usize].x, n.nodes[k as usize].z]);
            }
        }
        assert!(!v.is_empty(), "no road called {name}");
        let mut best = (v[0], v[0], 0.0);
        for a in &v {
            for b in &v {
                let d = (a[0] - b[0]).hypot(a[1] - b[1]);
                if d > best.2 {
                    best = (*a, *b, d);
                }
            }
        }
        (best.0, best.1)
    }

    /// Takes him along the points at `speed` (on foot, the follow camera behind him, turning
    /// with him as a player would), a step of 1/30 s at a time; calls `each` after every step.
    fn go(s: &mut Sim, pts: &[P], speed: f32, mut each: impl FnMut(&Sim)) {
        let dt = 1.0 / 30.0;
        let (mut i, mut at) = (0usize, pts[0]);
        let mut h = (pts[1][0] - pts[0][0]).atan2(pts[1][1] - pts[0][1]);
        s.stand(at[0], at[1], h);
        s.cam.yaw = h;
        while i + 1 < pts.len() {
            let mut left = speed * dt;
            while left > 0.0 && i + 1 < pts.len() {
                let (dx, dz) = (pts[i + 1][0] - at[0], pts[i + 1][1] - at[1]);
                let d = dx.hypot(dz);
                if d <= left {
                    at = pts[i + 1];
                    i += 1;
                    left -= d;
                } else {
                    at = [at[0] + dx / d * left, at[1] + dz / d * left];
                    left = 0.0;
                }
            }
            if i + 1 < pts.len() {
                let want = (pts[i + 1][0] - at[0]).atan2(pts[i + 1][1] - at[1]);
                h = lerp_angle(h, want, (2.5 * dt).min(1.0));
            }
            let p = &mut s.player;
            (p.x, p.z, p.y, p.heading) = (at[0], at[1], ground_y(at[0], at[1]), h);
            s.cam.yaw = h;
            s.step(&Input::default(), dt);
            each(s);
        }
    }

    /// Nothing comes, goes or jumps within 80 m of the camera where it can see it, walking or
    /// driving across the tiles' edges: along Seam Row (where the playthrough saw the props
    /// count go up by 63 and the cars down by 14 in a frame), up Garth Road to The Green at
    /// dusk (where it saw the horses go from 10 to 2), and along the High Street, the Coast
    /// Road and Langrigg Road, which cross a tile's edge every 80 m. (Those counts are of the
    /// whole loaded town, out to 400 m and more: a far tile made or dropped. Here the camera's
    /// own surroundings are watched, by `Sim::watch_pops`.)
    #[test]
    fn nothing_pops_in_near_the_camera_across_the_tiles() {
        let (sa, sb) = ends("Seam Row");
        let road = |name: &str| {
            let (a, b) = ends(name);
            way(a, b)
        };
        let routes: Vec<(&str, f32, f32, Vec<P>)> = vec![
            ("walking Seam Row", 8.5, 1.6, way(sa, sb)),
            ("driving Seam Row back", 8.5, 12.0, way(sb, sa)),
            ("the playthrough's walk past Seam Row", 8.5, 1.6, way([-190.0, -377.0], [-80.0, -305.0])),
            ("driving up Garth Road to The Green", 19.5, 12.0, way([-84.0, 240.0], [-66.0, -56.0])),
            ("driving the High Street", 12.0, 13.0, road("High Street")),
            ("driving the Coast Road", 15.0, 15.0, road("Coast Road")),
            ("driving Langrigg Road", 17.0, 15.0, road("Langrigg Road")),
        ];
        let mut bad = vec![];
        for (k, (what, hour, speed, pts)) in routes.into_iter().enumerate() {
            let mut s = Sim::new(40 + k as u32);
            s.hour = hour;
            let (mut crossed, mut cell) = (0, crate::grid::cell_of(pts[0][0], pts[0][1]));
            let (mut pops, mut last) = (0, String::new());
            // of every kind, how many came or went in all, and the nearest the camera any did
            let mut prev: Option<Vec<HashMap<u32, (f32, f32)>>> = None;
            let mut churn = vec![(0usize, f32::MAX); s.pop_things().len()];
            go(&mut s, &pts, speed, |s| {
                let c = crate::grid::cell_of(s.player.x, s.player.z);
                if c != cell {
                    crossed += 1;
                    cell = c;
                }
                if s.pops.n > pops {
                    pops = s.pops.n;
                    last = s.pops.last.clone();
                    eprintln!("  {what}: {last}");
                }
                let now: Vec<HashMap<u32, (f32, f32)>> = s.pop_things().into_iter().map(|v| v.into_iter().map(|t| (t.0, (t.1, t.2))).collect()).collect();
                if let Some(p) = &prev {
                    let cam = s.cam.pos;
                    for k in 0..now.len() {
                        let moved = p[k].iter().filter(|t| !now[k].contains_key(t.0)).chain(now[k].iter().filter(|t| !p[k].contains_key(t.0)));
                        for (_, &(x, z)) in moved {
                            churn[k].0 += 1;
                            churn[k].1 = churn[k].1.min((x - cam.x).hypot(z - cam.z));
                        }
                    }
                }
                prev = Some(now);
            });
            let churn: Vec<String> = churn.iter().enumerate().filter(|c| c.1 .0 > 0).map(|(k, c)| format!("{} {} (nearest {:.0} m)", s.pop_kind(k), c.0, c.1)).collect();
            eprintln!("{what}: {} points, {crossed} tile edges crossed, {pops} pops, people {}; came or went: {}", pts.len(), s.pops.people, churn.join(", "));
            assert!(crossed >= 1, "{what} crossed no tile's edge");
            if pops > 0 {
                bad.push(format!("{what}: {pops}, the last {last}"));
            }
        }
        assert!(bad.is_empty(), "things came or went near the camera in view: {bad:?}");
    }

    /// The watch sees what it is for: a bin put down 30 m in front of the camera, a parked car
    /// there taken away, and a horse moved 10 m in a step; and not the same behind a cut.
    #[test]
    fn the_watch_sees_a_thing_pop_in_front_of_the_camera() {
        let mut s = Sim::new(3);
        let step = |s: &mut Sim| s.step(&Input::default(), 1.0 / 30.0);
        for _ in 0..30 {
            step(&mut s);
        }
        let n0 = s.pops.n;
        let ahead = |s: &Sim, d: f32| {
            let f = s.cam.target - s.cam.pos;
            let l = f.x.hypot(f.z);
            (s.cam.pos.x + f.x / l * d, s.cam.pos.z + f.z / l * d)
        };
        let (x, z) = ahead(&s, 30.0);
        let id = s.id();
        s.props.push(crate::sim::Prop { id, kind: crate::world::PropKind::Bin, x, z, ..Default::default() });
        step(&mut s);
        assert_eq!(s.pops.n, n0 + 1, "a bin put down in front of him was not seen: {}", s.pops.last);
        assert!(s.pops.last.starts_with("prop in"), "{}", s.pops.last);
        s.props.retain(|p| p.id != id);
        step(&mut s);
        assert_eq!(s.pops.n, n0 + 2, "a bin taken away in front of him was not seen");
        // a horse jumped 10 m, there in front of him
        let (x, z) = ahead(&s, 40.0);
        if let Some(h) = crate::animals::mine(&mut s).horses.first_mut() {
            (h.x, h.z, h.away) = (x, z, false);
        }
        step(&mut s);
        let n1 = s.pops.n;
        if let Some(h) = crate::animals::mine(&mut s).horses.first_mut() {
            h.x += 10.0;
            step(&mut s);
            assert_eq!(s.pops.n, n1 + 1, "a horse jumping 10 m in front of him was not seen");
        }
        // behind a cut (the camera turned right round) nothing counts
        let n2 = s.pops.n;
        s.cam.yaw += std::f32::consts::PI;
        let (x, z) = ahead(&s, -30.0);
        let id = s.id();
        s.props.push(crate::sim::Prop { id, kind: crate::world::PropKind::Bin, x, z, ..Default::default() });
        step(&mut s);
        assert_eq!(s.pops.n, n2, "a new picture counted as a pop: {}", s.pops.last);
    }

    /// The horses on The Green stay while he is about: standing, and walking round them 40 to
    /// 80 m off for two minutes at dusk, none of them comes or goes (the cob and the mare are on
    /// their tethers the whole time), and nothing pops near the camera.
    #[test]
    fn the_horses_on_the_green_stay_while_he_is_about() {
        let mut s = Sim::new(9);
        s.hour = 19.5;
        let (hx, hz) = crate::animals::of(&s).horses.iter().find(|h| h.spot.home).map(|h| (h.spot.x, h.spot.z)).expect("no cob on The Green");
        let green = move |s: &Sim| -> Vec<u32> {
            let mut v: Vec<u32> = crate::animals::of(s).horses.iter().filter(|h| !h.away && (h.x - hx).hypot(h.z - hz) < 40.0).map(|h| h.id).collect();
            v.sort();
            v
        };
        // stood 60 m off, looking at them
        s.stand(hx + 60.0, hz, -std::f32::consts::FRAC_PI_2);
        s.cam.yaw = -std::f32::consts::FRAC_PI_2;
        for _ in 0..30 {
            s.step(&Input::default(), 1.0 / 30.0);
        }
        let first = green(&s);
        assert!(first.len() >= 2, "only {} horses on The Green", first.len());
        let p0 = s.pops.n;
        for _ in 0..(30 * 20) {
            s.step(&Input::default(), 1.0 / 30.0);
            assert_eq!(green(&s), first, "a horse on The Green came or went while he stood 60 m off");
        }
        // round them, the radius going out from 40 to 80 m and back, at a walk
        let pts: Vec<P> = (0..=720)
            .map(|i| {
                let a = i as f32 / 720.0 * std::f32::consts::TAU * 2.0;
                let r = 60.0 - 20.0 * (a * 0.5).cos();
                [hx + r * a.cos(), hz + r * a.sin()]
            })
            .collect();
        go(&mut s, &pts, 1.6, |s| assert_eq!(green(s), first, "a horse on The Green came or went with him {:.0} m off", (s.player.x - hx).hypot(s.player.z - hz)));
        assert_eq!(s.pops.n, p0, "something popped near the camera: {}", s.pops.last);
    }
}
