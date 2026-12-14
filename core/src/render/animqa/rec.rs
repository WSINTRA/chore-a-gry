//! Playing a check's script on a fresh game and keeping every frame of it as drawn: the figure
//! measured (its points in the world, its joints' turns), the thing it rides or holds to (`Prop`),
//! what the simulation says of it, and the camera. Read only: the scene after all the posing.
use super::super::*;
use crate::app::App;
use crate::gfx::Camera;
use crate::sim::Known;

/// One step of a script, played on exact frames (60 a second).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Step {
    /// a game command (`app/commands.rs`, harness/docs)
    Cmd(&'static str),
    /// frames of the game
    Wait(f32),
    /// keys held from now (the game's bits, `js::K_*`), added to those held
    Down(u32),
    /// keys let go
    Up(u32),
    /// a key pressed once (`App::pressed`) and held a tenth of a second, as a person taps it
    Tap(u32),
    /// the mouse turning, pixels a second, from now (0 stops it)
    Mouse(f32),
    /// waits for a snapshot field (`field op value`, as harness/animq/page.mjs), at most `secs`;
    /// one that never comes is kept as a timeout and the script goes on
    Until(&'static str, &'static str, &'static str, f32),
    /// waits for a question of the game (`Probe`), at most `secs`
    UntilP(Probe, f32),
    /// names this frame for the measures
    Mark(&'static str),
    /// something done to the game that no command does (test-only, as `Sim::rig` allows)
    Rig(fn(&mut App)),
    /// from here the frames are kept (the first `Mark` is "begin")
    Begin,
}

/// A question of the game that a script can wait on, where no snapshot field answers it.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Probe {
    /// he is in or on a vehicle (`him().car`)
    Seated,
    /// he is on his feet (no vehicle, no ragdoll)
    Afoot,
    /// he is a ragdoll
    Ragdoll,
}

/// The figure measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Who {
    Player,
    /// the last person the harness's `ped` put down
    LastPed,
    /// the man he is squared up to (`fight::of(..).target`), whoever that is each frame
    Foe,
    /// the driver of the vehicle nearest him (a trap's or a car's figure)
    Driver,
    /// the rider of the nearest NPC mobility scooter
    ScooterRider,
    /// the lad riding the nearest scrambler with one on it
    MotoRider,
    /// nobody: an animal check
    Nobody,
}

/// What the figure rides, holds to or is measured against, drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Prop {
    None,
    /// the motorbike (`render/motos.rs`)
    Moto,
    /// his mobility scooter, or the nearest NPC one
    Scooter,
    /// the car he is in or nearest him
    Car,
    /// the trap he drives or nearest him, its horse
    Trap,
    /// the nearest loose horse (ridden or not)
    Horse,
    /// the nearest coursing dog and its hare
    Course,
    /// the nearest stray dog
    Stray,
    /// the nearest sheep
    Sheep,
}

/// The points of a figure, in the world, by `POINTS`' order.
pub(crate) const POINTS: [&str; 27] = [
    "pelvis", "chest", "neck", "head", "shoulder_l", "elbow_l", "wrist_l", "hip_l", "knee_l", "ankle_l", "heel_l", "ball_l", "toe_l", "shoulder_r", "elbow_r", "wrist_r", "hip_r",
    "knee_r", "ankle_r", "heel_r", "ball_r", "toe_r", "head_top", "hand_l", "hand_r", "sole_l", "sole_r",
];
pub(crate) const PELVIS: usize = 0;
pub(crate) const CHEST: usize = 1;
pub(crate) const NECK_P: usize = 2;
pub(crate) const HEAD: usize = 3;
pub(crate) const SHOULDER: [usize; 2] = [4, 13];
pub(crate) const ELBOW_P: [usize; 2] = [5, 14];
pub(crate) const WRIST: [usize; 2] = [6, 15];
pub(crate) const HIP: [usize; 2] = [7, 16];
pub(crate) const KNEE_P: [usize; 2] = [8, 17];
pub(crate) const ANKLE: [usize; 2] = [9, 18];
pub(crate) const HEEL: [usize; 2] = [10, 19];
pub(crate) const BALL: [usize; 2] = [11, 20];
pub(crate) const TOE: [usize; 2] = [12, 21];
/// the end of the shin's reach, under the ankle: what the legs are posed to put on a peg or a deck
pub(crate) const SOLE: [usize; 2] = [25, 26];

/// A figure as drawn in one frame.
#[derive(Clone, Debug)]
pub(crate) struct Fig {
    /// the root in the world
    pub(crate) root: V3,
    pub(crate) rot: UnitQuaternion<f32>,
    pub(crate) scale: f32,
    pub(crate) shown: bool,
    /// `POINTS`, in the world
    pub(crate) p: Vec<V3>,
    /// each joint's turn in its parent (`Render::drawn`'s names)
    pub(crate) joints: Vec<(&'static str, UnitQuaternion<f32>)>,
    /// the walkable surface under each sole point (heel, ball, toe; left then right)
    pub(crate) ground: [f32; 6],
    /// where posing meant each hand to be (the world) and how strongly
    pub(crate) goal: [(V3, f32); 2],
    /// a police truncheon in his hand, drawn: its butt and its tip in the world
    pub(crate) stick: Option<[V3; 2]>,
    /// the axis of his head and whatever is on it (a custodian helmet's crown), in the world:
    /// from the jaw to under the top of the crown (`measure::stick`)
    pub(crate) crown: [V3; 2],
}

/// The thing ridden or the animal, drawn: named points in the world, and its frame.
#[derive(Clone, Debug, Default)]
pub(crate) struct PropFig {
    pub(crate) at: V3,
    pub(crate) rot: UnitQuaternion<f32>,
    /// named points (grips, seat, pegs, wheels' contact, hooves ...), in the world
    pub(crate) pts: Vec<(&'static str, V3)>,
    /// the walkable surface under each point whose name starts with "foot" or "wheel"
    pub(crate) ground: Vec<(&'static str, f32)>,
    pub(crate) speed: f32,
    /// how far it is turned about its own forward axis (its lean), radians, right down positive
    pub(crate) roll: f32,
    pub(crate) yaw: f32,
}

impl PropFig {
    pub(crate) fn pt(&self, name: &str) -> Option<V3> {
        self.pts.iter().find(|p| p.0 == name).map(|p| p.1)
    }
}

/// One frame kept.
#[derive(Clone, Debug)]
pub(crate) struct Frame {
    pub(crate) k: usize,
    pub(crate) fig: Option<Fig>,
    pub(crate) prop: Option<PropFig>,
    /// what the simulation says of the figure: where (the player's or the person's), and
    /// whether he is seated, a ragdoll
    pub(crate) sim_at: V3,
    pub(crate) seated: bool,
    pub(crate) rag: bool,
    pub(crate) cam: Camera,
    /// the man he is closest to in a fight, drawn (`other`): the player's nearest man on his
    /// feet within 2.5 m, a man's the player; what the two-figure measures go by
    /// (`measure::clip`)
    pub(crate) other: Option<Fig>,
}

/// A script played: its frames, its marks (name, frame), the waits that never came.
pub(crate) struct Played {
    pub(crate) frames: Vec<Frame>,
    pub(crate) marks: Vec<(&'static str, usize)>,
    pub(crate) timeouts: Vec<String>,
    /// the figure's id, when it is a person's
    pub(crate) id: Option<u32>,
}

impl Played {
    pub(crate) fn mark(&self, name: &str) -> Option<usize> {
        self.marks.iter().find(|m| m.0 == name).map(|m| m.1)
    }
}

/// A snapshot field's value as text, from the game's snapshot (`"field":value`).
fn field(json: &str, name: &str) -> Option<String> {
    let key = format!("\"{name}\":");
    let at = json.find(&key)? + key.len();
    let rest = &json[at..];
    if let Some(s) = rest.strip_prefix('"') {
        return s.find('"').map(|e| s[..e].to_string());
    }
    let end = rest.find([',', '}']).unwrap_or(rest.len());
    Some(rest[..end].trim().to_string())
}

fn holds(json: &str, f: &str, op: &str, want: &str) -> bool {
    let Some(v) = field(json, f) else { return false };
    let (a, b) = (v.parse::<f64>(), want.parse::<f64>());
    match (op, a, b) {
        ("==", _, _) => v == want,
        ("!=", _, _) => v != want,
        (">", Ok(a), Ok(b)) => a > b,
        ("<", Ok(a), Ok(b)) => a < b,
        (">=", Ok(a), Ok(b)) => a >= b,
        ("<=", Ok(a), Ok(b)) => a <= b,
        ("~", _, _) => v.contains(want),
        _ => false,
    }
}

fn asks(a: &App, p: Probe) -> bool {
    let h = a.sim.posing().him;
    match p {
        Probe::Seated => h.car.is_some() && h.board.is_none(),
        Probe::Afoot => h.car.is_none() && h.board.is_none() && h.rag.is_none(),
        Probe::Ragdoll => h.rag.is_some(),
    }
}

/// The game for a check: fresh, fixed step, the heat off, him unhurt, late morning; and the
/// rules `ANIMQA_RULES_OFF` names (`stagger,apart`) off, to measure as before a change.
pub(crate) fn fresh() -> App {
    let mut a = App::new();
    a.fixed_step = true;
    for c in ["dev noheat 1", "dev god 1", "time 11"] {
        a.command(c);
    }
    for r in std::env::var("ANIMQA_RULES_OFF").unwrap_or_default().split(',').map(str::trim).filter(|r| !r.is_empty()) {
        a.command(&format!("rule {r} 0"));
    }
    a
}

/// Plays `setup` then `steps`, keeping every frame from `Begin` on, of `who` and `prop`.
pub(crate) fn play(a: &mut App, steps: &[Step], who: Who, prop: Prop) -> Played {
    let mut out = Played { frames: vec![], marks: vec![], timeouts: vec![], id: None };
    let (mut held, mut mouse, mut keeping) = (0u32, 0.0f32, false);
    let mut taps: Vec<(u32, u32)> = vec![];
    let mut k = 0usize;
    // (the prop followed: `props::read`)
    let mut lock: Option<u32> = None;
    let mut i = 0usize;
    // the step being waited on: frames left, or an `Until` with frames left
    let mut wait = 0u32;
    let mut until: Option<(Step, u32)> = None;
    loop {
        // the script's steps for this frame
        loop {
            if wait > 0 {
                wait -= 1;
                break;
            }
            if let Some((st, left)) = until {
                let ok = match st {
                    Step::Until(f, op, v, _) => holds(&a.snapshot_json(), f, op, v),
                    Step::UntilP(p, _) => asks(a, p),
                    _ => true,
                };
                if ok {
                    until = None;
                } else if left <= 1 {
                    out.timeouts.push(format!("{st:?}"));
                    until = None;
                } else {
                    until = Some((st, left - 1));
                    break;
                }
            }
            let Some(st) = steps.get(i).copied() else { break };
            i += 1;
            match st {
                Step::Cmd(c) => a.command(c),
                Step::Wait(s) => wait = (s * 60.0).round() as u32,
                Step::Down(b) => held |= b,
                Step::Up(b) => held &= !b,
                Step::Tap(b) => {
                    a.pressed |= b;
                    taps.push((b, 6));
                }
                Step::Mouse(px) => mouse = px,
                Step::Until(_, _, _, s) | Step::UntilP(_, s) => until = Some((st, (s * 60.0).round() as u32)),
                Step::Mark(m) => out.marks.push((m, out.frames.len())),
                Step::Rig(f) => f(a),
                Step::Begin => {
                    keeping = true;
                    out.marks.push(("begin", out.frames.len()));
                    if out.id.is_none() {
                        out.id = pick(a, who);
                    }
                }
            }
        }
        if i >= steps.len() && wait == 0 && until.is_none() {
            break;
        }
        let tapped = taps.iter().fold(0, |m, t| m | t.0);
        a.keys = held | tapped;
        for t in &mut taps {
            t.1 = t.1.saturating_sub(1);
        }
        taps.retain(|t| t.1 > 0);
        a.mdx = mouse / 60.0;
        a.frame(crate::app::FIXED_DT);
        if who == Who::Foe {
            let t = crate::fight::of(&a.sim).target;
            if t != 0 {
                out.id = Some(t);
            }
        }
        if keeping {
            if out.id.is_none() && !matches!(who, Who::Player | Who::Nobody) {
                out.id = pick(a, who);
            }
            out.frames.push(capture(a, k, who, out.id, prop, &mut lock));
            k += 1;
        }
    }
    a.keys = 0;
    a.mdx = 0.0;
    out
}

/// Who the figure is, when it is somebody else.
fn pick(a: &App, who: Who) -> Option<u32> {
    let p = a.sim.posing().him;
    let d = |x: f32, z: f32| (x - p.x).hypot(z - p.z);
    match who {
        Who::Driver => a.sim.posing().vehicles.iter().filter(|c| a.render.traps.get(&c.id).is_some_and(|t| t.driver.is_some()) || a.render.cars.get(&c.id).is_some_and(|g| g.driver.is_some())).min_by(|x, y| d(x.x, x.z).total_cmp(&d(y.x, y.z))).map(|c| c.id),
        Who::LastPed => a.last_ped,
        Who::ScooterRider => a.sim.people().iter().filter(|h| crate::sim::scooter::rides(h.look) && !h.dead && a.render.humans.contains_key(&h.id)).min_by(|x, y| d(x.x, x.z).total_cmp(&d(y.x, y.z))).map(|h| h.id),
        Who::MotoRider => a.render.motos.ids().into_iter().filter(|id| a.render.motos.seen(*id).is_some_and(|s| s.rider.is_some())).filter_map(|id| a.sim.cars().iter().find(|c| c.id == id).map(|c| (id, d(c.x, c.z)))).min_by(|x, y| x.1.total_cmp(&y.1)).map(|x| x.0),
        _ => None,
    }
}

/// The figure measured this frame, if it is drawn.
fn figure<'a>(a: &'a App, who: Who, id: Option<u32>) -> Option<&'a HumanGfx> {
    match who {
        Who::Player => Some(&a.render.player),
        Who::LastPed | Who::Foe => a.render.humans.get(&id?),
        Who::Driver => {
            let id = id?;
            a.render.traps.get(&id).and_then(|t| t.driver.as_ref()).or_else(|| a.render.cars.get(&id).and_then(|c| c.driver.as_ref()))
        }
        Who::ScooterRider => a.render.humans.get(&id?),
        Who::MotoRider => a.render.motos.seen(id?).and_then(|s| s.rider),
        Who::Nobody => None,
    }
}

/// The other man of a fight, for the two-figure measures: for the player the nearest man on
/// his feet within 2.5 m of him (in a crowd, whoever he is up against just then), for a man
/// the player.
fn other<'a>(a: &'a App, who: Who, id: Option<u32>) -> Option<&'a HumanGfx> {
    let him = a.sim.posing().him;
    match who {
        Who::Player => {
            let d = |h: &crate::sim::Human| (h.x - him.x).hypot(h.z - him.z);
            let h = a.sim.people().iter().filter(|h| !h.dead && h.rag.is_none() && d(h) < 2.5).min_by(|x, y| d(x).total_cmp(&d(y)))?;
            a.render.humans.get(&h.id)
        }
        Who::Foe | Who::LastPed if id.is_some() && him.rag.is_none() && him.car.is_none() => Some(&a.render.player),
        _ => None,
    }
}

/// A figure's points and joints in the world (as the probe reads them: `animq::figure`).
pub(crate) fn read_fig(scene: &Scene, g: &HumanGfx) -> Option<Fig> {
    let root = scene.get(g.root)?;
    let w = |h: H, local: V3| people::world_point(scene, h, g.root, local);
    let chest = g.trunk.as_ref().map(|t| t.back[3]);
    let mut p = vec![w(g.body, v3(0.0, HIP_Y, 0.0)), chest.map_or(w(g.body, v3(0.0, SHOULDER_Y, 0.0)), |h| w(h, V3::zeros())), g.head.map_or(w(g.body, v3(NECK.0, NECK.1, NECK.2)), |h| w(h, V3::zeros()))];
    // the middle of the head, 10 cm over the foot of the neck
    p.push(g.head.map_or(p[2] + v3(0.0, 0.1, 0.0), |h| w(h, v3(0.0, 0.1, 0.0))));
    let rs = |s: V3| root.pos + root.rot * (root.scale.component_mul(&s));
    let soles = people::soles(scene, g);
    for k in 0..2 {
        p.push(w(g.arm[k], V3::zeros()));
        p.push(w(g.fore[k], V3::zeros()));
        p.push(w(g.fore[k], v3(0.0, -HAND, 0.0)));
        p.push(w(g.leg[k], V3::zeros()));
        p.push(w(g.shin[k], V3::zeros()));
        p.push(match &g.trunk {
            Some(t) => w(t.foot[k], V3::zeros()),
            None => w(g.shin[k], v3(0.0, -FOOT + 0.07, 0.0)),
        });
        for s in soles[k] {
            p.push(rs(s));
        }
    }
    p.push(g.head.map_or(p[3] + v3(0.0, 0.12, 0.0), |h| w(h, v3(0.0, 0.22, 0.0))));
    // the middle of each hand, 8 cm on from the wrist
    for k in 0..2 {
        p.push(w(g.fore[k], v3(0.0, -HAND - 0.08, 0.0)));
    }
    for k in 0..2 {
        p.push(w(g.shin[k], v3(0.0, -FOOT, 0.0)));
    }
    let gr = |q: V3| footing::at(q.x, q.z, Asker::Feet, Hint::NONE).y;
    let ground = [gr(p[HEEL[0]]), gr(p[BALL[0]]), gr(p[TOE[0]]), gr(p[HEEL[1]]), gr(p[BALL[1]]), gr(p[TOE[1]])];
    let q = |h: H| scene.get(h).map_or(UnitQuaternion::identity(), |n| n.rot);
    let mut joints = vec![("pelvis", q(g.body))];
    const SIDE: [[&str; 7]; 2] = [["thigh_l", "shin_l", "upper_l", "fore_l", "foot_l", "toe_l", "clav_l"], ["thigh_r", "shin_r", "upper_r", "fore_r", "foot_r", "toe_r", "clav_r"]];
    for k in 0..2 {
        joints.extend([(SIDE[k][0], q(g.leg[k])), (SIDE[k][1], q(g.shin[k])), (SIDE[k][2], q(g.arm[k])), (SIDE[k][3], q(g.fore[k]))]);
        if let Some(t) = &g.trunk {
            joints.extend([(SIDE[k][4], q(t.foot[k])), (SIDE[k][5], q(t.toe[k])), (SIDE[k][6], q(t.clav[k]))]);
        }
    }
    if let Some(t) = &g.trunk {
        joints.extend(people::BACK.iter().zip(t.back).map(|(n, h)| (*n, q(h))));
    }
    if let Some(h) = g.head {
        joints.push(("head", q(h)));
    }
    let goal = std::array::from_fn(|k| (rs(g.hands_at.goal[k].0), g.hands_at.goal[k].1));
    // (the truncheon's shaft runs from its butt by the heel of the hand to its tip, along -y of
    // its node: `models::weapon_geo`)
    let stick = g.guns.iter().find(|(w, h)| *w == crate::models::TRUNCHEON && scene.get(*h).is_some_and(|n| n.visible)).map(|(_, h)| [w(*h, v3(0.0, 0.05, 0.0)), w(*h, v3(0.0, -0.342, 0.0))]);
    let crown = match g.head {
        Some(h) => [w(h, v3(0.0, 0.08, 0.0)), w(h, v3(0.0, 0.21, 0.0))],
        None => [p[HEAD] - v3(0.0, 0.02, 0.0), p[HEAD] + v3(0.0, 0.11, 0.0)],
    };
    Some(Fig { root: root.pos, rot: root.rot, scale: root.scale.x, shown: root.visible, p, joints, ground, goal, stick, crown })
}

fn capture(a: &App, k: usize, who: Who, id: Option<u32>, prop: Prop, lock: &mut Option<u32>) -> Frame {
    let fig = figure(a, who, id).and_then(|g| read_fig(&a.scene, g));
    let him = a.sim.posing().him;
    let (sim_at, seated, rag) = match who {
        Who::Player => (v3(him.x, him.y, him.z), him.car.is_some() || him.board.is_some(), him.rag.is_some()),
        Who::LastPed | Who::Foe => match a.sim.people().iter().find(|h| Some(h.id) == id) {
            Some(h) => (v3(h.x, h.y, h.z), false, h.rag.is_some()),
            None => (V3::zeros(), false, false),
        },
        _ => (V3::zeros(), false, false),
    };
    let prop = super::props::read(a, prop, id, lock);
    let other = other(a, who, id).and_then(|g| read_fig(&a.scene, g));
    Frame { k, fig, prop, sim_at, seated, rag, cam: a.camera(), other }
}
