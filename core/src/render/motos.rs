//! The scramblers (`CarKind::Moto`, assets/moto.py, `sim/moto.rs`): the bike leaned into its
//! turns, up on its back wheel, down on its side or on its stand; the forks turning on the
//! steering axis with the front wheel in them, the wheels rolling; and whoever rides it astride
//! it, hands on the grips and feet on the pegs, leaning forward over the bars (a lad from the
//! recs, `scramblers.rs`, or the player: `rider_gait`, posed by `sync_player`). Drawn here rather
//! than with the cars (`sync_cars` passes them by).
use super::*;

/// Bikes further off than this are not drawn; their riders are drawn nearer than `RIDER_VIEW`.
const VIEW: f32 = 260.0;
const RIDER_VIEW: f32 = 90.0;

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
    /// in the vehicle's frame (x to its left, y up, z ahead): the rider's hip point, the grips
    /// (left first), the pegs (left first)
    seat: V3,
    bars: [V3; 2],
    pegs: [V3; 2],
}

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
    MotoSurf {
        tex: meshgen::car_tex(i),
        body,
        paint: mesh("body_paint"),
        fork: mesh("fork").expect("car_moto has no fork"),
        fork_paint: mesh("fork_paint"),
        fork_at,
        axis,
        wheels: [wheel("wheel_f"), wheel("wheel_r")],
        seat: info.map_or(v3(0.0, 1.03, -0.2), |n| n.seat),
        bars: two(info.map_or(&[][..], |n| &n.bars), [v3(0.34, 1.22, 0.29), v3(-0.34, 1.22, 0.29)]),
        pegs: two(info.map_or(&[][..], |n| &n.pegs), [v3(0.2, 0.385, -0.05), v3(-0.2, 0.385, -0.05)]),
    }
}

/// A bike as drawn: its root, the model under it, the fork (the front wheel in it), the back
/// wheel, and a lad on it.
struct MotoGfx {
    root: H,
    fork: H,
    wheels: [H; 2],
    rider: Option<(Look, HumanGfx)>,
    /// the fork's turn as drawn, radians (eased after the bars)
    lock: f32,
}

#[derive(Default)]
pub(crate) struct Motos {
    surf: Option<Rc<MotoSurf>>,
    bikes: HashMap<u32, MotoGfx>,
}

/// The bikes' posing (`render::POSING`): with the street, after the cars have said where the
/// player sits, which this puts right when he is on a bike.
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Street, |r, cx| {
    if let Some(seat) = r.sync_motos(cx.scene, cx.sim, cx.dt) {
        if let Some(s) = cx.seats.as_mut() {
            s.in_car = Some(seat);
        }
    }
})];

/// Where a bike stands and how it is turned (+z ahead, +x its left, as `car_frame`): on the
/// slope under it, leaned over by `Car::lean` about the line its tyres touch the ground along,
/// its front up by `Car::pitch` about the back tyre (`rear` ahead of the middle, negative), and
/// lifted a little as it goes down on its side so that the bars and pegs are not in the ground.
pub(crate) fn moto_frame(c: &Car, rear: f32) -> (V3, UnitQuaternion<f32>) {
    let tilt = UnitQuaternion::rotation_between(&Vector3::y(), &crate::world::road_normal(c.x, c.z, c.upper)).unwrap_or_else(UnitQuaternion::identity);
    let base = tilt * rot_y(c.h) * rot_z(-c.lean);
    let q = base * rot_x(-c.pitch);
    let back = v3(0.0, 0.0, rear);
    let at = v3(c.x, crate::world::road_y(c.x, c.z, c.upper) + 0.26 * c.down, c.z) + base * back - q * back;
    (at, q)
}

/// The rider on a bike, in its frame: hips on the seat, hands on the grips where the bars are
/// turned to `lock`, feet on the pegs, leaning forward over the bars (less with the front up).
pub(super) fn rider_gait(s: &MotoSurf, frame: (V3, UnitQuaternion<f32>), lock: f32, pitch: f32, t: f32) -> Gait {
    let seat = s.seat;
    let mut g = Gait::on_foot(seat.x, 0.0, seat.z, 0.0, 0.0, 0.0);
    g.frame = Some(frame);
    g.t = t;
    g.sit = [1.0, 1.0];
    g.seat = seat.y;
    // the legs folded to the pegs: the thigh and knee that put the sole there from the hip
    let peg = s.pegs[0];
    let (ahead, down) = (peg.z - seat.z, seat.y - peg.y);
    let d = ahead.hypot(down).clamp(0.2, KNEE + FOOT - 0.01);
    let at_hip = ((KNEE * KNEE + d * d - FOOT * FOOT) / (2.0 * KNEE * d)).clamp(-1.0, 1.0).acos();
    let at_knee = ((KNEE * KNEE + FOOT * FOOT - d * d) / (2.0 * KNEE * FOOT)).clamp(-1.0, 1.0).acos();
    g.sit_legs = (ahead.atan2(down) + at_hip, PI - at_knee);
    // knees out round the tank
    g.splay = 0.17;
    g.duck = 0.40 - pitch * 0.8;
    // the grips, turned with the bars about the steering axis (in the vehicle's frame)
    let turn = UnitQuaternion::from_axis_angle(&nalgebra::Unit::new_normalize(Vector3::new(-s.axis.z, s.axis.y, s.axis.x)), lock);
    let pivot = v3(-s.fork_at.z, s.fork_at.y, s.fork_at.x);
    let base = v3(seat.x, seat.y - HIP_Y, seat.z);
    let grip = |b: V3| pivot + turn * (b - pivot) - base;
    g.hands = Some(([grip(s.bars[0]), grip(s.bars[1])], [1.0, 1.0]));
    g.grip = [crate::gesture::H_REINS; 2];
    g.look = (lock * 0.5, -0.1);
    g
}

impl Render {
    /// The bikes: built, posed, dropped; the lads riding them. Says where the player sits when he
    /// is on one (`Seats::in_car`).
    fn sync_motos(&mut self, scene: &mut Scene, sim: &Sim, dt: f32) -> Option<((V3, UnitQuaternion<f32>), CarKind, f32)> {
        let mut m = std::mem::take(&mut self.motos);
        let cam = sim.cam.pos;
        let mut seen: HashSet<u32> = HashSet::new();
        let mut seat = None;
        for c in sim.cars.iter().filter(|c| c.is_moto()) {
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
            let rear = -s.wheels[1].1.x;
            let frame = moto_frame(c, -rear.abs());
            set(scene, g.root, frame.0, frame.1);
            // the bars: turned well over at walking pace, hardly at all at speed
            let v = c.speed();
            let want_lock = c.steer.clamp(-1.0, 1.0) * 0.55 / (1.0 + v / 4.0);
            g.lock += (want_lock - g.lock) * (dt * 10.0).min(1.0);
            // (the fork turns about the steering axis, upwards; the model's wheels roll forward
            // with a negative turn about their axles)
            let axis = nalgebra::Unit::new_normalize(s.axis);
            scene.node(g.fork).set_rotation(UnitQuaternion::from_axis_angle(&axis, g.lock));
            for (k, h) in g.wheels.iter().enumerate() {
                let r = s.wheels[k].1.y.max(0.2);
                scene.node(*h).set_rotation(rot_z(-(c.odo / r).rem_euclid(2.0 * PI)));
            }
            if c.driver == Driver::Player {
                seat = Some((frame, CarKind::Moto, g.lock));
            }
            if let Some((_, d)) = g.rider.as_mut() {
                let mut gait = rider_gait(&s, frame, g.lock, c.pitch, self.time + c.id as f32);
                gait.near = near < crate::face::NEAR;
                pose_human(scene, d, &gait, dt);
            }
        }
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
    pub(super) fn player_on_moto(&self, frame: (V3, UnitQuaternion<f32>), lock: f32, pitch: f32) -> Option<Gait> {
        let s = self.motos.surf.as_ref()?;
        Some(rider_gait(s, frame, lock, pitch, self.time))
    }
}

/// A bike's nodes: the model under the root (a quarter turn, its +x ahead), the fork on its pivot
/// with the front wheel in it, the back wheel; the plastics in the bike's colour.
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
    MotoGfx { root, fork, wheels: [front, back], rider: None, lock: 0.0 }
}
