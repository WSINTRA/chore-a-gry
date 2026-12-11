//! The derby's things (`derby.rs`; what to draw is `Render::derby_show`, handed over by the
//! feature each frame):
//!
//! - the arena on The Green (`derby/arena.rs`): an oval of old tyres stacked three high, black
//!   and worn, hay bales at the four bends, a white rope on posts behind them hung with
//!   pennants, the PA's two horns on a pole by the marshal;
//! - the marshal's flag, on a stick held up over his head: red held still for the line-up and
//!   the count, green waved for the start, black waved at a van that is out, the chequered at
//!   the end;
//! - each banger's marks, over its figure (`render/cars.rs` builds it with its glass out and its
//!   doors in their own colour: `Car::stripped`, `Car::panel`): its race number hand-sprayed in
//!   black on a white roundel on each side and in white on the black board stood up on its roof
//!   (the number plate of a banger's rules, read from either side), its roof painted all over in
//!   its grade's colour, a few rust patches;
//! - its dents: the figure shortened and dropped at whichever end has been hit (the nose more
//!   than the tail), leaning over for its sides, and a front wheel knocked out of true and then
//!   a back one; the steam and the smoke of a van knocked about are the effects' (`fx.rs`, by
//!   its health);
//! - the bits knocked off: a bumper, a panel, a hubcap, falling to the ground and lying there.
use super::*;
use crate::derby::{BitKind, Flag, Show};
use crate::sim::CarKind;
use std::f32::consts::{PI, TAU};

/// The tyres: their colour, how big, how far apart along the oval.
const TYRE: u32 = 0x1c1c1e;
const TYRE_HOLE: u32 = 0x0b0b0c;
const TYRE_R: f32 = 0.36;
const TYRE_H: f32 = 0.22;
const TYRE_GAP: f32 = 0.74;
/// Straw, twine, the rope and its posts.
const STRAW: u32 = 0xcfae5a;
const TWINE: u32 = 0x6b5a2a;
const ROPE: u32 = 0xe8e2cc;
const POST: u32 = 0x5e4e3c;
const PENNANTS: [u32; 5] = [0xc81e1e, 0xf2d21a, 0x1f4fbf, 0xf4f4f0, 0x2f8a3a];
/// The numbers: the roundel, the paint, the roof board.
const ROUNDEL: u32 = 0xf2f0e8;
const NUMBER: u32 = 0x141414;
const BOARD: u32 = 0x161616;
const RUST: u32 = 0x6e3a1c;
/// What a burnt-out shell's marks are charred towards.
const SOOT: u32 = 0x1c1916;

#[derive(Default)]
pub(crate) struct DerbyGfx {
    arena: Option<H>,
    /// Each banger's marks: the car's frame they hang on (made again with the figure, as it is
    /// when it is burnt out), the node, and whether they are charred.
    marks: HashMap<u32, (H, H, bool)>,
    bits: Vec<H>,
    /// The flag's stick and cloth, and which flag the cloth is.
    flag: Option<(H, H, Flag)>,
    /// The van's measure (`Dims`), once.
    dims: Option<Dims>,
}

/// The derby's posing (`render::POSING`): after the cars, whose figures it marks and bends.
pub(crate) const POSES: &[(Pass, Pose)] = &[(Pass::Street, |r, cx| {
    if let Some(show) = r.handed.take::<Show>() {
        r.derby_show = show;
    }
    let show = std::mem::take(&mut r.derby_show);
    let Render { derby, cars, mats, time, .. } = r;
    derby.pose(cx.scene, mats, cars, cx.sim, &show, *time);
    r.derby_show = show;
})];

/// The panel van's figure measured (its model's frame: +x ahead, +z the driver's side, y up from
/// the road): its body from back to front, its half-width, its roof's height, the middle of its
/// load bay's sides.
#[derive(Clone, Copy, Debug)]
struct Dims {
    back: f32,
    front: f32,
    half: f32,
    roof: f32,
}

fn van_dims() -> Dims {
    let models = meshgen::car_models(CarKind::Van as usize);
    let (mut lo, mut hi) = (v3(f32::MAX, f32::MAX, f32::MAX), v3(f32::MIN, f32::MIN, f32::MIN));
    for m in models.iter().filter(|m| m.name == "body" || m.name == "body_paint") {
        for v in &m.geo.v {
            let p = v.position + m.pivot;
            lo = lo.inf(&p);
            hi = hi.sup(&p);
        }
    }
    if lo.x > hi.x {
        return Dims { back: -2.4, front: 2.4, half: 0.98, roof: 2.0 };
    }
    Dims { back: lo.x, front: hi.x, half: hi.z.max(-lo.z), roof: hi.y }
}

/// A box in the frame (`right`, `up`, `out`) at `c`, sized along them.
fn slab(g: &mut Geo, c: V3, right: V3, up: V3, out: V3, size: V3) {
    let m = Matrix4::new(right.x, up.x, out.x, c.x, right.y, up.y, out.y, c.y, right.z, up.z, out.z, c.z, 0.0, 0.0, 0.0, 1.0);
    g.cuboid_m(&m, size, (1.0, 1.0, 1.0));
}

/// Which strokes each figure has, as a seven-stroke figure: top, top right, bottom right,
/// bottom, bottom left, top left, middle.
const STROKES: [u8; 10] = [0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101, 0b1111101, 0b0000111, 0b1111111, 0b1101111];

/// A number sprayed on: its figures `h` high, centred on `c`, reading along `right` with `up`
/// up, standing `out` of the surface; each stroke a little off true and of its own thickness, by
/// the seed (a hand with a can, not a stencil).
fn number(g: &mut Geo, n: u8, c: V3, right: V3, up: V3, out: V3, h: f32, seed: u32) {
    let s = n.to_string();
    let w = h * 0.52;
    let gap = h * 0.16;
    let t = h * 0.17;
    let total = s.len() as f32 * w + (s.len() as f32 - 1.0) * gap;
    for (i, ch) in s.chars().enumerate() {
        let d = ch.to_digit(10).unwrap_or(0) as usize;
        let cx = -total * 0.5 + w * 0.5 + i as f32 * (w + gap);
        // (stroke: its middle across and up, and whether it lies along or up)
        let strokes: [(f32, f32, bool); 7] = [(0.0, 0.5, true), (0.5, 0.25, false), (0.5, -0.25, false), (0.0, -0.5, true), (-0.5, -0.25, false), (-0.5, 0.25, false), (0.0, 0.0, true)];
        for (k, (sx, sy, along)) in strokes.iter().enumerate() {
            if STROKES[d] & (1 << k) == 0 {
                continue;
            }
            let j = |salt: u32| (crate::math::hash((seed + i as u32) as i32, k as i32, salt) % 1000) as f32 / 1000.0 - 0.5;
            let (px, py) = (cx + sx * (w - t) + j(1) * t * 0.35, sy * (h - t) + j(2) * t * 0.35);
            let tt = t * (0.85 + j(3).abs() * 0.4);
            let size = if *along { v3(w + tt * 0.2, tt, 0.006) } else { v3(tt, h * 0.5 + tt * 0.3, 0.006) };
            // (a little off square)
            let a = j(4) * 0.12;
            let (r2, u2) = (right * a.cos() + up * a.sin(), up * a.cos() - right * a.sin());
            slab(g, c + right * px + up * py, r2, u2, out, size);
        }
    }
}

/// A banger's marks, in its model's frame.
fn marks(d: Dims, num: u8, roof: u32, seed: u32, burnt: bool) -> Parts {
    let mut p = Parts::default();
    // (on a burnt-out shell the paint is charred nearly to the soot, the numbers just made out)
    let ch = |c: u32| if burnt { charred(c) } else { c };
    let (x, y, z) = (V3::x(), V3::y(), V3::z());
    let len = d.front - d.back;
    // the roof painted in its grade's colour, all over (a skin just proud of it)
    slab(p.col(ch(roof)), v3(d.back + len * 0.47, d.roof + 0.006, 0.0), x, y, z, v3(len * 0.78, 0.012, d.half * 1.78));
    // the number board on the roof, stood up along the van, read from either side
    let bx = d.back + len * 0.55;
    let by = d.roof + 0.32;
    slab(p.col(ch(BOARD)), v3(bx, by, 0.0), x, y, z, v3(0.7, 0.46, 0.03));
    for s in [-0.4f32, 0.4] {
        slab(p.col(ch(POST)), v3(bx + s * 0.6, d.roof + 0.05, 0.0), x, y, z, v3(0.04, 0.14, 0.04));
    }
    for side in [1.0f32, -1.0] {
        number(p.col(ch(ROUNDEL)), num, v3(bx, by, side * 0.017), x * side, y, z * side, 0.34, seed);
    }
    // a roundel on each side of the load bay, with the number on it in black
    let (rx, ry) = (d.back + len * 0.36, d.roof * 0.55);
    for side in [1.0f32, -1.0] {
        let at = v3(rx, ry, side * (d.half + 0.004));
        let face = Matrix4::new_translation(&at) * rot_x(side * PI * 0.5).to_homogeneous();
        p.col(ch(ROUNDEL)).prism(&face, 0.42, 0.42, 0.006, 16, true);
        // (read from outside: along +x on the driver's side, along -x on the other)
        number(p.col(ch(NUMBER)), num, at + z * side * 0.006, x * side, y, z * side, 0.5, seed + 7);
        // rust about the arches and the sills
        for k in 0..3 {
            let h = crate::math::hash(seed as i32, k + if side > 0.0 { 0 } else { 10 }, 991);
            let u = (h % 1000) as f32 / 1000.0;
            let w = 0.2 + (h >> 10) as f32 % 100.0 / 300.0;
            let (ux, uy) = (d.back + 0.4 + u * (len - 0.8), 0.32 + ((h >> 4) % 100) as f32 / 500.0);
            slab(p.col(ch(RUST)), v3(ux, uy, side * (d.half + 0.003)), x, y, z * side, v3(w, w * 0.55, 0.004));
        }
    }
    p
}

/// A colour charred: most of the way to soot.
fn charred(c: u32) -> u32 {
    let mix = |sh: u32| {
        let (a, b) = (((c >> sh) & 0xff) as f32, ((SOOT >> sh) & 0xff) as f32);
        ((a + (b - a) * 0.72).round() as u32) << sh
    };
    mix(16) | mix(8) | mix(0)
}

/// The arena, in the world.
fn arena() -> Parts {
    use crate::derby::arena::{at, HALF, ROPE as ROPE_OUT};
    let mut p = Parts::default();
    // the tyres, three high, round the oval at TYRE_GAP apart (by the arc's own length)
    let mut a = 0.0f32;
    let mut k = 0;
    while a < TAU {
        let q = at(a, 0.0);
        let j = |salt: u32| (crate::math::hash(k, salt as i32, 3301) % 1000) as f32 / 1000.0 - 0.5;
        for lvl in 0..3 {
            let base = v3(q[0] + j(1) * 0.08, q[1] + lvl as f32 * TYRE_H, q[2] + j(2) * 0.08);
            p.col(TYRE).prism(&Matrix4::new_translation(&base), TYRE_R, TYRE_R * 0.97, TYRE_H, 12, lvl == 2);
        }
        let top = v3(q[0], q[1] + 3.0 * TYRE_H + 0.002, q[2]);
        p.col(TYRE_HOLE).prism(&Matrix4::new_translation(&top), TYRE_R * 0.55, TYRE_R * 0.55, 0.004, 12, true);
        // (the arc's length for this step)
        let ds = ((HALF.0 * a.sin()).powi(2) + (HALF.1 * a.cos()).powi(2)).sqrt().max(1.0);
        a += TYRE_GAP / ds;
        k += 1;
    }
    // the bales at the bends, two down and one up, end on to the tyres
    for b in [0.25f32, 0.75, 1.25, 1.75] {
        let a = b * PI;
        let q = at(a, -1.0);
        let along = v3(-(HALF.0 * a.sin()), 0.0, HALF.1 * a.cos()).normalize();
        let (right, up, out) = (along, V3::y(), along.cross(&V3::y()));
        for (dx, dy) in [(-0.55f32, 0.0f32), (0.55, 0.0), (0.0, 1.0)] {
            let c = v3(q[0], q[1] + 0.25 + dy * 0.48, q[2]) + right * dx;
            slab(p.col(STRAW), c, right, up, out, v3(1.05, 0.48, 0.52));
            for t in [-0.2f32, 0.2] {
                slab(p.col(TWINE), c + right * t, right, up, out, v3(0.02, 0.49, 0.53));
            }
        }
    }
    // the rope on its posts, with pennants hung off it
    let posts = 44;
    let pts: Vec<[f32; 3]> = (0..posts).map(|i| at(i as f32 / posts as f32 * TAU, ROPE_OUT)).collect();
    for i in 0..posts {
        let (a, b) = (pts[i], pts[(i + 1) % posts]);
        slab(p.col(POST), v3(a[0], a[1] + 0.5, a[2]), V3::x(), V3::y(), V3::z(), v3(0.07, 1.0, 0.07));
        let (pa, pb) = (v3(a[0], a[1] + 0.92, a[2]), v3(b[0], b[1] + 0.92, b[2]));
        let d = pb - pa;
        let l = d.norm().max(0.01);
        let r = d / l;
        let out = r.cross(&V3::y()).normalize();
        let up = out.cross(&r);
        slab(p.col(ROPE), (pa + pb) * 0.5, r, up, out, v3(l, 0.025, 0.025));
        let n = (l / 0.55) as usize;
        for f in 0..n {
            let c = pa + r * ((f as f32 + 0.5) * l / n as f32);
            let col = PENNANTS[(i * 3 + f) % PENNANTS.len()];
            let uv = meshgen::pal_uv(col);
            p.col(col).quad2([c - r * 0.12, c + r * 0.12, c - up * 0.22, c - up * 0.22], [uv; 4]);
        }
    }
    // the PA: two horns on a pole by the marshal
    let m = crate::derby::arena::at(0.0, 2.6);
    let base = v3(m[0], m[1], m[2] + 1.2);
    p.col(POST).prism(&Matrix4::new_translation(&base), 0.05, 0.04, 3.4, 6, true);
    for s in [-1.0f32, 1.0] {
        let dir = v3(-1.0, -0.2, s * 0.6).normalize();
        let rot = UnitQuaternion::rotation_between(&V3::y(), &dir).unwrap_or_else(UnitQuaternion::identity);
        let at = base + v3(0.0, 3.2, s * 0.12);
        p.col(0x8a8f86).prism(&(Matrix4::new_translation(&at) * rot.to_homogeneous()), 0.06, 0.24, 0.42, 10, false);
    }
    p
}

/// The flag's cloth: a plain colour, or chequered.
fn cloth(flag: Flag) -> Parts {
    let mut p = Parts::default();
    let (w, h) = (0.72, 0.5);
    let col = match flag {
        Flag::Red => 0xc81e1e,
        Flag::Green => 0x2f9a3a,
        Flag::Black => 0x121212,
        _ => 0xf4f4f0,
    };
    let (n, m) = if flag == Flag::Chequered { (6, 4) } else { (1, 1) };
    for i in 0..n {
        for j in 0..m {
            let c = if flag == Flag::Chequered && (i + j) % 2 == 1 { 0x121212 } else { col };
            let (x0, x1) = (w * i as f32 / n as f32, w * (i + 1) as f32 / n as f32);
            let (y0, y1) = (-h * j as f32 / m as f32, -h * (j + 1) as f32 / m as f32);
            let uv = meshgen::pal_uv(c);
            p.col(c).quad2([v3(x0, y0, 0.0), v3(x1, y0, 0.0), v3(x1, y1, 0.0), v3(x0, y1, 0.0)], [uv; 4]);
        }
    }
    p
}

impl DerbyGfx {
    fn pose(&mut self, scene: &mut Scene, mats: &Mats, cars: &mut HashMap<u32, CarGfx>, sim: &Sim, show: &Show, t: f32) {
        // the arena
        match (show.arena, self.arena) {
            (true, None) => self.arena = Some(parts_node(scene, mats, arena(), true)),
            (false, Some(h)) => {
                scene.remove(h);
                self.arena = None;
            }
            _ => {}
        }
        self.flag(scene, mats, show, t);
        self.bits(scene, mats, show);
        // the bangers' marks and dents
        let d = *self.dims.get_or_insert_with(van_dims);
        let want: HashSet<u32> = show.vans.iter().map(|v| v.id).collect();
        self.marks.retain(|id, (_, h, _)| {
            let keep = want.contains(id);
            if !keep {
                scene.remove(*h);
            }
            keep
        });
        for v in &show.vans {
            let (Some(g), Some(c)) = (cars.get(&v.id), sim.car(v.id)) else { continue };
            if c.kind != CarKind::Van {
                continue;
            }
            let fresh = self.marks.get(&v.id).is_none_or(|(frame, _, burnt)| *frame != g.frame || *burnt != v.burnt);
            if fresh {
                if let Some((_, old, _)) = self.marks.remove(&v.id) {
                    scene.remove(old);
                }
                let h = parts_node(scene, mats, marks(d, v.num, v.roof, v.id, v.burnt), true);
                scene.link(h, g.frame);
                self.marks.insert(v.id, (g.frame, h, v.burnt));
            }
            let [front, rear, side] = v.dents;
            if front + rear + side < 0.02 {
                continue;
            }
            // shortened and dropped at the end that took it, leaning over for its sides
            let len = d.front - d.back;
            let (at, turn) = model_set(c, g.wheel_r);
            let scale = v3(1.0 - 0.1 * front - 0.06 * rear, 1.0 - 0.05 * side.max(front * 0.6), 1.0 - 0.04 * side);
            let shift = v3(len * 0.5 * (-0.1 * front + 0.06 * rear), -0.04 * front.max(rear), 0.0);
            let bend = rot_z(-0.045 * front + 0.03 * rear) * rot_x(0.035 * side);
            scene.node(g.frame).set_position(at + turn * shift).set_rotation(turn * bend).set_scale(scale);
            // a wheel knocked out of true: the front one first, then a back one
            for (k, (dent, camber)) in [(front, 0.3f32), (0.0, 0.0), (rear, -0.24)].into_iter().enumerate() {
                if dent < 0.55 || k == 1 {
                    continue;
                }
                let Some((h, steers)) = g.wheels.get(k).copied() else { continue };
                let roll = rot_z(-(c.odo / g.wheel_r).rem_euclid(TAU));
                let base = if steers { rot_y(g.steer) * roll } else { roll };
                scene.node(h).set_rotation(rot_x(camber) * base);
            }
        }
    }

    /// The marshal's flag on its stick, over his head.
    fn flag(&mut self, scene: &mut Scene, mats: &Mats, show: &Show, t: f32) {
        let (flag, age) = show.flag;
        if !show.arena || flag == Flag::None {
            if let Some((stick, cl, _)) = self.flag.take() {
                scene.remove(stick);
                scene.remove(cl);
            }
            return;
        }
        if self.flag.is_some_and(|f| f.2 != flag) {
            if let Some((stick, cl, _)) = self.flag.take() {
                scene.remove(stick);
                scene.remove(cl);
            }
        }
        let (stick, cl, _) = *self.flag.get_or_insert_with(|| {
            let mut p = Parts::default();
            p.col(POST).prism(&Matrix4::identity(), 0.018, 0.015, 1.3, 6, true);
            let stick = parts_node(scene, mats, p, false);
            let cl = parts_node(scene, mats, cloth(flag), false);
            scene.link(cl, stick);
            scene.node(cl).set_position(v3(0.0, 1.28, 0.0));
            (stick, cl, flag)
        });
        let m = show.marshal;
        let face = (crate::derby::arena::MID.0 - m[0]).atan2(crate::derby::arena::MID.1 - m[2]);
        // (up over his head in his right hand; waved but for the red, which is held still)
        let side = v3(face.cos(), 0.0, -face.sin()) * 0.3;
        let wave = if flag == Flag::Red { 0.0 } else { (t * 9.0).sin() * 0.55 * (1.0 - (age / 30.0).min(0.6)) };
        set(scene, stick, v3(m[0], m[1] + 1.65, m[2]) + side, rot_y(face) * rot_x(wave * 0.4) * rot_z(wave));
        scene.node(cl).set_rotation(rot_y(PI * 0.5 + wave * 0.8));
    }

    /// What came off the vans.
    fn bits(&mut self, scene: &mut Scene, mats: &Mats, show: &Show) {
        while self.bits.len() > show.bits.len() {
            if let Some(h) = self.bits.pop() {
                scene.remove(h);
            }
        }
        for (k, b) in show.bits.iter().enumerate() {
            if k >= self.bits.len() {
                let mut p = Parts::default();
                match b.kind {
                    BitKind::Bumper => p.col(0x2a2a2c).cuboid(V3::zeros(), v3(0.16, 0.14, 1.8)),
                    BitKind::Panel => p.col(b.color).cuboid(V3::zeros(), v3(0.9, 0.025, 0.65)),
                    BitKind::Hubcap => p.col(b.color).prism(&Matrix4::identity(), 0.19, 0.17, 0.03, 12, true),
                }
                self.bits.push(parts_node(scene, mats, p, true));
            }
            let h = self.bits[k];
            let up = (1.0 - b.fall) * 0.7 + 0.05;
            let tip = (1.0 - b.fall) * 0.6 + if b.kind == BitKind::Panel { 0.12 } else { 0.0 };
            set(scene, h, v3(b.at[0], b.at[1] + up, b.at[2]), rot_y(b.yaw) * rot_z(tip));
        }
    }
}

#[cfg(test)]
mod tests;
