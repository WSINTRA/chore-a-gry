//! Things that break the 80 m grid inside it: boundaries on any line (hedges, walls and fences
//! as polylines), the fields a merged holding of several blocks is cut into, estate closes and
//! crescents, the stepped ginnels of the old town, and the farm drives.
use super::*;

impl Gen {
    /// A boundary along a line of world points, following the ground: kinds as `boundary`
    /// (0 low brick wall, 1 hedge, 2 low fence, 3 tall fence, 4 field hedge, 5 dry-stone wall).
    pub(super) fn bound_line(&mut self, kind: usize, pts: &[(f32, f32)], solid: bool) {
        let (t, h, w, cap) = match kind {
            0 => (T_BRICK, 0.95, 0.11, 0x6f6a61),
            1 => (T_HEDGE, 1.35, 0.3, 0x2c4420),
            2 => (T_FENCE, 1.1, 0.04, 0x6b5236),
            3 => (T_FENCE, 1.9, 0.04, 0x6b5236),
            4 => (T_HEDGE, 1.9, 0.6, 0x2a4020),
            _ => (T_STONE, 1.25, 0.28, 0x6e6a60),
        };
        let l = self.lift;
        for s in pts.windows(2) {
            let (a, b) = (s[0], s[1]);
            let (dx, dz) = (b.0 - a.0, b.1 - a.1);
            let len = dx.hypot(dz);
            if len < 0.05 {
                continue;
            }
            let (nx, nz) = (-dz / len * w, dx / len * w);
            self.gwall(&WORLD, t, (a.0 - nx, a.1 - nz), (b.0 - nx, b.1 - nz), 0.0, h);
            self.gwall(&WORLD, t, (b.0 + nx, b.1 + nz), (a.0 + nx, a.1 + nz), 0.0, h);
            let n = (len / 6.0).ceil().max(1.0) as usize;
            for k in 0..n {
                let (s0, s1) = (k as f32 / n as f32, (k + 1) as f32 / n as f32);
                let (p, q) = ((a.0 + dx * s0, a.1 + dz * s0), (a.0 + dx * s1, a.1 + dz * s1));
                let v = |x: f32, z: f32| v3(x, ground_y(x, z) + h - l, z);
                self.p.col(cap).quad2([v(p.0 - nx, p.1 - nz), v(q.0 - nx, q.1 - nz), v(q.0 + nx, q.1 + nz), v(p.0 + nx, p.1 + nz)], [(0.0, 0.0); 4]);
            }
            if solid {
                let m = (len / 1.6).ceil().max(1.0) as usize;
                for k in 0..m {
                    let (s0, s1) = (k as f32 / m as f32, (k + 1) as f32 / m as f32);
                    let (p, q) = ((a.0 + dx * s0, a.1 + dz * s0), (a.0 + dx * s1, a.1 + dz * s1));
                    self.gcoll(&WORLD, p.0.min(q.0) - w, p.1.min(q.1) - w, p.0.max(q.0) + w, p.1.max(q.1) + w, h, h > 1.5);
                }
            }
        }
    }
}

/// The part of a segment inside a rectangle (Liang-Barsky).
fn clip(a: (f32, f32), b: (f32, f32), x0: f32, z0: f32, x1: f32, z1: f32) -> Option<((f32, f32), (f32, f32))> {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let (mut t0, mut t1) = (0.0f32, 1.0f32);
    for (p, q) in [(-dx, a.0 - x0), (dx, x1 - a.0), (-dz, a.1 - z0), (dz, z1 - a.1)] {
        if p.abs() < 1e-6 {
            if q < 0.0 {
                return None;
            }
        } else {
            let r = q / p;
            if p < 0.0 {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
        }
    }
    (t1 - t0 > 1e-3).then(|| ((a.0 + dx * t0, a.1 + dz * t0), (a.0 + dx * t1, a.1 + dz * t1)))
}

/// Is a cell farmland that a field boundary can cross (nothing wanders or stands in rows there)?
fn open_field(ci: i32, cj: i32) -> bool {
    district(ci, cj) == District::Country && matches!(land_of(ci, cj), Land::Pasture | Land::Meadow | Land::Crop) && plan().landmark(ci, cj).is_none()
}

/// The boundaries that cut a holding of several blocks (a `merge` of the plan) into fields, as
/// the pieces that lie in one cell: straight runs between world points. A holding two blocks
/// or more long gets a boundary across it, kinked in the middle and square to nothing; one
/// that is as wide as well gets a second the other way. The same in the cell and its stand-in.
pub fn inner_lines(ci: i32, cj: i32) -> Vec<((f32, f32), (f32, f32))> {
    let mut out = vec![];
    if !open_field(ci, cj) {
        return out;
    }
    let Some((k, h)) = plan().holdings.iter().enumerate().find(|(_, h)| ci >= h.0 && ci <= h.2 && cj >= h.1 && cj <= h.3) else { return out };
    let (a, b, c, d) = (h.0, h.1, h.2, h.3);
    let (x0, z0, x1, z1) = (road_x(a) + 8.5, road_z(b) + 8.5, road_x(c + 1) - 8.5, road_z(d + 1) - 8.5);
    let (w, h) = (c - a + 1, d - b + 1);
    let r = |s: u32| (hash(k as i32, a * 64 + b, 400 + s) % 1000) as f32 / 1000.0;
    let mut lines: Vec<[(f32, f32); 3]> = vec![];
    if w >= 2 {
        // from the north side to the south
        let (xa, xb) = (x0 + (x1 - x0) * (0.28 + 0.44 * r(0)), x0 + (x1 - x0) * (0.28 + 0.44 * r(1)));
        let zm = z0 + (z1 - z0) * (0.35 + 0.3 * r(2));
        lines.push([(xa, z0), ((xa + xb) / 2.0 + (r(3) - 0.5) * 30.0, zm), (xb, z1)]);
    }
    if h >= 2 {
        let (za, zb) = (z0 + (z1 - z0) * (0.28 + 0.44 * r(4)), z0 + (z1 - z0) * (0.28 + 0.44 * r(5)));
        let xm = x0 + (x1 - x0) * (0.35 + 0.3 * r(6));
        lines.push([(x0, za), (xm, (za + zb) / 2.0 + (r(7) - 0.5) * 30.0), (x1, zb)]);
    }
    let (cx, cz) = block_center(ci, cj);
    for l in lines {
        for s in l.windows(2) {
            if let Some(p) = clip(s[0], s[1], cx - 40.0, cz - 40.0, cx + 40.0, cz + 40.0) {
                out.push(p);
            }
        }
    }
    out
}

/// Draws `inner_lines` as hedges or walls of the field's own kind.
pub(super) fn inner_bounds(g: &mut Gen, ci: i32, cj: i32, kind: usize) {
    for (a, b) in inner_lines(ci, cj) {
        g.bound_line(kind, &[a, b], true);
    }
}
