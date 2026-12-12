//! The scooter races round the town, as far as they are built: the routes (`courses.rs` in the
//! map: where they go, their checkpoints), who may ride them, a preview of one, and the
//! harness's bot that rides one on a scooter. The race itself (rivals, a start, prizes) is not
//! built yet.
//!
//! The routes are open once he has passed the Pavement Proficiency, at any grade
//! (`passed_proficiency`, the one question asked of the test), or once the harness has opened
//! them (`races unlock`). Until then nothing of them is in the town; after, nothing is either
//! until one is chosen (`race route show <key>`): then that one route's checkpoints are marked
//! by pairs of cones across the pavement, and only that one's (a few dozen props at most).
//!
//! The state is the feature's own (`Races`, held by the shell's list): whether the harness has
//! opened them, the route shown and its cones, and the bot.
use crate::courses::{self, Course, Laid};
use crate::feature::{Cx, Feature, StoryView};
use crate::footing::{self, Asker, Hint, Kind as Foot};
use crate::math::wrap_angle;
use crate::roads::{add, mul, P};
use crate::sim::{scooter, CarKind, Cue, Input, Known, PropCue, Reply, Sim};
use crate::world::PropKind;

/// Has he passed the Pavement Proficiency, at any grade? The proficiency test's own answer
/// (`core/src/proficiency.rs`, on its own branch): until it is on main nothing passes it, and
/// only the harness's `races unlock` opens the routes. When it is, this is the one line to
/// change: `crate::proficiency::passed(sim)`.
fn passed_proficiency(_sim: &Sim) -> bool {
    false
}

/// How far either side of the line a gate's cones stand, at most and at least, metres.
const GATE: (f32, f32) = (1.4, 0.8);
/// How far past the start's gate its second pair stands (the start and the finish are a double
/// gate), metres.
const START_DEPTH: f32 = 1.6;
/// How far ahead along the line the bot steers for: this, and so much a metre a second.
const LOOK: (f32, f32) = (2.5, 0.7);
/// Whoever is this near ahead of him, within `AHEAD_COS` of straight ahead, he waits for.
const WAIT_FOR: f32 = 3.2;
/// How far ahead the bot looks for a bend to slow for: a fixed reach and so many seconds at its
/// speed, metres; and the spacing of the three points it measures a bend by
const CORNER: (f32, f32, f32) = (3.0, 1.2, 3.0);
const AHEAD_COS: f32 = 0.75;
/// A vehicle this near on his way over a crossing, he waits for.
const WAIT_TRAFFIC: f32 = 9.0;
/// Stood still with nothing in his way this long, he backs off a little; this long in all, he is
/// stuck.
const BACK_OFF: f32 = 2.0;
const STUCK: f32 = 25.0;

/// What the bot is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Bot {
    #[default]
    Off,
    Riding,
    /// Stopped for somebody in his way, or a vehicle at a crossing.
    Waiting,
    Done,
    Stuck,
}

impl Bot {
    fn key(self) -> &'static str {
        match self {
            Bot::Off => "off",
            Bot::Riding => "riding",
            Bot::Waiting => "waiting",
            Bot::Done => "done",
            Bot::Stuck => "stuck",
        }
    }
}

/// The route shown: which, its line laid end to end over all its laps, its checkpoints so, and
/// the cones marking them.
struct Shown {
    k: usize,
    /// The line over every lap, one after another, and how far along each point is.
    track: Vec<P>,
    cum: Vec<f32>,
    /// Every checkpoint of every lap in order, and the finish: where, its radius, its lap.
    cps: Vec<(P, f32, u8)>,
    cones: Vec<u32>,
}

/// The feature: the routes opened or not, the one shown, the bot.
#[derive(Default)]
pub(crate) struct Races {
    /// The harness opened them (`races unlock`).
    opened: bool,
    shown: Option<Shown>,
    bot: Bot,
    /// The next checkpoint to pass, of `Shown::cps`.
    next: usize,
    /// How far along the track he is.
    s: f32,
    /// The bot's time from the start, its farthest off the line, its time waiting, and how long
    /// it has stood still with nothing in its way.
    t: f32,
    dev: f32,
    waited: f32,
    still: f32,
    backing: f32,
    /// Asked for a route while they were shut.
    refused: u32,
    last_t: f32,
}

impl Races {
    /// The routes are open to him.
    fn open(&self, sim: &Sim) -> bool {
        self.opened || passed_proficiency(sim)
    }

    /// Route `k` shown: its cones put down (any other route's taken up).
    fn show(&mut self, sim: &mut Sim, k: usize) {
        self.hide(sim);
        let c = &courses::all()[k];
        let l = courses::laid(k);
        let laps = laps(c);
        let mut track: Vec<P> = vec![];
        for lap in 0..laps {
            track.extend_from_slice(&l.line[if lap == 0 { 0 } else { 1 }..]);
        }
        // the start; each lap's checkpoints after it, and round again to the start, the finish
        // (a sprint's last checkpoint is its finish)
        let mut cps: Vec<(P, f32, u8)> = vec![(l.cps[0].at, l.cps[0].r, 0)];
        for lap in 0..laps {
            cps.extend(l.cps[1..].iter().map(|cp| (cp.at, cp.r, lap as u8)));
            if c.shape != courses::Shape::Sprint {
                cps.push((l.cps[0].at, l.cps[0].r, lap as u8));
            }
        }
        let cum = crate::roads::cumlen(&track);
        let mut cones = vec![];
        for (i, cp) in l.cps.iter().enumerate() {
            let d = [cp.heading.sin(), cp.heading.cos()];
            let mut gate = |sim: &mut Sim, at: P| {
                for side in [1.0f32, -1.0] {
                    let q = cone_spot(sim, at, d, side);
                    if let Reply::Id(id) = sim.cued().cue(Cue::Prop(PropCue::Put { kind: PropKind::Cone, at: (q[0], q[1]), yaw: cp.heading })) {
                        cones.push(id);
                    }
                }
            };
            gate(sim, cp.at);
            let is_finish = i == l.cps.len() - 1 && c.shape == courses::Shape::Sprint;
            if i == 0 || is_finish {
                gate(sim, add(cp.at, mul(d, START_DEPTH)));
            }
        }
        self.shown = Some(Shown { k, track, cum, cps, cones });
        self.bot = Bot::Off;
    }

    /// The route shown taken down: its cones gone.
    fn hide(&mut self, sim: &mut Sim) {
        if let Some(sh) = self.shown.take() {
            for id in sh.cones {
                sim.cued().cue(Cue::Prop(PropCue::Take(id)));
            }
        }
        self.bot = Bot::Off;
    }

    /// He is stood at the start of the route shown on a scooter, facing along it, and the bot
    /// rides it from there.
    fn ride(&mut self, sim: &mut Sim) {
        let Some(sh) = &self.shown else { return };
        let (p, d) = crate::roads::along(&sh.track, &sh.cum, 0.0);
        // (a scooter's length back from the start's gate)
        let (x, z) = (p[0] - d[0] * 1.2, p[1] - d[1] * 1.2);
        let h = d[0].atan2(d[1]);
        sim.make_town_at(x, z);
        sim.stand(x, z, h);
        let id = scooter::park(sim, x, z, h, scooter::COLORS[3]);
        if let Some(i) = sim.car_index(id) {
            sim.seat_player(i);
            sim.look_along(h);
        }
        self.bot = Bot::Riding;
        self.next = 0;
        self.s = 0.0;
        self.t = 0.0;
        self.dev = 0.0;
        self.waited = 0.0;
        self.still = 0.0;
        self.backing = 0.0;
    }

    /// The harness's `races ...` and `race route ...` (harness/docs/races.md).
    fn run(&mut self, cx: &mut Cx, first: &str, args: &[&str]) {
        let sim = &mut *cx.sim;
        if first == "races" {
            match args.first().copied() {
                Some("unlock") => {
                    if !self.open(sim) {
                        crate::js::toast("The pavement races are open");
                    }
                    self.opened = true;
                }
                Some("lock") => {
                    self.opened = false;
                    if !self.open(sim) {
                        self.hide(sim);
                    }
                }
                _ => crate::js::error("races: unlock | lock"),
            }
            return;
        }
        if args.first().copied() != Some("route") {
            return crate::js::error("race route list | show <key> | drive <key> | look <checkpoint> | stop | hide");
        }
        let key = args.get(2).copied().unwrap_or("");
        let want = |this: &mut Self, sim: &mut Sim| -> Option<usize> {
            if !this.open(sim) {
                this.refused += 1;
                crate::js::toast("The races are for those who have passed their Pavement Proficiency");
                return None;
            }
            let k = courses::find(key);
            if k.is_none() {
                crate::js::error(&format!("race route: no route \"{key}\" ({})", keys()));
            }
            k
        };
        match args.get(1).copied() {
            Some("list") => {
                if !self.open(sim) {
                    self.refused += 1;
                    crate::js::toast("The races are for those who have passed their Pavement Proficiency");
                    return;
                }
                let lines: Vec<String> = courses::all()
                    .iter()
                    .enumerate()
                    .map(|(k, c)| format!("{} ({}): {:.0} m, {:.0} s, {}", c.name, c.key, courses::laid(k).len * laps(c) as f32, expect(c, courses::laid(k)), c.difficulty.key()))
                    .collect();
                crate::js::toast(&lines.join(" | "));
            }
            Some("show") => {
                if let Some(k) = want(self, sim) {
                    self.show(sim, k);
                }
            }
            Some("drive") => {
                if let Some(k) = want(self, sim) {
                    self.show(sim, k);
                    self.ride(sim);
                }
            }
            // `race route look <n>`: the harness's camera on checkpoint n of the route shown, from
            // behind it and above
            Some("look") => {
                if let Some(sh) = &self.shown {
                    let l = courses::laid(sh.k);
                    let i = key.parse::<usize>().unwrap_or(0).min(l.cps.len() - 1);
                    let cp = l.cps[i];
                    let d = [cp.heading.sin(), cp.heading.cos()];
                    let from = add(cp.at, mul(d, -9.0));
                    // (him stood a way behind the camera, so that the town is made round it)
                    let back = add(cp.at, mul(d, -16.0));
                    sim.make_town_at(back[0], back[1]);
                    sim.stand(back[0], back[1], cp.heading);
                    cx.camera = Some(([from[0], 4.5, from[1]], [cp.at[0], 0.6, cp.at[1]]));
                }
            }
            Some("stop") => self.bot = Bot::Off,
            Some("hide") => self.hide(sim),
            _ => crate::js::error("race route list | show <key> | drive <key> | look <checkpoint> | stop | hide"),
        }
    }

    /// The bot's keys: along the line, waiting for whoever is in his way.
    fn keys(&mut self, sim: &Sim, inp: &mut Input) {
        if !matches!(self.bot, Bot::Riding | Bot::Waiting) {
            return;
        }
        let (Some(sh), Some(c)) = (&self.shown, sim.his_car()) else { return };
        if c.kind != CarKind::Scooter {
            return;
        }
        let (x, z, h, v) = (c.x, c.z, c.h, c.speed());
        let len = *sh.cum.last().unwrap();
        let look = (self.s + LOOK.0 + LOOK.1 * v).min(len);
        let (tp, _) = crate::roads::along(&sh.track, &sh.cum, look);
        let err = wrap_angle((tp[0] - x).atan2(tp[1] - z) - h);
        let steer = (err * 2.2).clamp(-1.0, 1.0);
        // whoever is just ahead of him on his way, and any vehicle on the move near a crossing
        let fwd = [h.sin(), h.cos()];
        let ahead = |px: f32, pz: f32, r: f32| {
            let (dx, dz) = (px - x, pz - z);
            let d = dx.hypot(dz);
            d < r && d > 0.1 && (dx * fwd[0] + dz * fwd[1]) / d > AHEAD_COS
        };
        let someone = sim.people().iter().any(|p| !p.dead && ahead(p.x, p.z, WAIT_FOR));
        let traffic = sim.cars().iter().any(|o| o.id != c.id && o.speed() > 1.0 && ahead(o.x, o.z, WAIT_TRAFFIC));
        if someone || traffic {
            self.bot = Bot::Waiting;
            inp.fwd = 0.0;
            inp.strafe = -steer;
            return;
        }
        self.bot = Bot::Riding;
        if self.backing > 0.0 {
            inp.fwd = -1.0;
            inp.strafe = steer;
            return;
        }
        // (eased off for a sharp turn, as a rider would; and off the power before a bend tighter
        // than the scooter can take at this speed, `scooter::turn_r`)
        let bend = tightest_ahead(&sh.track, &sh.cum, self.s, CORNER.0 + CORNER.1 * v);
        inp.fwd = if scooter::turn_r(v) > bend {
            0.0
        } else if err.abs() > 0.9 {
            0.35
        } else if err.abs() > 0.45 {
            0.7
        } else {
            1.0
        };
        inp.strafe = -steer;
    }

    /// Every frame: his progress along the route shown, its checkpoints passed in order.
    fn tick(&mut self, sim: &Sim) {
        let dt = (sim.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = sim.time;
        if !matches!(self.bot, Bot::Riding | Bot::Waiting) {
            return;
        }
        let Some(sh) = &self.shown else { return };
        let him = sim.him();
        self.t += dt;
        let (s, d) = progress(&sh.track, &sh.cum, [him.x, him.z], self.s, 12.0);
        self.s = s.max(self.s);
        self.dev = self.dev.max(d);
        if let Some(cp) = sh.cps.get(self.next) {
            if (him.x - cp.0[0]).hypot(him.z - cp.0[1]) < cp.1 {
                self.next += 1;
            }
        }
        if self.next >= sh.cps.len() {
            self.bot = Bot::Done;
            return;
        }
        if self.bot == Bot::Waiting {
            self.waited += dt;
            self.still = 0.0;
            return;
        }
        self.backing = (self.backing - dt).max(0.0);
        let v = sim.his_car().map_or(0.0, |c| c.speed());
        if v < 0.3 {
            self.still += dt;
            if self.still > BACK_OFF && self.backing == 0.0 && (self.still % (BACK_OFF * 2.0)) < dt * 1.5 {
                self.backing = 0.8;
            }
            if self.still > STUCK {
                self.bot = Bot::Stuck;
            }
        } else if self.backing == 0.0 {
            self.still = 0.0;
        }
    }
}

/// How many times round.
fn laps(c: &Course) -> usize {
    match c.shape {
        courses::Shape::Sprint => 1,
        courses::Shape::Laps(n) => n.max(1) as usize,
    }
}

/// The radius of the tightest bend in the line from `from` to `from + span` metres along it:
/// the circle through three points `CORNER.2` apart, at each step of that span.
fn tightest_ahead(line: &[P], cum: &[f32], from: f32, span: f32) -> f32 {
    let len = *cum.last().unwrap();
    let gap = CORNER.2;
    let mut r = f32::MAX;
    let mut d = from;
    while d < (from + span).min(len - 2.0 * gap) {
        let (a, _) = crate::roads::along(line, cum, d);
        let (b, _) = crate::roads::along(line, cum, d + gap);
        let (c, _) = crate::roads::along(line, cum, d + 2.0 * gap);
        let cross = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if cross.abs() > 1e-4 {
            let (ab, bc, ca) = ((b[0] - a[0]).hypot(b[1] - a[1]), (c[0] - b[0]).hypot(c[1] - b[1]), (a[0] - c[0]).hypot(a[1] - c[1]));
            r = r.min(ab * bc * ca / (2.0 * cross.abs()));
        }
        d += 1.0;
    }
    r
}

/// The route's expected time at the scooter's top speed, seconds.
fn expect(c: &Course, l: &Laid) -> f32 {
    courses::expected_secs(c, l, scooter::MAX)
}

fn keys() -> String {
    courses::all().iter().map(|c| c.key).collect::<Vec<_>>().join(",")
}

/// How far along a line the point of it nearest `p` is, from `from` up to `ahead` on, and how
/// far `p` is from it.
fn progress(line: &[P], cum: &[f32], p: P, from: f32, ahead: f32) -> (f32, f32) {
    let mut best = (from, f32::MAX);
    for k in 0..line.len() - 1 {
        if cum[k + 1] < from - 2.0 || cum[k] > from + ahead {
            continue;
        }
        let (d, t) = crate::roads::seg_dist(p, line[k], line[k + 1]);
        if d < best.1 {
            best = (cum[k] + (cum[k + 1] - cum[k]) * t, d);
        }
    }
    best
}

/// Where a gate's cone on `side` of the line stands: `GATE.0` off it, or nearer where that is
/// in the road or in a wall, but no nearer than `GATE.1`.
fn cone_spot(sim: &Sim, at: P, d: P, side: f32) -> P {
    let across = crate::roads::left(d);
    let mut off = GATE.0;
    while off > GATE.1 {
        let q = add(at, mul(across, side * off));
        let kind = footing::at(q[0], q[1], Asker::Feet, Hint::NONE).kind;
        if !matches!(kind, Foot::Carriageway | Foot::Median) && !sim.world().inside_solid(q[0], q[1], -0.25) {
            return q;
        }
        off -= 0.1;
    }
    add(at, mul(across, side * GATE.1))
}

/// The snapshot fields the races add.
pub(crate) const SNAPSHOT_KEYS: &[&str] = &[
    "race_unlocked",
    "race_list",
    "race_route",
    "race_cp",
    "race_cps",
    "race_lap",
    "race_laps",
    "race_bot",
    "race_t",
    "race_dev",
    "race_wait",
    "race_markers",
    "race_len",
    "race_expect",
    "race_refused",
];

impl Races {
    fn fields(&self, sim: &Sim) -> String {
        let sh = self.shown.as_ref();
        let c = sh.map(|s| &courses::all()[s.k]);
        let lap = sh.map_or(0, |s| s.cps.get(self.next).map_or(laps(c.unwrap()) as u8, |cp| cp.2 + 1));
        let markers = sh.map_or(0, |s| s.cones.iter().filter(|id| sim.props().iter().any(|p| p.id == **id)).count());
        format!(
            ",\"race_unlocked\":{},\"race_list\":\"{}\",\"race_route\":\"{}\",\"race_cp\":{},\"race_cps\":{},\"race_lap\":{},\"race_laps\":{},\"race_bot\":\"{}\",\"race_t\":{:.1},\"race_dev\":{:.2},\"race_wait\":{:.1},\"race_markers\":{},\"race_len\":{:.0},\"race_expect\":{:.0},\"race_refused\":{}",
            self.open(sim),
            keys(),
            c.map_or("none", |c| c.key),
            self.next,
            sh.map_or(0, |s| s.cps.len()),
            lap,
            c.map_or(0, laps),
            self.bot.key(),
            self.t,
            self.dev,
            self.waited,
            markers,
            sh.map_or(0.0, |s| *s.cum.last().unwrap()),
            c.map_or(0.0, |c| expect(c, courses::laid(sh.unwrap().k))),
            self.refused,
        )
    }
}

impl Feature for Races {
    fn name(&self) -> &'static str {
        "races"
    }
    fn commands(&self) -> &'static [&'static str] {
        &["race", "races"]
    }
    fn command(&mut self, cx: &mut Cx, line: &str, args: &[&str]) {
        let first = line.split_whitespace().next().unwrap_or("");
        self.run(cx, first, args);
    }
    fn snapshot_keys(&self) -> &'static [&'static str] {
        SNAPSHOT_KEYS
    }
    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        self.fields(sim)
    }
    fn input(&mut self, cx: &mut Cx, inp: &mut Input) {
        self.keys(cx.sim, inp);
    }
    fn after_story(&mut self, cx: &mut Cx) {
        // (shut again, as when the harness locks them: nothing of them left in the town)
        if self.shown.is_some() && !self.open(cx.sim) {
            self.hide(cx.sim);
        }
        self.tick(cx.sim);
    }
}

#[cfg(test)]
mod tests;
