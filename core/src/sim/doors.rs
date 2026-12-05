//! Round a vehicle to its door, and out of it beside it (harness/tasks/visual/solid-walks-camp-ride.md,
//! D): the vehicle's footprint, how far his body is inside one (`depth`, the measure of T-D1), and
//! the walk to a door that goes round the footprint rather than through it (`way`, T-D2).
//!
//! How (`compare::Rule::Doors`, the command `rule doors 0`, the page's `?doors=0`):
//! - **Round, not through.** The walk keeps his middle `KEEP` off the vehicle's sides and ends (no
//!   further off its side than the door or step he goes to stands, nor than he stands now), and
//!   goes the shorter way round its corners: straight to the door when nothing is between.
//! - **The nearer door.** A motor with two front doors is got into by the one with the shorter
//!   walk; he slides across from the passenger's to the wheel. The driver's door is kept for
//!   anything up to `DRIVER_BIAS` metres further: from in front of it or behind it he still goes
//!   to the driver's side. The bus has one door, and up beside somebody driving a trap is the
//!   nearside step, as before.
//! - **Not through anything else.** A door with a vehicle or a wall at it, or a walk that goes
//!   through another vehicle or a wall, is the last choice.
//! - **Out beside it.** Getting out, he is put on the driver's side unless a wall or another
//!   vehicle is there, and never back inside the one he left.
//!
//! Off, the walk is the one there was before: the right-hand side by its nearer end, by a margin
//! of its own, whatever else stands there.
use super::*;

/// Half the width of his body about his middle, metres: what the measure counts as in a
/// footprint (`depth`).
pub(crate) const BODY: f32 = 0.25;

/// How far off a vehicle's sides and its ends the walk round it keeps his middle, metres (the
/// sides no further than the door he goes to stands out).
const KEEP: (f32, f32) = (0.45, 0.5);

/// How much further a walk to the driver's door may be than one to the passenger's before he
/// goes to the passenger's, metres.
const DRIVER_BIAS: f32 = 1.5;

/// What a walk through something else costs against the length of a clear one: it is chosen
/// only when every way is through something.
const THROUGH: f32 = 100.0;

/// A vehicle's footprint in its own frame (`Car::to_local`): metres to its right from and to,
/// metres ahead from and to. Its length and width, and a horsebox's ramp while it is down or on
/// its way.
pub(crate) fn footprint(c: &Car) -> [f32; 4] {
    let sp = c.kind.spec();
    let back = if c.kind == CarKind::Horsebox { horsebox::ramp_back(c).min(-sp.len / 2.0) } else { -sp.len / 2.0 };
    [-sp.w / 2.0, sp.w / 2.0, back, sp.len / 2.0]
}

/// How far a point in a vehicle's frame is outside its footprint, metres (under 0: inside, by
/// that much from its nearest edge).
fn outside(fp: [f32; 4], r: f32, f: f32) -> f32 {
    let dr = (fp[0] - r).max(r - fp[1]);
    let df = (fp[2] - f).max(f - fp[3]);
    if dr > 0.0 && df > 0.0 {
        dr.hypot(df)
    } else {
        dr.max(df)
    }
}

/// How far a body (`BODY` about its middle) at a point of the world is inside a vehicle's
/// footprint, metres: 0 clear of it.
pub(crate) fn depth(c: &Car, x: f32, z: f32) -> f32 {
    let (r, f) = c.to_local(x, z);
    (BODY - outside(footprint(c), r, f)).max(0.0)
}

/// Harness (`T-D1`): how far his body went into vehicles the last time he got in and out, metres
/// beyond how far it is at the door or step itself (a tractor's step is tight to its wheels) and
/// where he set off from: into the one he got into, on his way to its door (`walk`); into it
/// where he was put getting out (`out`); into any other vehicle on his way to the door or where he
/// was put getting out (`by`). Snapshot `board_in`, `board_out`, `board_by`.
#[derive(Clone, Copy, Default, Debug)]
pub struct Through {
    pub walk: f32,
    pub out: f32,
    pub by: f32,
    /// (how far he was into it, and into anything else, where he set off from)
    pub(crate) from: (f32, f32),
}

/// The sides a vehicle is got into and out of by (the driver's, 1, first): the bus by its one
/// door, on its nearside; anything else either.
pub(crate) fn sides(kind: CarKind) -> &'static [f32] {
    if crate::meshgen::car_info(kind as usize).is_some_and(|f| f.door.is_some()) {
        &[-1.0]
    } else {
        &[1.0, -1.0]
    }
}

/// Does the segment `a`-`b` go through the inside of the box `bx` (right from, to, ahead from,
/// to)? Along its edge or touching a corner is not through.
fn crosses(bx: [f32; 4], a: (f32, f32), b: (f32, f32)) -> bool {
    const EPS: f32 = 0.02;
    let (lo, hi) = ([bx[0] + EPS, bx[2] + EPS], [bx[1] - EPS, bx[3] - EPS]);
    let (o, d) = ([a.0, a.1], [b.0 - a.0, b.1 - a.1]);
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for k in 0..2 {
        if d[k].abs() < 1e-6 {
            if o[k] <= lo[k] || o[k] >= hi[k] {
                return false;
            }
        } else {
            let (u, v) = ((lo[k] - o[k]) / d[k], (hi[k] - o[k]) / d[k]);
            t0 = t0.max(u.min(v));
            t1 = t1.min(u.max(v));
        }
    }
    t0 < t1
}

/// The way from `from` to `to` (in a vehicle's frame) round its footprint `fp`, kept `keep`
/// (sides, ends) off it but no further than either end of the walk stands: straight when that is
/// clear, else by the corners the shorter way. The points (the first is `from`), how many, and
/// the length.
pub(crate) fn round(fp: [f32; 4], keep: (f32, f32), from: (f32, f32), to: (f32, f32)) -> ([(f32, f32); 4], usize, f32) {
    // (no further off than he stands now, nor than the door does: neither end is inside the box)
    let gap = |p: (f32, f32)| outside(fp, p.0, p.1).max(0.0);
    let k = gap(from).min(gap(to)).max(0.0);
    let (ks, ke) = (keep.0.min(k), keep.1.min(k));
    let bx = [fp[0] - ks, fp[1] + ks, fp[2] - ke, fp[3] + ke];
    let mut path = [from; 4];
    let len = |p: &[(f32, f32)]| p.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum::<f32>();
    if !crosses(bx, from, to) {
        path[1] = to;
        return (path, 2, len(&path[..2]));
    }
    // the corners in order round the box; a walk goes by one or two neighbouring corners
    let corners = [(bx[1], bx[3]), (bx[0], bx[3]), (bx[0], bx[2]), (bx[1], bx[2])];
    let mut best: Option<([(f32, f32); 4], usize, f32)> = None;
    for i in 0..4 {
        for (n, j) in [(1, i), (2, (i + 1) % 4), (2, (i + 3) % 4)] {
            let mut p = [from; 4];
            p[1] = corners[i];
            if n == 2 {
                p[2] = corners[j];
            }
            p[n + 1] = to;
            if (0..=n).any(|k| crosses(bx, p[k], p[k + 1])) {
                continue;
            }
            let l = len(&p[..n + 2]);
            if best.map_or(true, |b| l < b.2) {
                best = Some((p, n + 2, l));
            }
        }
    }
    // (no way round: the box is in the way of both ends; straight, as it was)
    best.unwrap_or_else(|| {
        path[1] = to;
        (path, 2, len(&path[..2]))
    })
}

impl Sim {
    /// How far into anything solid a body at a point is: the vehicles but `skip`, and the
    /// buildings and walls (as a vehicle's depth: the most).
    fn in_something(&self, skip: u32, x: f32, z: f32) -> (f32, bool) {
        let by = self.cars.iter().filter(|c| c.id != skip && (c.x - x).abs() < 12.0 && (c.z - z).abs() < 12.0).map(|c| depth(c, x, z)).fold(0.0, f32::max);
        (by, self.world.blocked(x, z, 0.2))
    }

    /// The walk round vehicle `i` to a door or step, by the rule (`Rule::Doors`): which side, the
    /// way (in its frame) and its length. `sides`: the sides that may be gone to (the driver's,
    /// 1, the first).
    /// Whether a way (in vehicle `i`'s frame) still keeps his body out of it: a car rolling up as
    /// he waits keeps the way he had, started from where he is, until it would not.
    pub(super) fn way_holds(&self, i: usize, path: &[(f32, f32); 4], n: usize) -> bool {
        let fp = footprint(&self.cars[i]);
        let grown = [fp[0] - BODY + 0.03, fp[1] + BODY - 0.03, fp[2] - BODY + 0.03, fp[3] + BODY - 0.03];
        (1..n).all(|k| !crosses(grown, path[k - 1], path[k])) && outside(fp, path[0].0, path[0].1) > BODY - 0.03
    }

    pub(super) fn way_to_door(&self, i: usize, from: (f32, f32), sides: &[f32]) -> (f32, [(f32, f32); 4], usize, f32) {
        let c = &self.cars[i];
        let fp = footprint(c);
        let mut best: Option<(f32, f32, [(f32, f32); 4], usize, f32)> = None;
        for &side in sides {
            let door = door_local(c.kind, side);
            let keep = (KEEP.0.min(door.0.abs() - fp[1]).max(0.0), KEEP.1);
            let (path, n, len) = round(fp, keep, from, door);
            // (the door: a wall or another vehicle there; the walk: through either)
            let mut cost = len + if side < 0.0 && sides.len() > 1 && !c.kind.climbed() { DRIVER_BIAS } else { 0.0 };
            let (wx, wz) = c.local(door.0, door.1);
            let (mut qx, mut qz) = (wx, wz);
            self.world.collide_circle(&mut qx, &mut qz, 0.3);
            let (by, wall) = self.in_something(c.id, wx, wz);
            if (qx - wx).hypot(qz - wz) >= 0.25 || by > 0.05 || wall {
                cost += THROUGH;
            }
            let mut walked = 0.0;
            'walk: for k in 1..n {
                let (a, b) = (path[k - 1], path[k]);
                let l = (b.0 - a.0).hypot(b.1 - a.1);
                let m = (l / 0.25).ceil().max(1.0) as usize;
                for s in 1..=m {
                    let u = s as f32 / m as f32;
                    let (x, z) = c.local(a.0 + (b.0 - a.0) * u, a.1 + (b.1 - a.1) * u);
                    let (by, wall) = self.in_something(c.id, x, z);
                    // (a wall right where he stands now is not the walk's)
                    if by > 0.05 || (wall && walked + l * u > 0.5) {
                        cost += THROUGH;
                        break 'walk;
                    }
                }
                walked += l;
            }
            if best.map_or(true, |b| cost < b.0) {
                best = Some((cost, side, path, n, len));
            }
        }
        let (_, side, path, n, len) = best.expect("a side to go to");
        (side, path, n, len)
    }

    /// The side to get out on, by the rule: the driver's unless a wall or another vehicle is
    /// where he would stand, then the other; with both taken, the one less so. And where he
    /// stands, in the vehicle's frame.
    pub(super) fn side_out(&self, i: usize) -> f32 {
        let c = &self.cars[i];
        let mut best = (f32::MAX, 1.0);
        for &side in sides(c.kind) {
            let d = door_local(c.kind, side);
            let (wx, wz) = c.local(d.0 + side * 0.25, d.1);
            let (mut qx, mut qz) = (wx, wz);
            self.world.collide_circle(&mut qx, &mut qz, 0.4);
            let (by, _) = self.in_something(c.id, wx, wz);
            let bad = (qx - wx).hypot(qz - wz) + by * 4.0;
            if bad < 0.25 {
                return side;
            }
            if bad < best.0 {
                best = (bad, side);
            }
        }
        best.1
    }

    /// The measure (`Through`): how far he is into vehicle `i` now beyond how far he is at the
    /// point he stands at to get in or out (`stand`, in its frame), and into any other vehicle.
    /// (The walk to a door is counted past where he set off from as well: `Through::from`.)
    pub(super) fn through_now(&self, i: usize, stand: (f32, f32)) -> (f32, f32) {
        let c = &self.cars[i];
        let (dx, dz) = c.local(stand.0, stand.1);
        let (x, z) = (self.player.x, self.player.z);
        ((depth(c, x, z) - depth(c, dx, dz)).max(0.0), self.in_something(c.id, x, z).0)
    }

    /// The measure set going as he sets off for vehicle `i`'s door (`Through`).
    pub(super) fn through_from(&mut self, i: usize) {
        let (x, z) = (self.player.x, self.player.z);
        let from = (depth(&self.cars[i], x, z), self.in_something(self.cars[i].id, x, z).0);
        self.player.through = Through { out: self.player.through.out, from, ..Default::default() };
    }

    /// A vehicle pulling up with him in its way, by the rule: he steps out of its way, to the
    /// side of it nearer him.
    pub(super) fn out_of_its_way(&mut self, i: usize) {
        let c = &self.cars[i];
        let (r, f) = c.to_local(self.player.x, self.player.z);
        let fp = footprint(c);
        if outside(fp, r, f) >= BODY {
            return;
        }
        let r = if r >= (fp[0] + fp[1]) / 2.0 { fp[1] + BODY + 0.02 } else { fp[0] - BODY - 0.02 };
        let (mut x, mut z) = c.local(r, f);
        self.world.collide_circle(&mut x, &mut z, 0.3);
        (self.player.x, self.player.z) = (x, z);
    }
}

#[cfg(test)]
mod tests;
