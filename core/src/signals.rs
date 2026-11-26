//! What the traffic signals and the level crossings show, and when: no drawing (the heads and
//! crossings are built by `town/furniture.rs` and `town/lxing.rs`, their lit lamps and moving
//! booms posed by `render/signals.rs`) and no driving (the cars read it in `sim/graph.rs`).
//!
//! A signalled junction runs the UK cycle, red, red and amber, green, amber, red, on two
//! groups of arms: the pair that most nearly run straight through it, and the rest (a T's stem;
//! a crossroads' other road). When one group is on green or amber the other is on red, with two
//! seconds of red all round between them while the coming group shows red and amber. Where each
//! junction is in its cycle at any moment goes by where the junction is (`Net::nkey`), so
//! neighbouring junctions are not in step, and on the simulation's clock (`Sim::time`), which
//! the renderer and the traffic both read.
//!
//! A level crossing is wherever a road that crosses the railway on the level (anything less than
//! an A-road: the dual and the A-roads go over on a bridge, `roads/ground.rs`) meets a `rail`
//! line: automatic half barriers, a light unit each side of the road on each approach with two
//! red lamps that flash in turn and an amber one, a barrier across the left-hand lane of each
//! approach, the stop lines, and the triangle with the gate on it on each approach. There are no
//! trains yet: a crossing stays open until something closes it (`Closings::close`, the harness
//! command `crossing`), and then goes through the sequence a train would set off: amber, the reds
//! flashing, the barriers down, held, up again, lights out (`phase`). The traffic stops for it.
use crate::math::hash;
use crate::roads::{self, add, cross, dist, dot, left, mul, Class, Net, NodeKind, P};
use std::collections::HashMap;
use std::sync::OnceLock;

/// How long a group of arms has green, amber, and then (with the other group's red and amber
/// over it) red all round, seconds; the whole cycle is twice their sum.
pub(crate) const GREEN: f32 = 17.0;
pub(crate) const AMBER: f32 = 3.0;
pub(crate) const RED_AMBER: f32 = 2.0;
const HALF: f32 = GREEN + AMBER + RED_AMBER;
pub(crate) const CYCLE: f32 = 2.0 * HALF;

/// What a signal head shows.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Aspect {
    Red,
    RedAmber,
    Green,
    Amber,
}

impl Aspect {
    /// Which of its three lamps are lit: red (top), amber, green (bottom).
    pub fn lit(self) -> [bool; 3] {
        match self {
            Aspect::Red => [true, false, false],
            Aspect::RedAmber => [true, true, false],
            Aspect::Green => [false, false, true],
            Aspect::Amber => [false, true, false],
        }
    }
    pub fn key(self) -> &'static str {
        match self {
            Aspect::Red => "red",
            Aspect::RedAmber => "red_amber",
            Aspect::Green => "green",
            Aspect::Amber => "amber",
        }
    }
}

/// Where a group is in its cycle `u` seconds after it last went to green.
fn aspect_after(u: f32) -> Aspect {
    let u = u.rem_euclid(CYCLE);
    if u < GREEN {
        Aspect::Green
    } else if u < GREEN + AMBER {
        Aspect::Amber
    } else if u < CYCLE - RED_AMBER {
        Aspect::Red
    } else {
        Aspect::RedAmber
    }
}

/// How far into its cycle a junction is at time 0: by where it is.
fn offset(n: &Net, node: u32) -> f32 {
    (hash(n.nkey(node), 0, 731) % 1000) as f32 / 1000.0 * CYCLE
}

/// The aspect group `group` (0, 1) of junction `node` shows at time `t`.
pub(crate) fn aspect(n: &Net, node: u32, group: u8, t: f32) -> Aspect {
    aspect_after(t + offset(n, node) - group as f32 * HALF)
}

/// One signal head: on its pole at the left of an arm of a signalled junction, facing the traffic
/// that comes in along that arm.
pub(crate) struct Head {
    pub(crate) node: u32,
    /// The arm's edge, and whether the junction is its `b` end.
    pub(crate) edge: u32,
    pub(crate) at_b: bool,
    /// Where the pole stands, and the way the head looks (the way the arm leaves the junction).
    pub(crate) q: P,
    pub(crate) d: P,
    pub(crate) group: u8,
}

/// Where the pole of the head of an arm stands: its end `p`, the way it leaves `d`, its class.
pub(crate) fn pole(p: P, d: P, c: Class) -> P {
    add(p, mul(left(d), -(c.half() + 0.6)))
}

/// The groups of a junction's arms (as `Node::out` lists them): the two that most nearly run
/// straight on into each other are 0, the rest 1.
fn groups(dirs: &[P]) -> Vec<u8> {
    let mut best = (0, 1, f32::MAX);
    for i in 0..dirs.len() {
        for j in i + 1..dirs.len() {
            let d = dot(dirs[i], dirs[j]);
            if d < best.2 {
                best = (i, j, d);
            }
        }
    }
    (0..dirs.len()).map(|k| if k == best.0 || k == best.1 { 0 } else { 1 }).collect()
}

struct Heads {
    all: Vec<Head>,
    /// (junction, arm edge) -> the head
    by_arm: HashMap<(u32, u32), usize>,
}

fn heads_index() -> &'static Heads {
    static H: OnceLock<Heads> = OnceLock::new();
    H.get_or_init(|| {
        let n = roads::net();
        let mut all = vec![];
        for (ni, nd) in n.nodes.iter().enumerate() {
            if nd.kind != NodeKind::Signals {
                continue;
            }
            let arms: Vec<(u32, bool, P, P, Class)> = nd
                .out
                .iter()
                .map(|&(e, at_b)| {
                    let ed = &n.edges[e as usize];
                    let (p, d) = ed.at(if at_b { ed.len - ed.tb } else { ed.ta });
                    (e, at_b, p, if at_b { mul(d, -1.0) } else { d }, ed.class)
                })
                .collect();
            let gs = groups(&arms.iter().map(|a| a.3).collect::<Vec<_>>());
            for (k, &(e, at_b, p, d, c)) in arms.iter().enumerate() {
                all.push(Head { node: ni as u32, edge: e, at_b, q: pole(p, d, c), d, group: gs[k] });
            }
        }
        let by_arm = all.iter().enumerate().map(|(i, h)| ((h.node, h.edge), i)).collect();
        Heads { all, by_arm }
    })
}

/// Every signal head in the town.
pub(crate) fn heads() -> &'static [Head] {
    &heads_index().all
}

/// What the head on the arm `edge` of junction `node` shows at time `t` (none if the junction has
/// no signals).
pub(crate) fn arm_aspect(node: u32, edge: u32, t: f32) -> Option<Aspect> {
    let h = heads_index();
    let k = *h.by_arm.get(&(node, edge))?;
    let hd = &h.all[k];
    Some(aspect(roads::net(), hd.node, hd.group, t))
}

// ---------------------------------------------------------------------------------------------
// The level crossings

/// Half the width of the crossing's panels, square to the rails (the rails are 0.72 either side
/// of the middle).
pub(crate) const PANEL: f32 = 1.7;
/// How far, square to the rails, a barrier and its lights stand from the middle of the track.
const BARRIER_CLEAR: f32 = 3.6;
/// The light unit's height of its red lamps, and how far apart they are; the amber's height.
pub(crate) const LX_RED_Y: f32 = 2.75;
pub(crate) const LX_RED_X: f32 = 0.34;
pub(crate) const LX_AMBER_Y: f32 = 2.47;
/// How far out from the light unit's post its lamps are.
pub(crate) const LX_LAMP_OUT: f32 = 0.16;
/// The height the barrier's boom turns about.
pub(crate) const BOOM_Y: f32 = 1.05;

/// A level crossing: where a road crosses a `rail` line on the level.
pub(crate) struct Crossing {
    pub(crate) e: u32,
    /// Metres along the edge to where its centre line crosses the rails' middle.
    pub(crate) s: f32,
    pub(crate) at: P,
    /// The way the road runs there (from its `a` end to `b`), the way the rails run.
    pub(crate) d: P,
    pub(crate) r: P,
    pub(crate) class: Class,
    /// Its key, from where it is (`Net::nkey`'s kind).
    pub(crate) key: i32,
}

/// One approach to a crossing: the traffic coming from one side.
pub(crate) struct Approach {
    /// +1: from beyond `s` (travelling against the edge), -1: from before it.
    pub(crate) side: f32,
    /// Metres along the edge of the barrier's line and the stop line.
    pub(crate) barrier_s: f32,
    pub(crate) stop_s: f32,
    /// The way the traffic travels there.
    pub(crate) travel: P,
    /// Where the barrier's boom turns, and the way it reaches across the lane (to the middle).
    pub(crate) hinge: P,
    pub(crate) boom_dir: P,
    pub(crate) boom_len: f32,
    /// The light units' posts (on the left, beside the barrier, and on the right), which look at
    /// the traffic coming (along `-travel`).
    pub(crate) posts: [P; 2],
}

impl Crossing {
    /// The sine of the angle the road crosses the rails at.
    pub(crate) fn sin(&self) -> f32 {
        cross(self.d, self.r).abs().max(0.35)
    }

    /// How far along the road, either side of the crossing, the barriers stand: clear of the
    /// rails across the whole width of the road, however skew it crosses.
    pub(crate) fn barrier_back(&self) -> f32 {
        let sin = self.sin();
        let cos = dot(self.d, self.r).abs();
        BARRIER_CLEAR / sin + (self.class.half() + 0.8) * cos / sin
    }

    /// The two approaches (from before `s`, then from beyond it).
    pub(crate) fn approaches(&self) -> [Approach; 2] {
        let n = roads::net();
        let ed = &n.edges[self.e as usize];
        let c = self.class;
        let back = self.barrier_back();
        [-1.0f32, 1.0].map(|side| {
            let barrier_s = self.s + side * back;
            let (p, d) = ed.at(barrier_s);
            let travel = mul(d, -side);
            let l = left(travel);
            let out = c.half() + 0.75;
            let hinge = add(p, mul(l, out));
            Approach {
                side,
                barrier_s,
                stop_s: self.s + side * (back + 1.6),
                travel,
                hinge,
                boom_dir: mul(l, -1.0),
                boom_len: out - 0.35,
                posts: [add(add(p, mul(l, out + 0.2)), mul(travel, -0.7)), add(p, mul(l, -out))],
            }
        })
    }

    /// The road's half width the crossing's panels reach to either side of its centre line (the
    /// carriageway and its verges or pavements).
    pub(crate) fn reach(&self) -> f32 {
        self.class.corridor()
    }
}

fn find_crossings(n: &Net) -> Vec<Crossing> {
    let mut out = vec![];
    for rl in &n.layout.rail {
        for (e, ed) in n.edges.iter().enumerate() {
            if !ed.class.traffic() || matches!(ed.class, Class::Dual | Class::A) {
                continue;
            }
            for (s, at, r) in roads::ground::crossing(ed, &rl.pts) {
                // (a crossing in a junction is none: the rails would run through its middle)
                if s < ed.ta || s > ed.len - ed.tb {
                    continue;
                }
                let (_, d) = ed.at(s);
                let key = hash((at[0] * 10.0).round() as i32, (at[1] * 10.0).round() as i32, 0x1c40_55e5) as i32;
                out.push(Crossing { e: e as u32, s, at, d, r, class: ed.class, key });
            }
        }
    }
    out
}

/// Every level crossing in the town.
pub(crate) fn crossings() -> &'static [Crossing] {
    static C: OnceLock<Vec<Crossing>> = OnceLock::new();
    C.get_or_init(|| find_crossings(roads::net()))
}

/// The level crossing on edge `e` nearest `s` metres along it, if one is within `within`.
pub(crate) fn crossing_on(e: u32, s: f32, within: f32) -> Option<(usize, &'static Crossing)> {
    crossings().iter().enumerate().filter(|(_, c)| c.e == e && (c.s - s).abs() < within).min_by(|a, b| (a.1.s - s).abs().total_cmp(&(b.1.s - s).abs()))
}

/// How far a point is from the middle of the nearest railway line (`rail` in network.txt), up to
/// `max` (beyond that, `max`).
pub(crate) fn rail_dist(n: &Net, p: P, max: f32) -> f32 {
    let mut best = max;
    for rl in &n.layout.rail {
        for w in rl.pts.windows(2) {
            // (a quick reject on the segment's box first)
            if p[0] < w[0][0].min(w[1][0]) - best || p[0] > w[0][0].max(w[1][0]) + best || p[1] < w[0][1].min(w[1][1]) - best || p[1] > w[0][1].max(w[1][1]) + best {
                continue;
            }
            best = best.min(roads::seg_dist(p, w[0], w[1]).0);
        }
    }
    best
}

/// Half the width of the railway kept clear of anything put up beside the roads: the ballast's
/// foot (2.5 m) and a cess beyond it.
pub(crate) const RAIL_KEEP: f32 = 4.0;

/// Is a point (a lamp's, a sign's, a pole's foot) clear of the railway: outside the line's own
/// corridor (`RAIL_KEEP`), and not under a bridge that carries a road over it or another road
/// (in the way kept clear under the deck, `ground::Deck::clear`, between its abutments)?
pub(crate) fn off_railway(n: &Net, p: P) -> bool {
    if rail_dist(n, p, RAIL_KEEP + 1.0) < RAIL_KEEP {
        return false;
    }
    !roads::ground::ground().decks.iter().any(|d| {
        if d.viaduct || dist(d.at, p) > d.half + 30.0 {
            return false;
        }
        let ed = &n.edges[d.e as usize];
        // in the way kept clear under it, and under the deck (or its parapets)
        dot(roads::sub(p, d.at), left(d.under_dir)).abs() < d.clear && n.nearest_where(p[0], p[1], ed.class.corridor() + 1.5, |k, _| k == d.e).is_some()
    })
}

// ---------------------------------------------------------------------------------------------
// Closing a crossing

/// Seconds from the start of a closing: amber, then the reds; the booms come down, stay down
/// for the closing's `hold`, and go up again; the lights go out when they are up.
const LX_AMBER: f32 = 3.0;
const LX_LOWER_AT: f32 = 7.0;
const LX_MOVE: f32 = 6.0;
/// The time a red lamp of the pair stays lit before the other takes over.
const WIGWAG: f32 = 0.42;

/// What a crossing shows at a moment.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Phase {
    /// The steady amber.
    pub amber: bool,
    /// The red lamps: which of the pair is lit (left, right), when they are flashing.
    pub reds: Option<(bool, bool)>,
    /// How far down the booms are, 0 (up) .. 1 (across the road).
    pub boom: f32,
    /// The traffic must stop at the line (when it can).
    pub closed: bool,
}

impl Phase {
    pub fn key(&self) -> &'static str {
        if !self.closed {
            "open"
        } else if self.amber {
            "amber"
        } else if self.boom <= 0.0 {
            "lights"
        } else if self.boom >= 1.0 {
            "down"
        } else {
            "moving"
        }
    }
}

/// Where a crossing is in a closing `u` seconds after it began, the booms held down `hold`.
pub(crate) fn phase(u: f32, hold: f32) -> Phase {
    let end = LX_LOWER_AT + LX_MOVE + hold + LX_MOVE;
    if !(0.0..end).contains(&u) {
        return Phase::default();
    }
    let amber = u < LX_AMBER;
    let reds = (!amber).then(|| {
        let left = ((u - LX_AMBER) / WIGWAG) as i32 % 2 == 0;
        (left, !left)
    });
    let down_at = LX_LOWER_AT + LX_MOVE;
    let boom = if u < LX_LOWER_AT {
        0.0
    } else if u < down_at {
        crate::math::smooth01((u - LX_LOWER_AT) / LX_MOVE)
    } else if u < down_at + hold {
        1.0
    } else {
        1.0 - crate::math::smooth01((u - down_at - hold) / LX_MOVE)
    };
    Phase { amber, reds, boom, closed: true }
}

/// The crossings closed (by key): when each closing began and how long its booms are held down.
#[derive(Default)]
pub struct Closings {
    runs: Vec<(i32, f32, f32)>,
}

impl Closings {
    /// Starts a closing of crossing `k` at time `t`, its booms down for `hold` seconds.
    pub(crate) fn close(&mut self, k: usize, t: f32, hold: f32) {
        let key = crossings()[k].key;
        self.runs.retain(|r| r.0 != key);
        self.runs.push((key, t, hold.max(0.0)));
    }

    /// Opens crossing `k` at once.
    pub(crate) fn open(&mut self, k: usize) {
        let key = crossings()[k].key;
        self.runs.retain(|r| r.0 != key);
    }

    /// What crossing `k` shows at time `t`.
    pub(crate) fn phase(&self, k: usize, t: f32) -> Phase {
        let key = crossings()[k].key;
        self.runs.iter().rev().find(|r| r.0 == key).map_or(Phase::default(), |r| phase(t - r.1, r.2))
    }

    /// Forgets the closings that are over.
    pub(crate) fn tidy(&mut self, t: f32) {
        self.runs.retain(|r| phase(t - r.1, r.2).closed || t < r.1);
    }
}

/// The nearest crossing to a point within `max` metres: its number and how far.
pub(crate) fn nearest_crossing(p: P, max: f32) -> Option<(usize, f32)> {
    crossings().iter().enumerate().map(|(k, c)| (k, dist(c.at, p))).filter(|c| c.1 < max).min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The nearest signal head to a point within `max` metres.
pub(crate) fn nearest_head(p: P, max: f32) -> Option<&'static Head> {
    heads().iter().filter(|h| dist(h.q, p) < max).min_by(|a, b| dist(a.q, p).total_cmp(&dist(b.q, p)))
}

// ---------------------------------------------------------------------------------------------
// The harness's handle on them

const SNAPSHOT_KEYS: &[&str] = &["signal", "signal_dist", "crossing", "crossing_dist", "crossing_boom", "crossings_closed_cars"];

/// The signals and level crossings in the shell (`feature.rs`): the `crossing` command and the
/// snapshot fields (harness/docs/game.md).
pub(crate) struct Lights;

impl crate::feature::Feature for Lights {
    fn name(&self) -> &'static str {
        "lights"
    }
    fn commands(&self) -> &'static [&'static str] {
        &["crossing"]
    }
    /// `crossing [seconds]`: the level crossing nearest the player (within 2 km) goes through a
    /// closing as for a train, its booms held down that long (25 s); `crossing open` opens it.
    fn command(&mut self, cx: &mut crate::feature::Cx, line: &str, args: &[&str]) {
        let s = &mut *cx.sim;
        let Some((k, _)) = nearest_crossing([s.player.x, s.player.z], 2000.0) else {
            crate::js::error(&format!("no level crossing within 2 km: \"{line}\""));
            return;
        };
        if args.first() == Some(&"open") {
            s.closings.open(k);
        } else {
            let hold = args.first().and_then(|a| a.parse::<f32>().ok()).unwrap_or(25.0);
            s.closings.close(k, s.time, hold);
        }
    }
    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }
    /// `signal`: what the head nearest the player shows (within 80 m; "" if none) and how far it
    /// is; `crossing`: the nearest level crossing's phase within 400 m (`open`, `amber`,
    /// `lights`, `moving`, `down`; "" if none), how far, how far down its booms are; and
    /// `crossings_closed_cars`: the cars stood still within 40 m of it while it is closed.
    fn snapshot(&self, sim: &crate::sim::Sim, _story: &crate::story::Director) -> String {
        let p = [sim.player.x, sim.player.z];
        let n = roads::net();
        let (sig, sd) = nearest_head(p, 80.0).map_or(("", -1.0), |h| (aspect(n, h.node, h.group, sim.time).key(), dist(h.q, p)));
        let (cr, cd, boom, stood) = nearest_crossing(p, 400.0).map_or(("", -1.0, 0.0, 0), |(k, d)| {
            let ph = sim.closings.phase(k, sim.time);
            let at = crossings()[k].at;
            let stood = if ph.closed { sim.cars.iter().filter(|c| c.driver == crate::sim::Driver::Ai && c.speed() < 0.3 && dist([c.x, c.z], at) < 40.0).count() } else { 0 };
            (ph.key(), d, ph.boom, stood)
        });
        format!(",\"signal\":\"{sig}\",\"signal_dist\":{sd:.1},\"crossing\":\"{cr}\",\"crossing_dist\":{cd:.1},\"crossing_boom\":{boom:.2},\"crossings_closed_cars\":{stood}")
    }
}

#[cfg(test)]
mod tests;
