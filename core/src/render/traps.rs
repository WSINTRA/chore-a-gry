//! The horse traps and the animals: a trap and its horse, harness and reins, the driver on the
//! box, the loose horses, and the coursing (the dog, the hare, the men at the slip). Moved out of
//! `render.rs` as it was (AGILE.md 10.2).
use crate::footing::{self, Asker, Hint};
use super::*;

/// A horse and trap: the cart and its wheels, the cob in the shafts, whoever is driving, and the
/// reins from their hands through the terrets to the bit.
pub(super) struct TrapGfx {
    pub(super) root: H,
    pub(super) body: H,
    pub(super) wheels: [H; 2],
    pub(super) horse: HorseGfx,
    pub(super) driver: Option<HumanGfx>,
    /// what a job has put behind the seat
    pub(super) load: Vec<H>,
    pub(super) reins: [H; 4],
    /// the cart's own heading: it follows the horse round a corner a little late
    pub(super) cart_h: f32,
    pub(super) lead: f32,
    pub(super) horse_points: HorsePoints,
    /// BOXING HOOK: built charred (burnt by Mallone's lads, `story` `burn`).
    pub(super) charred: bool,
    /// How far the driver has shifted along the seat to make room (0..1).
    pub(super) shift: f32,
    /// How the driver sits by his pace and effort (`render/drive.rs`, the rule `drive`), the
    /// player's as anyone's.
    pub(super) drive: super::drive::Drive,
}

/// RIDE HOOK: metres the driver moves along the seat for Ladjo, and where Ladjo sits then
/// (metres right of the middle: on the nearside half, his hands in his lap).
const SHIFT: f32 = 0.08;
const RIDER_RIGHT: f32 = -0.25;

/// A match's tell (`Car::trot_tell`, `trotting/gait.rs`): his stride short and his head flung
/// up, as `HorseAnim::kept` carries it.
const TELL_HEAD: f32 = 2.5;

/// The cart's wheel radius, and where the underside of a shaft's tip is (metres ahead of the
/// axle, metres up) on level ground (`assets/cart.py`: `R`, the last point of the shafts).
const WHEEL_R: f32 = 0.62;
const SHAFT_TIP: (f32, f32) = (3.15, 1.04);

/// A coursing field: dog, hare, the three men and the slip lead.
pub(super) struct CourseGfx {
    pub(super) dog: Rig,
    pub(super) hare: Rig,
    pub(super) men: Vec<HumanGfx>,
    pub(super) lead: H,
}

/// Stretches a unit box node from `a` to `b`, `w` thick.
pub(super) fn stretch(scene: &mut Scene, h: H, a: V3, b: V3, w: f32) {
    let d = b - a;
    let len = d.norm();
    if len < 1e-3 {
        return;
    }
    let up = if (d.y / len).abs() > 0.98 { Vector3::x() } else { Vector3::y() };
    let q = UnitQuaternion::face_towards(&d, &up);
    scene.node(h).set_position((a + b) * 0.5).set_rotation(q).set_scale(v3(w, w, len));
}

/// Horses further off than this are not drawn (they are heavy models).
pub(super) const HORSE_VIEW: f32 = 210.0;

pub(super) const HARE_SCALE: f32 = 1.3;

/// Sheep further off than this are not drawn; nearer than `SHEEP_NEAR` each is posed part by
/// part, beyond it drawn as one mesh (`beasts::SheepGfx`).
pub(super) const SHEEP_VIEW: f32 = 220.0;
pub(super) const SHEEP_NEAR: f32 = 55.0;

impl Render {
    pub(super) fn build_trap(&mut self, scene: &mut Scene, c: &Car) -> TrapGfx {
        // (BOXING HOOK: a trap burnt out by Mallone's lads is charred, and the cob led away)
        let mat = if c.wreck { Mat::Burnt(crate::tex::T_CART) } else { self.mats.tex[crate::tex::T_CART].clone() };
        let rig = build_rig(scene, &mat, &self.cart_surf, true);
        let (coat, marks) = crate::coats::of_trap(c.color);
        let horse = build_horse(scene, coat, marks, &self.horse_surf, 1.0, c.id as f32 * 3.7, Some(&self.harness_surf));
        let mut rein = || {
            let h = mesh_node(scene, vec![(self.line_surf.clone(), self.mats.solid.clone())], false);
            scene.node(h).set_visibility(false);
            h
        };
        let reins = [rein(), rein(), rein(), rein()];
        let z = v3(0.0, 0.0, 0.0);
        // (and a trap stood unhitched for a scene has no horse at all)
        if c.wreck || c.unhitched {
            scene.node(horse.rig.root).set_visibility(false);
        }
        TrapGfx { root: rig.root, body: rig.parts["body"], wheels: [rig.parts["wheel_l"], rig.parts["wheel_r"]], horse, driver: None, load: vec![], reins, cart_h: c.h, lead: 0.0, horse_points: HorsePoints { bit: [z, z], terret: [z, z], hooves: [z; 4] }, charred: c.wreck, shift: 0.0, drive: Default::default() }
    }

    /// Draws a horse and trap: the cart on its axle, the horse between the shafts a little ahead
    /// of the cart into a turn, wheels turning with the ground covered, and the driver if it has
    /// one of its own (the player on the seat is posed by the caller). `ride`: Ladjo is climbing
    /// up beside its driver, or sat there, this long (`ride::view`): the driver shifts along
    /// the seat and looks round at him.
    /// Returns where the driver's hip point is, the cart's heading, and where a passenger's hip
    /// point is beside the driver.
    pub(super) fn sync_trap(&mut self, scene: &mut Scene, c: &Car, time: f32, dt: f32, ride: Option<f32>) -> (V3, f32, V3) {
        if self.traps.get(&c.id).is_some_and(|g| g.charred != c.wreck) {
            // burnt out since it was built: built again, charred
            if let Some(g) = self.traps.remove(&c.id) {
                scene.remove(g.root);
                scene.remove(g.horse.rig.root);
                for r in g.reins {
                    scene.remove(r);
                }
                if let Some(d) = g.driver {
                    scene.remove(d.root);
                }
            }
        }
        if !self.traps.contains_key(&c.id) {
            let g = self.build_trap(scene, c);
            self.traps.insert(c.id, g);
        }
        // an NPC driver appears and goes with the reins
        let want_driver = c.driver == Driver::Ai;
        if want_driver != self.traps[&c.id].driver.is_some() {
            let d = if want_driver {
                let (hs, size) = self.look_surf(driver_look(c.id));
                Some(build_human(scene, &hs, size).with_hunch(driver_look(c.id).hunch()))
            } else {
                None
            };
            let g = self.traps.get_mut(&c.id).unwrap();
            if let Some(old) = std::mem::replace(&mut g.driver, d) {
                scene.remove(old.root);
            }
        }
        let cam = self.cam;
        let g = self.traps.get_mut(&c.id).unwrap();
        // the horse turns first and the cart follows it round
        let k = (dt * 6.0).min(1.0);
        g.lead += ((c.yaw_rate * 0.22).clamp(-0.2, 0.2) - g.lead) * k;
        g.cart_h = c.h - g.lead * 0.55;
        let horse_h = c.h + g.lead;
        let (ax, az) = c.local(0.0, -TRAP_AXLE_BACK);
        let (hx, hz) = (ax + g.cart_h.sin() * 2.05, az + g.cart_h.cos() * 2.05);
        // on what is drawn there, on the level the trap is on (up on a bridge, its deck): the
        // wheels as any vehicle's, the cob as anyone's feet (they were on the land, a skin under
        // the road and a kerb under the pavement, and on the road under a bridge it was on)
        let level: footing::Level = c.upper.into();
        let (ay, hy) = (footing::at(ax, az, Asker::Wheel, Hint::on(level)).y, footing::at(hx, hz, Asker::Feet, Hint::on(level)).y);
        let broken = c.broken();
        let list = rot_x(if broken { 0.17 } else { 0.0 });
        let (pitch, at) = if c.unhitched {
            // no horse: tipped forward on the axle until the shaft tips rest on the ground
            let (tx, tz) = (ax + g.cart_h.sin() * SHAFT_TIP.0, az + g.cart_h.cos() * SHAFT_TIP.0);
            let (r, up) = (SHAFT_TIP.0.hypot(SHAFT_TIP.1 - WHEEL_R), (SHAFT_TIP.1 - WHEEL_R).atan2(SHAFT_TIP.0));
            let drop = ((footing::at(tx, tz, Asker::Feet, Hint::on(level)).y - ay - WHEEL_R) / r).clamp(-1.0, 1.0);
            let pitch = drop.asin() - up;
            // (turned about the axle, not the ground under it: the wheels stay where they stand)
            let tilt = rot_z(pitch) * list;
            (pitch, v3(0.0, WHEEL_R, 0.0) - tilt * v3(0.0, WHEEL_R, 0.0))
        } else {
            // shafts follow the lie of the land between axle and horse
            (((hy - ay) / 2.05).atan(), v3(0.0, 0.0, 0.0))
        };
        let tilt = rot_z(pitch) * list;
        let yaw = rot_y(g.cart_h - PI / 2.0);
        let cart_q = yaw * tilt;
        set(scene, g.root, v3(ax, ay, az) + yaw * at, cart_q);
        let roll = -c.odo / 0.62;
        for (i, w) in g.wheels.iter().enumerate() {
            let side = if i == 0 { -1.0 } else { 1.0 };
            if broken && i == 1 {
                // the off wheel lies in the road beside it (tipped forward on its shafts, the
                // cart lifts it no further off the ground than when only listing)
                let (mut p, mut q) = (v3(-0.5, 0.2, 1.35), rot_x(PI / 2.0 - 0.12));
                if c.unhitched {
                    let inv = tilt.inverse();
                    (p, q) = (inv * (list * p - at), inv * list * q);
                }
                scene.node(*w).set_position(p).set_rotation(q);
            } else {
                scene.node(*w).set_position(v3(0.0, 0.62, side * 0.78)).set_rotation(rot_z(roll - side * (c.h - g.cart_h) * 0.3));
            }
        }
        // (an unhitched trap's horse is not there to pose: its points stay where they were)
        let pts = if c.unhitched {
            g.horse_points.clone()
        } else {
            let anim = HorseAnim { x: hx, z: hz, level, heading: horse_h, speed: c.fwd().abs(), stride: c.stride, stride_m: crate::sim::trap_stride(c.fwd(), c.long_trot), t: time, harness: true, turn: c.yaw_rate, feed: false, kept: if c.trot_tell { TELL_HEAD } else { 0.0 }, trot: c.long_trot, tended: None };
            animate_horse(scene, &mut g.horse, &anim, dt)
        };
        g.horse_points = pts.clone();
        if !c.unhitched && (v3(hx, cam.y, hz) - cam).norm() < 80.0 {
            let sink = pts.hooves.iter().map(|h| footing::at(h.x, h.z, Asker::Feet, Hint::on(level)).y - h.y).fold(f32::MIN, f32::max);
            self.hoof_sink = self.hoof_sink.max(sink);
        }
        // the seat, on the right of the box (the driver moves along it to make room)
        let seat = seat_local(CarKind::Trap);
        g.shift += ((if ride.is_some() { 1.0 } else { 0.0 }) - g.shift).clamp(-dt * 2.5, dt * 2.5);
        let (fs, fc) = (g.cart_h.sin(), g.cart_h.cos());
        let at = |right: f32| v3(ax + fs * 0.08 - fc * right, ay, az + fc * 0.08 + fs * right);
        let hip = at(seat.0);
        let rider = at(RIDER_RIGHT);
        let mut hands: Option<[V3; 2]> = None;
        g.drive.step(c, dt);
        if let Some(d) = g.driver.as_mut() {
            let dh = at(seat.0 + SHIFT * crate::math::smooth01(g.shift));
            let (sx, sz) = (dh.x, dh.z);
            let mut gait = Gait::on_foot(sx, ay, sz, g.cart_h, 0.0, 0.0);
            gait.sit = [1.0, 1.0];
            gait.seat = seat.2;
            gait.duck = 0.06;
            gait.t = time;
            let mut h = rein_hands(time + c.id as f32);
            if crate::compare::on(crate::compare::Rule::Drive) {
                h = g.drive.pose(&mut gait, c.stride, time + c.id as f32);
            }
            // (the winner's arm, the loser's nod, cued by a match: `sim::BoxActs`)
            if g.drive.cued.0 != 0 {
                (gait.perf.gesture, gait.perf.gesture_t) = g.drive.cued;
                h = super::drive::on_box(&mut gait, h);
            }
            gait.hands = Some(h);
            gait.grip = [crate::gesture::H_REINS; 2];
            gait.near = near_cam(cam, hip);
            // (he looks round at whoever is climbing up beside him, and says hello)
            if let Some(t) = ride {
                let k = crate::math::smooth01(t / 0.6) * (1.0 - crate::math::smooth01((t - 3.2) / 0.8));
                gait.look = (0.75 * k, -0.1 * k);
            }
            pose_human(scene, d, &gait, dt);
            hands = Some(hand_world(&gait, &h.0));
        }
        self.sync_reins(scene, c.id, hands, &pts);
        // (for the probe: the reins are drawn from where the driver's hands were meant to be)
        if let (Some(d), Some(h)) = (self.traps.get_mut(&c.id).and_then(|g| g.driver.as_mut()), hands) {
            d.hands_at.held = h.map(Some);
        }
        (hip, self.traps[&c.id].cart_h, rider)
    }

    /// Reins: hand to the terret on the pad, terret to the bit, each side.
    pub(super) fn sync_reins(&mut self, scene: &mut Scene, id: u32, hands: Option<[V3; 2]>, pts: &HorsePoints) {
        let Some(g) = self.traps.get(&id) else { return };
        for r in g.reins {
            scene.node(r).set_visibility(hands.is_some());
        }
        if let Some(h) = hands {
            for k in 0..2 {
                // hands are [left, right]; the horse's points are [left, right] too
                stretch(scene, g.reins[k * 2], h[k], pts.terret[k], 0.014);
                stretch(scene, g.reins[k * 2 + 1], pts.terret[k], pts.bit[k], 0.014);
            }
        }
    }

    /// Horses on greens and in fields, and the coursing: nodes come and go with the simulation's
    /// lists, and anything a long way off is not drawn.
    pub(super) fn sync_animals(&mut self, scene: &mut Scene, sim: &Sim, dt: f32) {
        let (px, pz) = (sim.shot().pos.x, sim.shot().pos.z);
        let mut seen: HashSet<u32> = HashSet::new();
        for h in &crate::animals::of(sim).horses {
            seen.insert(h.id);
            let near = (h.x - px).hypot(h.z - pz) < HORSE_VIEW && !h.away;
            if !near {
                if let Some(g) = self.horses.get(&h.id) {
                    scene.node(g.rig.root).set_visibility(false);
                }
                continue;
            }
            if !self.horses.contains_key(&h.id) {
                let g = build_horse(scene, h.spot.coat, h.spot.marks, &self.horse_surf, h.spot.scale, h.spot.x * 0.37 + h.spot.z * 0.11, None);
                self.horses.insert(h.id, g);
            }
            let g = self.horses.get_mut(&h.id).unwrap();
            scene.node(g.rig.root).set_visibility(true);
            let anim = HorseAnim { x: h.x, z: h.z, level: footing::Level::Ground, heading: h.h, speed: h.speed, stride: h.stride, stride_m: crate::sim::horse_stride(h.speed), t: self.time, harness: false, turn: 0.0, feed: h.feed.is_some() && h.speed < 0.15, kept: if h.spot.home { crate::cob::carriage(sim) } else { 0.0 }, trot: false, tended: if h.spot.home { self.tack.tended(sim, (h.x, h.z)) } else { None } };
            let pts = animate_horse(scene, g, &anim, dt);
            // (for the harness: the hooves planted on a horsebox's ramp of a horse being led up or
            // down it, against the ramp)
            let boxes = || sim.cars().iter().filter(|c| crate::sim::horsebox::ramp_down(c));
            if h.led.is_some() && boxes().next().is_some() {
                let was = self.ramp_was.insert(h.id, (pts.hooves, h.x, h.z));
                let went = was.is_some_and(|(_, x, z)| (h.x - x).hypot(h.z - z) > 0.002);
                let planted = |i: usize| went && was.is_some_and(|(w, _, _)| (w[i] - pts.hooves[i]).norm() < 0.004);
                let gaps: Vec<f32> = (0..4).filter(|i| planted(*i)).filter_map(|i| {
                    let p = pts.hooves[i];
                    boxes().find_map(|c| crate::sim::horsebox::ramp_y(c, p.x, p.z)).map(|y| p.y - y)
                }).collect();
                if !gaps.is_empty() {
                    let r = &mut self.ramp_hooves;
                    r.0 += 1;
                    for g in gaps {
                        (r.1, r.2) = (r.1.max(-g), r.2.max(g));
                    }
                }
            } else {
                self.ramp_was.remove(&h.id);
            }
        }
        let gone: Vec<u32> = self.horses.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.horses.remove(&k) {
                scene.remove(g.rig.root);
            }
        }

        seen.clear();
        let (cx, cz) = (sim.posing().him.x, sim.posing().him.z);
        for s in &crate::animals::of(sim).sheep {
            seen.insert(s.id);
            let d = (s.x - px).hypot(s.z - pz);
            if d > SHEEP_VIEW {
                if let Some(g) = self.sheep.get(&s.id) {
                    if let Some(r) = &g.rig {
                        scene.node(r.root).set_visibility(false);
                    }
                    for h in g.far {
                        scene.node(h).set_visibility(false);
                    }
                }
                continue;
            }
            if !self.sheep.contains_key(&s.id) {
                let coat = crate::tex::SHEEP_COATS[(s.spot.coat as usize).min(3)];
                let g = build_sheep(scene, &self.mats.tex[coat], &self.sheep_whole, s.spot.coat == 1, s.spot.scale, s.spot.x * 0.71 + s.spot.z * 0.37);
                self.sheep.insert(s.id, g);
            }
            let g = self.sheep.get_mut(&s.id).unwrap();
            let watch = s.alert.then(|| (cx - s.x).atan2(cz - s.z));
            let anim = SheepAnim { x: s.x, z: s.z, heading: s.h, speed: s.speed, stride: s.stride, watch, t: self.time, near: d < SHEEP_NEAR };
            animate_sheep(scene, g, &self.sheep_surf, &anim, dt);
        }
        let gone: Vec<u32> = self.sheep.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.sheep.remove(&k) {
                if let Some(r) = g.rig {
                    scene.remove(r.root);
                }
                for h in g.far {
                    scene.remove(h);
                }
            }
        }

        seen.clear();
        for c in &crate::animals::of(sim).courses {
            seen.insert(c.id);
            if !self.courses.contains_key(&c.id) {
                let dog = build_rig(scene, &self.mats.tex[crate::tex::T_HOUND], &self.hound_surf, true);
                let hare = build_rig(scene, &self.mats.tex[crate::tex::T_HARE], &self.hare_surf, true);
                let mut men = vec![];
                for k in 0..3u32 {
                    // men of the town: not the two women's models
                    let look = Look::town([0u32, 1, 2, 3, 4, 7, 8, 9][((c.id.wrapping_mul(7919) + k * 13) >> 2) as usize % 8], c.id + k);
                    let (hs, size) = self.look_surf(look);
                    men.push(build_human(scene, &hs, size).with_hunch(look.hunch()));
                }
                let lead = mesh_node(scene, vec![(self.line_surf.clone(), self.mats.solid.clone())], false);
                self.courses.insert(c.id, CourseGfx { dog, hare, men, lead });
            }
            let cam = self.cam;
            let g = self.courses.get_mut(&c.id).unwrap();
            let held = matches!(c.phase, CoursePhase::Wait | CoursePhase::Law);
            let mood = match c.phase {
                CoursePhase::Wait => DogMood::Held,
                CoursePhase::Law => DogMood::Straining,
                CoursePhase::Check => DogMood::Casting,
                _ => DogMood::Loose,
            };
            animate_dog(scene, &g.dog, c.dog.x, c.dog.z, c.dog.h, c.dog.speed, c.dog.stride, mood, self.time);
            scene.node(g.hare.root).set_visibility(c.hare_out);
            if c.hare_out {
                animate_hare(scene, &g.hare, c.hare.x, c.hare.z, c.hare.h, c.hare.speed, c.hare.stride, HARE_SCALE);
            }
            // the men: one bends to the dog's collar while it is on the slip, the others watch
            let men = c.men();
            let mut hand = v3(0.0, 0.0, 0.0);
            for (k, m) in men.iter().enumerate() {
                let y = footing::at(m.0, m.1, Asker::Feet, Hint::NONE).y;
                let mut gait = Gait::on_foot(m.0, y, m.1, m.2, 0.0, 0.0);
                gait.t = self.time + k as f32 * 3.0;
                gait.near = near_cam(cam, v3(m.0, y, m.1));
                if k == 0 && held {
                    // the dog stands at his left knee
                    let q = rot_y(-m.2);
                    let collar = q * (v3(c.dog.x + c.dog.h.sin() * 0.45, y + 0.86, c.dog.z + c.dog.h.cos() * 0.45) - v3(m.0, y, m.1));
                    let target = v3(collar.x.clamp(0.1, 0.6), collar.y.max(0.8), collar.z.clamp(-0.1, 0.5));
                    gait.duck = 0.3;
                    gait.hands = Some(([target, target], [1.0, 0.0]));
                    hand = v3(m.0, y, m.1) + rot_y(m.2) * target;
                }
                pose_human(scene, &mut g.men[k], &gait, dt);
            }
            scene.node(g.lead).set_visibility(held);
            if held {
                let collar = v3(c.dog.x + c.dog.h.sin() * 0.47, footing::at(c.dog.x, c.dog.z, Asker::Feet, Hint::NONE).y + 0.82, c.dog.z + c.dog.h.cos() * 0.47);
                stretch(scene, g.lead, hand, collar, 0.02);
            }
        }
        let gone: Vec<u32> = self.courses.keys().filter(|k| !seen.contains(k)).copied().collect();
        for k in gone {
            if let Some(g) = self.courses.remove(&k) {
                scene.remove(g.dog.root);
                scene.remove(g.hare.root);
                scene.remove(g.lead);
                for m in g.men {
                    scene.remove(m.root);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::footing::Level;
    use crate::roads::{left, Class};
    use crate::sim::Sim;

    /// A trap stands on the road as it is drawn: its wheels' bottoms on the carriageway's top
    /// where any vehicle's are and its cob's hooves where anyone's feet are, on a street and up
    /// on the deck of the bypass's bridge. (They were on the land: 4 cm into the road, and on
    /// Langrigg Road 6.6 m under the bridge the trap was on.)
    #[test]
    fn a_trap_stands_on_the_road_as_it_is_drawn() {
        let n = crate::roads::net();
        let feet = |x: f32, z: f32, level: Level| footing::at(x, z, Asker::Feet, Hint::on(level)).y;
        // a street's left-hand lane where it is all but level for 5 m either way
        let (p, dir) = n
            .edges
            .iter()
            .filter(|e| e.class == Class::Street && e.len > 60.0)
            .map(|e| {
                let (p, d) = e.at(e.len * 0.5);
                ([p[0] + left(d)[0] * 1.3, p[1] + left(d)[1] * 1.3], d)
            })
            .find(|(p, d)| (-5..=5).all(|k| (feet(p[0] + d[0] * k as f32, p[1] + d[1] * k as f32, Level::Ground) - feet(p[0], p[1], Level::Ground)).abs() < 0.03))
            .expect("a level stretch of street");
        // (the bypass over Langrigg Road, along the deck)
        let bridge = ([-905.0f32, 545.0f32], n.nearest(-905.0, 545.0, 30.0).map(|h| n.edges[h.edge as usize].at(h.s).1).expect("the bypass"));
        for (what, (p, dir), level) in [("on a street", (p, dir), Level::Ground), ("on the bypass's bridge", bridge, Level::Upper)] {
            let heading = dir[0].atan2(dir[1]);
            let mut s = Sim::new(27);
            s.rig().vehicles.clear();
            let id = s.spawn_car(CarKind::Trap, p[0], p[1], heading, 0);
            s.rig().vehicles.iter_mut().find(|c| c.id == id).unwrap().upper = level == Level::Upper;
            let c = s.cars().iter().find(|c| c.id == id).unwrap();
            let mut scene = Scene::new();
            let mut r = Render::new(&mut scene);
            for f in 0..90 {
                r.sync_trap(&mut scene, c, f as f32 / 60.0, 1.0 / 60.0, None);
            }
            let g = &r.traps[&id];
            let (ax, az) = c.local(0.0, -TRAP_AXLE_BACK);
            let wheels = scene.node(g.root).pos.y;
            let road = feet(ax, az, level);
            if level == Level::Ground {
                assert!(road - footing::at(ax, az, Asker::Walker, Hint::NONE).y > 0.02, "{what}: the road is drawn no higher than the land under it");
            } else {
                assert!(road - feet(ax, az, Level::Ground) > 5.0, "{what}: no deck over the road");
            }
            assert!((wheels - road).abs() < 0.005, "{what}: the trap's wheels are at {wheels:.3}, the road is drawn at {road:.3}");
            let low = g.horse_points.hooves.iter().map(|h| h.y - feet(h.x, h.z, level)).fold(f32::MAX, f32::min);
            assert!(low.abs() < 0.02, "{what}: the cob's lowest hoof is {low:.3} m off what is drawn under it");
        }
    }
}
