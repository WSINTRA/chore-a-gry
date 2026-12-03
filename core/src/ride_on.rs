//! "Ride on": a journey with the trap that he has made before need not be driven again. On the
//! way between The Green and the camp at Raven Gill (the town's streets to the moor, Viaduct
//! Road, Raven Howe Road, the gate below the mast, Raven Gill Lane), sat at the reins of a trap
//! he is driving, once the story has had him at the camp (`approach.camp`, saved with the
//! story's flags: nothing new is saved), the page offers it: pulled up, the reins held in
//! (Space) for `HOLD` seconds, the picture dips to black (the story's own dip,
//! `story/director/dip.rs`), the clock moves on by what the rest of the way takes at a trot, and
//! it comes back with the trap stood at the end he was heading for, him still on it.
//!
//! Not offered the first time (the ride is the scene then), with the police or Mallone's lot
//! after him, in a fight or a job, in a cut scene or a conversation, on anything but a trap he
//! drives himself (not up beside Abraham, `ride.rs`), with the trap broken or the horse
//! bolting, or within `NEAR` metres of the end.
//!
//! Its state is its own, held here; of the simulation it reads `Sim::mount` and the trap, and
//! what it does to it goes in through `Cued::cue` (the ground made, the trap parked, the
//! camera behind it), as a scene's own moves do.
use crate::feature::{Cx, Feature, Page, StoryView};
use crate::roads::{self, dist, P};
use crate::sim::{CarCue, CarKind, Cue, Input, Known, Mount, Sim};

/// The story's flag that says he has been to the camp with the trap.
const MADE: &str = "approach.camp";
/// Seconds the reins are held in, pulled up, before it goes.
const HOLD: f32 = 1.5;
/// How near the way he must be, metres from the line a trap keeping left drives.
const ON_WAY: f32 = 12.0;
/// Not offered this near the end he is heading for, metres along the way.
const NEAR: f32 = 150.0;
/// Pulled up: slower than this, m/s.
const STOOD: f32 = 0.4;
/// What the rest of the way is reckoned at on the clock: the cob's trot, m/s.
const TROT: f32 = 5.6;
/// Seconds the page says how, each time it comes to be offered (and whenever he is pulled up).
const SAY: f32 = 14.0;

/// The line a vehicle keeping left drives from node to node of `nodes`: its lane on each road
/// and the turn through each junction between.
pub(crate) fn line(nodes: &[u32]) -> Vec<P> {
    let n = roads::net();
    let mut pts: Vec<P> = vec![];
    let mut last: Option<u32> = None;
    for w in nodes.windows(2) {
        let Some(e) = n.edge_between(w[0], w[1]) else { continue };
        let ed = &n.edges[e as usize];
        let fwd = ed.a == w[0];
        if let Some(from) = last {
            pts.extend(n.turn(w[0], from, e));
        }
        let (s0, s1) = if fwd { (ed.ta, ed.len - ed.tb) } else { (ed.tb, ed.len - ed.ta) };
        let mut s = s0;
        while s < s1 {
            let along = if fwd { s } else { ed.len - s };
            pts.push(n.lane(e, along, fwd).0);
            s += 2.0;
        }
        last = Some(e);
    }
    pts.dedup_by(|a, b| dist(*a, *b) < 0.3);
    pts
}

/// The nodes of the road called `name`, in order from the end nearer `from` (none: no such
/// road).
pub(crate) fn named(name: &str, from: P) -> Vec<u32> {
    let n = roads::net();
    let es: Vec<u32> = (0..n.edges.len() as u32).filter(|e| n.name(*e) == name).collect();
    let node_p = |k: u32| [n.nodes[k as usize].x, n.nodes[k as usize].z];
    let ends: Vec<u32> = es.iter().flat_map(|e| [n.edges[*e as usize].a, n.edges[*e as usize].b]).collect();
    let Some(&start) = ends.iter().filter(|k| ends.iter().filter(|j| j == k).count() == 1).min_by(|a, b| dist(node_p(**a), from).total_cmp(&dist(node_p(**b), from))) else {
        return vec![];
    };
    let mut at = start;
    let mut out = vec![at];
    let mut used = vec![];
    while let Some(e) = es.iter().find(|e| !used.contains(*e) && (n.edges[**e as usize].a == at || n.edges[**e as usize].b == at)) {
        used.push(*e);
        at = n.edges[*e as usize].other(at);
        out.push(at);
    }
    out
}

/// The shortest way by road from one node to another, in metres (`Net::route` is the quickest,
/// round by the bypass: nobody with a horse goes that way), over the roads traffic uses, a
/// one-way road only its own way.
pub(crate) fn shortest(from: u32, to: u32) -> Option<Vec<u32>> {
    let n = roads::net();
    let mut best = vec![f32::MAX; n.nodes.len()];
    let mut prev = vec![u32::MAX; n.nodes.len()];
    let mut open = vec![from];
    best[from as usize] = 0.0;
    while let Some(k) = (0..open.len()).min_by(|a, b| best[open[*a] as usize].total_cmp(&best[open[*b] as usize])) {
        let u = open.swap_remove(k);
        if u == to {
            break;
        }
        for &(e, at_b) in &n.nodes[u as usize].out {
            let ed = &n.edges[e as usize];
            if !ed.class.traffic() || (ed.oneway && at_b) || ed.unadopted {
                continue;
            }
            let (v, d) = (ed.other(u), best[u as usize] + ed.len);
            if d < best[v as usize] {
                if best[v as usize] == f32::MAX {
                    open.push(v);
                }
                best[v as usize] = d;
                prev[v as usize] = u;
            }
        }
    }
    (from == to || prev[to as usize] != u32::MAX).then(|| {
        let mut path = vec![to];
        while *path.last().unwrap() != from {
            path.push(prev[*path.last().unwrap() as usize]);
        }
        path.reverse();
        path
    })
}

/// The way from The Green to the gate below the mast, and on down the lane to the camp, as
/// nodes of the network (either empty: the map has no such way).
pub(crate) fn ways() -> (Vec<u32>, Vec<u32>) {
    let n = roads::net();
    let green = n.nearest_junction(-80.0, -92.0);
    let lane = named("Raven Gill Lane", [-1835.0, -1250.0]);
    let town = lane.first().and_then(|g| shortest(green, *g)).unwrap_or_default();
    (town, lane)
}

/// An end of the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum End {
    Camp,
    Green,
}

impl End {
    fn key(self) -> &'static str {
        match self {
            End::Camp => "camp",
            End::Green => "green",
        }
    }

    /// What the page calls it.
    fn says(self) -> &'static str {
        match self {
            End::Camp => "THE CAMP",
            End::Green => "THE GREEN",
        }
    }

    /// Where the trap is stood at this end, and the way it faces: at the camp its edge, where
    /// the lane comes in, looking at the fire (the scenes' `campedge`); at The Green beside the
    /// step where it is first met (scene 07's `trapspot`, as it stands there).
    pub(crate) fn spot(self) -> Option<(f32, f32, f32)> {
        let n = roads::net();
        let at = |name: &str| n.place_index(name).map(|k| (n.layout.places[k].x, n.layout.places[k].z));
        match self {
            End::Camp => at("The Camp, Raven Gill").map(|(x, z)| (x + 16.0, z + 6.0, (-7.9f32 - 16.0).atan2(-4.3 - 6.0))),
            End::Green => at("The Green").map(|(x, z)| (x - 19.5, z - 9.0, std::f32::consts::PI - 200.0f32.to_radians())),
        }
    }
}

/// The way, once worked out: the line from The Green to the camp and the metres along it.
struct Way {
    pts: Vec<P>,
    cum: Vec<f32>,
}

impl Way {
    fn new() -> Way {
        let (town, lane) = ways();
        let mut pts = line(&town);
        pts.extend(line(&lane));
        let cum = if pts.is_empty() { vec![] } else { roads::cumlen(&pts) };
        Way { pts, cum }
    }

    /// For a vehicle at `p` heading `h`: the end it is heading for and the metres of the way
    /// left to it, if it is on the way.
    fn heading_for(&self, p: P, h: f32) -> Option<(End, f32)> {
        let (k, d) = self.pts.iter().enumerate().map(|(k, q)| (k, dist(*q, p))).min_by(|a, b| a.1.total_cmp(&b.1))?;
        if d > ON_WAY {
            return None;
        }
        let (a, b) = (self.pts[k.saturating_sub(1)], self.pts[(k + 1).min(self.pts.len() - 1)]);
        let along = (b[0] - a[0]) * h.sin() + (b[1] - a[1]) * h.cos();
        let total = *self.cum.last()?;
        Some(if along >= 0.0 { (End::Camp, total - self.cum[k]) } else { (End::Green, self.cum[k]) })
    }
}

/// What it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Going {
    No,
    /// The picture is going out: at black the trap is put at this end.
    Out(End, u32),
    /// Put there: the picture is coming back.
    In,
}

/// The feature.
pub(crate) struct RideOn {
    way: Option<Way>,
    /// The end it could take him to now (none: not offered), and the trap.
    offer: Option<(End, u32, f32)>,
    /// Seconds the reins have been held in, pulled up; and the game's time when last looked.
    held: f32,
    last_t: f32,
    /// Seconds it has been offered this time.
    offered_t: f32,
    going: Going,
    /// How many times it has taken him on.
    count: u32,
}

impl Default for RideOn {
    fn default() -> Self {
        RideOn { way: None, offer: None, held: 0.0, last_t: 0.0, offered_t: 0.0, going: Going::No, count: 0 }
    }
}

/// The trap he is driving, fit to go on: not broken, the horse not bolting.
fn his_trap(s: &dyn Known) -> Option<&crate::sim::Car> {
    let Mount::Driving(id) = s.mount() else { return None };
    s.cars().iter().find(|c| c.id == id && c.kind == CarKind::Trap && !c.broken() && !c.wreck && c.bolt <= 0.0)
}

/// Nobody is after him and he is in nothing: no police, none of Mallone's, no fight, no job,
/// no cut scene or conversation.
fn at_peace(s: &dyn Known) -> bool {
    !s.him().dead && s.wanted() == 0 && crate::gang::of(s).level() == 0 && crate::fight::of(s).bout.is_none() && crate::fight::of(s).street_t <= 0.0 && crate::jobs::on(s).is_none() && !s.shielded()
}

impl RideOn {
    fn look(&mut self, sim: &dyn Known, story: &dyn StoryView) -> Option<(End, u32, f32)> {
        if !story.flag(MADE) || story.dip_black().is_some() || !at_peace(sim) {
            return None;
        }
        let c = his_trap(sim)?;
        let way = self.way.get_or_insert_with(Way::new);
        let (end, left) = way.heading_for([c.x, c.z], c.h)?;
        (left > NEAR && end.spot().is_some()).then_some((end, c.id, left))
    }
}

impl Feature for RideOn {
    fn name(&self) -> &'static str {
        "rideon"
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["ride_on", "ride_on_left", "ride_on_hold", "ride_ons"]
    }

    /// `ride_on`: the end offered (`camp`, `green`, empty: not offered); `ride_on_left`: metres
    /// of the way left to it; `ride_on_hold`: how far the hold has got, 0 to 1 (1 while it is
    /// taking him); `ride_ons`: times it has.
    fn snapshot(&self, _sim: &Sim, _story: &dyn StoryView) -> String {
        let hold = if self.going == Going::No { (self.held / HOLD).min(1.0) } else { 1.0 };
        format!(",\"ride_on\":\"{}\",\"ride_on_left\":{:.0},\"ride_on_hold\":{:.2},\"ride_ons\":{}", self.offer.map_or("", |o| o.0.key()), self.offer.map_or(0.0, |o| o.2), hold, self.count)
    }

    fn hud(&mut self, _cx: &mut Cx, page: &mut Page) {
        let say = match (self.going, self.offer) {
            (Going::No, Some((end, _, _))) if self.offered_t < SAY || self.held > 0.0 => format!("PULL UP AND HOLD SPACE TO RIDE ON TO {}", end.says()),
            _ => String::new(),
        };
        let hold = if self.going == Going::No { (self.held / HOLD).min(1.0) } else { 0.0 };
        page.panel("rideon").str("say", &say).raw("hold", &format!("{hold:.2}"));
    }

    fn input(&mut self, cx: &mut Cx, inp: &mut Input) {
        let dt = (cx.sim.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = cx.sim.time;
        if self.going != Going::No {
            // (in the dark nothing is asked of the trap, and he does not get down)
            (inp.fwd, inp.strafe, inp.sprint, inp.jump, inp.use_pressed, inp.fire) = (0.0, 0.0, false, true, false, false);
            return;
        }
        let (story, sim) = cx.split();
        self.offer = self.look(sim, story);
        let Some((end, id, left)) = self.offer else {
            (self.held, self.offered_t) = (0.0, 0.0);
            return;
        };
        self.offered_t += dt;
        let stood = sim.car(id).is_some_and(|c| c.speed() < STOOD);
        if !(stood && inp.jump && inp.fwd.abs() < 0.1) {
            self.held = 0.0;
            return;
        }
        self.held += dt;
        if self.held >= HOLD {
            // the rest of the way at a trot, in hours of the game's day
            let hours = left / TROT / (60.0 * crate::daytime::MINUTES_PER_HOUR);
            if cx.dip(hours) {
                self.going = Going::Out(end, id);
            }
            self.held = 0.0;
        }
    }

    fn after_story(&mut self, cx: &mut Cx) {
        match (self.going, cx.story().dip_black()) {
            (Going::Out(end, id), Some(true)) => {
                if let Some((x, z, h)) = end.spot() {
                    let mut sim = cx.sim.cued();
                    sim.cue(Cue::Ground(x, z));
                    sim.cue(Cue::Car(id, CarCue::Park { x, z, h }));
                    sim.cue(Cue::CameraYaw(h));
                }
                self.count += 1;
                self.offer = None;
                self.going = Going::In;
            }
            // (the dip was cancelled: a scene jumped to)
            (Going::Out(..), None) | (Going::In, None) => self.going = Going::No,
            _ => {}
        }
    }
}

#[cfg(test)]
mod moor_ride_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// The way is one line from The Green to the camp, over three kilometres of it, and a trap
    /// on it is offered the end it faces with the metres left; off it, nothing.
    #[test]
    fn the_way_knows_which_end_a_trap_is_heading_for() {
        let w = Way::new();
        let total = *w.cum.last().expect("a way from The Green to the camp");
        assert!((3200.0..3500.0).contains(&total), "the way is {total:.0} m");
        let k = w.pts.len() / 2;
        let (a, b) = (w.pts[k], w.pts[k + 1]);
        let h = (b[0] - a[0]).atan2(b[1] - a[1]);
        let (end, left) = w.heading_for(a, h).expect("on the way");
        assert_eq!(end, End::Camp);
        assert!((left - (total - w.cum[k])).abs() < 1.0);
        let (end, left) = w.heading_for(a, h + std::f32::consts::PI).expect("on the way");
        assert_eq!(end, End::Green);
        assert!((left - w.cum[k]).abs() < 1.0);
        assert!(w.heading_for([a[0] + 400.0, a[1] + 400.0], h).is_none() || dist(a, [a[0] + 400.0, a[1] + 400.0]) < ON_WAY);
        assert!(w.heading_for([2000.0, 2000.0], 0.0).is_none());
    }

    /// Each end has somewhere to stand the trap, within a few metres of the way's own end at
    /// the camp and beside The Green.
    #[test]
    fn each_end_has_a_spot_by_the_way() {
        let w = Way::new();
        let (cx, cz, _) = End::Camp.spot().expect("the camp");
        assert!(dist([cx, cz], *w.pts.last().unwrap()) < 40.0, "the camp's spot is {:.0} m from the lane's end", dist([cx, cz], *w.pts.last().unwrap()));
        let (gx, gz, _) = End::Green.spot().expect("The Green");
        assert!(dist([gx, gz], w.pts[0]) < 90.0, "The Green's spot is {:.0} m from the way's start", dist([gx, gz], w.pts[0]));
    }
}
