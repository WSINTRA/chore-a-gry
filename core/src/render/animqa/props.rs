//! What the measured figure rides or holds to, or the animal measured, as drawn: its frame and its
//! named points in the world (`rec::PropFig`). Points named `foot*` or `wheel*` (the contact
//! point under a hoof or a tyre) have the walkable surface under them kept as well; `part:*` are
//! an animal's or a machine's parts, for their pops.
use super::rec::{Prop, PropFig};
use super::super::*;
use crate::app::App;
use crate::sim::Known;

fn ground(x: f32, z: f32) -> f32 {
    footing::at(x, z, Asker::Feet, Hint::NONE).y
}

/// Its turn about its own forward axis (left down positive) and its heading.
fn attitude(rot: UnitQuaternion<f32>) -> (f32, f32) {
    let f = rot * V3::z();
    let yaw = f.x.atan2(f.z);
    let left = rot_y(yaw) * V3::x();
    ((rot * V3::y()).dot(&left).clamp(-1.0, 1.0).asin(), yaw)
}

fn frame_of(scene: &Scene, h: H) -> Option<(V3, UnitQuaternion<f32>)> {
    scene.get(h).map(|n| (n.pos, n.rot))
}

fn finish(mut p: PropFig) -> PropFig {
    p.ground = p.pts.iter().filter(|(n, _)| n.starts_with("foot") || n.starts_with("wheel")).map(|(n, q)| (*n, ground(q.x, q.z))).collect();
    let (roll, yaw) = attitude(p.rot);
    p.roll = roll;
    p.yaw = yaw;
    p
}

const FOOT: [&str; 4] = ["foot_nh", "foot_nf", "foot_oh", "foot_of"];
const WHEEL: [&str; 4] = ["wheel0", "wheel1", "wheel2", "wheel3"];

/// The nearest of `ids` to him (by where `at` says each is).
fn nearest<T: Copy>(a: &App, it: impl Iterator<Item = (T, V3)>) -> Option<T> {
    let h = a.sim.posing().him;
    it.min_by(|x, y| (x.1.x - h.x).hypot(x.1.z - h.z).total_cmp(&(y.1.x - h.x).hypot(y.1.z - h.z))).map(|x| x.0)
}

fn rig_parts(scene: &Scene, rig: &crate::beasts::Rig, pts: &mut Vec<(&'static str, V3)>) {
    let mut names: Vec<&String> = rig.parts.keys().collect();
    names.sort();
    for n in names {
        if let Some(p) = rig.point(scene, n, V3::zeros()) {
            // (the names live as long as the rig; kept as static by leaking once per name)
            pts.push((leak(n), p));
        }
    }
}

fn leak(s: &str) -> &'static str {
    use std::sync::Mutex;
    static NAMES: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    let key = format!("part:{s}");
    let mut v = NAMES.lock().unwrap();
    if let Some(x) = v.iter().find(|x| **x == key) {
        return x;
    }
    let x: &'static str = Box::leak(key.into_boxed_str());
    v.push(x);
    x
}

fn quad(scene: &Scene, rig: &crate::beasts::Rig, soles: ((f32, f32), (f32, f32)), speed: f32) -> Option<PropFig> {
    let (at, rot) = frame_of(scene, rig.root)?;
    let mut pts: Vec<(&'static str, V3)> = vec![];
    if let Some(f) = rig.soles(scene, soles.0, soles.1) {
        pts.extend(FOOT.iter().copied().zip(f));
    }
    rig_parts(scene, rig, &mut pts);
    // (the quadrupeds' models face +x: their forward is the root's x)
    let mut p = finish(PropFig { at, rot: rot * rot_y(PI / 2.0), pts, speed, ..Default::default() });
    p.at = at;
    Some(p)
}

/// The wheels of a car-like `CarGfx`: the contact point under each hub, its radius down.
fn car_wheels(scene: &Scene, g: &super::super::cars::CarGfx, pts: &mut Vec<(&'static str, V3)>) {
    for (k, (h, _)) in g.wheels.iter().enumerate().take(4) {
        let hub = people::world_point(scene, *h, g.root, V3::zeros());
        let r = g.radii.get(k).copied().unwrap_or(g.wheel_r);
        pts.push((WHEEL[k], hub - v3(0.0, r, 0.0)));
    }
}

/// The astride points (grips turned with the bars as drawn, seat, foot rests) of a vehicle whose
/// frame is `rot` at `at`, in the world.
fn astride_pts(at: V3, rot: UnitQuaternion<f32>, a: &super::super::motos::Astride, lock: f32, pts: &mut Vec<(&'static str, V3)>) {
    let w = |p: V3| at + rot * p;
    let g = |b: V3| w(super::super::motos::turned_about(a.fork_at, a.axis, lock, b));
    pts.extend([("grip_l", g(a.bars[0])), ("grip_r", g(a.bars[1])), ("seat", w(a.seat)), ("peg_l", w(a.pegs[0])), ("peg_r", w(a.pegs[1]))]);
}

/// The prop of a frame: `id` is the measured person's (for an NPC's scooter, a lad's bike).
/// `lock` keeps the one chosen on the first frame it is found (the nearest then), so that a
/// check follows one bike, one horse, one dog throughout.
pub(crate) fn read(a: &App, prop: Prop, id: Option<u32>, lock: &mut Option<u32>) -> Option<PropFig> {
    let (scene, r) = (&a.scene, &a.render);
    let his = a.sim.his_car();
    match prop {
        Prop::None => None,
        Prop::Moto => {
            let bid = lock.or(id.filter(|i| r.motos.seen(*i).is_some())).or_else(|| his.filter(|c| c.is_moto()).map(|c| c.id).or_else(|| a.sim.board_view().map(|b| b.car)).or_else(|| nearest(a, a.sim.cars().iter().filter(|c| c.is_moto()).map(|c| (c.id, v3(c.x, 0.0, c.z))))))?;
            *lock = Some(bid);
            let s = r.motos.seen(bid)?;
            let (at, rot) = frame_of(scene, s.root)?;
            let w = |p: V3| at + rot * p;
            let mut pts = vec![("grip_l", w(s.grips[0])), ("grip_r", w(s.grips[1])), ("seat", w(s.seat)), ("peg_l", w(s.pegs[0])), ("peg_r", w(s.pegs[1]))];
            for (k, (h, rad)) in s.wheels.iter().enumerate() {
                let hub = people::world_point(scene, *h, s.root, V3::zeros());
                // (under the hub along the bike's own down: a leaned bike touches there)
                pts.push((WHEEL[k], hub - rot * v3(0.0, *rad, 0.0)));
            }
            let c = a.sim.cars().iter().find(|c| c.id == bid)?;
            Some(finish(PropFig { at, rot, pts, speed: c.speed(), ..Default::default() }))
        }
        Prop::Scooter => {
            let (g, speed) = match lock.or(his.filter(|c| c.kind == CarKind::Scooter).map(|c| c.id)).or_else(|| a.sim.board_view().map(|b| b.car)).and_then(|k| a.sim.cars().iter().find(|c| c.id == k)) {
                Some(c) => {
                    *lock = Some(c.id);
                    (r.cars.get(&c.id)?, c.speed())
                }
                None => {
                    let h = a.sim.people().iter().find(|h| Some(h.id) == id)?;
                    (r.scooters.under(h.id)?, h.speed)
                }
            };
            let (at, rot) = frame_of(scene, g.root)?;
            let mut pts = vec![];
            if let Some(s) = super::super::farmgfx::astride(CarKind::Scooter) {
                astride_pts(at, rot, &s, g.steer, &mut pts);
            }
            car_wheels(scene, g, &mut pts);
            Some(finish(PropFig { at, rot, pts, speed, ..Default::default() }))
        }
        Prop::Car => {
            let c = lock.and_then(|k| a.sim.cars().iter().find(|c| c.id == k)).or(his).or_else(|| a.sim.board_view().and_then(|b| a.sim.cars().iter().find(|c| c.id == b.car))).or_else(|| {
                let id = nearest(a, a.sim.cars().iter().filter(|c| !c.is_moto() && r.cars.contains_key(&c.id)).map(|c| (c.id, v3(c.x, 0.0, c.z))))?;
                a.sim.cars().iter().find(|c| c.id == id)
            })?;
            *lock = Some(c.id);
            let g = r.cars.get(&c.id)?;
            let (at, rot) = frame_of(scene, g.root)?;
            let mut pts = vec![];
            let s = seat_local(c.kind);
            pts.push(("seat", at + rot * v3(-s.0, s.2, s.1)));
            if matches!(c.kind, CarKind::Tractor | CarKind::Quad | CarKind::Dumper) {
                if let Some(s) = super::super::farmgfx::astride(c.kind) {
                    astride_pts(at, rot, &s, g.steer, &mut pts);
                }
            }
            car_wheels(scene, g, &mut pts);
            Some(finish(PropFig { at, rot, pts, speed: c.speed(), ..Default::default() }))
        }
        Prop::Trap => {
            let c = lock.or(his.filter(|c| c.kind == CarKind::Trap).map(|c| c.id)).or_else(|| nearest(a, r.traps.keys().filter_map(|k| a.sim.cars().iter().find(|c| c.id == *k)).map(|c| (c.id, v3(c.x, 0.0, c.z)))))?;
            *lock = Some(c);
            let g = r.traps.get(&c)?;
            let car = a.sim.cars().iter().find(|x| x.id == c)?;
            let (at, rot) = frame_of(scene, g.root)?;
            let mut pts: Vec<(&'static str, V3)> = FOOT.iter().copied().zip(g.horse_points.hooves).collect();
            pts.extend([("terret_l", g.horse_points.terret[0]), ("terret_r", g.horse_points.terret[1]), ("bit_l", g.horse_points.bit[0]), ("bit_r", g.horse_points.bit[1])]);
            for (k, h) in g.wheels.iter().enumerate() {
                let hub = people::world_point(scene, *h, g.root, V3::zeros());
                pts.push((WHEEL[k], hub - v3(0.0, 0.62, 0.0)));
            }
            let s = seat_local(CarKind::Trap);
            pts.push(("seat", at + rot * v3(-s.0, s.2, s.1)));
            rig_parts(scene, &g.horse.rig, &mut pts);
            Some(finish(PropFig { at, rot, pts, speed: car.speed(), ..Default::default() }))
        }
        Prop::Horse => {
            let horses = crate::animals::of(&a.sim);
            let id = lock.or_else(|| nearest(a, r.horses.keys().filter_map(|k| horses.horses.iter().find(|h| h.id == *k)).map(|h| (h.id, v3(h.x, 0.0, h.z)))))?;
            *lock = Some(id);
            let sp = horses.horses.iter().find(|h| h.id == id).map_or(0.0, |h| h.speed);
            quad(scene, &r.horses.get(&id)?.rig, crate::beasts::HORSE_SOLES, sp)
        }
        Prop::Course => {
            let k = lock.or_else(|| r.courses.keys().min().copied())?;
            *lock = Some(k);
            let g = r.courses.get(&k)?;
            let mut p = quad(scene, &g.dog, crate::beasts::DOG_SOLES, 0.0)?;
            if let Some(h) = frame_of(scene, g.hare.root) {
                p.pts.push(("hare", h.0));
            }
            Some(p)
        }
        Prop::Stray => {
            let rigs = r.strays.rigs();
            let h = a.sim.posing().him;
            let (k, rig) = rigs.into_iter().filter_map(|(id, rig)| frame_of(scene, rig.root).map(|f| (id, rig, f.0))).filter(|x| lock.is_none_or(|l| l == x.0)).min_by(|x, y| (x.2.x - h.x).hypot(x.2.z - h.z).total_cmp(&(y.2.x - h.x).hypot(y.2.z - h.z))).map(|x| (x.0, x.1))?;
            *lock = Some(k);
            quad(scene, rig, crate::beasts::DOG_SOLES, 0.0)
        }
        Prop::Sheep => {
            let h = a.sim.posing().him;
            let (k, rig) = r.sheep.iter().filter(|(k, _)| lock.is_none_or(|l| l == **k)).filter_map(|(k, s)| s.rig.as_ref().map(|r| (*k, r))).filter_map(|(k, rig)| frame_of(scene, rig.root).map(|f| (k, rig, f.0))).min_by(|x, y| (x.2.x - h.x).hypot(x.2.z - h.z).total_cmp(&(y.2.x - h.x).hypot(y.2.z - h.z))).map(|x| (x.0, x.1))?;
            *lock = Some(k);
            let (at, rot) = frame_of(scene, rig.root)?;
            let mut pts = vec![];
            rig_parts(scene, rig, &mut pts);
            Some(finish(PropFig { at, rot: rot * rot_y(PI / 2.0), pts, ..Default::default() }))
        }
    }
}
