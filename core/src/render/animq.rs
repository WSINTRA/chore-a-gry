//! The movement-quality probe (`node harness/anim-quality.mjs`, harness/docs/animq.md): while it
//! is on (`animq 1|0`) the snapshot's `aq` field carries, for every frame, the figures as they
//! were drawn (the player, the people near him, drivers on a box or in a seat, horses in the
//! shafts, loose horses and dogs) and what the simulation said of them, with where posing meant
//! each figure's hands to be and where what they hold is drawn, for the harness to measure. Only read: it is
//! given the scene after all the posing and changes nothing. Off (the default) `aq` is 0.
//!
//! A figure is given as its root in the world and its joints in the root's own space (small
//! numbers, so that nothing is lost to the size of the map), which the harness puts together.
//! `LAYOUT` names the numbers; the harness reads them by name (`aq.layout` comes with every frame's
//! first, see `App::animq_snapshot`), so adding one here does not break an older reading.
use crate::footing::{self, Asker, Hint};
use super::*;
use std::fmt::Write;
use std::sync::atomic::{AtomicBool, Ordering};

/// The probe is on (`animq 1|0`). One switch, as there is one page (as `app::perf`).
static ON: AtomicBool = AtomicBool::new(false);

pub(crate) fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

pub(crate) fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// People further from the player than this are not given, nor more than `MOST` of them.
const NEAR: f32 = 30.0;
const MOST: usize = 4;

/// The numbers of a figure, in order: the root in the world (place, turn as a quaternion
/// `i j k w`, size), then in the root's space the turns of the pelvis, the top of the back and
/// the head, and the points (x y z each): the middle of the hips, the top of the back, the neck,
/// and for the left side then the right the shoulder, elbow, wrist, hip, knee, ankle, heel, ball
/// of the foot and tip of the toe; then the height of the walkable surface under each heel and
/// ball (left heel, left ball, right heel, right ball) and whether the figure is shown; last
/// the hands (`people::HandsAt`): where posing meant the left and the right to be (what `wrist`
/// is meant to reach, in the root's space) and how strongly each (0: left to the gait, 1: there),
/// and where the thing each holds is drawn (in the root's space) and whether it holds one.
pub(crate) const LAYOUT: &str = "root:3 root_q:4 scale:1 pelvis_q:4 chest_q:4 head_q:4 pelvis:3 chest:3 neck:3 \
shoulder_l:3 elbow_l:3 wrist_l:3 hip_l:3 knee_l:3 ankle_l:3 heel_l:3 ball_l:3 toe_l:3 \
shoulder_r:3 elbow_r:3 wrist_r:3 hip_r:3 knee_r:3 ankle_r:3 heel_r:3 ball_r:3 toe_r:3 \
ground:4 shown:1 goal_l:3 goal_r:3 goal_w:2 held_l:3 held_r:3 held:2";

fn put(o: &mut String, v: &[f32]) {
    for x in v {
        // (five places: a hundredth of a millimetre, a thousandth of a degree in a turn)
        let _ = write!(o, "{:.5},", if x.is_finite() { *x } else { 0.0 });
    }
}

fn put_q(o: &mut String, q: UnitQuaternion<f32>) {
    put(o, &[q.i, q.j, q.k, q.w]);
}

/// One figure's numbers (`LAYOUT`), each followed by a comma.
fn figure(scene: &Scene, g: &HumanGfx, o: &mut String) {
    let Some(root) = scene.get(g.root) else { return };
    put(o, &[root.pos.x, root.pos.y, root.pos.z]);
    put_q(o, root.rot);
    put(o, &[root.scale.x]);
    let at = |h: H, local: V3| {
        let (p, q) = under_root(scene, h, g.root);
        p + q * local
    };
    let turn = |h: H| under_root(scene, h, g.root).1;
    let chest = g.trunk.as_ref().map(|t| t.back[3]);
    put_q(o, turn(g.body));
    put_q(o, chest.map_or(turn(g.body), turn));
    put_q(o, g.head.map_or(turn(g.body), turn));
    let mut pts: Vec<V3> = vec![at(g.body, v3(0.0, HIP_Y, 0.0)), chest.map_or(at(g.body, v3(0.0, SHOULDER_Y, 0.0)), |h| at(h, V3::zeros())), g.head.map_or(at(g.body, v3(NECK.0, NECK.1, NECK.2)), |h| at(h, V3::zeros()))];
    let mut soles = [V3::zeros(); 4];
    let feet = people::soles(scene, g);
    for k in 0..2 {
        pts.push(at(g.arm[k], V3::zeros()));
        pts.push(at(g.fore[k], V3::zeros()));
        pts.push(at(g.fore[k], v3(0.0, -HAND, 0.0)));
        pts.push(at(g.leg[k], V3::zeros()));
        pts.push(at(g.shin[k], V3::zeros()));
        // the foot: the ankle (skeleton v2: the foot's own bone), then its sole (`people::soles`)
        let ankle = match &g.trunk {
            Some(t) => at(t.foot[k], V3::zeros()),
            None => at(g.shin[k], v3(0.0, -FOOT + 0.07, 0.0)),
        };
        let [heel, ball, toe] = feet[k];
        pts.extend([ankle, heel, ball, toe]);
        soles[k * 2] = heel;
        soles[k * 2 + 1] = ball;
    }
    for p in &pts {
        put(o, &[p.x, p.y, p.z]);
    }
    for s in soles {
        let w = root.pos + root.rot * (root.scale.component_mul(&s));
        put(o, &[footing::at(w.x, w.z, Asker::Feet, Hint::NONE).y]);
    }
    put(o, &[if root.visible { 1.0 } else { 0.0 }]);
    let h = &g.hands_at;
    for (p, _) in h.goal {
        put(o, &[p.x, p.y, p.z]);
    }
    put(o, &[h.goal[0].1, h.goal[1].1]);
    for w in h.held {
        // (in the root's space, as the wrist is)
        let p = w.map_or(V3::zeros(), |w| (root.rot.inverse() * (w - root.pos)).component_div(&root.scale));
        put(o, &[p.x, p.y, p.z]);
    }
    put(o, &[h.held[0].is_some() as u8 as f32, h.held[1].is_some() as u8 as f32]);
}

// (a man's head as a ball and his trunk as a rod, for how near a fist came: the same a punch
// is aimed at)
use crate::boxing::aim::{HEAD_MID, HEAD_R, RIBS_UP, TRUNK_R};

/// Where a punch at this figure is thrown, as he is drawn, in the world: the middle of his
/// head (`high`) or his lower ribs on the line of his back, and how far from that point his
/// surface is (at his own size).
fn aim_at(scene: &Scene, g: &HumanGfx, high: bool) -> (V3, f32) {
    let size = scene.get(g.root).map_or(1.0, |r| r.scale.x);
    if high {
        let p = match g.head {
            Some(h) => people::world_point(scene, h, g.root, v3(HEAD_MID.0, HEAD_MID.1, HEAD_MID.2)),
            None => people::world_point(scene, g.body, g.root, v3(NECK.0 + HEAD_MID.0, NECK.1 + HEAD_MID.1, NECK.2 + HEAD_MID.2)),
        };
        return (p, HEAD_R * size);
    }
    let hips = people::world_point(scene, g.body, g.root, v3(0.0, HIP_Y, 0.0));
    let top = match g.trunk.as_ref() {
        Some(t) => people::world_point(scene, t.back[3], g.root, V3::zeros()),
        None => people::world_point(scene, g.body, g.root, v3(0.0, SHOULDER_Y, 0.0)),
    };
    (hips + (top - hips) * RIBS_UP, TRUNK_R * size)
}

/// One punch in flight (`aq.f`): who throws it (0 the player, else the man's id), whom at (0
/// the player, a man's id, -1 nobody), which (1 jab, 2 cross, 3 hook, 4 body, 5 shove), how far
/// to its moment (1 at it and after), 1 on the frame its moment came, what became of it
/// (`Fighter::landed`: 0 nothing yet, or it missed or was slipped; 1 it landed; 2 on a guard),
/// then the point it is thrown at in the world and how far that man's surface is from the
/// point (`aim_at`; zeros when at nobody).
fn punch(o: &mut String, who: u32, at: Option<(u32, (V3, f32))>, f: &crate::boxing::Fighter) {
    use crate::boxing::Move;
    let Some(mv) = f.mv else { return };
    let sp = mv.spec();
    let which = match mv {
        Move::Jab => 1,
        Move::Cross => 2,
        Move::Hook => 3,
        Move::Body => 4,
        Move::Shove => 5,
    };
    // (its moment came in the step just made: the punch's clock has gone no further past it
    // than one step takes it, at the harness's 1/60 s)
    let lands = f.mv_done && (f.mv_t - sp.hit) * f.mv_slow < 1.0 / 60.0 + 1e-4;
    let _ = write!(o, "[{},{},", who, at.map_or(-1, |a| a.0 as i64));
    let (p, r) = at.map_or((V3::zeros(), 0.0), |a| a.1);
    put(o, &[which as f32, (f.mv_t / sp.hit).min(1.0), lands as u8 as f32, f.landed as f32, p.x, p.y, p.z, r]);
    o.pop();
    o.push_str("],");
}

/// One animal's numbers: its kind (1 a loose horse, 2 a coursing dog, 3 a stray, 4 a guard
/// dog), its id, where its root is drawn (x, z), then each foot's sole x y z and the ground
/// drawn under it (near hind, near fore, off hind, off fore).
fn animal(scene: &Scene, o: &mut String, kind: u8, id: u32, rig: &crate::beasts::Rig, soles: ((f32, f32), (f32, f32)), near: &dyn Fn(f32, f32) -> bool) {
    let Some(root) = scene.get(rig.root).filter(|n| n.visible && near(n.pos.x, n.pos.z)) else { return };
    let Some(feet) = rig.soles(scene, soles.0, soles.1) else { return };
    let _ = write!(o, "[{kind},{id},");
    put(o, &[root.pos.x, root.pos.z]);
    for f in feet {
        put(o, &[f.x, f.y, f.z, footing::at(f.x, f.z, Asker::Feet, Hint::NONE).y]);
    }
    o.pop();
    o.push_str("],");
}

impl Render {
    /// The `aq` field's value for this frame (harness/docs/animq.md): the camera (where it is,
    /// what it looks at, its field of view, and 1 if something solid is between it and his
    /// chest), the player
    /// (`p`: what the simulation says, x y z heading speed phase and his speed upward, then his
    /// figure), the people within `NEAR` of him (`n`: each an id, x y z heading speed phase and
    /// 1 dead, 2 a ragdoll, 4 aiming, then the figure), whoever drives a trap or a motor near
    /// him (`d`: the vehicle's id, x, z, speed, then the figure), the horses in the shafts
    /// (`h`: the trap's id, x, z, speed, each hoof's sole x y z and the ground under it) and
    /// the loose horses and the dogs near him (`a`: `animal`), and the punches in flight (`f`:
    /// `punch`).
    pub(crate) fn animq(&self, scene: &Scene, sim: &Sim) -> String {
        let mut o = String::with_capacity(4096);
        let c = sim.shot();
        // (the probe is the harness's: it reads everything, as the posing does)
        let town = sim.posing();
        let p = town.him;
        let _ = write!(o, "{{\"cam\":[");
        // (his chest, wherever he is: on foot, a ragdoll, in a seat; hidden from the camera if
        // anything solid of the world is on the line between them)
        let chest = match (p.rag.as_ref(), sim.his_car()) {
            (Some(rd), _) => rd.hips() + v3(0.0, 0.3, 0.0),
            (None, Some(c)) => v3(c.x, c.footing().y + 1.2, c.z),
            _ => v3(p.x, p.y + 1.2, p.z),
        };
        let to = c.pos - chest;
        let far = to.norm();
        let hidden = far > 0.6 && sim.world().cast_sphere(chest, to / far, far - 0.3, 0.05).is_some();
        put(&mut o, &[c.pos.x, c.pos.y, c.pos.z, c.target.x, c.target.y, c.target.z, c.fov, hidden as u8 as f32]);
        o.pop();
        let _ = write!(o, "],\"p\":[");
        put(&mut o, &[p.x, p.y, p.z, p.heading, p.speed, p.phase, p.vy]);
        figure(scene, &self.player, &mut o);
        o.pop();
        o.push_str("],\"n\":[");
        let mut near: Vec<(f32, &Human)> = town.people.iter().filter(|h| self.humans.contains_key(&h.id)).map(|h| ((h.x - p.x).hypot(h.z - p.z), h)).filter(|(d, _)| *d < NEAR).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)));
        for (_, h) in near.iter().take(MOST) {
            let _ = write!(o, "[{},", h.id);
            let flags = h.dead as u8 | (h.rag.is_some() as u8) << 1 | (h.aiming as u8) << 2;
            put(&mut o, &[h.x, h.y, h.z, h.heading, h.speed, h.phase, flags as f32]);
            figure(scene, &self.humans[&h.id], &mut o);
            o.pop();
            o.push_str("],");
        }
        if o.ends_with(',') {
            o.pop();
        }
        o.push_str("],\"d\":[");
        let close = |x: f32, z: f32| (x - p.x).hypot(z - p.z) < NEAR;
        let mut ids: Vec<u32> = town.vehicles.iter().filter(|c| close(c.x, c.z)).map(|c| c.id).collect();
        ids.sort_unstable();
        for id in &ids {
            let Some(car) = town.vehicles.iter().find(|c| c.id == *id) else { continue };
            let driver = self.traps.get(id).and_then(|t| t.driver.as_ref()).or_else(|| self.cars.get(id).and_then(|c| c.driver.as_ref()));
            if let Some(g) = driver {
                let _ = write!(o, "[{id},");
                put(&mut o, &[car.x, car.z, car.speed()]);
                figure(scene, g, &mut o);
                o.pop();
                o.push_str("],");
            }
        }
        if o.ends_with(',') {
            o.pop();
        }
        o.push_str("],\"h\":[");
        for id in &ids {
            let (Some(car), Some(t)) = (town.vehicles.iter().find(|c| c.id == *id), self.traps.get(id)) else { continue };
            let _ = write!(o, "[{id},");
            put(&mut o, &[car.x, car.z, car.speed()]);
            for h in &t.horse_points.hooves {
                put(&mut o, &[h.x, h.y, h.z, footing::at(h.x, h.z, Asker::Feet, Hint::NONE).y]);
            }
            o.pop();
            o.push_str("],");
        }
        if o.ends_with(',') {
            o.pop();
        }
        o.push_str("],\"a\":[");
        use crate::beasts::{DOG_SOLES, HORSE_SOLES};
        let mut horses: Vec<&u32> = self.horses.keys().collect();
        horses.sort_unstable();
        for id in horses {
            animal(scene, &mut o, 1, *id, &self.horses[id].rig, HORSE_SOLES, &close);
        }
        let mut courses: Vec<&u32> = self.courses.keys().collect();
        courses.sort_unstable();
        for id in courses {
            animal(scene, &mut o, 2, *id, &self.courses[id].dog, DOG_SOLES, &close);
        }
        for (id, rig) in self.strays.rigs() {
            animal(scene, &mut o, 3, id, rig, DOG_SOLES, &close);
        }
        for (k, rig) in self.stealth.dogs().iter().enumerate() {
            animal(scene, &mut o, 4, k as u32, rig, DOG_SOLES, &close);
        }
        if o.ends_with(',') {
            o.pop();
        }
        // the punches in flight: his at the man he is squared up to, and theirs at him
        o.push_str("],\"f\":[");
        let fights = crate::fight::of(sim);
        let high = |f: &crate::boxing::Fighter| f.mv.is_some_and(|m| m.spec().high);
        if fights.fists {
            let at = Some(fights.target).filter(|_| fights.lock).and_then(|id| self.humans.get(&id).map(|g| (id, aim_at(scene, g, high(&fights.me)))));
            punch(&mut o, 0, at, &fights.me);
        }
        for (_, h) in near.iter().take(MOST) {
            if let Some(f) = fights.fighter(h.id).filter(|f| f.hostile) {
                punch(&mut o, h.id, Some((0, aim_at(scene, &self.player, high(f)))), f);
            }
        }
        if o.ends_with(',') {
            o.pop();
        }
        o.push_str("]}");
        o
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many numbers `LAYOUT` names.
    fn layout_len() -> usize {
        LAYOUT.split_whitespace().map(|f| f.split(':').nth(1).unwrap().parse::<usize>().unwrap()).sum()
    }

    /// The probe gives the player as many numbers as its layout names, his hips over his feet
    /// and his feet on the ground he stands on, and changes nothing in the scene.
    #[test]
    fn the_probe_reads_the_player_as_he_is_drawn_and_changes_nothing() {
        let mut scene = Scene::default();
        let mut sim = Sim::new(crate::app::SEED);
        let mut r = Render::new(&mut scene);
        for _ in 0..30 {
            sim.step(&Input::default(), 1.0 / 60.0);
            r.sync(&mut scene, &mut sim, 1.0 / 60.0);
        }
        let before: Vec<(V3, UnitQuaternion<f32>)> = r.player.leg.iter().chain(&r.player.shin).chain(&r.player.arm).map(|h| (scene.get(*h).unwrap().pos, scene.get(*h).unwrap().rot)).collect();
        let json = r.animq(&scene, &sim);
        let after: Vec<(V3, UnitQuaternion<f32>)> = r.player.leg.iter().chain(&r.player.shin).chain(&r.player.arm).map(|h| (scene.get(*h).unwrap().pos, scene.get(*h).unwrap().rot)).collect();
        assert_eq!(before, after);
        let p = json.split("\"p\":[").nth(1).unwrap().split(']').next().unwrap();
        let v: Vec<f32> = p.split(',').map(|x| x.parse().unwrap()).collect();
        assert_eq!(v.len(), 7 + layout_len(), "the player's numbers are not the layout's: {json}");
        // the names in order, to find a point
        let mut at = 7;
        let mut find = std::collections::HashMap::new();
        for f in LAYOUT.split_whitespace() {
            let (name, n) = f.split_once(':').unwrap();
            find.insert(name, at);
            at += n.parse::<usize>().unwrap();
        }
        let (root_y, scale) = (v[find["root"] + 1], v[find["scale"]]);
        let pelvis = &v[find["pelvis"]..][..3];
        assert!((pelvis[1] - HIP_Y).abs() < 0.12 && pelvis[0].abs() < 0.08, "the hips are not over the feet: {pelvis:?}");
        for (k, name) in ["heel_l", "ball_l", "heel_r", "ball_r"].iter().enumerate() {
            let sole = root_y + scale * v[find[name] + 1];
            let ground = v[find["ground"] + k];
            assert!((sole - ground).abs() < 0.04, "{name} is {} m off the ground stood still", sole - ground);
        }
        assert_eq!(v[find["shown"]], 1.0);
        // (stood with nothing in his hands: no goal for either, nothing held)
        assert_eq!(&v[find["goal_w"]..][..2], &[0.0, 0.0]);
        assert_eq!(&v[find["held"]..][..2], &[0.0, 0.0]);
    }

    /// AN15: the probe says when something solid of the world is between the camera and his
    /// chest. Stood beside a building's wall (`goto alongside`) with the follow camera behind
    /// him, nothing is; with the camera put through the wall's face, the wall is.
    #[test]
    fn the_probe_says_when_something_solid_is_between_the_camera_and_him() {
        let mut a = crate::app::App::new();
        for c in ["dev noheat 1", "dev god 1", "time 11", "tp -40 -30 0"] {
            a.command(c);
        }
        for _ in 0..30 {
            a.frame(1.0 / 60.0);
        }
        let was = (a.sim.him().x, a.sim.him().z);
        a.command("goto alongside 1.2");
        for _ in 0..30 {
            a.frame(1.0 / 60.0);
        }
        let p = a.sim.him();
        let (x, y, z, h) = (p.x, p.y, p.z, p.heading);
        assert!((x - was.0).hypot(z - was.1) > 1.0, "a wall to stand beside was found");
        let hidden = |a: &crate::app::App| {
            let json = a.render.animq(&a.scene, &a.sim);
            let cam: Vec<f32> = json.split("\"cam\":[").nth(1).unwrap().split(']').next().unwrap().split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(cam.len(), 8);
            cam[7]
        };
        assert_eq!(hidden(&a), 0.0, "the follow camera behind him has him in sight");
        // (the wall is on his right, 1.2 m off: 4 m that way is inside the building)
        a.sim.frame(crate::sim::Shot { pos: v3(x - h.cos() * 4.0, y + 1.5, z + h.sin() * 4.0), ..a.sim.shot() });
        assert_eq!(hidden(&a), 1.0, "from inside the building the wall is between them");
    }

    /// The body `boxing::aim` works out for a punch to go to (a man's head, his ribs, the
    /// thrower's shoulders) is the body drawn, squared up behind their guards and through a jab
    /// and a cross up to the moment each lands: to 2 cm up, down and along the way between them
    /// (the shoulders 3), and to 5 cm across it (the weight a man stood still puts on one leg
    /// and then the other is not worked out: a fist that much to one side is still on his chin).
    #[test]
    fn the_man_a_punch_is_aimed_at_is_the_man_as_drawn() {
        let mut a = crate::app::App::new();
        for c in ["dev noheat 1", "dev god 1", "time 11", "tp -40 -30 0", "box spar brawler 1"] {
            a.command(c);
        }
        for _ in 0..20 {
            a.frame(1.0 / 60.0);
        }
        a.command("box lock");
        a.command("box foe near 30 1.0");
        let id = crate::fight::of(&a.sim).target;
        // each point `boxing::aim` works out against the same point as drawn: what, metres off
        // in the plane of the way between them, and across it (they face each other along z)
        let off = |a: &crate::app::App| -> Vec<(&'static str, f32, f32)> {
            let t = a.render.time;
            let h = a.sim.people().iter().find(|h| h.id == id).unwrap();
            let (g, me) = (&a.render.humans[&id], &a.render.player);
            let (him, i) = (crate::fight::stood_man(&a.sim, h, t + id as f32), crate::fight::stood_him(&a.sim, t));
            let joint = |g: &HumanGfx, k: usize| people::world_point(&a.scene, g.arm[k], g.root, V3::zeros());
            let d = |what, x: V3, y: V3| (what, (x.y - y.y).hypot(x.z - y.z), (x.x - y.x).abs());
            vec![
                d("his head", him.head_mid(), aim_at(&a.scene, g, true).0),
                d("his ribs", him.ribs_mid(), aim_at(&a.scene, g, false).0),
                d("his left shoulder", him.shoulder(0), joint(g, 0)),
                d("my head", i.head_mid(), aim_at(&a.scene, me, true).0),
                d("my left shoulder", i.shoulder(0), joint(me, 0)),
                d("my right shoulder", i.shoulder(1), joint(me, 1)),
            ]
        };
        let mut worst: Vec<(&'static str, f32, f32)> = Vec::new();
        let note = |a: &crate::app::App, worst: &mut Vec<(&'static str, f32, f32)>| {
            for (what, d, across) in off(a) {
                match worst.iter_mut().find(|w| w.0 == what) {
                    Some(w) => (w.1, w.2) = (w.1.max(d), w.2.max(across)),
                    None => worst.push((what, d, across)),
                }
            }
        };
        // squared up, guards up (once they have settled where the harness put them)
        for k in 0..90 {
            a.frame(1.0 / 60.0);
            if k >= 40 {
                note(&a, &mut worst);
            }
        }
        // and through a jab and a cross thrown as the book has them (the trunk leaning and
        // turning behind each), up to its moment
        crate::compare::set(crate::compare::Rule::Aim, false);
        let mut flying = 0;
        for key in [crate::js::K_FIRE, crate::js::K_ALT] {
            a.keys = key;
            for k in 0..90 {
                crate::fight::mine(&mut a.sim).hitstop = 0.0;
                a.frame(1.0 / 60.0);
                if k == 1 {
                    a.keys = 0;
                }
                let me = &crate::fight::of(&a.sim).me;
                if me.mv.is_some() && !me.mv_done {
                    flying += 1;
                    note(&a, &mut worst);
                }
            }
        }
        crate::compare::set(crate::compare::Rule::Aim, true);
        assert!(flying > 15, "a jab and a cross on their way: {flying} frames");
        // and with the rule on the fist as drawn is on the head as drawn at a punch's moment
        // (a jab and a cross from a short metre, and the cross from toe to toe and from the
        // middle of its reach, where he has to lean in for it: he is stood that much further
        // off than he is at its moment, for the step in behind it)
        for (key, hand, place) in [(crate::js::K_FIRE, 0, 0.95), (crate::js::K_ALT, 1, 0.95), (crate::js::K_ALT, 1, 1.026), (crate::js::K_ALT, 1, 1.315)] {
            for _ in 0..66 {
                a.frame(1.0 / 60.0);
            }
            a.command("box foe daze 0");
            a.command("box wind 1");
            a.command(&format!("box foe near 3 {place}"));
            for _ in 0..15 {
                a.frame(1.0 / 60.0);
            }
            a.keys = key;
            // (and from then it stays where it met him: it does not go into a man knocked back)
            let (mut gap, mut least) = (None, f32::MAX);
            for k in 0..40 {
                a.frame(1.0 / 60.0);
                if k == 1 {
                    a.keys = 0;
                }
                let f = &crate::fight::of(&a.sim).me;
                if f.mv.is_some() && f.mv_done {
                    let (g, me) = (&a.render.humans[&id], &a.render.player);
                    let fist = people::world_point(&a.scene, me.fore[hand], me.root, v3(0.0, -HAND, 0.0));
                    let (head, r) = aim_at(&a.scene, g, true);
                    let now = (fist - head).norm() - r - crate::boxing::aim::FIST_R;
                    gap = gap.or(Some(now));
                    least = least.min(now);
                }
            }
            assert!(gap.is_some_and(|g| (-0.03..0.035).contains(&g)), "from {place} m: at its moment the fist is {gap:?} m from his head");
            assert!(least > -0.03, "and after it never further into it than {least} m");
        }
        let most = |what: &str| if what.contains("shoulder") { 0.03 } else { 0.02 };
        assert!(worst.iter().all(|(what, d, across)| *d <= most(what) && *across <= 0.05), "aim.rs's body against the one drawn (what, metres off, metres off across): {worst:?}");
    }

    /// F4: the hand of a man's guard stays off his own head through a punch thrown at the
    /// player, as he is drawn: his wrist no nearer the line from the foot of his neck up
    /// through his head than the harness allows (`harness/animq/measure.mjs`, `validity`: a
    /// head of 8.5 cm and a wrist of 3, and 1.5 cm of give), for a cross and a body shot from
    /// toe to toe and from the far edge of the cross's reach, where he leans right in for it.
    #[test]
    fn the_hand_of_his_guard_stays_off_his_own_head() {
        let mut a = crate::app::App::new();
        for c in ["dev noheat 1", "dev god 1", "time 11", "tp -40 -30 0", "box spar boxer 1"] {
            a.command(c);
        }
        for _ in 0..20 {
            a.frame(1.0 / 60.0);
        }
        a.command("box lock");
        let id = crate::fight::of(&a.sim).target;
        for (mv, d) in [("cross", 1.34), ("cross", 1.31), ("cross", 0.84), ("body", 1.04), ("body", 0.84), ("jab", 1.2), ("hook", 1.0)] {
            for c in ["box daze 0", "box wind 1", "box foe daze 0", "box foe wind 1"] {
                a.command(c);
            }
            a.command(&format!("box foe near 3 {d}"));
            for _ in 0..30 {
                a.frame(1.0 / 60.0);
            }
            a.command(&format!("box foe throw {mv}"));
            let mut least = (f32::MAX, 0, 0);
            for k in 0..70 {
                a.frame(1.0 / 60.0);
                let g = &a.render.humans[&id];
                let size = a.scene.get(g.root).map_or(1.0, |r| r.scale.x);
                let head = g.head.unwrap();
                let (neck, top) = (people::world_point(&a.scene, head, g.root, V3::zeros()), people::world_point(&a.scene, head, g.root, v3(0.0, 0.16, 0.0)));
                for hand in 0..2 {
                    let wrist = people::world_point(&a.scene, g.fore[hand], g.root, v3(0.0, -HAND, 0.0));
                    let along = ((wrist - neck).dot(&(top - neck)) / (top - neck).norm_squared()).clamp(0.0, 1.0);
                    let off = (wrist - (neck + (top - neck) * along)).norm() / size;
                    if off < least.0 {
                        least = (off, hand, k);
                    }
                }
            }
            assert!(least.0 >= 0.115, "{mv} from {d} m: his wrist ({}) is {} m from the middle line of his head, {} frames in", least.1, least.0, least.2);
        }
    }

    /// F1: the probe gives a punch in flight. A jab at a man held a metre off (`box foe near
    /// <s> <d>`: he stays there) has one record a frame while the hand is out, his own (0) at
    /// that man, its moment marked on one step, landed, and the point it is thrown at is the
    /// middle of the man's head as he is drawn; with nobody throwing there is none.
    #[test]
    fn the_probe_gives_a_punch_in_flight_and_where_it_is_thrown() {
        let mut a = crate::app::App::new();
        for c in ["dev noheat 1", "dev god 1", "time 11", "tp -40 -30 0", "box spar brawler 1"] {
            a.command(c);
        }
        for _ in 0..20 {
            a.frame(1.0 / 60.0);
        }
        a.command("box lock");
        a.command("box foe near 5 1.0");
        let punches = |a: &crate::app::App| -> Vec<Vec<f32>> {
            let json = a.render.animq(&a.scene, &a.sim);
            let f = json.split("\"f\":[").nth(1).unwrap().trim_end_matches("]}");
            f.split("],").filter(|r| !r.is_empty()).map(|r| r.trim_matches(|c| c == '[' || c == ']').split(',').map(|x| x.parse().unwrap()).collect()).collect()
        };
        for _ in 0..30 {
            a.frame(1.0 / 60.0);
        }
        assert!(punches(&a).is_empty(), "nobody is throwing anything");
        let id = crate::fight::of(&a.sim).target;
        let man = a.sim.people().iter().find(|h| h.id == id).map(|h| (h.x, h.z)).unwrap();
        let d = (man.0 - a.sim.him().x).hypot(man.1 - a.sim.him().z);
        assert!((d - 1.0).abs() < 0.05, "held where he was put: {d:.2} m off");
        a.keys = crate::js::K_FIRE;
        let (mut seen, mut moments, mut landed) = (0, 0, 0.0);
        for k in 0..40 {
            if crate::fight::of(&a.sim).hitstop > 0.0 {
                // (the picture is held on the blow: the same step shown again)
                crate::fight::mine(&mut a.sim).hitstop = 0.0;
            }
            a.frame(1.0 / 60.0);
            if k == 1 {
                a.keys = 0;
            }
            let p = punches(&a);
            let Some(r) = p.iter().find(|r| r[0] == 0.0) else { continue };
            assert_eq!(r.len(), 10);
            seen += 1;
            assert_eq!((r[1], r[2]), (id as f32, 1.0), "his jab, at the man he is squared up to");
            if r[4] == 1.0 {
                moments += 1;
                landed = r[5];
                // the point: over where the man stands, at the height of a head, a head's size
                let h = a.sim.people().iter().find(|h| h.id == id).unwrap();
                assert!((r[6] - h.x).hypot(r[8] - h.z) < 0.25 && (1.5..1.8).contains(&(r[7] - h.y)), "thrown at his head: {r:?} (he is at {} {} {})", h.x, h.y, h.z);
                assert!((0.09..0.13).contains(&r[9]));
            }
        }
        assert!(seen > 10, "a record a frame while the hand is out: {seen}");
        assert_eq!((moments, landed), (1, 1.0), "its moment once, and it landed");
    }

    /// One figure's numbers by name, from the probe's text for it (after `skip` numbers of
    /// what the simulation says).
    fn named(text: &str, skip: usize) -> std::collections::HashMap<&'static str, Vec<f32>> {
        let v: Vec<f32> = text.split(',').map(|x| x.parse().unwrap()).collect();
        assert_eq!(v.len(), skip + layout_len(), "a figure's numbers are not the layout's");
        let mut at = skip;
        let mut out = std::collections::HashMap::new();
        for f in LAYOUT.split_whitespace() {
            let (name, n) = f.split_once(':').unwrap();
            let n = n.parse::<usize>().unwrap();
            out.insert(name, v[at..at + n].to_vec());
            at += n;
        }
        out
    }

    /// AN5: the probe gives where posing meant a figure's hands to be and where what they hold
    /// is drawn. Up on the box of a trap he has both hands meant for the reins, altogether, and
    /// his wrists there to within 3 cm; the reins are drawn from those points, so what he holds
    /// is where his hands are meant. The horse in the shafts and a loose horse have their four
    /// hooves given, on the ground that is drawn under them. (The probe is not turned on: it is
    /// one switch for the page, and other tests are told what the page is.)
    #[test]
    fn the_probe_gives_the_hands_goals_what_they_hold_and_the_animals_feet() {
        let mut a = crate::app::App::new();
        for c in ["dev noheat 1", "dev god 1", "time 11", "tp -40 -30 0", "spawn trap"] {
            a.command(c);
        }
        for _ in 0..30 {
            a.frame(1.0 / 60.0);
        }
        // up onto its box (as the movement suite's `trap` does), and sat a second
        a.command("tp -40 -26.5 0");
        a.pressed |= crate::js::K_USE;
        let mut sat = 0;
        for _ in 0..900 {
            a.frame(1.0 / 60.0);
            sat = if a.sim.him().car.is_some() { sat + 1 } else { 0 };
            if sat > 90 {
                break;
            }
        }
        assert!(sat > 90, "he got up onto the trap");
        let json = a.render.animq(&a.scene, &a.sim);
        let p = json.split("\"p\":[").nth(1).unwrap().split(']').next().unwrap();
        let f = named(p, 7);
        assert_eq!(f["goal_w"], vec![1.0, 1.0], "both hands meant for the reins");
        assert_eq!(f["held"], vec![1.0, 1.0], "and holding them");
        for s in ["l", "r"] {
            let (wrist, goal, held) = (&f[format!("wrist_{s}").as_str()], &f[format!("goal_{s}").as_str()], &f[format!("held_{s}").as_str()]);
            let gap = |p: &[f32], q: &[f32]| ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt();
            assert!(gap(wrist, goal) < 0.03, "the {s} wrist is {:.1} cm from where it was meant", gap(wrist, goal) * 100.0);
            assert!(gap(goal, held) < 0.005, "the {s} rein is drawn {:.1} cm from where the hand was meant", gap(goal, held) * 100.0);
        }
        let hooves = json.split("\"h\":[[").nth(1).unwrap().split(']').next().unwrap();
        let h: Vec<f32> = hooves.split(',').map(|x| x.parse().unwrap()).collect();
        assert_eq!(h.len(), 4 + 16);
        for k in 0..4 {
            assert!((h[4 + k * 4 + 1] - h[4 + k * 4 + 3]).abs() < 0.02, "a hoof of the horse in the shafts is {} m off the ground", h[4 + k * 4 + 1] - h[4 + k * 4 + 3]);
        }
        // a loose horse, where the map has one
        a.command("goto loose");
        for _ in 0..60 {
            a.frame(1.0 / 60.0);
        }
        let json = a.render.animq(&a.scene, &a.sim);
        let animals = json.split("\"a\":[").nth(1).unwrap().trim_end_matches("]}");
        let first: Vec<f32> = animals.trim_start_matches('[').split(']').next().unwrap().split(',').map(|x| x.parse().unwrap()).collect();
        assert_eq!(first.len(), 4 + 16, "a loose horse near him: {animals}");
        assert_eq!(first[0], 1.0);
        for k in 0..4 {
            let up = first[4 + k * 4 + 1] - first[4 + k * 4 + 3];
            assert!((-0.02..0.25).contains(&up), "a hoof of a loose horse is {up} m off the ground");
        }
    }
}
