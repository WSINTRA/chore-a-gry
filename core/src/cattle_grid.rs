//! The cattle grid (`map/src/town/places/grid.rs`; `harness/tasks/visual/country-lanes.md`, the
//! author's answer 5): every wheel that goes over it rattles the bars, quicker and harder the
//! faster it goes; and his cob will not set a hoof on it. Driven at the grid the cob pulls up
//! short of it, however he is asked, and the way through is the gate beside it: pulled up there,
//! Space held for `HOLD` seconds, the picture dips while he gets down and walks the cob through
//! the gate, and comes back with the trap stood beyond the grid, him on it.
//!
//! The refusal is the rule `grid` (`compare.rs`, the dev menu's switch): off, the cob crosses as
//! it did before. The rattle is no rule. Only his own trap refuses: the traffic's traps are the
//! town's to drive and go over as they always have; nothing is ridden in the game but the bikes.
//!
//! Its state is its own, held here; of the simulation it reads the vehicles and what he is on,
//! and what it does goes in through the keys it hands on and `Cued::cue` (the trap stopped,
//! parked beyond the grid), as `ride_on.rs` does.
use crate::compare::{self, Rule};
use crate::feature::{Cx, Feature, Page, StoryView};
use crate::roads::P;
use crate::sim::{CarCue, CarKind, Cue, Fx, Input, Known, Mount, Sim, TRAP_AXLE_BACK};
use crate::town::Grid;

/// How far short of the grid's kerb the cob's nose stops, metres.
const SHORT: f32 = 0.6;
/// How hard the reins pull him up, m/s² (`cars::trap_paces`, the reins held in), and the
/// metres more he is given to start pulling up in.
const PULL: f32 = 6.0;
const LEEWAY: f32 = 1.5;
/// How far out from the grid's side the cob is still taken to be on it (a wheel on the verge).
const SIDE: f32 = 1.2;
/// Seconds Space is held, pulled up at the grid, before he takes the cob through the gate.
const HOLD: f32 = 1.5;
/// Pulled up: slower than this, m/s.
const STOOD: f32 = 0.4;
/// How far beyond the grid's far kerb the trap is stood once through (its middle), metres.
const BEYOND: f32 = 3.5;
/// The game's hours the gate takes: getting down, the gate opened and shut, back up.
const GATE_HOURS: f32 = 2.0 / 60.0;
/// How far off a wheel on the grid is heard, metres from the camera.
const HEARD: f32 = 70.0;
/// The rattles by the wheels' speed, m/s, as the page knows them (`main.js`, `grid<n>`).
const RATTLES: &[(f32, &str)] = &[(1.5, "grid1"), (3.0, "grid3"), (5.0, "grid5"), (8.0, "grid8"), (12.0, "grid12"), (17.0, "grid17"), (24.0, "grid24")];

/// A point's place by a grid: metres along the lane from its middle (the way it faces) and
/// across (to its left).
fn local(g: &Grid, p: P) -> (f32, f32) {
    let (dx, dz) = (p[0] - g.at[0], p[1] - g.at[1]);
    (dx * g.face[0] + dz * g.face[1], -dx * g.face[1] + dz * g.face[0])
}

/// Whether a wheel at `p` is on the bars.
fn on_bars(g: &Grid, p: P) -> bool {
    let (along, across) = local(g, p);
    along.abs() < g.half_len && across.abs() < g.half_w + 0.3
}

/// Where the wheels of a vehicle are along it, metres ahead of its middle (its axles).
fn axles(kind: CarKind) -> Vec<f32> {
    match kind {
        CarKind::Trap => vec![-TRAP_AXLE_BACK],
        CarKind::Moto => vec![0.65, -0.65],
        k => {
            let a = (k.spec().len * 0.5 - 0.85).max(0.4);
            vec![a, -a]
        }
    }
}

/// The rattle for wheels going over at `v` m/s.
fn rattle(v: f32) -> &'static str {
    RATTLES.iter().min_by(|a, b| (a.0 - v).abs().total_cmp(&(b.0 - v).abs())).map_or("grid5", |r| r.1)
}

/// How a cob coming at a grid stands to it: the metres his nose has left before he must stop
/// (less than nothing: past the line) and how fast he is coming at it, m/s; none when he is not
/// coming at it (beside it, past it, going away, turned across it).
pub(crate) fn coming_at(g: &Grid, nose: P, heading: f32, v: f32) -> Option<(f32, f32)> {
    let (along, across) = local(g, nose);
    if across.abs() > g.half_w + SIDE || along.abs() > 40.0 {
        return None;
    }
    // (the way he faces, along the grid's lane: towards it is against `along`'s sign)
    let way = heading.sin() * g.face[0] + heading.cos() * g.face[1];
    let toward = -way * along.signum();
    if toward < 0.35 {
        return None;
    }
    let left = along.abs() - g.half_len - SHORT;
    // (a nose already well over the bars is on its way off: let him go on)
    if left < -g.half_len {
        return None;
    }
    Some((left, v.max(0.0) * toward))
}

/// The keys as the cob takes them coming at a grid with `left` metres to go at `v` m/s: no
/// further forward once he must start pulling up (the reins held in), and none at all at the
/// line. Backing off and steering are his. `already`: he was refusing it last frame (he keeps
/// on refusing a couple of metres further out, so he is not let creep up on it). True when the
/// cob is refusing.
pub(crate) fn refuse(left: f32, v: f32, already: bool, inp: &mut Input) -> bool {
    let reach = v * v / (2.0 * PULL) + LEEWAY + if already { 2.0 } else { 0.0 };
    if left > reach {
        return false;
    }
    if inp.fwd > 0.0 {
        inp.fwd = 0.0;
        inp.sprint = false;
        inp.jump = v > STOOD;
    }
    true
}

/// What it is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Going {
    No,
    /// The picture is going out: at black the trap is stood beyond this grid, the way it faced.
    Out(usize, u32, f32),
    /// Put there: the picture is coming back.
    In,
}

/// The feature.
pub(crate) struct CattleGrid {
    grids: Option<Vec<Grid>>,
    /// Each wheel that was on the bars last frame: (vehicle, axle).
    on: Vec<(u32, usize)>,
    /// The grid his cob is refusing (none: he is not at one).
    refusing: Option<usize>,
    /// Seconds Space has been held, pulled up at the grid; the game's time when last looked.
    held: f32,
    last_t: f32,
    going: Going,
    /// Since the start: wheels heard going over, times the cob refused, times led through.
    rattles: u32,
    refusals: u32,
    leads: u32,
}

impl Default for CattleGrid {
    fn default() -> Self {
        CattleGrid { grids: None, on: vec![], refusing: None, held: 0.0, last_t: 0.0, going: Going::No, rattles: 0, refusals: 0, leads: 0 }
    }
}

/// The trap he is driving himself.
fn his_trap(s: &dyn Known) -> Option<&crate::sim::Car> {
    let Mount::Driving(id) = s.mount() else { return None };
    s.cars().iter().find(|c| c.id == id && c.kind == CarKind::Trap && !c.wreck)
}

impl CattleGrid {
    fn grids(&mut self) -> &[Grid] {
        self.grids.get_or_insert_with(crate::town::grids)
    }

    /// Each wheel that has come onto the bars since last frame is heard, from where it is.
    fn listen(&mut self, sim: &mut Sim) {
        let grids = self.grids().to_vec();
        let shot = sim.shot();
        let (cp, ct) = (shot.pos, shot.target);
        if !grids.iter().any(|g| (g.at[0] - cp.x).hypot(g.at[1] - cp.z) < HEARD + 20.0) {
            self.on.clear();
            return;
        }
        let mut now = vec![];
        let mut heard = vec![];
        for c in sim.cars().iter().filter(|c| !c.wreck && !c.unhitched) {
            for (k, a) in axles(c.kind).into_iter().enumerate() {
                let (x, z) = c.local(0.0, a);
                if grids.iter().any(|g| on_bars(g, [x, z])) {
                    now.push((c.id, k));
                    if !self.on.contains(&(c.id, k)) {
                        heard.push((x, z, c.speed()));
                    }
                }
            }
        }
        self.on = now;
        let (fx, fz) = (ct.x - cp.x, ct.z - cp.z);
        let fl = fx.hypot(fz).max(1e-3);
        for (x, z, v) in heard {
            if v < 0.3 {
                continue;
            }
            let d = (x - cp.x).hypot(z - cp.z);
            let vol = (1.0 - d / HEARD).max(0.0).powi(2) * (0.45 + 0.55 * (v / 15.0).min(1.0));
            if vol > 0.02 {
                // (the camera's right is (-fz, fx), as the dogs' barks are panned)
                let (dx, dz) = (x - cp.x, z - cp.z);
                let dl = dx.hypot(dz).max(1e-3);
                let pan = -((dx * -fz + dz * fx) / (dl * fl)).clamp(-1.0, 1.0);
                self.rattles += 1;
                sim.show(Fx::SoundAt { name: rattle(v), vol, pan });
            }
        }
    }
}

impl Feature for CattleGrid {
    fn name(&self) -> &'static str {
        "grid"
    }

    fn snapshot_keys(&self) -> &'static [&'static str] {
        &["grid_dist", "grid_refused", "grid_left", "grid_rattles", "grid_refusals", "grid_leads"]
    }

    /// `grid_dist`: metres from him to the nearest cattle grid's middle; `grid_refused`: his cob
    /// is refusing one now; `grid_left`: then, the metres from its nose to where it stops
    /// (under 0: past it); `grid_rattles`, `grid_refusals`, `grid_leads`: wheels heard on the
    /// bars, refusals and times led through the gate since the start.
    fn snapshot(&self, sim: &Sim, _story: &dyn StoryView) -> String {
        let him = sim.him();
        let d = self.grids.as_deref().unwrap_or(&[]).iter().map(|g| (g.at[0] - him.x).hypot(g.at[1] - him.z)).fold(f32::MAX, f32::min);
        let left = match (self.refusing, his_trap(sim)) {
            (Some(k), Some(c)) => self.grids.as_ref().and_then(|gs| gs.get(k)).and_then(|g| coming_at(g, nose(c), c.h, c.fwd())).map_or(0.0, |r| r.0),
            _ => 0.0,
        };
        format!(
            ",\"grid_dist\":{:.0},\"grid_refused\":{},\"grid_left\":{:.2},\"grid_rattles\":{},\"grid_refusals\":{},\"grid_leads\":{}",
            if d == f32::MAX { -1.0 } else { d },
            self.refusing.is_some(),
            left,
            self.rattles,
            self.refusals,
            self.leads
        )
    }

    fn hud(&mut self, _cx: &mut Cx, page: &mut Page) {
        let say = if self.refusing.is_some() && self.going == Going::No { "HE WON'T CROSS THE GRID: PULL UP AND HOLD SPACE TO WALK HIM THROUGH THE GATE" } else { "" };
        page.panel("grid").str("say", say).raw("hold", &format!("{:.2}", (self.held / HOLD).min(1.0)));
    }

    fn input(&mut self, cx: &mut Cx, inp: &mut Input) {
        let dt = (cx.sim.time - self.last_t).clamp(0.0, 0.1);
        self.last_t = cx.sim.time;
        if self.going != Going::No {
            // (in the dark nothing is asked of the trap, and he does not get down)
            (inp.fwd, inp.strafe, inp.sprint, inp.jump, inp.use_pressed, inp.fire) = (0.0, 0.0, false, true, false, false);
            return;
        }
        let was = self.refusing;
        self.refusing = None;
        if !compare::on(Rule::Grid) || cx.story().dip_black().is_some() {
            self.held = 0.0;
            return;
        }
        let Some(c) = his_trap(cx.sim) else {
            self.held = 0.0;
            return;
        };
        let (id, h, v, x, z) = (c.id, c.h, c.fwd(), c.x, c.z);
        let nose = nose(c);
        let grids = self.grids().to_vec();
        let Some((k, (left, toward))) = grids.iter().enumerate().find_map(|(k, g)| coming_at(g, nose, h, v).map(|r| (k, r))) else {
            self.held = 0.0;
            return;
        };
        // Space held by him (before the cob's own pulling up is put in it)
        let asked = inp.jump && inp.fwd.abs() < 0.1;
        if !refuse(left, toward, was == Some(k), inp) {
            self.held = 0.0;
            return;
        }
        self.refusing = Some(k);
        if was.is_none() {
            self.refusals += 1;
        }
        let g = grids[k];
        if left < 0.0 {
            // (at the line: he stops dead, backed along his way until his nose is on it)
            let cos = (-(h.sin() * g.face[0] + h.cos() * g.face[1]) * local(&g, nose).0.signum()).max(0.35);
            let d = -left / cos;
            cx.sim.cued().cue(Cue::Car(id, CarCue::Move { x: x - h.sin() * d, z: z - h.cos() * d }));
        }
        if !(asked && v.abs() < STOOD && left < 3.0) {
            self.held = 0.0;
            return;
        }
        self.held += dt;
        if self.held >= HOLD {
            if cx.dip(GATE_HOURS) {
                self.going = Going::Out(k, id, h);
            }
            self.held = 0.0;
        }
    }

    fn after_story(&mut self, cx: &mut Cx) {
        match (self.going, cx.story().dip_black()) {
            (Going::Out(k, id, h), Some(true)) => {
                if let (Some(g), Some(c)) = (self.grids.as_ref().and_then(|gs| gs.get(k)).copied(), cx.sim.car(id)) {
                    // beyond the far kerb, as far across the lane as it stood, facing on
                    let (along, across) = local(&g, [c.x, c.z]);
                    let to = -along.signum() * (g.half_len + BEYOND + c.kind.spec().len * 0.5);
                    let (x, z) = (g.at[0] + g.face[0] * to - g.face[1] * across, g.at[1] + g.face[1] * to + g.face[0] * across);
                    let mut sim = cx.sim.cued();
                    sim.cue(Cue::Car(id, CarCue::Park { x, z, h }));
                    sim.cue(Cue::CameraYaw(h));
                }
                self.leads += 1;
                self.refusing = None;
                self.going = Going::In;
            }
            // (the dip was cancelled: a scene jumped to)
            (Going::Out(..), None) | (Going::In, None) => self.going = Going::No,
            _ => {}
        }
        self.listen(cx.sim);
    }
}

/// The cob's nose: the front of the trap and its horse.
fn nose(c: &crate::sim::Car) -> P {
    let (x, z) = c.local(0.0, c.kind.spec().len * 0.5);
    [x, z]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid() -> Grid {
        Grid { at: [0.0, 0.0], face: [0.0, 1.0], half_len: 1.52, half_w: 2.8 }
    }

    /// Away from a grid, beside it, past it or turned from it, the cob is not coming at it and
    /// the keys are as they were; coming at it at a trot he is pulled up in time, and at the line
    /// no forward is left in the keys.
    #[test]
    fn the_cob_pulls_up_short_of_the_grid_and_nowhere_else() {
        let g = grid();
        // (heading 0 is +z: the grid's own way; coming from -z towards it)
        assert!(coming_at(&g, [0.0, -60.0], 0.0, 5.6).is_none(), "far off");
        assert!(coming_at(&g, [6.0, -5.0], 0.0, 5.6).is_none(), "beside it, off the lane");
        assert!(coming_at(&g, [0.0, 5.0], 0.0, 5.6).is_none(), "past it, going away");
        assert!(coming_at(&g, [0.0, -5.0], std::f32::consts::PI, 5.6).is_none(), "backing off it");
        assert!(coming_at(&g, [0.0, -5.0], std::f32::consts::FRAC_PI_2, 5.6).is_none(), "turned across the lane");
        let (left, v) = coming_at(&g, [0.0, -10.0], 0.0, 5.6).expect("coming at it");
        assert!((left - (10.0 - 1.52 - SHORT)).abs() < 1e-3 && (v - 5.6).abs() < 1e-3);
        // from the other side too
        let (left, _) = coming_at(&g, [0.5, 4.0], std::f32::consts::PI, 3.0).expect("coming at it from beyond");
        assert!((left - (4.0 - 1.52 - SHORT)).abs() < 1e-3);
        // far enough off, nothing is asked of the keys
        let mut inp = Input { fwd: 1.0, sprint: true, ..Default::default() };
        assert!(!refuse(20.0, 5.6, false, &mut inp));
        assert!(inp.fwd == 1.0 && inp.sprint && !inp.jump);
        // a canter at 11 m/s pulls up in ten metres and a bit: from there the reins are held in
        let mut inp = Input { fwd: 1.0, sprint: true, ..Default::default() };
        assert!(refuse(11.0, 11.2, false, &mut inp));
        assert!(inp.fwd == 0.0 && !inp.sprint && inp.jump);
        // stood at the line: no forward, backing off is his
        let mut inp = Input { fwd: 1.0, ..Default::default() };
        assert!(refuse(0.0, 0.0, false, &mut inp) && inp.fwd == 0.0 && !inp.jump);
        let mut inp = Input { fwd: -1.0, ..Default::default() };
        assert!(refuse(0.0, 0.0, false, &mut inp) && inp.fwd == -1.0);
        // once refusing, he is not let creep up on it from just outside where he pulled up
        let mut inp = Input { fwd: 1.0, ..Default::default() };
        assert!(!refuse(2.5, 0.0, false, &mut inp) && refuse(2.5, 0.0, true, &mut inp) && inp.fwd == 0.0);
    }

    /// The map has its cattle grid on Raven Howe Road, and the ride to the camp (`ride_on`'s
    /// way, the steered moor ride's) passes nowhere near it: nothing on that way is refused.
    #[test]
    fn the_ride_to_the_camp_does_not_cross_the_grid() {
        let gs = crate::town::grids();
        assert_eq!(gs.len(), 1, "one cattle grid on the map");
        let g = gs[0];
        assert!(g.half_w > 2.0 && g.half_w < 3.5, "the grid spans a lane: {:.2}", g.half_w);
        let (town, lane) = crate::ride_on::ways();
        let mut pts = crate::ride_on::line(&town);
        pts.extend(crate::ride_on::line(&lane));
        let near = pts.iter().map(|p| (p[0] - g.at[0]).hypot(p[1] - g.at[1])).fold(f32::MAX, f32::min);
        assert!(near > 30.0, "the moor ride's way passes {near:.0} m from the grid");
    }

    /// Each speed has its own rattle, a walk's slower than a trot's slower than a car's.
    #[test]
    fn the_rattle_goes_with_the_wheels_speed() {
        assert_eq!(rattle(1.2), "grid1");
        assert_eq!(rattle(5.6), "grid5");
        assert_eq!(rattle(13.0), "grid12");
        assert_eq!(rattle(40.0), "grid24");
    }
}
