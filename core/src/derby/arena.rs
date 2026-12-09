//! The arena marked out on The Green: an oval of old tyres stacked three high, as a small
//! stock-car oval's infield is fenced, with hay bales at its four bends, a rope on posts behind it
//! that the crowd stands at, and the flag marshal at its east end. On the open south half of the
//! green, between the camp's wagon and the houses, where no tree grows (`town/graph/areas.rs`
//! keeps the camp's ground clear of them).
use crate::footing::{self, Asker, Hint};
use crate::sim::{Car, Stripped};
use std::f32::consts::{PI, TAU};

/// The middle of the oval, and its half-lengths along x and z (the tyres' line).
pub(crate) const MID: (f32, f32) = (-29.0, -25.0);
pub(crate) const HALF: (f32, f32) = (20.0, 10.0);
/// How far out of the tyres the crowd's rope is, and the crowd behind it.
pub(crate) const ROPE: f32 = 2.4;
pub(crate) const CROWD: f32 = 3.6;
/// How many of the town stand at the rope.
pub(crate) const PEOPLE: usize = 22;
/// How far in of the tyres the line-up stands, as a part of the way out.
const GRID: f32 = 0.66;
/// How much of a van's speed into the tyres they give back (an old tyre wall soaks a knock up),
/// and from what speed into them a banger is hurt (m/s), and how much for each m/s over.
const TYRES: (f32, f32, f32) = (0.35, 7.0, 0.5);
/// A banger's rules (`Car::stripped`): what a knock on it does by where it lands, of what it
/// would do to any car: on its nose (the radiator and the engine), on its side, on its tail (the
/// boot, which is why the drivers reverse into each other). A derby is short: a banger is knocked
/// out by a couple of dozen good knocks, where a van in the street takes several times as many.
pub(crate) const BANGER: Stripped = Stripped { ends: [3.2, 2.2, 1.0] };

/// A point on the oval `grow` metres out of the tyres' line (in, for a negative one), at the
/// angle `a` round it from the east end (+x), on the ground.
pub(crate) fn at(a: f32, grow: f32) -> [f32; 3] {
    let (x, z) = (MID.0 + (HALF.0 + grow) * a.cos(), MID.1 + (HALF.1 + grow) * a.sin());
    [x, footing::at(x, z, Asker::Walker, Hint::NONE).y, z]
}

/// How far out a point is: 1 on the line `grow` metres out of the tyres', under 1 inside it.
pub(crate) fn out(x: f32, z: f32, grow: f32) -> f32 {
    ((x - MID.0) / (HALF.0 + grow)).hypot((z - MID.1) / (HALF.1 + grow))
}

/// The line-up: the `k`th of `n` places round the inside of the tyres, and the heading a van
/// stands at there: tail to the middle (they back in, as the drivers do), but for the place he
/// is given (`k` 0, on the south side), which faces in.
pub(crate) fn grid(k: usize, n: usize) -> (f32, f32, f32) {
    let a = PI * 0.5 + k as f32 * TAU / n as f32;
    let (x, z) = (MID.0 + HALF.0 * GRID * a.cos(), MID.1 + HALF.1 * GRID * a.sin());
    let outward = (x - MID.0).atan2(z - MID.1);
    (x, z, if k == 0 { outward + PI } else { outward })
}

/// The marshal's place: at the east end, a step out of the tyres.
pub(crate) fn marshal() -> [f32; 3] {
    at(0.0, 1.4)
}

/// Where the `k`th of the crowd stands: round the rope, the bends' ends left clear for the
/// marshal and the way in, two deep in places, by the seed.
pub(crate) fn crowd(k: usize) -> ([f32; 3], f32) {
    let h = crate::math::hash(k as i32, 3, 7717);
    // (round the oval but the east end, where the marshal is)
    let a = 0.45 + (TAU - 0.9) * (k as f32 + 0.5) / PEOPLE as f32 + ((h % 100) as f32 / 100.0 - 0.5) * 0.12;
    let deep = if h % 3 == 0 { 1.1 } else { 0.0 };
    let p = at(a, CROWD + deep);
    let face = (MID.0 - p[0]).atan2(MID.1 - p[2]);
    (p, face)
}

/// Keeps a van inside the tyres: each of its three circles (`Car::rad` about its nose, its middle
/// and its tail) that has gone over the line is put back, and its speed into the tyres mostly
/// soaked up, turning it a little as a wall does (`sim/cars.rs`, `hit_world`). How hard it went
/// in (m/s), and the hurt that is (for a banger: `TYRES`).
pub(crate) fn keep_in(c: &mut Car) -> (f32, f32) {
    let mut hard = 0.0f32;
    let (sh, ch) = (c.h.sin(), c.h.cos());
    let (a, b) = (HALF.0 - c.rad, HALF.1 - c.rad);
    for s in [1.0f32, 0.0, -1.0] {
        let (px, pz) = (c.x + sh * c.off * s, c.z + ch * c.off * s);
        let (dx, dz) = (px - MID.0, pz - MID.1);
        let n = (dx / a).hypot(dz / b);
        if n <= 1.0 {
            continue;
        }
        // back onto the line, and the outward normal there
        c.x -= dx - dx / n;
        c.z -= dz - dz / n;
        let (gx, gz) = (dx / (a * a), dz / (b * b));
        let l = gx.hypot(gz).max(1e-6);
        let (nx, nz) = (gx / l, gz / l);
        let vn = c.vx * nx + c.vz * nz;
        if vn > 0.0 {
            c.vx -= (1.0 + TYRES.0) * vn * nx;
            c.vz -= (1.0 + TYRES.0) * vn * nz;
            c.h += s * (ch * -nx - sh * -nz) * vn.min(10.0) * 0.02;
            hard = hard.max(vn);
        }
    }
    (hard, (hard - TYRES.1).max(0.0) * TYRES.2)
}
