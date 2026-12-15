//! The scramblers (`CarKind::Moto`, assets/moto.py, `sim/moto.rs`): the bike leaned into its
//! turns, up on its back wheel, down on its side or on its side stand (flicked up when it is
//! ridden or held up); the forks turning on the steering axis with the front wheel in them, as far
//! as `Car::lock` says, the wheels rolling, the suspension giving as somebody lands on it; and
//! whoever rides it astride it, hands on the grips and feet on the pegs, leaning forward over the
//! bars (a lad from the recs, `scramblers.rs`, or the player: `rider_gait`, posed by
//! `sync_player`), a foot put down when it stops or turns tight at walking pace. Getting on and
//! off it is posed here too (`mount_gait`, after `sim/moto/mount.rs`). Drawn here rather than
//! with the cars (`sync_cars` passes them by).
use super::*;
use crate::sim::moto::{hips, track, Way};

/// Bikes further off than this are not drawn; their riders are drawn nearer than `RIDER_VIEW`.
const VIEW: f32 = 260.0;
const RIDER_VIEW: f32 = 90.0;

type Frame = (V3, UnitQuaternion<f32>);

/// The bike's meshes and the numbers its rider is posed by, in the model's frame (assets/CARS.md:
/// +x ahead, +y up, +z its right) unless said.
pub(super) struct MotoSurf {
    tex: usize,
    body: Mesh,
    paint: Option<Mesh>,
    fork: Mesh,
    fork_paint: Option<Mesh>,
    fork_at: V3,
    /// the steering axis, upwards
    axis: Vector3<f32>,
    wheels: [(Mesh, V3); 2],
    /// the side stand (made here: the model has none), hanging from `STAND_AT`
    stand: Mesh,
    /// in the vehicle's frame (x to its left, y up, z ahead): the rider's hip point, the grips
    /// (left first), the pegs (left first), and where the hands go on the front number board
    /// vaulting it from in front (his left hand first: the bike's right)
    seat: V3,
    bars: [V3; 2],
    pegs: [V3; 2],
    board: [V3; 2],
}

/// What somebody astride a machine is posed by (`rider_gait`): the bike's rider, and the farm
/// quad's and tractor's (`render/farmgfx.rs`). The hip point, the grips and the foot rests (left
/// first) are in the vehicle's frame (x to its left, y up, z ahead); the steering's pivot and
/// its axis (upwards) in the model's (+x ahead, +y up, +z its right).
#[derive(Clone, Copy)]
pub(super) struct Astride {
    pub(super) seat: V3,
    pub(super) bars: [V3; 2],
    pub(super) pegs: [V3; 2],
    pub(super) fork_at: V3,
    pub(super) axis: Vector3<f32>,
}

impl MotoSurf {
    fn astride(&self) -> Astride {
        Astride { seat: self.seat, bars: self.bars, pegs: self.pegs, fork_at: self.fork_at, axis: self.axis }
    }
}

/// Where the side stand hangs from (the model's frame), and how long it is.
fn stand_at() -> V3 {
    v3(-0.12, 0.33, -0.13)
}
const STAND_LEN: f32 = 0.33;

fn moto_surf() -> MotoSurf {
    let i = CarKind::Moto as usize;
    let models = meshgen::car_models(i);
    let part = |name: &str| models.iter().find(|m| m.name == name);
    let mesh = |name: &str| part(name).map(|m| m.geo.clone().build());
    let body = mesh("body").expect("car_moto has no body");
    let fork_at = part("fork").map_or(v3(0.39, 0.99, 0.0), |m| m.pivot);
    let info = meshgen::car_info(i);
    // (the .json's axis points down the forks, in the vehicle's frame: back into the model's)
    let axis = info.and_then(|n| n.steer_axis).map_or(Vector3::new(-0.438, 0.899, 0.0), |a| -Vector3::new(a.z, a.y, -a.x)).normalize();
    let wheel = |name: &str| part(name).map(|m| (m.geo.clone().build(), m.pivot)).unwrap_or_else(|| panic!("car_moto has no {name}"));
    let two = |v: &[V3], or: [V3; 2]| if v.len() >= 2 { [v[0], v[1]] } else { or };
    let stand = {
        let mut g = Geo::default();
        g.uv_fix = Some(crate::meshgen::pal_uv(0x2b2b2d));
        g.cuboid(v3(0.0, -STAND_LEN * 0.5, 0.0), v3(0.028, STAND_LEN, 0.022));
        g.cuboid(v3(0.0, -STAND_LEN, 0.0), v3(0.07, 0.014, 0.045));
        g.build()
    };
    MotoSurf {
        tex: meshgen::car_tex(i),
        body,
        paint: mesh("body_paint"),
        fork: mesh("fork").expect("car_moto has no fork"),
        fork_paint: mesh("fork_paint"),
        fork_at,
        axis,
        wheels: [wheel("wheel_f"), wheel("wheel_r")],
        stand,
        seat: info.map_or(v3(0.0, 1.03, -0.2), |n| n.seat),
        bars: two(info.map_or(&[][..], |n| &n.bars), [v3(0.34, 1.22, 0.29), v3(-0.34, 1.22, 0.29)]),
        pegs: two(info.map_or(&[][..], |n| &n.pegs), [v3(0.2, 0.385, -0.05), v3(-0.2, 0.385, -0.05)]),
        board: [v3(-0.11, 1.05, 0.52), v3(0.11, 1.05, 0.52)],
    }
}

/// A bike as drawn: its root, the model under it, the fork (the front wheel in it), the back
/// wheel, the side stand, and a lad on it.
struct MotoGfx {
    root: H,
    fork: H,
    wheels: [H; 2],
    stand: H,
    rider: Option<(Look, HumanGfx)>,
    /// the fork's turn as drawn, radians (eased after the bars)
    lock: f32,
    /// the stand: 1 down, 0 flicked up
    stand_k: f32,
    /// each foot (left, right) put down off its peg, 0..1
    dab: [f32; 2],
    /// its lean, its front's pitch and each foot's put down as drawn, eased (`Drawn`)
    drawn: Drawn,
}

/// What the rule `motohead` eases of a bike as drawn, each on a critically damped spring (value,
/// rate). The simulation's lean (`Car::lean`) goes over on a spring whose rate is cut off at the
/// most it rolls, and its front (`Car::pitch`) goes up and comes down at a set rate, each started
/// and stopped in a frame; a foot was put down, and his hips slid over to it, as a first-order lag
/// from a step; and the ground it stands on creases (its height's rise, the slope under its back
/// tyre up on that wheel and the ground's lie across, each changing in a frame): each a kink in
/// the curve that his head, a metre and more above the tyres, took as a kick (the audit's
/// `jerk_peak` on the head, 5,000 to 32,000 m/s^3 in `moto.*`). Drawn after them on springs (its
/// height on its own: `ride`) the bike's handling is the simulation's as ever; only the picture
/// is eased. Off, drawn as the simulation has it, the feet on the lag as before.
#[derive(Clone, Copy, Default)]
struct Drawn {
    lean: (f32, f32),
    pitch: (f32, f32),
    dab: [(f32, f32); 2],
    /// his hips slid over towards a foot put down at a stop (+ its left), 0..1 of the way
    slide: (f32, f32),
    /// the slope under its back tyre (`rear_slope`), which pitches it up on its back wheel, and
    /// the ground's normal under it across (x, z), which stands it
    slope: (f32, f32),
    normal: [(f32, f32); 2],
    /// its height on its springs: where it is, how fast it rises and how fast that changes
    /// (`Drawn::ride`), and the height its tyres would hold it at the frame before
    body: (f32, f32, f32),
    held_at: Option<f32>,
    /// whether it has been drawn yet (the first frame takes the simulation's as it is)
    set: bool,
}

/// How briskly the drawn lean, pitch and feet follow (`blend::spring`'s stiffness: most of the
/// way in about `4 / it` seconds, lagging a steady roll by `2 / it`). The lean is the stiffest,
/// lagging the turn it makes by about a tenth of a second; the front's set rate is eased a
/// little more; the feet as quickly as the lag they replace (7 a second) put them down. A lad's
/// bike (his steering all or nothing, `scramblers.rs`) is eased a little more.
const LEAN_OMEGA: f32 = 22.0;
const LAD_LEAN_OMEGA: f32 = 16.0;
const PITCH_OMEGA: f32 = 16.0;
const DAB_OMEGA: f32 = 14.0;
/// The ground under it as it stands on it: the slope under its back tyre up on that wheel, and
/// the ground's lie across (`Under`).
const SLOPE_OMEGA: f32 = 12.0;
/// Its springs (`Drawn::ride`): how briskly its height follows what its tyres stand on.
const BODY_OMEGA: f32 = 20.0;

impl Drawn {
    /// One frame of the bike `c` towards the simulation's lean and pitch, the feet asked for
    /// (`dab`) and how far it is stood still (`still`: stopped on a foot it leans a little onto
    /// it and he slides over to it). With the rule off, the simulation's as it is and the feet on
    /// their lag, the slide by how still it is that frame, as before; the same while nobody
    /// rides it or somebody is getting on or off it (`held`: the mount is posed to the bike as
    /// the simulation has it), from where each springs off at rest once it is ridden.
    fn step(&mut self, c: &Car, dab: [f32; 2], still: f32, held: bool, dt: f32) {
        if !crate::compare::on(crate::compare::Rule::Motohead) || !self.set || held {
            for k in 0..2 {
                self.dab[k].0 += (dab[k] - self.dab[k].0) * (dt * 7.0).min(1.0);
                self.dab[k].1 = 0.0;
            }
            let slide = (self.dab[0].0 - self.dab[1].0) * still;
            (self.lean, self.pitch, self.slide, self.set) = ((c.lean + slide * 0.14, 0.0), (c.pitch, 0.0), (slide, 0.0), true);
            // (what is under it is asked only with the rule on, and the slope under its back
            // tyre only while it is ridden: it pitches nothing until it is up on that wheel)
            if crate::compare::on(crate::compare::Rule::Motohead) {
                let n = c.footing().normal();
                (self.slope, self.normal) = ((0.0, 0.0), [(n.x, 0.0), (n.z, 0.0)]);
            }
            self.held_at = None;
            return;
        }
        blend::spring(&mut self.slope.0, &mut self.slope.1, rear_slope(c), SLOPE_OMEGA, dt);
        let n = c.footing().normal();
        for (k, to) in [n.x, n.z].into_iter().enumerate() {
            blend::spring(&mut self.normal[k].0, &mut self.normal[k].1, to, SLOPE_OMEGA, dt);
        }
        // (the slide and the lean onto the foot go by the feet asked for, each on its spring:
        // taken from the feet as drawn times how still it is, the hips went over in the three
        // frames it takes to pull away past walking pace)
        blend::spring(&mut self.slide.0, &mut self.slide.1, (dab[0] - dab[1]) * still, DAB_OMEGA, dt);
        let omega = if c.driver == Driver::Ai { LAD_LEAN_OMEGA } else { LEAN_OMEGA };
        blend::spring(&mut self.lean.0, &mut self.lean.1, c.lean + self.slide.0 * 0.14, omega, dt);
        blend::spring(&mut self.pitch.0, &mut self.pitch.1, c.pitch, PITCH_OMEGA, dt);
        for k in 0..2 {
            blend::spring(&mut self.dab[k].0, &mut self.dab[k].1, dab[k], DAB_OMEGA, dt);
        }
    }

    /// What it stands on as drawn.
    fn under(&self) -> Under {
        let (x, z) = (self.normal[0].0, self.normal[1].0);
        Under { slope: self.slope.0, normal: Vector3::new(x, (1.0 - x * x - z * z).max(0.04).sqrt(), z) }
    }

    /// Its body on its springs: the height `y` its tyres hold it at this frame, and how far
    /// under that it is drawn (metres; its tyres stay where they are). It follows that height
    /// and its rise exactly up and down a steady slope and over a hump, and where the ground
    /// creases (the rise changing in a frame) it gives and comes back, as its forks and shock
    /// would, its rise eased and never kicked: a third-order follower (all three poles at
    /// `BODY_OMEGA`, its rise and height fed forward: none of a steady slope's lag), stepped four
    /// times a frame. With the rule off, while held, and on the first frame, none.
    fn ride(&mut self, y: f32, held: bool, dt: f32) -> f32 {
        let rise = self.held_at.map_or(0.0, |was| (y - was) / dt.max(1e-4));
        if !crate::compare::on(crate::compare::Rule::Motohead) || held || self.held_at.is_none() || dt <= 0.0 {
            self.body = (y, rise, 0.0);
            self.held_at = Some(y);
            return 0.0;
        }
        let w = BODY_OMEGA;
        let n = 4;
        let h = dt / n as f32;
        let (mut p, mut v, mut a) = self.body;
        let was = self.held_at.unwrap();
        for i in 0..n {
            // (the height asked at the start of the step, along the frame's straight line, as
            // the body's own is: taken at its end, it lagged a steady slope by its rise a step)
            let t = was + (y - was) * i as f32 / n as f32;
            let j = w * w * w * (t - p) + 3.0 * w * w * (rise - v) - 3.0 * w * a;
            a += j * h;
            v += a * h;
            p += v * h;
        }
        self.body = (p, v, a);
        self.held_at = Some(y);
        y - p
    }
}

#[derive(Default)]
pub(crate) struct Motos {
    surf: Option<Rc<MotoSurf>>,
    bikes: HashMap<u32, MotoGfx>,
    /// The bike the player is getting on or off: its id, its frame as drawn, and the same stood
    /// upright on the ground (`mount_gait`).
    board: Option<(u32, Frame, Frame)>,
    /// The bike he rides: his feet put down, his hips slid over towards the one down, and its
    /// front's pitch as drawn.
    player_dab: ([f32; 2], f32, f32),
    /// How the riders sit to what their bikes do (`render/motolife.rs`).
    pub(super) life: super::motolife::MotoLife,
}

/// The bikes' posing (`render::POSING`): with the street, after the cars have said where the
/// player sits, which this puts right when he is on a bike.
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Street, |r, cx| {
    if let Some(seat) = r.sync_motos(cx.scene, cx.sim, cx.board, cx.dt) {
        if let Some(s) = cx.seats.as_mut() {
            s.in_car = Some(seat);
        }
    }
})];

/// Where a bike stands and how it is turned (+z ahead, +x its left, as `car_frame`): on the
/// slope under it, leaned over by `lean` (`Car::lean`, and as drawn a little more towards a foot
/// put down) about the line its tyres touch the ground along, its front up by `pitch` (`Car::pitch`
/// as drawn: `Drawn`; up on its back wheel, pitched about it by the slope `under` it, `on_wheels`,
/// as drawn or with `None` as it is) about the back tyre (`rear` ahead of the middle, negative), and lifted a little as it goes down on
/// its side, by as much as rests what sticks out furthest on that side (a grip, a peg, the
/// exhaust) on the ground (`down_lift`).
pub(crate) fn moto_frame(c: &Car, rear: f32, lean: f32, pitch: f32, under: Option<Under>) -> Frame {
    let (stood, y) = if crate::compare::on(crate::compare::Rule::Motowheels) {
        on_wheels(c, pitch, under.unwrap_or_else(|| Under::of(c)))
    } else {
        (UnitQuaternion::rotation_between(&Vector3::y(), &c.footing().normal()).unwrap_or_else(UnitQuaternion::identity) * rot_y(c.h), c.footing().y)
    };
    let base = stood * rot_z(-lean);
    let q = base * rot_x(-pitch);
    let back = v3(0.0, 0.0, rear);
    let at = v3(c.x, y + down_lift(c.lean > 0.0) * c.down, c.z) + base * back - q * back;
    (at, q)
}

/// How far ahead of the bike's middle its front tyre touches the ground, and its back tyre
/// (negative), metres: the wheels' hubs in the model, once.
fn wheel_z() -> [f32; 2] {
    static Z: std::sync::OnceLock<[f32; 2]> = std::sync::OnceLock::new();
    *Z.get_or_init(|| {
        let models = meshgen::car_models(CarKind::Moto as usize);
        let x = |name: &str, or: f32| models.iter().find(|m| m.name == name).map_or(or, |m| m.pivot.x);
        [x("wheel_f", 0.74), x("wheel_r", -0.74)]
    })
}

/// A bike stood on its two tyres (the rule `motowheels`): its heading, pitched by the line from
/// what its back tyre stands on to what its front one does, and across by the slope under its
/// middle; and the height of that line under its middle. (Stood on the slope under its middle,
/// sampled 1.5 m either way, a tyre went into the bank of a dip as long as the bike, and where
/// that slope gave way to the step rule (`Footing::normal`) it was stood level in one frame.)
/// Up on its back wheel by `pitch` (with the rule `motohead`), what is under the front tyre in
/// the air no longer pitches it: it is pitched about its back tyre by the slope under that tyre
/// (`Under`, as drawn: `Drawn`), so a crease under either tyre turns it over a few frames and
/// not in one. Across, it is stood by the ground's normal in `Under` (as drawn, a facet's edge
/// under it does not roll it in a frame).
fn on_wheels(c: &Car, pitch: f32, under: Under) -> (UnitQuaternion<f32>, f32) {
    let [zf, zr] = wheel_z();
    let hint = Hint::on(c.upper.into());
    let ahead = Vector3::new(c.h.sin(), 0.0, c.h.cos());
    let ground = |d: f32| footing::at(c.x + ahead.x * d, c.z + ahead.z * d, Asker::Wheel, hint).y;
    // (the tyres touch nearer the middle across the ground the steeper the bike is pitched)
    let (mut sin, mut yf, mut yr) = (0.0f32, 0.0, 0.0);
    for _ in 0..2 {
        let cos = (1.0 - sin * sin).sqrt();
        (yf, yr) = (ground(zf * cos), ground(zr * cos));
        sin = ((yf - yr) / (zf - zr)).clamp(-0.8, 0.8);
    }
    let up = if crate::compare::on(crate::compare::Rule::Motohead) { smooth(pitch, 0.02, 0.12) } else { 0.0 };
    if up > 0.0 {
        let slope = under.slope;
        sin += ((slope / (1.0 + slope * slope).sqrt()).clamp(-0.8, 0.8) - sin) * up;
        yf = yr + sin * (zf - zr);
    }
    let fwd = ahead * (1.0 - sin * sin).sqrt() + Vector3::y() * sin;
    let n = under.normal;
    let up = (n - fwd * n.dot(&fwd)).normalize();
    let left = up.cross(&fwd);
    let q = UnitQuaternion::from_rotation_matrix(&Rotation3::from_matrix_unchecked(Matrix3::from_columns(&[left, up, fwd])));
    (q, yr + (yf - yr) * -zr / (zf - zr))
}

/// Up on its back wheel, the ground under the back tyre is taken this far either side of it
/// (metres: half the wheelbase) for the slope it stands on (`on_wheels`).
const REAR_SLOPE: f32 = 0.74;

/// What a bike stands on as it is drawn (`on_wheels`): the slope (rise over run) under its back
/// tyre, over `REAR_SLOPE` either side of it, and the ground's normal under its middle.
#[derive(Clone, Copy)]
pub(crate) struct Under {
    slope: f32,
    normal: Vector3<f32>,
}

impl Under {
    fn of(c: &Car) -> Under {
        Under { slope: rear_slope(c), normal: c.footing().normal() }
    }
}

fn rear_slope(c: &Car) -> f32 {
    let zr = wheel_z()[1];
    let hint = Hint::on(c.upper.into());
    let ground = |d: f32| footing::at(c.x + c.h.sin() * d, c.z + c.h.cos() * d, Asker::Wheel, hint).y;
    (ground(zr + REAR_SLOPE) - ground(zr - REAR_SLOPE)) / (2.0 * REAR_SLOPE)
}

/// The model's every point in the vehicle's frame (x to its left, y up, z ahead), the bars
/// straight: the body at the model's origin, the fork and the wheels on their pivots.
fn moto_points() -> Vec<V3> {
    let models = meshgen::car_models(CarKind::Moto as usize);
    let fork_at = models.iter().find(|m| m.name == "fork").map_or(V3::zeros(), |m| m.pivot);
    let turn = rot_y(-PI / 2.0);
    let mut out = vec![];
    for m in models {
        let at = match m.name.as_ref() {
            "fork" | "fork_paint" => fork_at,
            "wheel_f" | "wheel_r" => m.pivot,
            _ => V3::zeros(),
        };
        out.extend(m.geo.v.iter().map(|v| turn * (at + v.position)));
    }
    out
}

/// How far a bike lying on its left side (or its right) is lifted, metres: over on its side by
/// `moto::DOWN_LEAN` about the line its tyres stood on, what sticks out furthest on that side
/// would be this far under the ground. From the model, once.
pub(crate) fn down_lift(left: bool) -> f32 {
    static LIFT: std::sync::OnceLock<[f32; 2]> = std::sync::OnceLock::new();
    let lift = LIFT.get_or_init(|| {
        let pts = moto_points();
        [1.0f32, -1.0].map(|side| {
            let q = rot_z(-side * crate::sim::moto::DOWN_LEAN);
            (-pts.iter().map(|p| (q * p).y).fold(f32::MAX, f32::min)).max(0.0)
        })
    });
    lift[usize::from(!left)]
}

/// A point of the bars (a grip, the number board) where they are turned to `lock`, in the
/// vehicle's frame.
fn turned(s: &MotoSurf, lock: f32, b: V3) -> V3 {
    turned_about(s.fork_at, s.axis, lock, b)
}

/// A point `b` of whatever turns with the steering (the vehicle's frame), turned by `lock` about
/// the steering's `axis` through `fork_at` (both in the model's frame).
pub(super) fn turned_about(fork_at: V3, axis: Vector3<f32>, lock: f32, b: V3) -> V3 {
    let turn = UnitQuaternion::from_axis_angle(&nalgebra::Unit::new_normalize(Vector3::new(-axis.z, axis.y, axis.x)), lock);
    let pivot = v3(-fork_at.z, fork_at.y, fork_at.x);
    pivot + turn * (b - pivot)
}

/// The thigh (forward of straight down), knee bend and thigh turn out (towards +x) that put a
/// foot `d` from its hip, in the figure's own space (x his left, y up, z ahead).
pub(super) fn leg_ik(d: V3) -> (f32, f32, f32) {
    let splay = d.x.atan2(-d.y);
    let down = d.x.hypot(d.y).max(0.05);
    let l = d.z.hypot(down).clamp(0.2, KNEE + FOOT - 0.01);
    let at_hip = ((KNEE * KNEE + l * l - FOOT * FOOT) / (2.0 * KNEE * l)).clamp(-1.0, 1.0).acos();
    let at_knee = ((KNEE * KNEE + FOOT * FOOT - l * l) / (2.0 * KNEE * FOOT)).clamp(-1.0, 1.0).acos();
    (d.z.atan2(down) + at_hip, PI - at_knee, splay)
}

/// As `leg_ik`, for the left leg as a sat figure draws it: turned out at the hip by `TOE_OUT`
/// before the knees go out, which carries a foot that is ahead of the hip out to the side.
fn leg_to_peg(d: V3) -> (f32, f32, f32) {
    let (sa, ca) = TOE_OUT.sin_cos();
    let ahead = d.z / ca;
    let (out, across) = (ahead * sa, d.x.hypot(d.y));
    let down = -(across * across - out * out).max(0.0).sqrt();
    let (th, kn, _) = leg_ik(v3(0.0, down, ahead));
    (th, kn, d.x.atan2(-d.y) - out.atan2(-down))
}

/// A hand's place `d` from its shoulder kept within the arm's reach and off the shoulder, eased
/// in from either side (as it is from 0.45 m to 0.85 of the arm's length): over the bars the
/// hands go from the number board, out of reach ahead of him and then below him as he hops, up
/// past his shoulders and out, and onto the grips (`Gait::arm_room`).
pub(super) fn arm_eased(d: V3) -> V3 {
    let l = d.norm().max(1e-4);
    let ease = |x: f32, from: f32, to: f32| to + (from - to) * (-(x - from).abs() / (from - to).abs()).exp();
    let (near, far) = (0.45, (ELBOW + HAND) * 0.85);
    let out = if l < near {
        ease(l, near, 0.38)
    } else if l > far {
        ease(l, far, (ELBOW + HAND) * 0.95)
    } else {
        l
    };
    d * (out / l)
}

/// `d` brought in to a leg's reach smoothly: as it is to `EASE` of the reach, beyond that
/// eased towards the full length and never past it, so a foot coming into reach bends the knee
/// from straight without a kick.
fn reach_eased(d: V3) -> V3 {
    const EASE: f32 = 0.92;
    let (most, l) = (KNEE + FOOT - 0.01, d.norm());
    let a = most * EASE;
    if l <= a {
        return d;
    }
    let w = most - a;
    d * ((a + w * (1.0 - (-(l - a) / w).exp())) / l)
}

fn mix3(a: (f32, f32, f32), b: (f32, f32, f32), w: f32) -> (f32, f32, f32) {
    (a.0 + (b.0 - a.0) * w, a.1 + (b.1 - a.1) * w, a.2 + (b.2 - a.2) * w)
}

/// The rider on a bike, in its frame: hips on the seat (slid `slide` of the way off it towards a
/// foot put down: + its left), hands on the grips where the bars are turned to `lock`, feet on
/// the pegs, leaning forward over the bars (less with the front up); each foot `dab` of the way
/// down to the ground beside it.
pub(super) fn rider_gait(s: &Astride, frame: Frame, lock: f32, pitch: f32, t: f32, dab: [f32; 2], slide: f32) -> Gait {
    let seat = s.seat;
    let off = v3(slide * 0.12, -slide.abs() * 0.06, 0.0);
    let mut g = Gait::on_foot(seat.x + off.x, 0.0, seat.z, 0.0, 0.0, 0.0);
    g.frame = Some(frame);
    g.t = t;
    g.sit = [1.0, 1.0];
    g.seat = seat.y + off.y;
    // the legs folded to the pegs: the thigh and knee that put the sole there from the hip, and
    // the knees out round the tank as far as the pegs are out
    let (th, kn, splay) = leg_to_peg(s.pegs[0] - v3(seat.x + HIP_X, seat.y, seat.z));
    g.sit_legs = (th, kn);
    g.splay = splay;
    g.duck = 0.40 - pitch * 0.8;
    // a foot down: reaching for the ground beside the bike, a little ahead of the hip
    if dab[0] + dab[1] > 0.01 {
        let hip = v3(g.x, g.seat, g.z);
        let leg = |kx: usize| {
            let sx = if kx == 0 { 1.0 } else { -1.0 };
            let foot = v3(sx * 0.42, 0.02, seat.z + 0.16);
            let down = leg_ik(foot - hip - v3(sx * HIP_X, 0.0, 0.0));
            // (as far as it is not put down, kept on its peg as his hips slide over)
            let d = s.pegs[kx] - hip - v3(sx * HIP_X, 0.0, 0.0);
            let (th, kn, sp) = leg_to_peg(v3(sx * d.x, d.y, d.z));
            mix3((th, kn, sx * sp), down, smooth(dab[kx], 0.0, 1.0))
        };
        g.legs = Some(([leg(0), leg(1)], [1.0, 1.0]));
    }
    // the grips, turned with the bars about the steering axis (in the vehicle's frame)
    let base = v3(g.x, g.seat - HIP_Y, g.z);
    g.hands = Some(([turned_about(s.fork_at, s.axis, lock, s.bars[0]) - base, turned_about(s.fork_at, s.axis, lock, s.bars[1]) - base], [1.0, 1.0]));
    g.grip = [crate::gesture::H_REINS; 2];
    g.look = (lock * 0.5, -0.1);
    g
}

/// Getting on (or, `leaving`, off) a bike, `u` of the way through it (`sim/moto/mount.rs`):
/// `fb` is the bike as drawn, `fu` the same stood upright on the ground; `heading` is the way he
/// faces, to the left of the bike's. He is posed in a frame that goes from the ground's to the
/// bike's as he gets on, and ends exactly as `rider_gait` has him.
#[allow(clippy::too_many_arguments)]
pub(super) fn mount_gait(s: &MotoSurf, fb: Frame, fu: Frame, m: Way, leaving: bool, side: f32, u: f32, heading: f32, lock: f32, t: f32) -> Gait {
    use crate::gesture::{H_OPEN, H_REINS};
    let on = if leaving { 1.0 - u } else { u };
    let hp = hips(m, leaving, side, [s.seat.x, s.seat.y, s.seat.z], u).0;
    let hp = v3(hp[0], hp[1], hp[2]);
    // how far he is on the bike rather than stood by it
    let ws = smooth(on, if m == Way::Front { 0.72 } else { 0.64 }, 1.0);
    let frame = (fu.0 + (fb.0 - fu.0) * ws, blend(fu.1, fb.1, ws));
    let inv = frame.1.inverse();
    let on_bike = |p: V3| inv * (fb.0 + fb.1 * p - frame.0);
    let on_ground = |p: V3| inv * (fu.0 + fu.1 * p - frame.0);
    let hip = on_ground(hp) * (1.0 - ws) + on_bike(hp) * ws;
    let rider = rider_gait(&s.astride(), fb, lock, 0.0, t, [0.0; 2], 0.0);
    let mut g = Gait::on_foot(hip.x, 0.0, hip.z, heading, 0.0, 0.0);
    g.frame = Some(frame);
    g.t = t;
    g.sit = [1.0, 1.0];
    g.seat = hip.y;
    g.sit_legs = rider.sit_legs;
    g.splay = rider.splay;
    g.look = (0.0, -0.12);
    let rq = rot_y(heading);
    let root = v3(hip.x, hip.y - HIP_Y, hip.z);
    let soft = m == Way::Front && crate::compare::on(crate::compare::Rule::Frontmount);
    let leg = |kx: usize, foot: V3| {
        let sx = if kx == 0 { 1.0 } else { -1.0 };
        let joint = hip + rq * v3(sx * HIP_X, 0.0, 0.0);
        let d = rq.inverse() * (foot - joint);
        // (over the bars, drawn as posed: a foot out of reach eased in to it, not held at the
        // leg's full length until in reach, which kicked the knee in a frame as it came in)
        leg_ik(if soft { reach_eased(d) } else { d })
    };
    let grip = |k: usize| on_bike(turned(s, lock, s.bars[k]));
    let peg = |k: usize| on_bike(s.pegs[k]);
    let one = |x: f32, keys: &[(f32, [f32; 1])]| track(x, keys)[0];
    let mut legs = [(0.0, 0.0, 0.0); 2];
    let mut hands = [V3::zeros(); 2];
    let (hw, grips, duck, lw);
    match m {
        Way::Front => {
            // the run-up's last step (his left foot, then his right), crouched on both feet
            // with his hands on the number board, the hop with his knees tucked over the board
            // and the bars, a half turn, knees apart, astride and his feet to the pegs
            let lat = |sx: f32| rq * v3(sx * 0.11, 0.0, 0.0);
            let lift = |a: f32, b: f32, h: f32| v3(0.0, h * (smooth(on, a, b) * PI).sin(), 0.0);
            let fl = on_ground(v3(0.0, 0.0, one(on, &[(0.0, [1.72]), (0.12, [1.30])]))) + lat(1.0) + lift(0.0, 0.12, 0.14);
            let fr = on_ground(v3(0.0, 0.0, one(on, &[(0.10, [1.64]), (0.21, [1.24])]))) + lat(-1.0) + lift(0.10, 0.21, 0.12);
            let ground = [leg(0, fl), leg(1, fr)];
            let tuck = track(on, &[(0.42, [1.7, 2.2, 0.08]), (0.56, [1.9, 2.4, 0.10]), (0.68, [1.5, 1.9, 0.30]), (0.78, [1.3, 1.6, 0.25])]);
            duck = one(on, &[(0.0, [0.08]), (0.1, [0.3]), (0.21, [0.7]), (0.30, [0.75]), (0.45, [0.55]), (0.58, [0.2]), (0.72, [-0.12]), (0.84, [0.3]), (1.0, [rider.duck])]);
            let (w1, w2) = (smooth(on, 0.28, 0.42), smooth(on, 0.76, 0.90));
            for kx in 0..2 {
                let sx = if kx == 0 { 1.0 } else { -1.0 };
                legs[kx] = mix3(mix3(ground[kx], (tuck[0], tuck[1], sx * tuck[2]), w1), leg(kx, peg(kx)), w2);
                // the hands: on the board, let go over the bars and flung out wide, onto the
                // grips as he lands
                let board = on_bike(turned(s, lock, s.board[kx]));
                let wide = root + rq * v3(sx * 0.55, 1.45, 0.05);
                hands[kx] = if soft {
                    // (drawn as posed: let go a little sooner and flung out round his side, kept
                    // off his shoulder on the way; drawn straight up past it, the elbow turned
                    // over in a frame)
                    let k = smooth(on, 0.44, 0.66);
                    let p = board + (wide - board) * k + rq * v3(sx * 0.3 * (k * PI).sin(), 0.0, 0.0);
                    p + (grip(kx) - p) * smooth(on, 0.68, 0.90)
                } else {
                    let p = board + (wide - board) * smooth(on, 0.50, 0.62);
                    p + (grip(kx) - p) * smooth(on, 0.72, 0.86)
                };
            }
            lw = 1.0 - smooth(on, 0.9, 1.0);
            hw = if soft { smooth(on, 0.02, 0.28) } else { smooth(on, 0.06, 0.18) };
            grips = if on > 0.8 { [H_REINS; 2] } else { [H_OPEN; 2] };
        }
        Way::Side | Way::Hop => {
            // the side he stands on (its left +x); the leg on that side steps up onto its peg,
            // the other swings back over the seat
            let sl = if side > 0.0 { -1.0 } else { 1.0 };
            let (step, swing) = if sl > 0.0 { (0, 1) } else { (1, 0) };
            let out = if swing == 0 { 1.0 } else { -1.0 };
            let ground_step = on_ground(v3(sl * 0.62, 0.0, -0.18));
            let ground_swing = on_ground(v3(sl * 0.40, 0.0, -0.34));
            let k = smooth(on, 0.10, 0.28);
            let foot = ground_step + (peg(step) - ground_step) * k + v3(0.0, 0.12 * (k * PI).sin(), 0.0);
            legs[step] = leg(step, foot);
            let keyed = track(on, &[(0.40, [-0.25, 0.7, 0.2]), (0.48, [-0.55, 1.1, 0.5]), (0.58, [-0.45, 1.7, 1.25]), (0.70, [0.5, 1.6, 0.9]), (0.80, [1.0, 1.4, 0.5])]);
            let (w1, w2) = (smooth(on, 0.30, 0.44), smooth(on, 0.72, 0.88));
            legs[swing] = mix3(mix3(leg(swing, ground_swing), (keyed[0], keyed[1], out * keyed[2]), w1), leg(swing, peg(swing)), w2);
            lw = 1.0 - smooth(on, 0.88, 1.0);
            // a hand on the near grip; the other on the seat, then over to its own grip
            hands[step] = grip(step);
            let seat = on_bike(v3(sl * 0.05, 1.07, -0.02));
            hands[swing] = seat + (grip(swing) - seat) * smooth(on, 0.50, 0.74);
            hw = smooth(on, 0.0, 0.14);
            let mut g2 = [H_OPEN; 2];
            g2[step] = H_REINS;
            if on > 0.7 {
                g2[swing] = H_REINS;
            }
            grips = g2;
            duck = one(on, &[(0.0, [0.05]), (0.12, [0.3]), (0.48, [0.45]), (0.64, [0.35]), (0.80, [0.25]), (1.0, [rider.duck])]);
        }
    }
    // over the bars the legs and arms move quickly on purpose (the step, the hop, the tuck, the
    // hands flung out): drawn as posed past the first frames. Blended, every frame of it was a
    // jump that started the blend again from the last drawn, carried on the way it was going:
    // his right knee folded heel to hip as he went over (`compare::Rule::Frontmount`)
    if soft && (0.06..0.92).contains(&on) {
        g.fast = blend::Mask::LOWER | blend::Mask::UPPER;
    }
    if soft {
        // (the elbows back as he pushes down on the board and flings his hands out, not down
        // and out: with a hand straight down below the shoulder an elbow pointed down along
        // the arm turned over in a frame; down and out again as he takes the grips)
        let back = smooth(on, 0.08, 0.24) * (1.0 - smooth(on, 0.80, 0.94));
        g.poles = Some([1.0, -1.0].map(|sx| v3(sx * 0.7, -1.0, -0.25) + (v3(sx * 0.5, -0.3, -1.0) - v3(sx * 0.7, -1.0, -0.25)) * back));
        // (the hands kept within reach and off the shoulders, as he goes onto the grips as
        // they were, to end as he rides)
        g.arm_room = 1.0 - smooth(on, 0.84, 0.92);
    }
    g.legs = Some((legs, [lw, lw]));
    g.hands = Some((hands.map(|p| rq.inverse() * (p - root)), [hw, hw]));
    g.grip = grips;
    g.duck = duck;
    g
}

/// How far the bike's suspension gives (metres) as he lands on it, `u` of the way through
/// getting on or off; over the bars, a little as he pushes on the number board too.
fn mount_dip(m: Way, leaving: bool, u: f32) -> f32 {
    let on = if leaving { 1.0 - u } else { u };
    let bump = |c: f32, w: f32| (-((on - c) / w).powi(2)).exp();
    match m {
        Way::Front => 0.055 * bump(0.84, 0.06) + 0.02 * bump(0.25, 0.05),
        _ => 0.035 * bump(0.80, 0.07),
    }
}

/// The side stand as drawn: down on the ground (1) or flicked up along the frame (0).
fn stand_rot(k: f32) -> UnitQuaternion<f32> {
    blend(rot_z(-1.5) * rot_x(0.15), rot_z(0.3) * rot_x(0.45), k)
}

impl Render {
    /// The bikes: built, posed, dropped; the lads riding them. Says where the player sits when he
    /// is on one (`Seats::in_car`).
    fn sync_motos(&mut self, scene: &mut Scene, sim: &Sim, board: Option<BoardView>, dt: f32) -> Option<(Frame, CarKind, f32)> {
        let mut m = std::mem::take(&mut self.motos);
        let cam = sim.shot().pos;
        let mut seen: HashSet<u32> = HashSet::new();
        let mut seat = None;
        let mount = sim.mount();
        m.board = None;
        for c in sim.posing().vehicles.iter().filter(|c| c.is_moto()) {
            let near = (c.x - cam.x).hypot(c.z - cam.z);
            if near > VIEW && c.driver != Driver::Player {
                continue;
            }
            seen.insert(c.id);
            let s = m.surf.get_or_insert_with(|| Rc::new(moto_surf())).clone();
            if !m.bikes.contains_key(&c.id) {
                let g = build_moto(scene, &s, c);
                m.bikes.insert(c.id, g);
            }
            // a lad on it, when it is near enough to see him
            let want = c.rider.filter(|_| c.driver == Driver::Ai && near < RIDER_VIEW + if m.bikes[&c.id].rider.is_some() { 8.0 } else { 0.0 });
            if want.map(|l| l.to_u32()) != m.bikes[&c.id].rider.as_ref().map(|r| r.0.to_u32()) {
                let new = want.map(|look| {
                    let (hs, size) = self.look_surf(look);
                    (look, build_human(scene, &hs, size).with_hunch(look.hunch()))
                });
                if let Some((_, old)) = std::mem::replace(&mut m.bikes.get_mut(&c.id).unwrap().rider, new) {
                    scene.remove(old.root);
                }
            }
            let g = m.bikes.get_mut(&c.id).unwrap();
            let v = c.speed();
            let ridden = c.driver != Driver::None && c.down <= 0.0;
            // a foot down: stopped, the left one; turning tight at walking pace, the inside one
            let dab = if !ridden {
                [0.0, 0.0]
            } else if v < 0.5 {
                [1.0, 0.0]
            } else if v < 3.0 && c.lock.abs() > 0.3 {
                if c.lock > 0.0 { [1.0, 0.0] } else { [0.0, 1.0] }
            } else {
                [0.0, 0.0]
            };
            // stopped with a foot down it leans a little onto it, and he slides over to it (the
            // lean and the pitch as drawn: `Drawn`)
            let still = 1.0 - smooth(v, 0.2, 0.9);
            let boarding = board.as_ref().is_some_and(|b| b.car == c.id);
            g.drawn.step(c, dab, still, boarding || c.driver == Driver::None, dt);
            g.dab = g.drawn.dab.map(|d| d.0.clamp(0.0, 1.0));
            let (lean, pitch, slide) = (g.drawn.lean.0, g.drawn.pitch.0, g.drawn.slide.0.clamp(-1.0, 1.0));
            let rear = -s.wheels[1].1.x;
            let under = crate::compare::on(crate::compare::Rule::Motohead).then(|| g.drawn.under());
            let mut frame = moto_frame(c, -rear.abs(), lean, pitch, under);
            // getting on or off it: the suspension gives as he lands; ridden, as the ground under
            // it creases (`Drawn::ride`: straight down, which its tyres take up along its own up,
            // so that it is not carried along or across as it gives leaned over or pitched up)
            let mine = board.filter(|b| b.car == c.id).and_then(|b| b.moto.map(|(mt, u)| (mt, u, b.leaving, b.stage)));
            let give = g.drawn.ride(frame.0.y, boarding || !ridden, dt);
            let dip = mine.filter(|x| x.3 != BoardStage::Approach).map_or(0.0, |(mt, u, leaving, _)| mount_dip(mt, leaving, u));
            frame.0 -= frame.1 * v3(0.0, dip, 0.0) + v3(0.0, give, 0.0);
            let dip = dip + give / (frame.1 * Vector3::y()).y.max(0.5);
            set(scene, g.root, frame.0, frame.1);
            // the bars: as far round as the bike says (`Car::lock`)
            g.lock += (c.lock - g.lock) * (dt * 14.0).min(1.0);
            // (the fork turns about the steering axis, upwards; the model's wheels roll forward
            // with a negative turn about their axles; both stay on the ground as the suspension
            // gives: the front along the forks)
            let axis = nalgebra::Unit::new_normalize(s.axis);
            scene.node(g.fork).set_rotation(UnitQuaternion::from_axis_angle(&axis, g.lock));
            scene.node(g.wheels[0]).set_position(s.wheels[0].1 - s.fork_at + s.axis * (dip / s.axis.y.max(0.5)));
            scene.node(g.wheels[1]).set_position(s.wheels[1].1 + v3(0.0, dip, 0.0));
            for (k, h) in g.wheels.iter().enumerate() {
                let r = s.wheels[k].1.y.max(0.2);
                scene.node(*h).set_rotation(rot_z(-(c.odo / r).rem_euclid(2.0 * PI)));
            }
            // the side stand: down while it stands on it; flicked up when somebody takes it off
            // it (getting on: once he has hold of it, or over the bars once he is down on it;
            // getting off, kicked down before he swings off)
            let down = match mine {
                Some((mt, u, leaving, stage)) if stage != BoardStage::Approach => {
                    let on = if leaving { 1.0 - u } else { u };
                    on < if mt == Way::Front { 0.84 } else if leaving { 0.75 } else { 0.3 }
                }
                _ => !ridden && c.down <= 0.0 && !c.wreck && v < 0.3 && c.held_up < 0.3,
            };
            let to = if down { 1.0 } else { 0.0 };
            g.stand_k += (to - g.stand_k) * (dt * if down { 10.0 } else { 16.0 }).min(1.0);
            scene.node(g.stand).set_rotation(stand_rot(g.stand_k));
            if mount == Mount::Astride(c.id) {
                seat = Some((frame, CarKind::Moto, g.lock));
                m.player_dab = (g.dab, slide, pitch);
            }
            if mine.is_some() {
                let tilt = UnitQuaternion::rotation_between(&Vector3::y(), &c.footing().normal()).unwrap_or_else(UnitQuaternion::identity);
                m.board = Some((c.id, frame, (v3(c.x, c.footing().y, c.z), tilt * rot_y(c.h))));
            }
            if let Some((_, d)) = g.rider.as_mut() {
                let mut gait = rider_gait(&s.astride(), frame, g.lock, pitch, self.time + c.id as f32, g.dab, slide);
                m.life.lad(&mut gait, c, self.time + c.id as f32, dt);
                gait.near = near < crate::face::NEAR;
                pose_human(scene, d, &gait, dt);
            }
        }
        m.life.keep(&seen);
        let gone: Vec<u32> = m.bikes.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = m.bikes.remove(&k) {
                scene.remove(g.root);
                if let Some((_, d)) = g.rider {
                    scene.remove(d.root);
                }
            }
        }
        self.motos = m;
        seat
    }

    /// The player on a bike: astride it (`rider_gait`), glancing where the camera looks.
    pub(super) fn player_on_moto(&self, frame: Frame, lock: f32) -> Option<Gait> {
        let s = self.motos.surf.as_ref()?;
        let (dab, slide, pitch) = self.motos.player_dab;
        Some(rider_gait(&s.astride(), frame, lock, pitch, self.time, dab, slide))
    }

    /// The player getting on or off a bike (past the walk round to it): `mount_gait`.
    pub(super) fn player_mount(&self, sim: &Sim, b: &BoardView) -> Option<Gait> {
        let (mt, u) = b.moto?;
        let s = self.motos.surf.as_ref()?;
        let (id, fb, fu) = self.motos.board.filter(|x| x.0 == b.car)?;
        let c = sim.posing().vehicles.iter().find(|c| c.id == id)?;
        let lock = self.motos.bikes.get(&id).map_or(0.0, |g| g.lock);
        Some(mount_gait(s, fb, fu, mt, b.leaving, b.side, u, crate::math::wrap_angle(sim.posing().him.heading - c.h), lock, self.time))
    }
}

/// A bike's nodes: the model under the root (a quarter turn, its +x ahead), the fork on its pivot
/// with the front wheel in it, the back wheel, the side stand; the plastics in the bike's colour.
fn build_moto(scene: &mut Scene, s: &MotoSurf, c: &Car) -> MotoGfx {
    let t = s.tex;
    let (plain, paint) = if c.wreck { (Mat::Burnt(t), Mat::Burnt(t)) } else { (Mat::Tex(t), Mat::Tint(t, c.color)) };
    let root = pivot(scene);
    let model = pivot(scene);
    scene.link(model, root);
    scene.node(model).set_rotation(rot_y(-PI / 2.0));
    let with_paint = |a: &Mesh, b: &Option<Mesh>| {
        let mut v = vec![(a.clone(), plain)];
        if let Some(p) = b {
            v.push((p.clone(), paint));
        }
        v
    };
    let body = mesh_node(scene, with_paint(&s.body, &s.paint), true);
    scene.link(body, model);
    let fork = mesh_node(scene, with_paint(&s.fork, &s.fork_paint), true);
    scene.node(fork).set_position(s.fork_at);
    scene.link(fork, model);
    let front = mesh_node(scene, vec![(s.wheels[0].0.clone(), plain)], true);
    scene.node(front).set_position(s.wheels[0].1 - s.fork_at);
    scene.link(front, fork);
    let back = mesh_node(scene, vec![(s.wheels[1].0.clone(), plain)], true);
    scene.node(back).set_position(s.wheels[1].1);
    scene.link(back, model);
    let stand = mesh_node(scene, vec![(s.stand.clone(), if c.wreck { Mat::Burnt(t) } else { Mat::Solid })], true);
    let k = if c.driver == Driver::None && c.down <= 0.0 { 1.0 } else { 0.0 };
    scene.node(stand).set_position(stand_at()).set_rotation(stand_rot(k));
    scene.link(stand, model);
    MotoGfx { root, fork, wheels: [front, back], stand, rider: None, lock: 0.0, stand_k: k, dab: [0.0; 2], drawn: Drawn::default() }
}

/// For the animation audit (`render/animqa`, test builds only): a bike as drawn, read only: its
/// root, the bars' lock as drawn, the points its rider is posed to in the vehicle's frame (grips
/// turned with the bars, seat, pegs), each wheel's hub in the vehicle's frame and its radius,
/// and the lad on it.
#[cfg(test)]
pub(super) struct MotoSeen<'a> {
    pub(super) root: H,
    pub(super) grips: [V3; 2],
    pub(super) seat: V3,
    pub(super) pegs: [V3; 2],
    pub(super) wheels: [(H, f32); 2],
    pub(super) rider: Option<&'a HumanGfx>,
}

#[cfg(test)]
impl Motos {
    pub(super) fn seen(&self, id: u32) -> Option<MotoSeen<'_>> {
        let (s, g) = (self.surf.as_ref()?, self.bikes.get(&id)?);
        let grips = [turned(s, g.lock, s.bars[0]), turned(s, g.lock, s.bars[1])];
        let wheels = [(g.wheels[0], s.wheels[0].1.y.max(0.2)), (g.wheels[1], s.wheels[1].1.y.max(0.2))];
        Some(MotoSeen { root: g.root, grips, seat: s.seat, pegs: s.pegs, wheels, rider: g.rider.as_ref().map(|r| &r.1) })
    }

    /// The bikes drawn, by id.
    pub(super) fn ids(&self) -> Vec<u32> {
        let mut v: Vec<u32> = self.bikes.keys().copied().collect();
        v.sort_unstable();
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The leg reaching for a point puts the sole there (thigh `KNEE`, shin `FOOT`), the thigh
    /// turned out as far as the point is to the side.
    #[test]
    fn a_leg_reaches_where_it_is_asked() {
        for d in [v3(0.0, -0.7, 0.2), v3(0.25, -0.6, -0.1), v3(-0.3, -0.5, 0.3)] {
            let (th, kn, sp) = leg_ik(d);
            let knee = rot_z(sp) * rot_x(-th) * v3(0.0, -KNEE, 0.0);
            let foot = knee + rot_z(sp) * rot_x(-th) * rot_x(kn) * v3(0.0, -FOOT, 0.0);
            assert!((foot - d).norm() < 0.01, "{d:?}: reached {foot:?}");
        }
    }

    /// Sat astride a bike or a scooter, each sole is on its peg or the deck: the leg drawn as a
    /// sat figure draws it (turned out at the hip, then the knee out) from the hip to the peg.
    #[test]
    fn the_soles_are_on_the_pegs() {
        let mut rides = vec![("bike", moto_surf().astride())];
        rides.extend(super::super::farmgfx::astride(CarKind::Scooter).map(|a| ("scooter", a)));
        for (name, a) in rides {
            let g = rider_gait(&a, (V3::zeros(), UnitQuaternion::identity()), 0.0, 0.0, 0.0, [0.0; 2], 0.0);
            let (th, kn) = g.sit_legs;
            for (kx, sx) in [(0, 1.0f32), (1, -1.0)] {
                let q = rot_z(sx * g.splay) * rot_y(sx * TOE_OUT) * rot_x(-th);
                let sole = v3(g.x + sx * HIP_X, g.seat, g.z) + q * (v3(0.0, -KNEE, 0.0) + rot_x(kn) * v3(0.0, -FOOT, 0.0));
                let off = (sole - a.pegs[kx]).norm();
                assert!(off < 0.002, "{name}, foot {kx}: {:.1} cm off its peg", off * 100.0);
            }
        }
    }

    /// A bike down on either side rests on the ground: nothing of it under the ground, and what
    /// is lowest of it on the ground (the lift it had for both sides before, 0.26 m, left this
    /// much of it under: printed).
    #[test]
    fn a_bike_down_on_its_side_rests_on_the_ground() {
        let pts = moto_points();
        assert!(pts.len() > 500, "{} points of the model", pts.len());
        let rear = -moto_surf().wheels[1].1.x;
        for side in [1.0f32, -1.0] {
            let c = Car { kind: CarKind::Moto, lean: side * crate::sim::moto::DOWN_LEAN, down: 1.0, ..Default::default() };
            let (at, q) = moto_frame(&c, -rear.abs(), c.lean, c.pitch, None);
            // (above the ground under it, which may slope)
            let (f, n) = (c.footing(), c.footing().normal());
            let low = pts.iter().map(|p| n.dot(&(at + q * p - v3(c.x, f.y, c.z)))).fold(f32::MAX, f32::min);
            let lift = down_lift(side > 0.0);
            let name = if side > 0.0 { "left" } else { "right" };
            eprintln!("down on its {name}: lifted {lift:.3} m (was 0.26: {:.3} m of it under the ground)", (lift - 0.26).max(0.0));
            assert!(low.abs() < 0.005, "down on its {name}: its lowest point {low:.3} m from the ground");
            assert!((0.1..0.6).contains(&lift), "lifted {lift:.2} m");
        }
        // upright it is not lifted
        let c = Car { kind: CarKind::Moto, ..Default::default() };
        assert!((moto_frame(&c, -rear.abs(), 0.0, 0.0, None).0.y - c.footing().y).abs() < 1e-6);
    }

    /// Ridden south through the dip at (-672, 35) (the audit's `moto.cruise`: Whinney Gill's
    /// channel, its banks one in 2.4 meeting its bed at a crease), 0.4 m a frame as there, both
    /// tyres stay on what they stand on, and the bike's height changes its pace in a frame by no
    /// more than its tyre over a crease carries to its middle: no jump of its own (printed, with
    /// the rule `motowheels` off as well).
    #[test]
    fn a_bike_goes_through_the_dip_on_both_tyres() {
        let [zf, zr] = wheel_z();
        let ride = || {
            let (mut sink, mut pop, mut ys, mut gs) = (0.0f32, 0.0f32, vec![], vec![]);
            let mut z = 50.0;
            while z > 20.0 {
                gs.push(footing::at(-672.0, z, Asker::Feet, Hint::NONE).y);
                let c = Car { kind: CarKind::Moto, x: -672.0, z, h: PI, ..Default::default() };
                let (at, q) = moto_frame(&c, zr, 0.0, 0.0, None);
                for w in [zf, zr] {
                    let p = at + q * v3(0.0, 0.0, w);
                    sink = sink.max(footing::at(p.x, p.z, Asker::Feet, Hint::NONE).y - p.y);
                }
                ys.push(at.y);
                z -= 0.4;
            }
            for w in ys.windows(3) {
                pop = pop.max((w[2] - 2.0 * w[1] + w[0]).abs());
            }
            let crease = gs.windows(3).map(|w| (w[2] - 2.0 * w[1] + w[0]).abs()).fold(0.0f32, f32::max);
            (sink, pop, crease)
        };
        crate::compare::set(crate::compare::Rule::Motowheels, false);
        let old = ride();
        crate::compare::set(crate::compare::Rule::Motowheels, true);
        let (sink, pop, crease) = ride();
        eprintln!("through the dip: a tyre {:.1} cm into the ground (was {:.1}), the height's pop {:.1} cm a frame (was {:.1}; the ground's crease {:.1})", sink * 100.0, old.0 * 100.0, pop * 100.0, old.1 * 100.0, crease * 100.0);
        assert!(crease > 0.1, "the dip is not there: its crease {:.1} cm", crease * 100.0);
        assert!(sink < 0.02, "a tyre {:.1} cm into the ground", sink * 100.0);
        // (a tyre carries a crease under it to the middle by its share of the wheelbase)
        let share = zf.max(-zr) / (zf - zr);
        assert!(pop < crease * share + 0.005, "the bike's height jumps {:.1} cm in a frame (a tyre over the crease: {:.1})", pop * 100.0, crease * share * 100.0);
    }

    /// The bike as drawn (`Drawn`, the rule `motohead`): its front put up at the simulation's
    /// set rate and dropped at another, and its height over a crease in the ground (its rise
    /// changing 1.5 m/s in a frame), are followed with no kick (the third difference, at a head
    /// 1.3 m from the back tyre, under the audit's line, 3000 m/s^3), up a steady slope with no
    /// give left, and its body gives no more than 8 cm; with the rule off, it is drawn as the
    /// simulation has it.
    #[test]
    fn a_bike_is_drawn_with_no_kick() {
        let dt = 1.0 / 60.0;
        let jerk = |v: &[f32]| v.windows(4).map(|w| ((w[3] - 3.0 * w[2] + 3.0 * w[1] - w[0]) / (dt * dt * dt)).abs()).fold(0.0f32, f32::max);
        // (the simulation's front: up at 2.2 rad/s to 0.55, held, down at 4 rad/s)
        let mut sim = vec![0.0f32; 20];
        while *sim.last().unwrap() < 0.55 {
            sim.push((sim.last().unwrap() + 2.2 * dt).min(0.55));
        }
        sim.extend([0.55; 30]);
        while *sim.last().unwrap() > 0.0 {
            sim.push((sim.last().unwrap() - 4.0 * dt).max(0.0));
        }
        sim.extend([0.0; 60]);
        let run = |on: bool| {
            crate::compare::set(crate::compare::Rule::Motohead, on);
            let mut d = Drawn::default();
            let mut c = Car { kind: CarKind::Moto, driver: Driver::Player, ..Default::default() };
            sim.iter().map(|&p| {
                c.pitch = p;
                d.step(&c, [0.0; 2], 0.0, false, dt);
                d.pitch.0
            }).collect::<Vec<f32>>()
        };
        let (eased, raw) = (run(true), run(false));
        assert!(raw.iter().zip(&sim).all(|(a, b)| a == b), "off: drawn as the simulation has it");
        let (je, jr) = (jerk(&eased) * 1.3, jerk(&raw) * 1.3);
        eprintln!("the front up and down: {je:.0} m/s^3 at the head (as the simulation has it {jr:.0})");
        assert!(je < 3000.0 && jr > 10_000.0);
        // (its height: level, up a slope of 0.1 at 15 m/s, over a crease to 0.2, held)
        let mut ys = vec![0.0f32];
        for i in 0..240 {
            let rise = if i < 30 { 0.0 } else if i < 120 { 1.5 } else { 3.0 };
            ys.push(ys.last().unwrap() + rise * dt);
        }
        crate::compare::set(crate::compare::Rule::Motohead, true);
        let mut d = Drawn::default();
        let drawn: Vec<(f32, f32)> = ys.iter().map(|&y| {
            let g = d.ride(y, false, dt);
            (y - g, g)
        }).collect();
        let body: Vec<f32> = drawn.iter().map(|x| x.0).collect();
        let most = drawn.iter().map(|x| x.1.abs()).fold(0.0f32, f32::max);
        let (jb, jy) = (jerk(&body), jerk(&ys));
        eprintln!("over a crease: {jb:.0} m/s^3 (its tyres {jy:.0}), gives {:.1} cm at most, {:.2} cm left at the end", most * 100.0, drawn.last().unwrap().1 * 100.0);
        assert!(jb < 1500.0 && jy > 5000.0 && most < 0.08 && drawn.last().unwrap().1.abs() < 0.002 && drawn[115].1.abs() < 0.002);
    }

    /// Getting on from either side, the rider ends exactly as he rides; the two sides are each
    /// other in a mirror.
    #[test]
    fn getting_on_ends_as_he_rides_and_the_sides_are_mirrored() {
        let s = moto_surf();
        let f: Frame = (V3::zeros(), UnitQuaternion::identity());
        let ride = rider_gait(&s.astride(), f, 0.0, 0.0, 0.0, [0.0; 2], 0.0);
        for m in [Way::Side, Way::Front] {
            let g = mount_gait(&s, f, f, m, false, -1.0, 1.0, 0.0, 0.0, 0.0);
            assert!((g.x - ride.x).abs() < 1e-3 && (g.z - ride.z).abs() < 1e-3 && (g.seat - ride.seat).abs() < 1e-3, "{m:?}: hips");
            assert!(g.legs.unwrap().1.iter().all(|w| *w < 1e-3), "{m:?}: legs");
            let (h, rh) = (g.hands.unwrap().0, ride.hands.unwrap().0);
            assert!((h[0] - rh[0]).norm() < 1e-3 && (h[1] - rh[1]).norm() < 1e-3, "{m:?}: hands {h:?} {rh:?}");
            assert!((g.duck - ride.duck).abs() < 1e-3);
        }
        for u in [0.1, 0.3, 0.5, 0.7] {
            let l = mount_gait(&s, f, f, Way::Side, false, -1.0, u, 0.0, 0.0, 0.0);
            let r = mount_gait(&s, f, f, Way::Side, false, 1.0, u, 0.0, 0.0, 0.0);
            assert!((l.x + r.x).abs() < 1e-3 && (l.seat - r.seat).abs() < 1e-3, "at {u}: hips {} {}", l.x, r.x);
            let (ll, rl) = (l.legs.unwrap().0, r.legs.unwrap().0);
            assert!((ll[0].0 - rl[1].0).abs() < 1e-3 && (ll[0].1 - rl[1].1).abs() < 1e-3 && (ll[0].2 + rl[1].2).abs() < 1e-3, "at {u}: legs {ll:?} {rl:?}");
        }
    }

    /// The most a knee's turn a frame may change from one frame to the next over the bars,
    /// radians (as asked, 57 frames: 0.27 today; a foot held at the leg's full length until in
    /// reach kicked it 0.45).
    const KICK: f32 = 0.32;

    /// Over the bars (the rule `frontmount`), the legs as asked fold no further than a knee
    /// does, and a foot coming into reach bends its knee without a kick.
    #[test]
    fn over_the_bars_the_knees_bend_smoothly_and_within_range() {
        let s = moto_surf();
        let f: Frame = (V3::zeros(), UnitQuaternion::identity());
        let n = 57;
        let knees: Vec<[f32; 2]> = (0..=n)
            .map(|i| {
                let u = i as f32 / n as f32;
                let h = hips(Way::Front, false, -1.0, [s.seat.x, s.seat.y, s.seat.z], u).1;
                let legs = mount_gait(&s, f, f, Way::Front, false, -1.0, u, h, 0.0, 0.0).legs.unwrap().0;
                [legs[0].1, legs[1].1]
            })
            .collect();
        for (i, w) in knees.windows(3).enumerate() {
            for k in 0..2 {
                assert!(w[1][k] < 2.45, "at {i}: the knee bent {:.2}", w[1][k]);
                let kick = (w[2][k] - 2.0 * w[1][k] + w[0][k]).abs();
                assert!(kick < KICK, "at {i}: the knee's turn changed {kick:.2} in a frame");
            }
        }
    }
}
