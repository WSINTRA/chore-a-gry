//! Cars driven into the back gardens of Whinney Garth Estate, where the author's chase across
//! The Green ended: the fences between the gardens and the sheds at the bottom of them stop a
//! car (they were drawn and nothing else: a car went through the fence panels and stood wedged
//! in a shed).
use super::*;
use crate::roads::{self, layout::PlotKind};

/// A council block's frame as `town::council_block` lays it (`graph/plots.rs`, `build_plot`):
/// local x along the row from its left end, local z from the front of the houses back, the back
/// wall at `D` and the gardens on to `D + back`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Block {
    o: (f32, f32),
    ex: (f32, f32),
    ez: (f32, f32),
    pub(super) n: usize,
    pub(super) back: f32,
}

pub(super) const D: f32 = 7.5;

impl Block {
    pub(super) fn p(&self, x: f32, z: f32) -> (f32, f32) {
        (self.o.0 + self.ex.0 * x + self.ez.0 * z, self.o.1 + self.ex.1 * x + self.ez.1 * z)
    }
    /// A world heading along local `(x, z)`.
    pub(super) fn heading(&self, x: f32, z: f32) -> f32 {
        let (dx, dz) = (self.ex.0 * x + self.ez.0 * z, self.ex.1 * x + self.ez.1 * z);
        dx.atan2(dz)
    }
    pub(super) fn local(&self, x: f32, z: f32) -> (f32, f32) {
        let (dx, dz) = (x - self.o.0, z - self.o.1);
        (dx * self.ex.0 + dz * self.ex.1, dx * self.ez.0 + dz * self.ez.1)
    }
}

/// The council blocks of Whinney Garth Estate within `r` of a point.
pub(super) fn blocks(x: f32, z: f32, r: f32) -> Vec<Block> {
    let n = roads::net();
    let mut v = vec![];
    for i in n.plots_in(x - r, z - r, x + r, z + r) {
        let p = &n.plots[i as usize];
        if !matches!(p.kind, PlotKind::Semi | PlotKind::Detached | PlotKind::Row) || (p.x - x).hypot(p.z - z) > r {
            continue;
        }
        if n.layout.districts.get(p.district as usize).is_none_or(|d| d.name != "Whinney Garth Estate") {
            continue;
        }
        let (ez, ex) = ((p.nx, p.nz), (p.nz, -p.nx));
        let houses = if p.kind == PlotKind::Row { (p.w / 6.0).round() as usize } else { 2 };
        let o = (p.x - ex.0 * p.w * 0.5 + ez.0 * 5.3, p.z - ex.1 * p.w * 0.5 + ez.1 * 5.3);
        v.push(Block { o, ex, ez, n: houses, back: p.d - 5.3 - 7.5 - 0.6 });
    }
    v
}

/// How deep two rectangles on the ground overlap (the least push that parts them, 0 if they do
/// not): each a middle, a unit axis for its length and half its length and width.
pub(super) fn overlap(a: ((f32, f32), (f32, f32), f32, f32), b: ((f32, f32), (f32, f32), f32, f32)) -> f32 {
    let axes = |r: &((f32, f32), (f32, f32), f32, f32)| [r.1, (-r.1 .1, r.1 .0)];
    let half = |r: &((f32, f32), (f32, f32), f32, f32), n: (f32, f32)| {
        let (u, w) = (r.1, (-r.1 .1, r.1 .0));
        r.2 * (u.0 * n.0 + u.1 * n.1).abs() + r.3 * (w.0 * n.0 + w.1 * n.1).abs()
    };
    let mut depth = f32::MAX;
    for n in axes(&a).into_iter().chain(axes(&b)) {
        let d = ((a.0 .0 - b.0 .0) * n.0 + (a.0 .1 - b.0 .1) * n.1).abs();
        depth = depth.min(half(&a, n) + half(&b, n) - d);
    }
    depth.max(0.0)
}

/// A car's footprint as `overlap` takes it.
pub(super) fn footprint(c: &Car) -> ((f32, f32), (f32, f32), f32, f32) {
    let sp = c.kind.spec();
    ((c.x, c.z), (c.h.sin(), c.h.cos()), sp.len * 0.5, sp.w * 0.5)
}

/// A sim with the town loaded round a point and nobody in it but him, in a panda car at
/// `(x, z)` heading `h` at `speed`.
pub(super) fn panda_at(s: &mut Sim, x: f32, z: f32, h: f32, speed: f32) -> u32 {
    s.cars.clear();
    s.humans.clear();
    s.props.clear();
    (s.player.x, s.player.z) = (x, z);
    s.world.ensure(x, z, 10_000);
    s.absorb_fresh_cells();
    s.cars.clear();
    s.humans.clear();
    s.props.clear();
    let id = s.spawn_car(CarKind::Police, x, z, h, 0xffffff);
    let c = s.cars.iter_mut().find(|c| c.id == id).unwrap();
    c.driver = Driver::Player;
    c.hb = false;
    (c.vx, c.vz) = (h.sin() * speed, h.cos() * speed);
    s.player.car = Some(id);
    id
}

/// Drives him flat out for `secs`, the heading held, and says the deepest the car's footprint
/// went into the rectangle `r` at any step, and where it ended.
pub(super) fn drive_into(s: &mut Sim, id: u32, r: ((f32, f32), (f32, f32), f32, f32), secs: f32) -> (f32, f32, f32) {
    let mut worst = 0.0f32;
    let h = s.cars.iter().find(|c| c.id == id).unwrap().h;
    for _ in 0..(secs * 120.0) as usize {
        s.humans.clear();
        s.step(&Input { fwd: 1.0, ..Default::default() }, 1.0 / 120.0);
        let Some(c) = s.cars.iter_mut().find(|c| c.id == id) else { break };
        c.h = h;
        worst = worst.max(overlap(footprint(c), r));
    }
    let c = s.cars.iter().find(|c| c.id == id).unwrap();
    (worst, c.x, c.z)
}

/// Where the chase came off The Green into the back gardens.
pub(super) const CHASE: (f32, f32) = (-80.0, -40.0);

/// Every fence between two back gardens of the blocks round the chase, driven at from the
/// middle of the garden beside it in a panda car at 12 m/s, flat out: the car stops at the fence
/// (it went through it and on across the gardens of the row). The car's footprint is kept out
/// of the fence's panel but for what its rounded corners give (it is three circles to the
/// world, `cars::hit_world`).
#[test]
fn a_car_driven_across_the_back_gardens_is_stopped_by_the_fences() {
    let bl = blocks(CHASE.0, CHASE.1, 160.0);
    let mut s = Sim::new(7);
    let (mut runs, mut through, mut worst) = (0, 0, (0.0f32, (0.0f32, 0.0f32)));
    for b in bl.iter().filter(|b| b.n >= 2 && b.back > 8.0) {
        let z = D + b.back * 0.5;
        let (x, zw) = b.p(3.0, z);
        let id = panda_at(&mut s, x, zw, b.heading(1.0, 0.0), 12.0);
        // the fence between the first two gardens, at local x = 6
        let (fx, fz) = b.p(6.0, D + 2.4 + (b.back - 2.4) * 0.5);
        let fence = ((fx, fz), (b.ez.0, b.ez.1), (b.back - 2.4) * 0.5, 0.04);
        let (pen, ex, ez) = drive_into(&mut s, id, fence, 2.0);
        let (lx, _) = b.local(ex, ez);
        runs += 1;
        if lx > 6.0 {
            through += 1;
        }
        if pen > worst.0 {
            worst = (pen, (fx, fz));
        }
    }
    println!("{runs} runs at a garden fence: {through} went through it, the deepest into a panel {:.2} m at {:?}", worst.0, worst.1);
    assert!(runs >= 20, "{runs} runs");
    assert_eq!(through, 0, "{through} of {runs} cars drove through the fence between two back gardens");
    assert!(worst.0 < 0.15, "a car went {:.2} m into a garden fence at {:?}", worst.0, worst.1);
}

/// The sheds at the bottom of the gardens round the chase: driven at from the house in a panda
/// car, flat out, the car stops at the shed's front (it drove into it and stood with its bonnet
/// under the roof). The sheds are found where `council_block` puts one, a solid box 2 by 1.8 m.
#[test]
fn a_car_driven_down_a_back_garden_is_stopped_by_the_shed() {
    let bl = blocks(CHASE.0, CHASE.1, 160.0);
    let mut s = Sim::new(7);
    let (mut sheds, mut worst) = (0, (0.0f32, (0.0f32, 0.0f32)));
    // (a garden with room for the car between the house and the shed)
    for b in bl.iter().filter(|b| b.back > 8.0) {
        for k in 0..b.n {
            let (x0, x1) = (k as f32 * 6.0, (k + 1) as f32 * 6.0);
            let sx = if k % 2 == 0 { x1 - 2.4 } else { x0 + 0.4 };
            let sz = D + b.back - 2.4;
            let (cx, cz) = b.p(sx + 1.0, sz + 0.9);
            let shed = ((cx, cz), (b.ez.0, b.ez.1), 0.9, 1.0);
            if !shed_at(&s, cx, cz) {
                continue;
            }
            sheds += 1;
            let (x, z) = b.p(sx + 1.0, sz - 3.0);
            let id = panda_at(&mut s, x, z, b.heading(0.0, 1.0), 8.0);
            let (pen, _, _) = drive_into(&mut s, id, shed, 2.0);
            if pen > worst.0 {
                worst = (pen, (cx, cz));
            }
        }
    }
    println!("{sheds} sheds driven at: the deepest a car went into one {:.2} m at {:?}", worst.0, worst.1);
    assert!(sheds >= 20, "{sheds} sheds");
    assert!(worst.0 < 0.15, "a car went {:.2} m into a garden shed at {:?}", worst.0, worst.1);
}

/// Whether there is a shed in the world at a shed's place: a solid box of its size there.
fn shed_at(s: &Sim, cx: f32, cz: f32) -> bool {
    s.world.cells.values().flat_map(|c| c.obbs.iter()).any(|o| (o.cx - cx).hypot(o.cz - cz) < 0.2 && (o.hx - 1.0).abs() < 0.05 && (o.hz - 0.9).abs() < 0.05)
}

/// A car blown up on the lawn of a back garden: its wreck stands with its wheels on the grass,
/// each within a few centimetres of the ground under it (a burnt-out wreck was seen standing
/// off the grass after the chase).
#[test]
fn a_wreck_in_a_garden_stands_on_the_grass() {
    let bl = blocks(CHASE.0, CHASE.1, 160.0);
    let mut s = Sim::new(7);
    let (mut runs, mut seen, mut worst) = (0, 0, (0.0f32, (0.0f32, 0.0f32)));
    for b in bl.iter().filter(|b| b.back > 10.0).take(8) {
        let (x, z) = b.p(3.0, D + 5.0);
        let id = panda_at(&mut s, x, z, b.heading(1.0, 0.0), 0.0);
        s.player.car = None;
        let i = s.cars.iter().position(|c| c.id == id).unwrap();
        s.cars[i].driver = Driver::None;
        s.explode_car(i);
        // (measured each step it stands there, from when it has come to rest)
        for k in 0..600 {
            s.humans.clear();
            s.cars.retain(|c| c.id == id);
            s.step(&Input::default(), 1.0 / 120.0);
            let Some(c) = s.cars.iter().find(|c| c.id == id) else { break };
            if k < 240 || c.speed() > 0.05 {
                continue;
            }
            let sp = c.kind.spec();
            let (sh, ch) = (c.h.sin(), c.h.cos());
            for (f, l) in [(1.0f32, 1.0f32), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                let (wx, wz) = (c.x + sh * f * sp.len * 0.32 + ch * l * sp.w * 0.42, c.z + ch * f * sp.len * 0.32 - sh * l * sp.w * 0.42);
                let off = (c.y() - footing::at(wx, wz, Asker::Feet, Hint::NONE).y).abs();
                if off > worst.0 {
                    worst = (off, (c.x, c.z));
                }
            }
            seen += 1;
        }
        runs += 1;
    }
    println!("{runs} wrecks in gardens, {seen} steps at rest: the furthest a wheel stood off the ground {:.2} m at {:?}", worst.0, worst.1);
    assert!(runs >= 5 && seen > 600, "{runs} runs, {seen} steps");
    assert!(worst.0 < 0.05, "a wreck stood {:.2} m off the grass at {:?}", worst.0, worst.1);
}

/// The points a body lying there is drawn round: its eight and its head (`render::pose_ragdoll`
/// puts the head along the trunk from the hips, its crown about 0.9 m out).
pub(super) fn body_points(rd: &crate::ragdoll::Ragdoll) -> Vec<V3> {
    let hips = rd.hips();
    let up = (rd.chest() - hips).try_normalize(1e-5).unwrap_or_else(V3::y);
    let mut v = rd.p.to_vec();
    v.push(hips + up * 0.8);
    v
}

/// How deep a point is in a solid box standing higher than it.
pub(super) fn in_world(s: &Sim, p: V3) -> f32 {
    let (mut x, mut z) = (p.x, p.z);
    s.world.collide_circle_at(&mut x, &mut z, 0.001, p.y - 0.05);
    (x - p.x).hypot(z - p.z)
}

/// How deep a point is in a vehicle's footprint, under its roof.
pub(super) fn in_car(c: &Car, p: V3) -> f32 {
    let sp = c.kind.spec();
    if p.y > c.y() + 0.34 + sp.h {
        return 0.0;
    }
    let (dx, dz) = (p.x - c.x, p.z - c.z);
    let (sh, ch) = (c.h.sin(), c.h.cos());
    let (f, l) = (dx * sh + dz * ch, dx * ch - dz * sh);
    (sp.len * 0.5 - f.abs()).min(sp.w * 0.5 - l.abs()).max(0.0)
}

/// Officers stood by the bonnet of a panda car parked in a back garden, a car blown up behind
/// them: wherever the blast throws them, and whatever it does to the panda, they come to lie on
/// the grass, not inside the car (one lay with half his body in the bonnet), nor in a wall or a
/// fence.
#[test]
fn officers_thrown_by_a_blast_in_a_garden_lie_clear_of_the_cars_and_walls() {
    let bl = blocks(CHASE.0, CHASE.1, 160.0);
    let mut s = Sim::new(7);
    let (mut runs, mut car_worst, mut wall_worst) = (0, (0.0f32, (0.0f32, 0.0f32)), (0.0f32, (0.0f32, 0.0f32)));
    for b in bl.iter().filter(|b| b.back > 15.0).take(10) {
        let (px, pz) = b.p(3.0, D + 5.0);
        let panda = panda_at(&mut s, px, pz, b.heading(0.0, 1.0), 0.0);
        s.player.car = None;
        (s.player.x, s.player.z) = b.p(3.0, D - 30.0);
        if let Some(c) = s.cars.iter_mut().find(|c| c.id == panda) {
            c.driver = Driver::None;
            c.hb = true;
        }
        let (bx, bz) = b.p(3.0, D + 12.5);
        let boom = s.spawn_car(CarKind::Sedan, bx, bz, b.heading(1.0, 0.0), 0x2050a0);
        for x in [1.6f32, 3.0, 4.4] {
            let (hx, hz) = b.p(x, D + 7.9);
            let i = s.spawn_human(HKind::Cop, hx, hz);
            s.humans[i].heading = b.heading(0.0, 1.0);
            // (killed by it: a body left lying)
            s.humans[i].hp = 1.0;
        }
        // (the panda takes the blast without catching: it is driven on afterwards)
        if let Some(c) = s.cars.iter_mut().find(|c| c.id == panda) {
            c.hp = 1e5;
        }
        let i = s.cars.iter().position(|c| c.id == boom).unwrap();
        s.explode_car(i);
        let ph = b.heading(0.0, 1.0);
        let mut t = 0.0f32;
        while t < 14.0 {
            // (nobody else's traffic comes in)
            s.cars.retain(|c| c.id == panda || c.id == boom);
            // the bodies lying still by now, the panda is driven on a couple of metres over
            // where they lie, and pulls up (a car come onto a body: it lay in its bonnet)
            let drive = (6.0..7.2).contains(&t);
            if drive && s.player.car.is_none() {
                s.player.car = Some(panda);
                if let Some(c) = s.cars.iter_mut().find(|c| c.id == panda) {
                    c.driver = Driver::Player;
                    c.hb = false;
                }
            }
            if let Some(c) = s.cars.iter_mut().find(|c| c.id == panda) {
                c.h = ph;
                c.hb = !drive;
            }
            s.step(&Input { fwd: if drive { 0.6 } else { 0.0 }, ..Default::default() }, 1.0 / 120.0);
            t += 1.0 / 120.0;
            if t < 0.5 {
                continue;
            }
            for h in s.humans.iter().filter(|h| h.kind == HKind::Cop) {
                // (a body lying there, not one going over a roof in the air)
                let Some(rd) = h.rag.as_ref().filter(|rd| rd.frozen || rd.rest > 0.3) else { continue };
                for p in body_points(rd) {
                    for c in &s.cars {
                        let d = in_car(c, p);
                        if d > car_worst.0 {
                            car_worst = (d, (p.x, p.z));
                        }
                    }
                    let d = in_world(&s, p);
                    if d > wall_worst.0 {
                        wall_worst = (d, (p.x, p.z));
                    }
                }
            }
        }
        runs += 1;
    }
    println!("{runs} blasts in gardens: the deepest a body lay in a car {:.2} m at {:?}, in a wall or fence {:.2} m at {:?}", car_worst.0, car_worst.1, wall_worst.0, wall_worst.1);
    assert!(runs >= 5, "{runs} runs");
    assert!(car_worst.0 < 0.15, "a body lay {:.2} m inside a car at {:?}", car_worst.0, car_worst.1);
    assert!(wall_worst.0 < 0.15, "a body lay {:.2} m inside a wall at {:?}", wall_worst.0, wall_worst.1);
}

/// He is knocked down on his back against the back of a council house, by a blow and by a
/// blast: no part of him, head and shoulders included, lies in its wall (his hips were kept out
/// of walls, the rest of him was not: his head and shoulders lay in the house).
#[test]
fn knocked_down_against_a_house_he_lies_clear_of_its_wall() {
    use crate::ragdoll::fall::FallKind;
    let bl = blocks(CHASE.0, CHASE.1, 160.0);
    let mut s = Sim::new(7);
    let (mut runs, mut worst) = (0, (0.0f32, (0.0f32, 0.0f32), ""));
    for b in bl.iter().filter(|b| b.back > 10.0).take(10) {
        for (how, blast) in [("blow", false), ("blast", true)] {
            s.cars.clear();
            s.humans.clear();
            s.props.clear();
            s.player.car = None;
            s.player.rag = None;
            s.player.dead = false;
            s.player.hp = 100.0;
            let (x, z) = b.p(3.0, D + 0.7);
            (s.player.x, s.player.z) = (x, z);
            s.world.ensure(x, z, 10_000);
            s.absorb_fresh_cells();
            s.cars.clear();
            s.humans.clear();
            s.player.y = footing::at(x, z, Asker::Walker, Hint::NONE).y;
            s.player.heading = b.heading(0.0, 1.0);
            if blast {
                let (bx, bz) = b.p(3.0, D + 5.0);
                s.explode(v3(bx, ground_y(bx, bz) + 1.0, bz), 9.0, 1.0, false);
            } else {
                s.floor(Whom::Him, Floored { way: (-b.ez.0, -b.ez.1), secs: 3.0, fell: FallKind::Back, clear: 0.0 });
            }
            for _ in 0..(2.5 * 120.0) as usize {
                s.humans.clear();
                s.step(&Input::default(), 1.0 / 120.0);
                let Some(rd) = s.player.rag.as_ref() else { continue };
                for p in body_points(rd) {
                    let d = in_world(&s, p);
                    if d > worst.0 {
                        worst = (d, (p.x, p.z), how);
                    }
                }
            }
            runs += 1;
        }
    }
    println!("{runs} knockdowns against a house: the deepest he lay in its wall {:.2} m at {:?} ({})", worst.0, worst.1, worst.2);
    assert!(runs >= 10, "{runs} runs");
    assert!(worst.0 < 0.15, "he lay {:.2} m inside a wall at {:?} ({})", worst.0, worst.1, worst.2);
}
