//! The scooter race routes round Skelby: where a race goes, as map data, for the races the
//! Pavement Proficiency opens (`chore_core`'s `races.rs` holds who may ride them, the preview's
//! markers and the harness's bot; the race itself, rivals, start and prizes, is not built yet).
//!
//! A route is written in the town's own terms (`COURSES`): along the pavement of a named road
//! on one side or the other between two points (`Way::Pave`), or straight through points over
//! open ground, a park or the promenade (`Way::Open`). It is laid out on the road graph once
//! (`laid`): each pavement run is the road's centre line between the points nearest them, set
//! off to the middle of its pavement, and one run meets the next where their lines cross (a
//! corner turned on the pavement, or straight over a side road's mouth at the junction: the
//! only places a route crosses a carriageway). Its checkpoints are put down along that line:
//! the start, every corner, and on a long straight every `CP_EVERY` metres; each has a radius
//! and the heading of the line through it.
//!
//! Whether a laid route can be ridden is the tests' (`courses/tests.rs`): over what the map lays
//! (`footing::at`, a wheel's and feet's answers), with the tiles built for their walls, sampled
//! every half metre.
use crate::roads::{self, add, cumlen, dist, left, mul, net, seg_x, sub, unit, Class, Net, P};
use std::sync::OnceLock;

/// Which pavement, as the route travels.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Left,
    Right,
}

/// A stretch of a route.
#[derive(Clone, Copy, Debug)]
pub enum Way {
    /// Along the pavement of the road of this name, on this side as the route goes, from the
    /// point of it nearest the first point to the point nearest the second.
    Pave(&'static str, Side, P, P),
    /// Straight from point to point over open ground, a park, a path or the promenade.
    Open(&'static [P]),
}

/// Point to point, or round and round.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    /// From the start to the finish, once.
    Sprint,
    /// Round a loop this many times, the start the finish.
    Laps(u8),
}

/// How hard a route is to ride well: its corners, its crossings, its people.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub fn key(self) -> &'static str {
        ["easy", "medium", "hard"][self as usize]
    }
}

/// What kind of race it is, for how long it should take (`band`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// A short dash: 45 to 90 seconds at the scooter's top speed.
    Sprint,
    /// A longer run or a few laps: one to four minutes.
    Run,
    /// The long one across the town: three to five minutes.
    Tour,
}

impl Kind {
    /// The seconds a race of this kind should take at the scooter's top speed.
    pub fn band(self) -> (f32, f32) {
        match self {
            Kind::Sprint => (45.0, 90.0),
            Kind::Run => (60.0, 240.0),
            Kind::Tour => (180.0, 300.0),
        }
    }
}

/// A route as it is written.
pub struct Course {
    /// What the harness calls it (`race route show <key>`).
    pub key: &'static str,
    /// Its name, as the town would put it on a poster.
    pub name: &'static str,
    /// The places it passes, in order.
    pub passes: &'static [&'static str],
    pub shape: Shape,
    pub kind: Kind,
    pub difficulty: Difficulty,
    pub ways: &'static [Way],
}

/// A checkpoint: a gate across the line.
#[derive(Clone, Copy, Debug)]
pub struct Checkpoint {
    pub at: P,
    /// Within this many metres of `at` it is passed.
    pub r: f32,
    /// The way the line runs through it (0 faces +z, as everywhere in the game).
    pub heading: f32,
    /// How far along the line it is, metres.
    pub s: f32,
}

/// A route laid out on the map.
pub struct Laid {
    /// The line ridden, a point every metre or so; a loop's last point is its first.
    pub line: Vec<P>,
    pub cum: Vec<f32>,
    /// The length of the line (of one lap).
    pub len: f32,
    /// In order along the line; a loop's first is its start and finish, a sprint's last its finish.
    pub cps: Vec<Checkpoint>,
    /// The corners sharper than `SHARP` along it (for the expected time).
    pub sharp: u32,
}

impl Laid {
    /// The point `s` metres along the line, and the way it runs there.
    pub fn at(&self, s: f32) -> (P, P) {
        roads::along(&self.line, &self.cum, s)
    }

    /// How far along the line the point of it nearest `p` is, searched from `from` metres along
    /// up to `ahead` metres on (a rider's progress), and how far `p` is from it.
    pub fn progress(&self, p: P, from: f32, ahead: f32) -> (f32, f32) {
        let mut best = (from, f32::MAX);
        for k in 0..self.line.len() - 1 {
            if self.cum[k + 1] < from - 2.0 || self.cum[k] > from + ahead {
                continue;
            }
            let (d, t) = roads::seg_dist(p, self.line[k], self.line[k + 1]);
            if d < best.1 {
                best = (self.cum[k] + (self.cum[k + 1] - self.cum[k]) * t, d);
            }
        }
        best
    }
}

/// How far apart the checkpoints along a long straight are at most, metres.
pub const CP_EVERY: f32 = 180.0;
/// A checkpoint's radius: the width of a pavement and a bit, metres.
pub const CP_R: f32 = 4.0;
/// A corner sharper than this (radians the line turns within `SHARP_OVER` metres) is one a
/// rider must slow for.
pub const SHARP: f32 = 1.0;
const SHARP_OVER: f32 = 8.0;
/// What a rider keeps of his top speed on average along a route: the pace off the line, past
/// people and over the kerbs at the junctions.
pub const PACE: f32 = 0.85;
/// The seconds each sharp corner costs him.
pub const CORNER_COST: f32 = 1.2;

/// How long a route takes at `top` m/s (the scooter's top speed: `chore_core`'s
/// `sim::scooter::MAX`, read there, not here): every lap at `PACE` of it, and a little for each
/// sharp corner.
pub fn expected_secs(c: &Course, l: &Laid, top: f32) -> f32 {
    let laps = match c.shape {
        Shape::Sprint => 1.0,
        Shape::Laps(n) => n as f32,
    };
    laps * (l.len / (top * PACE) + l.sharp as f32 * CORNER_COST)
}

/// The routes whose expected time at `top` m/s is out of their kind's band (`Kind::band`),
/// told (`chore_core`'s races test asks it at the scooter's top speed).
pub fn out_of_band(top: f32) -> Vec<String> {
    let mut bad = vec![];
    for (k, c) in all().iter().enumerate() {
        let t = expected_secs(c, laid(k), top);
        let (lo, hi) = c.kind.band();
        if t < lo || t > hi {
            bad.push(format!("{}: {:.0} s at {top} m/s, not {lo}..{hi} ({:.0} m a lap, {} sharp corners)", c.key, t, laid(k).len, laid(k).sharp));
        }
    }
    bad
}

/// Every route, in the order the harness lists them.
pub fn all() -> &'static [Course] {
    COURSES
}

/// The route of this key.
pub fn find(key: &str) -> Option<usize> {
    COURSES.iter().position(|c| c.key == key)
}

/// Route `k` laid out on the map (once, then kept).
pub fn laid(k: usize) -> &'static Laid {
    static L: OnceLock<Vec<Laid>> = OnceLock::new();
    &L.get_or_init(|| COURSES.iter().map(|c| lay(net(), c)).collect())[k]
}

// ---------------------------------------------------------------------------------------------
// The routes
// ---------------------------------------------------------------------------------------------

use Side::{Left as L, Right as R};

/// The routes round Skelby. A point is `[x, z]` (x east, z south, metres: `map/MAP.md`).
pub const COURSES: &[Course] = &[
    // the town centre: down the High Street's north pavement from Kiln Garth, past the Market
    // Place, the Post Office and the Town Hall, to the lights at Bank Top
    Course {
        key: "highstreet",
        name: "The High Street Dash",
        passes: &["Kiln Garth", "High Street", "Skelby Market Place", "Skelby Post Office", "Skelby Town Hall", "Bank Top"],
        shape: Shape::Sprint,
        kind: Kind::Sprint,
        difficulty: Difficulty::Medium,
        ways: &[Way::Pave("High Street", L, [-832.0, -556.0], [-330.0, -553.0])],
    },
    // the seafront: north along the promenade from the bottom of the Front to the pier gates
    Course {
        key: "prom",
        name: "Prom to the Pier",
        passes: &["The Front", "the promenade", "The Vertical Pier", "Coronation Amusements", "Skelby Pier"],
        shape: Shape::Sprint,
        kind: Kind::Sprint,
        difficulty: Difficulty::Easy,
        // (the landward side of the promenade, inside the seats and shelters along its middle
        // and clear of the Vertical Pier's skirts; across through the gap in the row of benches
        // off Capstan Street, a little slalom)
        ways: &[Way::Open(&[[172.75, 125.0], [172.75, 45.0], [181.75, 30.0], [181.75, 12.0], [172.75, -3.0], [172.75, -498.0], [193.0, -519.0]])],
    },
    // round the estate: Garth Road, Ings Road, Whinney Avenue and Whinney Lane, once
    Course {
        key: "estate",
        name: "The Whinney Garth Run",
        passes: &["Whinney Lane", "Garth Road", "Whinney Garth Shops", "Ings Road", "Whinney Avenue", "Garth Park"],
        shape: Shape::Laps(1),
        kind: Kind::Run,
        difficulty: Difficulty::Medium,
        ways: &[
            Way::Pave("Garth Road", L, [-86.0, -278.0], [-92.0, 190.0]),
            Way::Pave("Ings Road", L, [-92.0, 190.0], [-370.0, 235.0]),
            Way::Pave("Whinney Avenue", L, [-370.0, 235.0], [-400.0, -248.0]),
            Way::Pave("Whinney Lane", L, [-400.0, -248.0], [-86.0, -270.0]),
        ],
    },
    // round The Green, by the wagon: three laps of the pavement on the green's side
    Course {
        key: "green",
        name: "Three Times Round The Green",
        passes: &["The Green", "Garth Road", "the wagon"],
        shape: Shape::Laps(3),
        kind: Kind::Run,
        difficulty: Difficulty::Easy,
        ways: &[
            Way::Pave("The Green", R, [-80.0, -92.0], [-80.0, 0.0]),
            Way::Pave("Garth Road", R, [-80.0, 0.0], [-80.0, -92.0]),
        ],
    },
    // round the church: east along the High Street, up Church Street past St Hilda's and the
    // backs of Kiln Garth, down past the market and the phone box, twice
    Course {
        key: "church",
        name: "Twice Round St Hilda's",
        passes: &["High Street", "Skelby Post Office", "Church Street", "St Hilda's Church", "Gas Lane", "Alma Terrace", "Skelby Market Place", "The Phone Box, Kiln Garth"],
        shape: Shape::Laps(2),
        kind: Kind::Run,
        difficulty: Difficulty::Hard,
        ways: &[
            Way::Pave("High Street", L, [-652.0, -557.0], [-400.0, -560.0]),
            Way::Pave("Church Street", L, [-400.0, -560.0], [-652.0, -557.0]),
        ],
    },
    // across the town: from the chippy up Garth Road, along Staithe Bank and the High Street on
    // the south pavement, down Carr Lane past the Drovers Arms and the Rec to the Fair Field
    Course {
        key: "grandtour",
        name: "The Grand Tour",
        passes: &["Staithe Fisheries", "Garth Road", "Staithe Bank", "The Ship Launch", "Savemore Supermarket", "Skelby Bus Station", "Carr Lane", "The Drovers Arms", "Carr Lane Rec", "Howe Hill Cemetery", "Fair Field"],
        shape: Shape::Sprint,
        kind: Kind::Tour,
        difficulty: Difficulty::Hard,
        ways: &[
            Way::Pave("Garth Road", R, [-104.0, -480.0], [-120.0, -559.0]),
            Way::Pave("Staithe Bank", L, [-120.0, -559.0], [-320.0, -552.0]),
            Way::Pave("High Street", L, [-320.0, -552.0], [-640.0, -556.0]),
            Way::Pave("Carr Lane", L, [-640.0, -556.0], [-395.0, 466.0]),
            Way::Open(&[[-382.0, 462.0], [-351.0, 452.0]]),
        ],
    },
];

// ---------------------------------------------------------------------------------------------
// Laying a route out
// ---------------------------------------------------------------------------------------------

/// How far from a road's centre line a route rides its pavement: the middle of it, between the
/// lamps at the kerb and the bus shelters and signs at the back (on a main road's wide one a
/// little nearer the kerb, clear of the shelters); on an estate's narrow pavement behind its
/// verge, nearer the back, clear of the lamps at its edge (a road with none: its centre line,
/// as a path's).
fn pavement_off(c: Class) -> f32 {
    let across = match c {
        Class::Estate => 0.68,
        Class::Main => 0.42,
        _ => 0.5,
    };
    if c.pavement() > 0.0 { c.half() + c.verge() + c.pavement() * across } else { 0.0 }
}

/// The centre line of the road `name` from the point of it nearest `a` to the point nearest
/// `b`, over its own edges only: points about two metres apart, each with the class there.
fn centre(n: &Net, name: &str, a: P, b: P) -> Vec<(P, P, Class)> {
    let named = |e: u32| n.name(e) == name;
    let ha = n.nearest_where(a[0], a[1], 60.0, |e, _| named(e)).unwrap_or_else(|| panic!("no road \"{name}\" within 60 m of {a:?}"));
    let hb = n.nearest_where(b[0], b[1], 60.0, |e, _| named(e)).unwrap_or_else(|| panic!("no road \"{name}\" within 60 m of {b:?}"));
    // (edge, from s, to s) pieces in order
    let mut pieces: Vec<(u32, f32, f32)> = vec![];
    if ha.edge == hb.edge {
        pieces.push((ha.edge, ha.s, hb.s));
    } else {
        // the shortest way over the road's own edges from either end of the first to either
        // end of the last
        let nn = n.nodes.len();
        let mut d = vec![f32::MAX; nn];
        let mut prev: Vec<Option<(u32, u32)>> = vec![None; nn];
        let ea = &n.edges[ha.edge as usize];
        d[ea.a as usize] = ha.s;
        d[ea.b as usize] = ea.len - ha.s;
        let mut open: Vec<u32> = vec![ea.a, ea.b];
        while let Some(i) = open.iter().enumerate().min_by(|x, y| d[*x.1 as usize].total_cmp(&d[*y.1 as usize])).map(|x| x.0) {
            let u = open.swap_remove(i);
            for &(e, _) in &n.nodes[u as usize].out {
                if !named(e) || e == ha.edge {
                    continue;
                }
                let ed = &n.edges[e as usize];
                let v = ed.other(u);
                let nd = d[u as usize] + ed.len;
                if nd < d[v as usize] {
                    d[v as usize] = nd;
                    prev[v as usize] = Some((u, e));
                    if !open.contains(&v) {
                        open.push(v);
                    }
                }
            }
        }
        let eb = &n.edges[hb.edge as usize];
        let (end, into) = if d[eb.a as usize] + hb.s <= d[eb.b as usize] + eb.len - hb.s { (eb.a, 0.0) } else { (eb.b, eb.len) };
        assert!(d[end as usize] < f32::MAX, "\"{name}\" does not run from {a:?} to {b:?}");
        let mut back: Vec<(u32, f32, f32)> = vec![(hb.edge, into, hb.s)];
        let mut u = end;
        while let Some((p, e)) = prev[u as usize] {
            let ed = &n.edges[e as usize];
            back.push(if ed.a == p { (e, 0.0, ed.len) } else { (e, ed.len, 0.0) });
            u = p;
        }
        back.push((ha.edge, ha.s, if u == ea.a { 0.0 } else { ea.len }));
        back.reverse();
        pieces = back;
    }
    let mut out: Vec<(P, P, Class)> = vec![];
    for (e, s0, s1) in pieces {
        let ed = &n.edges[e as usize];
        let steps = ((s1 - s0).abs() / 2.0).ceil().max(1.0) as usize;
        for k in 0..=steps {
            let s = s0 + (s1 - s0) * k as f32 / steps as f32;
            let (p, d) = ed.at(s);
            let d = if s1 >= s0 { d } else { mul(d, -1.0) };
            if out.last().is_some_and(|q| dist(q.0, p) < 0.5) {
                continue;
            }
            out.push((p, d, ed.class));
        }
    }
    out
}

/// A way's line, as written (not yet met to the next).
fn way_line(n: &Net, w: &Way) -> Vec<P> {
    match *w {
        Way::Open(pts) => roads::resample(pts, 2.0),
        Way::Pave(name, side, a, b) => {
            let k = if side == Side::Left { 1.0 } else { -1.0 };
            centre(n, name, a, b).into_iter().map(|(p, d, c)| add(p, mul(left(d), k * pavement_off(c)))).collect()
        }
    }
}

/// How far a line is carried on past its end, and back before its start, to find where it
/// meets the next (a turn across a road ends past the corner).
const REACH: f32 = 24.0;
/// How far back from its end (and on from the next's start) a meeting is looked for.
const MEET_WITHIN: f32 = 60.0;

/// `p` carried on straight by `REACH` past its end (`at_end`) or back before its start.
fn carried(p: &[P], at_end: bool) -> Vec<P> {
    let (q, r) = if at_end { (p[p.len() - 2], p[p.len() - 1]) } else { (p[1], p[0]) };
    let d = unit(sub(r, q));
    let mut v = p.to_vec();
    if at_end {
        v.push(add(r, mul(d, REACH)));
    } else {
        v.insert(0, add(r, mul(d, REACH)));
    }
    v
}

/// Where `a` (carried on past its end) meets `b` (carried back before its start), near `a`'s
/// end and `b`'s start: the latest such point along `a`. The segment of each it is on (of the
/// carried lines) and the point.
fn meeting(ae: &[P], bs: &[P]) -> Option<(usize, usize, P)> {
    let ac = cumlen(ae);
    let bc = cumlen(bs);
    let al = *ac.last().unwrap();
    let mut best: Option<(usize, usize, P, f32)> = None;
    for i in 0..ae.len() - 1 {
        if ac[i + 1] < al - MEET_WITHIN - REACH {
            continue;
        }
        for j in 0..bs.len() - 1 {
            if bc[j] > MEET_WITHIN + REACH {
                break;
            }
            if let Some((t, _)) = seg_x(ae[i], ae[i + 1], bs[j], bs[j + 1]) {
                let p = roads::lerp(ae[i], ae[i + 1], t);
                let score = ac[i] + t * (ac[i + 1] - ac[i]) - bc[j];
                if best.is_none_or(|b| score > b.3) {
                    best = Some((i, j, p, score));
                }
            }
        }
    }
    best.map(|b| (b.0, b.1, b.2))
}

/// Lays a route out on the map: its line, its checkpoints.
pub fn lay(n: &Net, c: &Course) -> Laid {
    let lines: Vec<Vec<P>> = c.ways.iter().map(|w| way_line(n, w)).collect();
    // each line met to the next where they cross (straight across where they do not)
    let mut line: Vec<P> = lines[0].clone();
    for b in &lines[1..] {
        let (ae, bs) = (carried(&line, true), carried(b, false));
        match meeting(&ae, &bs) {
            Some((i, j, p)) => {
                line = ae[..=i].to_vec();
                line.push(p);
                line.extend_from_slice(&bs[j + 1..]);
            }
            None => line.extend_from_slice(b),
        }
    }
    let looped = matches!(c.shape, Shape::Laps(_));
    if looped {
        // the last way met to the first: the loop starts and ends where they meet
        let (ae, bs) = (carried(&line, true), carried(&line, false));
        let (i, j, p) = meeting(&ae, &bs).expect("a loop's last way meets its first");
        // (`bs` has one point more at its start, `ae` one at its end)
        let mut l = vec![p];
        l.extend_from_slice(&line[j.min(line.len() - 1)..=i.min(line.len() - 1)]);
        l.push(p);
        line = l;
    }
    let line = resample_keep(&line, 1.0);
    let cum = cumlen(&line);
    let len = *cum.last().unwrap();
    // the corners: where it turns by more than SHARP within SHARP_OVER metres
    let turn_at = |s: f32| -> f32 {
        let (_, d0) = roads::along(&line, &cum, (s - SHARP_OVER * 0.5).max(0.0));
        let (_, d1) = roads::along(&line, &cum, (s + SHARP_OVER * 0.5).min(len));
        roads::angle_between(d0, d1)
    };
    let mut corners: Vec<(f32, f32)> = vec![];
    let mut s = 0.0;
    while s <= len {
        let a = turn_at(s);
        if a > SHARP {
            match corners.last_mut() {
                Some(c) if s - c.0 < SHARP_OVER * 2.0 => {
                    if a > c.1 {
                        *c = (s, a);
                    }
                }
                _ => corners.push((s, a)),
            }
        }
        s += 1.0;
    }
    let sharp = corners.len() as u32;
    // the start, the corners, and on a long straight every CP_EVERY or less; the finish
    let mut at: Vec<f32> = vec![0.0];
    let upto = |at: &mut Vec<f32>, to: f32| {
        let from = *at.last().unwrap();
        let k = ((to - from) / CP_EVERY).ceil().max(1.0) as usize;
        for i in 1..=k {
            at.push(from + (to - from) * i as f32 / k as f32);
        }
    };
    for (s, _) in corners {
        if s - at.last().unwrap() > 25.0 && len - s > 25.0 {
            upto(&mut at, s);
        }
    }
    upto(&mut at, len);
    if looped {
        // (the loop's end is its start)
        at.pop();
    }
    // (a checkpoint is never in the road: one at a corner that crosses one goes on past it)
    let in_road = |s: f32| {
        let (p, _) = roads::along(&line, &cum, s);
        matches!(crate::footing::at(p[0], p[1], crate::footing::Asker::Feet, crate::footing::Hint::NONE).kind, crate::footing::Kind::Carriageway | crate::footing::Kind::Median)
    };
    let cps = at
        .into_iter()
        .map(|mut s| {
            let mut k = 0;
            while in_road(s) && k < 30 && s + 1.0 < len {
                s += 1.0;
                k += 1;
            }
            let (p, d) = roads::along(&line, &cum, s);
            Checkpoint { at: p, r: CP_R, heading: d[0].atan2(d[1]), s }
        })
        .collect();
    Laid { line, cum, len, cps, sharp }
}

/// A polyline as points no more than `step` apart, every point it had kept.
fn resample_keep(pts: &[P], step: f32) -> Vec<P> {
    let mut out = vec![pts[0]];
    for w in pts.windows(2) {
        let l = dist(w[0], w[1]);
        if l < 1e-3 {
            continue;
        }
        let k = (l / step).ceil().max(1.0) as usize;
        for i in 1..=k {
            out.push(roads::lerp(w[0], w[1], i as f32 / k as f32));
        }
    }
    out
}

#[cfg(test)]
mod tests;
