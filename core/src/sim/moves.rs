//! MOVES: the player's moveset on foot: a sprint that runs on stamina, a jump well above a
//! person's (onto a garden wall, a car, a shed, and along them), and dodge rolls left, right and
//! forward. This is the simulation (where he is, how fast, what he stands on); `render/moves.rs`
//! poses his body for it over the walk cycle. `Sim::update_player` hands him here once he is on
//! foot and not getting into anything.
//!
//! Keys (`app.rs`, `executor-wasm/main.js`): Shift sprint, Space jump, Z roll: left with A held,
//! right with D held, forward otherwise (or a quick double tap of A / D). Left and right are the
//! camera's. (Q, C, V, G are the boxing's, R and N the radio's.)
use crate::footing::{self, Asker, Hint};
use super::*;

/// Ground speeds, m/s: walking pace (the old run), a sprint while there is breath, and the
/// sprint once he is blown.
pub const WALK: f32 = 4.2;
pub(crate) const SPRINT: f32 = 8.6;
/// How fast he walks with a bale in his arms, m/s.
pub(crate) const CARRY_V: f32 = 1.45;
pub(crate) const BLOWN: f32 = 6.0;
/// Seconds of flat-out sprint on a full bar, and seconds to fill it again from empty.
pub(crate) const STAMINA_S: f32 = 5.5;
pub(crate) const RECOVER_S: f32 = 3.2;
/// Below this he is blown until he has this much back.
pub(crate) const UNBLOWN: f32 = 0.35;
pub(crate) const GRAVITY: f32 = 18.0;
/// Height of the feet above where he took off at the top of a jump, metres: from a stand and
/// from a full sprint (in between by speed).
pub(crate) const JUMP_STAND: f32 = 2.2;
pub(crate) const JUMP_SPRINT: f32 = 2.9;
/// The crouch before he leaves the ground.
pub const CROUCH_T: f32 = 0.12;
/// How fast he creeps, crouched (m/s).
const CROUCH_V: f32 = 1.9;
/// Horizontal pull he has in the air, m/s².
pub(crate) const AIR_ACCEL: f32 = 5.0;
/// A dodge roll: how long, how fast it starts (it slows to about half), and for how much of it
/// he is hard to hit.
pub const ROLL_T: f32 = 0.62;
pub(crate) const ROLL_V: f32 = 7.6;
pub(crate) const ROLL_DODGE_T: f32 = 0.45;
/// ROLLRISE (the rule `rollrise`): a dodge roll gathers its speed from what he was doing over
/// this long, eased, rather than being at it on its first frame; the rest of it goes that much
/// quicker (`Moves::roll_gain`), so that it covers as much ground in the same time.
const ROLL_LAUNCH_T: f32 = 0.12;
/// Chance of a shot finding him while the dodge lasts, as a fraction of the usual.
pub(crate) const ROLL_HIT: f32 = 0.2;
/// Rolling out of a hard landing.
pub const ROLLOUT_T: f32 = 0.6;
/// Landing speeds, m/s: from this he rolls out of it (from this at a run), and from this he goes
/// down in a heap (a drop of about 7.5 m).
pub(crate) const ROLLOUT_IMPACT: f32 = 10.5;
pub(crate) const ROLLOUT_IMPACT_RUN: f32 = 8.0;
pub(crate) const FALL_RAGDOLL: f32 = 16.5;
/// How high a top he steps up onto without jumping, and how far he steps down without falling.
pub const STEP: f32 = 0.25;
const SNAP_DOWN: f32 = 0.35;
const RADIUS: f32 = 0.38;
/// How far past the edge of a wall or roof his feet still find it.
const FOOTING: f32 = footing::FOOT;
/// In the air against something whose top is up to this far above his feet, he gets up onto it.
pub(crate) const MANTLE: f32 = 0.6;
/// Water deeper than this over the bottom and he swims; his feet hang this far under the surface;
/// his speed in it as a share of what it is on land.
pub(crate) const SWIM_DEPTH: f32 = 1.25;
pub(crate) const FLOAT: f32 = 1.3;
pub(crate) const SWIM: f32 = 0.42;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Move {
    #[default]
    Ground,
    /// The crouch before a jump.
    Crouch,
    Air,
    /// Absorbing a landing.
    Land,
    /// A dodge roll (`Moves::side`: -1 his left, 1 his right, 0 forward).
    Roll,
    /// A forward roll out of a hard or fast landing.
    RollOut,
    /// MANTLE: getting up onto a wall or a car's roof (`Moves::climb`, `sim/mantle.rs`).
    Climb,
}

impl Move {
    pub fn name(self) -> &'static str {
        match self {
            Move::Ground => "ground",
            Move::Crouch => "crouch",
            Move::Air => "air",
            Move::Land => "land",
            Move::Roll => "roll",
            Move::RollOut => "rollout",
            Move::Climb => "climb",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Moves {
    pub(crate) state: Move,
    /// Seconds in the present state.
    pub(crate) t: f32,
    /// Ground velocity he is carrying, m/s.
    pub(crate) vx: f32,
    pub(crate) vz: f32,
    /// Breath for sprinting, 0..1, and whether he has run it out.
    pub(crate) stamina: f32,
    pub(crate) blown: bool,
    pub(crate) sprinting: bool,
    rest: f32,
    /// A roll: the world direction it goes, which way that is for him (-1 left, 1 right, 0
    /// ahead), and the run-up velocity it carries on with.
    pub(crate) rdx: f32,
    pub(crate) rdz: f32,
    pub(crate) side: f32,
    carry: (f32, f32),
    roll_from: (f32, f32),
    /// ROLLRISE: his ground velocity as the roll began, and how much quicker than the roll's
    /// own the rest of it goes to make up what the launch from that velocity gives away.
    launch: (f32, f32),
    roll_gain: f32,
    /// Metres the last roll covered.
    pub(crate) roll_dist: f32,
    /// The jump: where he took off, the highest the feet got, and the last one's peak above
    /// the take-off; whether it was from a sprint.
    pub(crate) takeoff_y: f32,
    pub(crate) peak_y: f32,
    pub(crate) last_peak: f32,
    /// How hard the last landing was, 0..1 (1 = a roll-out), and how it went.
    pub(crate) impact: f32,
    pub(crate) last_land: &'static str,
    /// What he stands on: 0 the ground, 1 the top of something built (a wall, a shed), 2 a vehicle.
    pub(crate) on: u8,
    pub(crate) on_car: Option<u32>,
    /// How much of a sprint he is in, 0..1, smoothed (for the camera and the body).
    pub(crate) sprint_k: f32,
    /// Field of view as a multiple of the usual, smoothed (the kick of a sprint).
    pub(crate) fov: f32,
    jump_latch: bool,
    /// STEALTH: crouched (C), sneaking along low and quiet (`stealth.rs`).
    pub(crate) crouch: bool,
    /// In water too deep to stand in: swimming, head and shoulders out.
    pub(crate) swim: bool,
    /// Double taps of A and D: seconds since each was last let go, and whether it is down.
    tap: [f32; 2],
    held: [bool; 2],
    last_t: f32,
    last_xz: (f32, f32),
    /// How fast he is turning to face the way he goes, radians a second, left positive
    /// (`turn_to`): 0 while he aims, fights, rolls or is in the air.
    pub(crate) turn: f32,
    /// A turn to face the way he goes that is under way: the heading it is to, and his heading
    /// as the last step of it left it (anything else that turns him ends it). A sharp turn takes
    /// a third of a second now: the keys let go part way, he finishes it.
    facing: Option<(f32, f32)>,
    /// MANTLE: the climb up onto a top under way (`Move::Climb`).
    pub(crate) climb: Option<super::mantle::Mantle>,
}

/// The fastest his whole body turns to face the way he is going, radians a second (520
/// degrees: twice what a person does, a game's pace), and how quickly it gets up to that
/// (in a twelfth of a second: it sets off at a quarter of its pace, not all of it).
pub(crate) const TURN_MAX: f32 = 9.1;
const TURN_ACC: f32 = 105.0;
/// How quickly what is left of a turn dies away (the share of it a second): the rate his heading
/// always followed the keys at, and still does through anything gentler than a sharp turn.
const TURN_K: f32 = 12.0;

/// His heading turned towards `to` for a step, at a body's pace (`rate`: how fast it was
/// turning, kept for the next step). The step is the old follow's (a share of what is left to
/// turn, `lerp_angle(heading, to, 12 dt)`), held to `TURN_MAX` and to gathering or losing speed
/// no faster than `TURN_ACC`: so steering round a bend or in a circle, where neither binds, is
/// the old follow to the bit, and only a sharp turn (which that made at up to 2,000 degrees a
/// second, from its first frame) is slowed: it gathers speed over a twelfth of a second, turns
/// at 520 degrees a second and arrives as it always did. With the rule off (`compare::Rule::Turn`)
/// it is the old follow throughout.
fn turn_to(heading: f32, to: f32, rate: &mut f32, dt: f32) -> f32 {
    let left = wrap_angle(to - heading);
    let mut step = left * (TURN_K * dt).clamp(0.0, 1.0);
    if crate::compare::on(crate::compare::Rule::Turn) {
        let (was, most) = (*rate * dt, TURN_ACC * dt * dt);
        step = step.clamp(-TURN_MAX * dt, TURN_MAX * dt).clamp(was - most, was + most);
        // (never away from where it is going, nor past it)
        step = if step * left <= 0.0 { 0.0 } else { step.clamp(-left.abs(), left.abs()) };
    }
    *rate = step / dt.max(1e-4);
    heading + step
}

impl Default for Moves {
    fn default() -> Self {
        Moves {
            state: Move::Ground,
            t: 0.0,
            vx: 0.0,
            vz: 0.0,
            stamina: 1.0,
            blown: false,
            sprinting: false,
            rest: 0.0,
            rdx: 0.0,
            rdz: 1.0,
            side: 0.0,
            carry: (0.0, 0.0),
            roll_from: (0.0, 0.0),
            launch: (0.0, 0.0),
            roll_gain: 1.0,
            roll_dist: 0.0,
            takeoff_y: 0.0,
            peak_y: 0.0,
            last_peak: 0.0,
            impact: 0.0,
            last_land: "",
            on: 0,
            on_car: None,
            sprint_k: 0.0,
            fov: 1.0,
            jump_latch: false,
            crouch: false,
            swim: false,
            tap: [9.0; 2],
            held: [false; 2],
            last_t: -1.0,
            last_xz: (0.0, 0.0),
            turn: 0.0,
            facing: None,
            climb: None,
        }
    }
}

impl Moves {
    /// In the part of a roll that shots tend to miss.
    pub(crate) fn dodging(&self) -> bool {
        self.state == Move::Roll && self.t < ROLL_DODGE_T
    }
}

/// Peak height of a jump taken at a ground speed.
pub(crate) fn jump_peak(speed: f32) -> f32 {
    JUMP_STAND + (JUMP_SPRINT - JUMP_STAND) * (speed / SPRINT).clamp(0.0, 1.0)
}

/// Chance of a shot hitting him, as a fraction of the usual (`Sim::cop_shoot`).
pub fn hit_scale(m: &Moves) -> f32 {
    if m.dodging() {
        ROLL_HIT
    } else {
        1.0
    }
}

/// The parts of a vehicle one can stand on, in its own frame: (back, front, top above the road).
/// The roof over the cabin and the lower bonnet ahead of it (a van and the carrier are nearly all
/// cabin).
fn car_tops(c: &Car) -> [(f32, f32, f32); 2] {
    let sp = c.kind.spec();
    let h = crate::meshgen::car_info(c.kind as usize).map_or(0.84 + sp.h, |i| i.height);
    let half = sp.len * 0.5;
    let (split, bonnet) = match c.kind {
        CarKind::Van | CarKind::Swat => (0.36, 0.62),
        CarKind::Jeep => (0.2, 0.62),
        _ => (0.16, 0.68),
    };
    let at = sp.len * split;
    [(-half, at, h), (at, half, h * bonnet)]
}

/// The player is up on a vehicle or over its lowest part, so the shove that keeps people out of
/// vehicles leaves him to `keep_out_of_cars` (`Sim::humans_vs_cars`).
pub fn over_car(feet: f32, c: &Car) -> bool {
    if c.is_trap() {
        return false;
    }
    let low = car_tops(c)[1].2;
    feet >= c.y() + low - 0.15
}

/// Where the keys steer him this step (`Sim::foot`).
struct Steer {
    /// The way forward is: sin and cos of its yaw.
    sy: f32,
    cy: f32,
    /// The way the keys ask for, unit length when `moving`.
    mx: f32,
    mz: f32,
    moving: bool,
    /// How far over the stick is pushed, 0..1: a controller's left stick part way walks him
    /// slower (the keys always give 1).
    push: f32,
    /// What water slows him to.
    wade: f32,
}

impl Steer {
    fn new(fy: f32, inp: &Input, p: &Player) -> Steer {
        let (sy, cy) = (fy.sin(), fy.cos());
        // forward = (sy, cy), right = (-cy, sy)
        let mut mx = sy * inp.fwd - cy * inp.strafe;
        let mut mz = cy * inp.fwd + sy * inp.strafe;
        let l = mx.hypot(mz);
        if l > 0.01 {
            mx /= l;
            mz /= l;
        }
        let moving = l > 0.01;
        let push = l.min(1.0);
        let wade = if p.moves.swim { SWIM } else if p.x > SHORE && footing::at(p.x, p.z, Asker::Walker, Hint::at(p.y)).kind != footing::Kind::Pier { 0.55 } else { 1.0 };
        Steer { sy, cy, mx, mz, moving, push, wade }
    }
}

/// Stamina, and the ground velocity he wants: walk, sprint or blown, slowed by water, his
/// stance in a fight and a crouch.
fn pace(m: &mut Moves, inp: &Input, st: &Steer, box_top: f32, hs: f32, dt: f32) -> (f32, f32) {
    let moving = st.moving;
    m.sprinting = inp.sprint && moving && matches!(m.state, Move::Ground | Move::Land | Move::Crouch) && inp.fwd >= 0.0 || inp.sprint && moving && m.state == Move::Air && m.sprinting;
    if m.sprinting && hs > WALK + 0.5 {
        m.stamina = (m.stamina - dt / STAMINA_S).max(0.0);
        m.rest = 0.0;
        if m.stamina <= 0.0 {
            m.blown = true;
        }
    } else {
        m.rest += dt;
        if m.rest > 0.8 {
            m.stamina = (m.stamina + dt / RECOVER_S).min(1.0);
        }
    }
    if m.blown && m.stamina >= UNBLOWN {
        m.blown = false;
    }
    let top = if m.sprinting { if m.blown { BLOWN } else { SPRINT } } else { WALK * st.push } * st.wade;
    let top = top.min(box_top);
    // STEALTH: crouched he creeps
    let top = if m.crouch && !m.sprinting { top.min(CROUCH_V) } else { top };
    if moving { (st.mx * top, st.mz * top) } else { (0.0, 0.0) }
}

/// On the ground, a roll or a jump begins (or a blast throws him up). Returns its sound.
fn start_move(p: &mut Player, roll: u8, jump_now: bool, hs: f32, st: &Steer) -> Option<(&'static str, f32)> {
    let mut sound = None;
    let m = &mut p.moves;
    let grounded = matches!(m.state, Move::Ground | Move::Land);
    if grounded && roll != 0 {
        // left and right are the camera's; ahead is where he is going (or facing)
        let (sy, cy) = (st.sy, st.cy);
        let (dx, dz, want_side) = if roll & 1 != 0 {
            (cy, -sy, -1.0)
        } else if roll & 2 != 0 {
            (-cy, sy, 1.0)
        } else if hs > 1.0 {
            (m.vx / hs, m.vz / hs, 0.0)
        } else {
            (p.heading.sin(), p.heading.cos(), 0.0)
        };
        // across his heading it is a side roll; along it (he faces the camera, or runs
        // towards it) he turns into it and rolls forward
        let (hx, hz) = (p.heading.sin(), p.heading.cos());
        let along = dx * hx + dz * hz;
        let across = dx * hz - dz * hx; // > 0: to his left
        let side = if want_side == 0.0 || along.abs() > 0.75 {
            if along < -0.75 || want_side == 0.0 || along > 0.75 {
                p.heading = dx.atan2(dz);
            }
            0.0
        } else if across > 0.0 {
            -1.0
        } else {
            1.0
        };
        // he keeps most of the way he was going along his heading
        let (fx, fz) = (p.heading.sin(), p.heading.cos());
        let fwd_v = (m.vx * fx + m.vz * fz).max(0.0) * if side == 0.0 { 0.0 } else { 0.7 };
        m.carry = (fx * fwd_v, fz * fwd_v);
        m.state = Move::Roll;
        m.t = 0.0;
        m.side = side;
        m.rdx = dx;
        m.rdz = dz;
        m.roll_from = (p.x, p.z);
        m.stamina = (m.stamina - 0.12).max(0.0);
        sound = Some(("roll", 0.8));
        if side == 0.0 {
            // a forward roll goes at least as fast as he was running
            m.carry = (0.0, 0.0);
            let v = hs.max(ROLL_V);
            m.rdx *= v / ROLL_V;
            m.rdz *= v / ROLL_V;
        }
        m.launch = (m.vx, m.vz);
        m.roll_gain = roll_gain(m);
    } else if grounded && (jump_now || p.vy > 0.5) && (m.state == Move::Ground || m.t > 0.05 || p.vy > 0.5) {
        if p.vy > 0.5 {
            // thrown up (a blast): straight into the air
            m.state = Move::Air;
            m.takeoff_y = p.y;
            m.peak_y = p.y;
        } else {
            m.state = Move::Crouch;
        }
        m.t = 0.0;
    }
    sound
}

/// A dodge roll's own ground velocity `t` seconds into it: fast at first, slowing to about half,
/// with the run-up it carries on with.
fn roll_own(m: &Moves, t: f32) -> (f32, f32) {
    let u = (t / ROLL_T).min(1.0);
    let s = ROLL_V * (1.0 - 0.55 * u);
    let carry = 1.0 - 0.5 * u;
    (m.rdx * s + m.carry.0 * carry, m.rdz * s + m.carry.1 * carry)
}

/// How far into gathering the roll's speed from his launch velocity (ROLLRISE), 0..1: eased
/// both ends (1 at once with the rule off).
fn roll_launch(t: f32) -> f32 {
    if !crate::compare::on(crate::compare::Rule::Rollrise) {
        return 1.0;
    }
    let u = (t / ROLL_LAUNCH_T).clamp(0.0, 1.0);
    u * u * u * (u * (u * 6.0 - 15.0) + 10.0)
}

/// A dodge roll's ground velocity `t` seconds into it: from his launch velocity into the roll's
/// own (`roll_gain` times it) over `ROLL_LAUNCH_T`.
fn roll_velocity(m: &Moves, t: f32) -> (f32, f32) {
    let (k, (ox, oz)) = (roll_launch(t), roll_own(m, t));
    let g = m.roll_gain;
    (m.launch.0 + (ox * g - m.launch.0) * k, m.launch.1 + (oz * g - m.launch.1) * k)
}

/// How much quicker than its own the roll goes (`Moves::roll_gain`), so that from his launch
/// velocity it covers as much ground along its way as the roll at its own speed from the first
/// frame: the distance along the roll's line, summed over its time a frame at a time.
fn roll_gain(m: &Moves) -> f32 {
    const N: usize = 120;
    let dt = ROLL_T / N as f32;
    let (own, mut want, mut launch, mut ramped) = (roll_own(m, 0.0), 0.0, 0.0, 0.0);
    let n = own.0.hypot(own.1).max(1e-3);
    let along = |v: (f32, f32)| (v.0 * own.0 + v.1 * own.1) / n;
    for i in 0..N {
        let t = (i as f32 + 0.5) * dt;
        let (k, o) = (roll_launch(t), along(roll_own(m, t)));
        want += o * dt;
        launch += along(m.launch) * (1.0 - k) * dt;
        ramped += o * k * dt;
    }
    if ramped > 1e-3 {
        ((want - launch) / ramped).clamp(1.0, 1.6)
    } else {
        1.0
    }
}

/// His ground velocity in the state he is in, and the state's end. `want`: the velocity the keys
/// ask for. Returns a sound (the jump's).
fn move_state(p: &mut Player, want: (f32, f32), hs: f32, st: &Steer, dt: f32) -> Option<(&'static str, f32)> {
    let mut sound = None;
    let (wx, wz) = want;
    let (mx, mz, moving, wade) = (st.mx, st.mz, st.moving, st.wade);
    let m = &mut p.moves;
    match m.state {
        Move::Ground | Move::Land => {
            // he gathers speed with some weight to it, and stops a little quicker
            let land = if m.state == Move::Land { (m.t / (0.10 + 0.22 * m.impact)).min(1.0) } else { 1.0 };
            let (tx, tz) = (wx * (0.35 + 0.65 * land), wz * (0.35 + 0.65 * land));
            let speeding = tx.hypot(tz) > hs;
            let a = if speeding { 20.0 + 10.0 * (1.0 - hs / SPRINT).max(0.0) } else { 26.0 };
            let (dx, dz) = (tx - m.vx, tz - m.vz);
            let d = dx.hypot(dz);
            let k = (a * dt / d.max(1e-5)).min(1.0);
            m.vx += dx * k;
            m.vz += dz * k;
            if m.state == Move::Land && land >= 1.0 {
                m.state = Move::Ground;
                m.t = 0.0;
            }
        }
        Move::Crouch => {
            // gathering himself: the run carries him on
            let k = (-0.8 * dt).exp();
            m.vx *= k;
            m.vz *= k;
            if m.t >= CROUCH_T {
                let peak = jump_peak(hs / wade);
                p.vy = (2.0 * GRAVITY * peak).sqrt() * wade.sqrt();
                m.state = Move::Air;
                m.t = 0.0;
                m.takeoff_y = p.y;
                m.peak_y = p.y;
                m.stamina = (m.stamina - 0.06).max(0.0);
                sound = Some(("jump", 0.9));
            }
        }
        Move::Air => {
            // a little steering, never more than he took off with (or a walk); letting go of
            // the keys or of Shift does not slow him
            let cap = hs.max(WALK);
            let (wx, wz) = (mx * cap, mz * cap);
            let (dx, dz) = (wx - m.vx, wz - m.vz);
            let d = dx.hypot(dz);
            if moving && d > 1e-4 {
                let k = (AIR_ACCEL * dt / d).min(1.0);
                m.vx += dx * k;
                m.vz += dz * k;
                let s = m.vx.hypot(m.vz);
                if s > cap {
                    m.vx *= cap / s;
                    m.vz *= cap / s;
                }
            }
        }
        Move::Roll => {
            (m.vx, m.vz) = roll_velocity(m, m.t);
            if m.t >= ROLL_T {
                m.roll_dist = (p.x - m.roll_from.0).hypot(p.z - m.roll_from.1);
                m.state = Move::Ground;
                m.t = 0.0;
                // up and straight into a run if a direction is held
                if moving {
                    let keep = m.vx.hypot(m.vz).max(WALK);
                    m.vx = mx * keep;
                    m.vz = mz * keep;
                }
            }
        }
        Move::Climb => {
            // MANTLE: the climb carries him (`foot_climb`); the keys do not
            m.vx = 0.0;
            m.vz = 0.0;
        }
        Move::RollOut => {
            let k = (-1.2 * dt).exp();
            m.vx *= k;
            m.vz *= k;
            if m.t >= ROLLOUT_T {
                m.state = Move::Ground;
                m.t = 0.0;
            }
        }
    }
    sound
}

/// He comes down out of the air at `impact` m/s onto `foot`: a landing, a roll out of a hard one,
/// or a fall that puts him down (returned).
fn land(p: &mut Player, impact: f32, foot: (f32, u8, Option<u32>), sound: &mut Option<(&'static str, f32)>) -> Option<f32> {
    let mut fall = None;
    let m = &mut p.moves;
    m.last_peak = m.peak_y - m.takeoff_y;
    let hs = m.vx.hypot(m.vz);
    if impact >= FALL_RAGDOLL {
        fall = Some(impact);
        m.last_land = "fall";
    } else if impact >= ROLLOUT_IMPACT || impact >= ROLLOUT_IMPACT_RUN && hs > 6.0 {
        m.state = Move::RollOut;
        m.t = 0.0;
        m.impact = 1.0;
        m.side = 0.0;
        m.last_land = "rollout";
        if hs > 1.0 {
            p.heading = m.vx.atan2(m.vz);
        } else {
            m.vx = p.heading.sin() * 3.5;
            m.vz = p.heading.cos() * 3.5;
        }
        m.vx *= 0.85;
        m.vz *= 0.85;
        *sound = Some(("land", 1.0));
    } else {
        m.impact = (impact / ROLLOUT_IMPACT).clamp(0.0, 1.0);
        let keep = 1.0 - 0.35 * m.impact;
        m.vx *= keep;
        m.vz *= keep;
        m.state = Move::Land;
        m.t = 0.0;
        m.last_land = "land";
        *sound = Some(("land", 0.4 + 0.5 * m.impact));
    }
    m.on = foot.1;
    m.on_car = foot.2;
    fall
}

/// In water too deep to stand in he swims, head and shoulders out; at the foot of a quay's
/// ladder he climbs out (`docks::LADDERS`); where the bottom shelves he walks out. Returns
/// whether he has just gone in.
fn swim(p: &mut Player, x: f32, z: f32, foot_y: f32, y: &mut f32, vy: &mut f32) -> bool {
    let mut splash = false;
    let m = &mut p.moves;
    match crate::roads::ground::water_y(x, z).filter(|w| *w - foot_y > SWIM_DEPTH) {
        Some(w) => {
            let float = w - FLOAT;
            if *y <= float + 0.05 || m.swim {
                splash = !m.swim;
                *y = float;
                *vy = 0.0;
                m.state = Move::Ground;
                m.swim = true;
                m.crouch = false;
                m.on = 0;
                m.on_car = None;
                if let Some((lx, lz)) = crate::docks::ladder_top(x, z) {
                    // he goes up it onto the quay
                    if (lx - x) * m.vx + (lz - z) * m.vz > 0.0 {
                        p.x = lx;
                        p.z = lz;
                        *y = footing::at(lx, lz, Asker::Walker, Hint::NONE).y;
                        m.swim = false;
                        m.vx = 0.0;
                        m.vz = 0.0;
                    }
                }
            }
        }
        None => m.swim = false,
    }
    splash
}

impl Sim {
    /// The highest thing he can stand on at a point no higher than `reach`: what the map has
    /// there for a climber (`footing::at`: the ground or the pier's deck, the top of a wall,
    /// shed or flat roof, a tread of the spire's stair, a bridge's deck), or a vehicle. (height,
    /// what: 0 ground 1 built 2 vehicle, the vehicle)
    pub(crate) fn footing(&self, x: f32, z: f32, reach: f32) -> (f32, u8, Option<u32>) {
        let f = footing::at(x, z, Asker::Climber(&self.world), Hint::reach(reach));
        let mut best = (f.y, u8::from(f.level == footing::Level::Upper), None);
        for c in &self.cars {
            if c.is_trap() || (c.x - x).abs() > 4.0 || (c.z - z).abs() > 4.0 {
                continue;
            }
            let (r, f) = c.to_local(x, z);
            let hw = c.kind.spec().w * 0.5 + FOOTING * 0.5;
            if r.abs() > hw {
                continue;
            }
            let base = c.y();
            for (f0, f1, top) in car_tops(c) {
                let y = base + top;
                if f > f0 - FOOTING * 0.5 && f < f1 + FOOTING * 0.5 && y <= reach && y > best.0 {
                    best = (y, 2, Some(c.id));
                }
            }
        }
        best
    }

    /// Pushes him out of the parts of vehicles that stand above his feet (the cabin when he is on
    /// a bonnet, the side of a car he jumps at). On the ground `humans_vs_cars` does this.
    fn keep_out_of_cars(&mut self) {
        let p = &mut self.player;
        for c in &self.cars {
            if c.is_trap() || (c.x - p.x).abs() > 5.0 || (c.z - p.z).abs() > 5.0 || !over_car(p.y, c) && p.y < ground_y(p.x, p.z) + 0.3 {
                continue;
            }
            let base = c.y();
            let hw = c.kind.spec().w * 0.5;
            for (f0, f1, top) in car_tops(c) {
                if base + top <= p.y + STEP {
                    continue;
                }
                let (r, f) = c.to_local(p.x, p.z);
                let (qr, qf) = (r.clamp(-hw, hw), f.clamp(f0, f1));
                let (dr, df) = (r - qr, f - qf);
                let d = dr.hypot(df);
                if d >= RADIUS {
                    continue;
                }
                // inside: out the nearest face
                let (nr, nf) = if d > 1e-4 {
                    (qr + dr / d * RADIUS, qf + df / d * RADIUS)
                } else {
                    let pens = [(hw - r, 0), (r + hw, 1), (f1 - f, 2), (f - f0, 3)];
                    let m = pens.iter().min_by(|a, b| a.0.total_cmp(&b.0)).unwrap().1;
                    match m {
                        0 => (hw + RADIUS, f),
                        1 => (-hw - RADIUS, f),
                        2 => (r, f1 + RADIUS),
                        _ => (r, f0 - RADIUS),
                    }
                };
                let (wx, wz) = c.local(nr, nf);
                p.x = wx;
                p.z = wz;
            }
        }
    }

    /// One step of the player on foot (MOVES HOOK from `update_player`).
    pub(crate) fn foot(&mut self, inp: &Input, dt: f32) {
        self.foot_afresh();
        // BOXING HOOK: squared up to a man, forward is towards him (not the camera's way)
        let box_frame = self.systems.fight.frame(self);
        let st = Steer::new(box_frame.unwrap_or(self.cam.yaw), inp, &self.player);
        let (roll, jump_now) = self.foot_keys(inp, box_frame.is_some(), dt);
        // (and with his hands up he moves as a fighter does: no faster than his stance allows)
        let box_top = self.systems.fight.top(self, 1.0e6, inp.sprint);
        // (a bale in his arms: a steady walk, no running with it)
        let box_top = if self.player.carry { box_top.min(CARRY_V) } else { box_top };

        let mut sound: Option<(&'static str, f32)> = None;
        {
            let p = &mut self.player;
            p.moves.t += dt;
            let hs = p.moves.vx.hypot(p.moves.vz);
            let want_v = pace(&mut p.moves, inp, &st, box_top, hs, dt);
            if let Some(s) = start_move(p, roll, jump_now, hs, &st) {
                sound = Some(s);
            }
            if let Some(s) = move_state(p, want_v, hs, &st, dt) {
                sound = Some(s);
            }
        }
        // BOXING HOOK: held by a fair fight's ring, as a limit to how he moves (a roll goes through)
        if !matches!(self.player.moves.state, Move::Roll) {
            let v = (self.player.moves.vx, self.player.moves.vz);
            (self.player.moves.vx, self.player.moves.vz) = self.systems.fight.edge(self, v);
        }
        let (ox, oz, want) = if self.player.moves.state == Move::Climb { (self.player.x, self.player.z, (self.player.x, self.player.z)) } else { self.foot_slide(dt) };
        let (fall, splash) = if self.player.moves.state == Move::Climb { self.foot_climb(&mut sound) } else { self.foot_vertical(want, dt, &mut sound) };
        self.foot_gait(ox, oz, box_frame, &st, dt);
        self.foot_effects(splash, sound, fall);
    }

    /// A gap in time or a jump in place (`tp`, out of a car, up from a ragdoll): start afresh.
    fn foot_afresh(&mut self) {
        let (p, m) = (&self.player, &self.player.moves);
        if self.time - m.last_t > 0.1 || (p.x - m.last_xz.0).hypot(p.z - m.last_xz.1) > 3.0 {
            let (stamina, crouch) = (m.stamina, m.crouch);
            let m = &mut self.player.moves;
            *m = Moves { stamina, crouch, ..Moves::default() };
        }
    }

    /// Which roll was asked for (bits: 1 left, 2 right, 4 ahead) and whether he jumps now: Z,
    /// which way he is steering (A left, D right, else ahead), or a double tap of A or D.
    fn foot_keys(&mut self, inp: &Input, boxing: bool, dt: f32) -> (u8, bool) {
        let mut roll = inp.roll;
        if roll & 4 != 0 && roll & 3 == 0 {
            roll = if inp.strafe < -0.5 { 1 } else if inp.strafe > 0.5 { 2 } else { 4 };
        }
        {
            let m = &mut self.player.moves;
            // (held from past half way, let go below 0.3: a controller's stick resting near half
            // way does not flicker into a double tap; the keys give 0 or 1 either way)
            for (k, side) in [-inp.strafe, inp.strafe].into_iter().enumerate() {
                let down = side > if m.held[k] { 0.3 } else { 0.5 };
                if down && !m.held[k] {
                    if m.tap[k] < 0.22 {
                        roll |= if k == 0 { 1 } else { 2 };
                        m.tap[k] = 9.0;
                    }
                } else if !down && m.held[k] {
                    m.tap[k] = 0.0;
                }
                if !down {
                    m.tap[k] += dt;
                }
                m.held[k] = down;
            }
        }
        let mut jump_now = inp.jump && !self.player.moves.jump_latch && !self.player.moves.swim;
        self.player.moves.jump_latch = inp.jump;
        // BOXING HOOK: squared up, Space is his guard and a roll (Z, or a double tap of A or D)
        // is a slip that way, or a duck for one straight ahead
        if boxing {
            jump_now = false;
            if roll != 0 {
                let kind = if roll & 1 != 0 { 1 } else if roll & 2 != 0 { 2 } else { 3 };
                self.tell(Event::Slipped(kind));
                roll = 0;
            }
        }
        (roll, jump_now)
    }

    /// Move, riding along on a vehicle he stands on, and out of walls, cars and locked doors.
    /// Returns where he was, and where he would have been but for the walls.
    fn foot_slide(&mut self, dt: f32) -> (f32, f32, (f32, f32)) {
        let p = &mut self.player;
        let m = &p.moves;
        let (ox, oz) = (p.x, p.z);
        let mut ride = (0.0, 0.0);
        if m.on == 2 && matches!(m.state, Move::Ground | Move::Land | Move::Crouch | Move::Roll) {
            if let Some(c) = m.on_car.and_then(|id| self.cars.iter().find(|c| c.id == id)) {
                ride = (c.vx, c.vz);
            }
        }
        p.x += (m.vx + p.kx + ride.0) * dt;
        p.z += (m.vz + p.kz + ride.1) * dt;
        let k = (-3.0 * dt).exp();
        p.kx *= k;
        p.kz *= k;
        let reach = p.y + STEP;
        let want = (p.x, p.z);
        self.world.collide_circle_at(&mut p.x, &mut p.z, RADIUS, reach);
        p.x = p.x.min(footing::east_limit(p.x, p.z, 12.0));
        self.keep_out_of_cars();
        // STEALTH HOOK: the store room's door, while it is locked
        {
            let (mut x, mut z) = (self.player.x, self.player.z);
            self.kept_out(&mut x, &mut z, RADIUS);
            self.player.x = x;
            self.player.z = z;
        }
        (ox, oz, want)
    }

    /// Up and down: falling, a foot up onto a ledge, landing, stepping down, walking off an edge,
    /// swimming. Returns how hard he hit the ground if it was a fall to put him down, and
    /// whether he went into the water.
    fn foot_vertical(&mut self, want: (f32, f32), dt: f32, sound: &mut Option<(&'static str, f32)>) -> (Option<f32>, bool) {
        let p = &self.player;
        let (x, z, y0) = (p.x, p.z, p.y);
        let state = p.moves.state;
        let mut vy = p.vy;
        let mut y = y0;
        let mut foot;
        let mut mantle = None;
        if state == Move::Air {
            vy -= GRAVITY * dt;
            y += vy * dt;
            // what he can come down on: anything his feet were above a moment ago
            foot = self.footing(x, z, y0.max(y) + 0.02);
            // in the air against the face of something whose top is just above his feet (a
            // wall, a car's side): he gets a foot on it and is up
            let hs = p.moves.vx.hypot(p.moves.vz);
            if (x - want.0).hypot(z - want.1) > 0.004 && hs > 0.5 {
                let (ux, uz) = (p.moves.vx / hs, p.moves.vz / hs);
                let (qx, qz) = (x + ux * (RADIUS + 0.12), z + uz * (RADIUS + 0.12));
                let f = self.footing(qx, qz, y + MANTLE);
                if f.1 != 0 && f.0 > y {
                    mantle = Some((qx, qz));
                    foot = f;
                }
            }
        } else {
            foot = self.footing(x, z, y0 + STEP);
        }
        let p = &mut self.player;
        if let (Some((qx, qz)), true) = (mantle, crate::compare::on(crate::compare::Rule::Mantle)) {
            // MANTLE: he takes hold of the top and climbs up onto it over `CLIMB_T`
            // (`foot_climb`), from where he is; what speed he had goes into the climb
            let m = &mut p.moves;
            m.climb = Some(super::mantle::Mantle::new(v3(x, y, z), v3(qx, foot.0, qz), vy, (foot.1, foot.2), p.hp, p.kx.hypot(p.kz)));
            m.state = Move::Climb;
            m.t = 0.0;
            m.vx = 0.0;
            m.vz = 0.0;
            m.peak_y = m.peak_y.max(y);
            p.y = y;
            p.vy = 0.0;
            return (None, false);
        }
        if let Some((qx, qz)) = mantle {
            // climbing up takes what speed he had: he arrives on top, not across it
            p.x = qx;
            p.z = qz;
            y = foot.0;
            vy = vy.min(0.0);
            p.moves.vx = 0.0;
            p.moves.vz = 0.0;
        }
        let mut fall = None;
        if state == Move::Air {
            p.moves.peak_y = p.moves.peak_y.max(y);
            if y <= foot.0 && vy <= 0.0 {
                let impact = -vy;
                y = foot.0;
                vy = 0.0;
                fall = land(p, impact, foot, sound);
            }
        } else if y - foot.0 <= SNAP_DOWN && foot.0 <= y + STEP {
            let m = &mut p.moves;
            y = foot.0;
            vy = 0.0;
            m.on = foot.1;
            m.on_car = foot.2;
        } else {
            // walked or rolled off the edge of something
            let m = &mut p.moves;
            m.state = Move::Air;
            m.t = 0.0;
            m.takeoff_y = y;
            m.peak_y = y;
            vy = vy.min(0.0);
            m.on = 0;
            m.on_car = None;
        }
        let splash = swim(p, x, z, foot.0, &mut y, &mut vy);
        if splash {
            *sound = Some(("splash", 1.0));
        }
        p.y = y;
        p.vy = vy;
        (fall, splash)
    }

    /// MANTLE: a step of the climb up onto a top (`sim/mantle.rs`): carried along the way up,
    /// stood on top at its end (a landing, as soft as can be). Hurt or knocked, or the top no
    /// longer there (a car driven off), he lets go and drops from where he is. Returns as
    /// `foot_vertical` does.
    fn foot_climb(&mut self, sound: &mut Option<(&'static str, f32)>) -> (Option<f32>, bool) {
        let Some(c) = self.player.moves.climb else {
            self.player.moves.state = Move::Air;
            return (None, false);
        };
        let top = self.footing(c.to.x, c.to.z, c.to.y + 0.05);
        let p = &mut self.player;
        let m = &mut p.moves;
        let knock = p.kx.hypot(p.kz);
        let hit = p.hp < c.hp || knock > c.knock + 0.3 || p.rag.is_some();
        let gone = (top.0 - c.to.y).abs() > 0.08 || (top.1, top.2) != c.on;
        if hit || gone {
            m.climb = None;
            m.state = Move::Air;
            m.t = 0.0;
            m.takeoff_y = p.y;
            m.peak_y = p.y;
            p.vy = 0.0;
            return (None, false);
        }
        m.climb = Some(super::mantle::Mantle { hp: p.hp, knock, ..c });
        let u = m.t / super::mantle::CLIMB_T;
        if u < 1.0 {
            let at = c.at(u);
            (p.x, p.y, p.z, p.vy) = (at.x, at.y, at.z, 0.0);
            return (None, false);
        }
        (p.x, p.y, p.z, p.vy) = (c.to.x, top.0, c.to.z, 0.0);
        m.climb = None;
        m.peak_y = m.peak_y.max(p.y);
        (land(p, 0.0, top, sound), false)
    }

    /// His speed over the ground, which way he faces, the walk cycle, the sprint's lean and the
    /// camera's widening, and his footsteps.
    fn foot_gait(&mut self, ox: f32, oz: f32, box_frame: Option<f32>, st: &Steer, dt: f32) {
        let p = &mut self.player;
        let m = &mut p.moves;
        p.vx = (p.x - ox) / dt.max(1e-4);
        p.vz = (p.z - oz) / dt.max(1e-4);
        let hs = m.vx.hypot(m.vz);
        // the walk cycle runs on his speed over the ground
        p.speed = if matches!(m.state, Move::Ground | Move::Land | Move::Crouch) { if hs > 0.25 { hs } else { 0.0 } } else { hs };
        // (how fast he turns to face the way he goes: only that turn has a pace of its own; one
        // under way that nothing else has turned him out of)
        let mut turn = 0.0;
        let facing = m.facing.take().filter(|f| f.1 == p.heading).map(|f| f.0);
        match m.state {
            Move::Roll | Move::RollOut | Move::Climb => {}
            Move::Air => {
                if hs > 1.0 && p.aim_t <= 0.0 {
                    p.heading = lerp_angle(p.heading, m.vx.atan2(m.vz), 4.0 * dt);
                }
            }
            _ => {
                if let Some(f) = box_frame {
                    // BOXING HOOK: he keeps his front to the man he is fighting
                    p.heading = lerp_angle(p.heading, f, 14.0 * dt);
                } else if p.aim_t > 0.0 {
                    p.heading = lerp_angle(p.heading, self.cam.yaw, 18.0 * dt);
                } else if st.moving {
                    turn = m.turn;
                    let to = st.mx.atan2(st.mz);
                    p.heading = turn_to(p.heading, to, &mut turn, dt);
                    m.facing = Some((to, p.heading));
                } else if let Some(to) = facing.filter(|to| crate::compare::on(crate::compare::Rule::Turn) && wrap_angle(to - p.heading).abs() > 0.01) {
                    // (the keys let go part way through a sharp turn: he finishes it)
                    turn = m.turn;
                    p.heading = turn_to(p.heading, to, &mut turn, dt);
                    m.facing = Some((to, p.heading));
                }
            }
        }
        m.turn = turn;
        if matches!(m.state, Move::Ground | Move::Land | Move::Crouch) {
            p.phase += p.speed * dt * gait_rate(p.speed);
        }
        let sk = if matches!(m.state, Move::Ground | Move::Land | Move::Air | Move::Crouch) { ((hs - WALK) / (SPRINT - WALK)).clamp(0.0, 1.0) } else { 0.0 };
        m.sprint_k += (sk - m.sprint_k) * (dt * 6.0).min(1.0);
        let fov = 1.0 + 0.1 * m.sprint_k + if m.state == Move::Air { 0.03 } else { 0.0 };
        m.fov += (fov - m.fov) * (dt * 4.0).min(1.0);
        m.last_t = self.time;
        m.last_xz = (p.x, p.z);
        let state = m.state;
        if p.speed > 0.1 && state == Move::Ground {
            p.step_t -= dt * p.speed;
            if p.step_t <= 0.0 {
                p.step_t = 1.9;
                self.fx.push(Fx::Sound { name: "step", vol: if m.sprinting { 0.5 } else { 0.3 } });
            }
        }
    }

    /// The step's splash, sound and shake, and a fall from very high.
    fn foot_effects(&mut self, splash: bool, sound: Option<(&'static str, f32)>, fall: Option<f32>) {
        if splash {
            let p = &self.player;
            for _ in 0..4 {
                self.fx.push(Fx::Water { p: v3(p.x, p.y + 1.2, p.z) });
            }
        }
        if let Some((name, vol)) = sound {
            self.fx.push(Fx::Sound { name, vol });
            if name == "land" && vol > 0.8 {
                self.cam.shake = self.cam.shake.max(0.12);
            }
        }
        if let Some(impact) = fall {
            // from very high he goes down in a heap and it hurts
            let p = &mut self.player;
            p.kx = p.moves.vx * 0.6;
            p.kz = p.moves.vz * 0.6;
            p.vy = 1.0;
            p.moves.state = Move::Ground;
            p.moves.vx = 0.0;
            p.moves.vz = 0.0;
            self.fx.push(Fx::Sound { name: "thud", vol: 1.0 });
            self.cam.shake = self.cam.shake.max(0.3);
            self.knock_player(1.6);
            self.hurt_player((impact - FALL_RAGDOLL + 3.0) * 6.0);
        }
    }

    /// The nearest wall (a garden wall, a hedge) about `height` m high to a point, within 150 m,
    /// and a place `back` m out from its face to stand square to it with clear ground between:
    /// (x, z, heading that faces it). For the harness (`goto wall`), so that scenarios find a
    /// wall wherever the town has put one.
    pub fn wall_stand(&self, x: f32, z: f32, height: f32, back: f32) -> Option<(f32, f32, f32)> {
        // (middle, half thickness, half length, unit along it)
        let mut walls: Vec<(f32, f32, f32, f32, (f32, f32))> = vec![];
        for c in self.world.cells.values() {
            for b in &c.colliders {
                let (sx, sz) = (b.max_x - b.min_x, b.max_z - b.min_z);
                let along = if sx > sz { (1.0, 0.0) } else { (0.0, 1.0) };
                walls.push(((b.min_x + b.max_x) * 0.5, (b.min_z + b.max_z) * 0.5, sx.min(sz) * 0.5, sx.max(sz) * 0.5, along));
                let top = b.h;
                let w = walls.last_mut().unwrap();
                if (top - ground_y(w.0, w.1) - height).abs() > 0.08 {
                    walls.pop();
                }
            }
            for o in &c.obbs {
                let along = if o.hx > o.hz { (o.ax, o.az) } else { (-o.az, o.ax) };
                if (o.h - ground_y(o.cx, o.cz) - height).abs() <= 0.08 {
                    walls.push((o.cx, o.cz, o.hx.min(o.hz), o.hx.max(o.hz), along));
                }
            }
        }
        walls.retain(|w| w.2 < 0.25 && w.3 > 2.0 && (w.0 - x).hypot(w.1 - z) < 150.0);
        walls.sort_by(|a, b| (a.0 - x).hypot(a.1 - z).total_cmp(&(b.0 - x).hypot(b.1 - z)));
        let clear = |px: f32, pz: f32, feet: f32, r: f32| {
            let (mut qx, mut qz) = (px, pz);
            self.world.collide_circle_at(&mut qx, &mut qz, r, feet).is_none() && !self.cars.iter().any(|c| (c.x - px).hypot(c.z - pz) < 3.2)
        };
        for (cx, cz, ht, _, (ax, az)) in walls {
            let gy = ground_y(cx, cz);
            for s in [1.0f32, -1.0] {
                let (nx, nz) = (-az * s, ax * s);
                let out = ht + back;
                let (px, pz) = (cx + nx * out, cz + nz * out);
                let flat = (0..=4).all(|k| (ground_y(cx + nx * (ht + 0.4 + k as f32 * (back - 0.4) / 4.0), cz + nz * (ht + 0.4 + k as f32 * (back - 0.4) / 4.0)) - gy).abs() < 0.2);
                // the ground from where he stands up to the wall is open (he only meets the wall)
                let open = (0..=3).all(|k| {
                    let d = ht + 0.45 + k as f32 * (back - 0.45) / 3.0;
                    clear(cx + nx * d, cz + nz * d, ground_y(px, pz) - 1.0, 0.3)
                }) && clear(px, pz, ground_y(px, pz) - 1.0, 0.6);
                if flat && open {
                    return Some((px, pz, (-nx).atan2(-nz)));
                }
            }
        }
        None
    }

    /// The nearest building's wall to a point (within 200 m) with a clear run along it: a place
    /// `out` m from the wall's face near one end of it, and the heading along it, with at least
    /// 12 m of the wall beside him ahead: (x, z, heading). For the harness (`goto alongside`):
    /// the follow camera run along a wall.
    pub fn alongside_stand(&self, x: f32, z: f32, out: f32) -> Option<(f32, f32, f32)> {
        let mut sides: Vec<(f32, (f32, f32, f32))> = vec![];
        for o in self.world.cells.values().flat_map(|c| c.obbs.iter()) {
            if o.h - ground_y(o.cx, o.cz) < 5.0 || (o.cx - x).hypot(o.cz - z) > 200.0 {
                continue;
            }
            // each of its four faces: the unit along it, how long it is, how far out it is
            for (ax, az, half, off) in [(o.ax, o.az, o.hx, o.hz), (-o.ax, -o.az, o.hx, o.hz), (-o.az, o.ax, o.hz, o.hx), (o.az, -o.ax, o.hz, o.hx)] {
                if half < 8.0 {
                    continue;
                }
                // (the face on the left of that way along)
                let (nx, nz) = (az, -ax);
                let at = |d: f32| (o.cx + nx * (off + out) + ax * (d - half), o.cz + nz * (off + out) + az * (d - half));
                let (px, pz) = at(1.0);
                let gy = ground_y(px, pz);
                let run = (0..=7).all(|k| {
                    let (mut qx, mut qz) = at(1.0 + k as f32 * 2.0);
                    (ground_y(qx, qz) - gy).abs() < 0.4 && self.world.collide_circle(&mut qx, &mut qz, 0.45).is_none() && !self.cars.iter().any(|c| (c.x - qx).hypot(c.z - qz) < 3.2)
                });
                if run {
                    sides.push(((px - x).hypot(pz - z), (px, pz, ax.atan2(az))));
                }
            }
        }
        sides.sort_by(|a, b| a.0.total_cmp(&b.0));
        sides.first().map(|s| s.1)
    }

    /// The nearest open slope to a point (within 300 m): ground that falls at least `fall` m
    /// over 16 m one way, evenly, with nothing solid on it: the top of it and the heading down
    /// it, (x, z, heading). For the harness (`goto slope`): the follow camera down a slope.
    pub fn slope_stand(&self, x: f32, z: f32, fall: f32) -> Option<(f32, f32, f32)> {
        for ring in 0..75 {
            let n = (ring * 6).max(1);
            for k in 0..n {
                let a = k as f32 / n as f32 * 2.0 * PI;
                let (px, pz) = (x + a.sin() * ring as f32 * 4.0, z + a.cos() * ring as f32 * 4.0);
                let gy = ground_y(px, pz);
                for j in 0..8 {
                    let h = j as f32 * PI / 4.0;
                    let at = |d: f32| (px + h.sin() * d, pz + h.cos() * d);
                    // falling all the way, by a like amount each 2 m, on dry land
                    let ys: Vec<f32> = (0..=8).map(|i| ground_y(at(i as f32 * 2.0).0, at(i as f32 * 2.0).1)).collect();
                    let even = ys.windows(2).all(|w| w[0] - w[1] > 0.4 * fall / 8.0 && w[0] - w[1] < 2.5 * fall / 8.0);
                    if gy - ys[8] < fall || !even || ys[8] < 0.5 {
                        continue;
                    }
                    let clear = (0..=8).all(|i| {
                        let (mut qx, mut qz) = at(i as f32 * 2.0);
                        self.world.collide_circle(&mut qx, &mut qz, 0.6).is_none() && !self.cars.iter().any(|c| (c.x - qx).hypot(c.z - qz) < 3.2)
                    });
                    if clear {
                        return Some((px, pz, h));
                    }
                }
            }
        }
        None
    }

    /// The nearest flat open ground to a point: nothing solid and no vehicle within `r` m, the
    /// ground level to within 0.3 m across it (`goto open`).
    pub fn open_stand(&self, x: f32, z: f32, r: f32) -> Option<(f32, f32)> {
        for ring in 0..40 {
            let n = (ring * 6).max(1);
            for k in 0..n {
                let a = k as f32 / n as f32 * 2.0 * PI;
                let (px, pz) = (x + a.sin() * ring as f32 * 3.0, z + a.cos() * ring as f32 * 3.0);
                let gy = ground_y(px, pz);
                let flat = (0..8).all(|j| {
                    let b = j as f32 * PI / 4.0;
                    (ground_y(px + b.sin() * r, pz + b.cos() * r) - gy).abs() < 0.3
                });
                let (mut qx, mut qz) = (px, pz);
                if flat && self.world.collide_circle(&mut qx, &mut qz, r).is_none() && !self.cars.iter().any(|c| (c.x - px).hypot(c.z - pz) < r + 3.0) {
                    return Some((px, pz));
                }
            }
        }
        None
    }

    /// Metres to the nearest solid thing (built, or a vehicle) straight ahead of him at knee
    /// height, up to `max`.
    pub fn ahead(&self, max: f32) -> f32 {
        let p = &self.player;
        let (dx, dz) = (p.heading.sin(), p.heading.cos());
        let mut best = self.world.ray_boxes(v3(p.x, p.y + 0.5, p.z), v3(dx, 0.0, dz), max).unwrap_or(max);
        for c in &self.cars {
            if (c.x - p.x).hypot(c.z - p.z) > max + 4.0 {
                continue;
            }
            // the ray in the vehicle's frame against its footprint
            let sp = c.kind.spec();
            let (o_r, o_f) = c.to_local(p.x, p.z);
            let (e_r, e_f) = c.to_local(p.x + dx, p.z + dz);
            let (d_r, d_f) = (e_r - o_r, e_f - o_f);
            let (mut t0, mut t1) = (0.0f32, best);
            let mut hit = true;
            for (o, d, h) in [(o_r, d_r, sp.w * 0.5), (o_f, d_f, sp.len * 0.5)] {
                if d.abs() < 1e-6 {
                    if o.abs() > h {
                        hit = false;
                    }
                } else {
                    let (a, b) = ((-h - o) / d, (h - o) / d);
                    t0 = t0.max(a.min(b));
                    t1 = t1.min(a.max(b));
                }
            }
            if hit && t0 <= t1 {
                best = best.min(t0);
            }
        }
        best
    }

    /// The moves' part of the snapshot (`App::snapshot`): `move stamina blown air_h jump_peak
    /// land on dodge roll_dist roll_side fov ahead` (`ahead`: metres to the nearest solid thing
    /// straight in front of him at knee height, 10 when nothing is that close).
    pub fn moves_snapshot(&self) -> String {
        let p = &self.player;
        let m = &p.moves;
        let state = if p.car.is_some() || p.rag.is_some() || p.board.is_some() { "" } else { m.state.name() };
        let side = match m.side as i32 {
            -1 => "left",
            1 => "right",
            _ => "forward",
        };
        let on = match m.on {
            1 => "built",
            2 => "vehicle",
            _ => "ground",
        };
        let ahead = self.ahead(10.0);
        format!(
            ",\"move\":\"{}\",\"stamina\":{:.2},\"blown\":{},\"air_h\":{:.2},\"jump_peak\":{:.2},\"land\":\"{}\",\"on\":\"{}\",\"dodge\":{},\"roll_dist\":{:.2},\"roll_side\":\"{}\",\"fov\":{:.3},\"ahead\":{:.2}",
            state,
            m.stamina,
            m.blown,
            p.y - footing::at(p.x, p.z, Asker::Walker, Hint::NONE).y,
            m.last_peak,
            m.last_land,
            on,
            m.dodging(),
            m.roll_dist,
            side,
            m.fov,
            ahead
        )
    }
}

/// The follow camera's field of view as a multiple of the usual (`App::frame`).
pub fn fov_scale(p: &Player) -> f32 {
    if p.car.is_some() || p.rag.is_some() || p.board.is_some() {
        1.0
    } else {
        p.moves.fov
    }
}

/// How far the follow camera's target drops (and bobs) with what his body is doing: low in a
/// roll, a dip on a hard landing, a beat of the stride in a sprint (`Sim::update_camera`).
pub fn cam_dip(p: &Player) -> f32 {
    let m = &p.moves;
    if p.car.is_some() || p.rag.is_some() {
        return 0.0;
    }
    match m.state {
        Move::Roll => -0.55 * (m.t / ROLL_T * PI).sin(),
        Move::RollOut => -0.6 * (m.t / ROLLOUT_T * PI).sin(),
        Move::Land => -0.25 * m.impact * (1.0 - (m.t / (0.10 + 0.22 * m.impact)).min(1.0)),
        Move::Crouch => -0.12 * (m.t / CROUCH_T).min(1.0),
        _ => -0.045 * m.sprint_k * (p.phase * 2.0).sin().abs(),
    }
}

impl Sim {
    /// The harness's `rush <dist> <speed>`: a driverless hatchback `dist` m in front of the
    /// player, coming straight at him at `speed` m/s (for dodging it).
    pub(crate) fn rush(&mut self, d: f32, v: f32) {
        let (h, x, z) = (self.player.heading, self.player.x, self.player.z);
        let id = self.spawn_car(CarKind::Hatch, x + h.sin() * d, z + h.cos() * d, h + PI, 0x1f6a6a);
        if let Some(i) = self.car_index(id) {
            let c = &mut self.cars[i];
            c.hb = false;
            // a touch of throttle keeps it coming (nobody is at the wheel to lift off)
            c.throttle = 0.25;
            c.vx = -h.sin() * v;
            c.vz = -h.cos() * v;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::grid::cell_of;
    use super::*;

    /// A sim with nobody else about, the player on the flat at a point, facing +x with the
    /// camera behind him.
    fn alone(x: f32, z: f32) -> Sim {
        let mut s = Sim::new(7);
        s.cars.clear();
        s.humans.clear();
        s.props.clear();
        s.player.x = x;
        s.player.z = z;
        s.player.y = ground_y(x, z);
        s.player.heading = PI / 2.0;
        s.cam.yaw = PI / 2.0;
        s.world.ensure(x, z, 10_000);
        s.absorb_fresh_cells();
        s.cars.clear();
        s.humans.clear();
        s.props.clear();
        s
    }

    fn run(s: &mut Sim, inp: Input, secs: f32) {
        for _ in 0..(secs * 120.0) as usize {
            s.cars.retain(|c| c.driver == Driver::None || c.own > 0);
            s.humans.clear();
            s.step(&inp, 1.0 / 120.0);
        }
    }

    /// An open spot near the start: nothing solid within a few metres and the ground nearly flat.
    fn open_spot() -> (f32, f32) {
        let s = Sim::new(7);
        for r in 0..900 {
            let (x, z) = (-130.0 + (r % 30) as f32 * 4.0, -50.0 + (r / 30) as f32 * 4.0);
            let flat = (0..8).all(|k| {
                let a = k as f32 * PI / 4.0;
                (ground_y(x + a.sin() * 12.0, z + a.cos() * 12.0) - ground_y(x, z)).abs() < 0.4
            });
            let (mut cx, mut cz) = (x, z);
            if flat && s.world.collide_circle(&mut cx, &mut cz, 12.0).is_none() {
                return (x, z);
            }
        }
        panic!("no open spot");
    }

    /// A controller's stick part way over walks him slower, all the way over at the full walk
    /// (as a key does); a stick resting about half way across never makes a double-tap roll.
    #[test]
    fn a_stick_part_way_walks_him_slower_and_does_not_roll() {
        let (x, z) = open_spot();
        let pace = |fwd: f32| {
            let mut s = alone(x, z);
            run(&mut s, Input { fwd, ..Default::default() }, 1.5);
            s.player.moves.vx.hypot(s.player.moves.vz)
        };
        let (half, full) = (pace(0.5), pace(1.0));
        assert!((full - WALK).abs() < 0.3, "full stick {full} m/s");
        assert!((half - WALK * 0.5).abs() < 0.3, "half stick {half} m/s");
        let mut s = alone(x, z);
        for k in 0..240 {
            // jitter about half way across, as a resting thumb gives
            let strafe = 0.5 + if k % 2 == 0 { 0.04 } else { -0.04 };
            run(&mut s, Input { strafe, ..Default::default() }, 1.0 / 60.0);
            assert_eq!(s.player.moves.state, Move::Ground, "rolled at step {k}");
        }
    }

    #[test]
    fn a_jump_goes_well_above_a_person_and_higher_from_a_sprint() {
        let (x, z) = open_spot();
        let mut s = alone(x, z);
        run(&mut s, Input::default(), 0.3);
        run(&mut s, Input { jump: true, ..Default::default() }, 0.05);
        let mut top = 0.0f32;
        for _ in 0..240 {
            run(&mut s, Input::default(), 1.0 / 120.0);
            top = top.max(s.player.y - ground_y(s.player.x, s.player.z));
        }
        assert!((2.0..2.5).contains(&top), "standing jump peaked at {top} m");
        assert_eq!(s.player.moves.state, Move::Ground);
        assert!((s.player.moves.last_peak - top).abs() < 0.15);
        assert!(s.player.rag.is_none(), "a jump on the flat knocked him down");

        // from a sprint: run up, then jump
        let mut s = alone(x - 11.0, z);
        let sprint = Input { fwd: 1.0, sprint: true, ..Default::default() };
        run(&mut s, sprint, 0.7);
        let v = s.player.moves.vx.hypot(s.player.moves.vz);
        assert!(v > SPRINT - 0.3, "sprinted at {v} m/s");
        run(&mut s, Input { jump: true, ..sprint }, 0.05);
        let y0 = s.player.y;
        let mut top = 0.0f32;
        for _ in 0..200 {
            run(&mut s, Input { jump: true, ..sprint }, 1.0 / 120.0);
            top = top.max(s.player.y - y0);
        }
        assert!((2.5..3.1).contains(&top), "sprint jump peaked at {top} m");
        assert_eq!(s.player.moves.last_land, "rollout", "a sprint jump lands in a roll");
    }

    /// Space with W held, and W let go as soon as he is down again.
    fn jump_until_down(s: &mut Sim) {
        let go = Input { fwd: 1.0, jump: true, ..Default::default() };
        let mut up = false;
        for _ in 0..300 {
            run(s, go, 1.0 / 120.0);
            up |= s.player.moves.state == Move::Air;
            if up && s.player.moves.state != Move::Air {
                break;
            }
        }
    }

    /// A garden wall: a long thin box of the given height on the ground at `x`.
    fn put_wall(s: &mut Sim, x: f32, z: f32, h: f32) {
        let gy = ground_y(x, z);
        let k = cell_of(x, z);
        s.world.cells.get_mut(&k).unwrap().colliders.push(Collider { min_x: x - 0.11, max_x: x + 0.11, min_z: z - 8.0, max_z: z + 8.0, h: gy + h, los: false });
    }

    #[test]
    fn he_lands_on_a_wall_top_and_runs_along_it() {
        let (x, z) = open_spot();
        let mut s = alone(x - 3.0, z);
        put_wall(&mut s, x, z, 1.6);
        // walking at it, the wall stops him
        run(&mut s, Input { fwd: 1.0, ..Default::default() }, 1.5);
        assert!(s.player.x < x - 0.2, "walked through a wall: {} vs {}", s.player.x, x);
        // a jump at it from a step away: up and onto it
        let mut s = alone(x - 1.3, z);
        put_wall(&mut s, x, z, 1.6);
        jump_until_down(&mut s);
        run(&mut s, Input::default(), 0.6);
        let gy = ground_y(s.player.x, s.player.z);
        assert!((s.player.y - gy - 1.6).abs() < 0.12, "not on the wall top: {} m up at x {} (wall at {x})", s.player.y - gy, s.player.x);
        assert_eq!(s.player.moves.on, 1);
        // along the top of it
        s.cam.yaw = 0.0;
        let z0 = s.player.z;
        run(&mut s, Input { fwd: 1.0, ..Default::default() }, 1.0);
        assert!(s.player.z - z0 > 3.0, "did not run along the wall");
        let gy = ground_y(s.player.x, s.player.z);
        assert!((s.player.y - gy - 1.6).abs() < 0.12, "fell off the wall running along it");
    }

    /// What the `moves` scenario does: the nearest garden wall found by query, walked at, Space
    /// when it is a metre ahead: he is up on it.
    #[test]
    fn a_garden_wall_found_by_query_can_be_got_onto() {
        let mut s = Sim::new(7);
        s.humans.clear();
        let (x, z, h) = s.wall_stand(-72.7, 16.0, 0.95, 3.4).expect("no garden wall near the start");
        s.cars.retain(|c| (c.x - x).hypot(c.z - z) > 6.0);
        s.player.x = x;
        s.player.z = z;
        s.player.y = ground_y(x, z);
        s.player.heading = h;
        s.cam.yaw = h;
        let w = Input { fwd: 1.0, ..Default::default() };
        let mut n = 0;
        while s.ahead(10.0) >= 1.0 && n < 240 {
            run(&mut s, w, 1.0 / 120.0);
            n += 1;
        }
        assert!(n < 240, "never got near the wall at ({x}, {z})");
        jump_until_down(&mut s);
        run(&mut s, Input::default(), 0.6);
        assert_eq!(s.player.moves.on, 1, "not up on the wall: {} m up", s.player.y - ground_y(s.player.x, s.player.z));
    }

    /// MANTLE: up onto a garden wall as the `moves` scenario does (walked at, Space when it is a
    /// metre ahead and held with W until he takes hold of the top, then nothing pressed) at 60 Hz, with the rule `mantle` on or off: the most his feet, the
    /// camera's target and the camera change velocity in a frame from the frame before he takes
    /// hold (cm), how long he climbs, and what he ends up on.
    fn onto_wall(on: bool) -> ([f32; 3], f32, u8) {
        let (x, z) = open_spot();
        crate::compare::set(crate::compare::Rule::Mantle, on);
        let mut s = alone(x - 4.0, z);
        put_wall(&mut s, x, z, 0.95);
        let (walk, go, idle, dt) = (Input { fwd: 1.0, ..Default::default() }, Input { fwd: 1.0, jump: true, ..Default::default() }, Input::default(), 1.0 / 60.0);
        let (mut track, mut from, mut climbed, mut jumped) = (Vec::new(), None, 0.0, false);
        for k in 0..240 {
            let held = from.is_some() || s.player.moves.on != 0;
            jumped |= s.ahead(10.0) < 1.0;
            s.humans.clear();
            s.step(if held { &idle } else if jumped { &go } else { &walk }, dt);
            let p = &s.player;
            if from.is_none() && (p.moves.state == Move::Climb || p.moves.on != 0) {
                from = Some(k.max(2) - 2);
            }
            climbed += if p.moves.state == Move::Climb { dt } else { 0.0 };
            track.push([v3(p.x, p.y, p.z), s.cam.target, s.cam.pos]);
        }
        crate::compare::set(crate::compare::Rule::Mantle, true);
        let from = from.expect("he never got onto the wall");
        let pops = std::array::from_fn(|i| track[from..].windows(3).map(|w| (w[2][i] - w[1][i] * 2.0 + w[0][i]).norm() * 100.0).fold(0.0, f32::max));
        (pops, climbed, s.player.moves.on)
    }

    /// Getting up onto a wall is a climb of `CLIMB_T` that ends stood on it, with no jump in
    /// him or in the camera; with the rule `mantle` off, he is on top at once, as before.
    #[test]
    fn getting_onto_a_wall_is_a_climb_with_no_jump_in_him_or_the_camera() {
        let (new, climbed, on) = onto_wall(true);
        let (old, was, on_was) = onto_wall(false);
        eprintln!("pops (cm a frame a frame: feet, camera target, camera): climb {new:?} in {climbed:.3} s; snap {old:?}");
        assert_eq!((on, on_was), (1, 1), "not up on the wall");
        assert!((climbed - super::super::mantle::CLIMB_T).abs() < 0.02 && was == 0.0, "climbed {climbed} s (rule off {was} s)");
        assert!(new[0] < 15.0 && new[0] < old[0] / 3.0, "his feet jump {} cm in a frame ({} before)", new[0], old[0]);
        assert!(new[1] < old[1] && new[2] < old[2], "the camera jumps: {new:?} against {old:?}");
    }

    #[test]
    fn he_lands_on_a_car_roof() {
        let (x, z) = open_spot();
        let mut s = alone(x - 2.2, z);
        let id = s.spawn_car(CarKind::Hatch, x, z, 0.0, 0xffffff);
        // the car stands along z: its side is towards him
        jump_until_down(&mut s);
        run(&mut s, Input::default(), 0.6);
        let c = s.cars.iter().find(|c| c.id == id).unwrap();
        let roof = footing::at(c.x, c.z, Asker::Wheel, Hint::NONE).y + car_tops(c)[0].2;
        assert!((s.player.y - roof).abs() < 0.1, "not on the roof: feet {} roof {}", s.player.y, roof);
        assert_eq!(s.player.moves.on, 2);
    }

    /// On foot on a bridge. Getting out of a car up on the bypass's bridge over Langrigg Road
    /// leaves him stood on its deck, and he walks along it; he was dropped through it to the road
    /// below, 6.6 m down (his footing knew the ground and the tops of boxes, not bridges). And
    /// on that road under the bridge he stands on the road.
    #[test]
    fn he_gets_out_on_a_bridge_and_stands_on_its_deck() {
        use crate::footing::Level;
        let (x, z) = (-905.0, 545.0);
        let mut s = alone(x, z);
        let up = |x: f32, z: f32| footing::at(x, z, Asker::Wheel, Hint::on(Level::Upper));
        let deck = up(x, z);
        let under = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        assert!(deck.level == Level::Upper && deck.y - under > 5.0, "no bridge at ({x}, {z})");
        // along the deck: the way it goes on furthest
        let run_out = |h: f32| (1..60).take_while(|k| up(x + h.sin() * *k as f32, z + h.cos() * *k as f32).level == Level::Upper).count();
        let h = (0..36).map(|k| k as f32 * PI / 18.0).max_by_key(|h| run_out(*h)).unwrap();
        let id = s.spawn_car(CarKind::Sedan, x, z, h, 0xffffff);
        let c = s.cars.iter_mut().find(|c| c.id == id).unwrap();
        (c.upper, c.driver, c.hb) = (true, Driver::Player, true);
        s.player.car = Some(id);
        for _ in 0..60 {
            s.step(&Input::default(), 1.0 / 120.0);
        }
        assert!(s.cars.iter().any(|c| c.id == id && c.upper), "the car came off the deck");
        s.exit_car();
        let mut low = f32::MAX;
        for k in 0..480 {
            // out, and then a walk along the deck
            let inp = if k > 300 { Input { fwd: 1.0, ..Default::default() } } else { Input::default() };
            s.cam.yaw = h;
            s.step(&inp, 1.0 / 120.0);
            if s.player.car.is_none() && s.player.board.is_none() {
                low = low.min(s.player.y);
            }
        }
        let p = &s.player;
        assert!(p.car.is_none() && p.board.is_none(), "never got out");
        assert!((low - deck.y).abs() < 0.3 && (p.y - up(p.x, p.z).y).abs() < 0.3, "out of the car on the bridge he went down to {:.2} m under its deck (the road below is {:.2} under)", deck.y - low, deck.y - under);
        assert!((p.x - x).hypot(p.z - z) > 1.5 && p.moves.state != Move::Air, "he did not walk along the deck");
        assert_eq!(s.rescues.count, 0);
        // and under the bridge, on the road
        let mut s = alone(x, z);
        run(&mut s, Input::default(), 0.5);
        assert!((s.player.y - under).abs() < 0.3, "under the bridge he stands {:.2} over the road", s.player.y - under);
    }

    #[test]
    fn rolls_go_left_and_right_and_walls_stop_them() {
        let (x, z) = open_spot();
        // camera behind him looking +x: his left is -z... (right = (-cy, sy) = (0, 1)) so left is -z
        let mut s = alone(x, z);
        run(&mut s, Input::default(), 0.2);
        run(&mut s, Input { roll: 1, ..Default::default() }, 1.0 / 120.0);
        assert_eq!(s.player.moves.state, Move::Roll);
        assert_eq!(s.player.moves.side, -1.0);
        assert!(s.player.moves.dodging());
        run(&mut s, Input::default(), 0.8);
        let d = s.player.moves.roll_dist;
        assert!((2.8..4.2).contains(&d), "a roll went {d} m");
        assert!(s.player.z < z - 2.5, "the left roll did not go left: dz {}", s.player.z - z);
        assert!((s.player.x - x).abs() < 0.3);

        let mut s = alone(x, z);
        run(&mut s, Input::default(), 0.2);
        run(&mut s, Input { roll: 2, ..Default::default() }, 1.0 / 120.0);
        run(&mut s, Input::default(), 0.8);
        assert!(s.player.z > z + 2.5, "the right roll did not go right");

        // Z with A held rolls left; a quick double tap of D rolls right
        let mut s = alone(x, z);
        run(&mut s, Input::default(), 0.2);
        run(&mut s, Input { roll: 4, strafe: -1.0, ..Default::default() }, 1.0 / 120.0);
        assert_eq!(s.player.moves.state, Move::Roll);
        assert!(s.player.moves.rdz < -0.9, "Z with A held did not roll left");
        let mut s = alone(x, z);
        run(&mut s, Input::default(), 0.2);
        run(&mut s, Input { strafe: 1.0, ..Default::default() }, 0.05);
        run(&mut s, Input::default(), 0.08);
        assert_ne!(s.player.moves.state, Move::Roll);
        run(&mut s, Input { strafe: 1.0, ..Default::default() }, 1.0 / 120.0);
        assert_eq!(s.player.moves.state, Move::Roll, "a double tap of D did not roll");
        assert!(s.player.moves.rdz > 0.9);
        // Z alone rolls ahead
        let mut s = alone(x, z);
        run(&mut s, Input::default(), 0.2);
        run(&mut s, Input { roll: 4, ..Default::default() }, 1.0 / 120.0);
        assert_eq!(s.player.moves.side, 0.0);

        // a wall a metre to his right: he fetches up against it
        let mut s = alone(x, z);
        let gy = ground_y(x, z);
        let k = cell_of(x, z);
        s.world.cells.get_mut(&k).unwrap().colliders.push(Collider { min_x: x - 5.0, max_x: x + 5.0, min_z: z + 1.0, max_z: z + 1.3, h: gy + 2.0, los: true });
        run(&mut s, Input::default(), 0.2);
        run(&mut s, Input { roll: 2, ..Default::default() }, 1.0 / 120.0);
        run(&mut s, Input::default(), 0.8);
        assert!(s.player.z < z + 1.0 - 0.3, "rolled into the wall: z {} (wall at {})", s.player.z, z + 1.0);

        // nor through a parked car
        let mut s = alone(x, z);
        s.spawn_car(CarKind::Sedan, x, z + 2.0, PI / 2.0, 0xffffff);
        run(&mut s, Input::default(), 0.2);
        run(&mut s, Input { roll: 2, ..Default::default() }, 1.0 / 120.0);
        run(&mut s, Input::default(), 0.8);
        assert!(s.player.z < z + 2.0 - 0.8, "rolled through a car: z {}", s.player.z);
    }

    /// A car coming straight at him: standing there he is knocked down, a roll takes him out of its way.
    #[test]
    fn a_roll_gets_him_out_of_the_way_of_a_car() {
        let (x, z) = open_spot();
        for roll in [false, true] {
            let mut s = alone(x - 6.0, z);
            run(&mut s, Input::default(), 0.2);
            let id = s.spawn_car(CarKind::Hatch, x + 8.0, z, -PI / 2.0, 0xffffff);
            let i = s.car_index(id).unwrap();
            s.cars[i].hb = false;
            s.cars[i].vx = -12.0;
            s.cars[i].throttle = 0.25;
            run(&mut s, Input::default(), 0.25);
            if roll {
                run(&mut s, Input { roll: 2, ..Default::default() }, 1.0 / 120.0);
            }
            let mut down = false;
            for _ in 0..240 {
                run(&mut s, Input::default(), 1.0 / 120.0);
                down |= s.player.rag.is_some();
            }
            assert_eq!(down, !roll, "rolled: {roll}, knocked down: {down}");
        }
    }

    /// ROLLRISE: a dodge roll gathers its speed from what he was doing over its first frames
    /// (from a stand, its first frame is not at the roll's full speed) and covers as much
    /// ground, within 5 %, in the same time as the roll at full speed from its first frame
    /// (the rule `rollrise` off), from a stand, to the side, and out of a run.
    #[test]
    fn a_roll_gathers_its_speed_and_goes_as_far_in_the_same_time() {
        let (x, z) = open_spot();
        for (what, fwd, roll) in [("stand, ahead", 0.0, 4), ("stand, right", 0.0, 2), ("run, ahead", 1.0, 4), ("run, left", 1.0, 1)] {
            let mut got = [(0.0f32, 0.0f32, 0.0f32); 2];
            for (k, on) in [false, true].into_iter().enumerate() {
                crate::compare::set(crate::compare::Rule::Rollrise, on);
                let mut s = alone(x, z);
                run(&mut s, Input::default(), 0.2);
                run(&mut s, Input { fwd, ..Default::default() }, 1.0);
                run(&mut s, Input { fwd, roll, ..Default::default() }, 1.0 / 120.0);
                assert_eq!(s.player.moves.state, Move::Roll, "{what}: no roll");
                let first = s.player.moves.vx.hypot(s.player.moves.vz);
                let mut secs = 1.0 / 120.0;
                while s.player.moves.state == Move::Roll && secs < 2.0 {
                    run(&mut s, Input { fwd, ..Default::default() }, 1.0 / 120.0);
                    secs += 1.0 / 120.0;
                }
                got[k] = (s.player.moves.roll_dist, secs, first);
            }
            crate::compare::set(crate::compare::Rule::Rollrise, true);
            let ((d0, t0, v0), (d1, t1, v1)) = (got[0], got[1]);
            assert!((d1 - d0).abs() < 0.05 * d0, "{what}: the roll went {d1:.2} m, {d0:.2} m as before");
            assert!((t1 - t0).abs() < 0.02, "{what}: the roll took {t1:.3} s, {t0:.3} s as before");
            if fwd == 0.0 {
                assert!(v0 > 7.0 && v1 < 0.5 * v0, "{what}: his first frame's speed {v1:.2} m/s ({v0:.2} as before)");
            }
            eprintln!("{what}: {d0:.2} m -> {d1:.2} m in {t0:.3} s -> {t1:.3} s, first frame {v0:.2} -> {v1:.2} m/s");
        }
    }

    #[test]
    fn a_long_fall_still_ends_in_a_heap() {
        let (x, z) = open_spot();
        let mut s = alone(x, z);
        run(&mut s, Input::default(), 0.2);
        // dropped from 9 m
        s.player.y += 9.0;
        run(&mut s, Input::default(), 1.0 / 120.0);
        assert_eq!(s.player.moves.state, Move::Air);
        run(&mut s, Input::default(), 1.5);
        assert_eq!(s.player.moves.last_land, "fall");
        assert!(s.player.rag.is_some(), "a 9 m fall did not knock him down");
        assert!(s.player.hp < 100.0);
        // from 4 m he rolls out of it on his feet
        let mut s = alone(x, z);
        run(&mut s, Input::default(), 0.2);
        s.player.y += 4.0;
        run(&mut s, Input::default(), 1.0 / 120.0);
        run(&mut s, Input::default(), 1.2);
        assert!(s.player.rag.is_none());
        assert_eq!(s.player.moves.last_land, "rollout");
    }

    /// Lists garden walls and hedges near the start, for scenarios: thin boxes 0.8-2 m high
    /// with room to run at them. `cargo test -p chore_core --release moves_walls -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn moves_walls() {
        let s = Sim::new(7);
        // (distance from the start, middle, thickness, length, height, heading along it)
        let mut found: Vec<(f32, f32, f32, f32, f32, f32, f32)> = vec![];
        let mut take = |cx: f32, cz: f32, w: f32, l: f32, top: f32, along: f32| {
            let h = top - ground_y(cx, cz);
            let d = (cx + 72.0).hypot(cz - 16.0);
            if w < 0.8 && l > 2.5 && (0.5..2.5).contains(&h) && d < 150.0 {
                found.push((d, cx, cz, w, l, h, along));
            }
        };
        for (_, c) in s.world.cells.iter() {
            for b in &c.colliders {
                let (sx, sz) = (b.max_x - b.min_x, b.max_z - b.min_z);
                take((b.min_x + b.max_x) * 0.5, (b.min_z + b.max_z) * 0.5, sx.min(sz), sx.max(sz), b.h, if sx > sz { PI / 2.0 } else { 0.0 });
            }
            for o in &c.obbs {
                let (dx, dz) = if o.hx > o.hz { (o.ax, o.az) } else { (-o.az, o.ax) };
                take(o.cx, o.cz, o.hx.min(o.hz) * 2.0, o.hx.max(o.hz) * 2.0, o.h, dx.atan2(dz));
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("{} walls", found.len());
        for f in found.iter().take(30) {
            println!("wall at ({:.1}, {:.1}) thick {:.2} long {:.1} high {:.2} runs along heading {:.3}", f.1, f.2, f.3, f.4, f.5, f.6);
        }
    }

    #[test]
    fn sprinting_runs_out_of_breath_and_gets_it_back() {
        let (x, z) = open_spot();
        let mut s = alone(x - 30.0, z);
        // round and round in a circle so he stays in the open: turn the camera as he runs
        let mut low = 1.0f32;
        for _ in 0..(7.0 * 120.0) as usize {
            s.cam.yaw += 1.0 / 120.0 * 1.2;
            s.step(&Input { fwd: 1.0, sprint: true, ..Default::default() }, 1.0 / 120.0);
            low = low.min(s.player.moves.stamina);
        }
        assert!(low < 0.05 && s.player.moves.blown, "never blown: {low}");
        let v = s.player.moves.vx.hypot(s.player.moves.vz);
        assert!(v < BLOWN + 0.3, "still sprinting flat out blown: {v}");
        run(&mut s, Input::default(), 4.5);
        assert!(s.player.moves.stamina > 0.95, "breath back to {}", s.player.moves.stamina);
    }

    /// On the bypass's bridge over Langrigg Road he runs at each parapet and is stopped by it,
    /// still up on the deck: he ran through it, drawn but solid only to vehicles, and dropped
    /// 6.6 m to the road. (A jump that clears its height clears it, as it does a wall's.)
    #[test]
    fn the_parapet_of_a_bridge_stops_him() {
        use crate::footing::Level;
        let (x, z) = (-905.0, 545.0);
        let up = |x: f32, z: f32| footing::at(x, z, Asker::Wheel, Hint::on(Level::Upper));
        let deck = up(x, z);
        let under = footing::at(x, z, Asker::Walker, Hint::NONE).y;
        assert!(deck.level == Level::Upper && deck.y - under > 5.0, "no bridge at ({x}, {z})");
        // along the deck: the way the bypass runs, the dual carriageway of the two roads there
        let n = crate::roads::net();
        let bypass = n.nearest_where(x, z, 30.0, |_, e| e.class.median() > 0.0).expect("the bypass");
        let (class, dir) = (n.edges[bypass.edge as usize].class, n.edges[bypass.edge as usize].at(bypass.s).1);
        // (its parapets' inner faces stand this far from its middle)
        let face = class.half() + class.verge() - 0.3;
        let h = dir[0].atan2(dir[1]);
        for side in [-1.0f32, 1.0] {
            // (from the outside lane of each carriageway: the reservation's barrier is between them)
            let across = h + side * PI / 2.0;
            let (x0, z0) = (x + across.sin() * 8.0, z + across.cos() * 8.0);
            let mut s = alone(x0, z0);
            s.player.y = up(x0, z0).y;
            (s.player.heading, s.cam.yaw) = (across, across);
            let mut far = 0.0f32;
            for _ in 0..(4.0 * 120.0) as usize {
                s.humans.clear();
                s.cars.clear();
                s.step(&Input { fwd: 1.0, sprint: true, ..Default::default() }, 1.0 / 120.0);
                let p = &s.player;
                far = far.max(n.nearest_where(p.x, p.z, 60.0, |k, _| k == bypass.edge).map_or(f32::MAX, |hit| hit.off.abs()));
                assert!(p.y > deck.y - 0.3, "running at the parapet he went off the deck: {:.1} m from its middle, {:.2} m under it", (p.x - x).hypot(p.z - z), deck.y - p.y);
            }
            assert!(far > face - 1.0 && far < face - RADIUS + 0.15, "he got {far:.2} m from the middle of the deck (the parapet's face is at {face:.2})");
        }
    }

    /// Under Skelby Viaduct. From the field east of it he runs west under its arches and out
    /// into the field beyond, on the land all the way: never lifted to the deck 11 m over him,
    /// never put back by the rescue, and drawn where he is. (He was stopped at the line of the
    /// parapet overhead, a box with no underside.) Where a pier is in his way he is stopped by
    /// the pier.
    #[test]
    fn he_runs_under_the_viaduct() {
        let land = |x: f32, z: f32| crate::roads::ground::land(x, z);
        let mut through = 0;
        for z in [-880.0f32, -889.0, -897.0, -905.0] {
            let mut s = alone(-1300.0, z);
            (s.player.heading, s.cam.yaw) = (-PI / 2.0, -PI / 2.0);
            let deck = footing::at(-1320.0, z, Asker::Walker, Hint::NONE).y;
            assert!(deck - land(-1320.0, z) > 8.0, "no viaduct over ({}, {z})", -1320.0);
            for _ in 0..(8.0 * 120.0) as usize {
                s.humans.clear();
                s.cars.clear();
                s.step(&Input { fwd: 1.0, sprint: true, ..Default::default() }, 1.0 / 120.0);
                let p = &s.player;
                assert!((p.y - land(p.x, p.z)).abs() < 0.6, "at ({:.1}, {:.1}) he is at {:.2}, the land at {:.2} (the deck at {deck:.2})", p.x, p.z, p.y, land(p.x, p.z));
                assert_eq!(footing::at(p.x, p.z, Asker::Feet, Hint::at(p.y)).y.max(p.y), p.y.max(land(p.x, p.z)), "drawn off the land at ({:.1}, {:.1})", p.x, p.z);
            }
            assert_eq!(s.rescues.count, 0, "{}", s.rescues.last);
            through += usize::from(s.player.x < -1335.0);
        }
        assert!(through >= 2, "he got under the viaduct and out the far side on {through} of 4 lines");
    }

    /// On the pier everyone is where he is drawn, on its deck: the player walks onto it from the
    /// promenade and up its ramp, and a townsperson stood at its head is on the planks (she was
    /// simulated on the sands 3.2 m under them and only drawn up there: whatever went by her
    /// height, a shot, a look, a camera, missed her). Set down on the sands under it, he stays
    /// under it and is drawn there, not put up through the deck.
    #[test]
    fn people_on_the_pier_are_on_its_deck() {
        use crate::town::{pier_z, PIER_HEAD, PIER_Y};
        use crate::world::BEACH0;
        let cz = pier_z().expect("a pier");
        let floor = |x: f32, y: f32| footing::at(x, cz, Asker::Walker, Hint::at(y)).y;
        // on from the promenade, up the ramp and out along it
        let mut s = alone(BEACH0 - 3.0, cz);
        let mut far = 0.0f32;
        for _ in 0..(18.0 * 120.0) as usize {
            s.humans.clear();
            let was = s.player.y;
            s.step(&Input { fwd: 1.0, sprint: true, ..Default::default() }, 1.0 / 120.0);
            let p = &s.player;
            // (the ramp's foot is level with the promenade's paving, a skin over the land he walks on there)
            assert!((p.y - was).abs() < 0.12 && p.moves.state != Move::Air, "a step of {:.2} m at x {:.1}", p.y - was, p.x);
            assert!((p.y - floor(p.x, f32::NEG_INFINITY)).abs() < 0.05, "at x {:.1} he is at {:.2}, the deck at {:.2}", p.x, p.y, floor(p.x, f32::NEG_INFINITY));
            far = far.max(p.x);
        }
        assert!(far > BEACH0 + 45.0 && (s.player.y - PIER_Y).abs() < 0.05, "he got to x {far:.1}, y {:.2}", s.player.y);
        // a townsperson at its head: on the deck where she is put, and as she walks about
        let mut s = alone(PIER_HEAD + 4.0, cz);
        s.player.y = PIER_Y;
        let i = s.spawn_human(HKind::Ped, PIER_HEAD + 8.0, cz + 2.0);
        assert!((s.humans[i].y - PIER_Y).abs() < 1e-3, "put on the pier at {:.2}", s.humans[i].y);
        (s.humans[i].tx, s.humans[i].tz) = (PIER_HEAD + 2.0, cz - 3.0);
        for _ in 0..600 {
            s.step(&Input::default(), 1.0 / 120.0);
            let h = &s.humans[i];
            assert!((h.y - PIER_Y).abs() < 1e-3, "she is at {:.2} at {:.1}, {:.1}", h.y, h.x, h.z);
            assert_eq!(footing::at(h.x, h.z, Asker::Feet, Hint::at(h.y)).y, h.y, "drawn where she is not");
        }
        // under it on the sands: he stays there, and is drawn there
        let x = BEACH0 + 40.0;
        let sand = ground_y(x, cz);
        assert!(PIER_Y - sand > 2.5);
        let mut s = alone(x, cz);
        s.player.y = sand;
        run(&mut s, Input { fwd: 1.0, ..Default::default() }, 1.0);
        let p = &s.player;
        assert!((p.y - ground_y(p.x, p.z)).abs() < 0.05 && p.x > x + 0.5, "under the pier he is at {:.2}, the sands at {:.2}", p.y, ground_y(p.x, p.z));
        assert_eq!(footing::at(p.x, p.z, Asker::Feet, Hint::at(p.y)).y, p.y, "drawn up on the deck from under it");
    }

    /// On Skelby Viaduct's deck, by its south end where the bays under it are filled, he runs into
    /// the parapet and stops there; he is not thrown over it to the field 10 m below (P47).
    #[test]
    fn the_parapet_of_the_viaduct_stops_him_at_its_ends_too() {
        for z in [-760.0f32, -783.5, -850.0] {
            let mut s = alone(-1322.6, z);
            let y0 = s.player.y;
            s.player.heading = -PI / 2.0;
            s.cam.yaw = -PI / 2.0;
            run(&mut s, Input { fwd: 1.0, sprint: true, ..Default::default() }, 2.5);
            assert!((s.player.y - y0).abs() < 0.3 && s.player.x > -1329.0, "at z {z} he went over the parapet: {:.1},{:.1} at y {:.1} (deck {y0:.1})", s.player.x, s.player.z, s.player.y);
        }
    }
}
